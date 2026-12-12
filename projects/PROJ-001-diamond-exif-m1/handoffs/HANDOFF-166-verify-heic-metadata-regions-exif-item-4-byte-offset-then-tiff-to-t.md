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
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5          # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 146290               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 13
  branch: chore/spec-061-heic-metadata-regions
  pr: 106
  completed_at: 2026-12-11         # YYYY-MM-DD
  notes: "Verify round 4 approved at 74893f43. Cost from the harness agent result (final task notification): 146,290 subagent tokens, 52 tool uses, 742,135 ms (13 min, rounded up); it supersedes an interim 136,016. estimated_usd left null." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-11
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
- The `## Handback

### Execution notes

- **Branch / PR:** `chore/spec-061-heic-metadata-regions`, PR #106 (not merged, no auto-merge).
- **Completed at:** 2026-12-11
- **All acceptance criteria met?** Yes. PV3-1 is closed on both entry points, the changed expectations are right with no double count, nothing else moved, and every gate passes locally.
- **For `verify`:** ✅ APPROVED at `74893f43`. The code last changed at `8838de92`; `4538529c` changed one test doc comment.

**Method.**
- **Scratch clones:** `/private/tmp/claude-501/spec061-verify4/clone` was used for the full test gate, and `.../mut` for the probe, the mutant and the other gates. Both are at `74893f43`, each with its own `CARGO_TARGET_DIR`. The probe example (`.../spec061-verify4/probe4.rs`) was copied into `mut/examples` and removed before the gates ran, and the mutant was restored. `git status` was clean in both clones afterwards.
- **Builder:** my own Python builder, `.../spec061-verify4/b/h4.py` and `h4b.py`. I did not use earlier rounds' builders or the test builder. The shapes are in `.../spec061-verify4/out/`.
- **ExifTool 13.55:** every call ran under `perl -e 'alarm 20; exec @ARGV' --` with `-a -G1 -s -GPSLatitude [-Artist|-XMP-dc:Creator] -Warning`, never with `-m`.

### Check 1 — PV3-1 is closed

| Shape (own builder) | ExifTool | `read` | `read_with` |
|---|---|---|---|
| v4-cap-split-gap: 1,100 unlocated Exif, then a GPS Exif item in 2 extents, 7-byte gap | GPS `48 deg 51' 0.00"`; "No Extents for Exif item [x1100]" | 0 blocks, 1,025 issues ending `TooManyIssues`, no `FragmentedItem`, **unread 1** | 1 block, unread 0 |
| v4-cap-split-rev: the same, extents in reverse order | GPS | unread 1 | 1 block, unread 0 |
| v4-cap2000-split-gap: 2,000 unlocated, then split GPS | GPS | unread 1 | 1 block, unread 0 |
| v4-plain-split-gap: split GPS only | GPS | `FragmentedItem { item_id: 2000, pieces: 2 }`, unread 1 | 1 block, unread 0 |

- **Reverting mutant:** I deleted `w.unread = true;` at `src/heic/metadata.rs:690`.
  - The probe gives `read` unread 0 on v4-cap-split-gap and on v4-plain-split-gap, which is the PV3-1 defect.
  - `cargo test --no-fail-fast --test heic_metadata --test fuzz_layout` fails these six tests, the same six HANDOFF-165 names:
    - `a_split_item_under_read_counts_as_unread` (`heic_metadata.rs:1054`);
    - `location_and_join_rows_l1_to_l14` (`:252`);
    - `verify_rows_v1_to_v8` (`:252`);
    - `unread_items_count_outside_the_issue_list` (`:971`);
    - `heic_item_model_agrees_and_its_faults_are_caught` (`fuzz_layout.rs:10008`);
    - `heic_harness_holds_on_every_seed_prefix_and_flip` (`heic_box_invariants.rs:1194`).
- **Fault 8:** `heic_item_model_agrees_and_its_faults_are_caught` requires the control to pass and fault 8 to be `Err` on `item-v9-issue-cap-split`. The test passes at the tip, so the seed catches the fault. The model counts the item on its own (`heic_box_invariants.rs:925`), not from the library or the issue list.

### Check 2 — the changed expectations

I read every row against its builder.
- **`l9-gap`, `l9-reverse`, `l10`, `v1-infe-v1-xmp-split`:** one split item each, refused under `read` with `FragmentedItem`, so 0 → 1 is right. Their `read_with` side (`both(..., 0, 0)` / `(1, 0)`) is unchanged.
- **`v6-xmp-decoy-then-split-exif`:** items 2 (the XMP decoy) and 3 (the GPS Exif) are both split, and `read` refuses both, so 0 → 2 is right. Under `read_with`, `ours.unread` and `exp.unread` stay 1: item 2 is over the budget.
- **`v7-exif-extent-twice`, `v7-xmp-extent-twice`:** one extent listed twice is split (`b.start != a.end`).
  - `read`: `FragmentedItem`, 1.
  - `read_with`: `ItemTooLarge`, still 1.
  - The budget branch comes after `!can_join`, so `read` cannot count the item twice.
