---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-088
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
  decisions: [DEC-013]            # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-021, SPEC-084, SPEC-085, SPEC-086, SPEC-087] # [SPEC-NNN]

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
value_link: "Unblocks STAGE-021's 24 h fuzz gate: the fourth run crashed rewrite_jpeg on an empty kept thumbnail range its harness counted as an overlap."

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
      handoff: HANDOFF-246
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 122776
      estimated_usd: null
      duration_minutes: 58
      recorded_at: 2026-12-28
      notes: "From the final task-notification usage: 122776 subagent tokens, 3431960 ms (57.2 min, rounded up to 58)."
    - cycle: verify
      handoff: HANDOFF-247
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 138583
      estimated_usd: null
      duration_minutes: 7
      recorded_at: 2026-12-28
      notes: "From the final task-notification usage: 138583 subagent tokens, 390902 ms (6.5 min, rounded up to 7)."
    - cycle: verify
      handoff: HANDOFF-248
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 93962
      estimated_usd: null
      duration_minutes: 4
      recorded_at: 2026-12-28
      notes: "From the final task-notification usage: 93,962 subagent tokens, 231,312 ms (3.9 min, rounded up to 4)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-28
      notes: "Main-loop ship; counted in STAGE-021's orchestration cost."
  totals:
    tokens_total: 355321
    estimated_usd: 0.00
    session_count: 4
shipped_at: 2026-12-28
---

# SPEC-088: Rewrite JPEG harness ignores empty kept ranges

## Context

The fourth 24 h run on `main` (run 52256786038, dispatched 2026-12-28
08:27 UTC at `57cc9a42`, after SPEC-087) crashed one of its 13 targets.

| Target | When | Crash input (artifact) |
|---|---|---|
| `rewrite_jpeg` | chunk 3, 25 min in (2026-12-28 18:32 UTC), after 506,140 runs in that chunk | `crash-rewrite_jpeg-3`: `crash-0e4bbff1d93054788c54f1bf47f7c61e3344d5ff`, 4,913 bytes |

`rewrite_jpeg` had passed chunks 1 and 2 clean (9 h 39 min). The other 12
targets passed chunks 1 and 2 and were still clean in chunk 3 at
2026-12-28 21:14 UTC.

