//! SPEC-016: the real `exif-audit` binary, driven as a process (DEC-011).
//!
//! Every test builds its own temporary tree (`std` only) and runs the binary
//! with a relative path from inside it, so labels are what was typed and no
//! absolute path can appear. Expected report bytes come from the library's
//! `render`, over entries built in the test. A filesystem feature the host
//! lacks is a loud `SKIP: <reason>`; `DIAMOND_EXIF_REQUIRE_CLI_FS=1` turns it
//! into a failure (macOS may skip the invalid-UTF-8 file name only).
//!
//! Anything that could hang (a FIFO, a symlink loop) runs under the runner's
//! hard time limit, which kills the child and fails the test.

#[path = "support/cli_tree.rs"]
mod cli_tree;
#[path = "support/oracle_heic.rs"]
mod oracle_heic;
#[path = "support/oracle_png.rs"]
mod oracle_png;
#[path = "support/oracle_tiff.rs"]
mod oracle_tiff;
#[path = "support/png_shapes.rs"]
mod png_shapes;
#[path = "support/real_shapes.rs"]
mod real_shapes;
#[path = "support/report_inputs.rs"]
mod report_inputs;
#[path = "support/webp_shapes.rs"]
mod webp_shapes;

include!("../fuzz/shared/render_check.rs");

use std::fs;
use std::path::Path;
use std::time::Duration;

use cli_tree::{skip, Cmd, Out, Tree};
use exif_core::audit::audit;
use exif_core::report::{render, FailReason, FileEntry, FileResult, Format, RenderOptions};
use exif_core::StripPolicy;
use render_check::{naive_safe_text, parse_csv, parse_json, J};

// ── inputs ──────────────────────────────────────────────────────────────────

fn house() -> Vec<u8> {
    report_inputs::full_house_jpeg()
}

/// A stand-in for an unsupported container. It was a PNG signature until PNG
/// became audited (SPEC-032, DEC-020); a GIF stays unsupported. Part B adds
/// real PNG and WebP cases beside it.
fn png() -> Vec<u8> {
    let mut v = b"GIF89a".to_vec();
    v.extend_from_slice(&[0; 10]);
    v
}

/// Timestamps only (low).
fn low_only() -> Vec<u8> {
    report_inputs::tiff_with_payloads(&[(0x0132, 2, b"2024:01:01 00:00:00\0")])
}

/// Artist only (medium).
fn medium_only() -> Vec<u8> {
    report_inputs::tiff_with_payloads(&[(0x013B, 2, b"Ann\0")])
}

/// A body serial number only (high).
fn high_only() -> Vec<u8> {
    report_inputs::tiff_with_payloads(&[(0xA431, 2, b"SN1\0")])
}

/// A JPEG whose only segment is an empty application segment: status `issues`.
fn issues_jpeg() -> Vec<u8> {
    vec![0xFF, 0xD8, 0xFF, 0xE1, 0x00, 0x00]
}

/// A JPEG whose Exif segment holds no TIFF: status `unreadable`.
fn unreadable_jpeg() -> Vec<u8> {
    let mut v = vec![0xFF, 0xD8, 0xFF, 0xE1, 0x00, 0x0E];
    v.extend_from_slice(b"Exif\0\0XXXXXX");
    v.extend_from_slice(&[0xFF, 0xD9]);
    v
}

/// A JPEG of exactly `n` bytes (a comment segment pads it).
fn jpeg_of_len(n: usize) -> Vec<u8> {
    let base = report_inputs::jpeg(&[report_inputs::seg(0xFE, &[])]);
    let pad = n.checked_sub(base.len()).expect("n is large enough");
    let v = report_inputs::jpeg(&[report_inputs::seg(0xFE, &vec![b'x'; pad])]);
    assert_eq!(v.len(), n);
    v
}

// ── expected output from the library ────────────────────────────────────────

