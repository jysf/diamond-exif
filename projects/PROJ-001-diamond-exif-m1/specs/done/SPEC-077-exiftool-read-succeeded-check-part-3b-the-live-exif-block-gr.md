---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-077
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-021
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: []                    # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-074, SPEC-076]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-021's <capability>". Optional; null is acceptable.
value_link: "Infrastructure enabling STAGE-021's release gates: the live exif-block grid and policy tests cannot pass on a file ExifTool did not read."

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
  tokens_estimate: 400000
  sessions:
    - cycle: build
      handoff: HANDOFF-218
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 135213
      estimated_usd: null
      duration_minutes: 22
      recorded_at: 2026-12-20
      notes: "From the final task-notification usage: 135,213 subagent tokens, 1,310,105 ms (21.8 min, rounded up to 22)."
    - cycle: verify
      handoff: HANDOFF-219
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 137695
      estimated_usd: null
      duration_minutes: 21
      recorded_at: 2026-12-20
      notes: "From the final task-notification usage: 137,695 subagent tokens, 1,210,241 ms (20.2 min, rounded up to 21)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-20
      notes: "Main-loop, not separately metered (design, its 6568-reading measurement and ship are counted in STAGE-021's orchestration cost at its close)."
  totals:
    tokens_total: 272908
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-20
---

# SPEC-077: ExifTool read-succeeded check, part 3b: the live exif-block grid and policy tests

## Context

This is part 3b of STAGE-021's ExifTool read-succeeded work (jysf split part
3 into 3a–3e on 2026-12-20). SPEC-074 (2c) checked the exif-block judge's
committed records and its `read_live`. 3b takes the two live-only exif-block
tests, which keep no records:
- `tests/exif_block_live.rs`: the same-order and cross-order grids. Each
  batch is one shape's source (`<n>_src.tif`, unless the source is never
  run) and its two placed files (`<n>_b8.tif`, `<n>_b1000.tif`), read with
  `exif_block_judge::read_block_text` (`:174`);
- `tests/exif_block_policy_live.rs`: `run()` (`:216`), with one batch per
  policy shape (its source and ten placed files, 5 presets × 2 orders),
  called by five tests; and the malformed copies (`:552`).

`read_block_text`'s selectors (`-a -G1 -s -n -H -u -ec -Warning
-ExifIFD:All -GPS:All -InteropIFD:All`) print no file type and no `Error`.
`judge` requires `got == want`, so an unread source and an unread placed
file agree. The grid includes the two `no-ifd0` sources, which ExifTool
cannot read (SPEC-074).

## Measured at design (ExifTool 13.55, 2026-12-20)

- **The method.** A scratch copy ran `exiftool -T -FileName
  -FileTypeExtension -Error` over each batch's files, beside its
  `read_block_text` run, in every test of both files.
- **6568 readings**:
  - the same-order grid and the cross-order grid, 2926 files each;
  - the five policy runs, 132 files each (12 shapes × 11 files);
  - the 56 malformed copies.
- **Every reading is the type `expected_type` gives, with no error, except
  the two `no-ifd0` sources in each grid run.** Those give `-` / `File
  format error`, exactly SPEC-074's `EXIF_BLOCK_READ_FAILS` rows.
  - The `dng/le` and `dng/be` sources read as `dng` (in both grids and all
    five policy runs); every placed file and malformed copy reads as `tif`.
- So **SPEC-074's rule and table apply unchanged**: no new row.

## The rule

1. **One evidence run per batch.** Each batch of files that
   `read_block_text` reads also goes through
   `exif_block_records::evidence_run` (one `exiftool -T -FileName
   -FileTypeExtension -Error` run over the same paths, before they are
   removed). Rows are matched to files by `FileName`; a file with no row
   fails.
2. **The section of a file** is `source` for `<n>_src.tif`, and its file
   suffix for the rest (for example `b8`, `same_minimal`). The expected type
   is `exif_block_records::expected_type(shape, section)`: `dng` for a
   `dng/` source, `tif` for everything else.
3. **The check** is `exif_block_records::check_reading` against
   `EXIF_BLOCK_READ_FAILS`, for every file, before the batch is judged. Its
   messages start `exif_block_read:` and name the shape and section.
4. **Put the per-batch work in one shared helper** in
   `exif_block_records.rs` (for example
   `check_live_batch(shape, files: &[(section, path)])`), used by all three
   call sites, so a red test can drive it directly. Both live files gain
   `#[path = "support/exif_block_records.rs"] mod exif_block_records;` (its
   dependencies are already included).
5. **The table rows are used exactly.** Each grid run counts the files that
   pass only through an `EXIF_BLOCK_READ_FAILS` row, and requires that set
   to be exactly `{no-ifd0/le source, no-ifd0/be source}`. The policy runs
   and the malformed copies require it to be empty.

## Decided at design (2026-12-20)

- **Split part 3 into 3a–3e, all now**, as jysf chose.
- **Reuse SPEC-074's rule and table.** The measurement found no reading
  outside them.