- **`two_split_over`, `budget_over`, `budget_edge`:** under `read`, every split item is refused as split: `(1,2)`, `(0,2)`, `(1,1)`, `(0,1)`. The `read_with` values are unchanged.
- **No double count:**
  - `Work.unread` is one bool per item, added once in `run` (`metadata.rs:415`).
  - `item()` runs once per item: the Exif pass or the XMP pass, never both.
  - Probes:
    - h2 (both kinds, split, list full): `read` 1.
    - h5 (16 valid, then a split GPS item over the cap, then 1,100 more): 1,101 under both entry points. The over-cap item returns before the join, so it is counted once.
    - h4 (two split items behind a full list): `read` 2.
  - Test: the item over the cap and split (item 18) under `read` asserts 1.

### Check 3 — the class on both entry points

Every shape below is my own, behind a full issue list unless noted. ExifTool reads each one.

| Shape | `read` unread | `read_with` |
|---|---|---|
| h1: split XMP-only item | 1 | region read, 0 |
| h2: one ID both Exif and XMP (XMP bytes), split | 1 | XMP region read, 0 |
| h3: split Exif in `idat` (method 1) | 1 | block read, 0 |
| h4: split Exif and split XMP | 2 | both read, 0 |
| h5: 16 valid, split GPS over the cap, then 1,100 | 1,101 | 1,101 (cap) |
| h6: split item first (issue recorded), then the flood | `FragmentedItem` present, 1 | read, 0 |
| h7: `iloc` first, split GPS, then a 66,000-`infe` flood | 1 | read, 0 |

- **The other refusals.** Each of `NoItemExtents`, `ProtectedItem`, `UnsupportedItemLocation`, `EmptyItem` and `ExifOffsetOutOfRange` is a shape ExifTool also does not read, as measured in DEC-026 "When an item is not read" and "Exif payload". So none of them reads less.
- **Result.** I found no shape, other than a walker halt before the item (the known DEC-025 / SPEC-063 follow-up), where either entry point reads less than ExifTool with `unread_items() == 0`.

### Check 4 — nothing else moved

- **The diff `bbc06d3b..4538529c`** touches only what HANDOFF-165 lists, plus the documents:
  - DEC-026;
  - the seed;
  - `heic_box_invariants.rs`;
  - `metadata.rs`;
  - `fuzz_layout.rs`, `heic_metadata.rs` and `heic_item_shapes.rs`;
  - HANDOFF-164 and HANDOFF-165, the spec and its timeline.
  - In `4538529c`, the only code-tree change is the `Exp.unread` doc comment. `4538529c..74893f43` is documents only.
- **Oracle fixtures and golden files:** `git diff --stat origin/main -- tests/oracle-fixtures tests/golden fuzz/Cargo.lock` (`origin/main` = `7babced4`) shows one file, `exiftool-heic-items/records.txt`. `git diff 6cc19c16 HEAD` on that file is empty.
- **Seeds:** 187 in `fuzz/seeds/heic_boxes`. `bbc06d3b..HEAD` adds only `item-v9-issue-cap-split` (38,912 bytes); against `origin/main` every change is an add (129 A), with no M or D.
- **`fuzz/Cargo.lock`:** unchanged; last touched in `4241f23f`.

### Check 5 — gates at `74893f43` (scratch clones, toolchain 1.90.0)

- `just lint`: exit 0.
- `cargo fmt --check`: exit 0.
- `just lint-fuzz`: exit 0, `git status` clean after.
- Stable clippy (cargo 1.100.1) `--all-targets -D warnings`: exit 0.
- `just doc`: exit 0 (the new intra-doc links resolve).
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, 2,111 passed, 0 failed, 30 ignored, 0 `SKIP` lines.
- `just validate`: pass (60 artifacts, 279 parse).
- `just fuzz-smoke heic_boxes`: 67,446 runs in 61 s, 187 seed files, no crash.
- `gh pr checks 106` at head `74893f43`: 27 pass and 2 pending. The pending two are "test (with pinned ExifTool, oracle REQUIRED)" and "MSRV (1.90.0)", both queued with 0 s run time. Both are covered locally by the 1.90.0 oracle-required run above. The PR is mergeable, with no auto-merge.

### Nits (wording only)

- **`src/heic/metadata.rs:278`:** the `Work.unread` field comment still says "Present but refused by the block cap or the join budget". Add "or, under `read`, as split" to match the `unread_items()` doc.
- **`tests/support/heic_item_shapes.rs`, `issue_cap_split()` doc:** "then a `Exif` item" should read "an `Exif` item".

### Cost self-report

- **Tokens (total):** null. The orchestrator records it from the harness.
- **Estimated USD:** null
- **Duration (minutes):** not estimated
- **Source of the number:** none available to me

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none
- **Follow-up work identified:**
  - none new. The walker halt before an item remains the known DEC-025 / SPEC-063 follow-up.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — I would start the full oracle test run first: it is the longest gate, and the probes and mutant can run beside it.
