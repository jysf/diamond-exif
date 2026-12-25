//! Static checks on `.github/workflows/ci.yml` and `.gitattributes` (SPEC-082,
//! DEC-028). std only: the workflow is read as text, like
//! `tests/release_layout.rs` reads `release.yml`. Each check is a function over
//! the text that returns its problems, each prefixed with the check's name, so
//! the red proofs at the bottom can mutate a copy of the text and require the
//! right check to fail by name (constraint `oracle-must-be-shown-red`).
//!
//! What it holds:
//! - every `dtolnay/rust-toolchain` use is one of DEC-028's four forms;
//! - `RUST_STABLE` is set exactly once, to a full `x.y.z`;
//! - `test`, `test-macos` and `test-windows` run on the three platforms, and
//!   only the first two require ExifTool;
//! - Windows long paths are enabled before the first checkout;
//! - `sys-crates` and `example-smoke` exist and run their scripts;
//! - `.gitattributes` converts no line ending.

use std::fs;
use std::path::PathBuf;

const CI: &str = ".github/workflows/ci.yml";
const REQUIRE_ORACLE: &str = "DIAMOND_EXIF_REQUIRE_ORACLE";
const REQUIRE_CLI_FS: &str = "DIAMOND_EXIF_REQUIRE_CLI_FS";
const STABLE_TOOLCHAIN: &str = "${{ env.RUST_STABLE }}";
const PINNED_NIGHTLY: &str = "nightly-2026-07-11";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

/// The text with whole-line YAML comments removed, so prose cannot trip a check.
fn without_comments(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The lines indented deeper than `key` under the top-level `key:` line.
fn top_level_block(text: &str, key: &str) -> Vec<String> {
    let head = format!("{key}:");
    let mut out = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if inside {
            if line.is_empty() || line.starts_with(' ') {
                out.push(line.to_string());
                continue;
            }
            break;
        }
        if line.trim_end() == head {
            inside = true;
        }
    }
    out
}

/// `(job id, block text)` for every job under `jobs:` (ids sit at two spaces).
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in top_level_block(text, "jobs") {
        let is_id = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim().is_empty();
        if is_id {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(&line);
            last.1.push('\n');
        }
    }
    out
}

fn job<'a>(all: &'a [(String, String)], id: &str) -> Option<&'a str> {
    all.iter().find(|(n, _)| n == id).map(|(_, b)| b.as_str())
}

/// The steps of a job block: each starts at a line indented exactly six spaces
/// with `- `.
fn steps(block: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in block.lines() {
        if line.starts_with("      - ") {
            out.push(String::new());
        }
        if let Some(last) = out.last_mut() {
            last.push_str(line);
            last.push('\n');
        }
    }
    out
}

/// The value of `key:` among a step's lines (`key: value`, optionally `- key:`).
fn step_value(step: &str, key: &str) -> Option<String> {
    for line in step.lines() {
        let t = line.trim_start().trim_start_matches("- ");
        if let Some(rest) = t.strip_prefix(&format!("{key}:")) {
            return Some(rest.trim().to_string());
        }
    }
    None
}

/// Replace one job's block with `f(block)`.
fn mutate_job(ci: &str, id: &str, f: impl Fn(&str) -> String) -> String {
    let all = jobs(ci);
    let block = job(&all, id).unwrap_or_else(|| panic!("no job {id} to mutate"));
    let replaced = f(block);
    assert_ne!(block, replaced, "mutating job {id} changed nothing");
    ci.replacen(block, &replaced, 1)
}

// ── toolchain forms (DEC-028) ───────────────────────────────────────────────

