---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-078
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
  related_specs: [SPEC-071, SPEC-073, SPEC-076]                # [SPEC-NNN]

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
value_link: "Infrastructure enabling STAGE-021's release gates: the PNG and WebP strip live tests cannot count an unread file as clean."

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
      handoff: HANDOFF-220
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 134723
      estimated_usd: null
      duration_minutes: 25
      recorded_at: 2026-12-20
      notes: "From the final task-notification usage: 134,723 subagent tokens, 1,473,588 ms (24.6 min, rounded up to 25). The builder estimated about 60 min."
    - cycle: verify
      handoff: HANDOFF-221
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 125719
      estimated_usd: null
      duration_minutes: 16
      recorded_at: 2026-12-20
      notes: "From the final task-notification usage: 125,719 subagent tokens, 922,703 ms (15.4 min, rounded up to 16)."
    - cycle: verify
      handoff: HANDOFF-222
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 79188
      estimated_usd: null
      duration_minutes: 14
      recorded_at: 2026-12-21
      notes: "From the final task-notification usage: 79,188 subagent tokens, 785,140 ms (13.1 min, rounded up to 14)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-21
      notes: "Main-loop, not separately metered (design, its 2732-reading measurement and probes, the round 1 doc fix and ship are counted in STAGE-021's orchestration cost at its close)."
  totals:
    tokens_total: 339630
    estimated_usd: 0.00
    session_count: 4
shipped_at: 2026-12-21
---

# SPEC-078: ExifTool read-succeeded check, part 3c: the PNG and WebP strip live tests

## Context

This is part 3c of STAGE-021's ExifTool read-succeeded work (jysf split part
3 into 3a–3e on 2026-12-20). It covers the two live strip tests that keep
no records:
- `tests/strip_png_live.rs`;
- `tests/strip_webp_live.rs`.

Every ExifTool reading in both goes through each file's `run(path)`
(`strip_png_live.rs:123`, `strip_webp_live.rs:165`). The one exception is
the WebP flags test's own `-s3 -RIFF:WebP_Flags` call, which is out of part
3. `run` passes `-a -u -G1 -H -s`, and `parse` keeps only each line's group
and name.

The judges count a tag as removed when the output no longer prints it. So
an output ExifTool could not read prints nothing, and counts as clean. In
the PNG fixtures test (`strict == false`), an unread input passes too. The
WebP judge's `has_error` only fails when the output has an `Error` and the
input did not.

## Measured at design (ExifTool 13.55, 2026-12-20)

- **Every reading is read-succeeded.** A scratch copy logged the
  `[File] FileTypeExtension` and `[ExifTool] Error` lines of every `run` in
  both files (every live test). That gave 2732 readings:
  - 488 PNG readings, all `png` with no `Error` line;
  - 2244 WebP readings, all `webp` with no `Error` line.
- **Under `-H` without `-n`, the type is lower case**, the same as
  `oracle::Family::ext()` (`png`, `webp`).
- **Failure shapes**, each probed as a file run through these flags:

  | File | Type line | `Error` line |
  |---|---|---|
  | plain text named `.png` (or `.webp`) | `txt` | none |
  | a PNG with a bad signature (`\x89PNX…`), named `.png` | none | `File format error` |
  | a valid PNG named `.webp` | `png` | none |

  So a check on `Error` alone misses two of the three shapes; the type line
  is the main check.
- **Damage inside a right-typed file is a `Warning`, not an `Error`.**
  `\x89PNG` plus garbage prints `PNG image did not start with IHDR`;
  `RIFF…WEBPxx` prints `Error reading RIFF file (corrupted?)` as a
  `Warning`. Both still read as their own type. `RIFF…WEBQ` also reads as
  `webp`, with no error. jysf chose not to record `Warning` lines (SPEC-075).

## The rule

1. **A shared helper in `tests/support/read_check.rs`:**
   `check_listing_read(label: &str, listing: &str, family: Family) ->
   Result<(), String>`. It takes the text of an `-a -u -G1 -H -s` listing
   and checks it.
   - **The type:** the listing has exactly one `[File]` line named
     `FileTypeExtension`. Its value is the type.
   - **The error:** take the `[ExifTool]` lines named `Error`. No such line
     means `-`; exactly one means its value; more than one fails.
   - **The decision:** the pair must pass `oracle::read_succeeded(type,
     error, family)`.
   - **Messages** start `check_read:`, and name `label`, the type and the
     error. A missing or doubled type line gets its own message.
   - **No exemption table:** no reading fails.
