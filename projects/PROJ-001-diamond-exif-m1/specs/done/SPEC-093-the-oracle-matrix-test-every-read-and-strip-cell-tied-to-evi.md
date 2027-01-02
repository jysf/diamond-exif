---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-093
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, punch-list, approved]  # every verify outcome, oldest first, appended by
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
  to_agent: claude-sonnet-5-6                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-009, DEC-013, DEC-023]                    # [DEC-NNN, DEC-MMM]
  constraints: [oracle-must-be-shown-red]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-039, SPEC-058, SPEC-059, SPEC-092]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-092]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-022's <capability>". Optional; null is acceptable.
value_link: "the matrix itself: every read and strip cell of design §8 measured by ExifTool, and a missing cell fails"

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
  tokens_estimate: 600000
  sessions:
    - cycle: build
      handoff: HANDOFF-262
      agent: claude-sonnet-5-6
      interface: other
      basis: agent-result
      tokens_total: 332739
      estimated_usd: null
      duration_minutes: 25
      recorded_at: 2027-01-01
      notes: "From the final task-notification usage: 332,739 subagent tokens, 1,449,923 ms (24.2 min, rounded up to 25)."
    - cycle: verify
      handoff: HANDOFF-263
      agent: claude-opus-5-6
      interface: other
      basis: agent-result
      tokens_total: 257484
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2027-01-01
      notes: "From the final task-notification usage: 257,484 subagent tokens, 721,056 ms (12.1 min, rounded up to 13)."
    - cycle: verify
      handoff: HANDOFF-264
      agent: claude-opus-5-6
      interface: other
      basis: agent-result
      tokens_total: 238558
      estimated_usd: null
      duration_minutes: 16
      recorded_at: 2027-01-01
      notes: "From the final task-notification usage: 238,558 subagent tokens, 934,532 ms (15.6 min, rounded up to 16)."
    - cycle: verify
      handoff: HANDOFF-266
      agent: claude-opus-5-6
      interface: other
      basis: agent-result
      tokens_total: 194205
      estimated_usd: null
      duration_minutes: 9
      recorded_at: 2027-01-01
      notes: "From the final task-notification usage: 194,205 subagent tokens, 528,042 ms (8.8 min, rounded up to 9)."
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
    tokens_total: 1022986
    estimated_usd: 0.00
    session_count: 5
shipped_at: 2027-01-01
---

# SPEC-093: The oracle matrix: every read and strip cell measured against ExifTool

## Context

Design §8 asks for a matrix in which a cell without a test fails. jysf limited it to read and strip (2026-12-31, STAGE-022). The evidence we have is spread over ten record families with different fixtures and presets. Counted at design, these strip cells had none: JPEG `gps_and_device` with ICC beside C2PA, TIFF `all` with a thumbnail, and every PNG and WebP cell with a thumbnail. A list of test names would not have shown that, and could not show that a named test covers its cell.

**So the matrix measures each cell itself.** One fixture per container and condition carries the same Exif block. ExifTool reads the fixture and our output under each preset, and each reading is judged whole, line by line.

**Measured at design (2027-01-01, ExifTool 13.55, a scratch crate):** 18 fixtures, 108 cells.

| Cells | Count | Outcome |
|---|---|---|
| Read: 6 containers × 3 conditions | 18 | ExifTool reads all 12 probes that the fixture holds |
| Strip: JPEG, PNG, WebP × 3 × 5 presets | 45 | the input's lines less the preset's list, image bytes identical |
| Strip: TIFF, DNG × ICC, thumbnail × 5 | 20 | the same |
| Strip: TIFF, DNG with C2PA × 5 | 10 | refused, `HiddenPointer` (DEC-013: tag 0xCD41 is a carrier the walk does not read) |
| Strip: HEIC × 3 × 5 | 15 | refused, `Unsupported` (HEIC is read-only in M1) |

No output had a line its input lacks, except WebP's `RIFF:WebP_Flags`. None of this is a fault in the library.

## Goal

One test lists every cell as a product of containers, operations and conditions, measures each against ExifTool over committed records that replay without it, and fails for a cell with no measurement.

## Outputs

