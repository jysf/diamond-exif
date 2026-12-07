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
  id: HANDOFF-130
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-048

project:
  id: PROJ-001
  stage: STAGE-017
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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 130023             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 9
  branch: chore/spec-048-release-0-2-0-alpha-2
  pr: https://github.com/jysf/diamond-exif/pull/91
  completed_at: 2026-12-07               # YYYY-MM-DD
  notes: "APPROVED at 6247e2e. tokens_total left null: the delegated verifier cannot see its own spend; the orchestrator records the harness figure. tokens_total 130,023 and duration_minutes 9 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 41 tool uses, duration_ms 530,612), replacing the verifier's estimate of 40 minutes."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-07
---

# HANDOFF-130: exif-core 0.2.0-alpha.2: release the STAGE-016 fixes (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-048 to an independent `claude-opus-5-5` (verifier) for the **verify** cycle of a release's reversible Phase 1: PR #91, branch `chore/spec-048-release-0-2-0-alpha-2`, build red `d362c09`, green `4241f23`, tip at handoff `f4c2fae` plus the orchestrator's cost commit. You did not build this; review it cold. Verify the claims yourself against git and disk; do not take the build handback's numbers on trust.

**You publish nothing.** Never run `cargo publish` without `--dry-run`, never create or push a tag, never log in to crates.io, never handle a token. You make no code changes: you return a verdict.

## Context the Receiving Agent Needs

### Primary

1. `AGENTS.md` §12, §15 ("During verify", "During ship" and its release paragraph).
2. `guidance/toolchain-brief.md`, `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-048-exif-core-0-2-0-alpha-2-release-the-stage-016-fixes.md`**: Release Scope, Measured at design, Release Notes, Pre-Flight, AC1 to AC8, Failing Tests, Non-Goals.
4. `projects/PROJ-001-diamond-exif-m1/stages/STAGE-017-*.md`.
5. `decisions/DEC-024-*.md`; `decisions/DEC-011-*.md` and `decisions/DEC-020-*.md` (their latest amendments).
6. The build handback: `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-129-*.md`.
7. The shipped specs whose entries the changelog carries: `projects/PROJ-001-diamond-exif-m1/specs/done/SPEC-043-*.md` to `SPEC-047-*.md`.
8. The previous release's verify findings, for what tends to slip: `handoffs/HANDOFF-101-*.md` and `HANDOFF-103-*.md` (SPEC-042: an incomplete changelog section, then wording errors in it).

### What to check

1. **Red then green.** At `d362c09`, `cargo test --test release_layout` fails the tests the spec's Failing Tests list (and the new README proofs); at the tip all pass.
2. **AC1, AC2, AC5, AC8 scope.** `git diff origin/main...HEAD` touches only `Cargo.toml` (the version line), `Cargo.lock` and `fuzz/Cargo.lock` (one line each), `README.md` (the five sites), `CHANGELOG.md`, `tests/release_layout.rs`, and `projects/`. Nothing under `src/`, `.github/`, `decisions/`.
3. **AC3, the README guard.** Read `readme_problems` and its proofs. Does each of the five sites, set back alone, fail it, and the deleted `VERSION=` line too? Does the guard do what AC3 says and no more? The residuals AC3 accepts (a stable `0.2.0`, other spellings) are accepted in writing: do not report them as findings, and do not grow the guard. Report a finding only if a named site or rule is unguarded, or a check is wrong.
4. **AC4, the changelog, claim by claim.** Make your own check of every entry in `## [0.2.0-alpha.2]` against the shipped spec it names and the source on the branch: numbers, function names, failure texts, exit codes, file paths. Check the section is complete: every user-visible change between `v0.2.0-alpha.1` and the tip is in it (use `git log v0.2.0-alpha.1..HEAD -- src` and the specs in `specs/done/`). Run `release.yml`'s extraction yourself (`sed -n 236p .github/workflows/release.yml`, `VERSION=0.2.0-alpha.2`).
5. **AC6, packaging.** From your own clean clone of the pushed branch in a scratch directory with its own `CARGO_TARGET_DIR`: `cargo package --list --locked` and `cargo publish --locked --dry-run`.
6. **AC7, the smoke.** Write your own consumer from the spec's pre-flight item 5; run it against the unpacked package (green) and against `exif-core = "=0.2.0-alpha.1"` from crates.io (red).
7. **AC8, gates.** At least: `just lint`, `just lint-fuzz` (then `git status` must be clean, `fuzz/Cargo.lock` included), `just doc`, `cargo +stable clippy --all-targets -- -D warnings`, and `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no `SKIP` lines), `just validate`, `just cost-audit`. CI status of PR #91 (`gh pr checks 91`).
8. **The Release Notes and README** say nothing the code does not do.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on stable 1.100.1.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Scratch under `/private/tmp/claude-501/spec048-verify/`. Do your clean-clone work there; in the worktree, you may run tests but must leave `git status` clean. Never `git stash` bare; never commit `decisions/INDEX.md`; never kill a process you did not start.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA) / ⚠ PUNCH LIST / ❌ REJECTED. A punch list sizes each item M or L, names the file and line, and says what would fix it.

## Out of Scope

- Making fixes (the orchestrator routes them).
- The tag, the publish, the `[cut]` halves of the pre-flight.
- Guards for README spellings AC3 accepts as residuals.

## Return Criteria — how to hand back

Fill the `handback:` front-matter (`verdict`, `tokens_total: null` with a note that the orchestrator records the harness figure) and the `## Handback` section, set `handoff.status` and `handback.status` → `completed`, commit on the branch (`Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`), push, and reply with the verdict and the evidence for each check above.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-048-release-0-2-0-alpha-2`, https://github.com/jysf/diamond-exif/pull/91
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes (AC1 to AC8; the changelog date is the one noted below)
- **For `verify`:** ✅ APPROVED at `6247e2e`

