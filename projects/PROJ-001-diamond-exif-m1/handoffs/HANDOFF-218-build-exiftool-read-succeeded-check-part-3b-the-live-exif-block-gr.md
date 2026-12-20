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
  id: HANDOFF-218
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-20
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-077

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

# HANDOFF-218: ExifTool read-succeeded check, part 3b: the live exif-block grid and policy tests (SPEC-077) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-077 to `claude-sonnet-5-5`
(implementer) for **build**. The change is test-only, with no record change:
- a shared batch helper in `tests/support/exif_block_records.rs` runs
  SPEC-074's `evidence_run` over a batch's files and checks each file with
  `check_reading`, `expected_type` and `EXIF_BLOCK_READ_FAILS`;
- it is wired into the three `read_block_text` call sites of
  `tests/exif_block_live.rs` and `tests/exif_block_policy_live.rs`;
- each run requires the table to be used exactly;
- each check gets a red test.

Build it red, then green.

- **Branch:** `spec/exiftool-absence-judges-3b`, from `origin/main`
  `f3a17984`. It starts with SPEC-076's ship commit (`38804b4a`) and the
  SPEC-077 design. Open no PR.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-077-exiftool-read-succeeded-check-part-3b-the-live-exif-block-gr.md`. Its "Measured at design" and "The rule" are
     binding;
  3. `tests/support/exif_block_records.rs`: `evidence_run`,
     `expected_type`, `check_reading` and `EXIF_BLOCK_READ_FAILS`;
  4. `tests/exif_block_live.rs` `live`, and
     `tests/exif_block_policy_live.rs` `run` and the malformed-copies
     test;
  5. `tests/exif_block_oracle.rs` around `read_live_checked`, for the
     style.

## Work order

1. **Red.** Add the Failing Tests and the helper stubbed to return `Ok`.
   Commit this alone as red, and show the failures.
2. **Green.** Write the helper, then wire it into all three call sites with
   the exactness counts (AC2). Report both files' test times before and
   after.
3. **Red proofs.**
   - Disable one check at a time: the type comparison, the missing-row
     check, the per-section type rule and the exemption match. Then disable
     the helper call at each call site.
   - Show that each red test fails only under its own check, at its own
     assertion, and that each call-site disablement fails that test's
     exactness count.
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`.
   - Restore each change, and report the table.
4. **Full suite and gates** (AC4, AC5), on the commit you hand back.

## Stop and report

Stop and report, rather than working around it, if:
- any reading other than the two `no-ifd0` sources fails;
- a count or judge result moves;
- the table would need a row.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put
  an alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec077-build/`. Never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- The full suite takes about 12 minutes; run it in the background. **The
  last full-suite run must be on the commit you hand back.**
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

Parts 3c–3e, `exif_block_sweep_live`, `exif_block_order_sweep_live`,
and any change to `judge`, `read_block_text`, the selectors, a shape or
`EXIF_BLOCK_READ_FAILS`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null`
     and `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with:
   - the commits and the red output;
   - the evidence for each AC;
   - the red-proof table and the call-site list;
   - the timings;
   - the gates, naming the commit the full suite ran on;
   - any deviations.
3. Set both statuses to `completed`. Run `just advance-cycle SPEC-077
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
