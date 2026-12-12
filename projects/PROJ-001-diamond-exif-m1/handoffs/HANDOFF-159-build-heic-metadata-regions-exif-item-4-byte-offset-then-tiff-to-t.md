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
  id: HANDOFF-159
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
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 262931             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 42
  branch: chore/spec-061-heic-metadata-regions
  pr: https://github.com/jysf/diamond-exif/pull/106
  completed_at: 2026-12-09         # YYYY-MM-DD
  notes: "tokens_total is null on purpose: the orchestrator records it from the harness (not estimated by the agent). tokens_total 262,931 and duration_minutes 42 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 176 tool uses, duration_ms 2,513,879, 41.9 minutes rounded up)."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-09
---

# HANDOFF-159: HEIC metadata regions (SPEC-061) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-061 to `claude-sonnet-5-5` (implementer) for the **build** cycle, as one part: AC1 to AC12, red then green, ending with the PR opened.

The build adds `src/heic/metadata.rs`. It turns SPEC-060's walk into:
- Exif blocks for the unchanged TIFF engine;
- located XMP regions (`mime` `application/rdf+xml`);
- located ICC regions (`colr` `prof`/`rICC`).

Both entry points share one item resolution: `read(data)` reports split items and does not read them, while `read_with(data, &mut scratch)` joins them into the caller's buffer (jysf's choice at design). The build also adds:
- eight `Error` variants;
- an oracle test with a judge and a pinned ExifTool record;
- an independent join model in the `heic_boxes` fuzz harness, with new seeds;
- tests and docs.

**The contract** is the proposed DEC-026 (`decisions/DEC-026-heic-item-resolution-metadata-regions-and-split-items.md`). Implement it exactly. The spec's measured table (97 shapes, ExifTool 13.55) is the specification. If a rule looks wrong on a shape, add a question to `guidance/questions.yaml` and stop. Do not change a rule or a row.

**Where DEC-026 is silent, you do not decide alone.** List each such case in the handback under "Decided where the DEC is silent", with its shape. Where you can, measure it with ExifTool and add it as an oracle fixture, so the record decides. This comes from SPEC-060: the walker's build made 9 such choices, and 2 of them read less than ExifTool. They were caught only at verify.

## Context the Receiving Agent Needs

