---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-045
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: null          # stamped at ship: what it ACTUALLY took, same scale.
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
  stage: STAGE-016
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-021, DEC-022]    # [DEC-NNN, DEC-MMM]
  constraints: [test-before-implementation, no-new-top-level-deps-without-decision]
  related_specs: [SPEC-044]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-044]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-016's <capability>". Optional; null is acceptable.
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
  tokens_estimate: 400000            # S: two comparisons in verify.rs, WebP verify unit tests, a memory test; build plus one verify
  sessions:
    - cycle: build
      handoff: HANDOFF-113
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 175633
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-03
      notes: "One part, one subagent (claude-sonnet-5-5); it has no token counter, so the orchestrator recorded the harness figure: 175,633 tokens, 64 tool calls, 907 s. PR #85, red 2a0b863, green 7c0db97."
    - cycle: verify
      handoff: HANDOFF-114
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 190586
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-03
      notes: "Verify of PR #85 at bd48a8a by one subagent (claude-opus-5-5) with no token counter: the orchestrator recorded the harness figure (190,586). Verdict PUNCH LIST: one M (the PNG length-check mutant survives every test), one L (no verify_webp unit test catches an input-side flag mask)."
    - cycle: build
      handoff: HANDOFF-115
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 111849
      estimated_usd: null
      duration_minutes: 40
      recorded_at: 2026-12-03
      notes: "Tests only, no library change. The subagent has no token counter, so the orchestrator recorded the harness figure: 111,849 tokens, 24 tool calls, 542 s. Tests e86675d."
    - cycle: verify
      handoff: HANDOFF-116
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 135348
      estimated_usd: null
      duration_minutes: 45
      recorded_at: 2026-12-03
      notes: "Re-verify of the SPEC-045 punch-list round, PR #85 at 085bd7d, by one subagent (claude-opus-5-5) with no token counter: the orchestrator recorded the harness figure (135,348). Verdict APPROVED at 085bd7d: both punch items closed by tests that fail under the planted faults, library unchanged, gates green."
  totals:
    tokens_total: 613416
    estimated_usd: 0.00
    session_count: 4
---

# SPEC-045: Borrowed chunk comparison in PNG and WebP verify (#4): no owned copies of fixed chunks; the VP8X flag mask is applied only to a VP8X whose data has the flags byte; peak memory measured

## Context

Review finding #4 (STAGE-016, PROJ-001). The PNG and WebP verifiers' `fixed` closures (`src/write/verify.rs:314`, `:487`) copy every kept chunk, image data included, into owned buffers on both sides; a 50 MB image peaks at about 263 MB in strip. The WebP comparison masks the VP8X ICC, EXIF and XMP flag bits. Triage evidence: STAGE-016 Design Notes item 4.

## Goal

PNG and WebP verification compares borrowed chunk bytes in order with no copies, keeping the VP8X flag-mask semantics exactly (mask only when the flags byte exists), and peak strip memory on a large image is measured lower.

## Design measurements (2026-12-03, at `35ca294`)

**Probe.** `/private/tmp/claude-501/spec045-design/probe/src/f4.rs`, run on Rust 1.90.0 with peak resident memory from `/usr/bin/time -l` (macOS, bytes). It is the triage probe, with one change: the input is built in place, with no second buffer, so the peak is the strip's own and not the input builder's. The triage's 263 MB included that builder copy. Its two shapes:
- a PNG with an `n` MiB `IDAT`, stripped under `AllPii`, which removes one `tEXt`;
- a WebP with an `n` MiB `VP8L`, stripped under `All`, which removes one `XMP `.

**Release build, peak resident memory:**

| Input | Build only | Strip, today | Strip, prototype (borrowed) |
|---|---|---|---|
| PNG 12 MiB | | 52.3 MB (4.16×) | 27.1 MB (2.15×) |
| PNG 50 MiB (52.4 MB) | 54.1 MB | 211.7 MB (4.04×) | 106.8 MB (2.04×) |
| PNG 100 MiB | | 421.4 MB (4.02×) | 211.6 MB (2.02×) |
| WebP 12 MiB | | 52.2 MB | 27.0 MB |
| WebP 50 MiB | 54.1 MB | 211.6 MB (4.04×) | 106.7 MB (2.04×) |
| WebP 100 MiB | | 421.3 MB | 211.6 MB |

**Debug build** (the test profile), 50 MiB:
- **Today:** PNG 212.4 MB, WebP 212.3 MB (4.05×).
- **Prototype:** 107.5 MB and 107.4 MB (2.05×).
- **Time:** the PNG strip takes 6.9 s in debug, the WebP 0.24 s. The PNG time is the CRC over the image chunk, which the change does not touch.

