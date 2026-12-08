---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-058
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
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
  to_agent: claude-sonnet-5-5      # HANDOFF-143; filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-009, DEC-021, DEC-022, DEC-023]
  constraints: [oracle-must-be-shown-red, exiftool-never-linked, test-before-implementation]
  related_specs: [SPEC-020, SPEC-022, SPEC-031, SPEC-037, SPEC-038, SPEC-053]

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
value_link: "What each preset does to an ICC profile and an IPTC block, in every writable container, is pinned by ExifTool and shown red (STAGE-020 success criterion 5)."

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
  tokens_estimate: 350000            # S, test-only: one test file, one recorder section, 4 records; repo S median 353,313
  sessions:
    - cycle: build
      handoff: HANDOFF-143
      agent: claude-sonnet-5-5
      interface: other
      basis: estimate
      tokens_total: 205042
      estimated_usd: null
      duration_minutes: 19
      recorded_at: 2026-12-08
      notes: "tokens_total left null: the orchestrator records the harness figure. M4 needed the JPEG self-check disabled to reach the judge; see Deviations. tokens_total 205,042 from the final harness task-notification <usage> (subagent_tokens, 76 tool uses), which superseded the interim 203,504 (1,135,645 ms). duration_minutes 19 (the interim 1,135,645 ms, 18.9 minutes rounded up, the working time): the final duration_ms of 2,226,355 includes the builder idling on its own background test run after it had reported. Replaces the builder estimate of 75 minutes. estimated_usd null."
    - cycle: verify
      handoff: HANDOFF-144
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 170637
      estimated_usd: null
      duration_minutes: 15
      recorded_at: 2026-12-08
      notes: "tokens_total null: a delegated verifier has no transcript or /cost figure of its own; the orchestrator records the harness figure. Verdict PUNCH LIST, 2 items, both S, test-only. tokens_total 170,637 and duration_minutes 15 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 52 tool uses, duration_ms 896,308, 14.9 minutes rounded up). estimated_usd null."
    - cycle: build
      handoff: HANDOFF-145
      agent: claude-sonnet-5-5
      interface: other
      basis: estimate
      tokens_total: 188464
      estimated_usd: null
      duration_minutes: 12
      recorded_at: 2026-12-08
      notes: "tokens_total null: a delegated implementer has no transcript or /cost figure of its own; the orchestrator records the harness figure. P1 needed a third ExifTool run (-s3 -FileTypeExtension) because ExifTool exits 0 with empty stderr on a text file named .jpg; see Deviations. tokens_total 188,464 and duration_minutes 12 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 167 tool uses, duration_ms 676,721, 11.3 minutes rounded up). estimated_usd null."
    - cycle: verify
      handoff: HANDOFF-146
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 136119
      estimated_usd: null
      duration_minutes: 14
      recorded_at: 2026-12-08
      notes: "Approved at 78d218f (code tip 68faadb). tokens_total is null: a delegated verifier has no transcript or cost figure; the orchestrator records the harness figure. tokens_total 136,119 and duration_minutes 14 recorded by the orchestrator from the final harness task-notification <usage> (subagent_tokens, 40 tool uses, duration_ms 819,047, 13.7 minutes rounded up; it superseded an interim 124,848), replacing the verifier estimate of about 70 minutes. estimated_usd null."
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
    tokens_total: 700262
    estimated_usd: 0.00
    session_count: 5
shipped_at: 2026-12-08
---

# SPEC-058: IPTC and ICC passthrough check: measure what each preset does to an ICC profile and an IPTC block in JPEG, TIFF, PNG and WebP (existing strip sweeps may already cover part; measure first), and add the missing oracle-checked, red-proofed cases


## Context

STAGE-020's first spec (M1e, design §12: "IPTC + ICC passthrough"). DEC-009 says what each preset does to the two blocks: `Icc` is removed only by `Everything`; `Iptc` by `All` and `Everything`. DEC-021 clause 4 adds a PNG rule: a `Raw profile type …` text chunk is an opaque carrier, removed by every preset (`removes_carriers`, `src/policy.rs:218`, through `png_chunk_rule`'s `RawProfile` arm, `src/policy.rs:288`), so PNG's IPTC goes under `Gps` too. WebP has no IPTC carrier.

### Measured at design (2026-12-08, `6b23b09`, Rust 1.90.0, ExifTool 13.55)

**Behaviour.** In a scratch crate I made one file per container from a generated 16×16 image (`sips`, `cwebp`). ExifTool wrote into each the repo's hand-built ICC profile (the bytes of `tests/support/oracle_png.rs` `icc_profile()`, `desc` = `abcd`), `IPTC:Keywords=kwd`, `IPTC:By-line=byme` and `GPSLatitude=10`. I stripped each with `exif_core::strip` under the five presets (20 outputs) and read every output with ExifTool:

