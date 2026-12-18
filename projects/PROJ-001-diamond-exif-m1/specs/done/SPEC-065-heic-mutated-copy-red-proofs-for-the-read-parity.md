---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-065
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: punch-list  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list]  # every verify outcome, oldest first, appended by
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
  tokens_estimate: 450000
  sessions:
    - cycle: build
      handoff: HANDOFF-185
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 161318
      estimated_usd: null
      duration_minutes: 18
      recorded_at: 2026-12-17
      notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 161318, duration_ms 1033023 (17.22 min, rounded up to 18). Red a0580421, green 0fef01b9, timeline c2e0236b."
    - cycle: verify
      handoff: HANDOFF-186
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 148825
      estimated_usd: null
      duration_minutes: 19
      recorded_at: 2026-12-17
      notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 148825, duration_ms 1135278 (18.92 min, rounded up to 19). Verdict punch-list (2 S) at f12d465a; handback b7bb7a1f."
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
    tokens_total: 310143
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-17
---

# SPEC-065: HEIC mutated-copy red-proofs for the read parity

## Context

STAGE-020 (PROJ-001). jysf split SPEC-062 (HEIC read parity) at its design on 2026-12-16, because it measured L like the WebP parity it copies (SPEC-034: 694,985 tokens). SPEC-062 built the fixtures, records, comparator and replay-and-perturb red-proof. SPEC-067 then added the metadata outside items (located or counted). This spec adds the library-layer red-proofs on top, as `tests/webp_mutation_oracle.rs` did for WebP: mutated copies of the HEIC reader, each fault shown red by the parity comparison.

## Decided at design (2026-12-17)

- **Library faults only.** Ten mutants of `src/heic/`, each with a control first. No byte mutations of the files and no live ExifTool runs: SPEC-062's replay-and-perturb already shows the comparator red on record corruption, and every red-proof here compares against the COMMITTED records, so this file needs no ExifTool. No writer mutants: HEIC is read-only in M1.
- **What a parity red-proof cannot see is out of scope.** A fault that only changes `unread_items()`, `unread_boxes()` or an issue (for example the outside walk not entering `traf`, measured: no parity change, since we read nothing there either way) is proven by `tests/heic_metadata.rs` and `tests/heic_walk.rs`, not here. The spec names this so the gap is a decision, not an omission.
- **The probe gains a HEIC mode.** A file whose bytes 4..8 are `ftyp` is read with `exif_core::heic::metadata::read_with` (joining, as the oracle reads) and `oracle::read_heic_all`; an `Err` exits 3 like the other modes. The harness compares with `oracle::compare_heic` and the pin record from `oracle::heic_pin_record`, exactly as `tests/heic_oracle.rs`'s `compare` does.

## Measured at design (2026-12-17, on `1a761362`)

Each mutant was formed in a scratch clone, and SPEC-062's replay test was changed to print every unclean comparison instead of stopping at the first (scratch: `/private/tmp/claude-501/spec065d/`, `tools/mut.py`, one log per mutant). The unmutated control prints nothing. "Reads nothing" means: every Exif selector ExifTool reports on that fixture, `ours = None`, nothing stale.

