---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-075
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
  verify_rounds: [punch-list, punch-list, approved]  # every verify outcome, oldest first, appended by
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
  related_specs: [SPEC-071, SPEC-074]                # [SPEC-NNN]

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
value_link: "Infrastructure enabling STAGE-021's release gates: the inventory parity judge cannot pass on a file ExifTool did not read."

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
      handoff: HANDOFF-212
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 188982
      estimated_usd: null
      duration_minutes: 26
      recorded_at: 2026-12-20
      notes: "From the final task-notification usage: 188,982 subagent tokens, 1,510,031 ms (25.2 min, rounded up to 26)."
    - cycle: verify
      handoff: HANDOFF-213
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 174448
      estimated_usd: null
      duration_minutes: 15
      recorded_at: 2026-12-20
      notes: "From the final task-notification usage: 174,448 subagent tokens, 876,688 ms (14.6 min, rounded up to 15); the agent estimated about 50 before the orchestrator recorded it."
    - cycle: verify
      handoff: HANDOFF-214
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 132992
      estimated_usd: null
      duration_minutes: 16
      recorded_at: 2026-12-20
      notes: "From the final task-notification usage: 132,992 subagent tokens, 925,161 ms (15.4 min, rounded up to 16)."
    - cycle: verify
      handoff: HANDOFF-215
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 92522
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2026-12-20
      notes: "From the final task-notification usage: 92,522 subagent tokens, 758,820 ms (12.6 min, rounded up to 13); an interim notice (85,479) was superseded."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-20
      notes: "Main-loop, not separately metered (design, the verify round 1 fix, the round 2 text fix and ship are counted in STAGE-021's orchestration cost at its close)."
  totals:
    tokens_total: 588944
    estimated_usd: 0.00
    session_count: 5
shipped_at: 2026-12-20
---

# SPEC-075: ExifTool read-succeeded check, part 2d: the inventory judge

## Context

This is part 2d of STAGE-021's ExifTool read-succeeded work. It follows
SPEC-071 (the `-T` parity judges), SPEC-072 (the JPEG/TIFF strip judges),
SPEC-073 (the PNG/WebP I3 judge) and SPEC-074 (the exif-block judge). jysf
split the old 2c into 2c (exif-block) and 2d (inventory) on 2026-12-20.

The inventory judge compares the audit's inventory with ExifTool's
`exiftool -a -u -G1 -H -s` listing (`tests/support/inventory.rs`). Its parts:
- `parse_stdout` (`inventory.rs:444`) drops every line of
  `FILE_LEVEL_GROUPS` (`System`, `File`, `ExifTool`, `Composite`,
  `inventory.rs:32`), so `FileTypeExtension` and `Error` never reach a
  record;
- the records (`tests/oracle-fixtures/exiftool-inventory/`) hold `## name`,
  `# outcome:` (not run), `# stderr:` and the kept lines;
- replay and live parity in `tests/inventory_oracle.rs`, and further
  readers in `tests/real_shapes.rs` and `tests/mutation_oracle.rs`.

When ExifTool cannot read a file, its listing keeps no tag line, so an
audit with no items agrees with it, and nothing checks that the read
succeeded.

## Measured at design (ExifTool 13.55, 2026-12-20)

- **The method.** A scratch copy of the recorder kept the `[File]
  FileTypeExtension` and `[ExifTool] Error` lines of every `-H` run, and a
  scratch test listed every section's distinct group
  (`inventory_corpus::distinct`).
- **858 readings**: 203 distinct inputs of the five deduplicated corpora
  (plus one never run), 638 `png-webp` inputs and 17 `real-shapes` inputs.
- **942 run sections.** The records hold 944 sections:
  - `fixtures` 71, `seed-tiff_ifd` 36, `seed-jpeg_segments` 45,
    `seed-audit` 96 and `audit-tags` 41 (289; 85 of them byte-identical
    copies of another section);
  - `png-webp` 638 and `real-shapes` 17;
  - 2 are not run: `seed-tiff_ifd/two-hop-cycle` and its copy
    `seed-audit/tiff-two-hop-cycle`.
