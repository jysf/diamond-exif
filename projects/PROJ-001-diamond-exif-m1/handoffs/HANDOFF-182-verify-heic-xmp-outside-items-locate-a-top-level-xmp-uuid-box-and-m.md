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
  id: HANDOFF-182
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-067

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

# HANDOFF-182: HEIC metadata outside items: locate XMP and plain TIFFs, count the rest (SPEC-067) (verify, round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-067 to an independent `claude-opus-5-5` (verifier) for **verify round 1**. You did not design or build it. Check every claim against git, disk and live ExifTool 13.55 yourself. You make no code changes, and you return exactly one verdict.

- **PR #109**, branch `chore/spec-067-heic-outside-items`, from `origin/main` `3a17aa05`.
- Design `cf20f6b1`; red `669c54c4`; green `e667d9d1`; build handback `1c049c82`; cost record on top.
- Read first: the spec (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-067-*.md`: "Decided at design", "Measured at design", "The rule" §1–§5, AC1–AC10, Failing Tests), the build handoff HANDOFF-181 and its handback, and the two proposed amendments at the end of `decisions/DEC-025-*.md` and `decisions/DEC-026-*.md`. `AGENTS.md` holds the conventions.

**The rule (hybrid, chosen by jysf).** XMP packets outside items are located as `HeicRegion::XmpBox`; plain TIFFs outside items (Canon `CMT1`, `udta` `RMKN`/`SIGM`) are located as Exif blocks with `HeicSource::Box`; every other metadata box in the fixed outside walk is counted in `unread_boxes()` with one `Error::UnreadMetadataBox` each. No QuickTime atom is decoded. Blocks merge with items in file order (an item sits at its `meta` box's offset).

## The builder's deviations (adjudicate each)

1. **`uuid` scope.** §3 reads "every unlocated `uuid` in the outside walk is counted", but case C2 requires a Canon `uuid` in a `trak` to count 0. The builder counts only `uuid`s that are direct children of `moov`; a `uuid` under `trak`/`meco`/`moof` is neither located nor counted (except the spherical XMP one in a `trak`). Measure whether ExifTool reads anything from a non-located `uuid` in those places. If it does and we neither locate nor count it, that is a reads-more gap.
2. **Depth 6.** A non-`meta` container at depth 6 that cannot be entered counts once as unread. Not in the spec. Judge whether it is consistent with the caps policy and the counting rule, and whether a test pins it.
3. **Canon `uuid` count** is two flags (has a child other than `CMT1`; lacks `CMT1`), not one per child. Check this is what §3 says.
4. **Red test changed in green:** `the_last_xmp_in_file_order_gives_creator_tool` now reads CreatorTool from the last located region by a plain search in the test. Judge whether it still proves "the later XMP wins" against ExifTool, and that it was red for the right reason.
5. **Records over the spec's table:** `heic-moov-trak-udta-rmkn` is reads-more on 2 GPS selectors (ExifTool prints 18); `heic-moov-udta-mvtg` prints only the ten IFD0 selectors; raw-text `@xyz` prints both GPS selectors while the header form prints only a latitude. Re-measure each live.
6. **API added:** `Error::UnreadMetadataBox`, `HeicSource`, `HeicRegion::XmpBox`, `HeicExifBlock::source()`, `meta()`/`item_id()` now `Option`, `HeicMetadata::unread_boxes()`, new `BoxKind` variants. One-line edits in `src/jpeg/metadata.rs`, `src/jpeg/mod.rs`, `src/tiff/mod.rs`: say what they are and whether they belong.

## What to check

1. **Each AC (AC1–AC10) at the tip**, with evidence. The no-regression AC especially: no existing record under `tests/oracle-fixtures` changed (`git diff --name-status origin/main -- tests/oracle-fixtures` should be 33 `A` only), the 218 seeds and the `sips` files have `unread_boxes() == 0` and unchanged parity.
2. **Live parity.** Dump every HEIC fixture (106) and the 5 new fuzz seeds, run ExifTool `-T -n -s3` with the selectors, and compare to the committed records. Then confirm with `-a -G1` where ExifTool takes each value on the new shapes (locate vs count vs pin).
3. **Divergence accounting.** The builder reports HEIC divergence entries 103 → 66 (60 removed, 23 added), `UNCOUNTED` 14 → 1 (only SPEC-066's row), reads-less `(less, gap)` (28, 74) → (60, 3). Recount from the code. Every reads-more case must be counted by `unread_items() + unread_boxes()`; a removed `UNCOUNTED` row or a deleted pin must turn a test red (try at least two).
4. **The rule's edges, live.** Build a few shapes of your own (the spec's probe builders are at `/private/tmp/claude-501/spec067d/mk.py`, `mk2.py`, importing `/private/tmp/claude-501/spec062-verify3/tools/vb.py` and `s3.py`; importing `s3` writes files into its own `out/`, harmless). At least: an item and an outside TIFF with distinct values in both orders; two XMP packets in both orders; a dated and a zeroed `mvhd`; a non-Canon `uuid` under a `trak`; a box at depth 7. For each, our located/counted result must agree with what ExifTool reads, or be pinned and counted.
5. **Robustness.** No panic path on untrusted input in the new walker code (indexing, arithmetic, slicing); caps (depth ≤ 6, existing box/item caps) hold; a malformed outside box is a per-box issue and the rest is read. Run the `heic_boxes` fuzz target for 60 s yourself. Check the fuzz model in `fuzz/shared/heic_box_invariants.rs` is independent of the library code it checks (it must not call the code under test to compute its expectation).
6. **Mutants.** Re-run at least three of the builder's five and one of your own (for example: count `meta` inside `udta` twice; locate XMP only at top level; drop the `IDIT` count). Each must turn a test red.
7. **Docs and decisions.** README, module docs and the two proposed amendments match the code. `guidance/questions.yaml`: `heic-xmp-outside-items` is resolved in code; say whether it should close, and whether the narrowed GPS/Exif questions are accurate.
8. **Gates at the tip:** `just lint`, `just lint-fuzz` (leaves `fuzz/Cargo.lock` unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`), `just validate`, `just cost-audit`, `gh pr checks 109`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`. Run every call under `alarm 30`.
- Scratch work goes under `/private/tmp/claude-501/spec067-verify1/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Put the evidence for each check and each deviation's ruling in this file's `## Handback`.

## Out of Scope

- Decoding QuickTime atoms (the rule counts them by design).
- The next-IFD rule (SPEC-066), mutated-copy red-proofs (SPEC-065), audit wiring (SPEC-063).
- Making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `verdict`, `basis: agent-result`, `branch`, `pr: 109`, `completed_at`, and `tokens_total: null` with a note that the orchestrator records it. Do not estimate tokens or duration.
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