enum Exp {
    Bytes(Vec<u8>),
    Fail(FailReason, &'static str),
}

fn expect(format: Format, opts: RenderOptions, entries: &[(&str, Exp)]) -> String {
    let list: Vec<FileEntry<'_>> = entries
        .iter()
        .map(|(label, e)| FileEntry {
            label: label.as_bytes(),
            result: match e {
                Exp::Bytes(b) => FileResult::Audited(audit(b)),
                Exp::Fail(reason, detail) => FileResult::Failed {
                    reason: *reason,
                    detail: detail.as_bytes(),
                },
            },
        })
        .collect();
    render(format, &list, &opts)
}

fn default_opts() -> RenderOptions {
    RenderOptions {
        policy: Some(StripPolicy::AllPii),
        inventory: false,
        values: false,
    }
}

/// The label of a file found by walking the directory argument `typed`: the
/// argument as typed, then `below` (components separated by `/` here) joined with
/// the platform separator, as the walk joins them. On Unix this is exactly
/// `typed/below`, the string these tests always expected; on Windows the walked
/// part uses `\`. A path named as an argument keeps its typed text and does not
/// go through this.
fn walked(typed: &str, below: &str) -> String {
    let sep = std::path::MAIN_SEPARATOR_STR;
    format!("{typed}{sep}{}", below.replace('/', sep))
}

/// A label as a report shows it in text, and as it reads back out of JSON:
/// `safe_text`, which doubles a backslash. Identical to the label on Unix.
fn shown(label: &str) -> String {
    naive_safe_text(label.as_bytes())
}

fn exit_of(out: &Out) -> i32 {
    out.code
        .unwrap_or_else(|| panic!("killed by a signal; stderr: {}", out.err_text()))
}

fn json_of(out: &Out) -> J {
    parse_json(&out.stdout).unwrap_or_else(|e| panic!("not strict JSON: {e}\n{}", out.text()))
}

/// `(label, status, failure detail)` of every file in a JSON report.
fn files_of(j: &J) -> Vec<(String, String, Option<String>)> {
    j.get("files")
        .and_then(J::as_arr)
        .expect("files")
        .iter()
        .map(|f| {
            (
                f.get("label")
                    .and_then(J::as_str)
                    .expect("label")
                    .to_string(),
                f.get("status")
                    .and_then(J::as_str)
                    .expect("status")
                    .to_string(),
                f.get("failure")
                    .and_then(|x| x.get("detail"))
                    .and_then(J::as_str)
                    .map(str::to_string),
            )
        })
        .collect()
}

fn run_json(t: &Tree, args: &[&str]) -> (Out, Vec<(String, String, Option<String>)>) {
    let mut a = vec!["--json"];
    a.extend_from_slice(args);
    let out = Cmd::new().args(a).cwd(&t.root).run();
    let files = files_of(&json_of(&out));
    (out, files)
}

// ── defaults, bytes, determinism ────────────────────────────────────────────

#[test]
fn defaults_match_dec_011() {
    let t = Tree::new("defaults");
    t.write("dir/house.jpg", &house());
    t.write("dir/pic.png", &png());
    t.write("dir/note.txt", b"just text");
    let out = Cmd::new().args(["dir"]).cwd(&t.root).run();
    // The full-house file has GPS and a serial: high, so --fail-on high exits 1.
    assert_eq!(exit_of(&out), 1, "stderr: {}", out.err_text());
    assert!(out.stderr.is_empty());
    let (l_house, l_note, l_pic) = (
        walked("dir", "house.jpg"),
        walked("dir", "note.txt"),
        walked("dir", "pic.png"),
    );
    let entries = [
        (l_house.as_str(), Exp::Bytes(house())),
        (l_note.as_str(), Exp::Bytes(b"just text".to_vec())),
        (l_pic.as_str(), Exp::Bytes(png())),
    ];
    // text format, all_pii preview, no values, no inventory.
    let want = expect(Format::Text, default_opts(), &entries);
    assert_eq!(out.text(), want);
    // The expectation is not insensitive to the options it pins.
    for other in [
        RenderOptions {
            values: true,
            ..default_opts()
        },
        RenderOptions {
            inventory: true,
            ..default_opts()
        },
        RenderOptions {
            policy: None,
            ..default_opts()
        },
        RenderOptions {
            policy: Some(StripPolicy::Gps),
            ..default_opts()
        },
    ] {
        assert_ne!(expect(Format::Text, other, &entries), want, "{other:?}");
    }
    assert_ne!(expect(Format::Json, default_opts(), &entries), want);
}

#[test]
fn report_equals_the_library_render_in_every_format() {
    let t = Tree::new("equals");
    t.write("dir/house.jpg", &house());
    t.write("dir/pic.png", &png());
    t.write("dir/b-low.tif", &low_only());
    t.write("dir/a-issues.jpg", &issues_jpeg());
    let (l_issues, l_low, l_house, l_pic) = (
        walked("dir", "a-issues.jpg"),
        walked("dir", "b-low.tif"),
        walked("dir", "house.jpg"),
        walked("dir", "pic.png"),
    );
    let entries = || {
        [
            (l_issues.as_str(), Exp::Bytes(issues_jpeg())),
            (l_low.as_str(), Exp::Bytes(low_only())),
            (l_house.as_str(), Exp::Bytes(house())),
            (l_pic.as_str(), Exp::Bytes(png())),
            ("missing", Exp::Fail(FailReason::Unreadable, "not found")),
            // Named on the command line: the label is as typed.
            ("dir/house.jpg", Exp::Bytes(house())),
        ]
    };
    let formats: [(&[&str], Format); 5] = [
        (&["--format", "text"], Format::Text),
        (&["--format=json"], Format::Json),
        (&["--json"], Format::Json),
        (&["--csv"], Format::Csv),
        (&["--format", "csv"], Format::Csv),
    ];
    let option_sets: [(&[&str], RenderOptions); 4] = [
        (&[], default_opts()),
        (
            &["--policy", "none"],
            RenderOptions {
                policy: None,
                ..default_opts()
            },
        ),
        (
            &["--policy=gps", "--inventory"],
            RenderOptions {
                policy: Some(StripPolicy::Gps),
                inventory: true,
                values: false,
            },
        ),
        (
            &["--values", "--inventory", "--policy", "everything"],
            RenderOptions {
                policy: Some(StripPolicy::Everything),
                inventory: true,
                values: true,
            },
        ),
    ];
    for (fargs, format) in formats {
        for (oargs, opts) in &option_sets {
            let mut args: Vec<&str> = fargs.to_vec();
            args.extend_from_slice(oargs);
            args.extend_from_slice(&["dir", "missing", "dir/house.jpg"]);
            let out = Cmd::new().args(&args).cwd(&t.root).run();
            // Findings and a failure: incomplete, exit 3.
            assert_eq!(exit_of(&out), 3, "{args:?}");
            let want = expect(format, *opts, &entries());
            assert_eq!(out.text(), want, "{args:?}");
        }
    }
}

#[test]
fn output_is_deterministic_and_independent_of_cwd() {
    let t = Tree::new("determinism");
    t.write("dir/house.jpg", &house());
    t.write("dir/sub/pic.png", &png());
    t.write("dir/.hidden.tif", &low_only());
    for flag in ["--format=text", "--json", "--csv"] {
        let first = Cmd::new().args([flag, "dir"]).cwd(&t.root).run();
        let second = Cmd::new().args([flag, "dir"]).cwd(&t.root).run();
        assert_eq!(first.stdout, second.stdout, "{flag}");
        assert_eq!(first.code, second.code);
    }
    // From the parent with `dir`; from inside with `.`: labels are as written.
    let from_parent = Cmd::new().args(["dir"]).cwd(&t.root).run();
    let from_inside = Cmd::new().args(["."]).cwd(&t.path("dir")).run();
    let entries = |prefix: &str| {
        [
            (walked(prefix, ".hidden.tif"), Exp::Bytes(low_only())),
            (walked(prefix, "house.jpg"), Exp::Bytes(house())),
            (walked(prefix, "sub/pic.png"), Exp::Bytes(png())),
        ]
    };
    let render_with = |prefix: &str| {
        let owned = entries(prefix);
        let borrowed: Vec<(&str, Exp)> = owned
            .iter()
            .map(|(l, e)| {
                (
                    l.as_str(),
                    match e {
                        Exp::Bytes(b) => Exp::Bytes(b.clone()),
                        Exp::Fail(r, d) => Exp::Fail(*r, d),
                    },
                )
            })
            .collect();
        expect(Format::Text, default_opts(), &borrowed)
    };
    assert_eq!(from_parent.text(), render_with("dir"));
    assert_eq!(from_inside.text(), render_with("."));
    // Not canonicalised: a path with `..` keeps it.
    let dotted = Cmd::new().args(["dir/../dir/sub"]).cwd(&t.root).run();
    assert!(
        dotted.text().contains(&format!(
            "file: {}",
            shown(&walked("dir/../dir/sub", "pic.png"))
        )),
        "{}",
        dotted.text()
    );
    // No absolute path, no temp directory, in any output.
    let root = t.root.display().to_string();
    for out in [&from_parent, &from_inside, &dotted] {
        assert!(!out.text().contains(&root), "an absolute path leaked");
        assert!(
            !out.text().contains(&shown(&root)),
            "an absolute path leaked"
        );
        assert!(!out.text().contains("/private"), "an absolute path leaked");
    }
    // An absolute argument is printed as given (not resolved further).
    let abs = t.path("dir/sub");
    let out = Cmd::new().args([abs.as_os_str()]).cwd(&t.root).run();
    assert!(
        out.text().contains(&format!(
            "file: {}",
            shown(&walked(&abs.display().to_string(), "pic.png"))
        )),
        "{}",
        out.text()
    );
}

// ── exit codes, usage, help ─────────────────────────────────────────────────

#[test]
fn exit_code_for_each_row_of_the_table() {
    struct Row {
        name: &'static str,
        files: Vec<(&'static str, Vec<u8>)>,
        args: Vec<&'static str>,
        want: i32,
    }
    let row = |name, files, args, want| Row {
        name,
        files,
        args,
        want,
    };
    let rows = vec![
        // 0: complete and under the threshold.
        row("an empty directory", vec![], vec!["dir"], 0),
        row(
            "a low-only file under fail-on high",
            vec![("low.tif", low_only())],
            vec!["dir"],
            0,
        ),
        row(
            "a png (unsupported is not failure)",
            vec![("a.png", png())],
            vec!["dir"],
            0,
        ),
        row(
            "an issues jpeg without --strict",
            vec![("i.jpg", issues_jpeg())],
            vec!["dir"],
            0,
        ),
        row(
            "findings with --fail-on none",
            vec![("h.jpg", house())],
            vec!["--fail-on", "none", "dir"],
            0,
        ),
        // 1: complete, at or above the threshold.
        row(
            "the full-house jpeg",
            vec![("h.jpg", house())],
            vec!["dir"],
            1,
        ),
        row(
            "a high-only file",
            vec![("high.tif", high_only())],
            vec!["dir"],
            1,
        ),
        row(
            "findings next to unsupported files",
            vec![("h.jpg", house()), ("a.png", png())],
            vec!["dir"],
            1,
        ),
        // 3: incomplete.
        row(
            "an unreadable jpeg",
            vec![("u.jpg", unreadable_jpeg())],
            vec!["dir"],
            3,
        ),
        row("a missing path", vec![], vec!["dir/nope"], 3),
        row(
            "a png under --strict",
            vec![("a.png", png())],
            vec!["--strict", "dir"],
            3,
        ),
        row(
            "an issues jpeg under --strict",
            vec![("i.jpg", issues_jpeg())],
            vec!["--strict", "dir"],
            3,
        ),
        row(
            "a failure beside findings",
            vec![("h.jpg", house()), ("u.jpg", unreadable_jpeg())],
            vec!["dir"],
            3,
        ),
        // 2: usage.
        row("no path", vec![], vec![], 2),
        row("an unknown option", vec![], vec!["--nope", "dir"], 2),
        row("json with csv", vec![], vec!["--json", "--csv", "dir"], 2),
        row(
            "a bad value",
            vec![],
            vec!["--fail-on", "critical", "dir"],
            2,
        ),
    ];
    for r in rows {
        let t = Tree::new("exit");
        t.mkdir("dir");
        for (name, bytes) in &r.files {
            t.write(&format!("dir/{name}"), bytes);
        }
        let out = Cmd::new().args(&r.args).cwd(&t.root).run();
        assert_eq!(
            exit_of(&out),
            r.want,
            "{}: stdout {} stderr {}",
            r.name,
            out.text(),
            out.err_text()
        );
    }
    // 3 again, from a real permission error (not when root can read anything).
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let t = Tree::new("exit-perm");
        let p = t.write("dir/locked.jpg", &house());
        fs::set_permissions(&p, fs::Permissions::from_mode(0o000)).expect("chmod");
        if fs::File::open(&p).is_ok() {
            skip(
                "this user can read a mode 000 file (root?): the permission-denied row is not run",
            );
        } else {
            let (out, files) = run_json(&t, &["dir"]);
            assert_eq!(exit_of(&out), 3);
            assert_eq!(
                files,
                vec![(
                    "dir/locked.jpg".into(),
                    "failed".into(),
                    Some("permission denied".into())
                )]
            );
        }
        let _ = fs::set_permissions(&p, fs::Permissions::from_mode(0o644));
    }
}

/// A directory the user can list but not enter (read without search
/// permission) is one `failed` entry for the directory, `permission denied`,
/// not one per file: the walker must enter a directory to list it (DEC-011,
/// amendment of 2026-12-04, item 1). Exit 3 either way.
#[cfg(unix)]
#[test]
fn a_directory_with_read_but_no_search_permission_is_one_failed_entry() {
    use std::os::unix::fs::PermissionsExt;
    /// Gives the directory its mode back, also when an assertion fails, so the
    /// tree can be removed.
    struct Restore(std::path::PathBuf);
    impl Drop for Restore {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
        }
    }
    let t = Tree::new("read-no-search");
    t.write("dir/a.jpg", &house());
    let second = t.write("dir/b.jpg", &house());
    let dir = t.path("dir");
    let _restore = Restore(dir.clone());
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o444)).expect("chmod");
    // Root bypasses the permission: then the files can be read despite the mode.
    if fs::File::open(&second).is_ok() {
        skip("this user can enter a mode 444 directory (root?): the read-no-search row is not run");
        return;
    }
    let (out, files) = run_json(&t, &["dir"]);
    assert_eq!(exit_of(&out), 3, "stderr: {}", out.err_text());
    assert_eq!(
        files,
        vec![(
            "dir".into(),
            "failed".into(),
            Some("permission denied".into())
        )]
    );
}

