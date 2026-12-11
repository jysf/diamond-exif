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
  id: HANDOFF-163
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-10
  status: completed                # pending | accepted | completed | rejected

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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 257744             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 52
  branch: chore/spec-061-heic-metadata-regions
  pr: 106
  completed_at: 2026-12-10         # YYYY-MM-DD
  notes: "Fix round 2 cost from the harness agent result (final task notification): 257,744 subagent tokens, 3,088,637 ms (52 min, rounded up); it supersedes interim notifications of 255,578 to 257,020 while its background work finished. estimated_usd left null."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-11
---

# HANDOFF-163: HEIC metadata regions (SPEC-061) (build, fix round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-061 back to `claude-sonnet-5-5` (implementer) for **fix round 2**. Verify round 2 (HANDOFF-162, at `86188ecc`, code at `8b68986a`) confirmed that round 1's three items are closed, and returned a new punch list of two M items and one S item.

DEC-026 is reworded to match in the orchestrator commit before this handoff, so **the code now follows the DEC**. The changed passages are "Bounds" and "Unread items, outside the issue list" (under "Issues, halts and bounds"), the closing paragraph of "Recorded differences", and "Neutral" under Consequences. jysf chose the unread count on 2026-12-10.

- **PR #106**, branch `chore/spec-061-heic-metadata-regions`.
- **The verifier's evidence** is in HANDOFF-162's `## Handback`. Its builder, shapes and stress scripts are under `/private/tmp/claude-501/spec061-verify2/` (`b/hb.py`, `b/shapes.py`, `b/stress.py`). Read them for the exact shapes; rebuild them in Rust. Do not import or commit them.

## The punch list

**PV2-1 (M): a failed TIFF parse must cost O(1).**
- `src/tiff/mod.rs` `read_ifd` (around line 799 to 817): read the next-IFD pointer (`read_u32(self.data, entries_end, …)?`) **before** the entry loop, not after it. A table that does not fit then fails before any entry is read.
- This is the shared TIFF engine, used by every container. **Every pre-existing test and record must stay unchanged.** Run the full suite with `DIAMOND_EXIF_REQUIRE_ORACLE=1`. If any pre-existing record, golden or test expectation changes, stop and report: do not re-record it.
- Optional: reuse the plan's parsed `Container` instead of parsing each Exif TIFF twice.
- Add a `linear_time_guard` case (`tests/heic_metadata.rs`, around line 966): about 32,700 Exif items whose one extent is the same large TIFF with an IFD0 table that ends exactly at the end of the data. Under 1 s in release. The verifier measured 5.05 s before the fix and 0.79 s after it.

**PV2-2 (M): `HeicMetadata::unread_items() -> usize`.**
- It counts Exif and XMP items that were present but refused by the block cap (`TooManyExifBlocks`) or the join budget (`ItemTooLarge`).
- It is kept **outside** the capped issue list: it counts whether or not the issue was recorded, including when the issue list is full or the walk halted.
- An item that is both kinds and refused for both counts once. An item refused for Exif whose XMP is still read (Z12) counts once. Write this down under "Decided where the DEC is silent" if you choose otherwise.
- The fuzz model computes the same count independently and compares it.
- **The oracle judge** (`tests/support/heic_item_judge.rs`, around lines 406 to 436): a difference-9 or difference-10 row passes only if `unread_items()` is non-zero. Its named issue is required as well when the issue list did not end in `TooManyIssues` and the walk did not halt. Add a `red_*` test, control first: a difference-9 row with `unread_items()` forced to 0 fails J3 naming difference 9.
- Add the verifier's shape as row **V8**: 600 Exif items with no `iloc` entry, then 16 valid ones, then one with GPS. ExifTool reads the GPS. We give `unread_items() == 1`, the issue list ends in `TooManyIssues`, and there is no GPS. Add a shape, an oracle fixture and a seed for it. Add V8 to the spec's "Added at the verify" table, in the same style as V1 to V7.

