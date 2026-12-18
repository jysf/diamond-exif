---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-067
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: L                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: L             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: punch-list  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, punch-list]  # every verify outcome, oldest first, appended by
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
  decisions: []                    # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: []                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-062]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-020's <capability>". Optional; null is acceptable.
value_link: null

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
  tokens_estimate: 1100000
  sessions:
    - cycle: build
      handoff: HANDOFF-181
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 327490
      estimated_usd: null
      duration_minutes: 67
      recorded_at: 2026-12-17
      notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 327490, duration_ms 3960426 (66.01 min, rounded up to 67). Red 669c54c4, green e667d9d1, handback 1c049c82."
    - cycle: verify
      handoff: HANDOFF-182
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 249509
      estimated_usd: null
      duration_minutes: 29
      recorded_at: 2026-12-17
      notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 249509, duration_ms 1685071 (28.08 min, rounded up to 29). Verdict punch-list (1 M, 2 S) at 3b676fce; handback a66e5f5c."
    - cycle: build
      handoff: HANDOFF-183
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 270880
      estimated_usd: null
      duration_minutes: 50
      recorded_at: 2026-12-17
      notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 270880, duration_ms 2983307 (49.72 min, rounded up to 50). Red a56cb5b1, green bfac1c3f, handback e0342a37."
    - cycle: verify
      handoff: HANDOFF-184
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 189838
      estimated_usd: null
      duration_minutes: 28
      recorded_at: 2026-12-17
      notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 189838, duration_ms 1660964 (27.68 min, rounded up to 28). Verdict punch-list (1 S, wording) at 374442f1; handback caaaf6e8."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-17
      notes: "Main-loop, not separately metered (design and ship are counted in STAGE-020's orchestration cost at its close)."
  totals:
    tokens_total: 1037717
    estimated_usd: 0.00
    session_count: 5
shipped_at: 2026-12-17
---

# SPEC-067: HEIC metadata outside items: locate XMP and TIFFs outside items in file order, and count every other metadata box ExifTool reads (`moov`, `meco`, `moof`, `uuid`, the HEIC's own `keys`/`ilst`)

## Context

STAGE-020 (PROJ-001). Found at the SPEC-062 verify (HANDOFF-174, 2026-12-17), from measurements with ExifTool 13.55:
- ExifTool reads XMP from a top-level `uuid` box carrying the XMP UUID `BE7ACFCB-97A9-42E8-9C71-999491E3AFAC`. It does so with the box before `meta`, after it, or with no `meta` at all.
- ExifTool also reads XMP from `moov/udta/XMP_`.
- In both places that XMP can carry CreatorTool and GPS (`XMP-exif:GPSLatitude`/`GPSLongitude`), and ExifTool gives no warning.

The HEIC walker does not enter `uuid` or `moov` (DEC-025), so `heic::metadata::read_with` locates nothing there and `unread_items()` stays 0. An audit would call such a file clean.

Measured to agree, because neither tool reads them: `moov/uuid`, `moov/udta/meta/XMP_`, a top-level `udta/XMP_`, and a `meta`/`xml ` box.

jysf chose on 2026-12-17 to locate both shapes in this spec, which must ship before SPEC-063 wires HEIC into the audit. SPEC-062 pins the two shapes as a named exception, and this spec removes the pin. Scratch builders that reproduce the shapes are at `/private/tmp/claude-501/spec062-verify/vb2.py` and `vb3.py`.

## Widened at the SPEC-062 verify round 2 (2026-12-17)

HANDOFF-176 found two more places ExifTool reads, and jysf chose to widen this spec to cover them:
- **GPS** from Apple's QuickTime location atom `©xyz`, at `moov/udta/©xyz` and `moov/udta/meta/ilst/©xyz`. ExifTool fills `Composite:GPSLatitude` and `GPSLongitude` from them.
- **XMP** from `moov/trak/udta/XMP_`.

Verifier builders: `/private/tmp/claude-501/spec062-verify2/tools/vb9.py` and `vb10.py`.

This spec's design must survey every place under `moov`, and every `uuid`, from which ExifTool 13.55 reads XMP or GPS in a HEIC. It must also check other QuickTime user data that matters for privacy, such as `©mak`, `©mod` and `©day`. It should then decide what to locate and what to count.

