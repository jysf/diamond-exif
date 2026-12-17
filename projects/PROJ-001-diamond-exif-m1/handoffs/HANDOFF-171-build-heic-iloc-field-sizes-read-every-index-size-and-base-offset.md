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
  id: HANDOFF-171
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-16
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                   # completed | blocked | rejected
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 83940               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 11
  branch: chore/spec-064-heic-iloc-field-sizes
  pr: 107
  completed_at: 2026-12-16             # YYYY-MM-DD
  notes: "Fix round 2 cost from the harness agent result (final task notification): 83,940 subagent tokens, 18 tool uses, 645,294 ms (11 min, rounded up). estimated_usd left null."                    # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-16
---

# HANDOFF-171: HEIC iloc field sizes (SPEC-064) (build, fix round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-064 back to `claude-sonnet-5-5` (implementer) for **fix round 2**. It is one **test-only S item**.

Verify round 2 (HANDOFF-170, ⚠ punch list at `47d51f1c`, handback `b7fe1458`) confirmed P1 closed. Across 7,947 files, none reads less or more than live ExifTool. It also confirmed P2 holds end to end, but found one untested link, **P2-a**.

- **PR #107**, branch `chore/spec-064-heic-iloc-field-sizes`.

## The punch list

**P2-a (S): test the row flag through `record_text`.**
- `tests/support/heic_item_judge.rs:321`: `record_text` calls `read_bytes(row.name, row.bytes(), row.uninit_stderr)`. That is the only path from a row to `read_file`.
- **The gap:** a mutant that passes `true` there (the verifier's W3b) survives every test, with the oracle required. The reason is that `a_row_without_the_flag_fails_on_the_uninitialized_value_line` (`tests/heic_items_oracle.rs:547`) calls `read_file` directly.
- **Fix:** in that test, or a new one next to it, also go through `record_text`:
  - **Control first:** `record_text(&version, &[row.clone()])` on `f-o1-offset-2` is `Ok`.
  - Then a clone of the same row with `uninit_stderr = false` gives an `Err` that contains "Use of uninitialized value".
  - Keep the live gate (`live_gate`), as the existing test does. No fixture, record or seed changes.
- **Red-proof:** commit the test first, with `record_text` temporarily passing `true` in that same commit so the test is red. Revert it in the green commit. Alternatively form W3b in scratch and show the new test fails; say which you did.

**Do not change** anything else: no `src/` change, no record, seed or row change.

## Context the Receiving Agent Needs

- Read HANDOFF-170's `## Handback` (P2-a) and your HANDOFF-169 handback.
- **Constraints:** `test-before-implementation`, `oracle-must-be-shown-red`. No `#[allow]`.
- **Toolchain:**
  - `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`.
  - macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
  - ExifTool 13.55: run it, never read its source, never pass `-m`.
- Run the full gates after your last edit, in the foreground. Do not hand back while a run is still going.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes:
1. The red and green SHAs (or the scratch mutant), with the printed red line.
2. The test change, with file and line.
3. W3b, re-formed in scratch: the new test fails on it.
4. **Gates:**
   - `just lint`, `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass and `SKIP` counts);
   - `just validate`;
   - `git diff --stat da7babc7 -- src tests/oracle-fixtures fuzz` shows no change.

## Out of Scope

Everything but P2-a.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it from the harness. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`, and the spec's `task.cycle` → `verify`.
4. Add the timeline line `- [x] build (fix round 2) — HANDOFF-171 (claude-sonnet-5-5): …` before `- [ ] ship`.
5. Commit and push. Use Conventional Commits naming SPEC-064, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Do not merge or enable auto-merge.

### Housekeeping
- Worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** chore/spec-064-heic-iloc-field-sizes, PR #107
- **Completed at:** 2026-12-16
- **All acceptance criteria met?** yes
- **Red / green:** red `9cd514d6` (test added, `record_text` temporarily passing `true`), green `b88aae45` (`tests/support/heic_item_judge.rs` restored to its `da7babc7` content).
- **Printed red line:** `thread 'the_record_path_passes_each_rows_own_uninitialized_flag' panicked at tests/heic_items_oracle.rs:583:10: an undeclared uninitialized-value line must fail the record: "# command: ... # exiftool-version: 13.55\n## f-o1-offset-2\n"` (the undeclared clone recorded Ok).
- **Test change:** `tests/heic_items_oracle.rs`, new `the_record_path_passes_each_rows_own_uninitialized_flag` after line 560. Live-gated. Control: `record_text` on f-o1-offset-2 is Ok. Then a clone with `uninit_stderr = false` is an Err containing "Use of uninitialized value".
- **W3b:** the red commit is the W3b mutant (`read_bytes(row.name, row.bytes(), true)` in `record_text`); the new test fails on it with the oracle required, and passes on the restored code.
- **Gates (after last code edit):** `just lint`, `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `just validate` all exit 0. `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, 2123 passed, 0 failed, 0 SKIP.
- **No change outside tests:** `git diff --stat da7babc7 -- src tests/oracle-fixtures fuzz` is empty.

### Cost self-report

- **Tokens (total):** null; the orchestrator records it from the harness
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:** none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   Nothing. A BSD `sed` failure left the mutant unapplied on the first try; the test passing on it showed that, so I applied it with perl.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   No.

3. **If you did this task again, what would you do differently?**
   Apply the mutant with perl first and check `git diff` before the first run.
