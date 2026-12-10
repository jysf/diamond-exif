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
  id: HANDOFF-160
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

# HANDOFF-160: HEIC metadata regions (SPEC-061) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-061 to an independent `claude-opus-5-5` (verifier) for the **verify** cycle. You did not build this. Review cold, and check every claim against git and disk yourself.

- **PR #106**, branch `chore/spec-061-heic-metadata-regions`.
- **Design:** `7154b06`.
- **Build:** red `1013a66`, green `22df64e`, handback `ddeab99` and `0bb7a34`.
- **Orchestrator commit:** the build cost, the build's choices folded into DEC-026 as "Clarifications from the SPEC-061 build", and this handoff.

The change adds:
- `src/heic/metadata.rs` (631 lines): `read`, `read_with` (split items joined into a caller-owned buffer), Exif blocks, XMP and ICC regions;
- eight `Error` variants;
- `tests/heic_metadata.rs`;
- `tests/heic_items_oracle.rs`, with its judge `tests/support/heic_item_judge.rs`, its shapes `tests/support/heic_item_shapes.rs`, and its record `tests/oracle-fixtures/exiftool-heic-items/records.txt` (111 fixtures);
- a join model in `fuzz/shared/heic_box_invariants.rs`;
- 114 new `heic_boxes` seeds;
- docs.

The contract is the proposed DEC-026, clarifications included. jysf chose the caller-buffer join at design. You make no code changes; you return one verdict.

## Context the Receiving Agent Needs

### Read

1. `AGENTS.md` §12 and §15 ("During verify"), the lint rules, and `guidance/toolchain-brief.md`.
2. **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-061-heic-metadata-regions-exif-item-4-byte-offset-then-tiff-to-t.md`. It holds the measured table (rows P1 to C6, 97 design shapes), the API, and AC1 to AC12.
3. **DEC-026:** all of it, clarifications included. Also DEC-025 (the walker; clarifications 5 and 10), DEC-018, DEC-019 and DEC-006.
4. **The build handback** (`HANDOFF-159`): the "Decided where the DEC is silent" list, the deviations, and the Z1 to Z11 shapes.

### What to check

1. **The code is DEC-026.** Read `src/heic/metadata.rs` against every policy bullet and clarification:
   - item kinds and the exact content type;
   - duplicate `infe` (every kind) and duplicate `iloc` (last wins);
   - the order of metas and items;
   - the not-read checks and their order;
   - the join: the source per method, the clamp, length 0, a start past the end, borrowed or split, the budget;
   - the four Exif payload rules, in order;
   - `ExtraExif` and the block cap;
   - the XMP encoding (located, never inflated);
   - ICC `colr`;
   - halts and the combined issue cap.

   Also check that the code is panic-free under the five-lint deny set, that no `unsafe` is used, and that the `read_with` lifetime handling holds no self-reference.
2. **Direction of every choice.** Judge each build clarification, and each of the eight recorded differences. Does any make the library read **less** than ExifTool on a shape ExifTool reads? That is the privacy-relevant direction. In SPEC-060, two builder choices did, and verify caught them.

   Look especially at:
   - the not-read check order when several apply;
   - `ExtraExif` when the first Exif item is unreadable;
   - the cap of 16 blocks: is a 17th item's data lost for good?
   - XMP with a non-`application/rdf+xml` content type.
3. **The table, reproduced independently.**
   - Rebuild at least 10 shapes yourself in a scratch directory (any builder, not the test code), across all five groups (P, S, L, X, C), including at least 3 of the Z shapes.
   - Run ExifTool 13.55 (`-a -G1 -s -IFD0:Artist -XMP-dc:Creator -ICC_Profile:ProfileDescription -Warning`) and the library on each.
   - Confirm the record's ExifTool answers and DEC-026's outcome.
   - Then build at least 6 **new** shapes not in the table or Z, and report the library against ExifTool. Suggested:
     - an Exif item whose extents use `base_offset` and `index_size`;
     - an Exif item that is both split and past the end;
     - the same extent listed twice in one item;
     - an XMP item with protection 0 but method 1 and no `idat`;
     - a `colr` `prof` inside a second `ipco` in one `iprp`;
     - 17 Exif items where only the 17th holds GPS;
     - an Exif item whose TIFF data starts `MM\0*` after a non-zero offset.
4. **The oracle is real and red.**
   - `committed_records_match_live` passes with ExifTool present.
   - The four AC5 `red_*` tests run control first and fail naming their check.
   - Plant a fault in `src/heic/metadata.rs` on a scratch copy (for example: the content-type match made case-insensitive, or later-`iloc`-wins flipped), and show the oracle judge goes red.
5. **The fuzz model is independent.**
   - The join model must not call into `src/heic`.
   - Its three in-file faults are caught.
   - Plant one fault in the library (the clamp keeps one byte past the end) and show the model catches it on the seeds.
   - Run a 60 s smoke of `heic_boxes`.
   - Seeds: 172 in `fuzz/seeds/heic_boxes/` (58 old, unchanged); no other seed directory changed against `origin/main`; nothing copied into `fuzz/seeds/audit`.
6. **Buffer, budget, bounds.**
   - Re-form the budget-removal mutant; it must fail a named test.
   - Stress: an item with 65,535 extents of the whole input (the budget must hold memory to about the input size); 16 split items; a 16 MiB input. Report time and peak memory against the input size.
7. **Zero-copy.** Every block and region slice is a subslice of the input or the buffer; the buffer stays empty with no split item (AC6).
8. **Wiring and docs.**
   - The `Error` variants' `Display` and fields.
   - The exhaustive `Error` tables complete.
   - README and CHANGELOG.
   - `fuzz/Cargo.lock` unchanged, and `[dependencies]` empty.
   - No pre-existing record changed.
   - DEC-026 matches the code.
9. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`;
   - `gh pr checks 106`.

### Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. ExifTool 13.55: run it, never read its source, never pass `-m`. Run every ExifTool call under `perl -e 'alarm 20; exec @ARGV' --` (a file ending in a run of one byte value once made it hang). macOS has no `timeout`.
- Scratch work goes under `/private/tmp/claude-501/spec061-verify/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`. Wording-only nits go under a "nits" heading, not on the punch list.

## Out of Scope

Parity on real-world fixtures (SPEC-062), audit wiring (SPEC-063), and making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `verdict`, `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it.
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