| container | Gps | GpsAndDevice | AllPii | All | Everything |
|---|---|---|---|---|---|
| JPEG | ICC = · IPTC kept | ICC = · IPTC kept | ICC = · IPTC kept | ICC = · IPTC gone | ICC gone · IPTC gone |
| TIFF | ICC = · IPTC kept | ICC = · IPTC kept | ICC = · IPTC kept | ICC = · IPTC gone | ICC gone · IPTC gone |
| PNG | ICC = · IPTC gone | ICC = · IPTC gone | ICC = · IPTC gone | ICC = · IPTC gone | ICC gone · IPTC gone |
| WebP | ICC = · (no IPTC) | ICC = · (no IPTC) | ICC = · (no IPTC) | ICC = · (no IPTC) | ICC gone · (no IPTC) |

- "ICC =" means `exiftool -b -ICC_Profile` returned bytes whose SHA-1 equals the source profile's (`883b280960…`), and `ProfileDescription` reads `abcd`. "kept" means `Keywords` and `By-line` read the source values.
- GPS was gone in all 20 outputs.
- ExifTool writes WebP with no IPTC (it reports none in the source). ExifTool writes PNG IPTC as a `zTXt` `Raw profile type iptc` (it warns `[minor] Creating non-standard IPTC in PNG`), and reads it back.
- The library's code agrees with DEC-009 and DEC-021 in every cell. **This spec adds tests, not fixes.**

**Coverage today** (read-only survey of `tests/`):
- ICC "kept" is judged by ExifTool in JPEG (replayed `exiftool-strip` records, `strip_oracle.rs:156`), TIFF (`strip_tiff_oracle.rs`), PNG and WebP (`strip_png_webp_oracle.rs:476`).
- The gaps:
  1. Byte identity of the kept profile is never checked by ExifTool, only group presence or values.
  2. The JPEG records have no `GpsAndDevice` section, and the TIFF records have no `All` section.
  3. PNG's raw-profile IPTC outcome has never been read by ExifTool (only our own bytes, `strip_png.rs:922`).
  4. No IPTC red-proof exists in any container, and the only ICC red-proof is JPEG's `comparator_is_red_when_icc_is_missing` (`strip_oracle.rs:761`).

## Goal

One oracle test pins the table above: for four fixtures (JPEG, TIFF, PNG, WebP) carrying the same ICC profile, IPTC and GPS, and the five presets, ExifTool reads the ICC profile byte for byte and the IPTC values as DEC-009 and DEC-021 say, live and from committed records. Each rule in the table is shown red.

## Inputs

