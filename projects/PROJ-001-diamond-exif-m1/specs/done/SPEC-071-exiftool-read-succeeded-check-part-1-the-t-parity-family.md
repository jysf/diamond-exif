---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-071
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
  verify_rounds: [punch-list, approved]  # every verify outcome, oldest first, appended by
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
  related_specs: [SPEC-058]        # [SPEC-NNN]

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
value_link: "The parity claim STAGE-021 puts in the README rests on the -T judges; after this, none of them can pass on a file ExifTool did not read."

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
      handoff: HANDOFF-203
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 227252
      estimated_usd: null
      duration_minutes: 40
      recorded_at: 2026-12-19
      notes: "From the final task-notification usage: 227,252 subagent tokens, 2,356,208 ms (39.3 min, rounded up to 40)."
    - cycle: verify
      handoff: HANDOFF-204
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 160122
      estimated_usd: null
      duration_minutes: 14
      recorded_at: 2026-12-19
      notes: "From the final task-notification usage: 160,122 subagent tokens, 831,299 ms (13.9 min, rounded up to 14); the agent wrote 45 before the orchestrator recorded it."
    - cycle: verify
      handoff: HANDOFF-205
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 106093
      estimated_usd: null
      duration_minutes: 14
      recorded_at: 2026-12-19
      notes: "From the final task-notification usage: 106,093 subagent tokens, 785,586 ms (13.1 min, rounded up to 14)."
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
    tokens_total: 493467
    estimated_usd: 0.00
    session_count: 4
shipped_at: 2026-12-19
---

# SPEC-071: ExifTool read-succeeded check, part 1: the -T parity family

## Context

This is STAGE-021's third backlog item. It began as one [S] item, "ExifTool
absence judges". On 2026-12-19 the design sweep found 15 judges that can pass
when ExifTool could not read the file at all, and jysf split the item into
three specs. This is part 1. Part 2 covers the strip-side judges, and part 3
covers audit presence and the mutation cut rows.

The cause is in `tests/support/oracle.rs:303`, where `(None, None)` counts as
agreement. Every `-T` parity judge is built on that rule:
- `jpeg_oracle`, `png_oracle`, `webp_oracle` and `heic_oracle`;
- `metadata_oracle`, for TIFF.

`tests/support/tools.rs` ignores ExifTool's exit status on purpose, because
hostile seeds are meant to fail. As a result, a reading where ExifTool read
nothing looks the same as a file whose tags are absent. SPEC-058 fixed its own
judge with a read-succeeded check (`passthrough_shapes::read_file`). The `-T`
family has none.

## Measured at design (ExifTool 13.55, 2026-12-19)

- **An unreadable file looks like an empty one.** On a file ExifTool cannot
  read, `exiftool -T -n -s3 <selectors>` prints `-` for every selector, the
  same as for a readable file with no such tags.
  - Plain text named `.jpg`, `.heic` or `.tif` exits 0, writes nothing to
    stderr, and is read as `txt`.
  - Random bytes and an empty file exit 1, with `Error: File format error`
    or `Error: File is empty`.
- **The committed records.** There are 808 records in
  `tests/oracle-fixtures/exiftool/`.
  - 438 of them are all `-`.
  - 265 of those 438 have no `# stderr:` line, so nothing shows that
    ExifTool read the file.
  - TIFF `-T` records never keep stderr.
- **Every reading the recorder makes.** A scratch copy of `tools.rs` was
  changed to log `exiftool -T -FileTypeExtension -Error` for each `-T` run
  that `just oracle-record` made: 804 readings. A reading is called
  *read-succeeded* when ExifTool's `FileTypeExtension` is the family's type
  and it prints no `Error`. The family types are `jpg`, `png`, `webp`,
  `heic` and `tif`.
  - 790 of the 804 readings are read-succeeded. The input's own file name
    does not matter: many fixtures are run with no extension, and ExifTool
    names the type from the content.
  - The other **14** are listed in the table below. Five of them still print
    values, so a failed read is not always an empty one.