### Primary
1. `AGENTS.md` §12 and §15 ("During build"; the lint rules: five-lint deny set, `forbid(unsafe_code)`, no panics on untrusted input, no `#[allow]`).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-061-heic-metadata-regions-exif-item-4-byte-offset-then-tiff-to-t.md`. Read the measured table, Outputs (the API), AC1 to AC12, Failing Tests and Notes.
4. **DEC-026**, then DEC-025 (the walker, especially clarifications 5 and 10), DEC-018 (PNG regions: nothing inflated), DEC-019 (WebP regions) and DEC-006 (fatal TIFF errors as data).
5. **The walker:** `src/heic/mod.rs`, `src/heic/walk.rs`, `src/heic/issue.rs`.
6. **The pattern to mirror:** `src/webp/metadata.rs` (the closest shape: `read`, `Extract::record`, blocks, regions, `AnyWebpIssue`, halts) and `src/png/metadata.rs` (the `compressed` flag).
7. **The oracle pattern:** `tests/c2pa_oracle.rs`, `tests/support/c2pa_shapes.rs`, `tests/oracle-fixtures/exiftool-c2pa/records.txt`, `examples/oracle_record.rs` (add a HEIC section; `just oracle-record` runs it) and `tests/support/tools.rs` (`run_exiftool_raw`, `decode_lossless`).
8. **Shapes and fuzz:** `tests/support/heic_shapes.rs`, `tests/heic_walk.rs`, `fuzz/fuzz_targets/heic_boxes.rs`, `fuzz/shared/heic_box_invariants.rs`, `examples/fuzz_seeds.rs` and `tests/fuzz_layout.rs`.
9. **`tests/fixtures/heic/`:** the two real files and their README.

### Decisions that apply
- **DEC-026** (proposed; the contract), **DEC-025** (accepted 2026-12-09), DEC-002, DEC-006, DEC-018 and DEC-019.

### Constraints that apply
- **`test-before-implementation`:**
  - **Red commit:**
    - the stubs: `read` and `read_with` return the walk with no blocks, no regions and no extraction issues, with the API types and `Error` variants declared;
    - the shapes;
    - every test in Failing Tests;
    - the oracle test, its judge and the record.

    Record the record at red: it is ExifTool's answer and does not depend on our code.
  - **Green commit:** the implementation, the join model, the seeds and the docs.
  - Record each red failure with its printed line.
- **`oracle-must-be-shown-red`:** the AC5 `red_*` tests, control first.
- **`exiftool-never-linked`:** run ExifTool, never read its source, never pass `-m`.
- **`fuzz-target-per-surface`, `panic-free-library`, `forbid-unsafe-code`, `no-io-in-library`:** apply as written. No dependency goes in `[dependencies]`, and nothing is inflated.
- **The `Error` index tables:** every new variant goes into each exhaustive table of `Error` variants. Find them with `rtk proxy grep -rn "ExtentOutOfRange" --exclude-dir=target .`.
- **Test helpers:** `from_utf8_lossy` in `tests/` or `examples/` needs a `lossy-ok: <reason>` marker, or use `decode_lossless`. `tests/lossless_decode.rs` enforces it.
- **Leave unchanged:** every pre-existing seed and record, and `fuzz/Cargo.lock`. **Do not copy seeds into `fuzz/seeds/audit`.**

### Prior related work
- SPEC-060 (the walker, PR #105, merged): its handback lists the nine DEC-025 clarifications and the round-1 defects.
- SPEC-059 (C2PA, PR #104): the oracle judge and record pattern, and the lesson that a stop condition needs a test with a valid element after it.
- SPEC-030 (WebP regions): the module shape.

### Toolchain
- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also runs on stable: `cargo +stable clippy --all-targets -- -D warnings`. Run `just lint-fuzz` as well.
- The fuzz smoke needs nightly (see `guidance/toolchain-brief.md`). Run `heic_boxes` for 60 s.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 is installed (`exiftool -ver`). **ExifTool hang:** at design, a probe whose file ended in 16 bytes of `0x26` made ExifTool report a "LigoGPS trailer" and once hang. Give the fake `hvc1` item varied bytes, not a run of one value. Run every ExifTool call under the alarm.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes, not only in your reply:
1. Red and green SHAs.
2. Each red test with its printed line.
3. For each measured-table row id (P1 to C6), the test and the shape builder that cover it, and the oracle fixture name.
4. The API as built: any name or signature that differs from the spec's Outputs, and why.
5. **"Decided where the DEC is silent":** each case, its shape, what you chose, and whether ExifTool was measured (and its answer).
6. The budget-removal mutant run on a scratch copy, with its failing test (AC11).
7. Seeds: the count and names, and `git status --short fuzz/seeds` showing only `heic_boxes/` additions.
8. Every gate, with the pass count and `SKIP` count, and the `heic_boxes` smoke run count.
9. Any deviation, and any wording you propose for DEC-026.

## Out of Scope

- Inflating or decoding anything. Validating ICC.
- Parity on real-world fixtures and replay-and-perturb (SPEC-062).
- Audit wiring, CLI and reports (SPEC-063).
- C2PA in HEIC, thumbnails, grids, `ipma` association.
- Write or strip.
- Changing DEC-025, other DECs, or AGENTS.md.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter, with `tokens_total: null` and a note that the orchestrator records it from the harness.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, the spec's `task.cycle` → `verify`, and the timeline's build line → `[x]`.
4. Commit, push and open the PR against `main`:
   - Conventional Commits naming SPEC-061, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
   - The PR body names HANDOFF-159, SPEC-061, STAGE-020, PROJ-001 and DEC-026 (proposed, for jysf to accept on merge), and ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
   - Do not merge or enable auto-merge.

**If blocked:** fill what you can; set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`; add a question to `guidance/questions.yaml`; commit and push.

### Housekeeping
- Worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, branch `chore/spec-061-heic-metadata-regions` (checked out, holds the design). Never cd to the main repository.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** branch `chore/spec-061-heic-metadata-regions`; PR: https://github.com/jysf/diamond-exif/pull/106
- **Completed at:** 2026-12-09
- **All acceptance criteria met?** yes, with two deviations (below): the 65,536-single-item linear-time guard is 65,535, and 15 shapes beyond the measured table were added.

