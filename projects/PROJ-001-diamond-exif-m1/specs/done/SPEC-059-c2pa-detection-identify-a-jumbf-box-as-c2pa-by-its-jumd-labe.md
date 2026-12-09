---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-059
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
  to_agent: claude-sonnet-5-5      # HANDOFF-147; filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-006, DEC-008, DEC-009, DEC-010, DEC-020, DEC-023]
  constraints: [oracle-must-be-shown-red, exiftool-never-linked, test-before-implementation]
  related_specs: [SPEC-010, SPEC-012, SPEC-032, SPEC-058]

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
value_link: "exif-audit names a C2PA manifest store as c2pa, in JPEG, PNG and WebP, checked against ExifTool (STAGE-020 success criterion 4)."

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
  tokens_estimate: 550000            # M: a src detector, one RegionKind, the report name, an oracle test with records; M median 493,799, SPEC-058 took 700,262 with one fix round
  sessions:
    - cycle: build
      handoff: HANDOFF-147
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 303006
      estimated_usd: null
      duration_minutes: 58
      recorded_at: 2026-12-08
      notes: "The orchestrator records the harness token figure; the agent cannot read its own usage. Deviations: the split-store rule needed reassembly (see Handback); the five audit fuzz seeds were not added (guidance/questions.yaml spec-059-audit-seeds-vs-pinned-records). tokens_total 303,006 and duration_minutes 58 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 118 tool uses, duration_ms 3,458,028, 57.6 minutes rounded up; an interim notification while the builder waited on its own background work, so the duration may include waiting). estimated_usd null."
    - cycle: verify
      handoff: HANDOFF-148
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 185765
      estimated_usd: null
      duration_minutes: 17
      recorded_at: 2026-12-08
      notes: "Verified at b3ecb3c. tokens_total null: the orchestrator records the harness figure. Punch list of 5 S items. tokens_total 185,765 and duration_minutes 17 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 60 tool uses, duration_ms 964,497, 16.1 minutes rounded up; the agent had written 75)."
    - cycle: build
      handoff: HANDOFF-149
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 168388
      estimated_usd: null
      duration_minutes: 22
      recorded_at: 2026-12-08
      notes: "tokens_total and estimated_usd left null: the agent cannot read its own usage, the orchestrator records the harness figure. Red c7822fb8, green 6708a18b. tokens_total 168,388 and duration_minutes 22 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 49 tool uses, duration_ms 1,273,534, 21.2 minutes rounded up)."
    - cycle: verify
      handoff: HANDOFF-150
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 176231
      estimated_usd: null
      duration_minutes: 18
      recorded_at: 2026-12-08
      notes: "tokens_total left null by the verifier: the orchestrator records the harness figure. Verdict PUNCH LIST at 7462c9c: P1 to P5 closed, all gates green; 2 S items (two run-termination mutants survive; two measured split differences from ExifTool unrecorded). tokens_total 176,231 and duration_minutes 18 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 65 tool uses, duration_ms 1,040,198, 17.3 minutes rounded up; the agent had written 60)."
    - cycle: build
      handoff: HANDOFF-151
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 105538
      estimated_usd: null
      duration_minutes: 12
      recorded_at: 2026-12-08
      notes: "tokens_total and estimated_usd left null: the agent cannot read its own usage, the orchestrator records the harness figure. tokens_total 105,538 and duration_minutes 12 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 24 tool uses, duration_ms 719,534, 12.0 minutes rounded up)."
    - cycle: verify
      handoff: HANDOFF-152
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 130699
      estimated_usd: null
      duration_minutes: 19
      recorded_at: 2026-12-08
      notes: "tokens_total left null by the verifier: the orchestrator records the harness figure. Verdict APPROVED at 3f91a460: O3 and O4 killed, S1 and S8 recorded as Difference rows, all gates green, CI 28 of 28. tokens_total 130,699 and duration_minutes 19 recorded by the orchestrator from the final harness task-notification <usage> (subagent_tokens, 41 tool uses, duration_ms 1,091,006, 18.2 minutes rounded up; it includes waiting on the PR checks, which the verifier ran as part of check 5)."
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
    tokens_total: 1069627
    estimated_usd: 0.00
    session_count: 7
