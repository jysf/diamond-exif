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
  id: HANDOFF-161
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-09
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
  status: completed
  agent: claude-sonnet-5-5
  verdict: null
  basis: agent-result
  tokens_total: 293259             # recorded by the orchestrator from the harness
  estimated_usd: null
  duration_minutes: 30
  branch: chore/spec-061-heic-metadata-regions
  pr: 106
  completed_at: 2026-12-09
  notes: "tokens_total, estimated_usd and duration_minutes are null on purpose: the orchestrator records them from the harness (not estimated by the agent). tokens_total 293,259 and duration_minutes 30 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 87 tool uses, duration_ms 1,766,474, 29.4 minutes rounded up)."
  synced_at: 2026-12-09
---

# HANDOFF-161: HEIC metadata regions (SPEC-061) (build, fix round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-061 back to `claude-sonnet-5-5` (implementer) for **fix round 1**. The verify (HANDOFF-160, at `d5a5959e`) returned a punch list of three items. Every gate passed. All three items are rules that made the library read **less** than ExifTool 13.55 on files ExifTool reads.

jysf decided the two open rules on 2026-12-09. DEC-026 is reworded to match in the orchestrator commit before this handoff, so **the code now follows the DEC**. Read the DEC's changed passages first:
- "An item is XMP";
- "Budget";
- "Several Exif items";
- recorded differences 7 to 10;
- clarifications 3 and 7.

The spec's measured table has seven new rows, V1 to V7 (section "Added at the verify").

- **PR #106**, branch `chore/spec-061-heic-metadata-regions`.
- **The verifier's evidence** is in HANDOFF-160's `## Handback`, with its Python builder and shapes under `/private/tmp/claude-501/spec061-verify/builder/` (`heicb.py`, `shapes.py`, `shapes2.py`). Read them for the exact shapes; rebuild them in Rust. Do not import or commit them.

## The punch list

**PL-1 (M): XMP from an `infe` of version 0 or 1.**
- `src/heic/metadata.rs` (around line 368 to 375): an item is XMP when its content type is exactly `application/rdf+xml` and either its item type is `mime` or its `infe` version is 0 or 1. The walker already keeps the content type for versions below 2.
- Make the same change in the fuzz model (`fuzz/shared/heic_box_invariants.rs`, around line 639 to 642).
- Add shapes, oracle fixtures and seeds for V1 (v1, v0, and v1 split in reverse order) and V2 (v1 `application/xml`; v0 named `Exif`).

**PL-2 (M): the Exif block cap counts parsed blocks, and an item over it is flagged.**
- `MAX_HEIC_EXIF_BLOCKS` (16) counts only blocks whose TIFF parsed. A block with a TIFF error, and an item that is not read, do not count. Blocks with TIFF errors are still reported.
- Once 16 blocks have parsed, a later Exif item is not resolved. It gets a new issue, **`Error::TooManyExifBlocks { item_id, cap }`**, with `Display` and entries in every exhaustive `Error` table (find them with `rtk proxy grep -rn "ExifOffsetOutOfRange" --exclude-dir=target .`). It does not also get `ExtraExif`. Every other item after the first keeps `ExtraExif`, as now.
- Update the model to the same rule. Rework `exif_block_cap_at_the_edge`:
  - 16 parsed blocks plus one more gives `TooManyExifBlocks`;
  - 16 junk blocks plus one valid item reads the valid one.
- Add shapes, oracle fixtures and seeds for V3 (16 unlocated, and 16 protected, then GPS), V4 (16 junk, then GPS) and V5 (17 valid, GPS last).

**PL-3 (M): join Exif first, and flag what the budget refuses.**
- In `read_with`, join split items in two passes: every item that is Exif first (in the reporting order), then the XMP-only items. An item that is both kinds goes in the first pass. **The reporting order of blocks and regions does not change.**
- The budget stays the input length. `ItemTooLarge` is unchanged.
- Add shapes, oracle fixtures and seeds for V6 (an XMP decoy, then a split Exif item with GPS: the Exif is now read and the decoy gets `ItemTooLarge`) and V7 (an Exif item and an XMP item whose extent is listed twice: `ItemTooLarge`).

**The oracle judge.** Recorded differences 9 and 10 read **less** than ExifTool. Extend J3:
- a difference row numbered 9 or 10 may read less;
- it must carry its named issue (`TooManyExifBlocks` for 9, `ItemTooLarge` for 10), or J3 fails;
- every other difference row must still read at least as much.

