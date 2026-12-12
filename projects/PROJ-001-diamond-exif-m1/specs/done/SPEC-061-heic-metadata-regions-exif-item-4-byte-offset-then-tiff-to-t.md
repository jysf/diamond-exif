---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-061
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: L                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: XL            # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, punch-list, punch-list, approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-020
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-026, DEC-025, DEC-002, DEC-006, DEC-018, DEC-019]
  constraints: [test-before-implementation, panic-free-library, fuzz-target-per-surface, forbid-unsafe-code, oracle-must-be-shown-red, exiftool-never-linked, no-io-in-library, no-new-top-level-deps-without-decision]
  related_specs: [SPEC-030, SPEC-059, SPEC-060, SPEC-062, SPEC-063]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-060]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-020's <capability>". Optional; null is acceptable.
value_link: "exif-core reads a HEIC file's Exif, XMP and ICC by DEC-026, split items included, the read side HEIC parity and the audit stand on (STAGE-020 success criterion 1)."

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 1000000          # L: item resolution, a join with a caller buffer, an oracle judge with records, fuzz model; SPEC-060 (M) took 875,650, SPEC-059 (oracle judge) 1,069,627
  sessions:
    - cycle: build
      handoff: HANDOFF-159
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 262931
      estimated_usd: null
      duration_minutes: 42
      recorded_at: 2026-12-09
      notes: "tokens_total is null on purpose: the orchestrator records it from the harness (not estimated by the agent). tokens_total 262,931 and duration_minutes 42 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 176 tool uses, duration_ms 2,513,879, 41.9 minutes rounded up)."
    - cycle: verify
      handoff: HANDOFF-160
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 205644
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2026-12-09
      notes: "tokens_total, estimated_usd and duration_minutes are null on purpose: the orchestrator records them from the harness (not estimated by the agent). Verdict at d5a5959e: punch list of three items, all in the reads-less direction. tokens_total 205,644 and duration_minutes 13 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 59 tool uses, duration_ms 731,044, 12.2 minutes rounded up)."
    - cycle: build
      handoff: HANDOFF-161
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 293259
      estimated_usd: null
      duration_minutes: 30
      recorded_at: 2026-12-09
      notes: "tokens_total, estimated_usd and duration_minutes are null on purpose: the orchestrator records them from the harness (not estimated by the agent). tokens_total 293,259 and duration_minutes 30 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 87 tool uses, duration_ms 1,766,474, 29.4 minutes rounded up)."
    - cycle: verify
      handoff: HANDOFF-162
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 199122
      estimated_usd: null
      duration_minutes: 19
      recorded_at: 2026-12-10
      notes: "tokens_total, estimated_usd and duration_minutes are null on purpose: the orchestrator records them from the harness (not estimated by the agent). Verdict at 86188ecc: punch list PV2-1 (M, unbounded failed TIFF parses), PV2-2 (M, issue cap swallows the reads-less flag), PV2-3 (S, quadratic item resolution, pre-existing). tokens_total 199,122 and duration_minutes 19 recorded by the orchestrator from the final harness task-notification <usage> (subagent_tokens, 57 tool uses, duration_ms 1,114,463, 18.6 minutes rounded up; it superseded an interim 190,446)."
    - cycle: build
      handoff: HANDOFF-163
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 257744
      estimated_usd: null
      duration_minutes: 52
      recorded_at: 2026-12-11
      notes: "Fix round 2 cost from the harness agent result (final task notification): 257,744 subagent tokens, 3,088,637 ms (52 min, rounded up); it supersedes interim notifications of 255,578 to 257,020 while its background work finished. estimated_usd left null."
    - cycle: verify
      handoff: HANDOFF-164
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 208563
      estimated_usd: null
      duration_minutes: 23
      recorded_at: 2026-12-11
      notes: "Verify round 3 cost from the harness agent result (final task notification): 208,563 subagent tokens, 89 tool uses, 1,362,047 ms (23 min, rounded up); it supersedes interim notifications of 185,704 to 191,177. estimated_usd left null."
    - cycle: build
      handoff: HANDOFF-165
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 138995
      estimated_usd: null
      duration_minutes: 29
      recorded_at: 2026-12-11
      notes: "Fix round 3 cost from the harness agent result (final task notification): 138,995 subagent tokens, 50 tool uses, 1,725,521 ms (29 min, rounded up). estimated_usd left null."
    - cycle: verify
      handoff: HANDOFF-166
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 146290
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2026-12-11
      notes: "Verify round 4 approved at 74893f43. Cost from the harness agent result (final task notification): 146,290 subagent tokens, 52 tool uses, 742,135 ms (13 min, rounded up); it supersedes an interim 136,016. estimated_usd left null."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-11
      notes: "Main-loop, not separately metered (design and ship are counted in STAGE-020's orchestration cost at its close)."
  totals:
    tokens_total: 1712548
    estimated_usd: 0.00
    session_count: 9
