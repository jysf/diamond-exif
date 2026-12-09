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
  id: HANDOFF-152
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-059

project:
  id: PROJ-001
  stage: STAGE-020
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

# HANDOFF-152: C2PA detection (SPEC-059) (verify, round 3)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-059 to an independent `claude-opus-5-5` for round 3 of verify, on PR #104, branch `chore/spec-059-c2pa-detection`. You did not build this and did not verify earlier rounds. Review cold, and check claims against git and disk yourself.

- **Round 2** (HANDOFF-150, at `7462c9c`) returned ⚠ PUNCH LIST with 2 S items:
  1. The run-termination mutants O3 and O4 survived.
  2. Two measured split differences (S1: `Z` 1, 2, 2, 3; S8: `Z` 1, 3, 2) were unrecorded.
- **The orchestrator** recorded both in DEC-006 rule 4 (commit `a6d10ca`). Rule 2 is unchanged, by jysf's choice.
- **Fix round 2** (HANDOFF-151): red `1104717`, green `32d36bd`, handback `4e8bdcf`. It also fixed three wording nits.
- **The change since `a6d10ca`:** 6 files, +72/−11.

This round is scoped. Confirm round 2's items are closed and nothing regressed. A full re-audit is not needed: round 2's evidence (HANDOFF-150's Handback) covers the rest at `7462c9c`, and `src/` has since changed only in doc comments and tests. Check that claim. You return exactly one verdict and make no code changes.

## Context the Receiving Agent Needs

Read:
1. HANDOFF-150's Handback (the punch list) and HANDOFF-151's Handback (the fix claims).
2. The spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-059-*labe.md`, now with 23 fixture rows.
3. `decisions/DEC-006-*.md`, last amendment, rules 2 and 4.
4. `AGENTS.md` §15, "During verify".

### What to check

1. **The diff is what it claims.** `git diff 7462c9c HEAD -- src/` holds doc comments and test code only. Any non-comment line in non-test code is a finding.
2. **O3 and O4 are killed.**
   - In a scratch clone, apply each mutant: in `c2pa_regions`, a breaking segment is *skipped* rather than *ending* the run, for (O3) a missing header and (O4) a gap. Each must fail a named test.
   - Also check that the new unit cases' bytes would really complete a store if the breaking segment were skipped. Otherwise the case proves nothing.
3. **S1 and S8 are recorded:**
   - the two fixtures, with relation `Difference`, matching the verifier's shapes;
   - ExifTool 13.55 reads each as c2pa (run it yourself);
   - the record changed only by additions since `7462c9c`;
   - `committed_records_match_live` and the replay pass;
   - the J4 check covers them.
4. **Docs.**
   - DEC-006 rule 4 lists the three split differences.
   - The `c2pa_regions` doc and the CHANGELOG ("five recorded differences": count them against the fixture table) are right.
   - The spec table has 23 rows with correct relations.
   - The three nits are fixed.
5. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`;
   - `just oracle-record` in a scratch clone, which must change nothing;
   - `gh pr checks 104`.

   `fuzz/Cargo.lock`, `fuzz/seeds` and `decisions/INDEX.md` are unchanged against `origin/main`.

### Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: run it, never read its source, never pass `-m`.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- Scratch work goes under `/private/tmp/claude-501/spec059-verify3/`, with its own `CARGO_TARGET_DIR`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence in this file's `## Handback`. Wording nits that do not affect correctness go under a "nits" heading, not on the punch list.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `verdict`;
   - `basis: agent-result`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch, with the message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence for each check.

## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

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