- `src/policy.rs` (`StripPolicy::PRESETS`, `spec`, `removes_carriers`, `png_chunk_rule`); DEC-009, DEC-021 clause 4, DEC-022.
- Fixture helpers: `tests/support/oracle_png.rs` (`icc_profile`, `iccp`, `raw_profile_body`, chunk builders), `tests/support/oracle_jpeg.rs` (`icc_app2`), `tests/support/strip_shapes.rs` (APP13 builder, ~296–308), `tests/support/tiff_shapes.rs` (the `stripped` shape's ICC and IPTC tags, ~311–359), `tests/support/oracle_webp.rs`.
- `tests/support/tools.rs` (`run_exiftool_raw`, `decode_lossless`, the require-oracle convention); `examples/oracle_record.rs` (how a section is recorded and how `just oracle-record` reports it).

## Outputs

| what | where |
|---|---|
| fixtures | `tests/support/passthrough_shapes.rs`: `fn fixtures() -> Vec<(&'static str, Vec<u8>)>`, four entries `jpeg`, `tiff`, `png`, `webp`, built in code. Each carries the ICC profile `oracle_png::icc_profile()` (JPEG APP2 `ICC_PROFILE`, TIFF tag 0x8773, PNG `iCCP`, WebP `ICCP` with `VP8X` flag), an Exif block with `GPSLatitude`, and IPTC IIM `2:25 Keywords = kwd` and `2:80 By-line = byme` (JPEG APP13 Photoshop 8BIM 0x0404, TIFF tag 0x83BB, PNG `zTXt` `Raw profile type iptc` via `raw_profile_body`; none in WebP). |
| expectation table | `passthrough_shapes::expect(container, preset) -> Expect { icc_kept: bool, iptc_kept: Option<bool> }`, typed by hand from the table above (`None` = the container has no IPTC). A doc comment cites DEC-009 and DEC-021 clause 4. |
| ExifTool reading | two runs per file: `exiftool -a -G1 -s -n -u -t -ICC_Profile:ProfileDescription -IPTC:Keywords -IPTC:By-line -GPS:GPSLatitude <file>` (decoded with `decode_lossless`), and `exiftool -b -ICC_Profile <file>` (raw bytes, compared as bytes). |
| judge | `passthrough_shapes::judge(container, preset, reading, source_reading) -> Result<(), String>`. Every failure names container, preset and rule. |
| records | `tests/oracle-fixtures/exiftool-passthrough/{jpeg,tiff,png,webp}.txt`: a header with the command lines and ExifTool version, then `## source` and one `## <preset name>` section per preset, each holding the run-1 lines and one `icc-hex\t<hex or empty>` line. Written by a new section of `examples/oracle_record.rs`. |
| tests | `tests/passthrough_oracle.rs` (see Failing Tests). |
| CHANGELOG | `[Unreleased] → Added`, one entry. |

## Acceptance Criteria

- [ ] **AC1. Fixtures read as intended.** For each source fixture, ExifTool reads `ProfileDescription` = `abcd`, `-b -ICC_Profile` returns exactly `oracle_png::icc_profile()`, and `GPSLatitude` = 10. JPEG, TIFF and PNG read `Keywords` = `kwd` and `By-line` = `byme`; WebP reads no IPTC tag. A fixture that ExifTool does not read this way is a design gap to report in the handback, not a test to loosen.
- [ ] **AC2. The rules**, each in `judge` and checked over all 20 outputs:
  - **R1 ICC kept:** where `icc_kept` holds, the `-b -ICC_Profile` bytes equal the source's, and `ProfileDescription` equals the source's.
  - **R2 ICC removed:** under `Everything`, no `ICC_Profile` line and empty `-b` output.
  - **R3 IPTC kept:** where `iptc_kept == Some(true)`, `Keywords` and `By-line` equal the source's.
  - **R4 IPTC removed:** where `iptc_kept == Some(false)` (JPEG and TIFF under `All` and `Everything`; PNG under every preset), no `IPTC` line.
  - **R5 no IPTC:** where `iptc_kept == None` (WebP), no `IPTC` line in source or output.
  - **R6 control:** no `GPS` line in any output, so every preset is shown to have acted.
- [ ] **AC3. Live.** `passthrough_grid_live` strips each fixture under each preset, runs ExifTool and judges all 20 outputs. It honours `DIAMOND_EXIF_REQUIRE_ORACLE` (prints `SKIP` and passes without ExifTool, fails when the variable is `1`).
- [ ] **AC4. Replay.** `passthrough_records_replay` reads the four committed records and judges every section with no ExifTool. `just oracle-record` writes the four records and reports `wrote 4 passthrough records`. A second run changes nothing, and nothing outside `tests/oracle-fixtures/exiftool-passthrough/` changes.
- [ ] **AC5. Shown red, one test per rule.** Each test edits a copy of one committed record's text in memory and requires `judge` to fail naming the container, preset and rule:
  - R1: flip one hex digit of `icc-hex` (png, `gps`);
  - R2: copy the source's ICC lines into `everything` (webp);
  - R3: delete the `Keywords` line from `all_pii` (jpeg);
  - R4a: add the source's `Keywords` line to `all` (tiff);
  - R4b: add the source's `Keywords` line to `gps` (png);
  - R5: add an `IPTC` line to `gps` (webp);
  - R6: add the source's `GPSLatitude` line to `gps_and_device` (jpeg).

  Each also runs the unedited text through `judge` and requires `Ok` (the control).
- [ ] **AC6. Library mutants, in the handback.** In a scratch copy, not committed, each of these makes `passthrough_grid_live` fail, naming the rule:
  - **M1:** `All` removes `Icc` (add it to `StripPolicy::All`'s list).
  - **M2:** `All` keeps `Iptc` (drop it from the list).
  - **M3:** `removes_carriers` returns false for `Gps` (PNG raw IPTC kept).
  - **M4:** the JPEG planner removes `Icc` segments under every policy.

  The handback quotes each failure's first line.
- [ ] **AC7. Gates.**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` passes with 0 `SKIP` lines.
  - `just lint`, `cargo +stable clippy --all-targets -- -D warnings`, `cargo fmt --check` and `just validate` are clean.
  - The new guard in `tests/lossless_decode.rs` passes: the new files' decodes go through `decode_lossless` or are strict.
  - `src/` and `fuzz/` are unchanged. Every existing record is unchanged by `just oracle-record`.
- [ ] **AC8. CHANGELOG.** One `[Unreleased] → Added` entry. It says that an ExifTool-judged test now pins what each preset does to the ICC profile and IPTC in JPEG, TIFF, PNG and WebP, and that PNG's raw-profile IPTC is removed by every preset (DEC-021).

## Failing Tests

Written first. Red before the fixtures and judge exist: the file does not compile, then the judge is a stub returning `Ok`, so the red-proofs fail.

- **`tests/passthrough_oracle.rs`**
  - `fixtures_read_as_intended` (live): AC1.
  - `passthrough_grid_live` (live): AC2, AC3.
  - `passthrough_records_replay`: AC4.
  - `red_r1_icc_byte_changed`, `red_r2_icc_kept_under_everything`, `red_r3_iptc_lost_under_all_pii`, `red_r4a_tiff_iptc_kept_under_all`, `red_r4b_png_iptc_kept_under_gps`, `red_r5_webp_iptc_appears`, `red_r6_gps_kept`: AC5, each with its control.
  - `expect_table_matches_policy` (no ExifTool): for each container and preset, `expect` agrees with `StripPolicy::spec` (`Icc` in the spec ⇔ `!icc_kept`; for JPEG and TIFF `Iptc` in the spec ⇔ `iptc_kept == Some(false)`; PNG `Some(false)` for every preset). It is a second, independent typing, so a wrong hand-typed cell is caught.

## Non-Goals

- Any change to the library or to DEC-009, DEC-021 or DEC-022. A wrong cell found here is a stop-and-report, not a fix.
- Custom policies, `Raw profile type icc` in PNG, Photoshop IRB resources other than IPTC, and an ICC split over several APP2 segments. The existing strip tests cover these.
- HEIC (read-only, later STAGE-020 specs) and C2PA (SPEC-059).
- Decoding IPTC or ICC beyond what ExifTool prints.

## Notes for the Implementer

- `icc_profile()` is 161 bytes (measured), 322 hex digits on one record line.
- `oracle_jpeg::icc_app2` and `strip_shapes::iptc_seg` are private, and `iptc_seg` writes only 2:120. Build the new fixtures' segments in `passthrough_shapes.rs` (or make a helper `pub` without changing what it builds); do not change an existing shape's bytes, or its records change.
- ExifTool's `-b -ICC_Profile` on a file with no profile prints nothing and exits 0. Compare the empty output as "no profile".
- `-t` puts a tab between tag and value; decode run 1 with `tools::decode_lossless`, never `from_utf8_lossy` (the SPEC-053 guard fails otherwise).
- The TIFF `stripped` shape's 0x8649 makes ExifTool warn `Bad Photoshop IRB resource`; the passthrough TIFF fixture carries only 0x83BB and 0x8773, so no warning is expected.
- A fixture ExifTool does not read as AC1 says: stop and report the exact reading. Do not change the expectation to match.
- Never pass `-m` to ExifTool; ExifTool is run, never read.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Measure how the oracle fails, not only what it reads. The design measured all 20 cells and the coverage gaps, but it never ran ExifTool on a file it cannot read. A rule that judges "removed" from an empty reading must first prove the reading succeeded. The verifier found that a garbage output passed every "removed" cell (P1). My fix brief then assumed exit status and stderr would catch it. They do not: ExifTool exits 0, silent, on a text file named `.jpg`. The builder measured that and added a file-type check. Second, the design gave one red-proof per rule, but R2 and R3 each check two things, and four sub-check mutants passed (P2). "One test per rule" has to mean one per check the rule makes.

2. **Does any template, constraint, or decision need updating?**
   — No DEC change: the library matched DEC-009 and DEC-021 in all 20 cells. For the STAGE-020 close's signals walk:
   - `a-rule-stated-in-prose-needs-its-own-test` gets its second occurrence, in the sub-check form (N=2).
   - A new candidate: an oracle judge that reads absence as "removed" must prove the reading succeeded (exit status, stderr, and the file type the oracle reports). N=1.

3. **Is there a follow-up spec I should write now before I forget?**
   — A candidate, not written: the shared `tests/support/tools.rs` helpers ignore ExifTool's exit status. Any other judge that reads an empty ExifTool reading as "removed" has the P1 blind spot. A spec would audit those judges and add the success check. Size S to M, to be measured. Offered to jysf at ship.

4. **Where was the worst defect caught?**
   — verify

5. **What can a user do now that they couldn't before?**
   — none (test-only). Before, ExifTool never checked the kept ICC profile byte for byte. The JPEG records had no `GpsAndDevice` section and the TIFF records no `All` section. PNG's raw-profile IPTC was never read by ExifTool after a strip, and no IPTC rule was shown red. After, all 20 container × preset cells are pinned by ExifTool, live and from 4 committed records. Each of R1 to R6, and each of their sub-checks, is shown red by 12 red-proofs. A failed or wrong-type ExifTool reading is an error, not a pass.