| Record | `FileTypeExtension` | `Error` | Values printed |
|---|---|---|---|
| `jpeg-seed-soi-only` | `-` | Unknown file type | none |
| `png-seed-bad-signature` | `-` | Unknown file type | none |
| `png-seed-truncated-signature` | `txt` | – | none |
| `ifd0-offset-zero` | `-` | Unknown file type | none |
| `truncated-header` | `-` | Unknown file type | none |
| `webp-header-11-bytes` | `-` | File format error | none |
| `webp-seed-bad-magic` | `-` | File format error | none |
| `webp-seed-short-11` | `-` | File format error | none |
| `webp-header-rifx` | `-` | – (exit 0, silent) | Make |
| `webp-header-wave` | `wav` | – | Make |
| `webp-header-avi` | `avi` | – | Make |
| `webp-seed-form-avi` | `avi` | – | none |
| `heic-brand-avif` | `avif` | – | many |
| `heic-seed-brand-avif` | `avif` | – | none |

  `two-hop-cycle` (TIFF) is not run: its record has an `# outcome:` line.
  `webp-header-rifx` shows why the type check is needed. ExifTool exits 0,
  prints no error, and names no file type.
- **The seeds on their own.** ExifTool was run on all 456 seeds in
  `fuzz/seeds/{jpeg_segments,png_chunks,webp_riff,heic_boxes,tiff_ifd}`, each
  under the extension its oracle uses. 446 read as their own type
  (229 + 61 + 70 + 33 + 53). Of the other 10, nine are seeds already in the
  table above. The tenth is `two-hop-cycle`, which stalls ExifTool.

## The rule

1. **Evidence in the record.** The recorder writes two more header lines in
   every `-T` record it makes for these five families. Both come from one
   extra run, `exiftool -T -FileTypeExtension -Error <file>`, on the same
   file:
   - `# filetype: <FileTypeExtension>`, which is `-` when ExifTool names no
     type;
   - `# error: <Error>`, which is `-` when there is none.

   No other line changes. `tools::Record` gains `filetype: Option<String>`
   and `error: Option<String>`, and `parse_record` reads them. Records
   without the lines, in other directories, still parse.
2. **Read-succeeded.** A reading is read-succeeded when `filetype` equals
   the family's type (`jpg`, `png`, `webp`, `heic` or `tif`) and `error` is
   `-`. That is the measured rule. The exit status is not used: the type and
   the `Error` line together decide.
3. **Exemptions.** A reading that is not read-succeeded is allowed only if
   its record is in `READ_FAILS`, a new table in `tests/support/oracle.rs`.
   - The table has one row per record above: the record name, the expected
     `filetype`, the expected `error`, and a reason.
   - An exempt record must match its row exactly.
   - The table is exact. A test over every record in the five families
     requires the set of non-read-succeeded records to equal the table's
     names, so the table can neither grow nor rot.
4. **Every reading is checked.**
   - The replay path: each judge's `read_record` (or one shared loader)
     calls `tools::check_read(&record, family)` before any comparison.
     `check_read` fails on a reading that is neither read-succeeded nor
     exempt, naming the record, its `filetype` and its `error`.
   - The live path: each live test runs the evidence command on its input
     and applies the same check. The live evidence must equal the record's
     evidence.
5. **`(None, None)` is unchanged in `oracle.rs`.** Rule 4 makes it sound,
   because every reading it compares has already been proven
   read-succeeded, or is a named, pinned exemption.

## Decided at design (2026-12-19)

- **Split into three specs**, as jysf chose, with this one first.
- **The type and the `Error` line, not the exit status.** This follows the
  measurements. `webp-header-rifx` exits 0 without reading the file, so exit
  status alone would miss it. The hostile seeds that exit 1 are named in
  `READ_FAILS` anyway.
- **Gate at the reading, not in `diff`.** This keeps `oracle.rs`'s
  comparison and every existing pin as they are, and puts the check at the
  one place each judge gets its data.
- **TIFF records gain `# error:`, not stderr.** The `Error` line is the
  evidence that matters. Keeping TIFF stderr is part 2's question, where the
  strip judges read warnings.

## Goal

No `-T` parity judge can pass on a reading where ExifTool did not read the
file, unless that reading is one of 14 named, pinned exemptions. The check
runs on both the committed-record path and the live path, and it is shown red
on an unreadable output in each of the five judges.

## Non-Goals

- Part 2 (strip, strip-TIFF, i3, exif-block, inventory) and part 3 (audit
  presence, mutation cut rows), even though they read the same records.
- Changing `oracle::diff`, the selectors, or any value or warning in any
  record.
- Reading or trusting ExifTool's exit status.
- Records outside `tests/oracle-fixtures/exiftool/`.