shipped_at: 2026-12-08
---

# SPEC-059: C2PA detection: identify a JUMBF box as C2PA by its `jumd` label in JPEG APP11, PNG `caBX` and WebP `C2PA`; audit category, finding, renderers; which presets keep it unchanged (all but `Everything`, as design §6 says); DEC-006 amendment for the detection


## Context

STAGE-020's second spec. Design §6 says a C2PA manifest is "detected … preserved by default". Today it is preserved: a JUMBF box is removed only when the policy holds `Jumbf`, which only `Everything` does, and the preview flags it as kept but able to hold every tag category. It is not detected: DEC-006 says "No C2PA detection is claimed", and the audit names every JUMBF box `jumbf`.

jysf chose on 2026-12-08 to add detection and keep today's keep-or-remove rule. The rule is written as a proposed DEC-006 amendment (2026-12-08, SPEC-059) in this design commit. It also extends DEC-020 clauses 3 and 2 and DEC-010's region names.

### Measured at design (2026-12-08, `7b10c2e`, ExifTool 13.55)

In a scratch directory I built JUMBF boxes by hand and put them in a 16×16 JPEG (APP11, `JP` + `En` + `Z`), a PNG (`caBX`) and a WebP (`VP8X` + `VP8 ` + `C2PA`). The C2PA store is a `jumb` superbox whose first child is a `jumd` box (type UUID `63327061-0011-0010-8000-00AA00389B71`, toggles 3, label `c2pa`), followed by a manifest `jumb` (`c2ma` UUID) holding a `json` box. I ran `exiftool -a -G1 -s -u -JUMBF:all -Warning` on each file:

| shape | ExifTool's first `JUMDType` | exit | the rule (DEC-006 amendment) |
|---|---|---|---|
| JPEG, C2PA store | `(c2pa)-0011-0010-800000aa00389b71` | 0 | c2pa |
| PNG `caBX`, the same box | `(c2pa)-…` | 0 | c2pa |
| WebP `C2PA`, the same box | `(c2pa)-…` | 0 | c2pa |
| JPEG, store split over two APP11 (`En` 1, `Z` 1 and 2, each repeating `LBox`/`TBox`) | `(c2pa)-…` (reassembled) | 0 | c2pa, both segments |
| JPEG, `jumb` with a `json`-type `jumd` | `(json)-…` | 0 | jumbf |
| JPEG, C2PA UUID, label `xyz` | `(c2pa)-…` | 0 | c2pa (the type decides) |
| JPEG, zero UUID, label `c2pa` | `00000000-…` | 0 | jumbf |
| JPEG, `jumd` cut to 10 bytes of UUID | none; warnings `Truncated JUMD directory`, `Unrecognized JUMBFDescr box` | 0 | jumbf |
| JPEG, `LBox` 0 | none; warnings `Invalid JUMBF segment`, `Invalid JUMBF size or missing JUMBF chunk` | 0 | jumbf |
| JPEG, `XLBox` (`LBox` 1) | ExifTool dies: `Can't use string … as a SCALAR ref` | **255** | jumbf (no oracle) |
| JPEG, `jumd` not the first child | `(c2pa)-…` | 0 | jumbf (**recorded difference**) |
| JPEG, the store inside another `jumb` | `(c2pa)-…` | 0 | jumbf (**recorded difference**) |

**Not measured at design** (AGENTS.md §12: these are estimates until the build reads them):
- a split store whose type is not C2PA;
- PNG and WebP with a `json`-type `jumd`.

The build's first live run records them. If any reads differently from the Expect column below, stop and report.

**Today's audit** (`exif-audit --json`, built at `7b10c2e`):
- Every one of these files reports `"region":"jumbf"`, category `jumbf`, severity `medium`, disposition `kept_unread`.
- The split JPEG reports two `jumbf` regions, at segments 0 and 1.

