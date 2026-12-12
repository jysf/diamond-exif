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
  id: HANDOFF-166
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-11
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

# HANDOFF-166: HEIC metadata regions (SPEC-061) (verify, round 4)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-061 to an independent `claude-opus-5-5` (verifier) for **verify round 4**. This is a **narrow** verify. You did not build this or run earlier rounds; check every claim against git and disk yourself.

- **PR #106**, branch `chore/spec-061-heic-metadata-regions`.
- **Verify round 3** (HANDOFF-164, at `bbc06d3b`) confirmed round 2's items closed and found one S item.
  - **PV3-1:** under `read` (no scratch buffer), a split item can be left unread while `unread_items()` is 0. The verifier's shape is 1,100 unlocated Exif items, then a split GPS item: the issue list fills before `FragmentedItem` is recorded.
  - jysf chose (2026-12-11) to count it. DEC-026 was reworded in `16f0cc84`:
    - the opening "Where we differ" paragraph;
    - "Unread items, outside the issue list";
    - the closing paragraph of "Recorded differences";
    - difference 6;
    - "Neutral";
    - clarification 10.
- **Fix round 3** (HANDOFF-165): red `a4a05bbe`, green `8838de92`, handback `4538529c`.
  - It adds one line, `w.unread = true;`, where `FragmentedItem` is raised in `src/heic/metadata.rs`.
  - It updates the doc comment, adds fuzz-model fault 8, the `issue_cap_split()` shape and the seed `item-v9-issue-cap-split`.
  - It adds new and changed tests. Several existing `read`-side expectations moved from 0 to 1 or 2 (listed in HANDOFF-165's handback).

You make no code changes; you return one verdict.

## Context the Receiving Agent Needs

### Read
- DEC-026: the passages above, and "Issues, halts and bounds".
- The `## Handback` sections of HANDOFF-164 (PV3-1) and HANDOFF-165.
- The diff `bbc06d3b..4538529c`.

### What to check
1. **PV3-1 is closed.**
   - Rebuild the verifier's shape with your own builder. Run ExifTool 13.55 (`-a -G1 -s -GPSLatitude -Warning`, under `perl -e 'alarm 20; exec @ARGV' --`), `read` and `read_with` on it.
   - Re-form the reverting mutant (delete `w.unread = true;`) in a scratch clone, and confirm the named tests fail.
   - Confirm fault 8 is caught by the new seed.
2. **The changed expectations are right.** Each `read`-side 0 → 1 or 2 must be a split item that `read` refuses. Check that no count is doubled:
   - an item that is both kinds;
   - an item over the cap that is also split;
   - an item over the budget under `read_with` against `read`.

   Check that `read_with` counts are unchanged on every row.
3. **The class is closed on both entry points.** Hunt for any remaining shape where `read` or `read_with` reads less than ExifTool with `unread_items() == 0`, other than a walker halt before the item. That case is a known DEC-025 follow-up for SPEC-063.
4. **Nothing else moved.**
   - The diff touches only what HANDOFF-165 lists.
   - `git diff --stat origin/main -- tests/oracle-fixtures tests/golden` shows only `exiftool-heic-items/records.txt`, unchanged since `6cc19c16`.
   - 187 `heic_boxes` seeds, the earlier 186 unchanged.
   - `fuzz/Cargo.lock` unchanged.
5. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`;
   - a 60 s `heic_boxes` smoke;
   - `gh pr checks 106`.

### Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool: run it, never read its source, never pass `-m`, and run every call under an alarm.
- Scratch work goes under `/private/tmp/claude-501/spec061-verify4/`, in a clean clone with its own `CARGO_TARGET_DIR`. Earlier verifiers' scratch (`spec061-verify*`) may be read.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`. Wording-only nits go under a "nits" heading.

## Out of Scope

- Walker halt rules and the `index_size` 2 rule (SPEC-062 and SPEC-063).
- The TIFF engine (verified neutral in round 3).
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
