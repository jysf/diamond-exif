//! SPEC-053: every ExifTool output that a test compares or records is decoded
//! by the one `decode_lossless` (`tests/support/tools.rs`); a lossy decode that
//! remains is marked `lossy-ok: <reason>` and the reason is one of two.
//!
//! The guard reads every `.rs` file under `tests/` and `examples/` at test
//! time, so a new file is covered without a list.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

/// The call shape that is checked. Built with `concat!` so this file's own
/// source does not hold it.
const LOSSY_CALL: &str = concat!("from_utf8", "_lossy(");
const MARK: &str = "lossy-ok:";
const REASONS: [&str; 2] = ["not ExifTool output", "diagnostic only"];
const DEFINITION: &str = concat!("fn decode", "_lossless(");
const DEFINITION_FILE: &str = "tests/support/tools.rs";

/// Every `.rs` file under `tests/` and `examples/`: (path relative to the
/// manifest, text).
fn scan() -> Vec<(String, String)> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
            .map(|e| e.unwrap().path())
            .collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut paths = Vec::new();
    for top in ["tests", "examples"] {
        walk(&root.join(top), &mut paths);
    }
    paths
        .into_iter()
        .map(|p| {
            let rel = p
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let text = std::fs::read_to_string(&p)
                .unwrap_or_else(|e| panic!("cannot read {}: {e}", p.display()));
            (rel, text)
        })
        .collect()
}

/// Whether a line defines the function, as opposed to naming it in a string or
/// a comment (the SPEC-026 and SPEC-051 guards hold it as a needle).
fn defines(line: &str) -> bool {
    let t = line.trim_start();
    t.strip_prefix("pub ").unwrap_or(t).starts_with(DEFINITION)
}

/// The faults in one file's text: an unmarked lossy decode, a mark with another
/// reason, a definition of `decode_lossless` outside `tests/support/tools.rs`.
fn lossy_faults(file: &str, text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut faults = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let n = i + 1;
        if line.contains(LOSSY_CALL) {
            let mark_line = if line.contains(MARK) {
                Some(*line)
            } else if i > 0 && lines[i - 1].contains(MARK) {
                Some(lines[i - 1])
            } else {
                None
            };
            match mark_line {
                None => faults.push(format!("{file}:{n}: lossy decode without {MARK}")),
                Some(m) => {
                    let reason = m.split_once(MARK).unwrap().1.trim_start();
                    if !REASONS.iter().any(|r| reason.starts_with(r)) {
                        faults.push(format!(
                            "{file}:{n}: {MARK} reason is neither {REASONS:?}: {reason}"
                        ));
                    }
                }
            }
        }
        if file != DEFINITION_FILE && defines(line) {
            faults.push(format!(
                "{file}:{n}: defines decode_lossless outside {DEFINITION_FILE}"
            ));
        }
    }
    faults
}

/// A planted text for a mark-and-call pair; built so this file's source holds
/// no call shape.
fn plant(prefix: &str) -> String {
    format!("{prefix}\nlet s = String::{LOSSY_CALL}&x);\n")
}

#[test]
fn every_lossy_decode_is_marked() {
    let faults: Vec<String> = scan()
        .iter()
        .flat_map(|(f, t)| lossy_faults(f, t))
        .collect();
    assert!(
        faults.is_empty(),
        "{} unmarked or mis-marked lossy decode(s):\n{}",
        faults.len(),
        faults.join("\n")
    );
}

#[test]
fn decode_lossless_has_one_definition() {
    let files = scan();
    let defining: Vec<&str> = files
        .iter()
        .filter(|(_, t)| t.lines().any(defines))
        .map(|(f, _)| f.as_str())
        .collect();
    assert_eq!(
        defining,
        [DEFINITION_FILE],
        "exactly one file defines decode_lossless, and it is {DEFINITION_FILE}"
    );
}

#[test]
fn the_guard_is_red_on_a_planted_lossy_decode() {
    // An unmarked lossy decode is caught, naming the file.
    let faults = lossy_faults("tests/planted.rs", &plant(""));
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].contains("tests/planted.rs"), "{faults:?}");
    // A marked one passes, with the mark on the line above or the same line.
    let above = plant("// lossy-ok: not ExifTool output (our own child)");
    assert!(lossy_faults("tests/planted.rs", &above).is_empty());
    let same = format!("let s = String::{LOSSY_CALL}&x); // lossy-ok: diagnostic only\n");
    assert!(lossy_faults("tests/planted.rs", &same).is_empty());
    // A mark far above does not count.
    let far = plant("// lossy-ok: diagnostic only\n\n");
    assert_eq!(lossy_faults("tests/planted.rs", &far).len(), 1);
    // A mark with another reason is caught.
    let other = plant("// lossy-ok: it is fine");
    let faults = lossy_faults("tests/planted.rs", &other);
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].contains("reason"), "{faults:?}");
    // A second definition is caught, the real one is not.
    let second = format!("pub {DEFINITION}bytes: &[u8]) -> String {{ todo!() }}\n");
    assert_eq!(lossy_faults("tests/second.rs", &second).len(), 1);
    assert!(lossy_faults(DEFINITION_FILE, &second).is_empty());
}

#[test]
fn the_guard_sees_every_file() {
    let files = scan();
    assert!(files.len() >= 80, "scanned only {} files", files.len());
    for must in [DEFINITION_FILE, "examples/oracle_record.rs"] {
        assert!(files.iter().any(|(f, _)| f == must), "{must} not scanned");
    }
    // Every lossy call is marked (`every_lossy_decode_is_marked`), so the calls
    // are the marked lines.
    let marked: usize = files
        .iter()
        .flat_map(|(_, t)| t.lines())
        .filter(|l| l.contains(LOSSY_CALL))
        .count();
    println!("scanned {} files, {marked} marked lines", files.len());
    assert!(marked >= 70, "only {marked} marked lines");
}
