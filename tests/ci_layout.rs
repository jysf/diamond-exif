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
//! - `.gitattributes` converts no line ending;
//! - the 24 h fuzz workflows (SPEC-084): the targets in both matrices are the
//!   `[[bin]]`s of `fuzz/Cargo.toml`, the five chunk calls chain, the nightly
//!   and `cargo-fuzz` are pinned, 5 x `chunk_seconds` is 86,400 and a run is
//!   never cancelled by a newer one;
//! - `release.yml` (SPEC-090) installs Rust once, in `build`, as `@master` with
//!   `RUST_STABLE` and the matrix target, and its `RUST_STABLE` is `ci.yml`'s.

use std::fs;
use std::path::PathBuf;

const CI: &str = ".github/workflows/ci.yml";
const RELEASE: &str = ".github/workflows/release.yml";
const REQUIRE_ORACLE: &str = "DIAMOND_EXIF_REQUIRE_ORACLE";
const REQUIRE_CLI_FS: &str = "DIAMOND_EXIF_REQUIRE_CLI_FS";
const STABLE_TOOLCHAIN: &str = "${{ env.RUST_STABLE }}";
const PINNED_NIGHTLY: &str = "nightly-2026-07-11";
const FUZZ_LONG: &str = ".github/workflows/fuzz-long.yml";
const FUZZ_CHUNK: &str = ".github/workflows/fuzz-chunk.yml";
const FUZZ_CARGO: &str = "fuzz/Cargo.toml";
const CHUNK_CALLS: usize = 5;
const REQUIRED_FUZZ_SECONDS: u64 = 86_400;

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

// ── the release toolchain (SPEC-090) ────────────────────────────────────────

/// The `RUST_STABLE` value as written (quotes included), if there is a line.
fn rust_stable_value(workflow: &str) -> Option<String> {
    without_comments(workflow)
        .lines()
        .find_map(|l| l.trim().strip_prefix("RUST_STABLE:"))
        .map(|v| v.trim().to_string())
}

/// `release.yml` builds the released binaries with the compiler CI tests with.
fn release_toolchain_problems(ci: &str, release: &str) -> Vec<String> {
    let mut p = Vec::new();

    // (job id, reference after `@`, step text) of every toolchain install.
    let mut uses = Vec::new();
    for (id, block) in jobs(release) {
        for step in steps(&without_comments(&block)) {
            let reference = step_value(&step, "uses").and_then(|u| {
                u.strip_prefix("dtolnay/rust-toolchain@")
                    .map(str::to_string)
            });
            if let Some(reference) = reference {
                uses.push((id.clone(), reference, step));
            }
        }
    }
    // Rules 2 and 3 judge the one use rule 1 accepts; otherwise only rule 1 speaks.
    match uses.as_slice() {
        [(id, reference, step)] if id == "build" => {
            let toolchain = step_value(step, "toolchain");
            if !(reference == "master" && toolchain.as_deref() == Some(STABLE_TOOLCHAIN)) {
                p.push(format!(
                    "[release-toolchain] release.yml uses `dtolnay/rust-toolchain@{reference}` \
                     with toolchain {toolchain:?}, want @master with {STABLE_TOOLCHAIN}"
                ));
            }
            if step_value(step, "targets").as_deref() != Some("${{ matrix.target }}") {
                p.push(
                    "[release-toolchain] release.yml's toolchain step lacks \
                     `targets: ${{ matrix.target }}`"
                        .into(),
                );
            }
        }
        _ => {
            let found: Vec<&str> = uses.iter().map(|(id, _, _)| id.as_str()).collect();
            p.push(format!(
                "[release-toolchain] release.yml must use dtolnay/rust-toolchain exactly once, \
                 in job build; found uses in jobs {found:?}"
            ));
        }
    }

    for problem in rust_stable_problems(release) {
        p.push(format!("[release-toolchain] release.yml: {problem}"));
    }

    let (ci_value, release_value) = (rust_stable_value(ci), rust_stable_value(release));
    if ci_value != release_value {
        p.push(format!(
            "[release-toolchain] RUST_STABLE differs: ci.yml has {ci_value:?}, \
             release.yml has {release_value:?}"
        ));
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
    let want: [(&str, &[&str]); 3] = [
        (
            "fuzz-long-red-proof",
            &["./scripts/fuzz-long.sh --red-proof"],
        ),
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

// ── the 24 h fuzz workflows (SPEC-084) ──────────────────────────────────────

/// The four texts the fuzz checks read.
struct FuzzFiles {
    cargo: String,
    chunk: String,
    long: String,
    ci: String,
}

fn fuzz_files() -> FuzzFiles {
    FuzzFiles {
        cargo: read(FUZZ_CARGO),
        chunk: read(FUZZ_CHUNK),
        long: read(FUZZ_LONG),
        ci: read(CI),
    }
}

/// The `name = "..."` of every `[[bin]]` in `fuzz/Cargo.toml`.
fn fuzz_bins(cargo: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_bin = false;
    for line in cargo.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_bin = t == "[[bin]]";
        } else if in_bin {
            if let Some(rest) = t.strip_prefix("name") {
                let value = rest.trim_start().trim_start_matches('=').trim();
                out.push(value.trim_matches('"').to_string());
            }
        }
    }
    out
}

/// The entries of the single `target: [a, b, ...]` matrix line in `text`.
fn matrix_targets(text: &str) -> Result<Vec<String>, String> {
    let code = without_comments(text);
    let lines: Vec<&str> = code
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("target: ["))
        .collect();
    let [line] = lines.as_slice() else {
        return Err(format!(
            "has {} `target: [...]` matrix lines, want exactly one",
            lines.len()
        ));
    };
    let inner = line
        .trim_start_matches("target: [")
        .trim_end_matches(']')
        .trim();
    Ok(inner
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect())
}

