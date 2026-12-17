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
  id: HANDOFF-172
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-16
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-064

project:
  id: PROJ-001
  stage: STAGE-020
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

# HANDOFF-172: HEIC iloc field sizes (SPEC-064) (verify, round 3: narrow)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-064 to an independent `claude-opus-5-5` (verifier) for **verify round 3**. This round is **narrow**: it checks only fix round 2 (HANDOFF-171), which closes the single item that verify round 2 (HANDOFF-170, ⚠ punch list at `47d51f1c`) left open.

Rounds 1 and 2 already checked the rest of SPEC-064 at length: the base and index rule, parity on 7,947 files, mutants, records and seeds. Do not repeat that work; rely on HANDOFF-170's handback for it.

- **P2-a (from HANDOFF-170):** `record_text` in `tests/support/heic_item_judge.rs:321` passes each row's `uninit_stderr` flag to `read_bytes`. A mutant that passes `true` there (W3b) survived every test.
- **Fix round 2:** red `9cd514d6`, green `b88aae45`, handback `43d513a0`. It adds `the_record_path_passes_each_rows_own_uninitialized_flag` to `tests/heic_items_oracle.rs` (after line 560). The test is live-gated. Its control is that `record_text` on row f-o1-offset-2 is Ok; a clone with the flag false must give an Err containing "Use of uninitialized value".
- **PR #107**, branch `chore/spec-064-heic-iloc-field-sizes`.

## What to check

1. **The new test catches W3b.** In a clean clone, form W3b and confirm the new test fails with `DIAMOND_EXIF_REQUIRE_ORACLE=1`. Restore the code and confirm the test passes.
2. **The test is sound.**
   - The control runs first and really reads through live ExifTool. It does not pass merely because the live gate skips it.
   - The error asserted is the stderr line, not some other failure.
   - It does not depend on test order or on a shared temp path.
3. **Nothing else changed.**
   - `git diff da7babc7 HEAD -- src tests/oracle-fixtures fuzz tests/support` is empty.
   - Since `db218486`, the only code change is in `tests/heic_items_oracle.rs`.
   - No `#[allow]` was added.
4. **Gates at the tip:**
   - `just lint`, `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`;
   - `gh pr checks 107`.
5. **Open findings:** say whether anything from HANDOFF-170 or earlier remains open.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and run every call under `perl -e 'alarm 20; exec @ARGV' --`.
- BSD `sed -i` needs `''`; prefer perl for mutants, and confirm each mutant actually took.
- Scratch work goes under `/private/tmp/claude-501/spec064-verify3/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST, or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`.

## Out of Scope

- Everything verify rounds 1 and 2 already checked.
- SPEC-062, SPEC-063, SPEC-065 and SPEC-066.
- Making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `verdict`, `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch, with the message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence.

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