#[test]
fn precedence_incomplete_over_findings_and_write_failure_over_all() {
    let t = Tree::new("precedence");
    t.write("dir/house.jpg", &house());
    t.write("pad.png", &png());
    // Findings alone: 1. Findings plus a missing path: 3, not 1.
    assert_eq!(exit_of(&Cmd::new().args(["dir"]).cwd(&t.root).run()), 1);
    assert_eq!(
        exit_of(&Cmd::new().args(["dir", "missing"]).cwd(&t.root).run()),
        3
    );
    assert_eq!(
        exit_of(&Cmd::new().args(["missing", "dir"]).cwd(&t.root).run()),
        3
    );
    // Usage outranks the rest (nothing is scanned).
    let usage = Cmd::new()
        .args(["dir", "missing", "--bogus"])
        .cwd(&t.root)
        .run();
    assert_eq!(exit_of(&usage), 2);
    assert!(usage.stdout.is_empty());
    // A report that cannot be written: 4 over findings and over incomplete.
    for args in [
        &["dir"][..],
        &["dir", "missing"],
        &["--fail-on", "none", "dir"],
    ] {
        let code = closed_pipe_run(&t, args);
        assert_eq!(code, Some(4), "{args:?}");
    }
}

/// Run with stdout a pipe whose read end is closed before the child writes:
/// `PADS` copies of `pad.png` (in the tree) make the report far larger than
/// any pipe buffer, so the write must fail. Returns the exit code.
fn closed_pipe_run(t: &Tree, args: &[&str]) -> Option<i32> {
    use std::process::{Command, Stdio};
    const PADS: usize = 2500;
    let mut c = Command::new(cli_tree::BIN);
    c.current_dir(&t.root).args(args);
    c.args(std::iter::repeat_n("pad.png", PADS));
    c.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = c.spawn().expect("spawn");
    drop(child.stdout.take());
    let start = std::time::Instant::now();
    loop {
        if let Some(s) = child.try_wait().expect("wait") {
            return s.code();
        }
        if start.elapsed() > Duration::from_secs(60) {
            let _ = child.kill();
            panic!("the binary hung on a closed pipe");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn write_failure_exits_four() {
    let t = Tree::new("write-failure");
    t.write("dir/a.png", &png());
    t.write("pad.png", &png());
    // A closed pipe: the report is far larger than a pipe buffer.
    assert_eq!(closed_pipe_run(&t, &["--csv"]), Some(4));
    assert_eq!(
        closed_pipe_run(&t, &["--json", "--fail-on", "none"]),
        Some(4)
    );
    // A full disk, where /dev/full exists.
    if Path::new("/dev/full").exists() {
        use std::process::{Command, Stdio};
        let full = fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .expect("open /dev/full");
        let status = Command::new(cli_tree::BIN)
            .current_dir(&t.root)
            .arg("dir")
            .stdout(Stdio::from(full))
            .stderr(Stdio::null())
            .status()
            .expect("run");
        assert_eq!(status.code(), Some(4), "/dev/full");
    } else {
        println!("NOTE: no /dev/full on this host; the closed-pipe case ran");
    }
}

/// An argument that is not valid UTF-8 exists only on Unix.
#[cfg(unix)]
fn non_utf8_usage_case() -> Option<Vec<std::ffi::OsString>> {
    use std::os::unix::ffi::OsStringExt;
    Some(vec![std::ffi::OsString::from_vec(
        b"--bad\xFF\xFE".to_vec(),
    )])
}

#[cfg(not(unix))]
fn non_utf8_usage_case() -> Option<Vec<std::ffi::OsString>> {
    None
}

#[test]
fn usage_error_has_empty_stdout_and_a_message_on_stderr() {
    let t = Tree::new("usage");
    t.mkdir("dir");
    let cases: Vec<Vec<std::ffi::OsString>> = [
        &[][..],
        &["--bogus", "dir"],
        &["--json", "--csv", "dir"],
        &["--format", "xml", "dir"],
        &["--max-size", "0", "dir"],
        &["--max-size", "99999999999999999999", "dir"],
        &["-", "dir"],
        &["--strict", "--strict", "dir"],
        &["--fail-on"],
        &["--strict=1", "dir"],
    ]
    .iter()
    .map(|a| a.iter().map(std::ffi::OsString::from).collect())
    .chain(non_utf8_usage_case())
    .collect();
    for args in cases {
        let out = Cmd::new().args(&args).cwd(&t.root).run();
        assert_eq!(exit_of(&out), 2, "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}: stdout {}", out.text());
        let err = out.err_text();
        assert!(err.starts_with("exif-audit: "), "{err}");
        assert!(err.is_ascii() && !err.contains("panicked"), "{err}");
        assert!(err.contains("--help"), "{err}");
    }
}

#[test]
fn help_and_version_exit_zero() {
    let t = Tree::new("help");
    for args in [
        &["--help"][..],
        &["-h"],
        &["--bogus", "--help"],
        &["--format", "xml", "-h", "p"],
    ] {
        let out = Cmd::new().args(args).cwd(&t.root).run();
        assert_eq!(exit_of(&out), 0, "{args:?}");
        assert!(out.stderr.is_empty(), "{args:?}: {}", out.err_text());
        assert!(out.text().starts_with("Usage: exif-audit"), "{args:?}");
    }
    let version = format!("exif-audit {}\n", env!("CARGO_PKG_VERSION"));
    for args in [&["--version"][..], &["-V"], &["--bogus", "-V"]] {
        let out = Cmd::new().args(args).cwd(&t.root).run();
        assert_eq!(exit_of(&out), 0, "{args:?}");
        assert!(out.stderr.is_empty());
        assert_eq!(out.text(), version, "{args:?}");
    }
}

#[test]
fn usage_text_matches_the_golden_file() {
    let t = Tree::new("golden");
    let golden = fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/usage.txt"))
        .expect("golden");
    let out = Cmd::new().args(["--help"]).cwd(&t.root).run();
    assert_eq!(
        out.stdout, golden,
        "tests/golden/usage.txt is the --help output byte for byte"
    );
    // Every option's default is in the text, quoted from DEC-011.
    let text = out.text();
    for default in [
        "[default: text]",
        "[default: all-pii]",
        "[default: high]",
        "[default: 256M]",
    ] {
        assert!(text.contains(default), "{default}");
    }
    assert_eq!(
        text.matches("[default: off]").count(),
        5,
        "json, csv, strict, values, inventory"
    );
}

#[test]
fn strict_turns_unsupported_and_issues_into_exit_three() {
    for (name, bytes) in [
        ("a.png", png()),
        ("i.jpg", issues_jpeg()),
        ("n.txt", b"text".to_vec()),
    ] {
        let t = Tree::new("strict");
        t.write(&format!("dir/{name}"), &bytes);
        let plain = Cmd::new().args(["dir"]).cwd(&t.root).run();
        let strict = Cmd::new().args(["--strict", "dir"]).cwd(&t.root).run();
        assert_eq!(exit_of(&plain), 0, "{name} without --strict");
        assert_eq!(exit_of(&strict), 3, "{name} with --strict");
        assert_eq!(
            plain.stdout, strict.stdout,
            "--strict changes the exit code, not the report"
        );
    }
    // A clean file stays 0 under --strict.
    let t = Tree::new("strict-clean");
    t.write("dir/low.tif", &low_only());
    assert_eq!(
        exit_of(&Cmd::new().args(["--strict", "dir"]).cwd(&t.root).run()),
        0
    );
}

#[test]
fn fail_on_thresholds_are_inclusive_and_none_disables() {
    let low = low_only();
    let medium = medium_only();
    let high = high_only();
    // The inputs have the severities the grid assumes.
    use exif_core::audit::Severity;
    assert_eq!(audit(&low).max_severity(), Some(Severity::Low));
    assert_eq!(audit(&medium).max_severity(), Some(Severity::Medium));
    assert_eq!(audit(&high).max_severity(), Some(Severity::High));
    // (file, [(fail-on, expected exit)])
    type Cells = [(&'static str, i32); 4];
    let grid: [(&str, &Vec<u8>, Cells); 3] = [
        (
            "low",
            &low,
            [("none", 0), ("low", 1), ("medium", 0), ("high", 0)],
        ),
        (
            "medium",
            &medium,
            [("none", 0), ("low", 1), ("medium", 1), ("high", 0)],
        ),
        (
            "high",
            &high,
            [("none", 0), ("low", 1), ("medium", 1), ("high", 1)],
        ),
    ];
    for (name, bytes, cells) in grid {
        let t = Tree::new("failon");
        t.write(&format!("dir/{name}.tif"), bytes);
        for (level, want) in cells {
            for form in [vec!["--fail-on", level], vec![]] {
                let mut args = form.clone();
                let eq = format!("--fail-on={level}");
                if form.is_empty() {
                    args = vec![eq.as_str()];
                }
                args.push("dir");
                let out = Cmd::new().args(&args).cwd(&t.root).run();
                assert_eq!(exit_of(&out), want, "{name} file, {args:?}");
            }
        }
    }
    // The default threshold is high.
    let t = Tree::new("failon-default");
    t.write("dir/m.tif", &medium);
    assert_eq!(exit_of(&Cmd::new().args(["dir"]).cwd(&t.root).run()), 0);
    t.write("dir/h.tif", &high);
    assert_eq!(exit_of(&Cmd::new().args(["dir"]).cwd(&t.root).run()), 1);
}

// ── the walk ────────────────────────────────────────────────────────────────

#[cfg(unix)]
#[test]
fn symlink_in_a_walk_is_reported_not_followed() {
    use std::os::unix::fs::symlink;
    let t = Tree::new("symlink");
    t.write("dir/real.jpg", &house());
    t.mkdir("dir/sub");
    t.write("dir/sub/inner.png", &png());
    symlink("real.jpg", t.path("dir/link.jpg")).expect("symlink");
    symlink("sub", t.path("dir/linkdir")).expect("symlink");
    symlink("missing-target", t.path("dir/dangling")).expect("symlink");
    let (out, files) = run_json(&t, &["dir"]);
    assert_eq!(exit_of(&out), 3);
    let want =
        |l: &str, s: &str, d: Option<&str>| (l.to_string(), s.to_string(), d.map(str::to_string));
    assert_eq!(
        files,
        vec![
            want("dir/dangling", "failed", Some("symlink not followed")),
            want("dir/link.jpg", "failed", Some("symlink not followed")),
            want("dir/linkdir", "failed", Some("symlink not followed")),
            want("dir/real.jpg", "ok", None),
            want("dir/sub/inner.png", "unsupported", None),
        ]
    );
    // The reason class too.
    let j = json_of(&out);
    let f = &j.get("files").and_then(J::as_arr).expect("files")[1];
    let failure = f.get("failure").expect("failure");
    assert_eq!(
        failure.get("reason").and_then(J::as_str),
        Some("not_regular_file")
    );
    // The target was not read twice: one audited house file.
    assert_eq!(
        files
            .iter()
            .filter(|f| f.1 != "failed" && f.0.ends_with(".jpg"))
            .count(),
        1
    );
}

#[cfg(unix)]
#[test]
fn named_symlink_is_followed() {
    use std::os::unix::fs::symlink;
    let t = Tree::new("named-symlink");
    t.write("real/house.jpg", &house());
    t.write("real/pic.png", &png());
    symlink("real/house.jpg", t.path("link.jpg")).expect("symlink");
    symlink("real", t.path("linkdir")).expect("symlink");
    let (out, files) = run_json(&t, &["link.jpg"]);
    assert_eq!(exit_of(&out), 1, "{}", out.text());
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].0, "link.jpg");
    assert_ne!(files[0].1, "failed");
    // A named symlink to a directory is walked; its own entries are labelled
    // under the name given.
    let (out, files) = run_json(&t, &["linkdir"]);
    assert_eq!(exit_of(&out), 1);
    let labels: Vec<&str> = files.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(labels, ["linkdir/house.jpg", "linkdir/pic.png"]);
    assert!(files.iter().all(|f| f.1 != "failed"));
}

#[cfg(unix)]
#[test]
fn symlink_loop_does_not_hang() {
    use std::os::unix::fs::symlink;
    let t = Tree::new("loop");
    t.write("dir/a.png", &png());
    symlink(".", t.path("dir/self")).expect("symlink");
    symlink("..", t.path("dir/up")).expect("symlink");
    symlink("p2", t.path("dir/p1")).expect("symlink");
    symlink("p1", t.path("dir/p2")).expect("symlink");
    let out = Cmd::new()
        .args(["--json", "dir"])
        .cwd(&t.root)
        .limit(Duration::from_secs(20))
        .run();
    assert_eq!(exit_of(&out), 3);
    let files = files_of(&json_of(&out));
    for name in ["self", "up", "p1", "p2"] {
        let label = format!("dir/{name}");
        let f = files
            .iter()
            .find(|f| f.0 == label)
            .unwrap_or_else(|| panic!("{label}"));
        assert_eq!(
            (f.1.as_str(), f.2.as_deref()),
            ("failed", Some("symlink not followed")),
            "{label}"
        );
    }
    // A loop named on the command line cannot be followed either: a failed
    // entry with a text from the closed list, never a hang.
    let named = Cmd::new()
        .args(["--json", "dir/p1"])
        .cwd(&t.root)
        .limit(Duration::from_secs(20))
        .run();
    assert_eq!(exit_of(&named), 3);
    let files = files_of(&json_of(&named));
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].1, "failed");
    let closed = ["not found", "permission denied", "read error", "i/o error"];
    assert!(
        closed.contains(&files[0].2.as_deref().expect("detail")),
        "{files:?}"
    );
}

/// SPEC-047 (review finding #2, DEC-011 amendment of 2026-12-04): directories
/// of the walked tree are toggled between a directory and a symlink to a tree of
/// JPEGs outside it, while the binary scans the tree. Only the outside tree has
/// JPEGs, so one `jpeg` entry means a file outside the tree was read. At
/// `1db2414` (a path-based walk) 763 of 3,000 such runs did; the walk now works
/// inside each directory and checks its identity.
///
/// A second invariant: a file below a directory is read from the directory the
/// walker holds, so no entry below a toggled directory can fail. A walk that
/// opened such a file by its path would meet the outside file (or nothing) and
/// report that entry `changed during the scan` or `not found`. Only the toggled
/// directory's own entry may fail (`changed during the scan`, `symlink not
/// followed`, `not found`).
#[cfg(unix)]
#[test]
fn a_directory_swapped_for_a_symlink_during_the_scan_never_reads_outside_the_tree() {
    use std::os::unix::fs::symlink;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    const RUNS: usize = 200;
    const DIRS: usize = 16;
    const FILES: usize = 12;
    let t = Tree::new("race");
    t.mkdir("hold");
    let mut toggled = Vec::new();
    for d in 0..DIRS {
        for i in 0..FILES {
            // In the tree: a stand-in for an unsupported container. Outside:
            // JPEGs of the same names.
            t.write(&format!("root/s{d:02}/f{i:02}"), &png());
            t.write(&format!("outside/s{d:02}/f{i:02}"), &house());
        }
        toggled.push((
            t.path(&format!("root/s{d:02}")),
            t.path(&format!("hold/s{d:02}")),
            t.path(&format!("outside/s{d:02}")),
        ));
    }
    let stop = Arc::new(AtomicBool::new(false));
    let racer = {
        let stop = Arc::clone(&stop);
        std::thread::spawn(move || {
            // The design racer's toggle for each directory in turn: rename it
            // away, symlink in, undo.
            while !stop.load(Ordering::Relaxed) {
                for (live, hold, outside) in &toggled {
                    if fs::rename(live, hold).is_err() {
                        continue;
                    }
                    let _ = symlink(outside, live);
                    let _ = fs::remove_file(live);
                    let _ = fs::rename(hold, live);
                }
            }
        })
    };
    let start = std::time::Instant::now();
    let (mut with_failed, mut outside_runs, mut file_failures) = (0, 0, Vec::new());
    for _ in 0..RUNS {
        let out = Cmd::new()
            .args(["--json", "root"])
            .cwd(&t.root)
            .limit(Duration::from_secs(20))
            .run();
        let files = files_of(&json_of(&out));
        if files.iter().any(|f| f.1 == "failed") {
            with_failed += 1;
        }
        if out.text().contains("\"container\":\"jpeg\"") {
            outside_runs += 1;
        }
        // `root/sNN/fNN` has three components; a toggled directory's own entry
        // has two.
        file_failures.extend(
            files
                .iter()
                .filter(|f| f.1 == "failed" && f.0.matches('/').count() >= 2)
                .map(|f| format!("{} ({})", f.0, f.2.as_deref().unwrap_or("?"))),
        );
    }
    stop.store(true, Ordering::Relaxed);
    racer.join().expect("the racer thread");
    let took = start.elapsed();
    println!(
        "race: {RUNS} runs, {with_failed} with a failed entry, {outside_runs} with an outside file, {} failed file entries, {took:?}",
        file_failures.len()
    );
    assert_eq!(
        outside_runs, 0,
        "{outside_runs} of {RUNS} runs read a file outside the tree"
    );
    assert!(
        file_failures.is_empty(),
        "a file below a walked directory failed: {file_failures:?}"
    );
    assert!(took < Duration::from_secs(30), "took {took:?}");
}

/// A relative named path is resolved from the directory the run started in,
/// also after an earlier argument was walked (the walk works inside each
/// directory it lists, and gives the working directory back).
#[test]
fn relative_named_paths_resolve_from_the_starting_directory_after_a_walk() {
    let t = Tree::new("relative-args");
    t.write("d/sub/x.jpg", &house());
    t.write("d/y.png", &png());
    t.write("top.jpg", &house());
    let (out, files) = run_json(&t, &["d", "top.jpg", "d/sub", "d/y.png"]);
    assert_eq!(exit_of(&out), 1, "{}", out.text());
    let got: Vec<(&str, &str)> = files.iter().map(|f| (f.0.as_str(), f.1.as_str())).collect();
    // `d` and `d/sub` are walked; the walk joins below the argument as typed.
    let via_d_sub = shown(&walked("d", "sub/x.jpg"));
    let via_d_y = shown(&walked("d", "y.png"));
    let via_arg_sub = shown(&walked("d/sub", "x.jpg"));
    assert_eq!(
        got,
        vec![
            (via_d_sub.as_str(), "ok"),
            (via_d_y.as_str(), "unsupported"),
            ("top.jpg", "ok"),
            (via_arg_sub.as_str(), "ok"),
            // Named as a file: the label is as typed.
            ("d/y.png", "unsupported"),
        ]
    );
}

#[cfg(unix)]
fn mkfifo(path: &Path) -> bool {
    std::process::Command::new("mkfifo")
        .arg(path)
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(unix)]
#[test]
fn fifo_is_reported_and_never_opened() {
    let t = Tree::new("fifo");
    t.write("dir/a.png", &png());
    if !mkfifo(&t.path("dir/pipe")) {
        skip("mkfifo is not available");
        return;
    }
    // A second FIFO with a name that looks like an image, so a check by file
    // name cannot pass (SPEC-016 verify F2), and a socket (unix only; bound in
    // a short path and renamed in, because a socket path is limited to about
    // 100 bytes).
    assert!(mkfifo(&t.path("dir/queue.jpg")));
    let short = std::path::PathBuf::from(format!("/tmp/ea-{}.sock", std::process::id()));
    let _ = fs::remove_file(&short);
    let listener = std::os::unix::net::UnixListener::bind(&short).expect("bind a socket");
    fs::rename(&short, t.path("dir/sock")).expect("move the socket into the tree");
    let limit = Duration::from_secs(20);
    // Opening the FIFO for reading would block forever: the limit kills it.
    let out = Cmd::new()
        .args(["--json", "dir"])
        .cwd(&t.root)
        .limit(limit)
        .run();
    assert_eq!(exit_of(&out), 3);
    let files = files_of(&json_of(&out));
    let not_regular = |l: &str| {
        (
            l.to_string(),
            "failed".to_string(),
            Some("not a regular file".to_string()),
        )
    };
    assert_eq!(
        files,
        vec![
            ("dir/a.png".into(), "unsupported".into(), None),
            not_regular("dir/pipe"),
            not_regular("dir/queue.jpg"),
            not_regular("dir/sock"),
        ]
    );
    drop(listener);
    let j = json_of(&out);
    let reason = j.get("files").and_then(J::as_arr).expect("files")[1]
        .get("failure")
        .and_then(|f| f.get("reason"))
        .and_then(J::as_str);
    assert_eq!(reason, Some("not_regular_file"));
    // Named on the command line it is the same.
    let named = Cmd::new()
        .args(["--json", "dir/pipe"])
        .cwd(&t.root)
        .limit(limit)
        .run();
    assert_eq!(exit_of(&named), 3);
    assert_eq!(
        files_of(&json_of(&named)),
        vec![(
            "dir/pipe".into(),
            "failed".into(),
            Some("not a regular file".into())
        )]
    );
}

#[test]
fn sniff_first_reads_exactly_twelve_bytes() {
    // WebP is `RIFF`, four size bytes, `WEBP`: the 12th byte decides it, so a
    // sniff that reads 11 sees `unknown` (SPEC-016 verify, mutant v04).
    let t = Tree::new("sniff12");
    let mut webp = b"RIFF\x00\x00\x00\x00WEBP".to_vec();
    webp.extend_from_slice(&[0; 20]);
    t.write("dir/a.webp", &webp);
    // A twelve-byte file that is only the signature.
    t.write("dir/b.webp", &webp[..12]);
    // `ftyp` at 4..8 (a HEIC family file).
    t.write("dir/c.heic", b"\x00\x00\x00\x18ftypheic\x00\x00\x00\x00");
    let out = Cmd::new().args(["--json", "dir"]).cwd(&t.root).run();
    assert_eq!(exit_of(&out), 0);
    let j = json_of(&out);
    let containers: Vec<(String, String)> = j
        .get("files")
        .and_then(J::as_arr)
        .expect("files")
        .iter()
        .map(|f| {
            (
                f.get("label")
                    .and_then(J::as_str)
                    .expect("label")
                    .to_string(),
                f.get("container")
                    .and_then(J::as_str)
                    .expect("container")
                    .to_string(),
            )
        })
        .collect();
    let pairs = |l: &str, c: &str| (shown(&walked("dir", l)), c.to_string());
    assert_eq!(
        containers,
        vec![
            pairs("a.webp", "webp"),
            pairs("b.webp", "webp"),
            pairs("c.heic", "heic")
        ]
    );
}

/// A path that is a FIFO one moment and a regular file the next must never
/// hang the run (SPEC-016 verify F1): a thread renames a FIFO and a regular
/// file over one name while the binary is run against that name again and
/// again, each run under a hard limit.
#[cfg(unix)]
#[test]
fn fifo_swap_race_never_hangs() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    let t = Tree::new("race");
    t.mkdir("dir");
    t.write("dir/reg_src", &house());
    if !mkfifo(&t.path("dir/fifo_src")) {
        skip("mkfifo is not available");
        return;
    }
    let (fifo, reg, name) = (
        t.path("dir/fifo_src"),
        t.path("dir/reg_src"),
        t.path("dir/target.jpg"),
    );
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);
    let swapper = std::thread::spawn(move || {
        while !flag.load(Ordering::Relaxed) {
            // Each rename may fail when the other side is mid-swap: ignore.
            let _ = fs::rename(&fifo, &name);
            let _ = fs::rename(&name, &fifo);
            let _ = fs::rename(&reg, &name);
            let _ = fs::rename(&name, &reg);
        }
    });
    let mut codes = std::collections::BTreeMap::new();
    for _ in 0..300 {
        let out = Cmd::new()
            .args(["--json", "dir/target.jpg"])
            .cwd(&t.root)
            .limit(Duration::from_secs(10))
            .run();
        *codes.entry(exit_of(&out)).or_insert(0usize) += 1;
    }
    stop.store(true, Ordering::Relaxed);
    swapper.join().expect("swapper");
    println!("exit codes over 300 racing runs: {codes:?}");
    // Only complete outcomes: findings (1), a failed entry (3).
    assert!(codes.keys().all(|c| [0, 1, 3].contains(c)), "{codes:?}");
}

