---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-080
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
  related_specs: [SPEC-077, SPEC-078, SPEC-079]                # [SPEC-NNN]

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
value_link: "Infrastructure enabling STAGE-021's release gates: the cross-order sweep cannot count an unread pair as not sensitive, nor pass an unread placed output."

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
  tokens_estimate: 320000
  sessions:
    - cycle: build
      handoff: HANDOFF-226
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 130219
      estimated_usd: null
      duration_minutes: 26
      recorded_at: 2026-12-23
      notes: "From the final task-notification usage: 130,219 subagent tokens, 1,559,313 ms (25.99 min, rounded up to 26)."
    - cycle: verify
      handoff: HANDOFF-227
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 125719
      estimated_usd: null
      duration_minutes: 15
      recorded_at: 2026-12-23
      notes: "From the final task-notification usage: 125,719 subagent tokens, 884,952 ms (14.75 min, rounded up to 15)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-23
      notes: "Main-loop, not separately metered (frame, design measurement and ship are counted in STAGE-021's orchestration cost at its close)."
  totals:
    tokens_total: 255938
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-23
---

# SPEC-080: ExifTool read-succeeded check, part 3e: the cross-order sweep

## Context

This is part 3e, the last part of STAGE-021's ExifTool read-succeeded work
(jysf split part 3 into 3a–3e on 2026-12-20). It covers
`tests/exif_block_order_sweep_live.rs`, the cross-order sweep of the
`ByteOrder` table (SPEC-041, AC9(b)).

The file reads ExifTool's JSON in two places, both through `read_all`
(`:382`). `read_all` runs `exiftool_json` (`:324`, `-j -n -b -a -G1 -u`) over
a chunk and falls back to one file at a time. It then runs `parse_json`
(`:239`):

1. **The sweep** (`cross_order_sweep_matches_byte_order_table`, `:464`) reads
   56,448 big-endian/little-endian pairs (112,896 files). A pair is
   *sensitive* when its two readings differ.
2. **The rule cases** (`rule_cases`, `:630`) read 624 pairs: a source and the
   library's own placed cross-order output. Each pair must read the same in
   the three block IFDs.

`parse_json` drops every `File:` key (`:285`). It keeps `ExifTool:Error`,
but an unread file has no tags, and an error appears on both files of a pair
alike. So:

- in the sweep, an unread pair compares equal and counts as "not
  sensitive";
- in the rule cases, an unread placed output compares equal to an unread
  source, and the library's output passes unread.

## Measured at design (ExifTool 13.55, 2026-12-23)

A scratch copy logged `File:FileTypeExtension`, `File:FileType` and
`ExifTool:Error` for each file `parse_json` read, before the `File:` keys
were dropped. The run took 36 s.

| Run | Files | `FileTypeExtension` | `Error` |
|---|---|---|---|
| sweep | 112,896 | 112,716 `TIF`, 180 `DNG` | none |
| rule cases | 1,248 | 1,248 `TIF` | none |

- **Each file name was read once.** The 114,144 names are unique, so no
  file was read twice or by the per-file fallback.
- **The 180 `DNG` readings** are DNGVersion, tag 0xC612, placed in the Exif
  IFD (ifd `0`, 90 files) or the Interop IFD (ifd `1`, 90 files).
  - Every pair of those triples reads `DNG`, both `be` and `le`, except
    type 2 (ASCII) with payloads 0, 1 and 6 (`cfa`, `oecf`, `dsd`).
  - Those three payloads begin with a NUL byte, so ExifTool reads an empty
    ASCII value and does not see a DNG. They read `TIF`: 2 IFDs × 3 payloads
    × 2 files = 12 files.
  - So: 0xC612 in ifd 0 or 1 reads `DNG` exactly when its stored value is
    not type 2 starting with a NUL. GPS's table has no 0xC612.
  - DNG is the right reading for a DNGVersion source, as in 3d, not a
    failure.
- **With `-j -n`, the values are upper case.** `parse_json` keeps each value
  as its raw JSON text, so the type is the text `"TIF"`, with its quotes.
- **Probes (the same flags, files named `.tif`):**

  | File | `FileTypeExtension` | `Error` |
  |---|---|---|
  | text | `"TXT"` | none |
  | a PNG signature with no IHDR | `"PNG"` | none (a `Warning`) |
  | an empty file | none | `"File is empty"` |
  | 4 bytes `MM\0*` | none | `"File format error"` |

  The type is the main check. As in 2d, a `Warning` is not recorded.

## The rule

1. **`parse_json` also returns each file's reading.**
   - Before the `retain` that drops `File:` keys, take the file's
     `File:FileTypeExtension` value (raw JSON text, or `-` when absent). Take
     its `ExifTool:Error` value too (raw JSON text, or `-`).
   - Return them beside the existing per-file map, keyed by the same file
     name. A struct is fine, for example
     `Reading { filetype: String, error: String }`.
   - Match keys by the whole key text (`"File:FileTypeExtension"`,
     `"ExifTool:Error"`). Never search in values.
   - The tag maps and every comparison stay exactly as they are.
