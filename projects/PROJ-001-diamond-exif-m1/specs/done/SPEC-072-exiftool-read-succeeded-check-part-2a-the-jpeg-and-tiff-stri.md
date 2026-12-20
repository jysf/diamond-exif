---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-072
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
  related_specs: [SPEC-071]        # [SPEC-NNN]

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
value_link: "The strip parity STAGE-021 claims in the README rests on these judges; after this, neither can pass on a section ExifTool did not read."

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
  tokens_estimate: 350000
  sessions:
    - cycle: build
      handoff: HANDOFF-206
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 147960
      estimated_usd: null
      duration_minutes: 18
      recorded_at: 2026-12-19
      notes: "From the final task-notification usage: 147,960 subagent tokens, 1,031,632 ms (17.2 min, rounded up to 18)."
    - cycle: verify
      handoff: HANDOFF-207
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 119842
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2026-12-19
      notes: "From the final task-notification usage: 119,842 subagent tokens, 735,040 ms (12.3 min, rounded up to 13)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-19
      notes: "Main-loop, not separately metered (design and ship are counted in STAGE-021's orchestration cost at its close)."
  totals:
    tokens_total: 267802
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-19
---

# SPEC-072: ExifTool read-succeeded check, part 2a: the JPEG and TIFF strip judges

## Context

STAGE-021's ExifTool read-succeeded work was split three ways by jysf on
2026-12-19. Part 1 (SPEC-071) covered the `-T` parity judges. jysf then split
part 2, the strip-side judges, into three specs, after a survey (a subagent,
228,830 tokens) found three different record formats among them. This spec is
2a. 2b covers the PNG/WebP i3 judge. 2c covers exif-block and inventory.

The JPEG strip judge (`tests/strip_oracle.rs`, with
`tests/support/strip_records.rs`) and the TIFF/DNG strip judge
(`tests/strip_tiff_oracle.rs`, with `tests/support/tiff_records.rs`) both
read `exiftool -a -u -G1 -s -t -n` listings. They read them for the input and
for our output under each policy. Both judges read absence as a result:
- a category that is missing from the output reads as "removed"
  (`tiff_records::check`, lines 197–210; `strip_records::check_groups`,
  lines 350–403; `check_exif_tags`, lines 630–702);
- several checks pass when a tag is absent (`no_mpf`,
  `jfif_thumbnail_check`, the DNG `has_any` identity check).

So if ExifTool fails to read a section's file, its listing simply lacks the
tags, and those checks can pass. Today nothing checks that the read
succeeded.

Unlike part 1, the evidence is already there. The recorders drop only the
`System` group and `ExifTool:ExifToolVersion` (`strip_records.rs:93`,
`tiff_records.rs:68`). So every section keeps ExifTool's own
`File:FileTypeExtension` line and any `ExifTool:Error` line.

## Measured at design (ExifTool 13.55, 2026-12-19)

- **What ExifTool prints for an unreadable file.** On a file it cannot read,
  `exiftool -a -u -G1 -s -t -n` prints the failure on **stdout**, as a
  listing line:
  - plain text, named `.jpg` or `.tif`: `File  FileType  TXT` and
    `File  FileTypeExtension  TXT`, with no error;
  - 256 random bytes, named `.jpg` or `.tif`:
    `ExifTool  Error  File format error`, and nothing else after the
    dropped groups;
  - an empty file: `ExifTool  Error  File is empty`.

  The `-n` flag prints `FileTypeExtension` in upper case (`JPG`, `TIF`,
  `DNG`), unlike SPEC-071's `-T -FileTypeExtension`, which prints lower case.
- **The committed records.**
  - `tests/oracle-fixtures/exiftool-strip/`: 39 records, with 39 input
    sections and 379 output sections. Every one has exactly one
    `File  FileTypeExtension  JPG` line and no `ExifTool  Error` line.
  - `tests/oracle-fixtures/exiftool-strip-tiff/`: 16 records, with 16 input
    sections and 128 output sections. Every one has exactly one
    `FileTypeExtension` line and no `ExifTool  Error` line.
    - The type is `DNG` for the `dng-*`, `dngidentity-*` and `stripped-*`
      shapes: 6 inputs and 48 outputs.
    - It is `TIF` for the `multipage-*`, `pageidentity-*`, `thumb-*`,
      `tiled-*` and `tiledpage-*` shapes: 10 inputs and 80 outputs.
    - Every output has its input's type.
  - So all 562 sections read as expected, and **no exemption table is
    needed.**
