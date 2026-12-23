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
  id: HANDOFF-226
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-23
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-080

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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-226: ExifTool read-succeeded check, part 3e: the cross-order sweep (SPEC-080) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-080 to `claude-sonnet-5-5`
(implementer) for **build**. The change is test-only and touches one test
file, `tests/exif_block_order_sweep_live.rs`, plus `CHANGELOG.md`:
- `parse_json` also returns each file's `File:FileTypeExtension` and
  `ExifTool:Error`, taken before it drops the `File:` keys. `read_all`
  passes them on;
- `check_reading` checks one reading against an expected type, and
  `expected_type` derives that type (DNG for DNGVersion 0xC612 in the Exif
  or Interop IFD, unless the value is type 2 starting with a NUL; TIF
  otherwise);
- the sweep and `rule_cases` check every file and assert their counts;
- `try_read` for the live red tests, and unit tests.

Build it red, then green.

- **Branch:** `spec/exiftool-absence-judges-3e`, from `origin/main`
  `89228c0d` plus the SPEC-080 design. Open no PR.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-080-exiftool-read-succeeded-check-part-3e-the-cross-order-sweep.md`.
     Its "Measured at design" (with the counts) and "The rule" are binding;
  3. `tests/exif_block_order_sweep_live.rs`, the whole file;
  4. `tests/support/exif_block_judge.rs` `json_text` (a guarded helper you
     keep using unchanged).

## Work order

1. **Baseline.** Before touching any file, run
   `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test exif_block_order_sweep_live -- --nocapture`
   and save its printed lines and its `finished in` time (AC4).
2. **Red.** Add the Failing Tests, with `check_reading` stubbed to return
   `None` and `expected_type` stubbed to return `"\"TIF\""`. Commit this
   alone as red, and show the failures.
3. **Green.** Write the readings, `check_reading`, `expected_type`,
   `try_read`, the checks in both runs and the counts. Record the printed
   lines and the time after (AC4).
4. **Red proofs.** Disable one check at a time, as the spec's list gives.
   - Show that each test fails only under its own check, at its own
     assertion.
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`. For a match arm, add a guard arm before it.
   - Restore each change, and report the table.
5. **Full suite and gates** (AC5), on the commit you hand back. Rerun the
   full suite after your last code change.

## Stop and report

Stop and report, rather than working around it, if:
- any file in the current runs fails the check;
- a count differs from the spec's measured number (112,896 files with 180
  `DNG`; 1,248);
- a printed line moves;
- the change would need a second parser or a second way to run ExifTool.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put
  an alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec080-build/`. Never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- The file's tests take about 36 s with ExifTool. The full suite takes
  about 12 minutes, so run it in the background. **The last full-suite run
  must be on the exact commit you hand back.** If you commit after it (even
  the handback), say so and say what that commit changes.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

- Recording `Warning` values.
- Any change to the sweep's tables, the sensitive set, the tolerance rule,
  the rule-case comparison or a printed count.
- Any file other than the test file and `CHANGELOG.md`, except this
  handoff and the spec's timeline.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null` and
     `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section below:
   - the commits;
   - AC evidence for AC1–AC5, with the printed counts;
   - the before/after printed lines and times;
   - the red-proof table;
   - the gates, naming the commit the full suite ran on;
   - deviations from the spec;
   - the reflection.
3. Run `just advance-cycle SPEC-080 verify`, tick the build line of the
   spec's timeline, commit, and push the branch.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>
