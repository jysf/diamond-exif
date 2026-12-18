---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-066
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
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
  decisions: [DEC-001, DEC-005, DEC-020, DEC-026]  # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-061, SPEC-062, SPEC-063]  # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []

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
  tokens_estimate: 500000
  sessions:
    - cycle: build
      handoff: HANDOFF-191
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 183736
      estimated_usd: null
      duration_minutes: 100
      recorded_at: 2026-12-18
      notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 183736, duration_ms 5970590 (99.5 min, rounded up to 100). pr is null per the handoff; PR #112 is already open on this branch and was not touched."
    - cycle: verify
      handoff: HANDOFF-192
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 200283
      estimated_usd: null
      duration_minutes: 23
      recorded_at: 2026-12-18
      notes: "Approved at 7826eeba (code tip 9070a5d5). Recorded by the orchestrator from the final task-notification usage: subagent_tokens 200283, duration_ms 1324658 (22.1 min, rounded up to 23). Three non-blocking ship notes (N1 AC6 wording, N2 handback wording, N3 TIFF refusal offset); no punch items."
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
    tokens_total: 384019
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-18
---

# SPEC-066: TIFF engine: an IFD that ends at the data end without its next-IFD pointer

## Context

STAGE-020 (PROJ-001). The SPEC-061 verify (round 3) and the SPEC-062 design (2026-12-16) measured that a TIFF whose IFD0 table ends exactly at the end of the data, without its 4-byte next-IFD pointer, is read by ExifTool 13.55 in TIFF, JPEG APP1, PNG `eXIf`, WebP `EXIF` and HEIC `Exif`, while the TIFF engine fails it with `Truncated`: the audit reports the file unreadable. The same at the end of an Exif sub-IFD drops that sub-IFD with an issue. Both are flagged, never hidden, but both read less than ExifTool. jysf chose (2026-12-16) to fix it in its own spec after SPEC-063, with a DEC-001 amendment, since it touches every container's parity. The one recorded instance is `heic-ifd0-without-next-pointer` (question `heic-tiff-ifd-without-next-pointer`, three `KNOWN_DIVERGENCES` entries).

## Decided at design (2026-12-18)

- **Read and flag (jysf: "Read and flag").** An IFD whose entry table is whole and is followed by exactly **0 or 2** bytes before the end of the data is read: its entries are kept, its `next()` is 0 (the chain ends there, the 2 bytes are never followed), and the walk records one non-halting `ParseIssue` for it. The issue makes the container not clean, so the audit reports the file as `issues` (not `unreadable`, not `ok`), `parse_strict` still fails, and the writer refuses the block as not clean through its existing `is_clean` gate (no writer change).
- **1 or 3 trailing bytes stay a failure**, exactly as today: `Truncated` on the pointer, decided before any entry is decoded (O(1)); IFD0 fatal, any other IFD omitted with an issue. ExifTool rejects these too (`Illegal IFD0 directory size`), so parity holds by both reading nothing.
- **The issue.** A new `Error::NextIfdPointerMissing { at: usize, len: usize }`: `at` is the offset where the 4-byte word should start (the end of the entry table), `len` the bytes of it present (0 or 2). The `ParseIssue` has `link: Link::Next`, `from_ifd` = the index of the IFD that lacks the word (always a recorded IFD), and `offset: None` (the pointer value could not be read). It does not halt the walk: the IFD's sub-IFD pointers (Exif, GPS, Interop, SubIFDs) are still followed.
- **`Ifd::table_range()` is the bytes actually in the input** for such an IFD: the count word, the entries, and the 0 or 2 bytes present (so the fuzz invariant "every IFD of an `Ok` container lies within the input" still holds). `Ifd::next_at()` is `None` when the 4-byte word is not whole. Every other IFD is unchanged (`table_range` ends 4 bytes after the entries, `next_at` is `Some`).
- **The order of checks in `read_ifd`** stays cheap for a failure: count word, table bounds, entry budget, then the trailing bytes (0 or 2: missing; 1 or 3: `Truncated`; 4 or more: read the word), and only then entries are decoded.
- **The HEIC cost bound.** `failed_tiff_parses_cost_o1` relies on a TIFF whose 65,535-entry IFD0 ends at the data end failing before its entries are decoded. That TIFF now parses. The test keeps its purpose with a **3-byte** remainder (still a pointer-level `Truncated`, O(1)); a new test pins the new cost: the same 21,800 items over a 0-byte-remainder TIFF give 16 parsed blocks (`MAX_HEIC_EXIF_BLOCKS`) and the rest refused by the cap (`unread_items` = 21,784), within the time bound its sibling tests use.
- **The DEC.** A DEC-001 amendment (proposed, accepted on merge) replaces "IFD0 whose ... trailing next-word is past the end of input is fatal" with the rule above and records the measurement.

