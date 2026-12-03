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
  id: HANDOFF-115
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

# HANDOFF-115: SPEC-045 punch-list build, HANDOFF-114 items 1 and 2

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-045 back to `claude-sonnet-5-5` (implementer) for a punch-list round on `feat/spec-045-borrowed-verify` (PR #85). The verify (HANDOFF-114) found the library change correct, with zero disagreements against the old comparison over every seed and about 52 million `VP8X` pairs. It found two test gaps, and jysf asked for a builder round and a re-verify. Both fixes are tests in `src/write/verify_tests.rs`. **No library code changes.**

## Context the Receiving Agent Needs

### Read first

1. `AGENTS.md` §15 ("During build").
2. `guidance/toolchain-brief.md`.
3. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-114-*.md`, `## Handback`: the two punch items, with the verifier's exact inputs and mutants.
4. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-113-*.md`, `## Handback`: your earlier fault table, which item 1 corrects.
5. `src/write/verify_tests.rs`: the PNG helpers (`png_chunk`, `png`, `png_idat`, `png_iend`, `png_text`, `verify_png`, `rm`), `png_an_extra_or_a_missing_kept_chunk_fails_check_scan` (line 740), and the WebP helpers and tests (line 771 onward).
6. `src/write/verify.rs`: `png_chunks`, `png_kept`, `verify_png` check (c), and `webp_same_chunk`.

### The two fixes

**Item 1 (M). The PNG length check is not an equivalent mutant.**

Add two cases to `png_an_extra_or_a_missing_kept_chunk_fails_check_scan` (or beside it, as named tests). Both run under `Authorship`, with `removed = []`, and both must return `Err(Check::Scan)` from the real verifier:
- **(a) Missing `IEND`:** the input is `png(&[png_idat()])`, with no `IEND`; the output is the same plus `png_iend()`.
- **(b) A chunk after `IEND`:** an `Author` `tEXt` after `IEND`, replaced in the output by a `zzZZ` chunk of the same length, so the trailer byte count is unchanged and check (b) passes.

Use the verifier's exact constructions from HANDOFF-114. If one does not reach check (c) as described (for example, an earlier check refuses it first), stop and report what it returns; do not bend the assertion.

**Item 2 (L). An input-side-only `VP8X` flag mask is caught by no `verify_webp` unit test.**

Add a `verify_webp` unit test where one of the three flag bits is legitimately kept on both sides. The verifier's suggestion: an `XMP ` chunk kept under `Gps`, with the `VP8X` XMP bit set on both sides, the identity strip of a file with nothing to remove, or a removal of something else. It must pass with the real verifier.

### Red and green

This round adds guards to a correct verifier, so the "red" is shown against planted faults in a scratch copy, as in HANDOFF-113:
- **Plant A:** `png_kept(&cin).zip(png_kept(&cout)).all(|(a, b)| a == b)` in place of `.eq(..)`. Both item 1 cases must fail under it, and pass with the real code.
- **Plant B:** mask the `VP8X` flag byte on the input side only. The item 2 test must fail under it, and pass with the real code.

Commit the tests in one commit (`test(spec-045): ...`). The red evidence is the planted-fault runs, recorded in the handback. Then add a docs commit with the handback.

Also correct HANDOFF-113's fault table: the "PNG comparison drops the length check" row said "equivalent mutant"; it now names the tests that catch it. Edit that one row, and note the correction and its date beside it.

### Constraints

- Only `src/write/verify_tests.rs` and the handoff files change. `src/write/verify.rs` and every other library file stay byte-identical. Check with `git diff --stat`.
- Do not re-bless `tests/golden/strip-digests.txt`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, never pass `-m`.
- Scratch (the planted-fault copies) under `/private/tmp/claude-501/spec045-build2/`, with its own `CARGO_TARGET_DIR`.

### Housekeeping

- Commit on `feat/spec-045-borrowed-verify` and push; PR #85 picks it up.
- Commit messages end with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>".
- Never merge the PR. Leave `fuzz/Cargo.lock` unmodified, and `git status` clean at the end. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it before you report. Leave no background processes.

## Expected Deliverables

Write all of this into this file's `## Handback`:
- the commit SHAs;
- **for each new case:** the real verifier's result, and its result under Plant A or Plant B;
- the corrected HANDOFF-113 row;
- the `verify_tests` count;
- `git diff --stat` for the round;
- **gate results:**
  - `just lint`, `just lint-no-allow`, `just forbid-unsafe`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips);
  - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
  - clippy on latest stable;
- any deviation.

## Out of Scope

- Any library change.
- The README (PR #86).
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
