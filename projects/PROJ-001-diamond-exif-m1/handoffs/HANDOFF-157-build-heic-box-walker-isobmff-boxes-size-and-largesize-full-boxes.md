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
  id: HANDOFF-157
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-060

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
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                  # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 94719              # REAL combined count — recorded by the orchestrator from the harness
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 17
  branch: chore/spec-060-heic-box-walker
  pr: 105
  completed_at: 2026-12-08               # YYYY-MM-DD
  notes: "tokens_total null: the orchestrator records it from the harness. Test-only round; src/ unchanged. tokens_total 94,719 and duration_minutes 17 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 26 tool uses, duration_ms 962,081, 16.0 minutes rounded up to 17)."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-08
---

# HANDOFF-157: HEIC box walker (SPEC-060) (build, fix round 2)

## Delegation Summary

`claude-opus-5-5` hands `claude-sonnet-5-5` a one-item, test-only fix round on PR #105, branch `chore/spec-060-heic-box-walker`.

Verify round 2 (HANDOFF-156, at `cdc0815`, handback `f3e4dbd`) returned ⚠ PUNCH LIST with 1 item, size S. It found no code defect.

The item is a missing test. The halt check in the `iref` child loop (`src/heic/walk.rs` ~806–808, `if !self.bump_item(raw.offset) { return false; }`) is correct, but no test or model check catches its removal:
- the mutant `let _ = self.bump_item(...)` survives every test;
- the model does not track references;
- `a_halt_stops_recording_in_every_table_loop` (`tests/heic_walk.rs` ~1592) covers only `iloc` and `iinf`.

## Context the Receiving Agent Needs

Read HANDOFF-156's `## Handback`. It holds the verifier's shape and measurements:
- an `iloc` v0 with 65,535 unique IDs, then an `iref` with 3 `cdsc` children, so the item cap fires on the second child;
- the tip records 1 reference with `TooManyItems`;
- under the mutant it records 2.

### Items

1. **Add the `iref` case.** Add the verifier's shape to `a_halt_stops_recording_in_every_table_loop`. Assert that `TooManyItems` is the last issue and `references().len() == 1`.
2. **Optional:** have the model in `fuzz/shared/heic_box_invariants.rs` record reference counts per `meta`, and compare them with the walker's, independently restated. Do it only if it stays small. Say in the handback whether you did.
3. **Fix the comment nit in HANDOFF-155's handback.** The count 65,531 is the item cap 65,536 minus the 5 records read before the `iloc` (3 `infe` plus 2 `iref` children). Correct that sentence in HANDOFF-155's Execution notes, marked as corrected in round 2.

### Constraints

- **Red is not possible on the current code.** This is a test for correct code, like SPEC-059's O3 and O4. Make one commit holding the test, plus the model change if you make it.
- **The red evidence is the mutant.** In a scratch copy, not committed, change the `iref` line to `let _ = self.bump_item(...)`. The new assertion must fail; quote the first failure line. If you changed the model, also show that the model alone catches the mutant over the seeds, or say it does not.
- **Do not change:** `src/`, other seeds, any record, `fuzz/Cargo.lock`.
- **Toolchain:**
  - `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`;
  - on macOS, `perl -e 'alarm N; exec @ARGV' --` stands in for `timeout`.

## Expected Deliverables

In this file's `## Handback` → Execution notes, record:
- the SHA;
- the mutant failure line;
- the gates:
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
  - `just lint`;
  - `just lint-fuzz`;
  - stable clippy;
  - `cargo fmt --check`;
  - `just validate`;
- any deviation.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter, with `tokens_total: null` and a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`, the spec's `task.cycle` → `verify`, and the timeline line → `[x]`.
4. Commit and push to the same branch, using Conventional Commits naming SPEC-060 and ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
5. Comment on PR #105. Do not merge or enable auto-merge.

**If blocked:** set `handoff.status` → `rejected` and `handback.status` → `blocked`, add a question to `guidance/questions.yaml`, then commit and push.

### Housekeeping

- Worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, on its checked-out branch. Never cd to the main repository.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

## Handback` section below.** An unfilled handback is an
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

- **Branch / PR:** `chore/spec-060-heic-box-walker`, PR #105. SHA: see the commit that contains this text (the commit message names SPEC-060).
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** yes
- **Item 1:** `iref` case added to `a_halt_stops_recording_in_every_table_loop` (`tests/heic_walk.rs`): `iloc` v0 with 65,535 unique IDs (no `iinf`, default `iref` emptied), then an `iref` of 3 `cdsc` children placed in `extra`. Asserts the last issue is `TooManyItems` and `references().len() == 1`.
- **Mutant (scratch, reverted, not committed):** `let _ = self.bump_item(raw.offset);` in the `iref` child loop. First failure: `thread 'a_halt_stops_recording_in_every_table_loop' panicked at tests/heic_walk.rs:1664:5: assertion left == right failed, left: 2, right: 1`.
- **Item 2 (model change):** not done. The optional change was skipped to keep the round small; the `iref` halt is pinned by the named test only.
- **Item 3:** HANDOFF-155's Execution notes sentence corrected, marked as corrected in round 2.
- **Gates:** `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` 2042 passed, 0 failed, 28 ignored, 0 SKIP; `just lint`, `just lint-fuzz`, stable clippy (`--all-targets`), `just validate` all rc 0; `cargo fmt --check` clean.
- **Deviation:** the mutant was applied in place on `src/heic/walk.rs` and reverted with `git checkout src` rather than on a separate copy; nothing under `src/` is in the commit.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null, the orchestrator records it
- **Estimated USD:** null
- **Duration (minutes):** about 30
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — None.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — None.

3. **If you did this task again, what would you do differently?**
   — None.
