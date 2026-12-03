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
  id: HANDOFF-108
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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

# HANDOFF-108: SPEC-043 L1 to L3 follow-up, verify

## Delegation Summary

`claude-opus-5-5` (architect) hands the SPEC-043 L1 to L3 follow-up to an independent `claude-opus-5-5` verifier. HANDOFF-106 approved SPEC-043 (PR #82, merged as `d8c6ca1`) but left three low-severity observations. jysf asked for them to be fixed before ship. One run of `claude-sonnet-5-5` fixed them from HANDOFF-107 on `feat/spec-043-l1-l3` (PR #83):
- red `dc681d4`;
- green `afaf06a`;
- handback commits after those.

You did not write this change. Review it cold. The change: `git diff origin/main origin/feat/spec-043-l1-l3`.

**What the builder reported:**
- **L1:** a new shared `fuzz_clippy_locked_problems(ci, just)` with a red-proof over seven mutants. Five were accepted at red and all are rejected at green.
- **L2:** `fuzz_lock_problems` now requires exactly one `exif-core` entry. A duplicate entry appended after the real one was accepted at red and is rejected at green.
- **L3:** one sentence in `src/lib.rs` reworded per container, checked against `src/{jpeg,png,webp}/metadata.rs` and `src/audit/category.rs`.
- 37 `release_layout` tests pass; all gates are green.

**Read first:**
- `AGENTS.md` §15 "During verify".
- `guidance/toolchain-brief.md`.
- SPEC-043 (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-043-*.md`).
- HANDOFF-106's `## Handback`, for L1 to L3 as found.
- HANDOFF-107: the brief and its handback.

## What to establish (evidence for each, not opinion)

1. **L1 really guards.** In scratch copies of the real `ci.yml` and `app.just`, confirm `fuzz_clippy_locked_problems` rejects each of HANDOFF-106's three mutants and an outright drop. Then try faults the builder did not list:
   - `--locked` on a line of the recipe after the invocation ends (no `\` continuation);
   - the invocation split differently across lines;
   - `--locked=true` or `--frozen`;
   - a second fuzz clippy line in CI.

   Say whether each goes red and whether it should. A guard that rejects an equivalent correct form is a note; one that accepts a wrong form is a finding. Check that the comment stripping (`split(" #")`) cannot make the check pass vacuously or fail on the real files. Confirm the green test and the red-proof call the same function.
2. **L2.** Confirm a duplicate entry before or after the real one is rejected, the existing cases still are, and the real `fuzz/Cargo.lock` passes.
3. **L3.** Check every clause of the new sentence against the code: which readers locate XMP, ICC and IPTC per container, and what "in TIFF such blocks are ordinary IFD entries" means for the TIFF reader. Confirm the `src/` diff is doc comments only, and that `just doc` passes on 1.90.0 and stable.
4. **Red commit.** Judge whether `dc681d4` meets `test-before-implementation`: the new tests red at that commit for the stated reasons.
5. **Scope.** `app.just`, `.github/workflows/ci.yml` and `fuzz/Cargo.lock` are unchanged against `origin/main`; nothing outside L1 to L3 changed.
6. **Gates on 1.90.0, and clippy on latest stable too:**
   - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (no skips);
   - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`.

   Report PR #83's CI state at the tip.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, **never pass `-m`**.
- Scratch copies with their own `CARGO_TARGET_DIR`s, under `/private/tmp/claude-501/spec043-verify2/`.

## Housekeeping

- Work on your own branch, `claude/spec-043-verify2`, from the PR tip. Commit only the handback (this file and anything `just handback-sync` needs), push it, and say so. Do not push to the feature branch.
- Leave `fuzz/Cargo.lock` unmodified by your runs. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it before you report. Leave no background processes.

## Expected Deliverables

Exactly ONE verdict, written into `## Handback` with evidence per item above:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Leave `tokens_total` null with a note that the orchestrator records the harness figure.

## Out of Scope

- Changing the build (you report; you do not fix).
- STAGE-016's other specs.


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