## Measured at design (ExifTool 13.55, 2026-12-18, on `25fe924e`)

Generated shapes (`/private/tmp/claude-501/spec066d/gen.py`, `gen2.py`): a TIFF whose IFD0 (`Make`, `Model`, `Orientation`, inline), whose ExifIFD (`ExifVersion`, `ExifImageWidth`) or whose IFD1 (`Compression`, `XResolution`) ends at the data end with 0–4 trailing bytes of next-IFD word, little- and big-endian, as a bare TIFF, in JPEG APP1, PNG `eXIf` and WebP `EXIF` (120 files), plus an odd-offset IFD0 and three 2-byte words that name an earlier IFD.

| Trailing bytes | ExifTool 13.55 (all four containers, both byte orders) | exif-core today |
|---|---|---|
| 0 | reads the IFD, no warning | IFD0: `unreadable`; sub-IFD/IFD1: omitted, `issues` |
| 1 | `Warning: Illegal IFD0 directory size (N entries)` (or `ExifIFD`/`IFD1`), reads nothing of it | same failure (parity) |
| 2 | reads the IFD, no warning; the 2 bytes are never followed (a 2-byte word naming a real earlier IFD reads nothing more) | as for 0 |
| 3 | as for 1 | same failure (parity) |
| 4 | reads it (the normal case) | reads it |

