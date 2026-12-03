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
  status: pending                  # pending | accepted | completed | rejected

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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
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

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>
