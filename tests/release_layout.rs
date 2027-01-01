//! Static checks on the releases (SPEC-024 and DEC-016 for the binary; SPEC-042 and
//! DEC-024 for the crates.io pre-release). std only: the
//! workflow YAML is read as text, like `tests/fuzz_layout.rs` reads repo files.
//! The checks are functions over the file text so the red-proofs at the bottom can
//! mutate a copy and require the matching check to fail (constraint
//! `oracle-must-be-shown-red`, applied to the release gate).

use std::fs;
use std::path::PathBuf;

const VERSION: &str = "0.2.0-alpha.2";
/// The one registry the crate may be published to (DEC-024 item 4).
const PUBLISH_LINE: &str = "publish = [\"crates-io\"]";
const TARGETS: [&str; 3] = [
    "x86_64-unknown-linux-musl",
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
];
/// The only actions the release workflow may use (DEC-016 decision 3).
const ALLOWED_ACTIONS: [&str; 4] = [
    "actions/checkout@v4",
    "dtolnay/rust-toolchain@master",
    "actions/upload-artifact@v4",
    "actions/download-artifact@v4",
];

/// The exact `if:` of the step that creates the release: a tag push only. Compared
/// whole-line, so widening it (`|| always()`) is caught.
const RELEASE_GUARD: &str =
    "if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')";
const PUSH_GUARD: &str = "if: github.event_name == 'push'";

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

/// Every problem found in `Cargo.toml` and `Cargo.lock` for the release.
fn cargo_problems(toml: &str, lock: &str) -> Vec<String> {
    let mut p = Vec::new();
    let want = format!("version = \"{VERSION}\"");
    if !toml.contains(&want) {
        p.push(format!("Cargo.toml version is not {VERSION}"));
    }
    // The registry guard moved, it did not vanish (DEC-024): exactly one `publish`
    // line, and it names crates.io and nothing else. `publish = false`, no line
    // (which would allow every registry) and any other registry all fail.
    let publish_lines: Vec<&str> = toml
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("publish"))
        .collect();
    if publish_lines != [PUBLISH_LINE] {
        p.push(format!(
            "Cargo.toml publish lines are {publish_lines:?}, want exactly [{PUBLISH_LINE:?}]"
        ));
    }
    // The line must also govern the package: inside `[package]`, between its header
    // and the next table header (a `publish` key in another table does nothing).
    let in_package: Vec<&str> = toml
        .lines()
        .map(str::trim)
        .skip_while(|l| *l != "[package]")
        .skip(1)
        .take_while(|l| !l.starts_with('['))
        .filter(|l| l.starts_with("publish"))
        .collect();
    if in_package != [PUBLISH_LINE] {
        p.push(format!(
            "Cargo.toml publish line is not in the [package] table (found {in_package:?} there)"
        ));
    }
    for needle in [
        "keywords = [\"exif\", \"metadata\", \"privacy\", \"tiff\", \"strip\"]",
        "categories = [\"multimedia::images\", \"parser-implementations\"]",
        "(pre-release).\"",
    ] {
        if !toml.contains(needle) {
            p.push(format!("Cargo.toml lacks `{needle}`"));
        }
    }
    match lock
        .split("[[package]]")
        .find(|s| s.contains("name = \"exif-core\""))
    {
        Some(pkg) if pkg.contains(&want) => {}
        Some(_) => p.push("Cargo.lock disagrees with Cargo.toml".into()),
        None => p.push("exif-core is not in Cargo.lock".into()),
    }
    p
}

/// Every problem found in `fuzz/Cargo.lock` (SPEC-043): exactly one `exif-core`
/// entry must exist and name the version `Cargo.toml` names. The fuzz graph path-depends on the
/// library, so a version bump rewrites that line; `--locked` in CI and `just
/// lint-fuzz` fails on a stale one, and this check names the cause.
fn fuzz_lock_problems(lock: &str) -> Vec<String> {
    let want = format!("version = \"{VERSION}\"");
    let entries: Vec<&str> = lock
        .split("[[package]]")
        .filter(|s| s.contains("name = \"exif-core\"\n"))
        .collect();
    match entries.as_slice() {
        [pkg] if pkg.contains(&want) => Vec::new(),
        [_] => vec![format!(
            "fuzz/Cargo.lock exif-core is not {VERSION}: run `cargo update -p exif-core --manifest-path fuzz/Cargo.toml` and commit it"
        )],
        [] => vec!["exif-core is not in fuzz/Cargo.lock".into()],
        more => vec![format!(
            "fuzz/Cargo.lock names exif-core more than one time ({}); want exactly one",
            more.len()
        )],
    }
}

