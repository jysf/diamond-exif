---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-064
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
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
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-025, DEC-026]
  constraints: [test-before-implementation, panic-free-library, fuzz-target-per-surface, forbid-unsafe-code, oracle-must-be-shown-red, exiftool-never-linked, no-io-in-library, no-new-top-level-deps-without-decision]
  related_specs: [SPEC-060, SPEC-061, SPEC-062]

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
value_link: "HEIC read parity: the walker reads every item ExifTool reads through an iloc with a nonstandard base or index size, so STAGE-020's parity (SPEC-062) records the fixed rule"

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
  tokens_estimate: 300000          # S: one walker rule, a new non-halting issue, judge rows, model and seeds; HEIC specs ran one size over (SPEC-060 M→L, SPEC-061 L→XL)
  sessions:
    - cycle: build
      handoff: HANDOFF-167
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 248920
      estimated_usd: null
      duration_minutes: 47
      recorded_at: 2026-12-16
      notes: "Build cost from the harness agent result (final task notification): 248,920 subagent tokens, 95 tool uses, 2,780,663 ms (47 min, rounded up), including one resume after the first hand-back stopped before the green commit; it supersedes interim notifications of 231,249 and 235,232. estimated_usd left null."
    - cycle: verify
      handoff: HANDOFF-168
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 182035
      estimated_usd: null
      duration_minutes: 41
      recorded_at: 2026-12-16
      notes: "Verify cost from the harness agent result (final task notification): 182,035 subagent tokens, 85 tool uses, 2,455,891 ms (41 min, rounded up). Punch list: P1 (L, design) reads less with a non-zero nonstandard-size base and absolute extents. estimated_usd left null."
    - cycle: build
      handoff: HANDOFF-169
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 224397
      estimated_usd: null
      duration_minutes: 45
      recorded_at: 2026-12-16
      notes: "Fix round 1 cost from the harness agent result (final task notification): 224,397 subagent tokens, 84 tool uses, 2,690,700 ms (45 min, rounded up). estimated_usd left null."
    - cycle: verify
      handoff: HANDOFF-170
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 190778
      estimated_usd: null
      duration_minutes: 56
      recorded_at: 2026-12-16
      notes: "Verify round 2 cost from the harness agent result (final task notification): 190,778 subagent tokens, 85 tool uses, 3,303,578 ms (56 min, rounded up). Punch list: P2-a (S), the judge stderr flag untested through record_text. estimated_usd left null."
    - cycle: build
      handoff: HANDOFF-171
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 83940
      estimated_usd: null
      duration_minutes: 11
      recorded_at: 2026-12-16
      notes: "Fix round 2 cost from the harness agent result (final task notification): 83,940 subagent tokens, 18 tool uses, 645,294 ms (11 min, rounded up). estimated_usd left null."
    - cycle: verify
      handoff: HANDOFF-172
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 98279
      estimated_usd: null
      duration_minutes: 16
      recorded_at: 2026-12-16
      notes: "Verify round 3 (narrow) cost from the harness agent result (final task notification): 98,279 subagent tokens, 25 tool uses, 955,476 ms (16 min, rounded up). Approved at eaea06c5. estimated_usd left null."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-16
      notes: "Main-loop, not separately metered (design and ship are counted in STAGE-020's orchestration cost at its close)."
  totals:
    tokens_total: 1028349
    estimated_usd: 0.00
    session_count: 7
shipped_at: 2026-12-16
---

# SPEC-064: HEIC iloc field sizes: read every index_size and base_offset_size ExifTool reads

## Context

STAGE-020 (PROJ-001, M1e) gives HEIC the read path PNG and WebP got in STAGE-008. SPEC-060 built the box walker (DEC-025), and SPEC-061 resolved the Exif, XMP and ICC items (DEC-026).

The SPEC-061 verify found that ExifTool 13.55 reads an item whose `iloc` declares an `index_size` of 2. The walker refuses the whole `iloc` (`BadIlocField`), so the item gets `NoItemExtents`. DEC-026 treats that issue as a case where ExifTool reads nothing too, so `HeicMetadata::unread_items()` stays 0. We read less than ExifTool, and nothing counts it.

At the SPEC-062 design (2026-12-16), jysf split the HEIC parity work. This rule is fixed first, in its own small spec, so that SPEC-062 records the fixed walker. jysf then chose the rule: decode the field and read at least what ExifTool reads. At the verify (HANDOFF-168) that rule proved to read less on files with absolute extents beside a non-zero base, and jysf changed it for the base: mirror ExifTool (see "Changed at the verify").

## Goal

