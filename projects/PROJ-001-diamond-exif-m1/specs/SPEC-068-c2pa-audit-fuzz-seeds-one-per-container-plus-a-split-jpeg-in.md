---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-068
  type: story                      # epic | story | task | bug | chore
  cycle: verify  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: null          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: null             # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: []                # every verify outcome, oldest first, appended by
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
  decisions: [DEC-006]                 # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-059]             # [SPEC-NNN]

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
  tokens_estimate: 250000
  sessions:
    - cycle: build
      handoff: HANDOFF-193
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 142682
      estimated_usd: null
      duration_minutes: 36
      recorded_at: 2026-12-18
      notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 142682, duration_ms 2155890 (35.9 min, rounded up to 36). pr is null per the handoff; PR #113 is already open on this branch and was not touched."
  totals:
    tokens_total: 142682
    estimated_usd: 0.00
    session_count: 1
---

# SPEC-068: C2PA audit fuzz seeds: one per container plus a split JPEG, inventory and budget records re-pinned

## Context

STAGE-020 (PROJ-001). SPEC-059 taught the audit to name a JUMBF box `c2pa` when it is a C2PA manifest store, in JPEG, PNG and WebP, judged against ExifTool over 23 fixtures (`tests/support/c2pa_shapes.rs`, `tests/c2pa_oracle.rs`). It was meant to add C2PA seeds to the `audit` fuzz target too, but `fuzz/seeds/audit` also feeds the inventory oracle and the budget oracle, whose records and seed sets SPEC-059 could not change (question `spec-059-audit-seeds-vs-pinned-records`). jysf chose (2026-12-08) a follow-up spec that adds the seeds and re-records and re-pins. Today no `audit` seed holds a C2PA store, so the `audit` fuzz target never starts from one; the fuzz model already knows `C2pa` and is run over the 23 fixtures by `the_audit_fuzz_harness_agrees_on_every_fixture`.

## Decided at design (2026-12-18)

- **Four seeds, byte for byte the SPEC-059 fixtures:** `jpeg-c2pa` (fixture `jpeg-c2pa`), `jpeg-c2pa-split` (fixture `jpeg-split`, a store split over two APP11 segments), `png-c2pa` (fixture `png-c2pa`), `webp-c2pa` (fixture `webp-c2pa`). The names are free in `fuzz/seeds/audit`, and the `jpeg-`/`png-`/`webp-` prefixes route them through the existing corpus rules (JPEG into `seed-audit`, PNG and WebP into `png-webp` as `audit-png-c2pa`/`audit-webp-c2pa`) with no rule change.
- **The optional `Z` 1, 3, 2 oracle fixture is dropped:** it already exists as `jpeg-split-z-out-of-order` (SPEC-059 verify, a recorded difference).
- **No library change.** Only seeds, re-recorded inventory records (additions only) and re-pinned counts and seed lists.

## Measured at design (2026-12-18, on `ec8715c6`, ExifTool 13.55)

In a scratch clone (`/private/tmp/claude-501/spec068d/repo`), the four fixtures were written into `fuzz/seeds/audit` and the suite run with `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`:

- **Before re-recording:** 17 tests fail. The four extra ones over the list below are replay/live tests that find no record section yet (`replay_every_corpus_is_clean_except_pinned_divergences`, `png_webp_replay_is_clean_or_pinned`, `bad_text_bucket_is_the_issues_without_a_region`, `text_and_time_count_agrees`).
- **`cargo run --example oracle_record`** changes exactly two files, additions only: `tests/oracle-fixtures/exiftool-inventory/seed-audit.txt` (+14 lines: sections `jpeg-c2pa`, `jpeg-c2pa-split`, each two `JUMBF` `JUMDType`/`JUMDToggles`/`JUMDLabel` triples) and `png-webp.txt` (+24 lines: `audit-png-c2pa`, `audit-webp-c2pa`). No other record (budget, c2pa, exiftool, strip) changes.
- **After re-recording:** exactly 13 tests fail, every one a pinned count or seed list; every replay and live parity comparison passes (no divergence):

| Test | Pin | Was | Becomes |
|---|---|---|---|
| `tests/audit_model.rs::audit_never_panics_on_every_committed_seed` (line 134) | per-dir seed counts | `[36, 62, 469]` | `[36, 62, 473]` |
| `tests/policy_preview.rs::nesting_holds_on_every_committed_seed_for_every_preset` (478) | same | `[36, 62, 469]` | `[36, 62, 473]` |
| `tests/fuzz_layout.rs::audit_harness_holds_on_every_seed_and_degenerate_inputs` (1707) | audit seed total and its message | 469 | 473 |
| `tests/fuzz_layout.rs::audit_seeds_are_committed_and_have_the_shapes_they_claim` (1522) | the exact seed name list | — | + 4 names |
| `tests/fuzz_layout.rs::preview_guards_hold_on_every_seed_and_degenerate_inputs` (3345) | seeds over three targets | 567 | 571 |
| `tests/fuzz_layout.rs::tiff_harness_entry_budget_invariants_hold_on_every_seed` (2866) | seeds over two targets | 505 | 509 |
| `tests/budget_oracle.rs::existing_records_and_seeds_are_byte_identical` (178) | the `fuzz/seeds/audit` file set | — | + 4 names |
| `tests/inventory_oracle.rs::distinct_inputs_are_counted_once_across_seed_directories` (480) | inputs over five corpora | 287 | 289 |
| `tests/inventory_oracle.rs::class_s_region_kinds_are_excluded_exactly_and_the_existing_pins_are_unchanged` (1844) | same | 287 | 289 |
| `tests/inventory_oracle.rs::live_inventory_parity_on_the_seed_corpora` (702) | live seed inputs | 89 | 91 |
| `tests/inventory_oracle.rs::png_webp_corpus_counts_are_pinned` (2012) | png-webp inputs | 636 | 638 |
| `tests/inventory_oracle.rs::png_webp_live_parity` (2449) | distinct png-webp inputs run live | 375 | 377 |
| `tests/mutation_oracle.rs::inventory_probe_control_run_is_clean_before_every_mutant` (1726) | distinct probe inputs | 202 | 204 |

