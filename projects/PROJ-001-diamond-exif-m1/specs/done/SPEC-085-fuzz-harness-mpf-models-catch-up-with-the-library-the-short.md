---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-085
  type: bug                        # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S             # stamped at ship: what it ACTUALLY took, same scale.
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
  stage: STAGE-021
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-001, DEC-012]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-019, SPEC-020, SPEC-066, SPEC-084]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-021's <capability>". Optional; null is acceptable.
value_link: "Unblocks STAGE-021's 24 h fuzz gate: the first run crashed two targets on stale harness models."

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
      handoff: HANDOFF-239
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 155444
      estimated_usd: null
      duration_minutes: 37
      recorded_at: 2026-12-26
      notes: "From the final task-notification usage: 155444 subagent tokens, 2202095 ms (36.7 min, rounded up to 37)."
    - cycle: verify
      handoff: HANDOFF-240
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 149288
      estimated_usd: null
      duration_minutes: 11
      recorded_at: 2026-12-26
      notes: "From the final task-notification usage: 149288 subagent tokens, 609768 ms (10.2 min, rounded up to 11)."
    - cycle: verify
      handoff: HANDOFF-241
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 106764
      estimated_usd: null
      duration_minutes: 6
      recorded_at: 2026-12-26
      notes: "From the final task-notification usage: 106764 subagent tokens, 356579 ms (5.9 min, rounded up to 6)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-26
      notes: "Main-loop ship; counted in STAGE-021's orchestration cost."
  totals:
    tokens_total: 411496
    estimated_usd: 0.00
    session_count: 4
shipped_at: 2026-12-26
---
# SPEC-085: Fuzz harness MPF models catch up with the library: the short next-IFD word and a scrub inside a kept image

## Context

The first 24 h `fuzz-long` run on `main` (run 51912806225, dispatched
2026-12-26 07:02 UTC at `351d98b7`) crashed two of its 13 targets.

| Target | When | Crash input (artifact) |
|---|---|---|
| `rewrite_jpeg` | chunk 1, 3 h 45 m in | `crash-rewrite_jpeg-1`: `crash-0b49845902ca3acdbcbecf12384dcb1e4f39e39e`, 10,565 bytes |
| `jpeg_segments` | chunk 2, 3 h 56 m in | `crash-jpeg_segments-2`: `crash-27032fb090977efae8c5abce32f9dd34a47c3f0e`, 621 bytes |

Both reproduce locally (macOS arm64, `nightly-2026-07-11`) with
`cargo fuzz run <target> <file>`. Neither is a library defect. In both,
the library's answer is safe and correct, and the harness's independent
model of what the answer should be is stale. This spec brings both
models up to date.

jysf chose, on 2026-12-26, to fix both in one spec. After it merges,
every target reruns for the full 24 h (SPEC-084's rule; STAGE-021's next
backlog item).

## Measured at design (2026-12-26, at `351d98b7`)

### `jpeg_segments`: a next-IFD word 0 bytes long

The input's APP2 `MPF\0` segment has length 616, so a 614-byte payload
and a 610-byte header after the signature. Its IFD0 at offset 8 declares
50 entries, so the table ends at 8 + 2 + 50 × 12 = 610: exactly at the
header's end, with **0 of the 4** next-IFD bytes present.

