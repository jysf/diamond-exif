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
  id: HANDOFF-224
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/exiftool-absence-judges-3d
  pr: 126
  completed_at: 2026-12-21         # YYYY-MM-DD
  notes: "tokens_total and duration_minutes left null: the orchestrator records both from the task notification."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-224: ExifTool read-succeeded check, part 3d: the batch sweeps (SPEC-079) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-079 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec, not against the builder's account of it. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges-3d`, PR jysf/diamond-exif#126.
  Do not commit code. Write only this handoff's `## Handback

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges-3d`, jysf/diamond-exif#126
- **Completed at:** 2026-12-21
- **All acceptance criteria met?** Yes, AC1 to AC5 all hold. One guard
  regression outside the spec's list is on the punch list below.
- **For `verify`:** ⚠ PUNCH LIST (one item), verified at `4f5a6942`.

#### Verdict: ⚠ PUNCH LIST

1. **`tests/exif_block_sweep_live.rs:274-276`: the reader pass no longer
   goes through `read_listing`, so the guard on lossless decoding no longer
   covers it.**
   - Before (`82fe355e`), the reader pass called `read_listing(&out.stdout)`.
     `read_listing_keeps_a_non_utf8_byte` (`:547`) guarded that decode.
   - Now `try_read_pass` decodes inline (`decode_lossless`, then
     `listing(&text)`). `read_listing` (`:245`) is called only by its own
     unit test, and its doc ("The reader pass's listing") is no longer true.
   - Measured:
     - at HEAD, replacing `:274` with
       `String::from_utf8_lossy(&out.stdout).into_owned()` leaves
       `exif_block_sweep_live` green (28 passed);
     - at `82fe355e`, the same lossy decode in `read_listing` turns
       `read_listing_keeps_a_non_utf8_byte` red.
   - So one fault an earlier spec (SPEC-051) guarded against now escapes. This is the
     `from_utf8_lossy` fault that AGENTS.md §15 names.
   - **Fix:** make the listing come from the guarded function, for example
     `Ok((read_listing(&out.stdout), checked))` at `:276` (the check can keep
     its own `text`), or make `try_read_pass` call one shared decode-and-list
     function that the unit test also calls. Then show it red again: a lossy
     decode in that function must fail `read_listing_keeps_a_non_utf8_byte`.
   - This changes no printed line. The listing is the same.

#### Evidence per check

**1. Every batch is checked and counted (grep, not from the handback).**
- Every `run_tool_with_limit("exiftool", …)` in the three files:
  - PNG: `:247`, inside `try_exiftool_over`, which calls
    `check_batch_read` (`:250`). It serves `a/` and `b/` (`:299`) and the
    keyword batch (`:553`).
  - WebP: `:151`, inside `try_sweep_listing`, which calls
    `check_batch_read` (`:154`). It is called at `:183`.
  - exif-block: `:272`, inside `try_read_pass`, which calls
    `check_batch_read` (`:275`). It serves `in/` and `zero/` (`:409`).
- Left out, and out of scope by the spec:
  - the writer pass (`exif_block_sweep_live.rs:343`);
  - the nested-RIFF test (`strip_webp_sweep_live.rs:273`).
  - `exiftool_listx` reads no file.
- Every count is computed from what was written, not typed as a constant:
  - PNG `a/` and `b/`: `1 + codes.len() * shapes_here` (`:303-307`);
  - keyword batch: `1 + table.len() * forms.len()` (`:555`);
  - WebP: `1 + codes.len() * SHAPES.len()` (`:186`);
  - reader pass: `keys.len()` (`:411`).
- The printed lines give the numbers:
  - PNG: 2913 codes × 5 + 1 = 14,566 per batch;
  - keyword batch: 22 × 3 + 1 = 67;
  - WebP: 2700 × 8 + 1 = 21,601;
  - reader pass: 1,178 per directory.
  - All of them match the spec's measured numbers.

**2. The rule matches the spec.**
- `check_batch_read` (`tests/support/sweep.rs:127`) names sections and splits
  lines exactly as `parse_listing` does:
  - the name is `rsplit('/')`;
  - then `[`, `]`, ` : ` (or `:`), and the last whitespace word.
- It requires exactly one `[File] FileTypeExtension` line, and matches
  `[ExifTool] Error` by group and name.
- It collects every failing section into one `check_read:` message and
  returns the section count.
- `DNG_SOURCES` is exactly `["exif_c612.tif", "interop_c612.tif"]`
  (`exif_block_sweep_live.rs:251`), with the `DNGVersion` comment.
- Run against real ExifTool 13.55 batch output: one directory of a good PNG,
  text named `.png`, a bad signature, an empty file, a truncated PNG, a PNG
  named `.webp`, a TIFF whose Artist is `Error`, and `sub/inner.png`. It was
  run three ways: `-a -u -G1 -s`, with `-r`, and `-a -G1 -s -n -u`.
  - The helper failed exactly the empty file (`File is empty`, no type) and
    the bad signature (`File format error`, no type).
  - Where `png` was expected for every file, it also failed the `tif` and
    `txt` files.
  - The truncated PNG's `[ExifTool] Warning` passed. The Artist value
    `Error` passed.
  - With `-r`, `sub/inner.png` was named `inner.png` and counted (8 files).
  - `-n` prints upper-case types (`PNG`, `TIF`, `TXT`).
  - A one-file directory still prints its `========` header.

**3. The red tests are honest.**
- Setup:
  - scratch worktree at `4f5a6942`;
  - each fault applied alone, then reverted with `git checkout`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1`;
  - the `batch` filter on the three files, or each whole file where a
    sweep is involved.