1. **SHAs.** Red: `1013a66a` (stubs, shapes, every failing test, the oracle test and its record, fuzz seeds). Green: `22df64ec`.

2. **Red tests with their printed lines** (against the stub, which returns the walk with no blocks, regions or extraction issues; the control tests, the `red_*` oracle tests, the entry-point, borrow and panic-free tests passed):
  - `heic_item_model_agrees_and_its_faults_are_caught [tests/fuzz_layout.rs:9996:5]: the model compared only 0`
  - `heic_items_records_replay [tests/heic_items_oracle.rs:131:9]: p1: J1 our reading: ours Ours { artists: [], creators: [], icc: [], xmp_regions: 0, icc_regions: 0, gps_milli: None }, want Ours { artists: ["Tester`
  - `heic_items_oracle_live [tests/heic_items_oracle.rs:91:9]: p1: J1 our reading: ours Ours { artists: [], creators: [], icc: [], xmp_regions: 0, icc_regions: 0, gps_milli: None }, want Ours { artists: ["Tester"] |`
  - `real_sips_file_reads_exif_gps_and_xmp [tests/heic_metadata.rs:322:13]: one block`
  - `join_budget_at_the_edge [tests/heic_metadata.rs:539:9]: assertion failed: m.heic_issues().iter().any(|i| | matches!(i.error(), Error::ExifOffsetOutOfRange { item_id: 2, .. }))`
  - `exif_block_cap_at_the_edge [tests/heic_metadata.rs:631:5]: assertion left == right failed | left: 0 | right: 16`
  - `halted_walk_extracts_without_issues [tests/heic_metadata.rs:667:9]: assertion left == right failed: blocks are still extracted | left: 0 | right: 3`
  - `combined_issue_cap [tests/heic_metadata.rs:711:5]: assertion left == right failed | left: 1024 | right: 1025`
  - `icc_rows_c1_to_c6 [tests/heic_metadata.rs:181:5]: assertion left == right failed: c1-prof: read_with: region count | left: 0 | right: 1`
  - `exif_payload_rows_p1_to_p13 [tests/heic_metadata.rs:143:5]: assertion left == right failed: p1: read_with: block count | left: 0 | right: 1`
  - `read_refuses_split_items_read_with_joins_them [tests/heic_metadata.rs:433:9]: l9-gap: []`
  - `scratch_stays_empty_without_split_items [tests/heic_metadata.rs:520:9]: assertion left == right failed: l9-gap | left: true | right: false`
  - `location_and_join_rows_l1_to_l14 [tests/heic_metadata.rs:143:5]: assertion left == right failed: l1-exif: read_with: block count | left: 0 | right: 1`
  - `item_selection_rows_s1_to_s11 [tests/heic_metadata.rs:143:5]: assertion left == right failed: s1: read_with: block count | left: 0 | right: 2`
  - `xmp_rows_x1_to_x8 [tests/heic_metadata.rs:181:5]: assertion left == right failed: x1: read_with: region count | left: 0 | right: 1`
  - `linear_time_guard [tests/heic_metadata.rs:778:9]: the join read the item`

3. **Rows to tests and shapes.** Every shape is a builder in `tests/support/heic_item_shapes.rs` (`Row::new(name, id, built)`), and its name is the oracle fixture name in `tests/oracle-fixtures/exiftool-heic-items/records.txt`. P1 to P13 (`exif_rows`) run in `exif_payload_rows_p1_to_p13`; S1 to S11 (`selection_rows`) in `item_selection_rows_s1_to_s11`; L1 to L14 (`location_rows`) in `location_and_join_rows_l1_to_l14`; X1 to X8 (`xmp_rows`) in `xmp_rows_x1_to_x8`; C1 to C6 (`icc_rows`) in `icc_rows_c1_to_c6`; the silent cases Z1 to Z11 in `silent_rows_z1_to_z11`; the two real files in `real_sips_file_reads_exif_gps_and_xmp` and `bare_sips_file_reads_nothing`. `the_table_has_every_shape_named_once` pins 94 + 15 shapes and 2 real files, each name once. Each row is judged by `heic_items_oracle_live`, `heic_items_records_replay`, `committed_records_match_live`, and shown red by `red_j2_j3_*`, `red_j3_*`, `red_j4_*`, `red_j1_*`. AC7 and AC8: `combined_issue_cap`, `halted_walk_extracts_without_issues`, `exif_block_cap_at_the_edge`, `join_budget_at_the_edge`, `scratch_stays_empty_without_split_items`, `read_refuses_split_items_read_with_joins_them`; AC9: `every_prefix_and_every_byte_flip_is_panic_free`, `linear_time_guard`.