#[test]
fn depth_limit_is_reported() {
    let t = Tree::new("depth");
    // top/d/d/.../d: 65 directories below the argument; a file in the 64th.
    let mut rel = String::from("top");
    for _ in 0..64 {
        rel.push_str("/d");
    }
    t.write(&format!("{rel}/f.png"), &png());
    let deep = format!("{rel}/d");
    t.mkdir(&deep);
    // The labels of the walk below `top`, with the platform's separator.
    let below = |tail: &str| shown(&walked("top", &format!("{}/{tail}", &rel["top/".len()..])));
    let deep_label = shown(&walked("top", &deep["top/".len()..]));
    let file_label = below("f.png");
    let (out, files) = run_json(&t, &["top"]);
    assert_eq!(exit_of(&out), 3);
    // In name order inside the 64th directory: the 65th ("d") before "f.png".
    assert_eq!(
        files,
        vec![
            (
                deep_label,
                "failed".into(),
                Some("directory depth limit".into())
            ),
            (file_label, "unsupported".into(), None),
        ]
    );
    let j = json_of(&out);
    let reason = j.get("files").and_then(J::as_arr).expect("files")[0]
        .get("failure")
        .and_then(|f| f.get("reason"))
        .and_then(J::as_str);
    assert_eq!(reason, Some("other"));
    // Without the 65th directory nothing is reported.
    fs::remove_dir(t.path(&deep)).expect("rmdir");
    let (out, files) = run_json(&t, &["top"]);
    assert_eq!(exit_of(&out), 0);
    assert_eq!(files.len(), 1);
}