/// Every problem found in a release workflow; empty means as designed.
fn workflow_problems(raw: &str) -> Vec<String> {
    let text = without_comments(raw);
    let mut p: Vec<String> = Vec::new();

    // Triggers: tag pushes and a manual dispatch only; never a pull request.
    if text.contains("pull_request") {
        p.push("a pull_request trigger (or mention) is present".into());
    }
    let on = top_level_block(&text, "on");
    let on_keys: Vec<String> = on
        .iter()
        .filter(|l| l.starts_with("  ") && !l.starts_with("   ") && !l.trim().is_empty())
        .map(|l| l.trim().to_string())
        .collect();
    if on_keys != ["push:", "workflow_dispatch:"] {
        p.push(format!(
            "`on:` keys are {on_keys:?}, want push and workflow_dispatch only"
        ));
    }
    let push_children: Vec<String> = on
        .iter()
        .skip_while(|l| l.trim_end() != "  push:")
        .skip(1)
        .take_while(|l| l.starts_with("    ") || l.trim().is_empty())
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().to_string())
        .collect();
    if push_children != ["tags: ['v*']"] {
        p.push(format!(
            "`push:` children are {push_children:?}, want only tags: ['v*']"
        ));
    }
    let on_text = on.join("\n");
    if !on_text.contains("tags: ['v*']") {
        p.push("push does not trigger on tags: ['v*']".into());
    }
    if !on_text.contains("dry_run:") || !on_text.contains("default: true") {
        p.push("workflow_dispatch needs a dry_run input defaulting to true".into());
    }

    // Permissions: read-only at the top, write on the publish job alone.
    let perms: Vec<String> = top_level_block(&text, "permissions")
        .iter()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    if perms != ["contents: read"] {
        p.push(format!(
            "workflow-level permissions are {perms:?}, want contents: read only"
        ));
    }
    let all_jobs = jobs(&text);
    for (id, block) in &all_jobs {
        let writes = block.contains("contents: write");
        if writes && id != "publish" {
            p.push(format!(
                "job `{id}` has contents: write; only `publish` may"
            ));
        }
        if !writes && id == "publish" {
            p.push("job `publish` lacks contents: write".into());
        }
    }
    if text.matches("contents: write").count() != 1 {
        p.push("`contents: write` must appear exactly once (the publish job)".into());
    }
    // No write grant anywhere but `contents: write` in publish; no per-job
    // permissions block at all outside publish (the read-only default stands).
    for (id, block) in &all_jobs {
        let grants: Vec<String> = block
            .lines()
            .map(|l| {
                let no_comment = l.split(" #").next().unwrap_or("");
                no_comment.replace(['\'', '"'], "").trim().to_string()
            })
            .filter(|l| l.ends_with(": write") || l.contains("write-all"))
            .collect();
        if id == "publish" {
            if grants != ["contents: write"] {
                p.push(format!(
                    "`publish` write grants are {grants:?}, want only contents: write"
                ));
            }
        } else {
            if !grants.is_empty() {
                p.push(format!("job `{id}` has write grants {grants:?}"));
            }
            if block
                .lines()
                .any(|l| l.trim_start().starts_with("permissions:"))
            {
                p.push(format!("job `{id}` sets its own permissions"));
            }
        }
    }
    let ids: Vec<&str> = all_jobs.iter().map(|(i, _)| i.as_str()).collect();
    if ids != ["check", "build", "publish"] {
        p.push(format!("jobs are {ids:?}, want check, build, publish"));
    }

    // Actions: exactly the allowed set.
    for line in text.lines() {
        if let Some(rest) = line.trim().trim_start_matches("- ").strip_prefix("uses:") {
            let used = rest.trim();
            if !ALLOWED_ACTIONS.contains(&used) {
                p.push(format!("action `{used}` is not in the allowed set"));
            }
        }
    }

    // Build: locked, release, one target per matrix entry, the designed three.
    for line in text.lines().filter(|l| l.contains("cargo build")) {
        for flag in ["--release", "--locked", "--bin exif-audit", "--target"] {
            if !line.contains(flag) {
                p.push(format!("cargo build lacks {flag}: {}", line.trim()));
            }
        }
    }
    if !text.contains("cargo build") {
        p.push("no cargo build step".into());
    }
    let mut targets: Vec<String> = all_jobs
        .iter()
        .filter(|(id, _)| id == "build")
        .flat_map(|(_, b)| b.lines().map(str::to_string).collect::<Vec<_>>())
        .filter_map(|l| {
            l.trim()
                .trim_start_matches("- ")
                .strip_prefix("target:")
                .map(|t| t.trim().to_string())
        })
        .collect();
    targets.sort();
    let mut want: Vec<String> = TARGETS.iter().map(|t| t.to_string()).collect();
    want.sort();
    if targets != want {
        p.push(format!("build targets are {targets:?}, want {want:?}"));
    }
    if !text.contains("EXIF_AUDIT_BUILD_REF") {
        p.push("the build does not set EXIF_AUDIT_BUILD_REF".into());
    }
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "README.md"] {
        if !text.contains(name) {
            p.push(format!("archive does not include {name}"));
        }
    }

    // Tag gate: a tag must equal the Cargo version, before any build; a dispatch
    // with dry_run false must be on a tag.
    match all_jobs.iter().find(|(id, _)| id == "check") {
        Some((_, c)) => {
            for needle in [
                "Cargo.toml",
                "GITHUB_REF_NAME",
                "refs/tags/",
                "dry_run",
                "exit 1",
            ] {
                if !c.contains(needle) {
                    p.push(format!("`check` job lacks `{needle}`"));
                }
            }
        }
        None => p.push("no `check` job".into()),
    }
    if let Some((_, b)) = all_jobs.iter().find(|(id, _)| id == "build") {
        if !b.contains("needs: check") {
            p.push("`build` does not need `check`".into());
        }
    }

    if let Some((_, c)) = all_jobs.iter().find(|(id, _)| id == "check") {
        if !c.contains("if [ \"${GITHUB_REF_NAME}\" != \"v${version}\" ]; then") {
            p.push("`check` lacks the exact tag-equals-version comparison".into());
        }
        for bypass in ["if false", "|| true", "|| :", "set +e"] {
            if c.contains(bypass) {
                p.push(format!("`check` contains the bypass `{bypass}`"));
            }
        }
        for needle in [
            "fetch-depth: 0",
            "gh api \"repos/${GH_REPO}/git/ref/tags/${TAG}\" --jq .object.type",
            "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
            "GH_REPO: ${{ github.repository }}",
            "TAG: ${{ github.ref_name }}",
            "is not annotated",
            "git merge-base --is-ancestor \"${GITHUB_SHA}\" origin/main",
            "not an ancestor of origin/main",
        ] {
            if !c.contains(needle) {
                p.push(format!("`check` lacks `{needle}`"));
            }
        }
        // The checkout rewrites annotated tags (checkout#290): never trust the local ref.
        if c.contains("cat-file") {
            p.push("`check` uses git cat-file on the checked-out tag (checkout@v4 overwrites annotated tags); use the API".into());
        }
        if c.matches("gh api").count() != 1 {
            p.push("`check` must contain exactly one `gh api` (the tag-type read)".into());
        }
        let ok = steps(c).iter().any(|st| {
            st.contains("merge-base --is-ancestor")
                && st.contains("gh api")
                && st
                    .lines()
                    .map(str::trim)
                    .filter(|l| l.starts_with("if:"))
                    .collect::<Vec<_>>()
                    == [PUSH_GUARD]
        });
        if !ok {
            p.push(
                "the annotated-and-on-main step must be guarded by exactly the push `if:`".into(),
            );
        }
    }
    // gh and its token: only the guarded create step in publish, plus the one API read
    // in check. No other `gh` subcommand, no GH_TOKEN elsewhere.
    if text.matches("gh release").count() != 1 || text.matches("gh release create").count() != 1 {
        p.push("the only `gh release` allowed is the single `gh release create`".into());
    }
    for (id, block) in &all_jobs {
        match id.as_str() {
            "publish" => {
                for st in steps(block) {
                    let is_create = st.contains("gh release create");
                    if !is_create && (st.contains("gh api") || st.contains("GH_TOKEN")) {
                        p.push(
                            "`publish` uses `gh api` or GH_TOKEN outside the guarded create step"
                                .into(),
                        );
                    }
                }
            }
            "check" => {
                if block.matches("GH_TOKEN").count() != 1 {
                    p.push("`check` must use GH_TOKEN exactly once (the tag-type read)".into());
                }
            }
            _ => {
                if block.contains("gh api")
                    || block.contains("GH_TOKEN")
                    || block.contains("gh release")
                {
                    p.push(format!("job `{id}` uses gh or GH_TOKEN"));
                }
            }
        }
        // Steps keep their own `if:`; a job-level `if:` could skip a gate.
        if block.lines().any(|l| l.starts_with("    if:")) {
            p.push(format!("job `{id}` has a job-level `if:`"));
        }
    }
    if text.contains("continue-on-error") {
        p.push("`continue-on-error` is not allowed anywhere".into());
    }
    // No checkout may keep the token in .git/config.
    for (id, block) in &all_jobs {
        for st in steps(block)
            .iter()
            .filter(|st| st.contains("uses: actions/checkout@v4"))
        {
            if !st.contains("persist-credentials: false") {
                p.push(format!(
                    "a checkout in job `{id}` lacks persist-credentials: false"
                ));
            }
        }
    }
    // Intel smoke: assert the architecture; no Rosetta is fatal on a tag push only.
    if let Some((_, b)) = all_jobs.iter().find(|(id, _)| id == "build") {
        let err = b.find("::error::Rosetta");
        let warn = b.find("::warning::Rosetta");
        let gate = b.find("[ \"${GITHUB_EVENT_NAME}\" = \"push\" ]");
        match (gate, err, warn) {
            (Some(g), Some(e), Some(w)) if g < e && e < w => {}
            _ => p.push(
                "Intel smoke: missing Rosetta must fail a tag push and only warn on a dry run"
                    .into(),
            ),
        }
        if !b.contains("grep -q 'x86_64'") {
            p.push("Intel smoke does not assert that `file` reports x86_64".into());
        }
    }

    // Publish: checksums, then a pre-release created only for a tag push.
    match all_jobs.iter().find(|(id, _)| id == "publish") {
        Some((_, b)) => {
            for needle in [
                "needs: [check, build]",
                "SHA256SUMS",
                "--prerelease",
                "--verify-tag",
                "--notes-file",
            ] {
                if !b.contains(needle) {
                    p.push(format!("`publish` job lacks `{needle}`"));
                }
            }
            let create_steps: Vec<String> = steps(b)
                .into_iter()
                .filter(|st| st.contains("gh release create"))
                .collect();
            match create_steps.as_slice() {
                [st] => {
                    let ifs: Vec<&str> = st
                        .lines()
                        .map(str::trim)
                        .filter(|l| l.starts_with("if:"))
                        .collect();
                    if ifs != [RELEASE_GUARD] {
                        p.push(format!("`gh release create` step `if:` is {ifs:?}, want exactly {RELEASE_GUARD}"));
                    }
                }
                _ => p.push("`gh release create` must be in exactly one step".into()),
            }
            if b.matches("gh release create").count() != 1 {
                p.push("`gh release create` must appear exactly once".into());
            }
        }
        None => p.push("no `publish` job".into()),
    }
    p
}

