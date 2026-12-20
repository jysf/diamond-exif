---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-073
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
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
  related_specs: [SPEC-071, SPEC-072] # [SPEC-NNN]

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
value_link: "The PNG/WebP strip parity STAGE-021 claims in the README rests on the I3 judge; after this, it cannot pass on a reading ExifTool did not make."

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
      handoff: HANDOFF-208
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 146600
      estimated_usd: null
      duration_minutes: 23
      recorded_at: 2026-12-19
      notes: "From the final task-notification usage: 146,600 subagent tokens, 1,373,086 ms (22.9 min, rounded up to 23)."
    - cycle: verify
      handoff: HANDOFF-209
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 130811
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2026-12-19
      notes: "From the final task-notification usage: 130,811 subagent tokens, 759,386 ms (12.7 min, rounded up to 13)."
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
    tokens_total: 277411
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-19
---

# SPEC-073: ExifTool read-succeeded check, part 2b: the PNG and WebP strip judge

## Context

jysf split part 2 of STAGE-021's ExifTool read-succeeded work three ways on
2026-12-19:
- 2a (SPEC-072, shipped) covered the JPEG and TIFF strip judges;
- this spec, 2b, covers the PNG/WebP write-parity judge, "I3", and its
  differential: `tests/strip_png_webp_oracle.rs`, with
  `tests/support/i3_records.rs` and `tests/support/i3_judge.rs`;
- 2c covers exif-block and inventory.

I3 reads `exiftool -a -u -G1 -s -t -n` listings of several files:
- the input;
- its `carriers` and `no-carriers` versions;
- our output under each policy;
- ExifTool's own `-all=` and `-gps:all=` outputs, read back.

It reads absence as a result in two places:
- `judge` (`i3_judge.rs:301-482`) skips a missing line of a removed category
  as "removed", and its whole-block exception excuses missing Exif lines;
- the differential's `compare` (`strip_png_webp_oracle.rs:530-560`) counts
  two empty readings as `Pair::Same`.

Unlike 2a's records, I3's hold no evidence that ExifTool read anything.
`DROPPED_GROUPS` (`i3_records.rs:145`) drops `File`, `System` and
`ExifTool`. That takes `File:FileTypeExtension` and `ExifTool:Error` with
them, and in `-t` mode ExifTool prints its `Error` line on stdout, so it is
lost too. Nothing checks that a read succeeded.

## Measured at design (ExifTool 13.55, 2026-12-19)

- **The method.** A scratch copy of `i3_records::read_path` logged ExifTool's
  `File:FileTypeExtension` and `ExifTool:Error` lines, taken from the same
  stdout before they are dropped, for every reading that
  `just oracle-record` made.
- **3369 readings**, which is every read section of the committed records:
  - the PNG directory has 96 input and 1267 other sections, and the WebP
    directory 151 and 1914, which makes 3428;
  - less the 59 `# refused:` write sections (15 PNG, 44 WebP), which hold no
    reading;
  - leaves 3369.
- **The results:**
  - **1348 PNG readings:** every one is `PNG` with no error.
  - **2017 WebP readings:** `WEBP` with no error.
  - **4 WebP readings that are not read-succeeded.** All four are `input`
    sections of the fixtures already pinned in SPEC-071's `READ_FAILS`:

| Fixture | Section | `FileTypeExtension` | `Error` |
|---|---|---|---|
| `webp-header-11-bytes` | `input` | (none) | File format error |
| `webp-header-rifx` | `input` | (none) | (none) |
| `webp-header-avi` | `input` | `AVI` | (none) |
| `webp-header-wave` | `input` | `WAV` | (none) |

  We refuse all four, and so does ExifTool's writer. So none of them has a
  judged policy section; each has only `input` and two `# refused:` write
  sections.
- **The empty readings the survey raised read as expected.** These are
  `webp-header-12-bytes`, `webp-header-20-exif-size-0`, `png-no-ihdr` and
  `webp-simple-vp8-exif`. Every one of their readings is `WEBP` or `PNG`
  with no error. They are true "nothing printed", not failed reads.
- **The `-n` flag prints the type in upper case** (`PNG`, `WEBP`), as in 2a.

## The rule

1. **Evidence in the record.** Every read section gains two header lines:
   `# filetype: <FileTypeExtension>` and `# error: <Error>`.
   - Each value is `-` when ExifTool printed no such line, and the lines are
     written in that order.
   - Both come from the stdout of the same `-t` run, before
     `DROPPED_GROUPS` filters it. There is no extra ExifTool run.
   - A `# refused:` section gets neither line.
   - The lines go after the section's other `#` header lines (`# output:`,
     `# stderr:`) and before its tag lines, or wherever the existing writer
     makes it simplest. The re-record diff must show only these lines added
     (AC1).
   - `Section` gains `filetype: Option<String>` and `error: Option<String>`.
     `parse_record` reads them.
