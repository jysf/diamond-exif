//! Static checks on `README.md` (SPEC-083). std only. Each check is a function
//! over the README text that returns its problems, each prefixed with the
//! check's name, so the red proofs at the bottom can mutate a copy of the text
//! and require the right check to fail by name, and every other check to still
//! pass (lesson `a-red-test-must-trip-only-its-own-check`; constraint
//! `oracle-must-be-shown-red`).
//!
//! What it holds:
//! - `[help]`: the README's `Usage: exif-audit` block is `exif-audit --help`;
//! - `[rows]`: every test file the parity table names exists, and every
//!   `cargo test --test NAME` names a file that exists;
//! - `[coverage]`: every `tests/*_oracle.rs` and `tests/*_live.rs` is cited in
//!   the parity table, so a new oracle file has to be added to the README;
//! - `[pin]`: the parity section names the ExifTool version `ci.yml` pins;
//! - `[synthetic]`: the parity section says the corpus is synthetic;
//! - `[example]`: the README's `rust` block under `## Server example` occurs
//!   verbatim in `examples/axum_upload.rs`.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const PARITY: &str = "## Parity with ExifTool";
const SERVER: &str = "## Server example";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

/// The lines of the `## heading` section: from the heading to the next `## `
/// heading (or the end). `None` when the heading is absent.
fn section<'a>(text: &'a str, heading: &str) -> Option<&'a str> {
    let start = text.find(&format!("\n{heading}\n")).map(|i| i + 1)?;
    let rest = text.get(start + heading.len()..)?;
    let end = rest
        .find("\n## ")
        .map_or(text.len(), |i| start + heading.len() + i);
    text.get(start..end)
}

/// The text of the first fenced block in `text` whose fence line is exactly
/// `fence` and whose first line starts with `first` (`""` for any).
fn fenced<'a>(text: &'a str, fence: &str, first: &str) -> Option<&'a str> {
    let open = format!("\n{fence}\n");
    let mut from = 0;
    while let Some(i) = text.get(from..)?.find(&open) {
        let body_start = from + i + open.len();
        let body = text.get(body_start..)?;
        let end = body.find("\n```")?;
        let block = body.get(..end)?;
        if block.starts_with(first) {
            return Some(block);
        }
        from = body_start + end;
    }
    None
}

/// The table rows (lines starting `|`) of a section.
fn table_rows(sec: &str) -> Vec<&str> {
    sec.lines().filter(|l| l.starts_with('|')).collect()
}

/// Every `tests/NAME.rs` named in `text`: NAME.
fn cited_test_files(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("tests/") {
        let after = rest.get(i + "tests/".len()..).unwrap_or("");
        let name: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if after
            .get(name.len()..)
            .is_some_and(|r| r.starts_with(".rs"))
            && !name.is_empty()
        {
            out.push(name);
        }
        rest = after;
    }
    out
}

/// Every `--test NAME` named in `text` (so `cargo test --test a --test b` names
/// both): NAME.
fn cited_test_runs(text: &str) -> Vec<String> {
    let key = "--test ";
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find(key) {
        let after = rest.get(i + key.len()..).unwrap_or("");
        let name: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        out.push(name);
        rest = after;
    }
    out
}

fn test_file_exists(name: &str) -> bool {
    root().join("tests").join(format!("{name}.rs")).is_file()
}

/// The names of `tests/*_oracle.rs` and `tests/*_live.rs`, sorted.
fn oracle_files() -> Vec<String> {
    let mut out = Vec::new();
    let dir = fs::read_dir(root().join("tests")).unwrap_or_else(|e| panic!("tests/: {e}"));
    for entry in dir.flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        if let Some(stem) = file.strip_suffix(".rs") {
            if stem.ends_with("_oracle") || stem.ends_with("_live") {
                out.push(stem.to_string());
            }
        }
    }
    out.sort();
    out
}

/// The ExifTool version `ci.yml` pins: the value of `EXIFTOOL_VERSION`.
fn pinned_exiftool() -> String {
    let ci = read(".github/workflows/ci.yml");
    let line = ci
        .lines()
        .find(|l| l.trim_start().starts_with("EXIFTOOL_VERSION:"))
        .unwrap_or_else(|| panic!("ci.yml has no EXIFTOOL_VERSION"));
    line.split_once(':')
        .map(|(_, v)| v.trim().trim_matches('"').to_string())
        .unwrap_or_default()
}

// ── the checks ──────────────────────────────────────────────────────────────

