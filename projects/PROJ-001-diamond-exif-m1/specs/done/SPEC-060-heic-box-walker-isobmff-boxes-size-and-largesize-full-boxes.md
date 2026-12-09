---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-060
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: L             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, punch-list, approved]  # every verify outcome, oldest first, appended by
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
  to_agent: claude-sonnet-5-5      # HANDOFF-153; filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-025, DEC-001, DEC-002, DEC-017, DEC-019]
  constraints: [test-before-implementation, panic-free-library, fuzz-target-per-surface, forbid-unsafe-code, no-new-top-level-deps-without-decision]
  related_specs: [SPEC-028, SPEC-061, SPEC-062, SPEC-063]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-020's <capability>". Optional; null is acceptable.
value_link: "exif-core walks a HEIC file's ISOBMFF boxes and item tables tolerantly, fuzzed, the base for HEIC read parity (STAGE-020 success criteria 1 and 2)."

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
  tokens_estimate: 650000            # M, large: a walker plus three table parsers and a fuzz target; SPEC-028 (PNG walker) took 394,662; SPEC-059 ran 1.9x its estimate
  sessions:
    - cycle: build
      handoff: HANDOFF-153
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 114677
      estimated_usd: null
      duration_minutes: 38
      recorded_at: 2026-12-08
      notes: "tokens_total is null: a delegated implementer run has no token meter, so the orchestrator records it from the transcript (docs/cost-tracking.md). Nothing is invented here. tokens_total 114,677 and duration_minutes 38 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 111 tool uses, duration_ms 2,279,168, 38.0 minutes rounded up)."
    - cycle: verify
      handoff: HANDOFF-154
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 261985
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2026-12-08
      notes: "tokens_total is null: a delegated verifier run has no token meter, so the orchestrator records it from the harness task-notification usage. Verdict: punch list of 3 (1 M, 2 S) at d7782fcd. tokens_total 261,985 and duration_minutes 13 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 64 tool uses, duration_ms 772,710, 12.9 minutes rounded up; the agent had written 60)."
    - cycle: build
      handoff: HANDOFF-155
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 160814
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2026-12-08
      notes: "tokens_total is null: a delegated implementer has no token meter; the orchestrator records it from the harness task notification. tokens_total 160,814 and duration_minutes 13 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 39 tool uses, duration_ms 753,886, 12.6 minutes rounded up; the agent had written 40)."
    - cycle: verify
      handoff: HANDOFF-156
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 148915
      estimated_usd: null
      duration_minutes: 14
      recorded_at: 2026-12-08
      notes: "Round 2 verified at cdc0815: punch list, 1 item (S), the iref halt is untested. tokens_total null: the orchestrator records it from the harness task notification. tokens_total 148,915 and duration_minutes 14 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 45 tool uses, duration_ms 837,483, 14.0 minutes rounded up; the agent had written 45)."
    - cycle: build
      handoff: HANDOFF-157
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 94719
      estimated_usd: null
      duration_minutes: 17
      recorded_at: 2026-12-08
      notes: "tokens_total null: the orchestrator records it from the harness. Test-only round; src/ unchanged. tokens_total 94,719 and duration_minutes 17 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 26 tool uses, duration_ms 962,081, 16.0 minutes rounded up to 17)."
    - cycle: verify
      handoff: HANDOFF-158
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 94540
      estimated_usd: null
      duration_minutes: 19
      recorded_at: 2026-12-08
      notes: "tokens_total null: the subagent cannot read its own transcript; the orchestrator records it from the agent result. Approved at dd6e04c4. tokens_total 94,540 and duration_minutes 19 recorded by the orchestrator from the final harness task-notification <usage> (subagent_tokens, 25 tool uses, duration_ms 1,121,244, 18.7 minutes rounded up; it includes waiting on the PR checks, which the verifier ran as check 5; it superseded interim figures of 84,083 and 87,674; the agent had written 40)."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-08
      notes: "Main-loop, not separately metered (design and ship are counted in STAGE-020's orchestration cost at its close)."
  totals:
    tokens_total: 875650
    estimated_usd: 0.00
    session_count: 7
shipped_at: 2026-12-08
---

# SPEC-060: HEIC box walker: ISOBMFF boxes, size and `largesize`, full boxes, depth bound, `iinf`/`iloc`/`iref` read, extents checked, tolerant issues, the `heic_boxes` fuzz target (DEC for the ISOBMFF walk, modelled on DEC-017 and DEC-019)


