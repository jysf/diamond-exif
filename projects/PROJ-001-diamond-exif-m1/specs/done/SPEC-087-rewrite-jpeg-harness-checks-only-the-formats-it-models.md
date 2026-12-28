---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-087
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
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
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
  decisions: [DEC-020, DEC-022]    # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-038, SPEC-084, SPEC-085, SPEC-086] # [SPEC-NNN]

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
value_link: "Unblocks STAGE-021's 24 h fuzz gate: the third run crashed rewrite_jpeg on a WebP input its harness did not skip."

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
  tokens_estimate: 220000
  sessions:
    - cycle: build
      handoff: HANDOFF-244
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 128337
      estimated_usd: null
      duration_minutes: 54
      recorded_at: 2026-12-27
      notes: "From the final task-notification usage: 128337 subagent tokens, 3231415 ms (53.9 min, rounded up to 54)."
    - cycle: verify
      handoff: HANDOFF-245
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 101606
      estimated_usd: null
      duration_minutes: 5
      recorded_at: 2026-12-27
      notes: "From the final task-notification usage: 101606 subagent tokens, 296394 ms (4.9 min, rounded up to 5)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-27
      notes: "Main-loop ship; counted in STAGE-021's orchestration cost."
  totals:
    tokens_total: 229943
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-27
---

# SPEC-087: Rewrite JPEG harness checks only the formats it models

## Context

The third 24 h run on `main` (run 52185955403, dispatched 2026-12-27
23:09 UTC at `d447b154`, after SPEC-086) crashed one of its 13 targets.

| Target | When | Crash input (artifact) |
|---|---|---|
| `rewrite_jpeg` | chunk 1, 1 h 19 min in (2026-12-28 00:28 UTC), after 1,373,681 runs | `crash-rewrite_jpeg-1`: `crash-105c67ba7ef13e7e4b8fd12b6a9394be80e79884`, 403 bytes |

The other 12 targets were clean and still in chunk 1 at 2026-12-28
02:38 UTC.

