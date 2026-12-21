---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-223
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-21
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-079

project:
  id: PROJ-001
  stage: STAGE-021
repo:
  id: diamond-exif

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed
  agent: claude-sonnet-5-5
  verdict: null
  basis: agent-result
  tokens_total: 176057
  estimated_usd: null
  duration_minutes: 28
  branch: spec/exiftool-absence-judges-3d
  pr: null
  completed_at: 2026-12-21
  notes: "From the final task-notification usage: 176,057 subagent tokens, 1,659,531 ms (27.7 min, rounded up to 28)."
  synced_at: 2026-12-21
---

# HANDOFF-223: ExifTool read-succeeded check, part 3d: the batch sweeps (SPEC-079) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-079 to `claude-sonnet-5-5`
(implementer) for **build**. The change is test-only, with no record change:
- a new `sweep::check_batch_read` checks each `========` section of a
  batch listing for one `[File] FileTypeExtension` line of the expected
  type and no `[ExifTool] Error` line, and returns the count;
- the six batch runs of `tests/strip_png_sweep_live.rs`,
  `tests/strip_webp_sweep_live.rs` and `tests/exif_block_sweep_live.rs`
  use it, each with its count asserted;
- `try_*` functions for live red tests, and unit tests.

Build it red, then green.

- **Branch:** `spec/exiftool-absence-judges-3d`, from `origin/main`
  `c165c82a` plus the SPEC-079 design. Open no PR.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-079-exiftool-read-succeeded-check-part-3d-the-batch-sweeps.md`. Its "Measured at design" (with the counts) and
     "The rule" are binding;
  3. `tests/support/sweep.rs`;
  4. the three test files around the call sites the spec cites;
  5. `tests/support/read_check.rs` `check_listing_read`, for the
     line-matching style only.

## Work order

1. **Red.** Add the Failing Tests, with `check_batch_read` stubbed to
   return `Ok(0)`. Commit this alone as red, and show the failures.
2. **Green.** Write the helper, the `try_*` functions, the call-site checks
   and the counts. Record each file's printed lines and test time before and
   after (AC4).
3. **Red proofs.** Disable one check at a time, as the spec's list gives:
   the type comparison, the missing-type check, the doubled-type check, the
   error check, collecting every failure, the `DNG_SOURCES` rule, each call
   site's check and each call site's count.
   - Show that each test fails only under its own check, at its own
     assertion.
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`. For a match arm, add a guard arm before it.
   - Restore each change, and report the table.
4. **Full suite and gates** (AC5), on the commit you hand back.

## Stop and report

Stop and report, rather than working around it, if:
- any file in the current sweeps fails the check;
- a count differs from the spec's measured number;
- a printed line moves;
- a guard test objects to the new parser.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put
  an alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec079-build/`. Never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- The full suite takes about 12 minutes; run it in the background. **The
  last full-suite run must be on the exact commit you hand back.** If you
  commit after it (even the handback), say so and say what that commit
  changes.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

Part 3e, the writer pass, the WebP nested-RIFF test, recording `Warning`
lines, and any change to a table, pin, shape, judge or printed count.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null`
     and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill `## Handback

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges-3d`, no PR (as instructed).
- **Completed at:** 2026-12-21
- **All acceptance criteria met?** yes. No stop condition was hit: every
  batch passed the check, every count matched the spec's measured number, no
  printed line moved, no guard test objected.

**Commits**

1. `952d763f` red: `check_batch_read` stubbed to `Ok(0)`, with the `try_*`
   functions, the call sites with their counts, the `batch_read_*` unit tests
   and the `red_batch_*` live tests and controls. Failures: exif-block file 13
   (the 9 unit tests, `red_batch_tif_where_dng_is_expected`,
   `red_batch_text_named_tif`, `batch_of_real_sources_is_read_and_counted`,
   and the sweep itself at `in/: files checked`, left 0 right 1178); WebP file 3
   (`red_batch_png_named_webp`, the control, the sweep at left 0 right 21601);
   PNG file 7 (the two red tests, the control, the type sweep at `batch a`
   left 0 right 14566, the keyword batch left 0 right 67, and the two other
   tests that share those batches).