## Context

STAGE-020's first HEIC spec. Today a HEIC file is only sniffed (`Sniffed::Heic`: bytes 4..8 are `ftyp`) and reported as unsupported. This spec builds the walker the rest of the chain stands on:
- SPEC-061: Exif, XMP and ICC regions from items;
- SPEC-062: read parity with ExifTool;
- SPEC-063: audit wiring.

It also builds the `heic_boxes` fuzz target. It is shaped like SPEC-028, the PNG walker. The contract is the proposed **DEC-025** (`decisions/DEC-025-heic-isobmff-box-walk-item-tables-and-issue-channel.md`), written in this design commit.

### Measured at design (2026-12-08, `2e8d772`, ExifTool 13.55, macOS 26.6.2)

**Fixtures:** two committed, licence-clean files in `tests/fixtures/heic/` (provenance in its README):
- `sips-bare.heic` (533 bytes);
- `sips-exif-xmp.heic` (3,638 bytes).

**The real file's tree,** read by a scratch Python walker:
- `ftyp` @0 (36): `heic`, minor 0, compatible brands `mif1 MiPr miaf MiHB heic`.
- `meta` @36 (520), a full box, holding:
  - `hdlr` @48 (33), `pict`;
  - `dinf` @81 (36);
  - `pitm` @117 (14), item 1;
  - `iinf` @131 (97), v0 with count 3:
    - `infe` v2, item 1, `hvc1`;
    - `infe` v2, item 2, `Exif`;
    - `infe` v2, item 3, `mime`;
  - `iref` @228 (40): two `cdsc` (2→1, 3→1);
  - `iprp` @268 (230), holding `ipco` @276 (197) with `colr` `nclx`, `clli`, `ispe`, `irot`, `pixi` and `hvcC`, and `ipma` @473 (25);
  - `iloc` @498 (58), v0, offset and length size 4, base 0, 3 items, 1 extent each:
    - item 1 at 0xddb, length 0x5b;
    - item 2 at 0x23c, length 0x86;
    - item 3 at 0x2c2, length 0xb19.
- `mdat` @556 (3,082).

ExifTool reads GPSLatitude 48.85, Artist `Tester` and XMP-dc Creator `Tester` from it.

**58 variants,** every one exit 0 (`-a -G1 -s -n -Warning -GPSLatitude -Artist -XMP-dc:Creator`):

| group | shapes | ExifTool | DEC-025 rule |
|---|---|---|---|
| box sizes | `largesize` `meta`; `size` 0 `mdat`; trailing `free` with `largesize`; `uuid` box | reads all | headers per rule |
| | `size` 4 (`clli` in `ipco`); trailing `size` 4 | "Invalid atom size", rest read (ImageWidth lost in the `ipco` case) | `BadBoxSize`, container ends |
| | `ipco` past `iprp`; `mdat` past EOF; trailing `largesize` past EOF | "Truncated '…'", Exif and XMP read | `Truncated`, box omitted, container ends |
| | `meta` past EOF; file cut inside `meta` | "Truncated 'meta'", nothing read | `Truncated`, `meta` omitted |
| | file cut inside `mdat` | Exif read, XMP broken (its extent is cut) | walk: `Truncated`; extents out of range |
| | 3 stray bytes at EOF; 3 stray bytes at end of `ipco` | silent, all read | trailer / skipped, no issue |
| `ftyp` | no `ftyp` | not HEIC ("TIFF-like data after unknown header") | fatal `NotIsobmff` |
| | `avif` brand | FileType AVIF, all read | brand not judged |
| | `ftyp` with no compatible brands; empty `ftyp` | all read | empty: `BadFtyp`, continue |
| | `ftyp` only | FileType HEIC, nothing else | `MissingMeta` |
| `meta` | version 1 | all read | `UnsupportedBoxVersion`, parsed as v0 |
| | after `mdat` | all read | read |
| | two top-level, either one with a bad Exif extent | reads both, warns | both parsed, `ExtraMeta` |
| | only inside `free` | nothing read | not entered |
| `iinf` | count 1; count 5 (3 present) | all read | read all, `ItemCountMismatch` |
| | foreign child box | all read | skipped |
| `infe` | Exif as v1 (no item type) | Exif not read | v0/v1: no item type |
| | `infe` `size` 10 | "Invalid atom size", nothing read | `Truncated`, item skipped (we may read more; SPEC-062 records it) |
| `iloc` | v0/v1/v2, `index_size` 4, 8-byte offset and length, base 4 (base 100), Exif in `idat` (method 1), `infe` v3, `iref` v1 (10 code-built files) | all read | fields per rule |
| | offset size 0 (all offsets 0) | Exif not read (offset 0 is `ftyp`) | recorded as is |
| | version 3 | "No Extents for …" | `UnsupportedBoxVersion`, no locations |
| | count 65,535 over 3 items | all read, silent | `Truncated`, 3 kept |
| | Exif in two extents | read | 2 extents |
| | Exif entry listed twice (later or first bad) | the **later** entry wins | both recorded, `DuplicateItem` |
| | XMP entry's ID changed to 9 | "No Extents for application/rdf+xml item" | recorded |
| extents | Exif length past EOF | Exif still read | `ExtentOutOfRange`, kept |
| | Exif straddling EOF | "Invalid EXIF header" | `ExtentOutOfRange`, kept |
| | Exif length 0 | Exif not read | recorded (SPEC-061 decides) |