#[test]
fn cargo_version_and_registry_are_as_released() {
    let p = cargo_problems(&read("Cargo.toml"), &read("Cargo.lock"));
    assert!(p.is_empty(), "Cargo problems:\n{}", p.join("\n"));
}

#[test]
fn release_workflow_triggers_permissions_and_actions_are_as_designed() {
    let problems = workflow_problems(&read(".github/workflows/release.yml"));
    assert!(
        problems.is_empty(),
        "release.yml problems:\n{}",
        problems.join("\n")
    );
}

#[test]
fn the_three_release_targets_are_the_designed_three() {
    let wf = read(".github/workflows/release.yml");
    for t in TARGETS {
        assert!(wf.contains(t), "release.yml does not build {t}");
    }
    assert!(!wf.contains("windows"), "Windows is out of scope (DEC-016)");
    assert!(
        !wf.contains("aarch64-unknown-linux"),
        "Linux arm64 is out of scope (DEC-016)"
    );
}

/// Every problem found in the changelog for the release: the version's section
/// exists, sits below `[Unreleased]`, and is non-empty (the notes come from it).
fn changelog_problems(log: &str) -> Vec<String> {
    let mut p = Vec::new();
    let heading = format!("## [{VERSION}] - ");
    // Headings are found by line, so the intro prose that mentions `## [Unreleased]`
    // is not mistaken for the heading.
    let line_at = |is: &dyn Fn(&str) -> bool| log.lines().position(is);
    let release_at = line_at(&|l| l.starts_with(&heading));
    if release_at.is_none() {
        p.push(format!("CHANGELOG.md has no [{VERSION}] heading"));
        return p;
    }
    // The cut leaves `[Unreleased]` empty; later changes file their entries there
    // again, so it is only required to exist and to sit above the release heading.
    let unreleased_at = line_at(&|l| l.trim_end() == "## [Unreleased]");
    match unreleased_at {
        None => p.push("CHANGELOG.md has no `## [Unreleased]` heading line".into()),
        Some(u) if Some(u) > release_at => p.push(format!(
            "[Unreleased] must sit above the [{VERSION}] heading"
        )),
        Some(_) => {}
    }
    let section: Vec<&str> = log
        .lines()
        .skip_while(|l| !l.starts_with(&format!("## [{VERSION}]")))
        .skip(1)
        .take_while(|l| !l.starts_with("## "))
        .filter(|l| !l.trim().is_empty())
        .collect();
    if section.is_empty() {
        p.push(format!(
            "the [{VERSION}] section is empty (the release notes come from it)"
        ));
    }
    p
}