4. **API as built.** As the spec's Outputs: `heic::metadata::{read, read_with, HeicMetadata, HeicExifBlock, HeicRegion, AnyHeicIssue, MAX_HEIC_EXIF_BLOCKS}` with `HeicExifBlock::{meta, item_id, tiff, tiff_at, joined, container}` and `HeicRegion::{Xmp, Icc}` (`#[non_exhaustive]`, `meta()`, `data()`). The eight `Error` variants carry the fields the spec fixes. `ExtraExif`'s doc was made container-neutral (Display text unchanged). The exhaustive `Error` index tables in `src/jpeg/mod.rs`, `src/jpeg/metadata.rs` and `src/tiff/mod.rs` gained the eight arms (59 to 66).

5. **Decided where the DEC is silent** (S = measured with ExifTool 13.55 and recorded; N = not measurable, a library-only choice):
- **Check order for an item that cannot be read** (S, Z1, Z2, Z9, Z10): construction method above 1, then protection index, then data reference index, then no location or no extents. ExifTool's warning agrees on each pair measured (protected beats no entry; method 2 beats protected; protected beats a data reference index; a data reference index with no extents is silent).
- **Protection of an item with several `infe`** (S, Z3, four shapes): the index of the last `infe`; ExifTool reads such an item as XMP when the mime entry is open, whichever order, and warns "protected" when the mime entry is the protected one.
- **Content encoding of an XMP item with several qualifying `infe`** (N): the last one's.
- **One location issue for an item that is both Exif and XMP** (N): resolved once; both kinds share the joined bytes.
- **`ExtraExif`** (S, Z5): counts every `Exif` item after the first across every `meta`, including one that was not read (the first has no entries and the second is read: ExifTool reads the second and warns "No Extents"); it is recorded before the item's own issues; an item over the 16-block cap is not resolved at all.
- **Issue offset when an item has no `iloc` entry** (N): the first `infe` box of the ID.
- **Zero-length extent between end-to-end pieces** (S, Z4): skipped; the item stays one borrowed slice. ExifTool reads nothing: a new difference (7), ours reads more.
- **First extent has length 0** (S, Z8): the later extents are read; ExifTool reads nothing (difference 7).
- **First extent starts past the end, second is whole** (S, Z6): the second is read and `ExtentOutOfRange` stays from the walker; ExifTool reads nothing (a new difference, 8). A later extent past the end (Z7) is skipped by both and ExifTool reads the rest, as we do.
- **Two `iloc` entries for one ID** (S, Z11): the walker's `DuplicateItem`, the last entry is the location; ExifTool reads the last ("Second").
- **`infe` of version 0 or 1** (N): never XMP (no item type), never Exif.
- **Method 1 (`idat`)** (N): a single borrowed piece has `tiff_at` = the `idat` payload's input offset plus the start, found by matching the `idat` box's payload slice.
- **Halting walk** (N): "halted" is any walker `TooManyIssues`, `TooManyBoxes` or `TooManyItems`; our own `TooManyIssues` stops only the recording, extraction goes on.
- **Join budget** (N): the input's length minus what is already in the buffer; `ItemTooLarge{needed, budget}` reports the amount joined and what was left.
- **`FragmentedItem.pieces`** (N): the number of non-empty contributing pieces.