shipped_at: 2026-12-11
---

# SPEC-061: HEIC metadata regions: `Exif` item (4-byte offset, then TIFF) to the TIFF engine, `mime` XMP, ICC `colr`; several Exif items; items in `idat` (construction method 1); refusal of construction method 2

## Context

STAGE-020's second HEIC spec. SPEC-060 built the walker. It records each top-level `meta`'s items, locations, references, `idat` and `ipco` children, but it reads no item data.

This spec turns that walk into the metadata the rest of the chain reads: Exif blocks for the TIFF engine, and located XMP and ICC regions. That feeds SPEC-062 (read parity) and SPEC-063 (audit wiring). It is shaped like SPEC-030 (WebP regions, `src/webp/metadata.rs`). The contract is the proposed **DEC-026** (`decisions/DEC-026-heic-item-resolution-metadata-regions-and-split-items.md`), written in this design commit. DEC-025 is accepted in the same commit: jysf merged PR #105 on 2026-12-09.

**jysf's choice (design, 2026-12-09):** an item whose extents are not end to end (a **split item**) is joined into a buffer the caller owns. `read_with(data, &mut scratch)` reads it; `read(data)` reports it and does not.

### Measured at design (2026-12-09, `7babced`, ExifTool 13.55, macOS 26.6.2)

97 code-built files from a scratch Python builder:
- `ftyp` `heic`;
- `meta`: `hdlr` `pict`, `pitm` 1, `iinf` v0 with `infe` v2, `iloc` v1 (offset and length size 4, base 0), `iref` `cdsc` to 1, `iprp`/`ipco` (`colr`s, then `ispe`) with `ipma`, and `idat` when used;
- `mdat`.

Item 1 is a fake `hvc1` (20 bytes). The test payloads are:
- **TIFF:** a little-endian TIFF with one IFD0 entry, Artist `Tester`;
- **XMP:** a packet with dc:creator `Tester`;
- **ICC:** the 164-byte profile of `oracle_png::icc_profile()`, description `abcd`.

Every file exited 0 with `exiftool -a -G1 -s -Artist -XMP-dc:Creator -ICC_Profile:ProfileDescription -Warning`.

In the table:
- **"read"** means the value printed.
- **"—"** means nothing was printed and there was no warning.
- **Issue** is DEC-026's `Error` variant.
- **⚑** marks a recorded difference (DEC-026, list of six).

