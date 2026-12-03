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
  id: HANDOFF-116
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-045

project:
  id: PROJ-001
  stage: STAGE-016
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

# HANDOFF-116: SPEC-045 punch-list round, re-verify

## Delegation Summary

`claude-opus-5-5` (architect) hands the SPEC-045 punch-list round to an independent `claude-opus-5-5` verifier.

HANDOFF-114 found the library change correct, with zero disagreements against the old comparison, but returned two test gaps:
1. **(M)** Dropping the PNG kept-chunk length check survived every test, contrary to the builder's "equivalent mutant".
2. **(L)** No `verify_webp` unit test caught an input-side-only `VP8X` flag mask.

jysf asked for a builder round and a re-verify. One run of `claude-sonnet-5-5` added three tests from HANDOFF-115 (commit `e86675d`, handback `480829b`), only in `src/write/verify_tests.rs`, and corrected HANDOFF-113's fault table.

You did not write this change; review it cold. The round's change: `git diff 9182d1a origin/feat/spec-045-borrowed-verify`.

**What the builder reported:**
- **New tests:**
  - `png_an_input_without_iend_and_an_output_with_it_fails_check_scan`
  - `png_a_chunk_after_iend_replaced_by_one_of_the_same_length_fails_check_scan`
  - `webp_a_kept_flag_bit_is_the_same_on_both_sides`
- **Planted faults:** under Plant A (`.zip(..).all(..)` for `.eq(..)`) the two PNG tests fail, and only those. Under Plant B (input-side-only mask) the WebP test fails, and only that one. On the real code all 37 pass.
- **Deviations:**
  - the PNG cases are separate tests, not added to the existing one;
  - the `zzZZ` chunk uses the `tEXt` data length (9 bytes, not 8).
- **Clippy:** the builder reported "latest stable (1.98.0)"; earlier rounds used 1.100.1. Check which toolchain answered.

**Read first:**
- `AGENTS.md` §15 ("During verify").
- HANDOFF-114's `## Handback`: the punch list and the exact constructions.
- HANDOFF-115: the brief and its handback.
- `src/write/verify_tests.rs` and `src/write/verify.rs` (`png_chunks`, `png_kept`, `verify_png`, `webp_same_chunk`).

## What to establish (evidence for each, not opinion)

Judge against this list. Faults outside it are notes unless they show a wrong check result, a wrong output or a panic.

1. **Item 1 is closed.**
   - Re-plant Plant A in a scratch copy, with its own `CARGO_TARGET_DIR`. Confirm the two PNG tests fail under it and pass on the real code.
   - Confirm each one reaches check (c) and is refused there. Neither may be refused by an earlier check, or pass for a reason unrelated to the length check. One way: assert the inputs pass checks (a) and (b), for instance by planting a fault that makes check (c) always pass and seeing `Ok`.
   - Confirm the `zzZZ` construction keeps the trailer byte count equal.
2. **Item 2 is closed.**
   - Re-plant Plant B. Confirm `webp_a_kept_flag_bit_is_the_same_on_both_sides` fails under it and passes on the real code.
   - Also plant an output-side-only mask, and say which unit tests catch it.
3. **The library is unchanged.** `src/write/verify.rs` and every other file under `src/` (except `verify_tests.rs`) are byte-identical to `9182d1a`. The digest file is unchanged since `2a0b863`.
4. **HANDOFF-113's corrected row** is accurate and dated, and the other rows are untouched.
5. **Gates on 1.90.0:**
   - `just lint`, `just lint-no-allow`, `just forbid-unsafe`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips);
   - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`.

   Clippy on the toolchain CI calls latest stable: report its version. Report PR #85's CI state at the tip.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: never pass `-m`.
- Scratch under `/private/tmp/claude-501/spec045-verify2/`, with its own `CARGO_TARGET_DIR`s. Never share a target directory between a planted copy and the repo.

## Housekeeping

- Work on your own branch, `claude/spec-045-verify2`, from the PR tip. Commit only the handback, push it, and say so. Do not push to the feature branch. Return the worktree to `feat/spec-045-borrowed-verify` with `git status` clean.
- Leave `fuzz/Cargo.lock` unmodified. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it. Leave no background processes.

## Expected Deliverables

Exactly ONE verdict, written into `## Handback` with evidence per item above:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Leave `tokens_total` null with a note that the orchestrator records the harness figure.

## Out of Scope

- Changing the build.
- Re-verifying what HANDOFF-114 already established: the comparison relation, memory, the CHANGELOG.
- The README; SPEC-046 and SPEC-047.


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
