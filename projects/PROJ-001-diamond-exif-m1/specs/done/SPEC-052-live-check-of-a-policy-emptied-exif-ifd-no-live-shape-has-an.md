---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-052
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: XS                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: XS            # stamped at ship: what it ACTUALLY took, same scale.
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
  stage: STAGE-014
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-sonnet-5-5      # HANDOFF-133
  created_at: 2026-12-07

references:
  decisions: [DEC-014, DEC-009]
  constraints: [oracle-must-be-shown-red, exiftool-never-linked, test-before-implementation]
  related_specs: [SPEC-027, SPEC-026, SPEC-025]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-014's <capability>". Optional; null is acceptable.
value_link: "ExifTool judges the Exif IFD a strip policy empties, shown red on its omissions and its structure (STAGE-014: checks that see more)."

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
  tokens_estimate: 300000            # XS, test-only; SPEC-051 (XS, closed guard) took 233,212
  sessions:
    - cycle: build
      handoff: HANDOFF-133
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 134648
      estimated_usd: null
      duration_minutes: 12
      recorded_at: 2026-12-07
      notes: "tokens_total is null: the orchestrator records the harness figure. The emptied-file counts are over the two new shapes only; see Execution notes, deviation 1. tokens_total 134,648 and duration_minutes 12 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 41 tool uses, duration_ms 696,927), replacing the builder's estimate of 40 minutes."
    - cycle: build
      handoff: HANDOFF-133
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 7932
      estimated_usd: null
      duration_minutes: 1
      recorded_at: 2026-12-07
      notes: "Fix round 1 (the same agent resumed with SendMessage after the design amendment at 376fd0d; commits 22d89b4, d260159). The harness task-notification for the resumed run reported subagent_tokens 142,580 with 4 tool uses and duration_ms 42,214. That figure reads as cumulative over the agent's whole transcript (the first run reported 134,648), so this round is recorded as the difference, 142,580 - 134,648 = 7,932. duration_minutes 1 is 42,214 / 60,000, rounded up."
    - cycle: verify
      handoff: HANDOFF-134
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 135204
      estimated_usd: null
      duration_minutes: 15
      recorded_at: 2026-12-07
      notes: "tokens_total is null: the orchestrator records the harness figure. Verdict approved at c576983 (code tip; this handback commit adds only the record). tokens_total 135,204 and duration_minutes 15 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 41 tool uses, duration_ms 906,288), replacing the verifier's estimate of 35 minutes."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-07
      notes: "Main-loop, not separately metered (design, the design amendment and ship are counted in STAGE-014's orchestration cost at its close)."
  totals:
    tokens_total: 277784
    estimated_usd: 0.00
    session_count: 4
shipped_at: 2026-12-07
---

# SPEC-052: Live check of a policy-emptied Exif IFD: no live shape has an Exif IFD the policy empties, so only the unit tests, AC1 and the fuzz presence check see that case, not ExifTool; add one to `tests/exif_block_policy_live.rs`, plus a 2-byte `exif_block` fuzz seed (base word, no policy byte). Noted at SPEC-027 verify

## Context

SPEC-027 (AC3) decided that an Exif IFD the strip policy empties is still written: it has zero entries, or holds only 0xA005 with the Interop IFD it points to also emptied, and `exif_position()` is `Some`. Unit tests, AC1 and the fuzz presence check cover that rule. The SPEC-027 verify note said ExifTool never sees the rule, because none of the shapes in `tests/exif_block_policy_live.rs` has an Exif IFD a preset empties. **That is half true (amended 2026-12-07, after build):**
- `policy/every-category` keeps 0x829A (ExposureTime, uncategorised).
- `policy/interop-all-categorised` keeps 0x829A too.
- The DNG and the JPEG Exif blob keep uncategorised entries under `Gps` and `GpsAndDevice`, but under `AllPii`, `All` and `Everything` their Exif IFD is emptied to **zero entries**: 24 placed files (2 shapes × 2 source orders × 2 build orders × 3 presets), measured by the build and re-measured by the orchestrator. The design stated the opposite without measuring it. So ExifTool already reads emptied zero-entry Exif IFDs, but nothing asserts it, counts it, or shows it red, and no shape has an Exif IFD emptied to 0xA005 alone, or one emptied under `GpsAndDevice`.

Found at SPEC-027 verify.

The `exif_block` fuzz seeds cover an empty input and a one-byte input, both shorter than the 3-byte header. They do not cover the first length that is still too short: two bytes, which is the base word with no policy byte.

