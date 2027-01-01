---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-092
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: L          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, punch-list, punch-list, punch-list, approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-022
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-6  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-sonnet-5-6               # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-023, DEC-013]                    # [DEC-NNN, DEC-MMM]
  constraints: [oracle-must-be-shown-red]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-039, SPEC-022, SPEC-021, SPEC-093]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-022's <capability>". Optional; null is acceptable.
value_link: "shows JPEG, TIFF and DNG strip agree with ExifTool's own writer, the evidence the M1 matrix cites for those cells"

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
  tokens_estimate: 500000
  sessions:
    - cycle: build
      handoff: HANDOFF-256
      agent: claude-sonnet-5-6
      interface: other
      basis: agent-result
      tokens_total: 316712
      estimated_usd: null
      duration_minutes: 19
      recorded_at: 2027-01-01
      notes: "From the final task-notification usage: 316,712 subagent tokens, 1,105,552 ms (18.4 min, rounded up to 19)."
    - cycle: verify
      handoff: HANDOFF-257
      agent: claude-opus-5-6
      interface: other
      basis: agent-result
      tokens_total: 239048
      estimated_usd: null
      duration_minutes: 12
      recorded_at: 2027-01-01
      notes: "From the final task-notification usage: 239,048 subagent tokens, 663,603 ms (11.1 min, rounded up to 12)."
    - cycle: verify
      handoff: HANDOFF-258
      agent: claude-opus-5-6
      interface: other
      basis: agent-result
      tokens_total: 210342
      estimated_usd: null
      duration_minutes: 10
      recorded_at: 2027-01-01
      notes: "From the final task-notification usage: 210,342 subagent tokens, 552,746 ms (9.2 min, rounded up to 10)."
    - cycle: verify
      handoff: HANDOFF-259
      agent: claude-opus-5-6
      interface: other
      basis: agent-result
      tokens_total: 197654
      estimated_usd: null
      duration_minutes: 35
      recorded_at: 2027-01-01
      notes: "From the final task-notification usage: 197,654 subagent tokens, 2,044,679 ms (34.1 min, rounded up to 35)."
    - cycle: verify
      handoff: HANDOFF-260
      agent: claude-opus-5-6
      interface: other
      basis: agent-result
      tokens_total: 205975
      estimated_usd: null
      duration_minutes: 27
      recorded_at: 2027-01-01
      notes: "From the final task-notification usage: 205,975 subagent tokens, 1,609,096 ms (26.8 min, rounded up to 27)."
    - cycle: verify
      handoff: HANDOFF-261
      agent: claude-opus-5-6
      interface: other
      basis: agent-result
      tokens_total: 199074
      estimated_usd: null
      duration_minutes: 9
      recorded_at: 2027-01-01
      notes: "From the final task-notification usage: 199,074 subagent tokens, 481,644 ms (8.0 min, rounded up to 9)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-6
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2027-01-01
      notes: "Main-loop ship; counted in STAGE-022's orchestration cost."
  totals:
    tokens_total: 1368805
    estimated_usd: 0.00
    session_count: 7
shipped_at: 2027-01-01
---

# SPEC-092: JPEG, TIFF and DNG write differential against `exiftool -all=` and `-gps:all=`

## Context

PNG and WebP strip are compared with ExifTool's own writer (SPEC-039, DEC-023). JPEG, TIFF and DNG are compared only with tables typed from our own decisions, which cannot find a mistake the decisions share. SPEC-093's matrix will cite this spec as the evidence for its JPEG and TIFF strip cells.

**Measured at design (2027-01-01, ExifTool 13.55, 139 fixtures, 278 pairs).** The frame's measurement (218 pairs) had two blind spots, both fixed here. It dropped ExifTool's `File` group, where a JPEG comment is printed, so a comment left behind could not show. And it compared offsets as numbers, so a moved strip looked like a difference and a damaged one like a moved one. With the bytes behind each offset compared instead, the frame's class 4 is gone: every strip, tile, preview and thumbnail both tools keep is byte-identical.

| Outcome | JPEG (90 fixtures) | TIFF and DNG (49) | Total |
|---|---|---|---|
| Same reading | 101 | 35 | 136 |
| Neither output can be read | 1 | 0 | 1 |
| Different reading | 39 | 37 | 76 |
| Only ExifTool refuses | 16 | 7 | 23 |
| Only we refuse | 14 | 17 | 31 |
| Both refuse | 9 | 2 | 11 |