/// `[help]`: the README's `text` block that starts `Usage: exif-audit` equals
/// `help`, after trimming one trailing newline from each.
fn help_problems(readme: &str, help: &str) -> Vec<String> {
    let Some(block) = fenced(readme, "```text", "Usage: exif-audit") else {
        return vec!["[help] README has no ```text block starting `Usage: exif-audit`".into()];
    };
    let want = help.strip_suffix('\n').unwrap_or(help);
    let got = block.strip_suffix('\n').unwrap_or(block);
    if got == want {
        return Vec::new();
    }
    let line = got
        .lines()
        .zip(want.lines())
        .position(|(a, b)| a != b)
        .unwrap_or_else(|| got.lines().count().min(want.lines().count()));
    vec![format!(
        "[help] README's help block differs from `exif-audit --help` at line {}: README {:?}, binary {:?}",
        line + 1,
        got.lines().nth(line).unwrap_or("<end>"),
        want.lines().nth(line).unwrap_or("<end>")
    )]
}

/// `[rows]`: the test files and `cargo test --test` names the parity table
/// cites all exist.
fn rows_problems(readme: &str) -> Vec<String> {
    let Some(sec) = section(readme, PARITY) else {
        return vec![format!("[rows] README has no `{PARITY}` section")];
    };
    let rows = table_rows(sec);
    if rows.is_empty() {
        return vec!["[rows] the parity section has no table".into()];
    }
    let mut p = Vec::new();
    for row in rows {
        for name in cited_test_files(row) {
            if !test_file_exists(&name) {
                p.push(format!(
                    "[rows] the table cites tests/{name}.rs, which does not exist"
                ));
            }
        }
        for name in cited_test_runs(row) {
            if !test_file_exists(&name) {
                p.push(format!(
                    "[rows] the table runs `cargo test --test {name}`, which names no file"
                ));
            }
        }
    }
    p
}

/// `[coverage]`: every oracle and live file is cited in the parity table.
fn coverage_problems(readme: &str, files: &[String]) -> Vec<String> {
    let Some(sec) = section(readme, PARITY) else {
        return vec![format!("[coverage] README has no `{PARITY}` section")];
    };
    let mut cited: Vec<String> = Vec::new();
    for row in table_rows(sec) {
        cited.extend(cited_test_files(row));
    }
    files
        .iter()
        .filter(|f| !cited.contains(f))
        .map(|f| format!("[coverage] tests/{f}.rs is not cited in the parity table"))
        .collect()
}

/// `[pin]`: the parity section names ExifTool `version`.
fn pin_problems(readme: &str, version: &str) -> Vec<String> {
    match section(readme, PARITY) {
        None => vec![format!("[pin] README has no `{PARITY}` section")],
        Some(sec) if sec.contains(&format!("ExifTool {version}")) => Vec::new(),
        Some(_) => vec![format!(
            "[pin] the parity section does not name `ExifTool {version}` (the version ci.yml pins)"
        )],
    }
}

/// `[synthetic]`: the parity section says the corpus is synthetic.
fn synthetic_problems(readme: &str) -> Vec<String> {
    match section(readme, PARITY) {
        None => vec![format!("[synthetic] README has no `{PARITY}` section")],
        Some(sec) if sec.contains("synthetic") => Vec::new(),
        Some(_) => vec!["[synthetic] the parity section never says `synthetic`".into()],
    }
}

/// `[example]`: the README's `rust` block under `## Server example` occurs in
/// the example file.
fn example_problems(readme: &str, example: &str) -> Vec<String> {
    let Some(sec) = section(readme, SERVER) else {
        return vec![format!("[example] README has no `{SERVER}` section")];
    };
    let Some(block) = fenced(sec, "```rust", "") else {
        return vec!["[example] the server section has no ```rust block".into()];
    };
    if example.contains(block) {
        Vec::new()
    } else {
        vec!["[example] the README's rust block does not occur in examples/axum_upload.rs".into()]
    }
}

fn help_text() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_exif-audit"))
        .arg("--help")
        .output()
        .unwrap_or_else(|e| panic!("cannot run exif-audit --help: {e}"));
    assert!(out.status.success(), "exif-audit --help failed");
    String::from_utf8(out.stdout).unwrap_or_else(|e| panic!("help is not UTF-8: {e}"))
}

fn example_text() -> String {
    // Absent is a failure of the check, not of the harness.
    fs::read_to_string(root().join("examples/axum_upload.rs")).unwrap_or_default()
}

/// Every check on one README text, as `(check, problems)`.
fn all_problems(readme: &str) -> Vec<(&'static str, Vec<String>)> {
    vec![
        ("help", help_problems(readme, &help_text())),
        ("rows", rows_problems(readme)),
        ("coverage", coverage_problems(readme, &oracle_files())),
        ("pin", pin_problems(readme, &pinned_exiftool())),
        ("synthetic", synthetic_problems(readme)),
        ("example", example_problems(readme, &example_text())),
    ]
}

// ── the checks, on HEAD ─────────────────────────────────────────────────────

