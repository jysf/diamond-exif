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
  id: HANDOFF-165
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-11
  status: completed                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-061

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
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 138995               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 29
  branch: chore/spec-061-heic-metadata-regions
  pr: 106
  completed_at: 2026-12-11               # YYYY-MM-DD
  notes: "Fix round 3 cost from the harness agent result (final task notification): 138,995 subagent tokens, 50 tool uses, 1,725,521 ms (29 min, rounded up). estimated_usd left null."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-11
---

# HANDOFF-165: HEIC metadata regions (SPEC-061) (build, fix round 3)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-061 back to `claude-sonnet-5-5` (implementer) for **fix round 3**, a single small (S) item.

Verify round 3 (HANDOFF-164, at `bbc06d3b`) confirmed round 2's items closed and found one gap: under `read`, a split item can be left unread while `unread_items()` is 0. On 2026-12-11 jysf chose to **count it**.

DEC-026 is already reworded in the orchestrator commit before this handoff. The changed passages are:
- the opening "Where we differ" paragraph;
- "Unread items, outside the issue list";
- the closing paragraph of "Recorded differences";
- difference 6;
- "Neutral";
- clarification 10.

**The code now follows the DEC.**

- **PR #106**, branch `chore/spec-061-heic-metadata-regions`.
- The verifier's file is `/private/tmp/claude-501/spec061-verify3/out/a9-issuecap-split.heic`, and its builder is under `/private/tmp/claude-501/spec061-verify3/`. Read them for the shape, then rebuild it in Rust. Do not import or commit them.

## The punch list

**PV3-1 (S): count split items that `read` refuses.**
- **The shape:** 1,100 `Exif` items with no `iloc` entry, then a valid GPS Exif item split into two extents that do not sit end to end.
  - ExifTool reads the GPS, and so does `read_with`.
  - `read` returns 0 blocks and `unread_items() == 0`. The issue list ends in `TooManyIssues`, so `FragmentedItem` is never recorded.
- **Fix:** set the item's unread flag where `FragmentedItem` is raised (`src/heic/metadata.rs`, around line 686). Count it once per item, whether or not the issue is recorded.
  - An item that is both kinds and refused as split counts once.
  - `read_with` behaviour must be unchanged.
- **Doc comment:** update `unread_items()`'s doc comment (around line 166). Say "refused" rather than "present but not read", and list the three causes: the block cap, the budget, and a split item under `read`.
- **Fuzz model** (`fuzz/shared/heic_box_invariants.rs`, around line 924): count the case independently. If you can, add a model fault that forgets it, and show that a seed catches it. If no existing seed exercises `read` on a split item, add one.
- **Tests:**
  - Add a case under `read` to `unread_items_count_outside_the_issue_list`, using the 1,100-item shape. Under `read` expect `unread_items() == 1`. Under `read_with` expect the GPS read and `unread_items() == 0`.
  - Add a plain case with no full issue list: a split item under `read` gives `FragmentedItem` and `unread_items() == 1`.
  - Any existing test that asserts `unread_items() == 0` for a split item under `read` must change. List each one in the handback.
- **Oracle judge:** it runs `read_with`, so it should be unchanged. If any oracle path also judges `read`, apply the same rule there, and say so.

**Do not change** anything else. No oracle record should change. If one does, stop and report. `fuzz/Cargo.lock` and every pre-existing seed stay byte-identical.

## Context the Receiving Agent Needs

- **Read:** the changed DEC-026 passages, HANDOFF-164's `## Handback` (PV3-1), and your HANDOFF-163 handback.
- **Constraints:** `test-before-implementation` (a red commit, then green), `panic-free-library`, `forbid-unsafe-code`, `fuzz-target-per-surface` and `no-io-in-library`. Add no dependency.
- **Toolchain:**
  - `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`, and stable clippy too.
  - macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`, and run every ExifTool call under an alarm.
  - ExifTool: run it, never read its source, never pass `-m`.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes:
1. The red and green SHAs, and each red failure with its printed line.
2. The change, with file and line, and the tests and seeds added or changed.
3. A scratch mutant that removes the count, and the named tests that fail on it.
4. Anything decided where the DEC is silent.
5. **Gates:**
   - `just lint`, `just lint-fuzz`, `cargo fmt --check` and stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass and `SKIP` counts);
   - `just validate`;
   - a 60 s `heic_boxes` smoke (run count);
   - the seed count, and `git status --short fuzz/seeds`;
   - `git diff --stat origin/main -- tests/oracle-fixtures` (the only file should still be the HEIC items record, unchanged since `c2d3179e`).

## Out of Scope

- The walker's halt rules and its `index_size` 2 rule (SPEC-062 and SPEC-063).
- The TIFF engine.
- Changing DEC-026 (propose wording instead).

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter, with `tokens_total: null` and a note that the orchestrator records it from the harness. Do not estimate tokens or duration.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, and the spec's `task.cycle` → `verify`.
4. Add the timeline line `- [x] build (fix round 3) — HANDOFF-165 (claude-sonnet-5-5): …` before `- [ ] ship`.
5. Commit and push to the PR branch. Use Conventional Commits naming SPEC-061, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Do not merge or enable auto-merge.

**If blocked:** fill what you can; set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`; add a question to `guidance/questions.yaml`; commit and push.