**What the prototype was.** A scratch copy of the tree, `/private/tmp/claude-501/spec045-design/tree/`. It compares the non-removable chunks as `Vec<&[u8]>` on each side (PNG), and pairwise with the VP8X mask applied in the comparison (WebP), with no `to_vec`. The peak falls to the input plus the output. So the two `fixed` closures account for the whole excess, and no other large copy is on the strip path.

**What is already right.** The VP8X mask is applied only to a `VP8X` whose data holds the flag byte (`c.3.len() >= WEBP_VP8X_FLAGS`, `verify.rs:492`); the design keeps that rule exactly. No WebP `verify_webp` unit test exists today: `src/write/verify_tests.rs` has PNG cases only. WebP is covered by `tests/strip_webp.rs`, the `rewrite_webp` fuzz harness and the oracle tests.

## Design

1. **No owned copies in check (c).**
   - **PNG.** The non-removable chunks of each side are compared in order as borrowed slices. Either collect `Vec<&[u8]>` per side (a pointer per chunk, not the bytes), or walk both filtered iterators together without collecting.
   - **WebP.** The non-removable chunks are compared pairwise, in order, through a small comparison function:
     - Two `VP8X` chunks whose data both hold the flag byte (data length `>= WEBP_VP8X_FLAGS`) are equal when:
       - their frames are the same length;
       - every byte other than the flag byte (frame offset 8) is equal;
       - the flag bytes are equal under `!(FLAG_ICC | FLAG_EXIF | FLAG_XMP)`.
     - Any other pair is equal when its bytes are equal.
     - The two sequences must also be the same length.
   - This is the same relation as today's masked-copy comparison:
     - a `VP8X` with the flag byte has its three bits ignored here (check (f) compares them);
     - one without the flag byte is compared whole;
     - a pair where only one side holds the flag byte has frames of different lengths, so it is unequal either way.
2. **Smaller copies.** The RIFF header `words` comparison also borrows (`d.get(..4)` against `d.get(..4)`, `d.get(8..12)` against `d.get(8..12)`). The other `to_vec` in `verify.rs` is `mpf_fields`, the JPEG embedded images (`:807`). It is out of scope (JPEG, not named by the finding), and a non-goal.
3. **No semantic change.** Every check returns what it returns today for every input and output. The evidence:
   - the new WebP verify unit tests, guards that pass before and after;
   - the existing PNG ones;
   - SPEC-044's strip digest over the four rewrite corpora, unchanged;
   - `tests/strip_webp.rs`, the oracle tests and the fuzz smokes.

No DEC: DEC-021 clause 6 and DEC-022 clause 9 (the self-checks) are unchanged in meaning. Only how the comparison is computed changes.

## Inputs

- `src/write/verify.rs`:
  - `png_chunks`, `verify_png` (257, the `fixed` closure at 314);
  - `webp_chunks`, `WEBP_VP8X_FLAGS`, `webp_removable`, `verify_webp` (435, `words` at 476, `fixed` at 487).
- `src/write/webp.rs`: `FLAG_ICC`, `FLAG_EXIF`, `FLAG_XMP`, `removable`.
- `src/write/verify_tests.rs`: the PNG helpers (`png_chunk`, `png`, `verify_png`, `rm`), the pattern for new WebP helpers.
- `tests/support/cli_tree.rs`: `peak_from` and `run_measured`, the `/usr/bin/time` pattern; `skip` and `DIAMOND_EXIF_REQUIRE_CLI_FS` (CI sets it to 1, `ci.yml:107`).
- `tests/support/tools.rs:600` onward: the self-spawning `#[ignore]` child-test pattern (`env_limit_child`).
- `tests/strip_digests.rs` (SPEC-044): the no-change guard. It is not re-blessed.
- The probe: `/private/tmp/claude-501/spec045-design/probe/` (`src/f4.rs`). Copy it; do not edit it in place.

## Outputs

- **`src/write/verify.rs`:** the two `fixed` closures and `words` replaced by borrowed comparisons. A private helper for the WebP pair relation, if useful. Nothing else.
- **`src/write/verify_tests.rs`:** WebP verify unit tests (Failing Tests).
- **`tests/strip_memory.rs`** (new): the peak-memory test, a parent that spawns its own test binary as the child under `/usr/bin/time`. If the builder reuses `peak_from`, it may move it to a shared support module; the CLI tests must still use the same function.
- **`CHANGELOG.md` `[Unreleased]`,** under `### Changed`: the peak memory of a PNG or WebP strip, before and after, from repeated measurements.
- No new public item, dependency or `unsafe`.

## Acceptance Criteria

