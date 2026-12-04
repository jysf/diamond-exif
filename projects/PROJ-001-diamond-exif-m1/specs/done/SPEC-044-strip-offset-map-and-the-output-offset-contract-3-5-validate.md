---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-044
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: punch-list  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-016
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-013]             # [DEC-NNN, DEC-MMM]
  constraints: [test-before-implementation, no-new-top-level-deps-without-decision]
  related_specs: [SPEC-045, SPEC-046]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-016's <capability>". Optional; null is acceptable.
value_link: "Closes review findings #3 and #5: strip is linear in its records (64,000 out-of-line TIFF entries 2,152 ms to 25 ms in release, WebP LIST and XMP chunks likewise) with output and records unchanged, and EditPlan::output_offset returns None for every plan validate rejects."

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 450000            # S: plan map, finish, WebP set, three test files; build plus one verify
  sessions:
    - cycle: build
      handoff: HANDOFF-111
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 163754
      estimated_usd: null
      duration_minutes: 45
      recorded_at: 2026-12-03
      notes: "One part, one subagent (claude-sonnet-5-5); it has no token counter, so the orchestrator recorded the harness figure: 163,754 tokens, 44 tool calls, 1,142 s. PR #84, red c01fd22, green 264dfc1."
    - cycle: verify
      handoff: HANDOFF-112
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 177016
      estimated_usd: null
      duration_minutes: 60
      recorded_at: 2026-12-03
      notes: "Verifier subagent; it cannot read its own token count, so the orchestrator recorded the harness figure (177,016). Verdict PUNCH LIST at 5e3abe8: three L items, all documentation or AC wording (the WebP LIST release 4N/N is 5.25 on the verifier host against a bound of 5; the CHANGELOG ratios and the output_offset slowdown wording). No code defect, no output change, no panic found."
  totals:
    tokens_total: 340770
    estimated_usd: 0.00
    session_count: 2
shipped_at: 2026-12-03
---

# SPEC-044: Strip offset map and the output_offset contract (#3, #5): validate once and map every patch and scrub offset with one sorted removal map; `output_offset` returns `None` for any invalid plan; the WebP planner's target lookups use a set as PNG does; before-and-after scaling measured

## Context

Review findings #3 and #5 (STAGE-016, PROJ-001). `finish()` (`src/write/mod.rs:458`) calls `EditPlan::output_offset` once per patch and per scrub, and each call re-merges every removal (`src/write/plan.rs:247`): 64k out-of-line entries take 2.1 s, ×15 for 4N. The WebP planner's `overlap` and `flags_after` (`src/write/webp.rs:337`, `:380`) scan every target per chunk (×15 for 4N). The public `output_offset` promises `None` for an invalid plan but validates only removals (`Some(0)` for a patch outside the input). Triage evidence: STAGE-016 Design Notes items 3 and 5.

## Goal

Strip validates its plan once and maps every record offset through one sorted removal map, and the WebP planner looks targets up in a set, so both scale linearly with output bytes and offsets unchanged; `output_offset` returns `None` for every plan `validate` rejects.

## Design measurements (2026-12-03, at `82245e0`)

