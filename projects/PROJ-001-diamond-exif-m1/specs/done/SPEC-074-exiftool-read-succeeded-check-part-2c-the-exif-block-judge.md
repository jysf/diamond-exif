---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-074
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
  related_specs: [SPEC-071, SPEC-073] # [SPEC-NNN]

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
value_link: "The Exif-block placement parity rests on this judge; after this, it cannot pass on a reading ExifTool did not make."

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
  tokens_estimate: 450000
  sessions:
    - cycle: build
      handoff: HANDOFF-210
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 176343
      estimated_usd: null
      duration_minutes: 25
      recorded_at: 2026-12-20
      notes: "From the final task-notification usage: 176,343 subagent tokens, 1,461,578 ms (24.4 min, rounded up to 25)."
    - cycle: verify
      handoff: HANDOFF-211
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 145045
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2026-12-20
      notes: "From the final task-notification usage: 145,045 subagent tokens, 774,440 ms (12.9 min, rounded up to 13); the agent estimated about 45 before the orchestrator recorded it."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-20
      notes: "Main-loop, not separately metered (design and ship are counted in STAGE-021's orchestration cost at its close)."
  totals:
    tokens_total: 321388
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-20
---

# SPEC-074: ExifTool read-succeeded check, part 2c: the exif-block judge

## Context

This is part 2c of STAGE-021's ExifTool read-succeeded work. It follows
SPEC-071 (the `-T` parity judges), SPEC-072 (the JPEG/TIFF strip judges) and
SPEC-073 (the PNG/WebP I3 judge). On 2026-12-20 jysf split the old 2c in two:
this spec takes the exif-block judge, and 2d takes inventory.

The exif-block judge has these parts:
- `tests/exif_block_oracle.rs`;
- `tests/support/exif_block_records.rs`;
- `tests/support/exif_block_judge.rs`.

It reads ExifTool's `-a -G1 -s -n -H -u -ec -Warning -ExifIFD:All -GPS:All
-InteropIFD:All` listing of two kinds of file:
- a shape's **source**, a TIFF;
- each **placed** TIFF, made from our Exif block, in two orders at two
  bases.

`judge` (`exif_block_judge.rs:817-871`) requires `got == want`, where `want`
is the source's lines less the omissions. An empty source and an empty
placed reading agree, and a failed placed read passes whenever "the source
less the omissions" is empty.

The records hold no evidence that ExifTool read either file:
- the selectors ask for no file type and no `Error`;
- an unreadable file prints nothing on stdout;
- the recorder keeps only stdout (`exif_block_records.rs:626-628`).

Nothing checks that a read succeeded.

## Measured at design (ExifTool 13.55, 2026-12-20)

- **The method.** A scratch copy of `record_shape` ran
  `exiftool -T -FileName -FileTypeExtension -Error` once per shape, over the
  same files it had just read, and logged every row. `just oracle-record`
  made 610 records.
- **3048 readings**: 608 run sources (2 more are never run) and 2440 placed
  files, which matches the committed records exactly. There are no
  `# refused:` sections.
- **3044 read as `tif` and 2 as `dng`, with no error.**
  - The two `dng` readings are the **sources** of `dng/le` and `dng/be`.
    Their placed files read as `tif`.
  - So the expected type depends on the section, not only on the shape.
- **2 readings fail:** the sources of `no-ifd0/le` and `no-ifd0/be`. Each
  gives `FileTypeExtension` `-` and `Error` `File format error`.
  - Their committed source listings hold one line,
    `[ExifTool] - Warning : Processing TIFF-like data after unknown 0-byte
    header`.
  - All of their placed files read as `tif`.
- **The 46 records that are empty on both sides are all read as `tif`.**
  They are true "nothing printed", not failed reads.
- **Case.** `-T` prints the type in lower case (`tif`, `dng`), as in
  SPEC-071.

## The rule

1. **Evidence in the record.** Every run section gets two lines,
   `# filetype: <FileTypeExtension>` and `# error: <Error>`, each `-` when
   empty. "Run" means the source when it has `# input:`, and every placed
   section with `# output:`.
   - The lines go straight after the `# input:` or `# output:` line, in that
     order.
   - A `# not run:` source gets neither line.
   - They come from **one extra run per shape**,
     `exiftool -T -FileName -FileTypeExtension -Error <files>`, over the same
     files and in the same scratch directory, before they are removed. Rows
     are matched to sections by `FileName`.
   - The `# args:` line and the listing lines do not change.
   - `SourceRec::Input` and `SectionRec` gain `filetype` and `error`.
     `parse_record` reads both lines explicitly, and `to_text` writes them.
     Today `parse_record` treats any line after `# input:` or `# output:` as a
     listing line, so the new lines must be parsed before that fallback, and
     the round-trip check (`exif_block_oracle.rs:115`) must still pass.