#[test]
fn missing_path_is_failed_and_others_still_run() {
    let t = Tree::new("missing");
    t.write("dir/a.png", &png());
    t.write("b.png", &png());
    let (out, files) = run_json(&t, &["nope", "dir", "also/nope", "b.png"]);
    assert_eq!(exit_of(&out), 3);
    assert_eq!(
        files,
        vec![
            ("nope".into(), "failed".into(), Some("not found".into())),
            (shown(&walked("dir", "a.png")), "unsupported".into(), None),
            (
                "also/nope".into(),
                "failed".into(),
                Some("not found".into())
            ),
            ("b.png".into(), "unsupported".into(), None),
        ]
    );
    // The empty string is a path too, and missing.
    let (out, files) = run_json(&t, &["", "b.png"]);
    assert_eq!(exit_of(&out), 3);
    assert_eq!(
        files[0],
        ("".into(), "failed".into(), Some("not found".into()))
    );
    assert_eq!(files.len(), 2);
}

// ── size ────────────────────────────────────────────────────────────────────

#[test]
fn size_cap_is_exact() {
    let t = Tree::new("size");
    t.write("at.jpg", &jpeg_of_len(1024));
    t.write("over.jpg", &jpeg_of_len(1025));
    // Exactly the cap is audited; one byte more is `failed` / `too_large`.
    for (arg, file, audited) in [
        ("1024", "at.jpg", true),
        ("1023", "at.jpg", false),
        ("1K", "at.jpg", true),
        ("1K", "over.jpg", false),
        ("1025", "over.jpg", true),
        ("2K", "over.jpg", true),
    ] {
        let (out, files) = run_json(&t, &["--max-size", arg, file]);
        if audited {
            assert_eq!(exit_of(&out), 0, "--max-size {arg} {file}: {files:?}");
            assert_eq!(
                files,
                vec![(file.into(), "ok".into(), None)],
                "--max-size {arg} {file}"
            );
        } else {
            assert_eq!(exit_of(&out), 3, "--max-size {arg} {file}");
            assert_eq!(
                files,
                vec![(
                    file.into(),
                    "failed".into(),
                    Some("larger than --max-size".into())
                )],
                "--max-size {arg} {file}"
            );
            let reason = json_of(&out)
                .get("files")
                .and_then(J::as_arr)
                .expect("files")[0]
                .get("failure")
                .and_then(|f| f.get("reason"))
                .and_then(J::as_str)
                .map(str::to_string);
            assert_eq!(reason.as_deref(), Some("too_large"));
        }
    }
    // The equals form, and the default cap is far above these files.
    let (_, files) = run_json(&t, &["--max-size=1024", "at.jpg"]);
    assert_eq!(files[0].1, "ok");
    let (_, files) = run_json(&t, &["over.jpg"]);
    assert_eq!(files[0].1, "ok");
}

/// A sparse file of `len` bytes starting with `head`, or `None` (a loud skip)
/// when the filesystem does not make it sparse.
fn sparse_file(t: &Tree, rel: &str, head: &[u8], len: u64) -> Option<std::path::PathBuf> {
    use std::io::Write;
    let p = t.path(rel);
    fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
    let mut f = fs::File::create(&p).expect("create");
    f.write_all(head).expect("head");
    if f.set_len(len).is_err() {
        skip("this filesystem cannot extend a file to 2 GiB");
        return None;
    }
    drop(f);
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let allocated = fs::metadata(&p)
            .expect("metadata")
            .blocks()
            .saturating_mul(512);
        if allocated > 64 * 1024 * 1024 {
            skip("this filesystem does not keep a 2 GiB file sparse");
            let _ = fs::remove_file(&p);
            return None;
        }
    }
    Some(p)
}

