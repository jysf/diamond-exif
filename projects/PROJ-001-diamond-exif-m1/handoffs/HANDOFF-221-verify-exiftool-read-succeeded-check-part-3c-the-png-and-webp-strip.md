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
  id: HANDOFF-221
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-20
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-078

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
  duration_minutes: 40
  branch: spec/exiftool-absence-judges-3c
  pr: 125
  completed_at: 2026-12-20         # YYYY-MM-DD
  notes: "tokens_total not exposed to the verifier; the orchestrator records it from the task notification. Duration is an estimate."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-221: ExifTool read-succeeded check, part 3c: the PNG and WebP strip live tests (SPEC-078) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-078 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec, not against the builder's account of it. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges-3c`, PR jysf/diamond-exif#125.
  Do not commit code. Write only this handoff's `## Handback` and front
  matter, then commit and push that file alone.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-078-exiftool-read-succeeded-check-part-3c-the-png-and-webp-strip.md`;
  3. HANDOFF-220's `## Handback`, the builder's claims and notes;
  4. `git diff 537b7c27...HEAD -- tests CHANGELOG.md`.

## What to check

1. **Every reading is checked.** By grep, not from the handback: every
   ExifTool call in `tests/strip_png_live.rs` and
   `tests/strip_webp_live.rs` goes through `try_listing` (and so through
   `check_listing_read` before parsing), except the WebP flags test.
   - Confirm with a mutation: make `check_listing_read` require `txt`
     instead of the family's type. Every live test in both files should fail.
2. **The rule matches the spec.**
   - There is exactly one `[File]` `FileTypeExtension` line.
   - `[ExifTool]` `Error` lines are matched by their group and name parts,
     not by text search. An `Error` inside a value, or a `Warning` line,
     does not count.
   - No `Error` line means `-`; two lines fail.
   - The decision is `oracle::read_succeeded`, with no exemption.
   - Check the parsing against real ExifTool output, including a listing
     whose value contains ` : ` or the word `Error`.
3. **The red tests are honest.** In a scratch worktree
   (`git worktree add /private/tmp/claude-501/verify078 HEAD`):
   - disable each check alone: the type comparison, the missing-type check,
     the doubled-type check, the error check, the doubled-error check, and
     the call in each file's `try_listing`;
   - confirm each test fails under its own check, at its own assertion;
   - rule on the builder's note that `red_listing_bad_png_signature` is
     caught by both the missing-type and the error checks, and on the unit
     tests living in `strip_png_live.rs`.
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`. Then remove the worktree.
4. **Nothing else moves.** The printed counts in both files are the same at
   `537b7c27` and at HEAD. The judges, `has_error` and the shapes are
   unchanged. No record changes
   (`git diff --stat origin/main...HEAD -- tests/oracle-fixtures` is
   empty).
5. **Gates.** The builder ran the full suite on `0cc819b4`; the later
   commits change only markdown. Run
   `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` yourself in
   the background (0 failed, 0 SKIP), plus `just lint`,
   `cargo +stable clippy --all-targets -- -D warnings`,
   `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`.
6. **Text.** The CHANGELOG, the comments and the spec are accurate.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool: run it, never read its source, never pass `-m`, and put an
  alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put mutations only in the scratch worktree. Write
  scratch files under `/private/tmp/claude-501/verify078-scratch/`.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status: completed`,
   `basis: agent-result`, `pr: 125`; `tokens_total: null`, with a note
   that the orchestrator records it.
2. Fill `## Handback`: the verdict first, then the evidence per check, then
   the punch list (if any).