- Each fault and the tests that went red:

| Disabled | Red (and where) |
|---|---|
| type comparison: `if false && (*one != want)` | `batch_read_fails_a_wrong_type_naming_the_file`, `…_honours_the_per_file_expected_type`, `…_names_every_failing_file_in_one_message`, `red_batch_text_named_tif`, `red_batch_tif_where_dng_is_expected` (`unwrap_err` on `Ok`), `red_batch_text_named_png`, `red_batch_png_named_webp` |
| missing type: `[] if true => {}` before the `[]` arm | `batch_read_fails_a_section_with_no_type_line`, `…_matches_by_group_and_name_not_by_text`, `…_names_every_failing_file_in_one_message` |
| doubled type: `_ if true => {}` before `many` | `batch_read_fails_a_section_with_two_type_lines` only |
| error check: `if false && (!self.errors.is_empty())` | `batch_read_fails_a_section_with_an_error_line`, `…_names_every_failing_file_in_one_message`, `red_batch_bad_png_signature` |
| collect every failure (push only the first) | `batch_read_names_every_failing_file_in_one_message`, `…_honours_the_per_file_expected_type` |
| `DNG_SOURCES`: `if false && (…)`, so `TIF` everywhere | `batch_read_honours_the_per_file_expected_type`, `red_batch_tif_where_dng_is_expected`, `batch_of_real_sources_is_read_and_counted`, and the sweep `exiftool_offset_tags_are_all_omitted` (2 of 1,178 read `DNG`) |
| PNG call-site check (section count instead) | `red_batch_text_named_png`, `red_batch_bad_png_signature` |
| WebP call-site check | `red_batch_png_named_webp` |
| reader-pass call-site check | `red_batch_tif_where_dng_is_expected`, `red_batch_text_named_tif` |

- The red tests match the builder's table row for row. Each fails at its
  own assertion.
- One slip was mine. My first missing-type mutation put the guard after the
  `[]` arm, where it is unreachable and nothing went red. Placed before the
  arm, as specified, it gives the row above.

**The counts.**
- The builder proved the count assertions by making the helper return
  count − 1. That shows each assertion fires, but the fault is artificial.
- I planted a realistic one instead: the helper drops its final `judge`, so
  the last section is never checked.