Add a `red_*` test, control first: delete the flagging issue from a difference-9 row's expected reading, and require J3 to fail naming difference 9.

**Do not change** anything outside these three items, except what they force (tests, record, seeds, model, docs). Re-record only the HEIC items record, which is new in this PR. Every pre-existing record and seed stays byte-identical, and so does `fuzz/Cargo.lock`.

## Context the Receiving Agent Needs

- **Read, in order:**
  - DEC-026's changed passages;
  - the spec's V1 to V7 rows;
  - HANDOFF-160's `## Handback` (PL-1 to PL-3, with evidence);
  - your own HANDOFF-159 handback.
- **Constraints:**
  - `test-before-implementation`: a red commit first (shapes, fixtures and record, tests and judge changes that fail on the current code), then green.
  - `oracle-must-be-shown-red`.
  - `panic-free-library`, `forbid-unsafe-code`, `fuzz-target-per-surface`, `no-io-in-library`.
  - No dependency. Nothing inflated. No seeds copied into `fuzz/seeds/audit`.
- **Where DEC-026 is still silent,** list each case under "Decided where the DEC is silent" with its shape, and measure it with ExifTool where you can.
- **Toolchain:**
  - `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`, and stable clippy too.
  - macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`, and run every ExifTool call under an alarm.
  - ExifTool: run it, never read its source, never pass `-m`.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes:
1. Red and green SHAs, and each red test with its printed line.
2. For each of PL-1 to PL-3: the change (file and line), the tests and fixtures added, and a scratch mutant that reverts the fix and fails a named test.
3. For V1 to V7, the test, shape and oracle fixture names.
4. "Decided where the DEC is silent", if anything.
5. Gates:
   - `just lint`, `just lint-fuzz`, `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass and `SKIP` counts);
   - `just validate`;
   - a 60 s `heic_boxes` smoke (run count).
6. The seed count, and `git status --short fuzz/seeds` showing only `heic_boxes/` additions.

## Out of Scope

- The walker's `index_size` 2 rule (a SPEC-062 item).
- Inflating XMP.
- Audit wiring (SPEC-063).
- Changing DEC-026 (propose wording in the handback instead).

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter, with `tokens_total: null` and a note that the orchestrator records it from the harness. Do not estimate tokens or duration.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, the spec's `task.cycle` → `verify`, and add a timeline line `- [x] build (fix round 1) — HANDOFF-161 (claude-sonnet-5-5): …`.
4. Commit and push to the PR branch. Use Conventional Commits naming SPEC-061, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Do not merge or enable auto-merge.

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
- **Completed at:** 2026-12-09
- **All acceptance criteria met?** yes. PL-1 to PL-3 are done; every gate is green.
- **SHAs:** red `4e33d1ff`, green `1ef6e038`, then a docs and lint follow-up commit.

**Red.** At `4e33d1ff` the variant `Error::TooManyExifBlocks` exists (with `Display` and the three exhaustive tables) but nothing produces it. Failures on the unfixed library, with the printed line:
- `heic_items_records_replay` and `heic_items_oracle_live`:
  - `v1-infe-v1-xmp: J1 our reading: ours Ours { ... creators: [], xmp_regions: 0 ... }, want Ours { ... creators: ["Tester"], xmp_regions: 1 ... }` (also v1-infe-v0-xmp and v1-infe-v1-xmp-split);
  - `v3-16-unlocated-then-gps: J1 our reading: ours Ours { artists: [] ... gps_milli: None }, want Ours { artists: ["Hidden"] ... gps_milli: Some(48850) }` (also v3-16-protected-then-gps and v4-16-junk-then-gps);
  - `v5-17-valid-gps-last: J3 difference 9: ours reads less but its issues [ExtraExif x16] lack TooManyExifBlocks`;
  - `v6-xmp-decoy-then-split-exif: J1 our reading: ours Ours { artists: [] ... xmp_regions: 1 ...}, want Ours { artists: ["Hidden"] ... }`;
  - `z12-both-kinds-over-cap: J1 our issues: ours [DuplicateItem, ExtraExif x16], want [DuplicateItem, ExtraExif x15, TooManyExifBlocks]`.