- **The library** (`src/jpeg/metadata.rs`, `fn mpf`, about line 545)
  reads the index with `Container::parse` (DEC-001). Since SPEC-066
  (merged 2026-12-18, PR #112) the TIFF engine reads an IFD that ends 0
  or 2 bytes short of its next word, and rejects one that ends 1 or 3
  short. See `src/tiff/mod.rs` at about line 882: "ExifTool 13.55 reads
  an IFD that ends 0 or 2 bytes short of its word and rejects 1 or 3". So
  the index is read, and 11 per-entry issues are recorded
  (`MpfImageOutsideInput` × 10 and `MpfImageNotJpeg` × 1, all `at: 3`).
- **The harness** (`fuzz/shared/jpeg_metadata_invariants.rs`,
  `fn mpf_images`, about lines 386–390; written at SPEC-019,
  2026-11-09) requires the whole table **and** the 4-byte next pointer:
  `h.get(table..end.checked_add(4)?)?`. So it predicts
  `[MpfMalformed { at: 3 }]`. The assertion at line 529
  ("extraction issues") fires.

### `rewrite_jpeg`: a scrub inside a kept embedded image

The input is policy byte `0x01` (`gps_and_device`: `[Gps, DeviceId]`)
followed by a hostile JPEG. Its MPF index (APP2 at input offset 62, so
header base 70) lists entry 4 at offset 765, size 146. That is input
bytes 835..981, which start `FF D8`, so it is a kept embedded image.
Those bytes overlap the primary image's own segments: the primary walk
reads `FF D8` at 835 as a 2-byte stray run and carries on through them.

- **The prediction** (`rewrite_invariants::predict`) is
  `Ok`, length 10,564, no removals, seven scrub patches. The first,
  `(873, 102)`, is bytes 873..975, **inside** the kept image 835..981.
  The other six are outside it.
- **The library** plans the same scrubs. Its self-check refuses the
  output: `StripError::VerifyFailed { check: MpfFields }`, from
  `src/write/verify.rs`, `fn mpf_fields`, at about line 825:
  `images(&min) != images(&mout)`. Located by tagging every
  `MpfFields` return site and rerunning the crash, then reverting. Both
  sides list the same 16 index entries and one 146-byte image, but the
  image's bytes differ because the scrub zeroed 102 of them. That is the
  check's documented rule: "the kept images are the same bytes in the
  same order".
- **The harness** guard `VerifyAllowed`
  (`fuzz/shared/rewrite_invariants.rs`, about line 2008) allows a
  `VerifyFailed` under `Pred::Ok` only if
  `predicted_output_breaks(input, spec, bytes)` holds, or for the
  stray-bytes excuse. `predicted_output_breaks` (about line 2040)
  checks four things: findings of a removed category, kept keys, scan
  region and new walk-issue kinds, and idempotence. None of them sees
  a kept embedded image change. So the guard fails, and the assertion
  at line 2128 fires.

### Where the regression tests go

`tests/fuzz_layout.rs` already `include!`s both harness modules (line
1075: `jpeg_metadata_invariants.rs`; line 6128: `rewrite_invariants.rs`)
and replays committed seeds through `metadata_invariants::check` and
`rewrite_invariants::check`. Its plants (about line 6237 on) check that
each `rewrite_invariants` guard rejects a planted wrong answer, and
`VerifyAllowed` already has plants (lines 6626, 6633, 8220, 8227, 9177,
9184).

## The rule

1. **The MPF index model reads what the engine reads.** In
   `mpf_images`, after the entry table, the next-IFD word may be whole,
   or exactly 0 or 2 bytes short of the header's end. 1 or 3 bytes
   short is still `None`, which gives `MpfMalformed`. This is the
   SPEC-066 rule, stated in the harness's own words from the bytes; it
   does not call `Container`.

   **Widened at build (jysf, 2026-12-26):** the same rule in the rewrite
   predictor's own MPF reader, `rewrite_invariants::read_mpf` (the
   builder found its `h.get(table..end.checked_add(4)?)?` at about line
   533). Shown red at `788046f6` by
   `rewrite_predictor_reads_an_mpf_index_with_a_short_next_word`: on a
   patchable index whose header ends 0 bytes into the next word, the
   library removes a comment and patches `(22, 4)` and `(42, 4)`, while
   the predictor read no index (`guards [Prediction, Records] failed`).
2. **A changed kept image breaks the prediction.**
   `predicted_output_breaks` returns `true` when the policy keeps
   embedded images (`!spec.contains(Category::EmbeddedImage)`), the
   input has an MPF index, and the embedded-image bytes of `out` differ
   from those of `input`. Compare the `Region::EmbeddedImage` data, in
   order, from `exif_core::jpeg::read` of each. This mirrors the
   library's documented check without calling it. Removing embedded
   images (`EmbeddedImage` in the spec) keeps today's behaviour.
3. **The two crash inputs are committed regression inputs and are
   replayed in CI.**
   - Commit them byte for byte as
     `fuzz/regressions/jpeg_segments/crash-27032fb090977efae8c5abce32f9dd34a47c3f0e`
     and
     `fuzz/regressions/rewrite_jpeg/crash-0b49845902ca3acdbcbecf12384dcb1e4f39e39e`.
     `fuzz/.gitignore` ignores only `target`, `corpus`, `artifacts` and
     `coverage`, so the new directory is tracked.
   - They are not added to `fuzz/seeds/`: `examples/fuzz_seeds.rs`
     generates those and `fuzz_layout` counts them.
4. **The fix is in the harnesses only.** `src/` does not change.

## Decided at design (2026-12-26)

- **One spec for both** (jysf).
- **Harness, not library.** Both library answers are safe and follow
  documented rules: SPEC-066 for the short word (as ExifTool 13.55), and
  `mpf_fields` for the kept image. Refusing the `rewrite_jpeg` input
  earlier, as a typed `Overlap`, would be a better error. But it is a
  behaviour change on hostile input only, so it is a Non-Goal.
