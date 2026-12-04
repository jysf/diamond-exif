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
  id: HANDOFF-120
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-04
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

# HANDOFF-120: SPEC-046 re-verify after the punch-list build

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-046 to an independent `claude-opus-5-5` verifier for a re-verify of PR #87 (`feat/spec-046-preview-carrier-parity`). HANDOFF-118 returned a punch list: 1 M and 5 L. One run of `claude-sonnet-5-5` fixed items 1, 3 and 5 from HANDOFF-119:
- red `a6af583`;
- green `788be06`;
- handback `cd886de`.

The orchestrator fixed item 4 (DEC-020's path) in `ff0ff12`. Items 2 and 6 were notes and need no action.

You did not write this change. Review it cold: `git diff ff0ff12 origin/feat/spec-046-preview-carrier-parity` for this round, and `git diff origin/main origin/feat/spec-046-preview-carrier-parity` for the whole spec.

**What the builder reported:**
- **The rule:** `png_chunk_rule`, `ChunkRule`, `RuleBy` and `RuleBy::removed_by` live in `src/policy.rs`, all `pub(crate)`.
  - `classify` is now those two calls.
  - `TrailerChunk` records `rule: Option<ChunkRule>` instead of `located`.
  - `trailer_chunk_removed` is the `eXIf` arm plus `removed_by`.
- **Coverage:** six constructed PNG trailers in `tests/preview_strip_parity.rs`, compared under the 22 policies: 218 findings, 0 disagreements. A pinned test, `constructed_png_trailers_are_emptied_exactly_where_the_rules_say`, has 14 hand-typed rows.
- **Faults:**
  - (a), the text arm of `png_chunk_rule` returning `None`, and (b), the same for `iCCP`, pass the comparison, because the planner and the preview move together. The pinned test catches them.
  - (c), the preview ignoring the rule, is red with 12 groups.
  - (d), ignoring `fully_framed`, is red with 43 groups.
- **Fuzz model:** the trailer is out of `Facts`, the always-true `PartialEq` is deleted, and the harness keeps its own rule.
- **Gates:** all pass. 1,754 tests pass. Golden digests are untouched.

## Read first

- `AGENTS.md` §15 "During verify".
- `guidance/toolchain-brief.md`.
- SPEC-046 and DEC-020's 2026-12-03 amendment.
- HANDOFF-118's `## Handback` (the punch list as found), and HANDOFF-119 (the brief and its handback).

## What to establish (evidence for each, not opinion)

Judge against this fixed list. A fault outside it is a note unless it shows a wrong disposition, wrong strip output, a wrong record or a panic.

1. **Item 1 is single-source.**
   - `png_chunk_rule` holds every arm the old `classify` had, unchanged in meaning; compare against `origin/main`'s `classify`.
   - The planner and the audit both call it.
   - `src/audit/preview.rs` has no chunk-type literal but `b"eXIf"`, no `chunk_class` call, and no trailer-specific carrier match.
   - The audit looks up each trailer chunk's `PngRegion` the way the planner does (by offset, from the same reader regions).
2. **No behaviour change.**
   - `tests/golden/`, `fuzz/seeds/` and `fuzz/Cargo.lock` are unchanged against `origin/main`, and the digest test passes.
   - The parity test is still 0 of 6,379 on the seeds.
   - Your HANDOFF-118 constructed probe inputs (`/private/tmp/claude-501/spec046-verify/probe/`, if still present; otherwise rebuild the key ones, A1b, A2, C1, C2 and D1) still give 0 disagreements under the 28 policies.
   - No new public API: `git diff origin/main -- src | grep '^+.*\bpub '` shows nothing that is not `pub(crate)` or `pub(super)`.
3. **The coverage guards.** In scratch copies with their own `CARGO_TARGET_DIR`, re-plant:
   - your HANDOFF-118 faults: the preview's text arm, and the preview's `iCCP` arm (now, the equivalent: the preview ignores the rule for that chunk type);
   - the builder's (a) to (d).

   Each must turn some test red. Say which test catches each, with counts. Check that the six constructed inputs really are what their names say: valid CRCs, unlocated as described, actually after `IEND`. Check that the pinned test's 14 rows are right by the rules in DEC-020's amendment and DEC-021, not just consistent with the code.
4. **Item 3.** `TrailerF`'s always-true `PartialEq` is gone; the trailer still reaches `h_want`; the harness does not call `png_chunk_rule` or any other new `src/` item. Run `just fuzz-smoke` (60 s).
5. **Item 5 and DEC-020.** The preview's module and function docs are accurate. DEC-020's amendment item 3 now names `png::trailer_chunks`.
6. **Red commit.** Judge whether `a6af583` meets `test-before-implementation` as the brief defined it for a no-behaviour-change refactor: the new inputs pass at red, and are shown to reach the arm by a planted fault.
7. **Gates on 1.90.0, plus clippy on latest stable (`rustup run stable cargo clippy --all-targets -- -D warnings`; report the version, which should be 1.100.1):**
   - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips);
   - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`.

   Report PR #87's CI state at the tip.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, **never pass `-m`**.
- Scratch copies under `/private/tmp/claude-501/spec046-verify2/`, each with its own `CARGO_TARGET_DIR`.

## Housekeeping

- Work on your own branch, `claude/spec-046-verify2`, from the PR tip. Commit only the handback (this file and anything `just handback-sync` needs), push it, and say so. Do not push to the feature branch.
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
- SPEC-047 and STAGE-016's other work.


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
