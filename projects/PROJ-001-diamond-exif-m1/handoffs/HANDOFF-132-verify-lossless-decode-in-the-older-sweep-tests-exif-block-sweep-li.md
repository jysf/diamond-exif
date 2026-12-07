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
  id: HANDOFF-132
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: pending                  # pending | accepted | completed | rejected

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

# HANDOFF-132: Lossless decode in the older sweep tests (exif_block_sweep_live, exif_block_order_sweep_live) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-051 to an independent `claude-opus-5-5` (verifier) for the **verify** cycle: PR #94, branch `chore/spec-051-lossless-sweep-decode`, build red `a4e7053`, green `40a3671`, build records `9d3bcb2` and `8914cf8`, plus the orchestrator's cost commit on top. You did not build this; review it cold. Check every claim yourself against git and disk; do not take the build handback's numbers on trust.

You make no code changes: you return one verdict.

## Context the Receiving Agent Needs

### Primary

1. `AGENTS.md` §12 and §15 ("During verify"; the lossless-decode and guard-every-class rules for oracle readers).
2. `guidance/toolchain-brief.md`, `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-051-lossless-decode-in-the-older-sweep-tests-exif-block-sweep-li.md`**: Measured at design, the decode-site table (D1 to D4), AC1 to AC6, Failing Tests, Non-Goals.
4. `projects/PROJ-001-diamond-exif-m1/stages/STAGE-014-*.md` (Design Notes: why `tests/support/sweep.rs` and the other readers are SPEC-053, not this spec).
5. The build handback: `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-131-*.md`.
6. `tests/support/exif_block_judge.rs` (`decode_lossless`, and its own guard `exif_block_judge_is_the_only_copy`).

### Branch contents you should expect

The branch also carries the STAGE-014 frame commit `4c1837d` (stage file, brief, and the stub specs SPEC-049, 050, 052, 053 with timelines) and the design commit `6de9143`. Those are planning files under `projects/`, not part of the build; do not report them as scope creep. The code diff should be only `tests/exif_block.rs`, `tests/exif_block_sweep_live.rs`, `tests/exif_block_order_sweep_live.rs`.

### What to check

1. **Red then green.** At `a4e7053`, the red tests the spec's Failing Tests name fail for the stated reason (`read_listing_keeps_a_non_utf8_byte`: listings equal; `json_text_refuses_a_non_utf8_byte`: `Ok`; `block_sweeps_decode_losslessly`: names a file); the control and the red-proof pass. At the tip all pass. The live sweeps need ExifTool; the unit tests do not — run them with `--test <file> <name>`.
2. **AC1, AC2: the four sites.** Read D1 to D4 at the tip. Is every ExifTool output in the two files decoded by `decode_lossless` or the strict `json_text`, with nothing lossy left? Does `json_text`'s `Err` name the offset, and does `exiftool_json` propagate it so the test fails loudly rather than skipping or comparing a replaced string? Is the JSON path really strict (no escaping that would corrupt JSON backslashes)?
3. **AC3 by behaviour.** Put D1 back to `from_utf8_lossy` on a scratch copy and confirm `read_listing_keeps_a_non_utf8_byte` goes red; same for D3 and `json_text_refuses_a_non_utf8_byte`. Are the test inputs shaped like real ExifTool `-s -G1`/listing output so the parser actually reaches the differing byte (the test is not vacuous if the parser drops the line)?
4. **AC4, the closed guard.** Read `block_sweeps_decode_losslessly` and its red-proof. The build wrote **one** red-proof test looping over both files instead of two tests (a recorded deviation): judge whether it still proves, per file, that a planted `String::from_utf8_lossy(&x)` fails naming that file, and that the clean text passes. The three rules and two files are the whole guard; the residuals (alias, re-export, hand-rolled loop) are **accepted in writing**: do not report them, and do not ask the guard to grow. Report a finding only if one of the three rules or one of the two files is unguarded, or a check is wrong (for example a rule that can never fail).
5. **The judge's own guard.** `exif_block_judge_is_the_only_copy` must still pass and must not have been edited to admit the sweep files (the spec explains why they are not added: `exif_block_sweep_live.rs` has its own `fn listing(`).
6. **AC5.** Run both live sweeps yourself under `DIAMOND_EXIF_REQUIRE_ORACLE=1` and compare the summary lines with the spec's baseline (SPEC-025 sweep, three lines) and the handback's (order sweep, three lines). Run them with `-- --nocapture` to see the lines.
7. **AC6, gates.** `just lint`, `just lint-fuzz` (then `git status` clean, `fuzz/Cargo.lock` included), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (0 `SKIP` lines), `just validate`, `just cost-audit`, and `git diff --quiet origin/main -- src/ fuzz/ tests/oracle-fixtures/ tests/support/`. CI status of PR #94 (`gh pr checks 94`).

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on stable 1.100.1.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Scratch and mutation work under `/private/tmp/claude-501/spec051-verify/` (a clean clone with its own `CARGO_TARGET_DIR`). In the worktree you may run tests but must leave `git status` clean apart from your handback edit. Never `git stash` bare; never commit `decisions/INDEX.md`; never kill a process you did not start; never merge or enable auto-merge.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA) / ⚠ PUNCH LIST / ❌ REJECTED. A punch list sizes each item S, M or L, names the file and line, and says what would fix it.

## Out of Scope

- Making fixes (the orchestrator routes them).
- `tests/support/sweep.rs` and every other oracle reader (SPEC-053).
- Guards for the residuals AC4 accepts.

## Return Criteria — how to hand back

Fill the `handback:` front-matter (`verdict`, `basis: agent-result`, `tokens_total: null` with a note that the orchestrator records the harness figure) and the `## Handback` section, set `handoff.status` and `handback.status` → `completed`, commit on the branch (`Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`), push, and reply with the verdict and the evidence for each check above.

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
