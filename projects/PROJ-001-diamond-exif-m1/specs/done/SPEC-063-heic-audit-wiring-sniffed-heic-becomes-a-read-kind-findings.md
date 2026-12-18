---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-063
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: L                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: L             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, approved]  # every verify outcome, oldest first, appended by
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
depends_on: [SPEC-067]                     # e.g. [SPEC-002]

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
  tokens_estimate: 900000
  sessions:
    - cycle: build
      handoff: HANDOFF-187
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 167748
      estimated_usd: null
      duration_minutes: 71
      recorded_at: 2026-12-17
      notes: "Orchestrator recorded tokens_total 167,748 and duration 71 min (4,250,677 ms rounded up) from the final task-notification usage. Two deviations: AC8 unread-box-only is unreadable not issues; AC1-AC7 tests live in tests/audit_heic.rs"
    - cycle: verify
      handoff: HANDOFF-188
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 218382
      estimated_usd: null
      duration_minutes: 30
      recorded_at: 2026-12-18
      notes: "Verified at 538e71ee. Orchestrator recorded tokens_total 218,382 and duration 30 min (1,742,485 ms rounded up) from the final task-notification usage. Punch list: 3 S."
    - cycle: build
      handoff: HANDOFF-189
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 161203
      estimated_usd: null
      duration_minutes: 21
      recorded_at: 2026-12-18
      notes: "Orchestrator recorded tokens_total 161,203 and duration 21 min (1,231,580 ms rounded up) from the final task-notification usage. P1 red is a text check on the model arm; heic-xmp-cut-to-40 and heic-xmp-garbage reasons worded from live ExifTool (Empty XMP)."
    - cycle: verify
      handoff: HANDOFF-190
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 147831
      estimated_usd: null
      duration_minutes: 23
      recorded_at: 2026-12-18
      notes: "Approved at 0e8021d9. Orchestrator recorded tokens_total 147,831 and duration 23 min (1,326,497 ms rounded up) from the final task-notification usage."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-18
      notes: "Main-loop, not separately metered (design and ship are counted in STAGE-020's orchestration cost at its close)."
  totals:
    tokens_total: 695164
    estimated_usd: 0.00
    session_count: 5
shipped_at: 2026-12-18
---

# SPEC-063: HEIC audit wiring: `Sniffed::Heic` becomes a read kind; findings, inventory, preview and writer refusal naming M1's read-only rule; renderers, CLI, fuzz seeds, README

## Context

STAGE-020 (PROJ-001). The HEIC reader exists and is oracle-checked: the box walk (SPEC-060, DEC-025), metadata regions (SPEC-061, DEC-026), `iloc` sizes (SPEC-064), read parity (SPEC-062), metadata outside the items (SPEC-067) and the mutated-copy red-proofs (SPEC-065). But `audit()` still returns `ContainerKind::Unsupported(Sniffed::Heic)`, the CLI reports a HEIC as `unsupported`, and `strip()` refuses it as an unknown kind. This spec wires HEIC into the audit the way SPEC-032 (DEC-020) wired PNG and WebP. It carries the SPEC-061 ship rule: an unread item (`unread_items() > 0`), an unread box outside the items (`unread_boxes() > 0`) or a walker halt counts as metadata present but unread, so the audit never calls such a file clean.

## Decided at design (2026-12-17)

