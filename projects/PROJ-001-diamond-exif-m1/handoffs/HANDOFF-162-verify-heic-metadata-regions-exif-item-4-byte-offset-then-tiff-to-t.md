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
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result             # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 199122             # recorded by the orchestrator from the harness
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 19
  branch: chore/spec-061-heic-metadata-regions
  pr: 106
  completed_at: 2026-12-09         # YYYY-MM-DD
  notes: "tokens_total, estimated_usd and duration_minutes are null on purpose: the orchestrator records them from the harness (not estimated by the agent). Verdict at 86188ecc: punch list PV2-1 (M, unbounded failed TIFF parses), PV2-2 (M, issue cap swallows the reads-less flag), PV2-3 (S, quadratic item resolution, pre-existing). tokens_total 199,122 and duration_minutes 19 recorded by the orchestrator from the final harness task-notification <usage> (subagent_tokens, 57 tool uses, duration_ms 1,114,463, 18.6 minutes rounded up; it superseded an interim 190,446)."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-10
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

- **Branch / PR:** `chore/spec-061-heic-metadata-regions`, PR #106 (not merged, no auto-merge).
- **Completed at:** 2026-12-09
- **All acceptance criteria met?** no: three punch items below (PV2-1 and PV2-2 in the class that matters, PV2-3 a bound the DEC claims).
- **For `verify`:** ⚠ PUNCH LIST at `86188ecc` (code reviewed at `8b68986a`; `86188ecc` is docs only).

