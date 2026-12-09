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
  id: HANDOFF-158
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 94540              # REAL combined count — recorded by the orchestrator from the harness
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 19
  branch: chore/spec-060-heic-box-walker
  pr: 105
  completed_at: 2026-12-08         # YYYY-MM-DD
  notes: "tokens_total null: the subagent cannot read its own transcript; the orchestrator records it from the agent result. Approved at dd6e04c4. tokens_total 94,540 and duration_minutes 19 recorded by the orchestrator from the final harness task-notification <usage> (subagent_tokens, 25 tool uses, duration_ms 1,121,244, 18.7 minutes rounded up; it includes waiting on the PR checks, which the verifier ran as check 5; it superseded interim figures of 84,083 and 87,674; the agent had written 40)."
  synced_at: 2026-12-08
---

# HANDOFF-158: HEIC box walker (SPEC-060) (verify, round 3)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-060 to an independent `claude-opus-5-5` for a **narrow** round 3 of verify, on PR #105, branch `chore/spec-060-heic-box-walker`. You did not build this and did not run an earlier round.

- **Round 2** (HANDOFF-156, at `cdc0815`) returned ⚠ PUNCH LIST with one S item, and found no code defect. The `iref` halt check (`src/heic/walk.rs` ~806–808) was correct but untested: the mutant `let _ = self.bump_item(...)` survived.
- **Fix round 2** (HANDOFF-157, commit `07e3311`) was test-only:
  - an `iref` case was added to `a_halt_stops_recording_in_every_table_loop`;
  - the model was not changed (the change was optional, and the builder declined it);
  - a count note in HANDOFF-155 was corrected.

Rounds 1 and 2 (HANDOFF-154 and HANDOFF-156 Handbacks) cover everything else. You return one verdict and make no code changes.

## What to check

1. **The diff since `cdc0815` touches only tests and docs.** `git diff cdc0815 HEAD -- src fuzz` must be empty.
2. **The new case is sound.**
   - Read it. It must reach the `iref` loop with the item cap firing on the second `cdsc` child.
   - Its assertions (`TooManyItems` last, `references().len() == 1`) must hold at the tip.