2. **The expected type** is `dng` for the source of a shape whose name
   starts with `dng/`, and `tif` for every other source and for every placed
   section.
3. **Read-succeeded:** `filetype` equals the expected type and `error` is
   `-`, both compared exactly.
4. **Exemptions.** `EXIF_BLOCK_READ_FAILS`, in `exif_block_records.rs`, is
   keyed by (shape, section). It holds exactly two rows:
   - `no-ifd0/le` `source`: filetype `-`, error `File format error`;
   - `no-ifd0/be` `source`: the same.

   A read section that is not read-succeeded must match its row exactly.
5. **Every reading is checked.**
   - `check_record`, the one replay path, adds a read failure for every run
     section, naming the shape and section, before judging.
   - `exif_block_records_reproduce_live` makes its records with the evidence
     run, so it compares the evidence too, and it checks them.
   - `read_live` (`exif_block_oracle.rs:461-482`, used at `:575` and
     `:1041`) runs the same evidence run over its files and fails on any file
     that is not read-succeeded. It has no exemption table.
6. **Missing or duplicate evidence fails.** A run section with no
   `# filetype:` line, no `# error:` line, or two of either fails the check.

## Decided at design (2026-12-20)

- **Split 2c into 2c (exif-block) and 2d (inventory)**, as jysf chose.
- **One evidence run per shape, not per file.** That is 608 extra ExifTool
  runs instead of 3048. It is also the cost added to
  `exif_block_records_reproduce_live`.
- **Do not add `-FileTypeExtension -Error` to the selectors.** It would add a
  `[File]` line to every listing that the judge would compare, and it would
  change `# args:` in every record (the survey found this at
  `exif_block_records.rs:429`).
- **An exact type per section.** A placed DNG reading as `tif` is measured
  and right. A `{tif, dng}` set would let a `dng/*` source read as plain TIFF
  pass.

## Goal

The exif-block judge cannot pass on a reading where ExifTool did not read the
file as its expected type, unless it is one of two pinned `no-ifd0` sources.
This holds for committed records, live-made records and `read_live`, and it
is shown red.

## Non-Goals

- 2d (inventory) and part 3.
- The live-only exif-block tests, which keep no records:
  `exif_block_live.rs`, `exif_block_policy_live.rs`,
  `exif_block_sweep_live.rs` and `exif_block_order_sweep_live.rs`. They go on
  part 3's backlog line at ship.
- Changing `judge`, the selectors, any omission or pin, or any listing line.

## Inputs

- `tests/support/exif_block_records.rs`: `SourceRec`, `SectionRec`,
  `Record::to_text`, `parse_record`, `check_record` and `record_shape`
  (lines 590–640).
- `tests/exif_block_oracle.rs`: replay (around line 110), the round-trip
  check (`:115`), `exif_block_records_reproduce_live`, `read_live` and its
  callers, and the line-292 `parse_record`.
- `tests/support/read_check.rs` (SPEC-071), for the style.

## Outputs

- **`exif_block_records.rs`:** the fields, parsing, writing, the evidence
  run, `EXIF_BLOCK_READ_FAILS` and the check. Every error starts
  `exif_block_read:` and names the shape and section.
- **`exif_block_oracle.rs`:** the wiring, the sweep and the red tests.
- **The records:** `just oracle-record`, run once. The 610 exif-block
  records gain **6096 lines** (2 × 3048), with 0 deleted, and no other
  directory changes.
- `CHANGELOG.md` (Unreleased, test-only), and the STAGE-021 backlog line.

## Acceptance Criteria

- [x] **AC1, evidence:**
  - Every run section has exactly one `# filetype:` line and one `# error:`
    line, straight after its `# input:` or `# output:` line. The 2 not-run
    sources have neither.
  - The re-record diff sums to `6096 0`, and every added line is an
    evidence line.
  - Every record still round-trips through `parse_record` and `to_text`.
- [x] **AC2, exemptions:** `EXIF_BLOCK_READ_FAILS` holds the two rows.
  `exif_block_read_fails_is_exactly_the_failed_readings` requires the set of
  run sections that are not read-succeeded to equal the table, field for
  field, and counts 3048 run sections. Show by temporary edits that an extra
  row, a missing row, a changed field and a moved section each fail.