| Id | Fault (file, needle → replacement) | Fixture | Measured result |
|---|---|---|---|
| H1 | Exif payload: the TIFF starts one byte late. `metadata.rs` `.and_then(\|o\| usize::try_from(o).ok()?.checked_add(4));` → `checked_add(5)` | `heic-exif-basic`; `heic-exif-gps-ne-le` | reads nothing (20 selectors; 3: Make and the GPS pair). 107 files unclean in all |
| H2 | Item resolution: an `idat` item (construction method 1) is read from the file start. `metadata.rs` `= if l.construction_method() == 0 {` → `<= 1` | `heic-exif-in-idat`; control in the mutant: `heic-exif-basic` clean | reads nothing (20) |
| H3 | Item resolution: the `iloc` base offset is ignored. `mod.rs` `self.base.checked_add(self.offset)` → `Some(self.offset)` | `heic-exif-base-offset-4`; `heic-exif-basic` clean | reads nothing (20) |
| H4 | Split item: the join keeps only the first piece. `metadata.rs` `for p in &pieces {` (the scratch loop) → `for p in pieces.iter().take(1) {` | `heic-exif-split-two-extents`; `heic-exif-basic` clean | exactly the 8 ExifIFD selectors and the GPS pair, `ours = None`; the 10 IFD0 selectors still agree |
| H5 | Walker: a version-2 `infe` item ID read as 4 bytes. `walk.rs` `let id = cur.uint(if version >= 3 { 4 } else { 2 });` → `version >= 2` | `heic-exif-basic`; `heic-xmp-basic` | reads nothing (20); `XMP-xmp:CreatorTool` only. 119 files unclean in all |
| H6 | Order: blocks not sorted into file order. `metadata.rs` `pending.sort_by_key(\|(at, _)\| *at);` → `let _ = pending.len();` | `heic-moov-rmkn-then-exif-item`; `heic-exif-item-then-moov-rmkn` clean | all 20 selectors, `ours` and `theirs` both `Some` and different (the 4 first-wins and 16 last-wins selectors swap sides) |
| H7 | Outside XMP: a top-level XMP `uuid` is not located. `walk.rs` `if raw.usertype == Some(&XMP_UUID) {` → `Some(&[0u8; 16])` | `heic-uuid-xmp`; `heic-xmp-basic` clean | `XMP-xmp:CreatorTool` only |
| H8 | Outside TIFF: `RMKN` is not located. `walk.rs` `(Ctx::Udta, b"RMKN" \| b"SIGM") => self.locate_tiff(raw),` → `(Ctx::Udta, b"SIGM") => …` | `heic-moov-udta-rmkn`; `heic-exif-item-then-moov-rmkn`; `heic-moov-rmkn-then-exif-item` | reads nothing (20); the 16 last-wins selectors, both sides `Some`; the 4 first-wins selectors (ImageWidth, ImageHeight, Orientation, XResolution), both sides `Some` |
| H9 | ICC: a `colr` of type `prof` is not located. `metadata.rs` `if colour_type != *b"prof" && colour_type != *b"rICC" {` → `if colour_type != *b"rICC" {` | `heic-icc-valid`; `heic-icc-junk` | `ICC-header:ProfileFileSignature` only; on `heic-icc-junk` no mismatch but one STALE entry (`heic-icc-profile-not-validated` no longer exercised) |
| H10 | XMP item: the content type compared with the wrong string. `metadata.rs` `&& i.content_type() == Some(&b"application/rdf+xml"[..])` → `b"application/xml"` | `heic-xmp-basic`; `heic-xmp-garbage` | `XMP-xmp:CreatorTool` only; on `heic-xmp-garbage` one STALE entry (`heic-xmp-content-not-parsed`) |

Every needle occurs exactly once in `src/` at `1a761362`. H9 and H10 show the second half of the accounting: a fault that removes a known divergence's cause is red as a stale entry, not silently clean.

## Goal