#[test]
fn changelog_and_readme_carry_the_release() {
    let p = changelog_problems(&read("CHANGELOG.md"));
    assert!(p.is_empty(), "CHANGELOG problems:\n{}", p.join("\n"));

    let readme = read("README.md");
    assert!(
        readme.contains("## Install"),
        "README.md has no Install section"
    );
    for needle in [
        "shasum -a 256 -c SHA256SUMS",
        "xattr -d com.apple.quarantine",
        "gh release download",
        "never writes",
        "crates.io",
    ] {
        assert!(readme.contains(needle), "README.md lacks `{needle}`");
    }
    // The library is published now (DEC-024): the old denial must be gone.
    assert!(
        !readme.contains("not published"),
        "README.md still says the library is not published"
    );
    let p = readme_problems(&readme);
    assert!(p.is_empty(), "README problems:\n{}", p.join("\n"));
}

/// Every pre-release version string in `text`: a run of `digits.digits.digits-letters.digits`
/// (an optional leading `v` is not part of it). Scanned by hand: a token is a maximal run of
/// ASCII letters, digits, `.` and `-`, with trailing dots (sentence ends) dropped.
/// `0.2.0-alpha.N` has no digit after the dot and is not one.
fn prerelease_versions(text: &str) -> Vec<String> {
    let all_digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let mut found = Vec::new();
    for token in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '-')) {
        let token = token.trim_end_matches('.');
        let token = token.strip_prefix('v').unwrap_or(token);
        let Some((core, pre)) = token.split_once('-') else {
            continue;
        };
        let core_ok = {
            let parts: Vec<&str> = core.split('.').collect();
            parts.len() == 3 && parts.iter().all(|p| all_digits(p))
        };
        let pre_ok = match pre.split_once('.') {
            Some((word, num)) => {
                !word.is_empty() && word.bytes().all(|b| b.is_ascii_alphabetic()) && all_digits(num)
            }
            None => false,
        };
        if core_ok && pre_ok {
            found.push(token.to_string());
        }
    }
    found
}

/// Every problem found in the README for the release: the crate pin and the Install script
/// name `VERSION`, and no other pre-release version string is left (a stale site).
///
/// Accepted residuals, by design (SPEC-048): a stable `0.2.0` and a version written in
/// other ways (in prose, without the dashed pre-release form) are not caught.
fn readme_problems(readme: &str) -> Vec<String> {
    let mut p = Vec::new();
    let pin = format!("exif-core = \"={VERSION}\"");
    if !readme.contains(&pin) {
        p.push(format!("README.md has no `{pin}`"));
    }
    let script = format!("VERSION={VERSION}");
    if !readme.contains(&script) {
        p.push(format!("README.md has no `{script}` (the Install script)"));
    }
    let mut stale: Vec<String> = prerelease_versions(readme)
        .into_iter()
        .filter(|v| v != VERSION)
        .collect();
    stale.sort();
    stale.dedup();
    for v in stale {
        p.push(format!(
            "README.md names the stale version `{v}`, not {VERSION}"
        ));
    }
    p
}

// ---- Red-proofs: each mutation of the real workflow must fail its check. ----

fn mutated(from: &str, to: &str) -> Vec<String> {
    let wf = read(".github/workflows/release.yml");
    assert!(
        wf.contains(from),
        "red-proof subject `{from}` is not in release.yml"
    );
    workflow_problems(&wf.replacen(from, to, 1))
}

#[test]
fn red_proof_pull_request_trigger_is_rejected() {
    let p = mutated("workflow_dispatch:", "pull_request:\n  workflow_dispatch:");
    assert!(p.iter().any(|m| m.contains("pull_request")), "{p:?}");
}

#[test]
fn red_proof_workflow_level_write_is_rejected() {
    let p = mutated(
        "permissions:\n  contents: read",
        "permissions:\n  contents: write",
    );
    assert!(
        p.iter().any(|m| m.contains("workflow-level permissions")),
        "{p:?}"
    );
}

#[test]
fn red_proof_disallowed_action_is_rejected() {
    let p = mutated("actions/checkout@v4", "softprops/action-gh-release@v2");
    assert!(
        p.iter().any(|m| m.contains("not in the allowed set")),
        "{p:?}"
    );
}

#[test]
fn red_proof_floating_stable_toolchain_is_rejected() {
    let p = mutated(
        "dtolnay/rust-toolchain@master",
        "dtolnay/rust-toolchain@stable",
    );
    assert!(
        p.iter().any(|m| m.contains("not in the allowed set")),
        "{p:?}"
    );
}

#[test]
fn red_proof_dropping_locked_is_rejected() {
    let p = mutated("--locked", "");
    assert!(p.iter().any(|m| m.contains("--locked")), "{p:?}");
}

