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
  id: HANDOFF-155
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: completed                  # pending | accepted | completed | rejected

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
  tokens_total: 160814             # REAL combined count — recorded by the orchestrator from the harness
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 13
  branch: chore/spec-060-heic-box-walker
  pr: 105
  completed_at: 2026-12-08               # YYYY-MM-DD
  notes: "tokens_total is null: a delegated implementer has no token meter; the orchestrator records it from the harness task notification. tokens_total 160,814 and duration_minutes 13 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 39 tool uses, duration_ms 753,886, 12.6 minutes rounded up; the agent had written 40)."                     # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-08
---

# HANDOFF-155: HEIC box walker (SPEC-060) (build, fix round 1)

## Delegation Summary

`claude-opus-5-5` hands SPEC-060's verify punch list to `claude-sonnet-5-5`. This is a fix round on PR #105, branch `chore/spec-060-heic-box-walker`.

The verify was HANDOFF-154, run at `d7782fc`, with its handback commit `d3a4211`. It returned ⚠ PUNCH LIST with 3 items: 1 M and 2 S. All 12 ACs and every gate were green.

The orchestrator has already reworded DEC-025 to match the fixes, in this round's commit:
- **Clarification 2:** a too-small `uuid` box is framed at its size, not `BadBoxSize`.
- **Clarification 5:** the **last** `idat` wins.
- **New clarification 10:** a halting issue stops all recording.

**Read those three first.**

## Context the Receiving Agent Needs

Read:
1. **HANDOFF-154's `## Handback`**: the verifier's evidence, file and line references, and the ExifTool readings.
2. DEC-025, all of it, with clarifications 2, 5 and 10.
3. The spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-060-*-full-boxes.md`.
4. Your previous handback, HANDOFF-153.
5. `AGENTS.md` §12 and §15.

### Items

1. **(M) A small `uuid` box** (`src/heic/walk.rs` ~191–205).
   - A `uuid` box whose `size` is 8 to 23, or whose `largesize` is 16 to 31, is framed at its declared size, with `usertype() == None` and no issue, and the walk continues.
   - `size` 2 to 7 and `largesize` below 16 stay `BadBoxSize` for every type.
   - Make the same change in the independent model (`fuzz/shared/heic_box_invariants.rs` `header()`, ~84–94). Keep it an independent restatement, not a copy.
   - Move the test case in `tests/heic_walk.rs` (~387–396) **before** `meta`, and assert the `meta` and its items are read.
   - Add a seed for that shape: a pinned name in `tests/fuzz_layout.rs`, with the count going from 57 to 58 or more.
2. **(S) The last `idat` wins** (`src/heic/walk.rs` ~486–492, the `idat()` doc at `src/heic/mod.rs` ~426, and the model at ~182–186).
   - Flip `pitm_hdlr_and_idat_are_read` (~1028) to expect the last `idat`.
   - Add a three-`idat` case. `hdlr`, `pitm` and `ipma` stay first-wins.
3. **(S) Halt stops recording** (`src/heic/walk.rs` ~868–894, the `iloc` entry loop).
   - Check `self.halted` in every table loop: `iloc` entries and extents, `iinf` children, `iref` children and their IDs. Return as soon as it is set.
   - Add a test: an `iloc` of 65,535 entries with the same ID ends with `TooManyIssues` last, and records no location after the halt. Assert that the count of locations equals the number recorded before the issue that halted.
   - Make the model agree.
4. **Nits** from the verifier's handback. Fix the five doc and wording nits it lists:
   - `DuplicateItem` is per `iloc` box;
   - the `ExtentOutOfRange` doc on overflow;
   - the `Meta::version` doc;
   - `linear_time_guard` runs in debug, so say so or gate it;
   - the `infe` size-10 wording.

### Constraints

- **`test-before-implementation`.** Make one red commit, then green.
  - The red commit holds the moved and new tests, the flipped `idat` test, the halt test, and the new seed name.
  - The green commit holds the walker and model changes and the seed bytes.
  - Record each red failure with its printed line.
- **Mutants:** on a scratch copy, not committed, re-run three mutants, each of which must fail a named test, and quote the first failure lines:
  - the old `uuid` rule;
  - first `idat` wins;
  - no halt check in the `iloc` loop.
- **Do not change:** other seeds, any record, `fuzz/Cargo.lock`, or the audit.
- **Toolchain:**
  - `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`;
  - stable clippy;
  - the `heic_boxes` 60 s smoke;
  - on macOS, `perl -e 'alarm N; exec @ARGV' --` stands in for `timeout`.
  - ExifTool is not needed. If you run it, never read its source and never pass `-m`.

## Expected Deliverables

Write these in this file's `## Handback` → Execution notes:
- the SHAs;
- the red failures;
- the mutant lines;
- the gates:
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
  - `just lint`;
  - `just lint-fuzz`;
  - stable clippy;
  - `cargo fmt --check`;
  - `just validate`;
  - the smoke run count;