/// Every `dtolnay/rust-toolchain` use must be one of the four allowed forms,
/// and only in the jobs DEC-028 names for it.
fn toolchain_problems(ci: &str) -> Vec<String> {
    let mut p = Vec::new();
    let mut uses = 0;
    for (id, block) in jobs(ci) {
        for step in steps(&without_comments(&block)) {
            let Some(u) = step_value(&step, "uses") else {
                continue;
            };
            let Some(reference) = u.strip_prefix("dtolnay/rust-toolchain@") else {
                continue;
            };
            uses += 1;
            let toolchain = step_value(&step, "toolchain");
            match (reference, toolchain.as_deref()) {
                ("master", Some(t)) if t == STABLE_TOOLCHAIN => {}
                ("master", Some(PINNED_NIGHTLY)) if id == "api" => {}
                ("1.90.0", None) if id == "msrv" || id == "doc" => {}
                ("nightly", None) if id == "fuzz-smoke" => {}
                _ => p.push(format!(
                    "[toolchain] job {id}: `dtolnay/rust-toolchain@{reference}` with \
                     toolchain {toolchain:?} is not one of DEC-028's allowed forms"
                )),
            }
        }
    }
    if uses == 0 {
        p.push("[toolchain] no dtolnay/rust-toolchain use found in ci.yml".into());
    }
    // The stable jobs must use the pin, not merely some pinned form: msrv, doc,
    // api and fuzz-smoke are the only jobs that may name anything else.
    let all = jobs(ci);
    for (id, block) in &all {
        let has_stable = without_comments(block).contains(STABLE_TOOLCHAIN);
        let other = ["msrv", "doc", "api", "fuzz-smoke"].contains(&id.as_str());
        let installs = without_comments(block).contains("dtolnay/rust-toolchain@");
        if installs && !has_stable && !other {
            p.push(format!(
                "[toolchain] job {id} installs a toolchain but not `{STABLE_TOOLCHAIN}`"
            ));
        }
    }
    p
}

/// `RUST_STABLE` is set exactly once (workflow `env`), to a quoted `x.y.z`.
fn rust_stable_problems(ci: &str) -> Vec<String> {
    let mut p = Vec::new();
    let code = without_comments(ci);
    let lines: Vec<&str> = code
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("RUST_STABLE:"))
        .collect();
    if lines.len() != 1 {
        p.push(format!(
            "[rust-stable] RUST_STABLE is set {} times, want exactly once",
            lines.len()
        ));
    }
    for l in &lines {
        let value = l.trim_start_matches("RUST_STABLE:").trim();
        let inner = value.trim_matches('"');
        let parts: Vec<&str> = inner.split('.').collect();
        let full = value.starts_with('"')
            && value.ends_with('"')
            && parts.len() == 3
            && parts
                .iter()
                .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
        if !full {
            p.push(format!(
                "[rust-stable] RUST_STABLE value {value} is not a quoted full x.y.z version"
            ));
        }
    }
    // It must live in the workflow-level `env`, not inside a job.
    let top = top_level_block(ci, "env").join("\n");
    if !top.contains("RUST_STABLE:") {
        p.push("[rust-stable] RUST_STABLE is not in the top-level env".into());
    }
    p
}

// ── the three test platforms ────────────────────────────────────────────────

fn platform_problems(ci: &str) -> Vec<String> {
    let mut p = Vec::new();
    let all = jobs(ci);
    // (job id, runner, ExifTool required)
    let want = [
        ("test", "ubuntu-latest", true),
        ("test-macos", "macos-latest", true),
        ("test-windows", "windows-latest", false),
    ];
    for (id, runner, required) in want {
        let Some(block) = job(&all, id) else {
            p.push(format!("[platform] job {id} is missing"));
            continue;
        };
        let code = without_comments(block);
        if !code
            .lines()
            .any(|l| l.trim() == format!("runs-on: {runner}"))
        {
            p.push(format!("[platform] job {id} does not run on {runner}"));
        }
        if !code.contains("cargo test --all-features") {
            p.push(format!(
                "[platform] job {id} does not run `cargo test --all-features`"
            ));
        }
        for var in [REQUIRE_ORACLE, REQUIRE_CLI_FS] {
            let set = code.lines().any(|l| l.trim() == format!("{var}: \"1\""));
            let mentioned = code.contains(var);
            if required && !set {
                p.push(format!("[platform] job {id} must set {var}: \"1\""));
            }
            if !required && mentioned {
                p.push(format!(
                    "[platform] job {id} must not set {var} (no ExifTool there)"
                ));
            }
        }
        if id == "test-windows" {
            if !code.contains("cargo clippy --all-targets --all-features -- -D warnings") {
                p.push("[platform] job test-windows does not run clippy -D warnings".into());
            }
            let shell = code.lines().any(|l| l.trim() == "shell: bash");
            if !shell {
                p.push("[platform] job test-windows has no `shell: bash` default".into());
            }
        }
    }
    p
}