**Note for the design:** a packet that holds only GPS reads as `XMP-exif:GPSLatitude` but leaves `Composite:GPSLatitude` empty. Test GPS-only packets directly, rather than relying on CreatorTool presence.

## Widened again at the SPEC-062 verify round 3 (2026-12-17)

HANDOFF-178 found seven more families of places outside items that ExifTool reads in a file it calls HEIC, while we count nothing:

| Family | Where | What ExifTool fills |
|---|---|---|
| a. TIFF under `moov` | Canon's `moov/uuid` `85C0B687-820F-11E0-8111-F4CE462B6A48` holding `CMT1`; `moov/udta/RMKN`; `SIGM`; `MVTG` (with an 8-byte header); `moov/trak/udta/RMKN` | all 20 Exif selectors. Beside a real Exif item, ExifTool takes the outside value for 16 selectors and keeps the item's for the four first-block-wins ones (measured at the SPEC-062 verify round 4). |
| b. Apple `mdta` key `location.ISO6709` | plain `moov/meta`, `moov/udta/meta`, `moov/trak/meta`, `moov/meco/meta`, `meco/meta`, `moof/meta`, and the HEIC's own top-level `meta` (`keys` + `ilst`) | GPS |
| c. ItemList `©xyz` | plain `moov/meta`, `moov/trak/meta`, the HEIC's own `meta` | GPS |
| d. `moov/udta/@xyz` | | only the raw string as `Composite:GPSLatitude`, no longitude (as built with a length and language header; whether a well-formed atom gives the pair is for this design) |
| e. 3GPP `moov/udta/loci` | | GPS |
| f. `moov/trak/uuid` with the SphericalVideoXML UUID | | XMP |

jysf chose (2026-12-17) that this spec covers every place under `moov`, `meco`, `moof` and `uuid`, and inside the HEIC's own `meta`, where ExifTool reads metadata in a HEIC. Canon's CMT boxes are included; the earlier Non-Goal is dropped. SPEC-062 pins one representative per family.

HANDOFF-178's "Survey for SPEC-067" lists the further privacy-relevant fields this design must decide on: QuickTime Make, Model, dates, serial numbers, and OriginalFileName/Path. Its builders are under `/private/tmp/claude-501/spec062-verify3/tools/`. The design should consider a conservative rule as well as locating each place: count a box ExifTool may read as metadata present but unread.

## Decided at design (2026-12-17)

jysf chose the **hybrid** rule:
- **Locate what fits the existing types:**
  - XMP packets outside items become XMP regions;
  - plain TIFFs outside items become Exif blocks.
- **Count every other metadata-bearing box outside items as present but unread,** with an issue naming it.
- **Decode no QuickTime atoms.** GPS strings, `keys`/`ilst` values and user-data strings are counted, not read.

The other options were count-only (about M; the audit could show no values) and locate-everything (XL; it adds a QuickTime atom decoder).

## Measured at design (ExifTool 13.55, 2026-12-17)

**Probes:**
- Scratch: `/private/tmp/claude-501/spec067d/` (`mk.py` → `out/d*`, `mk2.py` → `out2/e*`).
- These build on SPEC-062 verify round 3's builders (`/private/tmp/claude-501/spec062-verify3/tools/`: `vb.py`, `s3.py`, `s4.py`, `s6.py`) and its outputs (`p1/` to `p6/`).
- Every file is a valid HEIC: `ftyp heic`, a `meta` with one `hvc1` item, `mdat`, plus the shape. The 22 compared selectors are SPEC-062's.