- **A split Exif item is joined (jysf: "Join, no value").** The audit reads with `read_with` and a scratch buffer local to `audit()`. A block whose TIFF is in the input (`HeicExifBlock::tiff_at()` is `Some`) is re-parsed from the input slice, so its items borrow the input as every other format's do. A joined block (`tiff_at()` is `None`) is parsed from the scratch buffer and inventoried with every tag and its category but **no value** (`Item::value()` is `None`), so a GPS tag in a split item is still a GPS finding. The same rule applies to a region (XMP) whose bytes were joined.
- **A counted box is categorised by its type (jysf: "By box type").** Each `UnreadMetadataBox { box_type, offset }` becomes a `RegionKind::Carrier` item (the box payload as its value) whose category comes from a data table keyed by box type (below). A type not in the table is `OtherSegment`. Every counted box also adds one failed block, as a WebP carrier does (DEC-020 clause 5), so the file is never clean. This departs from the WebP precedent (`gps0`, `IDIT` are `OtherSegment` there) for HEIC only.
- **Unread items and halts.** `unread_items()` adds that many failed blocks. A walker halt (`TooManyBoxes`, `TooManyItems`) adds one. A HEIC that `read_with` rejects is `unreadable(ContainerKind::Heic)`.
- **Read-only in M1.** `strip()` of a HEIC returns `StripError::Unsupported { kind: ContainerKind::Heic }` for every policy. `preview()` keeps every finding, `removed == 0`, `reliable()` false, `strippable()` false.
- **Origin.** `segment` is the index into `Heic::boxes()` of the item's `meta` box (an item) or of the box itself (a block or region outside the items, a counted box). `block` is the index into `exif_blocks()`. `after_scan` is always `false` for HEIC: items have no scan order (documented on `Origin`).
- **The DEC.** A DEC-020 amendment (proposed, accepted on merge) records HEIC's kind, regions, the box-type table, the failed-block rule and the read-only refusal.

## Measured at design (ExifTool 13.55, 2026-12-17, on `9ca3534c`)

`exiftool -a -G1 -s` on the committed HEIC fixtures (dumped to `/private/tmp/claude-501/spec063d/fx/`):

| Box (fixture) | ExifTool prints | Category |
|---|---|---|
| `©xyz` in a `udta`, `meta/ilst` or directly in a container (`heic-moov-xyz`, `heic-moov-meta-ilst-xyz`) | `UserData:GPSCoordinates` / `ItemList:GPSCoordinates` / `QuickTime:UserData_xyz`, Composite GPS | `Gps` |
| `@xyz` (`heic-moov-udta-at-xyz`) | `UserData:GPSCoordinates`, `Composite:GPSLatitude` | `Gps` |
| `loci` (`heic-moov-udta-loci`) | `UserData:LocationInformation`, Composite GPS | `Gps` |
| `©mak`, `©mod`, `manu`, `modl` (`heic-moov-udta-strings`, `heic-moov-mak`) | `UserData:Make`, `Model` (`manu`/`modl` too), `QuickTime:UserData_mak` | `CameraModel` |
| `slno` | `UserData:SerialNumber` | `DeviceId` |
| `©day` | `UserData:ContentCreateDate` | `Timestamps` |
| `mvhd`, `tkhd`, `mdhd` with non-zero times (`heic-moov-mvhd-dated`) | `QuickTime:CreateDate`, `ModifyDate` | `Timestamps` |
| `IDIT` (`heic-toplevel-idit`) | `QuickTime:DateTimeOriginal` | `Timestamps` |
| `©too`, `©swr` | `UserData:Encoder`, `SoftwareVersion` | `Software` |
| `auth` | `UserData:Author` | `Authorship` |
| `cprt` | `UserData:Copyright` | `Rights` |
| `finm`, `fsid` | `UserData:OriginalFileName`, `OriginalFilePath` | `FreeText` |
| `meta`, `ilst`, `keys`, `uuid`, `MVTG`, any other | (depends on contents: GPS keys, a TIFF, Canon `CMT2`–`CMT4`) | `OtherSegment` |

The table is data (an array of `([u8; 4], Category)` rows in `category.rs`, like `TEXT_KEYWORDS`), tested row by row, with the unknown-type default tested too. A `meta`/`ilst`/`keys` that holds a location (`heic-meta-keys-location-iso6709`, `heic-moov-udta-meta-ilst-gps-coordinates`, `heic-moof-traf-meta-keys-location`) is `OtherSegment` and a failed block: ExifTool prints GPS that the audit does not name. That is the recorded divergence class below, never silent.

## Goal