The scratch builders and probes are design-time only. The build rebuilds the shapes in `tests/support/heic_shapes.rs` and does not need ExifTool: this spec has no oracle test (SPEC-062 has).

## Goal

Walk a HEIC (ISOBMFF) file tolerantly by DEC-025: fatal only when it is not ISOBMFF; every other problem is a typed `HeicIssue`, and the walk goes on where it safely can. Expose the boxes, `ftyp`, and per `meta` its `hdlr`, `pitm`, item infos, item locations (with checked extents) and item references, all borrowing the input, with a `heic_boxes` fuzz target.

## Inputs

- **The contract:** `decisions/DEC-025-*.md`. Follow it exactly; any disagreement is a question, not a change.
- **The pattern to mirror:** `src/png/mod.rs` and `src/png/issue.rs` (walk loop, caps, `Png`, `PngIssue`, `parse` and `parse_strict`), `src/webp/mod.rs`, and `src/error.rs` (add the variants).
- **Fuzz wiring:** `fuzz/fuzz_targets/png_chunks.rs` and `webp_riff.rs`, with their `fuzz/shared/*_invariants.rs`.
- **Every wiring point** of the last added target: `rtk proxy grep -rn "webp_riff" --exclude-dir=target --exclude-dir=corpus --exclude-dir=artifacts --exclude-dir=projects .`. That covers README, `.github/workflows/ci.yml`, `app.just`, `fuzz/Cargo.toml`, `tests/fuzz_layout.rs` (seed counts, name sets, the target list strings at ~1408 and ~3641) and `examples/fuzz_seeds.rs`.
- **The completed SPEC-028** (`specs/done/SPEC-028-*.md`): its AC and Failing Tests are the template.
- **`tests/fixtures/heic/`**: the two real files.

## Outputs