As in SPEC-085 and SPEC-086, the library is right and the harness's
independent model is stale. This spec brings it up to date. After it
merges, every target reruns for the full 24 h (SPEC-084's rule).

## Measured at design (2026-12-27, at `d447b154`)

- **The panic:** `fuzz/shared/rewrite_invariants.rs:2164` (the
  `assert!` in `check_input`), guards `[ErrClass]` failed, policy `all`.
  The library's result is `Err Unstrippable("other", 20)`; the prediction
  is `NotAJpeg`.
- **What the input is:** policy byte `0x42` (`all`), then 402 bytes that
  start `RIFF`, a size of `0x33333302`, `WEBP`. `exif_core::audit::sniff`
  calls it `Sniffed::Webp` (`src/audit/sniff.rs:54`), so `strip` sends it
  to `webp::plan` (`src/write/mod.rs:428`). The WebP planner refuses it at
  offset 20; the harness's `flatten_err` files every reason it does not
  name as `"other"`. That refusal is correct.
- **The harness:** `check_input` (`rewrite_invariants.rs`, about lines
  2150–2158) skips a fixed list, `Sniffed::Tiff | Sniffed::Png` ("a
  classic TIFF is stripped in place since SPEC-022 and a PNG since
  SPEC-037"). SPEC-038 (`30825c3b`, DEC-022) made WebP strippable and did
  not add `Sniffed::Webp`. `predict` (about line 1418) returns `NotAJpeg`
  for anything that does not start `FF D8`, so every WebP input is
  predicted wrong. The fuzzer reached a `RIFF....WEBP` header from JPEG
  seeds for the first time in this run.
- **The library's dispatch** (`src/write/mod.rs`, `fn strip`, about lines
  404–437): `Jpeg`, `Tiff`, `Png` and `Webp` go to their planners;
  `Empty` and `Unknown` give `StripError::NotJpeg`; `Heic` gives
  `Unsupported { kind: Heic }`; every other sniff (`BigTiff`, `Gif`, and
  any later one) gives `Unsupported`. `Sniffed` is `#[non_exhaustive]`
  and has nine variants today.
- **The other rewrite harnesses** are already allow-lists:
  `rewrite_png` and `rewrite_webp` return unless the sniff is their own
  format (`rewrite_png_invariants.rs:933`, `rewrite_webp_invariants.rs:1055`),
  and `rewrite_tiff` checks its invariants only for `Sniffed::Tiff`
  (`fuzz_targets/rewrite_tiff.rs:104`). Only `rewrite_jpeg` uses a deny
  list.
- **Reproduced locally:** `cargo +nightly-2026-07-11 fuzz run
  rewrite_jpeg <crash file>` panics as above. Adding `Sniffed::Webp` to
  the skip makes it exit 0. The trial edit was reverted.

## The rule

1. **`rewrite_jpeg` checks only what its model predicts.** A new
   `pub fn models(s: Sniffed) -> bool` in `rewrite_invariants` is true for
   `Jpeg` and for the sniffs the library refuses whole: `Empty`,
   `Unknown`, `BigTiff`, `Heic` and `Gif`. It is false for everything
   else (today `Tiff`, `Png` and `Webp`, each with its own target), so a
   sniff added later is skipped, not mispredicted. `check_input` returns
   early when `models(sniff(input))` is false. Typed in the harness, not
   computed from the library (`ContainerKind::strippable` stays unused
   there): the harness stays independent. The comment names the spec
   that made each skipped format strippable (SPEC-022, SPEC-037,
   SPEC-038).
2. **A test keeps `models` equal to what the library does.** It lives in
   `tests/fuzz_layout.rs`, not in the harness. For one sample input per
   `Sniffed` variant (the magic bytes from `src/audit/sniff.rs`, padded to
   at least 12 bytes, plus the empty input and an unknown one):
   - the sample's `sniff` is the variant it is meant for, and the samples
     cover nine distinct variants;
   - `models(sniff(x))` is true if and only if the sniff is `Jpeg` or
     `exif_core::write::strip(x, policy)` returns `Err(NotJpeg)` or
     `Err(Unsupported { .. })`, for each of the harness's policies.

   The test names the variant that differs. So if HEIC (or any format)
   becomes strippable, the test fails until the harness learns it.
3. **The crash input is a committed regression input.** Commit it byte
   for byte as
   `fuzz/regressions/rewrite_jpeg/crash-105c67ba7ef13e7e4b8fd12b6a9394be80e79884`,
   replayed by the existing `fuzz_regressions_replay_through_their_harness`.
4. **The fix is in the harness and tests only.** `src/` does not change.

## Decided at design (2026-12-27)

- **Fix it now** (jysf: "Start the fix spec"). Run 52185955403 is red
  already (rewrite_jpeg cannot reach 86,400 s). Whether its other 12
  targets finish is jysf's call.
- **An allow-list, not one more row in the deny list.** This is the third
  stale harness model in three runs (signal
  `a-rule-change-must-reach-every-independent-model`, N=2 at SPEC-086).
  A deny list fails open the next time a format becomes strippable; an
  allow-list skips it, and the test in rule 2 says so out loud. It also
  matches the other three rewrite harnesses.
- **The test compares; the harness does not call.** As in SPEC-086.

## Goal

The rewrite JPEG harness checks an input only when its model predicts
the library's answer, and the rerun's crash input is replayed in CI. A
test keeps that list equal to the library's strip dispatch for every
sniffed format.

## Non-Goals

- Changing the library (`src/`), DEC-020 or DEC-022.
- Checking WebP, PNG or TIFF inputs in `rewrite_jpeg` (their own targets
  do).
- The next 24 h rerun: after merge, dispatched by jysf.
- Reading run 52185955403's later chunks. If another target crashes,
  that is its own spec.
- Naming WebP refusal reasons in `flatten_err` (not needed once WebP is
  skipped).
- Adding the input to `fuzz/seeds/`.

## Inputs

- `fuzz/shared/rewrite_invariants.rs`: `check_input`, about lines
  2150–2170; `predict`, about line 1418; `flatten_err`, about line 158.
- `fuzz/shared/rewrite_png_invariants.rs:933` and
  `fuzz/shared/rewrite_webp_invariants.rs:1055`: the allow-list shape.
- `src/audit/sniff.rs`: `enum Sniffed` and `fn sniff` (read; do not
  change).
- `src/write/mod.rs`: `fn strip`, about lines 404–437, and
  `enum StripError` (read; do not change).
- `tests/fuzz_layout.rs`: the `include!` of `rewrite_invariants`
  (about line 6128) and `fuzz_regressions_replay_through_their_harness`
  (about line 6740).
- The crash file:
  `/private/tmp/claude-501/s/621862471984/scratchpad/run3_art/rewrite_jpeg/crash-105c67ba7ef13e7e4b8fd12b6a9394be80e79884`
  (SHA-1 `105c67ba7ef13e7e4b8fd12b6a9394be80e79884`). If it is absent,
  run `gh run download 52185955403 -n crash-rewrite_jpeg-1` into a new,
  empty directory.

## Outputs

- **Created:**
  `fuzz/regressions/rewrite_jpeg/crash-105c67ba7ef13e7e4b8fd12b6a9394be80e79884`.
- **Modified:** `fuzz/shared/rewrite_invariants.rs` (rule 1),
  `tests/fuzz_layout.rs` (rule 2), `docs/fuzzing.md` (in "The run that
  gates M1", after the paragraph on the rerun: the third run 52185955403
  crashed `rewrite_jpeg` in chunk 1 on a WebP input the harness did not
  skip; keep the placeholder for the run that passes, now "after SPEC-087
  merges"), and `CHANGELOG.md` (one line under Unreleased).

## Acceptance Criteria

- [x] **AC1** `rewrite_invariants::check` passes on the new crash input,
  and fails on it at `d447b154`'s harness with the panic above.
- [x] **AC2** The equality test passes. It fails on `d447b154`'s skip
  list (with `models` holding that list) and names `Webp`. Add a
  strippable sniff to `models`, or drop a refused one from it, and it
  fails.
- [x] **AC3** `cargo +nightly-2026-07-11 fuzz run rewrite_jpeg <file>`
  on the new input exits 0. A 60 s smoke of `rewrite_jpeg` and
  `rewrite_webp` is clean, using a scratch corpus as the **first**
  directory (never a `fuzz/seeds/` directory first).
- [x] **AC4** The full suite passes with 0 SKIP. PR CI and Process are
  green, and the handback lists every workflow run on its commit.

## Failing Tests

Written at design. Each is red at `d447b154`. The build shows it red
before the fix, and records the red commit.

- **`tests/fuzz_layout.rs`**
  - `fuzz_regressions_replay_through_their_harness` (exists): red once
    the new input is committed, with the panic above.
  - `jpeg_harness_models_exactly_the_formats_strip_refuses` (new): rule
    2. Red with `models` holding `d447b154`'s list (true for all but
    `Tiff` and `Png`), naming `Webp`.

## Notes for the Implementer

- Make the red commit add the crash file, the new test, and `models`
  holding the **old** list, with `check_input` calling it, so behaviour
  is unchanged. Then the green commit changes `models` to the
  allow-list.
- `Sniffed` is `#[non_exhaustive]`, so the match in `models` needs a
  wildcard. Make the wildcard arm `false`.
- The harness's policies: use whatever `decode` can produce (see
  `StripPolicy` there). If the library's answer for a sample differs by
  policy, stop and report it: it is a design question.
