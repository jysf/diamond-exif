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
  id: HANDOFF-113
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-03
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-045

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

# HANDOFF-113: Borrowed chunk comparison in PNG and WebP verify (#4), build

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-045 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in one part: AC1 to AC6, ending with every gate green and the PR opened.

The design is done and measured, and a prototype in a scratch tree confirmed the target. The spec is the source of truth. If a measurement does not reproduce (about 4.05× today, about 2.05× with borrowed comparisons), stop and report; do not change the design to fit. No decision record is needed: DEC-021 clause 6 and DEC-022 clause 9 keep their meaning.

**Branch base.** This branch, `feat/spec-045-borrowed-verify`, is stacked on SPEC-044's branch: PR #84 may not be merged yet, and SPEC-045 depends on it. Open the PR against `main` anyway. Its diff will include SPEC-044's commits until #84 merges; say so in the PR description.

## Context the Receiving Agent Needs

### Read first, in this order

1. `AGENTS.md` §11, §12, §13, §15 ("During build" and "During ship", for the CHANGELOG rule).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-045-borrowed-chunk-comparison-in-png-and-webp-verify-4-no-owned.md`**: Design measurements, Design, Inputs, Outputs, AC1 to AC6, Failing Tests, Non-Goals, Notes for the Implementer.
4. `decisions/DEC-021-*.md` clause 6 and `decisions/DEC-022-*.md` clause 9: the self-checks whose meaning must not change.
5. The code named under the spec's Inputs. In particular:
   - `src/write/verify.rs` (`verify_png`, `verify_webp`);
   - `src/write/verify_tests.rs` (the PNG helpers);
   - `tests/support/cli_tree.rs` (`peak_from`, `run_measured`, `skip`);
   - `tests/support/tools.rs:600` onward (the self-spawning child test).
6. The probe: `/private/tmp/claude-501/spec045-design/probe/src/f4.rs` (the in-place input builders) and the prototype diff in `/private/tmp/claude-501/spec045-design/tree/src/write/verify.rs`. Compare the latter with the repo's; it is a sketch, not code to copy. Copy the probe into your own scratch directory and do not edit the original.

### Order of work

1. **Red commit.**
   - It holds `tests/strip_memory.rs` and the AC2 unit tests.
   - Show both memory tests red, at about 4.05×.
   - Show the AC2 guards green on the unchanged verifier.
2. **Prove the guards.** In a scratch copy, plant each fault the spec names, and record which AC2 test catches which:
   - a WebP comparison that ignores the flag byte entirely;
   - one that drops the sequence-length check;
   - one that masks every `VP8X` regardless of its data length;
   - a PNG comparison that drops a chunk.
3. **Release "before" figures** with the copied probe at the red commit: 12, 50 and 100 MiB, PNG and WebP, the median of 3 runs.
4. **Green commit(s).** The borrowed comparisons in `verify.rs`, and the CHANGELOG entry.
5. **Release "after" figures,** the same runs at green.
6. Gates, push, PR.

### Constraints

- `test-before-implementation`: the red commit first, as above.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty.
- `#![forbid(unsafe_code)]`, and the five-lint deny set in `src/`.
- Do not re-bless `tests/golden/strip-digests.txt`. A changed digest is a finding to report.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. CI's clippy runs on latest stable: run clippy on both.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 for the oracle tests: run it, never read it, **never pass `-m`**.
- Scratch work (the probe copy, the planted-fault copies) goes under `/private/tmp/claude-501/spec045-build/`, with its own `CARGO_TARGET_DIR`s.

### Housekeeping

- Commit on `feat/spec-045-borrowed-verify` (it holds the design commit), push, and open the PR against `main`. Its description names HANDOFF-113, SPEC-045, STAGE-016, PROJ-001, DEC-021 and DEC-022, and notes the stacking on PR #84. It ends with "🤖 Generated with [Claude Code](https://claude.com/claude-code)".
- Commit messages end with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>". Never merge the PR.
- `fuzz/Cargo.lock` is committed and read `--locked`. Leave it unmodified by your runs. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background, and wait for it to finish before you report. Leave no background processes.

## Expected Deliverables

Write all of this into this file's `## Handback`, not only into your final message:
- the red and green SHAs;
- **red evidence:** both memory tests' peak ratio at red, and the AC2 guards green at red;
- **the planted-fault table:** fault → the test that caught it;
- **the release table, before and after:** PNG and WebP at 12, 50 and 100 MiB, medians of 3;
- the debug ratios of the two memory tests at green;
- **AC3:** the digest file unchanged;
- **AC4:** the comparison code in `verify_png` and `verify_webp`;
- the CHANGELOG text;
- **gate results,** including the two 60 s fuzz smokes and `DIAMOND_EXIF_REQUIRE_CLI_FS=1`;
- any deviation.

## Out of Scope

- Everything under the spec's Non-Goals.
- SPEC-046 and SPEC-047.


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
