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
  id: HANDOFF-164
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 208563               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 23
  branch: chore/spec-061-heic-metadata-regions
  pr: 106
  completed_at: 2026-12-11         # YYYY-MM-DD
  notes: "Verify round 3 cost from the harness agent result (final task notification): 208,563 subagent tokens, 89 tool uses, 1,362,047 ms (23 min, rounded up); it supersedes interim notifications of 185,704 to 191,177. estimated_usd left null."
  synced_at: 2026-12-11
---

# HANDOFF-164: HEIC metadata regions (SPEC-061) (verify, round 3)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-061 to an independent `claude-opus-5-5` (verifier) for **verify round 3**. You did not build this or run rounds 1 and 2. Review cold, and check every claim against git and disk yourself.

- **PR #106**, branch `chore/spec-061-heic-metadata-regions`.
- **History:**
  - **Round 1** (HANDOFF-160): three items that read less than ExifTool. They were fixed in round 1 (HANDOFF-161), and round 2 confirmed them closed.
  - **Round 2** (HANDOFF-162, at `86188ecc`):
    - **PV2-1 (M):** failed TIFF parses were not bounded once the cap counted only parsed blocks.
    - **PV2-2 (M):** a full issue list swallowed the reads-less flag.
    - **PV2-3 (S):** item resolution was quadratic.
  - **jysf chose** (2026-12-10) a count of unread items kept outside the issue list: `HeicMetadata::unread_items()`.
- **Fix round 2** (HANDOFF-163): red `6cc19c1`, green `c2d3179`, docs `9c657a7`.
  - **PV2-1:** `src/tiff/mod.rs` `read_ifd` reads the next-IFD pointer before the entries. This is the **shared TIFF engine**.
  - **PV2-2:** `unread_items()`, a judge rule for it, row V8 and a fuzz model count.
  - **PV2-3:** a per-`meta` sorted index.
- **DEC-026** is reworded to match:
  - "Bounds" and "Unread items, outside the issue list";
  - recorded differences 9 and 10, and the closing paragraph;
  - "Neutral" under Consequences;
  - build clarification 10.

You make no code changes; you return one verdict.

## Context the Receiving Agent Needs

### Read
1. `AGENTS.md` §12 and §15 ("During verify"), and `guidance/toolchain-brief.md`.
2. **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-061-heic-metadata-regions-exif-item-4-byte-offset-then-tiff-to-t.md`, including the "Added at the verify" rows V1 to V8.
3. **DEC-026**, all of it.
4. **The `## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-061-heic-metadata-regions`, PR #106 (not merged, no auto-merge).
- **Completed at:** 2026-12-11
- **All acceptance criteria met?** Yes for round 2's items: PV2-1 to PV2-3 are closed, and every gate passes locally. One S item remains (PV3-1), in the class that matters: under `read`, a shape reads less than ExifTool with `unread_items()` at 0, and the DEC's summary sentence claims otherwise.
- **For `verify`:** ⚠ PUNCH LIST at `bbc06d3b` (code last changed at `c2d3179e`).