3. **The mutant is killed.** In a scratch clone under `/private/tmp/claude-501/spec060-verify3/` with its own `CARGO_TARGET_DIR`, change the `iref` line to `let _ = self.bump_item(...)`. The new assertion must fail (2 against 1).
4. **The other halt mutants are still killed.** Re-form round 2's F3, L1, L2 and L3 quickly.
5. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`;
   - `gh pr checks 105`.

   `fuzz/Cargo.lock` is unchanged against `origin/main`.
6. **The worktree's `src/` is byte-identical to `cdc0815`.** The builder applied its mutant in place and reverted it with `git checkout`, so confirm with `git diff cdc0815 HEAD -- src` and `git status`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch. Do mutants only in the scratch clone. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence in this file's `## Handback`. Wording-only nits go under "nits".

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `verdict`, `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch, with the message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence.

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

- **Branch / PR:** `chore/spec-060-heic-box-walker`, https://github.com/jysf/diamond-exif/pull/105
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** yes. All six checks pass.
- **For `verify`:** ✅ **APPROVED at `dd6e04c4cfbf230620b8e5a5a669f58732916eb4`**. This is the tip that was verified. The only commit after it is this handback, which changes docs only.

#### 1. The diff since `cdc0815` touches only tests and docs

- `git diff cdc0815 HEAD -- src fuzz` is empty (0 lines).
- `git diff --stat cdc0815 HEAD` lists 7 files. Six are under `projects/` (handoffs and the timeline). The seventh is `tests/heic_walk.rs` (+28).

#### 2. The new case is sound

- The case is at `tests/heic_walk.rs` 1638–1664, the `iref` part of `a_halt_stops_recording_in_every_table_loop`.
- The `iloc` has 65,535 unique items and there is no `iinf`, so `items` reaches 65,535.
- The `iref` has three `cdsc` children:
  - Child 1 takes `bump_item` to 65,536, which is `MAX_HEIC_ITEMS` (`src/heic/mod.rs:45`), and it is pushed.
  - On child 2, `items >= MAX_HEIC_ITEMS`, so `halt(TooManyItems)` runs. `read_iref_child` returns `false` (`src/heic/walk.rs:806–808`), and that ends the `iref`.
  - Child 3 is never read.
- So `TooManyItems` is the last issue and `references().len() == 1`. Both hold at the tip: the test passes in the gate run.

#### 3. The mutant is killed

The mutant was formed in a scratch clone (`/private/tmp/claude-501/spec060-verify3/repo`, at `dd6e04c4`, `CARGO_TARGET_DIR=/private/tmp/claude-501/spec060-verify3/target`). It replaces `walk.rs:806–808` with `let _ = self.bump_item(raw.offset);`. Result:
- `a_halt_stops_recording_in_every_table_loop` panicked at `tests/heic_walk.rs:1664:5`, with `left: 2`, `right: 1`.
- `heic_walk`: 45 passed, 1 failed.

#### 4. The other halt mutants are still killed

These ran in the same scratch clone with `cargo test --release --test heic_walk` and `--test fuzz_layout -- heic`. The source was restored after each one.

| mutant | edit | killed by |
|---|---|---|
| F3 | delete the `if self.halted { return; }` after `DuplicateItem` in `iloc` (`walk.rs:903–905`) | `a_halt_stops_recording_in_every_table_loop` `heic_walk.rs:1616`, `left: 65531, right: 1025` |
| L1 | `iloc` `bump_item` → `let _ = …` (`walk.rs:890–892`) | `caps_at_the_edge` `heic_walk.rs:1490`, `left: 65537, right: 65536` |
| L2 | delete the extent-cap `return None;` (`walk.rs:941`) | `caps_at_the_edge` `heic_walk.rs:1556` |
| L3 | delete the `read_infe` `if self.halted { return; }` (`walk.rs:727–729`) | `a_halt_stops_recording_in_every_table_loop` `heic_walk.rs:1636`, `left: 1026, right: 1025` |

Each failure site and value matches round 2 (HANDOFF-156). The `fuzz_layout -- heic` subset passed under every mutant (6 passed), so `heic_walk` is the suite that kills them.

#### 5. Gates at the tip (worktree, `RUSTUP_TOOLCHAIN=1.90.0`)

| gate | result |
|---|---|
| `just lint` | rc 0 |
| `just lint-fuzz` | rc 0; `git status --short` empty afterwards |
| `cargo fmt --check` | clean |
| stable clippy (`cargo +stable clippy --all-targets --all-features -- -D warnings`) | clean |
| `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` | rc 0; **2,042 passed, 0 failed, 28 ignored**, summed over 55 `test result` lines; **0** `SKIP` lines. These match HANDOFF-157's figures. |
| `just validate` | rc 0 (60 artifacts with valid front matter, 270 parse) |
| `gh pr checks 105` at `dd6e04c4` | **29/29 pass**, including `test (with pinned ExifTool, oracle REQUIRED)` (17m47s) and `MSRV (1.90.0)` |
| `fuzz/Cargo.lock` against `origin/main` | unchanged (`git diff --quiet` rc 0) |

#### 6. The worktree's `src/` is byte-identical to `cdc0815`

- `git diff cdc0815 HEAD -- src` is empty.
- `git diff cdc0815 -- src` (working tree) is empty.
- `git status --short` is empty.
- No mutant was formed in the worktree.

#### Nits

- None.

### Cost self-report

- **Tokens (total):** null. A subagent cannot read its own transcript, so the orchestrator records the figure from the agent result.
- **Estimated USD:** null
- **Duration (minutes):** about 40, most of it spent on the local oracle test run and on waiting for the oracle CI job.
- **Source of the number:** harness report (orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:** none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The handoff gave line ranges and named the mutants. Round 2's table supplied the exact edits and the expected failure sites.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — I would start the slow oracle test run and the CI wait first, then run the mutants while they finish.
