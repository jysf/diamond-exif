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
  id: HANDOFF-207
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-19
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-072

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
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 30
  branch: spec/exiftool-absence-judges-2
  pr: 119
  completed_at: 2026-12-19               # YYYY-MM-DD
  notes: "tokens_total null: not exposed to the verifier; the orchestrator records it"  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-207: ExifTool read-succeeded check, part 2a: the JPEG and TIFF strip judges (SPEC-072) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-072 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec, not against the builder's account of it. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges-2`, PR jysf/diamond-exif#119.
  Do not commit code. Write only this handoff's `## Handback` and front
  matter, then commit and push that file alone.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-072-exiftool-read-succeeded-check-part-2a-the-jpeg-and-tiff-stri.md`;
  3. HANDOFF-206's `## Handback`, the builder's claims;
  4. `git diff origin/main...HEAD -- tests examples CHANGELOG.md`.

## What to check

1. **Every reading is checked.** By grep, not from the handback: every
   listing that `tests/strip_oracle.rs` and `tests/strip_tiff_oracle.rs`
   judge (committed loads, live-made records, and direct `run_exiftool`
   calls) goes through `check_listing` on **every** section, input and
   outputs, before any judging. Name any that does not.
2. **The rule matches the spec.**
   - The check requires exactly one `File`/`FileTypeExtension` line equal
     to the expected type, upper case and compared exactly, and no
     `ExifTool`/`Error` line.
   - The TIFF prefix table is exact and fails on an unknown prefix.
   - Check that it cannot match a longer name wrongly. For example,
     `dng-` must not also take a `dngidentity-` shape to the wrong type,
     and order must not matter.
3. **The red tests are honest.** In a scratch worktree (`git worktree add
   /private/tmp/claude-501/verify072 HEAD`):
   - disable each check alone: the type comparison, the `Error`-line check,
     the exactly-one check, and the prefix table;
   - confirm that each red test fails only under its own check, at its own
     assertion, and that each asserts the `listing_read:` message.
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`.

   Then remove the worktree.
4. **The live tests:** plain text gives `TXT`, and random bytes give
   `File format error`. They skip loudly without ExifTool and fail under
   `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
5. **Records and scope.**
   - `git diff origin/main...HEAD -- tests/oracle-fixtures` is empty.
   - There is no change to `src/`, to any comparison, or to any policy.
   - The CHANGELOG line is accurate. Check that it names
     `listing_read::check_listing` correctly.
   - Rule on each of the builder's deviations: the example includes
     `listing_read.rs`, and the unit tests run in both binaries.
6. **Gates.**
   - Run `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` in the
     background (about 12 minutes): 0 failed and 0 SKIP.
   - Run `just lint`, `cargo +stable clippy --all-targets -- -D
     warnings`, `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and
     `just validate`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  Use `perl -e 'alarm N; exec @ARGV' --` for alarms. For ExifTool: run it,
  never read its source, never pass `-m`.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put mutations only in the scratch worktree.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status: completed`, `basis: agent-result`, `pr: 119`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback`: the verdict first, then the evidence per check, then
   the punch list (if any).
3. Set both statuses to `completed`. Commit and push only this file.
4. Reply with the verdict and a short summary.

---

## Handback

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges-2`, PR jysf/diamond-exif#119
- **Completed at:** 2026-12-19
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ APPROVED at `f3e3ecbb`

**Check 1, every reading is checked (grep).** `grep -nE 'parse_record|parse_checked|run_exiftool|record_text'`
on both judges: neither calls `parse_record` any more. Every load goes through
`parse_checked` (= `parse_record` then `check_read_all` over every section):
- `strip_oracle.rs`: `committed` :67, `live` :114, `exif_committed` :371
  (label `exif-<name>`), `exif_live` :407, `load_error` :870 (red tests).
  The direct `strip_records::run_exiftool` at :339 (COM reader test) is
  followed by `check_section_read` at :340 before any judging. The two live
  red tests :938/:949 go through `check_section_read`.
- `strip_tiff_oracle.rs`: `replay` :62, the live closures at :81 and :202,
  `load_error` :245; live red tests :339/:350 through `check_lines_read`.
- `record_text`/`exif_record_text` (:94, :387) produce text that is read back
  only through the checked `live`/`exif_live`; the byte-equality freshness
  check at :297/:301 compares committed text with live text (both sides are
  checked by their loads elsewhere). No other file includes `strip_records`
  or `tiff_records` except `examples/oracle_record.rs` (the recorder).
