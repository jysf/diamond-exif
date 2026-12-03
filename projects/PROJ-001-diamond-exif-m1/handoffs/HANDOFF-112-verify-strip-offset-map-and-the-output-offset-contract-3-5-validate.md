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
  id: HANDOFF-112
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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

# HANDOFF-112: Strip offset map and the output_offset contract (#3, #5), verify

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-044 to an independent `claude-opus-5-5` verifier. One run of `claude-sonnet-5-5` built it from HANDOFF-111 on `feat/spec-044-strip-offset-map` (PR #84):
- red `c01fd22`;
- green `264dfc1`;
- handback commits after those.

You did not write this change. Review it cold. The change: `git diff origin/main origin/feat/spec-044-strip-offset-map`.

**What the builder reported** (verify each; do not take it on trust):
- **AC1:** red with 35 wrong answers across the three patch-error plans; `None` at green.
- **AC3, debug at red:** 27.3 s, 10.2 s and 20.1 s; at green 0.39 s, 0.13 s and 0.12 s.
- **AC3, release, 64k, before → after:**
  - TIFF 2,152 → 25 ms (4N/N 15.3 → 3.4);
  - WebP LIST 767 → 9.8 ms (15.5 → 4.5);
  - WebP XMP 1,290 → 7.6 ms (15.0 → 4.7);
  - PNG and JPEG unchanged.
- **AC4:** the digest file is unchanged since red.
- **Deviation, AC2:** the enumeration is a union, about 220,000 plans, not the full product.
- **Side effect:** 64,000 public `output_offset` calls on a 64,000-patch plan went from 1,062 ms to 10,372 ms, because each call now validates the whole plan.

**Read first:**
- `AGENTS.md` §12 and §15 ("During verify").
- `guidance/toolchain-brief.md`.
- **The spec** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-044-*.md`: Design measurements, Design, AC1 to AC7, Failing Tests, Non-Goals.
- HANDOFF-111, the brief and its handback.
- `decisions/DEC-013-*.md`, parts 1 and 7.

## What to establish (evidence for each, not opinion)

Judge against this list. Mutants and faults outside it are notes unless they show a wrong output, a wrong record or a panic.

1. **AC4, no output change (the load-bearing guard).**
   - Confirm the golden file was blessed from the unchanged writer: at `c01fd22`, `src/` equals `origin/main`'s.
   - Confirm it is unchanged at the tip.
   - Re-run the digest test at the tip.
   - Show that the digest catches a change. Mutate the writer in a scratch copy so that one record offset is off by one only for PNG (for example in `finish`'s PNG arm), and confirm the digest test goes red.
2. **`OffsetMap` correctness.**
   - Read `OffsetMap::map`, its prefix sum and the boundary cases:
     - an offset equal to a removal's start, or to its end;
     - an offset equal to `input_len`;
     - adjacent removals (merged);
     - no removals at all.
   - Mutate it in scratch copies (an off-by-one in the `partition_point` predicate, `<` for `<=` at the removal start) and confirm AC2's tests go red.
   - Judge whether the AC2 union enumeration covers the cases a full product would. Name any shape it misses that the map could get wrong.
3. **AC1, the contract.**
   - At red: the test fails for the three patch cases.
   - At green: `output_offset` returns `None` for every plan `validate` rejects.
   - Valid plans give the same answers as before. AC2's guard passed at red, so compare at red and at green.
4. **AC3, linearity.**
   - Reproduce the release before and after with a copy of the probe (`/private/tmp/claude-501/spec044-design/probe/`, or the builder's under `/private/tmp/claude-501/spec044-build/`) in your own scratch directory: 4N/N at most 5 for the three shapes, PNG and JPEG no slower.
   - Run the three debug scaling tests at red, where they fail on time, and at green.
   - Judge whether the 4 s bound is robust on a slower CI runner (green's margin is roughly ten times).
5. **AC5, one validation.**
   - `finish` calls `apply_mapped` once and none of `output_offset`, `merged_removals` or `validate`. The PNG and WebP verify get `map.removals()`.
   - `webp::plan` builds one target-range set, and `overlap` and `flags_after` look ranges up in it.
   - `apply` and `apply_mapped` share one implementation.
   - Confirm nothing else in `src/write/` still calls `output_offset` per record. Grep the planners.
6. **The `output_offset` side effect.**
   - Measure it yourself.
   - Judge whether it is acceptable under the spec: Design item 3 accepts O(E log E) per call and makes a batch API a non-goal.
   - Judge whether the CHANGELOG states it clearly enough for a public caller who maps many offsets.
7. **Lints and safety.**
   - `#![forbid(unsafe_code)]` holds, and there are no new dependencies.
   - In the changed `src/` code: no indexing, no unchecked arithmetic, no `unwrap` or `expect`, no new `allow`.
   - No new public item. Check the rustdoc output or the diff for `pub ` beyond `pub(crate)`.
8. **AC6, the CHANGELOG.** Check every number and claim against your measurements and the code.
9. **Red commit.** Judge whether `c01fd22` meets `test-before-implementation`.
10. **Gates on 1.90.0, and clippy on latest stable too:**
    - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (no skips);
    - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
    - a 60 s `just fuzz-smoke` of `rewrite_tiff` and `rewrite_webp`.

    Report PR #84's CI state at the tip.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, **never pass `-m`**.
- Scratch copies and clones with their own `CARGO_TARGET_DIR`s, under `/private/tmp/claude-501/spec044-verify/`.

## Housekeeping

- Work on your own branch, `claude/spec-044-verify`, from the PR tip. Commit only the handback (this file and anything `just handback-sync` needs), push it, and say so. Do not push to the feature branch. Return the worktree to `feat/spec-044-strip-offset-map` with `git status` clean.
- Leave `fuzz/Cargo.lock` unmodified. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it. Leave no background processes.

## Expected Deliverables

Exactly ONE verdict, written into `## Handback` with evidence per item above:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Leave `tokens_total` null with a note that the orchestrator records the harness figure.

## Out of Scope

- Changing the build (you report; you do not fix).
- SPEC-045 to SPEC-047; a public batch offset API.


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