- [ ] **AC1. Peak memory.** `tests/strip_memory.rs`:
  - **Parent tests.** `png_strip_peak_memory_is_about_twice_the_input` and `webp_strip_peak_memory_is_about_twice_the_input`. Each runs the test binary's own `#[ignore]` child, `strip_memory_child` (selected by an environment variable), under `/usr/bin/time` (`-l` on macOS, `-v` on Linux). It parses the peak with the same function the CLI tests use.
  - **The child.** It builds the 32 MiB shape in place, as the probe does, strips it under the policy, and prints the input and output lengths.
  - **The assert.** The parent asserts the child succeeded and its peak is at most 2.5× the input length.
  - **When it cannot measure.** Without `/usr/bin/time`, the test skips loudly through `skip`, which fails under `DIAMOND_EXIF_REQUIRE_CLI_FS=1`.
  - **Red.** About 4.05× today in debug.
  - **Release.** With the copied probe, record before and after at 12, 50 and 100 MiB for both containers: the median of 3 runs each. After is at most 2.2× the input at 50 and 100 MiB.
- [ ] **AC2. The comparison's meaning is unchanged.** New `verify_webp` unit tests in `src/write/verify_tests.rs`, each with a minimal WebP built in the test:
  - (i) A clean removal of an `XMP ` chunk, with the `VP8X` XMP bit cleared, passes.
  - (ii) An output whose `VP8X` flag byte differs from the input's in a bit outside the three (for example `0x10`, alpha) fails `Check::Scan`.
  - (iii) A `VP8X` whose data is shorter than 4 bytes is compared whole: a change in its first data byte fails `Check::Scan`. The input must be one the WebP walk accepts; if it rejects it, record that and test what it does accept.
  - (iv) One changed byte in a kept `VP8L` fails `Check::Scan`.
  - (v) An extra kept chunk in the output, or one missing, fails `Check::Scan`.
  - (vi) One changed byte in the RIFF header's `WEBP` word fails `Check::Scan`.

  For PNG, add an extra or missing non-removable chunk case beside the existing `png_a_changed_image_chunk_fails_check_scan`. These are guards: they pass before and after. Show each red on the unchanged verifier by planting a fault in a scratch copy: a comparison that ignores the flag byte entirely, or that drops the length check. Record which test caught which fault.
- [ ] **AC3. No output change.** `tests/strip_digests.rs` (SPEC-044) passes unchanged: `git diff <red> HEAD -- tests/golden/` is empty.
- [ ] **AC4. No owned chunk copies.** `verify_png` and `verify_webp` hold no `to_vec`, `to_owned`, `clone` or `Vec<Vec<u8>>` of chunk bytes. Checked by reading the diff; AC1 is the behavioural evidence.
- [ ] **AC5. Changelog.** The `[Unreleased]` entry in Outputs, with the measured numbers (medians).
- [ ] **AC6. Gates.**
  - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips);
  - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
  - clippy on latest stable;
  - 60 s smokes of `rewrite_png` and `rewrite_webp`, clean.

## Failing Tests

Written first, in the red commit.

- **`tests/strip_memory.rs`:**
  - `png_strip_peak_memory_is_about_twice_the_input`: AC1. Red at about 4.05×.
  - `webp_strip_peak_memory_is_about_twice_the_input`: AC1. Red at about 4.05×.
  - `strip_memory_child` (`#[ignore]`, run by the two above).
- **`src/write/verify_tests.rs`:** the six `verify_webp` cases and the PNG chunk-count case of AC2. Guards, green at red; each is shown red against a planted fault.

## Non-Goals

- `mpf_fields`' JPEG embedded-image copies (`verify.rs:807`), and any JPEG or TIFF verify memory.
- The audit's own allocations, and the output buffer: `apply` must build the output.
- Changing any check's meaning, any refusal or any `Check` variant.
- Preview parity (SPEC-046).

## Notes for the Implementer

- Keep the five-lint deny set in `src/`: no indexing (`get`), checked arithmetic, no panics.
- The `VP8X` flag byte is at frame offset 8: the 8-byte chunk header, then the data. Compare `get(..8)`, `get(9..)` and the masked `get(8)`, plus the frame lengths.
- The memory child must build its input without a second full-size buffer. The probe shows how: `resize` in place for PNG, and the RIFF header spliced in front of the WebP body. Otherwise the builder's own peak hides the strip's.
- A PNG `IDAT` with a wrong CRC is accepted by the strip, so the child need not compute one. It still takes about 4 s in debug at 32 MiB.
- Release figures: copy the probe to your scratch directory and point its path dependency at your checkout. Run it at the red and at the green commit.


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