2. **`read_all` returns the readings too,** from the batch run and from the
   per-file fallback alike. The JSON still comes from `exiftool_json`, so
   `json_text` (guarded by `json_text_refuses_a_non_utf8_byte`) still
   decodes every run. Do not decode or parse ExifTool's output anywhere
   else.
3. **A check on one reading,** `check_reading(name, reading, expected:
   &str) -> Option<String>`. It passes when `filetype` equals `expected`
   (JSON text, with quotes) and `error` is `-`. Otherwise it returns a
   message starting `check_read:` that names the file, its type and its
   error.
4. **The expected type,** `expected_type(triple, value: &[u8]) -> &'static
   str`, where `value` is the stored value of that file.
   - It returns `"\"DNG\""` when the tag is 0xC612, the ifd is 0 or 1, and
     the value is not type 2 starting with byte 0.
   - It returns `"\"TIF\""` otherwise.
   - Put a comment on it citing DNGVersion and the design's 180/12 counts.
5. **Both runs check every file and count it:**
   - **The sweep:** check `be` and `le` of every pair (each with its own
     stored value). Failures go to `problems`. Assert the files checked
     equal `pairs.len() * 2` (112,896), and that the files expected `DNG`
     equal 180.
   - **The rule cases:** check the source and the placed output of every
     case, both `"\"TIF\""`. Failures go to `bad`. Assert the files checked
     equal `cases.len() * 2` (1,248).
   - A missing reading for a file is a failure, as a missing listing is
     today.
6. **Red tests drive the real path.** Add a function, for example
   `try_read(paths, expected: &dyn Fn(&str) -> &'static str) ->
   Result<usize, String>`. It calls `read_all` and checks each named file's
   reading. The red tests call it on a small directory.

## Decided at design (2026-12-23)

- **A rule for the expected type, not a list of files.** No file fails.
  The 180 `DNG` readings are the right type for their sources, so the
  expected type is derived from the triple and the stored value. The counts
  pin it: 180 DNG files in the sweep, none in the rule cases.
- **No new ExifTool runs.** The check reads the keys each run already
  prints.
- **The rule cases are covered too.** Their placed output is the library's
  own written file, so an unread one must not pass.

## Goal

Neither the sweep nor the rule cases can count a pair as "not sensitive" or
"reads the same" unless ExifTool read both files as their expected type with
no error. Each check is shown red, and both runs are counted.

## Non-Goals

- Recording `Warning` values.
- Changing the sweep's tables, the sensitive set, the tolerance rule or any
  printed count.
- The other STAGE-021 backlog items.

## Inputs

- `tests/exif_block_order_sweep_live.rs`: `parse_json` (`:239`),
  `exiftool_json` (`:324`), `read_all` (`:382`), the sweep (`:464`), and
  `rule_cases` (`:630`).
- **Guarded helpers the change must keep using:**
  - `exif_block_judge::json_text`, guarded by
    `json_text_refuses_a_non_utf8_byte` and
    `json_text_passes_valid_json_unchanged` in this file;
  - `exiftool_json`'s complete-array check (`:347`).

  Every ExifTool run still goes through `exiftool_json`, then `parse_json`.
- `tests/support/sweep.rs` `check_batch_read` (SPEC-079), for the style of
  the message. It is not used here: this file reads JSON, not `========`
  sections.

## Outputs

- In `tests/exif_block_order_sweep_live.rs`:
  - the readings from `parse_json` and `read_all`;
  - `check_reading`, `expected_type` and `try_read`;
  - the checks and counts in both runs;
  - the unit and red tests;
  - the module doc: add a paragraph naming the read-succeeded check and its
    counts.
- `CHANGELOG.md` (Unreleased, test-only).
- No other file changes.

## Acceptance Criteria

- [x] **AC1, both runs are checked and counted:** a grep shows the sweep and
  `rule_cases` call `check_reading` for every file, with the counts
  asserted (112,896 with 180 `DNG`; 1,248). Report the printed counts in the
  handback.
- [x] **AC2, the rule, unit tests with no ExifTool** (named
  `read_check_*`):
  - JSON for two files of type `"TIF"` and no error gives two passing
    readings;
  - a file with `"File:FileTypeExtension": "TXT"` fails, naming the file
    and `"TXT"`;
  - a file with no `File:FileTypeExtension` fails;
  - a file with `"ExifTool:Error": "File format error"` fails, naming the
    error;
  - a file with `"ExifTool:Warning"` and the right type passes;
  - a value containing `Error` passes, and so does a key such as
    `"IFD0:Error"` (a tag in another group);
  - `parse_json`'s tag map for a file is unchanged by the readings: the
    `File:` keys are still dropped;
  - `expected_type`:
    - `"\"DNG\""` for `(0, 0xC612, 1)` and `(1, 0xC612, 2)` with a value
      starting `1`;
    - `"\"TIF\""` for `(0, 0xC612, 2)` with a value starting `0`, for
      `(2, 0x001B, 7)`, and for `(0, 0x0131, 2)`.