| Row | Shape | ExifTool reads | Under this rule |
|---|---|---|---|
| D1a | `moov/uuid` Canon, `CMT2` only (a TIFF whose root IFD holds ExifIFD tags) | `ExifIFD:` FNumber, ISO, DateTimeOriginal | counted |
| D1b | Canon `CMT4` only (root IFD holds GPS tags) | GPS IFD; Composite GPS pair | counted |
| D1c | Canon `CMT1` (a full TIFF) + `CMT2` + `CMT4` | all 20; ExifIFD from `CMT2` and GPS from `CMT4` win over `CMT1`'s (later in the file) | `CMT1` located; the `uuid` counted (its `CMT2`/`CMT4`) |
| C1 | Canon `CMT1` in `moov/uuid`, before or after `meta` (SPEC-062 `moov-uuid-canon-cmt1`) | all 20 | located |
| C2 | the same at top level, or in `trak` (round 3 g02, g11) | nothing | not located, not counted |
| R1 | `moov/udta/RMKN`, `moov/udta/SIGM` (a plain TIFF) | all 20 | located |
| R2 | `moov/trak/udta/RMKN` | 18: no Composite GPS | located; GPS is reads-more, pinned |
| R3 | `moov/udta/MVTG` (8 bytes, then a TIFF) | the 10 IFD0 selectors | counted |
| E1–E4 | an Exif item and an outside TIFF (`CMT1` or `RMKN`) with different values; `moov` after or before `meta` | **every block in file order**, merged per selector: ImageWidth from whichever is first, Make and Software from whichever is last. An item's place is its `meta` box's, not its data's (E1's item data is in `mdat`, after `moov`). | the comparator's first/last model over `exif_blocks()` in file order |
| E5–E6 | `CMT1` and `RMKN` in one `moov`, both orders | the same model, in box order | as E1–E4 |
| X1 | XMP in a top-level `uuid` with the XMP UUID, before or after `meta`, or with no `meta` | CreatorTool, GPS | located |
| X2 | `moov/udta/XMP_`, `moov/trak/udta/XMP_` | CreatorTool, GPS | located |
| X3 | `moov/trak/uuid` with the SphericalVideoXML UUID `FFCC8263-F855-4A93-8814-587A02521FDD` | CreatorTool | located |
| X4 | an XMP item and an outside packet with different CreatorTool (D3a–D3d) | **the later in file order wins**: outside after `meta` wins, outside before `meta` loses; `uuid` then `udta/XMP_` → `udta` | regions in file order; the comparator takes the last |
| X5 | XMP in `moov/uuid` with the XMP UUID; `moov/udta/meta/ilst/XMP_`; `free`- or `skip`-wrapped boxes | nothing | `moov/uuid` and `moov/udta/meta` counted, wrapped boxes ignored |
| G1 | `©xyz` in `moov/udta` or `moov/udta/meta/ilst` | Composite GPS pair | counted |
| G2 | Apple `mdta` `location.ISO6709` keys in a plain `moov/meta`, `moov/udta/meta`, `moov/trak/meta`, `moov/meco/meta`, a top-level `meco/meta`, `moof/meta` | Composite GPS pair | counted |
| G3 | `keys` + `ilst`, or `ilst/©xyz`, inside the HEIC's own top-level `meta` | Composite GPS pair | counted (the `ilst`) |
| G4 | `moov/udta/@xyz` as raw text | GPS pair; with a length and language header, only a raw latitude | counted |
| G5 | `moov/udta/loci` | GPS pair | counted |
| Q1 | `moov/udta` `©mak`, `©mod`, `©day`, `©too`, `©swr`, 3GPP `auth`, `cprt`, plain `manu`, `modl`, `slno`, `finm`, `fsid` (round 3 a01–a03) | QuickTime Make, Model, dates, serials, OriginalFileName/Path (none of the 22) | counted |
| T1 | `mvhd` with zero create and modify times | `0000:00:00 00:00:00` | not counted |
| T2 | `mvhd` with non-zero times | `QuickTime:CreateDate`/`ModifyDate` | counted |
| T3 | an empty `moov`; `moov/trak` empty | nothing | not counted |
| T4 | a top-level `IDIT` | DateTimeOriginal (QuickTime) | counted |
| S1 | the 218 seeds and 8 `sips` files | no `moov`, `meco` or `moof`; 2 top-level `uuid`s with unknown UUIDs | unchanged |

**`-ee` timed metadata** (`moov/gps `, `udat`, `GPS `, `camm`/`gpmd` tracks) is not read without `-ee`. Under this rule the `moov` boxes that hold it are not counted: a `gps ` box is not one of the counted kinds below. It stays out of scope (Non-Goals).

## The rule

### 1. The outside walk (DEC-025 amendment)

The walker also descends, bounded by the existing caps (`MAX_HEIC_BOXES`, issue cap, depth) and recording every box as now:
- top-level `moov`, `meco` and `moof`;
- inside them, recursively by a fixed table and not by generic recursion: `trak`, `mdia`, `minf`, `meco`, `traf` (in a `moof`; added at verify round 1), `udta`, and a `meta` (plain or full: if the 4 bytes after the header are zero, they are a full-box header, otherwise the box is plain), then its `ilst`;
- inside the top-level HEIC `meta` (already entered): its `keys` and `ilst` children are recorded.