### Measured at design (scratch clone of `83dff13`, ExifTool 13.55, Rust 1.90.0)

**The two new shapes.** Both were added to `policy_shapes()` in both orders:
- `policy/exif-emptied`: IFD0 holds only 0x8769; the Exif IFD holds only 0xA431 BodySerialNumber (DeviceId).
- `policy/exif-emptied-to-interop`: IFD0 holds only 0x8769; the Exif IFD holds 0xA431 and 0xA005; the Interop IFD holds only 0xA431.

**What the library builds.** Each is built in its own order, placed at base 8, under each preset:

| shape | `Gps` | `GpsAndDevice`, `AllPii`, `All`, `Everything` |
|---|---|---|
| `exif-emptied` | len 30, 0 omissions, ExifTool prints `[ExifIFD] SerialNumber` | len 6, `exif_position() == Some(0)`, Exif IFD count 0, 1 `Policy` omission |
| `exif-emptied-to-interop` | len 76, 0 omissions | len 24, `exif_position() == Some(0)`, Exif IFD count 1 (0xA005), Interop count 0, 2 `Policy` omissions |

`gps_position()` is `None` throughout, since the shapes have no GPS IFD. Both orders give the same lengths and counts.

**ExifTool's reading of an emptied file** under the judge's selectors: no line and no warning (16 of 16 files).

**A planted fault in an emptied Exif IFD.** The test adds to the Exif IFD's entry count, at file offset `8 + exif_position()`:
- Adding 2 makes ExifTool warn in all 16 emptied files: `Bad ExifIFD directory` for `exif-emptied`, and `ExifIFD pointer references previous ExifIFD directory` (with an InteropIFD one) for `exif-emptied-to-interop`.
- Adding 1 prints nothing in any of the 16. **ExifTool cannot see an off-by-one count here.** That is an accepted residual: the crate's own readback in the unit tests and in fuzz checks the structure.

**The existing live test with the shapes added.**
- `placed_policy_block_reads_as_source_less_omissions_in_exiftool` passes: `12 shapes, 120 placed files judged (64 with an entry), 120 category checks`. Before the change it was 8 shapes and 80 files.
- Its `with_entries >= judged / 2` bound (60) still holds, with a margin of 4.
- The two red-proof tests, (i) and (ii), filter on `policy/every-category`, so they are unchanged.

**Other suites.**
- `cargo test --test exif_block`: all pass with the shapes added. Its `policy_test_shapes()` includes `policy_shapes()`.
- `cargo run --example fuzz_seeds`: writes 1,331 `exif_block` seeds, up from 1,302.
  - The 29 new files are 4 shapes × 7 policy bytes = 28 seeds named `policy-policy-exif-emptied*-p{1..7}-b8`, plus `short-base-word-only` (bytes `08 00`).
  - No other seed file in any directory changes, and `fuzz/Cargo.lock` is untouched.
- `cargo test --test fuzz_layout`: 103 pass once its three pins move:
  - `477 → 478` in `EXIF_BLOCK_SEEDS`;
  - `4 * 7 → 8 * 7` in `EXIF_BLOCK_POLICY_SEEDS`;
  - the `short` count `2 → 3` in `exif_block_seeds_are_pinned_and_parse`.

## Goal

ExifTool judges an Exif IFD that a preset empties, in both shapes the rule allows (zero entries; 0xA005 only, with the Interop IFD emptied), in both byte orders and in both build orders. The live check is shown red on such files. The fuzz seed set covers the 2-byte input.

## Inputs

- `tests/support/exif_block_shapes.rs`: `policy_shapes()` (line ~1438), `shape`, `ifd`, `ptr`, and `Enc::ascii`.
- `tests/exif_block_policy_live.rs`: `run`, `live`, `Placed`, and the two red-proof tests.
- `tests/support/exif_block_judge.rs`: `judge` (a new warning fails it), used unchanged.
- `examples/fuzz_seeds.rs`: `exif_block_seeds()` (the `short-*` seeds, line ~3108) and its doc comment.
- `tests/fuzz_layout.rs`: `EXIF_BLOCK_SEEDS`, `EXIF_BLOCK_POLICY_SEEDS` and their doc comments; `exif_block_seeds_are_pinned_and_parse`.
- `src/write/block.rs` lines ~91–105: the rule (read only).

## Outputs

The new state, tabulated:

| what | where | value |
|---|---|---|
| shape `policy/exif-emptied/{le,be}` | `policy_shapes()` | IFD0 `[ptr(0x8769, 1)]`; Exif `[c.ascii(0xA431, "EXIF-SERIAL")]` |
| shape `policy/exif-emptied-to-interop/{le,be}` | `policy_shapes()` | IFD0 `[ptr(0x8769, 1)]`; Exif `[c.ascii(0xA431, "EXIF-SERIAL"), ptr(0xA005, 2)]`; Interop `[c.ascii(0xA431, "INTEROP-SERIAL")]` |
| `Placed.emptied: bool` | live test | the plan's Exif IFD, read from the written block at `exif_position()` in the plan's byte order, has count 0, or count 1 with tag 0xA005 |
| `Placed.exif_count_at: Option<usize>` | live test | `Some(8 + exif_position())`, the file offset of the Exif IFD's count |
| emptied files judged | `live` | exactly 56: 32 from the two new shapes (2 × 2 source orders × 2 build orders × 4 presets) and 24 from the DNG and the JPEG Exif blob (2 × 2 × 2 × 3 presets), each passing (a) and (b); the 32 is asserted apart so the new shapes cannot vanish unseen |
| `with_entries` bound | `live` | unchanged (`>= judged / 2`); measured 64 of 120 |
| red-proof (iii) | new live test | 28 (same build order: 16 + 12) |
| red-proof (iv) | new live test | 56 |
| seed `short-base-word-only` | `exif_block_seeds()` | `vec![8, 0]` |
| policy seeds | `exif_block_seeds()` | +28, coming from `policy_shapes()` with no code change |
| pins | `tests/fuzz_layout.rs` | `478 +`, `8 * 7 + 5 * 3 + 2`, `short == 3` |

## Acceptance Criteria

- [ ] **AC1. The shapes.** `policy_shapes()` gains the two shapes in the table, in both orders and in that order, after the existing ones. Every existing shape is unchanged.
- [ ] **AC2. The emptied case is judged.**
  - `run` records `emptied` for each placed file, computed from the plan's written block, not from the shape's name.
  - `live` counts the files where `emptied` is true and asserts there are exactly 56, of which exactly 32 are from shapes named `policy/exif-emptied*` (the only use of a name: a vacuity check, not the selection). Each of them already goes through (a) `judge` and (b) `violations`.
  - The summary line printed by `live` gains `, {emptied} emptied Exif IFDs`.
  - The doc comment at the top of the file names the two new shapes and the residual from AC4.
- [ ] **AC3. Red-proof (iii), the omissions.** A new live test, `policy_judge_is_red_on_an_emptied_exif_ifd_without_the_policy_omissions`, runs on every placed file with `emptied` true and `!cross`:
  - the control: `judge` with `p.omitted` passes;
  - with `p.omitted_less_policy`, `judge` fails with `entries differ`;
  - it asserts the count is 28.