| id | shape | ExifTool 13.55 | DEC-026 outcome |
|---|---|---|---|
| **Exif payload** | | | |
| P1 | offset 0, then TIFF | read | block, parsed |
| P2 | offset 6, `Exif\0\0`, TIFF (Apple form) | read | block, parsed |
| P3 | offset 3, `abc`, TIFF | read | block, parsed |
| P4 | offset 0, big-endian TIFF | read | block, parsed |
| P5 | no offset field: TIFF at byte 0, `II` and `MM` | read, "Missing Exif header" | block, parsed; `MissingExifOffset` |
| P6 | no offset field: `Exif\0\0`, then TIFF | read, "Missing Exif header size" | block, parsed; `MissingExifOffset` |
| P7 | offset 0, then `Exif\0\0` and TIFF | — | block, TIFF error kept |
| P8 | offset 0 or 2, then 26 bytes of garbage | — | block, TIFF error kept |
| P9 | `4 + offset` equals the item length (empty TIFF) | — | block, TIFF error kept |
| P10 | offset 4, then TIFF (lands inside it) | — | block, TIFF error kept |
| P11 | item of 4, 5 or 8 bytes (`00000000 II*\0`) | — | block, TIFF error kept |
| P12 | `4 + offset` one past the item; offset 500; offset 0xFFFFFFF0 | "Invalid EXIF header" | no block; `ExifOffsetOutOfRange` |
| P13 | item of 2 bytes | "Invalid XMP" | no block; `ExifOffsetOutOfRange` ⚑4 |
| **Item selection** | | | |
| S1 | two Exif items, IDs 2 (`First`) and 4 (`Second`) | both read; default shows `Second` | two blocks, ID order; `ExtraExif` on the second ⚑5 |
| S2 | IDs 5 (`First`) then 4 (`Second`) in `iinf` | both, ID order (4, 5); "Item info entries are out of order"; default `First` | two blocks, ID order (4, 5); `ExtraExif` |
| S3 | no `iref`; `cdsc` to a non-primary item; the Exif item is `pitm` | read | block, parsed |
| S4 | `infe` hidden flag (flags 1) | read | block, parsed |
| S5 | protection index 1 (Exif; XMP) | "Can't currently decode protected … metadata" | none; `ProtectedItem` |
| S6 | item type `exif` (lower case) | — | none, no issue |
| S7 | Exif item with no `iloc` entry; entry with 0 extents; XMP with no entry | "No Extents for … item" | none; `NoItemExtents` |
| S8 | `iloc` entry with no `infe` | — | none, no issue |
| S9 | two `infe` for ID 2, `Exif` and `mime` `application/rdf+xml` (both orders), bytes are XMP | XMP read | XMP region; no block, `ExifOffsetOutOfRange` (tried as Exif) ⚑1 |
| S10 | the same, bytes are TIFF | "[minor] Empty XMP" | XMP region; Exif block, parsed ⚑1 |
| S11 | Exif in a second top-level `meta` (and in both) | read (both; default shows the second) | block(s) |
| **Location and join** | | | |
| L1 | Exif in `idat` (method 1); XMP in `idat` | read | block / region, borrowed from `idat` |
| L2 | method 1, two extents end to end in `idat` | read | borrowed |
| L3 | method 1, length 50 past the `idat` end | read | cut at the `idat` end |
| L4 | method 1, start past the `idat` end | "Invalid EXIF header" | none; `EmptyItem` |
| L5 | method 1 and no `idat` | "No 'idat' for Exif object with construction method 1" | none; `EmptyItem` (the walker gave `ExtentOutOfRange`) |
| L6 | construction method 2 (Exif; XMP) | "Can't currently extract … with construction method 2" | none; `UnsupportedItemLocation` |
| L7 | data reference index 1 (Exif; XMP) | — | none; `UnsupportedItemLocation` ⚑3 |
| L8 | two extents end to end (split at 10 and 12); three extents end to end | read | borrowed, one slice |
| L9 | two extents, 12-byte gap between; two extents in reverse file order | read | split: `read_with` block, parsed; `read` `FragmentedItem` ⚑6 |
| L10 | XMP in two extents with a 6-byte gap | read | split, as L9 |
| L11 | length past EOF by 1, 100, 1,000, 100,000, item last in file and not last | read | cut at EOF, parsed |
| L12 | start past EOF | — | none; `EmptyItem` |
| L13 | length 0 (Exif; XMP) | — | none; `EmptyItem` |
| L14 | file cut 20 bytes into the Exif item | "Bad IFD0 directory", "Truncated 'mdat'" | block, TIFF issue or error |
| **XMP** | | | |
| X1 | `mime`, `application/rdf+xml` | read | region |
| X2 | content type `APPLICATION/RDF+XML`, `application/rdf+xml; charset=utf-8`, a trailing space, `application/xml`, `text/xml`, empty | — | none, no issue |
| X3 | item type `XMP `; `mime` `application/exif` holding TIFF | — | none, no issue |
| X4 | two XMP items | both read; default shows the later | two regions, ID order |
| X5 | encoding `deflate`, a real zlib stream | read (inflated) | region, encoding `deflate`, not inflated ⚑2 |
| X6 | encoding `deflate`, raw deflate or plain XMP | "Error inflating XMP metadata" | region, encoding `deflate` ⚑2 |
| X7 | encoding `gzip`; encoding `x` | "Can't currently decode gzip encoded …" | region, with that encoding ⚑2 |
| X8 | encoding present but empty | read | region, no encoding |
| **ICC** | | | |
| C1 | `colr` `prof`; `colr` `rICC` | read | region |
| C2 | two `colr` profiles (`prof`+`prof`, `rICC`+`prof`) | both (`ICC_Profile`, `ICC_Profile2`); default shows the later | two regions, box order |
| C3 | `nclx` then `prof`; `nclx` only | the profile; nothing | one region; none |
| C4 | `colr` `prof` with an empty body; `colr` of 2 bytes | — | none, no issue |
| C5 | `prof` body of 20 junk bytes; a profile with 12 trailing bytes | "Bad length ICC_Profile" (the second also read) | region (whole body) |
| C6 | a profile in a second `meta` with no `ipma` (and also in the first) | read (both) | region(s) |