- **Created:** `tests/support/matrix_shapes.rs` (the fixtures), `tests/support/matrix_records.rs` (records and judges), `tests/oracle_matrix.rs`, and 18 records in `tests/oracle-fixtures/exiftool-matrix/`, named `<container>-<condition>.txt`.
- **Modified:** `examples/oracle_record.rs` (writes them), the evidence table in `README.md`, `CHANGELOG.md`, and design §8 in `docs/exif-core-design.md` (one paragraph: the matrix is `tests/oracle_matrix.rs`; orientation and XMP writes are not in M1). A builder the fixtures need may become `pub` in its support module.
- **Nothing** under `src/` or `fuzz/`, nor `Cargo.toml` or `Cargo.lock`.

### The fixtures

Containers `jpeg`, `tiff`, `dng`, `png`, `webp`, `heic`; conditions `icc`, `c2pa`, `thumb`. All share one little-endian Exif block:

| IFD | Entries |
|---|---|
| IFD0 | Make `MxMake`, Model `MxModel`, Orientation 6, Software `MxSoft`, DateTime `2024:05:06 07:08:09`, Artist `MxArtist`, Copyright `MxRights`, pointers to ExifIFD and GPS |
| ExifIFD | ISO 200, DateTimeOriginal `2024:05:06 07:08:08`, serial number 0xA431 `MxSerial` |
| GPS | latitude ref `N`, latitude 10° 30′ 36″ (10.51), as three rationals with large terms, so that no 4 bytes of it are found elsewhere |
| IFD1, `thumb` only | Compression 6, 0x0201 and 0x0202 to `exif_layout::thumb_jpeg()`, whose bytes follow the block |

- **ICC** is `oracle_png::icc_profile()`, **C2PA** is `c2pa_shapes::store()`, each in the container's own carrier: APP2 and APP11; tags 0x8773 and 0xCD41; `iCCP` and `caBX`; `ICCP` and `C2PA`; `colr` `prof` and the top-level C2PA `uuid` box.
- **TIFF and DNG** add a 2×2, 8-bit, one-strip image to IFD0 (strip bytes 1 2 3 4). DNG adds DNGVersion 1.4.0.0 (type BYTE).
- **PNG with C2PA:** ExifTool 13.55 skips the second of `eXIf` and `caBX` when their directories start at the same internal address (`JUMBFBox pointer references previous IFD0 directory`). In the `c2pa` fixtures whose block is embedded (not TIFF or DNG), IFD0 therefore starts at offset 14, after an empty, unreferenced IFD at 8.

### The judges

Offsets (`StripOffsets`, `ThumbnailOffset`) are compared by the bytes they point at, as in SPEC-092 (`substitute_payloads`).