- [x] **AC3, red, live, through `try_read`:**
  - plain text named `.tif` fails, naming `"TXT"`;
  - an empty file named `.tif` fails, naming `"File is empty"`;
  - a one-entry source of 0x0131 named as the sweep names it, with an
    expected type of `"\"DNG\""`, fails, naming `"TIF"`;
  - **control:** two one-entry sources (0x0131 type 2, and 0xC612 type 1)
    pass, with a count of 2 and the expected types `"\"TIF\""` and
    `"\"DNG\""`.

  These tests skip loudly without ExifTool and fail under
  `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
- [x] **AC4, nothing else moves:** every test in the file passes, and the
  sweep's and the rule cases' printed lines are the same before and after.
  Report both.
- [x] **AC5, gates:**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` passes **on
    the commit handed back**, with 0 failed and 0 SKIP. Rerun it after your
    last code change;
  - `just lint` and `cargo +stable clippy --all-targets -- -D warnings`
    pass;
  - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` pass.

## Failing Tests

The AC2 unit tests (`read_check_*`) and the AC3 live tests (`red_read_*`
plus one control).

**Red proofs.** Show each test red with only its own check disabled:
- the type comparison;
- the missing-type case (absent must not equal the expected type);
- the error check;
- `expected_type`'s DNG rule (return TIF always), and its NUL exception
  (drop it);
- the sweep's call and the rule cases' call (skip one file in each);
- each count assertion (the count minus one);
- the 180 `DNG` assertion.

To disable a compound condition, wrap all of it: `if false && (a || b)`.
For a match arm, add a guard arm before it. Each red proof must trip only
its own check (`a-red-test-must-trip-only-its-own-check`).

## Notes for the Implementer

- **Stop and report** if any file in the current runs fails the check, or if
  a count differs from the design's.
- **Keep `parse_json` as the only parser** and `exiftool_json` as the only
  runner. A refactor that decodes output inline drops the guards listed in
  Inputs (`a-refactor-keeps-its-call-sites-guards`, SPEC-079).
- ExifTool: run it, never read its source, never pass `-m`, and put an alarm
  on every call (`perl -e 'alarm N; exec @ARGV' --`; macOS has no
  `timeout`).
- The file takes about 36 s with ExifTool; the full suite takes about
  12 min.


## Changed at build

- `parse_json` returns `(Listing, Readings)`, with type aliases and `TIF` /
  `DNG` constants; the tag maps are unchanged.
- The sweep's read-check failures travel in its existing `missing` vector,
  kept under their `check_read:` prefix rather than re-prefixed
  `no listing for`.
- Two new printed lines give the counts (`read check: 112896 files ...
  (180 DNG)`, `rule cases read check: 1248 files ...`); the three existing
  lines are unchanged.
- The red commit (`fcf3fe13`) failed 7 tests; green is `e9103b7e`. The
  file's time went from 28.89 s to 27.60 s.
- The full suite ran on `b228a629` (2483 passed, 0 failed, 0 SKIP);
  `6fe5d74e` after it is docs only.

## Changed at verify

- Approved in round 1 (HANDOFF-227) at `58c982f2`. The verifier planted
  every listed fault, and four of its own: the reading taken after the
  `retain`, the per-file fallback dropping readings, the fallback keeping
  them (a green control), and a lossy `json_text`.
- Two observations, recorded and not changed:
  1. Each file is counted before its reading is looked up, so a fault that
     skipped only the `check_reading` call would keep the count right.
     Counting inside the lookup would close it.
  2. Predates this spec: a lossy decode written into `exiftool_json` in
     place of its `json_text` call keeps every test green, because the
     guard tests the helper, not its call site.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Say where a count is taken: a count that goes up beside the check, not
   inside it, proves the loop ran but not that each check did.

2. **Does any template, constraint, or decision need updating?**
   — No new signal. The verifier's second observation (a guard on a helper
   does not guard its call site) is noted against
   `a-refactor-keeps-its-call-sites-guards` without changing its N.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. 3e closes the read-succeeded series; the two
   observations are optional follow-ups for STAGE-021's close.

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
   — none for library users (test-only); the cross-order sweep now checks
   that ExifTool read all 112,896 sweep files (180 as DNG) and 1,248
   rule-case files as their expected type with no Error, where before an
   unread pair counted as not sensitive.