- **Regression inputs in `fuzz/regressions/<target>/`**, not seeds, so
  the seed accounting in `fuzz_layout` is untouched.

## Goal

Both fuzz harnesses predict what the library does on the two crash
inputs from the 24 h run, the inputs are replayed in CI, and every guard
still rejects the wrong answers it rejected before.

## Non-Goals

- Changing the library (`src/`), including a typed `Overlap` for a
  scrub inside a kept image.
- The rerun of the 24 h fuzz: the next backlog item, after merge.
- Changing other harness models. The one other copy of the strict
  next-word rule, in `read_mpf`, was brought in at build by jysf (rule 1).
- Adding the inputs to `fuzz/seeds/`, or changing
  `examples/fuzz_seeds.rs`.

## Inputs

- `fuzz/shared/jpeg_metadata_invariants.rs`: `fn mpf_images`, about
  lines 356–430.
- `fuzz/shared/rewrite_invariants.rs`: `Guard::VerifyAllowed`, about
  line 2008; `fn predicted_output_breaks`, about line 2040.
- `src/tiff/mod.rs`, about lines 860–900: the SPEC-066 next-word rule
  (read it; do not change it).
- `src/write/verify.rs`, `fn mpf_fields`, about lines 800–845: the
  check being mirrored (read it; do not change it).
- `tests/fuzz_layout.rs`: the `include!`s (lines 1075, 6128), the seed
  replay (about line 6200), the plants (from about line 6237).
- The two crash files, downloaded from run 51912806225. The
  orchestrator has them under
  `/private/tmp/claude-501/s/621862471984/scratchpad/crashes/`. If they
  are absent, run
  `gh run download 51912806225 -n crash-rewrite_jpeg-1` and
  `gh run download 51912806225 -n crash-jpeg_segments-2`, each into its
  own empty directory.

## Outputs

- **Created:** `fuzz/regressions/jpeg_segments/crash-27032fb0…`,
  `fuzz/regressions/rewrite_jpeg/crash-0b498459…` (full names above).
- **Modified:** `fuzz/shared/jpeg_metadata_invariants.rs` (rule 1),
  `fuzz/shared/rewrite_invariants.rs` (rule 2), `tests/fuzz_layout.rs`
  (the tests below), and `docs/fuzzing.md` (one paragraph on
  `fuzz/regressions/`: what goes there, and that CI replays it).

## Acceptance Criteria

- [x] **AC1** `jpeg_metadata_invariants::check` passes on the
  `jpeg_segments` crash input, and `rewrite_invariants::check` passes on
  the `rewrite_jpeg` crash input. Both fail on `351d98b7`'s harnesses,
  each with the panic message recorded above.
- [x] **AC2** The MPF model accepts a next word 0 or 2 bytes short and
  rejects 1 or 3 short, in both byte orders. Each of the four cases
  matches the library's `MpfMalformed`-or-not answer on an input built
  for it.
- [x] **AC3** The new `predicted_output_breaks` clause fires only when a
  kept image's bytes change. A scrub inside a kept image under a policy
  that removes `EmbeddedImage` does not trigger it. A `VerifyFailed`
  planted on an input where no kept image changes is still rejected by
  `VerifyAllowed`, and every existing plant still passes.
- [x] **AC4** Every file under `fuzz/regressions/<target>/` is replayed
  by `tests/fuzz_layout.rs` through that target's harness check. An
  unknown target directory, or an empty one, fails the test.
- [x] **AC5** `cargo +nightly-2026-07-11 fuzz run <target> <file>` on
  each crash input exits 0. The local smoke (60 s per target, as the CI
  `fuzz-smoke`) for `jpeg_segments` and `rewrite_jpeg` is clean. The
  full suite passes, and PR CI and Process are green.

## Failing Tests

Written at design. Each is red on `351d98b7`, and the build must show it
red before the fix (record the red commit).