## Goal

The `audit` fuzz target starts from a C2PA store in each container it names `c2pa` (JPEG, PNG, WebP) and from a split JPEG store; the inventory oracle covers those four inputs against ExifTool; every pin that counts the `audit` seeds is updated; no existing record line changes.

## Non-Goals

- Any library or fuzz-model change (the `audit` model already knows `C2pa`).
- Seeds for `audit_render` or any other target; new C2PA oracle fixtures (the `Z` 1, 3, 2 shape exists).
- HEIC or TIFF C2PA (not named `c2pa` by DEC-006).
- Changing any corpus filter in `tests/support/inventory_corpus.rs`.

## Inputs

- DEC-006 (its 2026-12-08 C2PA amendment), SPEC-059 (`projects/PROJ-001-diamond-exif-m1/specs/done/SPEC-059-*.md`), question `spec-059-audit-seeds-vs-pinned-records` in `guidance/questions.yaml`.
- `tests/support/c2pa_shapes.rs` (`fixture(name)`), `tests/c2pa_oracle.rs` (its header comment says the shapes are "checked here, not as seeds").
- `fuzz/seeds/audit`, `tests/support/inventory_corpus.rs`, `examples/oracle_record.rs`, and the 13 tests in the table.

## Outputs

- `fuzz/seeds/audit/{jpeg-c2pa, jpeg-c2pa-split, png-c2pa, webp-c2pa}`, byte-identical to `c2pa_shapes::fixture("jpeg-c2pa" | "jpeg-split" | "png-c2pa" | "webp-c2pa")`.
- `tests/oracle-fixtures/exiftool-inventory/seed-audit.txt` and `png-webp.txt` re-recorded by `just oracle-record` (additions only).
- The 13 pins updated; their comments or messages updated where they enumerate the corpus (for example "18 new" in `fuzz_layout.rs:1707`'s message gains the C2PA four, named as SPEC-068).
- `tests/c2pa_oracle.rs` header comment updated (the shapes are now also `audit` seeds).
- The question's notes get a line that SPEC-068 added the seeds. No CHANGELOG entry.

## Acceptance Criteria

- [ ] **AC1 Seeds.** The four files exist and are byte-identical to the named fixtures; a new test asserts this (and that each one's audit names its first region `c2pa`, two for the split JPEG).
- [ ] **AC2 Records.** `just oracle-record` leaves `git status` clean; `git diff origin/main -- tests/oracle-fixtures` shows only added lines, in `seed-audit.txt` (sections `jpeg-c2pa`, `jpeg-c2pa-split`) and `png-webp.txt` (`audit-png-c2pa`, `audit-webp-c2pa`).
- [ ] **AC3 Parity.** The inventory replay and live tests pass on the four new inputs with no new divergence entry; shown red by perturbing one new record line in memory or a scratch copy (for example drop a `JUMDLabel` line from `jpeg-c2pa`) and seeing the replay fail naming the input.
- [ ] **AC4 Pins.** Each test in the measured table passes with its new value; no assertion is removed or weakened; no other test changes.
- [ ] **AC5 Fuzz.** `just fuzz-smoke audit` 60 s clean.
- [ ] **AC6 Gates.** `just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, stable clippy `--all-targets -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (0 `SKIP`), `just mutation-oracle`, `just validate`, `just cost-audit`.

## Failing Tests

- **New (red first, before the seeds are added):** `tests/c2pa_oracle.rs::c2pa_audit_seeds_are_the_spec_059_fixtures` (AC1; that file already has the fixture builders and `our_names`): reads each of the four seed files and compares with `c2pa_shapes::fixture(..)`, and checks the audit's region names. Red because the files do not exist.
- **Existing, measured:** the 13 tests in the table go red when the seeds are added and green when re-pinned. Commit the seeds, records and new test as red; the re-pins as green.

## Notes for the Implementer

- Write the seeds from the fixture builders (a throw-away test or example that writes `c2pa_shapes::fixture(..)` to the files), not by hand; do not commit the writer.
- Run `just oracle-record` once with ExifTool 13.55 on PATH (never pass `-m`, put an alarm on the call) and review the diff: only additions in the two named files. If anything else changes, stop and report.
- If a test other than the 13 moves, stop and report it rather than re-pinning it.
- Never commit `decisions/INDEX.md`; leave `fuzz/Cargo.lock` unmodified.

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
