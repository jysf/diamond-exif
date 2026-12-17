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
  id: HANDOFF-168
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-16
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-064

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

# HANDOFF-168: HEIC iloc field sizes (SPEC-064) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-064 to an independent `claude-opus-5-5` (verifier). You did not design or build this. Review it cold and check every claim against git, disk and ExifTool yourself.

**The change.** The HEIC walker used to refuse an `iloc` whose `base_offset_size` or `index_size` was anything but 0, 4 or 8. ExifTool 13.55 reads the item at every size from 0 to 15, so we read less, and `unread_items()` did not count it. jysf chose on 2026-12-16 to decode the field and read at least what ExifTool reads:
- The walker now accepts sizes 0 to 15. It decodes the field big-endian. A 9 to 15-byte field with non-zero leading bytes is taken as 0, as ExifTool takes it.
- It records one non-halting `NonstandardIlocFieldSize` per such field, base before index.
- `offset_size` and `length_size` are unchanged.
- The rule is DEC-025's amendment of 2026-12-16. The one reads-more case is DEC-026 difference 11 (a non-zero base at a size other than 4 or 8). Both are proposed and accepted when this spec merges.

- **PR #107**, branch `chore/spec-064-heic-iloc-field-sizes`.
- **Commits:** design `b3a7bdef`, red `3eab59a7`, green `981ff5d8`, handback `ec505429`. The tip is the commit after it, with this handoff.

## Context the Receiving Agent Needs

### Read
1. `AGENTS.md` §12 and §15 ("During verify"), and `guidance/toolchain-brief.md`.
2. **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-064-heic-iloc-field-sizes-read-every-index-size-and-base-offset.md`, including its measured table: rows I1–I6, B1–B6, X1, O1, O2, L1, which the build named FI1…FL1.
3. **DEC-025** (the `iloc` bullet and the amendment at the end), and **DEC-026** (difference 11 and "Issues, halts and bounds").
4. **HANDOFF-167's `## Handback`.**

### What to check
1. **The rule matches the DEC.**
   - Read the diff `b3a7bdef..ec505429` against DEC-025's amendment.
   - Build your own shapes (a separate builder; you may read `/private/tmp/claude-501/spec062/hb.py`, the design-time builder, but write your own) for every `iloc` version 0 to 2 and every base and index size 0 to 15.
   - Run ExifTool 13.55 (`-a -G1 -s -IFD0:Artist -Warning`) and the library on each.
   - **The defect that matters:** any shape where we read less than ExifTool with `unread_items() == 0`.
2. **Wide fields.** For 9 to 15 bytes, zero-led and non-zero-led, for both base and index:
   - Check the decode against DEC-025.
   - Check overflow: a large base plus offset must give `ExtentOutOfRange`, never a panic.
   - Check the per-entry bound still holds. A table of many entries, each with 15-byte base and index fields, must stay bounded in time and memory against input size.
3. **The issue.**
   - One `NonstandardIlocFieldSize` per field, base before index, at the `iloc` box offset.
   - None for version 0's reserved nibble.
   - Behaviour when the issue cap is already full or the walk halted.
   - Its `Display` and the three `Error` index tables.
4. **Difference 11.**
   - B2, B3 and B4 are `OursReadsMore(11)`, and every other new row is `Agree`.
   - The build recorded ExifTool's "Invalid EXIF header" on B2 and B4 where the design-time files were silent, because the 40 bytes before the item differ. Confirm the recorded text against live ExifTool.
   - Confirm that no row relies on a recorded difference it doesn't need.
5. **The judge change.**
   - `read_file` now tolerates stderr lines that start with "Use of uninitialized value" (row O1).
   - Confirm that nothing else is tolerated: other stderr, a non-zero exit, or a mixed stderr with one such line and one real error must all fail.
   - Show it red.
6. **Mutants.**
   - Re-form M1–M5 from HANDOFF-167 in a scratch clone and confirm the named tests fail.
   - Also try your own: base decoded little-endian, index ignored for version 2, the issue recorded at the entry instead of the box, and the old rule only for index.
   - The model fault is caught by the size seeds, control first.
7. **Nothing else moved.**
   - `git diff --stat origin/main -- tests/oracle-fixtures tests/golden fuzz/seeds` shows additions only: `records.txt` +40 and 27 new seeds.
   - Existing judge rows and `heic_walk.rs` expectations for offset and length sizes are unchanged. The listed changed expectations are justified.
   - `just oracle-record` is idempotent.
   - `fuzz/Cargo.lock` is unchanged.
   - No `#[allow]` was added anywhere.
8. **Gates at the tip.** The build ran the full suite before its last two small edits, so rerun everything:
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`, `just forbid-unsafe`;
   - a 60 s `heic_boxes` smoke;
   - `gh pr checks 107`.

### Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool: run it, never read its source, never pass `-m`. Run every call under `perl -e 'alarm 20; exec @ARGV' --`.
- Scratch work goes under `/private/tmp/claude-501/spec064-verify/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`. Wording-only nits go under a "nits" heading.

## Out of Scope

- HEIC parity on the full selector set (SPEC-062), its mutated-copy red-proofs (SPEC-065), audit wiring (SPEC-063).
- The TIFF engine's missing next-IFD pointer (SPEC-066).
- The `offset_size` and `length_size` rules (measured equal to ExifTool).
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