| what | where |
|---|---|
| module | `src/heic/mod.rs` (`Heic`, `IsoBox`, `BoxKind`, `Ftyp`, `Meta`, `ItemInfo`, `ItemLocation`, `Extent`, `ItemRef`, constants), `src/heic/issue.rs` (`HeicIssue`), and further files as the builder sees fit. `pub mod heic;` in `src/lib.rs` with crate docs. |
| API (all `pub`, documented, panic-free) | `Heic::parse(&'a [u8]) -> Result<Heic<'a>, Error>` and `parse_strict` (Ok iff clean; Err equals the first issue's error). `boxes() -> &[IsoBox<'a>]` (every recorded box, all depths, in file order, each with `offset()`, `box_type() -> [u8;4]`, `usertype() -> Option<&'a [u8;16]>`, `header_len()`, `payload() -> &'a [u8]`, `range()`, `depth()`, `parent() -> Option<usize>`, `kind()`). `ftyp() -> Option<Ftyp<'a>>` (major brand, minor version, `compatible_brands()` iterator). `metas() -> &[Meta<'a>]`. `trailer() -> &'a [u8]`. `issues() -> &[HeicIssue]`, `is_clean()`. |
| `Meta` | `version()`, `box_index()`, `handler() -> Option<[u8;4]>`, `primary_item() -> Option<u32>`, `items() -> &[ItemInfo<'a>]` (ID, protection index, `item_type() -> Option<[u8;4]>`, `name() -> &'a [u8]`, `content_type() -> Option<&'a [u8]>`, `content_encoding()`, `infe_version()`), `locations() -> &[ItemLocation]` (ID, construction method, data reference index, base offset, `extents() -> &[Extent]`, each `Extent { index: Option<u64>, offset: u64, length: u64 }` plus `absolute() -> Option<u64>` = base + offset checked), `references() -> &[ItemRef<'a>]` (type, from ID, `to_ids()` iterator), `idat() -> Option<&'a [u8]>`, `properties() -> &[usize]` (indices into `boxes()` of the `ipco` children), `ipma() -> Option<usize>`. |
| issues | `HeicIssue::error()` and `offset()`. `Error` gains DEC-025's variants, each with `Display` and fields: the offending box type where one exists, its offset, and the declared and found values. `MAX_HEIC_BOXES`, `MAX_HEIC_ITEMS`, `MAX_HEIC_EXTENTS`, `MAX_HEIC_ISSUES`. |
| shapes | `tests/support/heic_shapes.rs`: one builder (`box`, `full_box`, `ftyp`, `infe(v, id, type, name, content_type)`, `iloc(v, sizes, items)`, `iref(v, refs)`, `meta(children)`, `file(..)`), with `minimal()` (ftyp + meta(hdlr, pitm, iinf(hvc1, Exif, mime), iref, iloc) + mdat) and one function per hostile shape in the measured table. |
| tests | `tests/heic_walk.rs` (see Failing Tests). |
| fuzz | `fuzz/fuzz_targets/heic_boxes.rs`, `fuzz/shared/heic_box_invariants.rs` (an **independent** model: a separate box-header reader and its own `iloc` reader, not a call into `src/heic`), seeds in `fuzz/seeds/heic_boxes/` from `examples/fuzz_seeds.rs` (every shape builder plus the two real files), and every wiring point named in Inputs. |
| docs | README: one line in the container list ("HEIC: an ISOBMFF walker, read-only; regions, parity and the audit follow"); CHANGELOG `[Unreleased] → Added`. |

**No new dependency;** `[dependencies]` stays empty. Not wired into `audit`: `Sniffed::Heic` stays unsupported until SPEC-063. **Do not** copy `heic_boxes` seeds into `fuzz/seeds/audit`. That corpus is pinned by the inventory and budget records (the SPEC-059 lesson), and the audit cannot read HEIC yet.

## Acceptance Criteria

- [ ] **AC1. Fatal.**
  - Fewer than 8 bytes is `Truncated`.
  - Bytes 4..8 not `ftyp` is `NotIsobmff`, carrying the 4 bytes.
  - `parse_strict` gives the same error.
  - `audit::sniff` and the walker agree: a test runs both over every shape, and `Sniffed::Heic` ⇔ `parse` is `Ok`.
- [ ] **AC2. The real files** (`tests/fixtures/heic/*.heic`) walk clean. For `sips-exif-xmp.heic`, the test asserts the tree and values in the measured section:
  - box types, offsets and sizes;
  - brands;
  - handler `pict`;
  - primary item 1;
  - items 1/2/3 with types `hvc1`, `Exif`, `mime` and content type `application/rdf+xml`;
  - the three locations with absolute offsets 0xddb, 0x23c, 0x2c2 and lengths 0x5b, 0x86, 0xb19;
  - references `cdsc` 2→1 and 3→1;
  - six `ipco` children, the first `colr`.

  `sips-bare.heic` walks clean with one item (`hvc1`).
- [ ] **AC3. Headers.** `largesize`, `size` 0 (top level and inside a container), and `uuid` user type each parse, and the payload ranges are right.
- [ ] **AC4. Every row of the measured table** has a shape and a test asserting DEC-025's outcome:
  - the issue, at its offset;
  - what is kept or omitted;
  - whether the walk continued.

  One test per row; a row with two shapes is a table test.
- [ ] **AC5. The `iloc` field matrix.** Versions 0/1/2 × offset, length and base sizes {0,4,8} × `index_size` {0,4,8} (v1/v2) parse. A generated table test round-trips through the builder. Any size of 1, 2, 3, 5, 6, 7 or above 8 gives `BadIlocField`. Checked arithmetic: a base and offset that overflow `u64` give `ExtentOutOfRange` with no panic.
- [ ] **AC6. Extents.**
  - Method 0 is checked against the input length.
  - Method 1 is checked against that `meta`'s `idat` payload (with no `idat`, every method-1 extent gives `ExtentOutOfRange`).
  - Method 2 and a nonzero data reference index are recorded with no issue.
  - The boundary case: an extent ending exactly at EOF (and exactly at the `idat` end) is in range; one byte more is out.
