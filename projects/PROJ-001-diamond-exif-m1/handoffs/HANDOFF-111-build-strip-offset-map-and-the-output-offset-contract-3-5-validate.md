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
  id: HANDOFF-111
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-03
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-044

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

# HANDOFF-111: Strip offset map and the output_offset contract (#3, #5), build

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-044 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in one part: AC1 to AC7, ending with every gate green and the PR opened.

The design is done and measured. The spec is the source of truth. If a measurement in it does not reproduce (the release or debug times, the `output_offset` table), stop and report; do not change the design to fit. No decision record is needed: this makes the documented `output_offset` contract true and changes no format rule (DEC-013 parts 1 and 7 unchanged).

## Context the Receiving Agent Needs

### Read first, in this order

1. `AGENTS.md` §11, §12, §13, §15 ("During build" and "During ship", for the CHANGELOG rule).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-044-strip-offset-map-and-the-output-offset-contract-3-5-validate.md`**: Design measurements, Design, Inputs, Outputs, AC1 to AC7, Failing Tests, Non-Goals, Notes for the Implementer.
4. `decisions/DEC-013-*.md` parts 1 and 7.
5. The code named under the spec's Inputs: `src/write/plan.rs`, `src/write/mod.rs` (`finish`), `src/write/webp.rs` (`plan`, `flags_after`, `overlap`), `src/write/png.rs` (about line 450, the `HashSet` pattern), `src/write/verify.rs` (the `verify_png` and `verify_webp` signatures), and `src/write/exif_tests.rs:1657` (the wall-clock test pattern).
6. The probe crate `/private/tmp/claude-501/spec044-design/probe/` (`src/f3.rs`, `src/f5.rs`). Copy it into your own scratch directory and point its path dependency at your checkout. Do not edit the original.

### Order of work

1. **Red commit.** It holds:
   - the AC1 and AC2 unit tests in `plan.rs`; AC2's `apply_mapped` test comes later, in green;
   - `tests/strip_scaling.rs`;
   - `tests/strip_digests.rs`, with `tests/golden/strip-digests.txt` blessed from the **unchanged** writer (`DIAMOND_EXIF_BLESS_STRIP_DIGESTS=1`).

   Show red: AC1's three patch cases fail; the three scaling tests exceed 4 s (run them in the background, about 60 s). Show AC2's guard and AC4 green at red.
2. **Release "before" figures.** Build and run the copied probe at the red commit (`f3 tiff`, `f3 webp`, `f3 webpxmp`, `f3 png`, `f3 jpegxmp`, plus `f5`), and keep the output.
3. **Green commit(s).** `OffsetMap` and `apply_mapped`; `finish`; `output_offset`; the WebP target set; the `apply_mapped` test; the CHANGELOG entries.
4. **Release "after" figures.** Run the same probe at green and fill the AC3 table (4N/N per shape; PNG and JPEG against "before").
5. Gates, push, PR.

### Constraints

- `test-before-implementation`: red commit first, as above.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty.
- `#![forbid(unsafe_code)]`; the five-lint deny set in `src/` (checked arithmetic, no indexing, no panics).
- Never re-bless the digest file after the red commit. A changed digest is a finding to report.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. CI's clippy runs on latest stable: run clippy on both.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 for the oracle tests: run it, never read it, **never pass `-m`**.
- Scratch work (the probe copy) goes under `/private/tmp/claude-501/spec044-build/`, with its own `CARGO_TARGET_DIR`.

### Housekeeping

- Commit on `feat/spec-044-strip-offset-map` (it holds the design commit), push, and open the PR against `main`. Its description names HANDOFF-111, SPEC-044, STAGE-016, PROJ-001 and DEC-013, and ends with "🤖 Generated with [Claude Code](https://claude.com/claude-code)". Commit messages end with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>". Never merge the PR.
- `fuzz/Cargo.lock` is committed and read `--locked`. Leave it unmodified by your runs. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background, and wait for it to finish before you report. Leave no background processes.

## Expected Deliverables

Write all of this into this file's `## Handback`, not only into your final message:
- **SHAs:** the red and green commits.
- **Red evidence:**
  - AC1, per case;
  - the three scaling times;
  - AC2 guard and AC4 green at red.
- **The AC3 release table,** before and after:
  - for each of the five probe shapes, n = 16,000 and 64,000;
  - 4N/N;
  - the debug times of the three scaling tests at green.
- **The `f5` output after:** every patch-error plan now gives `None`.
- **AC4:** the digest file's 20 lines are unchanged since the red commit (`git diff <red> HEAD -- tests/golden/strip-digests.txt` is empty).
- **AC5:** the call sites in `finish` and in `webp::plan`.
- **The CHANGELOG text.**
- **Gate results,** including the four 60 s fuzz smokes.
- **Any deviation.**

## Out of Scope

- Everything under the spec's Non-Goals.
- STAGE-016's other specs (SPEC-045 to SPEC-047).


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