- Do not change `src/`. If the equality test shows a difference other
  than `Webp`, stop and report it.
- List every workflow run on the handback's commit (CI and Process), and
  its conclusion.

## Changed at build / verify

- **Build (HANDOFF-244, Sonnet):** `7c017066` red (121 passed, 2 failed:
  the replay with `[ErrClass]` / `NotAJpeg`, and the equality test naming
  `Webp under policy gps`), `70126ed5` green, `72fd53d4` docs. Full suite
  on `c5d6bbc9`: 2,529 passed, 0 failed, 35 ignored, no SKIP. Its AC2
  trials (`Png` true, `Heic` false, `Jpeg` false) each went red and named
  the variant.
- **As built:** `models` is a `matches!` over the six modelled sniffs, not
  a `match` with a wildcard arm (clippy's `match_like_matches_macro`
  rejects that); any sniff not named is still false. The test's policies
  are `decode(&[b, 0xFF, 0xFF, 0xFF])` for `b` in `0..=7`, every arm of
  `decode`.
- **Verify (HANDOFF-245, Opus): approved at `96f1ab9d`.** All seven of
  its mutations went red: `Tiff` or `Webp` true; `Gif`, `BigTiff`,
  `Empty` or `Unknown` false; a sample dropped (the nine-variant check);
  the early return dropped (the replay).
- **Follow-up, not blocking:** the comment on `models` still says "the
  wildcard arm", though `matches!` supplies it.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Write a dispatch-equality test at SPEC-038, when WebP became
   strippable. Better still, gate every harness on an allow-list from the
   start, as the PNG and WebP harnesses already were.

2. **Does any template, constraint, or decision need updating?**
   — No template change. Signal `a-rule-change-must-reach-every-independent-model`
   reaches N=3, its bar, and goes to `open` for the STAGE-021 close: three
   stale harness models in three runs (SPEC-085, SPEC-086, SPEC-087).

3. **Is there a follow-up spec I should write now before I forget?**
   — None now. The next 24 h run is jysf's dispatch after merge; the
   `models` comment wording joins the STAGE-021 close list.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — none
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
   — none: a test-harness fix; the library's answer was already right.
