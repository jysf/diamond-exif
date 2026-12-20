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
  id: HANDOFF-210
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-20
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-074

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

# HANDOFF-210: ExifTool read-succeeded check, part 2c: the exif-block judge (SPEC-074) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-074 to `claude-sonnet-5-5`
(implementer) for **build**. The change is test-only:
- the exif-block recorder adds one evidence run per shape,
  `exiftool -T -FileName -FileTypeExtension -Error <files>`, and writes
  `# filetype:` and `# error:` lines after every `# input:` and
  `# output:` line;
- `check_record` and `read_live` require each reading to have the expected
  type for its section with no error, or to match one of two
  `EXIF_BLOCK_READ_FAILS` rows;
- each check gets a red test.

Build it red, then green.

- **Branch:** `spec/exiftool-absence-judges-2c`, from `origin/main`
  `d9e033d3`. The design commit is on it. Open no PR.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-074-exiftool-read-succeeded-check-part-2c-the-exif-block-judge.md`, whose "Measured at design" and "The rule" are
     binding;
  3. `tests/support/exif_block_records.rs`, especially `parse_record`'s
     fallback that treats unknown lines as listing lines;
  4. `tests/exif_block_oracle.rs`, the sites the spec lists;
  5. `tests/support/read_check.rs`, for style.

## Work order

1. **Red.**
   - Add the Failing Tests, `EXIF_BLOCK_READ_FAILS` and the new fields,
     with the check stubbed to return `Ok`.
   - Commit this alone as red, and show the failures.
2. **Helpers.**
   - Parse and write the evidence lines, keeping the round trip exact.
   - Add the evidence run in `record_shape` and `read_live`, matching
     rows by `FileName`.
   - Add the check in `check_record`.
3. **Re-record** with `just oracle-record`, once, and apply the spec's two
   diff checks. They must give `6096 0` and empty output; if not, stop
   and report.
4. **Wire** every site (AC6).
5. **Red proofs.**
   - Disable one check at a time: type, error, missing line, duplicate,
     exemption match, and the per-section type rule.
   - Show that each red test fails only under its own check, at its own
     assertion.
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`.
   - Restore each change, and report the table.
6. **Full suite and gates** (AC7, AC8). Report how long
   `exif_block_records_reproduce_live` takes, before and after.

## Stop and report

Stop and report, rather than working around it, if:
- the re-record diff is anything but the 6096 evidence lines;
- the set of readings that are not read-succeeded is not the spec's two;
- a judge result, omission, pin or coverage count moves.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put
  an alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec074-build/`. Never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- The full suite takes about 12 minutes; run it in the background.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

2d (inventory), part 3, the live-only `exif_block_*_live.rs` files, any
change to `judge` or the selectors, and any listing line.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null`
     and `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with:
   - the commits and the red output;
   - the evidence for each AC, including the diff numbers and the set of
     two;
   - the red-proof table and the call-site list;
   - the timing;
   - the gates;
   - any deviations.
3. Set both statuses to `completed`. Run `just advance-cycle SPEC-074
   verify`, and tick `- [x] build` in the timeline.
4. Commit and push.
5. Reply with that summary.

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