#[test]
fn red_proof_dropping_prerelease_is_rejected() {
    let p = mutated("--prerelease", "");
    assert!(p.iter().any(|m| m.contains("--prerelease")), "{p:?}");
}

#[test]
fn red_proof_unguarded_release_is_rejected() {
    let p = mutated(RELEASE_GUARD, "if: always()");
    assert!(
        p.iter().any(|m| m.contains("`gh release create` step")),
        "{p:?}"
    );
}

#[test]
fn red_proof_wrong_target_is_rejected() {
    let p = mutated(
        "target: aarch64-apple-darwin",
        "target: aarch64-unknown-linux-gnu",
    );
    assert!(p.iter().any(|m| m.contains("build targets")), "{p:?}");
}

#[test]
fn red_proof_cargo_version_change_is_rejected() {
    let toml = read("Cargo.toml");
    let lock = read("Cargo.lock");
    assert!(cargo_problems(&toml, &lock).is_empty());
    let bad_toml = toml.replacen(
        &format!("version = \"{VERSION}\""),
        "version = \"0.1.0\"",
        1,
    );
    assert!(cargo_problems(&bad_toml, &lock)
        .iter()
        .any(|m| m.contains("Cargo.toml version")));
    let bad_lock = lock.replacen(
        &format!("version = \"{VERSION}\""),
        "version = \"0.0.0\"",
        1,
    );
    assert!(cargo_problems(&toml, &bad_lock)
        .iter()
        .any(|m| m.contains("Cargo.lock")));
}

/// The real README with the version in one site (named by its fixed context, `{V}` standing
/// for the version) set back to the previous release.
fn readme_with_stale_site(context: &str) -> String {
    let readme = read("README.md");
    let site = context.replace("{V}", VERSION);
    assert_eq!(
        readme.matches(&site).count(),
        1,
        "red-proof site `{site}` must occur exactly once in README.md"
    );
    readme.replacen(&site, &context.replace("{V}", "0.2.0-alpha.1"), 1)
}

fn assert_stale_site_is_reported(context: &str) {
    assert!(readme_problems(&read("README.md")).is_empty());
    let p = readme_problems(&readme_with_stale_site(context));
    assert!(
        p.iter().any(|m| m.contains("0.2.0-alpha.1")),
        "a stale site must be reported by its string: {p:?}"
    );
}

#[test]
fn red_proof_readme_status_table_crate_pin_is_checked() {
    assert_stale_site_is_reported("(`exif-core = \"={V}\"`, see Install)");
}

#[test]
fn red_proof_readme_status_table_binary_tag_is_checked() {
    assert_stale_site_is_reported("(`v{V}`, see Install)");
}

#[test]
fn red_proof_readme_install_prose_version_is_checked() {
    assert_stale_site_is_reported("(version `{V}`;");
}

#[test]
fn red_proof_readme_install_version_line_is_checked() {
    assert_stale_site_is_reported("VERSION={V}\n");
}

#[test]
fn red_proof_readme_what_to_expect_pin_is_checked() {
    assert_stale_site_is_reported("so pin it exactly with `exif-core = \"={V}\"`");
}

#[test]
fn red_proof_readme_missing_install_version_line_is_rejected() {
    let readme = read("README.md");
    let line = format!("VERSION={VERSION}\n");
    assert!(readme.contains(&line));
    let p = readme_problems(&readme.replacen(&line, "", 1));
    assert!(p.iter().any(|m| m.contains("VERSION=")), "{p:?}");
}

/// The real manifest with its `publish` line replaced (or removed with `""`).
fn manifest_with_publish(replacement: &str) -> String {
    let toml = read("Cargo.toml");
    assert!(
        toml.contains(PUBLISH_LINE),
        "red-proof subject `{PUBLISH_LINE}` is not in Cargo.toml"
    );
    toml.replacen(PUBLISH_LINE, replacement, 1)
}

#[test]
fn red_proof_publish_false_is_rejected() {
    let p = cargo_problems(
        &manifest_with_publish("publish = false"),
        &read("Cargo.lock"),
    );
    assert!(p.iter().any(|m| m.contains("publish lines")), "{p:?}");
}

#[test]
fn red_proof_missing_publish_line_is_rejected() {
    let p = cargo_problems(&manifest_with_publish(""), &read("Cargo.lock"));
    assert!(p.iter().any(|m| m.contains("publish lines")), "{p:?}");
}

#[test]
fn red_proof_other_registry_is_rejected() {
    for bad in [
        "publish = [\"other\"]",
        "publish = [\"crates-io\", \"other\"]",
        "publish = [\"other\", \"crates-io\"]",
        "publish = true",
    ] {
        let p = cargo_problems(&manifest_with_publish(bad), &read("Cargo.lock"));
        assert!(
            p.iter().any(|m| m.contains("publish lines")),
            "{bad}: {p:?}"
        );
    }
}

#[test]
fn red_proof_version_lock_mismatch_is_rejected() {
    let lock = read("Cargo.lock");
    let bad_lock = lock.replacen(
        &format!("version = \"{VERSION}\""),
        "version = \"0.0.0\"",
        1,
    );
    assert_ne!(lock, bad_lock, "red-proof subject is not in Cargo.lock");
    let p = cargo_problems(&read("Cargo.toml"), &bad_lock);
    assert!(
        p.iter().any(|m| m.contains("Cargo.lock disagrees")),
        "{p:?}"
    );
}

#[test]
fn red_proof_missing_metadata_is_rejected() {
    let toml = read("Cargo.toml");
    let bad = toml.replacen("keywords = ", "keywordz = ", 1);
    assert_ne!(
        toml, bad,
        "red-proof subject `keywords` is not in Cargo.toml"
    );
    let p = cargo_problems(&bad, &read("Cargo.lock"));
    assert!(p.iter().any(|m| m.contains("keywords")), "{p:?}");
}