### Housekeeping
- Worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-061-heic-metadata-regions`, PR #106 (not merged, no auto-merge).
- **Completed at:** 2026-12-11
- **All acceptance criteria met?** yes (PV3-1)
- **SHAs:** red `a4a05bbe`, green `8838de92`.

**The change.**
- `src/heic/metadata.rs`, in `Plan::resolve`'s `!self.can_join` branch (about line 687): `w.unread = true;` before `FragmentedItem` is pushed. The flag is one bool per item, so an item that is also over the block cap or the budget counts once. `read_with` never reaches the branch, so it is unchanged.
- `unread_items()` doc comment rewritten: "refused", three causes (block cap, budget, split under `read` only).
- Fuzz model (`fuzz/shared/heic_box_invariants.rs`, `model_resolve`): counts the split item independently; new model fault 8 forgets it.
- New builder `issue_cap_split()` (`tests/support/heic_item_shapes.rs`): 1,100 `Exif` items with no `iloc` entry, then a GPS Exif item in two extents with a 7-byte gap. Not a table row, so no oracle record changes. Seed `fuzz/seeds/heic_boxes/item-v9-issue-cap-split` (38,912 bytes; also in `seeds()` and `HEIC_SEEDS`, now 187). Fault 8 is checked against it in `heic_item_model_agrees_and_its_faults_are_caught`.
- Tests: `unread_items_count_outside_the_issue_list` gained the 1,100-item case (read: 0 blocks, `TooManyIssues` present, no `FragmentedItem`, `unread_items() == 1`; `read_with`: the GPS block read, `unread_items() == 0`) and a read-side check that an item refused over the cap and as split counts once. New `a_split_item_under_read_counts_as_unread` (plain case: `FragmentedItem` recorded, 1; two split items, 2; `read_with` 0).

**Red** (against the old src, before the fix):
- `a_split_item_under_read_counts_as_unread`: `tests/heic_metadata.rs:1054:5`, `left: 0, right: 1`.
- `location_and_join_rows_l1_to_l14`: `tests/heic_metadata.rs:252:5`, `l9-gap: read: unread_items`, `left: 0, right: 1`.
- `verify_rows_v1_to_v8`: `tests/heic_metadata.rs:252:5`, `v1-infe-v1-xmp-split: read: unread_items`, `left: 0, right: 1`.
- `unread_items_count_outside_the_issue_list`: `tests/heic_metadata.rs:971:5`, `left: (1, 0), right: (1, 2)`.
- `heic_item_model_agrees_and_its_faults_are_caught`: `tests/fuzz_layout.rs:10008:23` (the model counts the seed, the library does not).
- `heic_harness_holds_on_every_seed_prefix_and_flip`: `fuzz/shared/heic_box_invariants.rs:1194:13`.

**Mutant** (removing `w.unread = true;` from the split branch): the same six tests fail, and the oracle suite passes (it judges `read_with`). Fault 8 in the model is caught by the seed `item-v9-issue-cap-split`.

**Existing expectations changed** (all in `tests/support/heic_item_shapes.rs`, the `read` side, `unread` 0 to the number of split items) and one in `tests/heic_metadata.rs`:
- `l9-gap` and `l9-reverse` (shared `refused`): 0 to 1.
- `l10`: 0 to 1.
- `v1-infe-v1-xmp-split`: 0 to 1.
- `v6-xmp-decoy-then-split-exif`: 0 to 2 (items 2 and 3 are both split).
- `v7-exif-extent-twice`, `v7-xmp-extent-twice`: 0 to 1.
- `unread_items_count_outside_the_issue_list`: `two_split_over(false)` `(1, 0)` to `(1, 2)`, `two_split_over(true)` `(0, 0)` to `(0, 2)`, `budget_over` `(1, 0)` to `(1, 1)`, `budget_edge` `(0, 0)` to `(0, 1)`. The old comment "under `read` nothing is refused by the budget" is replaced: under `read` the split rule refuses every split item.
- Oracle: `tests/heic_item_judge.rs` and `Ours.unread` take `read_with`, so they are unchanged; no oracle path judges `read`. The `Exp.unread` doc comment in `heic_item_shapes.rs` now names the split-under-`read` cause.

**Where the DEC is silent.**
- XMP items split under `read` count too (same code path as Exif; DEC-026's difference 6 says "a split item").
- `HEIC_SEEDS` length constant went 186 to 187 in `tests/fuzz_layout.rs`.

**Proposed DEC wording:** none needed.

**Gates.**
- `just lint`, `just lint-fuzz`, `cargo fmt --check`, stable clippy `--all-targets`: all clean.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 2,111 passed, 0 failed, 30 ignored; 0 `SKIP` lines.
- `just validate`: pass.
- `just fuzz-smoke heic_boxes`: 40,043 runs in 61 s, no crash.
- Seeds: 187 in `fuzz/seeds/heic_boxes` (186 plus `item-v9-issue-cap-split`); `git status --short fuzz/seeds` clean after commit; `fuzz/Cargo.lock` and every pre-existing seed untouched.
- `git diff --stat origin/main -- tests/oracle-fixtures`: one file, `exiftool-heic-items/records.txt`, last changed in `6cc19c16` (not by this round).

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null: the orchestrator records it from the harness
- **Estimated USD:** null
- **Duration (minutes):** not estimated
- **Source of the number:** none available to me

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none
- **Follow-up work identified:**
  - none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run `cargo test --no-fail-fast` first: plain `cargo test` stops at the first failing binary and hides the other expectation changes.