- **831 readings are the expected type with no error** (the design said
  755; see the next bullet). The expected type
  is the extension the input is run under, `Input::ext()`
  (`inventory_corpus.rs:90`): `jpg`, `tif`, `png` or `webp`.
  `FileTypeExtension` is lower case under `-H` without `-n`.
- **76 readings were counted at design as "the expected type with an
  `Error` line". That was wrong** (corrected at verify round 1). The scratch
  recorder matched the text "Error" inside `[ExifTool] Warning` values, for
  example `Warning : Error inflating iCCP` and `Warning : Error reading RIFF
  file (corrupted?)`. The verifier re-ran all 942 sections live: no
  right-typed reading has an `[ExifTool] Error` tag. The only 17 `Error`
  values are on the 30 failed sections (16 `File format error`, 1 `File is
  empty`), so the design's 755 + 76 are the 831 right-typed readings above,
  none with an `Error`.
- **27 readings are not the expected type**, and with 3 byte-identical
  copies in `seed-audit` they make **30 failed sections**. They are listed
  in "The rule", rule 4.

## The rule

1. **Evidence in the record.** Every run section gets two lines straight
   after `## name`, in this order:
   - `# filetype: <FileTypeExtension>`;
   - `# error: <Error>`.

   Each value is `-` when the listing has no such line. They come from the
   **same** `-H` run's stdout: no extra ExifTool run.
   - A not-run section (`# outcome:`) gets neither line.
   - The `# command:` header and the kept listing lines do not change.
   - A second `FileTypeExtension` or `Error` line in one listing is an
     error at recording and in live runs.
   - A new function in `inventory.rs`, for example
     `evidence_of(stdout) -> Result<Evidence, ParseError>`, reads the two
     values, as the text after the first `: ` that follows the tag name.
     `parse_stdout` stays as it is.
   - `Section` gains the evidence. `parse_record` reads both lines,
     `section_text` writes them, and the record round-trips. `parse_record`
     today skips every other `#` line, so the new prefixes must be matched
     before that skip.
2. **The expected type** of a section is `Input::ext()` of its input, for
   every corpus. The recorder and the live runs already use that extension
   for the temporary file.
3. **Read-succeeded:** `filetype` equals the expected type exactly, and
   `error` is `-`. (Changed at verify round 1: the design's rule did not
   judge `error` on a right-typed reading.)
4. **Exemptions.** `INVENTORY_READ_FAILS`, in `inventory.rs` (data only,
   std only: the probe crate copies this file), is keyed by the section key
   `corpus/name`. Each row holds filetype and error, compared exactly. It
   holds exactly these 30 rows:

   | section | filetype | error |
   |---|---|---|
   | `seed-tiff_ifd/ifd0-offset-zero` | `-` | `File format error` |
   | `seed-audit/tiff-ifd0-offset-zero` | `-` | `File format error` |
   | `seed-tiff_ifd/truncated-header` | `-` | `File format error` |
   | `seed-audit/tiff-truncated-header` | `-` | `File format error` |
   | `seed-jpeg_segments/soi-only` | `-` | `File format error` |
   | `seed-audit/jpeg-soi-only` | `-` | `File format error` |
   | `seed-audit/audit-bigtiff-magic` | `btf` | `-` |
   | `seed-audit/audit-dng-identity-be` | `dng` | `-` |
   | `seed-audit/audit-dng-identity-le` | `dng` | `-` |
   | `seed-audit/audit-empty-marker` | `-` | `File is empty` |
   | `seed-audit/audit-png-magic` | `png` | `-` |
   | `png-webp/webp-header-11-bytes` | `-` | `File format error` |
   | `png-webp/webp-header-rifx` | `-` | `-` |
   | `png-webp/webp-header-wave` | `wav` | `-` |
   | `png-webp/webp-header-avi` | `avi` | `-` |
   | `png-webp/png-shape-truncated-signature` | `txt` | `-` |
   | `png-webp/png-shape-bad-signature` | `-` | `File format error` |
   | `png-webp/webp-shape-short-11` | `-` | `File format error` |
   | `png-webp/webp-shape-bad-magic` | `-` | `File format error` |
   | `png-webp/webp-shape-form-avi` | `avi` | `-` |
   | `png-webp/png_chunks-bad-signature` | `-` | `File format error` |
   | `png-webp/png_chunks-truncated-signature` | `txt` | `-` |
   | `png-webp/webp_riff-bad-magic` | `-` | `File format error` |
   | `png-webp/webp_riff-form-avi` | `avi` | `-` |
   | `png-webp/webp_riff-short-11` | `-` | `File format error` |
   | `png-webp/audit-png-bad-signature` | `-` | `File format error` |
   | `png-webp/audit-png-truncated-signature` | `txt` | `-` |
   | `png-webp/audit-webp-bad-magic` | `-` | `File format error` |
   | `png-webp/audit-webp-form-avi` | `avi` | `-` |
   | `png-webp/audit-webp-short-11` | `-` | `File format error` |

   A run section that is not read-succeeded must match its row exactly. A
   row whose section reads as the expected type also fails the sweep (AC2).