- With all count assertions on, each first assertion fails at its own
  message:
  - `batch a` (14565 vs 14566);
  - `keyword batch` (66 vs 67);
  - `the sweep` (21600 vs 21601);
  - `…/in` (1177 vs 1178).
- With the `a/` and `in/` assertions disabled, `batch b` and `…/zero` fail
  (1 short each).
- With all six assertions disabled, all four sweeps pass. So the count
  assertions are the only guard against a skipped check.
- **Would a dropped section fail each sweep?** I removed the last
  `========` section before both the check and the listing (ExifTool
  omitting a file), with all count assertions disabled.
  - Every sweep still failed, through the existing `no listing for …`
    lookups:
    - `00603_8.png` (type sweep);
    - `009_1.png` (keyword sweep);
    - `00311_5.webp` (WebP sweep);
    - `exif_afc0.tif` (reader pass).
  - So a file ExifTool omits fails each sweep either way. The new counts
    add cover for a check that skips a section.
- The builder's count proof is valid, and the realistic fault confirms it.

**4. Nothing else moves.**
- `git diff --stat origin/main...HEAD -- tests/oracle-fixtures src` is empty.
- The only lines removed from `tests/` since `82fe355e` are the replaced
  call sites and imports. Their arguments (`-a -u -G1 -s`, `-r`,
  `-a -G1 -s -n -u`) and limits (900, 120, 240 and 300 s) are unchanged.
- No table, pin, shape or judge changed.
- I ran each file with `--nocapture` at `82fe355e` and at `4f5a6942`. The
  printed lines are identical: PNG 7, WebP 3, exif-block 4 (the writer pass
  `1178 sources; 26 refused (22 with No size tag), 2 changed, 1 lost, 1149
  unchanged`, the reader pass `2 sources whose listing changes`, and the
  sweep `offset-carrying 24`).
- Tests passed per file:
  - PNG 18 → 21;
  - WebP 17 → 19;
  - exif-block 16 → 28.
- Times, before → after:
  - PNG 37.9 → 33.2 s;
  - WebP 28.5 → 21.8 s;
  - exif-block 6.9 → 7.0 s.
  - The machine was loaded by the parallel full suite, so these times are
    noisy.

**5. Gates (my own runs, on `4f5a6942`).**
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: exit 0, 63
  binaries, 2471 passed, 0 failed, 35 ignored, 0 `SKIP` lines.
- `just lint`, `cargo +stable clippy --all-targets -- -D warnings`,
  `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` all pass.
- `just decisions-audit --changed` flags DEC-001, 003, 007, 013, 023 and 024,
  all because of `CHANGELOG.md`. This is advisory. The change keeps DEC-023's
  no-`-m` rule.

**6. Text.**
- The CHANGELOG entry is accurate: counts, names, test-only.
- The module docs of `tests/support/sweep.rs` and of all three test files
  each name `check_batch_read`.
- The comments match the code, except `read_listing`'s doc, which is
  punch-list item 1.
- The cost entry for the build cycle is present in the spec.

### Cost self-report

- **Tokens (total):** null. The orchestrator records it from the task
  notification.
- **Estimated USD:** null
- **Duration (minutes):** null. The orchestrator records it.
- **Source of the number:** harness report, taken by the orchestrator.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none beyond the builder's listed ones, which I
  accept. Inlining the reader pass's decode caused punch-list item 1.
- **Follow-up work identified:** none beyond the punch list and part 3e.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking. "Show each call site's count red" has no natural
   test-data fault, so I had to choose a planted fault (a skipped final
   section).

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Yes. When a refactor moves a call, the guards of earlier specs on that
   call should come along, and the verify brief could list them. Here the
   SPEC-051 lossless-decode test stayed green while the path it guarded
   moved out from under it.

3. **If you did this task again, what would you do differently?**
   — Grep every function the diff stops calling (here `read_listing`)
   before running any mutation. That is how the regression showed up.
