//! Opening and reading one file (DEC-011 part 3 and 4). With `walk.rs`, the
//! only `std::fs` code of the binary.
//!
//! The walker opens every file (`open_entry` for an entry found in a walk,
//! `open_named` for a path named on the command line) and hands the open handle
//! to `read_open`; nothing here opens a path a second time.
//!
//! Sniff first: the first 12 bytes are read and sniffed with the library's
//! `sniff`. A container the library does not read is answered from those bytes
//! alone and the rest of the file is never read. A TIFF, a JPEG, a PNG or a
//! WebP or HEIC is read whole, bounded by `--max-size`.
//!
//! Every failure text is one of the closed list below, chosen by
//! `io::ErrorKind` or by the condition, never from the operating system's own
//! message (it varies by host and can quote a path).

use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read};
use std::path::Path;

use exif_core::audit::{sniff, Sniffed};
use exif_core::report::FailReason;

/// The closed list of `detail` texts of a `failed` entry (DEC-011 part 4).
pub const NOT_FOUND: &str = "not found";
pub const PERMISSION_DENIED: &str = "permission denied";
pub const TOO_LARGE: &str = "larger than --max-size";
pub const NOT_REGULAR: &str = "not a regular file";
pub const SYMLINK: &str = "symlink not followed";
pub const DEPTH: &str = "directory depth limit";
pub const READ_ERROR: &str = "read error";
pub const IO_ERROR: &str = "i/o error";
pub const CHANGED: &str = "changed during the scan";

/// All of them, for the tests that pin the list.
#[cfg(test)]
pub const CLOSED_LIST: [&str; 9] = [
    NOT_FOUND,
    PERMISSION_DENIED,
    TOO_LARGE,
    NOT_REGULAR,
    SYMLINK,
    DEPTH,
    READ_ERROR,
    IO_ERROR,
    CHANGED,
];

/// Bytes sniffed before anything else is read (the longest magic is 12).
const HEAD_LEN: u64 = 12;

/// Why a file has no audit: a reason and one text of the closed list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Failure {
    pub reason: FailReason,
    pub detail: &'static str,
}

impl Failure {
    pub const fn new(reason: FailReason, detail: &'static str) -> Failure {
        Failure { reason, detail }
    }
}

/// What reading a regular file gave.
#[derive(Debug)]
pub enum Loaded {
    /// A TIFF, a JPEG, a PNG, a WebP or a HEIC, whole: audit it.
    Whole(Vec<u8>),
    /// A container the library does not read (or an empty or unknown file):
    /// the first bytes only; `audit` of them is the `unsupported` entry.
    Head(Vec<u8>),
    /// No audit.
    Failed(Failure),
}

/// The failure for an I/O error, by kind alone. `reading` is true once the
/// file is open and a `read` failed (`read error`); otherwise the unrecognised
/// kinds are `i/o error`.
pub fn io_failure(kind: ErrorKind, reading: bool) -> Failure {
    let detail = match kind {
        ErrorKind::NotFound => NOT_FOUND,
        ErrorKind::PermissionDenied => PERMISSION_DENIED,
        _ if reading => READ_ERROR,
        _ => IO_ERROR,
    };
    Failure::new(FailReason::Unreadable, detail)
}

/// `O_NONBLOCK`, typed per target because the standard library does not export
/// it and a `libc` dependency is not allowed. It makes `open(2)` of a FIFO for
/// reading return at once instead of waiting for a writer, so a FIFO swapped in
/// between the walk's check and the open cannot hang the run (the open handle's
/// `is_file` re-check then reports it). It does nothing to a regular file.
/// Linux: 0o4000 on x86, ARM and RISC-V (MIPS, SPARC and Alpha differ, so they
/// get no flag). macOS and the BSDs: 0x4.
#[cfg(all(
    target_os = "linux",
    any(
        target_arch = "x86",
        target_arch = "x86_64",
        target_arch = "arm",
        target_arch = "aarch64",
        target_arch = "riscv64"
    )
))]
const O_NONBLOCK: i32 = 0o4000;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const O_NONBLOCK: i32 = 0x4;
/// Any other target: no flag (a swapped-in FIFO could block there).
#[cfg(not(any(
    all(
        target_os = "linux",
        any(
            target_arch = "x86",
            target_arch = "x86_64",
            target_arch = "arm",
            target_arch = "aarch64",
            target_arch = "riscv64"
        )
    ),
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
)))]
// Only the Unix open path uses it, so a non-Unix target (Windows) has no constant.
#[cfg(unix)]
const O_NONBLOCK: i32 = 0;