## Inputs

- `tests/support/tools.rs`: `Record`, `parse_record`, `record_text`,
  `run_exiftool*` and `run_tool`.
- `examples/oracle_record.rs`, lines 120–210: where the five families'
  `-T` records are written.
- `tests/support/oracle.rs:290–310`: `diff`, for context only.
- `read_record` in `tests/jpeg_oracle.rs:50`, `png_oracle.rs:50`,
  `webp_oracle.rs:57`, `heic_oracle.rs:53` and `metadata_oracle.rs:38`.
- Each file's live test, and its other `parse_record` call sites:
  `png_oracle.rs:1278`, `webp_oracle.rs:1356` and `heic_oracle.rs:1358`.
- `tests/support/passthrough_shapes.rs::read_file`, SPEC-058's check, as
  the model.

## Outputs

- **`tests/support/tools.rs`:**
  - the `Record` fields;
  - `parse_record`;
  - `record_text` gains the two lines, or a sibling function does;
  - `exiftool_evidence(path) -> Result<(String, String), ToolError>`;
  - `check_read(&Record, family) -> Result<(), String>`.
- **`tests/support/oracle.rs`:** `READ_FAILS` and a `Family` type, if one
  does not exist.
- **`examples/oracle_record.rs`:** writes the evidence lines for the five
  families.
- **The records:** `just oracle-record` re-records every record. In the five
  families' records, the only change is the two new header lines.
  `git diff` must show additions only, and only lines starting `# filetype:`
  or `# error:`.
- **The five oracle test files:** the check at each load and in each live
  path, plus the red tests.
- **`CHANGELOG.md`**, under Unreleased (a test-only change), and the
  STAGE-021 backlog line.

## Acceptance Criteria

- [x] **AC1, evidence:** every `-T` record of the five families has exactly
  one `# filetype:` line and one `# error:` line, and the re-record diff is
  additions of those lines only. The 790 read-succeeded records show the
  family type and `-`.
- [x] **AC2, exemptions:** `READ_FAILS` holds exactly the 14 records in the
  table, with the `filetype` and `error` measured above.
  `read_fails_is_exactly_the_failed_readings` sweeps every record of the
  five families and requires the set of readings that are not read-succeeded
  to equal the table's names, with the fields matching.
- [x] **AC3, replay:** every judge's replay path calls `check_read` on every
  record it loads. A record edited in memory to `# filetype: txt` (one that
  is not exempt) makes that judge fail, naming the record. There is one red
  test per judge.
- [x] **AC4, live:**
  - Every live test checks its input's live evidence, and requires it to
    equal the record's.
  - A plain-text file written under the family's type makes each judge's
    live check fail. That is five red tests, which skip loudly without
    ExifTool and fail under `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
  - One more red test: random bytes (`Error: File format error`) for one
    family.
- [x] **AC5, an exempt record stays pinned:** editing `webp-header-rifx`'s
  `# error:` to `Error: x` fails, naming it. So does deleting its
  `# filetype:` line.
- [x] **AC6, nothing else moves:** no comparison result, pin or warning
  table changes, and the full suite passes with the same count plus the new
  tests.
- [x] **AC7, gates:**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` passes, with
    0 failed and 0 SKIP;
  - `just lint` passes, **and** `cargo +stable clippy --all-targets -- -D
    warnings` (signal `builder-gates-must-run-on-the-pinned-toolchain`);
  - `cargo fmt --check` and `just validate` pass.

## Failing Tests

- `tests/jpeg_oracle.rs`, `png_oracle.rs`, `webp_oracle.rs`,
  `heic_oracle.rs` and `metadata_oracle.rs`, each with:
  - `red_replay_a_record_read_as_txt`: one non-exempt record of that family,
    with `# filetype:` edited to `txt`, fails `check_read`, naming the
    record. Before the edit, the same record passes `check_read`.
  - `red_live_plain_text_under_the_family_type`: a plain-text file named
    with the family's extension fails the live check. The failure names
    `txt`.
- `tests/webp_oracle.rs`:
  - `red_exempt_record_must_match_its_row` (AC5), two edits;
  - `red_live_random_bytes_read_as_an_error` (`Error: File format error`).
- `tests/heic_oracle.rs`, or one shared place:
  `read_fails_is_exactly_the_failed_readings` (AC2).