- **One extra run per batch**, not extra selectors: adding
  `-FileTypeExtension -Error` to `read_block_text`'s selectors would add
  `[File]` lines to every listing the judge compares (SPEC-074's reasoning).
  The added runs number 976 per grid test, 12 per policy run and one per
  malformed batch.

## Goal

Neither live exif-block test can judge a reading ExifTool did not make as
its expected type with no error, unless it is one of the two pinned
`no-ifd0` sources. This is shown red.

## Non-Goals

- Parts 3c–3e, including `exif_block_sweep_live` and
  `exif_block_order_sweep_live`.
- Changing `judge`, `read_block_text`, the selectors, any shape, omission
  or pin, or `EXIF_BLOCK_READ_FAILS`.

## Inputs

- `tests/support/exif_block_records.rs`: `evidence_run` (`:809`),
  `expected_type` (`:477`), `check_reading` (`:527`),
  `EXIF_BLOCK_READ_FAILS` (`:459`).
- `tests/exif_block_live.rs` (`live`, `:92-262`) and
  `tests/exif_block_policy_live.rs` (`run`, `:216-320`, and the malformed
  copies, `:520-560`).
- `tests/exif_block_oracle.rs` around `read_live_checked` (SPEC-074), for
  the style of the live red tests.

## Outputs

- **`exif_block_records.rs`:** the shared batch helper.
- **The two live files:** the wiring, the exactness counts and the red
  tests.
- `CHANGELOG.md` (Unreleased, test-only), and the STAGE-021 backlog line.
- **No record changes.**

## Acceptance Criteria

- [x] **AC1, every batch is checked:** a grep shows that each of the three
  `read_block_text` call sites in the two files goes through the batch
  helper before the listing is judged. List them in the handback.
- [x] **AC2, the table is used exactly:** each grid run's table-passed set
  is exactly the two `no-ifd0` sources; each policy run's and the malformed
  batch's is empty.
- [x] **AC3, red, through the helper:**
  - a batch whose source is plain text named `.tif` fails, naming the
    shape, `source` and `txt`;
  - a placed file of 256 fixed pseudo-random bytes fails, naming its
    section;
  - a `dng/le` source given as a plain TIFF (`tif`) fails;
  - a batch with a file missing from the evidence rows fails;
  - the `no-ifd0/le` source passes (control, green throughout).

  These tests skip loudly without ExifTool and fail under
  `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
- [x] **AC4, nothing else moves:** the grid and policy counts (shapes,
  compared, with-entries, converted, judged) and every judge result are
  unchanged.
- [x] **AC5, gates:**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` passes **on
    the final commit**, with 0 failed and 0 SKIP;
  - `just lint` and `cargo +stable clippy --all-targets -- -D warnings`
    pass;
  - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` pass.

## Failing Tests

In `tests/exif_block_live.rs`:
- `red_live_batch_source_plain_text`,
  `red_live_batch_placed_random_bytes`, `red_live_batch_dng_source_as_tif`
  and `red_live_batch_missing_row` (AC3);
- `live_batch_no_ifd0_source_passes_by_its_row` (AC3 control).

Each red test asserts `exif_block_read:` (or the helper's missing-row
message) and is shown red with only its own check disabled: the type
comparison, the missing-row check, the per-section type rule and the
exemption match. Also show that disabling the helper call at each of the
three call sites makes that test's exactness count (AC2) fail. To disable a
compound condition, wrap all of it: `if false && (a || b)`.

## Notes for the Implementer

- **No new table row.** If any reading outside the two `no-ifd0` sources
  fails, stop and report.
- **Speed.** Report both files' test times before and after.
- **The last gate run is on the commit you hand back.**
- **ExifTool:** run it, never read its source, never pass `-m`, and put an
  alarm on every call.


## Changed at build

- The helper is two functions: `check_batch_evidence` (takes the evidence map, so the missing-row red test can drive it) and `check_live_batch` (runs `evidence_run`, then checks).
- Each run also asserts its files-checked count (2926 per grid run, 132 per policy run, 56 malformed). The design asked only for the exact table-passed set; where that set is empty (the policy and malformed runs), a skipped helper call would pass without the count. Verify ruled it needed.
- Times: `exif_block_live` 11.9 s to 22.0 s; `exif_block_policy_live` 1.05 s to 1.86 s.
- The builder's last full-suite run was on `84f61550`; the hand-back head `5cd9c483` changes only the handback's gate line (checked by the architect). Verify re-ran it on `2cad9159`: 2442 passed, 0 failed, 0 SKIP.

## Changed at ship

- This branch also carries SPEC-076's ship commit (`38804b4a`).
- Verify's note, left as is: the comments "One ExifTool run per shape" (`tests/exif_block_live.rs:162`, `tests/exif_block_policy_live.rs:278`) now sit above code that makes two runs per shape; the SPEC-077 comment at each call says so.
- Verify's note: the grid asserts thresholds, not its exact counts (976, 1952, 1660/1656), so AC4's "unchanged" there rests on unchanged code, identical `--nocapture` output at base and head, and the 2926 files-checked assertion.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Write the count with the exactness rule. The design required the exact table-passed set, which is empty for the policy and malformed runs, so a skipped check would have passed; the builder added the files-checked count.

2. **Does any template, constraint, or decision need updating?**
   — Recorded in `guidance/signals.yaml`: new lesson `an-exactness-check-on-an-empty-set-needs-a-count` (N=1), and a data point on `builder-reruns-the-full-suite-after-its-last-change` (a docs-only commit after the run; not counted).

3. **Is there a follow-up spec I should write now before I forget?**
   — No: 3c, 3d and 3e are in the backlog.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — build
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)*

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — none for library users (test-only). For the project: before, the live exif-block grid and policy tests judged ExifTool listings without checking that ExifTool read the file, so an unread source and an unread placed file agreed; now all 6568 readings are checked, and only the two pinned `no-ifd0` sources pass by a table row.