#[test]
fn red_proof_changelog_section_must_exist_and_be_non_empty() {
    let log = read("CHANGELOG.md");
    assert!(changelog_problems(&log).is_empty());
    let heading = format!("## [{VERSION}] - ");
    let renamed = log.replacen(&heading, "## [9.9.9] - ", 1);
    assert_ne!(
        log, renamed,
        "red-proof subject `{heading}` is not in CHANGELOG.md"
    );
    assert!(changelog_problems(&renamed)
        .iter()
        .any(|m| m.contains("no [")));
    // An empty section: the heading directly followed by the next one.
    let at = log.find(&heading).expect("heading present");
    let next = log[at + heading.len()..]
        .find("\n## ")
        .expect("a later heading")
        + at
        + heading.len();
    let emptied = format!("{}\n{}", &log[..at + heading.len()], &log[next..]);
    assert!(changelog_problems(&emptied)
        .iter()
        .any(|m| m.contains("empty")));
}

#[test]
fn red_proof_unreleased_heading_is_matched_by_line_not_prose() {
    let log = read("CHANGELOG.md");
    assert!(changelog_problems(&log).is_empty());
    let line = "## [Unreleased]\n";
    assert!(
        log.contains(line),
        "red-proof subject `{line}` is not in CHANGELOG.md"
    );
    // The real heading deleted: only the intro prose that names it is left.
    let deleted = log.replacen(line, "", 1);
    assert!(
        deleted.contains("`## [Unreleased]`"),
        "the intro prose no longer names the heading"
    );
    let p = changelog_problems(&deleted);
    assert!(
        p.iter().any(|m| m.contains("no `## [Unreleased]`")),
        "{p:?}"
    );
    // The heading moved below the release section.
    let heading = format!("## [{VERSION}] - ");
    let moved = log.replacen(line, "", 1).replacen(
        "\n## [0.1.0-alpha.1]",
        "\n## [Unreleased]\n\n## [0.1.0-alpha.1]",
        1,
    );
    assert!(moved.contains(&heading), "release heading missing");
    let p = changelog_problems(&moved);
    assert!(p.iter().any(|m| m.contains("must sit above")), "{p:?}");
}

#[test]
fn red_proof_publish_line_outside_package_is_rejected() {
    let toml = read("Cargo.toml");
    assert!(
        toml.contains(&format!("{PUBLISH_LINE}\n")),
        "red-proof subject `{PUBLISH_LINE}` is not in Cargo.toml"
    );
    // Still exactly one `publish` line and still the right text, but in a
    // `[package.metadata.x]` table, with none left in `[package]`.
    let moved = toml.replacen(&format!("{PUBLISH_LINE}\n"), "", 1)
        + &format!("\n[package.metadata.x]\n{PUBLISH_LINE}\n");
    let p = cargo_problems(&moved, &read("Cargo.lock"));
    assert!(
        p.iter().any(|m| m.contains("not in the [package] table")),
        "{p:?}"
    );
    assert!(!p.iter().any(|m| m.contains("publish lines")), "{p:?}");
}

#[test]
fn red_proof_widened_release_guard_is_rejected() {
    let widened = format!("{RELEASE_GUARD} || always()");
    let p = mutated(RELEASE_GUARD, &widened);
    assert!(
        p.iter().any(|m| m.contains("`gh release create` step")),
        "{p:?}"
    );
}

#[test]
fn red_proof_write_all_on_build_is_rejected() {
    let p = mutated(
        "    runs-on: ${{ matrix.os }}",
        "    runs-on: ${{ matrix.os }}\n    permissions: write-all",
    );
    assert!(p.iter().any(|m| m.contains("job `build`")), "{p:?}");
}

#[test]
fn red_proof_extra_write_grants_on_publish_are_rejected() {
    let p = mutated(
        "      contents: write",
        "      contents: write\n      id-token: write",
    );
    assert!(
        p.iter().any(|m| m.contains("`publish` write grants")),
        "{p:?}"
    );
}

#[test]
fn red_proof_disabled_version_gate_is_rejected() {
    let p = mutated(
        "if [ \"${GITHUB_REF_NAME}\" != \"v${version}\" ]; then",
        "if false && [ \"${GITHUB_REF_NAME}\" != \"v${version}\" ]; then",
    );
    assert!(
        p.iter()
            .any(|m| m.contains("tag-equals-version") || m.contains("bypass")),
        "{p:?}"
    );
}

#[test]
fn red_proof_branch_filter_on_push_is_rejected() {
    let p = mutated("    tags: ['v*']", "    tags: ['v*']\n    branches: [main]");
    assert!(p.iter().any(|m| m.contains("`push:` children")), "{p:?}");
}

#[test]
fn red_proof_rosetta_missing_must_fail_a_tag_push() {
    let p = mutated("::error::Rosetta", "::warning::Rosetta");
    assert!(p.iter().any(|m| m.contains("Intel smoke")), "{p:?}");
}

#[test]
fn red_proof_checkout_must_not_persist_credentials() {
    let p = mutated("          persist-credentials: false\n", "");
    assert!(p.iter().any(|m| m.contains("persist-credentials")), "{p:?}");
}

#[test]
fn red_proof_tag_must_be_annotated_and_on_main() {
    let p = mutated(
        "git merge-base --is-ancestor",
        "git merge-base --not-checked",
    );
    assert!(p.iter().any(|m| m.contains("is-ancestor")), "{p:?}");
    let p = mutated("is not annotated", "is fine");
    assert!(p.iter().any(|m| m.contains("is not annotated")), "{p:?}");
}

#[test]
fn red_proof_plain_cat_file_tag_check_is_rejected() {
    let p = mutated(
        "kind=$(gh api \"repos/${GH_REPO}/git/ref/tags/${TAG}\" --jq .object.type)",
        "kind=$(git cat-file -t \"refs/tags/${GITHUB_REF_NAME}\")",
    );
    assert!(
        p.iter()
            .any(|m| m.contains("cat-file") || m.contains("gh api")),
        "{p:?}"
    );
}

