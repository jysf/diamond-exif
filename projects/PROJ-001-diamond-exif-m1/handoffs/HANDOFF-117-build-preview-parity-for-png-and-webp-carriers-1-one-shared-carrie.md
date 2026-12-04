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
  id: HANDOFF-117
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-03
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-046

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

# HANDOFF-117: Preview parity for PNG and WebP carriers (#1), build

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-046 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in one part: AC1 to AC6, ending with every gate green and the PR opened.

The design is measured and prototyped. **DEC-020's amendment of 2026-12-03 is normative.** Before you start, check its status line in `decisions/DEC-020-*.md`. If it still says "proposed", stop and report.

The spec is the source of truth. If a measurement does not reproduce, stop and report; do not change the design to fit. The measurements to check:
- 1,635 of 6,379 region findings disagree today;
- the carrier rule alone leaves 18 trailer cases.

The same applies to an expectation that changes outside the three classes (`Carrier`, `RawProfile`, an emptied PNG trailer).

## Context the Receiving Agent Needs

### Read first, in this order

1. `AGENTS.md` §11, §12, §13, §15 ("During build" and "During ship", for the CHANGELOG rule).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-046-preview-parity-for-png-and-webp-carriers-1-one-shared-carrie.md`. Read the Design measurements, Design, Inputs, Outputs, AC1 to AC6, Failing Tests, Non-Goals and Notes.
4. **The decisions:**
   - `decisions/DEC-020-*.md`, the 2026-11-24 and 2026-12-03 amendments;
   - `decisions/DEC-021-*.md`, clause 4 and the SPEC-037 clarifications;
   - `decisions/DEC-022-*.md`, clause 4;
   - `decisions/DEC-009-*.md`, rule 2.
5. The code named under the spec's Inputs.
6. **The probe:** `/private/tmp/claude-501/spec046-design/probe/src/parity.rs`, with its outputs `parity-main-all.txt` and `parity-proto.txt`, and the prototype change in `/private/tmp/claude-501/spec046-design/tree/src/audit/preview.rs`. The prototype is a sketch: it calls the rule through `write`, and the build moves the rule to `policy`. Copy the probe to your own scratch directory and point its path dependency at your checkout.

### Order of work

1. **Red commit.** It holds:
   - the AC1 unit tests;
   - `tests/preview_strip_parity.rs`, the AC2 test and its four named cases.

   Show red, all with the writer and preview unchanged:
   - 1,635 disagreements;
   - the carrier and raw-profile unit tests;
   - the `LIST`, carrier-trailer and `eXIf`-trailer named cases.
2. **Green commit(s):**
   - move the rule;
   - apply it in the preview;
   - record the trailer facts in the audit and apply the trailer rule;
   - update the docs and the README sentence;
   - write the CHANGELOG entry.
3. **Expectations.** Update the existing tests and goldens that encoded the old preview. Each change goes in the handback table: file, test or golden line, old disposition, new disposition, class.
4. **Prove it.** The probe shows 0 disagreements at green, and the parity test passes.
5. Gates, push, PR.

### Constraints

- `test-before-implementation`: the red commit comes first.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty.
- `#![forbid(unsafe_code)]`, and the five-lint deny set in `src/`.
- No new public item. Do not re-bless `tests/golden/strip-digests.txt`: the writer must not change.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- Clippy on latest stable with `rustup run stable cargo clippy --all-targets -- -D warnings`. Report the version that answered; a 1.98.0 toolchain is also installed and is not latest.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 for the oracle tests: run it, never read it, **never pass `-m`**.
- Scratch work goes under `/private/tmp/claude-501/spec046-build/`, with its own `CARGO_TARGET_DIR`.

### Housekeeping

- Commit on `feat/spec-046-preview-carrier-parity` (it holds the design commit), push, and open the PR against `main`.
  - The PR description names HANDOFF-117, SPEC-046, STAGE-016, PROJ-001, DEC-009, DEC-020, DEC-021 and DEC-022, and ends with "🤖 Generated with [Claude Code](https://claude.com/claude-code)".
  - Commit messages end with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>".
  - Never merge the PR.
- Leave `fuzz/Cargo.lock` unmodified. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background, and wait for it to finish before you report. Leave no background processes.

## Expected Deliverables

Write all of this into this file's `## Handback`:
- the red and green SHAs;
- **red evidence:** the parity count and the failing unit and named tests;
- the probe count at green (0) and the parity test's printed totals;
- **the changed-expectations table** (AC4);
- **the AC3 grep:** one definition of each shared rule, and its callers;
- the trailer mechanism you chose, and where the record lives;
- the CHANGELOG and README text;
- **gate results,** including the four fuzz smokes and the stable clippy version;
- any deviation.

## Out of Scope

- Everything under the spec's Non-Goals.
- SPEC-047.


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
