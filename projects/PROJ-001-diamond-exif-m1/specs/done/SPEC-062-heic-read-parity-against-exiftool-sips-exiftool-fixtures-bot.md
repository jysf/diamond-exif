---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-062
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: L                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: XL            # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: punch-list  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, punch-list, punch-list, punch-list]  # every verify outcome, oldest first, appended by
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
  decisions: [DEC-025, DEC-026]
  constraints: [test-before-implementation, oracle-must-be-shown-red, exiftool-never-linked, panic-free-library, forbid-unsafe-code, no-io-in-library, no-new-top-level-deps-without-decision]
  related_specs: [SPEC-034, SPEC-061, SPEC-064, SPEC-065, SPEC-066]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-064]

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
  tokens_estimate: 800000          # L: SPEC-034 (WebP parity, L) took 694,985; HEIC specs ran one size over (SPEC-060 M→L, SPEC-061 L→XL, SPEC-064 S→L); the shapes reuse SPEC-034's apparatus
  sessions:
    - cycle: build
      handoff: HANDOFF-173
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 370515
      estimated_usd: null
      duration_minutes: 49
      recorded_at: 2026-12-16
      notes: "Build cost from the harness agent result (final task notification): 370,515 subagent tokens, 87 tool uses, 2,889,285 ms (49 min, rounded up). estimated_usd left null."
    - cycle: verify
      handoff: HANDOFF-174
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 264371
      estimated_usd: null
      duration_minutes: 45
      recorded_at: 2026-12-17
      notes: "Verify cost from the harness agent result (final task notification): 264,371 subagent tokens, 96 tool uses, 2,690,930 ms (45 min, rounded up). Punch list: 1 L (XMP in a top-level uuid box and moov/udta/XMP_ read by ExifTool, uncounted), 3 S. estimated_usd left null."
    - cycle: build
      handoff: HANDOFF-175
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 252301
      estimated_usd: null
      duration_minutes: 51
      recorded_at: 2026-12-17
      notes: "Fix round 1 cost from the harness agent result (final task notification): 252,301 subagent tokens, 77 tool uses, 3,029,694 ms (51 min, rounded up). estimated_usd left null."
    - cycle: verify
      handoff: HANDOFF-176
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 229758
      estimated_usd: null
      duration_minutes: 19
      recorded_at: 2026-12-17
      notes: "Verify round 2 cost from the harness agent result (final task notification): 229,758 subagent tokens, 84 tool uses, 1,103,830 ms (19 min, rounded up). Punch list: 1 L (QuickTime GPS atoms in moov read by ExifTool, uncounted), 3 S. estimated_usd left null."
    - cycle: build
      handoff: HANDOFF-177
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 160287
      estimated_usd: null
      duration_minutes: 34
      recorded_at: 2026-12-17
      notes: "Fix round 2 cost from the harness agent result (final task notification): 160,287 subagent tokens, 51 tool uses, 2,034,914 ms (34 min, rounded up). estimated_usd left null."
    - cycle: verify
      handoff: HANDOFF-178
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 211118
      estimated_usd: null
      duration_minutes: 29
      recorded_at: 2026-12-17
      notes: "Verify round 3 cost from the harness agent result (final task notification): 211,118 subagent tokens, 85 tool uses, 1,696,525 ms (29 min, rounded up). Punch list: 1 L (seven more families outside items read by ExifTool, uncounted), 2 S. estimated_usd left null."
    - cycle: build
      handoff: HANDOFF-179
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 181281
      estimated_usd: null
      duration_minutes: 29
      recorded_at: 2026-12-17
      notes: "Fix round 3 cost from the harness agent result (final task notification): 181,281 subagent tokens, 54 tool uses, 1,690,455 ms (29 min, rounded up). The builder reported a non-empty src/fuzz diff against origin/main; the orchestrator re-checked after git fetch and both the tip and merge-base diffs are empty (stale ref). estimated_usd left null."
    - cycle: verify
      handoff: HANDOFF-180
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 156787
      estimated_usd: null
      duration_minutes: 16
      recorded_at: 2026-12-17
      notes: "Verify round 4 cost from the harness agent result (final task notification): 156,787 subagent tokens, 56 tool uses, 920,502 ms (16 min, rounded up). Punch list: 3 S, wording only; the architect fixed them in the ship commit (DEC-026, SPEC-067 frame, two test-file comments) and checked them with cargo fmt --check, just lint and the heic_oracle tests. estimated_usd left null."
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
    tokens_total: 1826418
    estimated_usd: 0.00
    session_count: 9