Every differing line of the 76 pairs falls in one of five classes, W1 to W5 (DEC-023, amendment of 2027-01-01). None is a fault in the library. ExifTool exited 0 exactly when it wrote a file in all 278 runs.

## Goal

For JPEG, TIFF and DNG, compare ExifTool's reading of our `Everything` and `Gps` outputs with its reading of what `exiftool -all=` and `-gps:all=` write, over committed records that replay without ExifTool. Every difference is pinned per fixture and belongs to a stated class; an unpinned difference and a stale pin both fail.

## Inputs

- **Files to read:** `decisions/DEC-023-*.md`, rules 1, 4, 5 and the amendment of 2027-01-01 (the rules this builds); `tests/strip_png_webp_oracle.rs` (the differential, its pins and its red proofs) and `tests/support/i3_records.rs` (records, digest, write runner); `tests/support/listing_read.rs`; `examples/oracle_record.rs`.
- **Fixture builders:** `tests/support/{strip_shapes,oracle_jpeg,exif_records,exif_layout,tiff_shapes,oracle_tiff,passthrough_shapes}.rs`.

## Outputs

### `tests/support/exiftool_write.rs` (new): the shared write runner

Move out of `i3_records.rs`, unchanged: `WRITE_OPS`, `fnv1a64`, `output_line`, `fresh_path`, `WriteResult`, `classify_write`, `exiftool_write`. `i3_records.rs` re-exports them, so its users keep their paths. There stays one copy of the exit-code rule. No PNG or WebP record changes by a byte.

### `tests/support/write_shapes.rs` (new): the fixtures

`fixtures() -> Vec<Fixture { name, ext, bytes }>`, 139 in this order, names prefixed by source:

| Prefix | Source | Count | `ext` |
|---|---|---|---|
| `jshape-` | `strip_shapes::all()` | 29 | `jpg` |
| `joracle-` | `oracle_jpeg::fixtures()` | 48 | `jpg` |
| `jexif-` | `exif_records::exif_fixtures()` through `jpeg_of(&l, false)` | 12 | `jpg` |
| `jpass-jpeg` | `passthrough_shapes` | 1 | `jpg` |
| `tshape-` | `tiff_shapes::all()` | 16 | `dng` for `dng-`, `dngidentity-`, `stripped-`, else `tif` |
| `toracle-` | `oracle_tiff::fixtures()` | 16 | `tif` |
| `texif-` | the first blob of each `exif_fixtures()` entry, as a bare TIFF | 12 | `tif` |
| `tpass-tiff` | `passthrough_shapes` | 1 | `tif` |
| `textra-` | `tiff_shapes::page_and_jpeg` and `jumbf`, both byte orders | 4 | `tif` |

### `tests/support/write_records.rs` (new): records, comparator, pins

- **Record**, one per fixture, in `tests/oracle-fixtures/exiftool-write/<fixture>.txt`. Header: `# command`, `# writes`, `# exiftool-version`, `# fixture`. Sections in order: `## input`; `## everything` and `## gps` (absent when we refuse), each with its `# output: <len> <fnv1a64>`; `## exiftool:all` and `## exiftool:gps:all` (or one `# refused: <first Error: line>`). Machine paths never reach a record.
- **Lines kept:** every line of `-a -u -G1 -s -t -n` except the `System` group and `ExifTool:ExifToolVersion`. The `File` group, warnings and errors stay.
- **Payload lines.** The value of an offset tag is replaced, when the record is written, by what it points at. For each of `StripOffsets`/`StripByteCounts`, `TileOffsets`/`TileByteCounts`, `ThumbnailOffset`/`ThumbnailLength`, `PreviewImageStart`/`PreviewImageLength`, `JpgFromRawStart`/`JpgFromRawLength`, `OtherImageStart`/`OtherImageLength` and `MPImageStart`/`MPImageLength`, in one group, the k-th offset line goes with the k-th length line, and the value becomes `payload <len>:<fnv1a64>` per range, joined by spaces. A range outside the file is `outside <offset>+<len>`. Offsets with no matching length line, or a different number of values, give `unpaired <original value>`.
- **Read check.** Every section ExifTool wrote lines for passes `listing_read::check_listing` with the fixture's type, except four pinned in `READ_FAILS`, where the strip leaves no readable JPEG (`File format error`): `joracle-jpeg-exif-then-com-at-eof`, `joracle-jpeg-exif-last-segment-at-eof` and `joracle-jpeg-stray-bytes` under `everything`, and `joracle-jpeg-stray-bytes` under `exiftool:all`. A pinned failure that stops occurring fails.
- **Comparator.** For a pair, the multisets of whole lines `(group, tag, value)`. Results: `Same`, `BothUnread` (both sections are pinned read failures; never counted as `Same`), `BothRefuse`, or a finding.
- **Pins.** `DIFFERENCES`: pair, fixtures, the exact lines only we have and only ExifTool has. `OUTCOMES`: fixture, pair, who refuses, and the `Error:` line or our `StripError` variant with its reason.
- **Classes.** `class_of(line, side, pair, family) -> Option<Class>` implements the W1 to W5 conditions of the DEC and nothing wider.