- [ ] **AC4. Red-proof (iv), the structure.** A new live test, `policy_judge_is_red_on_a_malformed_emptied_exif_ifd`:
  - For every placed file with `emptied` true (56 files), it writes a copy with the Exif IFD's count raised by 2 at `exif_count_at`, in the plan's byte order.
  - It runs ExifTool on the copies, with the same selectors, time limit and scratch pattern.
  - It requires `judge` (with `p.omitted`, against the source's reading) to fail with a `new warning` on each copy, and asserts the count is 56. (Measured by the orchestrator after build: raising the count by 2 gives `Bad ExifIFD directory` in all 12 same-order DNG and blob files.)
  - Its doc comment records the measured residual: raising the count by 1 prints no warning in any of the 16 measured files, so ExifTool cannot see an off-by-one count in an emptied IFD. The unit tests and the fuzz readback guard that, with the crate's own walk. The test does not try to cover it.
  - **This is the whole guard.** It needs no further mutation classes.
- [ ] **AC5. The 2-byte seed.**
  - `exif_block_seeds()` pushes `("short-base-word-only", vec![8, 0])` after `short-one-byte`.
  - Its doc comment says "an empty input, a one-byte one and a two-byte one (the base word alone)".
  - `exif_block_seeds_are_pinned_and_parse` asserts `short == 3`.
  - The pins and both doc comments in `tests/fuzz_layout.rs` count the new seeds: 478 plain seeds, and policy seeds `8 * 7 + 5 * 3 + 2` (eight policy shapes).
- [ ] **AC6. Seeds regenerated.** `cargo run --example fuzz_seeds` is the only way seed files are written.
  - `git status` afterwards shows exactly the 29 new files under `fuzz/seeds/exif_block/`, and no other seed change.
  - `fuzz/Cargo.lock` is unmodified.
  - `just fuzz-smoke exif_block` runs clean for 60 s.
- [ ] **AC7. Gates.**
  - `just lint`, `just lint-fuzz`, `cargo fmt --check`, and `cargo +stable clippy --all-targets -- -D warnings` pass.
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` passes with no `SKIP` lines.
  - `just validate` passes.
  - `git diff --quiet origin/main -- src/ fuzz/Cargo.lock fuzz/fuzz_targets/ fuzz/shared/ tests/oracle-fixtures/` holds.

## Failing Tests

Written first, red before the change. The red commit has the tests and pins without the shapes, the seed and the regenerated files:

- **`tests/exif_block_policy_live.rs`**
  - `placed_policy_block_reads_as_source_less_omissions_in_exiftool`: red, since the new shapes are absent (24 emptied, none of them from `policy/exif-emptied*`, against 56 and 32).
  - `policy_judge_is_red_on_an_emptied_exif_ifd_without_the_policy_omissions`: red, since it counts 12, not 28.
  - `policy_judge_is_red_on_a_malformed_emptied_exif_ifd`: red, since it counts 24, not 56.
- **`tests/fuzz_layout.rs`**
  - `exif_block_seeds_are_pinned_and_parse`: red, since there are 1,302 seeds against a pin of 1,331, and the short count is 2, not 3.

## Non-Goals

- Any change to `src/`: the rule for an emptied IFD is SPEC-027's, unchanged.
- An emptied Exif IFD with a GPS IFD kept: every preset holds `Gps`, and the live test runs presets only. The unit tests and fuzz (policy byte 6, which excludes `Gps`) cover it.
- Catching an off-by-one count through ExifTool (the residual named in AC4).
- Changing the judge, its selectors, or the existing red-proofs (i) and (ii).

## Notes for the Implementer

- The placed file has the block at base 8 (`place(.., 8, ..)`), so the Exif IFD's count sits at file offset `8 + exif_position()`. Read and write it in `plan.byte_order()`.
- For `emptied`, read the count from the block bytes `write(8)` returns, at `exif_position()`. With count 1, the entry's tag is the next two bytes.
- Run ExifTool for the malformed copies the way `run` does: one run per shape, a 60 s limit, `decode_lossless` on stdout, its own scratch label (for example `block-policy-live-iv`). The three existing tests run in parallel, so do not share a scratch directory.
- Regenerate seeds only with `cargo run --example fuzz_seeds`, and then check `git status` (AC6).
- ExifTool 13.55: run it, never read its source, never pass `-m`.

---

## Reflection

1. **What would I do differently next time?**
   — Measure every claim the Context makes, not only the new things the spec adds. I probed the two new shapes thoroughly but took "the DNG and the JPEG blob keep uncategorised entries" from the SPEC-027 verify note without running it. Under `AllPii`, `All` and `Everything` they do not: 24 placed files were already emptied. The builder found it at red, raised a non-blocking question instead of guessing, and kept the spec's numbers; a one-message fix round (7,932 tokens) moved the counts to every emptied file (56/28/56). The design's own rule, `emptied` computed from the block and not the name, was right; only the asserted counts rested on the unmeasured claim.

2. **Does any template, constraint, or decision need updating?**
   — No DEC change. The lesson is the one on watch, `design-must-tabulate-the-state-it-introduces`, extended to the state a spec *inherits*: a design that counts things must count the existing population too, not only what it adds. One occurrence in this form; recorded here, to be weighed at the STAGE-014 close signals walk. The build handoff's "write the numbers into the Handback" instruction worked: both handbacks carried every figure.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. Cosmetic only: four doc-comment lines from fix round 1 are wider than the files' wrap (`tests/exif_block_policy_live.rs` 470, 508, 513; `tests/fuzz_layout.rs` 9206), left as approved rather than change code after the verdict; `cargo fmt` does not wrap comments.

4. **Where was the worst defect caught?**
   — build

5. **What can a user do now that they couldn't before?**
   — none (test-only). Before: ExifTool read 24 emptied zero-entry Exif IFDs in the policy live test without any assertion, count or red-proof, and never an Exif IFD emptied to 0xA005 alone or under `GpsAndDevice`. After: 56 emptied Exif IFDs are counted and judged, shown red on their omissions (28) and on a malformed count (56); the off-by-one count ExifTool cannot see (0 of 56 warn) is a written residual; the fuzz seeds cover the 2-byte input.
