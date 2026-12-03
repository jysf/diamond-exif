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
  id: HANDOFF-114
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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

# HANDOFF-114: Borrowed chunk comparison in PNG and WebP verify (#4), verify

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-045 to an independent `claude-opus-5-5` verifier. One run of `claude-sonnet-5-5` built it from HANDOFF-113 on `feat/spec-045-borrowed-verify` (PR #85): red `2a0b863`, green `7c0db97`, handback `b51f877`.

The branch is stacked on SPEC-044 (PR #84). Review only SPEC-045's change: `git diff 35ca294 origin/feat/spec-045-borrowed-verify`, where `35ca294` is SPEC-044's ship commit. You did not write this change; review it cold.

**What the builder reported** (verify each; do not take it on trust):
- **Memory tests:** red at 4.10× and 4.09× (debug, 32 MiB), green at 2.09×.
- **Release medians:** 4.04× → 2.04× at 50 MiB and 4.02× → 2.02× at 100 MiB, for PNG and WebP.
- **Planted faults:** each fault caught by a named test. Two mutants were judged uncatchable:
  - dropping the PNG length check, called equivalent because `IEND` is always last;
  - removing the WebP RIFF-header comparison, called dead code because the walk rejects a changed header first.
- **Deviations:**
  - AC2 (vi) asserts `Check::Walk`, not `Scan`;
  - `peak_from` in `tests/support/cli_tree.rs` is now `pub`.

**Read first:**
- `AGENTS.md` §12 and §15 ("During verify").
- `guidance/toolchain-brief.md`.
- **The spec** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-045-*.md`: Design measurements, Design, AC1 to AC6, Failing Tests, Non-Goals.
- HANDOFF-113: the brief and its handback.
- `decisions/DEC-021-*.md` clause 6 and `decisions/DEC-022-*.md` clause 9.

## What to establish (evidence for each, not opinion)

Judge against this list. Faults outside it are notes unless they show a wrong check result, a wrong output or a panic.

1. **The comparison relation is unchanged (the load-bearing point).**
   - Read `webp_same_chunk` and the PNG `png_kept(..).eq(..)` against the old masked-copy code, and argue equivalence case by case:
     - two `VP8X` chunks both holding the flag byte;
     - one holding it and one not;
     - neither holding it;
     - non-`VP8X` chunks;
     - an unequal number of kept chunks.
   - Then test it. In a scratch copy, run the old and new comparison functions side by side over every pair of kept-chunk sequences you can build. At least: every seed of `fuzz/seeds/rewrite_webp` and `rewrite_png`, stripped under the five presets, with the input's and output's chunk lists. Also over hand-made `VP8X` pairs that differ in each bit of the flag byte and in each other byte. Report any disagreement.
2. **The two "uncatchable" mutants.**
   - Confirm or refute that dropping the PNG length check is equivalent. Can a kept-chunk sequence ever be a strict prefix of the other's at check (c)? Think of chunks after `IEND` when `trailer_kept`, and a missing `IEND`.
   - Confirm or refute that the WebP header-word comparison is unreachable. Does any input reach check (c) with a different `RIFF` or `WEBP` word in the output?
   - If either is reachable, write the case. That is a finding with its test.
3. **AC1, memory.**
   - Run the two memory tests at red (expect about 4.1×, red) and at green (about 2.1×).
   - Confirm the child builds its input without a second full-size buffer.
   - Confirm the parent parses the peak with the same function the CLI tests use.
   - Confirm a missing `/usr/bin/time` skips loudly and fails under `DIAMOND_EXIF_REQUIRE_CLI_FS=1`.
   - Reproduce the release medians at 50 MiB, before and after, with a copy of the probe.
   - Judge whether the 2.5× bound is robust on Linux CI. `-v` reports kilobytes, and the parent's own memory is not counted.
4. **AC2, the guards.**
   - Re-plant the builder's faults and confirm the named tests catch them.
   - Plant one more: mask the flag byte of a `VP8X` on only one side. Say which test catches it.
5. **AC3.** `git diff 2a0b863 HEAD -- tests/golden/` is empty, and `strip_digests` passes at the tip.
6. **AC4.** `verify_png` and `verify_webp` hold no `to_vec`, `to_owned`, `clone` or `Vec<Vec<u8>>` of chunk bytes. Nothing else in `src/` changed beyond `verify.rs`.
7. **Lints and safety.**
   - `#![forbid(unsafe_code)]` holds.
   - No new dependencies.
   - The changed library code has no indexing, unchecked arithmetic, `unwrap`, `expect` or new `allow`.
   - No new public item. Check that the `peak_from` visibility change is test-support only.
8. **AC5, the CHANGELOG.** Check every number and claim against your own measurements.
9. **Red commit.** Judge whether `2a0b863` meets `test-before-implementation`.
10. **Gates on 1.90.0, and clippy on latest stable too:**
    - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips);
    - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
    - a 60 s `just fuzz-smoke` of `rewrite_png` and `rewrite_webp`.

    Report PR #85's CI state at the tip.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, **never pass `-m`**.
- Scratch copies with their own `CARGO_TARGET_DIR`s, under `/private/tmp/claude-501/spec045-verify/`.

## Housekeeping

- Work on your own branch, `claude/spec-045-verify`, from the PR tip. Commit only the handback, push it, and say so. Do not push to the feature branch. Return the worktree to `feat/spec-045-borrowed-verify` with `git status` clean.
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
- The README.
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