Probe crate `/private/tmp/claude-501/spec044-design/probe/` (the triage's, plus the WebP-XMP and JPEG-XMP shapes). It depends on this worktree by path, and runs on Rust 1.90.0, one `strip` call per row.

**Release build (`--release`):**

| Shape (policy) | n = 16,000 | n = 64,000 | 4N / N |
|---|---|---|---|
| TIFF, n out-of-line Artist entries (`AllPii`): 0 removals, n+1 patches, n scrubs | 140 ms | 2,168 ms | ×15.4 |
| WebP, n `LIST` chunks (`Gps`): n removals | 50 ms | 781 ms | ×15.6 |
| WebP, n `XMP ` chunks (`All`): n removals, 2 patches (size, VP8X flag) | 101 ms | 1,578 ms | ×15.7 |
| PNG, n `tEXt` chunks (`AllPii`): linear reference | 3.6 ms | 15.8 ms | ×4.4 |
| TIFF, n inline Artist entries (`AllPii`): no scrubs | 4.0 ms | 21.6 ms | ×5.3 |

JPEG is not affected at scale: n APP1 XMP segments under `All` take 0.9 ms (2,000) and 2.4 ms (4,000). From 8,000 the walk refuses with `TooManySegments`.

**Debug build (the test profile):**

| Shape | n = 64,000 |
|---|---|
| TIFF out-of-line | 28,308 ms |
| WebP `LIST` | 10,105 ms |
| WebP `XMP ` | 20,935 ms |
| PNG `tEXt` | 366 ms |
| TIFF inline | 434 ms |

**Where the time goes:**
- **TIFF:** `merged_removals` walks every edit, patches included, so each `output_offset` call costs O(edits) even with no removals. N patches plus N scrubs give O(N²). Measured directly, 64,000 `output_offset` calls on a plan of 64,000 patches take 1,123 ms in release.
- **WebP:** `overlap` runs `targets.iter().any(..)` per chunk. `flags_after` does the same per chunk of each flagged kind, which the XMP shape exercises.
- **PNG:** already uses a `HashSet<(usize, usize)>` of target ranges (`src/write/png.rs:459`).

**`output_offset` (finding #5), reproduced:**

| Plan | `validate` | `output_offset` |
|---|---|---|
| 10-byte input, `patch(100, [1,2,3,4])` | `OutsideInput { start: 100, len: 10 }` | `(10, 0)` = `Some(0)`, `(10, 5)` = `Some(5)` |
| overlapping patches `patch(0, [1,2])`, `patch(1, [3])` | `PatchesOverlap` | `(4, 3)` = `Some(3)` |
| `remove(2..6)` plus `patch(3, [9])` | `PatchInsideRemoval` | `(8, 7)` = `Some(3)` |
| inverted `remove(5..2)` | `InvertedRange` | `None`, the only correct case |

In-crate, `finish` runs `apply` (which validates) before mapping, so no strip output is wrong today. The defect is in the public API only.

**Caps:** `MAX_INVENTORY_ITEMS` and `MAX_WEBP_CHUNKS` are both 65,536, and a TIFF IFD holds at most 65,535 entries. So 64,000 is near the largest input either path accepts, and today's worst case is about 2 s in release (28 s in debug).

## Design

1. **One validation, one map.**
   - `plan.rs` gets a crate-private `OffsetMap`, built from the merged removals of a checked plan:
     - the sorted, disjoint removal ranges;
     - a prefix sum of the bytes removed before each one.
   - `OffsetMap::map(offset)`:
     - returns `None` when `offset` lies inside a removal or past the input;
     - otherwise returns `offset` less the bytes removed before it;
     - finds the removal with a binary search (`partition_point`), so each lookup is O(log R).
   - `OffsetMap::removals()` returns the merged ranges.
   - A crate-private `EditPlan::apply_mapped(&self, input) -> Result<(Vec<u8>, OffsetMap), PlanError>` runs `checked` once and returns the output and the map.
2. **`finish` uses it.**
   - `finish` (`src/write/mod.rs`) calls `apply_mapped` once.
   - It maps every patch and scrub offset through the returned map.
   - It passes `map.removals()` to `verify_png` and `verify_webp` instead of calling `merged_removals` again.
   - After this change, `finish` calls none of `output_offset`, `merged_removals` or `validate`.
   - Records keep their current semantics. A record whose offset maps to `None` is dropped, as today's `filter_map` drops it. That cannot happen for a valid plan, because `checked` rejects a patch inside a removal.
3. **`output_offset` keeps its signature and documented contract, now true.**
   - It returns `None` when `offset > input_len`, and when `checked(input_len)` fails.
   - Otherwise it builds the map and returns `map(offset)`.
   - One call stays O(E log E) in the plan's edits. That is fine for a single public call. A batch API is a non-goal.
4. **WebP target set.**
   - `webp::plan` builds `HashSet<(usize, usize)>` of the target ranges once, after `exif_chunks` and the sort, the same form as PNG's.
   - It passes the set to `overlap` and `flags_after` in place of `&[Target]`.
   - Both then cost O(chunks).
5. **No output change.**
   - Output bytes, refusals, and every removal, patch, entry and scrub record are identical before and after, for every input.
   - The digest test (AC4), blessed from the pre-change code in the red commit, is the evidence.

No DEC: this fixes the documented `output_offset` contract and changes no format rule. DEC-013 part 1 (the plan's semantics) and part 7 (the self-check always runs) are unchanged.

## Inputs

- `src/write/plan.rs`: `merged_removals`, `sorted_patches`, `checked`, `output_offset`, `apply`, `removed_in`, `merge_ranges`.
- `src/write/mod.rs`: `finish` (line 445 onward).
- `src/write/webp.rs`: `plan`, `flags_after` (337), `overlap` (380).
- `src/write/png.rs`: around line 450, the `HashSet` pattern to copy.
- `src/write/verify.rs`: the `verify_png` (257) and `verify_webp` (435) signatures, which take `&[Range<usize>]`.
- `src/write/exif_tests.rs:1657`: `bulk_entry_deletion_is_linear`, the wall-clock test pattern to follow.
- `fuzz/seeds/rewrite_{jpeg,tiff,png,webp}/`: 1,101, 203, 436 and 594 seeds. In each, the first byte is the fuzz policy selector.
- The probe crate `/private/tmp/claude-501/spec044-design/probe/` (`src/f3.rs`, `src/f5.rs`). Copy it, and do not edit it in place.

## Outputs

- **`src/write/plan.rs`:**
  - `pub(crate) struct OffsetMap` with `map` and `removals`;
  - `pub(crate) fn apply_mapped`;
  - `output_offset` validates fully;
  - new unit tests (Failing Tests).
- **`src/write/mod.rs`:** `finish` uses `apply_mapped` and the map; nothing else changes.
- **`src/write/webp.rs`:** one target-range set, used by `overlap` and `flags_after`.
- **`tests/strip_scaling.rs`** (new): the three 64,000 shapes.
- **`tests/strip_digests.rs`** (new) and **`tests/golden/strip-digests.txt`** (new): the no-change guard.
- **`CHANGELOG.md` `[Unreleased]`:**
  - under `### Fixed`, the `output_offset` contract;
  - under `### Changed`, linear strip bookkeeping for many TIFF entries and WebP chunks, with the before and after numbers.
- No new public item, flag, dependency or `unsafe`.

## Acceptance Criteria

- [ ] **AC1. The `output_offset` contract.** For one plan per rejected case, `output_offset(len, o)` is `None` for every `o` in `0..=len + 1`. The five cases:
  - `InvertedRange`;
  - `OutsideInput` from a removal;
  - `OutsideInput` from a patch;
  - `PatchInsideRemoval`;
  - `PatchesOverlap`.

  Shown red first: the three patch cases return `Some` today.
- [ ] **AC2. The map agrees with the definition.**
  - Over a deterministic enumeration of small valid plans, `output_offset(len, o)` equals the naive answer for every `o` in `0..=len + 1`. The enumeration: input length 12, up to three removals and two patches, every start and length, valid plans only. The naive answer is `None` inside a removal or past the input, otherwise `o` less the removed bytes below `o`.
  - `apply_mapped` returns the same bytes as `apply`, and its map gives the same answers as `output_offset`.
  - The output-offset half passes before and after; it is a guard.
- [ ] **AC3. Linear strip.** `tests/strip_scaling.rs` strips the three 64,000 shapes from Design measurements:
  - TIFF out-of-line Artist under `AllPii`;
  - WebP `LIST` under `Gps`;
  - WebP `XMP ` under `All`.

  Each must finish in under 4 s in the test (debug) build, as `bulk_entry_deletion_is_linear` does. Each also asserts the output length and the record counts (TIFF 64,001 patches and 64,000 scrubs; WebP 64,000 removals) and that the scrub offsets are strictly increasing. Shown red first: 28 s, 10 s and 21 s today.

  In release, measured with the copied probe before and after: for each of the three shapes, the median 4N/N over at least five paired runs is at most 1.2× the median 4N/N of the untouched TIFF inline shape in the same runs (the linear reference), and at most 6. PNG and JPEG are no slower than before: within 1.2× of the "before" figure, or ±2 ms where the figure is under 10 ms. Record the table in the handback.

  *Amended at ship (2026-12-03, claude-opus-5-5, HANDOFF-112 punch item 1):* the design said "4N/N is at most 5", taken from one run. Over 7 paired runs on the verifier's host, the medians were TIFF out-of-line 4.63, WebP `LIST` 5.25 and WebP `XMP ` 4.48, against 5.07 for the untouched TIFF inline path. A fixed 5 fails a linear shape on run-to-run noise, so the bound is now relative to a linear reference measured in the same runs. All three shapes meet it (the largest is 5.25 / 5.07 = 1.04×), and before the change they were 15.2 to 15.7.
- [ ] **AC4. No output change.**
  - `tests/strip_digests.rs` strips every seed of the four `rewrite_*` corpora, with the first (policy) byte dropped, under each of the five presets.
  - For each corpus × preset it folds `format!("{name}\0{result:?}\n")`, in sorted seed-name order, into a 64-bit FNV-1a digest. The fold covers `Ok` bytes and records, and every refusal.
  - It compares the 20 digests and the Ok/Err counts with `tests/golden/strip-digests.txt`.
  - The file is written by the test itself when `DIAMOND_EXIF_BLESS_STRIP_DIGESTS=1`, once, in the red commit, from the unchanged writer. It must not be re-blessed after.
  - A red-proof runs the comparison on a copy of the golden text with one digest changed and expects a mismatch naming that corpus and preset.
- [ ] **AC5. One validation.**
  - `finish` validates the plan once: it calls `apply_mapped` and none of `output_offset`, `merged_removals` or `validate`.
  - `webp::plan`'s `overlap` and `flags_after` take the target-range set.
  - Checked by reading the diff; AC3 is the behavioural evidence.
- [ ] **AC6. Changelog.** The `[Unreleased]` entries in Outputs, with the measured numbers.
- [ ] **AC7. Gates.**
  - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (no skips);
  - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
  - clippy on latest stable;
  - a 60 s smoke of `rewrite_tiff`, `rewrite_webp`, `rewrite_png` and `rewrite_jpeg` (`just fuzz-smoke <target>`), all clean.

## Failing Tests

Written first, red before the change (AC2's output-offset half, and AC4, are guards that pass at red by design).

- **`src/write/plan.rs` (unit):**
  - `output_offset_is_none_for_every_plan_validate_rejects`: AC1. Red: the three patch cases.
  - `output_offset_agrees_with_the_naive_definition`: AC2. A guard, green at red.
  - `apply_mapped_matches_apply_and_output_offset`: AC2. Added in the green commit, because `apply_mapped` does not exist at red.
- **`tests/strip_scaling.rs`:**
  - `tiff_out_of_line_entries_strip_in_linear_time`: AC3. Red: about 28 s.
  - `webp_list_chunks_strip_in_linear_time`: AC3. Red: about 10 s.
  - `webp_xmp_chunks_strip_in_linear_time`: AC3. Red: about 21 s.
- **`tests/strip_digests.rs`:**
  - `strip_output_and_records_match_the_golden_digests`: AC4. Blessed and green at red; it must stay green.
  - `red_proof_a_changed_digest_is_reported`: AC4.

## Non-Goals

- A public batch offset-mapping API, or making `OffsetMap` public.
- The JPEG planner. It is linear under its segment cap: ×2.6 for 2,000 to 4,000.
- Changing any cap, refusal, record or output byte.
- PNG and WebP verify memory (SPEC-045), and preview parity (SPEC-046).
- Removing the `filter_map` that drops an unmappable record. It is unreachable for a valid plan; leave it.

## Notes for the Implementer

- Keep the five-lint deny set: checked arithmetic, no indexing, no panics in `src/`.
  - `OffsetMap::map` uses `partition_point` and `get`.
  - Build the prefix sum with `checked_add`. A plan whose removals overflow `usize` cannot be checked anyway.
- `checked` already sorts the patches and merges the removals. Build the map from its removals; do not re-merge.
- The bless mode writes `tests/golden/strip-digests.txt` and then fails, so a blessed run is never mistaken for a pass. Commit the blessed file in the red commit, from the unchanged writer. Never re-bless in the green commit. If a digest changes, that is a finding to report, not a file to refresh.
- The scaling tests build their inputs in code, as the probe does. Copy the shape builders from `probe/src/f3.rs`. Do not commit 1 MB fixtures.
- Run the scaling tests at red in the background: about 60 s in total.
- Release figures: copy the probe to your scratch directory and point its path dependency at your checkout. Run it at the red commit and at the green commit.


## Reflection

1. **What would I do differently next time?**
   — State a scaling bound as a median over several runs and relative to a linear path measured in the same runs,
   not as a fixed ratio from one run. AC3's "4N/N at most 5" came from the design's single measurements; the
   verifier's 7-run medians put the linear WebP `LIST` shape at 5.25 beside an untouched linear path at 5.07, and the
   CHANGELOG had copied single-run ratios. The same lesson applies to any number a CHANGELOG states: quote what was
   measured repeatedly, or only the times.

2. **Does any template, constraint, or decision need updating?**
   — No AGENTS.md change now. The design named its guard set (the blessed digest, the offset-map enumeration, three
   wall-clock tests) and the verifier judged against a fixed list, as signal
   `text-guards-over-config-invite-open-ended-mutant-rounds` suggests; verify found no code defect in one round. AC3 is
   amended in place (see the note under AC3). The punch list (three L, documentation and AC wording) was fixed by the
   orchestrator at jysf's direction, without a builder round or a re-verify: AC3's bound restated, the CHANGELOG ratios
   replaced by the 7-run medians, and the `output_offset` slowdown stated plainly.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. A public batch offset API stays a non-goal; if a library caller needs to map many offsets, a
   public `OffsetMap` would be the way (the CHANGELOG now says one-at-a-time calls are quadratic). STAGE-016 continues
   with SPEC-045, which depends on this spec.

4. **Where was the worst defect caught?**
   — verify

   *(All findings were L and in wording: AC3's single-run bound and the CHANGELOG's ratios and O-notation. No wrong
   output, record or panic; the digest over 2,334 seeds × 5 presets is unchanged from the pre-change writer.)*

5. **What can a user do now that they couldn't before?**
   — Before, stripping a TIFF with 64,000 out-of-line entries took 2,152 ms and a WebP with 64,000 LIST or XMP chunks
   767 or 1,290 ms, each growing about 15× for 4× the records, and `output_offset` returned an offset for three kinds of
   invalid plan; now they take 25, 9.8 and 7.6 ms (release), growing about 4.5–5.3× like an untouched linear path,
   with output and records unchanged, and `output_offset` returns `None` for every plan `validate` rejects.