5. **Every reading is checked**, with messages that start
   `inventory_read:` and name the section:
   - **Every record load** goes through one checked loader (for example
     `inventory_corpus::checked_record(root, corpus)`) that checks every
     run section. That covers `records()` (`inventory_oracle.rs:81`),
     `shape_record()` (`:1715`), `png_webp_record()` (`:1991`), the
     `real_shapes.rs:70` load and `mutation_oracle.rs`'s `inv_theirs`
     (`:1605`).
   - `mutation_oracle.rs:2048` hands the `png-webp` record path to the
     probe binary (`probe.rs:260`), which parses it with its copy of
     `inventory.rs`. That copy is the code under mutation and stays
     unchecked; the harness checks the same record through the checked
     loader before it runs the probe.
   - **Every live run** checks its evidence: `live_lines`
     (`inventory_oracle.rs:160`) returns it, and `live_parity` compares it
     with the committed section and checks it against the table, by the
     canonical key. `real_shapes.rs`'s `live_lines` (`:83`) checks for
     `jpg`, and has no table.
6. **Missing or duplicate evidence fails.** A run section with no
   `# filetype:` or `# error:` line, or with two of either, fails. A
   not-run section that carries either line fails.

## Decided at design (2026-12-20)

- **Split 2c into 2c (exif-block) and 2d (inventory)**, as jysf chose.
- **Read-succeeded means the expected type with no `Error`.** At design
  jysf chose "Right type is enough", on the measurement of 76 right-typed
  readings with an `Error`. Verify round 1 found those were `Warning`
  values, and none of the readings has an `Error`. On 2026-12-20 jysf chose
  to require no `Error` ("Require no Error"), as parts 1 and 2c do.