/// Both matrices list exactly the `[[bin]]`s of `fuzz/Cargo.toml`.
fn fuzz_matrix_problems(f: &FuzzFiles) -> Vec<String> {
    let mut p = Vec::new();
    let bins = fuzz_bins(&f.cargo);
    if bins.is_empty() {
        p.push(format!("[fuzz-matrix] {FUZZ_CARGO} has no [[bin]]"));
    }
    let smoke = job(&jobs(&f.ci), "fuzz-smoke").map(str::to_string);
    let sides = [
        ("fuzz-chunk.yml", Ok(f.chunk.clone())),
        (
            "ci.yml's fuzz-smoke",
            smoke.ok_or_else(|| "job is missing".to_string()),
        ),
    ];
    for (name, text) in sides {
        let listed = match text.and_then(|t| matrix_targets(&t)) {
            Ok(l) => l,
            Err(e) => {
                p.push(format!("[fuzz-matrix] {name} {e}"));
                continue;
            }
        };
        for b in &bins {
            if !listed.contains(b) {
                p.push(format!(
                    "[fuzz-matrix] {name}'s matrix lacks {b}, a [[bin]] of {FUZZ_CARGO}"
                ));
            }
        }
        for (i, l) in listed.iter().enumerate() {
            if !bins.contains(l) {
                p.push(format!(
                    "[fuzz-matrix] {name}'s matrix lists {l}, which is not a [[bin]] of {FUZZ_CARGO}"
                ));
            }
            if listed[..i].contains(l) {
                p.push(format!("[fuzz-matrix] {name}'s matrix lists {l} twice"));
            }
        }
    }
    p
}

