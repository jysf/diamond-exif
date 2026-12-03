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
  id: HANDOFF-103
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

# HANDOFF-103: exif-core crates.io pre-release (Phase 1), verify round 2

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-042 to an independent `claude-opus-5-5` verifier for **verify round 2** on PR #78. Round 1 (HANDOFF-101, at `2c1d2dc`) returned a punch list of three items; a `claude-sonnet-5-5` builder fixed them in HANDOFF-102 (commits `a2651e0`, `f5d7265`, `62c1b07`; handback `6f5edfa`). You did not write this change. Review it cold. The rest of Phase 1 was verified in round 1 and is not re-opened unless the round-2 diff touched it.

**You publish nothing.** Never run `cargo publish` without `--dry-run`, never create or push a tag, never log in to crates.io, never handle a token.

**Read first:** HANDOFF-101's `## Handback` (the punch list and its evidence), HANDOFF-102 (the brief and its handback), SPEC-042's Release Notes and AC2/AC6, DEC-024.

**The change:** `git diff 2c1d2dc <tip> -- CHANGELOG.md tests/release_layout.rs`, and confirm with `git diff --stat 2c1d2dc <tip>` that nothing else outside `projects/` changed.

## What to establish (evidence for each, not opinion)

1. **Item 1 [M], the CHANGELOG.** Check each new `### Added` entry (PNG and WebP reading; checked against ExifTool and audited; library strip) against the shipped specs in `projects/PROJ-001-diamond-exif-m1/specs/done/` (SPEC-028 to 032, 034, 036 to 038) and the code in `src/`. Every concrete claim (function names, chunk names, counts, which presets do what, what the CLI does) must be true of the shipped code; flag anything overstated or invented. Check the section's opening sentence and that the `### Changed` SPEC-039 bullet does not contradict the new entries. Run `release.yml`'s exact awk extraction (copy the line from the workflow) with `VERSION=0.2.0-alpha.1` and confirm the whole section and nothing else comes out.
2. **Item 2 [L], `[Unreleased]` by line.** Confirm the check now finds the heading by an exact line, and the red-proof fails on the deleted-heading and moved-heading mutants for the reason it names. Show the new red-proof red against the round-1 `changelog_problems` (in a scratch copy). Try one more mutant: `## [Unreleased]` with trailing text (e.g. `## [Unreleased] - TBD`).
3. **Item 3 [L], `publish` in `[package]`.** Confirm the red-proof fails on the old check and passes on the new. Try mutants: the line in `[package]` but a second `[package]`-looking header like `[package.metadata.x]` placed before it; `[package]` with trailing whitespace or a comment on the header line; `publish` in `[workspace.package]`. Say for each whether the guard reacts and whether it should (rejecting a semantically equal manifest is a note; accepting a wrong one is a finding).
4. **No regressions.** All existing red-proofs still pass (`cargo test --test release_layout`, 33 tests). Gates on 1.90.0: `just lint`, `just lint-no-allow`, `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`; clippy `--all-targets -D warnings` on latest stable. A fresh-clone `cargo package --list --locked` is still the round-1 file list (54 files) and `cargo publish --locked --dry-run` passes. Report PR #78's CI at the tip.
5. **Red commit.** Judge whether `a2651e0` (checks and red-proofs together, red shown against the old checks in the working tree rather than by a separate commit) meets `test-before-implementation` for an L-severity guard fix.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, `~/.cargo/bin` first in PATH; clippy also on latest stable. Scratch under `/private/tmp/claude-501/spec042-verify2/`, own `CARGO_TARGET_DIR`s.
- Never pass `-m` to ExifTool. Restore `fuzz/Cargo.lock` if changed. Never commit `decisions/INDEX.md`. Never `git stash` bare.
- Work on your own branch `claude/spec-042-verify2` from the PR tip; commit only this handoff's handback; push it; switch the worktree back to `feat/spec-042-exif-core-prerelease`. Leave no background processes.

## Expected Deliverables

Exactly ONE verdict in `## Handback`, with evidence per item:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

## Out of Scope

- The publish, the tag, any token. Fixing anything (report only). DEC-024's choices. STAGE-014.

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
