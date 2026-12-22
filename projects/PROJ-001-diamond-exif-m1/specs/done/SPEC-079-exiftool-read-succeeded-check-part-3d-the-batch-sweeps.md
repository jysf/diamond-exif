---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-079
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
  related_specs: [SPEC-074, SPEC-077, SPEC-078]                # [SPEC-NNN]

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
value_link: "Infrastructure enabling STAGE-021's release gates: the batch sweeps cannot count an unread file as decoding nothing or as not offset-carrying."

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
      handoff: HANDOFF-223
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 176057
      estimated_usd: null
      duration_minutes: 28
      recorded_at: 2026-12-21
      notes: "From the final task-notification usage: 176,057 subagent tokens, 1,659,531 ms (27.7 min, rounded up to 28)."
    - cycle: verify
      handoff: HANDOFF-224
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 184788
      estimated_usd: null
      duration_minutes: 17
      recorded_at: 2026-12-21
      notes: "From the final task-notification usage: 184,788 subagent tokens, 999,833 ms (16.7 min, rounded up to 17)."
    - cycle: verify
      handoff: HANDOFF-225
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 89351
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2026-12-22
      notes: "From the final task-notification usage: 89,351 subagent tokens, 734,418 ms (12.24 min, rounded up to 13)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-22
      notes: "Main-loop, not separately metered (frame, design, the round 1 fix b7535e9d and ship are counted in STAGE-021's orchestration cost at its close)."
  totals:
    tokens_total: 450196
    estimated_usd: 0.00
    session_count: 4
shipped_at: 2026-12-22
---

# SPEC-079: ExifTool read-succeeded check, part 3d: the batch sweeps

## Context

This is part 3d of STAGE-021's ExifTool read-succeeded work (jysf split part
3 into 3a–3e on 2026-12-20). It covers the three sweeps that run ExifTool
over a whole directory and split its output by `======== path` header:

1. **`tests/strip_png_sweep_live.rs`.**
   - `exiftool_over(dir, limit)` (`:229`, `-a -u -G1 -s`, then
     `sweep::parse_listing`) reads the type sweep's two batches `a/` and
     `b/` (`:277`).
   - The same function reads the keyword sweep's batch (`:523`).
2. **`tests/strip_webp_sweep_live.rs`.** One `-a -u -G1 -s -r` run over the
   sweep directory (`:156-162`), then `parse_listing`.
3. **`tests/exif_block_sweep_live.rs`.** The reader pass's `read` closure
   (`:372-377`, `-a -G1 -s -n -u`, then `read_listing`) reads `in/` and
   `zero/`.

`parse_listing` keeps each file's `Group:Name` keys; `read_listing` keeps
whole lines. Neither checks that ExifTool read the file. So in the strip
sweeps an unread file prints no new tag and counts as "decodes nothing". In
the reader pass, an unread source and its unread zeroed copy compare equal
and count as "not offset-carrying". Out of part 3: the writer pass (its
`Error:` lines on stderr are already classified and pinned) and the WebP
nested-RIFF test.

## Measured at design (ExifTool 13.55, 2026-12-20)

A scratch copy saved the raw output of every batch run in the three files.
For each `========` section, I took its `[File] FileTypeExtension` lines and
its `[ExifTool] Error` lines (by group and name):

| Batch | Files | Type | `Error` |
|---|---|---|---|
| PNG type sweep, `a/` | 14,566 | `png` | none |
| PNG type sweep, `b/` | 14,566 | `png` | none |
| PNG keyword sweep | 67 | `png` | none |
| WebP sweep | 21,601 | `webp` | none |
| reader pass, `in/` | 1,178 | 1,176 `TIF`, 2 `DNG` | none |
| reader pass, `zero/` | 1,178 | 1,176 `TIF`, 2 `DNG` | none |

- **Every section has exactly one type line.** Each count includes the
  batch's bare file.
- **The two `DNG` readings in each reader directory** are `exif_c612.tif`
  and `interop_c612.tif`. Those sources sweep tag 0xC612, `DNGVersion`, so
  ExifTool reads them as DNG. That is a correct reading, not a failure.
- **The reader pass passes `-n`, so its types are upper case** (`TIF`,
  `DNG`). The strip sweeps print lower case.
- **3c's probes apply to these batches too.** Text named `.png` prints `txt`
  and no `Error`; a PNG with a bad signature prints no type line and
  `File format error`; a PNG named `.webp` prints `png`. The type line is
  the main check.