2. **Every reading is checked.** In each file, the reading goes through a
   new `try_listing(bytes, label) -> Result<Vec<Tag>, String>`. It writes the
   temporary file, runs ExifTool, applies `check_listing_read` to the
   decoded stdout before parsing, removes the file, and returns the tags or
   the message. `listing` becomes `try_listing(..).unwrap_or_else(|e|
   panic!("{e}"))`. Every other call (`run`'s callers) goes through it, so
   every input, baseline and output reading is checked.
   - Use `Family::Png` in `strip_png_live.rs` and `Family::Webp` in
     `strip_webp_live.rs`.
   - Both files gain `#[path = "support/read_check.rs"] mod read_check;`.
     Both already include `oracle` and `tools`.

## Decided at design (2026-12-20)

- **Read the type and error from the listing the test already makes.** The
  backlog line chose this, and it needs no extra ExifTool run.
  `-FileTypeExtension` and `Error` already appear in the
  `-a -u -G1 -H -s` output.
- **No count of readings.** The check sits on the only path a reading takes,
  and the red tests go through that path (`try_listing`). So disabling the
  check in either file fails that file's red tests, and there is no
  exemption set that could stay empty.

## Goal

Neither live strip test can count an output, input or baseline as clean, or
as decoded, unless ExifTool read it as its own type with no error. This is
shown red in each file.

## Non-Goals

- Parts 3d and 3e, and the WebP flags test (`-s3 -RIFF:WebP_Flags`).
- Recording `Warning` lines.
- Changing the judges, `has_error`, the shapes, the presets or the counts.

## Inputs

- `tests/support/read_check.rs` (SPEC-071, SPEC-076);
  `tests/support/oracle.rs` `read_succeeded` (`:2625`) and `Family`
  (`:2479`).
- `tests/strip_png_live.rs` and `tests/strip_webp_live.rs` (their `listing`,
  `run`, `parse` and `check`).

## Outputs

- `read_check::check_listing_read`.
- `try_listing` and the module line in each live file, and the red tests.
- `CHANGELOG.md` (Unreleased, test-only).
- No record changes.

## Acceptance Criteria

- [x] **AC1, every reading is checked:** a grep shows that every `run(` call
  in both files is inside `try_listing`, and that the flags test is the only
  other ExifTool call. List them in the handback.
- [x] **AC2, the helper's rule:** unit tests on listing text with no
  ExifTool:
  - one `png` type line and no `Error` line passes as `Family::Png`;
  - it fails as `Family::Webp`;
  - no type line fails;
  - two type lines fail;
  - a right type with an `Error` line fails;
  - two `Error` lines fail;
  - a `[ExifTool] Warning` line alone does not fail.
- [x] **AC3, red, live, through `try_listing`:**
  - in `strip_png_live.rs`: plain text fails, naming `txt`; a PNG with a bad
    signature fails, naming `File format error`;
  - in `strip_webp_live.rs`: plain text fails, naming `txt`; a valid PNG
    (`oracle_png`'s smallest fixture or `i3_shapes::with(&[])`) fails,
    naming `png`;
  - in each file, a control: a real strip output passes.

  These tests skip loudly without ExifTool and fail under
  `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
- [x] **AC4, nothing else moves:** every test in both files passes, and the
  printed counts (the PNG non-vacuous tag checks; the WebP checked, stripped
  and refused counts) are the same before and after. Report both.
- [x] **AC5, gates:**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` passes **on
    the commit handed back**, with 0 failed and 0 SKIP;
  - `just lint` and `cargo +stable clippy --all-targets -- -D warnings`
    pass;
  - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` pass.

## Failing Tests

- In `tests/support/read_check.rs`, or a test file that includes it: the
  AC2 unit tests.
- In `strip_png_live.rs`: `red_listing_plain_text_named_png`,
  `red_listing_bad_png_signature` and `listing_of_a_strip_output_reads`
  (the control).
- In `strip_webp_live.rs`: `red_listing_plain_text_named_webp`,
  `red_listing_png_named_webp` and `listing_of_a_strip_output_reads`.

**Red proofs.** Show each test red with only its own check disabled:
- the type comparison;
- the missing-type check;
- the doubled-type check;
- the error check;
- the doubled-error check;
- the `check_listing_read` call in each file's `try_listing`. Disabling the
  call must fail that file's live red tests.

To disable a compound condition, wrap all of it: `if false && (a || b)`.

## Notes for the Implementer

- **Stop and report** if any reading in the current tests fails the check.
  The design measured none, and there is no table to add a row to.
- **Match lines by their parts, not by searching the text.**
  - A line is `[Group]`, spaces, the tag ID (`-` or `0xHHHH`), the name,
    spaces, `: `, then the value.
  - Split it the way `parse` does. A value can itself contain the word
    `Error`; an `Error` in a value is not an `Error` line.
- **The last full-suite run is on the commit you hand back.**
- **ExifTool:** run it, never read its source, never pass `-m`, and put an
  alarm on every call.


## Changed at build

- `run` is folded into `try_listing` in each file; `listing` panics on its error.
- The seven AC2 unit tests live in `tests/strip_png_live.rs`, not `read_check.rs`, so they run once instead of in all 15 binaries that include it (verify accepted).
- `red_listing_bad_png_signature` is caught by both the missing-type and the error check (its file prints no type line and `File format error`); each check is isolated by its own unit test (verify accepted).
- Counts unchanged: PNG 3720 / 210 / 339 checks; WebP pinned 1488 (26 files, 124 strips, 6 refusals), carrier rows 670, case grid 2075 untouched checks. Times: PNG 5.7 s to 5.6 s; WebP 19.4 s to 19.1 s.

## Changed at verify round 1

- Punch item (text only): the module doc of `tests/support/read_check.rs` still described only the `-T` check; it now names `check_listing_read` (`5b3d836e`). Round 2 approved.
- Verify's note, recorded and not changed: no test pins the `[ExifTool]` group on the `Error` match (a `[PNG] - Error : Error` line in the unit fixture would); dropping it could only cause false failures.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — When a spec extends a shared support file, list its module doc in Outputs. The design named the new function but not the doc that lists what the file holds, and that cost a second verify round.

2. **Does any template, constraint, or decision need updating?**
   — No new signal: one text-only miss.

3. **Is there a follow-up spec I should write now before I forget?**
   — No: 3d and 3e are in the backlog.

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
   — none for library users (test-only). For the project: before, the PNG and WebP strip live tests counted an output ExifTool could not read as clean, since it printed nothing; now all 2732 readings must be the file's own type with no error, and plain text, a bad PNG signature and a PNG named `.webp` are each shown red.