As in SPEC-085 to SPEC-087, the library is right and the harness's
independent model is wrong. This spec fixes the model. After it merges,
every target reruns for the full 24 h (SPEC-084's rule).

## Measured at design (2026-12-28, at `57cc9a42`)

- **The panic:** `fuzz/shared/rewrite_invariants.rs:2185` (the `assert!`
  in `check_input`). Guards `[Records, LibraryOkNaiveUnclean]` failed,
  policy `custom [DeviceId, Authorship, FreeText, Xmp, Jumbf, CameraModel]`
  (policy bytes `06 4e 05`). The library's result is `Ok`, length 4,910,
  no removals, seven patches. The prediction is `EntryRefused`.
- **Reproduced locally:** `cargo +nightly-2026-07-11 fuzz run rewrite_jpeg
  <crash file>` panics as above.
- **Where the harness refuses:** I instrumented every `EntryRefused` in
  `predict` and every `return None` in `n_edit` (the trial edits were
  reverted). `predict` refuses at line 1618, because `n_edit` returned
  `None` at line 1355. That is the check that no merged scrub range
  overlaps a range that must stay.
- **The colliding pair:** the scrub is `128..146`, the out-of-line value
  of IFD0 `0x0110` Model (ASCII, count 18), which the policy deletes
  (CameraModel). The kept range is `140..140`, which is **empty**. No
  kept entry's bytes and no `kept_targets` range overlap the scrub; every
  `kept_targets` result was `Some([])`. The empty range is `thumb`
  (`n_edit`, line 1141). IFD1 names `0x0201 = 140` and `0x0202 = 0`.
  `blob.get(140..140)` is `Some`, so `thumb` is `Some(140..140)`. The
  policy keeps the thumbnail, so `unlink` is `None` and `keep.extend(thumb)`
  (line 1347) pushes it.
- **Why that is wrong:** `overlaps(a, b)` is `a.start < b.end && b.start
  < a.end`. That is true for `128..146` against `140..140`, though an
  empty range holds no bytes. The harness already drops empty ranges from
  the scrubs (`scrubs.retain(|r| r.start < r.end)`, line 1321) and from
  `kept_targets` (`if at < end`), but not from `keep`.
- **What the library does:** `src/write/exif.rs` (about lines 694–737)
  builds `keep` the same way. It then merges it with `merge_ranges`
  (`src/write/plan.rs:102`), whose first line is `ranges.retain(|r|
  r.start < r.end)`, before checking with `first_touch`. Its own
  `thumb_clip` also returns `None` for an empty range. So an empty kept
  range never refuses an edit in the library. DEC-013's never-touch
  set (part 2) protects bytes, and an empty range has none. The `Ok` is
  right.
- **Trial fix:** adding `keep.retain(|r| r.start < r.end);` just before
  the `for m in &merged` loop (line 1349) makes the crash input exit 0.
  The trial edit was reverted.
- **One copy only:** `keep.push(0..8)` and `keep.extend(thumb...)` occur
  only in `fuzz/shared/rewrite_invariants.rs`, which `rewrite_jpeg` and
  `tests/fuzz_layout.rs` (line 6128) include.

## The rule

1. **An empty range holds no bytes, so it never blocks an edit.**
   `n_edit` drops empty ranges from `keep` before its two overlap checks,
   just as it already does for the scrubs. The comment says so, and that
   the library's `merge_ranges` does the same. `overlaps` itself does not
   change. The fix is typed in the harness, not computed from the library.
2. **A test shows the empty case and its neighbour.** In
   `tests/fuzz_layout.rs`, `jpeg_harness_ignores_an_empty_kept_thumbnail`
   builds two small JPEGs by hand. Each has one Exif APP1 whose IFD0 holds
   Model (ASCII, out of line, more than 4 bytes) and whose IFD1 holds
   `0x0201` pointing inside Model's value. The policy is one `decode`
   produces that strips CameraModel and keeps Thumbnail.
   - **Empty:** `0x0202 = 0`. The library's `strip` is `Ok`, and
     `rewrite_invariants::check_input` passes.
   - **One byte:** `0x0202 = 1`. The library refuses (`Err`), and
     `check_input` passes, so the guard still bites when the thumbnail
     has bytes.
   The test asserts the library's two answers as well as calling
   `check_input`, so a change on either side shows up.
3. **The crash input is a committed regression input.** Commit it byte
   for byte as
   `fuzz/regressions/rewrite_jpeg/crash-0e4bbff1d93054788c54f1bf47f7c61e3344d5ff`,
   replayed by the existing `fuzz_regressions_replay_through_their_harness`.
4. **The fix is in the harness and tests only.** `src/` does not change.

## Decided at design (2026-12-28)

- **Fix it now** (jysf: "Start the fix spec"). Run 52256786038 is red
  already, because `rewrite_jpeg` cannot reach 86,400 s. Whether its other
  12 targets finish is jysf's call.
- **Drop empty ranges from `keep`, not from `thumb` alone.** It matches
  the library's rule (merge drops empties) and the harness's own scrub
  rule, and it covers any later source of an empty kept range.
- **Leave `overlaps` alone.** It also checks IFD tables, which are never
  empty, and the scrub side is already filtered. Changing `keep` is the
  smallest change that states the rule.

## Goal

The rewrite JPEG harness never refuses an Exif edit because of a kept
range with no bytes, the same as the library. The fourth run's crash
input is replayed in CI.

## Non-Goals

- Changing the library (`src/`).
- How the harness treats an empty thumbnail when the policy **removes**
  the thumbnail. The build probes it (see Notes) and reports. A
  difference there is its own spec.
- The next 24 h rerun. jysf dispatches it after merge.
- Reading run 52256786038's later chunks. If another target crashes,
  that is its own spec.
- Adding the input to `fuzz/seeds/`.

## Inputs

- `fuzz/shared/rewrite_invariants.rs`: `n_edit` (line 1083), `thumb`
  (line 1141), the scrub filter (line 1321), `keep` (lines 1331–1348),
  the overlap checks (lines 1349–1360), `overlaps` (line 1078),
  `check_input` (line 2175) and `decode` (line 61).
- `src/write/exif.rs`, about lines 324–348 (`thumb_clip`,
  `first_touch`) and 694–737 (`keep`), and `src/write/plan.rs:102`
  (`merge_ranges`). Read only; do not change.
- `tests/fuzz_layout.rs`: the `include!` (line 6128),
  `fuzz_regressions_replay_through_their_harness` (line 6740), and
  `jpeg_harness_models_exactly_the_formats_strip_refuses` (line 10756),
  for the style.
- The crash file:
  `/private/tmp/claude-501/s/621862471984/scratchpad/crash3_rj/rewrite_jpeg/crash-0e4bbff1d93054788c54f1bf47f7c61e3344d5ff`
  (SHA-1 `0e4bbff1d93054788c54f1bf47f7c61e3344d5ff`). If it is absent,
  run `gh run download 52256786038 -n crash-rewrite_jpeg-3` into a new,
  empty directory.

## Outputs

- **Created:**
  `fuzz/regressions/rewrite_jpeg/crash-0e4bbff1d93054788c54f1bf47f7c61e3344d5ff`.
- **Modified:**
  - `fuzz/shared/rewrite_invariants.rs` (rule 1);
  - `tests/fuzz_layout.rs` (rule 2);
  - `docs/fuzzing.md`: in "The run that gates M1", after the paragraph on
    the third run, a paragraph on the fourth run. 52256786038 crashed
    `rewrite_jpeg` in chunk 3, after 25 min, on an Exif block whose IFD1
    names a thumbnail of length 0. Keep the placeholder for the run that
    passes, now "after SPEC-088 merges";
  - `CHANGELOG.md`: one line under Unreleased.

## Acceptance Criteria

- [x] **AC1** `rewrite_invariants::check` passes on the new crash input.
  On `57cc9a42`'s harness it fails with the panic above.
- [x] **AC2** `jpeg_harness_ignores_an_empty_kept_thumbnail` passes. On
  the red commit its empty case fails with `EntryRefused` and the
  one-byte case passes. Removing the new `retain` makes it fail again.
- [x] **AC3** `cargo +nightly-2026-07-11 fuzz run rewrite_jpeg <file>`
  exits 0 on the new input. A 60 s smoke of `rewrite_jpeg` is clean, with
  a scratch corpus as the **first** directory (never a `fuzz/seeds/`
  directory first).
- [x] **AC4** The full suite passes with 0 SKIP. PR CI and Process are
  green, and the handback lists every workflow run on its commit.

## Failing Tests

Written at design. Each is red at `57cc9a42`. The build shows it red
before the fix and records the red commit.

- **`tests/fuzz_layout.rs`**
  - `fuzz_regressions_replay_through_their_harness` (exists): red once
    the new input is committed, with the panic above.
  - `jpeg_harness_ignores_an_empty_kept_thumbnail` (new): rule 2. Its
    empty case is red with `EntryRefused`.

## Notes for the Implementer

- The red commit adds the crash file and the new test, with the harness
  unchanged. The green commit adds the `retain` and its comment.
- **Probe, then report (do not fix):** run the empty-thumbnail JPEG from
  the test again under a policy that also strips Thumbnail. Record the
  library's answer and whether `check_input` passes. If `check_input`
  panics, stop and report it, since it is a design question.
- Build the test JPEGs by hand (SOI, one APP1 `Exif\0\0` with a
  little-endian TIFF, EOI). Do not use library writers to build them.
- If either test case's library answer is not the one rule 2 states,
  stop and report.
- Do not change `src/`. If a fix seems to need it, stop and report.
- List every workflow run on the handback's commit (CI and Process) with
  its conclusion.

## Changed at build / verify

- **Build (HANDOFF-246, Sonnet):** `328da281` red (the crash replay and
  `jpeg_harness_ignores_an_empty_kept_thumbnail`, the only two failures),
  `22d9dd8d` green, `2a77a074` docs. Full suite on `2a77a074`: 2,530
  passed, 0 failed, 35 ignored, no SKIP. Its AC2 trial (the `retain`
  removed) went red. The rule-4 probe (CameraModel plus Thumbnail,
  policy bytes `06 10 04`) strips to 88 bytes and `check_input` passes,
  so no further spec is needed. 60 s smoke: 93,719 runs clean.
- **As built:** the test reads the policy's categories with
  `StripSpec::contains` (`spec_cats` is private).
- **Verify (HANDOFF-247, Opus): punch list.** Mutation M3 (`retain`
  keeping only ranges longer than one byte) stayed green: `check_input`
  accepts a library refusal against any harness prediction (its guards
  fail closed), so the one-byte case could not show the harness still
  refuses.
- **Punch fix (`5db95118`):** the test asserts `predict` for both cases
  (`Pred::Ok` for the empty thumbnail, `Pred::EntryRefused` for the
  one-byte one). M3 and M1 (the `retain` removed) each went red;
  fuzz_layout 124 passed.
- **Re-verify (HANDOFF-248, Opus): approved at `f63f0d71`.** M1, M3, M6
  (the `retain` moved before the thumbnail push) and M7 (`0x0201` at 74)
  went red. M5 (the thumbnail push dropped from `keep`) stayed green:
  `kept_targets` already holds a non-empty thumbnail's range.
- **Follow-up, not blocking:** M5 shows the thumbnail push in `n_edit`'s
  `keep` duplicates `kept_targets` for this layout.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Compare the harness's range handling with `merge_ranges` when the
   scrub filter was written: the scrubs dropped empty ranges, the kept
   ranges did not. And assert a model's prediction directly whenever the
   check's guards fail closed.

2. **Does any template, constraint, or decision need updating?**
   — No template change. This crash is not a fourth instance of
   `a-rule-change-must-reach-every-independent-model`: no library rule
   changed; the harness never matched the library's empty-range rule.
   Noted on that signal. New signal `fail-closed-guards-hide-a-models-refusal`
   at N=1 (the HANDOFF-247 punch list).

3. **Is there a follow-up spec I should write now before I forget?**
   — None now. The next 24 h run is jysf's dispatch after merge; the M5
   observation joins the STAGE-021 close list.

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
   — none: a test-harness fix; the library's answer was already right.