2. `3e51400c` green: the helper, docs and CHANGELOG.
3. A later commit advances the cycle, ticks the timeline and fills this
   handback (documentation only, no code); see "Gates".

### AC evidence

**AC1, the batches** (all six go through `check_batch_read`, with the count
asserted; counts as printed by the assertion messages under the count-1 proof):

| Batch | Call site | Expected | Count |
|---|---|---|---|
| PNG type sweep `a/` | `try_exiftool_over`, asserted in `type_sweep` | `png` | 14,566 |
| PNG type sweep `b/` | same | `png` | 14,566 |
| PNG keyword sweep | `try_exiftool_over`, asserted in `keyword_rows` | `png` | 67 |
| WebP sweep | `try_sweep_listing`, asserted in the sweep test | `webp` | 21,601 |
| reader pass `in/` | `try_read_pass`, asserted in `read` | `TIF` (`DNG` for the 2 `DNG_SOURCES`) | 1,178 |
| reader pass `zero/` | same | same | 1,178 |

All match the measured numbers.

**AC2:** the nine `batch_read_*` unit tests in `tests/exif_block_sweep_live.rs`
(two pass and count 2; wrong type; no type line; two type lines; `Error` line;
`Warning` passes; a value saying `Error` and a `[PNG] Error` tag pass, plus
a type line from another group or in a value does not count; two failures in
one message; per-file `expected`).

**AC3:** `red_batch_text_named_png`, `red_batch_bad_png_signature`
(naming `File format error`), `red_batch_png_named_webp`,
`red_batch_tif_where_dng_is_expected`, `red_batch_text_named_tif`, and the
controls `batch_of_real_pngs_is_read_and_counted` (3),
`batch_of_real_webps_is_read_and_counted` (3), `batch_of_real_sources_is_read_and_counted` (4).
All use `live_gate`.

**AC4:** the lines the three files print are identical before and after
(`sweep:`, `keyword sweep:`, `AC9 red`, `png sweep`, `writer pass:`,
`reader pass:`, compared line by line, 10 lines). Test times (the harness's
`finished in`, `--test-threads=1`, ExifTool 13.55):

| File | Before | After |
|---|---|---|
| `strip_png_sweep_live` | 37.33 s (18 passed) | 38.27 s (21 passed) |
| `strip_webp_sweep_live` | 23.18 s (17 passed) | 24.74 s (19 passed) |
| `exif_block_sweep_live` | 6.90 s (16 passed) | 7.12 s (28 passed) |

(Wall time for the three runs, including compile: 41/24/7 s before,
41/28/7 s after.) The checks add about 1 s each: one pass over the stdout.

### Gates

- `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`, run on commit
  `a46de0d6` (the build handback commit, which was pushed before the run): 63
  test binaries, 2471 passed, 0 failed, 35 ignored, 0 `SKIP` lines.
- `just lint` (fmt, fuzz-shared rustfmt, clippy `-D warnings`),
  `cargo +stable clippy --all-targets -- -D warnings`,
  `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` pass.
- One commit follows the suite run: it adds only this "Gates" paragraph to
  the handoff (no code, no test, no spec change).

### Red proofs

Each row: only that check disabled, then restored (`git checkout`), run on the
three files. "Fails" lists the tests that went red.