None missing.

**Check 2, the rule.** `check_listing` collects `File:FileTypeExtension`
values and `ExifTool:Error` values; any error fails, then `[one] if *one ==
want` (exact, case-sensitive), `[]` and `many` fail. Every message starts
`listing_read: <label>:`. TIFF prefix table (`tiff_records::listing_type`):
DNG `dng-`, `dngidentity-`, `stripped-`; TIF `multipage-`, `pageidentity-`,
`thumb-`, `tiled-`, `tiledpage-`; anything else `Err` naming the shape. No
prefix in the table is a prefix of another (`dng-` cannot take
`dngidentity-`, `tiled-` cannot take `tiledpage-`), so order does not
matter. Independently counted the fixtures: 418 JPEG sections all `JPG`,
144 TIFF sections (54 `DNG` = 6+48, 90 `TIF` = 10+80), 0 `ExifTool Error`
lines: 562 total, as the spec measured.

**Check 3, red tests honest.** Scratch worktree `/private/tmp/claude-501/verify072`
(own target dir), each mutation alone, filters `listing_read:: red_
every_committed`, `DIAMOND_EXIF_REQUIRE_ORACLE=1`, ExifTool 13.55:

| Disabled | strip_oracle fails | strip_tiff_oracle fails |
|---|---|---|
| none (baseline) | 0 of 27 | 0 of 17 |
| type comparison (`[one] if true`) | `a_wrong_type…`, `…lower_case_fails`, `red_replay_section_read_as_txt`, `red_live_plain_text_jpg` | same 2 unit + `red_replay_section_read_as_txt`, `red_dng_shape_read_as_tif`, `red_tif_shape_read_as_dng`, `red_live_plain_text_tif` |
| Error check (`if false && (...)`) | `a_right_type_with_an_error_line…`, `red_replay_section_with_an_error_line`, `red_live_random_bytes_jpg` | same unit + replay + `red_live_random_bytes_tif` |
| missing arm (`[] => Ok`) | `a_missing_type_line_fails`, `red_replay_section_without_a_type` | same |
| many arm (`many => Ok`) | `two_type_lines_fail` | same |
| prefix table (unknown → `TIF`) | none | `red_unknown_shape_prefix` |

No cross-failures; each failed at its own `expect_err`/`unwrap_err` or
message assertion (e.g. `red_live_random_bytes_*` at its `contains("File
format error")` line). Every red test asserts the `listing_read:` prefix.
I split the exactly-one check into its two arms; each trips only its own
tests. Worktree and target dir removed.

**Check 4, live tests.** Ran ExifTool by hand: plain text named `.jpg` gives
`File FileTypeExtension TXT`; 256 random bytes named `.tif` give `ExifTool
Error File format error`. Without ExifTool on PATH the four live tests print
`SKIP <name> … exiftool not on PATH` and pass; with
`DIAMOND_EXIF_REQUIRE_ORACLE=1` all four panic. No judge-level skip list
exists (grep), so none needed updating.

**Check 5, records and scope.** `git diff origin/main...HEAD -- tests/oracle-fixtures src`
is empty. No comparison or policy changed (diff touches only the new module,
the two record helpers, the judges' load sites and the new tests). The
CHANGELOG line names `listing_read::check_listing` correctly and its numbers
(562 sections, 14 `exif-` records, six `jfif-thumbnail` sections) match.
Deviations: the example including `listing_read.rs` is required (it
`#[path]`-includes both record modules, which now import it) — accepted. The
unit tests running in both binaries is a harmless consequence of the shared
`#[path]` module — accepted. Replay red tests edit record text then go
through `parse_checked` (the real load) — stronger than editing a parsed
record — accepted.

**Check 6, gates.** `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`
(1.90.0): 2392 passed, 0 failed, 35 ignored, 0 `SKIP` lines, exit 0.
`just lint`, `cargo +stable clippy --all-targets -- -D warnings`,
`RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`, `just validate`: all pass.

**Punch list:** none. (Note for ship, not a defect: the STAGE-021 backlog
line still reads `SPEC-072 (build)`.)

### Cost self-report

- **Tokens (total):** null — not exposed to this verifier; the orchestrator records it
- **Estimated USD:** null
- **Duration (minutes):** about 30 (the 12-minute suite included)
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none beyond the builder's three, all accepted above
- **Follow-up work identified:** none beyond 2b, 2c and part 3

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material; "the exactly-one check" is two arms, so I disabled each separately.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Script the mutations from the start, as here; nothing else.