Signal `a-red-test-must-trip-only-its-own-check` applies: each red test
asserts the `check_read` message itself, not just any failure. The builder
shows each red test failing with `check_read` disabled.

## Notes for the Implementer

- **Re-record once** with `just oracle-record`, then run
  `git diff --stat tests/oracle-fixtures` and
  `git diff tests/oracle-fixtures | grep '^[-+][^-+]' | grep -v '^+# \(filetype\|error\): '`.
  The second command must print nothing. If it prints anything, stop and
  report.
- **Expected-to-move tests.** Any test that compares a record's header or
  its full text to a regenerated one may need the new lines. List each in the
  handback. Any other test that moves means you stop and report.
- **ExifTool:** run it, never read its source, never pass `-m`, and put an
  alarm on every call.
- **Design scratch:** the 804-reading log is
  `/private/tmp/claude-501/absence/rec.log`, and the scratch worktree is
  `/private/tmp/claude-501/mutabs`. They are for comparison only; do not
  copy them.


## Changed at build

- `check_read` and `check_live_read` live in `tests/support/read_check.rs`, not `tools.rs`: the mutation probe crates copy `oracle.rs` and have no `tools`. `Family`, `READ_FAILS` and `check_evidence` stay in `oracle.rs`.
- The three `*-warnings.txt` loads (`png_oracle.rs`, `webp_oracle.rs`, `heic_oracle.rs`) are not checked: those records are `-a -G1 ... -Warning -Error` runs, not `-T` readings, and carry no evidence lines.
- The family is chosen from the record name's prefix, because the container-independence tests read bare TIFF records from the four container judges.
- Three whole-record hash tests (`jpeg_oracle`, `budget_oracle`, `inventory_oracle`) hash records through `tools::without_evidence`; no hash value changed.
- **The count:** the design's 804 readings include 2 records outside `tests/oracle-fixtures/exiftool/` (`canon-style-note` and `canon-style-note-moved`, in `exiftool-inventory/`, out of scope). 802 records carry the evidence lines: 788 read-succeeded plus the 14 in the table.

## Changed at verify round 1

Verify round 1 (HANDOFF-204) returned a punch list of two items. Both were fixed by the architect:
- **P1:** the "live evidence equals the record's" half of `check_live_read` had no red test. `red_live_evidence_must_equal_the_record` was added to `tests/webp_oracle.rs` and to its skip-is-loud list. It runs the real `webp-exif-basic` fixture against that record, first unedited (it passes), then with `error` edited to `File format error`. It asserts `check_read`, the name and `stale`. Shown red with the whole equality condition disabled (`if false && (...)`), and green restored.
- **P2:** `CHANGELOG.md` and the doc comments in the five judges and `examples/oracle_record.rs` named `oracle::check_read`; they now name `read_check::check_read` and `read_check::check_live_read`.


## Changed at ship

- The STAGE-021 backlog line now describes the rule as built (the type and the `Error` line, checked in `read_check.rs`), not the design-time approach (exit status and stderr, in `tools.rs`), per verify round 1.
- Verify round 2's non-blocking note: the new red test edits only `error`, so the `filetype` half of the equality has no red test of its own. A stale non-family `filetype` on a non-exempt record is still caught by the replay `check_read`. Left as is.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — List every half of every check at design and name the red test for each. The live check has two halves (read-succeeded, and live evidence equals the record's); the spec gave the first five red tests and the second none, and round 1 caught it. Also: when disabling a compound condition to prove a test red, wrap the whole condition (`if false && (a || b)`); my first attempt left `|| b` live and the test looked broken.

2. **Does any template, constraint, or decision need updating?**
   — Recorded in `guidance/signals.yaml`: `a-red-test-must-trip-only-its-own-check` goes to N=2 (a check half with no red test at all is the same failure: nothing shows that check red). No template or decision change.

3. **Is there a follow-up spec I should write now before I forget?**
   — Already in the backlog: part 2 (the strip-side judges) and part 3 (audit presence and the mutation cut rows). The build also found that `budget_oracle`, the `audit_*_oracle` files and the `*_mutation_oracle` files call `tools::parse_record` on these records without checking them; part 3's scope must include them.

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
   — none for library users (test-only). For the project: before, a `-T` parity judge passed whenever both sides were absent, including on the 14 readings where ExifTool read nothing or read another type; after, every one of the 802 records and every live run must show ExifTool read the file as its family, or be one of 14 pinned exemptions.