Depth stays at most 6: a table container at depth 6 is not entered and counts once as unread (decided at verify round 1). No `uuid`, `free`, `skip`, `mdat` or unknown box is entered, except as below. A malformed box in the outside walk is the walker's usual per-box issue. It never fails the parse.

### 2. Located

| Where | As | Order key |
|---|---|---|
| a top-level `uuid` with the XMP UUID | `HeicRegion::XmpBox` | box offset |
| `XMP_` in a `udta` anywhere in the outside walk | `HeicRegion::XmpBox` | box offset |
| a `uuid` with the SphericalVideoXML UUID inside a `trak` the walk enters (ExifTool reads it only in `moov/trak`; the others are reads-more, verify round 2) | `HeicRegion::XmpBox` | box offset |
| `CMT1` in a `moov/uuid` with the Canon UUID | an Exif block with `HeicSource::Box` | box offset |
| `RMKN` or `SIGM` in a `udta` anywhere in the outside walk | an Exif block with `HeicSource::Box` | box offset |

- **XMP payload:** the box payload after any UUID, as stored. It is never decoded.
- **TIFF payload:** the box payload, parsed with the tolerant TIFF parse like an item's. No `Exif\0\0` header is expected.
- **The block cap** (`MAX_HEIC_EXIF_BLOCKS` or its current name) counts item and outside blocks together. A block refused by it is counted as unread, with the same `TooManyExifBlocks` issue.

### 3. Counted

Each box below that is not located adds 1 to `unread_boxes()` and gives one non-halting issue `Error::UnreadMetadataBox { box_type, offset }`. The issue is subject to the issue cap; the count is kept outside it, like `unread_items()`.
- every child of a `udta` in the outside walk except a `meta`, which counts under the next rule (for example `©xyz`, `@xyz`, `loci`, `©mak`, `MVTG`);
- every `meta` in the outside walk, other than the HEIC's top-level `meta`s, counted once whatever it holds (its `ilst` children are not counted again);
- an `ilst` inside the HEIC's own top-level `meta`;
- a `uuid` that is a direct child of `moov` and is not located (a `uuid` under `trak`, `mdia`, `minf`, `meco`, `moof` or `traf` is neither located nor counted, except the spherical one above; ExifTool reads none of them, measured at verify round 1): Canon's whole `uuid` counts once when it holds any child other than `CMT1`, and once more if `CMT1` is absent;
- an `mvhd`, `tkhd` or `mdhd` whose creation or modification time is non-zero (version 0: 32-bit; version 1: 64-bit; too short to hold them: counted);
- a top-level `IDIT`;
- a `©`-prefixed box (first byte 0xA9, for example `©xyz`, `©mak`) at the top level or as a direct child of a table container in the outside walk other than `udta` (which the first rule covers). ExifTool prints these as raw `UserData_*` values; they fill none of the 22 selectors. Decided by jysf at verify round 1: count them.

`is_clean()` is false whenever any issue is recorded, as today. `unread_items()` keeps its meaning (items only).

### 4. API (the HEIC module is unreleased: no compatibility constraint)

- **`HeicSource`**, a new `#[non_exhaustive]` enum: `Item { meta: usize, item_id: u32 }` or `Box { offset: usize, box_type: [u8; 4] }`.
- **`HeicExifBlock::source()`** returns it. `meta()` and `item_id()` become `Option`.
- **`HeicRegion::XmpBox { offset, box_type, data }`** is added. `HeicRegion::meta()` becomes `Option<usize>`.
- **`exif_blocks()` and `regions()`** are in file order: an item at its `meta` box's offset, then item-ID order within one `meta`, as now; an outside box at its own offset. `exif()` stays the first block.
- **`HeicMetadata::unread_boxes() -> usize`** is added.

### 5. Parity (SPEC-062's records and comparator)