- `git status --short fuzz/seeds`;
- any deviation, and any DEC-025 wording you propose.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter, with `tokens_total: null` and a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`, the spec's `task.cycle` → `verify`, and the timeline line → `[x]`.
4. Commit and push to the same branch, using Conventional Commits naming SPEC-060, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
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

- **Branch / PR:** `chore/spec-060-heic-box-walker`, PR #105 (https://github.com/jysf/diamond-exif/pull/105). Not merged, no auto-merge.
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** yes. The three punch items and the five nits are done.
- **Red SHA:** `4054b699` (`test(spec-060): red: small uuid before meta, last idat wins, halt stops recording`). **Green SHA:** `13cc3b1f` (`feat(spec-060): green: small uuid framed at its size, last idat wins, a halt stops recording`). The commit that records this section comes after them.

#### Red: each failure with its printed line (at `4054b699`, release profile)

- **Item 1**, `headers_that_do_not_fit_or_are_too_small` at `tests/heic_walk.rs:393:9`: `size 8: [HeicIssue { error: BadBoxSize { box_type: [117, 117, 105, 100], size: 8, at: 24 }, offset: 24 }]`.
- **Item 2**, `pitm_hdlr_and_idat_are_read` at `tests/heic_walk.rs:1081:5`: `left: Some([97, 98, 99, 100, 101, 102])` (the first, `abcdef`), `right: Some([115, 101, 99, 111, 110, 100])` (the last, `second`).
- **Item 3**, `a_halt_stops_recording_in_every_table_loop` at `tests/heic_walk.rs:1614:5`: `left: 65531`, `right: 1025` (locations recorded against the count before the halting entry; 65,535 declared, minus the 4 that the item cap took first from the default `iinf` and `iref`). *Corrected in round 2 (HANDOFF-156/157): the 65,531 is the item cap 65,536 minus the 5 records read before the `iloc`, 3 `infe` plus 2 `iref` children; the count above was right for the wrong reason.*
- **Seed**, `tests/fuzz_layout.rs`: `heic_boxes_seeds_are_the_builders_byte_for_byte` fails at `:9704` (`the heic_boxes seed set`: the pinned 58 names against 57 files on disk), and `heic_model_agrees_with_the_walker_on_every_seed` (`:9763`) and `heic_harness_holds_on_every_seed_prefix_and_flip` (`:9737`) fail on the missing `uuid-size-16-before-meta` file.

#### What changed

1. **Small `uuid`** (`src/heic/walk.rs` `frame()`): a `uuid` box with `size` 8 to 23, or `largesize` 16 to 31, is framed at its declared size with `header_len` 8 or 16, `usertype() == None` and no issue. `size` 0 is unchanged (it declares nothing). `size` 2 to 7 and `largesize` below 16 stay `BadBoxSize`. The model's `header()` has the same rule, written separately. The test case is moved before `meta` and asserts the `meta`, its three items and its three locations (sizes 8, 12, 16, 23; `largesize` 16, 24, 31; size 24 reads the user type; sizes 2 and 7 and `largesize` 15 are `BadBoxSize` with no `meta`). New builder `uuid_small_before_meta` and seed `uuid-size-16-before-meta` (seed count 57 to 58).
2. **Last `idat` wins** (`walk.rs` dispatch, the model, the `Meta::idat()` doc). `pitm_hdlr_and_idat_are_read` now expects `second`, plus a three-`idat` case (`three`, three `idat` boxes recorded) and a check that `hdlr` and `pitm` stay first-wins.
3. **A halt stops recording**: `read_iloc` returns after `DuplicateItem` when the walk halted, so the halting entry is not recorded; `read_infe` does the same. The other loops already stop: `bump_item` returns `false` on a halt in `iloc` entries and `iref` children, `read_loc_entry` returns `None` on an extent-cap halt, and `run` stops at `halted`. New test `a_halt_stops_recording_in_every_table_loop`: an `iloc` of 65,535 same-ID entries ends with `TooManyIssues` last, `locations().len() == MAX_HEIC_ISSUES + 1` (1,025, the entries recorded before the halting one), and all of them start before the halting issue's offset. The same holds for an `iinf` of repeated `infe` (items 1,025). The model agrees: when the walker reports `TooManyIssues`, the last `meta`'s item IDs and locations must be a prefix of the model's, and every earlier `meta` must be equal.
4. **Nits:** `DuplicateItem` doc says per box; `ExtentOutOfRange` doc says method 2 and a nonzero data reference are not checked, overflow included; `Meta::version()` doc says it returns the declared version; `linear_time_guard` doc says it runs in the suite's profile (debug by default), stricter than release-only; the `short_infe_is_skipped` comment says the skip holds for the clean 10-byte shape, and that patching `size` 10 into a real file misframes the next box. Also reworded the `usertype()` and `header_len()` docs for the small `uuid`.

#### Mutants (scratch clone, not committed, `cargo test --release --test heic_walk`)

| mutant | first failure line |
|---|---|
| the old `uuid` rule (the small-box branch never taken) | `thread 'headers_that_do_not_fit_or_are_too_small' panicked at tests/heic_walk.rs:393:9:` then `size 8: [HeicIssue { error: BadBoxSize { box_type: [117, 117, 105, 100], size: 8, at: 24 }, offset: 24 }]` |
| first `idat` wins | `thread 'pitm_hdlr_and_idat_are_read' panicked at tests/heic_walk.rs:1083:5:` `left: Some([97, 98, 99, 100, 101, 102])` |
| no halt check in the `iloc` loop | `thread 'a_halt_stops_recording_in_every_table_loop' panicked at tests/heic_walk.rs:1616:5:` `left: 65531` |

Each fails exactly one test (`45 passed; 1 failed`).

#### Gates at the green commit (1.90.0, `~/.cargo/bin` first)

- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, **2,042 passed, 0 failed, 28 ignored** (summed over every `test result` line), **0 `SKIP`** lines.
- `just lint`: exit 0. `just lint-fuzz`: exit 0. `cargo fmt --all -- --check`: exit 0. `cargo +stable clippy --all-targets -- -D warnings`: exit 0.
- `just validate`: exit 0 (60 artifacts valid, 267 parse).
- Smoke: `just fuzz-smoke heic_boxes`: `Done 116580 runs in 61 second(s)`, no crash.
- `git status --short fuzz/seeds`: empty after the commit (one new file, `uuid-size-16-before-meta`, committed in green). `fuzz/Cargo.lock` unmodified. `decisions/INDEX.md` not touched. No other seed, record, or the audit was changed.

### Cost self-report

- **Tokens (total):** null. A delegated implementer has no token meter; the orchestrator records it from the harness task notification.
- **Estimated USD:** null
- **Duration (minutes):** about 40, estimated
- **Source of the number:** none available in-session

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The handoff says the green commit holds the seed bytes and the red commit the new seed name. The builder function `uuid_small_before_meta` and its entry in `seeds()` are in the red commit (it is test-support code the red tests call); the seed file is in green.
  - A small `uuid` with `size` 0 stays on the old path (full 24-byte header, `TooShort` when it does not fit). The handoff names only `size` 8 to 23 and `largesize` 16 to 31.
- **DEC-025 wording proposed:** none. The clarifications 2, 5 and 10 as the orchestrator reworded them match the code. One detail to carry into 2: "size 0" is not part of the small-`uuid` rule.
- **Follow-up work identified:** none beyond the verify's (SPEC-061 last `idat` and later `iloc` entry; SPEC-062 parity fixtures; SPEC-063 not gating on `hdlr == pict`).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   - Little. "The model agrees" on the halt had no obvious meaning, since the model does not predict the issue cap; I made it a prefix check on the last `meta`.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   - What a `uuid` with `size` 0 does when it is shorter than its user type.

3. **If you did this task again, what would you do differently?**
   - Nothing material. I would put the halt test's arithmetic (the item cap also takes the default `iinf` and `iref` entries) in a comment from the start.
