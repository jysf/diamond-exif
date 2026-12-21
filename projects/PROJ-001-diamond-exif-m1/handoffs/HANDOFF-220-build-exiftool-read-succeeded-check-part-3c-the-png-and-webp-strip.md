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
  id: HANDOFF-220
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-20
  status: completed                 # pending | accepted | completed | rejected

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
  status: completed                     # completed | blocked | rejected
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 60
  branch: spec/exiftool-absence-judges-3c
  pr: null
  completed_at: 2026-12-20               # YYYY-MM-DD
  notes: "tokens_total not available to the implementer; the orchestrator records it. duration is an estimate."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-220: ExifTool read-succeeded check, part 3c: the PNG and WebP strip live tests (SPEC-078) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-078 to `claude-sonnet-5-5`
(implementer) for **build**. The change is test-only, with no record change:
- a new `read_check::check_listing_read` checks the `[File]
  FileTypeExtension` and `[ExifTool] Error` lines of an
  `-a -u -G1 -H -s` listing;
- a new `try_listing` in `tests/strip_png_live.rs` and
  `tests/strip_webp_live.rs` applies it to every reading;
- unit and live red tests.

Build it red, then green.

- **Branch:** `spec/exiftool-absence-judges-3c`, from `origin/main`
  `7f5c6775` plus the SPEC-078 design. Open no PR.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-078-exiftool-read-succeeded-check-part-3c-the-png-and-webp-strip.md`. Its "Measured at design" and "The rule" are
     binding;
  3. `tests/support/read_check.rs`, and `tests/support/oracle.rs`
     `read_succeeded` and `Family`;
  4. both live files: `listing`, `run`, `parse` and every caller of
     `listing`/`run`.

## Work order

1. **Red.** Add the Failing Tests, with `check_listing_read` stubbed to
   return `Ok`. Commit this alone as red, and show the failures.
2. **Green.** Write the helper and `try_listing`, and route every reading
   through it. Record both files' printed counts and test times before and
   after (AC4).
3. **Red proofs.** Disable one check at a time:
   - the type comparison;
   - the missing-type check;
   - the doubled-type check;
   - the error check;
   - the doubled-error check;
   - the call in each file's `try_listing`.

   Show that each test fails only under its own check, at its own assertion.
   To disable a compound condition, wrap all of it: `if false && (a || b)`.
   Restore each change, and report the table.
4. **Full suite and gates** (AC5), on the commit you hand back.

## Stop and report

Stop and report, rather than working around it, if:
- any existing reading fails the check;
- a printed count moves;
- a guard test objects to the new line parser (for example a
  "one copy only" test). Report it rather than renaming around it.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put
  an alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec078-build/`. Never `cd` to the main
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

Parts 3d and 3e, the WebP flags test, recording `Warning` lines, and any
change to the judges, `has_error`, the shapes, the presets or the counts.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null`
     and `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with:
   - the commits and the red output;
   - the evidence for each AC and the AC1 call list;
   - the red-proof table;
   - the counts and times before and after;
   - the gates, naming the commit the full suite ran on;
   - any deviations.
3. Set both statuses to `completed`. Run `just advance-cycle SPEC-078
   verify`, and tick `- [x] build` in the timeline.
4. Commit and push.
5. Reply with that summary.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges-3c`, no PR.
- **Completed at:** 2026-12-20
- **All acceptance criteria met?** yes
- **Commits:** `e955904d` red (check_listing_read stubbed to Ok); `2018d1ee` green; `0cc819b4` changelog. **The full suite ran on `0cc819b4`.** The only commit after it is this handback (markdown and spec/handoff front matter, no code).
- **Red output (e955904d):** strip_png_live 7 failed (the five `listing_rule_*` that need a failure, `red_listing_plain_text_named_png`, `red_listing_bad_png_signature`); strip_webp_live 2 failed (`red_listing_plain_text_named_webp`, `red_listing_png_named_webp`). Controls and the warning unit test passed.
- **AC1:** `run(` no longer exists. ExifTool calls: `strip_png_live.rs:123` and `strip_webp_live.rs:165`, both inside `try_listing`, followed by `check_listing_read`; `strip_webp_live.rs:945` is the flags test's own `-s3 -RIFF:WebP_Flags` call (out of part 3). `listing` is `try_listing(..).unwrap_or_else(|e| panic!("{e}"))` and every reading calls `listing`.
- **AC2:** seven unit tests in `strip_png_live.rs` (`listing_rule_*`, no ExifTool needed; the helper lives in `tests/support/read_check.rs`). They include an `Error` inside a value (not an Error line).
- **AC3:** the six red/control tests named in the spec pass under `DIAMOND_EXIF_REQUIRE_ORACLE=1`, and skip loudly without ExifTool (live_gate).
- **AC4 counts and times, before (stub) and after, identical:** PNG 210 carrier-shape, 339 fixtures, 3720 case-grid tag checks, 5.7 s before and 5.6 s after; WebP 26 pinned files, 124 strips, 6 refusals, 1488 checks; carrier rows 134 files, 670 strips, 670 checks; 19.4 s before and 19.1 s after.
- **AC5:** `cargo test --no-fail-fast` with `DIAMOND_EXIF_REQUIRE_ORACLE=1` on `0cc819b4`: exit 0, 2454 passed, 0 failed, 0 SKIP lines. `just lint`, `cargo +stable clippy --all-targets -- -D warnings`, `cargo fmt --check` (1.90.0) and `just validate` pass.

**Red-proof table** (one check disabled at a time; both live files run):

| Disabled | Failing tests |
|---|---|
| type comparison (`read_succeeded` `filetype == family.ext()` -> `true`) | png: `listing_rule_a_png_type_and_no_error_passes_as_png_and_fails_as_webp`, `red_listing_plain_text_named_png`; webp: `red_listing_png_named_webp`, `red_listing_plain_text_named_webp` |
| missing-type check (`[]` arm yields the family type) | png: `listing_rule_no_type_line_fails` only |
| doubled-type check (`if false &&` guard, falls through to `many[0]`) | png: `listing_rule_two_type_lines_fail` only |
| error check (one Error line ignored) | png: `listing_rule_a_right_type_with_an_error_line_fails` only |
| doubled-error check | png: `listing_rule_two_error_lines_fail` only |
| the call in png `try_listing` | `red_listing_plain_text_named_png`, `red_listing_bad_png_signature` |
| the call in webp `try_listing` | `red_listing_plain_text_named_webp`, `red_listing_png_named_webp` |

Each failure was at its own assertion. Every restore was a `git checkout tests`; the tree was clean after.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null: not exposed to the implementer; the orchestrator records it
- **Estimated USD:** null
- **Duration (minutes):** about 60 (estimate)
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - None. Notes: (1) the bad-PNG-signature red test is caught by both the missing-type and the error check (its message names the error either way), so only the unit tests isolate those two checks; (2) the AC2 unit tests sit in `strip_png_live.rs`, not in `read_check.rs`, so they run once rather than in every binary that includes it; (3) `listing` now has no separate `run` function (folded into `try_listing`).
- **Follow-up work identified:**
  - None (parts 3d and 3e remain).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Prove the bad-signature red test against its own check by using a file that yields an Error but a type line, if one exists.