**PV2-3 (S): index items and locations by ID once per `meta`.**
- `src/heic/metadata.rs` (around lines 393 and 405) filters every item and searches every location once per ID, which is quadratic. Build each `meta`'s index once, for example by sorting (ID, index) pairs, and keep "last `iloc` entry wins" and "every `infe` kind" exactly.
- Add a guard: 65,520 items (where the walker halts on `TooManyItems`) resolve in under 0.5 s in release. The verifier measured 2.27 s.

**Nits, take them:**
- The CHANGELOG fixture count includes the verify fixtures.
- DEC-026 difference 10's examples can name the Exif decoy. Propose this in the handback; do not edit the DEC.

**Do not change** anything outside these items, except what they force. Re-record only `exiftool-heic-items/records.txt`. `fuzz/Cargo.lock` and every pre-existing seed stay byte-identical.

## Context the Receiving Agent Needs

- **Read, in order:**
  - DEC-026's changed passages;
  - HANDOFF-162's `## Handback`;
  - your HANDOFF-161 handback;
  - `src/tiff/mod.rs` `read_ifd` and its callers.
- **Constraints:**
  - `test-before-implementation`: a red commit first, then green. The PV2-1 guard is red by time.
  - `oracle-must-be-shown-red`.
  - `panic-free-library`, `forbid-unsafe-code`, `fuzz-target-per-surface`, `no-io-in-library`.
  - No dependency. No seeds copied into `fuzz/seeds/audit`.
- **Where DEC-026 is still silent,** list each case under "Decided where the DEC is silent", and measure it with ExifTool where you can.
- **Toolchain:**
  - `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`, and stable clippy too.
  - macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`, and run every ExifTool call under an alarm.
  - ExifTool: run it, never read its source, never pass `-m`.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes:
1. Red and green SHAs, and each red test with its printed line.
2. For PV2-1, PV2-2 and PV2-3: the change (file and line), the tests and fixtures added, and a scratch mutant that reverts the fix and fails a named test.
3. **PV2-1 evidence:**
   - confirmation that no pre-existing record, golden or expectation changed (`git diff --stat origin/main -- tests/oracle-fixtures tests/golden` shows only the HEIC items record);
   - before and after timings for the guard shape.
4. "Decided where the DEC is silent", if anything.
5. Gates:
   - `just lint`, `just lint-fuzz`, `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass and `SKIP` counts);
   - `just validate`;
   - a 60 s `heic_boxes` smoke (run count);
   - the seed count, and `git status --short fuzz/seeds`.

## Out of Scope

- The walker's `index_size` 2 rule (SPEC-062).
- Audit wiring (SPEC-063).
- Changing DEC-026 (propose wording instead).
- Other TIFF engine changes.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter, with `tokens_total: null` and a note that the orchestrator records it from the harness. Do not estimate tokens or duration.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, and the spec's `task.cycle` → `verify`.
4. Add the timeline line `- [x] build (fix round 2) — HANDOFF-163 (claude-sonnet-5-5): …` after the verify (round 2) line.
5. Commit and push to the PR branch. Use Conventional Commits naming SPEC-061, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Do not merge or enable auto-merge.

**If blocked:** fill what you can; set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`; add a question to `guidance/questions.yaml`; commit and push.

### Housekeeping
- Worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, branch `chore/spec-061-heic-metadata-regions`. Never cd to the main repository.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-061-heic-metadata-regions`, PR #106 (not merged, no auto-merge).
- **Completed at:** 2026-12-10
- **All acceptance criteria met?** yes, with one deviation (the PV2-1 guard uses 21,800 items, not 32,700; see Deviations).
- **Red and green:** red `6cc19c16`, green `c2d3179e`. The red commit holds a stub `unread_items()` that returns 0 and every test, fixture, seed and record.

**Red failures (release, `cargo test --release`):**