- [ ] **AC7. Zero-copy.** Every `payload()`, `trailer()`, name, content type, `idat()`, user type and `to_ids` slice is a subslice of the input (pointer-range test).
- [ ] **AC8. Caps.** Each cap is shown at its edge:
  - **The cap value itself is clean:**
    - exactly `MAX_HEIC_BOXES` boxes;
    - exactly `MAX_HEIC_ITEMS` item records;
    - exactly `MAX_HEIC_EXTENTS` extents.
  - **One more ends with one halting issue:** `TooManyBoxes`, or `TooManyItems` (for items and extents).
  - **More than `MAX_HEIC_ISSUES` ordinary issues** ends with one `TooManyIssues`, so the total is at most `MAX_HEIC_ISSUES + 1`.
  - Document which cap governs extents, and whether `TooManyItems` or a distinct variant fires for it. DEC-025 names no extent variant: use `TooManyItems` and say so in the handback.
- [ ] **AC9. Panic-free and linear.**
  - Every prefix and every single-byte corruption of each shape and of both real files is panic-free, as is the empty input.
  - A 1 MiB input of nested size-0 boxes, and one of 131,072 eight-byte boxes, each parse in under 1 s in a release test. The test name says it is a guard.
- [ ] **AC10. Fuzz.**
  - `heic_boxes` builds on nightly.
  - Its shared invariants (`include!`) run under `cargo test` on stable over every seed. At least 40 seeds, names pinned in `tests/fuzz_layout.rs`.
  - Committed seeds equal the builders byte for byte. Every pre-existing seed is byte-identical. The target lists in CI, `app.just` and `fuzz_layout.rs` include `heic_boxes`.
  - The independent model agrees with the walker on every seed: the box list (types, offsets, sizes), and every `meta`'s item IDs and absolute extents.
- [ ] **AC11. Red-proofs, in-file, control first:**
  - a mutated copy of the walker's output (one extent's offset +1) is caught by the shared invariants;
  - the model's own `iloc` reader, given a 4/8 field-size swap, disagrees;
  - removing a cap check in a scratch copy fails AC8. That one goes in the handback, not committed.
- [ ] **AC12. Gates.**
  - `just lint`, `just lint-fuzz`, stable clippy, `cargo fmt --check`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (0 `SKIP`);
  - `just validate`;
  - a 60 s smoke of `heic_boxes`.

  `forbid(unsafe_code)` and the five-lint deny set are unchanged, with no `#[allow]`. No existing record or seed changes, and `fuzz/Cargo.lock` is unchanged. If adding a target changes the lock, that is a deviation to stop and report.

## Failing Tests

Written first, from these descriptions. The shapes come from `tests/support/heic_shapes.rs`.

- **`tests/heic_walk.rs`:**
  - `not_isobmff_is_fatal`, `short_input_is_truncated`, `sniff_and_walker_agree`.
  - `real_sips_file_walks_clean_and_matches_the_measured_tree`, `bare_sips_file_walks_clean`.
  - `largesize_size_zero_and_uuid_headers`.
  - One test per measured-table row: `bad_box_size_ends_the_container`, `box_past_parent_is_omitted`, `meta_past_eof_reads_no_meta`, `stray_bytes_are_trailer_or_skipped`, `ftyp_brand_not_judged`, `empty_ftyp_is_bad_ftyp`, `ftyp_only_is_missing_meta`, `meta_version_1_is_parsed`, `meta_after_mdat_is_read`, `two_metas_both_parsed`, `nested_meta_not_entered`, `iinf_count_mismatch`, `iinf_foreign_child_skipped`, `infe_v1_has_no_item_type`, `short_infe_is_skipped`, `iloc_version_3_reads_no_locations`, `iloc_truncated_keeps_read_items`, `two_extents`, `duplicate_item_both_recorded`, `unknown_item_id_recorded`, `extent_past_eof`, `extent_straddles_eof`, `extent_length_zero_recorded`.
  - `iloc_field_matrix`, `bad_iloc_field_sizes`, `extent_arithmetic_overflow`.
  - `extent_bounds_method_0_1_2`.
  - `payloads_borrow_the_input`.
  - `caps_at_the_edge`.
  - `every_prefix_and_every_byte_flip_is_panic_free`, `linear_time_guard`.
  - `parse_strict_ok_iff_clean`.