`exif-audit` audits HEIC: every Exif block (item or outside, joined or not) inventoried with its findings, XMP and ICC regions located, every counted box an item and a finding under its box type's category, a file with anything unread never clean, the writer refusing HEIC as read-only, and renderers, CLI gate, fuzz seeds and README updated.

## Non-Goals

- Strip or sanitise HEIC (read-only in M1).
- Decoding QuickTime atoms, XMP or ICC; C2PA detection in HEIC.
- Tag-level inventory parity against ExifTool for HEIC (a follow-up if wanted; the inventory oracle has its own corpus and group map).
- A new `Category` or `Disposition` variant; a new CLI flag; a release.
- The next-IFD rule (SPEC-066).

## Inputs

- DEC-020 (the PNG/WebP wiring; this spec amends it), DEC-025, DEC-026, DEC-008, DEC-010.
- `src/audit/{mod,category,preview,sniff}.rs` (`audit_webp` is the model: one `Builder`, `push`, `finish`); `src/heic/{metadata,mod}.rs` (`read_with`, `HeicExifBlock::{tiff, tiff_at, source, container}`, `HeicRegion`, `unread_items`, `unread_boxes`, `heic_issues`, `Error::UnreadMetadataBox`).
- `src/report/{mod,text,json,csv}.rs`, `src/report/render_tests.rs`, `src/bin/exif-audit/read.rs`, `src/write/mod.rs` (`strip`).
- `tests/audit_png_webp_oracle.rs` (the category-presence replay to copy), `tests/support/oracle_heic.rs` (`fixtures()`), the committed `heic-*.txt` records, `KNOWN_DIVERGENCES` in `tests/support/oracle.rs`.

## Outputs