- **M1, the input holds its cell.** ExifTool prints all of `GPS:GPSLatitude`, `ExifIFD:SerialNumber`, `ExifIFD:DateTimeOriginal`, `ExifIFD:ISO`, and IFD0's seven, with the values above; the fixture's condition (`ICC_Profile:ProfileDescription`, `JUMBF:JUMDLabel=c2pa`, or `IFD1:ThumbnailImage`) and not the other two; and no `Warning` or `Error`.
- **M2, read parity, for the input and for every output.** Our audit lists the same 11 tags with the same values (decoded in the test from the item's bytes), and the same conditions with the same bytes as the builder put in. One pinned limit: in TIFF and DNG the audit lists tag 0xCD41 as a tag and does not call it C2PA (DEC-006).
- **M3, strip, the whole reading.** ExifTool's lines for our output are exactly the input's lines less the preset's list, as a multiset. The list is typed by hand:

  | Preset | Lines lost (cumulative) |
  |---|---|
  | `gps` | `GPS:*`, `Composite:GPSLatitude` |
  | `gps_and_device` | and `ExifIFD:SerialNumber` |
  | `all_pii` | and `ExifIFD:DateTimeOriginal`, `IFD0:` `Artist`, `Make`, `Model`, `ModifyDate`, and `IFD1:*` |
  | `all` | and `IFD0:` `Software`, `Copyright`; outside TIFF and DNG also `IFD0:Orientation`, `ExifIFD:ISO`, `File:ExifByteOrder` (the whole block goes) |
  | `everything` | and `ICC-header:*`, `ICC_Profile:*`, `JUMBF:*`, `PNG:ProfileName` |

  Only WebP adds a line: under `all` and `everything`, `RIFF:WebP_Flags` changes from the input's value to 32 when the profile stays and to 0 otherwise. A line on the list that the input has and the output keeps is a failure, and so is any other lost or added line.
- **M4, image bytes.** The image region of the output equals the input's: in a JPEG every segment that is not an APPn or a comment, and all from `SOS` to the end; in a PNG every chunk that is not `iCCP`, `eXIf` or `caBX`, with every CRC right; WebP's `VP8L` chunk, with the RIFF size right; the TIFF strip at the output's own `StripOffsets`, and the file's length. Located in the test, not by the library.
- **M5, write parity,** for `gps` and `everything`, outside HEIC: ExifTool's reading of its own `-gps:all=` and `-all=` output against its reading of ours. 30 pairs: 18 the same, 4 only we refuse (TIFF and DNG with C2PA), 8 different, each pinned line by line:
  - TIFF and DNG `everything` (4): SPEC-092's classes W2 and W3. We keep `ExifIFD:ISO`; ExifTool keeps IFD0's `Make`, `Model`, `Software`, `ModifyDate`, `Artist`, `Copyright` and, in `thumb`, IFD1.
  - WebP `everything` (3): we keep a `VP8X` header with no flags (DEC-023's existing class).
  - PNG `gps` with C2PA (1): ExifTool moves IFD0 back to offset 8 and then cannot read its own C2PA chunk (the address collision above), so the six `JUMBF` lines are only in ours and two warnings only in its.
- **M7, the removed bytes** (added after the build, see below). ExifTool does not report bytes nothing points at. So each removed value is searched for in the output: the GPS reference entry and latitude, serial number, both dates, make, model, artist, software, copyright, and the thumbnail, profile (compressed, in a PNG) or C2PA store. From the first preset that removes it on, no piece of it may be left (runs of 4 bytes of a tag's value, 8 of a thumbnail, profile or manifest, and the whole); before that, the whole must be there.
- **M6, refusals.** The 10 and the 15 refused cells are pinned by the error's variant and reason, and a cell that stops refusing fails.

## Acceptance Criteria

- [x] AC1: the cell list is computed from the containers, `StripPolicy::PRESETS` and the conditions: 108 cells, each measured or pinned as refused, with the counts of the table in Context asserted. A cell with neither fails, naming the cell.
- [x] AC2: M1 holds for all 18 inputs, and M2 for the 18 inputs and the 65 outputs.
- [x] AC3: M3 and M4 hold for the 65 outputs.
- [x] AC4: M5 gives 18 the same, 8 different and 4 only we refuse; an unpinned difference and a stale pin both fail.
- [x] AC5: M6 holds for the 25 refused cells.
- [x] AC6: 18 records are committed; replay needs no ExifTool and binds each output section to today's bytes by length and digest; a live re-record gives the same text. With `DIAMOND_EXIF_REQUIRE_ORACLE=1` a missing ExifTool fails.
- [x] AC7: each rule is shown red (below).
- [x] AC8: M7 holds for the 18 inputs and the 65 outputs, and each value put back after the end of an output turns it red.

## Failing Tests

Write these first, in `tests/oracle_matrix.rs`, and commit them red:

- `the_fixtures_are_the_designed_ones`, `every_cell_is_measured_or_refused`, `every_input_holds_its_cell` (M1), `we_read_what_exiftool_reads` (M2), `each_preset_removes_its_list_and_nothing_else` (M3), `image_bytes_do_not_change` (M4), `write_parity_with_exiftool` (M5), `refused_cells_are_the_pinned_ones` (M6), `records_replay_and_bind_to_todays_output_bytes`, `records_reproduce_live`.
- Red proofs, each on an in-memory edit after a control that passes:
  1. a record with one preset's section removed: the cell is named;
  2. a container or condition added to the list with no record;
  3. for M1: the condition's lines removed from an input, a warning added, a second condition added;
  4. for M2: one value changed in ExifTool's reading; one of our values changed;
  5. for M3, in a JPEG and in a TIFF: a line on the list put back; a line not on the list removed; a new line added; a second copy of a kept line; a warning added; for WebP, a wrong flags value;
  6. for M4: one image byte changed, in each of the four layouts;
  7. for M5: an unpinned difference and a stale pin;
  8. for M6: a refusal with another reason, and a pinned cell that strips;
  9. one changed digit in an output digest.

## Non-Goals

- `write-orientation` and `write-xmp` (no set operations in M1), and HEIC strip.
- **Damaged files.** The matrix holds well-formed files only. SPEC-092 and the strip tests cover damage; the fault `jpeg-cut-inside-a-segment-strips-unchanged` is open.
- **A preview outside IFD1.** The thumbnail condition is IFD1's. A DNG's SubIFD preview, and the metadata inside one, are kept by every preset (`preview-outside-ifd1-not-thumbnail`). The test's module comment must say so, so that the DNG column is not read as a claim about previews.
- Two conditions in one file, big-endian blocks, XMP and IPTC: other families cover them.
- Changing what any existing test checks.

## Notes for the Implementer

- **If a count or a list differs from this spec, stop and report it.** Do not change a list or a pin to fit.
- Reuse `write_records.rs` (`Line`, `parse_record`, `substitute_payloads`, `check_digest`) and `exiftool_write.rs`. Do not copy them. Its `File` handling already drops the lines that hold a path, a date or a size.
- Do not derive M3's list from the library's categories: the library would then judge itself.
- HEIC prints no offset line that needs substitution beyond `ThumbnailOffset`, and has no output to compare.

## Changed at build / verify

- **M7 and AC8 are new** (architect, 2027-01-01, after HANDOFF-262). The builder put faults into a scratch copy of the library and re-recorded. Two passed every judge but the digest: thumbnail bytes left unreferenced under `all_pii`, and removed values not zeroed. The design judged only what ExifTool reads. The unmodified library leaves no such bytes.
- **PNG thumbnail offsets** (build): ExifTool prints an offset inside `eXIf` from the start of that chunk's TIFF block, not of the file, so the records resolve it there, and M2 requires a printed thumbnail offset to point at the thumbnail. Without this the M5 counts were 17, 9 and 4; with it they are the designed 18, 8 and 4.
- `write_records::read_path`, `c2pa_shapes::app11` and `c2pa_shapes::c2pa_uuid` became `pub`.
- **HANDOFF-263's punch list** (fixed by the architect). (1) M7 searched for whole values, so a strip that zeroed only the first 4 bytes of each passed. It now searches for pieces. (2) The JPEG fixtures had no DQT, SOF0 or DHT, and M4 began at `SOS`, so a strip that deleted them passed everything. The fixtures have them and M4 compares them; the three JPEG records were re-recorded. Also taken from the optional items: PNG CRCs, all PNG chunks that are not metadata, the RIFF size and the TIFF's length in M4; M7's list checked against M3's; "IFD1 thumbnail" in the README and design §8. Left: a kept entry's field type is seen only by the digest.
- **HANDOFF-264's punch list** (one item, fixed by the architect). The latitude was 10/1 0/1 0/1, whose pieces are found in any file, so M7 searched only for the whole of it, and a partly zeroed latitude passed every `gps` cell. It now has distinctive terms and is searched for in runs of 4. The red proof leaves 4 bytes of each value, from either end. All 18 records were re-recorded; only the latitude lines and the digests changed. Left, and stated: fewer than 4 bytes of a value, deleted entries in the freed tail of a rewritten IFD table, and the order of carriers are seen only by the digest here, and by the writer's own tests.
- `tests/lossless_decode.rs` was red for the matrix's decode of our own reading, which had no `lossy-ok` mark. The verify handoffs did not list that test. It has the mark now.
- **Verify 3 (HANDOFF-266, Opus): approved at `9c62e43e`.** Its first optional item is done: the module comment states the piece sizes. Left as they are: a non-zero WebP pad byte is caught by `tests/strip.rs` and the digests, not here; the thumbnail fixture is not a whole JPEG.

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Judge bytes as well as readings from the start. The design judged what ExifTool prints, and the gaps found later were in what it does not print: unreferenced values, partly zeroed values, and the tables of a JPEG.

2. **Does any template, constraint, or decision need updating?**
   — No. The last verify handoff lists `lossless_decode`, which scans every test file and went red in CI for a file added here.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. SPEC-095 (a JPEG cut off inside a segment) is being built, and SPEC-094 documents what the matrix leaves out, previews outside IFD1.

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
   — none: tests and records only. A reader of the README can now see that each of 108 read and strip cells is measured against ExifTool or refused for a stated reason, where before no list of them existed.
