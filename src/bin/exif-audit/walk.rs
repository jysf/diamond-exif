//! The walk (DEC-011 part 3): the `PATH` arguments become a lazy, ordered
//! sequence of candidates. With `read.rs`, the only `std::fs` code of the
//! binary.
//!
//! * Arguments are processed in the order given; a path named twice appears
//!   twice. A named path is followed (`metadata`), so a named symlink to a file
//!   or a directory works.
//! * A directory is walked depth-first, entries sorted by name (the platform's
//!   `OsString` order), hidden entries included, at most [`MAX_DEPTH`] levels
//!   below its argument.
//! * An entry found in a walk is looked at with `symlink_metadata`: a symlink
//!   is reported, never followed; a FIFO, socket or device is reported, never
//!   opened; nothing is skipped silently.
//! * Labels are the argument as written joined with the names below it, never
//!   canonicalised.

use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::path::{Path, PathBuf};

use exif_core::report::FailReason;

use crate::read::{io_failure, open_entry, open_named, Failure, DEPTH, NOT_REGULAR, SYMLINK};

/// Directories deeper than this below their argument are reported, not entered.
pub const MAX_DEPTH: usize = 64;

/// What a candidate is.
#[derive(Debug)]
pub enum Item {
    /// A regular file to read, open.
    File(File),
    /// Reported as `failed`; never opened.
    Failed(Failure),
}

/// One path to report on.
#[derive(Debug)]
pub struct Candidate {
    /// The label and the path to open: the same value.
    pub path: PathBuf,
    pub item: Item,
}

struct Level {
    dir: PathBuf,
    names: std::vec::IntoIter<OsString>,
    depth: usize,
}

/// The named points of a walk at which a test may change the tree.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// The lazy walk over the arguments.
pub struct Walker<'a> {
    args: std::slice::Iter<'a, OsString>,
    stack: Vec<Level>,
    #[cfg(test)]
    pub hook: Option<Box<dyn FnMut(Point, &Path)>>,
}

impl<'a> Walker<'a> {
    pub fn new(paths: &'a [OsString]) -> Walker<'a> {
        Walker {
            args: paths.iter(),
            stack: Vec::new(),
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

    /// List `dir` and make it the top level. Returns the candidate that
    /// reports a listing that failed (wholly or partly).
    fn enter(&mut self, dir: PathBuf, depth: usize) -> Option<Candidate> {
        let mut names: Vec<OsString> = Vec::new();
        let mut failure: Option<Failure> = None;
        #[cfg(test)]
        self.fire(Point::BeforeList, &dir.clone());
        match fs::read_dir(&dir) {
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
            path: dir.clone(),
            item: Item::Failed(f),
        });
        self.stack.push(Level {
            dir,
            names: names.into_iter(),
            depth,
        });
        reported
    }

    /// An entry found while walking a directory at `parent_depth`.
    fn found(&mut self, path: PathBuf, parent_depth: usize) -> Option<Candidate> {
        let failed = |path: PathBuf, f: Failure| {
            Some(Candidate {
                path,
                item: Item::Failed(f),
            })
        };
        let meta = match fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(e) => return failed(path, io_failure(e.kind(), false)),
        };
        let ft = meta.file_type();
        if ft.is_symlink() {
            failed(path, Failure::new(FailReason::NotRegularFile, SYMLINK))
        } else if ft.is_dir() {
            let depth = parent_depth.saturating_add(1);
            if depth > MAX_DEPTH {
                failed(path, Failure::new(FailReason::Other, DEPTH))
            } else {
                #[cfg(test)]
                self.fire(Point::BeforeEnter, &path.clone());
                self.enter(path, depth)
            }
        } else if ft.is_file() {
            #[cfg(test)]
            self.fire(Point::BeforeOpen, &path.clone());
            match open_entry(&path) {
                Ok(f) => Some(Candidate {
                    path,
                    item: Item::File(f),
                }),
                Err(e) => failed(path, io_failure(e.kind(), false)),
            }
        } else {
            failed(path, Failure::new(FailReason::NotRegularFile, NOT_REGULAR))
        }
    }

    /// A path named on the command line: followed.
    fn named(&mut self, arg: &OsStr) -> Option<Candidate> {
        let path = Path::new(arg).to_path_buf();
        let meta = match fs::metadata(&path) {
            Ok(m) => m,
            Err(e) => {
                return Some(Candidate {
                    path,
                    item: Item::Failed(io_failure(e.kind(), false)),
                })
            }
        };
        if meta.is_dir() {
            self.enter(path, 0)
        } else if meta.is_file() {
            match open_named(&path) {
                Ok(f) => Some(Candidate {
                    path,
                    item: Item::File(f),
                }),
                Err(e) => Some(Candidate {
                    path,
                    item: Item::Failed(io_failure(e.kind(), false)),
                }),
            }
        } else {
            Some(Candidate {
                path,
                item: Item::Failed(Failure::new(FailReason::NotRegularFile, NOT_REGULAR)),
            })
        }
    }
}

impl Iterator for Walker<'_> {
    type Item = Candidate;

    fn next(&mut self) -> Option<Candidate> {
        loop {
            let step = match self.stack.last_mut() {
                Some(level) => match level.names.next() {
                    Some(name) => Some((level.dir.join(name), level.depth)),
                    None => {
                        self.stack.pop();
                        continue;
                    }
                },
                None => None,
            };
            let produced = match step {
                Some((path, depth)) => self.found(path, depth),
                None => {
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
        let r = root.display().to_string();
        let got = labels(&[root.as_os_str().to_owned()]);
        // Bytewise name order: ".hidden" < "Z" < "a" < "b" < "m" < "z-empty";
        // a directory is expanded in place; hidden entries are scanned.
        let want: Vec<String> = [".hidden", "Z", "a", "b", "m/sub/p", "m/sub/q", "m/x", "m/y"]
            .iter()
            .map(|n| format!("{r}/{n} file"))
            .collect();
        assert_eq!(got, want);
        // Arguments keep their order, and a path named twice appears twice.
        let a = root.join("b").into_os_string();
        let b = root.join("a").into_os_string();
        let got = labels(&[a.clone(), b.clone(), a.clone()]);
        assert_eq!(
            got,
            vec![
                format!("{r}/b file"),
                format!("{r}/a file"),
                format!("{r}/b file")
            ]
        );
        // A missing argument is a failed candidate and the next one still runs.
        let missing = root.join("nope").into_os_string();
        let got = labels(&[missing, b]);
        assert_eq!(
            got,
            vec![format!("{r}/nope failed:not found"), format!("{r}/a file")]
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
        assert!(
            got[0].ends_with("/d failed:directory depth limit"),
            "{got:?}"
        );
        assert!(got[1].ends_with("/d/f file"), "{got:?}");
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

    /// AC2b: the level above swapped while the walker is inside a child.
    #[cfg(unix)]
    #[test]
    fn a_level_swapped_while_in_a_child_is_reported_changed_and_not_read() {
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
        // `deep` was read from the real directory; `sub` is reported and its
        // remaining name (`zz`) is neither read nor listed.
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
        // The file is the in-tree one. Returning to `a` afterwards finds the
        // symlink, and `a` is reported (the rule of AC2b).
        assert_eq!(
            got,
            vec![
                (label(t, "root/a/b/f.jpg"), Got::File(b"IN".to_vec())),
                (label(t, "root/a"), Got::Failed(CHANGED)),
            ]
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
        assert_eq!(got, vec![("/root/f.jpg".to_string(), Got::Failed(SYMLINK))]);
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
        assert_eq!(
            std::env::current_dir().unwrap(),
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
}
