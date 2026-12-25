//! The walk (DEC-011 part 3 and the 2026-12-04 amendment): the `PATH`
//! arguments become a lazy, ordered sequence of candidates. With `read.rs`, the
//! only `std::fs` code of the binary.
//!
//! * Arguments are processed in the order given; a path named twice appears
//!   twice. A named path is followed (`metadata`), so a named symlink to a file
//!   or a directory works. It is resolved from the directory the run started in.
//! * A directory is walked depth-first, entries sorted by name (the platform's
//!   `OsString` order), hidden entries included, at most [`MAX_DEPTH`] levels
//!   below its argument.
//! * An entry found in a walk is looked at with `symlink_metadata`: a symlink
//!   is reported, never followed; a FIFO, socket or device is reported, never
//!   opened; nothing is skipped silently.
//! * Labels are the argument as written joined with the names below it, never
//!   canonicalised.
//!
//! **The walk works inside each directory it lists.** std has no fd-based
//! directory API, so the process working directory is the directory handle: the
//! walker changes into a directory, checks the device and inode numbers of `.`
//! against what it recorded, lists `.`, and finds every entry by its name
//! relative to `.` (`symlink_metadata(name)`, then a change into `name` or an
//! `open(name)` with `O_NOFOLLOW`). A directory, or any directory above one,
//! swapped for a symlink between a check and its use therefore cannot redirect
//! the scan outside the tree: a swapped name fails the identity check and is
//! reported `changed during the scan`. The walker owns the working directory
//! while it runs; it gives it back before each named argument, at the end and
//! on `Drop`. Nothing else in the binary resolves a relative path while a walk
//! is live.
//!
//! The walker returns to a level after its subdirectory by `..`, then checks
//! the level's identity, so no step depends on the length of the full path.
//! Only when `..` is not that level (the subdirectory was moved or swapped) does
//! it fall back to the level's full path, again followed by the identity check.
//! The walker records the starting directory's path and its device and inode
//! numbers. Each time it goes back, it checks that the path still leads to that
//! directory; if it does not (the path was swapped, or the return failed), the
//! starting directory is no longer known, and a relative named path after the
//! first change of directory is `failed`: `changed during the scan` when the
//! path leads elsewhere, or the error of the failed return (`not found`,
//! `permission denied`). Absolute named paths are unaffected. This is checked
//! by identity at the return only; two limits are documented in DEC-011: an
//! ancestor of the starting directory that cannot be searched, and a starting
//! path longer than the platform's path limit, cannot be re-entered by path.

use std::ffi::{OsStr, OsString};
use std::fs::{self, File, Metadata};
use std::path::{Path, PathBuf};

use exif_core::report::FailReason;

use crate::read::{
    io_failure, open_entry, open_named, Failure, CHANGED, DEPTH, NOT_REGULAR, SYMLINK,
};

/// Directories deeper than this below their argument are reported, not entered.
pub const MAX_DEPTH: usize = 64;

/// A file or directory's identity: device and inode numbers.
type Id = (u64, u64);

/// The identity of `m`: `Some` on Unix, `None` where std does not give one.
fn identity(m: &Metadata) -> Option<Id> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Some((m.dev(), m.ino()))
    }
    #[cfg(not(unix))]
    {
        let _ = m;
        None
    }
}

/// Two identities differ only when both are known and unequal; a `None` never
/// reports a change.
fn differs(a: Option<Id>, b: Option<Id>) -> bool {
    matches!((a, b), (Some(x), Some(y)) if x != y)
}

/// What a candidate is.
#[derive(Debug)]
pub enum Item {
    /// A regular file to read, already open: the walker checked the handle.
    File(File),
    /// Reported as `failed`; never opened.
    Failed(Failure),
}

/// One path to report on.
#[derive(Debug)]
pub struct Candidate {
    /// The label.
    pub path: PathBuf,
    pub item: Item,
}

/// Where the working directory is, relative to the top level of the stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cwd {
    /// The top level's directory, entered or returned to and checked.
    Top,
    /// The top level's directory, not moved from (a change into a child
    /// failed): it still has to be checked.
    Level,
    /// A child of the top level: the one just left, or the one the walker
    /// entered. Its `..` is the top level when the tree is as recorded.
    Child,
    /// Somewhere that is not known to be related to the top level (a child
    /// that failed its entry check, or a level that was dropped).
    Elsewhere,
}

struct Level {
    /// The label of the directory.
    label: PathBuf,
    /// The path that reaches the directory again, used only when `..` is not
    /// the directory (followed by the same identity check).
    dir: PathBuf,
    /// Its identity as recorded when it was entered.
    id: Option<Id>,
    names: std::vec::IntoIter<OsString>,
    depth: usize,
}

/// The named points of a walk at which a test may change the tree.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)] // the names read as the points they are
pub enum Point {
    /// After a directory entry was found, before the walker enters it.
    BeforeEnter,
    /// Before the walker returns to a level after its subdirectory.
    BeforeReturn,
    /// After the walker is in a directory, before it lists it.
    BeforeList,
    /// After a regular file was found, before the walker opens it.
    BeforeOpen,
}

/// A test's change to the tree, called with the point and the relative name
/// (or the label of the level).
#[cfg(test)]
pub type Hook = Box<dyn FnMut(Point, &Path)>;

/// The lazy walk over the arguments.
pub struct Walker<'a> {
    args: std::slice::Iter<'a, OsString>,
    stack: Vec<Level>,
    /// The working directory when the walker was made: where named paths are
    /// resolved from, and what it is set back to. `Err(kind)` when the
    /// starting directory is not known to be the working directory: it could
    /// not be read at the start (removed, or not searchable), or the walker
    /// could not go back to it. `kind` is the error that made it unusable, and
    /// is what a relative named path reports once the walker has moved.
    home: Result<Home, Gone>,
    /// True once the walker has changed the working directory.
    moved: bool,
    cwd: Cwd,
    #[cfg(test)]
    pub hook: Option<Hook>,
}

/// The starting directory: its path, and its identity as recorded at the start.
struct Home {
    path: PathBuf,
    id: Option<Id>,
}

/// Why the starting directory is no longer usable.
#[derive(Debug, Clone, Copy)]
enum Gone {
    /// The error that made it unusable.
    Error(std::io::ErrorKind),
    /// The path leads somewhere, but not to the directory the run started in.
    Changed,
}