### `tests/strip_write_oracle.rs` (new)

See Failing Tests.

### The rest

- **`examples/oracle_record.rs`** writes the 139 records, in parallel with a bounded number of threads as `record_all` does. `just oracle-record` changes no other record.
- **`README.md`**: a row in the parity table (139 fixtures, both ops, every difference pinned). **`CHANGELOG.md`**: one entry under `[Unreleased]`, `### Added`.
- No change to `src/`, `fuzz/` or `Cargo.toml`: the 24 h fuzz evidence is for that code.

## Acceptance Criteria

- [x] AC1: 139 records are committed; replay needs no ExifTool and recomputes `strip`; a changed output byte fails on the digest.
- [x] AC2: with ExifTool 13.55, a live re-record gives the committed text byte for byte; with `DIAMOND_EXIF_REQUIRE_ORACLE=1` a missing ExifTool fails.
- [x] AC3: the outcome counts per family and in total are exactly the table in Context, asserted.
- [x] AC4: every differing line has a class, every fixture's differences equal its pin, and the numbers of pairs per class are W1 36, W2 37, W3 9, W4 2, W5 2, asserted. An unpinned difference, a stale pin and a line of no class fail.
- [x] AC5: outside W4, each line only one side has is also in the input's reading. Neither tool is credited with a line it made up.
- [x] AC6: each rule is shown red (below).
- [x] AC7: the PNG and WebP records and tests are unchanged in result, and no second copy of the exit-code rule exists.

## Failing Tests

Write these first and commit them red. In `tests/strip_write_oracle.rs`:

- `the_fixture_set_is_the_designed_one`: 139 unique names, the counts per prefix, 90 and 49 per family.
- `every_fixture_has_a_record_with_the_expected_sections`; no record without a fixture.
- `records_replay_and_bind_to_todays_output_bytes`.
- `records_reproduce_live` (live).
- `every_section_was_read_except_the_pinned_failures`.
- `ours_and_exiftools_writer_agree_except_the_pinned_differences` (replay, then live): AC3, AC4, AC5.
- `payload_lines_follow_the_bytes_not_the_offset`: a pure test of the substitution: the same bytes at another offset give the same value; one changed byte gives another; a range past the end, a missing length line and unequal counts give their own forms; two pairs in one group are matched in order.
- Red proofs, each on an in-memory edit of a committed record, after a control that passes:
  1. `red_when_a_comment_is_left_in`: `File:Comment` put back into `everything` of `jshape-comment-only`. This is the frame's blind spot.
  2. `red_when_a_strip_payload_changes`: one digest digit in `gps` of a `tshape-` fixture.
  3. `red_when_a_gps_tag_is_left_in`, for a JPEG and for a TIFF.
  4. `red_on_a_stale_pin`: the JFIF lines removed from a W1 fixture's `everything`.
  5. `red_when_a_kept_exif_tag_is_not_on_the_w3_list`: `ExifIFD:SerialNumber` added to a W3 fixture's `everything` and to its pin, so only the class rule can catch it.
  6. `red_when_a_line_is_in_neither_the_pin_nor_the_input`: the same with a made-up `JFIF` line, so only AC5 can catch it.
  7. `red_when_an_unread_output_is_not_pinned`, and `red_when_a_pinned_read_failure_reads`.
  8. `red_when_an_output_digest_differs`.

## Non-Goals