- `failed_tiff_parses_cost_o1`: `21,800 Exif items over a late-failing TIFF took 3.164847334s` (limit 1 s).
- `item_resolution_is_linear`: `65,520 Exif items resolved took 2.349821625s` (limit 0.5 s).
- `verify_rows_v1_to_v8`: `v5-17-valid-gps-last: read_with: unread_items` (left 0, right 1).
- `silent_rows_z1_to_z11`: `z12-both-kinds-over-cap: read_with: unread_items` (left 0, right 1).
- `exif_block_cap_at_the_edge`: left 0, right 1 at the 17th item.
- `unread_items_count_outside_the_issue_list`: `(0, 0)` against `(1, 1)`.
- `heic_items_records_replay` and `heic_items_oracle_live`: `v8-issue-cap-hides-the-flag: J3 difference 9: ours reads less but unread_items() is 0` (and the same for V5, V6, V7 x2), plus J1 `unread: 0` against `unread: 1`.
- `heic_item_model_agrees_and_its_faults_are_caught`: `item-budget-over: unread_items() is 0 (join true), the model has 1`; `heic_harness_holds_on_every_seed_prefix_and_flip`: `unread_items() is 0 (join true), the model has 1`.
- The new `red_j3_*` tests pass in the red commit (their controls judge `Ok` first).

**PV2-1 (`src/tiff/mod.rs` `read_ifd`, now about line 799).** The `read_u32(self.data, entries_end, …)?` for the next-IFD pointer is read before the entry loop. Tests: `failed_tiff_parses_cost_o1` (21,800 Exif items over one 786 KB TIFF whose IFD0 table ends at the end of the data, under 1 s in release; all blocks are errors; shape `late_failing_tiff_items`). Mutant (restore the old `read_ifd`): `failed_tiff_parses_cost_o1` fails (`took 2.898876208s`), nothing else.

**PV2-2 (`src/heic/metadata.rs`).** `HeicMetadata::unread_items()`, kept in a `Plan` counter and a per-item `Work::unread` flag, set when an Exif item is refused by the cap (`want_exif` false) and when a join returns `ItemTooLarge`; counted once per item, in `run`, regardless of `record`. Tests and fixtures:
  - Row V8 `v8-issue-cap-hides-the-flag` (shape, ExifTool record section, seed `item-v8-issue-cap-hides-the-flag`); the record diff is 21 added lines and no other change; ExifTool 13.55 reads the 16 Artists, `Hidden` and the GPS and warns "No Extents for Exif item [x600]".
  - Test `unread_items_count_outside_the_issue_list` (cap, issue cap: 24 counted where 9 were recorded; halted walk: 4; budget over and at the edge; `read` counts no budget refusal; an item refused for both kinds counts once; Z12 counts once), the per-row `exp.unread` and `ours.unread` checks in every row, and `exif_block_cap_at_the_edge`.
  - Judge: a difference-9 or -10 row needs `unread_items() > 0`, and its named issue unless the list ends in `TooManyIssues` or the walk halted (`TooManyBoxes`, `TooManyItems`). Red tests `red_j3_reads_less_with_a_zero_unread_count` (control first, then `unread` forced to 0 fails `<fixture>: J3 difference <n>` for V5, V8, V6, V7 x2) and `red_j3_a_full_issue_list_excuses_the_issue_but_not_the_count`.
  - Fuzz: the model counts the same from the rules; fault 7 (the count taken from the recorded issues) is caught on seed V8 by `heic_item_model_agrees_and_its_faults_are_caught`.
  - Mutant (count from the recorded issues in `finish`): fails `unread_items_count_outside_the_issue_list`, `verify_rows_v1_to_v8`, `heic_items_records_replay`, `heic_items_oracle_live` (`v8-…: J3 difference 9: … unread_items() is 0`), `heic_item_model_agrees_and_its_faults_are_caught` and `heic_harness_holds_on_every_seed_prefix_and_flip`.

**PV2-3 (`src/heic/metadata.rs` `Plan::run` and `Plan::work`).** Per `meta`, the `(ID, position)` pairs of the items and of the locations are sorted once; each ID takes its run of `infe` boxes in file order and the last location by `partition_point`. "Last `iloc` entry wins" and "every `infe` kind" are as before. Test `item_resolution_is_linear` (65,520 unlocated Exif items, under 0.5 s in release; the walk halts on its box cap with one issue). Mutant (the old `filter` and `rev().find` per ID): `item_resolution_is_linear` fails (`took 2.329751042s`), nothing else.

