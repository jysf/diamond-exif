---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-086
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
  decisions: [DEC-008, DEC-012]    # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-023, SPEC-084, SPEC-085] # [SPEC-NNN]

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
value_link: "Unblocks STAGE-021's 24 h fuzz gate: the rerun crashed rewrite_jpeg on a stale harness tag table."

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
  tokens_estimate: 200000
  sessions:
    - cycle: build
      handoff: HANDOFF-242
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 121037
      estimated_usd: null
      duration_minutes: 52
      recorded_at: 2026-12-27
      notes: "From the final task-notification usage: 121037 subagent tokens, 3099685 ms (51.7 min, rounded up to 52)."
    - cycle: verify
      handoff: HANDOFF-243
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 116372
      estimated_usd: null
      duration_minutes: 8
      recorded_at: 2026-12-27
      notes: "From the final task-notification usage: 116372 subagent tokens, 470111 ms (7.8 min, rounded up to 8)."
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
    tokens_total: 237409
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-27
---

# SPEC-086: Rewrite harness tag table catches up with the DNG identity tags

## Context

The 24 h rerun on `main` (run 52020029585, dispatched 2026-12-26 22:44 UTC
at `a7f249c4`, after SPEC-085) crashed one of its 13 targets.

| Target | When | Crash input (artifact) |
|---|---|---|
| `rewrite_jpeg` | chunk 2, 48 min in (2026-12-27 04:22 UTC) | `crash-rewrite_jpeg-2`: `crash-35029b51bb6294a12b1efdd20bec0f7efd15a6c2`, 16,372 bytes |

All 13 targets finished chunk 1 clean, each with `-max_total_time=17280`
(rewrite_jpeg: 5,335,454 runs in 17,281 s). The other 12 are clean through
chunk 3 as of 2026-12-27 15:18 UTC.