#[test]
fn non_image_is_not_read_whole() {
    let t = Tree::new("sparse");
    let gib2: u64 = 2 * 1024 * 1024 * 1024;
    let Some(_) = sparse_file(&t, "dir/big.png", &png(), gib2) else {
        return;
    };
    let Some(_) = sparse_file(&t, "dir/big.bin", &[0; 16], gib2) else {
        return;
    };
    let limit = Duration::from_secs(60);
    // Default cap (256 MiB): a 2 GiB non-image is `unsupported`, not too large.
    let out = Cmd::new()
        .args(["--json", "dir"])
        .cwd(&t.root)
        .limit(limit)
        .run();
    assert_eq!(exit_of(&out), 0);
    assert_eq!(
        files_of(&json_of(&out)),
        vec![
            (shown(&walked("dir", "big.bin")), "unsupported".into(), None),
            (shown(&walked("dir", "big.png")), "unsupported".into(), None),
        ]
    );
    // With the cap raised above the file, still not read: the child's peak
    // memory stays far below 2 GiB.
    let (out, peak) = Cmd::new()
        .args(["--json", "--max-size", "4G", "dir"])
        .cwd(&t.root)
        .limit(limit)
        .run_measured();
    assert_eq!(exit_of(&out), 0);
    match peak {
        Some(p) => {
            println!(
                "peak resident memory over two 2 GiB non-images: {} MB",
                p / 1_000_000
            );
            assert!(p < 100_000_000, "peak {p} bytes: the file was read");
        }
        None => skip("/usr/bin/time is not available to measure the peak memory"),
    }
    // A 2 GiB TIFF header is rejected from its length, not read: `too_large`.
    let tiff_head = b"II*\x00\x08\x00\x00\x00";
    let Some(_) = sparse_file(&t, "tiff/big.tif", tiff_head, gib2) else {
        return;
    };
    let out = Cmd::new()
        .args(["--json", "tiff"])
        .cwd(&t.root)
        .limit(limit)
        .run();
    assert_eq!(exit_of(&out), 3);
    assert_eq!(
        files_of(&json_of(&out)),
        vec![(
            shown(&walked("tiff", "big.tif")),
            "failed".into(),
            Some("larger than --max-size".into())
        )]
    );
}

#[test]
fn peak_memory_does_not_grow_with_the_number_of_files() {
    // 200 copies of a JPEG of about 2 MB: 400 MB of input, one file at a time.
    let mut segments = vec![report_inputs::exif_app1(&report_inputs::full_house_tiff())];
    for _ in 0..31 {
        segments.push(report_inputs::seg(0xFE, &vec![b'x'; 65_000]));
    }
    let big = report_inputs::jpeg(&segments);
    assert!(
        big.len() > 2_000_000 && big.len() < 2_100_000,
        "{}",
        big.len()
    );
    let t = Tree::new("memory");
    t.write("dir/f000.jpg", &big);
    for i in 1..200 {
        fs::copy(t.path("dir/f000.jpg"), t.path(&format!("dir/f{i:03}.jpg"))).expect("copy");
    }
    let (out, peak) = Cmd::new()
        .args(["--json", "dir"])
        .cwd(&t.root)
        .run_measured();
    assert_eq!(exit_of(&out), 1, "stderr: {}", out.err_text());
    assert_eq!(files_of(&json_of(&out)).len(), 200);
    match peak {
        Some(p) => {
            println!(
                "peak resident memory over 200 x {} bytes: {} MB",
                big.len(),
                p / 1_000_000
            );
            assert!(
                p < 100_000_000,
                "peak resident memory {p} bytes is not under 100 MB"
            );
        }
        None => skip("/usr/bin/time is not available to measure the peak memory"),
    }
}

// ── hostile names ───────────────────────────────────────────────────────────

const ALL_HOSTILE_NAMES: [&str; 11] = [
    "new\nline.png",
    "dq\".png",
    "co,mma.png",
    "semi;colon.png",
    "=eq.png",
    "@at.png",
    "+plus.png",
    "-minus.png",
    "rlo\u{202E}gnp.png",
    "invisible\u{200B}\u{FEFF}\u{AD}.png",
    "tab\there.png",
];

/// The names to create. Windows refuses a file name with a control character or
/// any of `< > : " / \\ | ? *`, so the names with a newline, a quote or a tab
/// are created on Unix only; every name Windows allows is still used there.
fn hostile_names() -> Vec<&'static str> {
    ALL_HOSTILE_NAMES
        .iter()
        .copied()
        .filter(|n| {
            cfg!(unix)
                || !n
                    .chars()
                    .any(|c| c.is_control() || "<>:\"/\\|?*".contains(c))
        })
        .collect()
}

/// What the CSV carries for a label (DEC-010 part 3): `safe_text`, and a
/// leading apostrophe when the text would start a spreadsheet formula.
fn csv_label(label: &[u8]) -> String {
    let text = naive_safe_text(label);
    if text.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{text}")
    } else {
        text
    }
}

fn assert_csv_is_well_formed(out: &Out, labels: &[Vec<u8>]) {
    let rows = parse_csv(&out.stdout).unwrap_or_else(|e| panic!("not strict CSV: {e}"));
    assert_eq!(rows.len(), labels.len() + 1, "header plus one row per file");
    assert!(rows.iter().all(|r| r.len() == 19));
    let mut got: Vec<String> = rows.iter().skip(1).map(|r| r[0].clone()).collect();
    let mut want: Vec<String> = labels.iter().map(|l| csv_label(l)).collect();
    got.sort();
    want.sort();
    assert_eq!(got, want);
    // No label cell starts a formula.
    for label in &got {
        assert!(
            !label.starts_with(['=', '+', '-', '@', '\t', '\r']),
            "{label:?}"
        );
    }
}

#[test]
fn hostile_file_names_give_well_formed_json_and_csv() {
    let t = Tree::new("hostile");
    let names = hostile_names();
    // Unix keeps all eleven; Windows loses the three it cannot create.
    assert_eq!(names.len(), if cfg!(unix) { 11 } else { 8 });
    for name in &names {
        t.write(&format!("dir/{name}"), &png());
    }
    // In a walk: labels are `dir`, the platform's separator and the name.
    let labels: Vec<Vec<u8>> = names
        .iter()
        .map(|n| walked("dir", n).into_bytes())
        .collect();
    let json = Cmd::new().args(["--json", "dir"]).cwd(&t.root).run();
    assert_eq!(exit_of(&json), 0, "{}", json.err_text());
    let mut got: Vec<String> = files_of(&json_of(&json)).into_iter().map(|f| f.0).collect();
    let mut want: Vec<String> = labels.iter().map(|l| naive_safe_text(l)).collect();
    got.sort();
    want.sort();
    assert_eq!(got, want, "the JSON label is safe_text of the name");
    let csv = Cmd::new().args(["--csv", "dir"]).cwd(&t.root).run();
    assert_eq!(exit_of(&csv), 0);
    assert_csv_is_well_formed(&csv, &labels);
    // And the text report has no raw control or bidi characters.
    let text = Cmd::new().args(["dir"]).cwd(&t.root).run().text();
    assert!(
        text.chars().all(|c| !c.is_control() || c == '\n'),
        "a control character leaked"
    );
    assert!(!text.contains('\u{202E}') && !text.contains('\u{200B}') && !text.contains('\u{FEFF}'));
    // Named directly from inside `dir`, the label starts with the hostile
    // character (a formula start): the CSV quotes it. `--` lets a path start
    // with `-`.
    let inside: Vec<&str> = names
        .iter()
        .copied()
        .filter(|n| !n.contains('\n'))
        .collect();
    let mut a2 = vec!["--csv", "--"];
    a2.extend(inside.iter().copied());
    let out = Cmd::new().args(&a2).cwd(&t.path("dir")).run();
    assert_eq!(exit_of(&out), 0, "{}", out.err_text());
    let labels: Vec<Vec<u8>> = inside.iter().map(|n| n.as_bytes().to_vec()).collect();
    assert_csv_is_well_formed(&out, &labels);
    let formula_starts = inside
        .iter()
        .filter(|n| n.starts_with(['=', '@', '+', '-']))
        .count();
    assert_eq!(formula_starts, 4);
    let json = Cmd::new()
        .args(["--json", "--"])
        .args(&inside)
        .cwd(&t.path("dir"))
        .run();
    let mut got: Vec<String> = files_of(&json_of(&json)).into_iter().map(|f| f.0).collect();
    let mut want: Vec<String> = labels.iter().map(|l| naive_safe_text(l)).collect();
    got.sort();
    want.sort();
    assert_eq!(got, want);
}