**Method.** Scratch clone `/private/tmp/claude-501/spec061-verify2/repo` at `86188ecc`, `CARGO_TARGET_DIR=/private/tmp/claude-501/spec061-verify2/target`, `RUSTUP_TOOLCHAIN=1.90.0`. My own Python builder (`/private/tmp/claude-501/spec061-verify2/b/hb.py`, `shapes.py`, `stress.py`; round 1's builder not used) and an uncommitted probe example (`/private/tmp/claude-501/spec061-verify2/probe061.rs`) that prints blocks, Artists, which blocks hold a GPS IFD, XMP regions, issue counts, the scratch length and the `read_with` time. ExifTool 13.55, every call under `perl -e 'alarm 20; exec @ARGV' --`, selectors `-a -G1 -s -IFD0:Artist -GPSLatitude -XMP-dc:Creator -ICC_Profile:ProfileDescription -Warning`, no `-m`.

### Punch list

**PV2-1 (M) — a failed TIFF parse is not "at the header"; the PL-2 fix made the number of TIFF parses unbounded (work quadratic in the input).**
- Where: `src/heic/metadata.rs:466` (`want_exif = self.parsed < MAX_HEIC_EXIF_BLOCKS`: an item whose TIFF fails never counts) and `:526` (`Container::parse` in the plan; each block is parsed again for `container()`), together with `src/tiff/mod.rs:799-817` (`read_ifd` reads every IFD0 entry, up to 65,535, and only then reads the 4-byte next-IFD pointer at `:817`, so `Container::parse` returns `Err(Truncated)` after O(entries) work when the table ends at the data's end).
- Shape (`stress/s2-late-fail-32700.heic`, 1,996,498 bytes): 32,700 `Exif` items whose one extent is the same 786,434 bytes: offset 0, then `II*\0`, IFD0 at 8 with count 65,535 and the table ending exactly at the item's end (no next pointer).
- Measured (release, `read_with` only): tip **5.05 s**, 32,700 blocks, peak RSS 61 MB (both entry points 10.1 s). The same file at `d5a5959e` (cap on items): **0.78 s**, 16 blocks. At 4,000 items the tip takes 0.52 s; growth is linear in items times TIFF size.
- DEC-026 "Issues, halts and bounds" (`decisions/DEC-026-…md:124`) says "blocks are capped … Work is linear in the extents"; HANDOFF-161 says "a failed parse is a header check". Neither holds now: error blocks are bounded only by `MAX_HEIC_ITEMS`.
- Fix (smallest, no reading change): in `src/tiff/mod.rs` `read_ifd`, read the next-IFD pointer (`read_u32(self.data, entries_end, …)?`) **before** the entry loop. Every `Err` from `Container::parse` is then O(1) (the header, the table bounds, the entry budget; `Entry::parse` cannot fail on a 12-byte chunk), and the result is identical. Measured on a scratch copy with only that line moved: the same file 0.79 s (the PV2-3 baseline). Add a `linear_time_guard` case (`tests/heic_metadata.rs:966`) for this shape (thousands of items over one late-failing TIFF, under 1 s), and reword DEC-026 `:124`: "blocks whose TIFF parsed are capped at 16; blocks whose TIFF failed are bounded by `MAX_HEIC_ITEMS`, and a failed parse costs O(1)". Optionally keep the plan's `Container` rather than parsing a parsed block twice.

**PV2-2 (M) — reads less than ExifTool with neither `TooManyExifBlocks` nor `ItemTooLarge`: the combined issue cap swallows the flag.**
- Shape (`out/h7-issue-cap.heic`, 14,073 bytes): 600 `Exif` items with no `iloc` entry (IDs 2 to 601), then 16 valid Exif items (602 to 617), then a valid Exif item with GPS (618).
- ExifTool 13.55: reads all 16 Artists and `GPSLatitude 48 deg 51' 0.00"`, warning "No Extents for Exif item [x600]".
- Library (`read_with`): 16 blocks, no GPS; issues `ExtraExif` ×512, `NoItemExtents` ×512, then `TooManyIssues { limit: 1024 }`. No `TooManyExifBlocks` anywhere, though item 618 was refused by the cap. The same happens to `ItemTooLarge` behind the cap, and after a halted walk (DEC-026 `:122`, no extraction issue at all).
- DEC-026 says differences 9 and 10 are "always flagged by an issue" and that SPEC-063 treats `TooManyExifBlocks` and `ItemTooLarge` as metadata present but unread. Under the cap neither appears; only the generic `TooManyIssues` does.
- Fix (jysf's choice; either one closes it):
  - (a) **Rule:** DEC-026 says differences 9 and 10 are flagged by their issue, or by the terminal `TooManyIssues` when the list is full or the walk halted, and SPEC-063 treats a `TooManyIssues` HEIC as possibly unread. Add the h7 shape as row V8 (oracle fixture, `Rel::OursReadsLess(9)`). The judge (`tests/support/heic_item_judge.rs:406-436`) accepts `TooManyIssues` in place of the named issue **only** when the list ends with it. Add a `red_*` test for that.
  - (b) **Code:** record "metadata present but unread" outside the capped list, for example a `HeicMetadata::unread() -> usize` count of the items refused by the cap or the budget. SPEC-063 reads it, and the judge requires it on 9 and 10.

**PV2-3 (S) — item resolution is quadratic in the item count. This predates round 1 and is not a regression, but DEC-026 `:124` says work is linear.**
- Where: `src/heic/metadata.rs:393` (`meta.items().iter().filter(|i| i.item_id() == id)` per ID) and `:405` (`meta.locations().iter().rev().find(…)` per ID). Together they cost O(items × (items + locations)).
- Measured, junk Exif items (`stress/s1-junk-N.heic`, header fails at once):

  | items | input | time |
  |---|---|---|
  | 8,000 | — | 0.048 s |
  | 16,000 | — | 0.186 s |
  | 32,700 | 18 MB | 0.78 s |
  | 65,520 (the walk halts on `TooManyItems`) | 19.2 MB | 2.27 s |

  The 32,700-item file takes the same time, 0.78 s, at `d5a5959e`.
- Fix: index each `meta` once. Sort `(item_id, index)` pairs for the infos, and keep the last location per ID (a sorted `Vec` or a single pass into a map). Then `work` is O(log n) per ID. Add a guard case at 32,000 items, under 0.2 s.
- The handoff's stress shape (65,536 junk Exif items and a 16 MiB pad) cannot reach the extraction with 65,536 items: `infe` plus `iloc` entries pass `MAX_HEIC_ITEMS`, or the `infe` boxes pass `MAX_HEIC_BOXES`. At 65,520 the walk halts with 14 items located (2.27 s, 78 MB peak RSS). At 32,700 items with a 16 MiB pad (18 MB): 0.78 s, peak RSS 75 MB, 32,700 error blocks.

### Check 1 — the punch items are closed

Diff `d5a5959e..8b68986a`, read against DEC-026: `Plan::run` (two passes, then reporting order), `Plan::work` (XMP when the content type is exact and the type is `mime` or the `infe` version is below 2), `Plan::item` (`want_exif = self.parsed < 16`, with `TooManyExifBlocks` in place of `ExtraExif` and never both), and `Plan::join` (issues per item). `Error::TooManyExifBlocks` was added with `Display`. The code matches the reworded "An item is XMP", "Budget" and "Several Exif items" passages, and clarifications 3 and 7. Bounds is the exception (PV2-1).

**Reverting mutants** (scratch clone, `cargo test --release --no-fail-fast --test heic_metadata --test heic_items_oracle --test fuzz_layout`, each restored after):

| Mutant | Fails |
|---|---|
| PL-1: drop `\|\| i.infe_version() < 2` | `infe_versions_0_and_1_are_xmp_by_content_type`, `scratch_stays_empty_without_split_items`, `verify_rows_v1_to_v7`, `heic_items_records_replay` and `heic_items_oracle_live` (`v1-infe-v1-xmp: J1 our reading … xmp_regions: 0 … want … creators: ["Tester"]`; the same for v0 and the split row), `heic_item_model_agrees_and_its_faults_are_caught`, `heic_harness_holds_on_every_seed_prefix_and_flip` |
| PL-2: `self.exif_seen` in place of `self.parsed` | `exif_block_cap_at_the_edge`, `verify_rows_v1_to_v7`, replay and live (`v3-16-unlocated-then-gps`, `v3-16-protected-then-gps`, `v4-16-junk-then-gps: J1 our reading … gps_milli: None`), both model tests |
| PL-3: one join pass | `verify_rows_v1_to_v7`, replay and live (`v6-xmp-decoy-then-split-exif: J1 our reading … artists: []`), both model tests |

**V rows, with my own builder.** "Ours" is `read_with`:

| Shape | ExifTool 13.55 | Ours | Verdict |
|---|---|---|---|
| V1 `infe` v1, v0, v1 split in reverse | `Creator Tester` | XMP region with Tester; the split one `joined`, scratch 351 | as spec |
| V2 v1 `application/xml`; v0 named `Exif` | nothing | nothing, no issue | as spec |
| V3 16 unlocated, then GPS | "No Extents for Exif item [x16]", then the GPS | 1 block (18), GPS read, 16 `ExtraExif` + 16 `NoItemExtents` | as spec |
| V3 16 protected, then GPS | "Can't currently decode protected Exif metadata [x16]", then the GPS | 1 block (18), GPS read, 16 `ProtectedItem` | as spec |
| V4 16 junk, then GPS | the GPS | 17 blocks (16 TIFF errors), GPS read | as spec |
| V5 17 valid, GPS last | 17 Artists and the GPS | 16 blocks, `TooManyExifBlocks { item_id: 18, cap: 16 }` | ⚑9, flagged |
| V6 split XMP decoy, then split Exif GPS | the GPS ("[minor] Empty XMP") | GPS read; the decoy gets `ItemTooLarge { needed 3368, budget 3274 }` | ⚑10, flagged |
| V7 Exif, then XMP, extent twice | GPS; Creator ×2 | `ItemTooLarge` | ⚑10, flagged |

### Check 2 — hunting in the reads-less direction (own shapes, ExifTool 13.55)

| Shape | ExifTool | Ours | Verdict |
|---|---|---|---|
| Z12-like: 16 valid, then ID 18 both Exif (entry 1) and `mime` XMP (entry 2), XMP bytes | 16 Artists, Creator Tester | 16 blocks, XMP region with Tester, `TooManyExifBlocks` | agrees (the Exif bytes are XMP) |
| Valid split Exif over the cap | 17 Artists and the GPS | `TooManyExifBlocks` and not joined (scratch 0) | ⚑9, flagged |
| Split junk Exif decoy (item 2), budget left 10, then split Exif GPS (item 3) | the GPS ("Invalid EXIF header") | `ItemTooLarge { item 3, needed 104, budget 10 }` | ⚑10, flagged |
| The 17th valid in a second `meta` | the GPS | `TooManyExifBlocks { item_id: 2 }` at the second `meta`'s entry | ⚑9, flagged |
| `infe` v1, content type `application/rdf+xml`, named `Exif`: XMP bytes; TIFF bytes; no content type | Creator; "[minor] Empty XMP"; nothing | XMP region; XMP region with no creator; nothing | agree |
| 16 parsed, then a junk 17th | 16 Artists | `TooManyExifBlocks` | an extra flag only |
| 16 bare 8-byte TIFF headers (IFD0 offset 0), then GPS | the GPS | `TooManyExifBlocks` | ⚑9, flagged |
| 600 unlocated + 16 valid + GPS | the GPS | not read, **no flag** | **PV2-2** |

- **The Exif decoy.** Under DEC-026's general wording of difference 10 ("A split item whose join would pass the budget"), the split Exif decoy is accepted. Note that two passes protect Exif only from XMP decoys; an Exif decoy can still use the budget up.
- **The bare headers.** They count as "parsed", although ExifTool reads nothing from them. So 16 bare headers, 192 bytes in all, are enough to push a GPS item over the cap, flagged. That is accepted as difference 9, but SPEC-063 should know how cheap it is.

### Check 3 — the oracle judge

- **`Rel::OursReadsLess(n)`** (`tests/support/heic_item_judge.rs:406-436`):
  - `n` other than 9 or 10 fails ("only differences 9 and 10 may read less").
  - 9 and 10 need a strict subset of ExifTool's reading, plus their named issue.
  - Only V5 (9), V6, V7 ×2 (10) and Z12 use it (`heic_item_shapes.rs:2313-2411`).
- **The three `red_*` tests** (`tests/heic_items_oracle.rs:303-362`):
  - each asserts the control judges `Ok` first;
  - each then requires a line starting `<fixture>: J3 difference <n>`;
  - `red_j3_no_other_difference_may_read_less` also fails an `Agree` row that reads less.
- **Planted fault** (`TooManyExifBlocks` replaced by `ExtraExif { at }`): replay and live fail with `v5-17-valid-gps-last: J3 difference 9: ours reads less but its issues [...] lack TooManyExifBlocks`. The fault also fails `z12 … J1 our issues`, `exif_block_cap_at_the_edge`, `combined_issue_cap`, `silent_rows_z1_to_z11`, `verify_rows_v1_to_v7`, and both model tests.
- **`committed_records_match_live`:** passes in the gate run (see Check 7).
- **Records:**
  - `git diff --name-status d5a5959e..HEAD -- tests/oracle-fixtures` shows only `M tests/oracle-fixtures/exiftool-heic-items/records.txt`.
  - Against `origin/main`, that file is the only record added.
  - 124 sections (94 + 15 + 2 real + 13 new).

### Check 4 — regression

- **Round 1's checks:** the reporting order, zero-copy, scratch empty with no split item, halts, and the combined issue cap. All are pinned by `blocks_and_regions_borrow_the_input_or_scratch`, `scratch_stays_empty_without_split_items`, `halted_walk_extracts_without_issues` and `combined_issue_cap`, which pass in the gate run. My shapes agree:
  - scratch is 0 on every unsplit shape;
  - in V6 the decoy's `ItemTooLarge` (item 2) is listed before item 3's issues.
- **The budget mutant** (`if false && needed > budget`) fails:
  - `join_budget_at_the_edge`;
  - `scratch_stays_empty_without_split_items`;
  - `verify_rows_v1_to_v7`;
  - replay and live (`v6 … J3 difference 10 … lack ItemTooLarge`, and the same for `v7-*`);
  - both model tests.
- **Stress:** "16 parsed blocks, failed parses at the header" does not hold (PV2-1). Time and peak memory are in PV2-1 and PV2-3.

### Check 5 — fuzz

- **The model:** `fuzz/shared/heic_box_invariants.rs` `model_items` uses no `exif_core::heic` item. Its only library call is `exif_core::tiff::Container::parse`, to decide "parsed". `Heic`, `read` and `read_with` appear only in `check_items`, the comparison. Faults 1 to 6 (`:631-913`) are caught by `heic_item_model_agrees_and_its_faults_are_caught`, which passes.
- **Seeds:**
  - `fuzz/seeds/heic_boxes` holds 185;
  - `d5a5959e..HEAD` adds 13 (all `A`), with no `M` or `D`, so the earlier 172 are unchanged;
  - against `origin/main`, the 127 changes are all `A fuzz/seeds/heic_boxes/…`;
  - `fuzz/Cargo.lock` and `Cargo.lock` are unchanged against `origin/main`.
- **The 60 s smoke:** see Check 7.

### Check 6 — wiring and docs

- **`TooManyExifBlocks`:**
  - `Display` at `src/error.rs:921`;
  - index 67 in all three exhaustive tables (`src/jpeg/metadata.rs`, `src/jpeg/mod.rs`, `src/tiff/mod.rs`);
  - every file naming `ExifOffsetOutOfRange` also names `TooManyExifBlocks`.
- **The CHANGELOG** is updated (16 parsed blocks, `TooManyExifBlocks`, `infe` v0 and v1, ten differences, Exif joined first).
- **DEC-026** matches the code except for "Bounds" (PV2-1, PV2-3), and the flag guarantee under the issue cap (PV2-2).

### Check 7 — gates at `86188ecc` (scratch clone)

- `just lint`: exit 0. `just lint-fuzz`: exit 0, `git status --short` empty after.
- `cargo fmt --all --check`: exit 0. `RUSTUP_TOOLCHAIN=stable cargo clippy --all-targets -- -D warnings`: exit 0.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0; 2,105 passed, 0 failed, 30 ignored over 57 test binaries; 0 `SKIP` lines; `committed_records_match_live` ok (ExifTool 13.55 present); `heic_item_model_agrees_and_its_faults_are_caught` ok.
- `just validate`: exit 0 (60 artifacts, 275 parsed).
- `just fuzz-smoke heic_boxes`: 148,645 runs in 61 s, no crash; `git status` clean after.
- `gh pr checks 106`: every check passes except `rust / test (with pinned ExifTool, oracle REQUIRED)`, which shows `pending` (0 s, not started) at 86188ecc. The same suite passed locally with the oracle required (above).

### Nits

- `CHANGELOG.md` `[Unreleased]` SPEC-061 entry: "94 code-built fixtures, 15 more … and two real files" no longer counts the 13 verify fixtures (the record has 124 sections).
- DEC-026 difference 10's examples could name the Exif decoy (a split junk Exif item using up the budget before a split Exif item), which two passes do not prevent.
- `TooManyExifBlocks` carries `item_id` but no `meta` index. Its offset disambiguates, as for every other item issue. Fine; noted for SPEC-063's report wording.

### Cost self-report

- **Tokens (total):** null, on purpose: the orchestrator records it from the harness. No estimate is given.
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** none available to the agent (harness report, recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. No code was changed in the worktree. Mutants and the PV2-1 probe ran on scratch copies only.
- **Follow-up work identified:** PV2-1 to PV2-3 (this spec). SPEC-063: treat `TooManyExifBlocks`, `ItemTooLarge`, and (per PV2-2's choice) `TooManyIssues` as metadata present but unread.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The suggested stress shape (65,536 Exif items) cannot pass the walker's item and box caps, so it never reaches the extraction. I measured 32,700 items instead.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — How the "always flagged" promise of differences 9 and 10 interacts with `MAX_HEIC_ISSUES` and a halted walk. DEC-026 states both rules but not which one wins.

3. **If you did this task again, what would you do differently?**
   — Start from the cost model of each new rule (what a "failed" parse costs), not only from the reading. PV2-1 came from reading `read_ifd`, not from the shapes.