## The rule

1. **A shared helper in `tests/support/sweep.rs`:**
   `check_batch_read(label: &str, stdout: &str, expected: &dyn Fn(&str) ->
   String) -> Result<usize, String>`.
   - Split `stdout` into sections by `======== ` header, naming each section
     by the part after the last `/`, as `parse_listing` does.
   - In each section, require exactly one `[File]` `FileTypeExtension` line
     whose value equals `expected(file name)`, and no `[ExifTool]` `Error`
     line.
   - Match lines by their group and name parts, as `parse_listing` splits
     them, never by searching the text.
   - Collect every failing file into one `Err` whose message starts
     `check_read:` and names `label`, each file, its type lines and its
     `Error` values. Otherwise return the number of sections checked.
2. **Each batch is checked before it is used:**
   - `strip_png_sweep_live.rs`: `exiftool_over` checks with `"png"` for
     every file, so both type-sweep batches and the keyword batch are
     covered.
   - `strip_webp_sweep_live.rs`: the sweep run checks with `"webp"`.
   - `exif_block_sweep_live.rs`: the reader pass checks `in/` and `zero/`
     with `"DNG"` for the two `c612` files and `"TIF"` for every other file.
     Pin the two names as a `const DNG_SOURCES: [&str; 2]`, with a comment
     citing `DNGVersion`.
3. **Count every file.** Each call site asserts that the count returned
   equals the number of files written to that batch. That is the bare file
   plus `codes × shapes` for the strip sweeps, and `keys.len()` for each
   reader directory. So a skipped check or a dropped section fails.
4. **Red tests drive the real code path.** Each file gets a function that
   runs ExifTool on a directory and returns `Result`: `try_exiftool_over`
   (PNG), `try_sweep_listing` (WebP) and `try_read_pass` (exif-block). The
   panicking call sites use it, and the red tests call it on a small
   directory.

## Decided at design (2026-12-20)

- **Per-file expected type, no exemption table.** No file fails. The two
  `DNG` readings are the right type for those sources, so they are written
  as the expected type, not exempted.
- **The keyword sweep is covered too.** It shares `exiftool_over`, so it is
  covered with no extra code; it was measured clean (67 files). The backlog
  had left it out of part 3, and this changes only that line.
- **No new ExifTool runs.** The check reads the lines each batch already
  prints.

## Goal

None of the three batch sweeps can count a file as "decodes nothing" or "not
offset-carrying" unless ExifTool read it as its expected type with no error.
Each check is shown red, and each batch is counted.

## Non-Goals

- Part 3e (`exif_block_order_sweep_live`).
- The writer pass and the WebP nested-RIFF test.
- Recording `Warning` lines.
- Changing any table, pin, shape, judge or printed count.

## Inputs

- `tests/support/sweep.rs` (`parse_listing`, `:61`).
- The three files' call sites listed in Context.
- `tests/support/read_check.rs` `check_listing_read` (SPEC-078), for the
  style of the line matching. Do not include it in the sweep binaries: it
  takes a single-file listing and a `Family`, and the reader pass's `-n`
  types are upper case.

## Outputs

- `sweep::check_batch_read`.
- The `try_*` functions, the checks and the counts in the three files.
- The red tests.
- `CHANGELOG.md` (Unreleased, test-only).
- The module docs of `tests/support/sweep.rs` and of each of the three test
  files: add a line naming the new check.
- No record changes.

## Acceptance Criteria

- [x] **AC1, every batch is checked and counted:** a grep shows each of the
  six batch runs (PNG `a/`, `b/` and keywords; WebP; reader `in/` and
  `zero/`) goes through `check_batch_read`, with its count asserted. List
  them in the handback with their counts. They must match the measured
  numbers.
- [x] **AC2, the helper's rule:** unit tests on listing text with no
  ExifTool, in `tests/exif_block_sweep_live.rs`'s unit-test section (so
  they run once, not in all seven binaries that include `sweep.rs`):
  - two sections of the right type pass and count 2;
  - a section of the wrong type fails, naming its file;
  - a section with no type line fails;
  - a section with two type lines fails;
  - a section with an `[ExifTool] Error` line fails;
  - a `[ExifTool] Warning` line does not fail;
  - a value containing `Error` does not fail, and neither does a
    `[PNG] Error` tag;
  - two failing sections are both named in one message;
  - the per-file `expected` closure is honoured (`DNG` for one name, `TIF`
    for another).