- **`tests/fuzz_layout.rs`** (extend): the `heic_boxes` seed count and names; seeds equal the builders; pre-existing seeds unchanged; the shared invariants run on every seed; the target lists.
- **Red-proofs:** AC11.

At red, the walker is a stub that returns `Err(NotIsobmff)` for everything, so every test except the fatal cases fails. Record each failing test with its printed line.

## Non-Goals

- Reading item data: Exif, XMP or ICC bytes, or concatenating extents. That is SPEC-061.
- Read parity with ExifTool, oracle records and comparators (SPEC-062).
- Audit wiring, the CLI, reports, or `Sniffed::Heic` becoming readable (SPEC-063).
- Parsing `ipma`, `ispe`, `hvcC`, grids, thumbnails, `moov` and image sequences, or AVIF-specific boxes.
- Any HEIC write or strip (M2).

## Notes for the Implementer

- **Iterative only.** The descent is a fixed tree (top → `meta` → `iinf`/`iref`/`iprp` → `ipco`), so use a small explicit loop per container, not recursion.
- **Full boxes** carry 1 byte of version and 3 bytes of flags after the header: `meta`, `hdlr`, `pitm`, `iinf`, `infe`, `iloc`, `iref`, `ipma`.
- **`iloc` byte 0** is `offset_size << 4 | length_size`. Byte 1 is `base_offset_size << 4 | index_size` for v1/v2; for v0 its low nibble is reserved and ignored. The construction method is the low 4 bits of a u16 that follows the item ID (v1/v2).
- **`infe` v2/v3 strings** are NUL-terminated within the box. A missing NUL means "to the end of the box", not an issue (estimate, not measured).
- **The measured table is the specification of the hostile shapes.** If DEC-025 seems wrong on a shape, add a question to `guidance/questions.yaml` and report; do not change the rule.
- **ExifTool is not needed** for this spec. If you run it, run it, never read its source, and never pass `-m`.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Measure the shapes behind every gap the DEC leaves, not only the shapes the DEC names. The design measured 58 shapes, and every one held in build and verify. The two real defects came from nine edge cases the DEC was silent on, which the builder decided without an oracle. Two of them read less than ExifTool: a small `uuid` box before `meta` ended the walk, and the first `idat` won where ExifTool uses the last. A design that asks "what does the walker do when there are two of X, or X is smaller than its header?" for each box it parses would have measured both.

2. **Does any template, constraint, or decision need updating?**
   — DEC-025 is proposed and accepted on merge, including its ten clarifications (nine from the build, as reworded at verify, and one from verify). For the STAGE-020 close's signals walk:
   - **New candidate, N=1:** builder-decided gaps in a DEC need an oracle check. A rule a builder writes where the DEC is silent should be measured against ExifTool before verify, especially in the direction of reading less. Here it caught 2 of 9.
   - **SPEC-059's candidate reaches N=2:** "a rule that stops on a condition needs a test with a valid element after it". This round showed the variant "a halt check needs a test per loop".
   - **Handoff constraints worth naming for builders:** the `lossy-ok` marker for `from_utf8_lossy` in tests, and the three exhaustive `Error` index tables that need every new variant. This is the builder's reflection, as process debt.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. SPEC-061 inherits the item-resolution questions recorded in DEC-025:
   - the later duplicate wins;
   - zero-length extents;
   - method 1 resolves against the last `idat`;
   - method 2 and external references are refused.

   One optional, small improvement: the fuzz model could also compare reference counts. Only a unit test pins the `iref` halt today. It can be folded into SPEC-061 or SPEC-062.

4. **Where was the worst defect caught?**
   — verify

5. **What can a user do now that they couldn't before?**
   — `exif-core` users can walk a HEIC file's ISOBMFF boxes, `ftyp`, and every top-level `meta`'s item tables (items, locations with checked extents, references) through `exif_core::heic`. Before, they got nothing. The walker reads the 58 shapes measured against ExifTool 13.55 as DEC-025 says, and is fuzzed by `heic_boxes`. The audit and CLI do not read HEIC yet (SPEC-063).