#[test]
fn the_cli_help_block_is_the_binarys_help() {
    let p = help_problems(&read("README.md"), &help_text());
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn every_evidence_row_names_files_that_exist() {
    let p = rows_problems(&read("README.md"));
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn every_oracle_file_is_cited_in_the_table() {
    let p = coverage_problems(&read("README.md"), &oracle_files());
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn the_parity_section_names_the_pinned_exiftool() {
    let p = pin_problems(&read("README.md"), &pinned_exiftool());
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn the_parity_section_says_the_corpus_is_synthetic() {
    let p = synthetic_problems(&read("README.md"));
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn the_readme_server_example_is_the_example_file() {
    let p = example_problems(&read("README.md"), &example_text());
    assert!(p.is_empty(), "{p:#?}");
}

// ── red proofs ──────────────────────────────────────────────────────────────
// Each is a mutated copy of the real README. The control (the unmutated text
// passes every check) comes first, so a red cannot come from a broken harness;
// then the mutation must apply, the one check must fail NAMING what was
// broken, and every other check must still pass.

fn assert_control() {
    for (check, p) in all_problems(&read("README.md")) {
        assert!(
            p.is_empty(),
            "control: {check} fails on the real README: {p:#?}"
        );
    }
}

/// `mutant` must fail exactly `check`, with a problem starting `[check]` and
/// containing `needle`; every other check passes.
fn require_only(mutant: &str, check: &str, needle: &str) {
    assert_ne!(mutant, read("README.md"), "the mutation changed nothing");
    for (name, p) in all_problems(mutant) {
        if name == check {
            assert!(
                p.iter()
                    .any(|m| m.starts_with(&format!("[{check}]")) && m.contains(needle)),
                "want a [{check}] problem naming {needle:?}, got {p:#?}"
            );
        } else {
            assert!(
                p.is_empty(),
                "the {check} red proof also trips {name}: {p:#?}"
            );
        }
    }
}

#[test]
fn red_proof_1_one_help_line_changed() {
    assert_control();
    let readme = read("README.md");
    assert!(readme.contains("[default: 256M]"), "mutation site missing");
    let mutant = readme.replacen("[default: 256M]", "[default: 128M]", 1);
    require_only(&mutant, "help", "differs");
}

#[test]
fn red_proof_2_a_row_citing_a_file_that_does_not_exist() {
    assert_control();
    let readme = read("README.md");
    let sec = section(&readme, PARITY).unwrap_or_else(|| panic!("no parity section"));
    let row = table_rows(sec)
        .into_iter()
        .find(|r| r.contains("tests/"))
        .unwrap_or_else(|| panic!("no table row cites a test"));
    let extra =
        "| a check nobody wrote | `tests/no_such_oracle.rs` | `cargo test --test no_such_oracle` |";
    let mutant = readme.replacen(row, &format!("{row}\n{extra}"), 1);
    require_only(&mutant, "rows", "no_such_oracle");
}

#[test]
fn red_proof_3_one_oracle_files_row_removed() {
    assert_control();
    let readme = read("README.md");
    let target = oracle_files()
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("no oracle files"));
    let needle = format!("tests/{target}.rs");
    let sec = section(&readme, PARITY).unwrap_or_else(|| panic!("no parity section"));
    let kept: Vec<&str> = sec
        .lines()
        .filter(|l| !(l.starts_with('|') && l.contains(&needle)))
        .collect();
    let mutant = readme.replacen(sec, &format!("{}\n", kept.join("\n")), 1);
    require_only(&mutant, "coverage", &target);
}

#[test]
fn red_proof_4_the_version_changed() {
    assert_control();
    let readme = read("README.md");
    let version = pinned_exiftool();
    let sec = section(&readme, PARITY).unwrap_or_else(|| panic!("no parity section"));
    let changed = sec.replace(&format!("ExifTool {version}"), "ExifTool 13.54");
    let mutant = readme.replacen(sec, &changed, 1);
    require_only(&mutant, "pin", &version);
}

#[test]
fn red_proof_5_the_word_synthetic_removed() {
    assert_control();
    let readme = read("README.md");
    let sec = section(&readme, PARITY).unwrap_or_else(|| panic!("no parity section"));
    let changed = sec.replace("synthetic", "committed");
    let mutant = readme.replacen(sec, &changed, 1);
    require_only(&mutant, "synthetic", "synthetic");
}

#[test]
fn red_proof_6_one_line_of_the_rust_block_changed() {
    assert_control();
    let readme = read("README.md");
    let sec = section(&readme, SERVER).unwrap_or_else(|| panic!("no server section"));
    let block = fenced(sec, "```rust", "").unwrap_or_else(|| panic!("no rust block"));
    let line = block
        .lines()
        .find(|l| l.contains("sanitize"))
        .unwrap_or_else(|| panic!("no sanitize line in the rust block"));
    let changed_block = block.replacen(line, &format!("{line} // edited"), 1);
    let mutant = readme.replacen(block, &changed_block, 1);
    require_only(&mutant, "example", "rust block");
}