Mutated-copy red-proofs for the HEIC read path (walker, item resolution, Exif payload, the outside walk's locate step, order, XMP and ICC regions): each injected library fault, control first, turns SPEC-062's parity comparison red on exactly the selectors (or stale entries) the table names and no others, with the `RED-PROOF INJECTION` discipline SPEC-031/034 use.

## Non-Goals

- New fixtures or records (SPEC-062 and SPEC-067 own the fixture set; every fixture above exists).
- Byte mutations, live ExifTool variants and writer mutants (decided above).
- Faults visible only in counts or issues (decided above; proven elsewhere).
- Any reader change. A fault that exposes a reader bug is reported, not fixed here.
- Audit wiring (SPEC-063).

## Inputs

- **Files to read:** `tests/webp_mutation_oracle.rs` (the pattern: `webp_probe`, `assert_control_clean`, `control_then_mutant`, `cmp_for`, `assert_reads_nothing`, `assert_clean`, `assert_names`); `tests/support/probe.rs` (`PROBE_MAIN`, `stage_probe_crate`, `inject_replace`, `MARKER`); `tests/heic_oracle.rs` (`ours_fixture`, `theirs_fixture`, `compare`); `tests/support/oracle.rs` (`heic_names`, `read_heic_all`, `compare_heic`, `heic_pin_record`, `HEIC_REGION_SELECTORS`); `tests/support/oracle_heic.rs` (`fixtures()`).
- **Code under mutation:** `src/heic/metadata.rs`, `src/heic/walk.rs`, `src/heic/mod.rs` (never modified; the probe stages a copy).

## Outputs

- **Files created:** `tests/heic_mutation_oracle.rs`: the controls, H1–H10, and the helpers (a `heic_probe` like `webp_probe`, with the HEIC comparison and pin).
- **Files modified:**
  - `tests/support/probe.rs`: a HEIC branch in `PROBE_MAIN` before the TIFF fallback (`data.get(4..8) == Some(b"ftyp")` → `read_with` + `oracle::read_heic_all`, `PARSE-ERROR` and exit 3 on `Err`); the module doc lists it.
  - `app.just`: `mutation-oracle` also runs `--test heic_mutation_oracle`.
  - `README.md` / the testing docs, only where they list the mutation-oracle files.
- **No new API, flags or `src/` change.**

## Acceptance Criteria

- [ ] **AC1 Control.** One control over every HEIC fixture that `read_with` accepts: the unmutated probe's comparison is clean (no unexplained, no stale) on each, and on at least five named fixtures (`heic-exif-gps-ne-le`, `heic-two-exif-ab`, `heic-xmp-basic`, `heic-icc-valid`, `heic-moov-rmkn-then-exif-item`) the probe's reading equals the in-process `read_with` + `read_heic_all` reading.
- [ ] **AC2 Every mutant is control-first.** Each H-test runs a clean control on its fixtures before the mutant, via one shared helper.
- [ ] **AC3 H1–H10 red as measured.** Each mutant gives, on each named fixture, exactly the selectors (and the `ours`/`theirs` sides) or the stale entry in the table, and the named clean fixtures stay clean. A selector list is asserted exactly, sorted, not as a subset.
- [ ] **AC4 Needles.** Each injection uses `probe::inject_replace` (needle exactly once) and is marked `RED-PROOF INJECTION`; `injection_marker_does_not_leak_into_src_or_tests_support` (existing) still passes.
- [ ] **AC5 No ExifTool needed.** The file compares only against committed records and passes with ExifTool absent; it prints no `SKIP` line.
- [ ] **AC6 Recipe.** `just mutation-oracle` runs the four mutation files and passes.
- [ ] **AC7 Nothing else moves.** No `src/` change, no record change (`git diff --stat origin/main -- src tests/oracle-fixtures` empty), `fuzz/Cargo.lock` unchanged, every gate green.

## Failing Tests

Written now; the build makes them pass. All in **`tests/heic_mutation_oracle.rs`**:
- `controls_are_green`: AC1.
- `mutant_h1_exif_tiff_starts_one_byte_late_is_named`: `heic-exif-basic` and `heic-exif-gps-ne-le` read nothing.
- `mutant_h2_idat_item_read_from_the_file_start_is_named`: `heic-exif-in-idat` reads nothing; `heic-exif-basic` clean.
- `mutant_h3_iloc_base_offset_ignored_is_named`: `heic-exif-base-offset-4` reads nothing; `heic-exif-basic` clean.
- `mutant_h4_join_keeps_only_the_first_piece_is_named`: `heic-exif-split-two-extents` names exactly the 8 ExifIFD selectors and the GPS pair, all `ours = None`.
- `mutant_h5_infe_v2_item_id_width_is_named`: `heic-exif-basic` reads nothing; `heic-xmp-basic` names `XMP-xmp:CreatorTool` only.
- `mutant_h6_blocks_not_in_file_order_is_named`: `heic-moov-rmkn-then-exif-item` names all 20 Exif selectors with both sides `Some`; `heic-exif-item-then-moov-rmkn` clean.
- `mutant_h7_top_level_xmp_uuid_not_located_is_named`: `heic-uuid-xmp` names `XMP-xmp:CreatorTool` only; `heic-xmp-basic` clean.
- `mutant_h8_rmkn_not_located_is_named`: the three fixtures as the table says.
- `mutant_h9_icc_prof_not_located_is_named`: `heic-icc-valid` names the ICC selector only; `heic-icc-junk` has no unexplained mismatch and exactly one stale entry naming `heic-icc-profile-not-validated`.
- `mutant_h10_xmp_content_type_wrong_is_named`: `heic-xmp-basic` names CreatorTool only; `heic-xmp-garbage` has exactly one stale entry naming `heic-xmp-content-not-parsed`.

Each test is red before the build only because the file and the probe's HEIC mode do not exist; the build's red commit adds the file with the probe still lacking the HEIC mode, so the controls fail (the probe's TIFF fallback reports a parse error on a HEIC).

## Notes for the Implementer

- Copy the WebP file's helpers; change only what HEIC needs (`.heic` file names, `heic_names()`, the pin). Keep each needle and replacement exactly as the table gives them, wrapped with `marked(...)`.
- If a measured outcome does not reproduce, do not adjust the assertion to fit: report it as a deviation with the printed `MUTANT RESULT` line. The scratch logs at `/private/tmp/claude-501/spec065d/h*.log` hold the design-time output.
- Probe builds are slow (one crate build per control and per mutant); share one control per test as the WebP file does, and keep the fixture lists short.

---

## Changed at verify round 1 (2026-12-17)

The independent verify (HANDOFF-186, at `f12d465a`) found every AC met and all ten mutants as measured. Its two S items were fixed by the architect in the ship commit, with no change to a test's assertions on the mutants:
- **P1:** the builder had made `controls_are_green` assert on three items of `tests/support/oracle_heic.rs` that this crate did not otherwise use, believing an `allow` was forbidden. It is not (`just lint-no-allow` checks `--lib` only; 40 of 41 `tests/support` files carry it). `oracle_heic.rs` now has `#![allow(dead_code)]` like its siblings, and the three assertions are gone.
- **P2:** the `PROBE_MAIN` doc in `tests/support/probe.rs` now lists the WebP and HEIC branches.
- Also: `guidance/toolchain-brief.md` named only one of the four mutation files under `just mutation-oracle`.

Checked after the fixes: `cargo fmt --check`, clippy `--all-targets -D warnings` on 1.90.0 and stable, `just lint`, `just mutation-oracle` (38, 71, 46, 47 passed) and `heic_oracle` (55 passed).

## Reflection

*Appended during **ship**.*

1. **What would I do differently next time?**
   — Nothing in the method: measuring every fault at design with a print-instead-of-assert copy of the replay test made the build a transcription (no deviation in results) and the verify a check. One thing to do differently: say in the handoff which lint rules apply to `tests/` (the five-lint set and `lint-no-allow` are `--lib`), so a builder does not invent a constraint and work around it. Designed M with an estimate of 450,000 tokens; it took 310,143 over 2 metered sessions (1 build, 1 verify), 0.69 of the estimate: M.

2. **Does any template, constraint, or decision need updating?**
   — No DEC. For the STAGE-020 close's signals walk: "measure at design by mutating and printing the whole comparison" worked first time here (N=1, a candidate practice); "a builder invents a lint constraint" (N=1, process debt: the toolchain brief could state the lint scope).

3. **Is there a follow-up spec I should write now before I forget?**
   — No. SPEC-063 (audit wiring) is next, then SPEC-066. The verifier noted that no parity fixture carries `SIGM`, `CMT1` alone, `MVTG` or `udta/XMP_`, so a locate fault there shows only in `heic_metadata.rs`; that is the spec's decision, not a gap.

4. **Where was the worst defect caught?** — verify

5. **What can a user do now that they couldn't before?** — none (test infrastructure: ten HEIC reader faults are now each shown red by the parity comparison, control first, with no ExifTool needed).
