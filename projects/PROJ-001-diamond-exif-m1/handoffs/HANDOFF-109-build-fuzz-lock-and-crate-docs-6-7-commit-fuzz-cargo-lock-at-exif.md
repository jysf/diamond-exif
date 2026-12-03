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
  id: HANDOFF-109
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

# HANDOFF-109: SPEC-043 punch-list build, HANDOFF-108 items 1 and 2

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-043 back to `claude-sonnet-5-5` (implementer) for a punch-list build round on `feat/spec-043-l1-l3` (PR #83). The re-verify (HANDOFF-108) returned three low-severity items, and jysf asked for a fix round. Item 3, the missing evidence in HANDOFF-107's handback, is already done: the orchestrator transcribed it. This round fixes items 1 and 2 only, both in `tests/release_layout.rs`, red first.

## Context the Receiving Agent Needs

### Read first

1. `AGENTS.md` §15 ("During build").
2. `guidance/toolchain-brief.md`.
3. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-108-*.md`: the `## Handback` gives the punch list and the exact mutants.
4. `tests/release_layout.rs`:
   - `fuzz_clippy_locked_problems`, `before_double_dash`, `without_comments`;
   - `fuzz_clippy_and_lint_fuzz_read_the_lock_locked`;
   - `red_proof_fuzz_clippy_locked_check_rejects_mutants`.
5. `app.just`, the `lint-fuzz:` recipe, and `.github/workflows/ci.yml`, the fuzz clippy step.

### The two fixes

**Item 1. A comment the check does not recognise can hide a missing `--locked`.** The check strips comments with `split(" #")`. It misses two forms:
- a recipe line `--manifest-path fuzz/Cargo.toml --all-targets<TAB># --locked`, where the shell drops the flag;
- a CI line ending ` # --locked`, where YAML ends the value at ` #` (the CI text goes through `without_comments`; check what that helper does with a trailing comment).

Both mutants also have ` -- -D warnings` removed.

Fix, as the verifier suggested:
- split each line on whitespace and stop at the first token that starts with `#`;
- require a `--locked` token, exactly that token, before the first `--` token.

Take care that this still handles the real files and every case the current red-proof covers.

**Item 2. A second, unlocked fuzz clippy after the locked one passes.** The check reads only the first matching CI line and the first recipe invocation. Fix:
- check every CI line that runs `clippy --manifest-path fuzz/Cargo.toml`;
- check every `cargo +stable clippy` invocation in the `lint-fuzz` recipe;
- each must be locked, and at least one must exist in each file.

**The red-proof.** Add four mutants to `red_proof_fuzz_clippy_locked_check_rejects_mutants`, built from the real files:
- the tab-led recipe comment;
- the YAML trailing comment;
- a second, unlocked CI fuzz clippy line after the real one;
- a second, unlocked invocation after the real one in the recipe.

Keep every existing mutant. The green test and the red-proof keep calling the same function.

**Not required.** The verifier noted these correct forms are rejected: `--frozen`; a CI `run: |` block split over lines; `PATH=...` and `cargo` on separate lines. You may accept `--frozen`, which implies `--locked`. Do not widen the parser for the other two. Say in the handback what you chose.

### Constraints

- `test-before-implementation`: a red commit with the four new mutants accepted (the red-proof fails), then a green commit.
- Only `tests/release_layout.rs` changes, plus this handoff. `src/`, `app.just`, `ci.yml` and `fuzz/Cargo.lock` must not change.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, never pass `-m`.

### Housekeeping

- Commit on `feat/spec-043-l1-l3` and push; PR #83 picks it up. Commit messages end with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>". Never merge the PR.
- Leave `fuzz/Cargo.lock` unmodified by your runs, and `git status` clean at the end. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it before you report. Leave no background processes.

## Expected Deliverables

Write all of this **into this file's `## Handback`**, not only in your final message: the last round's handback was thin, and the verifier flagged it.
- The red and green SHAs.
- For every mutant in the red-proof: accepted at red or not, and rejected at green.
- The `release_layout` test count.
- What you chose for `--frozen`.
- Gate results:
  - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (no skips);
  - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
  - clippy on latest stable.
- Any deviation.

## Out of Scope

- Any change outside `tests/release_layout.rs`.
- Widening the parser for multi-line `run: |` blocks or a split `PATH=` line.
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