- [x] **AC3, red, live, through the `try_*` functions:**
  - **PNG:** a directory of a bare PNG and plain text named `.png` fails,
    naming the text file and `txt`; a PNG with a bad signature fails,
    naming `File format error`.
  - **WebP:** a directory with a PNG named `.webp` fails, naming `png`.
  - **exif-block:** `source((Exif, 0x0131))` written as `exif_c612.tif`
    fails (`TIF`, expected `DNG`); plain text named `exif_0131.tif` fails.
  - **Controls:** a correct small directory in each file passes, with its
    count.

  These tests skip loudly without ExifTool and fail under
  `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
- [x] **AC4, nothing else moves:** every test in the three files passes, and
  each printed line is the same before and after. Report both.
- [x] **AC5, gates:**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` passes **on
    the commit handed back**, with 0 failed and 0 SKIP;
  - `just lint` and `cargo +stable clippy --all-targets -- -D warnings`
    pass;
  - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` pass.

## Failing Tests

The AC2 unit tests and the AC3 live tests. Name them `batch_read_*` (unit
tests) and `red_batch_*` (live tests), plus one control per file.

**Red proofs.** Show each test red with only its own check disabled:
- the type comparison;
- the missing-type check;
- the doubled-type check;
- the error check;
- collecting every failure (stopping at the first one instead);
- the `DNG_SOURCES` rule (expect `TIF` everywhere);
- each call site's check;
- each call site's count assertion.

To disable a compound condition, wrap all of it: `if false && (a || b)`.
For a match arm, add a guard arm before it.

## Notes for the Implementer

- **Stop and report** if any file in the current sweeps fails the check, or
  if a count differs from the measured one. The design measured none, and
  there is no table to add a row to.
- **Speed.** These batches are large (up to 21,601 sections, over 20 MB of
  output). Parse in one pass. Report the three files' test times before and
  after.
- **The last full-suite run is on the commit you hand back.** If you commit
  after it, say so and say what that commit changes.
- **ExifTool:** run it, never read its source, never pass `-m`, and put an
  alarm on every call.


## Changed at build

- Each `try_*` function returns the listing together with its checked count,
  so the count asserts sit beside the existing ones without a second run.
- The red commit (`952d763f`, a stub helper) failed the sweeps as well as the
  new tests, as the design expected; green is `3e51400c`.
- The WebP red test uses a 67-byte `TINY_PNG` const (a real PNG named
  `.webp`), not a fixture file.
- The builder added an assert on the group field of the error line beyond the
  design's list; it holds on every batch.
- Each per-batch count assert was proved by running with the count minus one;
  every one failed alone.
- Times: PNG 37.33 → 38.27 s, WebP 23.18 → 24.74 s, exif-block 6.90 → 7.12 s.
- The full suite ran on `a46de0d6`; `076f5fd9` after it is docs only.

## Changed at verify round 1

- One punch item: `try_read_pass` decoded the reader-pass stdout inline instead
  of through `read_listing`, so SPEC-051's guard
  `read_listing_keeps_a_non_utf8_byte` no longer covered that pass. Fixed in
  `b7535e9d`: the listing comes from `read_listing` again; the guard was shown
  red by swapping its decode for `from_utf8_lossy`.
- Round 2 (HANDOFF-225) approved at `f646d80b`: guard red shown again, printed
  lines identical, full suite 2471 passed, 0 failed, 0 SKIP. Its note that
  `try_read_pass` now decodes stdout twice (harmless) is recorded, not changed.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Name the guarded helpers a call site already goes through in the design
   (here `read_listing`, guarded since SPEC-051), and require the refactor to
   keep them; the build routed around one while adding the check.

2. **Does any template, constraint, or decision need updating?**
   — Yes, recorded: lesson `a-refactor-keeps-its-call-sites-guards` (N=1) in
   `/guidance/signals.yaml`.

3. **Is there a follow-up spec I should write now before I forget?**
   — 3e (`exif_block_order_sweep_live`) is already in STAGE-021's backlog; no
   new spec.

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
   — none for library users (test-only); the six batch sweeps now check that
   ExifTool read all 75,156 files as the expected type with no Error, and count
   them, where before an unread file passed as decoding nothing.