impl Gone {
    fn failure(self) -> Failure {
        match self {
            Gone::Error(kind) => io_failure(kind, false),
            Gone::Changed => changed(),
        }
    }
}

/// The starting directory, as the walker records it: the working directory's
/// path, and the identity of `.`.
fn starting_directory() -> Result<Home, Gone> {
    let path = std::env::current_dir().map_err(|e| Gone::Error(e.kind()))?;
    let m = fs::metadata(".").map_err(|e| Gone::Error(e.kind()))?;
    Ok(Home {
        path,
        id: identity(&m),
    })
}

fn failed(path: PathBuf, f: Failure) -> Option<Candidate> {
    Some(Candidate {
        path,
        item: Item::Failed(f),
    })
}

fn changed() -> Failure {
    Failure::new(FailReason::Unreadable, CHANGED)
}

/// The open handle must be a regular file and, when `expect` is known, the
/// file the walk looked at.
fn checked(file: File, expect: Option<Id>) -> Result<File, Failure> {
    match file.metadata() {
        Ok(m) if !m.is_file() => Err(Failure::new(FailReason::NotRegularFile, NOT_REGULAR)),
        Ok(m) if differs(expect, identity(&m)) => Err(changed()),
        Ok(_) => Ok(file),
        Err(e) => Err(io_failure(e.kind(), false)),
    }
}

impl<'a> Walker<'a> {
    pub fn new(paths: &'a [OsString]) -> Walker<'a> {
        Walker {
            args: paths.iter(),
            stack: Vec::new(),
            home: starting_directory(),
            moved: false,
            cwd: Cwd::Elsewhere,
            #[cfg(test)]
            hook: None,
        }
    }

    #[cfg(test)]
    fn fire(&mut self, point: Point, path: &Path) {
        if let Some(hook) = self.hook.as_mut() {
            hook(point, path);
        }
    }

    /// The working directory is now a directory just entered (`label`, reached
    /// by `dir`): check it is `expect` (when known), list `.` and make it the
    /// top level. A directory that is not `expect` is reported and gets no
    /// level. Returns the candidate that reports a failure.
    fn list_here(
        &mut self,
        label: PathBuf,
        dir: PathBuf,
        expect: Option<Id>,
        depth: usize,
    ) -> Option<Candidate> {
        let here = match fs::metadata(".") {
            Ok(m) => identity(&m),
            Err(e) => {
                self.cwd = Cwd::Elsewhere;
                return failed(label, io_failure(e.kind(), false));
            }
        };
        if differs(expect, here) {
            self.cwd = Cwd::Elsewhere;
            return failed(label, changed());
        }
        #[cfg(test)]
        self.fire(Point::BeforeList, &label);
        let mut names: Vec<OsString> = Vec::new();
        let mut failure: Option<Failure> = None;
        match fs::read_dir(".") {
            Ok(entries) => {
                for entry in entries {
                    match entry {
                        Ok(e) => names.push(e.file_name()),
                        Err(e) => failure = Some(io_failure(e.kind(), true)),
                    }
                }
            }
            Err(e) => failure = Some(io_failure(e.kind(), false)),
        }
        names.sort();
        let reported = failure.map(|f| Candidate {
            path: label.clone(),
            item: Item::Failed(f),
        });
        self.stack.push(Level {
            label,
            dir,
            id: here,
            names: names.into_iter(),
            depth,
        });
        self.cwd = Cwd::Top;
        reported
    }

    /// True when the working directory is the recorded directory `id`
    /// (`.` is read, never a path).
    fn here_is(id: Option<Id>) -> bool {
        matches!(fs::metadata("."), Ok(m) if !differs(id, identity(&m)))
    }

    /// Make the top level's directory the working directory again after a
    /// subdirectory, and check it is the directory that was entered. The way
    /// there is `..` from a child, or no move when the working directory never
    /// left; only when that is not the level does the walker resolve the level's
    /// full path. The identity check follows every way in. On a mismatch the
    /// level is dropped, with its remaining names, and reported.
    fn return_to_top(&mut self) -> Option<Candidate> {
        let (label, dir, id) = {
            let top = self.stack.last()?;
            (top.label.clone(), top.dir.clone(), top.id)
        };
        #[cfg(test)]
        self.fire(Point::BeforeReturn, &label);
        let arrived = match self.cwd {
            Cwd::Top | Cwd::Level => Self::here_is(id),
            Cwd::Child => std::env::set_current_dir("..").is_ok() && Self::here_is(id),
            Cwd::Elsewhere => false,
        };
        if !arrived {
            if let Err(e) = std::env::set_current_dir(&dir) {
                return self.drop_top(label, io_failure(e.kind(), false));
            }
            match fs::metadata(".") {
                Ok(m) if !differs(id, identity(&m)) => {}
                Ok(_) => return self.drop_top(label, changed()),
                Err(e) => return self.drop_top(label, io_failure(e.kind(), false)),
            }
        }
        self.cwd = Cwd::Top;
        None
    }

    /// Drop the top level, with its remaining names, and report it.
    fn drop_top(&mut self, label: PathBuf, f: Failure) -> Option<Candidate> {
        self.stack.pop();
        self.cwd = Cwd::Elsewhere;
        failed(label, f)
    }

    /// An entry of the top level, named relative to the working directory
    /// (which is that level's directory).
    fn found(&mut self, name: OsString) -> Option<Candidate> {
        let (label, dir, parent_depth) = {
            let top = self.stack.last()?;
            (top.label.join(&name), top.dir.join(&name), top.depth)
        };
        let rel = Path::new(&name);
        let meta = match fs::symlink_metadata(rel) {
            Ok(m) => m,
            Err(e) => return failed(label, io_failure(e.kind(), false)),
        };
        let ft = meta.file_type();
        if ft.is_symlink() {
            failed(label, Failure::new(FailReason::NotRegularFile, SYMLINK))
        } else if ft.is_dir() {
            let depth = parent_depth.saturating_add(1);
            if depth > MAX_DEPTH {
                return failed(label, Failure::new(FailReason::Other, DEPTH));
            }
            #[cfg(test)]
            self.fire(Point::BeforeEnter, rel);
            // On failure the working directory has not moved: it is still the
            // level, which is checked again before the next name.
            if let Err(e) = std::env::set_current_dir(rel) {
                self.cwd = Cwd::Level;
                return failed(label, io_failure(e.kind(), false));
            }
            self.moved = true;
            self.cwd = Cwd::Child;
            self.list_here(label, dir, identity(&meta), depth)
        } else if ft.is_file() {
            #[cfg(test)]
            self.fire(Point::BeforeOpen, rel);
            match open_entry(rel) {
                Ok(f) => match checked(f, identity(&meta)) {
                    Ok(f) => Some(Candidate {
                        path: label,
                        item: Item::File(f),
                    }),
                    Err(f) => failed(label, f),
                },
                Err(e) => {
                    // A name that became a symlink fails to open with
                    // `O_NOFOLLOW`: that is `symlink not followed`, not an
                    // I/O error.
                    let now_symlink = fs::symlink_metadata(rel)
                        .map(|m| m.file_type().is_symlink())
                        .unwrap_or(false);
                    if now_symlink {
                        failed(label, Failure::new(FailReason::NotRegularFile, SYMLINK))
                    } else {
                        failed(label, io_failure(e.kind(), false))
                    }
                }
            }
        } else {
            failed(label, Failure::new(FailReason::NotRegularFile, NOT_REGULAR))
        }
    }

    /// A path named on the command line: followed, and resolved from the
    /// starting directory (the caller restored the working directory).
    fn named(&mut self, arg: &OsStr) -> Option<Candidate> {
        let label = Path::new(arg).to_path_buf();
        // Without a known starting directory, a relative name cannot be
        // resolved once the walker has moved: it fails with the error that
        // made the directory unusable, as it does without a walk.
        if let Err(gone) = self.home {
            if self.moved && label.is_relative() {
                return failed(label, gone.failure());
            }
        }
        let meta = match fs::metadata(&label) {
            Ok(m) => m,
            Err(e) => return failed(label, io_failure(e.kind(), false)),
        };
        if meta.is_dir() {
            let dir = match &self.home {
                Ok(home) => home.path.join(&label),
                Err(_) => label.clone(),
            };
            self.cwd = Cwd::Elsewhere;
            if let Err(e) = std::env::set_current_dir(&label) {
                return failed(label, io_failure(e.kind(), false));
            }
            self.moved = true;
            self.list_here(label, dir, None, 0)
        } else if meta.is_file() {
            match open_named(&label) {
                Ok(f) => match checked(f, None) {
                    Ok(f) => Some(Candidate {
                        path: label,
                        item: Item::File(f),
                    }),
                    Err(f) => failed(label, f),
                },
                Err(e) => failed(label, io_failure(e.kind(), false)),
            }
        } else {
            failed(label, Failure::new(FailReason::NotRegularFile, NOT_REGULAR))
        }
    }

    /// Give the working directory back, once the walker has changed it (before
    /// that there is nothing to give back). When the starting directory is
    /// unknown (`home` is `Err`) there is nothing to give back: the working
    /// directory stays where the walk left it, which is why a relative named
    /// path is then refused once the walker has moved. A return that fails
    /// makes it unknown from then on, with the error of the failed return. A
    /// return that lands in a directory other than the recorded one (the path
    /// was swapped) makes it unknown as `Changed`.
    fn go_home(&mut self) {
        // Until the walker has changed directory the working directory is the
        // starting directory itself (whatever its path now leads to): going
        // back by path would only let a swap of that path move the walker.
        if !self.moved {
            return;
        }
        if let Ok(home) = &self.home {
            let back = std::env::set_current_dir(&home.path)
                .and_then(|()| fs::metadata("."))
                .map_err(|e| Gone::Error(e.kind()));
            match back {
                Ok(m) if differs(home.id, identity(&m)) => self.home = Err(Gone::Changed),
                Ok(_) => {}
                Err(gone) => self.home = Err(gone),
            }
        }
        self.cwd = Cwd::Elsewhere;
    }
}

impl Drop for Walker<'_> {
    fn drop(&mut self) {
        self.go_home();
    }
}