shipped_at: 2026-12-17
---

# SPEC-062: HEIC read parity against ExifTool: sips + ExifTool fixtures (both byte orders, GPS, XMP), code-built ICC, records, comparator rows, divergences, live and replay comparison, replay-and-perturb red-proof (applies the SPEC-031/034 apparatus; the mutated-copy red-proofs are SPEC-065)

## Context

STAGE-020 (PROJ-001). SPEC-060 walks HEIC boxes (DEC-025), and SPEC-061 extracts its Exif, XMP and ICC (DEC-026), so `exif_core::heic::metadata::read_with` now reads HEIC.

What is checked against ExifTool so far is only the item shapes. SPEC-061's judge compares Artist, creator and ICC presence over crafted rows (`tests/heic_items_oracle.rs`, `records.txt`), and SPEC-064 fixed the `iloc` field sizes. No HEIC file is compared on the full selector set the other formats use, and none from a real encoder.

jysf split the work at the 2026-12-16 design:
- this spec keeps fixtures, records, comparator, divergences, live and replay comparison, and the replay-and-perturb red-proof;
- the mutated-copy red-proofs are SPEC-065;
- SPEC-064 (shipped, PR #107) fixed the `iloc` field sizes first, so this spec records the fixed walker.

SPEC-061's ship asked that DEC-026's recorded differences be compared here. Difference 11 was withdrawn by SPEC-064, so these are differences 1 to 10.

## Goal

Show that ExifTool 13.55 agrees with `heic::metadata::read_with` on real encoder files, on hand-built HEIC fixtures, and on every committed `heic_boxes` seed:
- **Real encoder files** are `sips` + ExifTool, in both byte orders and tiled.
- **Fixtures and real files** are compared on the same 20 Exif selectors as JPEG, PNG and WebP, plus XMP and ICC presence.
- **Seeds** are compared on the 20 Exif selectors only, as for PNG and WebP.

Every measured difference is a pinned `KNOWN_DIVERGENCES` entry with a `guidance/questions.yaml` id. Every difference where ExifTool reads more is one that `unread_items()` counts, except a named TIFF-engine gap that SPEC-066 closes.

## Measured at design (ExifTool 13.55; `-T -n -s3`, and `-a -G1 -s -n` for warnings; `sips`, macOS 26.6.2)

Scratch builders: `/private/tmp/claude-501/spec062d/` (`mk2.py`–`mk6.py` on top of `../spec062/hb.py`, probe `probe/`). They are not committed; this section is the evidence.

| # | Shape | ExifTool 13.55 | `read_with` (today) |
|---|---|---|---|
| R1 | `sips` HEIC + ExifTool writes all 20 selectors + `xmp:CreatorTool`, `-ExifByteOrder=II` (`sips-full-ii.heic`) | all 20 + CreatorTool | the same 20 entries, one block, an XMP region, no issue |
| R2 | the same with `MM` (`sips-full-mm.heic`) | all 20 + CreatorTool | the same |
| R3 | every selector rewritten to other values, GPS N/E (`sips-other-ii.heic`) | all 20 | the same |
| R4 | a 1100×64 image, which `sips` tiles (primary item 4 is a `grid` over three `hvc1`), + all 20 (`sips-grid-full.heic`) | all 20 + CreatorTool | the same (MM) |
| R5 | XMP only (`sips-xmp-only.heic`) | CreatorTool only | an XMP region, no block |
| R6 | `-EXIF:all=` on R1 (`sips-exif-removed.heic`) | CreatorTool only, silent | an XMP region, `EmptyItem` |
| M1 | two `Exif` items, A (id 2) then B (id 3), every selector different | **per selector**: the FIRST item wins `ImageWidth`, `ImageHeight`, `Orientation`, `XResolution`; the LAST wins the other 16. This is exactly WebP's model (`oracle::WEBP_FIRST_BLOCK_WINS`). With `-a`, both values print. | `exif_blocks()` = [A, B] |
| M2 | the same, B then A | mirrored | [B, A] |
| M3 | A listed first with id 3, B second with id 2 | item-ID order: B is first, A last; warning "Item info entries are out of order" | [B, A] (ID order); no such issue (`ExtraExif` only) |
| H1 | `Exif` item header: offset 6, then `Exif\0\0` (the camera layout; ExifTool writes it too) | read | read |
| H2 | offset 4 + 4 zero bytes | read | read |
| H3 | offset 6 + `Exif\0\0` + 4 more zero bytes | nothing | `NotTiff` block |
| H4 | offset 4000 (past the item) | nothing, "Invalid EXIF header" | no block, `ExifOffsetOutOfRange` |
| H5 | no offset field (the item starts `II*\0`) | read, "Missing Exif header" | read, `MissingExifOffset` |
| C1 | `colr` `prof` with a valid 164-byte profile | `ICC-header:ProfileFileSignature` = `acsp` | an `Icc` region |
| C2 | `colr` `prof` with 200 bytes of 0x01, with a 132-byte stub, with the 128-byte header only | no signature, "Bad length ICC_Profile" | an `Icc` region: **divergence** (we locate, ExifTool validates), as `webp-iccp-profile-not-validated` |
| X1 | `mime` XMP item whose extent runs 200 bytes past the end of the file | CreatorTool, "Truncated 'mdat' data" | a 2,592-byte region, `ExtentOutOfRange` + `Truncated` |
| X2 | the same, cut so 40 bytes of the packet remain | no CreatorTool, "[minor] Empty XMP" | a 40-byte region: **divergence** (we locate, ExifTool parses), as `webp-xmp-content-not-parsed` |
| S1 | the 218 committed `heic_boxes` seeds, the 20 Exif selectors, per-selector presence | — | 210 agree. 8 differ, all DEC-026 recorded differences. **We read more:** `item-s10-exif-first`, `item-s10-mime-first` (difference 1), `item-z4-zero-extent-between`, `item-z6-first-extent-past-eof`, `item-z8-first-extent-length-0` (7 and 8). **ExifTool reads more, all with `unread_items() == 1`:** `item-v5-17-valid-gps-last`, `item-v8-issue-cap-hides-the-flag` (the 16-block cap), `item-v7-exif-extent-twice` (the join budget). |
| S2 | the seeds' XMP regions | mostly packets without CreatorTool | located: **not compared** (as WebP; the seeds are Exif-only) |
| T1 | an IFD0 whose table ends at the data end without the 4-byte next-IFD pointer (measured at the SPEC-061 verify, HANDOFF-163) | read | `Err(Truncated)`, block fails: **SPEC-066's gap**, pinned here and removed there |

## Inputs

- **Pattern to mirror (read first):** `tests/webp_oracle.rs`, `tests/support/oracle_webp.rs`, the WebP parts of `tests/support/oracle.rs` (`read_ours_webp`, `WEBP_FIRST_BLOCK_WINS`, `WEBP_REGION_SELECTORS`, `read_webp_regions`, `read_webp_all`, `diff_webp`, `webp_warning_lines`, `compare_webp`, `KNOWN_DIVERGENCES`, `WEBP_COMMAND`), `examples/oracle_record.rs` (`record_webp`), `tests/support/tools.rs` and `tests/support/probe.rs`. Read SPEC-034 (done) for how the parts fit.
- **The reader under test:** `src/heic/` and DEC-025 and DEC-026, with their amendments. Their ExifTool claims are leads; the committed records are the evidence.
- **Fixtures:**
  - `tests/fixtures/heic/` (README): `sips-full-ii`, `sips-full-mm`, `sips-other-ii`, `sips-grid-full`, `sips-xmp-only` and `sips-exif-removed`, plus the existing `sips-bare` and `sips-exif-xmp`.
  - **The bytes are the fixture.** No test regenerates them, and `sips` is never run.
- **Independence:** the hand-built fixtures come from a new builder in `tests/support/oracle_heic.rs`, written from ISO/IEC 14496-12 and 23008-12. It shares no code with `src/`, `examples/fuzz_seeds.rs`, `tests/support/heic_shapes.rs`, `tests/support/heic_item_shapes.rs` or the fuzz models. The TIFF blobs come from `oracle_tiff` and the ICC profile bytes from `oracle_png::icc_profile`; both are oracle-layer and independent of `src/`. Say so in a comment.

## Outputs

**Created:**
- `tests/support/oracle_heic.rs`: the box builder, `wrapped()`, `shapes()`, `files()` (the committed `tests/fixtures/heic/*.heic`), `fixtures()` (one named list), `WARNING_FIXTURES`, `WARNINGS_RECORD` and `unwrapped_name`.
- `tests/heic_oracle.rs`: the live, replay, red-proof and table tests.
- Records `tests/oracle-fixtures/exiftool/heic-<name>.txt` (one per fixture), `heic-seed-<seed>.txt` (one per committed `heic_boxes` seed), and `heic-warnings.txt`.

**Modified** (additive; keep the diffs small):
- `tests/support/oracle.rs`:
  - `read_ours_heic`, the WebP per-selector model over `HeicMetadata::exif_blocks()`, documented as measured (M1–M3);
  - `HEIC_REGION_SELECTORS`, `read_heic_regions`, `read_heic_all`, `diff_heic`, `heic_warning_lines`, `compare_heic`, `HEIC_COMMAND`;
  - the new `KNOWN_DIVERGENCES` entries;
  - `RegionKind` variants as needed.

  Share the WebP model rather than copying it if that stays small, for example one function over an iterator of containers that both call. Keep `WEBP_FIRST_BLOCK_WINS`, or rename it to cover both with an alias, so the WebP tests keep their names.
- `examples/oracle_record.rs` (`record_heic`, called by `just oracle-record`).
- `tests/support/probe.rs`, if the live run needs a probe for `ftyp`-led files.
- `guidance/questions.yaml`.
- `tests/fixtures/heic/README.md`, only if a fixture is added there.

**No new dependency. No `src/` change**, unless parity exposes a reader bug. Then fix it with a regression test and say so in the handback. Seeds change only if a reader bug needs one.

## Fixtures (names normative, all `heic-...`)

1. **Real encoder files:** `heic-file-<stem>` for every `tests/fixtures/heic/*.heic` (eight today).
2. **Wrapped TIFFs:** `heic-<tiff fixture name>` for every `oracle_tiff` fixture the other oracles wrap. Each is wrapped in the `Exif` item (4-byte offset 0, then the TIFF) of a minimal HEIC: `ftyp` `heic`; `meta` with `hdlr` `pict`, `pitm` 1, `iinf` (an `hvc1` item 1 and an `Exif` item 2), and `iloc` v1 with 4-byte offsets and lengths and method 0; then `mdat`.
3. **Shapes.** At least these; the table above gives the expected result:
   - **Exif header:** `exif-basic`, `exif-camera-prefix` (H1), `exif-offset-4` (H2), `exif-prefix-plus-junk` (H3), `exif-offset-past-item` (H4), `exif-no-offset` (H5).
   - **Several Exif items:** `two-exif-ab`, `two-exif-ba` (M1, M2), `two-exif-ids-out-of-order` (M3).
   - **Item location:** `exif-split-two-extents`, `exif-in-idat` (method 1), `xmp-in-idat`, `exif-iloc-v2`, `exif-base-offset-4`, `exif-in-second-meta` only if the walker reads one (measure it).
   - **XMP:** `xmp-basic`, `xmp-deflate` (`content_encoding` `deflate`, a zlib stream; ExifTool inflates it and we locate it, so presence agrees), `xmp-past-eof` (X1), `xmp-cut-to-40` (X2), `xmp-garbage`.
   - **ICC:** `icc-valid` (C1), `icc-rICC`, `icc-two-profiles`, `icc-junk`, `icc-stub-132`, `icc-header-only` (C2).
   - **Together:** `exif-xmp-icc` (all three in one file), `exif-empty-item`.
   - **Recorded differences:** one shape per DEC-026 difference that changes a selector, with all 20 selectors set. These are 1 (duplicate `infe` id, `Exif` and `mime`), 7 (a zero-length extent first, and one between), 8 (the first extent past the end), 9 (17 Exif items, the 17th with GPS), and 10 (an item over the join budget).
   - **SPEC-066's shape:** `ifd0-without-next-pointer` (T1).
4. **Seeds:** every committed `heic_boxes` seed (218 today), compared as `heic-seed-<seed>`.

Measure every shape before you write its expectation. The table above is the design's measurement, not a substitute for the records.

## What is compared

- **The 20 Exif selectors**, through `read_ours_heic` over `read_with`. That is WebP's per-selector model (M1–M3). A fatal `Err` reads as all `None`, and a block whose TIFF fails to parse contributes nothing.
- **`XMP-xmp:CreatorTool`** is present when we located a NON-EMPTY `Xmp` region.
- **`ICC-header:ProfileFileSignature`** is present when we located a NON-EMPTY `Icc` region.
- **Empty regions never count.** Hand-built fixtures carrying a packet always use an `xmp:CreatorTool` packet and a valid profile, unless the fixture exists to show otherwise.
- **The seeds** are compared on the 20 Exif selectors only.
- **Real encoder files** are compared on all 22. Any packet without CreatorTool there (`sips-exif-xmp` has `dc:creator` only) is a pinned divergence; do not drop the selector for it.

## Acceptance Criteria

- [ ] **Replay (no ExifTool):** every committed `heic-*.txt` record compares clean on an unmodified reading, apart from the pinned `KNOWN_DIVERGENCES`. Headers carry the command, the ExifTool version and the warnings.
- [ ] **Live:** the same comparison, over freshly run ExifTool, on the fixtures and the `heic_boxes` seeds. A missing ExifTool is a loud `SKIP`, and a failure under `DIAMOND_EXIF_REQUIRE_ORACLE=1` (both tested).
- [ ] **Real encoder files agree:** `heic-file-sips-full-ii`, `-full-mm`, `-other-ii` and `-grid-full` agree on all 22 selectors with no divergence. A test names them.
- [ ] **The several-Exif model is measured and pinned** by a test from the records: per selector, first for the four and last for the 16; item-ID order; both orders read all 20. It is documented in `oracle.rs` as the same as WebP's and different from PNG's.
- [ ] **Container independence:** the bare TIFF read equals the HEIC-wrapped read for every wrapped fixture, live and by record.
- [ ] **Divergences are pinned.** Each has a `questions.yaml` id, and each is required to still exist. State which side is right. At least:
  - `heic-icc-profile-not-validated` (C2);
  - `heic-xmp-content-not-parsed` (X2, `xmp-garbage`, and any real file whose packet lacks CreatorTool);
  - `heic-dec026-reads-more` (differences 1, 7 and 8, on the shapes and the five seeds);
  - `heic-dec026-reads-less-counted` (differences 9 and 10, on the shapes and the three seeds);
  - `heic-tiff-ifd-without-next-pointer` (T1, closed by SPEC-066);
  - plus whatever else the grid measures.
- [ ] **Reads-less is always counted:** for every pinned divergence where ExifTool reads a selector we don't, `unread_items() > 0` on our reading. The one exception is `heic-tiff-ifd-without-next-pointer`, named in the test as SPEC-066's.
- [ ] **The warning table is pinned:** our issue kinds beside ExifTool's warnings, at least for H4, H5, M3, R6 (silent vs `EmptyItem`), C2 (louder), X1, X2, two Exif items (`ExtraExif` vs silent), a truncated `meta` ("Truncated 'meta' data"), and a non-`heic` brand if ExifTool says anything.
- [ ] **Replay-and-perturb red-proof:** changing one field of one committed record turns the comparison red, naming exactly that selector; control first. Do it for an Exif selector, for CreatorTool and for the ICC signature.
- [ ] **The record set is exactly the fixtures and the seeds:** no stray file, none missing.
- [ ] Any reader bug found is fixed here with a regression test. Every divergence is in `guidance/questions.yaml`.
- [ ] **Gates:**
  - `just lint`, `just test`, `just validate`, `just cost-audit` and `just forbid-unsafe` are green;
  - `just oracle-record` is idempotent (run twice, no diff);
  - no `#[allow]` in `src/`;
  - `git diff --stat origin/main -- fuzz/seeds tests/oracle-fixtures/exiftool-heic-items` is empty, unless a reader bug needed a seed.

## Failing Tests

All in `tests/heic_oracle.rs` unless named otherwise. Each is written red first, against an empty record set or a missing function.

- `heic_fixtures_are_deterministic_and_uniquely_named`: two builds are byte-equal; names are unique and all start `heic-`.
- `every_wrapped_tiff_fixture_is_present_and_matches_its_tiff_bytes`.
- `every_committed_heic_file_is_a_fixture`: every `tests/fixtures/heic/*.heic` is a `heic-file-*` fixture, and its bytes are read from disk unchanged.
- `replay_heic_records_are_clean_on_an_unmodified_reading`.
- `replay_heic_headers_record_command_version_and_stderr`.
- `the_heic_record_set_is_exactly_the_fixtures_and_the_seeds`.
- `oracle_names_the_one_field_perturbed_in_a_heic_record`: an Exif selector, CreatorTool, the ICC signature; control first.
- `container_independence_every_wrapped_fixture_reads_the_same_bare_and_in_heic`.
- `live_container_independence_against_exiftool`, `live_heic_parity_on_fixtures`, `live_heic_parity_on_the_heic_seeds`.
- `live_heic_skip_is_loud_and_required_mode_fails`.
- `real_encoder_files_agree_on_every_selector`.
- `several_exif_model_is_per_selector_by_item_id_and_pinned`.
- `region_presence_xmp_and_icc_agree_with_exiftool`, `empty_regions_never_count_as_present`.
- `exif_item_header_rules_agree` (H1–H5).
- `every_divergence_where_exiftool_reads_more_is_counted_in_unread_items`.
- `warning_table_pins_our_issue_kinds_beside_exiftools_warnings`.
- `every_known_divergence_has_a_question_entry` (extend the existing test if it lives elsewhere), `a_divergence_that_stops_being_one_fails`.

## Non-Goals

- **Mutated-copy red-proofs** (library faults shown red by this comparison): SPEC-065.
- **The TIFF engine's next-IFD-pointer rule:** SPEC-066. Here it is only pinned.
- **The audit's HEIC wiring:** SPEC-063.
- **Comparing XMP or ICC values beyond presence**, decoding XMP, validating ICC, and any write path.
- **Running `sips` in a test**, and adding camera files.

## Notes for the Implementer

- **The reader is `read_with`** (it joins split items, as ExifTool does), with a caller buffer per file.
- **ExifTool and file extensions:** ExifTool decides the format from the content, but write every temporary file with the `.heic` extension, as WebP's used `.webp`.
- **`-a` prints every Exif item's value; the comparator runs without `-a`** (`-T -n -s3`), which is what the model above was measured on.
- **The 218 seeds take about a minute live.** One ExifTool run per file is fine. The replay is the default path.
- **`sips-exif-xmp.heic`'s packet has `dc:creator` and no CreatorTool.** Expect a pinned XMP divergence there, not a dropped selector.
- **If a measurement contradicts this spec's table,** the record wins. Report it in the handback, under "Decided where the spec is wrong".


## Changed at the verify (2026-12-17)

Verify round 1 (HANDOFF-174, ⚠ punch list at `925b4f65`) found one L item and three S items, and confirmed the build's four corrections to the measured table. DEC-026's text for differences 1 and 7 is reworded, and its amendment of 2026-12-17 is proposed.

- **XMP outside items (L).** ExifTool reads XMP from a top-level XMP `uuid` box and from `moov/udta/XMP_`. We locate nothing there, and `unread_items()` stays 0. jysf chose (2026-12-17) a spec of its own, SPEC-067, before SPEC-063. Here:
  - add shapes `heic-uuid-xmp` and `heic-moov-udta-xmp`;
  - pin them under a new question id;
  - name them, beside `heic-tiff-ifd-without-next-pointer`, as the uncounted exceptions the reads-less test allows, each with the spec that removes it (SPEC-067, SPEC-066).
- **The wildcard pin is shown red (S).** A perturb test over the pinned fixtures (`HEIC_PINS`) perturbs our value, sets our value to `None`, and perturbs ExifTool's value. Each must name exactly that selector, control first.
- **Difference 7's partial read is pinned (S).** `heic-exif-zero-extent-between` must record exactly the 10 IFD0 selectors, equal to `heic-exif-basic`'s. A missing one fails.
- **A reads-more shape DEC-026 did not record (S).** `iloc` v2, method 1, two `idat` boxes: ExifTool warns "ExifIFD pointer references previous EXIF directory" and prints no ExifIFD selector. Add the shape, pin it, and add a question entry (DEC-026 amendment of 2026-12-17).
- **The numeric fallback is shared (S, the verifier's recommendation).** FLOAT falls back to RATIONAL and signed to unsigned, in `read_one` for every format, not only HEIC. The verifier measured 2,190 passed with no record changed.

### Verify round 2 (HANDOFF-176, ⚠ punch list at `7731481e`)

All five round-1 items are closed.

- **New L: QuickTime GPS.** ExifTool reads GPS from `moov/udta/©xyz` and `moov/udta/meta/ilst/©xyz`, and XMP from `moov/trak/udta/XMP_`. We count nothing in either. jysf chose (2026-12-17) to widen SPEC-067 to cover both. Here:
  - add shapes `moov-udta-gps-coordinates`, `moov-udta-meta-ilst-gps-coordinates` and `moov-trak-udta-xmp`;
  - pin them under a new question id;
  - add them to the named uncounted exceptions (→ SPEC-067).
- **S, mutant F′:** the `EXIF_UNREAD` clause loosened. The perturb test gains an arm for "ours `None`, ExifTool `Some`".
- **S, wording:** the `idat` collision depends on layout, not version. Version 1 warns at 23 bytes. Fix the wording in `questions.yaml` and the test.
- **Nits:** the "Difference 11" comment, and `HEIC_OUTSIDE_MEASURED`.

### Verify round 3 (HANDOFF-178, ⚠ punch list at `8cead98a`)

Fix round 2 is correct. The class is not closed: seven more families outside items are read by ExifTool, and we count nothing (DEC-026 amendment of 2026-12-17). jysf chose (2026-12-17) one pinned representative per family, then stop: verify round 4 is narrow, and SPEC-067 (widened, Canon included) owns the survey.

The shapes to add:
- `moov-uuid-canon-cmt1`;
- `moov-uuid-canon-cmt1-beside-exif-item` (a value conflict: ExifTool keeps the outside value);
- `moov-udta-rmkn`;
- `meta-keys-location-iso6709` (inside the HEIC's own `meta`);
- `moov-meta-ilst-xyz` (plain `meta`);
- `moov-udta-at-xyz`;
- `moov-udta-loci`;
- `moov-trak-uuid-spherical-xmp`.

Plus two wording fixes, in `questions.yaml` (the `idat` collision) and in DEC-026.

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Survey at design every place where the oracle reads metadata, not only the items. The design measured the item paths well: the header variants, ICC, XMP and seeds all held. But ExifTool reads a HEIC as QuickTime, so `moov`, `uuid` and the HEIC's own `meta` (`keys`/`ilst`) are metadata places too. Verify rounds 1 to 3 each found new ones:
   - round 1: XMP in a top-level `uuid` and in `udta`;
   - round 2: `©xyz` GPS, and XMP in `trak`;
   - round 3: seven families, including a full TIFF in Canon's `CMT1`.

   That cost three extra fix-and-verify cycles. jysf stopped it after round 3 with one pin per family, and moved the survey to SPEC-067. The spec was designed L, with an estimate of 800,000 tokens. It took 1,826,418 over 8 metered sessions (4 builds, 4 verifies), about 2.3 times the estimate: XL.

2. **Does any template, constraint, or decision need updating?**
   — These are accepted on merge:
   - DEC-026's amendment of 2026-12-17: the reads-more shape, the `idat` collision as layout-dependent, and the places outside items;
   - DEC-025's note on walker containers.

   SPEC-067 is widened to L and owns every place outside items, Canon's included, before SPEC-063.

   For the STAGE-020 close's signals walk:
   - **New candidate, N=1:** a parity spec surveys where the oracle reads, not only where the format puts metadata. It is a sibling of "measure both writer layouts" (N=1).
   - **The last verify's punch list was wording only (3 S).** The architect fixed it in the ship commit and checked it with fmt, lint and the `heic_oracle` tests (53 passed), rather than run a fifth verify. `verify_rounds` records all four punch lists as they were.

3. **Is there a follow-up spec to write now?**
   — SPEC-067's design is next. It starts from HANDOFF-178's survey and HANDOFF-180's corrections: the split beside an Exif item, and `@xyz` as built. After it come SPEC-065, SPEC-063 and SPEC-066.

4. **Where was the worst defect caught?**
   — verify

5. **What can a user do now that they couldn't before?**
   — none (test-only: HEIC read parity against ExifTool 13.55 on `sips` + ExifTool files in both byte orders, hand-built fixtures and every `heic_boxes` seed, with each difference pinned to a question id and shown red by replay-and-perturb). (Questions 4 and 5 added at the STAGE-020 close; the ship left them out.)