- **`Warning` lines stay out of the records** (jysf, 2026-12-20, "Not
  now"). They are dropped with the `ExifTool` group, so a change in them
  does not show.
- **Evidence from the same run.** The `-H` listing already prints both
  lines, and `parse_stdout` drops them. Reading them costs no ExifTool run,
  and live parity's timing does not change.
- **Key exemptions by section, not by canonical input.** The replay and the
  sweep read sections, and three failing inputs have a byte-identical copy
  in `seed-audit`, so the table names all 30 sections.

## Goal

No inventory record or live inventory reading can pass unless ExifTool
read the file as its expected type, or the section is one of 30 pinned
rows. This holds for every record load and every live run, and it is shown
red.

## Non-Goals

- Part 3: the audit-presence judges, the mutation cut rows and the
  live-only tests on its backlog line.
- The two `real-shapes-canon-style-note-*-values.txt` records. They are
  `-T -n -s3` records of three Canon values that are non-empty in both, so
  an unread file cannot agree with them.
- Recording `[ExifTool] Warning` lines.
- Changing `parse_stdout`, `KNOWN_DIVERGENCES`, the command, any listing
  line, or the probe binary.

## Inputs

- `tests/support/inventory.rs`: `parse_stdout`, `Section`,
  `section_text`, `parse_record` (lines 400–1130).
- `tests/support/inventory_corpus.rs`: `Input::ext`, `inputs`, `distinct`,
  `is_not_run`, `canonical_key_of`.
- `examples/oracle_record.rs`: `record_inventory` (lines 783–880).
- `tests/inventory_oracle.rs`: `records`, `section_of`, `replay_all`,
  `live_lines`, `live_parity`, `shape_record`, `png_webp_record`.
- `tests/real_shapes.rs:65-93` and `:400-410`;
  `tests/mutation_oracle.rs:1600-1620` and `:2040-2060`.

## Outputs

- **`inventory.rs`:** `Evidence`, `evidence_of`, the `Section` fields, the
  parse and write, `INVENTORY_READ_FAILS` and the check function, which
  takes the section key, the expected type and the evidence.
- **`inventory_corpus.rs`:** the checked loader.
- **`oracle_record.rs`:** both inventory recorders write the evidence.
- **The tests:** the wiring, the sweep and the red tests.
- **The records:** `just oracle-record`, run once. The seven inventory
  records gain **1884 lines** (2 × 942), with 0 deleted, and no other
  record changes.
- `CHANGELOG.md` (Unreleased, test-only), and the STAGE-021 backlog line.

## Acceptance Criteria

- [x] **AC1, evidence:**
  - Every run section has exactly one `# filetype:` line and one `# error:`
    line, straight after `## name`. The 2 not-run sections have neither.
  - The re-record diff sums to `1884 0`, and every added line is an
    evidence line.
  - Every record round-trips through `parse_record` and `section_text`.
- [x] **AC2, exemptions:** `INVENTORY_READ_FAILS` holds the 30 rows.
  `inventory_read_fails_is_exactly_the_failed_readings` requires the set of
  run sections that are not read-succeeded to equal the table, field for
  field, and counts 942 run sections. Show by temporary edits that an extra
  row, a missing row, a changed field and a row moved to another section
  each fail.
- [x] **AC3, replay:** the checked loader fails, naming the section, for
  each of these:
  - a `jpg` section edited to `# filetype: txt`;
  - a `png` section edited to `# filetype: -`;
  - a section with its `# filetype:` line deleted;
  - a section with a duplicated `# error:` line;
  - a not-run section given `# filetype: tif`.
- [x] **AC4, the exempt rows are pinned:** editing
  `seed-audit/audit-empty-marker`'s `# error:` to `x` fails, naming it.
- [x] **AC5, an error on the right type fails:** a right-typed `png`
  section edited to `# error: File format error` fails, naming it.
  (Changed at verify round 1; it was a passing control.)
- [x] **AC6, live:**
  - The live check given a plain-text file named `.png` fails, naming
    `txt`.
  - `evidence_of` given a listing with two `FileTypeExtension` lines
    fails.
  - The live test skips loudly without ExifTool and fails under
    `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
  - The existing live parity and `real_shapes` live tests still pass.
- [x] **AC7, every load is checked:** a grep shows that every
  `inventory::parse_record`, `RECORD_DIR` read, `live_lines` and
  `COMMAND_ARGS` run in `tests/` and `examples/` goes through the checked
  loader or the live check, except the recorder (which writes) and
  `probe.rs` (rule 5). List each in the handback.
- [x] **AC8, nothing else moves:** no inventory diff, divergence, class
  count or mutation result changes.
- [x] **AC9, gates:**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` passes **on
    the final commit**, with 0 failed and 0 SKIP;
  - `just lint` and `cargo +stable clippy --all-targets -- -D warnings`
    pass;
  - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` pass.

## Failing Tests

All of these go in `tests/inventory_oracle.rs`:
- `inventory_read_fails_is_exactly_the_failed_readings` (AC2);
- `red_replay_jpg_read_as_txt`, `red_replay_png_with_no_type`,
  `red_replay_section_without_a_filetype`,
  `red_replay_duplicate_error` and `red_replay_not_run_with_evidence`
  (AC3);
- `red_exempt_row_must_match` (AC4);
- `red_replay_right_type_with_an_error` (AC5; added at verify round 1);
- `red_live_plain_text_png` and `red_evidence_of_duplicate_filetype`
  (AC6).

Each red test asserts the `inventory_read:` message, and is shown red with
only its own check disabled. That means one check at a time:
- the type comparison;
- the error check (added at verify round 1);
- the missing-line check;
- the duplicate check (record and `evidence_of`);
- the exemption match;
- the not-run check.

To disable a compound condition, wrap all of it: `if false && (a || b)`.

## Notes for the Implementer

- **Re-record once.** Then run
  `git diff --numstat tests/oracle-fixtures | awk '{a+=$1; d+=$2} END {print a, d}'`,
  which must print `1884 0`, and
  `git diff tests/oracle-fixtures | grep '^+[^+]' | grep -v '^+# \(filetype\|error\): '`,
  which must print nothing. If either fails, stop and report.
- **The failed set.** The 30 rows come from the design measurement. If the
  re-recorded records give any other set, stop and report; do not edit the
  table to match.
- **The probe crate** copies `inventory.rs` next to a generated binary, so
  the file must stay std plus `exif_core`. The checked loader belongs in
  `inventory_corpus.rs` or the test files, not in `inventory.rs`.
- **The last gate run is on the commit you hand back.** If you change code
  after a full-suite run, run the full suite again (lesson
  `builder-reruns-the-full-suite-after-its-last-change`).
- **ExifTool:** run it, never read its source, never pass `-m`, and put an
  alarm on every call.


## Changed at build

- `check_read` is two independent guards (a wrong type needs a row; a row must match field for field), so each check can be disabled alone.
- An extra test, `red_replay_section_without_an_error`: deleting `# filetype:` also makes the type wrong, so only a deleted `# error:` isolates the missing-line check.
- `Section.filetype` and `Section.error` are `Vec<String>`, so a record with duplicate lines still parses and the loader judges it; `ParseError` gains `Evidence`; `section_text` takes an `Option<&Evidence>`.
- `every_record_round_trips_with_its_evidence` added.

## Changed at verify round 1

- The verifier found that the design's 76 "right-typed readings with an `Error`" were `[ExifTool] Warning` values; no right-typed reading has an `Error` (it re-ran all 942 sections live). jysf chose "Require no Error" and "Not now" for recording `Warning` lines.
- The architect added the error check to `check_read` and turned `right_type_with_an_error_passes` into `red_replay_right_type_with_an_error`, shown red with only that check disabled (`04fb33a0`); the spec and CHANGELOG were corrected. Full suite 2424 passed, 0 failed, 0 SKIP on that commit.

## Changed at verify round 2

- Punch list, text only (`26e241a2`): the doc comment of `red_replay_section_without_an_error` still said only the missing-line check could fail it, and the spec's measurement still said 755. Round 3 approved.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Measure a tag by its tag column, never by searching the line's text. The design's scratch recorder counted "Error" inside `[ExifTool] Warning` values as 76 right-typed `Error` readings; jysf decided a rule on that number, and round 1 found none exist. Two more rounds followed (the fix, then a stale comment it left).

2. **Does any template, constraint, or decision need updating?**
   — Recorded in `guidance/signals.yaml`: new lesson `a-design-probe-matches-the-field-not-the-text` (N=1). `builder-reruns-the-full-suite-after-its-last-change` held this time (the builder ran the suite on its last code commit).

3. **Is there a follow-up spec I should write now before I forget?**
   — Part 3 is already in the backlog. jysf chose not to record `[ExifTool] Warning` lines for now ("Not now"); the backlog notes it.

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
   — none for library users (test-only). For the project: before, the inventory judge kept no evidence that ExifTool read any of its 942 run sections; after, every one carries its type and error, 912 are proven read as their expected type with no `Error`, and the 30 that are not are pinned field for field.