- `compare_heic`'s first/last model runs over `exif_blocks()` in file order, item and outside together. CreatorTool comes from the **last** XMP region in file order.
- The reads-less invariant counts `unread_items() + unread_boxes()`. Its `EXIF_UNREAD` clause does the same.
- **Every `UNCOUNTED` row that names SPEC-067 is removed.** Only SPEC-066's row stays.
- SPEC-062's outside-items pins either go away (the shape now agrees) or become counted reads-less pins, by exact selector or the existing `EXIF_UNREAD` wildcard. R2's GPS is a reads-more pin. D1c's ExifIFD and GPS values from `CMT2`/`CMT4` are value-conflict pins on a counted file.
- A counted box where ExifTool reads nothing (X5, Q1, T2, T4) is not a divergence. The comparator compares values, and the count is asserted per fixture.
- No existing ExifTool record changes. The 218 seeds and 8 `sips` files read exactly as before, with `unread_boxes() == 0`.

## Changed at verify round 1 (2026-12-17)

The independent verify (HANDOFF-182, at `3b676fce`) returned a punch list:
- **(M) `moof/traf/meta` GPS.** A plain `meta` with `keys` `location.ISO6709` and `ilst` under `moof/traf` gives ExifTool `Composite:GPSLatitude` 37.4175 and `GPSLongitude` -122.1, while we gave `unread_boxes() == 0`. §1's table had no `traf`. Fixed in the table: `traf` is entered like `minf`.
- **(S) `©` atoms outside a `udta`.** `©xyz` directly in `moov`, `trak`, `mdia`, `meco`, `moof` or at the top level, and `©mak` in `moov`, are printed by ExifTool as `UserData_xyz` / `UserData_mak`. jysf chose to count them (§3, last rule).
- **(S) Wording.** The `uuid` rule covers only a direct child of `moov`; a container at depth 6 counts once and is not entered (both builder deviations, accepted by the verifier and now written into §1 and §3); `XMP_` in a `udta` below `mdia`, `minf`, `meco`, `moof` or another `udta` is located by us while ExifTool reads nothing there (a reads-more case for DEC-026's amendment).

## Changed at verify round 2 (2026-12-17)

The independent verify (HANDOFF-184, at `374442f1`, code at `bfac1c3f`) found all three round-1 items fixed and no new reads-less gap across 367 probe files. Its one S item was wording, fixed by the architect in the ship commit with no code change:
- the spherical `uuid` is located in any `trak` the walk enters, not only `moov/trak` (§2 and DEC-026 §1 now say so; the other places are a reads-more bullet in DEC-026 §4);
- `RMKN`/`SIGM` in a deep `udta` (under `mdia`, `minf`, `meco`, `moof`, `traf`, a `moof` `trak`, or another `udta`) are located where ExifTool reads nothing, now a reads-more bullet in DEC-026 §4.
- Correction to HANDOFF-183's handback: ExifTool does not read GPS from `moof/trak/meta`; we count that `meta` anyway (safe side).

## Goal

The HEIC reader finds every place outside items where ExifTool 13.55 reads metadata in a HEIC:
- it locates the XMP and TIFF ones as regions and Exif blocks, ordered as ExifTool orders them;
- it counts the rest as present but unread.

SPEC-062's outside-items exceptions are gone, so SPEC-063 can wire HEIC into the audit with nothing silently missed.

## Non-Goals

- Decoding any QuickTime atom: GPS strings, `keys`/`ilst` values, user-data strings, dates.
- Reading a TIFF whose root IFD is the ExifIFD or GPS IFD (Canon `CMT2`/`CMT4`). They are counted.
- Timed metadata read only with `-ee` (`moov/gps `, `udat`, `GPS `, `camm`/`gpmd` streams).
- Decoding XMP.
- The audit wiring (SPEC-063), and stripping or rewriting these boxes (the writer).
- The next-IFD rule (SPEC-066) and mutated-copy red-proofs (SPEC-065).

## Inputs

- **Code:**
  - `src/heic/walk.rs`: the walker's container table, and `dispatch`/`enter_meta`;
  - `src/heic/mod.rs`: `BoxKind`, `kind_of` and the caps;
  - `src/heic/metadata.rs`: `Plan`, `Pending`, `HeicRegion`, `HeicExifBlock` and `finish`;
  - `src/error.rs`: the error enum.
- **Tests:**
  - `tests/support/oracle.rs`: `compare_heic`, `read_ours_heic`, `heic_entry_covers` and the `HEIC_*` texts;
  - `tests/support/oracle_heic.rs`: `shapes()`;
  - `tests/heic_oracle.rs`: `UNCOUNTED`, the reads-less test and the outside-items tests;
  - `tests/heic_walk.rs`, `tests/heic_metadata.rs` and `tests/support/heic_shapes.rs`;
  - `guidance/questions.yaml`: questions `heic-xmp-outside-items`, `heic-quicktime-gps-outside-items` and `heic-quicktime-exif-outside-items`.
- **Probes:** `/private/tmp/claude-501/spec067d/mk.py` and `mk2.py`, and SPEC-062 verify round 3's `tools/`. Rebuild the shapes in Rust; do not commit the scripts.

## Outputs

- **Modified:**
  - `src/heic/walk.rs` (the outside walk);
  - `src/heic/metadata.rs` (located and counted places, file order, `unread_boxes`, `HeicSource`, `HeicRegion::XmpBox`);
  - `src/heic/mod.rs` (box kinds);
  - `src/error.rs` (`UnreadMetadataBox`);
  - the HEIC tests and the oracle support named in Inputs;
  - `guidance/questions.yaml` (the three outside-items questions resolved or narrowed);
  - `fuzz/seeds/heic_boxes/` (new seeds, see AC9).
- **No new flags, no new dependency, no I/O.**

## Acceptance Criteria

- [ ] **AC1 — Outside walk.** The walker records the boxes of §1 with correct parent and depth. A malformed box inside `moov`/`udta`/`meta` gives the usual per-box issue and the rest of the file is read. A `uuid`, `free` or unknown box in the outside walk is not entered. Caps and depth hold.
- [ ] **AC2 — Located XMP.** X1, X2 and X3 give one `HeicRegion::XmpBox` each, with the packet bytes as stored, its offset and box type. X5's places give none.
- [ ] **AC3 — Located TIFFs.** C1 and R1 give one Exif block each, with `HeicSource::Box`. R2 gives one. C2 gives none. A block cap reached by items plus outside boxes counts the refused one in `unread_items()` and gives `TooManyExifBlocks`.
- [ ] **AC4 — File order.** E1–E6 and X4: `exif_blocks()` and `regions()` are in file order, as defined in §4. The comparator's per-selector first/last model then agrees with ExifTool on all 20 selectors and on CreatorTool.
- [ ] **AC5 — Counted.** Each counted shape of the table (D1a, D1b, D1c, R3, X5, G1–G5, Q1, T2, T4) has the exact `unread_boxes()` this spec's §3 gives, and one `UnreadMetadataBox` issue per counted box, naming its type and offset. T1, T3, C2 and S1 have `unread_boxes() == 0`. `is_clean()` is false on every counted file.
- [ ] **AC6 — Parity.**
  - `UNCOUNTED` holds only SPEC-066's row.
  - The reads-less invariant (`unread_items() + unread_boxes()`) holds for every pinned HEIC divergence.
  - Each SPEC-062 outside-items fixture now agrees, or is pinned as described in §5.
  - The new shapes (D1a–D1c, E1–E6, X4, X5, R2, R3, T1–T4, Q1, and G4 in both forms) are recorded and compared live and on replay.
  - The perturb red-proof covers the new pins.
- [ ] **AC7 — Nothing else moved.**
  - No existing ExifTool record changes.
  - The 218 seeds and 8 `sips` files compare exactly as before.
  - `just oracle-record` run twice gives no diff.
  - Non-HEIC tests are unchanged.
- [ ] **AC8 — API.** `HeicSource`, `source()`, `Option` from `meta()`/`item_id()`, `HeicRegion::XmpBox` and `unread_boxes()` exist as in §4, with rustdoc. `exif()` is still the first block in file order.
- [ ] **AC9 — Fuzz.**
  - `fuzz/seeds/heic_boxes/` gains one seed per new family (TIFF outside items, XMP outside items, counted `udta`, `keys`/`ilst`, dated `mvhd`). Existing seeds are not changed.
  - The 60 s `heic_boxes` smoke is clean.
- [ ] **AC10 — DECs.** The DEC-025 and DEC-026 amendments of this spec are written in the design commit as proposed, and accepted on merge.

## Failing Tests

Written red in build before the code. The names are binding; the builder may add more.

- **`tests/heic_walk.rs`**
  - `the_outside_walk_records_moov_meco_moof_and_their_metadata_children`: AC1, with parent and depth.
  - `a_malformed_box_in_the_outside_walk_is_an_issue_and_the_file_is_read`: AC1.
  - `uuid_free_and_unknown_boxes_in_the_outside_walk_are_not_entered`: AC1.
- **`tests/heic_metadata.rs`**
  - `xmp_outside_items_is_located_as_an_xmp_box_region`: AC2.
  - `tiffs_outside_items_are_located_as_exif_blocks_with_a_box_source`: AC3.
  - `the_block_cap_counts_item_and_outside_blocks_together`: AC3.
  - `exif_blocks_and_regions_are_in_file_order`: AC4.
  - `metadata_boxes_outside_items_are_counted_with_an_issue_each`: AC5, a table of every counted shape with its exact count.
  - `zero_dates_empty_moov_and_unread_places_are_not_counted`: AC5 (T1, T3, C2).
- **`tests/heic_oracle.rs`**
  - `uncounted_holds_only_the_spec_066_row`: AC6.
  - `every_divergence_where_exiftool_reads_more_is_counted_in_unread_items`: keeps its name; AC6, counting both.
  - `outside_items_shapes_agree_or_are_pinned_and_counted`: AC6.
  - `exiftool_merges_item_and_outside_exif_blocks_in_file_order`: AC4 (E1–E6) against the records.
  - `the_last_xmp_in_file_order_gives_creator_tool`: AC4 (X4).
  - `seeds_and_sips_files_have_no_unread_boxes`: AC7.

## Notes for the Implementer

- **Show each red failure** before its green: `test-before-implementation` and `oracle-must-be-shown-red`.
- **Bounded work:** the outside walk is one more frame type on the existing explicit stack, not recursion. Every new path must keep the walker's caps and its no-panic, `forbid(unsafe)` guarantees.
- **Order by offset:** an item's order key is its `meta` box's offset. Sort item and outside blocks by key, keeping item-ID order within one `meta`.
- **The probes are authority for shapes, the ExifTool records for values.** If a shape measures differently from this spec's table, the record wins: report it in the handback.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — <answer>

2. **Does any template, constraint, or decision need updating?**
   — <answer — if yes but not done this session, record it in
   `/guidance/signals.yaml`: `type: lesson` (with its N-count) for a recurring
   coding pattern, `type: process-debt` for tooling/process friction. A close
   then forces the decision. See `docs/signals.md`.>

3. **Is there a follow-up spec I should write now before I forget?**
   — <answer>

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — <one word>
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)*

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — <answer | none>

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Draw the outside walk's container table from a sweep of placements, not from the families already found. Design measured each family's own path well (the D/C/R/E/X/G/Q/T/S table held), but the table listed the containers those families sat in. Verify round 1 swept about 20 container paths and found `moof/traf/meta` GPS, missing only because `traf` was not in the table, and `©` atoms directly in containers. Verify round 2 swept 367 files (31 placements × 12 payloads) and found no reads-less gap. Its one punch item was wording for two reads-more places (the spherical `uuid` in any `trak`; `RMKN`/`SIGM` in a deep `udta`). I fixed that in the ship commit rather than run a third verify. Designed L with an estimate of 1,100,000 tokens; it took 1,037,717 over 4 metered sessions (2 builds, 2 verifies), 0.94 of the estimate: L.

2. **Does any template, constraint, or decision need updating?**
   — These are accepted on merge: DEC-025's amendment (the outside walk: `moov`/`meco`/`moof`, the fixed table with `traf` in a `moof`, depth 6 with a container at the limit counted once) and DEC-026's amendment (located or counted, file order, the reads-more list). `heic-xmp-outside-items` is answered; the GPS and Exif outside-items questions are narrowed to what remains counted, not decoded.

   For the STAGE-020 close's signals walk: "survey where the oracle reads" (SPEC-062, N=1) recurs here as "sweep placements, not families": N=2. Builder deviations were all accepted with live evidence, and a record that differs from the design table wins (three cases), as the handoff said.

3. **Is there a follow-up spec to write now?**
   — No new one. SPEC-063 (audit wiring) can now use `unread_items()` and `unread_boxes()` together; SPEC-065 and SPEC-066 follow as planned.