The rule depends on the trailing byte count only: an IFD0 at an odd offset (so the file length's parity flips) gives the same 0/2 read, 1/3 reject.

## Goal

The TIFF engine reads an IFD whose table is whole and ends 0 or 2 bytes before the end of the data, as ExifTool does, ending the chain there with a non-halting `NextIfdPointerMissing` issue; parity with ExifTool holds for that shape in TIFF, JPEG, PNG, WebP and HEIC; the HEIC divergence entries for it are gone; no existing ExifTool record changes.

## Non-Goals

- Any other tolerant-walk rule of DEC-001 (a table cut inside an entry stays fatal or omitted as today).
- Following a 2-byte word, or reading a 1- or 3-byte one.
- HEIC-specific item rules (DEC-025, DEC-026).
- Writer support for such blocks: the writer refuses them as not clean (measured: the `is_clean` gate); editing them is not in scope.
- A new `Link` variant, a new audit category or CLI flag; a release.

## Inputs

- DEC-001 (this spec amends it), DEC-005 (`IfdKind`, `Link`), DEC-020 (audit health), DEC-025/026 (HEIC block cap).
- `src/tiff/mod.rs` (`read_ifd`, `Container::parse` IFD0 path, `follow`, `Ifd::table_range`, `Ifd::next_at`), `src/tiff/issue.rs`, `src/error.rs` (`Error`, its `Display`).
- `tests/support/oracle_tiff.rs`, `oracle_jpeg.rs`, `oracle_png.rs`, `oracle_webp.rs`, `oracle_heic.rs` (fixture builders and the replays), `tests/support/oracle.rs` (`KNOWN_DIVERGENCES`), `tests/heic_oracle.rs` (`TIFF_GAP` lists, the expectation table row at line 1298), `tests/heic_metadata.rs::failed_tiff_parses_cost_o1`, `tests/support/heic_item_shapes.rs::late_failing_tiff_items`, `guidance/questions.yaml` (`heic-tiff-ifd-without-next-pointer`).
- The `tiff_ifd` fuzz target and `fuzz/seeds/tiff_ifd`.

## Outputs

- **`src/error.rs`:** `Error::NextIfdPointerMissing { at, len }` with a `Display` naming the offset and the bytes present.
- **`src/tiff/mod.rs`:** the rule in `read_ifd` (it returns whether the word was missing, and how many bytes were present); IFD0 and `follow` record the issue after pushing the IFD; `table_range`/`next_at` as decided; docs on `read_ifd`, `Ifd::next`, `table_range`, `next_at`.
- **Fixtures and records (new only):** per container, the four shapes `ifd0-next-missing` (LE, 0 bytes), `ifd0-next-two-bytes` (BE, 2 bytes), `exif-ifd-next-missing` (LE, 0 bytes, the ExifIFD last in the data) and `ifd0-next-three-bytes` (LE, 3 bytes: both sides read nothing), named in each family's convention (`jpeg-…`, `png-…`, `webp-…`, unprefixed for TIFF), plus `heic-ifd0-next-two-bytes` beside the existing HEIC one; records written by `just oracle-record`, every existing record byte-identical.
- **Divergences:** the three `heic-ifd0-without-next-pointer` entries removed from `KNOWN_DIVERGENCES` and the `TIFF_GAP` lists of `tests/heic_oracle.rs`; its expectation row changes from fatal to read-with-issue; the question answered.
- **Fuzz:** the four TIFF shapes added as `tiff_ifd` seeds (and to whatever other target's seed script copies TIFF seeds), `tests/fuzz_layout.rs` pins updated; the `tiff_ifd` model's invariants accept the new issue (an IFD with it lies within the input, its `next()` is 0).
- **Docs:** the DEC-001 amendment; README only if it lists the fatal shapes. No CHANGELOG entry.

## Acceptance Criteria

- [x] **AC1 The rule.** For each of IFD0, an ExifIFD and IFD1, both byte orders: with 0 or 2 trailing bytes the IFD is recorded with all its entries, `next() == 0`, and exactly one `NextIfdPointerMissing { at, len }` issue with `at` = end of its table, `len` = 0 or 2, `link == Link::Next`, `from_ifd` = its index, `offset == None`; with 1 or 3 trailing bytes the result is exactly today's (IFD0 `Err(Truncated)`; another IFD omitted with a `Truncated` issue); with 4 bytes nothing changes.
- [x] **AC2 No halt, no follow.** The IFD's own sub-IFD pointers are followed (an IFD0 with 0 trailing bytes and an ExifIFD pointer yields the ExifIFD); a 2-byte remainder that would name an earlier IFD is not followed.
- [x] **AC3 Ranges.** `table_range()` of such an IFD ends at the end of the data and lies within it; `next_at()` is `None`; every other IFD's ranges are unchanged (existing tests pass untouched).
- [x] **AC4 Strict and clean.** `parse_strict` returns `Err(NextIfdPointerMissing { .. })`; `is_clean()` is false.
- [x] **AC5 Parity.** In TIFF, JPEG, PNG, WebP and HEIC, the new fixtures' replays agree with their records with no divergence entry; `heic-ifd0-without-next-pointer` agrees with its existing record with its three `KNOWN_DIVERGENCES` entries and `TIFF_GAP` lists removed; every existing record is byte-identical (`just oracle-record` leaves `git status` clean apart from the new records). Each new parity test is shown red (the rule reverted in a scratch copy, or a record perturbed, per the family's red-proof convention).
- [x] **AC6 Audit and writer.** The audit of each container's 0-byte IFD0 shape has status `issues` (with its existing exit code), with its `camera_model` finding, not `unreadable`; `strip()` of each container's shape (JPEG, PNG, WebP, TIFF) behaves as for today's not-clean block: the entry-editing policies (`Gps`, `GpsAndDevice`, `AllPii`) refuse (`BlockNotClean` or that container's existing refusal for an unclean block) writing no bytes, `All`/`Everything` drop a JPEG/PNG/WebP Exif region whole without reading it (no TIFF block is written back), and TIFF refuses under every policy; no writer source changes. *(Wording narrowed at ship from "refuses ... writing no bytes" for every policy, after verify round 1 measured all five presets on the 16 shapes at the tip and at `25fe924e` with identical results.)*
- [x] **AC7 Cost.** `failed_tiff_parses_cost_o1` passes with a 3-byte remainder; the new 0-byte test gives 16 blocks and `unread_items() == 21_784` within its bound.
- [x] **AC8 No panic.** `just fuzz-smoke tiff_ifd` (and `exif_block`) 60 s clean with the new seeds.
- [x] **AC9 Gates.** `just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, stable clippy, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (0 `SKIP`), `just mutation-oracle`, `just oracle-record` idempotent, `just validate`, `just cost-audit`.

## Failing Tests

Measured at design by applying the bare rule (0 or 2 trailing bytes read, no issue) in a scratch clone of `25fe924e` and running the whole suite: exactly these nine existing tests pin the old rule. Each is updated to the new rule, not deleted; with the issue added, re-run the suite and report any further test that moves.

- **`src/tiff/mod.rs`:**
  - `ifd0_with_its_next_word_cut_off_is_still_fatal` (line ~1138) → split: with 0 or 2 trailing bytes IFD0 is read with one `NextIfdPointerMissing` issue (AC1); with 1 or 3 it is still `Err(Truncated)`. Rename to say both.
  - `a_bad_subifd_is_omitted_atomically` (line ~1450) cuts all 4 bytes of the sub-IFD's word, which is now the read shape: cut 1 or 3 bytes instead (still omitted atomically), and add the 0-byte case to the new tests.
- **`tests/heic_metadata.rs`:** `failed_tiff_parses_cost_o1` → 3-byte remainder (AC7); new `pointerless_tiff_items_are_capped` (0-byte remainder: 16 blocks, `unread_items() == 21_784`, timed like its siblings). Measured: the bare rule gives 16 blocks in under 0.5 s.
- **`tests/heic_oracle.rs`:** `replay_heic_records_are_clean_on_an_unmodified_reading`, `live_heic_parity_on_fixtures`, `a_divergence_that_stops_being_one_fails`, `every_divergence_where_exiftool_reads_more_is_counted_in_unread_items`, `warning_table_pins_our_issue_kinds_beside_exiftools_warnings` (the expectation row for `heic-ifd0-without-next-pointer`: from `fatal` to read with the new issue kind) → the three `KNOWN_DIVERGENCES` entries and the `TIFF_GAP` lists are removed, and each test passes on the real reading.
- **`tests/heic_mutation_oracle.rs`:** `controls_are_green` → passes once the stale divergence entries are gone (no change to the test itself expected).

New tests (red first, against the unchanged engine):

- **`src/tiff/mod.rs`:** `a_table_ending_at_the_data_end_is_read_and_flagged` (IFD0, ExifIFD, IFD1 × LE/BE × 0/2 bytes: AC1, AC3, AC4); `one_or_three_trailing_bytes_still_fail` (AC1); `a_missing_next_word_does_not_halt_the_walk` (IFD0 with 0 bytes and an ExifIFD pointer: the ExifIFD is read; AC2); `a_two_byte_word_is_never_followed` (AC2).
- **`src/error.rs`:** the `Display` of `NextIfdPointerMissing`.
- **Per family oracle tests** (TIFF, JPEG, PNG, WebP, HEIC): the new fixtures replay clean against their records, live variants gated as their siblings; each shown red.
- **Audit and writer:** `a_pointerless_ifd0_is_audited_with_issues_not_unreadable` (each container); `strip_refuses_a_pointerless_block` (JPEG, PNG, WebP, TIFF).
- **`tests/fuzz_layout.rs`:** seed pins.

## Notes for the Implementer

- Read `AGENTS.md` first. The rule is one branch in `read_ifd`; keep the "decide before decoding entries" order (the comment above `read_u32` explains why the HEIC reader needs failures O(1)).
- `read_ifd` is called from two places: the IFD0 path in `Container::parse` (no `follow`) and `follow`. Both must push the IFD before pushing its issue, so `from_ifd` is a recorded index.
- `table_range` is used by the writer (`src/write/exif.rs`, `src/write/jpeg.rs:484`) on clean blocks only; the writer refuses an unclean block first. Show that with the strip tests; do not touch writer source.
- Fixture builders: reuse each family's helpers (a JPEG fixture needs a real SOS like its siblings, unlike the design's raw files). Records only through `just oracle-record`.
- Do not read ExifTool's source; run it (13.55, `alarm 30`, never `-m`).

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Measure every writer policy, not only the refusing ones, before writing a writer AC. AC6 said `strip()` refuses "writing no bytes" for each container; verify measured all five presets on the 16 shapes at the tip and at `25fe924e` and found `All`/`Everything` drop a JPEG/PNG/WebP Exif region whole (identical before and after), so the AC was narrowed at ship. Mutating at design (applying the bare rule in a scratch clone and running the suite) worked again: the nine flipping tests and the HEIC cost risk were known before the build, and no surprise test moved.

2. **Does any template, constraint, or decision need updating?**
   — The DEC-001 amendment (clauses 1–5) stands as written, accepted on merge. No template change. Signals for the STAGE-020 close: "measure at design by mutating and printing" gains an instance (N=3); "measure both writer layouts" gains a sibling, "measure every writer policy" (N=2 with it).

3. **Is there a follow-up spec I should write now before I forget?**
   — No. One non-blocking note: for the bare TIFF `exif-ifd-next-missing` shape the writer's refusal offset moved from 38 to 0, because the new issue has `offset: None` and `src/write/tiff.rs:49` falls back to 0 (same refusal, a less specific location; verify N3). Recorded for the STAGE-020 close, not a spec.

4. **Where was the worst defect caught?**
   — design

5. **What can a user do now that they couldn't before?**
   — Before, a file whose Exif IFD0 ends at the data end without its next-IFD pointer was reported `unreadable` and its sub-IFD counterpart lost its tags; now both are read as ExifTool 13.55 reads them (0 or 2 trailing bytes), reported as `issues` with their findings (for example `camera_model`), in TIFF, JPEG, PNG, WebP and HEIC, and the three HEIC divergence entries for this shape are gone.

### Changed at ship (verify round 1 notes)

- AC6 wording narrowed to the measured per-policy behaviour (N1).
- HANDOFF-191's explanation of why `strip_refuses_a_pointerless_block` passed in red corrected with an orchestrator note (N2).
- N3 (TIFF refusal offset 38 → 0) recorded above, no change.
