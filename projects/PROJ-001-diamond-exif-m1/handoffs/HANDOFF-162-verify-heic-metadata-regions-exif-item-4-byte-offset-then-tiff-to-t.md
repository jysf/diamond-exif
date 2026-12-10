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
  id: HANDOFF-162
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-09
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

# HANDOFF-162: HEIC metadata regions (SPEC-061) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-061 to an independent `claude-opus-5-5` (verifier) for **verify round 2**. You did not build this or verify round 1. Review cold, and check every claim against git and disk yourself.

- **PR #106**, branch `chore/spec-061-heic-metadata-regions`.
- **Round 1:** HANDOFF-160 returned ⚠ PUNCH LIST at `d5a5959e`, three M items, all reading **less** than ExifTool 13.55:
  - **PL-1:** XMP in an `infe` of version 0 or 1 was not read.
  - **PL-2:** the 16-block Exif cap counted items, so 16 junk items hid a 17th with GPS.
  - **PL-3:** a split XMP decoy used up the join budget before a split Exif item.
- **jysf's decisions (2026-12-09):**
  - **PL-2:** the cap counts parsed blocks only. A valid item past it gets `TooManyExifBlocks`, recorded difference 9, which reads less and is flagged.
  - **PL-3:** split Exif items are joined before XMP-only ones, and the budget stays at the input length. What it still refuses keeps `ItemTooLarge`, recorded difference 10, which reads less and is flagged.
- **DEC-026** was reworded to match before the fix. Read its "An item is XMP", "Budget" and "Several Exif items" passages, recorded differences 7 to 10, and clarifications 3 and 7.
- **Fix round 1 (HANDOFF-161):** red `4e33d1f`, green `1ef6e03`, handback `8b68986`. It also added:
  - the spec's rows V1 to V7, plus Z12;
  - 13 seeds;
  - three `red_*` judge tests for the reads-less rule;
  - three model faults.

You make no code changes; you return one verdict.

## Context the Receiving Agent Needs

### Read
1. `AGENTS.md` §12 and §15 ("During verify"), and `guidance/toolchain-brief.md`.
2. **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-061-heic-metadata-regions-exif-item-4-byte-offset-then-tiff-to-t.md`, including the "Added at the verify" rows.
3. **DEC-026**, all of it.
4. **HANDOFF-160's `## Handback`** (round 1's evidence) and **HANDOFF-161's `## Handback`** (the fixes, the mutants, and its "decided where the DEC is silent" list).

### What to check
1. **Each punch item is closed.**
   - Read the diff `d5a5959e..8b68986a` against DEC-026.
   - Re-form each fix's reverting mutant on a scratch clone, and confirm it fails the named tests.
   - Rebuild the V1 to V7 shapes with your own builder (not the test code). Run ExifTool 13.55 (`-a -G1 -s -IFD0:Artist -GPSLatitude -XMP-dc:Creator -ICC_Profile:ProfileDescription -Warning`) and the library on each, and confirm the spec's outcome.
2. **The new rules in the reads-less direction.**
   - Hunt for shapes where the new rules still read less than ExifTool **without** a flagging issue. That is the defect class that matters.
   - Suggested shapes:
     - an item that is both Exif and XMP over the cap (Z12);
     - a valid Exif item over the cap that is split;
     - an Exif decoy that uses up the budget before another Exif item;
     - a 17th valid item in a second `meta`;
     - an `infe` v1 whose content type is `application/rdf+xml` but whose name says `Exif`;
     - a junk 17th item after 16 parsed blocks.
   - Any reading less with no `TooManyExifBlocks` or `ItemTooLarge` is a punch item. Reading less **with** the flag is the accepted difference 9 or 10. Confirm that it is accepted only where DEC-026 says.
3. **The oracle judge.**
   - `Rel::OursReadsLess` admits only differences 9 and 10, and only with their issue.
   - The three new `red_*` tests run control first and fail naming the difference.
   - Plant one fault on a scratch copy and show the judge goes red: either `TooManyExifBlocks` suppressed, or the join back to one pass.
   - `committed_records_match_live` passes with ExifTool.
   - The only changed record is `exiftool-heic-items/records.txt`.
4. **Regression.**
   - Round 1's checks still hold: the reporting order is unchanged by the two-pass join; zero-copy; scratch empty with no split item; the budget mutant; halts and the combined issue cap.
   - The fix-round note "each Exif TIFF parsed twice": confirm work stays bounded (16 parsed blocks, failed parses at the header). Run a stress shape of 65,536 junk Exif items and a 16 MiB input, and report time and peak memory.
5. **Fuzz.**
   - The model is still independent of `src/heic`, and its six faults are caught.
   - Run a 60 s `heic_boxes` smoke.
   - Seeds: 185 in `heic_boxes`, the earlier 172 unchanged; nothing else in `fuzz/seeds` changed against `origin/main`; `fuzz/Cargo.lock` unchanged.
6. **Wiring and docs.**
   - `TooManyExifBlocks` has `Display` and an entry in every exhaustive `Error` table.
   - The CHANGELOG is updated.
   - DEC-026 matches the code.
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
- Round 1's verifier builder is at `/private/tmp/claude-501/spec061-verify/builder/`. You may read it, but build your own shapes. Scratch work goes under `/private/tmp/claude-501/spec061-verify2/`, in a clean clone with its own `CARGO_TARGET_DIR`.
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
