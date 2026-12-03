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
  id: HANDOFF-105
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-03
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-043

project:
  id: PROJ-001
  stage: STAGE-016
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

# HANDOFF-105: Fuzz lock and crate docs (STAGE-016 review findings #6 and #7)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-043 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in one part: AC1 to AC6, red then green, ending with the PR opened. The design is done; the spec's *Design measurements* are the facts to start from. If one does not reproduce, add a question to `guidance/questions.yaml`, stop and report.

## Context the Receiving Agent Needs

Read in this order:
1. `AGENTS.md` §12, §13, §15 "During build" and "During ship".
2. `guidance/toolchain-brief.md`, `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-043-*.md`**: the source of truth (Context, Goal, Design measurements, Inputs, Outputs, AC1 to AC6, Failing Tests, Non-Goals, Notes).
4. `projects/PROJ-001-diamond-exif-m1/stages/STAGE-016-*.md` Design Notes items 6 and 7 (the external review's findings and the triage evidence).
5. The files in the spec's Inputs.

### Constraints

- `test-before-implementation`: the red commit holds the new layout tests (red on the stale lock) and the `--locked` flag (so `just lint-fuzz` is red); the green commit regenerates the lock and rewrites the crate introduction.
- `no-new-top-level-deps-without-decision`; `#![forbid(unsafe_code)]`; `src/` doc comments only.
- **New rule this spec creates:** `fuzz/Cargo.lock` is committed and kept current. Do **not** restore it after a run; if a run changes anything other than the `exif-core` version line, stop and report.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable (`just lint-fuzz` already pins `+stable`).
- Never pass `-m` to ExifTool. Never commit `decisions/INDEX.md`. Never `git stash` bare.
- Run anything over about 2 minutes in the background, and wait for it to finish before reporting. Leave no background processes.

### Housekeeping

- Work on `feat/spec-043-fuzz-lock-docs` (already checked out; it holds the frame and this design). Commit, push, and open the PR against `main`. If PR #81 (the stage frame) has not merged, say in the PR body that it includes the frame commits.
- Commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`; the PR body ends with `🤖 Generated with [Claude Code](https://claude.com/claude-code)` and names HANDOFF-105, SPEC-043, STAGE-016, PROJ-001.

## Expected Deliverables

- AC1 to AC6 met, red then green; the PR opened.
- **In the handback:** red and green SHAs; the red output of each new test and of `just lint-fuzz --locked` on the stale lock; the one-line `fuzz/Cargo.lock` diff; the new crate introduction, and for each claim in it the module or CHANGELOG line it rests on; `just doc` on 1.90.0 and stable; `git status` clean after `just lint-fuzz`; why no `[Unreleased]` entry; any deviation.

## Out of Scope

- Any library or CLI behaviour change; other dependency updates; module docs beyond the crate introduction; STAGE-016's other findings.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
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