- `heic_metadata`:
  - `exif_block_cap_at_the_edge`: `the 17th has no ExtraExif` (left 16, right 15);
  - `combined_issue_cap`: left 24, right 15 (ExtraExif count);
  - `infe_versions_0_and_1_are_xmp_by_content_type`: `v1-infe-v1-xmp: one XMP region` (left 0, right 1);
  - `verify_rows_v1_to_v7`: `v1-infe-v1-xmp: read_with: region count` (left 0, right 1);
  - `silent_rows_z1_to_z11` (now with Z12): `z12-both-kinds-over-cap: read_with: issue variant ExtraExif ... left "ExtraExif", right "TooManyExifBlocks"`;
  - `scratch_stays_empty_without_split_items`: `v1-infe-v1-xmp-split` (left true, right false).
- `fuzz_layout`: `heic_item_model_agrees_and_its_faults_are_caught` (`item-cap-17: extraction issues differ (join true): library [ExtraExif ...]`) and `heic_harness_holds_on_every_seed_prefix_and_flip`.
- The new `red_*` tests pass in the red state on purpose (they edit the record or the judge's input, not the library).
- V7 rows pass in the red state: `ItemTooLarge` is unchanged by design, and they pin it.

**PL-1.** `src/heic/metadata.rs` `Plan::work`: an item is XMP when its content type is exactly `application/rdf+xml` and its item type is `mime` or its `infe_version()` is below 2. Same rule in the model (`fuzz/shared/heic_box_invariants.rs`, `Info::legacy`). Shapes: `Info::legacy` (a version 0 or 1 `infe`) in `tests/support/heic_item_shapes.rs`.
- V1: rows `v1-infe-v1-xmp`, `v1-infe-v0-xmp`, `v1-infe-v1-xmp-split` (reverse order, joined under `read_with`, `FragmentedItem` under `read`).
- V2: rows `v2-infe-v1-application-xml`, `v2-infe-v0-named-exif`.
- Tests: `verify_rows_v1_to_v7`, `infe_versions_0_and_1_are_xmp_by_content_type`, the oracle replay and live tests.
- Mutant (drop `|| i.infe_version() < 2`): fails `infe_versions_0_and_1_are_xmp_by_content_type`, `verify_rows_v1_to_v7`, `scratch_stays_empty_without_split_items`, the oracle replay and live tests, and `heic_item_model_agrees_and_its_faults_are_caught`.

**PL-2.** `Plan::item`: `want_exif = self.parsed < MAX_HEIC_EXIF_BLOCKS`, where `parsed` counts only blocks whose `Container::parse` is `Ok` (counted in the plan, after the payload is analysed). An Exif item after the first gets `ExtraExif`, or `TooManyExifBlocks { item_id, cap }` when the cap is reached (never both). Error variant in `src/error.rs` with `Display` and entries in the three exhaustive tables (`src/jpeg/metadata.rs`, `src/jpeg/mod.rs`, `src/tiff/mod.rs`). `MAX_HEIC_EXIF_BLOCKS` docs reworded. Model rule: same.
- Shapes: `Eb`, `exif_run`, `exif_run_exp`, `tiff_gps`.
- V3: `v3-16-unlocated-then-gps`, `v3-16-protected-then-gps`. V4: `v4-16-junk-then-gps`. V5: `v5-17-valid-gps-last`. Z12: `z12-both-kinds-over-cap`.
- Tests: `exif_block_cap_at_the_edge` (reworked: 16 parsed plus one is flagged; 16 junk plus one valid reads the valid one; 16 parsed then a junk item is flagged; 15 parsed, a junk, two valid; V3 not-read items do not count), `combined_issue_cap` (now 15 `ExtraExif` and 9 `TooManyExifBlocks` before the terminal `TooManyIssues`), `verify_rows_v1_to_v7`.
- Mutant (`self.exif_seen` for `self.parsed`): fails `exif_block_cap_at_the_edge`, `verify_rows_v1_to_v7`, oracle replay and live, and the model tests.

**PL-3.** `Plan::run`: items are collected in the reporting order, decided in two passes (every Exif item, then the XMP-only items), and their issues, blocks and regions are reported in the reporting order (issues are kept per item and recorded last, so the issue order and the issue cap are unchanged). `Plan::join` now writes to the item's issue list. The budget is unchanged (the input length).
- Shapes: V6 `v6-xmp-decoy-then-split-exif` (a split XMP decoy of `len - 10` bytes, item 2, then a split Exif item with GPS, item 3); V7 `v7-exif-extent-twice` and `v7-xmp-extent-twice` (the shape asserts that twice the item is over the input length).
- Tests: `verify_rows_v1_to_v7`; the oracle fixtures; model fault 5.
- Mutant (join in one pass): fails `verify_rows_v1_to_v7`, oracle replay and live, and the model tests (`heic_item_model_agrees_and_its_faults_are_caught`, `heic_harness_holds_on_every_seed_prefix_and_flip`).

**The oracle judge.** `Rel::OursReadsLess(n)` in `tests/support/heic_item_judge.rs`: only 9 and 10 may read less, each must carry `TooManyExifBlocks` / `ItemTooLarge`, and other differences keep their rule. Red tests (control first, in `tests/heic_items_oracle.rs`): `red_j3_difference_9_reads_less_without_its_issue` (deletes `TooManyExifBlocks` from the v5 row: `v5-17-valid-gps-last: J3 difference 9: ours reads less but its issues [...] lack TooManyExifBlocks`), `red_j3_difference_10_reads_less_without_its_issue` (v6, v7 x2), `red_j3_no_other_difference_may_read_less` (`J3 difference 7`, and an `Agree` row that reads less fails `J3 agree`).

**Model faults.** `heic_item_model_agrees_and_its_faults_are_caught` gains faults 4 (cap counts items; caught on `item-v4-16-junk-then-gps`), 5 (one join pass; `item-v6-xmp-decoy-then-split-exif`) and 6 (v0 and v1 never XMP; `item-v1-infe-v1-xmp`).

**Measured with ExifTool 13.55** (record re-recorded: only `tests/oracle-fixtures/exiftool-heic-items/records.txt` changed; 13 new sections):
- ExifTool reads the Exif and XMP of all V rows as the table says; V6 prints the decoy creator twice (the decoy is `xpacket` plus the file's first bytes) and V7 XMP prints the creator twice;
- V3 prints "No Extents for Exif item [x16]" and "Can't currently decode protected Exif metadata [x16]";
- a string of 4 bytes or fewer in an Exif item is read by ExifTool from the value field, so generated Artists are `Art02` and up (a build lesson: `A2` printed as `.`).

### Decided where the DEC is silent

- **Z12** (`z12-both-kinds-over-cap`, measured, agrees): an item that is both Exif and XMP and is over the cap gets `TooManyExifBlocks` for its Exif, but its XMP is still resolved and read. ExifTool reads it. The item is in the first (Exif) pass.
- **A junk item over the cap** (16 parsed, then a junk Exif item): flagged `TooManyExifBlocks`, no error block (the item is not resolved). Not measured: ExifTool reads nothing from junk either way.
- **Pass membership**: an item is in the first pass when it is an Exif item (even if also XMP), so "both kinds" joins first.
- **The two passes and the issue order**: issues are recorded in the reporting order, not the join order. So an `ItemTooLarge` for an XMP decoy (item 2) is listed before item 3's issues.
- **`parsed` is counted with a parse in the plan**, and the block is parsed again at the end (at most 16 successful parses are doubled; a failed parse is a header check).

### Gates

- `just lint`, `just lint-fuzz`, `cargo fmt --all --check`, `cargo +stable clippy --all-targets -- -D warnings`: clean.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 2,105 passed, 0 failed, 30 ignored (the existing ignored tests), 0 `SKIP`.
- `just validate`: pass (60 artifacts, 274 parsed).
- `just fuzz-smoke heic_boxes`: 50,935 runs in 61 s, clean.
- Seeds: 185 `heic_boxes` seeds (172 + 13). `git diff --name-status` over `fuzz/seeds` and `fuzz/Cargo.lock` since the verify commit: 13 additions, all in `heic_boxes/`, nothing else.

### Proposed DEC-026 wording (none needed beyond the reworded text)

DEC-026 matches the code. One sentence worth adding under "Several Exif items": "An item that is also XMP and is over the cap keeps its XMP region; only its Exif is flagged" (Z12).

### Cost self-report

- **Tokens (total):** null, on purpose: the orchestrator records it from the harness. No estimate is given.
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - the red commit adds the `TooManyExifBlocks` variant (it must exist for the tests to compile), so the red tests fail on behaviour, not on a build error;
  - `CHANGELOG.md` is updated for the new rules.
- **Follow-up work identified:** none. (SPEC-063's audit should treat `TooManyExifBlocks` and `ItemTooLarge` as unread metadata.)

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Whether an item that is both Exif and XMP over the cap still reads its XMP (Z12 measured it); and the Artist-length trap (4-byte inline strings).

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The order of reported issues under the two passes; I kept the reporting order.

3. **If you did this task again, what would you do differently?**
   — Record the ExifTool record once, after the shapes were checked on a single row, since a full `oracle-record` run takes about four minutes.