2. **Read-succeeded.** A section is read-succeeded when `filetype` equals the
   fixture's type, `PNG` for `.png` fixtures and `WEBP` for `.webp`
   (compared exactly), and `error` is `-`.
3. **Exemptions.** A read section that is not read-succeeded is allowed only
   if it matches a row of `I3_READ_FAILS` exactly.
   - `I3_READ_FAILS` is a new table in `i3_records.rs`. Its key is (fixture,
     section), and each row holds `filetype`, `error` and a reason.
   - The table holds the four rows above.
   - A sweep over every committed record requires the set of sections that
     are not read-succeeded to equal the table, field for field.
4. **Every reading is checked.** A record is checked whenever it is loaded,
   on every read section, before any judging or differential. That covers:
   - the committed records;
   - the records `records_reproduce_live` and the live judge and differential
     make, at `strip_png_webp_oracle.rs:101` and `:118`.

   Every other direct reading in `strip_png_webp_oracle.rs` (`run_tool` at
   `:769`, `read_bytes` at `:1400` and `:1521`) applies the same check to
   what it reads. To make that possible, `read_path` and `read_bytes` return
   the evidence alongside the lines.
5. **A section missing its evidence fails.** A read section with no
   `# filetype:` or no `# error:` line fails the check. A record with
   duplicate evidence lines also fails.

## Decided at design (2026-12-19)