**PV2-1 evidence (no pre-existing record changed).**
- `git diff --stat origin/main -- tests/oracle-fixtures tests/golden` shows only `tests/oracle-fixtures/exiftool-heic-items/records.txt` (316 insertions, 0 deletions). Against the tip `8a4bf1a8` the full re-record (`oracle_record`, all records) changed only that file, by 21 added lines, and the full `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` passes with the shared TIFF engine change, so no other record, golden or expectation moved.
- Timings (release, `read`, the guard shapes, one run each):

| shape | before (old `read_ifd`) | after |
|---|---|---|
| 21,800 Exif items over the late-failing TIFF | 2.88 s (`read`), 2.89 s (`read_with`); 3.16 s in the red run | 7.2 ms, 6.4 ms |
| 65,520 unlocated Exif items (PV2-3) | 2.3 to 3.0 s | 10.8 ms, 9.2 ms |

**Decided where the DEC is silent.**
- `unread_items()` is per item. An Exif item over the cap whose XMP is read counts once; an item refused for both kinds counts once.
- Under `read` no join is attempted, so a split item is `FragmentedItem` and is not counted (the DEC names the budget's `ItemTooLarge`). `read` still counts the block cap.
- A halted walk still counts (the extraction runs). The fuzz model does not compare the count under a halt (it compares nothing there today).
- The judge's "full list" test is: the list ends in `TooManyIssues`, or holds `TooManyBoxes` or `TooManyItems`.

**Deviations from the handoff.**
- The PV2-1 guard has 21,800 items, not 32,700: the walker counts an `infe`, an `iloc` entry and an extent against `MAX_HEIC_ITEMS` (65,536), so a file of more than about 21,800 located items halts the walk and locates only the first ones (32,700 located items gave 134 blocks). Measured 3.2 s at the old code, so the guard is still red.
- The PV2-3 guard uses 65,520 items with no `iloc` entry (the most a walk keeps; the walk halts on its box cap, one issue), because located items cannot reach that count.
- The optional reuse of the plan's parsed `Container` was not done: the plan holds ranges, not borrows, so that the buffer can be borrowed only in `finish`; reusing it would need unsafe or a second structure.
- The test `verify_rows_v1_to_v7` is renamed `verify_rows_v1_to_v8`.
- The fuzz model does not check the count on a halted walk (see above).

**Proposed DEC-026 wording (not edited).** In difference 10's examples, add: "a split junk Exif item that uses up the budget before a split Exif item (two passes protect Exif only from XMP decoys)". Also add under difference 9: "16 bare 8-byte TIFF headers (IFD0 offset 0) count as parsed blocks and are enough to push a later GPS item over the cap; flagged and counted".

**Gates (at `c2d3179e`).**
- `just lint`: exit 0. `just lint-fuzz`: exit 0. `cargo fmt --all --check`: pass. Stable `cargo clippy --all-targets -- -D warnings`: exit 0.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0; 2,110 passed, 0 failed, 30 ignored over 57 test binaries; 0 `SKIP` lines (2,105 before, plus 5 new tests); `committed_records_match_live` ok.
- `just fuzz-smoke heic_boxes` (60 s): 44,597 runs, no crash; `git status --short fuzz/seeds fuzz/Cargo.lock` empty. 186 `heic_boxes` seeds (185 plus one: `item-v8-issue-cap-hides-the-flag`); every pre-existing seed is byte-identical (`fuzz_seeds` rewrote only the new one).
- `just validate`: exit 0 (60 artifacts, 276 parsed).

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null: the orchestrator records it from the harness; not estimated here
- **Estimated USD:** null
- **Duration (minutes):** null (not estimated)
- **Source of the number:** none available to the agent (harness report, recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** see the Execution notes (guard sizes, no `Container` reuse, test rename).
- **Follow-up work identified:** SPEC-063 treats a non-zero `unread_items()` as metadata present but unread; the proposed DEC-026 wording above.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Whether the 32,700-item shape was reachable: the walker's item records cap it near 21,800 located items.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The cost of the walker's own caps on a guard shape should have been listed with the shape.

3. **If you did this task again, what would you do differently?**
   — Probe the shape's reach (blocks located) before writing the guard's size.