#[cfg(unix)]
#[test]
fn invalid_utf8_file_names_are_escaped() {
    use std::os::unix::ffi::OsStrExt;
    let t = Tree::new("badutf8");
    let name: &[u8] = b"bad\xFF\xFE.png";
    let path = t.path("dir");
    fs::create_dir_all(&path).expect("mkdir");
    let file = path.join(std::ffi::OsStr::from_bytes(name));
    if fs::write(&file, png()).is_err() {
        // macOS filesystems refuse non-UTF-8 names; Linux must accept them.
        println!("SKIP: this filesystem refuses an invalid UTF-8 file name");
        assert!(
            cfg!(target_os = "macos")
                || std::env::var("DIAMOND_EXIF_REQUIRE_CLI_FS").as_deref() != Ok("1"),
            "DIAMOND_EXIF_REQUIRE_CLI_FS=1 and an invalid UTF-8 name is refused"
        );
        return;
    }
    let out = Cmd::new().args(["--json", "dir"]).cwd(&t.root).run();
    assert_eq!(exit_of(&out), 0);
    let files = files_of(&json_of(&out));
    let mut label = b"dir/".to_vec();
    label.extend_from_slice(name);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].0, naive_safe_text(&label));
    assert!(files[0].0.contains("\\xff\\xfe"), "{}", files[0].0);
    let csv = Cmd::new().args(["--csv", "dir"]).cwd(&t.root).run();
    assert_csv_is_well_formed(&csv, &[label]);
}

// ── no panic ────────────────────────────────────────────────────────────────

#[test]
fn no_seed_makes_the_binary_panic() {
    // Every committed seed of every fuzz target, written as a file.
    let seeds = Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds");
    let t = Tree::new("seeds");
    let mut n = 0usize;
    for target in fs::read_dir(&seeds).expect("fuzz/seeds") {
        let target = target.expect("entry");
        for seed in fs::read_dir(target.path()).expect("target dir") {
            let seed = seed.expect("entry");
            let name = format!(
                "{}-{}",
                target.file_name().to_string_lossy(),
                seed.file_name().to_string_lossy()
            );
            fs::copy(seed.path(), t.path(&format!("seeds/{name}")))
                .or_else(|_| {
                    fs::create_dir_all(t.path("seeds"))
                        .and_then(|()| fs::copy(seed.path(), t.path(&format!("seeds/{name}"))))
                })
                .expect("copy a seed");
            n += 1;
        }
    }
    assert!(n >= 150, "only {n} seeds found");
    for format in ["text", "json", "csv"] {
        for extra in [&[][..], &["--strict"], &["--policy", "none"]] {
            let mut args = vec![
                "--format",
                format,
                "--inventory",
                "--values",
                "--policy",
                "everything",
            ];
            if !extra.is_empty() {
                args.retain(|a| *a != "everything" && *a != "--policy");
                args.extend_from_slice(extra);
            }
            args.push("seeds");
            let out = Cmd::new().args(&args).cwd(&t.root).run();
            let code = out
                .code
                .unwrap_or_else(|| panic!("killed by a signal: {args:?}"));
            assert!(
                [0, 1, 3].contains(&code),
                "{args:?} exited {code}; stderr: {}",
                out.err_text()
            );
            assert_ne!(code, 101);
            assert!(out.stderr.is_empty(), "{args:?}: {}", out.err_text());
            assert!(!out.stdout.is_empty());
        }
    }
    println!("{n} seeds over 9 invocations");
}

// ── SPEC-019 / DEC-012: the new structures through the binary ──────────────

/// The SPEC-019 fixtures, as files: the Multi-Picture file, the split
/// Photoshop file, an APP10 segment, a comment and a trailer. The binary prints
/// the new regions in every format, equal to the library's own render, and the
/// strict checkers accept the JSON and the CSV. The new findings are Medium, so
/// the default `--fail-on high` is unaffected (exit 0) and `--fail-on medium`
/// exits 1.
#[test]
fn the_new_structures_print_in_every_format_and_the_exit_codes_are_unchanged() {
    let t = Tree::new("dec012");
    let files: [(&str, Vec<u8>); 5] = [
        ("a-mpo.jpg", real_shapes::mpo_two(false)),
        ("b-split.jpg", real_shapes::split_app13()),
        ("c-arot.jpg", real_shapes::app10_arot()),
        ("d-com.jpg", real_shapes::com_segment()),
        ("e-trailer.jpg", real_shapes::trailer_313()),
    ];
    for (name, bytes) in &files {
        t.write(&format!("dir/{name}"), bytes);
    }
    let entries: Vec<(String, Exp)> = files
        .iter()
        .map(|(n, b)| (walked("dir", n), Exp::Bytes(b.clone())))
        .collect();
    let list: Vec<(&str, Exp)> = entries
        .iter()
        .map(|(n, e)| {
            (
                n.as_str(),
                match e {
                    Exp::Bytes(b) => Exp::Bytes(b.clone()),
                    Exp::Fail(r, d) => Exp::Fail(*r, d),
                },
            )
        })
        .collect();
    let opts = RenderOptions {
        policy: Some(StripPolicy::AllPii),
        inventory: true,
        values: false,
    };
    for (flag, format) in [
        ("text", Format::Text),
        ("json", Format::Json),
        ("csv", Format::Csv),
    ] {
        let out = Cmd::new()
            .args(["--format", flag, "--inventory", "dir"])
            .cwd(&t.root)
            .run();
        // Medium findings and no failure: the default --fail-on high is 0.
        assert_eq!(exit_of(&out), 0, "{flag}: {}", out.err_text());
        assert_eq!(out.text(), expect(format, opts, &list), "{flag}");
        let text = out.text();
        for name in ["embedded_image", "other_segment"] {
            assert!(text.contains(name), "{flag}: no {name}");
        }
        for region in ["trailer", "other_app", "comment"] {
            assert!(text.contains(region), "{flag}: no {region} region");
        }
    }
    // The strict checkers accept the JSON and the CSV.
    let out = Cmd::new()
        .args(["--json", "--inventory", "dir"])
        .cwd(&t.root)
        .run();
    let j = json_of(&out);
    assert_eq!(j.get("schema_version").and_then(J::as_uint), Some(2));
    let out = Cmd::new()
        .args(["--csv", "--inventory", "dir"])
        .cwd(&t.root)
        .run();
    let rows = parse_csv(&out.stdout).unwrap_or_else(|e| panic!("not strict CSV: {e}"));
    assert!(rows.iter().all(|r| r.len() == 19));
    let regions: Vec<&str> = rows.iter().map(|r| r[11].as_str()).collect();
    for want in ["embedded_image", "trailer", "other_app", "comment", "iptc"] {
        assert!(
            regions.contains(&want),
            "no {want} in the CSV region column"
        );
    }
    // The thresholds: the new findings are Medium.
    let out = Cmd::new()
        .args(["--fail-on", "medium", "dir"])
        .cwd(&t.root)
        .run();
    assert_eq!(exit_of(&out), 1);
    let out = Cmd::new()
        .args(["--fail-on", "high", "dir"])
        .cwd(&t.root)
        .run();
    assert_eq!(exit_of(&out), 0);
}

// ── PNG and WebP (SPEC-032, DEC-020) ────────────────────────────────────────

/// A big-endian TIFF whose IFD0 points at a GPS IFD holding `GPSLatitudeRef`.
fn tiff_with_gps() -> Vec<u8> {
    let mut d = b"MM\x00\x2A\x00\x00\x00\x08".to_vec();
    d.extend_from_slice(&[0, 1, 0x88, 0x25, 0, 4, 0, 0, 0, 1, 0, 0, 0, 26]);
    d.extend_from_slice(&[0, 0, 0, 0]);
    d.extend_from_slice(&[0, 1, 0, 1, 0, 2, 0, 0, 0, 2, b'N', 0, 0, 0]);
    d.extend_from_slice(&[0, 0, 0, 0]);
    d
}

fn png_around(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut all = vec![png_shapes::ihdr()];
    all.extend_from_slice(parts);
    all.push(png_shapes::idat());
    all.push(png_shapes::iend());
    png_shapes::png(&all)
}

/// What a `--json` run said about its one file.
struct One {
    out: Out,
    status: String,
    container: String,
    categories: Vec<String>,
    strippable: Option<bool>,
}

fn one_file(t: &Tree, name: &str) -> One {
    let out = Cmd::new().args(["--json", name]).cwd(&t.root).run();
    let j = json_of(&out);
    let f = j.get("files").and_then(J::as_arr).expect("files")[0].clone();
    let status = f
        .get("status")
        .and_then(J::as_str)
        .expect("status")
        .to_string();
    let container = f
        .get("container")
        .and_then(J::as_str)
        .unwrap_or("")
        .to_string();
    let categories: Vec<String> = f
        .get("findings")
        .and_then(J::as_arr)
        .expect("findings")
        .iter()
        .map(|x| {
            x.get("category")
                .and_then(J::as_str)
                .expect("category")
                .to_string()
        })
        .collect();
    let strippable = f
        .get("preview")
        .and_then(|p| p.get("strippable"))
        .and_then(|b| match b {
            J::Bool(v) => Some(*v),
            _ => None,
        });
    One {
        out,
        status,
        container,
        categories,
        strippable,
    }
}

#[test]
fn a_png_with_gps_in_exif_exits_with_the_findings_code() {
    let t = Tree::new("png-gps");
    t.write(
        "gps.png",
        &png_around(&[png_shapes::exif_chunk(&tiff_with_gps())]),
    );
    let r = one_file(&t, "gps.png");
    assert_eq!(exit_of(&r.out), 1, "{}", r.out.text());
    assert_eq!((r.status.as_str(), r.container.as_str()), ("ok", "png"));
    assert!(
        r.categories.iter().any(|c| c == "gps"),
        "{:?}",
        r.categories
    );
    // SPEC-039: the audit is real and the preview now counts removals.
    assert_eq!(r.strippable, Some(true));
    let text = Cmd::new().args(["gps.png"]).cwd(&t.root).run();
    assert!(!text.text().contains("not strippable"), "{}", text.text());
    assert!(
        text.text().contains("removed 1, kept 0, kept_unread 0"),
        "{}",
        text.text()
    );
    assert!(
        !text
            .text()
            .contains("has not been checked against ExifTool"),
        "no ExifTool-unchecked wording remains"
    );
}