- **Where the empty sections are.** Six JPEG output sections hold only
  file-level groups: `jfif-thumbnail` and `jfif-thumbnail-short` under `all`,
  `everything` and `all-pii`. A failed read there would have passed
  `check_groups`.

## The rule

1. **Read-succeeded, for a `-t` listing section.** The section has exactly
   one line with group `File` and tag `FileTypeExtension`, and its value is
   the section's expected type. It also has no line with group `ExifTool`
   and tag `Error`.
2. **The expected type** is decided per record, not per set.
   - For the JPEG strip judge, every record is `JPG`.
   - For the TIFF strip judge, it comes from the shape's name prefix: `DNG`
     for `dng-`, `dngidentity-` and `stripped-`, and `TIF` for every other
     shape.
   - The prefix table is exact. A shape name that matches no known prefix
     fails with a message naming it, rather than defaulting to `TIF`.
3. **One function.** A new `tests/support/listing_read.rs` holds
   `check_listing(label, lines, want) -> Result<(), String>`.
   - `lines` is an iterator of `(group, tag, value)` triples, so both
     judges' `Line` types can feed it.
   - `label` names the record and section.
   - Every error starts `listing_read: <label>:` and names what was seen:
     the types found, or the `Error` text.
   - The function is pure, with no I/O and no dependency on `tools` or
     `oracle`.
4. **Every section is checked.** Every place in `strip_oracle.rs` and
   `strip_tiff_oracle.rs` that gets a parsed record calls the check on
   **every** section, input and outputs alike, before any judging. This
   covers both committed records and live-made ones:
   - in `strip_oracle.rs`, the record loads at lines 65 and 367, and the
     live parses at lines 111 and 402;
   - in `strip_tiff_oracle.rs`, lines 60, 78 and 197.

   Any direct listing gets the same check. That includes
   `strip_records::run_exiftool` at `strip_oracle.rs:336`, using the
   bytes' expected type.
5. **No record changes.** `git diff tests/oracle-fixtures` must stay empty.

## Decided at design (2026-12-19)

- **Split part 2 into 2a, 2b and 2c**, as jysf chose.
- **Use the evidence already in the listing; add no new run.** It is
  ExifTool's own reading of the very file judged, so it cannot disagree with
  it.
- **No exemption table.** All 562 sections read as expected. A future
  unreadable section must fail loudly, and the spec that adds it decides
  then.
- **An exact type per record, not a set.** `{TIF, DNG}` would let a DNG
  shape that ExifTool read as plain TIFF pass.

## Goal

Neither strip judge can pass on a section whose file ExifTool did not read as
the expected type. This holds for committed records, live-made records and
direct listings, and it is shown red in both judges.

## Non-Goals

