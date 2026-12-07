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
  id: HANDOFF-131
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-07
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-051

project:
  id: PROJ-001
  stage: STAGE-014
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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 109262             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 10
  branch: chore/spec-051-lossless-sweep-decode
  pr: https://github.com/jysf/diamond-exif/pull/94
  completed_at: 2026-12-07               # YYYY-MM-DD
  notes: "tokens_total left null by the builder: it cannot see its own spend. tokens_total 109,262 and duration_minutes 10 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 29 tool uses, duration_ms 599,224). Red a4e7053, green 40a3671, PR #94 at 8914cf8."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-07
---

# HANDOFF-131: Lossless decode in the two Exif block sweeps (SPEC-051)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-051 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in one part: AC1 to AC6, test-only, red then green, ending with the PR opened.

The design is measured: the spec's "Measured at design" section gives the baseline the live sweeps print and why the order sweep's JSON is decoded strictly rather than through `decode_lossless`. If a measurement does not reproduce, add a question to `guidance/questions.yaml`, stop and report.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §12 and §15 ("During design": the lossless-decode rule and the classification-guard rule; "During build").
2. `guidance/toolchain-brief.md`, `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-051-lossless-decode-in-the-older-sweep-tests-exif-block-sweep-li.md`**: the source of truth, especially the decode-site table (D1 to D4), AC1 to AC6 and Non-Goals.
4. `projects/PROJ-001-diamond-exif-m1/stages/STAGE-014-*.md`.
5. `tests/support/exif_block_judge.rs` (its module docs and `decode_lossless`), `tests/exif_block.rs` (`exif_block_judge_is_the_only_copy`, the model for AC4), `tests/exif_block_sweep_live.rs`, `tests/exif_block_order_sweep_live.rs`.

### Decisions that apply

- `DEC-014`: the Exif block's omission and parity contract the sweeps check; nothing here changes it.

### Constraints that apply

- `oracle-must-be-shown-red`, `test-before-implementation`: the red commit holds the AC3 tests with lossy stubs and the AC4 guard, red.
- `exiftool-never-linked`: run ExifTool, never read its source, never pass `-m`.
- No change to `src/`, `fuzz/`, `tests/support/` or `tests/oracle-fixtures/`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also on stable 1.100.1: `cargo +stable clippy --all-targets -- -D warnings`.
- The two live sweeps take about 46 s together: `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test exif_block_sweep_live --test exif_block_order_sweep_live -- --nocapture`, in the background; capture the summary lines before your change and after (AC5).
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.

### Housekeeping

- Commit on `chore/spec-051-lossless-sweep-decode` (it holds the stage frame and this design), push, open the PR against `main`. Conventional Commits naming SPEC-051, ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`; the PR body ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)` and names HANDOFF-131, SPEC-051, STAGE-014, PROJ-001, DEC-014. Do not merge or enable auto-merge.
- `fuzz/Cargo.lock` must stay as committed. Never commit `decisions/INDEX.md`. Never `git stash` bare. Never kill a process you did not start. Leave no background processes.

## Expected Deliverables

- AC1 to AC6, red then green.
- **In the handback:** the red and green SHAs and the red test list; the AC3 red evidence (what each test printed with the lossy stub); the AC4 red-proof messages; the AC5 summary lines before and after; every gate's result; any deviation.

## Out of Scope

- `tests/support/sweep.rs` and every other oracle reader (SPEC-053).
- Any change to the judge or to what the sweeps assert.
- Extending the AC4 text guard beyond its three rules and two files (its residuals are accepted in writing).

## Return Criteria — how to hand back

Fill the `handback:` front-matter, leaving `tokens_total: null` with a note that the orchestrator records the harness figure, and the `## Handback` section with its reflection. Set `handoff.status` and `handback.status` → `completed`, the spec's `task.cycle` → `verify`, the build line `[x]` in its timeline. Commit, push, open the PR. If blocked: fill what you can, set `handoff.status` → `rejected`, `handback.status` → `blocked`, the spec's `task.blocked: true`, add a question to `guidance/questions.yaml`, commit and push.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** chore/spec-051-lossless-sweep-decode, https://github.com/jysf/diamond-exif/pull/94 (red a4e7053, green 40a3671)
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null (the orchestrator records the harness figure)
- **Estimated USD:** null
- **Duration (minutes):** about 35
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - AC4 red-proofs are one test looping over both files (`block_sweeps_guard_is_red_on_a_planted_lossy_decode`), not two tests.
- **Follow-up work identified:**
  - none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — None.

3. **If you did this task again, what would you do differently?**
   — Run the gates one command at a time (a zsh loop over command strings failed on word splitting).