/// The names in a `needs:` value: `a` or `[a, b]`.
fn needs_of(block: &str) -> Vec<String> {
    for line in without_comments(block).lines() {
        if let Some(rest) = line.trim().strip_prefix("needs:") {
            return rest
                .trim()
                .trim_start_matches('[')
                .trim_end_matches(']')
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
    }
    Vec::new()
}

fn has_line(block: &str, want: &str) -> bool {
    without_comments(block).lines().any(|l| l.trim() == want)
}

/// `fuzz-long.yml`: exactly `chunk-1` to `chunk-5`, each a call of the
/// reusable workflow (no pasted steps), chained, and a `summary` that needs
/// all five and always runs.
fn fuzz_chain_problems(f: &FuzzFiles) -> Vec<String> {
    let mut p = Vec::new();
    let all = jobs(&f.long);
    let chunk_ids: Vec<&str> = all
        .iter()
        .map(|(n, _)| n.as_str())
        .filter(|n| n.starts_with("chunk-"))
        .collect();
    let want_ids: Vec<String> = (1..=CHUNK_CALLS).map(|n| format!("chunk-{n}")).collect();
    if chunk_ids != want_ids {
        p.push(format!(
            "[fuzz-chain] fuzz-long.yml's chunk jobs are {chunk_ids:?}, want {want_ids:?}"
        ));
    }
    for n in 1..=CHUNK_CALLS {
        let id = format!("chunk-{n}");
        let Some(block) = job(&all, &id) else {
            continue;
        };
        if !has_line(block, "uses: ./.github/workflows/fuzz-chunk.yml") {
            p.push(format!(
                "[fuzz-chain] {id} does not call ./.github/workflows/fuzz-chunk.yml"
            ));
        }
        if without_comments(block).contains("steps:") {
            p.push(format!(
                "[fuzz-chain] {id} has its own steps; the steps live once, in fuzz-chunk.yml"
            ));
        }
        if !has_line(block, &format!("chunk: {n}")) {
            p.push(format!("[fuzz-chain] {id} does not pass `chunk: {n}`"));
        }
        let needs = needs_of(block);
        if n == 1 {
            if !needs.is_empty() {
                p.push(format!(
                    "[fuzz-chain] chunk-1 needs {needs:?}, want nothing"
                ));
            }
        } else {
            let want = vec![format!("chunk-{}", n - 1)];
            if needs != want {
                p.push(format!("[fuzz-chain] {id} needs {needs:?}, want {want:?}"));
            }
            if !has_line(block, "if: ${{ !cancelled() }}") {
                p.push(format!(
                    "[fuzz-chain] {id} lacks `if: ${{{{ !cancelled() }}}}`"
                ));
            }
        }
    }
    match job(&all, "summary") {
        None => p.push("[fuzz-chain] fuzz-long.yml has no summary job".into()),
        Some(block) => {
            let mut needs = needs_of(block);
            needs.sort();
            if needs != want_ids {
                p.push(format!(
                    "[fuzz-chain] summary needs {needs:?}, want all of {want_ids:?}"
                ));
            }
            if !has_line(block, "if: ${{ always() }}") {
                p.push("[fuzz-chain] summary lacks `if: ${{ always() }}`".into());
            }
        }
    }
    p
}

/// `fuzz-chunk.yml` installs the pinned nightly and the pinned `cargo-fuzz`.
fn fuzz_toolchain_problems(f: &FuzzFiles) -> Vec<String> {
    let mut p = Vec::new();
    let mut uses = 0;
    for (_, block) in jobs(&f.chunk) {
        for step in steps(&without_comments(&block)) {
            let Some(u) = step_value(&step, "uses") else {
                continue;
            };
            let Some(reference) = u.strip_prefix("dtolnay/rust-toolchain@") else {
                continue;
            };
            uses += 1;
            let toolchain = step_value(&step, "toolchain");
            if !(reference == "master" && toolchain.as_deref() == Some(PINNED_NIGHTLY)) {
                p.push(format!(
                    "[fuzz-toolchain] fuzz-chunk.yml: `dtolnay/rust-toolchain@{reference}` with \
                     toolchain {toolchain:?} is not @master with {PINNED_NIGHTLY}"
                ));
            }
        }
    }
    if uses == 0 {
        p.push("[fuzz-toolchain] fuzz-chunk.yml installs no dtolnay/rust-toolchain".into());
    }
    let installs: Vec<String> = without_comments(&f.chunk)
        .lines()
        .map(|l| {
            l.trim()
                .trim_start_matches("- ")
                .trim_start_matches("run: ")
                .to_string()
        })
        .filter(|l| l.starts_with("cargo install cargo-fuzz"))
        .collect();
    if installs.is_empty() {
        p.push("[fuzz-toolchain] fuzz-chunk.yml never installs cargo-fuzz".into());
    }
    for i in installs {
        if i != "cargo install cargo-fuzz --version 0.13.2 --locked" {
            p.push(format!(
                "[fuzz-toolchain] cargo-fuzz is installed as `{i}`, want \
                 `cargo install cargo-fuzz --version 0.13.2 --locked`"
            ));
        }
    }
    p
}

/// The default of the `chunk_seconds` input, as a number.
fn chunk_seconds_default(long: &str) -> Result<u64, String> {
    let code = without_comments(long);
    let mut inside = false;
    for line in code.lines() {
        let t = line.trim();
        if t == "chunk_seconds:" {
            inside = true;
        } else if inside {
            if let Some(v) = t.strip_prefix("default:") {
                let v = v.trim().trim_matches('\'').trim_matches('"');
                return v
                    .parse()
                    .map_err(|_| format!("chunk_seconds default {v:?} is not a number"));
            }
        }
    }
    Err("fuzz-long.yml has no chunk_seconds input with a default".into())
}

/// 330 minutes a chunk, and `5 x chunk_seconds` is 86,400.
fn fuzz_timing_problems(f: &FuzzFiles) -> Vec<String> {
    let mut p = Vec::new();
    if !has_line(&f.chunk, "timeout-minutes: 330") {
        p.push("[fuzz-timing] fuzz-chunk.yml has no `timeout-minutes: 330`".into());
    }
    match chunk_seconds_default(&f.long) {
        Err(e) => p.push(format!("[fuzz-timing] {e}")),
        Ok(s) => {
            let total = s * CHUNK_CALLS as u64;
            if total != REQUIRED_FUZZ_SECONDS {
                p.push(format!(
                    "[fuzz-timing] chunk_seconds defaults to {s}: {CHUNK_CALLS} x {s} = {total} s, \
                     want {REQUIRED_FUZZ_SECONDS}"
                ));
            }
        }
    }
    p
}

/// A run is evidence: a newer push must not cancel it.
fn fuzz_concurrency_problems(f: &FuzzFiles) -> Vec<String> {
    let code = without_comments(&f.long);
    let falses = code
        .lines()
        .filter(|l| l.trim() == "cancel-in-progress: false")
        .count();
    let others: Vec<&str> = code
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("cancel-in-progress:") && *l != "cancel-in-progress: false")
        .collect();
    let mut p = Vec::new();
    if falses != 1 || !others.is_empty() {
        p.push(format!(
            "[fuzz-concurrency] fuzz-long.yml must have exactly one `cancel-in-progress: false` \
             and no other value, found {falses} and {others:?}"
        ));
    }
    p
}

