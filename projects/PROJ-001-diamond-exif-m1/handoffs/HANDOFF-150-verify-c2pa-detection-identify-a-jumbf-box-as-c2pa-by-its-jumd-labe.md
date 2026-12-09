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
  id: HANDOFF-150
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

# HANDOFF-150: C2PA detection (SPEC-059) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-059 to an independent `claude-opus-5-5` (verifier) for round 2 of verify. You did not build this, and you are not the round-1 verifier. Review cold, and check every claim against git and disk yourself.

- **PR:** #104, branch `chore/spec-059-c2pa-detection`.
- **Round 1:** HANDOFF-148 verified at `b3ecb3c` → ⚠ PUNCH LIST, 5 S items.
- **Then:**
  - jysf chose (2026-12-08) that the code follows a reworded DEC-006 rule 2, which defines the split-store run, and that the `audit` fuzz seeds go to a follow-up spec. Commit `0d756d0`.
  - Fix round HANDOFF-149: red `c7822fb`, green `6708a18`, handback `3e18a07`.

You make no code changes. Return exactly one verdict.

## Context the Receiving Agent Needs

1. `AGENTS.md` §12 and §15 (during verify; oracle-must-be-shown-red), and `guidance/toolchain-brief.md`.
2. The spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-059-*labe.md`: its fixture table, now 21 rows, and AC1 to AC9.
3. `decisions/DEC-006-*.md`, last amendment: rules 1 to 4 as reworded.
4. HANDOFF-148's Handback (round-1 evidence and punch list) and HANDOFF-149's Handback (the fix claims).

### What to check

1. **Each punch item is closed:**
   - **P1:** `c2pa_regions` in `src/audit/mod.rs` is rule 2 exactly. That covers the run, each way a run ends, other `En` values not ending it, the reassembly, rule 1 on the reassembled box, and only the run named `c2pa`.
   - **P2:** M9 and M10 are killed.
   - **P3:** the six split fixtures and their relations; the record changed only by additions.
   - **P4:** the two comments.
   - **P5:** J5 and its three red-proofs.
2. **Measure the rule yourself.** Build at least three split shapes the fixtures do not hold, compare ExifTool 13.55 with `exif-audit`, and say whether each matches rule 2's prediction and ExifTool. Suggestions:
   - a three-part run with a duplicate in the middle;
   - a run interrupted by a new `Z` = 1 of the same `En` that is itself a C2PA store;
   - `Z` = 1 alone, holding a complete box, followed by a stray `Z` = 2.
3. **Harness model.** `model_c2pa_regions` in `fuzz/shared/audit_invariants.rs` must be an independent restatement, not a copy of `c2pa_regions`. Plant one fault in each and show the other catches it, through `the_audit_fuzz_harness_agrees_on_every_fixture` or a 60 s `audit` smoke.
4. **Bounds.** Is the run logic bounded in time and memory over 4096 segments? Is it panic-free? Run a scratch stress test.
5. **Nothing else changes.** Repeat round 1's comparison at the tip against `origin/main`, over the fuzz seeds and the 21 fixtures: `exif-audit --json`, and `strip` under the 5 presets. The only difference allowed is the region name.
6. **Mutants.** Re-form M1 to M10 in a scratch clone. Add one of your own on run termination.
7. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`;
   - `just oracle-record` in a scratch clone, which must change nothing;
   - `gh pr checks 104`.

   `fuzz/Cargo.lock` is unchanged, and no audit seed was added.
8. **Docs.** DEC-006 rules 2 and 4, the CHANGELOG, the README, and the doc comments match the code.

### Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: run it, never read its source, never pass `-m`.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- Scratch work goes under `/private/tmp/claude-501/spec059-verify2/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`.

## Out of Scope

Fixes; the seeds follow-up; manifest parsing, HEIC and `XLBox`; DEC wording, which you may propose in the handback.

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