/// In `test-windows`, `git config --system core.longpaths true` comes before the
/// first `actions/checkout` (the checkout fails on the 14 tracked paths longer
/// than MAX_PATH otherwise).
fn longpaths_problems(ci: &str) -> Vec<String> {
    let all = jobs(ci);
    let Some(block) = job(&all, "test-windows") else {
        return vec!["[longpaths] job test-windows is missing".into()];
    };
    let st = steps(&without_comments(block));
    let long = st.iter().position(|s| s.contains("core.longpaths true"));
    let checkout = st.iter().position(|s| s.contains("actions/checkout"));
    match (long, checkout) {
        (Some(l), Some(c)) if l < c => Vec::new(),
        (Some(_), Some(_)) => {
            vec!["[longpaths] test-windows sets core.longpaths true after actions/checkout".into()]
        }
        (None, _) => vec!["[longpaths] test-windows never sets core.longpaths true".into()],
        (_, None) => vec!["[longpaths] test-windows has no actions/checkout".into()],
    }
}

// ── the -sys check and the example smoke ────────────────────────────────────

fn script_job_problems(ci: &str) -> Vec<String> {
    let mut p = Vec::new();
    let all = jobs(ci);
    // (job id, the script lines it must run)
    let want: [(&str, &[&str]); 2] = [
        (
            "sys-crates",
            &[
                "./scripts/no-sys-crates.sh",
                "./scripts/no-sys-crates.sh --red-proof",
            ],
        ),
        (
            "example-smoke",
            &[
                "./scripts/example-smoke.sh",
                "./scripts/example-smoke.sh --red-proof",
            ],
        ),
    ];
    for (id, runs) in want {
        let Some(block) = job(&all, id) else {
            p.push(format!("[scripts] job {id} is missing"));
            continue;
        };
        let code = without_comments(block);
        if !code.lines().any(|l| l.trim() == "runs-on: ubuntu-latest") {
            p.push(format!("[scripts] job {id} does not run on ubuntu-latest"));
        }
        for r in runs {
            let found = code.lines().any(|l| l.trim() == format!("- run: {r}"));
            if !found {
                p.push(format!("[scripts] job {id} does not run `{r}`"));
            }
        }
    }
    p
}

// ── .gitattributes ──────────────────────────────────────────────────────────

fn gitattributes_problems(text: &str) -> Vec<String> {
    let code = without_comments(text);
    if code.lines().any(|l| l.trim() == "* -text") {
        Vec::new()
    } else {
        vec!["[gitattributes] .gitattributes has no `* -text` line".into()]
    }
}

fn attributes() -> String {
    // Absent is a failure of the check, not of the harness.
    fs::read_to_string(root().join(".gitattributes")).unwrap_or_default()
}

// ── the checks, on HEAD ─────────────────────────────────────────────────────