Evidence, by check (scratch work in `/private/tmp/claude-501/spec048-verify/`, toolchain 1.90.0 unless noted):

1. **Red then green.** At `d362c09`, `cargo test --test release_layout`: 30 passed, 13 failed: the 7 the spec lists plus the 6 README proofs. With only the tip's CHANGELOG laid over `d362c09`, `changelog_and_readme_carry_the_release` fails on the README alone (no `exif-core = "=0.2.0-alpha.2"`, no `VERSION=0.2.0-alpha.2`, stale `0.2.0-alpha.1`). At the tip, from a clean clone: 43 passed, 0 failed.
2. **Scope.** `git diff origin/main...HEAD` (merge base = `origin/main` = `a2dc147`): `Cargo.toml` version line only; `Cargo.lock` and `fuzz/Cargo.lock` one line each; `README.md` the five sites only; `CHANGELOG.md` additions only; `tests/release_layout.rs`; `projects/`. `git diff --quiet origin/main -- .github/ src/ decisions/` holds.
3. **AC3.** Read `readme_problems` / `prerelease_versions` and the six proofs; each proof sets one site back on the real README (asserting the site occurs exactly once) and requires a message naming `0.2.0-alpha.1`. Mutation runs in a scratch clone: disabling rule (c) fails all five site proofs; disabling rule (b) fails the deleted-`VERSION=` proof. Note (no finding; AC3 asks for none): disabling rule (a) fails no proof, because both pin sites are also caught by (c); (a) is enforced only by the green test.
4. **AC4.** The four `[Unreleased]` entries carried over are byte-unchanged (diff is additions only). Every number checked against the shipped spec: SPEC-047 (763/3,000, 2,374, 178/3,000, 643, 5,602, `1db2414`, `O_NONBLOCK | O_NOFOLLOW`), SPEC-046 (1,635 of 6,379, 131 seeds, 16 single-category policies, `tests/preview_strip_parity.rs` exists), SPEC-044 (2,152 to 25 ms, 767 to 9.8 ms, 1,290 to 7.6 ms, about 15x vs 4.5 to 5.3x, 10 s vs 1 s, `O(E log E)`, `Some(0)` for a patch at 100 of a 10-byte input), SPEC-045 (all eight peak figures). Source: `CLOSED_LIST: [&str; 9]` with `changed during the scan` (`src/bin/exif-audit/read.rs:37`); `output_offset` validates via `checked` (`src/write/plan.rs:304`); `src/write/mod.rs` no longer calls it; finding numbers #1 to #7 and DEC-011 (2026-12-04) / DEC-020 (2026-12-03) amendment dates match. New SPEC-043 entry matches `src/lib.rs`, and SPEC-043's two src commits are doc-comment only. Completeness: every `git log v0.2.0-alpha.1..HEAD -- src` commit is SPEC-043 to SPEC-047. `release.yml` line 236 with `VERSION=0.2.0-alpha.2` yields a non-empty 16-line section (Fixed x4, Changed x3, first paragraph).
5. **AC6.** Clean clone of the pushed branch at `6247e2e`, own `CARGO_TARGET_DIR`: `cargo package --list --locked` gives 54 files (47 `src/`, `Cargo.toml`, `Cargo.toml.orig`, `Cargo.lock`, `README.md`, both licences, `.cargo_vcs_info.json`); `cargo publish --locked --dry-run` exits 0, "Packaged 54 files, 1.2MiB (293.6KiB compressed)", upload aborted for the dry run.
6. **AC7.** My own consumer (the spec's item 5, plus a `list_in_input` print), with the seed minus its first byte: against the unpacked package, `kept_unread=0 reliable=true list_in_input=true list_after_strip=false`, exit 0; against `=0.2.0-alpha.1` from crates.io (lock shows the registry source), `kept_unread=1 reliable=true list_in_input=true list_after_strip=false` then the assertion fails (left 1, right 0), exit 101.
7. **AC8.** All exit 0: `just lint`, `lint-fuzz`, `lint-no-allow`, `forbid-unsafe`, `deny`, `deny-fuzz`, `doc`, `cargo fmt --check`, clippy 1.100.1 `--all-targets -D warnings`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (1,780 passed, 0 failed, 26 ignored, 0 `SKIP` lines, ExifTool 13.55), `just validate`, `just cost-audit`. `git status` clean after `lint-fuzz`, `fuzz/Cargo.lock` included. PR #91 CI at handback: 27 pass, 1 pending (`rust / test (with pinned ExifTool, oracle REQUIRED)`), none failing; the orchestrator confirms that job before merge.
8. **Release Notes and README.** The README diff is the five version strings; the Release Notes' claims (exit 3 for `failed`, the new detail, `removed` in the preview, about 2x from about 4x, linear bookkeeping, `output_offset`) each match the source and specs above.

Note, not a punch item: the heading says `2026-12-06`; PR #91 was opened 2026-12-07 (08:05 UTC). The build handback records this, and the spec's cut note has jysf change the date before the tag.

### Cost self-report

- **Tokens (total):** null: the delegated verifier cannot see its own spend; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** 40 (estimate)
- **Source of the number:** harness report (recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:** optional: a red-proof that kills rule (a) of `readme_problems` (for example a README with both pins replaced by a non-pre-release spelling), if the guard is ever extended.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material; "the PR's date" in AC4 vs the handoff's fixed date was already noted by the build.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Start the full gate run and the CI watch first, then do the changelog reading while they run.