/// `O_NOFOLLOW`, typed per target for the same reason as `O_NONBLOCK`. It makes
/// `open(2)` fail on a final symlink instead of following it, so an entry that
/// became a symlink between the walk's check and the open is never read through
/// it. macOS and the BSDs: 0x100. Linux: 0o400000 on x86 and RISC-V,
/// 0o100000 on ARM and AArch64.
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
pub(crate) const O_NOFOLLOW: i32 = 0x100;
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86", target_arch = "x86_64", target_arch = "riscv64")
))]
pub(crate) const O_NOFOLLOW: i32 = 0o400000;
#[cfg(all(target_os = "linux", any(target_arch = "arm", target_arch = "aarch64")))]
pub(crate) const O_NOFOLLOW: i32 = 0o100000;
/// Any other target: no flag (the walk's identity check alone then refuses a
/// swapped symlink).
#[cfg(not(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly",
    all(
        target_os = "linux",
        any(
            target_arch = "x86",
            target_arch = "x86_64",
            target_arch = "riscv64",
            target_arch = "arm",
            target_arch = "aarch64"
        )
    )
)))]
pub(crate) const O_NOFOLLOW: i32 = 0;

/// Open for reading without ever blocking on a FIFO. `extra` is more flags.
fn open_with(path: &Path, extra: i32) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(O_NONBLOCK | extra);
    }
    #[cfg(not(unix))]
    let _ = extra;
    options.open(path)
}

/// Open an entry found in a walk, by its name relative to the working
/// directory, never following a final symlink.
pub fn open_entry(name: &Path) -> std::io::Result<File> {
    open_with(name, O_NOFOLLOW)
}

/// Open a path named on the command line: followed.
pub fn open_named(path: &Path) -> std::io::Result<File> {
    open_with(path, 0)
}