**Method.**
- **Scratch clone:** `/private/tmp/claude-501/spec061-verify3/clone` at `bbc06d3b`, with its own `CARGO_TARGET_DIR`. Mutants ran in a second clone, `.../spec061-verify3/mut`, restored after each one (`git status` clean).
- **Builder and probes:** my own Python builder (`.../spec061-verify3/b/h3.py`, `shapes3.py`, `shapes3b.py`, `stress3.py`; the earlier rounds' builders were not used). Uncommitted probe examples (`.../spec061-verify3/{tiffdiff,readissues}.rs`, plus `probe3.rs`) were removed from the clone before the lint gates.
- **ExifTool 13.55:** every call under `perl -e 'alarm 20; exec @ARGV' --`, with `-a -G1 -s -IFD0:Artist -GPSLatitude -XMP-dc:Creator -Warning`, and never `-m`.

### Punch list

**PV3-1 (S): under `read`, a split item behind a full issue list reads less than ExifTool with no flag and `unread_items()` at 0.**
- **Shape** (`out/a9-issuecap-split.heic`, 23,356 bytes):
  - 1,100 `Exif` items with no `iloc` entry;
  - then item 2000, a valid Exif item with GPS, split in two extents in reverse order.
- **ExifTool:** reads the GPS (`48 deg 51' 0.00"`) and warns "No Extents for Exif item [x1100]".
- **`read_with`:** reads it, which is correct.
- **`read`:**
  - 0 blocks and `unread_items()` 0;
  - 1,025 issues ending in `TooManyIssues`, with no `FragmentedItem`.
  - `out/b10-issuecap-budget.heic` behaves the same under `read`.
- **Why it is a finding.** This is PV2-2's defect for the other entry point:
  - DEC-026 line 46 says each difference "reads at least as much as ExifTool, except two … always flagged".
  - Line 130 says "Differences 1 to 8 read at least as much as ExifTool".
  - Difference 6 (`read` does not read a split item) reads less. Clarification 10 (line 190) then leaves it out of the count.
  - So, behind a full list, `read` hides it.
- **Impact.** The parity and audit paths use `read_with`, so the M1 audit is not affected. The DEC's claims are still false for a public entry point.
- **Fix, option (a), preferred, about 5 lines:**
  - In `src/heic/metadata.rs:686`, set `w.unread = true;` where `FragmentedItem` is pushed.
  - Widen the `unread_items()` doc (`:166`) to "refused by the block cap, the join budget, or, under `read`, as split".
  - Count it in the fuzz model at `fuzz/shared/heic_box_invariants.rs:924`.
  - Add a case to `unread_items_count_outside_the_issue_list`: the a9 shape under `read` gives `(0, 1)`.
  - Reword DEC-026 line 130 and clarification 10.
- **Fix, option (b), wording only:** DEC-026 lines 46 and 130 name difference 6 as reading less under `read`. They also say it is flagged only while the list has room, and that SPEC-063 must use `read_with`.
- **Either option** closes the item. Option (b) is jysf's call, because it keeps a reads-less shape that is invisible under `read`.

### Check 1 — round 2's items are closed

Diff `86188ecc..9c657a72`, read against DEC-026:
- `read_ifd` reads the pointer first.
- `unread_items()` is backed by `Work::unread` and `Plan::unread`. It is set at the cap (`metadata.rs:524`) and at the budget (`:699`), and summed in `run` before `record`, so the issue cap cannot drop it.
- The per-`meta` sorted index takes infos in file order per ID, and the last `iloc` entry wins through `partition_point`.
- The judge requires `unread > 0` on differences 9 and 10, always.
- The model counts unread items from the rules, with fault 7.

All of this matches "Bounds", "Unread items, outside the issue list", differences 9 and 10, "Neutral" (see the nit) and clarification 10.

**Reverting mutants.** Each ran in release with `DIAMOND_EXIF_REQUIRE_ORACLE=1` over `--test heic_metadata --test heic_items_oracle --test fuzz_layout`. Every one is caught.

| Mutant | Fails |
|---|---|
| PV2-1: pointer read after the entry loop (old `read_ifd`) | `failed_tiff_parses_cost_o1` (`took 2.893833084s`), nothing else |
| PV2-2: cap refusal not counted (drop `w.unread = !want_exif`) | `exif_block_cap_at_the_edge`, `silent_rows_z1_to_z11`, `unread_items_count_outside_the_issue_list`, `verify_rows_v1_to_v8`, replay, live, both model tests |
| PV2-2: budget refusal not counted | `unread_items_count_outside_the_issue_list`, `verify_rows_v1_to_v8`, replay, live, both model tests |
| PV2-2: count taken from the recorded issues (in `finish`) | `unread_items_count_outside_the_issue_list`, `verify_rows_v1_to_v8`, replay, live (`v8-issue-cap-hides-the-flag: J3 difference 9: ours reads less but unread_items() is 0`), both model tests (`item-v8-…: unread_items() is 0 (join true), the model has 1`) |
| PV2-3: per-ID `filter` and `rev().find` | `item_resolution_is_linear` (`took 2.347443s`), nothing else |
| PV2-3 correctness: the first `iloc` entry wins | `silent_rows_z1_to_z11`, replay, live, both model tests |
| Judge: drop the `unread == 0` check | `red_j3_reads_less_with_a_zero_unread_count` |
| Judge: the named issue is never required | `red_j3_a_full_issue_list_excuses_the_issue_but_not_the_count`, `red_j3_difference_9_…`, `red_j3_difference_10_…` |

**V8, with my own builder** (`out/a1-v8-own.heic`: 600 unlocated, 16 valid, then GPS):
- **ExifTool:** 17 Artists and the GPS, and "No Extents for Exif item [x600]".
- **Ours, under both entry points:**
  - 16 blocks and no GPS;
  - issues `ExtraExif` ×512, `NoItemExtents` ×512, then `TooManyIssues`, with no `TooManyExifBlocks`;
  - `unread_items()` is 1.

### Check 2 — the shared TIFF engine change (PV2-1)

- **Errors are identical, not only successes.**
  - `Entry::parse` (`src/tiff/mod.rs:187`) cannot fail on the 12-byte chunks that `as_chunks` yields.
  - The loop's `checked_add`s stay inside `entries_end`.
  - So the entry loop has no reachable error path. The only possible `Err` after the budget check is the pointer read, and it is the same error before and after the change. DEC-026 "Neutral"'s caveat names a case that cannot occur (see nits).
- **Differential.** `Container::parse` was built at the old `read_ifd` and at the tip. Its `Debug` was hashed over every `tiff_ifd`, `exif_block` and `rewrite_tiff` seed (1,566 files), every prefix up to 4,096 bytes and every byte flip up to 2,048: 928,276 inputs. The outputs are byte-identical.
- **Callers.** `read_ifd` has two callers: IFD0 (`:485`, which has "no partial IFD0") and `follow` (`:734`). Neither ever kept a partial IFD. `Err` returns no entries, before and after. Grepping `src/tiff` for "partial" finds only comments saying IFDs are all or nothing (`:481`, `:1132`, `:1451`). The tolerant walk (DEC-001) loses the same branch, with the same issue.
- **Nothing pre-existing changed.** Against `origin/main`:
  - the only modified test file is `tests/fuzz_layout.rs` (the HEIC seed list and model);
  - `tests/oracle-fixtures` has one added file (`exiftool-heic-items/records.txt`), with no `M` or `D`;
  - every `fuzz/seeds` change is `A fuzz/seeds/heic_boxes/…`;
  - `src/tiff/mod.rs` differs only by the moved line and the three exhaustive-table entries.
- **The suites.** JPEG, TIFF, PNG and WebP oracles, inventory parity and the mutation suites all pass in the full gate run (Check 7).

### Check 3 — can `unread_items()` be hidden?

All shapes are mine. "Ours" means `read_with`, and `read` is listed where it differs.

| Shape | ExifTool | Ours | Verdict |
|---|---|---|---|
| a2: 16 valid, then GPS | 17 Artists and the GPS | 16 blocks, `TooManyExifBlocks`, unread 1 (`read` 1) | ⚑9, counted |
| a3: two `meta`s, the cap reached in the first, GPS in the second | 17 and the GPS | `TooManyExifBlocks { item_id: 2 }`, unread 1 | ⚑9, counted |
| a4: split GPS item over the cap | 17 and the GPS | `TooManyExifBlocks`, scratch 0, unread 1 (`read` 1) | ⚑9, counted |
| a5: Z12 (16 valid; ID 18 is Exif and XMP, with XMP bytes) | 16 and Creator Tester | XMP region read, `TooManyExifBlocks`, unread 1 | counted once |
| a6: refused by the cap and the budget (ID 18 Exif and XMP, extent twice) | 16 and Creator | `TooManyExifBlocks` and `ItemTooLarge`, unread 1 (`read` 1) | counted once |
| b7: 16 valid, then GPS, then a 66,000-`infe` flood (`iloc` first): the walk halts after the item | 17 and the GPS | 16 blocks, only `TooManyItems`, unread 1 | counted under the halt |
| b10: 1,100 unlocated, then a split GPS item (extent twice) over the budget | the GPS | unread 1, list full (`read`: unread 0, see a9) | ⚑10, counted |
| a11: 16 bare headers in `meta` 1; 1,100 unlocated, then GPS in `meta` 2 | the GPS | unread 1,101 (the unlocated ones over the cap count too) | over-counts only; harmless |
| **a9: 1,100 unlocated, then a split GPS item under the budget** | the GPS | `read_with` reads it; **`read`: 0 blocks, unread 0, no `FragmentedItem`** | **PV3-1** |
| b8: a 66,000-`infe` flood, then the GPS `infe`: the walk halts before the item | the GPS | nothing, unread 0, `TooManyBoxes` | a DEC-025 walker halt, visible by its terminal issue (follow-up) |
| a12: IFD0 table ends at the data end (no next pointer) | Artist `NoNext` | 1 block with a fatal TIFF error | the existing engine rule (IFD0 is atomic, DEC-006), the same before and after PV2-1; the error is visible as data |

- **The judge's "list is full" rule cannot excuse a missing count.** In `heic_item_judge.rs`, `ours.unread == 0` is checked before `full`, without any condition. The `judge-no-count` mutant shows that `red_j3_reads_less_with_a_zero_unread_count` catches dropping it.

### Check 4 — bounds

My own stress shapes were measured in release with `/usr/bin/time -l`. `t` is `read_with` alone; the peak RSS covers both entry points plus `container()` on every block.

| Shape | Input | `read_with` | Peak RSS |
|---|---|---|---|
| 5,000 Exif items over one big-endian late-failing TIFF (65,535 entries, no pointer) | 0.97 MB | 1.5 ms (old `read_ifd`: 582 ms) | 11.5 MB |
| 21,000 items over the same TIFF | 1.56 MB | 7.8 ms (old: 2.47 s) | 41 MB |
| 21,000 items over the TIFF with a pointer (parses; cap) | 1.56 MB | 10.0 ms, 16 blocks, unread 20,984 | 81 MB |
| 16,000 / 32,000 / 65,520 unlocated Exif items (65,520 is the most the walk keeps) | 0.34 / 0.67 / 1.38 MB | 2.7 / 5.8 / 12.6 ms (linear) | 15 / 34 / 64 MB |
| 16 MiB, 16 split items of about 1 MiB (two reversed extents each) | 16.8 MB | 1.3 ms, scratch 16,774,658, GPS read | 37.5 MB |

**The guards measure what they claim.**
- `late_failing_tiff_items` builds IFD0 with 65,535 entries whose table ends at the data end, so the old code parses every entry before it fails. The PV2-1 mutant fails the guard at 2.9 s against a 1 s limit.
- `unlocated_exif_items(65_520)` reaches the extraction with every item kept. The PV2-3 mutant fails at 2.35 s against 0.5 s.

**The deviations are justified.** Located items cost an `infe`, an `iloc` entry and an extent against `MAX_HEIC_ITEMS`, so about 21,800 is the most a walk keeps. My 21,000-item shape locates every item; the walker halts above that. Unlocated items reach 65,520, so resolution is tested at the real maximum.

### Check 5 — earlier rounds still hold

- **PL-1 (drop `|| i.infe_version() < 2`) fails:**
  - `infe_versions_0_and_1_are_xmp_by_content_type`;
  - `scratch_stays_empty_without_split_items`;
  - `verify_rows_v1_to_v8`;
  - replay, live, and both model tests.
- **PL-2 (`exif_seen` in place of `parsed`) fails:**
  - `exif_block_cap_at_the_edge`;
  - `failed_tiff_parses_cost_o1`;
  - `verify_rows_v1_to_v8`;
  - replay, live, and both model tests.
- **PL-3 (one join pass) fails:**
  - `verify_rows_v1_to_v8`;
  - replay, live, and both model tests.
- **Zero-copy, empty scratch, halts:** `blocks_and_regions_borrow_the_input_or_scratch`, `scratch_stays_empty_without_split_items`, `halted_walk_extracts_without_issues` and `combined_issue_cap` pass in the gate run. Scratch is 0 on every unsplit shape of mine.
- **The new `red_*` tests run their control first:**
  - `red_reads_less_without_the_count` asserts `judge(...) == Ok(())` before forcing `unread = 0`;
  - `red_j3_a_full_issue_list_…` asserts `Ok` on the full list before removing `TooManyIssues`.
- **`committed_records_match_live`:** passes with ExifTool 13.55 present.

### Check 6 — fuzz

- **The model is independent.** `model_items` works on the model's own walk (`model_full`); it takes no `exif_core::heic` item. Its only library call is `tiff::Container::parse`, to decide "parsed". `read` and `read_with` appear only in `check_items`. Faults 1 to 7 are caught by `heic_item_model_agrees_and_its_faults_are_caught`, which passes. Fault 7 is caught on the V8 seed.
- **Model gap.** The model does not compare `unread_items()` on a halted walk; `check_items` returns early. This is a disclosed deviation. `unread_items_count_outside_the_issue_list` covers it with a unit test.
- **Seeds:**
  - 186 in `heic_boxes`;
  - `86188ecc..HEAD` adds only `A …/item-v8-issue-cap-hides-the-flag`, so the earlier 185 are unchanged;
  - nothing outside `heic_boxes` changed against `origin/main`;
  - `fuzz/Cargo.lock` is unchanged.
- **Smoke:** `just fuzz-smoke heic_boxes` ran 80,950 runs in 61 s, with no crash and a clean `git status` after.

### Check 7 — gates at `bbc06d3b` (scratch clone)

- `just lint`: exit 0. `just lint-fuzz`: exit 0, with `git status --short` empty after.
- `cargo fmt --all --check`: exit 0. `RUSTUP_TOOLCHAIN=stable cargo clippy --all-targets -- -D warnings`: exit 0.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0.
  - 57 binaries: 2,110 passed, 0 failed, 30 ignored.
  - 0 `SKIP` lines.
  - `committed_records_match_live` ok.
  - `failed_tiff_parses_cost_o1`, `item_resolution_is_linear` and `unread_items_count_outside_the_issue_list` ok.
- `just validate`: exit 0 (60 artifacts, 277 parsed).
- `gh pr checks 106` (run 48892550211, head `bbc06d3b`):
  - every check passes except three that show `pending` at 0 s, never started: `rust / test (with pinned ExifTool, oracle REQUIRED)`, `rust / oracle records are reproducible` and `rust / MSRV (1.90.0)`.
  - Round 2 saw the same. The test suite passed locally with the oracle required.

### Nits

- **DEC-026 "Neutral" (line 155):** "a failure can only change which error is reported when an entry error and a missing pointer occur together". No entry error can occur: `Entry::parse` cannot fail on a 12-byte chunk. So both success and failure are unchanged for every input (the 928,276-input differential above). Say that instead.
- **`HeicMetadata::unread_items()` doc (`src/heic/metadata.rs:166`):** "How many `Exif` and XMP items were present but not read". a11 shows that it also counts items over the cap that ExifTool would not read either (unlocated ones). Say "refused" rather than "not read", or note that it is an upper bound.

### Cost self-report

- **Tokens (total):** null, on purpose: the orchestrator records it from the harness. No estimate is given.
- **Estimated USD:** null
- **Duration (minutes):** null (not estimated)
- **Source of the number:** none available to the agent (harness report, recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. No code was changed on the branch; mutants and probes ran in scratch clones only.
- **Follow-up work identified:**
  - PV3-1 (this spec).
  - SPEC-063 should treat a walker halt (`TooManyBoxes`, `TooManyItems`, or a walker `TooManyIssues`) as possibly unread metadata, as well as a non-zero `unread_items()`. Shape b8 hides a GPS item behind a box flood, with `unread_items()` 0 and only the halt issue.
  - The TIFF engine's atomic IFD0 refuses a table whose next pointer is missing, and ExifTool reads it (a12). This is pre-existing and visible as a fatal TIFF error. It is worth a note in SPEC-062's parity work.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The scope of "reads less while `unread_items()` is 0". The DEC limits the guarantee to differences 9 and 10, but its summary sentences cover every difference, which brings difference 6 under `read` into scope.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Whether `read` is held to the same visibility rule as `read_with`, and whether walker halts are part of "unread". Clarification 10 settles the first one only by omission.

3. **If you did this task again, what would you do differently?**
   — Run the TIFF before/after differential first. It settled check 2 in one step and was cheaper than reasoning about the callers.
