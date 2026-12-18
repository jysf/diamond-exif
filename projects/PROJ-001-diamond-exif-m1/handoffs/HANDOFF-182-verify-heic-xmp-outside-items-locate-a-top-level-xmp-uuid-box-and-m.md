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
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: chore/spec-067-heic-outside-items
  pr: 109
  completed_at: 2026-12-17         # YYYY-MM-DD
  notes: "Verified at 3b676fce. tokens_total and duration are null: a subagent has no token counter; the orchestrator records them from the harness task-notification."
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

- **Branch / PR:** `chore/spec-067-heic-outside-items`, PR #109 (https://github.com/jysf/diamond-exif/pull/109), verified at `3b676fce`.
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** Mostly. AC2, AC3, AC4, AC7, AC8, AC9 and AC10 (as proposed) are met. AC1, AC5 and AC6 are met for every shape in the spec's table, but the spec's goal ("every place under `moov`, `meco` and `moof`") is not: see punch item 1.
- **For `verify`:** ⚠ PUNCH LIST: one M and two S items, below.

Method: clean clone at `/private/tmp/claude-501/spec067-verify1/repo` with its own `CARGO_TARGET_DIR`, `RUSTUP_TOOLCHAIN=1.90.0`, ExifTool 13.55 always run under `alarm 30`, no `-m`. My scratch probes and a small dump binary that links the library are under `/private/tmp/claude-501/spec067-verify1/` (`tools/mine*.py`, `dump/`). They share no code with the repo's builders. They import the round-3 `vb.py`/`s3.py` box helpers only.

#### Punch list

1. **(M) `moof/traf/meta` GPS is read by ExifTool, and we neither locate nor count it.** My probe `mine2/k-moof-traf.heic` is a valid HEIC with a plain `meta` (an `mdta` `hdlr`, `keys` `com.apple.quicktime.location.ISO6709`, and `ilst`) inside `moof/traf`. ExifTool `-T -n -s3` prints `Composite:GPSLatitude 37.4175` and `Composite:GPSLongitude -122.1`, with `-a -G1` `[Keys] GPSCoordinates`. Ours gives `unread_items=0 unread_boxes=0 is_clean()=true`, with no region or block. That is two of the 22 selectors read less and uncounted, which is the class SPEC-067 exists to close. The same plain meta inside a `trak` under `moof` also reads. A full `meta` there reads nothing.
   - **Cause:** the spec's fixed table (§1) has no `traf`. The builder followed the table.
   - **Fix:**
     - Enter `traf` like `minf` (`Ctx::Other`): `src/heic/walk.rs:693` (`BoxKind::Minf | BoxKind::Meco => Some(Ctx::Other)`) and `kind_of` in `src/heic/mod.rs:147` (a `Traf` kind).
     - Mirror it in the fuzz model at `fuzz/shared/heic_box_invariants.rs:349`.
     - Add a `moof-traf-meta-keys` shape to `tests/support/oracle_heic.rs` `shapes()`, with its record. Pin its GPS pair as counted reads-less under `heic-quicktime-gps-outside-items`, and recount `(less, gap)` at `tests/heic_oracle.rs:1167`.
     - Add a row to `counted_table()` in `tests/heic_metadata.rs`.
     - Add `traf` to the DEC-025 amendment at line 213 and to spec §1.
   - **Further probes that agree with ExifTool:** I tried a keys `meta`, `udta/XMP_`, `udta/©xyz` and `udta/RMKN` under `moov/mvex`, `trak/edts`, `trak/tref`, `minf/stbl`, `minf/dinf`, `moov/clip`, `mfra`, `meco/trak`, `moof/trak`, `moov/meco/trak` and `trak/meco` (`mine2/`). Everywhere else, ExifTool reads nothing where we count nothing, or we count or locate more.