impl Iterator for Walker<'_> {
    type Item = Candidate;

    fn next(&mut self) -> Option<Candidate> {
        loop {
            if self.cwd != Cwd::Top && !self.stack.is_empty() {
                if let Some(reported) = self.return_to_top() {
                    return Some(reported);
                }
                continue;
            }
            let name = match self.stack.last_mut() {
                Some(level) => match level.names.next() {
                    Some(name) => Some(name),
                    None => {
                        self.stack.pop();
                        // The exhausted level was the working directory: it is
                        // a child of the level below.
                        self.cwd = Cwd::Child;
                        continue;
                    }
                },
                None => None,
            };
            let produced = match name {
                Some(name) => self.found(name),
                None => {
                    self.go_home();
                    let arg = self.args.next()?;
                    self.named(arg)
                }
            };
            if produced.is_some() {
                return produced;
            }
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::read::tests::{cwd_lock, Tmp};
    #[cfg(unix)]
    use crate::read::{CHANGED, NOT_REGULAR, SYMLINK};
    // The reads of the Unix-only tests below.
    #[cfg(unix)]
    use std::io::Read;

    fn labels(paths: &[OsString]) -> Vec<String> {
        Walker::new(paths)
            .map(|c| {
                let tag = match c.item {
                    Item::File(_) => "file".to_string(),
                    Item::Failed(f) => format!("failed:{}", f.detail),
                };
                format!("{} {tag}", c.path.display())
            })
            .collect()
    }

    #[test]
    fn order_is_sorted_by_name_and_arguments_keep_their_order() {
        let _cwd = cwd_lock();
        let tmp = Tmp::new("walk");
        let root = &tmp.0;
        fs::create_dir_all(root.join("m/sub")).unwrap();
        fs::create_dir_all(root.join("z-empty")).unwrap();
        for f in ["b", "a", "Z", ".hidden", "m/y", "m/x", "m/sub/q", "m/sub/p"] {
            fs::write(root.join(f), b"x").unwrap();
        }
        // A label is the argument joined with each name below it, as the walk
        // joins them (the platform's separator), so the expectation is built
        // the same way with `Path::join`.
        let at = |rel: &str| -> String {
            rel.split('/')
                .fold(root.clone(), |p, c| p.join(c))
                .display()
                .to_string()
        };
        let got = labels(&[root.as_os_str().to_owned()]);
        // Bytewise name order: ".hidden" < "Z" < "a" < "b" < "m" < "z-empty";
        // a directory is expanded in place; hidden entries are scanned.
        let want: Vec<String> = [".hidden", "Z", "a", "b", "m/sub/p", "m/sub/q", "m/x", "m/y"]
            .iter()
            .map(|n| format!("{} file", at(n)))
            .collect();
        assert_eq!(got, want);
        // Arguments keep their order, and a path named twice appears twice.
        let a = root.join("b").into_os_string();
        let b = root.join("a").into_os_string();
        let got = labels(&[a.clone(), b.clone(), a.clone()]);
        assert_eq!(
            got,
            vec![
                format!("{} file", at("b")),
                format!("{} file", at("a")),
                format!("{} file", at("b"))
            ]
        );
        // A missing argument is a failed candidate and the next one still runs.
        let missing = root.join("nope").into_os_string();
        let got = labels(&[missing, b]);
        assert_eq!(
            got,
            vec![
                format!("{} failed:not found", at("nope")),
                format!("{} file", at("a"))
            ]
        );
    }

    #[test]
    fn depth_limit_enters_64_levels_and_reports_the_65th() {
        let _cwd = cwd_lock();
        let tmp = Tmp::new("depth");
        let mut p = tmp.0.clone();
        for _ in 0..65 {
            p.push("d");
        }
        fs::create_dir_all(&p).unwrap();
        // A file at depth 64 (inside the 64th subdirectory).
        let mut at64 = tmp.0.clone();
        for _ in 0..64 {
            at64.push("d");
        }
        fs::write(at64.join("f"), b"x").unwrap();
        let got = labels(&[tmp.0.as_os_str().to_owned()]);
        assert_eq!(got.len(), 2, "{got:?}");
        // In name order: the 65th directory "d" comes before the file "f".
        let sep = std::path::MAIN_SEPARATOR;
        assert!(
            got[0].ends_with(&format!("{sep}d failed:directory depth limit")),
            "{got:?}"
        );
        assert!(got[1].ends_with(&format!("{sep}d{sep}f file")), "{got:?}");
    }

    // ── the tree changes under the walk (SPEC-047) ───────────────────────────
    //
    // The hook is called at the named points of the walk; each test changes
    // the tree there, the way a racing process could. Absolute arguments, so a
    // walker that resolved a label as a path would be redirected by the swap.

    /// What a candidate was: the bytes of the open handle, or a failure text.
    #[cfg(unix)]
    #[derive(Debug, PartialEq, Eq)]
    enum Got {
        File(Vec<u8>),
        Failed(&'static str),
    }

    /// Walk `root`, calling `hook`, and collect `(label, outcome)`.
    #[cfg(unix)]
    fn drive(root: &Path, hook: impl FnMut(Point, &Path) + 'static) -> Vec<(String, Got)> {
        let args = [root.as_os_str().to_owned()];
        let mut walker = Walker::new(&args);
        walker.hook = Some(Box::new(hook));
        walker
            .map(|c| {
                let got = match c.item {
                    Item::File(mut f) => {
                        let mut bytes = Vec::new();
                        // A FIFO handle (non-blocking) may fail to read: the
                        // test is about what the walk handed over.
                        let _ = f.read_to_end(&mut bytes);
                        Got::File(bytes)
                    }
                    Item::Failed(f) => Got::Failed(f.detail),
                };
                (c.path.display().to_string(), got)
            })
            .collect()
    }

    /// Replace the directory or file at `live` with a symlink to `target`; the
    /// original moves to `hold`, so its inode cannot be reused.
    #[cfg(unix)]
    fn swap_for_symlink(live: &Path, hold: &Path, target: &Path) {
        fs::rename(live, hold).unwrap();
        std::os::unix::fs::symlink(target, live).unwrap();
    }

    #[cfg(unix)]
    fn label(root: &Path, rel: &str) -> String {
        format!("{}/{rel}", root.display())
    }

    /// AC2a: a found directory swapped for a symlink after its
    /// `symlink_metadata` and before the change into it.
    #[cfg(unix)]
    #[test]
    fn a_found_directory_swapped_before_entry_is_reported_changed() {
        let _cwd = cwd_lock();
        let tmp = Tmp::new("swap-enter");
        let t = &tmp.0;
        fs::create_dir_all(t.join("root/sub")).unwrap();
        fs::write(t.join("root/sub/in.jpg"), b"IN").unwrap();
        fs::create_dir_all(t.join("outside")).unwrap();
        fs::write(t.join("outside/in.jpg"), b"OUT").unwrap();
        fs::write(t.join("outside/only-outside.jpg"), b"OUT").unwrap();
        let (live, hold, target) = (t.join("root/sub"), t.join("hold"), t.join("outside"));
        let got = drive(&t.join("root"), move |point, name| {
            if point == Point::BeforeEnter && name.file_name() == Some(OsStr::new("sub")) {
                swap_for_symlink(&live, &hold, &target);
            }
        });
        assert_eq!(
            got,
            vec![(label(t, "root/sub"), Got::Failed(CHANGED))],
            "no outside file may be read"
        );
    }

    /// AC2b: the level above swapped while the walker is inside a child. The
    /// walker returns by `..`, which is still the level it checked (now moved
    /// aside): the rest of the level is read from that directory, and nothing
    /// outside the tree is read.
    #[cfg(unix)]
    #[test]
    fn a_level_swapped_while_in_a_child_is_still_read_from_the_checked_directory() {
        let _cwd = cwd_lock();
        let tmp = Tmp::new("swap-return");
        let t = &tmp.0;
        fs::create_dir_all(t.join("root/sub/deep")).unwrap();
        fs::write(t.join("root/sub/deep/x"), b"X").unwrap();
        fs::write(t.join("root/sub/zz"), b"ZZ").unwrap();
        fs::create_dir_all(t.join("outside")).unwrap();
        fs::write(t.join("outside/zz"), b"OUT-ZZ").unwrap();
        let (live, hold, target) = (t.join("root/sub"), t.join("hold"), t.join("outside"));
        let sub_label = label(t, "root/sub");
        let mut done = false;
        let got = drive(&t.join("root"), move |point, at| {
            if point == Point::BeforeReturn && at == Path::new(&sub_label) && !done {
                done = true;
                swap_for_symlink(&live, &hold, &target);
            }
        });
        assert_eq!(
            got,
            vec![
                (label(t, "root/sub/deep/x"), Got::File(b"X".to_vec())),
                (label(t, "root/sub/zz"), Got::File(b"ZZ".to_vec())),
            ],
            "`zz` is the checked directory's, never `outside/zz`"
        );
    }

    /// AC2b, the other half: the walker's child is moved away (so `..` is not
    /// the level) and the level is swapped for a symlink to an outside tree.
    /// The fallback by the level's path reaches the outside tree, fails the
    /// identity check, and the level is reported with its names unread.
    #[cfg(unix)]
    #[test]
    fn a_level_swapped_and_its_child_moved_is_reported_changed_and_not_read() {
        let _cwd = cwd_lock();
        let tmp = Tmp::new("swap-return-moved");
        let t = &tmp.0;
        fs::create_dir_all(t.join("root/sub/deep")).unwrap();
        fs::write(t.join("root/sub/deep/x"), b"X").unwrap();
        fs::write(t.join("root/sub/zz"), b"ZZ").unwrap();
        fs::create_dir_all(t.join("outside")).unwrap();
        fs::write(t.join("outside/zz"), b"OUT-ZZ").unwrap();
        let (live, hold, target) = (t.join("root/sub"), t.join("hold"), t.join("outside"));
        let (deep, moved) = (t.join("root/sub/deep"), t.join("moved-deep"));
        let sub_label = label(t, "root/sub");
        let mut done = false;
        let got = drive(&t.join("root"), move |point, at| {
            if point == Point::BeforeReturn && at == Path::new(&sub_label) && !done {
                done = true;
                fs::rename(&deep, &moved).unwrap();
                swap_for_symlink(&live, &hold, &target);
            }
        });
        assert_eq!(
            got,
            vec![
                (label(t, "root/sub/deep/x"), Got::File(b"X".to_vec())),
                (label(t, "root/sub"), Got::Failed(CHANGED)),
            ]
        );
    }

    /// AC2c: an ancestor two levels up swapped between a file's check and its
    /// open: the file is read from the checked directory.
    #[cfg(unix)]
    #[test]
    fn an_ancestor_swapped_before_a_file_open_reads_the_checked_directory() {
        let _cwd = cwd_lock();
        let tmp = Tmp::new("swap-ancestor");
        let t = &tmp.0;
        fs::create_dir_all(t.join("root/a/b")).unwrap();
        fs::write(t.join("root/a/b/f.jpg"), b"IN").unwrap();
        fs::create_dir_all(t.join("outside/b")).unwrap();
        fs::write(t.join("outside/b/f.jpg"), b"OUT").unwrap();
        let (live, hold, target) = (t.join("root/a"), t.join("hold"), t.join("outside"));
        let got = drive(&t.join("root"), move |point, name| {
            if point == Point::BeforeOpen && name.file_name() == Some(OsStr::new("f.jpg")) {
                swap_for_symlink(&live, &hold, &target);
            }
        });
        // The file is the in-tree one. The walker returns by `..`, which is
        // the checked `a` (moved aside), then to `root` by its path: the walk
        // ends with no further entry, and nothing outside was read.
        assert_eq!(
            got,
            vec![(label(t, "root/a/b/f.jpg"), Got::File(b"IN".to_vec()))]
        );
    }

    /// AC2d: a directory swapped after the change into it, before the listing.
    #[cfg(unix)]
    #[test]
    fn a_directory_swapped_before_listing_lists_the_checked_directory() {
        let _cwd = cwd_lock();
        let tmp = Tmp::new("swap-list");
        let t = &tmp.0;
        fs::create_dir_all(t.join("root/sub")).unwrap();
        fs::write(t.join("root/sub/in.jpg"), b"IN").unwrap();
        fs::create_dir_all(t.join("outside")).unwrap();
        fs::write(t.join("outside/in.jpg"), b"OUT").unwrap();
        fs::write(t.join("outside/only-outside.jpg"), b"OUT").unwrap();
        let (live, hold, target) = (t.join("root/sub"), t.join("hold"), t.join("outside"));
        let sub_label = label(t, "root/sub");
        let got = drive(&t.join("root"), move |point, at| {
            if point == Point::BeforeList && at == Path::new(&sub_label) {
                swap_for_symlink(&live, &hold, &target);
            }
        });
        assert_eq!(
            got,
            vec![(label(t, "root/sub/in.jpg"), Got::File(b"IN".to_vec()))],
            "the swapped-in tree's `only-outside.jpg` must never appear"
        );
    }

    /// A tree `root/f.jpg` with a hook that changes `f.jpg` at the open.
    #[cfg(unix)]
    fn file_swap(tag: &str, change: impl FnOnce(&Path, &Path) + 'static) -> Vec<(String, Got)> {
        let _cwd = cwd_lock();
        let tmp = Tmp::new(tag);
        let t = &tmp.0;
        fs::create_dir_all(t.join("root")).unwrap();
        fs::write(t.join("root/f.jpg"), b"IN").unwrap();
        fs::create_dir_all(t.join("outside")).unwrap();
        fs::write(t.join("outside/o.jpg"), b"OUT").unwrap();
        let (live, hold) = (t.join("root/f.jpg"), t.join("hold-f.jpg"));
        let mut change = Some(change);
        let got = drive(&t.join("root"), move |point, name| {
            if point == Point::BeforeOpen && name.file_name() == Some(OsStr::new("f.jpg")) {
                if let Some(change) = change.take() {
                    // The original moves aside (so its inode is not reused),
                    // then `change` puts something else at `live`.
                    fs::rename(&live, &hold).unwrap();
                    change(&live, &hold);
                }
            }
        });
        // Labels are absolute: show them relative to the tree in failures.
        got.into_iter()
            .map(|(l, g)| (l.replace(&t.display().to_string(), ""), g))
            .collect()
    }

    /// AC3a: replaced by a symlink to an outside JPEG.
    #[cfg(unix)]
    #[test]
    fn a_file_swapped_for_a_symlink_before_open_is_symlink_not_followed() {
        let got = file_swap("swap-file-link", |live, hold| {
            // `hold` is `<tree>/hold-f.jpg`; the outside file is its sibling
            // directory's.
            let outside = hold.parent().unwrap().join("outside/o.jpg");
            std::os::unix::fs::symlink(outside, live).unwrap();
        });
        // With `O_NOFOLLOW` the open refuses the symlink; on a target without
        // the flag the open follows it and the identity check refuses the
        // outside file. No outside file is read either way.
        let want = if crate::read::O_NOFOLLOW != 0 {
            SYMLINK
        } else {
            CHANGED
        };
        assert_eq!(got, vec![("/root/f.jpg".to_string(), Got::Failed(want))]);
    }

    /// AC3b: replaced by a different regular file.
    #[cfg(unix)]
    #[test]
    fn a_file_replaced_before_open_is_reported_changed() {
        let got = file_swap("swap-file-other", |live, _| {
            fs::write(live, b"OTHER").unwrap();
        });
        assert_eq!(got, vec![("/root/f.jpg".to_string(), Got::Failed(CHANGED))]);
    }

    /// AC3c: replaced by a FIFO: no hang, and not a regular file.
    #[cfg(unix)]
    #[test]
    fn a_file_swapped_for_a_fifo_before_open_is_not_a_regular_file() {
        {
            let probe = Tmp::new("fifo-probe");
            if !crate::read::tests::mkfifo(&probe.0.join("p")) {
                println!("SKIP: mkfifo is not available");
                assert!(
                    std::env::var("DIAMOND_EXIF_REQUIRE_CLI_FS").as_deref() != Ok("1"),
                    "DIAMOND_EXIF_REQUIRE_CLI_FS=1 and mkfifo is unavailable"
                );
                return;
            }
        }
        let (tx, rx) = std::sync::mpsc::channel();
        // A blocked open leaks this thread; the test fails on the timeout.
        std::thread::spawn(move || {
            let got = file_swap("swap-file-fifo", |live, _| {
                assert!(crate::read::tests::mkfifo(live));
            });
            let _ = tx.send(got);
        });
        match rx.recv_timeout(std::time::Duration::from_secs(20)) {
            Ok(got) => assert_eq!(
                got,
                vec![("/root/f.jpg".to_string(), Got::Failed(NOT_REGULAR))]
            ),
            Err(_) => panic!("the walk hung on a FIFO swapped in before the open"),
        }
    }

    /// AC7: the working directory is the walker's while it runs, and the
    /// walker gives it back: at the end of a walk, and when it is dropped part
    /// of the way.
    #[test]
    fn the_working_directory_is_restored_after_a_full_and_a_partial_walk() {
        let _cwd = cwd_lock();
        let before = std::env::current_dir().unwrap();
        let tmp = Tmp::new("restore");
        let t = &tmp.0;
        fs::create_dir_all(t.join("root/sub")).unwrap();
        fs::create_dir_all(t.join("root/sub2")).unwrap();
        for f in ["root/sub/a", "root/sub/b", "root/sub2/c", "root/z"] {
            fs::write(t.join(f), b"x").unwrap();
        }
        let args = [t.join("root").into_os_string()];
        // Full: after the last candidate, while the walker is still alive.
        let mut walker = Walker::new(&args);
        assert_eq!(walker.by_ref().count(), 4);
        assert_eq!(std::env::current_dir().unwrap(), before, "at the end");
        drop(walker);
        assert_eq!(std::env::current_dir().unwrap(), before, "after the drop");
        // Partial: the walker is inside `root/sub` after its first candidate.
        let mut walker = Walker::new(&args);
        let first = walker.next().unwrap();
        assert!(first.path.ends_with("root/sub/a"), "{:?}", first.path);
        // Both sides canonicalized: Windows names the same directory by its
        // `\\?\` form and by an 8.3 short name (`RUNNER~1`), which differ as text.
        assert_eq!(
            fs::canonicalize(std::env::current_dir().unwrap()).unwrap(),
            fs::canonicalize(t.join("root/sub")).unwrap(),
            "the walker works inside the directory it lists"
        );
        drop(walker);
        assert_eq!(
            std::env::current_dir().unwrap(),
            before,
            "after a drop part-way"
        );
    }

    /// Item 1 (HANDOFF-123): a still tree whose label (the path from the
    /// starting directory) is under the platform's path limit, but whose
    /// absolute path (the starting directory joined to it) is over it, walked
    /// by a relative argument, is read in full: `origin/main` reads it. Returning
    /// to a level must not resolve the level's absolute path. Built and removed
    /// by relative steps only. A walker unit test (not `tests/cli.rs`) because
    /// the test must change the process working directory, which only the `CWD`
    /// lock makes safe.
    #[cfg(unix)]
    #[test]
    fn a_still_tree_whose_absolute_path_exceeds_the_path_limit_is_read_in_full() {
        // PATH_MAX counts the terminating NUL: Linux 4,096; macOS and the
        // BSDs 1,024. Names are at most 200 bytes (NAME_MAX is 255).
        #[cfg(target_os = "linux")]
        const LIMIT: usize = 4096;
        #[cfg(not(target_os = "linux"))]
        const LIMIT: usize = 1024;
        // The label of the second-deepest level is LIMIT - 12 bytes: under the
        // limit, with room for a file name and a last 1-byte directory, while
        // the absolute path (the temp directory, 12 bytes or more, joined to
        // it) is over it.
        let mut names: Vec<String> = Vec::new();
        let mut rest = LIMIT - 12 + 1; // each name takes its length and a separator
        while rest > 202 {
            names.push("n".repeat(200));
            rest -= 201;
        }
        names.push("m".repeat(rest - 1));
        names.push("s".to_string());

        struct Deep {
            before: PathBuf,
            root: PathBuf,
            names: Vec<String>,
        }
        impl Drop for Deep {
            fn drop(&mut self) {
                // Relative steps only: the full path is too long to resolve.
                if std::env::set_current_dir(&self.root).is_ok() {
                    let mut entered = 0;
                    for name in &self.names {
                        if std::env::set_current_dir(name).is_err() {
                            break;
                        }
                        entered += 1;
                    }
                    for name in self.names.iter().take(entered).rev() {
                        let _ = fs::remove_file("a");
                        let _ = fs::remove_file("z");
                        let _ = std::env::set_current_dir("..");
                        let _ = fs::remove_dir(name);
                    }
                }
                let _ = std::env::set_current_dir(&self.before);
            }
        }
        let _cwd = cwd_lock();
        let tmp = Tmp::new("long-path");
        let deep = Deep {
            before: std::env::current_dir().unwrap(),
            root: tmp.0.clone(),
            names,
        };
        assert!(deep.root.as_os_str().len() >= 12, "{:?}", deep.root);
        std::env::set_current_dir(&deep.root).unwrap();
        for name in &deep.names {
            fs::create_dir(name).unwrap();
            std::env::set_current_dir(name).unwrap();
            // `a` sorts before the subdirectory and `z` after it, so every
            // level is returned to with a name still to read.
            fs::write("a", b"x").unwrap();
            fs::write("z", b"x").unwrap();
        }
        std::env::set_current_dir(&deep.root).unwrap();
        let got = labels(&[OsString::from(&deep.names[0])]);
        // The relative paths of the deepest files are under the limit.
        let deepest = got
            .iter()
            .filter_map(|l| l.split(' ').next())
            .map(str::len)
            .max()
            .unwrap();
        assert!(deepest < LIMIT, "the tree is too deep: {deepest}");
        let bad: Vec<&String> = got.iter().filter(|l| !l.ends_with(" file")).collect();
        assert!(
            bad.is_empty(),
            "{} entries are not files; the first is {:?}",
            bad.len(),
            bad.first().and_then(|l| l.split(" failed:").nth(1))
        );
        assert_eq!(got.len(), 2 * deep.names.len());
    }

    /// Item 3 (HANDOFF-123): the starting directory was removed, so the walker
    /// cannot go back to it. A relative named path after a walk must not be
    /// resolved inside the walked tree: it is `not found`, as it is without a
    /// walk (an absolute name still works).
    #[cfg(unix)]
    #[test]
    fn a_relative_name_after_a_walk_is_not_found_when_the_starting_directory_is_gone() {
        struct Back(PathBuf);
        impl Drop for Back {
            fn drop(&mut self) {
                let _ = std::env::set_current_dir(&self.0);
            }
        }
        let _cwd = cwd_lock();
        let tmp = Tmp::new("no-home");
        let t = &tmp.0;
        fs::create_dir_all(t.join("start")).unwrap();
        fs::create_dir_all(t.join("walked")).unwrap();
        fs::write(t.join("walked/x.jpg"), b"x").unwrap();
        fs::write(t.join("walked/y.jpg"), b"x").unwrap();
        let _back = Back(std::env::current_dir().unwrap());
        std::env::set_current_dir(t.join("start")).unwrap();
        fs::remove_dir(t.join("start")).unwrap();
        if std::env::current_dir().is_ok() {
            println!("SKIP: this platform still names a removed working directory");
            assert!(
                std::env::var("DIAMOND_EXIF_REQUIRE_CLI_FS").as_deref() != Ok("1"),
                "DIAMOND_EXIF_REQUIRE_CLI_FS=1 and the working directory cannot be removed"
            );
            return;
        }
        let walked = t.join("walked");
        let got = labels(&[walked.clone().into_os_string(), OsString::from("x.jpg")]);
        let w = walked.display();
        assert_eq!(
            got,
            vec![
                format!("{w}/x.jpg file"),
                format!("{w}/y.jpg file"),
                "x.jpg failed:not found".to_string(),
            ]
        );
    }

    /// Item 1 (HANDOFF-125): the starting directory is removed during the
    /// walk, so the walker cannot go back to it. A relative named path after
    /// the walk must not be resolved inside the walked tree: it is `not found`
    /// (as `origin/main` reports), and the file of that name in the tree is not
    /// read. No timing: the hook removes the directory at a fixed point.
    #[cfg(unix)]
    #[test]
    fn a_relative_name_after_a_walk_is_not_found_when_the_starting_directory_goes_during_it() {
        struct Back(PathBuf);
        impl Drop for Back {
            fn drop(&mut self) {
                let _ = std::env::set_current_dir(&self.0);
            }
        }
        let _cwd = cwd_lock();
        let tmp = Tmp::new("home-goes");
        let t = &tmp.0;
        fs::create_dir_all(t.join("start")).unwrap();
        fs::create_dir_all(t.join("walked")).unwrap();
        fs::write(t.join("walked/x.jpg"), b"x").unwrap();
        let _back = Back(std::env::current_dir().unwrap());
        std::env::set_current_dir(t.join("start")).unwrap();
        let walked = t.join("walked");
        let args = [walked.clone().into_os_string(), OsString::from("x.jpg")];
        let mut walker = Walker::new(&args);
        let start = t.join("start");
        let mut gone = false;
        walker.hook = Some(Box::new(move |point, _| {
            if point == Point::BeforeList && !gone {
                gone = true;
                fs::remove_dir(&start).unwrap();
            }
        }));
        let got: Vec<String> = walker
            .map(|c| {
                let tag = match c.item {
                    Item::File(_) => "file".to_string(),
                    Item::Failed(f) => format!("failed:{}", f.detail),
                };
                format!("{} {tag}", c.path.display())
            })
            .collect();
        assert_eq!(
            got,
            vec![
                format!("{}/x.jpg file", walked.display()),
                "x.jpg failed:not found".to_string(),
            ]
        );
    }

    /// Item 2 (HANDOFF-125): the starting directory cannot be searched (mode
    /// 000). A relative named path after a walk is `permission denied`, the
    /// error `origin/main` gives for it, and not `not found`. On macOS
    /// `current_dir()` fails with EACCES; on Linux it succeeds and the walker's
    /// return to the directory fails with EACCES: the detail is the same.
    #[cfg(unix)]
    #[test]
    fn a_relative_name_after_a_walk_is_permission_denied_when_the_starting_directory_cannot_be_searched(
    ) {
        use std::os::unix::fs::PermissionsExt;
        struct Restore(PathBuf, PathBuf);
        impl Drop for Restore {
            fn drop(&mut self) {
                let _ = fs::set_permissions(&self.1, fs::Permissions::from_mode(0o755));
                let _ = std::env::set_current_dir(&self.0);
            }
        }
        let _cwd = cwd_lock();
        let tmp = Tmp::new("home-eacces");
        let t = &tmp.0;
        fs::create_dir_all(t.join("start")).unwrap();
        fs::create_dir_all(t.join("walked")).unwrap();
        fs::write(t.join("walked/x.jpg"), b"x").unwrap();
        let _restore = Restore(std::env::current_dir().unwrap(), t.join("start"));
        std::env::set_current_dir(t.join("start")).unwrap();
        fs::set_permissions(t.join("start"), fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read_dir(".").is_ok() {
            println!("SKIP: the mode is bypassed (running as root)");
            assert!(
                std::env::var("DIAMOND_EXIF_REQUIRE_CLI_FS").as_deref() != Ok("1"),
                "DIAMOND_EXIF_REQUIRE_CLI_FS=1 and a mode 000 directory can be searched"
            );
            return;
        }
        let walked = t.join("walked");
        let got = labels(&[walked.clone().into_os_string(), OsString::from("x.jpg")]);
        assert_eq!(
            got,
            vec![
                format!("{}/x.jpg file", walked.display()),
                "x.jpg failed:permission denied".to_string(),
            ]
        );
    }

    /// Item 1 (HANDOFF-126): the starting directory is swapped for a symlink
    /// to another directory during the walk. The walker can go back to the
    /// path, but it is not the directory it started in: a relative named path
    /// after the walk is `changed during the scan`, and the file of that name
    /// in the other directory is not read. No timing: the hook swaps the
    /// directory at a fixed point.
    #[cfg(unix)]
    #[test]
    fn a_relative_name_after_a_walk_is_changed_when_the_starting_directory_is_swapped() {
        struct Back(PathBuf);
        impl Drop for Back {
            fn drop(&mut self) {
                let _ = std::env::set_current_dir(&self.0);
            }
        }
        let _cwd = cwd_lock();
        let tmp = Tmp::new("home-swapped");
        let t = &tmp.0;
        fs::create_dir_all(t.join("start")).unwrap();
        fs::create_dir_all(t.join("big")).unwrap();
        fs::create_dir_all(t.join("outside")).unwrap();
        fs::write(t.join("big/x.jpg"), b"x").unwrap();
        // Only the other directory holds an `x.jpg`: reading it is visible.
        fs::write(t.join("outside/x.jpg"), b"outside").unwrap();
        let _back = Back(std::env::current_dir().unwrap());
        std::env::set_current_dir(t.join("start")).unwrap();
        let big = t.join("big");
        let args = [big.clone().into_os_string(), OsString::from("x.jpg")];
        let mut walker = Walker::new(&args);
        let start = t.join("start");
        let (aside, outside) = (t.join("start-aside"), t.join("outside"));
        let start_hook = start.clone();
        let mut swapped = false;
        walker.hook = Some(Box::new(move |point, _| {
            if point == Point::BeforeList && !swapped {
                swapped = true;
                swap_for_symlink(&start_hook, &aside, &outside);
            }
        }));
        let got: Vec<(String, Got)> = walker
            .map(|c| {
                let got = match c.item {
                    Item::File(mut f) => {
                        let mut bytes = Vec::new();
                        let _ = f.read_to_end(&mut bytes);
                        Got::File(bytes)
                    }
                    Item::Failed(f) => Got::Failed(f.detail),
                };
                (c.path.display().to_string(), got)
            })
            .collect();
        // Restore before asserting, so a failure leaves the tree tidy.
        std::env::set_current_dir(&_back.0).unwrap();
        fs::remove_file(t.join("start")).unwrap();
        assert_eq!(
            got,
            vec![
                (format!("{}/x.jpg", big.display()), Got::File(b"x".to_vec())),
                ("x.jpg".to_string(), Got::Failed(CHANGED)),
            ]
        );
    }

    /// HANDOFF-128 item 1: before any walk the walker has not changed
    /// directory, so there is nothing to go back to. The starting directory
    /// swapped for a symlink between two named files must not move the walker
    /// into the other directory: the second relative name is read from the
    /// directory the run started in (now renamed aside), as `origin/main`
    /// does, and the other directory's file of that name is not read.
    #[cfg(unix)]
    #[test]
    fn a_relative_name_before_any_walk_is_read_from_the_starting_directory_after_a_swap() {
        struct Back(PathBuf);
        impl Drop for Back {
            fn drop(&mut self) {
                let _ = std::env::set_current_dir(&self.0);
            }
        }
        let _cwd = cwd_lock();
        let tmp = Tmp::new("home-swapped-before-walk");
        let t = &tmp.0;
        fs::create_dir_all(t.join("start")).unwrap();
        fs::create_dir_all(t.join("outside")).unwrap();
        fs::write(t.join("start/a.jpg"), b"a").unwrap();
        fs::write(t.join("start/x.jpg"), b"start").unwrap();
        fs::write(t.join("outside/x.jpg"), b"outside").unwrap();
        let _back = Back(std::env::current_dir().unwrap());
        std::env::set_current_dir(t.join("start")).unwrap();
        let args = [OsString::from("a.jpg"), OsString::from("x.jpg")];
        let mut walker = Walker::new(&args);
        let read = |c: Option<Candidate>| -> (String, Got) {
            let c = c.unwrap();
            let got = match c.item {
                Item::File(mut f) => {
                    let mut bytes = Vec::new();
                    let _ = f.read_to_end(&mut bytes);
                    Got::File(bytes)
                }
                Item::Failed(f) => Got::Failed(f.detail),
            };
            (c.path.display().to_string(), got)
        };
        let first = read(walker.next());
        swap_for_symlink(&t.join("start"), &t.join("start-aside"), &t.join("outside"));
        let second = read(walker.next());
        drop(walker);
        // Restore before asserting, so a failure leaves the tree tidy.
        std::env::set_current_dir(&_back.0).unwrap();
        fs::remove_file(t.join("start")).unwrap();
        assert_eq!(first, ("a.jpg".to_string(), Got::File(b"a".to_vec())));
        assert_eq!(second, ("x.jpg".to_string(), Got::File(b"start".to_vec())));
    }
}