- **Split part 2**, as jysf chose.
- **Evidence from the same run, kept in the record** (SPEC-071's model), not
  checked silently at read time. Replay then needs no ExifTool, and the
  evidence is reviewable in the diff.
- **The exemption key is (fixture, section)**, not just the fixture. A
  hostile fixture's other sections, if it ever gains any, must still be
  read-succeeded.
- **The I3 table is kept separate from SPEC-071's `READ_FAILS`.** The
  records, commands and modules differ, and the probe crates copy
  `oracle.rs`.

## Goal

The I3 judge and differential cannot pass on a reading where ExifTool did not
read the file as its type, unless that reading is one of four pinned
exemptions. This holds for committed records, live-made records and direct
readings, and it is shown red.

## Non-Goals

- 2c (exif-block and inventory) and part 3.
- The live-only PNG/WebP strip tests: `strip_png_live.rs`,
  `strip_webp_live.rs`, and the two `*_sweep_live.rs` files. They use
  `-a -u -G1 -H -s` and keep no records. They go on part 3's backlog line at
  ship.
- Changing `judge`, `compare`, any pin, any policy, or any tag line in any
  record.
- Using the exit status for reads. `classify_write`'s exit-code rule for
  writes is unchanged.

## Inputs

- `tests/support/i3_records.rs`: `DROPPED_GROUPS`, `parse_stdout`,
  `parse_record`, `read_path`, `read_bytes` and `record_text` (lines
  599–645).
- `tests/strip_png_webp_oracle.rs`: the load sites at lines 101 and 118, and
  the direct readings at lines 769, 1400 and 1521.
- `tests/support/i3_judge.rs`, for context only.
- `tests/support/read_check.rs` (SPEC-071), for the style.

## Outputs

- **`i3_records.rs`:**
  - the `Section` fields and their parsing;
  - the evidence extracted in `read_path` and written by `record_text`;
  - `I3_READ_FAILS`;
  - `check_record_read(&Record) -> Result<(), String>`;
  - a check for a direct reading.

  Every error starts `i3_read:` and names the fixture and section.
- **`strip_png_webp_oracle.rs`:** the calls, the sweep and the red tests.
- **The records:** `just oracle-record`, run once, re-records the 247
  PNG/WebP records. The diff must be additions only, and only
  `# filetype:` and `# error:` lines: 2 × 3369 = **6738 lines added**. No
  other directory may change.
- `CHANGELOG.md` (Unreleased, test-only), and the STAGE-021 backlog line.

## Acceptance Criteria

- [x] **AC1, evidence:** every read section has exactly one `# filetype:`
  line and one `# error:` line, and refused sections have neither. The
  re-record diff is exactly 6738 added lines, with 0 deletions, all of them
  evidence lines. 3365 sections show the family type and `-`.
- [x] **AC2, exemptions:** `I3_READ_FAILS` holds the four rows above.
  `i3_read_fails_is_exactly_the_failed_readings` requires the set of
  sections that are not read-succeeded to equal the table, field for field.
  - With a temporary edit, show that an extra row fails the sweep;
  - that a missing row fails it;
  - and that a changed field fails it.
- [x] **AC3, replay:** every record load goes through `check_record_read`.
  - A non-exempt section whose `# filetype:` is edited to `TXT` fails,
    naming the fixture and section.
  - So does a non-exempt section with `# error: File format error`.
  - So does a section whose `# filetype:` line is deleted.
  - So does a record with a duplicated `# error:` line.
- [x] **AC4, the exempt rows are pinned:** editing `webp-header-rifx`
  `input`'s `# error:` to `x` fails, naming it.
- [x] **AC5, live:**
  - A plain-text file read through `read_bytes` under `.png`, and under
    `.webp`, fails the direct-read check, naming `TXT`.
  - 256 fixed pseudo-random bytes under `.webp` fail, naming
    `File format error`.
  - These tests skip loudly without ExifTool, fail under
    `DIAMOND_EXIF_REQUIRE_ORACLE=1`, and are added to the file's skip list.
- [x] **AC6, every load is checked:** a grep shows that every `parse_record`,
  `read_bytes`, `read_path` and `run_tool` use in
  `strip_png_webp_oracle.rs` goes through a check, or is a recorder whose
  output is read back through one. List each in the handback.
- [x] **AC7, nothing else moves:** no judge result, differential pair, pin or
  warning changes.
- [x] **AC8, gates:**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` passes, with
    0 failed and 0 SKIP;
  - `just lint` and `cargo +stable clippy --all-targets -- -D warnings` pass;
  - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` pass.

## Failing Tests

All of these go in `tests/strip_png_webp_oracle.rs`:
- `i3_read_fails_is_exactly_the_failed_readings` (AC2);
- `red_replay_section_read_as_txt`, `red_replay_section_with_an_error`,
  `red_replay_section_without_a_filetype` and
  `red_replay_duplicate_evidence` (AC3);
- `red_exempt_row_must_match` (AC4);
- `red_live_plain_text_png`, `red_live_plain_text_webp` and
  `red_live_random_bytes_webp` (AC5).

Each red test asserts the `i3_read:` message, and is shown red with only its
own check disabled. That means one check at a time:
- the type comparison;
- the error check;
- the missing-line check;
- the duplicate check;
- the exemption match.

To disable a compound condition, wrap all of it: `if false && (a || b)`.

## Notes for the Implementer

- **Re-record once.** Then run
  `git diff --numstat tests/oracle-fixtures | awk '{a+=$1; d+=$2} END {print a, d}'`,
  which must print `6738 0`, and
  `git diff tests/oracle-fixtures | grep '^+[^+]' | grep -v '^+# \(filetype\|error\): '`,
  which must print nothing. If either fails, stop and report.
- **The recorder runs readings in parallel.** Nothing here should depend on
  their order.
- **Expected to move:** a test that hashes or byte-compares whole records may
  need the new lines. List each; any other moved test means stop.
- **ExifTool:** run it, never read its source, never pass `-m`, and put an
  alarm on every call.


## Changed at build

- `Section` has a third field, `evidence_dup`, so the duplicate check works on a parsed record.
- `check_record_read` takes only the record and takes the family from the fixture name prefix (`png-` or `webp-`); a test asserts each record's fixture name equals its fixture, and the sweep takes the family from the fixture's extension.
- The error is checked before the type, so random bytes report `File format error`.
- `read_path` and `read_bytes` return `(lines, stderr, Evidence)`; `check_direct_read` has no exemption table (stricter than the spec).
- `tests/support/writer_mutants.rs` only had its tuple pattern changed; its reads are part 3's.
- The `run_tool` the spec named as a direct reading (about line 780; the spec said 769) is a write whose result is only classified; it reads nothing, so it has no read check.

## Changed at ship

- Verify's non-blocking nits, left as they are: an empty `impl Evidence {}` remains at `tests/support/i3_records.rs:256` (a code change after verify, not a wording fix); `Evidence::from_stdout` keeps the first evidence line of a live run (a change would fail `records_reproduce_live`); the file has no skip list, and the live tests use `live_gate` like the others.
- Part 3's backlog line names `tests/support/writer_mutants.rs:130`.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Write a probe's log one line per write from the start: the recorder reads in parallel, and my first probe's `writeln!` lines interleaved and had to be rerun. And check each named call site before putting it in the spec: line 769 was a write, not a read.

2. **Does any template, constraint, or decision need updating?**
   — No.

3. **Is there a follow-up spec I should write now before I forget?**
   — Already in the backlog: 2c and part 3. Part 3's line now names `tests/support/writer_mutants.rs:130`, the live `read_bytes` still unchecked, and the live-only PNG/WebP strip tests.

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
   — none for library users (test-only). For the project: before, the I3 judge and differential read 3369 ExifTool readings with no evidence that ExifTool read any of them; after, every one carries its type and error, 3365 are proven read as PNG or WebP, and the 4 hostile inputs are pinned.