#[test]
fn red_proof_removing_the_api_tag_check_is_rejected() {
    let p = mutated(
        "kind=$(gh api \"repos/${GH_REPO}/git/ref/tags/${TAG}\" --jq .object.type)",
        "kind=tag",
    );
    assert!(
        p.iter()
            .any(|m| m.contains("`gh api`") || m.contains("gh api")),
        "{p:?}"
    );
}

#[test]
fn red_proof_quoted_or_commented_write_grants_are_rejected() {
    let p = mutated(
        "      contents: write",
        "      contents: write\n      packages: 'write'",
    );
    assert!(
        p.iter().any(|m| m.contains("`publish` write grants")),
        "{p:?}"
    );
    let p = mutated(
        "      contents: write",
        "      contents: write\n      id-token: write # oidc",
    );
    assert!(
        p.iter().any(|m| m.contains("`publish` write grants")),
        "{p:?}"
    );
}

#[test]
fn red_proof_gh_use_outside_the_guarded_step_is_rejected() {
    let p = mutated("      - name: write and verify SHA256SUMS\n", "      - name: x\n        run: gh release list\n      - name: write and verify SHA256SUMS\n");
    assert!(p.iter().any(|m| m.contains("gh release")), "{p:?}");
    let p = mutated("      - name: write and verify SHA256SUMS\n", "      - name: x\n        env:\n          GH_TOKEN: t\n        run: gh api user\n      - name: write and verify SHA256SUMS\n");
    assert!(p.iter().any(|m| m.contains("outside the guarded")), "{p:?}");
}

#[test]
fn red_proof_continue_on_error_and_job_level_if_are_rejected() {
    let p = mutated(
        "    timeout-minutes: 30\n",
        "    timeout-minutes: 30\n    continue-on-error: true\n",
    );
    assert!(p.iter().any(|m| m.contains("continue-on-error")), "{p:?}");
    let p = mutated(
        "    needs: check\n    runs-on: ${{ matrix.os }}",
        "    needs: check\n    if: always()\n    runs-on: ${{ matrix.os }}",
    );
    assert!(p.iter().any(|m| m.contains("job-level")), "{p:?}");
}

// ---- SPEC-043: the fuzz graph's lock is committed and current. ----

#[test]
fn fuzz_lock_names_the_released_version() {
    let p = fuzz_lock_problems(&read("fuzz/Cargo.lock"));
    assert!(p.is_empty(), "{p:?}");
}

#[test]
fn red_proof_fuzz_lock_version_mismatch_is_rejected() {
    let lock = read("fuzz/Cargo.lock");
    // Rewrite the exif-core version line whatever it is now, so the proof holds
    // on a current lock and on a stale one.
    let entry = "name = \"exif-core\"\nversion = \"";
    let at = lock
        .find(entry)
        .expect("fuzz/Cargo.lock has no exif-core entry")
        + entry.len();
    let end = at + lock[at..].find('"').expect("unterminated version");
    let wrong = format!("{}9.9.9{}", &lock[..at], &lock[end..]);
    assert_ne!(lock, wrong);
    let p = fuzz_lock_problems(&wrong);
    assert!(p.iter().any(|m| m.contains("is not")), "{p:?}");

    // A different version also fails when it is the old placeholder.
    let zero = format!("{}0.0.0{}", &lock[..at], &lock[end..]);
    assert!(!fuzz_lock_problems(&zero).is_empty());

    // A second exif-core entry after the real one must not hide behind it.
    let duplicate = format!("{lock}\n[[package]]\nname = \"exif-core\"\nversion = \"0.0.0\"\n");
    let p = fuzz_lock_problems(&duplicate);
    assert!(p.iter().any(|m| m.contains("more than one")), "{p:?}");

    // No exif-core entry at all.
    let missing = lock.replacen("name = \"exif-core\"\n", "name = \"exif-corex\"\n", 1);
    assert_ne!(lock, missing);
    let p = fuzz_lock_problems(&missing);
    assert!(
        p.iter().any(|m| m.contains("not in fuzz/Cargo.lock")),
        "{p:?}"
    );
}

/// Every problem with how the fuzz graph's clippy gates read the lock (SPEC-043):
/// each fuzz clippy invocation must carry a `--locked` (or `--frozen`, which implies
/// it) TOKEN among cargo's own arguments: before the first `--` token (after it, it
/// would be passed to clippy-driver) and outside any comment. This is checked on
/// EVERY `clippy --manifest-path fuzz/Cargo.toml` line of ci.yml and on EVERY
/// `cargo +stable clippy` invocation of the `lint-fuzz` recipe (not on its
/// `clippy --version` probe), and at least one of each must exist.
fn fuzz_clippy_locked_problems(ci: &str, just: &str) -> Vec<String> {
    let mut p = Vec::new();
    let mut ci_seen = false;
    for line in without_comments(ci)
        .lines()
        .filter(|l| l.contains("clippy --manifest-path fuzz/Cargo.toml"))
    {
        ci_seen = true;
        if !cargo_args_are_locked(&code_tokens(line)) {
            p.push(format!("CI fuzz clippy is not --locked: {line}"));
        }
    }
    if !ci_seen {
        p.push("ci.yml has no fuzz clippy step".into());
    }

    // Each recipe invocation starts at a line that begins with the
    // `PATH=... cargo +stable clippy` command (the `printf` probe's own
    // `clippy --version` line begins with a quote) and runs while lines end in `\`.
    let mut invocations: Vec<Vec<&str>> = Vec::new();
    let mut continues = false;
    for raw in just
        .lines()
        .skip_while(|l| !l.starts_with("lint-fuzz:"))
        .skip(1)
        .take_while(|l| l.starts_with(' ') || l.is_empty())
    {
        let mut tokens = code_tokens(raw);
        let starts = tokens.first().is_some_and(|t| t.starts_with("PATH="))
            && tokens.join(" ").contains("cargo +stable clippy");
        if tokens.is_empty() || !(starts || continues) {
            continues = false;
            continue;
        }
        continues = tokens.last() == Some(&"\\");
        if continues {
            tokens.pop();
        }
        if starts {
            invocations.push(Vec::new());
        }
        if let Some(current) = invocations.last_mut() {
            current.extend(tokens);
        }
    }
    if invocations.is_empty() {
        p.push("just lint-fuzz has no `cargo +stable clippy` invocation".into());
    }
    for tokens in &invocations {
        if !cargo_args_are_locked(tokens) {
            p.push(format!(
                "just lint-fuzz is not --locked: {}",
                tokens.join(" ")
            ));
        }
    }
    p
}

