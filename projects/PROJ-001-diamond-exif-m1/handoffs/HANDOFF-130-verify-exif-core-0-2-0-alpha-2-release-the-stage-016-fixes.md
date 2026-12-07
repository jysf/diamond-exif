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
  status: pending                  # pending | accepted | completed | rejected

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
