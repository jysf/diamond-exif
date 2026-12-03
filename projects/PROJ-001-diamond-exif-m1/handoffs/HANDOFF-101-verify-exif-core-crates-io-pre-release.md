---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-101
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: completed                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-042

project:
  id: PROJ-001
  stage: STAGE-015
repo:
  id: diamond-exif

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed
  agent: claude-opus-5-5
  verdict: punch-list
  basis: agent-result
  tokens_total: 176066
  estimated_usd: null
  duration_minutes: 12
  branch: claude/spec-042-verify
  pr: 78
  completed_at: 2026-12-03
  notes: "Verify subagent; the orchestrator recorded the harness figure: 176,066 tokens, 54 tool calls, 704 s. Punch list at 2c1d2dc: 1 M (changelog section omits the PNG/WebP walk, read, audit and strip specs), 2 L (the [Unreleased] check matches prose; the publish line is not tied to [package])."
  synced_at: 2026-12-03
---

# HANDOFF-101: exif-core crates.io pre-release (Phase 1), verify

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-042 to an independent `claude-opus-5-5` verifier for the **verify** cycle. One run of `claude-sonnet-5-5` built Phase 1 from HANDOFF-100 (PR #78). You did not write this change. Review it cold.

This is the reversible Phase 1 of a release: version `0.2.0-alpha.1`, `publish = ["crates-io"]`, crate metadata, a layout-test guard, three rustdoc fixes plus a `just doc` CI job, CHANGELOG and README. Phase 2 (the tag and `cargo publish`) is jysf's, after merge. DEC-024 (accepted) is normative; its choices are not open for review, only for checking.

**You publish nothing.** Never run `cargo publish` without `--dry-run`, never create or push a tag, never log in to crates.io, never read or handle a token.

**What the builder reported, so you know where to look hardest:**
- Red `124437f` (9 of 31 layout tests fail, `just doc` fails), green `c6b5cf4`; handback commits after.
- AC2 red-proofs: `publish = false`, no `publish` line, `["other"]`, `["crates-io","other"]`, `["other","crates-io"]`, `publish = true`, lock version mismatch, missing keywords, missing and empty changelog section.
- AC3: `src/` diff is 3 doc-comment lines; `just doc` green on 1.90.0 and stable 1.100.1; re-breaking the `csv::HEADER` link turns it red.
- AC4: clean clone, `cargo package --list --locked` = 54 files (frame measured 53; the builder says the extra is `.cargo_vcs_info.json`), `cargo publish --locked --dry-run` passes, 275.6 KiB compressed.
- AC5: consumer at `/private/tmp/claude-501/spec042-consumer/` against the unpacked package, fixture `fuzz/seeds/audit/audit-full-house-tiff` (the DNG seed has no Exif IFD). Output: default len 48, AllPii len 6.
- AC6: the `release.yml` awk extraction gives a 22-line `notes.md`.
- Changelog dated 2026-12-03.

**Read first:**
- `AGENTS.md`: §12, §15 "During verify", "During ship".
- `guidance/toolchain-brief.md`, `guidance/constraints.yaml`.
- `projects/PROJ-001-diamond-exif-m1/specs/SPEC-042-exif-core-crates-io-pre-release.md`: Release Scope, Outputs, Release Notes, Release Pre-Flight, AC1 to AC8, Failing Tests, Non-Goals.
- `HANDOFF-100-*.md`: the build brief and its handback.
- `decisions/DEC-024-*.md`, `decisions/DEC-016-*.md`.

**The change:** `git diff origin/main origin/feat/spec-042-exif-core-prerelease` (PR #78).

## Decisions that apply

- `DEC-024` (accepted): version, one tag for both channels, local publish by jysf, `publish = ["crates-io"]` guarded by the layout test, metadata, nothing stable, rollback by yank.
- `DEC-016`: unchanged apart from item 2.

## Constraints that apply

- `test-before-implementation`: red `124437f`, green `c6b5cf4`.
- `no-new-top-level-deps-without-decision`: `[dependencies]` empty.
- `#![forbid(unsafe_code)]`; no behaviour change in `src/`.

## What to establish (evidence for each, not opinion)

1. **The guard really guards (AC2).** Read `tests/release_layout.rs`. In scratch copies of the real `Cargo.toml`, `Cargo.lock` and `CHANGELOG.md`, confirm each red-proof fails for the reason it names and not by accident (for instance a red-proof that fails because the file no longer parses at all). Try faults the builder did not list: `publish = [ "crates-io" ]` with spaces, `publish=["crates-io"]`, a second `publish` line under another table (e.g. `[package.metadata.x]`), a `publish` line commented out, the version bumped in `Cargo.toml` only, a changelog section with only whitespace, the `[Unreleased]` heading removed. For each, say whether the guard goes red and whether it should (a guard that rejects a semantically equal line is a note, a guard that accepts a wrong one is a finding).
2. **The red-proofs exercise the real check.** Confirm the mutated-copy tests call the same function the green test uses, not a copy.
3. **Docs (AC3).** Reproduce `just doc` red on `origin/main` (three warnings) and green at the tip, on 1.90.0 and latest stable. Confirm each fix renders a correct link, not just a silenced one: open the generated HTML (`target/doc/exif_core/...`) for the three sites and check the `strippable` link targets the real fn and `mod@write` targets the module. Confirm the `src/` diff is doc comments only. Confirm the CI job runs `just doc` (or its exact command) and would fail on a warning.
4. **Packaging (AC4), yourself.** In a fresh clone of the PR branch tip under `/private/tmp/claude-501/spec042-verify/`, with its own `CARGO_TARGET_DIR`: `cargo package --list --locked` (list every file; any test, fixture, fuzz, process, `.github` or `docs/` file is a finding), and `cargo publish --locked --dry-run`. Explain the 53 → 54 difference from the frame measurement. Check the packaged `Cargo.toml` carries the description, license, repository, keywords, categories, `rust-version`, `readme`, and that `cargo package` emits no warnings (e.g. a missing field or a README path).
5. **Consumer smoke (AC5), yourself.** Rebuild a scratch consumer against the unpacked package (not the repo) on 1.90.0. Confirm it really resolves to `target/package/exif-core-0.2.0-alpha.1/` and not to the worktree. Judge whether the assertions are meaningful (an Exif position, a non-empty block, AllPii smaller) and whether the TIFF substitution for the DNG is acceptable.
6. **Changelog and README (AC6).** Run `release.yml`'s exact extraction (copy the awk line from the workflow, do not retype it) on the new `CHANGELOG.md` with `VERSION=0.2.0-alpha.1`; confirm the notes are the whole section and nothing from the next one. Compare the section with SPEC-042's Release Notes (headline, the `rights` breaking note, the exact-pin instruction). Read the README's status table, "What to expect", Install and the crates.io wording for accuracy, including that a plain `"0.2"` requirement would not select a pre-release. Check no other place in the repo still says the library is not published or names `0.1.0-alpha.1` as current (`grep -rn`, outside history files like CHANGELOG's older section and done specs).
7. **Decisions (AC7).** DEC-024 `accepted`; DEC-016's amendment note is accurate and changes nothing else; `decisions/INDEX.md` untracked.
8. **Workflows.** `release.yml` unchanged against `origin/main`. Read `release.yml`'s check job and confirm that with this manifest the tag `v0.2.0-alpha.1` would pass its version check, and that nothing in `release.yml` or `ci.yml` relied on `publish = false` (grep both).
9. **Red commit.** Judge whether `124437f` meets `test-before-implementation`.
10. **Gates on 1.90.0, clippy on latest stable too:** `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (no skips), `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`. Report PR #78's CI state at the tip.
11. **Pre-flight.** For items marked `[now]`, confirm the evidence; for `[cut]`, confirm the commands in SPEC-042 and DEC-024 are right for the installed `gh` and `cargo` (`gh release delete --help`, `cargo yank --help`, `cargo publish --help` for `--locked`/`--dry-run`), without running them for real.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 for the oracle tests: run it, never read it, **never pass `-m`**.
- Scratch copies with their own `CARGO_TARGET_DIR`s, under `/private/tmp/claude-501/spec042-verify/`.

## Housekeeping

- Work on your own branch `claude/spec-042-verify` from the PR tip; commit only the handback (this file and anything `just handback-sync` needs), push it, and say so. Do not push to the feature branch.
- Restore `fuzz/Cargo.lock` after any run that changes it. Never commit `decisions/INDEX.md`. Never `git stash` bare.
- Run anything over about 2 minutes in the background, and wait for it to finish before you report. Leave no background processes.

## Expected Deliverables

Exactly ONE verdict, written into `## Handback` with evidence per item above:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

## Out of Scope

- The publish, the tag, any crates.io login or token.
- Changing the build (you report; you do not fix).
- DEC-024's choices themselves; STAGE-014.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `claude/spec-042-verify` (handback only); reviewed PR #78 at `2c1d2dc`.
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** AC1, AC2 (as specified), AC3, AC4, AC5, AC7, AC8 yes. AC6 is met as worded, but the section does not carry SPEC-042's Release Notes (punch item 1).
- **For `verify`:** ⚠ PUNCH LIST at `2c1d2dc`: one M and two L items. Nothing blocks the Phase 1 merge on safety grounds; item 1 should land before the tag, because the GitHub release notes are cut from that section.

### Punch list

1. **[M] The `[0.2.0-alpha.1]` changelog section (and so the GitHub release notes) leaves out the PNG and WebP support added since `v0.1.0-alpha.1`.** At `v0.1.0-alpha.1`, `src/write/` had no `png.rs` or `webp.rs`, and the crate had no `png`/`webp` modules (`git ls-tree v0.1.0-alpha.1 src/write/`). SPEC-028 to SPEC-032, 034 and 036 to 038 (PNG and WebP walk, read, audit and library strip) shipped after it, but none of them has a CHANGELOG entry (`grep -o "SPEC-0[0-9][0-9]" CHANGELOG.md` lists 025, 026, 027, 033, 039, 040, 041 after 017). The section mentions PNG/WebP only in the SPEC-039 "Changed" line (audit preview) and the SPEC-033 `rights` line. SPEC-042's Release Notes require a "PNG and WebP strip (library)" bullet, and that bullet has no counterpart. The headline wording also differs from the spec, though the first line carries the exact pin, the "may change the API" warning and the `rights` breaking note, so those three are covered. This was already missing from `[Unreleased]` on main, and the builder moved those entries as SPEC-042 Outputs said, so it is not a build error. It is still a release-content defect. **Fix:** before the tag, add one `### Added` entry covering PNG and WebP walk, read and audit, plus the library PNG/WebP strip (SPEC-028 to 032, 034, 036 to 038). Optionally align the first line with the spec headline.
2. **[L] The changelog guard's `[Unreleased]` check is satisfied by preamble prose.** `changelog_problems` uses `log.find("## [Unreleased]")`, and CHANGELOG line 5 says "Keep an `` `## [Unreleased]` `` section on top". Two mutations stay green: deleting the real heading on line 9, and moving it below `[0.2.0-alpha.1]`. **Fix:** look for a line equal to `## [Unreleased]` (`log.lines().position(|l| l.trim_end() == "## [Unreleased]")`) and add a red-proof that deletes it.
3. **[L] The publish guard does not check which table its line is in.** Remove the `[package]` publish line and append `[package.metadata.x]\npublish = ["crates-io"]`, and `cargo_problems` stays green. Cargo would then allow every registry. Reaching this takes a deliberate, reviewed edit, hence L. **Fix:** require the single `publish` line to sit between `[package]` and the next `[` header, with a red-proof.

### Evidence per item

1. **The guard guards (AC2).** All runs below appended a test to a scratch copy of `tests/release_layout.rs` (`/private/tmp/claude-501/spec042-verify/faults/`). That test feeds mutated copies of the real `Cargo.toml`/`Cargo.lock`/`CHANGELOG.md` to the real `cargo_problems`/`changelog_problems`.
   - **Red, rejecting a semantically equal line (note, by design: DEC-024 asks for the exact line):** `publish = [ "crates-io" ]`, `publish=["crates-io"]`, a trailing `# ok` comment, `['crates-io']`, `["crates-io",]`, and a multi-line `["crates-io"]` array.
   - **Red, correctly:** a second `publish = false` under `[package.metadata.x]` (two lines); a multi-line array adding `"other"`; a commented-only line (no line left); `"publish" = false`; the version bumped in `Cargo.toml` only (`Cargo.toml version is not`); the lock only (`Cargo.lock disagrees`); the description without "(pre-release)"; `categories` missing; a whitespace-only section (`section is empty`); a heading without ` - date` (`no [0.2.0-alpha.1] heading`).
   - **Correctly green:** a commented `# publish = false` added beside the real line.
   - **Green when it should be red:** `[Unreleased]` removed or moved below (punch 2); publish moved into a metadata table (punch 3).
   - **Green, notes only (L, no fix needed):** a heading dated `TBD` (release.yml's awk accepts it too); a section holding only `### Added` (release.yml's non-blank test accepts it too); the version check is `toml.contains(...)` anywhere, not the `[package]` version line. That is harmless while `[dependencies]` is empty.
   - Every builder red-proof fails for its named message (`publish lines`, `Cargo.lock disagrees`, `keywords`, `no [`, `empty`), not because the file failed to parse. The checks are string-based, so there is no parse step to fail.
2. **Red-proofs exercise the real check.** By reading: every red-proof calls the same `cargo_problems`, `changelog_problems` or `workflow_problems` that the green tests call, on `read()` of the real files (`manifest_with_publish`, `mutated`). None of them uses a copy of the logic.
3. **Docs (AC3).**
   - Red on `origin/main` (`git archive` into scratch): `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --lib` fails with exactly three errors (`preview.rs:116` unresolved `ContainerKind::strippable`, `report/mod.rs:20` private `csv::HEADER`, `lib.rs:6` `write` ambiguous), on 1.90.0 and on stable 1.100.1. Green at the tip on both (`just doc` exit 0; stable run in `gate-doc-stable.log`).
   - Rendered HTML: `audit/struct.Preview.html` links `enum.ContainerKind.html#method.strippable`, and that anchor exists. `index.html` links `write/index.html` with title `mod exif_core::write`, not the macro. `report/index.html` shows `csv::HEADER` as plain `<code>`, as the spec allows.
   - Re-breaking the link turns doc red again, both for `[`csv::HEADER`]` and for `[`write`]` without `mod@`.
   - The `src/` diff is three doc-comment lines (`///`/`//!`) and nothing else.
   - The CI job `doc` ("rust / doc -D warnings") runs the identical command on `dtolnay/rust-toolchain@1.90.0`, and `-D warnings` makes any warning fail it. It is green on PR #78.
4. **Packaging (AC4)**, from a fresh `git clone --branch feat/spec-042-exif-core-prerelease` (HEAD `2c1d2dc`), with `CARGO_TARGET_DIR=/private/tmp/claude-501/spec042-verify/tgt-clone`:
   - `cargo package --list --locked` gives 54 files: `.cargo_vcs_info.json`, `Cargo.lock`, `Cargo.toml`, `Cargo.toml.orig`, both LICENSE files, `README.md`, and 47 files under `src/`. No tests/, fuzz/, fixtures, process files, `.github` or `docs/`.
   - The `src/**/*_tests.rs` unit-test modules (`#[cfg(test)]`) are included. That is allowed (under `src/`) and harmless; noted only.
   - 53 → 54: the same list from a copy without `.git` is 53 files, and the diff is exactly `.cargo_vcs_info.json`. Cargo writes that file only when packaging from a git checkout, so the builder's explanation is confirmed.
   - `cargo publish --locked --dry-run` passes: "Packaged 54 files, 1.1MiB (275.6KiB compressed)", the package verify build succeeds, then "aborting upload due to dry run". The only other warnings are the 44 expected "ignoring test … not included".
   - The packaged `Cargo.toml` carries description, license, repository, keywords, categories, `rust-version = "1.90"`, `readme = "README.md"`, `publish = ["crates-io"]`, and an empty `[dependencies]`.
5. **Consumer smoke (AC5).** I wrote my own consumer at `/private/tmp/claude-501/spec042-verify/consumer/` with a path dependency on `tgt-clone/package/exif-core-0.2.0-alpha.1`. `cargo metadata` shows exif-core's `manifest_path` is that unpacked directory, not the worktree. It builds and passes on 1.90.0.
   - On `fuzz/seeds/audit/audit-full-house-tiff` (`include_bytes!` from the clone; byte-identical to the builder's `fixture.tiff`), the default build gives len 48, Exif at 0, GPS at 30, 1 omission. AllPii gives len 6 (an empty Exif IFD), GPS None, 4 omissions.
   - My assertions are strictly smaller under AllPii and different bytes. The builder's `<=` was weaker but still meaningful alongside the Exif-position and non-empty checks.
   - The DNG seed `audit-dng-identity-le` gives an empty block (len 0, no Exif position), which confirms the builder's reason for substituting the TIFF. SPEC-042 allows "a committed TIFF or DNG fixture", so the substitution is acceptable.
6. **Changelog and README (AC6).**
   - The `release.yml` line 236 awk, copied by `sed -n 236p`, run with `VERSION=0.2.0-alpha.1`, gives a 22-line `notes.md`. It equals CHANGELOG lines 12 to 33 exactly and stops before `## [0.1.0-alpha.1]`. The non-blank `grep` passes.
   - `## [Unreleased]` is empty and above the section.
   - Release Notes comparison: see punch 1.
   - README: the status table, "What to expect" and Install (`VERSION=0.2.0-alpha.1`, `v0.2.0-alpha.1`) are accurate, and `cargo install exif-core` is described as working but unsupported. README never suggests `"0.2"`; it says to pin `=0.2.0-alpha.1`, which is correct, since a `0.2` (caret) requirement does not match a pre-release.
   - `grep -rn` for "not published", "not on crates.io", `publish = false` and `0.1.0-alpha.1`, outside history (CHANGELOG older sections, done specs, handoffs, DEC-016/024, stage files), finds only `fuzz/Cargo.toml` (`publish = false`, correct for the fuzz crate), the layout test's own strings, the PROJ brief's STAGE-006 history line and a question log entry. Nothing is stale. README has no relative markdown links that would break on crates.io.
7. **Decisions (AC7).** DEC-024 `status: accepted`. DEC-016's diff is one added blockquote naming decision 2 as amended and saying every other item stands, which is accurate, with no other change. `git ls-files decisions/INDEX.md` is empty.
8. **Workflows.**
   - `git diff --quiet origin/main -- .github/workflows/release.yml` exits 0.
   - The check job's `sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1` gives `0.2.0-alpha.1`, so tag `v0.2.0-alpha.1` passes the `!= "v${version}"` comparison.
   - `grep -n -i "publish\|cargo package"` over `ci.yml` and `release.yml` finds only the new comment and the `publish:` job name. Nothing relied on `publish = false`.
9. **Red commit.** `124437f` touches only `tests/release_layout.rs`, `app.just` (the `doc` recipe) and `ci.yml` (the job). Run from a `git archive` with `--locked`, `release_layout` fails 9 of 31 (the main check, the README/changelog check and 7 red-proofs whose subjects were absent). `just doc` was red because `src/` equals main. It meets `test-before-implementation`.
10. **Gates** (worktree, 1.90.0): `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`, `just doc`, `just validate` (43 artifacts), `just cost-audit` and `cargo fmt --check` all exit 0.
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` exits 0: 1,717 passed, 0 failed, 25 ignored, across 47 test binaries. The ignored ones are the by-design `env_limit_child` helpers and one `--ignored` measurement; no oracle skip.
    - Stable 1.100.1: `cargo clippy --all-targets -D warnings` and `cargo doc -D warnings` both exit 0.
    - `fuzz/Cargo.lock` was restored after `lint-fuzz`/`deny-fuzz` changed it.
    - PR #78 CI at `2c1d2dc`: all 28 checks COMPLETED/SUCCESS (including `rust / doc -D warnings`, `rust / MSRV (1.90.0)` and `rust / test (with pinned ExifTool, oracle REQUIRED)`).
11. **Pre-flight.**
    - `[now]` 1 (manifest, lock, test constant and heading all say `0.2.0-alpha.1`), 3 (item 4 above) and 5 (item 5 above) are confirmed.
    - `[cut]`: with `gh` 2.105.0, `gh release delete` has `--cleanup-tag` and `-y/--yes`. With cargo 1.90.0, `cargo yank [CRATE] --version <VERSION>` accepts `cargo yank --version 0.2.0-alpha.1 exif-core`, and `cargo publish` has `--locked` and `-n/--dry-run`. None of these was run for real.

### Cost self-report

- **Tokens (total):** null. The verifier cannot read its own harness token count; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 45
- **Source of the number:** harness report (recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in the build. SPEC-042's Outputs ("the `[Unreleased]` entries move under") did not ask for the PNG/WebP entries that `[Unreleased]` never had (punch 1).
- **Follow-up work identified:** punch items 1 to 3, all small. Item 1 goes before the tag.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The Release Notes vs CHANGELOG relationship was implicit: the spec lists Release Notes content, but the Outputs only say to move `[Unreleased]`.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — A release spec should check the version section against `git log <previous tag>..`, not just against `[Unreleased]`, since `[Unreleased]` can lag.
3. **If you did this task again, what would you do differently?**
   — Write the fault-injection harness first (an appended test in a scratch copy calling the real functions). It answered items 1 and 2 in one run.