2. **(S) `©` atoms outside a `udta`: decide whether to count them or make them a Non-Goal.** I put `©xyz` directly in `moov`, `trak`, `trak/mdia`, top-level `meco`, top-level `moof`, or at the top level, and `©mak` directly in `moov` (`mine3/`, `mine/v39`, and round 3's `a07`).
   - **What ExifTool does:** it prints the raw value as `QuickTime:UserData_xyz` or `Track1:UserData_xyz` (`+37.4175-122.1000/`), or as `UserData_mak`. It fills none of the 22 selectors and no Composite GPS. We count nothing.
   - **Why it matters:** the spec counts Q1 strings for privacy even though they fill none of the 22 selectors, so a raw location string here is the same kind of thing.
   - **Fix, either of:**
     - (a) Count a `0xA9`-prefixed child of `moov`/`trak`/`mdia`/`minf`/`meco`/`moof`, and at the top level, in `src/heic/walk.rs` `outside_child` (beside line 730) and at the `Ctx::Top` arm (line 629), plus the model and a `counted_table()` row.
     - (b) Name it in the spec's Non-Goals and the DEC-026 amendment, with a question in `guidance/questions.yaml`.
   - This is the architect's or jysf's call.
3. **(S) Wording.**
   - `decisions/DEC-026-…md:218` says "`uuid`s that are not located". It should say a `uuid` that is a direct child of `moov`. A `uuid` under `trak`, `meco` or `moof` is neither located nor counted: ExifTool reads none (measured, deviation 1 below). The same applies to spec §3, line 212.
   - `decisions/DEC-025-…md:216` should say that a table container at depth 6 is counted once and not entered (deviation 2).
   - `DEC-026` §4 ("Differences", line 226) should add one more reads-more case. It is allowed by the spec ("`XMP_` in a `udta` anywhere"), but ExifTool reads nothing there. The places are `XMP_` in a `udta` under `mdia`, `minf`, `meco` (top-level or in `moov`), `moof`, `udta/udta` and `udta/trak/udta` (`mine/v30`, `v31`, `v35`, `v36`, `v42`–`v44`). In each, we locate an `XmpBox` and ExifTool prints nothing.
   - `tests/support/oracle.rs:2143-2144`: the `read_ours_heic` doc still says "over the Exif items in item-ID order". It is now every block in file order, item and outside.
   - `tests/heic_oracle.rs:1097-1099`: the reads-less test's doc still names "SPEC-067's Exif, XMP and GPS outside the items" as `UNCOUNTED` exceptions. Only SPEC-066's remains.
   - `guidance/questions.yaml:2102` (`heic-xmp-outside-items`): `status: open`. It is resolved in code (no entry remains) and should close.

#### Check 1: ACs at the tip (`3b676fce`)

- **AC1:**
  - `heic_walk`'s `the_outside_walk_records_…`, `a_malformed_box_in_the_outside_walk_…`, `uuid_free_and_unknown_…` and `the_outside_walk_stops_at_depth_six` pass.
  - My `v50` (a truncated `XMP_` in `moov/udta`, then a top-level XMP `uuid`) gives one `Truncated` issue and still locates the later `uuid`.
  - `v51` (a truncated `CMT1` inside Canon's `uuid`) gives `Truncated` plus the `uuid`'s count.
  - The walk is not complete for `moof/traf` (item 1).
- **AC2:** X1–X3 locate one `XmpBox` each. My `v04`–`v07` and `v28` (spherical with a GPS-only packet) do too. X5 places give none.
- **AC3:** C1, R1 and R2 locate. C2 (top-level, and in a `trak`: my `v25`) gives none, and ExifTool reads none. Block-cap test passes.
- **AC4:** the E/X record tests pass. My own `v01`/`v02` (an MM item and `moov/udta/SIGM` with distinct values, both orders) and `v03` (`trak/udta/RMKN` before the item) all match ExifTool. ImageWidth comes from the first block in file order, Make and Software from the last. Our `exif_blocks()` order is Item→Box or Box→Item to match.
- **AC5:** see the D1 numbers under deviation 3, the depth row under deviation 2, and `metadata_boxes_outside_items_are_counted_with_an_issue_each`, which passes with 30+ rows, both `read` and `read_with`.
- **AC6:** `UNCOUNTED` holds 1 row (was 14 at `origin/main`). The reads-less test asserts `(60, 3)`, and `origin/main` asserted `(28, 74)`. The perturb red-proof (`oracle_names_the_one_field_perturbed_in_a_heic_record`) and `a_divergence_that_stops_being_one_fails` pass and catch my pin deletion (check 6).
- **AC7:**
  - `git diff --name-status origin/main...HEAD -- tests/oracle-fixtures`: 33 `A`, 0 `M`.
  - The 218 seeds and the `sips` files: `seeds_and_sips_files_have_no_unread_boxes` passes.
  - `just oracle-record` run twice in the clone: `git status` is empty after each run, so every record regenerates byte-identical from live ExifTool.
  - Outside HEIC, the only test diffs are `tests/fuzz_layout.rs` (the seed list grows 218 to 223) and the HEIC entries of `tests/support/oracle.rs`. Non-HEIC `KNOWN_DIVERGENCES` is 38 before and 38 after.
- **AC8:** `HeicSource` (`#[non_exhaustive]`), `source()`, `meta()`/`item_id()` returning `Option`, `HeicRegion::XmpBox`, `HeicRegion::meta()` returning `Option`, and `unread_boxes()` all exist with rustdoc. `exif()` is the first parsed block in file order.
- **AC9:** 5 seeds, all `A`; no existing seed changed. I ran the `heic_boxes` smoke myself: 71,744 runs in 61 s, 0 crashes, exit 0. CI's `fuzz smoke — heic_boxes` passes too.
- **AC10:** both amendments are present and marked "proposed, accepted on merge". Wording fixes are in item 3.

#### Check 2: Live parity

- **Records:** `just oracle-record` ×2 gives no diff, which covers the 328 HEIC records (105 fixtures and 223 seeds; the 329th file, `heic-warnings.txt`, is the warnings record). The handoff says 106 fixtures. The recorder writes 105 fixture records.
- **Tests:** `DIAMOND_EXIF_REQUIRE_ORACLE=1` `live_heic_parity_on_fixtures` and `live_heic_parity_on_the_heic_seeds` pass.
- **Where ExifTool takes each value (`-a -G1`):**
  - D1c: ExifTool prints two `ExifIFD:ISO` (200 from CMT1, then 400 from CMT2) and two `GPS:GPSLatitude`. Composite takes the later one, 11.3758. That is the value-conflict pin, on a file we count (`unread_boxes=1`).
  - R2: ExifTool puts GPS in `[Track1]` and makes no `Composite:GPSLatitude`/`GPSLongitude` (only a `GPSPosition`), so our GPS is reads-more.
  - R3 (`MVTG`): the 10 IFD0 selectors only, with shifted values, counted.
  - G4: the raw text gives `[UserData] GPSCoordinates 37.4175 -122.1` and both Composite selectors. The header form gives the raw string as `Composite:GPSLatitude` only.
- **The builder's deviation 5:** all three re-measured live and confirmed.
- **Broad sweep:** I ran `tools/sweep.py` on 384 round-3 probe files and 59 of my own. It compares `exiftool -a -G1 -j` tags beyond a bare-HEIC baseline with our located and counted output.
  - Only five shapes have ExifTool reading something where we see nothing:
    - `moof/traf/meta` (item 1);
    - `©` atoms outside `udta` (item 2);
    - a zero-dated `mvhd` (the spec's T1, by design);
    - three structural or out-of-scope shapes: a `stsd` `colr`, a top-level `SEAL`, and `stsd` keys (handler and format only).

#### Check 3: Divergence accounting (recounted from the source, `tools/cnt.py`)

- **HEIC `KNOWN_DIVERGENCES`:** 103 → 66, with 60 removed and 23 added. All entries: 141 → 104.
- **Removed:** `heic-moov-udta-rmkn` ×20, `heic-moov-uuid-canon-cmt1` ×20, `-beside-exif-item` ×16, and 4 `CreatorTool` entries.
- **Added:** CMT2 ×3, CMT4 ×2, CMT1+2+4 ×4, `MVTG` ×10, `trak-udta-rmkn` GPS ×2, `@xyz`-raw ×2.
- **`UNCOUNTED`:** 14 → 1. `(less, gap)`: (28, 74) → (60, 3).
- **Invariant:** every reads-less row is on a file with `unread_items() + unread_boxes() > 0`.
- **Red-proofs:** removing the `UNCOUNTED` row turns `uncounted_holds_only_the_spec_066_row` and the reads-less test red. Deleting the `heic-canon-cmt4-only` `Composite:GPSLatitude` pin turns 6 tests red.
- **Weakness, inherited and not punched:** the invariant asserts `unread > 0` per file, not per selector. A file with one dated `mvhd` and an unread GPS would pass on the `mvhd` alone.

#### Check 4: The rule's edges, live (my probes, `tools/mine.py` → `mine/`)

- **Item and outside TIFF, both orders** (`v01`, `v02`, `v03`): agree with ExifTool (check 1, AC4).
- **Two XMP packets, both orders:**
  - `v04` and `v05`: a top-level `uuid` and a `trak` spherical `uuid`, in either order.
  - `v06` and `v07`: `moov/udta/XMP_` and `trak/udta/XMP_`, in either order.
  - The last `XmpBox` in file order holds ExifTool's CreatorTool every time (BBB, AAA, BBB, AAA).
- **`mvhd`:**
  - A zero time (`v10`, `v12`): ExifTool prints `0000:00:00`; we count 0, as T1 says.
  - Dated v0, dated v1, create-only, short, and version 2 (`v11`, `v13`–`v15`, `v18`): 1 each.
  - A dated `tkhd` (`v16`) and `mdhd` (`v17`): 1 each.
- **Non-Canon `uuid` under a `trak`:**
  - An XMP UUID (`v20`), a random UUID (`v21`), Canon `CMT1` (`v25`), and an XMP UUID under `trak/mdia` (`v27`): ExifTool reads nothing, and we count 0.
  - The XMP UUID under `meco` (`v22`), `moof` (`v23`), `moov/meco` (`v24`) and `moof/traf` (`v26`): the same.
  - So deviation 1 hides no reads-more gap.
- **Depth 7:**
  - `moov/trak×5/udta/XMP_` (`v32`) and `moov/meco/meco/trak/mdia/minf/udta/XMP_` (`v33`): ExifTool reads nothing, and we count 1 (the depth-6 container).
  - `udta/RMKN` reached at depth 6 (`v34`): located; ExifTool reads nothing (reads-more).

#### Check 5: Robustness

- **Indexing and arithmetic:** the new walker code has no indexing or unchecked arithmetic.
  - `has_time` uses `get`.
  - `canon_children` goes through the existing `frame()`, whose `Box` arm guarantees `total ≥ 8`, and adds with `saturating_add`.
  - The block cap is checked against `boxes.len() + inner` before each child.
  - `enter_outside` adds with `saturating_add`.
  - The depth guard is `child_depth <= 6`.
- **Gates:** `just lint-no-allow` and `just forbid-unsafe` pass.
- **Malformed boxes:** see `v50`/`v51` under AC1.
- **Fuzz:** 60 s smoke clean (AC9).
- **Fuzz model independence:** `fuzz/shared/heic_box_invariants.rs` re-implements the outside walk from the decision text with its own header parser, UUID constants and `dated()`, and makes no call into `src/heic`. Its only library call is `exif_core::tiff::Container::parse`, to decide whether a TIFF parsed, as the item model already did. It follows the library's choices (deviations 1–3), so it checks the code against the code's reading of the rule, not against ExifTool.

#### Check 6: Mutants

Each was applied with perl in the clone, confirmed by `git diff`, tested (all of `heic_oracle` and `heic_walk`, plus the SPEC-067 tests of `heic_metadata`), and reverted. All were killed.

| Mutant | Source | Failed tests (count: key names) |
|---|---|---|
| `udta` not entered | builder | 19: the walk, located, counted, parity and file-order tests |
| outside blocks not sorted into file order (`sort_by_key` removed) | builder | 7: `exiftool_merges_…`, `the_last_xmp_…`, `exif_blocks_and_regions_are_in_file_order`, live/replay parity |
| a zero-date `mvhd` counted | builder | 2: `zero_dates_…`, `outside_items_shapes_…` |
| `unread_boxes()` left out of the invariant | builder | 1: `every_divergence_where_exiftool_reads_more_…` |
| a `meta` in a `udta` counted twice | mine | 3: `metadata_boxes_…`, `quicktime_gps_…`, `outside_items_shapes_…` |
| XMP located at the top level only (`udta/XMP_` and the spherical `uuid` dropped) | mine | 9: `xmp_outside_…`, `the_last_xmp_…`, live parity |
| `IDIT` count dropped | mine | 2: `metadata_boxes_…`, `outside_items_shapes_…` |
| the own-`meta` `ilst` count dropped | mine | 5: `metadata_boxes_…`, `quicktime_gps_…`, `every_divergence_…`, `seeds_and_sips_…` |
| the `UNCOUNTED` row removed | pin | 2: `uncounted_holds_only_…`, `every_divergence_…` |
| the CMT4 `GPSLatitude` pin deleted | pin | 6: `a_divergence_that_stops_being_one_fails`, `canon_cmt2_cmt4_…`, live/replay parity |

- **Red commit:** at `669c54c4` the 17 named failing tests are all red (`git worktree` of the clone, oracle required).
- **Gap in the build handback:** HANDOFF-181 did not record the printed red lines (its deliverable 1). I have now shown them red.

#### Check 7: Docs and decisions

- **README and module docs** (`src/heic/mod.rs`, `walk.rs`, `metadata.rs`, `error.rs`) match the code.
- **Amendments:** they match the code except where item 3 says otherwise.
- **`guidance/questions.yaml`:**
  - `heic-xmp-outside-items` should close (item 3).
  - The narrowed `heic-quicktime-gps-outside-items` is accurate for the shapes it names, but it must gain the `moof/traf` place once item 1 lands.
  - The narrowed `heic-quicktime-exif-outside-items` is accurate: CMT2 3, CMT4 2, MVTG 10, four CMT1+2+4 conflicts, and R2 reads-more on 2, all matching the recount.

#### Check 8: Gates (clone at `3b676fce`)

| Gate | Result |
|---|---|
| `just lint` | 0 |
| `just lint-fuzz` | 0 (clippy 0.1.100 stable); `fuzz/Cargo.lock` unchanged vs `origin/main`, clean tree after |
| `cargo fmt --check` | 0 |
| `cargo +stable clippy --all-targets -- -D warnings` | 0 |
| `just lint-no-allow` | 0 |
| `just forbid-unsafe` | 0 |
| `just doc` | 0 |
| `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` (= `just test` with the oracle required) | 2187 passed, 0 failed, 31 ignored, 0 `SKIP` |
| `just validate` | ✓ 68 artifacts |
| `just cost-audit` | ✓ |
| `gh pr checks 109` | 29/29 pass, including "oracle records are reproducible" and "test (with pinned ExifTool, oracle REQUIRED)" |

#### Rulings on the builder's six deviations

1. **`uuid` scope: accepted, with a wording fix** (item 3). This is the only reading that satisfies C2. I measured eight non-located `uuid` places under `trak`, `trak/mdia`, `meco`, `moof`, `moov/meco` and `moof/traf`, with the XMP UUID, Canon's and a random one. ExifTool reads nothing from any of them, so there is no reads-more gap.
2. **Depth 6: accepted.**
   - **Consistent with the caps policy:** the walk never goes past depth 6.
   - **Consistent with the counting rule:** the count errs toward "present but unread". The only cost is over-counting an empty deep container: at depth 7 ExifTool read nothing in my `v32`/`v33`.
   - **Pinned by tests:** the "a container too deep to enter" row of `counted_table()` (`tests/heic_metadata.rs:2019`) and `the_outside_walk_stops_at_depth_six`.
   - **Still owed:** a line in DEC-025 (item 3).
3. **Canon count: accepted.** It is exactly §3's text: once for any child other than `CMT1`, once more if `CMT1` is absent. Measured counts: D1a 2, D1b 2, D1c 1. The two issues for one `uuid` share an offset, which is odd but matches the text.
4. **Red test changed in green: accepted.**
   - **The red was unsatisfiable:** the red form was red for the wrong reason. It printed `left: Some("present") right: Some("UuidTool")`, comparing a presence-only reading with a value, which could never pass.
   - **The green form checks values:** it reads CreatorTool from the last region in file order and asserts ExifTool's value on four records: two where the outside packet is last, one where the item is last, and one with `uuid` then `udta`.
   - **It catches the right faults:** it goes red against the pre-green behaviour (the file-order and XMP-top-level-only mutants both kill it). So it does prove "the later XMP wins" for the shapes measured.
   - **What it does not cover:** the comparator itself still compares CreatorTool as presence, so §5's "comparator takes the last" holds only through this test.
5. **Records over the table: accepted.** I re-measured all three live (check 2). The record wins, as the spec says.
6. **API: accepted.**
   - The additions match §4.
   - The one-line edits in `src/jpeg/metadata.rs`, `src/jpeg/mod.rs` and `src/tiff/mod.rs` each add `Error::UnreadMetadataBox { .. } => 69` to the exhaustive variant-index match in a test module. That match must list every `Error` variant to compile, so they belong.
   - `TooManyExifBlocks { item_id: 0 }` for an outside TIFF is documented on the variant.

### Cost self-report

- **Tokens (total):** null. A subagent has no token counter; the orchestrator records it from the harness task-notification.
- **Estimated USD:** null
- **Duration (minutes):** null (not estimated)
- **Source of the number:** none available to the agent (harness report, to be transcribed by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:**
  - none (wording for the two proposed amendments is in item 3)
- **Deviations from spec:**
  - None by the verifier.
  - The spec's own §1 table misses `traf` (item 1).
- **Follow-up work identified:**
  - Item 1 (M) and item 2 (S, a decision) belong to this spec's round 2.
  - The reads-less invariant could be made per selector (a counted box naming the selector family it hides) so that an unrelated count cannot satisfy it. This is a candidate for SPEC-063, where the audit needs that mapping anyway.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff says 106 HEIC fixtures. The recorder writes 105 (plus `heic-warnings.txt`), and I spent time reconciling that.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The spec's table was the only list of containers. A rule like "survey every container ExifTool descends into under `moov`/`moof`/`meco` before fixing the table" would have caught `traf` at design.

3. **If you did this task again, what would you do differently?**
   — I would build the generic "ExifTool tags beyond a bare baseline vs our located/counted" sweep first. It found both real gaps in minutes, while the per-shape probes only confirmed what was already measured.