6. **Budget-removal mutant (AC11).** On a scratch copy (`if needed > budget {` made `if false && needed > budget {`) `join_budget_at_the_edge` fails: `an over-budget join is refused, with the amount; left: [ExifOffsetOutOfRange { item_id: 2, offset: 17173264, len: 1502 }], right: [ItemTooLarge { item_id: 2, needed: 1502, budget: 1501 }]`; the other 32 tests pass on the mutant, and the same test passes on the real code.

7. **Seeds.** 172 `heic_boxes` seeds: the 58 of SPEC-060 unchanged plus 114 new `item-*` files (the 94 table shapes, Z1 to Z11, `item-budget-edge`, `item-budget-over`, `item-cap-16`, `item-cap-17`, `item-two-split-over`; the two real files are the existing `real-sips-*`). `git status --short fuzz/seeds` shows only `?? fuzz/seeds/heic_boxes/item-*` additions; no modified file, `fuzz/Cargo.lock` unchanged, nothing copied to `fuzz/seeds/audit`. Pinned by `HEIC_SEEDS` and `heic_boxes_seeds_are_the_builders_byte_for_byte`.

8. **Gates.** `cargo test --no-fail-fast` with `DIAMOND_EXIF_REQUIRE_ORACLE=1` and ExifTool 13.55: 2,100 passed, 0 failed, 30 ignored (the existing `#[ignore]`s), 0 `SKIP`. `just lint` (fmt, `rustfmt --check fuzz/shared/*.rs`, clippy `-D warnings`), `just lint-no-allow`, `just forbid-unsafe`, `just lint-fuzz`, `just doc`, `just gate-audit`, `just deny`, `just deny-fuzz`: pass. `just fuzz-smoke heic_boxes` (nightly, 60 s): 61,299 runs, no crash. The independent join model compares 405 blocks and regions on the 171 seeds before Z11 (`heic_item_model_agrees_and_its_faults_are_caught`), and its three planted faults (a join that drops its last piece, a clamp that skips instead of cuts, first-iloc-wins) are each caught on a named seed with the control first.

9. **Deviations and proposed DEC wording.**
- Deviation: the AC9 guard "65,536 extents in one item" is 65,535, because an `iloc` entry's extent count is 16 bits (`linear_time_guard` also covers 16 items split in 4,096 pieces, 65,536 extents in all).
- Deviation: 15 shapes beyond the measured table (Z1 to Z11) so each silent choice is measured and tested; the oracle record has 2 + 94 + 15 sections.
- Proposed DEC-026 wording: add to "Joining extents": "An extent with length 0, or whose start is at or past the source's end, contributes nothing, **and ExifTool reads nothing at all from an item whose first extent does (Z6), has a zero-length first extent (Z8), or has a zero-length extent between two others that are end to end (Z4)**; we read the rest (difference 7 for the zero-length cases, 8 for the first extent past the end; each reading more). A later extent past the end does not stop ExifTool (Z7); neither do we." Add to "When an item is not read": "The checks run in this order: construction method above 1, protection index, data reference index, then no location or no extents; ExifTool's warnings agree on every pair measured (Z1, Z2, Z9). An item's protection index is that of its last `infe` (Z3)." Add to "Several Exif items": "every `Exif` item after the first, counted across every `meta` and including one that is not read, costs `ExtraExif`, recorded before its own issues." Add to "Which items are read": "two `iloc` entries for one ID give the walker's `DuplicateItem` and the last wins (Z11)."

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null (the orchestrator records it from the harness; not estimated here)
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:**
  - none (DEC-026 stays proposed; wording changes are listed in item 9 above)
- **Deviations from spec:**
  - the 65,536-extent single-item guard is 65,535 (a 16-bit extent count); 15 extra shapes (Z1 to Z11)
- **Follow-up work identified:**
  - SPEC-062 comparator: ExifTool shows the later block's value for a tag in two Exif blocks; differences 7 and 8 are new and need a place in its table

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The order of the "not read" checks when several apply (the DEC lists them but not their order), and what "the first Exif item" means for ExtraExif when the first is unreadable.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — A shape for two `iloc` entries of one ID: the DEC cites it but the measured table had no row for it (added as Z11).

3. **If you did this task again, what would you do differently?**
   — Measure the silent cases before writing the expectations, and keep the red commit's stub in a file of its own so the implementation is never overwritten before the red run.