/// Read an open file the walk found to be a regular file (or a named path
/// that is one). The regular-file check is repeated on the open handle: a path
/// can change between the check and the open.
pub fn read_open(mut file: File, max_size: u64) -> Loaded {
    let len = match file.metadata() {
        Ok(m) if m.is_file() => m.len(),
        Ok(_) => return Loaded::Failed(Failure::new(FailReason::NotRegularFile, NOT_REGULAR)),
        Err(e) => return Loaded::Failed(io_failure(e.kind(), false)),
    };
    let mut head: Vec<u8> = Vec::new();
    if let Err(e) = (&mut file).take(HEAD_LEN).read_to_end(&mut head) {
        return Loaded::Failed(io_failure(e.kind(), true));
    }
    if !matches!(
        sniff(&head),
        Sniffed::Tiff | Sniffed::Jpeg | Sniffed::Png | Sniffed::Webp | Sniffed::Heic
    ) {
        return Loaded::Head(head);
    }
    // A file longer than the cap is rejected from its length without reading
    // it; the bounded read below is the guard for a file that lies about it.
    if len > max_size {
        return Loaded::Failed(Failure::new(FailReason::TooLarge, TOO_LARGE));
    }
    let have = u64::try_from(head.len()).unwrap_or(HEAD_LEN);
    // One byte more than the cap is enough to know the file is too large.
    let room = max_size.saturating_add(1).saturating_sub(have);
    let expected = len.min(max_size).saturating_sub(have);
    let reserve = usize::try_from(expected).unwrap_or(usize::MAX);
    if head.try_reserve_exact(reserve).is_err() {
        return Loaded::Failed(Failure::new(FailReason::Unreadable, READ_ERROR));
    }
    if let Err(e) = (&mut file).take(room).read_to_end(&mut head) {
        return Loaded::Failed(io_failure(e.kind(), true));
    }
    if u64::try_from(head.len()).map_or(true, |n| n > max_size) {
        return Loaded::Failed(Failure::new(FailReason::TooLarge, TOO_LARGE));
    }
    Loaded::Whole(head)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects
)]
pub(crate) mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::{Mutex, MutexGuard};

    /// The process working directory is global, and the walker owns it while it
    /// runs: every in-process test that constructs a `Walker` (or relies on the
    /// working directory) holds this lock. A poisoned lock is still a lock.
    static CWD: Mutex<()> = Mutex::new(());

    pub(crate) fn cwd_lock() -> MutexGuard<'static, ()> {
        CWD.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// What the walk does for a named path, minus the walk: open it (followed)
    /// and read the handle.
    pub(crate) fn read_path(path: &Path, max_size: u64) -> Loaded {
        match open_named(path) {
            Ok(f) => read_open(f, max_size),
            Err(e) => Loaded::Failed(io_failure(e.kind(), false)),
        }
    }

    /// A unique temp directory, removed on drop (also when a test fails).
    pub(crate) struct Tmp(pub PathBuf);

    impl Tmp {
        pub(crate) fn new(tag: &str) -> Tmp {
            use std::sync::atomic::{AtomicU32, Ordering};
            static N: AtomicU32 = AtomicU32::new(0);
            let p = std::env::temp_dir().join(format!(
                "exif-audit-unit-{}-{}-{tag}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&p).unwrap();
            Tmp(p)
        }
    }

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn failure_texts_are_the_closed_list_and_never_the_os_message() {
        // Every kind maps into the closed list, in both phases.
        let kinds = [
            ErrorKind::NotFound,
            ErrorKind::PermissionDenied,
            ErrorKind::ConnectionRefused,
            ErrorKind::AlreadyExists,
            ErrorKind::InvalidInput,
            ErrorKind::InvalidData,
            ErrorKind::TimedOut,
            ErrorKind::UnexpectedEof,
            ErrorKind::Interrupted,
            ErrorKind::OutOfMemory,
            ErrorKind::Unsupported,
            ErrorKind::Other,
        ];
        for kind in kinds {
            for reading in [false, true] {
                let f = io_failure(kind, reading);
                assert!(CLOSED_LIST.contains(&f.detail), "{kind:?}: {}", f.detail);
                assert_eq!(f.reason, FailReason::Unreadable);
            }
        }
        // The pinned cells.
        assert_eq!(io_failure(ErrorKind::NotFound, false).detail, "not found");
        assert_eq!(io_failure(ErrorKind::NotFound, true).detail, "not found");
        assert_eq!(
            io_failure(ErrorKind::PermissionDenied, false).detail,
            "permission denied"
        );
        assert_eq!(io_failure(ErrorKind::Other, false).detail, "i/o error");
        assert_eq!(io_failure(ErrorKind::Other, true).detail, "read error");
        assert_eq!(
            io_failure(ErrorKind::InvalidData, true).detail,
            "read error"
        );
        // The list itself, typed from DEC-011 part 4 and its 2026-12-04
        // amendment (nine texts), all ASCII.
        let typed = [
            "not found",
            "permission denied",
            "larger than --max-size",
            "not a regular file",
            "symlink not followed",
            "directory depth limit",
            "read error",
            "i/o error",
            "changed during the scan",
        ];
        assert_eq!(CLOSED_LIST.as_slice(), typed.as_slice());
        assert!(CLOSED_LIST.iter().all(|t| t.is_ascii()));
        // A real error: the text is the list's, not the OS message (which for
        // a missing file reads "No such file or directory (os error 2)" and
        // quotes nothing, but differs by host).
        let tmp = Tmp::new("texts");
        let missing = tmp.0.join("a-name-that-must-not-leak");
        let os_message = File::open(&missing).unwrap_err().to_string();
        match read_path(&missing, 100) {
            Loaded::Failed(f) => {
                assert_eq!(f.detail, "not found");
                assert_ne!(f.detail, os_message);
                assert!(!f.detail.contains("os error"));
            }
            other => panic!("{other:?}"),
        }
        // A directory opened as a file: not a regular file (unix opens it).
        match read_path(&tmp.0, 100) {
            Loaded::Failed(f) => {
                assert!(CLOSED_LIST.contains(&f.detail), "{}", f.detail);
                assert!(!f.detail.contains("os error"));
            }
            other => panic!("{other:?}"),
        }
    }

    #[cfg(unix)]
    pub(crate) fn mkfifo(path: &std::path::Path) -> bool {
        std::process::Command::new("mkfifo")
            .arg(path)
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    /// DEC-011: a special file is never opened for a blocking read. The walk
    /// checks first, but a path can change between the check and the open, so
    /// the read path itself must return promptly on a FIFO (F1 of the SPEC-016
    /// verify). Called directly, bypassing the walk's check, under a hard limit.
    #[cfg(unix)]
    #[test]
    fn open_of_a_fifo_returns_promptly_with_not_a_regular_file() {
        let tmp = Tmp::new("fifo");
        let fifo = tmp.0.join("pipe.jpg");
        if !mkfifo(&fifo) {
            println!("SKIP: mkfifo is not available");
            assert!(
                std::env::var("DIAMOND_EXIF_REQUIRE_CLI_FS").as_deref() != Ok("1"),
                "DIAMOND_EXIF_REQUIRE_CLI_FS=1 and mkfifo is unavailable"
            );
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        // A blocked open leaks this thread; the test fails on the timeout.
        std::thread::spawn(move || {
            let _ = tx.send(read_path(&fifo, 1000));
        });
        match rx.recv_timeout(std::time::Duration::from_secs(10)) {
            Ok(Loaded::Failed(f)) => {
                assert_eq!(f.reason, FailReason::NotRegularFile);
                assert_eq!(f.detail, "not a regular file");
            }
            Ok(other) => panic!("{other:?}"),
            Err(_) => panic!("the open blocked on a FIFO for 10 s: the open must not block"),
        }
    }

    fn jpeg_of(len: usize) -> Vec<u8> {
        let mut v = vec![0xFF, 0xD8];
        v.resize(len, 0x41);
        v
    }

    #[test]
    fn sniff_first_and_size_cap_are_exact() {
        let tmp = Tmp::new("read");
        let p = |n: &str| tmp.0.join(n);
        // Exactly the cap: read. One more: too large.
        fs::write(p("at-cap.jpg"), jpeg_of(100)).unwrap();
        fs::write(p("over-cap.jpg"), jpeg_of(101)).unwrap();
        assert!(matches!(read_path(&p("at-cap.jpg"), 100), Loaded::Whole(v) if v.len() == 100));
        assert!(matches!(
            read_path(&p("over-cap.jpg"), 100),
            Loaded::Failed(Failure {
                reason: FailReason::TooLarge,
                detail: "larger than --max-size"
            })
        ));
        // A cap smaller than the head: a 5-byte JPEG at cap 4 is too large, at 5 read.
        fs::write(p("five.jpg"), jpeg_of(5)).unwrap();
        assert!(matches!(read_path(&p("five.jpg"), 5), Loaded::Whole(v) if v.len() == 5));
        assert!(
            matches!(read_path(&p("five.jpg"), 4), Loaded::Failed(f) if f.reason == FailReason::TooLarge)
        );
        // A non-image larger than the cap is answered from its head.
        let mut big = b"GIF89a\x00\x00".to_vec();
        big.resize(10_000, 0);
        fs::write(p("big.png"), &big).unwrap();
        match read_path(&p("big.png"), 100) {
            Loaded::Head(h) => assert_eq!(h.len(), 12),
            other => panic!("{other:?}"),
        }
        // Empty and short files.
        fs::write(p("empty"), b"").unwrap();
        assert!(matches!(read_path(&p("empty"), 100), Loaded::Head(h) if h.is_empty()));
        fs::write(p("short"), b"abc").unwrap();
        assert!(matches!(read_path(&p("short"), 100), Loaded::Head(h) if h == b"abc"));
        // A TIFF is read whole.
        let tiff = b"II*\x00\x08\x00\x00\x00\x00\x00\x00\x00\x00".to_vec();
        fs::write(p("t.tif"), &tiff).unwrap();
        assert!(matches!(read_path(&p("t.tif"), 100), Loaded::Whole(v) if v == tiff));
    }

    // ── O_NOFOLLOW (SPEC-047, AC4) ───────────────────────────────────────────

    /// A symlink to a regular file is refused and a regular file is opened.
    #[cfg(all(
        unix,
        any(
            target_os = "macos",
            target_os = "ios",
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd",
            target_os = "dragonfly",
            all(
                target_os = "linux",
                any(
                    target_arch = "x86",
                    target_arch = "x86_64",
                    target_arch = "arm",
                    target_arch = "aarch64",
                    target_arch = "riscv64"
                )
            )
        )
    ))]
    #[test]
    fn open_entry_refuses_a_symlink_and_opens_a_file() {
        use std::os::unix::fs::symlink;
        let tmp = Tmp::new("nofollow");
        fs::write(tmp.0.join("real"), b"x").unwrap();
        symlink(tmp.0.join("real"), tmp.0.join("link")).unwrap();
        // Absolute paths: no working directory is involved.
        assert!(open_entry(&tmp.0.join("real")).is_ok());
        assert!(
            open_entry(&tmp.0.join("link")).is_err(),
            "O_NOFOLLOW must refuse a symlink to a regular file"
        );
        // A named path is followed.
        assert!(open_named(&tmp.0.join("link")).is_ok());
    }

    /// The constants themselves, per target: a wrong value could still make a
    /// symlink fail to open (as an unknown flag) or succeed.
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    #[test]
    fn o_nofollow_is_0x100_on_macos_and_the_bsds() {
        assert_eq!(O_NOFOLLOW, 0x100);
    }

    #[cfg(all(
        target_os = "linux",
        any(target_arch = "x86", target_arch = "x86_64", target_arch = "riscv64")
    ))]
    #[test]
    fn o_nofollow_is_0o400000_on_linux_x86_and_riscv64() {
        assert_eq!(O_NOFOLLOW, 0o400000);
    }

    #[cfg(all(target_os = "linux", any(target_arch = "arm", target_arch = "aarch64")))]
    #[test]
    fn o_nofollow_is_0o100000_on_linux_arm_and_aarch64() {
        assert_eq!(O_NOFOLLOW, 0o100000);
    }
}
