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
  id: HANDOFF-163
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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

# HANDOFF-163: HEIC metadata regions (SPEC-061) (build, fix round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-061 back to `claude-sonnet-5-5` (implementer) for **fix round 2**. Verify round 2 (HANDOFF-162, at `86188ecc`, code at `8b68986a`) confirmed that round 1's three items are closed, and returned a new punch list of two M items and one S item.

DEC-026 is reworded to match in the orchestrator commit before this handoff, so **the code now follows the DEC**. The changed passages are "Bounds" and "Unread items, outside the issue list" (under "Issues, halts and bounds"), the closing paragraph of "Recorded differences", and "Neutral" under Consequences. jysf chose the unread count on 2026-12-10.

- **PR #106**, branch `chore/spec-061-heic-metadata-regions`.
- **The verifier's evidence** is in HANDOFF-162's `## Handback`. Its builder, shapes and stress scripts are under `/private/tmp/claude-501/spec061-verify2/` (`b/hb.py`, `b/shapes.py`, `b/stress.py`). Read them for the exact shapes; rebuild them in Rust. Do not import or commit them.

## The punch list

**PV2-1 (M): a failed TIFF parse must cost O(1).**
- `src/tiff/mod.rs` `read_ifd` (around line 799 to 817): read the next-IFD pointer (`read_u32(self.data, entries_end, …)?`) **before** the entry loop, not after it. A table that does not fit then fails before any entry is read.
- This is the shared TIFF engine, used by every container. **Every pre-existing test and record must stay unchanged.** Run the full suite with `DIAMOND_EXIF_REQUIRE_ORACLE=1`. If any pre-existing record, golden or test expectation changes, stop and report: do not re-record it.
- Optional: reuse the plan's parsed `Container` instead of parsing each Exif TIFF twice.
- Add a `linear_time_guard` case (`tests/heic_metadata.rs`, around line 966): about 32,700 Exif items whose one extent is the same large TIFF with an IFD0 table that ends exactly at the end of the data. Under 1 s in release. The verifier measured 5.05 s before the fix and 0.79 s after it.

**PV2-2 (M): `HeicMetadata::unread_items() -> usize`.**
- It counts Exif and XMP items that were present but refused by the block cap (`TooManyExifBlocks`) or the join budget (`ItemTooLarge`).
- It is kept **outside** the capped issue list: it counts whether or not the issue was recorded, including when the issue list is full or the walk halted.
- An item that is both kinds and refused for both counts once. An item refused for Exif whose XMP is still read (Z12) counts once. Write this down under "Decided where the DEC is silent" if you choose otherwise.
- The fuzz model computes the same count independently and compares it.
- **The oracle judge** (`tests/support/heic_item_judge.rs`, around lines 406 to 436): a difference-9 or difference-10 row passes only if `unread_items()` is non-zero. Its named issue is required as well when the issue list did not end in `TooManyIssues` and the walk did not halt. Add a `red_*` test, control first: a difference-9 row with `unread_items()` forced to 0 fails J3 naming difference 9.
- Add the verifier's shape as row **V8**: 600 Exif items with no `iloc` entry, then 16 valid ones, then one with GPS. ExifTool reads the GPS. We give `unread_items() == 1`, the issue list ends in `TooManyIssues`, and there is no GPS. Add a shape, an oracle fixture and a seed for it. Add V8 to the spec's "Added at the verify" table, in the same style as V1 to V7.

**PV2-3 (S): index items and locations by ID once per `meta`.**
- `src/heic/metadata.rs` (around lines 393 and 405) filters every item and searches every location once per ID, which is quadratic. Build each `meta`'s index once, for example by sorting (ID, index) pairs, and keep "last `iloc` entry wins" and "every `infe` kind" exactly.
- Add a guard: 65,520 items (where the walker halts on `TooManyItems`) resolve in under 0.5 s in release. The verifier measured 2.27 s.

**Nits, take them:**
- The CHANGELOG fixture count includes the verify fixtures.
- DEC-026 difference 10's examples can name the Exif decoy. Propose this in the handback; do not edit the DEC.

**Do not change** anything outside these items, except what they force. Re-record only `exiftool-heic-items/records.txt`. `fuzz/Cargo.lock` and every pre-existing seed stay byte-identical.

## Context the Receiving Agent Needs

- **Read, in order:**
  - DEC-026's changed passages;
  - HANDOFF-162's `## Handback`;
  - your HANDOFF-161 handback;
  - `src/tiff/mod.rs` `read_ifd` and its callers.
- **Constraints:**
  - `test-before-implementation`: a red commit first, then green. The PV2-1 guard is red by time.
  - `oracle-must-be-shown-red`.
  - `panic-free-library`, `forbid-unsafe-code`, `fuzz-target-per-surface`, `no-io-in-library`.
  - No dependency. No seeds copied into `fuzz/seeds/audit`.
- **Where DEC-026 is still silent,** list each case under "Decided where the DEC is silent", and measure it with ExifTool where you can.
- **Toolchain:**
  - `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`, and stable clippy too.
  - macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`, and run every ExifTool call under an alarm.
  - ExifTool: run it, never read its source, never pass `-m`.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes:
1. Red and green SHAs, and each red test with its printed line.
2. For PV2-1, PV2-2 and PV2-3: the change (file and line), the tests and fixtures added, and a scratch mutant that reverts the fix and fails a named test.
3. **PV2-1 evidence:**
   - confirmation that no pre-existing record, golden or expectation changed (`git diff --stat origin/main -- tests/oracle-fixtures tests/golden` shows only the HEIC items record);
   - before and after timings for the guard shape.
4. "Decided where the DEC is silent", if anything.
5. Gates:
   - `just lint`, `just lint-fuzz`, `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass and `SKIP` counts);
   - `just validate`;
   - a 60 s `heic_boxes` smoke (run count);
   - the seed count, and `git status --short fuzz/seeds`.

## Out of Scope

- The walker's `index_size` 2 rule (SPEC-062).
- Audit wiring (SPEC-063).
- Changing DEC-026 (propose wording instead).
- Other TIFF engine changes.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter, with `tokens_total: null` and a note that the orchestrator records it from the harness. Do not estimate tokens or duration.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, and the spec's `task.cycle` → `verify`.
4. Add the timeline line `- [x] build (fix round 2) — HANDOFF-163 (claude-sonnet-5-5): …` after the verify (round 2) line.
5. Commit and push to the PR branch. Use Conventional Commits naming SPEC-061, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Do not merge or enable auto-merge.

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