- A per-category judge for these formats (DEC-023's Layer A): `strip_oracle.rs` and `strip_tiff_oracle.rs` are that layer.
- Changing what the strip removes, or anything in `src/`.
- ICC, C2PA and thumbnail cells under the other three presets: SPEC-093.
- BigTIFF, and files from real cameras.

## Notes for the Implementer

- **If a count differs from the table, stop and report it.** Do not change a count, a class or a pin to fit. Generate the pins from the records, then check them against the classes.
- `-m` is never passed. The four `[minor] Maker notes could not be parsed` refusals are real outcomes.
- ExifTool's `-n` output is not always UTF-8: use `tools::decode_lossless`.
- The offset values in a JPEG's Exif are printed by ExifTool as file offsets, so the same substitution works for both families.
- Two `Composite` and `ExifIFD` lines can depend on each other (`ExposureTime` gives `ShutterSpeed`). Both are on the W3 list.

## Changed at build / verify

- **Build (HANDOFF-256, Sonnet):** `b25d34f6` runner moved, `d2c488b4` red, `c02dea1b` green, `424e90e7` docs, `0d8583dd` and `3423d712` red tests for rules that had none. Every count matched the design.
- **Verify 1 (HANDOFF-257, Opus): punch list at `ce602b46`.** The orchestrator fixed all five:
  1. *(Medium)* Where ExifTool refuses to write, nothing looked at our output (23 pairs, and the unreadable one). Our output is now also judged on its own against the input, in every pair (`check_alone`; DEC-023 amendment).
  2. W1 took any `JFIF` tag, a thumbnail included. It is now a closed list of four.
  3. The amendment now says that W2 covers a bare `SubIFD`.
  4. A red test for a line that is there twice.
  5. The amendment lists what the differential cannot see, and what covers it.
- **Verify 2 (HANDOFF-258, Opus): punch list at `a5606a85`.** The orchestrator fixed all four:
  1. *(Medium)* `check_alone` dropped warnings, and a segment ExifTool cannot read shows only as one. Warnings are now judged too, and skipped bytes may not exceed the input's.
  2. *(Medium)* The amendment did not say that metadata inside a TIFF or DNG preview JPEG goes unseen. It does now, and the open question `preview-outside-ifd1-not-thumbnail` records that `Everything` keeps it.
  3. The closed list for `Everything` has a table test.
  4. The amendment names `tests/strip_tiff.rs` for TIFF and DNG.
- **Verify 3 (HANDOFF-259, Opus): punch list at `1f88bdf8`.** The orchestrator fixed both:
  1. *(Medium)* ExifTool stops reading 8 `Everything` and 7 `Gps` outputs early, so metadata after that point changed no line. These outputs are now judged by their bytes (`check_bytes`). `joracle-jpeg-truncated-mid-app1` pins the library fault below; its fix must change that pin.
  2. Two conditions of the warning rules had no red test.
- **Verify 4 (HANDOFF-260, Opus): punch list at `0cdcb62c`.** The orchestrator fixed all three:
  1. *(Medium)* `File:ExifByteOrder` was allowed in a JPEG, where it can be all ExifTool prints of a whole Exif segment. It is now allowed only in a TIFF.
  2. The red test for `check_bytes` only added bytes. It now also removes one and changes one.
  3. The amendment says that a damaged segment before the scan can be silent, and that the byte tests use their own fixtures.
- **Verify 5 (HANDOFF-261, Opus): approved at `f5ec6c66`,** no findings.
- **Found in the library, not fixed here:** a JPEG cut inside a metadata segment strips to `Ok` with every byte kept (`src/write/jpeg.rs`, `refuse_untrusted_walk` passes over `Error::Truncated`). It predates this spec and needs its own: open question `jpeg-cut-inside-a-segment-strips-unchanged`.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — At design, ask what each pair is judged by when ExifTool gives no reading to compare with, or a partial one. 24 pairs had no judge at all, and four of the five verifies were spent closing that one hole piece by piece.

2. **Does any template, constraint, or decision need updating?**
   — DEC-023 is amended, accepted when this merges. Two open questions carry the library findings: `jpeg-cut-inside-a-segment-strips-unchanged` (new) and `preview-outside-ifd1-not-thumbnail` (extended).

3. **Is there a follow-up spec I should write now before I forget?**
   — Yes: refuse a JPEG cut inside a segment. Whether it comes before 0.2.0 is for jysf, because a change under `src/` needs a new 24 h fuzz run.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — verify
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
   — none: tests and records only. A maintainer can now cite 278 comparisons with ExifTool's own writer for JPEG, TIFF and DNG strip, where before there were none.