- 2b (PNG/WebP i3), 2c (exif-block and inventory), and part 3 (audit
  presence, mutation cut rows, and the other `tools::parse_record` callers
  found at SPEC-071's build).
- Changing any comparison, policy, warning rule or record.
- Using the exit status.

## Inputs

- `tests/support/strip_records.rs`: `Line`, `Section`, `Record`,
  `parse_record`, `run_exiftool` and `record_text`.
- `tests/support/tiff_records.rs`: `Line`, `Section`, `parse_record`,
  `run_exiftool` and `record_text`.
- `tests/strip_oracle.rs` and `tests/strip_tiff_oracle.rs`: the load sites
  listed in rule 4.
- `tests/support/read_check.rs` (SPEC-071), for the style of the message.

## Outputs

- A new `tests/support/listing_read.rs`, `#[path]`-included by both judges.
- In `strip_records.rs` and `tiff_records.rs`: a helper per module that
  checks every section of a parsed record. The TIFF one maps the shape name
  to its type.
- In `strip_oracle.rs` and `strip_tiff_oracle.rs`: the calls and the red
  tests.
- `CHANGELOG.md` (Unreleased, a test-only change) and the STAGE-021 backlog
  line.

## Acceptance Criteria

- [x] **AC1, the rule:** `check_listing` passes on exactly one
  `FileTypeExtension` equal to `want` with no `ExifTool:Error` line, and fails
  otherwise. Its unit tests cover:
  - the line missing;
  - two lines;
  - a wrong type (`TXT`);
  - a right type plus `ExifTool  Error  File format error`;
  - `want` given in lower case, which also fails (values are compared
    exactly).
- [x] **AC2, replay:** every section of every committed record in both
  directories passes. Editing one output section in memory, in each judge,
  makes that judge's load check fail, naming the record and the section,
  for each of these edits:
  - `FileTypeExtension` set to `TXT`;
  - an added `ExifTool  Error  File format error` line;
  - the `FileTypeExtension` line deleted.
- [x] **AC3, exact TIFF type:** a `dng-le` section edited to `TIF` fails, and
  so does a `thumb-le` section edited to `DNG`. A made-up shape name with no
  known prefix fails, naming the shape.
- [x] **AC4, live:**
  - In each judge, a plain-text file written under the judge's extension and
    run through that module's `run_exiftool` fails the check, naming `TXT`.
  - In each judge, 256 fixed pseudo-random bytes fail, naming
    `File format error`.
  - These four tests skip loudly without ExifTool, fail under
    `DIAMOND_EXIF_REQUIRE_ORACLE=1`, and are added to the judges' skip lists
    where those exist.
- [x] **AC5, every load is checked:** a grep shows every `parse_record` and
  `run_exiftool` call in the two judge files goes through the check. List
  each call site in the handback.
- [x] **AC6, nothing else moves:** `git diff tests/oracle-fixtures` is empty,
  and no existing test changes its result.
- [x] **AC7, gates:**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` passes, with
    0 failed and 0 SKIP;
  - `just lint` and `cargo +stable clippy --all-targets -- -D warnings` pass;
  - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` pass.

## Failing Tests

Each red test asserts the `listing_read:` message itself, and is shown red
with the check it targets disabled (signal
`a-red-test-must-trip-only-its-own-check`, N=2). To disable a compound
condition, wrap all of it: `if false && (a || b)`.

- `tests/support/listing_read.rs` unit tests, run from one judge (AC1).
- `tests/strip_oracle.rs`:
  - `red_replay_section_read_as_txt`, `red_replay_section_with_an_error_line`
    and `red_replay_section_without_a_type` (AC2);
  - `red_live_plain_text_jpg` and `red_live_random_bytes_jpg` (AC4).
- `tests/strip_tiff_oracle.rs`:
  - the three AC2 tests;
  - `red_dng_shape_read_as_tif`, `red_tif_shape_read_as_dng` and
    `red_unknown_shape_prefix` (AC3);
  - `red_live_plain_text_tif` and `red_live_random_bytes_tif` (AC4).

## Notes for the Implementer

- **Mind the case.** The listing values are upper case because of `-n`.
  Do not reuse SPEC-071's lower-case `Family::ext()`.
- **The empty sections.** The six JPEG sections listed in "Measured at
  design" hold only file-level groups. They pass, because their
  `FileTypeExtension` is `JPG`. That is the point of the check.
- **ExifTool:** run it, never read its source, never pass `-m`, and put an
  alarm on every call.


## Changed at build

- `examples/oracle_record.rs` also includes `listing_read.rs`, because it already includes `strip_records.rs` and `tiff_records.rs`, which now use it.
- The `listing_read` unit tests run in both judge binaries, because the module is shared.
- `red_unknown_shape_prefix` is shown red by disabling the prefix table, not `check_listing`, since the table is outside that function.

## Changed at ship

- The STAGE-021 backlog line is marked shipped (it still read "build").

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Nothing material. Measuring every committed section first showed there was no exemption to design, and naming each half of each check with its red test at design (SPEC-071's lesson) gave a one-round verify.

2. **Does any template, constraint, or decision need updating?**
   — No. `just handback-sync` again exited 1 while the newer verify handoff had no cost yet; that is already recorded in `guidance/signals.yaml` (stage-020 cleanups).

3. **Is there a follow-up spec I should write now before I forget?**
   — Already in the backlog: 2b (the PNG/WebP i3 judge), 2c (exif-block and inventory) and part 3.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — none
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
   — none for library users (test-only). For the project: before, the JPEG and TIFF strip judges could pass a section whose file ExifTool did not read (six JPEG output sections hold only file-level groups); after, all 562 committed sections and every live listing must show ExifTool read the expected type.