## Goal

The audit names a JUMBF box `c2pa` when it is a C2PA manifest store by the DEC-006 amendment's rule, in JPEG (including split stores), PNG and WebP, and `jumbf` otherwise. Every other behaviour is unchanged. The naming is checked against ExifTool and shown red.

## Inputs

- The DEC-006 amendment (2026-12-08, SPEC-059) at the end of `decisions/DEC-006-jpeg-segment-walk-and-issue-channel.md`. It is the rule.
- `src/jpeg/metadata.rs`: `Region::Jumbf { segment, en, z, data }` (~182) and how it is built (~816).
- `src/png/metadata.rs` (`ChunkClass::Jumbf`, ~150–173) and `src/webp/metadata.rs` (~111–155).
- `src/audit/mod.rs`:
  - `RegionKind` (`#[non_exhaustive]`, ~120);
  - where `Jumbf` regions are made: JPEG ~496, PNG ~645, WebP ~770.
- `src/audit/category.rs`: `region_category` (~215).
- `src/report/mod.rs`: `region_name` (~433), and `src/report/render_tests.rs` (~29–80).
- `src/audit/preview.rs` and `src/write/*.rs`: every `match` on `RegionKind`. They must treat `C2pa` exactly as `Jumbf`.
- The SPEC-058 oracle pattern:
  - `tests/passthrough_oracle.rs` and `tests/support/passthrough_shapes.rs` (`read_file`'s success checks, records, replay, `committed_records_match_live`, red-proofs);
  - `examples/oracle_record.rs`.
- `examples/fuzz_seeds.rs` (`audit_seeds`, ~1261).

## Outputs

| what | where |
|---|---|
| detector | `pub fn is_c2pa_store(jumbf: &[u8]) -> bool` in a new `src/audit/c2pa.rs` (re-exported from `audit`). It takes the bytes starting at the `jumb` box header and implements rule 1 exactly. Panic-free and bounds-checked under the five-lint deny set; any short or malformed input is `false`. The C2PA UUID is a named `const`. |
| region kind | `RegionKind::C2pa`. `region_category(C2pa) = Jumbf`, and `region_name(C2pa) = "c2pa"`. Every in-crate `match` on `RegionKind` handles `C2pa` as it handles `Jumbf`. |
| wiring | JPEG: a `Jumbf` region with `z == 1` whose `data` passes the detector, and the run of later same-`en` regions that DEC-006 rule 2 defines (`z` = 2, 3, … in order, each repeating the header), become `C2pa`. (Reworded at the SPEC-059 ship to match rule 2 as jysf chose it.) PNG `caBX` and WebP `C2PA`: `C2pa` when the chunk data passes. The library's `jpeg::Region`, `png` and `webp` types are unchanged; the decision is made in the audit. |
| docs | Doc comments: `Region::Jumbf`'s "No C2PA detection is claimed (DEC-006)" becomes a pointer to the amendment. `RegionKind::C2pa` and `is_c2pa_store` cite the rule. Add one README line where the audit's region kinds or JUMBF are described. |
| oracle test | `tests/c2pa_oracle.rs` plus `tests/support/c2pa_shapes.rs`: 23 code-built fixtures (table below: 15, then 8 split shapes from the verify rounds), a hand-typed `expect`, a judge, live and replay. |
| records | `tests/oracle-fixtures/exiftool-c2pa/records.txt`: a header (command lines, ExifTool version), then one `## <fixture>` section per fixture, holding `exiftool -a -G1 -s -u -JUMBF:JUMDType -Warning <file>` lines. Written by a new `oracle_record` section. |
| fuzz seeds | The `audit` target gets one C2PA seed per container and the split JPEG, through `examples/fuzz_seeds.rs`. |
| CHANGELOG | `[Unreleased] → Added`: C2PA detection. One sentence on the rule, and that the region is reported as `c2pa` while what the presets keep or remove is unchanged. |

**Fixtures and expectations.** The fixtures are code-built, and the boxes mirror the measured shapes. `ours` lists the audit's region names in segment or chunk order. `exiftool` is the class of the first `JUMDType` line: `c2pa`, `other` or `none`.

| fixture | ours | exiftool | relation |
|---|---|---|---|
| `jpeg-c2pa` | `[c2pa]` | c2pa | agree |
| `jpeg-other` | `[jumbf]` | other | agree |
| `jpeg-uuid-only` | `[c2pa]` | c2pa | agree |
| `jpeg-label-only` | `[jumbf]` | other | agree |
| `jpeg-split` | `[c2pa, c2pa]` | c2pa | agree |
| `jpeg-split-other` | `[jumbf, jumbf]` | other | agree (measured at the SPEC-059 build) |
| `jpeg-two-stores` (`En` 1 C2PA, `En` 2 json) | `[c2pa, jumbf]` | c2pa | first agrees |
| `jpeg-short-jumd` | `[jumbf]` | none (warnings) | agree |
| `jpeg-lbox0` | `[jumbf]` | none (warnings) | agree |
| `jpeg-not-first` | `[jumbf]` | c2pa | **difference** |
| `jpeg-nested` | `[jumbf]` | c2pa | **difference** |
| `png-c2pa` / `png-other` | `[c2pa]` / `[jumbf]` | c2pa / other | agree (`png-other` measured at the SPEC-059 build) |
| `webp-c2pa` / `webp-other` | `[c2pa]` / `[jumbf]` | c2pa / other | agree (`webp-other` measured at the SPEC-059 build) |
| `jpeg-split-gap` (`Z` 1, 3) | `[jumbf, jumbf]` | none (warning) | agree |
| `jpeg-two-first-parts` (`En` 1: store, then a split json box) | `[c2pa, jumbf, jumbf]` | c2pa | first agrees |
| `jpeg-split-out-of-order` (`Z` 2, then `Z` 1) | `[jumbf, jumbf]` | c2pa | **difference** (DEC-006 rule 4) |
| `jpeg-split-no-header` (`Z` 2 does not repeat the header) | `[jumbf, jumbf]` | none (warning) | agree |
| `jpeg-split-duplicate-z` (`Z` 1, 2, 2) | `[c2pa, c2pa, jumbf]` | c2pa | first agrees |
| `jpeg-split-other-en-between` (`En` 2 box between `Z` 1 and 2) | `[c2pa, jumbf, c2pa]` | c2pa | first agrees |
| `jpeg-split-duplicate-early` (`Z` 1, 2, 2, 3) | `[jumbf, jumbf, jumbf, jumbf]` | c2pa | **difference** (DEC-006 rule 4) |
| `jpeg-split-z-out-of-order` (`Z` 1, 3, 2) | `[jumbf, jumbf, jumbf]` | c2pa | **difference** (DEC-006 rule 4) |

The six before the last two were added at the SPEC-059 verify round (HANDOFF-149), the last two at verify round 2 (HANDOFF-150, fix round HANDOFF-151); all were measured with ExifTool 13.55. The judge also checks (J5) the warnings: no container warning on any fixture, and at least one JUMBF warning on a `none` row.

`jpeg-two-stores` was not measured at design; the build measured it and the record holds it. Its row says ExifTool's **first** `JUMDType` is the C2PA one. The judge compares only the first line.

## Acceptance Criteria

- [ ] **AC1. The detector** (unit tests in `src/audit/c2pa.rs`).
  - **True for:** the store, and the UUID-only store.
  - **False for:**
    - zero UUID with label `c2pa`;
    - `json` type;
    - `jumd` not first;
    - nested store;
    - `jumd` shorter than 8 + 16;
    - `jumb` `LBox` 0;
    - `LBox` 1 (`XLBox`);
    - `LBox` < 8;
    - `LBox` beyond the data;
    - `jumd` `LBox` beyond its parent;
    - empty input;
    - a `TBox` other than `jumb`.
  - A UUID differing in its last byte is false.
- [ ] **AC2. Wiring** (unit tests in `src/audit`).
  - Each container's fixture gives the region names in the table.
  - The split store names both segments.
  - A continuation segment whose `En` has no C2PA `Z` = 1 stays `jumbf`.
  - A `Z` = 2 segment that comes before its `Z` = 1 segment: name it `jumbf`, and say so in a doc comment. Measured at the round-1 verify: ExifTool reassembles it and reads c2pa, a recorded difference (DEC-006 rule 4, fixture `jpeg-split-out-of-order`).
- [ ] **AC3. Nothing else changes.**
  - For each C2PA fixture, `audit` gives the same category (`Jumbf`), severity and disposition as before.
  - Under every preset, `strip` treats each C2PA fixture exactly as the `json`-type fixture of the same container. It removes the box only under `Everything`, and records the removal as `RemovalKind::Jumbf`, category `Jumbf`.
  - The preview's counts are equal.
  - A test asserts this over the five presets and the C2PA fixtures `jpeg-c2pa`, `jpeg-split`, `png-c2pa` and `webp-c2pa`.
- [ ] **AC4. Reports.**
  - JSON, text and CSV render `c2pa` for a `C2pa` region.
  - `render_tests.rs`'s region list includes it.
  - The JSON schema test, if one pins region names, is updated and still passes.
- [ ] **AC5. Oracle.**
  - `c2pa_oracle_live` (honours `DIAMOND_EXIF_REQUIRE_ORACLE`) reads all 23 fixtures. `read_file` follows SPEC-058's success rule: exit 0, empty stderr, and `-s3 -FileTypeExtension` equal to the file's extension. Any failure is an `Err`.
  - The judge checks, per fixture:
    - (J1) our names equal `ours`;
    - (J2) ExifTool's first `JUMDType` class equals `exiftool`;
    - (J3) for every "agree" row, `ours[0] == c2pa` ⇔ class `c2pa`;
    - (J4) for every "difference" row, ours is `jumbf` and the class is `c2pa`.
  - Warnings are recorded, not judged.
  - `c2pa_records_replay` judges the committed record with no ExifTool.
  - `committed_records_match_live` requires the record to equal a fresh recording.
  - `just oracle-record` reports `wrote the c2pa record`, a second run changes nothing, and no other record changes.
- [ ] **AC6. Shown red, one test per check**, each editing a copy of the record text in memory, each with its control:
  - J2: `jpeg-c2pa`'s type changed to `(json)…`;
  - J2: `jpeg-other`'s changed to `(c2pa)…`;
  - J4: `jpeg-not-first`'s changed to `(json)…`;
  - J2: a `JUMDType` added to `jpeg-short-jumd`.

  J1 and J3 are shown red by unit tests that hand the judge a wrong `ours` list.
- [ ] **AC7. Library mutants, in the handback.** In a scratch copy, not committed, each of these must make a named test fail:
  - **M1:** detect by label `c2pa`, not UUID;
  - **M2:** compare only the UUID's first 4 bytes;
  - **M3:** search every child, not only the first;
  - **M4:** search nested superboxes;
  - **M5:** do not carry the name to `Z` > 1 segments;
  - **M6:** carry it to every `Z` > 1 segment whatever its `En`;
  - **M7:** accept `LBox` 0.

  Quote each failure's first line.
- [ ] **AC8. Gates.**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (0 `SKIP` lines);
  - `just lint`, `just lint-fuzz`, stable clippy, `cargo fmt --check`;
  - the 60 s smoke of `audit` and `jpeg_segments` with the new seeds;
  - `just validate`.

  `fuzz/Cargo.lock` is unchanged. No existing record changes.
- [ ] **AC9. DEC and CHANGELOG.** The DEC-006 amendment is as written at design. Any wording change goes in the handback, for jysf. There is one CHANGELOG entry.

## Failing Tests

Written first:
- **`src/audit/c2pa.rs` unit tests:** AC1. Red with a stub returning `false`: the true cases fail.
- **`src/audit` wiring tests:** AC2. Red: everything is `jumbf`.
- **`tests/c2pa_oracle.rs`:**
  - `c2pa_oracle_live` and `c2pa_records_replay` (red: our names are all `jumbf`);
  - `committed_records_match_live`;
  - the AC6 red-proofs;
  - `nothing_else_changes` (AC3, green from the start; it is the guard).
- **`src/report/render_tests.rs`:** `c2pa` in the region list (red until `region_name` has it).

## Non-Goals

- Parsing, validating or extracting a manifest. Detection inside Exif (0xCD41) or XMP. HEIC (the walker is SPEC-060; a HEIC C2PA item can follow there).
- Changing which presets keep a store, its severity, or the may-hold relation.
- Supporting `LBox` 0 or `XLBox` stores (no oracle).

## Notes for the Implementer

- Box header: `LBox` (u32 BE), `TBox` (4 bytes). The `jumd` payload starts with the 16-byte type UUID. Read nothing past the UUID.
- JPEG XT split: every APP11 segment of a box repeats `LBox` and `TBox` after `JP`/`En`/`Z`. Only `Z` = 1 is examined. `Region::Jumbf::data` already starts after the 6-byte `En`/`Z` header.
- The same box bytes can be used in all three containers; `oracle_png` and `oracle_webp` have chunk builders.
- ExifTool exits 0 on the short-`jumd` and `LBox` 0 fixtures, with warnings on stdout (`-Warning`). That is a successful read with no `JUMDType`. Do not add an `XLBox` fixture to the oracle test: ExifTool exits 255 on it.
- A fixture ExifTool reads differently from its row: stop and report. Do not change the row to match.
- Never pass `-m` to ExifTool; ExifTool is run, never read.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Measure the whole family of shapes a rule acts on, not only the ones I expected to matter. I measured 12 single-segment and one split shape at design. The split rule then took two more verify rounds:
   - Round 1 found the code and DEC-006 rule 2 disagreeing on continuations, and three unmeasured split shapes.
   - Round 2 found two more split shapes and two run-end mutants no test killed.

   Writing rule 2 as a precise run definition at design, and measuring its break cases (gap, duplicate, no header, new `Z` = 1, out of order) then, would likely have saved both fix rounds.

2. **Does any template, constraint, or decision need updating?**
   — DEC-006 gained its 2026-12-08 amendment. It is proposed, and accepted when this PR merges. Rule 2's run wording and rule 4's five recorded differences were jysf's choices during verify. For the STAGE-020 close's signals walk:
   - `design-must-measure-every-number-it-states` (codified at STAGE-014) has a near relative here, for populations of input shapes rather than numbers: the split shapes were a population the rule acts on, measured only in part. That is a second data point for the codified rule's "every population it acts on" clause. It is not a new signal.
   - A new candidate: a rule that ends a sequence at a break needs a test with a valid element after the break, or "end" and "skip" cannot be told apart (O3 and O4). N=1.
   - `a-rule-stated-in-prose-needs-its-own-test`: rule 2's prose and the code disagreed at round 1. N=3 if the close agrees it is the same pattern.

3. **Is there a follow-up spec I should write now before I forget?**
   — Yes, chosen by jysf (2026-12-08, `spec-059-audit-seeds-vs-pinned-records`). Add C2PA seeds (one per container, plus a split JPEG) to `fuzz/seeds/audit`, and re-record and re-pin the inventory and budget records the seed set feeds. Size S. It goes in the STAGE-020 backlog.
   - Optional, offered by the round-3 verifier: an oracle fixture shaped `Z` 1 a, 3 c, 2 rest, which would also kill O4 through replay. It is small enough to fold into the seeds spec.

4. **Where was the worst defect caught?**
   — verify

5. **What can a user do now that they couldn't before?**
   — Before, `exif-audit` reported every JUMBF box as `jumbf`. After, it names a C2PA manifest store `c2pa` in JPEG (including split stores), PNG and WebP, checked against ExifTool 13.55 on 23 fixtures with 5 recorded differences. What each preset keeps or removes is unchanged.