#[test]
fn a_clean_png_and_a_clean_webp_are_ok_and_exit_zero() {
    let t = Tree::new("png-clean");
    t.write("a.png", &png_shapes::minimal());
    t.write("b.webp", &webp_shapes::minimal());
    for (name, container) in [("a.png", "png"), ("b.webp", "webp")] {
        let r = one_file(&t, name);
        assert_eq!(exit_of(&r.out), 0, "{name}: {}", r.out.text());
        assert_eq!(
            (r.status.as_str(), r.container.as_str()),
            ("ok", container),
            "{name}"
        );
        assert!(r.categories.is_empty(), "{name}: {:?}", r.categories);
    }
}

#[test]
fn a_webp_with_unreadable_or_odd_metadata_is_not_ok() {
    let t = Tree::new("webp-bad");
    // An EXIF chunk whose payload is not a TIFF: unreadable metadata. DEC-010
    // part 5 names that status `unreadable` (a failed block): exit 3.
    let junk = webp_shapes::riff(&[
        webp_shapes::vp8x(webp_shapes::FLAG_EXIF, 1, 1),
        webp_shapes::vp8l(),
        webp_shapes::exif_chunk(b"not a tiff payload"),
    ]);
    t.write("junk.webp", &junk);
    let r = one_file(&t, "junk.webp");
    assert_eq!(
        (r.status.as_str(), r.container.as_str()),
        ("unreadable", "webp")
    );
    assert_eq!(exit_of(&r.out), 3, "{}", r.out.text());
    // A walk issue only (the VP8X flag disagrees with the EXIF chunk): status
    // `issues`; exit 0 without --strict, 3 with it.
    let odd = webp_shapes::riff(&[
        webp_shapes::vp8x(0, 1, 1),
        webp_shapes::vp8l(),
        webp_shapes::exif_chunk(&webp_shapes::exif_with_make()),
    ]);
    t.write("odd.webp", &odd);
    let r = one_file(&t, "odd.webp");
    assert_eq!(r.status, "issues", "{}", r.out.text());
    assert_eq!(exit_of(&r.out), 0);
    let strict = Cmd::new().args(["--strict", "odd.webp"]).cwd(&t.root).run();
    assert_eq!(exit_of(&strict), 3);
}

/// DEC-020 clause 5: an ImageMagick raw profile can hold Exif with GPS that
/// ExifTool decodes and the audit does not, so it is never `ok`: status
/// `unreadable`, exit 3 (the incomplete code), with or without `--strict`.
#[test]
fn a_png_raw_profile_is_unreadable_and_exits_three() {
    let t = Tree::new("png-raw-profile");
    // The body is not decoded by the audit; this is what ImageMagick writes.
    let body: &[u8] = b"\nexif\n        26\n4578696600004d4d002a00000008\n";
    let files: Vec<(&str, Vec<u8>)> = vec![
        (
            "text.png",
            png_around(&[png_shapes::text(b"Raw profile type exif", body)]),
        ),
        (
            "ztxt.png",
            png_around(&[png_shapes::ztxt(b"Raw profile type exif", body)]),
        ),
        (
            "text-beside-exif.png",
            png_around(&[
                png_shapes::exif_chunk(&png_shapes::exif_with_make()),
                png_shapes::text(b"Raw profile type exif", body),
            ]),
        ),
        (
            "ztxt-beside-exif.png",
            png_around(&[
                png_shapes::exif_chunk(&png_shapes::exif_with_make()),
                png_shapes::ztxt(b"Raw profile type exif", body),
            ]),
        ),
    ];
    for (name, bytes) in files {
        t.write(name, &bytes);
        let r = one_file(&t, name);
        assert_eq!(
            (r.status.as_str(), r.container.as_str()),
            ("unreadable", "png"),
            "{name}"
        );
        assert!(
            r.categories.iter().any(|c| c == "other_segment"),
            "{name}: {:?}",
            r.categories
        );
        assert_eq!(exit_of(&r.out), 3, "{name}: {}", r.out.text());
        let strict = Cmd::new().args(["--strict", name]).cwd(&t.root).run();
        assert_eq!(exit_of(&strict), 3, "{name} --strict");
    }
}

/// DEC-020 amendment of 2026-11-24: `strippable` is true for JPEG, TIFF, PNG
/// and WebP, so every other file says false in JSON, including the
/// containers the audit does not read at all.
#[test]
fn strippable_is_false_in_json_for_every_kind_but_jpeg_tiff_png_and_webp() {
    let t = Tree::new("strippable");
    let files: Vec<(&str, Vec<u8>, bool)> = vec![
        ("a.tif", low_only(), true),
        ("a.jpg", house(), true),
        ("a.png", png_shapes::minimal(), true),
        ("a.webp", webp_shapes::minimal(), true),
        (
            "a.gif",
            b"GIF89a\x01\x00\x01\x00\x00\x00\x00;".to_vec(),
            false,
        ),
        (
            "a.heic",
            b"\x00\x00\x00\x18ftypheic\x00\x00\x00\x00".to_vec(),
            false,
        ),
        ("a.btf", b"II+\x00\x08\x00\x00\x00".to_vec(), false),
        ("empty.bin", Vec::new(), false),
        ("unknown.bin", b"hello, world".to_vec(), false),
    ];
    for (name, bytes, want) in files {
        t.write(name, &bytes);
        let out = Cmd::new()
            .args(["--json", "--policy", "all-pii", name])
            .cwd(&t.root)
            .run();
        let j = json_of(&out);
        let f = j.get("files").and_then(J::as_arr).expect("files")[0].clone();
        let got = f
            .get("preview")
            .and_then(|p| p.get("strippable"))
            .and_then(|b| match b {
                J::Bool(v) => Some(*v),
                _ => None,
            });
        assert_eq!(got, Some(want), "{name}: {}", out.text());
    }
}

/// A named HEIC oracle fixture (`tests/support/oracle_heic.rs`).
fn heic_fixture(name: &str) -> Vec<u8> {
    oracle_heic::fixtures()
        .into_iter()
        .find(|(n, _)| n == name)
        .map(|(_, b)| b)
        .unwrap_or_else(|| panic!("no HEIC fixture named {name}"))
}

/// SPEC-063 (DEC-020 amendment of 2026-12-17): a HEIC is audited, not
/// `unsupported`; read-only, so its preview is never strippable; a HEIC with
/// GPS exits with the findings code; one with an unread box is not clean (a
/// counted box is a failed block, so its status is `unreadable`, as for a WebP
/// carrier); GIF is still `unsupported`.
#[test]
fn a_heic_is_audited_and_read_only_and_gif_is_still_unsupported() {
    let t = Tree::new("heic");
    t.write("gps.heic", &heic_fixture("heic-exif-basic"));
    let r = one_file(&t, "gps.heic");
    assert_eq!(exit_of(&r.out), 1, "{}", r.out.text());
    assert_eq!((r.status.as_str(), r.container.as_str()), ("ok", "heic"));
    assert!(
        r.categories.iter().any(|c| c == "gps"),
        "{:?}",
        r.categories
    );
    assert_eq!(r.strippable, Some(false));
    let text = Cmd::new().args(["gps.heic"]).cwd(&t.root).run();
    assert!(text.text().contains("not strippable"), "{}", text.text());

    // No GPS: reported by its findings, exit 0 (the default threshold is
    // `high`: a make is low).
    t.write("make.heic", &heic_fixture("heic-exif-basic-be"));
    let r = one_file(&t, "make.heic");
    assert_eq!((r.status.as_str(), r.container.as_str()), ("ok", "heic"));
    assert!(!r.categories.is_empty());
    assert!(!r.categories.iter().any(|c| c == "gps"));
    assert_eq!(exit_of(&r.out), 0, "{}", r.out.text());

    // A box the audit counts but does not decode: never clean, and the exit
    // code says the run was incomplete.
    t.write("mak.heic", &heic_fixture("heic-moov-mak"));
    let r = one_file(&t, "mak.heic");
    assert_eq!(
        (r.status.as_str(), r.container.as_str()),
        ("unreadable", "heic")
    );
    assert_eq!(r.categories, ["camera_model"]);
    assert_eq!(exit_of(&r.out), 3, "{}", r.out.text());

    // GPS in a box outside the items: a finding, and the file is not clean.
    t.write("xyz.heic", &heic_fixture("heic-moov-xyz"));
    let r = one_file(&t, "xyz.heic");
    assert_eq!(r.categories, ["gps"]);
    assert_eq!(r.status, "unreadable");

    // GIF is still not read.
    t.write("a.gif", b"GIF89a\x01\0\x01\0\0\0\0;");
    let r = one_file(&t, "a.gif");
    assert_eq!(exit_of(&r.out), 0);
    assert_eq!(
        (r.status.as_str(), r.container.as_str(), r.categories.len()),
        ("unsupported", "gif", 0)
    );
}

#[test]
fn png_obeys_the_size_cap() {
    let t = Tree::new("png-cap");
    // A PNG over --max-size is a failure like a TIFF or a JPEG.
    let png = png_shapes::minimal();
    t.write("big.png", &png);
    let cap = (png.len() - 1).to_string();
    let out = Cmd::new()
        .args(["--json", "--max-size", &cap, "big.png"])
        .cwd(&t.root)
        .run();
    assert_eq!(exit_of(&out), 3);
    assert_eq!(
        files_of(&json_of(&out)),
        vec![(
            "big.png".to_string(),
            "failed".to_string(),
            Some("larger than --max-size".to_string())
        )]
    );
}