- [x] **AC3, replay:** `check_record` fails, naming the shape and section,
  for each of these:
  - a non-exempt placed section edited to `# filetype: txt`;
  - one edited to `# error: File format error`;
  - a `dng/le` source edited to `tif`;
  - a placed `dng/le` section edited to `dng`;
  - a section with its `# filetype:` line deleted;
  - a duplicated `# error:` line.
- [x] **AC4, the exempt rows are pinned:** editing `no-ifd0/le` `source`'s
  `# error:` to `x` fails, naming it.
- [x] **AC5, live:**
  - `read_live` given a plain-text file named `.tif` fails, naming `txt`.
  - Given 256 fixed pseudo-random bytes named `.tif`, it fails, naming
    `File format error`.
  - Both tests skip loudly without ExifTool and fail under
    `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
  - The existing `read_live` callers still pass.
- [x] **AC6, every load is checked:** a grep shows that every
  `parse_record`, `check_record`, `record_all`/`record_shape` and `read_live`
  use in `exif_block_oracle.rs` goes through the check, or only edits a
  record and then checks it. List each in the handback.
- [x] **AC7, nothing else moves:** no judge result, omission, pin or coverage
  count changes.
- [x] **AC8, gates:**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` passes, with
    0 failed and 0 SKIP;
  - `just lint` and `cargo +stable clippy --all-targets -- -D warnings`
    pass;
  - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` pass.

## Failing Tests

All of these go in `tests/exif_block_oracle.rs`:
- `exif_block_read_fails_is_exactly_the_failed_readings` (AC2);
- `red_replay_placed_read_as_txt`, `red_replay_placed_with_an_error`,
  `red_replay_dng_source_read_as_tif`, `red_replay_dng_placed_read_as_dng`,
  `red_replay_section_without_a_filetype` and
  `red_replay_duplicate_evidence` (AC3);
- `red_exempt_row_must_match` (AC4);
- `red_live_plain_text_tif` and `red_live_random_bytes_tif` (AC5).

Each red test asserts the `exif_block_read:` message, and is shown red with
only its own check disabled. That means one check at a time:
- the type comparison;
- the error check;
- the missing-line check;
- the duplicate check;
- the exemption match;
- the per-section type rule.

To disable a compound condition, wrap all of it: `if false && (a || b)`.

## Notes for the Implementer

- **Re-record once.** Then run
  `git diff --numstat tests/oracle-fixtures | awk '{a+=$1; d+=$2} END {print a, d}'`,
  which must print `6096 0`, and
  `git diff tests/oracle-fixtures | grep '^+[^+]' | grep -v '^+# \(filetype\|error\): '`,
  which must print nothing. If either fails, stop and report.
- **Map rows to files by name.** The evidence run's `-T` rows come one per
  file. Match them by `-FileName`, never by position, and fail if a file has
  no row.
- **Speed.** `exif_block_records_reproduce_live` gets 608 more ExifTool runs.
  Report its time before and after.
- **ExifTool:** run it, never read its source, never pass `-m`, and put an
  alarm on every call.


## Changed at build

- `ReadFail` is a struct, not a tuple alias: `exif_block_judge_is_the_only_copy` (`tests/exif_block.rs`) forbids the tuple shape in the records file, and it caught the first version.
- `read_live_checked` returns a `Result`, and `read_live` unwraps it, so the live red tests can assert the message.
- `exif_block_records_reproduce_live` went from 4.24 s to 9.16 s with the 608 evidence runs.

## Changed at ship

- Verify's non-blocking note, left as is: evidence lines on a `# refused:` section, or in the middle of a listing, are caught by replay's round-trip check, not by `check_record` itself; no committed record has a refused section.
- With the missing-line check disabled, its red test goes red only at its message assertion (the type check also catches an empty type); verify ruled this acceptable.
- Part 3's backlog line names the four live-only exif-block test files.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Tell the builder plainly that the full suite runs after its **last** code change. Its final commit (`ReadFail` as a struct, after a guard test failed) was checked on two test files only; the architect ran the full suite (2411 passed, 0 failed, 0 SKIP) before starting the verify.

2. **Does any template, constraint, or decision need updating?**
   — Recorded in `guidance/signals.yaml`: new lesson `builder-reruns-the-full-suite-after-its-last-change` (N=1).

3. **Is there a follow-up spec I should write now before I forget?**
   — Already in the backlog: 2d (inventory) and part 3. Part 3's line now names the four live-only exif-block test files.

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
   — none for library users (test-only). For the project: before, the exif-block judge read 3048 ExifTool listings with no evidence ExifTool read any of them, and two empty sides agreed; after, every reading carries its type and error, 3046 are proven read as their section's type, and the two no-ifd0 sources are pinned.