As in SPEC-085, the library is right and the harness's independent model
is stale. This spec brings it up to date. After it merges, every target
reruns for the full 24 h (SPEC-084's rule).

## Measured at design (2026-12-27, at `a7f249c4`)

- **The panic:** `fuzz/shared/rewrite_invariants.rs:2157`, guards
  `[Records, EntryPrediction, KeptEntriesIntact]` failed, policy `all_pii`.
  The library's result and the prediction are both `Ok`, length 16,327,
  with the same two `FreeText` comment removals. The library's patch list
  has one more entry than the prediction's: `(13705, 22)`.
- **What that is:** the input is policy byte `0x02` (`all_pii`) and a
  hostile JPEG. Its last Exif APP1 sits at file offset 13398 (TIFF base
  13408, little-endian). Its IFD0 has 11 entries, and the tenth is tag
  `0xC614` (UniqueCameraModel), ASCII, count 22, value offset `0x12A`. In
  the harness's coordinates, which drop the policy byte, that value is
  `(13705, 22)`.
- **The library** files `0xC614` and `0xC615` under `CameraModel`,
  `0xC68B` under `FreeText`, and `0xC634` under `MakerNote`
  (`src/audit/category.rs`, `fn by_id`, about lines 176–207; DEC-008
  amendment, SPEC-023, 2026-11-19). `all_pii` removes `CameraModel`, so
  the library blanks the value. That is correct.
- **The harness** (`rewrite_invariants::ncat`, about lines 1034–1061,
  "DEC-008's tag table, typed again for the naive editor") has none of
  those four ids. So it predicts the entry is kept, and three guards
  fail.
- **The other copy** (`audit_invariants::by_id`,
  `fuzz/shared/audit_invariants.rs`, about lines 240–290, 44 rows) already
  has all four ids. No other `fuzz/shared/` file types the table
  (searched for `0x0110` and `0xA433`).
- **Reproduced locally:** with the crash file under
  `fuzz/regressions/rewrite_jpeg/`, `fuzz_regressions_replay_through_their_harness`
  fails with the same panic. Adding the four ids to `ncat` makes it
  pass. Then all of `fuzz_layout` passes except
  `verify_allowed_excuses_a_scrub_inside_a_kept_image`: its helper
  `rewrite_crash_input()` (about line 6940) reads the **first** entry of
  `read_dir`, which is unordered, and picked up the new file (policy byte
  2, not 1). Both trial edits were reverted.

## The rule

1. **`ncat` has DEC-008's whole table.** Add `0xC614 | 0xC615` to
   `CameraModel`, `0xC68B` to `FreeText`, and `0xC634` to `MakerNote`,
   with a comment naming the SPEC-023 amendment. Typed in the harness,
   not called from the library: the harness stays independent.
2. **A test keeps every typed copy equal to the library's table.** It
   lives in `tests/fuzz_layout.rs`, not in the harnesses, so the
   harnesses still do not call `categorize`. For every tag id
   `0..=0xFFFF`:
   - `rewrite_invariants::ncat(role, tag, ifd1_jpeg)` equals
     `exif_core::audit::categorize(kind, tag)` for each role the harness
     uses with a kind of the same meaning: `"ifd0"`/`Ifd0`,
     `"exif"`/`Exif`, `"chain"`/`Chain`, `"sub"`/`Sub`, `"gps"`/`Gps`,
     `"interop"`/`Interop`, and `"ifd1"`/`Ifd1`. For `"ifd1"`, leave
     out `0x0111`: its rule needs the whole IFD (the library applies it
     in `audit`, not `categorize`).
   - `audit_invariants::by_id(tag)` equals
     `categorize(IfdKind::Ifd0, tag)` written as its `Debug` name.

   The test names the first id that differs, and the copy. Make `ncat`
   and `by_id` reachable from the test (`pub` inside their modules) if
   they are not; do not change what they compute.
3. **The crash input is a committed regression input.** Commit it byte
   for byte as
   `fuzz/regressions/rewrite_jpeg/crash-35029b51bb6294a12b1efdd20bec0f7efd15a6c2`,
   replayed by the existing `fuzz_regressions_replay_through_their_harness`.
4. **Tests that read a regression input name it.**
   `rewrite_crash_input()` reads
   `crash-0b49845902ca3acdbcbecf12384dcb1e4f39e39e` by name. No test
   picks a file by `read_dir` order.
5. **The fix is in the harness and tests only.** `src/` does not change.

## Decided at design (2026-12-27)

- **Fix now, while the run finishes** (jysf). Run 52020029585 is red
  already (rewrite_jpeg cannot reach 86,400 s). Its other 12 targets keep
  running, to find any other stale model before the next rerun.
- **A table-equality test, not only the four rows.** This is the second
  time in two runs that a harness copy fell behind a library rule
  (signal `a-rule-change-must-reach-every-independent-model`, N=1 at
  SPEC-085). A test that compares every id stops this class of drift;
  four rows alone fix only this one.
- **The test compares; the harness does not call.** The independence
  rule (the header of `rewrite_invariants.rs`) is kept.

## Goal

The rewrite harness predicts what the library does on the rerun's crash
input. That input is replayed in CI. Both typed copies of DEC-008's table
are tested equal to the library's on every tag id.

## Non-Goals

- Changing the library (`src/`) or DEC-008.
- The next 24 h rerun: after merge, dispatched by jysf.
- Reading run 52020029585's later chunks. If another target crashes,
  that is its own spec.
- The SPEC-085 follow-ups (`check_plants` exactness, a stray `.DS_Store`
  under `fuzz/regressions/`).
- Adding the input to `fuzz/seeds/`.

## Inputs

- `fuzz/shared/rewrite_invariants.rs`: `fn ncat`, about lines 1034–1061,
  and its callers (about lines 1114, 1211, 1227).
- `fuzz/shared/audit_invariants.rs`: `fn by_id`, about lines 240–290.
- `src/audit/category.rs`: `fn categorize`, about line 164, and
  `fn by_id`, about line 174 (read; do not change).
- `src/tiff/mod.rs`: `pub enum IfdKind`, about line 254.
- `tests/fuzz_layout.rs`: the `include!`s (lines 1075, 1277, 6128),
  `fuzz_regressions_replay_through_their_harness` (about line 6740) and
  `rewrite_crash_input` (about line 6941).
- The crash file:
  `/private/tmp/claude-501/s/621862471984/scratchpad/crash_rj2/rewrite_jpeg/crash-35029b51bb6294a12b1efdd20bec0f7efd15a6c2`
  (SHA-1 `35029b51bb6294a12b1efdd20bec0f7efd15a6c2`). If it is absent,
  run `gh run download 52020029585 -n crash-rewrite_jpeg-2` into a new,
  empty directory.

## Outputs

- **Created:**
  `fuzz/regressions/rewrite_jpeg/crash-35029b51bb6294a12b1efdd20bec0f7efd15a6c2`.
- **Modified:** `fuzz/shared/rewrite_invariants.rs` (rule 1, and
  visibility for rule 2), `fuzz/shared/audit_invariants.rs` (visibility
  only, if needed), `tests/fuzz_layout.rs` (rules 2 and 4),
  `docs/fuzzing.md` (in "The run that gates M1", after the note on the
  first run: the rerun 52020029585 crashed `rewrite_jpeg` in chunk 2 on
  `ncat`'s missing ids; keep the placeholder for the run that passes),
  and `CHANGELOG.md` (one line under Unreleased).

## Acceptance Criteria

- [x] **AC1** `rewrite_invariants::check` passes on the new crash input,
  and fails on it at `a7f249c4`'s harness with the panic above.
- [x] **AC2** The equality test passes. It fails on `a7f249c4`'s `ncat`
  and names `0xC614` (the first missing id). Remove any one row from
  either copy, or add a wrong one, and it fails.
- [x] **AC3** `rewrite_crash_input()` reads its file by name, and
  `verify_allowed_excuses_a_scrub_inside_a_kept_image` passes with both
  inputs in the directory.
- [x] **AC4** `cargo +nightly-2026-07-11 fuzz run rewrite_jpeg <file>`
  on the new input exits 0. A 60 s smoke of `rewrite_jpeg` and `audit`
  is clean, using a scratch corpus as the **first** directory (never a
  `fuzz/seeds/` directory first).
- [x] **AC5** The full suite passes with 0 SKIP. PR CI and Process are
  green, and the handback lists every workflow run on its commit.

## Failing Tests

Written at design. Each is red at `a7f249c4`. The build shows it red
before the fix, and records the red commit.

- **`tests/fuzz_layout.rs`**
  - `fuzz_regressions_replay_through_their_harness` (exists): red once
    the new input is committed, with the panic above.
  - `typed_tag_tables_match_the_library_on_every_id` (new): rule 2. Red
    at `a7f249c4` on `ncat`, naming `0xC614`.
  - `verify_allowed_excuses_a_scrub_inside_a_kept_image` (exists): red
    once the new input is committed (the `read_dir` order). Green after
    rule 4.

## Notes for the Implementer

- Make the red commit add the crash file and the new test only. Then the
  green commit adds the four rows and the named read.
- The equality test runs 65,536 ids × 8 role pairs. That is cheap; do
  not sample.
- `audit_invariants::by_id` returns `&'static str`. Compare it with
  `format!("{c:?}")` of the library's `Category`. If a `Debug` name ever
  differs from the harness's string, say so in the handback rather than
  bending either side.
- Do not change `src/`. If the equality test shows a difference other
  than the four ids, stop and report it: it is a design question.
- List every workflow run on the handback's commit (CI and Process), and
  its conclusion.

## Changed at build / verify

- **Build (HANDOFF-242, Sonnet):** `507ac682` red (the replay, the
  equality test naming `0xC614`, and the `read_dir`-order test, which did
  list the new file first), `042cf263` green, `e64ae022` docs. Full suite
  on `e64ae022`: 2528 passed, 0 failed, no SKIP. Its AC2 trials (a row
  dropped or wrong in each copy) all went red and named the id.
- **Verify (HANDOFF-243, Opus): approved at `1166d0ef`.** Twelve of its
  fourteen mutations went red. The two that stayed green flip or skip
  the `0x0111` IFD1-strips rule, which the test leaves out by design: it
  calls `ncat` only with `ifd1_jpeg = true`.
- **Corrected at ship:** the crash input is 16,372 bytes, not 16,384 (the
  verifier's note).
- **Follow-ups, not blocking:** no `fuzz_layout` test notices a flipped
  `ifd1_jpeg` in `ncat`'s `0x0111` rule (`rewrite_invariants.rs:1040`).

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Write the equality test at SPEC-023, when the library's table grew.
   The rule changed in one place and its typed copy was left behind for
   five weeks.

2. **Does any template, constraint, or decision need updating?**
   — No template change. Signal `a-rule-change-must-reach-every-independent-model`
   goes to N=2 (watch): the second stale harness model in two runs.

3. **Is there a follow-up spec I should write now before I forget?**
   — None now. The next 24 h rerun is jysf's dispatch after merge; the
   `0x0111` coverage note joins the STAGE-021 close list.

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
