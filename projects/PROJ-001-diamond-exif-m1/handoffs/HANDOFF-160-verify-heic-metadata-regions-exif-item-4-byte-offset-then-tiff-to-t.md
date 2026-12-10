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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 205644             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 13
  branch: chore/spec-061-heic-metadata-regions
  pr: https://github.com/jysf/diamond-exif/pull/106
  completed_at: 2026-12-09         # YYYY-MM-DD
  notes: "tokens_total, estimated_usd and duration_minutes are null on purpose: the orchestrator records them from the harness (not estimated by the agent). Verdict at d5a5959e: punch list of three items, all in the reads-less direction. tokens_total 205,644 and duration_minutes 13 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 59 tool uses, duration_ms 731,044, 12.2 minutes rounded up)."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-09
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

- **Branch / PR:** `chore/spec-061-heic-metadata-regions`, https://github.com/jysf/diamond-exif/pull/106
- **Completed at:** 2026-12-09
- **All acceptance criteria met?** AC1 to AC12 pass as written. Three rules read **less** than ExifTool 13.55 on shapes ExifTool reads (check 2), so the verdict is a punch list.
- **For `verify`:** ⚠ PUNCH LIST, at `d5a5959e` (the tip of PR #106 when this verify ran).

Scratch work was in `/private/tmp/claude-501/spec061-verify/`: a clean clone (`repo/`), a mutant clone (`mut/`), each with its own `CARGO_TARGET_DIR`; an independent Python builder (`builder/heicb.py`, `builder/shapes.py`, `builder/shapes2.py`, `builder/stress.py`, which share no code with `tests/support/`); and a probe crate (`probe/`) that prints `read_with` and `read` for a file. Every ExifTool call ran as `perl -e 'alarm 20; exec @ARGV' -- exiftool -a -G1 -s -IFD0:Artist -XMP-dc:Creator -ICC_Profile:ProfileDescription [-ICC_Profile2:ProfileDescription] -GPSLatitude -Warning <file>`, version 13.55, with no `-m`. Every call exited 0.

### Punch list

**PL-1 (M): XMP in an `infe` of version 0 or 1 is not read. ExifTool reads it.**
- **Where:** `src/heic/metadata.rs:368-375`. The XMP test requires `item_type() == Some(*b"mime")`, and an `infe` of version 0 or 1 has no item type. DEC-026 clarification 7 says such an entry is "never Exif or XMP". HANDOFF-159 marked this choice "N (not measurable)", but it can be measured.
- **Measured:**
  - an `infe` v1 with content type `application/rdf+xml` (`n10-infe-v1-xmp`): ExifTool prints `XMP-dc:Creator Tester`. The library returns no region and no issue.
  - the same in an `infe` v0 (`n10c-infe-v0-xmp`): the same result.
  - the same in v1, split in reverse order (`n10d-infe-v1-xmp-split`): ExifTool reads the Creator. The library returns nothing.
  - **Controls:**
    - v1 with content type `application/xml` (`n10e`): neither reads it, so the byte-exact match still holds.
    - an `infe` v0 named `Exif` (`n10b`): neither reads it, so v0 and v1 are not Exif.
- **Fix:**
  - At line 372, treat an entry as XMP when `(i.item_type() == Some(*b"mime") || i.infe_version() < 2)` and the content type is exactly `application/rdf+xml`. The walker already keeps `content_type` for versions below 2 (`src/heic/walk.rs:770`).
  - Mirror this in the fuzz model (`fuzz/shared/heic_box_invariants.rs:639-642`).
  - Add v0, v1 and v1 `application/xml` shapes to the table, the record and the seeds.
  - Rewrite DEC-026 clarification 7.

**PL-2 (M): the 16-block Exif cap counts items, not blocks, so a hidden 17th Exif item is lost.**
- **Where:** `src/heic/metadata.rs:389-397`.
  - `exif_seen` goes up for every `Exif` item, including one that is not read, and `want_exif = seen < MAX_HEIC_EXIF_BLOCKS`.
  - DEC-026 says "up to `MAX_HEIC_EXIF_BLOCKS` (16) **blocks**".
  - The model copies the same rule (`fuzz/shared/heic_box_invariants.rs:646-650`).
- **Measured:**
  - 16 `Exif` items with no `iloc` entry, then item 18 holding Artist `Hidden` and GPS (`n8-16-empty-then-gps`): ExifTool reads Artist `Hidden` and GPSLatitude 48 deg 51', and warns "No Extents for Exif item [x16]". The library reads **nothing**. Its issues are 16 `NoItemExtents` and 16 `ExtraExif`, and the 17th item has nothing but its `ExtraExif`.
  - The same with 16 protected items (`n8b-16-protected-then-gps`): ExifTool reads GPS. The library reads nothing.
  - 16 items of 12 bytes of garbage, which become 16 blocks that each keep a fatal TIFF error, then GPS (`n18-16-garbage-then-gps`): ExifTool reads GPS. The library makes 16 failed blocks and no GPS.
  - 17 valid items, with GPS only in the 17th (`n6-17-exif-gps-last`): ExifTool reads GPS. The library makes 16 blocks and no GPS. This one follows the DEC's letter.
  - An item over the cap gets the same `ExtraExif` as an extra item that was read. So SPEC-063 cannot tell "present and not read" from "read".
- **Fix:**
  - Count only the blocks made, incrementing when `Pending::Exif` is pushed. Preferably count only blocks whose TIFF parsed. A fatal TIFF error is header-level and cheap, so work stays bounded. This closes n8, n8b and n18.
  - Give an item over the cap a signal of its own, a new `Error` variant or a field, so the audit can report Exif it did not read.
  - Record the remaining 17-valid-items case in DEC-026 as a recorded difference that reads less, kept for bounded work.
  - Update the model, `exif_block_cap_at_the_edge`, and add shapes for n8 and n18.

**PL-3 (S for the decision record, M if the rule changes): the join budget refuses items ExifTool reads, and DEC-026 does not list it.**
- **Where:** `src/heic/metadata.rs:567-581`. The budget is the input's length, shared by every joined item. DEC-026 ("Decision" and "Recorded differences") says each difference "reads at least as much as ExifTool". The budget is not listed.
- **Measured:**
  - One Exif item, Artist plus GPS, whose one extent is listed twice and is more than half the file (`n3d-big-exif-twice`): ExifTool reads Artist and GPS. The library gives `ItemTooLarge { needed: 6196, budget: 3377 }` and reads nothing.
  - One XMP item, its extent listed twice, more than half the file (`n3b-xmp-extent-twice`): ExifTool prints Creator twice. The library gives `ItemTooLarge { needed: 702, budget: 650 }`.
  - A decoy: a split XMP item 2 with overlapping extents, joined first, uses up the budget, and then split Exif item 3 with GPS (`n9-budget-decoy`): ExifTool reads Artist and GPS. The library joins the 20,434-byte decoy and gives item 3 `ItemTooLarge { needed: 104, budget: 26 }`.
- **Fix (jysf decides):**
  - (a) At minimum, record this in DEC-026 as a recorded difference that reads less, flagged by `ItemTooLarge`. Amend the "reads at least as much" sentences. Make SPEC-063's audit treat `ItemTooLarge` (and the over-cap signal from PL-2) as unread metadata, so the file is not clean.
  - (b) And, if wanted, reduce the exposure. One option joins Exif items before XMP items, so an XMP decoy cannot starve the Exif. Another gives each item its own budget of the input length, with a fixed multiple of the input as the total.

### Nits

- `HeicMetadata::regions` doc says "per `meta`, the XMP items in ID order, then the ICC profiles". That is right, but a reader may expect Exif and XMP interleaving to matter. It does not: regions hold no Exif. No change needed.

### Follow-up (outside SPEC-061)

- **Walker (DEC-025):** an `iloc` v1 with `index_size` 2 gives the walker's `BadIlocField` and drops the entry's extents, so the item gets `NoItemExtents` (`n1b-base-index-split`). ExifTool reads Artist from it. ISO allows only 0, 4 and 8, but this reads less. It belongs to the walker's DEC or to SPEC-062's table, not here.

### Evidence per check

1. **The code is DEC-026.** I read `src/heic/metadata.rs` line by line against every policy bullet and clarification.
   - **Item kinds:** exact `Exif`. Exact `mime` plus `application/rdf+xml`, with no folding.
   - **Duplicate `infe` and `iloc`:** a duplicate `infe` is every kind it names (`any`/`rev().find`). The location is the last `iloc` entry (`locations().iter().rev().find`, line 376).
   - **Order:** metas in file order, IDs ascending (sort and dedup, line 318), then ICC in `properties()` order.
   - **Not-read checks:** method above 1, then protection (last `infe`), then data reference, then no extents. This is clarification 1.
   - **Join:**
     - the source is the input for method 0, or `meta.idat()` for method 1;
     - a start at or past the end is skipped;
     - the end is `min(start + len, src.len())`;
     - length 0 contributes nothing;
     - end-to-end pieces are borrowed;
     - otherwise the item is split, refused by `read` as `FragmentedItem` (pieces = non-empty pieces), or by `read_with` as `ItemTooLarge` against `input.len - scratch.len`.
   - **The Exif payload rules, in order (lines 427-454):** `Exif\0\0`, then a TIFF header, then fewer than 4 bytes, then a checked `4 + o`.
   - **`ExtraExif`** comes before the item's own issues.
   - **XMP encoding:** an empty encoding is `None`, and nothing is inflated.
   - **ICC:** at least 4 bytes, `prof` or `rICC`, a non-empty body, no `ipma`.
   - **Halts:** a walker `TooManyIssues`, `TooManyBoxes` or `TooManyItems` stops recording. The extraction's own cap pushes one `TooManyIssues` and then stops recording only (`record`, lines 299-314).
   - **Panic-free:**
     - no indexing, no `unwrap` or `expect`, no unchecked arithmetic;
     - `p.len() as u64` and `self.data.len() as u64` are widening casts;
     - the module has no `#[allow]` and no `unsafe`;
     - `just lint` and `cargo clippy --lib -- -F unsafe_code` pass, and `just lint-no-allow` passes.
   - **`read_with` lifetime:** the plan writes to `&mut Vec<u8>`. Then `let joined: &'a [u8] = scratch;` turns the `&'a mut` into a shared borrow, and `finish` builds every slice from `Where` ranges. There is no self-reference and no owned buffer in the result. The only divergence from the DEC text is PL-2 (items, not blocks).
2. **Direction of each choice.**
   - **Clarification 1 (check order):** never reads less. Every branch reads nothing in both tools. I also measured `n16` (XMP open, then a protected `hvc1` `infe`) and `n17` (Exif open, then a protected `hvc1`): ExifTool reads neither, and neither do we.
   - **Clarification 2 (protection is the last `infe`'s):** agrees on Z3. `n11` (protected `mime application/xml`, then Exif open) is read by us and not by ExifTool, so we read more. `n11b` is read by neither.
   - **Clarification 3 (`ExtraExif` and the cap):** reads less, PL-2. `ExtraExif` when the first item cannot be read is a warning only, and the second item is still read (Z5 agrees).
   - **Clarification 4:** no direction.
   - **Clarification 5 (last `iloc`):** agrees (Z11, mine and the record).
   - **Clarification 6 (differences 7 and 8):** read more. Mine: Z4 (ExifTool warns "Bad IFD0 directory" on my variant and reads nothing; we read Artist), Z6 and Z8 (ExifTool nothing; we read Artist).
   - **Clarification 7:** reads less, PL-1.
   - **Clarification 8:** no direction.
   - **Clarification 9:** the halt rule does not read less, because extraction goes on. The budget reads less, PL-3.
   - **Recorded differences 1 to 6:** each reads at least as much (mine: S9, P13, S1; the record's S10, X5 to X7, L7).
   - **The handoff's four questions:**
     - (a) check order: fine;
     - (b) `ExtraExif` with an unreadable first item: fine;
     - (c) is a 17th item lost for good: **yes**, and so is one after 16 unreadable items (PL-2);
     - (d) XMP with another content type: ExifTool reads none (X2, my `t-x2`, `n10e`), so this is not a reads-less case.
3. **The table, reproduced independently.** I ran 19 table shapes from my own Python builder, across all five groups and with five Z shapes: P1, P2, P12, P13, S1, S5, S9, L1, L9, L13, X1, X2, C1, C4, Z1, Z4, Z6, Z8, Z11. On every one, ExifTool's answer matches the committed record (the Z4 variant aside, as above), and the library's matches DEC-026's outcome:
   - blocks, `joined` and `tiff_at`;
   - issues with their fields (for example P12 `ExifOffsetOutOfRange{offset:500,len:38}`, P13 `{offset:0,len:2}`, S9 an XMP region plus `ExifOffsetOutOfRange`);
   - `read` against `read_with` on L9 (0 blocks against 1 joined block).

   The real file `sips-exif-xmp.heic` reads Artist, GPS and Creator, the same as ExifTool. **New shapes, 23 of them** (the 7 the handoff suggested plus 16 more):
   - `n1` (`base_offset` 4 and `index_size` 4): both read, borrowed.
   - `n1c` (base 8, index 4, split): both read. `read_with` joins it.
   - `n2` (split, the second piece runs past EOF): both read. The walker gives `ExtentOutOfRange` and the join is cut.
   - `n3` (Exif extent listed twice, small): both read, joined into 76 bytes.
   - `n3c` (XMP listed twice, within the budget): both read.
   - `n4` (XMP, protection 0, method 1, no `idat`): neither reads. ExifTool warns "No 'idat'"; we give `ExtentOutOfRange` and `EmptyItem`.
   - `n5` (`colr prof` in a second `ipco`): both read.
   - `n7` (`MM\0*` after offset 5): both read.
   - `n12` (Exif, then `hvc1`, duplicate `infe`): we read more.
   - `n13` (`iloc` v0): both read.
   - `n14` (8-byte offset and length): both read.
   - `n15` (`length_size` 0): neither reads; we give `EmptyItem`.
   - The ones that read **less**: `n6`, `n8`, `n8b`, `n18` (PL-2), `n10`, `n10c`, `n10d` (PL-1), `n3b`, `n3d`, `n9` (PL-3), and `n1b` (the walker follow-up).
4. **The oracle is real and red.**
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1`: `committed_records_match_live` passes with ExifTool 13.55.
   - The AC5 tests run the control first, and each fails naming its check (`--nocapture`):
     - `red_j2_j3_*` prints `p1: J2 ExifTool reading … want (["Tester"],…)` and `p1: J3 agree …`;
     - `red_j3_a_creator_added_to_an_x2_row` prints `x2-upper: J3 agree … ExifTool read … creators ["Tester"]`;
     - `red_j4_a_warning_deleted` prints `p5-ii: J4 the row names the warning "Missing Exif header", which the record lacks`;
     - `red_j3_a_recorded_difference_flipped_to_agree` prints `s10-exif-first: J3 difference 1: …` and `x5: J3 difference 2: …`.
   - **Planted faults** (in `mut/`, never committed):
     - (i) the content type matched case-insensitively (`eq_ignore_ascii_case`). `heic_items_records_replay` and `heic_items_oracle_live` fail with `x2-upper: J1 our reading … creators: ["Tester"]` and `x2-upper: J3 agree …`.
     - (ii) the first `iloc` wins. Both fail with `z11-duplicate-iloc: J1 our reading: ours … ["First"], want … ["Second"]` and `J3 agree`.
5. **The fuzz model is independent.**
   - `model_items` (`fuzz/shared/heic_box_invariants.rs:605`) works over its own `MetaState` from its own `iloc`, `infe` and `iref` readers. `exif_core` is used only to observe the library and compare the two.
   - `heic_item_model_agrees_and_its_faults_are_caught` passes. It printed "compared 407 blocks and regions over 172 seeds". Its three in-file faults (dropped last piece on `item-l9-gap`, skip instead of cut on `item-l11-100-last`, first `iloc` wins on `item-z11-duplicate-iloc`) each run the control first and are each caught.
   - **Library fault** (the clamp keeps one byte past the end, `min(src.len()+1)`): the model catches it on the seeds. `heic_item_model_agrees…` fails with `cut-inside-mdat: region of meta 0 item 3 differs`, and `heic_harness_holds_on_every_seed_prefix_and_flip` fails with `extraction issues differ (join true): library ["ExifOffsetOutOfRange …"], model []`.
   - **Fuzz smoke:** `just fuzz-smoke heic_boxes` (nightly, 60 s) ran 138,241 runs with no crash.
   - **Seeds:** 172 in `fuzz/seeds/heic_boxes/`. `git diff --name-status origin/main...HEAD -- fuzz/seeds` shows only 114 `A` lines in `heic_boxes`, so the 58 old seeds are unchanged, no other seed directory changed, and nothing went into `audit`.
   - **Caveat:** the model carries the same DEC rules, so it cannot catch PL-1 to PL-3.
6. **Buffer, budget, bounds.**
   - **Budget-removal mutant** (`if false && needed > budget`): `join_budget_at_the_edge` fails with `left: [ExifOffsetOutOfRange { item_id: 2, offset: 17173264, len: 1502 }] right: [ItemTooLarge { item_id: 2, needed: 1502, budget: 1501 }]`, and the other 32 pass. This matches HANDOFF-159.
   - **Stress** (release probe, `/usr/bin/time -l`):

| shape | input | time | peak RSS | result |
|---|---|---|---|---|
| (a) one item with 65,535 extents of the whole input | 17,301,863 bytes | 0.26 s | 27.8 MB | nothing joined, scratch 0; the walker's issue cap halts it |
| (b) 16 split Exif items, about 1 MiB each | 16,778,170 bytes | under 0.01 s | 37.5 MB | 16 joined blocks with GPS; scratch 16,777,216, within the budget |
| (c) a plain 16 MiB file | 16,777,591 bytes | under 0.01 s | 18.5 MB | one borrowed block |
| (d) 65,535 one-byte extents, reversed | 590,098 bytes | under 0.01 s | 7.6 MB | one joined XMP of 65,535 bytes |

   Peak memory is about the input size plus the scratch, and the scratch never exceeds the input.
7. **Zero-copy.**
   - `blocks_and_regions_borrow_the_input_or_scratch` checks by pointer range that every slice lies in the input or the scratch.
   - `scratch_stays_empty_without_split_items` passes.
   - In my probe, every borrowed block had `tiff_at` set and scratch was 0 on every shape without a split item. L9 scratch was 38 bytes, exactly the joined item.
8. **Wiring and docs.**
   - The eight variants have the spec's fields and a `Display` each (`src/error.rs`). `ExtraExif`'s doc is container-neutral.
   - The exhaustive tables `src/jpeg/mod.rs`, `src/jpeg/metadata.rs` and `src/tiff/mod.rs` gained arms 59 to 66. `grep ExtentOutOfRange` finds no other table.
   - README and CHANGELOG are updated.
   - `fuzz/Cargo.lock` and `Cargo.toml` are unchanged against `origin/main`, and `[dependencies]` is empty.
   - The only record change is the added `tests/oracle-fixtures/exiftool-heic-items/records.txt`.
   - DEC-026 matches the code except for PL-2's "blocks", and its claim that every difference reads at least as much (PL-1 to PL-3).
9. **Gates at `d5a5959e`, in the clean clone:**
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 2,100 passed, 0 failed, 30 ignored, 0 `SKIP`.
   - `just lint`, `cargo fmt --check`, `just lint-no-allow`, `-F unsafe_code`: pass.
   - `just lint-fuzz`: pass, and `git status` is clean after it.
   - Stable clippy (0.1.100, `--all-targets -D warnings`): pass.
   - `just validate`: pass.
   - `gh pr checks 106`: every check passes except `rust / test (with pinned ExifTool, oracle REQUIRED)`, which was still pending when this verify ran.

### Cost self-report

- **Tokens (total):** null (the orchestrator records it from the harness; not estimated here)
- **Estimated USD:** null
- **Duration (minutes):** null (not estimated)
- **Source of the number:** none available to the agent; harness report via the orchestrator

### Drift and new artifacts

- **New decisions emitted:**
  - none. PL-1 to PL-3 change DEC-026's text (clarifications 3 and 7, a reads-less difference for the cap and the budget), which is jysf's decision.
- **Deviations from spec:**
  - none in the verify.
- **Follow-up work identified:**
  - PL-1 to PL-3 (this PR).
  - The walker's `index_size` 2 reads less than ExifTool (DEC-025 or SPEC-062).
  - SPEC-063 must treat `ItemTooLarge` and an over-cap Exif item as unread metadata.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocked the work. One thing was misleading: the handback marked `infe` v0 and v1 "not measurable", and that is exactly where the reads-less gap was.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Bounded-work caps (the block cap and the join budget) should be checked against the "reads at least as much" rule at design. Every one of them is a reads-less surface.

3. **If you did this task again, what would you do differently?**
   — Start with the hostile shapes aimed at the caps and budgets, and at entries the builder called "never X". They found all three items. The table rows only confirmed what the record already said.