| Disabled | Fails (and where) |
|---|---|
| type comparison (`if false && (*one != want)`) | `batch_read_fails_a_wrong_type_naming_the_file`, `..._honours_the_per_file_expected_type`, `..._names_every_failing_file_in_one_message` (each at its `unwrap_err`/contains assertion), `red_batch_tif_where_dng_is_expected`, `red_batch_text_named_tif`, `red_batch_text_named_png`, `red_batch_png_named_webp` (`unwrap_err` on `Ok`: the `txt`/`png`/`TIF` readings pass) |
| missing-type (`[] if true => {}` before the arm) | `batch_read_fails_a_section_with_no_type_line`, `..._matches_by_group_and_name_not_by_text` (its other-group type line), `..._names_every_failing_file_in_one_message` (`d.tif`) |
| doubled-type (`_ if true => {}` before the arm) | `batch_read_fails_a_section_with_two_type_lines` only |
| error check (`if false && (...)`) | `batch_read_fails_a_section_with_an_error_line`, `..._names_every_failing_file_in_one_message` (`c.tif` not named), `red_batch_bad_png_signature` (the message lost `File format error`) |
| collect every failure (keep the first only) | `batch_read_names_every_failing_file_in_one_message`, `..._honours_the_per_file_expected_type` (the swapped listing names one file) |
| `DNG_SOURCES` rule (`false && ...`, so `TIF` everywhere) | `batch_read_honours_the_per_file_expected_type`, `red_batch_tif_where_dng_is_expected`, `batch_of_real_sources_is_read_and_counted`, and the sweep `exiftool_offset_tags_are_all_omitted` at `in/` (2 of 1,178 read `DNG`, expected `TIF`) |
| PNG call-site check (replaced by a section count) | `red_batch_text_named_png`, `red_batch_bad_png_signature`; the sweeps and counts still pass |
| WebP call-site check | `red_batch_png_named_webp` |
| reader-pass call-site check | `red_batch_tif_where_dng_is_expected`, `red_batch_text_named_tif` |
| PNG `a/` count (helper returns count - 1) | type sweep at `assertion ... batch a: files checked` (14565 vs 14566) |
| PNG `b/` count (same, `a/` assertion guarded off) | type sweep at `batch b: files checked` |
| PNG keyword count | keyword test at `keyword batch: files checked` (66 vs 67) |
| WebP count | sweep at `the sweep: files checked` (21600 vs 21601) |
| reader `in/` count | sweep at `.../in: files checked` (1177 vs 1178) |
| reader `zero/` count (`in/` guarded off) | sweep at `.../zero: files checked` |
| each count assertion disabled, with count - 1 still in the helper | the type sweep, keyword test, WebP sweep and reader sweep all pass: only the assertions catch a dropped section |

Notes on the table: a test that depends on a check fails when it is the
only one off, so rows list every test whose own assertion needs that check
(for example, the "no type" row also fails the by-group-and-name test, which
includes a section whose only type-like lines are in another group). No test
failed under a check it does not depend on. The `DNG_SOURCES` row also
turns the real sweep red, as intended. The disabled call-site check keeps
the count (it counts `========` lines), so only the red tests fail, not the
counts.

### Cost self-report

- **Tokens (total):** null; the orchestrator records it (not exposed to this agent).
- **Estimated USD:** null
- **Duration (minutes):** null; the orchestrator records it.
- **Source of the number:** none available to the agent.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - `try_exiftool_over`, `try_sweep_listing` and `try_read_pass` return the
    parsed listing together with the count checked (a `Listed` tuple), so the
    panicking call sites and the red tests share one function; the call sites
    assert the count.
  - The AC2 unit tests also cover a type line in another group (one extra
    assertion in the by-group-and-name test).
  - The red commit contains the call sites' count assertions, so it also
    fails the three sweeps (all at `files checked`, left 0), not only the
    new tests.
  - A tiny 67-byte PNG is a constant in the WebP sweep file (that file has no
    PNG builder), for the PNG-named-`.webp` test.
- **Follow-up work identified:** none beyond part 3e.

### Reflection

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking. "Each call site's count" cannot be shown red by a
   test that is wrong in the data, so I proved it with a one-off count-1
   mutation of the helper, and by disabling each assertion in turn.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.
3. **If you did this task again, what would you do differently?**
   — Start the baseline run before touching any file (I did, and it kept
   the "before" numbers clean).