3. Set both statuses to `completed`. Commit and push only this file.
4. Reply with the verdict and a short summary.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges-3c`, jysf/diamond-exif#125
- **Completed at:** 2026-12-20
- **All acceptance criteria met?** yes (AC1–AC5); one comment is stale (punch list below).
- **For `verify`:** ⚠ PUNCH LIST (one item, comment-only), reviewed at `a2e96a8c`.

**Verdict: ⚠ PUNCH LIST.** The code, the rule and the red tests are correct
and honest; the only finding is the stale module doc of `read_check.rs`.

**Check 1, every reading is checked.** By grep at `a2e96a8c`: there is no
`run(` left; the ExifTool calls are `strip_png_live.rs:123` and
`strip_webp_live.rs:165`, each inside `try_listing` and followed by
`check_listing_read` before `parse`, and `strip_webp_live.rs:945`, the flags
test's own `-s3 -RIFF:WebP_Flags` call (excluded by the spec). Every other
reading calls `listing` (png :167, :178, :342, :363; webp :300, :304, :325,
:360, :388, :389, :833, :849, :859, :873, :895, :907, :913), which is
`try_listing(..).unwrap_or_else(|e| panic!("{e}"))`. Mutation (the check
requires `txt` instead of the family's type): every live test in both files
fails, except the two red tests that expect an `Err` and still get one
(`red_listing_bad_png_signature`, `red_listing_png_named_webp`) and the flags
test (no listing). png 8 failed, webp 7 failed.

**Check 2, the rule matches the spec.** Exactly one `[File]`
`FileTypeExtension` line; `[ExifTool]` `Error` lines matched by the split
group and name (the same split as `parse`); no line gives `-`, two fail; the
decision is `oracle::read_succeeded` with no exemption. Real ExifTool 13.55
listings, fed to the helper from a scratch test: a PNG whose `tEXt`
`Comment` is `Error : boom : x` and with a `tEXt` keyword `Error` (ExifTool
prints `[PNG] - Error : Error`) passes as png; plain text named `.png` fails
naming `"txt"`; a bad signature fails with no type line and names
`File format error`; a PNG named `.webp` fails as webp naming `"png"` and
passes as png; `\x89PNG` plus garbage (two `[ExifTool] Warning` lines) passes.
A text-search mutation (`line.contains("Error")`) fails three unit tests.

**Check 3, the red tests are honest** (scratch worktree, one check disabled
at a time, both files run under `DIAMOND_EXIF_REQUIRE_ORACLE=1`):

| Disabled | Fails (file:line of the failing assertion) |
|---|---|
| type comparison (`read_succeeded(family.ext(), ..)`) | png `listing_rule_a_png_type…` :398, `red_listing_plain_text_named_png` :446; webp `red_listing_png_named_webp` :983, `red_listing_plain_text_named_webp` :972 |
| missing-type check (`[] if true => family.ext()`) | png `listing_rule_no_type_line_fails` :407 only |
| doubled-type check (`[first, ..] if true => *first`) | png `listing_rule_two_type_lines_fail` :416 only |
| error check (`[_one] => "-"`) | png `listing_rule_a_right_type_with_an_error_line_fails` :423 only |
| doubled-error check (`[first, ..] if true => *first`) | png `listing_rule_two_error_lines_fail` :432 only |
| the call in png `try_listing` | png `red_listing_plain_text_named_png` :446, `red_listing_bad_png_signature` :459; webp all pass |
| the call in webp `try_listing` | webp `red_listing_plain_text_named_webp` :972, `red_listing_png_named_webp` :983; png all pass |

Each test fails at its own assertion. Rulings:
- `red_listing_bad_png_signature` caught by both the missing-type and the
  error check: **accepted.** Confirmed: with the missing-type check off it
  passes through the error check, and with the error check off it passes
  through the missing-type check. That is what the measured shape gives (no
  type line and an `Error`), and the spec asks for this file. Each of the two
  checks is isolated by its own unit test, and the live test is shown red by
  removing the call.
- the AC2 unit tests in `strip_png_live.rs`: **accepted.** The spec allows
  "a test file that includes it", and putting them there avoids running them
  in the 13 other binaries that include `read_check.rs`.
- Not caught by any test, and not required by AC2: dropping the group from
  the `Error` match (`name == "Error"` only) survives. It would only make the
  check stricter: a `[PNG] Error` tag would then fail a reading. It is not a
  false pass. Optional: add a `[PNG] - Error : Error` line to the unit
  fixture `lines()`.
- The scratch worktree `/private/tmp/claude-501/verify078` was removed and
  pruned.

**Check 4, nothing else moves.** Printed counts, with `--nocapture` and
`DIAMOND_EXIF_REQUIRE_ORACLE=1`, are the same at `537b7c27` and at `a2e96a8c`:
- PNG: case grid 3720, carrier shapes 210, fixtures 339 non-vacuous tag checks;
- WebP: pinned 26 files, 124 strips, 6 refusals, 1488 checks; carrier rows
  134 files, 670 strips, 670 checks; case grid 415 files, 2075 untouched
  checks. The builder's AC4 left out this last line, but it does not change.

The diff touches only `listing`/`run` (folded into `try_listing`), the
module line and the new tests. The judges, `has_error` and the shapes are
unchanged (no `tests/support` file but `read_check.rs` changed).
`git diff --stat origin/main...HEAD -- tests/oracle-fixtures` is empty.
`just decisions-audit --changed` flags DEC-013 and DEC-024 (advisory). The
change is test-only and consistent with both.

**Check 5, gates (on `a2e96a8c`).**
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` (1.90.0): exit 0,
  2454 passed, 0 failed, 0 SKIP lines.
- `just lint`: exit 0.
- `cargo +stable clippy --all-targets -- -D warnings`: exit 0.
- `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`: exit 0.
- `just validate`: exit 0 (79 artifacts).

**Check 6, text.** The CHANGELOG entry is accurate: the rule, no extra run,
no table, the red tests, and no record or count change. The doc comments on
`check_listing_read` and `try_listing` are accurate. The spec matches the
code; its `run(path)` line citations describe the code before the change,
and `run` is now folded into `try_listing`. The builder records this. One
stale comment: the punch list item below.

**Punch list**

1. `tests/support/read_check.rs:1-10`. The module doc still describes only
   the `-T` record check. It says "the read-succeeded check on a `-T`
   record", "The rule is `oracle::check_evidence` … or exactly the record's
   `READ_FAILS` row", and lists only the `-T` judges as includers. The file
   now also holds `check_listing_read`, which applies `read_succeeded` with
   no `READ_FAILS` row to an `-a -u -G1 -H -s` listing, and
   `strip_png_live` and `strip_webp_live` include it. **Fix:** extend the
   last sentence, for example: "…for bytes with no record; SPEC-078 adds
   [`check_listing_read`], `read_succeeded` with no exemption on the
   `-a -u -G1 -H -s` listing of the PNG and WebP strip live tests)". This is
   a comment-only change; the existing gates suffice.

### Cost self-report

- **Tokens (total):** null. The verifier's token count is not available to it; the orchestrator records it from the task notification.
- **Estimated USD:** null
- **Duration (minutes):** about 40 (estimate)
- **Source of the number:** none available to the verifier (harness report, to the orchestrator)

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none in the code. The handback's AC4 omits the WebP case-grid line (415 files, 2075 untouched checks), which is unchanged.
- **Follow-up work identified:**
  - none beyond parts 3d and 3e. Optional: pin the group part of the `Error` match with a `[PNG] Error` line in the unit fixture.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The `if false && (…)` recipe does not fit `match` arms: `many if false` makes the match non-exhaustive and does not compile. I disabled the arms with a guard arm placed before them, such as `[first, ..] if true => *first`.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Probe real ExifTool listings first: a `tEXt` keyword `Error` prints `[PNG] Error`, which is the real case for matching by group. I would have asked for it in AC2.