#[test]
fn every_toolchain_use_is_an_allowed_pinned_form() {
    let p = toolchain_problems(&read(CI));
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn rust_stable_is_set_once_to_a_full_version() {
    let p = rust_stable_problems(&read(CI));
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn tests_run_on_three_platforms_and_only_two_require_exiftool() {
    let p = platform_problems(&read(CI));
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn windows_long_paths_are_enabled_before_checkout() {
    let p = longpaths_problems(&read(CI));
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn sys_crates_and_example_smoke_jobs_run_their_scripts() {
    let p = script_job_problems(&read(CI));
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn gitattributes_converts_no_line_endings() {
    let p = gitattributes_problems(&attributes());
    assert!(p.is_empty(), "{p:#?}");
}

// ── red proofs ──────────────────────────────────────────────────────────────
// Each is a mutated copy of the real text. The control (the unmutated text
// passes) comes first, so a red cannot come from a broken harness; then the
// mutation must apply, and the check must fail NAMING what was broken.

fn require_named(problems: &[String], check: &str, needle: &str) {
    assert!(
        problems
            .iter()
            .any(|m| m.starts_with(check) && m.contains(needle)),
        "want a {check} problem naming {needle:?}, got {problems:#?}"
    );
}

#[test]
fn red_proof_1_a_stable_use_turned_back_into_at_stable() {
    let ci = read(CI);
    assert!(toolchain_problems(&ci).is_empty(), "control");
    let mutant = mutate_job(&ci, "clippy", |b| {
        b.replacen(
            "dtolnay/rust-toolchain@master\n        with:\n          toolchain: ${{ env.RUST_STABLE }}\n          components: clippy",
            "dtolnay/rust-toolchain@stable\n        with:\n          components: clippy",
            1,
        )
    });
    require_named(&toolchain_problems(&mutant), "[toolchain]", "@stable");
}

#[test]
fn red_proof_2_toolchain_value_changed_to_stable() {
    let ci = read(CI);
    assert!(toolchain_problems(&ci).is_empty(), "control");
    let mutant = mutate_job(&ci, "fmt", |b| {
        b.replacen("toolchain: ${{ env.RUST_STABLE }}", "toolchain: stable", 1)
    });
    require_named(&toolchain_problems(&mutant), "[toolchain]", "\"stable\"");
}

#[test]
fn red_proof_3_a_second_rust_stable_line() {
    let ci = read(CI);
    assert!(rust_stable_problems(&ci).is_empty(), "control");
    let line = ci
        .lines()
        .find(|l| l.trim_start().starts_with("RUST_STABLE:"))
        .unwrap_or_else(|| panic!("no RUST_STABLE line"))
        .to_string();
    let mutant = ci.replacen(&line, &format!("{line}\n  RUST_STABLE: \"1.90.0\""), 1);
    assert_ne!(ci, mutant);
    require_named(&rust_stable_problems(&mutant), "[rust-stable]", "2 times");
}

#[test]
fn red_proof_4_rust_stable_without_a_patch_version() {
    let ci = read(CI);
    assert!(rust_stable_problems(&ci).is_empty(), "control");
    let line = ci
        .lines()
        .find(|l| l.trim_start().starts_with("RUST_STABLE:"))
        .unwrap_or_else(|| panic!("no RUST_STABLE line"))
        .to_string();
    let mutant = ci.replacen(&line, "  RUST_STABLE: \"1.101\"", 1);
    assert_ne!(ci, mutant);
    require_named(&rust_stable_problems(&mutant), "[rust-stable]", "\"1.101\"");
}

#[test]
fn red_proof_5_the_longpaths_step_moved_after_checkout() {
    let ci = read(CI);
    assert!(longpaths_problems(&ci).is_empty(), "control");
    let mutant = mutate_job(&ci, "test-windows", |b| {
        // Move the first step (the longpaths one) to just after the checkout.
        let st = steps(b);
        let long = st
            .iter()
            .position(|s| s.contains("core.longpaths true"))
            .unwrap_or_else(|| panic!("no longpaths step"));
        let head = &b[..b.find(&st[0]).unwrap_or_else(|| panic!("no steps"))];
        let mut order: Vec<&String> = st.iter().collect();
        let moved = order.remove(long);
        order.insert(long + 1, moved);
        let mut out = head.to_string();
        for s in order {
            out.push_str(s);
        }
        out
    });
    require_named(
        &longpaths_problems(&mutant),
        "[longpaths]",
        "after actions/checkout",
    );
}

#[test]
fn red_proof_6_test_macos_without_require_oracle() {
    let ci = read(CI);
    assert!(platform_problems(&ci).is_empty(), "control");
    let mutant = mutate_job(&ci, "test-macos", |b| {
        b.lines()
            .filter(|l| !l.contains(&format!("{REQUIRE_ORACLE}: ")))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n"
    });
    require_named(&platform_problems(&mutant), "[platform]", REQUIRE_ORACLE);
}

#[test]
fn red_proof_7_test_windows_with_require_oracle() {
    let ci = read(CI);
    assert!(platform_problems(&ci).is_empty(), "control");
    let mutant = mutate_job(&ci, "test-windows", |b| {
        b.replacen(
            "    steps:",
            &format!("    env:\n      {REQUIRE_ORACLE}: \"1\"\n    steps:"),
            1,
        )
    });
    require_named(&platform_problems(&mutant), "[platform]", REQUIRE_ORACLE);
}

#[test]
fn red_proof_8_gitattributes_without_the_no_text_line() {
    let text = attributes();
    assert!(gitattributes_problems(&text).is_empty(), "control");
    let mutant = text
        .lines()
        .filter(|l| l.trim() != "* -text")
        .collect::<Vec<_>>()
        .join("\n");
    assert_ne!(text, mutant);
    require_named(
        &gitattributes_problems(&mutant),
        "[gitattributes]",
        "* -text",
    );
}

#[test]
fn red_proof_9_the_sys_crates_job_removed() {
    let ci = read(CI);
    assert!(script_job_problems(&ci).is_empty(), "control");
    let mutant =
        mutate_job(&ci, "sys-crates", |_| String::new()).replacen("  sys-crates:\n", "", 1);
    require_named(&script_job_problems(&mutant), "[scripts]", "sys-crates");
}