The HEIC walker reads an `iloc` whose `base_offset_size` or `index_size` is any value from 0 to 15. It records one non-halting `NonstandardIlocFieldSize` issue for each size other than 0, 4 or 8, and reads exactly what ExifTool 13.55 reads through such an `iloc`: a base of a nonstandard size is taken as 0, as ExifTool takes it, and an index is decoded. The rule is DEC-025's amendment of 2026-12-16 as changed at the verify. There is no new recorded difference.

## Measured at design (ExifTool 13.55, macOS, 2026-12-16)

Every file is a minimal HEIC: `ftyp`, then a `meta` holding `hdlr`, `pitm` 1, `iinf` (an `hvc1` item 1 and an `Exif` item 2), `iloc` version 1 unless stated, and an `mdat` holding both payloads. Item 2's payload is a 4-byte Exif offset of 0, then a big-endian TIFF whose IFD0 holds `Artist` = `Tester`. The command is the judge's: `exiftool -a -G1 -s -IFD0:Artist -XMP-dc:Creator -ICC_Profile:ProfileDescription -ICC_Profile2:ProfileDescription -GPSLatitude -Warning`. Every run exited 0. "Today" is the walker at `b2a9fdd3`.

| Id | `iloc` field sizes and values (item 2) | ExifTool | Today | After |
|---|---|---|---|---|
| I1 | `index_size` 2, index 0 | Artist | `BadIlocField`, nothing | Artist, issue |
| I2 | `index_size` 1, 3, 5, 7, 9, 15, index 0 (six files) | Artist | `BadIlocField`, nothing | Artist, issue |
| I3 | `index_size` 2, index `0xFFFF` | Artist | `BadIlocField`, nothing | Artist, issue |
| I4 | `index_size` 12, index `01 00…00` (does not fit 64 bits) | Artist | `BadIlocField`, nothing | Artist, issue, index 0 |
| I5 | `iloc` version 2 (32-bit IDs), `index_size` 2 | Artist | `BadIlocField`, nothing | Artist, issue |
| I6 | version 0, low nibble of byte 1 = 2 (reserved) | Artist | Artist | Artist, no issue (unchanged) |
| B1 | `base_offset_size` 2, base 0 | Artist | `BadIlocField`, nothing | Artist, issue |
| B2 | `base_offset_size` 2, base 40, extent offset 40 lower | nothing ("Invalid EXIF header" on the build's files) | `BadIlocField`, nothing | nothing, issue (agree; was difference 11 at design) |
| B3 | `base_offset_size` 1, base 40, extent offset 40 lower | "Invalid EXIF header" | `BadIlocField`, nothing | nothing, issue (agree; was difference 11 at design) |
| B4 | `base_offset_size` 12, base 40 (fits), extent offset 40 lower | nothing ("Invalid EXIF header" on the build's files) | `BadIlocField`, nothing | nothing, issue (agree; was difference 11 at design) |
| B5 | `base_offset_size` 12, base `01 00…00` (does not fit), absolute extent offset | Artist | `BadIlocField`, nothing | Artist, issue, base 0 |
| B6 | `base_offset_size` 4, base 40, extent offset 40 lower | Artist | Artist | Artist (unchanged) |
| B7 | `base_offset_size` 2, base 40, **absolute** extent offset (added at the verify) | Artist | `BadIlocField`, nothing | Artist, issue, base 0 |
| B8 | `base_offset_size` 12, zero-led base whose low 8 bytes overflow when added to the offset, **absolute** extent offset (added at the verify) | Artist | `BadIlocField`, nothing | Artist, issue, base 0 |
| X1 | `base_offset_size` 2 and `index_size` 2, both 0 | Artist | `BadIlocField`, nothing | Artist, two issues (base, then index) |
| O1 | `offset_size` 2 | nothing (Perl "uninitialized value" on stderr) | `BadIlocField`, nothing | unchanged |
| O2 | `offset_size` 0 | nothing | nothing | unchanged |
| L1 | `length_size` 2 | "No Extents for Exif item" | `BadIlocField`, nothing | unchanged |

Grids behind the table:
- **`index_size`, every value 0 to 15, index 0:** ExifTool reads Artist at every value. Today we read only 0, 4 and 8.
- **`base_offset_size`, every value 0 to 15, base 0:** the same.
- **`offset_size`, 0 to 15:** ExifTool reads only 4 and 8, as we do.
- **`length_size`, 0 to 15:** ExifTool reads only 4 and 8, with "No Extents for Exif item" at the others, as we do.
- **A non-zero base:** of 1, 2, 3, 5, 6 or 7 bytes, ExifTool reads nothing. At 4 and 8 bytes it reads.

ExifTool's rule, as measured: it skips a base or index field of any size but uses the value only at 4 or 8 bytes, otherwise as 0, and says nothing. An offset or length of another size is unusable to it.

Not reproducible with `sips` or ExifTool's writer: these are code-built files. ICC and XMP items go through the same `iloc` code, so they are not measured separately.

## Inputs

- **Read first:**
  - DEC-025, its `iloc` bullet and its amendment of 2026-12-16 (this spec's rule);
  - DEC-026's amendment of 2026-12-16 (no new difference) and its "Issues, halts and bounds" section.
- **The walker:**
  - `src/heic/walk.rs`: `read_iloc` (the size check, about line 840) and `read_loc_entry` (about line 905);
  - `be_bytes` (line 30) and `Cur::uint` (line 87). `be_bytes` rotates, so a field wider than 8 bytes would be scrambled: wide fields need their own decode.
- **Errors:**
  - `src/error.rs`: `BadIlocField` (about line 415) and its `Display` (about line 828);
  - the three exhaustive `Error` index tables: `src/jpeg/metadata.rs` about line 2033, `src/jpeg/mod.rs` about line 1384, `src/tiff/mod.rs` about line 1860.
- **Tests and builders:**
  - `tests/heic_walk.rs`: `bad_iloc_field_sizes` (about line 1178) and the size round-trip near line 1114;
  - `tests/support/heic_shapes.rs`: `Sizes`, `iloc_declaring` and `be_n` (about line 237). `be_n` stops at 8 bytes, so it writes too few bytes for a wider field.
- **The oracle judge:**
  - `tests/support/heic_item_shapes.rs`: `Spec`, `Row`, `Rel`, `rows()`. `Spec::build` writes `h::iloc(1, h::Sizes::new(4, 4, 0, 0), …)` at about line 495, with base 0.
  - `tests/support/heic_item_judge.rs`, `tests/heic_items_oracle.rs`, and `tests/oracle-fixtures/exiftool-heic-items/records.txt`.
  - `examples/oracle_record.rs` `record_heic_items`, run by `just oracle-record`.
- **The fuzz model:** `fuzz/shared/heic_box_invariants.rs` `iloc` (about line 370) and its fault list (about line 158). Seeds are in `fuzz/seeds/heic_boxes/`.

## Outputs

- **`src/heic/walk.rs`:**
  - `read_iloc` refuses only `offset_size` and `length_size` outside {0, 4, 8}.
  - For `base_offset_size` and (v1/v2) `index_size` outside {0, 4, 8} it records `NonstandardIlocFieldSize { field, size, at }` once per field, base before index, at the `iloc` box, and reads on.
  - A new private decode reads a field of `n` bytes (0 to 15): 1 to 8 bytes are big-endian, and 9 to 15 bytes are the last 8 when the leading bytes are zero, otherwise 0. It is used for the base and the index.
- **`src/error.rs`:** a new variant `NonstandardIlocFieldSize { field: &'static str, size: u8, at: usize }`, documented as non-halting with the location still read. Its `Display` says the field, the size, that it was read as that many bytes, and that ISO allows 0, 4 or 8. `BadIlocField`'s doc names only the offset and length fields.
- **The three `Error` index tables:** a new index for the variant.
- **`tests/support/heic_shapes.rs`:**
  - `be_n` writes `n` bytes for `n` up to 15, with leading zeros beyond 8.
  - A way to write raw base and index bytes, for the does-not-fit rows.
- **`tests/support/heic_item_shapes.rs`:** `Spec` can set the `iloc` version, the sizes and an item's base, defaulting to today's v1 (4, 4, 0, 0), so every existing row builds byte-identically. A new `size_rows` group holds rows I1 to I6, B1 to B6, X1, O1, O2 and L1 (I2 is six rows, one per size). Each row has its `exp` and `et`, and `Rel::OursReadsMore(11)` on B2, B3 and B4. *(Superseded at the verify: see "Changed at the verify".)*
- **`tests/support/heic_item_judge.rs`:** the `Rel::OursReadsMore` doc names DEC-026 difference 11. Nothing else changes unless the rows need it. *(Superseded at the verify: see "Changed at the verify".)*
- **`tests/oracle-fixtures/exiftool-heic-items/records.txt`:** re-recorded with `just oracle-record`. Only the new rows' sections are added; every existing section stays byte-identical.
- **`fuzz/shared/heic_box_invariants.rs`:** the model applies the same rule independently, with its own decode. A new model fault, "refuse a nonstandard base or index size (today's rule)", is caught by a new seed.
- **`fuzz/seeds/heic_boxes/`:** new seeds: `iloc-index-size-2`, `iloc-index-size-12-wide`, `iloc-v2-index-size-2`, `iloc-base-size-2`, `iloc-base-size-2-nonzero`, `iloc-base-size-12-overflow`. Update the `HEIC_SEEDS` length constant. Existing seeds stay byte-identical, including `iloc-bad-offset-size-3` and `iloc-bad-offset-size-9`.
- **`CHANGELOG.md`:** one line under the unreleased HEIC entries.
- **No new dependency.** No change outside the HEIC walker, `src/error.rs` and the index tables.

## Acceptance Criteria

- [ ] **AC1, the rule.** For every `iloc` version 0 to 2 and every size 0 to 15:
  - `base_offset_size` and (v1/v2) `index_size` read the locations.
  - A size other than 0, 4 or 8 gives exactly one `NonstandardIlocFieldSize` per field, base before index, at the `iloc` box offset.
  - `offset_size` and `length_size` outside {0, 4, 8} still give `BadIlocField` with no location.
  - v0's reserved nibble gives no issue.
- [ ] **AC2, the values.**
  - A base of size 4 or 8 decodes big-endian; a base of any other size is 0, whatever its bytes (changed at the verify).
  - An index of 1 to 8 bytes decodes big-endian; 9 to 15 bytes with zero leading bytes decode to the last 8; with a non-zero leading byte, 0.
  - `Extent::absolute()` is `base + offset`, as before.
- [ ] **AC3, oracle rows.** Every new row passes J1 to J4 against the committed records (replay) and live ExifTool (`DIAMOND_EXIF_REQUIRE_ORACLE=1`).
  - Every new row is `Agree`, B2 to B4 and the verify's B7 and B8 included (changed at the verify).
  - `unread_items()` is 0 on every new row.
- [ ] **AC4, nothing else moved.**
  - Every existing judge row, record section, golden file and seed is byte-identical, which `git diff --stat origin/main -- tests/oracle-fixtures tests/golden fuzz/seeds` shows (additions only).
  - `just oracle-record` is idempotent (run twice, no diff).
- [ ] **AC5, red.** Each of these fails a named test:
  - restoring today's size check;
  - decoding 9 to 15 bytes with `be_bytes` (rotation);
  - taking a fitting wide value as 0;
  - recording one issue for both fields;
  - recording the issue for v0's reserved nibble.

  The model fault is caught by a new seed. Decoding a nonstandard-size base fails B7 and B8 (changed at the verify).
- [ ] **AC6, fuzz.** A 60 s `heic_boxes` smoke runs with no crash, and the model agrees on every seed.
- [ ] **AC7, gates.**
  - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy and `just validate`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` with 0 `SKIP`;
  - `just forbid-unsafe`;
  - no `#[allow]` in `src/`.

## Failing Tests

Written in the build's red commit, before the change.

- **`tests/heic_walk.rs`:**
  - `bad_iloc_field_sizes` becomes `bad_iloc_offset_and_length_sizes`: offset and length only, expectations unchanged, `seen` recounted.
  - New `nonstandard_base_and_index_sizes_are_read`: every version, size 1 to 15 except 4 and 8, for base and index. It asserts the location is read, the decoded value, and one `NonstandardIlocFieldSize` with the right field, size and `at`.
  - New `wide_base_and_index_decode`: 12 bytes zero-led reads 40, 12 bytes with a non-zero lead reads 0, 15 bytes the same.
  - New `base_and_index_both_nonstandard_give_two_issues_in_order` (X1).
  - New `v0_reserved_nibble_is_still_ignored` (I6).
- **`tests/heic_items_oracle.rs`:**
  - the replay and live tests cover the new rows;
  - new `red_j3_difference_11_flipped_to_agree` (control first). *(Superseded at the verify: see "Changed at the verify".)*
- **`tests/fuzz_layout.rs`** (or wherever the model's fault test lives): the new fault is caught on `iloc-base-size-2` or `iloc-index-size-2`.

## Non-Goals

- `offset_size` and `length_size` rules: measured equal to ExifTool, so unchanged.
- HEIC read parity against ExifTool on the full selector set (SPEC-062), its mutated-copy red-proofs (SPEC-065), audit wiring (SPEC-063).
- The TIFF engine's missing next-IFD pointer (SPEC-066).
- Construction method 2 and the data reference index (still refused by DEC-026).

## Notes for the Implementer

- **`Cur::uint`/`be_bytes`:** keep them for the fields that stay at most 8 bytes. Add a separate decode for the base and index rather than changing `be_bytes`, which other fields use.
- **The judge builder must stay byte-identical for every existing row.** Check `records.txt` and the replay test before adding rows.
- **ExifTool 13.55:** run it, never read its source, never pass `-m`, and run every call under `perl -e 'alarm 20; exec @ARGV' --`. Its Perl "uninitialized value" lines on stderr (O1) are not ExifTool warnings and are not recorded.
- **Where DEC-025's amendment is silent,** list each choice under "Decided where the DEC is silent" in the handback, and measure it if ExifTool can show it.

## Changed at the verify (2026-12-16)

Verify round 1 (HANDOFF-168, ⚠ punch list at `89373242`) found P1. With a non-zero base at a nonstandard size and absolute extent offsets, ExifTool reads the item, because it takes the base as 0. Decoding the base misses the item, and `unread_items()` stays 0. This held on 99 of 111 such files across versions 0 to 2 and every nonstandard size.

The design built only files whose extents were lowered by the base (B2 to B4), where ExifTool reads nothing. jysf chose (2026-12-16) to mirror ExifTool for the base. This overrides the passages above:
- **The base:** at a size other than 0, 4 or 8, its bytes are read and its value is 0. Its issue stays. A wide base needs no decode; the index still uses it.
- **Difference 11 is withdrawn.** B2, B3 and B4 become `Agree`: both tools read nothing. B7 and B8 are added as `Agree`: both read Artist. `red_j3_difference_11_flipped_to_agree` is replaced by a test that a decoded nonstandard base fails B7 and B8.
- **Taken from the verify's P2 (optional, S):** the judge tolerates Perl's "Use of uninitialized value" stderr only on rows that declare it (O1), not on every row.
- **Nits:** the error doc says `size` is "1 to 15, not 4 or 8". The table above notes the "Invalid EXIF header" text on B2 and B4.

### Verify round 2 (HANDOFF-170, ⚠ punch list at `47d51f1c`)

P1 is closed. Across 7,947 files, none read less or more than live ExifTool, and `unread_items()` was 0 throughout:
- round 1's 111 absolute-extent files and its 2,736-file grid;
- a new 5,025-file grid over Exif and XMP, construction methods 0 and 1, and every base and index size;
- 75 files with an offset size of 0.

One S item remains, **P2-a**. The judge's per-row stderr flag is passed to `read_file` by `record_text` (`tests/support/heic_item_judge.rs:321`). A mutant passing `true` there survives every test. Fix: drive `a_row_without_the_flag_fails_on_the_uninitialized_value_line` through `record_text`, control first.

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — When a rule decodes a value that ExifTool ignores, build files the way a writer that follows ExifTool would lay them out, not only the way the standard would. The design measured the base only with extents lowered by it (B2 to B4), so "decode, read at least what ExifTool reads" looked safe. Verify round 1 built the other layout, absolute extents, and found we read less on 99 of 111 files. The design's other measurements held: index sizes, offset and length sizes, and the wide decode. The spec was sized S. It took 1,028,349 tokens over three verify rounds, about 3.4 times the estimate and the size of an L.

2. **Does any template, constraint, or decision need updating?**
   — Two amendments are proposed, to be accepted when this PR merges:
   - **DEC-025, amendment of 2026-12-16:** at a nonstandard size the base's bytes are read and its value is taken as 0. The index is decoded.
   - **DEC-026, amendment of 2026-12-16:** no new difference; difference 11 is withdrawn.

   For the STAGE-020 close's signals walk:
   - **New candidate, N=1:** when a rule departs from ExifTool, measure both layouts a writer could produce, here extents relative to the value and absolute extents. This is close to "builder-decided gaps need an oracle check" (N=2), but this gap was the designer's.
   - **Process debt:**
     - A builder wrote a cost `basis` of `harness`, which is not an allowed value, and `just validate` flagged it only as an advisory.
     - `handback-sync` exited 1 again.
     - A builder's BSD `sed -i` mutant silently did not apply. It was caught because the test stayed green on it.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec; the follow-up goes to a framed one.
   - **SPEC-062:** verify round 2 found 134 XMP files whose item runs past the end of the file at the standard sizes. Both tools read the same truncated bytes, and ExifTool's XMP parser recovers the creator from them. Measure and record this shape in the parity fixtures.

4. **Where was the worst defect caught?**
   — verify

5. **What can a user do now that they couldn't before?**
   — `exif-core` users can now read the metadata of a HEIC file whose `iloc` declares a `base_offset_size` or `index_size` other than 0, 4 or 8. Before, the walker refused the whole `iloc`, and the items went unread without being counted. Now it reads exactly what ExifTool 13.55 reads on every shape measured (7,947 files at verify round 2), with one `NonstandardIlocFieldSize` issue per such field.
