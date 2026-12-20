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
  id: HANDOFF-212
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-20
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-075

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

# HANDOFF-212: ExifTool read-succeeded check, part 2d: the inventory judge (SPEC-075) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-075 to `claude-sonnet-5-5`
(implementer) for **build**. The change is test-only:
- the inventory recorders keep the `[File] FileTypeExtension` and
  `[ExifTool] Error` lines of the same `-H` run, and write them as
  `# filetype:` and `# error:` straight after `## name`;
- every record load goes through one checked loader, and every live run
  checks its evidence. A reading passes if it is the expected type
  (`Input::ext()`), or if it matches one of 30 `INVENTORY_READ_FAILS` rows
  exactly. An `Error` on a right-typed reading is recorded, not judged;
- each check gets a red test.

Build it red, then green.

- **Branch:** `spec/exiftool-absence-judges-2d`, from `origin/main`
  `b256df5c`. The design commits are on it. Open no PR.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-075-exiftool-read-succeeded-check-part-2d-the-inventory-judge.md`. Its "Measured at design" and
     "The rule" are binding, including the 30-row table;
  3. `tests/support/inventory.rs` (`parse_stdout`, `Section`,
     `section_text`, `parse_record`), and its header: the probe crate
     copies it, so it stays std plus `exif_core`;
  4. `tests/support/inventory_corpus.rs` (`Input::ext`, `distinct`);
  5. `examples/oracle_record.rs` `record_inventory`, both loops;
  6. the sites the spec lists in `tests/inventory_oracle.rs`,
     `tests/real_shapes.rs` and `tests/mutation_oracle.rs`.

## Work order

1. **Red.**
   - Add the Failing Tests, `INVENTORY_READ_FAILS`, the `Section` fields
     and `evidence_of`, with the check stubbed to return `Ok`.
   - Commit this alone as red, and show the failures.
2. **Helpers.**
   - Parse and write the evidence lines, keeping the round trip exact.
   - Write `evidence_of`, and use it in both recorder loops and every live
     run.
   - Write the check and the checked loader.
3. **Re-record** with `just oracle-record`, once, and apply the spec's two
   diff checks. They must give `1884 0` and empty output; if not, stop and
   report. The full recorder rewrites every oracle's records, and all of
   them except the seven inventory files must come out byte-identical.
4. **Wire** every site (AC7).
5. **Red proofs.**
   - Disable one check at a time: type, missing line, duplicate (record
     and `evidence_of`), exemption match, and not-run.
   - Show that each red test fails only under its own check, at its own
     assertion, and that `right_type_with_an_error_passes` stays green
     throughout.
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`.
   - Restore each change, and report the table.
6. **Full suite and gates** (AC8, AC9), on the commit you hand back.

## Stop and report

Stop and report, rather than working around it, if:
- the re-record diff is anything but the 1884 evidence lines;
- the failed set is not the spec's 30 rows, field for field;
- a listing has two `FileTypeExtension` or two `Error` lines;
- an inventory diff, divergence, class count or mutation result moves.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put
  an alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec075-build/`. Never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- The full suite takes about 12 minutes; run it in the background. **The
  last full-suite run must be on the commit you hand back**: if you change
  code after it, run it again.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

Part 3, the two Canon `-values` records, judging `# error:` on a
right-typed reading, and any change to `parse_stdout`,
`KNOWN_DIVERGENCES`, the command, a listing line or `probe.rs`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null`
     and `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with:
   - the commits and the red output;
   - the evidence for each AC, including the diff numbers and the set of
     30;
   - the red-proof table and the call-site list;
   - the gates, naming the commit the full suite ran on;
   - any deviations.
3. Set both statuses to `completed`. Run `just advance-cycle SPEC-075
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
