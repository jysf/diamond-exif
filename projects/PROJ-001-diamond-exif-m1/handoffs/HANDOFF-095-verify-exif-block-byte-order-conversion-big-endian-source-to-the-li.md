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
  id: HANDOFF-095
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-11-28
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-041

project:
  id: PROJ-001
  stage: STAGE-007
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
  verdict: approved               # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 282045             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: claude/spec-041-verify
  pr: 73
  completed_at: 2026-11-28         # YYYY-MM-DD
  notes: "Round 2: approved at 49fe3c8 (code of 6d952c9), all six round 1 items fixed. Round 1: punch list (3 M, 3 L) at 60c74ae. tokens_total is left to the orchestrator, which records each round from the harness."
  synced_at: 2026-11-28
---

# HANDOFF-095: SPEC-041 verify: Exif block byte-order conversion

**FIRST STEP:** `git fetch origin && git checkout -b claude/spec-041-verify origin/feat/spec-041-exif-block-byte-order`.
Its tip is the build (PR #73) plus the architect's commits listed below and the commit that adds this handoff. Work
read-only on the library and the tests. Commit only to this handoff file, on `claude/spec-041-verify`, and push that
branch.

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-041 to an independent `claude-opus-5-5` verifier for the **verify** cycle.
Two runs of `claude-sonnet-5-5` built it from HANDOFF-094: Part A covered AC1 to AC8 and AC10; Part B covered AC9,
AC11 and AC12. You did not write this code, these tests or these decisions. Review them cold.

What happened during the build, so you know where to look hardest:
- Part B's order sweep (AC9(b)) did not reproduce the design's `ByteOrder` table. It stopped and raised question
  `exif-block-order-sweep-payload`. The architect re-ran the design sweep and found the design analysis at fault: it
  compared only six ExifTool groups, and its one multi-byte payload began with NUL. DEC-014's 2026-11-28 table was
  revised (`09c6f1b`, accepted by jysf the same day): 0x83BB, 0xCD44 and 0xCD47 added; 0xA101, GPS 0x001D and 0x87AF
  widened. **The table has now been measured twice, by the architect and by the builder. Measure it a third time,
  your own way, before trusting either.**
- Architect commits on the branch besides docs: `09c6f1b` (the table revision, docs only), `6398eea` (cost only),
  `0c8fbbe` (`as_chunks_mut` for two fixed 2-byte swaps, because latest-stable clippy 1.99's
  `chunks_exact_to_as_chunks` failed CI's clippy and lint red-proof jobs).

**Read first:**
- `AGENTS.md`: §12, and §15 "During verify".
- `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
- The SPEC-041 spec: Context, *Design measurements* (including the "Revised at build" note), the API in Outputs,
  AC1 to AC12, Failing Tests and Notes.
- DEC-014 in full, especially the **amendment of 2026-11-28**, items 1 to 6 and the revision note under item 3: this
  spec's rule book. The 2026-11-27 amendment (omissions, precedence, layout) still applies.
- DEC-015 with its clarification (the scratch image the self-check reads). DEC-023's rule on `-m`.
- `HANDOFF-094-*.md`: the build brief and its handback, with the deviations Part B listed.
- Questions `exif-block-byte-order-sensitive-undefined` and `exif-block-order-sweep-payload`.

**The change:** `git diff origin/main origin/feat/spec-041-exif-block-byte-order` (main is at SPEC-041's design,
PR #72). The library is `src/write/block.rs`. The rest is tests (`src/write/block_tests.rs`, `tests/exif_block.rs`,
`tests/exif_block_live.rs`, `tests/exif_block_order_sweep_live.rs`, `tests/support/exif_block_*.rs`,
`tests/fuzz_layout.rs`), the fuzz target and its invariants, seeds, README and CHANGELOG.

**Toolchain:**
- `export RUSTUP_TOOLCHAIN=1.90.0`; fuzz needs nightly, run as
  `PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz ...` (or `just fuzz-smoke <target>`).
- CI's clippy and lint red-proof run on **latest stable**: check both toolchains.
- macOS has no `timeout`; use `perl -e 'alarm 8; exec @ARGV' --` (a longer alarm for batch runs).
- ExifTool 13.55 is installed. Run it, never read its source. **Never pass `-m`** (DEC-023). **Never give it a
  0x014A probe**: it follows SubIFDs as IFDs and hangs.
- Restore `fuzz/Cargo.lock` after any fuzz or lint-fuzz run. Never commit `decisions/INDEX.md`. Never `git stash`
  bare. Never run a foreground sleep or wait loop; run anything over ~2 minutes in the background. Leave no
  background processes. Keep scratch scripts outside the repo.

## Decisions that apply

- **`DEC-014`** with both amendments and the 2026-11-28 revision: the target order, conversion by declared type, the
  `ByteOrder` table and precedence, the CFAPattern and UNICODE rules, the value-level self-check.
- **`DEC-015`** and its clarification: size query, write at an even base, self-check on the exact bytes.
- **`DEC-013` part 7:** read your own output back. **`DEC-023`:** no `-m`.

## Constraints that apply

`panic-free-library`, `forbid-unsafe-code`, `no-io-in-library`, `no-new-top-level-deps-without-decision`,
`fuzz-target-per-surface`, `test-before-implementation` (red commits `624ec8a`, `d45a30d`, `5df25b5`),
`exiftool-never-linked`.

## What to establish (evidence for each, not opinion)

1. **Conversion is right, by your own derivation.** Write your own small predictor (not
   `tests/support/exif_block_model.rs`). Build at least six sources by hand, covering every declared type, the
   CFAPattern shapes and the UNICODE codes, in both directions. Predict each converted block byte for byte and
   compare with `write(base)` at two bases. Confirm that with the option unset, or set to the source's own order, the
   output is byte for byte SPEC-025's (AC2), including on SPEC-025's grid.
2. **The `ByteOrder` table, measured a third time.**
   - Your own generator from `exiftool -listx`: every Exif id in the Exif and Interop IFDs, every GPS id in GPS, all
     12 types. Compare **all** of ExifTool's output except file-system fields, with an allow-list nowhere.
   - Vary payload **content** as well as type: at least a NUL-led, a NUL-free, a printable and a high-bit payload
     for the multi-byte types. Is the sensitive set payload-stable? Does any payload find a triple outside the
     table, or show a table row that is never sensitive (other than 0x8828, 0xA20C and 0xA40B)?
   - Judge the length-only rule for undecoded `base64:` blobs. Part B noted a printable payload turns some of them
     (ColorMap, ThumbnailData, GeoTiff params) into text that then differs. Is "equal by length" hiding a real
     conversion error, or is it right because ExifTool does not interpret those bytes?
   - Explain the pair count: Part B's sweep finds 1,500 differing pairs, the architect's re-run 1,516, with the same
     722 triples. Find the 16 and say whether either analysis is wrong.
   - AC9(b) says tags left out as `OffsetCarrying` or `MakerNote` are excluded from the sweep; Part B kept them in
     (only 0x014A is dropped). Judge that deviation.
3. **The rules (amendment items 4 and 5).** Probe CFAPattern and UNICODE edges the build did not: counts 0 to 5,
   a code followed by an odd byte count, `UNICODE` in a non-text tag, the rule tags under types outside the rule,
   GPS 0x1B/0x1C as type 2. Confirm ExifTool reads each converted output as it reads the source, or that the
   builder leaves it out.
4. **Precedence and same-order silence.** `UnknownType`, then `MakerNote`, then `OffsetCarrying`, then
   `ByteOrder`; no `ByteOrder` omission ever in the source's own order. Build sources that test each boundary.
5. **The self-check cannot pass vacuously in cross order.** Confirm `decode_value` shares no code with `convert`.
   In a scratch copy, break the converter (no swap for one type, swap RATIONAL as 8 bytes, skip the CFAPattern
   header, swap the UNICODE code bytes) and confirm `check_block` returns `VerifyFailed` for each, not just the
   tests. Flip bytes in a cross-order scratch image as HANDOFF-093 did.
6. **Tests are independent and not vacuous.**
   - Confirm the model, the shapes, the sweep tables and `fuzz/shared/exif_block_invariants.rs` import nothing from
     `src/write/block.rs`, and that `byte_order_mirrors_agree` really compares all four copies of the table.
   - Mutate the library in a scratch copy (drop a table row, widen one, convert DOUBLE per 4, forget the second
     IFD, report the wrong `byte_order()`) and confirm the suite goes red for each.
   - Red commits: Part A's and the fuzz red fail by compile error, not assertion. Judge whether that meets
     `test-before-implementation`.
7. **Live tests (AC9(a)) are honest.** Check that no SPEC-025 pin hides a conversion difference, and that the judge
   (`-a -G1 -s -n -H`) can see what the conversion changes. Part B notes it cannot see a missing 0x9201 row, because
   count-1 fixtures read the same in both orders. Is anything else invisible to it, and does the sweep cover it?
8. **Panic-freedom, allocation and fuzz.** Read `src/write/block.rs` for unchecked arithmetic, indexing and any
   allocation before the budget check (Part A converts after the budget check). Run 60 s smokes of `exif_block`,
   `tiff_ifd` and `rewrite_tiff`. Confirm the seed-count pins (exif_block 1,197) and the CI matrix.
9. **Docs.** The README cross-order example **must compile**: build it in a scratch crate against this branch
   (Part B did not; AC12 asks for it). The CHANGELOG entry and the doc comments against the evidence. DEC-014 against
   the code. Run `just decisions-audit --changed`.
10. **Gates on 1.90.0, and clippy on latest stable too:**
    - `just lint`, `just lint-no-allow`, `just lint-fuzz`, `just forbid-unsafe`;
    - `just deny`, `just deny-fuzz`;
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`, with no skips;
    - `just mutation-oracle`;
    - `just validate`, `just cost-audit`;
    - `cargo fmt --check` for both crates.
    Also read PR #73's CI (`gh pr checks 73`) once it has finished, and report any failure.

Output exactly ONE verdict:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Write it into the `## Handback` section and into `handback.verdict` (approved | punch-list | rejected). Set
`handback.agent`, `basis: agent-result`, `branch`, `pr: 73`, `completed_at`. Leave `tokens_total` null with a note;
the orchestrator records the harness figure.

## Budget

About 150 tool calls or 350k context. If you get near either, report what you established and what you did not,
then stop. Do not wait on background work at the end.

---
## Verify round 2 (2026-11-28)

Round 1 (below, in the Handback) was a punch list of 3 M and 3 L at `60c74ae`. jysf accepted all six fixes,
including the DEC-014 item 5 revision for item 1 (`b11730b`: GPS 0x001B and 0x001C as type 2 get the UNICODE rule).
One `claude-sonnet-5-5` fix round pushed `b11730b..6d952c9`:
- item 1: red `55ba129` (assertion), green `f1ce495`; the sweep has a `UNICODE ` + CJK payload and finds 724 triples;
- items 2 and 4: red `b052dd8` (compile), green `c10b337`: a lazy, in-step `same_value` with its own width table
  and predicates;
- item 3: `852dc55`, a `#[cfg(test)]` converter fault hook; red evidence by disabling the comparison in a scratch run;
- items 5 and 6: `6d952c9`, sweep tolerance from the plan's omissions (`fate_of`), CHANGELOG and README.
Its gates were all green, including `just test` with the oracle required, stable clippy, the lint red-proof and a
60 s `exif_block` smoke.

**Round 2 scope:** check out `origin/feat/spec-041-exif-block-byte-order` at `6d952c9` or later, on
`claude/spec-041-verify` (reset it to that tip; it holds only round 1's handback commit, which is already on the
feature branch). Establish, with evidence:
1. Each of the six items is fixed as the punch list asked, re-running your round 1 probes (your scripts are in
   `/private/tmp/claude-501/spec041-verify/`): the `UNICODE ` sweep (no triple outside the table and rules; 724 in
   all), the 16 MB memory measurement in both orders, mutant M7 (comparison disabled) now red, DOUBLE-per-4 in
   `swap_unit` now caught by `write` itself, and the six LONG tags not tolerated.
2. GPS types 1 and 6 stay copied, and the revised item 5 is what the code does, in both directions.
3. The fix round introduced nothing new: no regression in AC2 (default and same-order output byte-identical to
   main), no new panic or unbudgeted allocation, the fault hook absent outside `#[cfg(test)]`, the four table copies
   still agree, the seed pins right (exif_block 1,257, `ORDER_SHAPES_N` 772).
4. The CHANGELOG's "976 shapes" (it said 892 before): trace the number to what `exif_block_live` builds.
5. Gates as in point 10 above, both toolchains; PR #73's CI once it finishes.

Output exactly ONE verdict, as before, and update the `handback:` front-matter for round 2 (`verdict`,
`completed_at`, `notes` naming round 2 and the SHA). Append your round 2 report under a `### Round 2` heading in the
Handback; keep round 1's text. Leave `tokens_total` as it is: the orchestrator records each round's harness figure in
the spec. Budget: about 80 tool calls.

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `claude/spec-041-verify` (this handback only), verifying PR #73 at `60c74ae` (`feat/spec-041-exif-block-byte-order`).
- **Completed at:** 2026-11-28
- **All acceptance criteria met?** No. AC1 to AC5, AC8 and AC10 to AC12 hold on the evidence below. AC6/AC9(b) miss a measured order-sensitive case (item 1). AC7's value comparison exists and works, but no test shows it (item 3). AC1's allocation clause holds only in letter (item 2).
- **For `verify`:** ⚠ **PUNCH LIST** (3 M, 3 L, no H). Every gate is green; the items are correctness and test-strength gaps the gates do not see.

#### Punch list

1. **M: GPS 0x001B / 0x001C declared ASCII (type 2) are order-sensitive with the code `UNICODE ` and are neither converted nor left out.**
   - Evidence: my own ExifTool 13.55 probe placed the builder's cross-order output for GPSProcessingMethod and GPSAreaInformation as type 2 with `UNICODE ` (0x20) plus CJK. In both directions it reads `中文` in the source and `ⵎ蝥` in the placed block. Types 1 and 6 read the same.
   - A full sweep with `UNICODE ` payloads (every key, every one-byte type, 14,112 pairs) finds exactly two triples outside the table and the rules: (GPS, 0x1B, 2) and (GPS, 0x1C, 2). Everything else it finds is already on the table, is a rule case, or is a GeoTiffDoubleParams blob, which compares equal by length.
   - Element-swapping the units after the code in type 2 reads the same as the source under both codes, for CJK, Latin and BOM text (12 of 12 pairs). Under types 1 and 6 it does not (12 of 12 differ).
   - Neither sweep could see this: no one-byte payload begins `UNICODE `. With `UNICODE\0` under type 2, ExifTool stops reading at the NUL.
   - Fix: revise DEC-014 item 5 (for jysf) to cover GPS 0x001B/0x001C as types 2 and 7. Add `UNICODE ` shapes to the sweep's one-byte payloads, `unicode_places()` and the model. GPS S becomes 12 and the total 724.
2. **M: in cross order the self-check allocates about 16 times the value size, outside the budget.**
   - Evidence: `decode_value` collects a `Vec<u64>` per unit, which is one `u64` per byte for the one-byte types, and does it for both the block and the source.
   - I wrote one 16,000,000-byte UNDEFINED entry, within the default 16 MiB budget, at `write(8)`. Peak RSS was 49.8 MB in the same order and 305.8 MB in cross order (`/usr/bin/time -l`, scratch binary `big.rs`).
   - The budget (DEC-015 clarification) is meant to bound the memory a write uses.
   - Fix: compare the two decodings in lockstep with iterators, with no collect. Keep the property that the decoder does not call `convert`. Add a test that bounds it, for example with a counting allocator or a size-scaled assertion.
3. **M: the item-6 value comparison is not covered by any test.**
   - Evidence: mutant M7 disables the `decode_value` comparison in `check_block`. With it, `--lib`, `--test exif_block` and `--test fuzz_layout` stay **green**.
   - All six of AC7's corruptions are caught first by the byte-equality check (`got != kept.payload`). A correct converter makes the value check redundant on every test input. It matters only when the converter is wrong, and no test plants that.
   - The check does work: with a broken converter, `write` returns `VerifyFailed` on 68 (no SHORT swap), 20 (RATIONAL swapped as 8 bytes), 28 (CFAPattern header skipped) and 160 (UNICODE code swapped) of my writes.
   - Fix: add a `#[cfg(test)]` converter-fault hook, like `fault::apply` but applied to the plan's payload so that the payload and the block agree. Expect `VerifyFailed { check: Entries }`, and show the test red with the comparison removed.
4. **L: `decode_value` shares the conversion's type rule with `convert`.**
   - Evidence: both call `swap_unit`, `is_cfa_pattern`, `is_text_place` and `has_unicode_code`. Mutant M6c sets DOUBLE to 4 in `swap_unit`, and the self-check then passes all 252 of my cross-order sources (0 `VerifyFailed`). The suite does catch it (5 tests).
   - The letter of AC7 holds ("does not call the converter"). The point of a self-check is weaker.
   - Fix: give the decoder its own element-width table (from `type_size`, RATIONAL as two 4-byte halves) and its own rule predicates. Alternatively, record in DEC-014 item 6 that they are shared.
5. **L: the sweep tolerates sensitivity on tags the library keeps.**
   - Evidence: `outside_the_converter()` in `tests/exif_block_order_sweep_live.rs` is hand-typed. It includes 0x0117, 0x0121, 0x0145, 0x0202, 0xBCC1 and 0xBCC3, which the library keeps and converts (my cross-order probe shows no omission for each as LONG).
   - A future ExifTool that reads one of them by its own format would be listed as "tolerated", not failed.
   - Today none of them is sensitive, so nothing is hidden yet.
   - Fix: derive the tolerance from the library's own non-`ByteOrder` omissions for that (IFD, tag, type), or fail on a tolerated tag the plan keeps. Also amend the AC9(b) text to match the build's choice (see point 2 below).
6. **L: the docs' numbers and wording.**
   - The CHANGELOG says the 47 rows are tags "that ExifTool 13.55 reads by a format of its own". Three of them (0x8828, 0xA20C, 0xA40B) come from the Exif specification, and ExifTool cannot see them.
   - The spec's *Design measurements* and DEC-014's revision text say "1,516 differ"; the gated sweep prints 1,500. Both are right for their own payload bytes (see point 2), but the spec does not say so.
   - Fix: reword both, and state that the pair count depends on the payload bytes and the triple count does not.

Observation (pre-existing SPEC-025 behaviour, not an item for this spec): the self-check compares each value at the offset it parses, not at the planned `value_at`. Of 23,712 single-bit flips over my cross-order blocks, 4 pass. All four redirect one entry's offset to another entry's identical value (`uout_codeonly_le@13/43`, `uout_under8_le@13/43`). The values still read the same. A follow-up question could decide whether offsets should be pinned to `value_at`.

#### Evidence per point

**1. Conversion, by my own derivation.**
- I wrote my own predictor (`/private/tmp/claude-501/spec041-verify/predict.py`, `cases.py`; nothing from `tests/support`). It takes entries as **logical values** (numbers, CFA dimensions, UCS-2 units) and encodes them with `struct` in each order. Its layout follows DEC-014's 2026-11-27 item 7, and its `ByteOrder` table I typed from DEC-014's text.
- 126 hand-built sources, in both directions, give 252 files. They cover:
  - all 12 types, inline and out of line, counts 0, 1 and odd, in each IFD and in GPS-only and Exif-only sources;
  - 12 CFAPattern shapes, counts 0 to 5 included;
  - 22 UNICODE shapes × 4 types × (Exif and Interop), plus GPS;
  - the out-of-rule places;
  - a mix of table rows.
- The library is called through a scratch crate. Predicted bytes equal `write(8)` and `write(1000)` in **1,008 of 1,008** comparisons (with and without the option), the order fields are right, and the 20 predicted `ByteOrder` omissions match.
- AC2: I built main's library (`git archive origin/main`) and this branch into two dump binaries and ran them over all 944 shapes of `grid()` plus `order_shapes()`. Default options and `with_byte_order(source's)` are byte-identical to main in length, positions, omissions and both bases (912 blocks, 32 refusals). There are 0 `ByteOrder` omissions in the same order.

**2. The `ByteOrder` table, measured a third time.**
- My own generator (`sweep.py`) reads `-listx`: 573 Exif::Main ids in the Exif and Interop IFDs, 32 GPS::Main ids in GPS, 0x014A never. It has its own TIFF layout and payloads:
  - one-byte types: the design's 7 shapes, plus NUL-led, printable and high-bit;
  - multi-byte types: `0001…0008`, `01…10`, printable, `80…8F`, `F0…FF` and `00…0F`.
- That gives 103,488 pairs and 206,976 files, read with `-j -a -G1 -u -n -b`. Everything is compared except `System:`, `File:` and `ExifToolVersion`. 0 runs failed.
- Results:
  - **Design payloads, length rule: 1,500 pairs, 722 triples (356 / 356 / 10), 0 outside the table and rules.** The only table rows never sensitive are 0x8828, 0xA20C and 0xA40B in Exif and Interop.
  - Union of all payloads except printable: 722 triples again, 0 outside. **The set is payload-stable** over a payload union, but not per payload. `0001…0008` alone gives 716 and never sees 0xA101 or GPS 0x001D. Every multi-byte payload except `0001…0008` alone does see them, but no single payload gives all 722.
  - The printable payload adds 104 triples on 0x0140, 0x501B, 0x87B0, 0x87B1, 0xB4C3 and 0x927C (MakerNote, left out anyway). **Every one** is ExifTool printing the file's raw bytes as text because they happen to be printable: the unit-swapped raw bytes, or for GeoTiffDoubleParams the raw bytes plus an `MM`/`II` suffix ExifTool adds.
  - The one real gap is item 1, found with a `UNICODE ` payload.
- **The length-only rule:** I classified every base64 difference across all 103,488 pairs. Each one is exactly the raw file bytes swapped per declared unit, or the raw bytes plus ExifTool's `MM`/`II` marker (GeoTiffDoubleParams, also under one-byte types). None is a different interpretation. So "equal by length" hides no conversion error: ExifTool does not interpret these bytes. A tighter rule ("equal after a per-unit swap, marker aside") would show this rather than assume it. That is a recommendation, not an item.
- **1,500 vs 1,516:** I read the architect's re-run (`xo/gen.py`, `xo2/diff2.json` in the orchestrator's scratchpad) and mapped it pair by pair onto mine. The 16 extra pairs are exactly the OECF-like one-byte shape under 0x87AF and 0x9201 × types 1, 2, 6, 7 × Exif and Interop.
  - The architect's OECF-like bytes are `0001 0001 41 00 …` (14 bytes); Part B's and mine are `0002 0002 'A' 0 'B' 0 1…8` (16 bytes). The architect's ucs2, u16raw and dsd bytes also differ from Part B's.
  - Those triples are already sensitive through other payloads, so the triple set is identical. Neither analysis is wrong. The count of pairs depends on the payload bytes and the count of triples does not.
- **OffsetCarrying/MakerNote kept in the sweep:** the deviation is harmless and more informative (with design payloads none is sensitive; only 0x927C shows, as a printable raw dump). But the test's tolerance for them is looser than the library's omissions (item 5). The AC text should be amended to match.

**3. The rules (items 4 and 5).**
- CFAPattern:
  - counts 0 to 3 are copied;
  - count 4 and count 5 have their header converted;
  - 1 × 256, 3 × 3 over 4 bytes, 0 × 0, the wrong-order header and trailing bytes all match my predictor;
  - 0xA302 as types 1 and 3 is left out as `ByteOrder`; in GPS it is copied.
- UNICODE:
  - the code followed by 1 or 3 bytes behaves as specified (an odd last byte is copied);
  - `UNICODE` in a non-text tag (0xE001) is copied;
  - 0x9286 in the GPS IFD is copied;
  - 0x9286 as SHORT and DOUBLE is `ByteOrder`;
  - GPS 0x1B as SHORT and 0x1C as LONG are converted by type.
- ExifTool reads every placed cross-order output (252 files) as the source, except:
  - entries left out with their warnings and composites (expected);
  - item 1 (GPS type 2 with `UNICODE `).

**4. Precedence and same-order silence.**
- 0x8828/0x927C as type 0 and 0xA20C as type 14 give `UnknownType`.
- 0x927C as SHORT and 0xEA1D give `MakerNote`.
- 0x9286, 0xA462 and GPS 0x001D as type 13, and 0x0111 as SHORT, give `OffsetCarrying`.
- All of these hold in the source's order, with the option set to the source's order, and in cross order.
- `ByteOrder` never appears in the same order (944 shapes, 252 sources).
- Note: no table row can collide with an earlier reason. No table tag is a MakerNote or offset tag, and the masks cover only types 1 to 12. So the ordering after `OffsetCarrying` is correct by construction and cannot be told apart by any input.

**5. The self-check cannot pass vacuously in cross order.**
- With a broken converter (M5a to M5d above), `write` returns `VerifyFailed` through the public API, and the suite goes red for each.
- `decode_value` does not call `convert`, but it shares the type and rule helpers (item 4 of the punch list).
- Flipping one bit at every block position of my cross-order blocks (23,712 positions), through a scratch-copy hook, is caught at every position except 4 (the pre-existing observation).

**6. The tests are independent and not vacuous.**
- The model, shapes and sweep tables have no `use` of the library. `fuzz/shared/exif_block_invariants.rs` uses only the public `exif_core::write`, `tiff` and `reader` APIs.
- `byte_order_mirrors_agree` compares four copies: the model, the shapes rows, the sweep tables (782 triples each), and the library read off its plans for every tag 0 to 0xFFFE × 12 types × 3 IFDs × 2 orders. The fuzz harness predicts no reasons, so it is correctly not a mirror.
- Mutants run on a scratch copy, through lib + exif_block + fuzz_layout:

  | Mutant | Suite | Failing tests |
  | --- | --- | --- |
  | drop the 0x9201 row | red | 3 |
  | widen 0x87AF to every type | red | 3 |
  | DOUBLE per 4 | red | 5 |
  | forget the second IFD | red | 16 |
  | wrong `byte_order()` | red | 5 |
  | no SHORT swap | red | 15 |
  | RATIONAL as 8 | red | 13 |
  | skip the CFA header | red | 7 |
  | swap the UNICODE code | red | 8 |
  | the value comparison removed | **green** (item 3) | 0 |

- Red commits: `624ec8a` and `5df25b5` fail by compile error, because the API did not exist yet; `d45a30d` changed only tests against the old table. I judge that this meets `test-before-implementation` (the constraint requires the order, not the failure mode). The mutation table shows the tests fail by assertion once they compile. I did not rebuild `d45a30d` to see which way it fails.

**7. The live tests (AC9(a)) are honest.**
- SPEC-025's 7 pins are all structural (IFDs the block does not hold, entry-0 unknown types). None covers a conversion. No pin is new.
- What `-a -G1 -s -n -H -ExifIFD:All -GPS:All -InteropIFD:All` cannot see:
  - (a) unknown tags (no `-u`);
  - (b) the Composite, DNG, ExifTool2 and GeoTiff groups;
  - (c) blob contents (`(Binary data N bytes)`);
  - (d) count-1 one-byte values that read the same both ways (0x9201);
  - (e) over-omission: an entry wrongly left out vanishes from both sides.
- What covers them:
  - the sweep covers (b), (c) by length (correct, see point 2) and (e) through "table minus S";
  - (a) is covered only by the model tests and my predictor;
  - (d) is covered by the sweep's multi-byte payloads.

**8. Panic-freedom, allocation and fuzz.**
- I read the new code:
  - arithmetic is `checked_*`/`wrapping_*`/`saturating_*`, indexing is `get`/`split_at_checked`/`chunks_exact`, and nothing in it panics;
  - `convert` runs after the `len` budget check;
  - the self-check's allocation is item 2.
- `just lint-no-allow` passes on 1.90.0 and on stable 1.100.1.
- Seeds: `fuzz/seeds/exif_block` holds 1,197 = 477 + 712 + 8, as pinned.
- The CI matrix lists `exif_block`.
- Fuzz smokes, 60 s each, all clean: `exif_block` 46,536 runs, `tiff_ifd` 1,947,879, `rewrite_tiff` 223,325 (`fuzz/Cargo.lock` restored).

**9. Docs.**
- The README's two Exif block examples, copied verbatim into a scratch crate against this branch, compile on 1.90.0 and run on a big-endian source with their `assert_eq!`s passing.
- The CHANGELOG has an entry; its wording is item 6.
- DEC-014 matches the code (the table, the masks, the rules, the precedence). Item 1 is a gap in DEC-014's measurement, not a divergence of the code from it.
- `just decisions-audit --changed`: advisory, exit 0.

**10. Gates.**
- All of these ran on rustup 1.90.0 with `~/.cargo/bin` first in PATH (`rustc 1.90.0`, `clippy 0.1.90`):
  - `just lint` (includes `cargo fmt --check` and rustfmt on `fuzz/shared`);
  - `lint-no-allow`, `forbid-unsafe`, `deny`, `deny-fuzz`;
  - `cargo fmt --check` in `fuzz/`;
  - `lint-fuzz` (stable);
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 45 suites, 0 failed, 0 SKIP lines, with both live tests and the sweep run;
  - `mutation-oracle`, `validate`, `cost-audit`.
- Every one exits 0.
- Clippy, both the `--all-targets -D warnings` run and the no-allow run, is also clean on rustup stable 1.100.1 and on Homebrew 1.99.1.
- `fuzz/Cargo.lock` was restored.
- PR #73's CI at `60c74ae`: all 27 checks pass, including `test (with pinned ExifTool, oracle REQUIRED)`.

### Cost self-report

- **Tokens (total):** null. The delegated run cannot see its own spend; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** not measured
- **Source of the number:** none available (harness report, recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none. Item 1 needs a DEC-014 revision, which is jysf's to accept.
- **Deviations from spec:** none by the verifier. The library and the tests were left untouched. Scratch work is under `/private/tmp/claude-501/spec041-verify/`.
- **Follow-up work identified:**
  - Item 1's DEC-014 revision.
  - A question on pinning out-of-line offsets to their planned position in the SPEC-025 self-check (the observation above).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff did not say that bare `cargo` on this host is Homebrew's 1.99.1, which ignores `RUSTUP_TOOLCHAIN`. My first gate run was on the wrong toolchain until I read `guidance/toolchain-brief.md` again. Putting the PATH line in the handoff's toolchain block would have prevented it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-015's budget as a bound on memory, not only on the block's length. Item 2 met the letter of AC1 ("no allocation before the budget check") and still allocated 16 times the value size.

3. **If you did this task again, what would you do differently?**
   — Write the payloads from the rules' own edge cases (`UNICODE ` as well as `UNICODE\0`) into the sweep from the start, rather than only the design's shapes. Item 1 came from my predictor's edge probes, not from the sweep. And run one mutant per new check (here, with the value comparison removed) before reading the tests.

### Round 2

- **Verified:** `49fe3c8`, the feature tip and PR #73's head. The code is that of `6d952c9`: `6d952c9..49fe3c8` changes only the spec and this handoff.
- **Verdict:** ✅ **APPROVED at `49fe3c8`.** All six round 1 items are fixed as asked. I found no regression and no new item.
- Scratch work is under `/private/tmp/claude-501/spec041-verify/`. I re-ran my round 1 probes against this tip, unchanged except where noted.

#### 1. The six items, re-measured

- **Item 1 (M): GPS 0x001B/0x001C as ASCII. Fixed.**
  - `is_text_place` now covers GPS types 2 and 7. The decoder's own `reads_as_unicode_text` does too, and so do the model, the shapes and the sweep tables.
  - I re-ran the ExifTool sweep with `UNICODE ` payloads (14,112 pairs, 0 failed runs) and folded it with round 1's 103,488 pairs (printable raw-dump artefacts aside). Against the table and the revised item 5 that gives **724 triples (Exif 356, Interop 356, GPS 12), 0 outside**.
  - The builder's cross-order output for GPS 0x1B/0x1C, placed, under types 1, 2, 6 and 7 × `UNICODE\0`/`UNICODE ` × CJK/Latin (128 files) reads the same as the source in ExifTool: **0 of 128 differ** (it was 4).
  - Mutant M9 reverts type 2 in `is_text_place`. The suite goes red (8 tests), and `write` itself fails in 48 writes, because the decoder's own predicate still expects the rule.
- **Item 2 (M): memory. Fixed.**
  - `same_value` compares two lazy iterators. Nothing is collected and the value is not copied.
  - The same 16,000,000-byte UNDEFINED entry peaks at **49.8 MB in the same order and 49.8 MB in cross order**, in both directions (it was 305.8 MB in cross order).
- **Item 3 (M): the value comparison is tested. Fixed.**
  - Mutant M7 disables the `same_value` comparison. The suite is now **red**: `value_comparison_fails_write_when_the_converter_is_wrong` fails. That test uses the `#[cfg(test)]` `FLIP_CONVERTED` hook, which corrupts `convert`'s owned output so that the payload and the block agree.
- **Item 4 (L): the decoder has its own tables. Fixed.**
  - `element_width`, `reads_as_cfa_pattern` and `reads_as_unicode_text` share nothing with `swap_unit`, `is_cfa_pattern`, `is_text_place` or `has_unicode_code`.
  - Mutant M6c (DOUBLE per 4 in `swap_unit`) is now **caught by `write` itself**: 12 `VerifyFailed` writes over my 324 sources, against 0 before. The suite fails 7 tests.
  - The reverse mutant M8 (DOUBLE per 4 in the decoder's `element_width`) also fails 12 writes and 9 tests.
- **Item 5 (L): sweep tolerance. Fixed.**
  - `fate_of` plans the triple's own source in cross order and tolerates a sensitive triple only if the plan omits it for a reason other than `ByteOrder`, or refuses the source.
  - I confirmed again that 0x0117, 0x0121, 0x0145, 0x0202, 0xBCC1 and 0xBCC3 as LONG are **kept** by the library, so they are now never tolerated. A test (`…never tolerated…`, line ~813) pins that.
- **Item 6 (L): docs. Fixed.**
  - The CHANGELOG now splits the 47 rows into 44 measured from ExifTool and 3 from the Exif specification, names the GPS ASCII rule and gives 724 (356 / 356 / 12).
  - The README says the same.
  - The README's code blocks are byte-identical to round 1's and still compile and run against a big-endian source.

#### 2. GPS types 1 and 6 stay copied, and the code does the revised item 5, both directions

- My predictor encodes revised item 5 from DEC-014's text:
  - GPS 0x1B/0x1C as type 2 or 7 with a valid code: converted;
  - as types 1 and 6: copied, including with the code `UNICODE `.
- Over 324 hand-built sources in both directions (round 1's plus `ug2_*` and `ug16_*`), it equals `write(8)` and `write(1000)` in **1,296 of 1,296** comparisons, with and without the option.
- ExifTool reads all 324 placed cross-order outputs as their sources, apart from the expected effects of the omissions (2 warnings and a Composite from entries left out). In round 1 there were also two `uout_space` differences; they are gone.

#### 3. Nothing new

- **AC2:** over 1,004 shapes (`grid()` 232 plus `order_shapes()` 772), default options and `with_byte_order(source's)` are byte-identical to `origin/main` in length, positions, omissions and both bases. There are 0 `ByteOrder` omissions in the same order.
- **Panic-freedom:** the new code uses `chunks_exact(width.max(1))`, `split_at_checked`, `get` and `wrapping_shl`, and allocates nothing in the value's size. `lint-no-allow` is clean on 1.90.0 and on stable 1.100.1.
- **The fault hook:** `fault` is `#[cfg(test)] mod`, and its one call in `convert` is `#[cfg(test)]`. My release-mode scratch builds compile without it.
- **The four table copies:** `byte_order_mirrors_agree` passes. The table itself is unchanged; only item 5's places changed, and those are mirrored in the model, the shapes and the decoder.
- **Seed pins:** `fuzz/seeds/exif_block` holds **1,257** = 477 + `ORDER_SHAPES_N` **772** + 8, matching `tests/fuzz_layout.rs`.
- **Mutants** re-run on a scratch copy of this tip (lib + exif_block + fuzz_layout), with the baseline green:

  | Mutant | Suite | Failing tests | `VerifyFailed` writes |
  | --- | --- | --- | --- |
  | no SHORT swap | red | 17 | 68 |
  | RATIONAL as 8 | red | 15 | 20 |
  | skip the CFA header | red | 9 | 28 |
  | swap the UNICODE code | red | 10 | 224 |
  | drop the 0x9201 row | red | 3 | – |
  | widen 0x87AF | red | 3 | – |
  | forget the second IFD | red | 16 | 160 |
  | wrong `byte_order()` | red | 5 | – |

- **Bit flips:** 28,304 single-bit flips over the cross-order blocks pass in only the same 4 places as round 1 (two entries holding identical values; the pre-existing SPEC-025 observation, unchanged).

#### 4. The CHANGELOG's "976 shapes"

- `placed_cross_order_block_reads_as_source_in_exiftool` builds `all_shapes()` plus `order_shapes()` and keeps those with `Expect::Block`.
- `all_shapes()` is `grid()` (232: 200 blocks, 32 refusals) plus the DNG and the JPEG Exif blob in both orders (4).
- `order_shapes()` is 772, all blocks.
- So 236 + 772 − 32 = **976**.
- Round 1's "892" does not fit the same count at `60c74ae` (236 + 712 − 32 = 916). The old number looks wrong, and the new one is right.
- The test itself, run alone with `--nocapture`, prints "976 shapes, 1952 placed files compared with ExifTool, 1216 with at least one entry" and "968 non-empty cross-order blocks".

#### 5. Gates and CI

- All of these ran on rustup 1.90.0 with `~/.cargo/bin` first in PATH (`rustc 1.90.0`, `clippy 0.1.90`):
  - `just lint` (fmt included);
  - `lint-no-allow`, `forbid-unsafe`, `deny`, `deny-fuzz`;
  - `cargo fmt --check` in `fuzz/`;
  - `lint-fuzz`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 45 suites, 0 failed, 0 SKIP lines, with `placed_cross_order_block_reads_as_source_in_exiftool`, `cross_order_sweep_matches_byte_order_table` and the new value-comparison test all passing;
  - `mutation-oracle`, `validate`, `cost-audit`.
- Every one exits 0.
- Clippy (`--all-targets -D warnings` and the no-allow set) is clean on rustup stable 1.100.1.
- `just fuzz-smoke exif_block` ran for 60 s with no crash: 34,393 runs.
- `fuzz/Cargo.lock` was restored and the working tree is clean.
- PR #73's CI at `49fe3c8`: all 27 checks pass, including `test (with pinned ExifTool, oracle REQUIRED)`.

#### Reflection (round 2)

1. **Unclear?** — No. The brief named every probe to re-run, and my scripts from round 1 were reusable as they were.
2. **Missing constraint or decision?** — No.
3. **Differently?** — I would add the decoder-side mutant (M8) and the rule-revert mutant (M9) in round 1 as well. They show whether the self-check is independent of the converter better than reading the code does.