/// Every fuzz check, by name.
fn fuzz_checks(f: &FuzzFiles) -> Vec<(&'static str, Vec<String>)> {
    vec![
        ("fuzz-matrix", fuzz_matrix_problems(f)),
        ("fuzz-chain", fuzz_chain_problems(f)),
        ("fuzz-toolchain", fuzz_toolchain_problems(f)),
        ("fuzz-timing", fuzz_timing_problems(f)),
        ("fuzz-concurrency", fuzz_concurrency_problems(f)),
    ]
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

#[test]
fn fuzz_matrices_list_exactly_the_fuzz_bins() {
    let p = fuzz_matrix_problems(&fuzz_files());
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn fuzz_long_is_five_chained_calls_and_a_summary() {
    let p = fuzz_chain_problems(&fuzz_files());
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn fuzz_chunk_pins_the_nightly_and_cargo_fuzz() {
    let p = fuzz_toolchain_problems(&fuzz_files());
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn fuzz_long_runs_86400_seconds_in_330_minute_jobs() {
    let p = fuzz_timing_problems(&fuzz_files());
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn fuzz_long_is_never_cancelled_by_a_newer_run() {
    let p = fuzz_concurrency_problems(&fuzz_files());
    assert!(p.is_empty(), "{p:#?}");
}

#[test]
fn release_workflow_uses_the_ci_toolchain() {
    let p = release_toolchain_problems(&read(CI), &read(RELEASE));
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

// ── red proofs of the fuzz checks (SPEC-084) ────────────────────────────────
// Each mutates a copy of one file. The control (every fuzz check passes on the
// real files) comes first. Then the mutant must fail ITS check, naming what was
// broken, and every OTHER check must still pass on it.

fn replace_once(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "nothing to mutate: {from:?} not found");
    text.replacen(from, to, 1)
}

fn fuzz_red(mutant: &FuzzFiles, check: &str, needles: &[&str]) {
    let all = fuzz_checks(mutant);
    for (name, problems) in &all {
        if *name == check {
            for needle in needles {
                require_named(problems, &format!("[{check}]"), needle);
            }
        } else {
            assert!(
                problems.is_empty(),
                "check {name} must pass on a mutant of {check}: {problems:#?}"
            );
        }
    }
}

fn fuzz_control() -> FuzzFiles {
    let f = fuzz_files();
    for (name, problems) in fuzz_checks(&f) {
        assert!(problems.is_empty(), "control: {name}: {problems:#?}");
    }
    f
}

#[test]
fn red_proof_10_a_target_removed_from_the_chunk_matrix() {
    let mut f = fuzz_control();
    let listed = matrix_targets(&f.chunk).unwrap_or_else(|e| panic!("{e}"));
    let last = listed
        .last()
        .unwrap_or_else(|| panic!("empty matrix"))
        .clone();
    f.chunk = replace_once(&f.chunk, &format!(", {last}]"), "]");
    fuzz_red(&f, "fuzz-matrix", &["fuzz-chunk.yml", &last]);
}

#[test]
fn red_proof_11_a_target_added_to_cargo_toml_but_to_neither_matrix() {
    let mut f = fuzz_control();
    f.cargo.push_str(
        "\n[[bin]]\nname = \"zz_new_target\"\npath = \"fuzz_targets/zz_new_target.rs\"\n",
    );
    // Both matrices must be named, not one of them.
    fuzz_red(
        &f,
        "fuzz-matrix",
        &[
            "fuzz-chunk.yml's matrix lacks zz_new_target",
            "fuzz-smoke's matrix lacks zz_new_target",
        ],
    );
}

#[test]
fn red_proof_12_chunk_4_needs_chunk_2() {
    let mut f = fuzz_control();
    f.long = mutate_job(&f.long, "chunk-4", |b| {
        replace_once(b, "needs: chunk-3", "needs: chunk-2")
    });
    fuzz_red(&f, "fuzz-chain", &["chunk-4 needs"]);
}

#[test]
fn red_proof_13_summary_without_always() {
    let mut f = fuzz_control();
    f.long = mutate_job(&f.long, "summary", |b| {
        replace_once(b, "    if: ${{ always() }}\n", "")
    });
    fuzz_red(&f, "fuzz-chain", &["summary lacks"]);
}

#[test]
fn red_proof_14_the_toolchain_is_plain_nightly() {
    let mut f = fuzz_control();
    f.chunk = replace_once(
        &f.chunk,
        &format!("toolchain: {PINNED_NIGHTLY}"),
        "toolchain: nightly",
    );
    fuzz_red(&f, "fuzz-toolchain", &["\"nightly\""]);
}

#[test]
fn red_proof_15_cargo_fuzz_without_a_version() {
    let mut f = fuzz_control();
    f.chunk = replace_once(
        &f.chunk,
        "cargo install cargo-fuzz --version 0.13.2 --locked",
        "cargo install cargo-fuzz --locked",
    );
    fuzz_red(&f, "fuzz-toolchain", &["cargo install cargo-fuzz --locked"]);
}

#[test]
fn red_proof_16_chunk_seconds_defaults_to_17000() {
    let mut f = fuzz_control();
    f.long = replace_once(&f.long, "default: '17280'", "default: '17000'");
    fuzz_red(&f, "fuzz-timing", &["17000", "85000"]);
}

#[test]
fn red_proof_17_cancel_in_progress_true() {
    let mut f = fuzz_control();
    f.long = replace_once(
        &f.long,
        "cancel-in-progress: false",
        "cancel-in-progress: true",
    );
    fuzz_red(&f, "fuzz-concurrency", &["cancel-in-progress"]);
}

// ── red proofs of the release toolchain check (SPEC-090) ────────────────────
// Each mutant must give exactly one problem, and it must be the named one, so a
// proof cannot stay green on another rule's message.

/// The real `ci.yml` and `release.yml`, after the control.
fn release_control() -> (String, String) {
    let (ci, release) = (read(CI), read(RELEASE));
    let p = release_toolchain_problems(&ci, &release);
    assert!(p.is_empty(), "control: {p:#?}");
    (ci, release)
}

fn require_only(problems: &[String], needle: &str) {
    assert_eq!(
        problems.len(),
        1,
        "want exactly one problem naming {needle:?}, got {problems:#?}"
    );
    require_named(problems, "[release-toolchain]", needle);
}

#[test]
fn red_proof_release_1_a_second_toolchain_use() {
    let (ci, release) = release_control();
    let mutant = mutate_job(&release, "publish", |b| {
        replace_once(
            b,
            "    steps:\n",
            "    steps:\n      - uses: dtolnay/rust-toolchain@master\n        with:\n          \
             toolchain: ${{ env.RUST_STABLE }}\n          targets: ${{ matrix.target }}\n",
        )
    });
    require_only(
        &release_toolchain_problems(&ci, &mutant),
        "exactly once, in job build",
    );
}

#[test]
fn red_proof_release_2_back_to_at_stable() {
    let (ci, release) = release_control();
    let mutant = replace_once(
        &release,
        "dtolnay/rust-toolchain@master\n        with:\n          toolchain: ${{ env.RUST_STABLE }}\n",
        "dtolnay/rust-toolchain@stable\n        with:\n",
    );
    require_only(&release_toolchain_problems(&ci, &mutant), "@stable");
}

#[test]
fn red_proof_release_2b_toolchain_stable() {
    let (ci, release) = release_control();
    let mutant = replace_once(
        &release,
        "toolchain: ${{ env.RUST_STABLE }}",
        "toolchain: stable",
    );
    require_only(&release_toolchain_problems(&ci, &mutant), "\"stable\"");
}

#[test]
fn red_proof_release_3_targets_dropped() {
    let (ci, release) = release_control();
    let mutant = replace_once(&release, "          targets: ${{ matrix.target }}\n", "");
    require_only(
        &release_toolchain_problems(&ci, &mutant),
        "lacks `targets: ${{ matrix.target }}`",
    );
}

#[test]
fn red_proof_release_4_no_patch_version() {
    let (ci, release) = release_control();
    // Both files, so that the two values stay equal and only rule 4 can fire.
    let shorten = |text: &str| {
        let value = rust_stable_value(text).unwrap_or_else(|| panic!("no RUST_STABLE"));
        replace_once(
            text,
            &format!("RUST_STABLE: {value}"),
            "RUST_STABLE: \"1.101\"",
        )
    };
    require_only(
        &release_toolchain_problems(&shorten(&ci), &shorten(&release)),
        "\"1.101\" is not a quoted full x.y.z version",
    );
}

#[test]
fn red_proof_release_5_versions_differ() {
    let (ci, release) = release_control();
    let value = rust_stable_value(&release).unwrap_or_else(|| panic!("no RUST_STABLE"));
    let mutant = replace_once(
        &release,
        &format!("RUST_STABLE: {value}"),
        "RUST_STABLE: \"1.100.1\"",
    );
    let problems = release_toolchain_problems(&ci, &mutant);
    require_only(&problems, "1.100.1");
    require_only(&problems, value.trim_matches('"'));
}
