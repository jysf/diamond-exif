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
  id: HANDOFF-161
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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

# HANDOFF-161: HEIC metadata regions (SPEC-061) (build, fix round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-061 back to `claude-sonnet-5-5` (implementer) for **fix round 1**. The verify (HANDOFF-160, at `d5a5959e`) returned a punch list of three items. Every gate passed. All three items are rules that made the library read **less** than ExifTool 13.55 on files ExifTool reads.

jysf decided the two open rules on 2026-12-09. DEC-026 is reworded to match in the orchestrator commit before this handoff, so **the code now follows the DEC**. Read the DEC's changed passages first:
- "An item is XMP";
- "Budget";
- "Several Exif items";
- recorded differences 7 to 10;
- clarifications 3 and 7.

The spec's measured table has seven new rows, V1 to V7 (section "Added at the verify").

- **PR #106**, branch `chore/spec-061-heic-metadata-regions`.
- **The verifier's evidence** is in HANDOFF-160's `## Handback`, with its Python builder and shapes under `/private/tmp/claude-501/spec061-verify/builder/` (`heicb.py`, `shapes.py`, `shapes2.py`). Read them for the exact shapes; rebuild them in Rust. Do not import or commit them.

## The punch list

**PL-1 (M): XMP from an `infe` of version 0 or 1.**
- `src/heic/metadata.rs` (around line 368 to 375): an item is XMP when its content type is exactly `application/rdf+xml` and either its item type is `mime` or its `infe` version is 0 or 1. The walker already keeps the content type for versions below 2.
- Make the same change in the fuzz model (`fuzz/shared/heic_box_invariants.rs`, around line 639 to 642).
- Add shapes, oracle fixtures and seeds for V1 (v1, v0, and v1 split in reverse order) and V2 (v1 `application/xml`; v0 named `Exif`).

**PL-2 (M): the Exif block cap counts parsed blocks, and an item over it is flagged.**
- `MAX_HEIC_EXIF_BLOCKS` (16) counts only blocks whose TIFF parsed. A block with a TIFF error, and an item that is not read, do not count. Blocks with TIFF errors are still reported.
- Once 16 blocks have parsed, a later Exif item is not resolved. It gets a new issue, **`Error::TooManyExifBlocks { item_id, cap }`**, with `Display` and entries in every exhaustive `Error` table (find them with `rtk proxy grep -rn "ExifOffsetOutOfRange" --exclude-dir=target .`). It does not also get `ExtraExif`. Every other item after the first keeps `ExtraExif`, as now.
- Update the model to the same rule. Rework `exif_block_cap_at_the_edge`:
  - 16 parsed blocks plus one more gives `TooManyExifBlocks`;
  - 16 junk blocks plus one valid item reads the valid one.
- Add shapes, oracle fixtures and seeds for V3 (16 unlocated, and 16 protected, then GPS), V4 (16 junk, then GPS) and V5 (17 valid, GPS last).

**PL-3 (M): join Exif first, and flag what the budget refuses.**
- In `read_with`, join split items in two passes: every item that is Exif first (in the reporting order), then the XMP-only items. An item that is both kinds goes in the first pass. **The reporting order of blocks and regions does not change.**
- The budget stays the input length. `ItemTooLarge` is unchanged.
- Add shapes, oracle fixtures and seeds for V6 (an XMP decoy, then a split Exif item with GPS: the Exif is now read and the decoy gets `ItemTooLarge`) and V7 (an Exif item and an XMP item whose extent is listed twice: `ItemTooLarge`).

**The oracle judge.** Recorded differences 9 and 10 read **less** than ExifTool. Extend J3:
- a difference row numbered 9 or 10 may read less;
- it must carry its named issue (`TooManyExifBlocks` for 9, `ItemTooLarge` for 10), or J3 fails;
- every other difference row must still read at least as much.

Add a `red_*` test, control first: delete the flagging issue from a difference-9 row's expected reading, and require J3 to fail naming difference 9.

**Do not change** anything outside these three items, except what they force (tests, record, seeds, model, docs). Re-record only the HEIC items record, which is new in this PR. Every pre-existing record and seed stays byte-identical, and so does `fuzz/Cargo.lock`.

## Context the Receiving Agent Needs

- **Read, in order:**
  - DEC-026's changed passages;
  - the spec's V1 to V7 rows;
  - HANDOFF-160's `## Handback` (PL-1 to PL-3, with evidence);
  - your own HANDOFF-159 handback.
- **Constraints:**
  - `test-before-implementation`: a red commit first (shapes, fixtures and record, tests and judge changes that fail on the current code), then green.
  - `oracle-must-be-shown-red`.
  - `panic-free-library`, `forbid-unsafe-code`, `fuzz-target-per-surface`, `no-io-in-library`.
  - No dependency. Nothing inflated. No seeds copied into `fuzz/seeds/audit`.
- **Where DEC-026 is still silent,** list each case under "Decided where the DEC is silent" with its shape, and measure it with ExifTool where you can.
- **Toolchain:**
  - `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`, and stable clippy too.
  - macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`, and run every ExifTool call under an alarm.
  - ExifTool: run it, never read its source, never pass `-m`.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes:
1. Red and green SHAs, and each red test with its printed line.
2. For each of PL-1 to PL-3: the change (file and line), the tests and fixtures added, and a scratch mutant that reverts the fix and fails a named test.
3. For V1 to V7, the test, shape and oracle fixture names.
4. "Decided where the DEC is silent", if anything.
5. Gates:
   - `just lint`, `just lint-fuzz`, `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass and `SKIP` counts);
   - `just validate`;
   - a 60 s `heic_boxes` smoke (run count).
6. The seed count, and `git status --short fuzz/seeds` showing only `heic_boxes/` additions.

## Out of Scope

- The walker's `index_size` 2 rule (a SPEC-062 item).
- Inflating XMP.
- Audit wiring (SPEC-063).
- Changing DEC-026 (propose wording in the handback instead).

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter, with `tokens_total: null` and a note that the orchestrator records it from the harness. Do not estimate tokens or duration.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, the spec's `task.cycle` → `verify`, and add a timeline line `- [x] build (fix round 1) — HANDOFF-161 (claude-sonnet-5-5): …`.
4. Commit and push to the PR branch. Use Conventional Commits naming SPEC-061, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Do not merge or enable auto-merge.

**If blocked:** fill what you can; set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`; add a question to `guidance/questions.yaml`; commit and push.

### Housekeeping
- Worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, branch `chore/spec-061-heic-metadata-regions`. Never cd to the main repository.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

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
