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
  id: HANDOFF-164
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-10
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-061

project:
  id: PROJ-001
  stage: STAGE-020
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

# HANDOFF-164: HEIC metadata regions (SPEC-061) (verify, round 3)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-061 to an independent `claude-opus-5-5` (verifier) for **verify round 3**. You did not build this or run rounds 1 and 2. Review cold, and check every claim against git and disk yourself.

- **PR #106**, branch `chore/spec-061-heic-metadata-regions`.
- **History:**
  - **Round 1** (HANDOFF-160): three items that read less than ExifTool. They were fixed in round 1 (HANDOFF-161), and round 2 confirmed them closed.
  - **Round 2** (HANDOFF-162, at `86188ecc`):
    - **PV2-1 (M):** failed TIFF parses were not bounded once the cap counted only parsed blocks.
    - **PV2-2 (M):** a full issue list swallowed the reads-less flag.
    - **PV2-3 (S):** item resolution was quadratic.
  - **jysf chose** (2026-12-10) a count of unread items kept outside the issue list: `HeicMetadata::unread_items()`.
- **Fix round 2** (HANDOFF-163): red `6cc19c1`, green `c2d3179`, docs `9c657a7`.
  - **PV2-1:** `src/tiff/mod.rs` `read_ifd` reads the next-IFD pointer before the entries. This is the **shared TIFF engine**.
  - **PV2-2:** `unread_items()`, a judge rule for it, row V8 and a fuzz model count.
  - **PV2-3:** a per-`meta` sorted index.
- **DEC-026** is reworded to match:
  - "Bounds" and "Unread items, outside the issue list";
  - recorded differences 9 and 10, and the closing paragraph;
  - "Neutral" under Consequences;
  - build clarification 10.

You make no code changes; you return one verdict.

## Context the Receiving Agent Needs

### Read
1. `AGENTS.md` §12 and §15 ("During verify"), and `guidance/toolchain-brief.md`.
2. **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-061-heic-metadata-regions-exif-item-4-byte-offset-then-tiff-to-t.md`, including the "Added at the verify" rows V1 to V8.
3. **DEC-026**, all of it.
4. **The `## Handback` sections of HANDOFF-162 and HANDOFF-163.**

### What to check
1. **Round 2's items are closed.**
   - Read the diff `86188ecc..9c657a72` against DEC-026.
   - Re-form each reverting mutant on a scratch clone and confirm it fails the named tests.
   - Rebuild V8 with your own builder. Run ExifTool 13.55 (`-a -G1 -s -IFD0:Artist -GPSLatitude -XMP-dc:Creator -Warning`) and the library on it.
2. **The shared TIFF engine change (PV2-1).**
   - Is success unchanged for every input?
   - When can the reported error now differ? DEC-026 "Neutral" names one case: an entry error and a missing pointer together.
   - Confirm that no pre-existing record, golden or expectation changed against `origin/main` (only `tests/oracle-fixtures/exiftool-heic-items/records.txt` is new).
   - Run the JPEG, TIFF, PNG and WebP oracle and mutation suites.
   - Check whether any caller depended on entries being read before the pointer error. Look for partial-IFD recovery in the tolerant walk (DEC-001).
3. **`unread_items()` cannot be hidden.**
   - Hunt for shapes where the library reads less than ExifTool with `unread_items() == 0`. That is the defect class that matters.
   - Suggested shapes:
     - a halted walk (`TooManyBoxes`/`TooManyItems`) before or after the item;
     - `read` against `read_with` on a split item over the cap;
     - an item refused by both the cap and the budget;
     - Z12;
     - two `meta`s, where the cap is reached in the first.
   - Check that the judge's "list is full" rule cannot excuse a missing count.
4. **Bounds hold.**
   - Your own stress shapes, with time and peak memory against input size:
     - many junk Exif items over a late-failing TIFF;
     - the most items a walk keeps;
     - a 16 MiB input with 16 split items.
   - Confirm the guard tests (`failed_tiff_parses_cost_o1`, `item_resolution_is_linear`) measure what they claim.
   - Check the deviations: 21,800 items rather than 32,700, and unlocated items for the resolution guard.
5. **Earlier rounds still hold.**
   - Rerun round 1's and round 2's reverting mutants for PL-1 to PL-3. They should still fail.
   - Zero-copy, an empty scratch with no split item, and halts.
   - The oracle's `red_*` tests run control first.
   - `committed_records_match_live` passes with ExifTool.
6. **Fuzz.**
   - The model is independent of `src/heic`, and its seven faults are caught.
   - Run a 60 s `heic_boxes` smoke.
   - Seeds: 186 in `heic_boxes`, the earlier 185 unchanged; nothing else in `fuzz/seeds` changed against `origin/main`; `fuzz/Cargo.lock` unchanged.
7. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`;
   - `gh pr checks 106`.

### Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: run it, never read its source, never pass `-m`. Run every call under `perl -e 'alarm 20; exec @ARGV' --`, because macOS has no `timeout`.
- Earlier verifiers' builders are under `/private/tmp/claude-501/spec061-verify/` and `spec061-verify2/`. You may read them, but build your own shapes. Scratch work goes under `/private/tmp/claude-501/spec061-verify3/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`. Wording-only nits go under a "nits" heading.

## Out of Scope

- The walker's `index_size` 2 rule (SPEC-062).
- Parity on real-world fixtures (SPEC-062) and audit wiring (SPEC-063).
- Making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `verdict`, `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch, with the message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence for each check.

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