**Added at the verify (round 1, 2026-12-09), measured by the verifier with ExifTool 13.55.** Each row reads less than ExifTool under the build, and the fix round settles it as below (jysf chose the PL-2 and PL-3 rules):

| id | shape | ExifTool 13.55 | DEC-026 outcome |
|---|---|---|---|
| V1 | XMP in `infe` v1, v0, and v1 split in reverse order, content type `application/rdf+xml` (verify `n10`, `n10c`, `n10d`) | read | region (`joined` for the split one) |
| V2 | `infe` v1 with `application/xml`; v0 named `Exif` (`n10e`, `n10b`) | — | none, no issue |
| V3 | 16 Exif items with no location, or protected, then a 17th with GPS (`n8`, `n8b`) | 17th read | 17th read: block, parsed |
| V4 | 16 junk Exif items (TIFF error), then a 17th with GPS (`n18`) | 17th read | 16 blocks with TIFF errors, 17th read |
| V5 | 17 valid Exif items, GPS in the last (`n6`) | all read | 16 blocks; 17th `TooManyExifBlocks` ⚑9 |
| V6 | a split XMP decoy that uses up the budget, then a split Exif item with GPS (`n9`) | GPS read | Exif joined first: read; the XMP decoy gets `ItemTooLarge` ⚑10 |
| V7 | one Exif item (GPS) or XMP item whose extent is listed twice, over half the file (`n3d`, `n3b`) | read | `ItemTooLarge` ⚑10 |
| V8 | 600 Exif items with no `iloc` entry, then 16 valid ones, then one with GPS (verify round 2, `h7-issue-cap`) | all 16 Artists, `Hidden` and the GPS ("No Extents for Exif item [x600]") | 16 blocks, no GPS; the issue list is full (ends in `TooManyIssues`, no `TooManyExifBlocks`); `unread_items()` is 1 ⚑9 |

**The two real files** (`tests/fixtures/heic/`):
- `sips-exif-xmp.heic` reads Artist `Tester`, GPSLatitude 48.85 and XMP-dc Creator `Tester`. It has no ICC (its `colr` is `nclx`).
- `sips-bare.heic` reads none of them.

The scratch builder and probes are design-time only. The build rebuilds the shapes in Rust and pins ExifTool's answers in a record (see Outputs).

## Goal

Read a HEIC file's metadata by DEC-026, so that on every measured shape the library reads what ExifTool reads. That covers each Exif item's TIFF through the unchanged tolerant TIFF engine, each XMP item and each ICC `colr` profile as located regions, and split items through a caller-owned buffer. The one exception is a recorded difference, and each recorded difference reads at least as much.

## Inputs