- **`tests/fuzz_layout.rs`**
  - `fuzz_regressions_replay_through_their_harness`: for each directory
    under `fuzz/regressions/`, map the name to its check
    (`jpeg_segments` → `exercise_jpeg` or `metadata_invariants::check`;
    `rewrite_jpeg` → `rewrite_invariants::check`), and run every file
    through it. Assert that the directory set is non-empty and
    `⊆ {jpeg_segments, rewrite_jpeg}` (extend the map when a new target
    gets one), and that each directory has at least one file. Red on
    `351d98b7`: both checks panic.
  - `mpf_model_next_word_short_by_0_2_read_1_3_malformed`: for both byte
    orders and shortfalls 0, 1, 2 and 3, build a JPEG whose APP2 `MPF\0`
    header ends that many bytes into the next-IFD word after a one-entry
    `0xB002` table. Assert that `metadata_invariants::check` passes, and
    that the library's issues contain `MpfMalformed` exactly for 1 and 3.
    Red on `351d98b7` for 0 and 2.
  - `verify_allowed_excuses_a_scrub_inside_a_kept_image`: the
    `rewrite_jpeg` crash input under `gps_and_device` passes
    `rewrite_invariants::check`. The same bytes under a policy that also
    removes `EmbeddedImage` do not use the new clause: assert
    `predicted_output_breaks` is false there, or that the library
    returns `Ok`. Red on `351d98b7` for the first half.
  - A plant: on an input with a kept embedded image and no scrub inside
    it, planting `Err(VerifyFailed("mpf-fields"))` is rejected by
    `VerifyAllowed` (and only the guards it was rejected by before). This
    must pass both before and after: it shows the new clause did not
    widen the excuse.

## Notes for the Implementer

- Rule 1 is two lines, plus the comment that says why: the next word
  may be 0 or 2 bytes short, as `src/tiff/mod.rs` reads it since
  SPEC-066. Keep the model independent: compute it from the bytes, as
  `mpf_images` already does.
- For rule 2, the region data is `Region::EmbeddedImage { data, .. }`.
  Compare `Vec<&[u8]>` in order. If `jpeg::read(out)` fails, the
  existing `Jpeg::parse` arm already returns `true`.
- Do not change `src/`. If a library change looks necessary, stop and
  say so in the handback.
- Search `fuzz/shared/` for other copies of the strict next-word rule
  (`checked_add(4)` after an entry table), and list them in the
  handback.

## Changed at build / verify

- **Build (HANDOFF-239, Sonnet):** `9fab4522` red (three tests red with
  the recorded panics; the no-change plant passing), `6d16c7fd` green
  (rules 1 and 2, `fuzz/regressions/`, docs, CHANGELOG). Full suite on
  `6d16c7fd`: 2526 passed. Local replays exit 0; 60 s smokes clean.
  It found a third copy of the strict next-word rule, in
  `rewrite_invariants::read_mpf`, and left it as instructed.
- **Widened (jysf, 2026-12-26):** that copy fixed here, by the
  orchestrator. Red `788046f6`
  (`rewrite_predictor_reads_an_mpf_index_with_a_short_next_word`: the
  library patched `(22, 4)` and `(42, 4)`, the predictor read no index),
  green `082e400c`. Full suite on `082e400c`: 2527 passed, 0 failed,
  0 SKIP.
- **Verify (HANDOFF-240, Opus): punch list.** AC3's removing-policy half
  had no test that could fail: mutating the clause's condition to
  `if true` left all 121 `fuzz_layout` tests green (M7). Its other six
  mutations went red. It could not build an input the kept-image clause
  excuses wrongly: with no MPF index there are no `EmbeddedImage`
  regions, and a gained one is already a `kept_keys` change.
- **Fix (`dd34ddd2`, orchestrator):** the verifier's plant,
  `VerifyFailed mpf-fields where the policy removes the embedded images`
  (head `[6, 0x03, 0x20]`); red under M7, green otherwise.
- **Re-verify (HANDOFF-241, Opus): approved at `dd34ddd2`.** All seven
  mutations red; the plant fails only `VerifyAllowed`.
- **Follow-ups, not blocking:** `check_plants` checks that the planted
  guard is among the failures, not that it is the only one; the replay
  test would fail on a stray `.DS_Store` under `fuzz/regressions/`.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — At design, grep every harness for the code shape of the rule being fixed, not just the one the crash names; the builder found the third copy only because the handoff asked.

2. **Does any template, constraint, or decision need updating?**
   — Yes: a new lesson, `a-rule-change-must-reach-every-independent-model`, at N=1. SPEC-066 changed the TIFF engine's next-IFD-word rule and its own models, but two MPF readers in the fuzz harnesses kept the old rule for eight days.

3. **Is there a follow-up spec I should write now before I forget?**
   — Yes: the 24 h rerun of every target on `main` after this merges, and its record in `docs/fuzzing.md` (STAGE-021's next backlog item).

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — verify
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
   — none: `src/` is unchanged. Before, the 24 h fuzz gate could not pass (two targets crashed on stale harness models); now both crash inputs pass and are replayed in CI, so the rerun can judge the library.