- **`src/audit/`:** `ContainerKind::Heic` (`strippable()` false); `audit_heic` beside `audit_webp`; `Builder::add_container` gains a value-less mode for joined blocks; `HEIC_BOX_CATEGORIES` table and `heic_box_category(box_type) -> Category` in `category.rs`; docs (module doc, `Origin::after_scan`, `Health::jpeg_issues` covers HEIC's container layer).
- **`src/write/mod.rs`:** `strip` refuses `ContainerKind::Heic`.
- **`src/report/*`, `src/bin/exif-audit/read.rs`:** the read gate takes `Heic`; `container_name` gives `heic` for the read kind; text, JSON and CSV treat HEIC as PNG/WebP do for "not strippable"; `Unsupported` remains for GIF, BigTIFF, empty and unknown.
- **Fuzz:** HEIC seeds added to `audit` and `audit_render` (copied from `fuzz/seeds/heic_boxes` by the existing seed script), `tests/fuzz_layout.rs` pins updated.
- **Tests:** unit tests in `src/audit` (per shape below), `src/write`, `src/report`, CLI integration; a new `tests/audit_heic_oracle.rs` (category presence, below).
- **Docs:** README (lines 22–23 and 121: HEIC is no longer `unsupported`; the audit's HEIC behaviour in one bullet; the verification line names the HEIC category-presence check), `guidance/questions.yaml` only if a new divergence id is needed, the DEC-020 amendment. No CHANGELOG entry (`[Unreleased]` stays empty, `tests/release_layout.rs`).

## Acceptance Criteria

- [ ] **AC1 Kind.** `audit()` returns `ContainerKind::Heic` for a sniffed HEIC; every other sniffed kind is unchanged; a HEIC `read_with` rejects is `unreadable(Heic)`, never clean.
- [ ] **AC2 Blocks.** Every parsed Exif block is inventoried with its block index and box index; two blocks give two sets of items; an outside block (`CMT1`, `RMKN`) is inventoried like an item's; no merge.
- [ ] **AC3 Joined blocks.** A split Exif item (`heic-exif-split-two-extents`) gives the same tags and categories as the unsplit `heic-exif-basic`, a GPS finding included, and every one of its items has `value() == None`; an unsplit block's items borrow the input (`value()` is a slice of `data`).
- [ ] **AC4 Regions.** XMP items and `XmpBox` regions are `RegionKind::Xmp` / `Category::Xmp`; ICC is `Icc`; a length-0 region has an item and no finding.
- [ ] **AC5 Counted boxes.** Each `UnreadMetadataBox` is one `Carrier` item and one finding whose category is `heic_box_category(box_type)`; the table matches the "Measured at design" rows (one test per row, plus the default); `heic-moov-udta-strings` gives exactly its 12 findings with the measured categories; `heic-moov-udta-loci` has a `Gps` finding.
- [ ] **AC6 Never clean when anything is unread.** `failed_blocks` = `unread_items()` + `unread_boxes()` + (1 if the walk halted) + Exif blocks whose TIFF did not parse; `clean` is false whenever that is non-zero. Tested on a counted box, a capped 17th Exif item (`heic-exif-17-items-gps-last`: not clean, preview unreliable), a walker halt, and a clean `heic-exif-basic` (clean when nothing is unread and there are no issues).
- [ ] **AC7 Read-only.** `strip()` of a HEIC returns `StripError::Unsupported { kind: ContainerKind::Heic }` for every `StripPolicy`, no bytes; `preview()` keeps every finding with `strippable()` false; JPEG, TIFF, PNG and WebP previews unchanged.
- [ ] **AC8 CLI and renderers.** A HEIC with GPS exits with the findings code; `heic-exif-basic` without GPS is reported by its findings, not `unsupported`; a HEIC with only an unread box is `unreadable` (exit 3), as a PNG or WebP with only a carrier is, since a counted box is a failed block (AC6); GIF is still `unsupported`; text, JSON and CSV golden/shape tests cover the HEIC kind; no new flag.
- [ ] **AC9 Category presence.** `tests/audit_heic_oracle.rs`: for every HEIC fixture with a committed record, the audit has a GPS / Xmp / Icc finding iff ExifTool printed the GPS / XMP / ICC selector, except a pinned list where ExifTool reads more and the audit is **not clean** (the `meta`/`ilst`/`keys` location shapes, Canon `CMT2`/`CMT4` and the like); each pin names its fixture and selector, and an extra or missing pin fails the test. A second pinned list (`LOCATES_MORE`) names each input where the audit has the finding and ExifTool prints no selector (a raw `©xyz` outside any selector, unparsed XMP, an unvalidated ICC profile, the Exif shapes already in `KNOWN_DIVERGENCES`), with the same exactness. Every pre-existing HEIC divergence where we read more stays consistent. A perturbed record makes the replay name the fixture (shown red). The live variant is gated like its siblings (skips loudly without ExifTool).
- [ ] **AC10 No panic.** `audit` and `audit_render` fuzz 60 s clean with the HEIC seeds.
- [ ] **AC11 Gates.** `just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, stable clippy, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (0 `SKIP`), `just mutation-oracle`, `just oracle-record` idempotent (no record changes), `just fuzz-smoke audit`, `just fuzz-smoke audit_render`, `just validate`, `just cost-audit`.

## Failing Tests

- **`src/audit` tests** (a `heic_tests.rs` beside the module if `mod.rs` grows too long): `audit_of_a_heic_is_the_heic_kind`; `an_unreadable_heic_is_never_clean`; `every_heic_exif_block_is_inventoried_without_merge`; `a_joined_exif_block_has_its_tags_and_no_values`; `an_unsplit_block_borrows_the_input`; `heic_xmp_and_icc_are_regions`; `a_counted_box_is_a_carrier_under_its_box_type_category`; `the_user_data_strings_give_twelve_findings`; `anything_unread_makes_a_heic_not_clean`; `a_clean_heic_is_clean`.
- **`src/audit/category.rs`:** `heic_box_categories_row_by_row` and `an_unknown_box_type_is_other_segment`.
- **`src/audit/preview.rs`:** `a_heic_preview_keeps_everything_and_is_not_strippable`; the other formats' preview tests unchanged.
- **`src/write` tests:** `strip_refuses_heic_for_every_policy`.
- **`src/report` and CLI tests:** the HEIC kind in the three renderers; the exit-code cases of AC8.
- **`tests/audit_heic_oracle.rs`:** `category_presence_replay_on_heic_fixtures`, `a_perturbed_record_names_the_fixture`, `category_presence_live_on_heic_fixtures`, `the_reads_more_pins_are_exact`.
- **`tests/fuzz_layout.rs`:** seed pins.

## Notes for the Implementer

- **Two commits so a stop is clean.** Part A: `src/audit`, `src/write` and their unit tests. Part B: report, CLI, fuzz seeds, the oracle test, README, DEC amendment text (the architect may write the DEC text; the builder checks it against the code). Commit after A; if the budget is near, hand back after A.
- Mirror `audit_webp`: one `Builder`. `indexing_slicing` and the five-lint deny set apply in `src/`; take the input slice for a block with `data.get(at..at + len)`.
- Lifetimes: `HeicMetadata<'a>` borrows both the input and the scratch buffer with one lifetime, so do not keep anything from it in the `FileAudit`. Re-parse an input block from `data` (by `tiff_at()` and `tiff().len()`), and use the scratch parse only to classify a joined block's tags.
- Walk `exif_blocks()`, never rely on `exif()` (first block only).
- The counted box's value is its payload slice in the input (for an excerpt under DEC-010); find it by `offset` in `heic.boxes()`.
- Measure with `perl -e 'alarm 30; exec @ARGV' -- exiftool -a -G1 -s` (never `-m`, never read ExifTool's source). No ExifTool record changes in this spec.
- Budget: SPEC-032 (two formats) took 1,226,324 tokens over four sessions. Expect two builder agents (A then B) rather than one long run.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Name a fuzz model's independence as an acceptance criterion, not only a habit. The build's `audit_render` model took the HEIC region items from the audit under test (round 1, P1), which the PNG/WebP precedent never did; the handoff said "fuzz seeds" and the models' independence went unstated. Also write the oracle test's two directions (reads more, locates more) into AC9 at design: the builder needed a second pinned list the spec had not foreseen.

2. **Does any template, constraint, or decision need updating?**
   — The DEC-020 HEIC amendment got two wording fixes at ship (clause 6: an Exif item also takes its `meta` box; earlier, the builder's `uuid`-payload and length-0 wording). No template change. Signal for the STAGE-020 close: "a fuzz model must derive from the reader, never from the code under test" (N=1, lesson), and the existing "builder-decided gaps need an oracle check" gains an instance (the `LOCATES_MORE` list, re-derived by the verifier from a live run, N=3).

3. **Is there a follow-up spec I should write now before I forget?**
   — No fuzz model checks a counted box's payload bytes, only its length and order (round 2, N3); the renderer shows no region value, so this is a model gap, not a user-visible one. Small, recorded for the STAGE-020 close rather than a spec now. HEIC tag-level inventory parity stays a Non-Goal.

4. **Where was the worst defect caught?**
   — verify

5. **What can a user do now that they couldn't before?**
   — Before, `exif-audit` called every HEIC `unsupported`; now it reports a HEIC's GPS, camera, timestamp, XMP and ICC findings (the 113 committed HEIC fixtures and 225 seeds match ExifTool's category presence except 10 pinned files that are never reported clean), and refuses to strip it as read-only.

## Changed at verify round 1

- AC8 said a HEIC with only an unread box is `issues`; it is `unreadable` (exit 3), as for a PNG or WebP carrier, since a counted box is a failed block. Reworded at ship.
- AC9 allowed only the reads-more direction; the oracle test also pins 19 inputs where the audit locates metadata ExifTool prints no selector for (`LOCATES_MORE`). Reworded at ship.
- The `audit_render` fuzz model now derives HEIC region items from the reader, not the audit (fix round 1); three oracle pin reasons corrected against live ExifTool.
