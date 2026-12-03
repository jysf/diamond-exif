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
  id: HANDOFF-100
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-03
  status: completed                # pending | accepted | completed | rejected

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
  agent: claude-sonnet-5-5
  verdict: null
  basis: estimate
  tokens_total: null
  estimated_usd: null
  duration_minutes: 90
  branch: feat/spec-042-exif-core-prerelease
  pr: 78
  completed_at: 2026-12-03
  notes: "tokens_total is null on purpose: the delegated run cannot see its own spend; the orchestrator records the harness figure. Duration is an estimate."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-100: exif-core crates.io pre-release (Phase 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-042 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in **one part**: AC1 to AC8, the reversible **Phase 1** of a release, ending with every gate green and the PR opened.

**You do not publish anything.** Never run `cargo publish` without `--dry-run`, never create or push a tag, never log in to crates.io, never read or handle a token. Phase 2 (the tag and the publish) is jysf's, after your PR merges.

The design is done. **DEC-024** is normative. Before you start, check DEC-024's `status:` says `accepted`. If it still says `proposed`, stop and report. If a measurement in the spec does not reproduce (the package list, the three rustdoc warnings), add a question to `guidance/questions.yaml`, stop and report; do not edit DEC-024 to fit.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §11, §12, §13, §15 ("During build") and "During ship".
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-042-exif-core-crates-io-pre-release.md`**: the source of truth. Context, Release Scope, Decisions, Inputs, Outputs, Release Pre-Flight, AC1 to AC8, Failing Tests, Non-Goals, Notes.
4. `decisions/DEC-024-*.md`, then `decisions/DEC-016-*.md` (the binary release this extends; item 2 is what DEC-024 amends).
5. `Cargo.toml`, `tests/release_layout.rs` (how the current guard and its red-proofs work: `cargo_problems`, `mutated`), `.github/workflows/release.yml` (the notes extraction at "release notes from the CHANGELOG section"; you do **not** change this file), `.github/workflows/ci.yml`, `app.just`.
6. The three rustdoc warning sites: `src/report/mod.rs:20`, `src/audit/preview.rs:116`, `src/lib.rs:6`. Reproduce them first with `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --lib`.
7. `projects/PROJ-001-diamond-exif-m1/specs/done/SPEC-024-*.md` for how the last release spec filled its pre-flight.

### Decisions that apply

- `DEC-024`: version `0.2.0-alpha.1`; one tag for both channels (`release.yml` unchanged); jysf publishes locally; `publish = ["crates-io"]` guarded by the layout test; metadata; nothing stable; rollback by yank.
- `DEC-016`: the binary release process, unchanged apart from item 2.

### Constraints that apply

- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty.
- `#![forbid(unsafe_code)]`; no behaviour change in `src/` (doc comments only).
- `test-before-implementation`: the red commit holds the new layout tests (and `just doc` red on the tree).

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. CI's clippy runs on **latest stable**: run clippy on both.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 for the oracle tests: run it, never read it, **never pass `-m`**.
- Scratch work (the clean clone, the consumer crate) goes under `/private/tmp/claude-501/spec042-build/`, each with its own `CARGO_TARGET_DIR`.

### Housekeeping

- Commit on `feat/spec-042-exif-core-prerelease` (it holds the frame and design commits), push, and open the PR against `main`.
- Restore `fuzz/Cargo.lock` if a run changes it. Never commit `decisions/INDEX.md`. Never `git stash` bare.
- Run anything over about 2 minutes in the background, and **wait for it to finish (or stop it) before you report**. Leave no background processes.

## Expected Deliverables

- AC1 to AC8 met, red then green.
- **The PR** against `main`; its description names HANDOFF-100, SPEC-042, STAGE-015, PROJ-001, DEC-024, and says plainly that nothing was published or tagged.
- **In the handback:**
  - the red and green SHAs;
  - the AC2 red-proof results;
  - the AC3 evidence (`just doc` red before, green after, red with a reintroduced broken link) and the `src/` diff confirming doc comments only;
  - the AC4 package list (file count, compressed size) and the `cargo publish --locked --dry-run` result from a clean clone;
  - the AC5 consumer-smoke output (which fixture, which assertions);
  - the AC6 notes extraction output (first and last lines);
  - each pre-flight item you could verify `[now]`, with evidence, and which stay `[cut]`;
  - any deviation.

## Out of Scope

- The publish, the tag, any crates.io login or token (Phase 2, jysf).
- Any change to `.github/workflows/release.yml`.
- Trusted Publishing, `non_exhaustive` changes, splitting the bin, any library or CLI behaviour change, STAGE-014.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block above AND the `## Handback` section below.** Leave `tokens_total` null: the delegated run cannot see its own spend, so the orchestrator records the harness figure. Say so in `notes`.

**On success:**
1. Fill the `handback:` front-matter, with `tokens_total: null` and a note.
2. Fill the `## Handback` section. The reflection is part of it.
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open the PR.

**If you cannot complete the task:**
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected` and `handback.status` → `blocked`.
3. Set the spec's `task.blocked: true`, and add a question to `/guidance/questions.yaml`.

---

## Handback

## Handback

### Execution notes

- **Branch / PR:** `feat/spec-042-exif-core-prerelease`; https://github.com/jysf/diamond-exif/pull/78 (the frame PR #77 had already merged, so a new PR was opened from the same branch; it also carries the design and DEC-024 acceptance commits).
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** yes, AC1 to AC8. Nothing was published, tagged, logged in or tokened. `[dependencies]` is still empty; `release.yml` is byte-identical to `origin/main`.
- **Commits:** red `124437f` (tests and `just doc` red), green `c6b5cf4`, then this handback commit.

**AC2 red-proofs.** On the red commit's tree (manifest still `0.1.0-alpha.1`, `publish = false`) nine tests failed: `cargo_version_and_registry_are_as_released`, `changelog_and_readme_carry_the_release`, `red_proof_publish_false_is_rejected`, `red_proof_missing_publish_line_is_rejected`, `red_proof_other_registry_is_rejected`, `red_proof_version_lock_mismatch_is_rejected`, `red_proof_missing_metadata_is_rejected`, `red_proof_changelog_section_must_exist_and_be_non_empty`, `red_proof_cargo_version_change_is_rejected`; the other 22 passed. After the green commit all 31 pass. The guard now demands exactly one `publish` line equal to `publish = ["crates-io"]` (so `publish = false`, no line, `["other"]`, `["crates-io", "other"]`, `["other", "crates-io"]` and `publish = true` each fail), plus the lock agreeing, the DEC-024 keywords and categories, and the description ending `(pre-release).`. The changelog check was split into `changelog_problems()` so a missing heading and an empty section are shown red on mutated copies.

**AC3 docs.**
- Red before: `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --lib` on the unchanged tree failed with the three expected errors (`src/audit/preview.rs:116` unresolved `ContainerKind::strippable`; `src/report/mod.rs:20` link to private `csv::HEADER`; `src/lib.rs:6` `write` both a module and a macro). Reproduced as specified.
- Green: `just doc` passes on 1.90.0 and on latest stable (rustc 1.100.1).
- Red again: reintroducing the link `[`csv::HEADER`]` in `src/report/mod.rs` made `just doc` fail with the same error (file restored afterwards).
- `src/` diff is three doc-comment lines only (`mod@write`; `ContainerKind::strippable` given its path `super::ContainerKind::strippable`; `csv::HEADER` as plain code). A grep of the `src/` diff for any changed line that is not a `//!` or `///` comment returned nothing.
- CI job `rust / doc -D warnings` added to `ci.yml` (on `dtolnay/rust-toolchain@1.90.0`, the pinned toolchain), mirroring `just doc`.

**AC4 packaging** (clean clone of the pushed branch at `c6b5cf4`, `/private/tmp/claude-501/spec042-build/clone`, own target dir).
- `cargo package --list --locked`: 54 files: `.cargo_vcs_info.json`, `Cargo.lock`, `Cargo.toml`, `Cargo.toml.orig`, `LICENSE-APACHE`, `LICENSE-MIT`, `README.md`, and 47 `src/**/*.rs` files (the frame measured 53; the extra one is `.cargo_vcs_info.json`, which only a git checkout produces). No `tests/`, `fuzz/`, fixtures or process directories.
- `cargo publish --locked --dry-run`: passed. `Packaged 54 files, 1.1MiB (275.6KiB compressed)`, verified (compiled the packaged crate), then `warning: aborting upload due to dry run`. No token was needed or used. The expected warnings say each integration test is not in the package.

**AC5 consumer smoke** (`/private/tmp/claude-501/spec042-consumer/`, 1.90.0, `path` dependency on the unpacked `target/package/exif-core-0.2.0-alpha.1`). Fixture: `fuzz/seeds/audit/audit-full-house-tiff` (tracked in git, 200 bytes, sha256 `f11000e40166ead50f978f770148ac7971c429a8bda7023c3065cb47f855d3fe`), via `include_bytes!`. A first try with `audit-dng-identity-le` was dropped because that DNG has no Exif IFD (empty block). Assertions: `exif_block(SRC, &BlockOptions::new())` is Ok; `write(8)` is non-empty and its length equals `len()`; `exif_position()` is `Some`; then `BlockOptions::new().with_policy(StripPolicy::AllPii)` is Ok, writes non-empty at base 8 and is no longer than the plain block. Output: `default: len=48 exif_position=Some(0) omitted=1`, `AllPii:  len=6 exif_position=Some(0) omitted=4`, `OK`.

**AC6 changelog and README.** Heading `## [0.2.0-alpha.1] - 2026-12-03` with an empty `## [Unreleased]` above; the section opens with a line naming this as exif-core's first crates.io release. `release.yml`'s awk (copied verbatim) on the new changelog gives a 22-line non-empty `notes.md`. First line: blank; first text: "This is the first release of `exif-core` on crates.io, as a pre-release: pin it exactly (`exif-core = "=0.2.0-alpha.1"`)...". Last line: the "Strip writer hardening (PATCH-001; ...)" entry, the last of `### Fixed`. It contains no `## ` heading. README: status table and "What to expect" say crates.io pre-release, `exif-core = "=0.2.0-alpha.1"`, `cargo install exif-core` works but is unsupported; Install names `0.2.0-alpha.1`/`v0.2.0-alpha.1`; "not published" is gone (the layout test asserts it).

**AC7.** DEC-024 was `status: accepted` on entry. DEC-016 has an amendment note above its title; `decisions/INDEX.md` not committed.

**AC8 gates** (1.90.0 unless noted): `just lint` 0; `just lint-fuzz` 0 (its recipe pins stable); `just lint-no-allow` 0; `just forbid-unsafe` 0; `just deny` and `just deny-fuzz` "licenses ok"; `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 47 test binaries, 1717 passed, 0 failed, 25 ignored (all pre-existing `#[ignore]`), no oracle skip lines (a first run was cut short when its wrapper was backgrounded and was rerun in full); `just doc` 0; `just validate` 0 (43 artifacts); `just cost-audit` 0; `cargo fmt --check` clean; `cargo clippy --all-targets --all-features -- -D warnings` clean on latest stable (1.100.1); `git diff --quiet origin/main -- .github/workflows/release.yml` clean. `fuzz/Cargo.lock` was changed by `lint-fuzz` and restored.

**Pre-flight (`[now]` items).**
- 1 (manifest): `Cargo.toml`, `Cargo.lock`, `tests/release_layout.rs` and the changelog heading all say `0.2.0-alpha.1` (layout test green). Tag, `release.yml` check, `--version` output and crates.io page stay `[cut]`.
- 3 (`[now]`): clean-clone `cargo package --list` and `cargo publish --locked --dry-run` as in AC4. docs.rs and the fresh-crate resolve from crates.io stay `[cut]`.
- 5 (`[now]`): AC5 above. The `[cut]` run against crates.io and the binary smoke from `release.yml` stay `[cut]`.
- Stay `[cut]`: 2 (binary artifact trust), 6 (rollback; recorded, not exercised). 4 is N/A.

### Cost self-report

- **Tokens (total):** null. The delegated run cannot see its own spend; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 90 (estimate)
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - Package list is 54 files, not the 53 measured at frame: the extra entry is `.cargo_vcs_info.json`, which cargo adds in a git checkout (allowed by AC4).
  - The consumer fixture is `fuzz/seeds/audit/audit-full-house-tiff` (a TIFF) because the committed DNG seed has no Exif IFD.
  - The `doc` CI job runs on `dtolnay/rust-toolchain@1.90.0` (the "pinned toolchain", as the msrv job does); latest stable was checked locally.
  - The red commit also holds the `just doc` recipe and its CI job (so `just doc` is red on that tree), not only the layout tests.
  - Changelog date is today (2026-12-03); if the PR merges on a later day, the heading date is stale by that much.
- **Follow-up work identified:** Phase 2 (jysf): DEC-024 item 3 order, then the `[cut]` pre-flight items.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Which committed fixture to use for the smoke: "a committed TIFF or DNG fixture" does not name one, and the obvious DNG seed has no Exif IFD. Naming a seed would have saved a loop.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The note that `just test` runs for minutes and must be started with run_in_background (a plain backgrounded subshell is killed when the tool call returns) would help cold agents.

3. **If you did this task again, what would you do differently?**
   — Start the full test run with `run_in_background` from the first go, and pick the smoke fixture by scanning the seeds once.