/// The whitespace-separated tokens of a line up to the first token that starts with
/// `#`. Whitespace includes tabs, so `\t# note` is a comment, as the shell and YAML
/// both treat it.
fn code_tokens(line: &str) -> Vec<&str> {
    line.split_whitespace()
        .take_while(|t| !t.starts_with('#'))
        .collect()
}

/// Whether cargo's half of a clippy command (the tokens before the first `--`,
/// after which arguments belong to clippy-driver) has a `--locked` or `--frozen`
/// token. `--frozen` implies `--locked`, so it is accepted.
fn cargo_args_are_locked(tokens: &[&str]) -> bool {
    tokens
        .iter()
        .take_while(|t| **t != "--")
        .any(|t| *t == "--locked" || *t == "--frozen")
}

#[test]
fn fuzz_clippy_and_lint_fuzz_read_the_lock_locked() {
    let p = fuzz_clippy_locked_problems(&read(".github/workflows/ci.yml"), &read("app.just"));
    assert!(p.is_empty(), "{p:?}");
}

#[test]
fn red_proof_fuzz_clippy_locked_check_rejects_mutants() {
    let ci = read(".github/workflows/ci.yml");
    let just = read("app.just");
    assert!(fuzz_clippy_locked_problems(&ci, &just).is_empty());

    let ci_tail = "--manifest-path fuzz/Cargo.toml --locked --all-targets -- -D warnings";
    let just_tail = "--manifest-path fuzz/Cargo.toml --locked --all-targets -- -D warnings";
    let probe = "+stable clippy --version";
    assert!(ci.contains(ci_tail) && just.contains(just_tail) && just.contains(probe));

    // Each mutant is built from the real file and must change it.
    let ci_mutants = [
        (
            "CI: --locked after ` -- `",
            ci.replace(
                ci_tail,
                "--manifest-path fuzz/Cargo.toml --all-targets -- --locked -D warnings",
            ),
        ),
        (
            "CI: flag dropped",
            ci.replace(
                ci_tail,
                "--manifest-path fuzz/Cargo.toml --all-targets -- -D warnings",
            ),
        ),
        (
            "CI: flag removed, YAML trailing comment left",
            ci.replace(
                ci_tail,
                "--manifest-path fuzz/Cargo.toml --all-targets # --locked",
            ),
        ),
        (
            "CI: second, unlocked fuzz clippy after the real one",
            ci.replace(
                ci_tail,
                &format!(
                    "{ci_tail}\n      - run: cargo clippy --manifest-path fuzz/Cargo.toml \
                     --all-targets -- -D warnings"
                ),
            ),
        ),
    ];
    let mut accepted: Vec<&str> = Vec::new();
    for (name, mutant) in &ci_mutants {
        assert_ne!(&ci, mutant, "{name}: mutation did not apply");
        if fuzz_clippy_locked_problems(mutant, &just).is_empty() {
            accepted.push(name);
        }
    }
    let just_mutants = [
        (
            "recipe: --locked after ` -- `",
            just.replace(
                just_tail,
                "--manifest-path fuzz/Cargo.toml --all-targets -- --locked -D warnings",
            ),
        ),
        (
            "recipe: --locked only on the version probe",
            just.replace(
                just_tail,
                "--manifest-path fuzz/Cargo.toml --all-targets -- -D warnings",
            )
            .replace(probe, "+stable clippy --version --locked"),
        ),
        (
            "recipe: flag removed, trailing comment left",
            just.replace(
                just_tail,
                "--manifest-path fuzz/Cargo.toml --all-targets -- -D warnings # --locked",
            ),
        ),
        (
            "recipe: flag removed, comment line left",
            just.replace(
                just_tail,
                "--manifest-path fuzz/Cargo.toml --all-targets -- -D warnings\n    # --locked",
            ),
        ),
        (
            "recipe: flag dropped",
            just.replace(
                just_tail,
                "--manifest-path fuzz/Cargo.toml --all-targets -- -D warnings",
            ),
        ),
        (
            "recipe: flag removed, tab-led trailing comment left",
            just.replace(
                just_tail,
                "--manifest-path fuzz/Cargo.toml --all-targets\t# --locked",
            ),
        ),
        (
            "recipe: second, unlocked invocation after the real one",
            just.replace(
                just_tail,
                &format!(
                    "{just_tail}\n    PATH=\"$HOME/.cargo/bin:$PATH\" ~/.cargo/bin/cargo +stable clippy \\\n        \
                     --manifest-path fuzz/Cargo.toml --all-targets -- -D warnings"
                ),
            ),
        ),
    ];
    for (name, mutant) in &just_mutants {
        assert_ne!(&just, mutant, "{name}: mutation did not apply");
        if fuzz_clippy_locked_problems(&ci, mutant).is_empty() {
            accepted.push(name);
        }
    }
    assert!(accepted.is_empty(), "mutants accepted: {accepted:?}");
}