- **The contract:** `decisions/DEC-026-*.md`. Follow it exactly; any disagreement is a question in `guidance/questions.yaml`, not a change. **Where DEC-026 is silent, do not decide alone:** write the case into the handback's "decided where the DEC is silent" list, with the shape. If you can, also measure it with ExifTool (run it, never read its source, never `-m`) and add it to the oracle fixtures. This is the SPEC-060 lesson: 2 of 9 builder-decided gaps read less than ExifTool.
- **The walker:** `src/heic/mod.rs` (`Heic`, `Meta`, `ItemInfo`, `ItemLocation`, `Extent::absolute`, `entry_offset`, `idat()`, `properties()`) and `decisions/DEC-025-*.md` (clarifications 5 and 10).
- **The pattern to mirror:** `src/webp/metadata.rs` (`read`, `Extract::record`, `WebpExifBlock`, `WebpRegion`, `AnyWebpIssue`, halts) and `src/png/metadata.rs` (`compressed`: located, never inflated).
- **The oracle pattern:** `tests/c2pa_oracle.rs`, `tests/support/c2pa_shapes.rs` and `tests/oracle-fixtures/exiftool-c2pa/records.txt`:
  - replay by default;
  - live with ExifTool, with a loud `SKIP` without it;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1` makes a skip a failure;
  - recording through `examples/oracle_record.rs` (`just oracle-record`);
  - `red_*` tests that edit the record in memory.
- **Shapes:** `tests/support/heic_shapes.rs` (SPEC-060's builder). Extend it, or add `tests/support/heic_item_shapes.rs` on top of it.
- **Fuzz:** `fuzz/fuzz_targets/heic_boxes.rs`, `fuzz/shared/heic_box_invariants.rs`, `examples/fuzz_seeds.rs` and `tests/fuzz_layout.rs` (the seed-count and name pins).
- **The `Error` index tables:** every new variant goes into each exhaustive table that lists `Error` variants. `rtk proxy grep -rn "ExtentOutOfRange" --exclude-dir=target .` finds them. This was SPEC-060's process debt.

## Outputs

| what | where |
|---|---|
| module | `src/heic/metadata.rs` (and more files if the builder wants), `pub mod metadata;` in `src/heic/mod.rs`, crate docs |
| entry points | `heic::metadata::read(data: &'a [u8]) -> Result<HeicMetadata<'a>, Error>` and `read_with(data: &'a [u8], scratch: &'a mut Vec<u8>) -> Result<HeicMetadata<'a>, Error>`. Both are `Err` exactly when `Heic::parse` is. `read_with` clears `scratch` first. |
| `HeicMetadata<'a>` | `heic() -> &Heic<'a>`, `exif_blocks() -> &[HeicExifBlock<'a>]`, `exif() -> Option<&Container<'a>>` (the first block whose TIFF parsed), `regions() -> &[HeicRegion<'a>]`, `heic_issues() -> &[HeicIssue]` (the walker's, then the extraction's), `issues()` (an `AnyHeicIssue` iterator: HEIC layer, then each block's TIFF issues), `is_clean()` (no HEIC issue, and every block parsed and clean) |
| `HeicExifBlock<'a>` | `meta() -> usize` (index into `metas()`), `item_id() -> u32`, `tiff() -> &'a [u8]`, `tiff_at() -> Option<usize>` (an input offset when `tiff` is a subslice of the input, `None` when joined), `joined() -> bool`, `container() -> Result<&Container<'a>, &Error>` |
| `HeicRegion<'a>` | `#[non_exhaustive]` enum. `Xmp { meta, item_id, data: &'a [u8], encoding: Option<&'a [u8]>, joined: bool }`. `Icc { meta, offset /* input offset of the colr box */, colour_type: [u8; 4], data: &'a [u8] }`. Accessors `meta()` and `data()`. |
| constants | `MAX_HEIC_EXIF_BLOCKS = 16` |
| `Error` | `NoItemExtents { item_id }`, `ProtectedItem { item_id, protection_index }`, `UnsupportedItemLocation { item_id, construction_method, data_reference_index }`, `EmptyItem { item_id }`, `FragmentedItem { item_id, pieces }`, `ItemTooLarge { item_id, needed, budget }`, `MissingExifOffset { item_id }`, `ExifOffsetOutOfRange { item_id, offset, len }`; `ExtraExif { at }` reused (make its doc container-neutral). Each has `Display`, and an entry in every exhaustive `Error` table. Issue offsets as DEC-026 says. |
| shapes | one Rust builder function per table row id (a row with several shapes is a table of shapes), plus the two real files |
| oracle | `tests/heic_items_oracle.rs`; `tests/support/heic_item_judge.rs` (or similar); `tests/oracle-fixtures/exiftool-heic-items/records.txt`, recorded by `just oracle-record`. The selectors are `-a -G1 -s -IFD0:Artist -XMP-dc:Creator -ICC_Profile:ProfileDescription -ICC_Profile2:ProfileDescription -Warning` (add `-GPSLatitude` for the real file). |
| tests | `tests/heic_metadata.rs` (see Failing Tests) |
| fuzz | `heic_boxes` also runs `metadata::read` and `read_with`. Its shared invariants gain an **independent** join model: its own extent clamp and join over its own `iloc` reader from SPEC-060, not a call into `src/heic`. It also compares `iref` reference counts with the walker (SPEC-060's reflection). New seeds come from the new shapes in `fuzz/seeds/heic_boxes/`, pinned in `tests/fuzz_layout.rs`. |
| docs | README: the HEIC line says Exif, XMP and ICC are read, and the audit follows. CHANGELOG `[Unreleased] → Added`. |

**No new dependency.** `[dependencies]` stays empty; nothing is inflated. Not wired into `audit` (SPEC-063). **Do not** copy seeds into `fuzz/seeds/audit`: that corpus is pinned by the inventory and budget records.

## Acceptance Criteria

- [ ] **AC1. Fatal.** `read` and `read_with` are `Err` exactly when `Heic::parse` is, with the same error. A test runs all three over every shape.
- [ ] **AC2. The real files.** `sips-exif-xmp.heic` under both entry points:
  - one block, borrowed (`tiff_at` is `Some`), parsed;
  - IFD0 Artist `Tester`, and the GPS latitude 48° 51′ (48.85);
  - one XMP region containing `Tester`, with no encoding;
  - no ICC region;
  - `is_clean()`.

  `sips-bare.heic` has no block and no region, and is clean.
- [ ] **AC3. Every row of the measured table** has a shape and a test. The test asserts DEC-026's outcome under `read_with`, and under `read` too where they differ (L9, L10):
  - the blocks: count, item IDs, `joined`, parsed or the TIFF error, Artist;
  - the regions: kind, item ID or box offset, the data bytes, encoding;
  - each issue, with its variant, fields and offset.

  A row with several shapes is a table test.
- [ ] **AC4. The oracle**, with the replay and live split of `c2pa_oracle.rs`. For every fixture (each table shape and the two real files), the judge checks against a hand-typed expectation table:
  - **J1, our reading:** which of Exif Artist, XMP Creator and ICC description (first and second) the library reads under `read_with`, and their values.
  - **J2, ExifTool's reading,** from the record.
  - **J3, agreement:** J1 equals J2 on every fixture, except the rows of DEC-026's recorded differences. Each difference row names its number (1 to 6) and must differ in the stated direction: we read at least what ExifTool reads.
  - **J4, warnings:** each ExifTool warning in the record maps to the DEC-026 issue the table names, or to "none" for the warning-only differences (3, 4, 5, the S9 Exif attempt, and ExifTool's "out of order").
  - **Records:** the committed record equals a live recording (`committed_records_match_live`), and the replay passes with no ExifTool.
- [ ] **AC5. Red-proofs for the oracle,** in-file, control first. Each edit of the committed record's text in memory makes the judge fail naming its check:
  - drop an Artist from a read row (J2 or J3);
  - add a Creator to an X2 row (J3);
  - delete a warning (J4);
  - flip a recorded difference to agree (J3: a difference row must differ).
- [ ] **AC6. Zero-copy and buffer.**
  - Every block's `tiff` and every region's `data`, `encoding` and ICC body is a subslice of the input or of `scratch` (a pointer-range test). It is of the input whenever `joined` is false.
  - `read_with` on an input with no split item leaves `scratch` empty.
  - On L9, `scratch` holds exactly the joined bytes.
- [ ] **AC7. Budget.** A split item whose join would pass the input length gets `ItemTooLarge` and is not read. One whose join is exactly the remaining budget is read. Shapes:
  - one extent listed many times;
  - two split items that together pass the budget, where the first is read and the second refused.
- [ ] **AC8. Caps and halts.**
  - Exactly `MAX_HEIC_EXIF_BLOCKS` Exif items give that many blocks; one more gives `ExtraExif` and no block.
  - **On a walk halted by `TooManyIssues`** (and by `TooManyItems`), blocks and regions are still extracted, and no extraction issue is recorded after the halt.
  - **The combined issue list** never passes `MAX_HEIC_ISSUES + 1`. A shape with more extraction issues than the room left ends with one `TooManyIssues`.
- [ ] **AC9. Panic-free and linear.**
  - Every prefix and every single-byte corruption of each shape and of both real files is panic-free under both entry points.
  - A guard test of 65,536 one-byte extents of one split item, and one of 16 Exif items each split in 4,096 pieces, each run in under 1 s in release.
- [ ] **AC10. Fuzz.**
  - `heic_boxes` builds on nightly.
  - The shared invariants run under `cargo test` on stable over every seed, with new seeds for the new shapes, names pinned.
  - Committed seeds equal the builders, and pre-existing seeds are byte-identical.
  - The independent join model agrees with `read_with` on every seed: every block's and XMP region's bytes, and the ICC bodies. The model's `iref` counts agree with the walker's.
- [ ] **AC11. Red-proofs for the fuzz model,** in-file, control first:
  - a join that drops the last piece is caught;
  - a clamp that keeps one byte past the end is caught;
  - a later-wins rule flipped to first-wins is caught.

  Removing the budget check in a scratch copy fails AC7; that one goes in the handback, not committed.
- [ ] **AC12. Gates.**
  - `just lint`, `just lint-fuzz`, stable clippy, `cargo fmt --check`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (0 `SKIP`);
  - `just validate`;
  - a 60 s smoke of `heic_boxes`.

  `forbid(unsafe_code)` and the five-lint deny set are unchanged, with no `#[allow]`. No pre-existing record or seed changes. `fuzz/Cargo.lock` is unchanged; if it changes, that is a deviation to stop and report.

## Failing Tests

Written first, from these descriptions, at red with `read` and `read_with` stubbed to return the walk with no blocks, no regions and no extraction issues.

- **`tests/heic_metadata.rs`:**
  - `entry_points_fail_exactly_when_the_walk_does`;
  - `real_sips_file_reads_exif_gps_and_xmp`, `bare_sips_file_reads_nothing`;
  - one test per table group, table-driven over the row ids: `exif_payload_rows_p1_to_p13`, `item_selection_rows_s1_to_s11`, `location_and_join_rows_l1_to_l14`, `xmp_rows_x1_to_x8`, `icc_rows_c1_to_c6`;
  - `read_refuses_split_items_read_with_joins_them`;
  - `blocks_and_regions_borrow_the_input_or_scratch`, `scratch_stays_empty_without_split_items`;
  - `join_budget_at_the_edge`, `exif_block_cap_at_the_edge`, `halted_walk_extracts_without_issues`, `combined_issue_cap`;
  - `every_prefix_and_every_byte_flip_is_panic_free`, `linear_time_guard`.
- **`tests/heic_items_oracle.rs`:**
  - `heic_items_records_replay`, `heic_items_oracle_live`, `committed_records_match_live`;
  - the four `red_*` tests of AC5.
- **`tests/fuzz_layout.rs`** (extend): the new seed names and count, and the join model over every seed.
- **Fuzz model red-proofs:** AC11.

Record each failing test with its printed line at red.

## Non-Goals

- Inflating XMP (`deflate`) or decoding anything (DEC-018).
- Validating ICC profiles.
- Read parity on real-world fixtures, replay-and-perturb and mutated-copy red-proofs (SPEC-062).
- Audit wiring, `Sniffed::Heic` becoming readable, CLI and reports (SPEC-063).
- C2PA or JUMBF in HEIC (a `uuid` box or a `jumb` item). If the builder meets one, it is a question for SPEC-063, not a region here.
- Thumbnails, `dimg` grids, `auxC`, depth maps, `uri ` items, other `mime` types, `ipma` association.
- Any HEIC write or strip (M2).

## Notes for the Implementer

- **One join function, two modes.** Resolve every item to a list of pieces first. Then, in `read_with`, append the split items to `scratch`, turn `&'a mut Vec<u8>` into `&'a [u8]`, and build the blocks and regions from piece ranges. That is safe Rust, with no `unsafe` and no self-reference. `read` runs the same resolution with no buffer.
- **Order matters for the oracle:** metas in file order; within a `meta`, item IDs ascending; then ICC in box order. Blocks and regions are reported in that order.
- **Primary Exif** is the first parsed block (as PNG and WebP). ExifTool's default output shows the later block on a shared tag. That is SPEC-062's concern, so do not change `exif()` for it.
- **`tiff_at`** for a method-1 item is the input offset inside `idat` (the `idat` payload is a subslice of the input).
- **Every extraction issue** goes through one `record` function that checks the halt and the combined cap (the WebP `Extract::record` shape).
- **The table is the specification.** If a test and DEC-026 disagree, stop and ask; do not change the rule.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Design anything that must never be hidden as its own count from the start, not as an entry in a capped issue list. Then re-run the bounds stress after every fix that changes what a cap counts. Each of the last three verify rounds found the same kind of defect: a fix closed one gap and opened another next to it.
   - Round 1 changed the block cap to count parsed blocks, and that made failed TIFF parses unbounded.
   - The reads-less flag sat in the capped issue list, so 600 junk items could hide it (round 2).
   - The `unread_items()` count first covered `read_with` only, leaving `read` (round 3).

   The 97 shapes measured at design all held. Every defect came from cases the DEC did not name, as in SPEC-060.

2. **Does any template, constraint, or decision need updating?**
   — DEC-026 is proposed and accepted when this PR merges, with ten build clarifications and the verify-round amendments (differences 9 and 10, bounds, `unread_items()`). For the STAGE-020 close's signals walk:
   - **"Builder-decided gaps in a DEC need an oracle check" reaches N=2** (SPEC-060, SPEC-061). Round 1 reworded the build's clarifications after three of them read less than ExifTool.
   - **"A rule that stops on a condition needs a test with a valid element after it" reaches N=3** (SPEC-059, SPEC-060, SPEC-061). V8 and PV3-1 are both a full issue list hiding a later item.
   - **New candidate, N=1:** a fix that changes what a cap counts needs its bound re-stressed (PV2-1).
   - **Process debt:**
     - `handback-sync` exits 1 while a newer handoff has no cost yet, even when it synced the earlier one.
     - Plain `cargo test` stops at the first failing binary and hid changed expectations; the builder used `--no-fail-fast`.
     - Carried from SPEC-060: the `lossy-ok` marker and the `Error` index tables.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec; the follow-ups go to the framed ones.
   - **SPEC-062:**
     - Compare recorded differences 7 to 10 in its comparator.
     - The TIFF engine refuses an IFD0 with no next-IFD pointer, which ExifTool reads. This is existing behaviour that verify round 3 found.
     - The `index_size` 2 follow-up, already in its backlog line.
   - **SPEC-063:** treat `unread_items()` > 0, and a walker halt (`TooManyBoxes`/`TooManyItems`), as metadata present but unread.

4. **Where was the worst defect caught?**
   — verify

5. **What can a user do now that they couldn't before?**
   — `exif-core` users can read a HEIC file's Exif, XMP and ICC regions through `exif_core::heic::metadata::read`/`read_with`, including split and `idat` items. Before, they could only walk its boxes. Each item `read_with` does not read counts in `unread_items()`. The oracle judge holds against ExifTool 13.55 on 125 recorded shapes.
