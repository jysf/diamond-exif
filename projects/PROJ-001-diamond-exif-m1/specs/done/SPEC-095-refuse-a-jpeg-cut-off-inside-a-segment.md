---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-095
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M          # stamped at ship: what it ACTUALLY took, same scale.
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
  stage: STAGE-022
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-6  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-sonnet-5-6                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-006, DEC-013]                    # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-020, SPEC-037, SPEC-038, SPEC-092]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-022's <capability>". Optional; null is acceptable.
value_link: "the release no longer returns a cut-off JPEG with its metadata inside and calls it stripped"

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
  tokens_estimate: 600000
  sessions:
    - cycle: build
      handoff: HANDOFF-265
      agent: claude-sonnet-5-6
      interface: other
      basis: agent-result
      tokens_total: 323939
      estimated_usd: null
      duration_minutes: 129
      recorded_at: 2027-01-02
      notes: "From the task-notification usage of three runs of one agent. The token figure is cumulative, so the last one is recorded: 323939 subagent tokens (243504 after run 1, 269584 after run 2). The time is per run, so it is summed: 1881570 + 132697 + 5669855 = 7684122 ms (128.1 min, rounded up to 129; about 45 min of it is fuzzing). Stopped twice on expectations the spec did not name; the spec was amended both times."
    - cycle: verify
      handoff: HANDOFF-267
      agent: claude-opus-5-6
      interface: other
      basis: agent-result
      tokens_total: 258896
      estimated_usd: null
      duration_minutes: 28
      recorded_at: 2027-01-02
      notes: "From the final task-notification usage: 258896 subagent tokens, 1659133 ms (27.7 min, rounded up to 28)."
    - cycle: verify
      handoff: HANDOFF-268
      agent: claude-opus-5-6
      interface: other
      basis: agent-result
      tokens_total: 206965
      estimated_usd: null
      duration_minutes: 47
      recorded_at: 2027-01-02
      notes: "From the final task-notification usage: 206965 subagent tokens, 2765316 ms (46.1 min, rounded up to 47)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-6
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2027-01-02
      notes: "Main-loop ship; counted in STAGE-022's orchestration cost."
  totals:
    tokens_total: 789800
    estimated_usd: 0.00
    session_count: 4
shipped_at: 2027-01-02
---

# SPEC-095: Refuse a JPEG cut off inside a segment

## Context

A JPEG that ends in the middle of a segment strips to `Ok` with that segment still in it. The walk leaves such a segment out (DEC-006), so the audit finds nothing in it and the writer removes nothing. The caller gets back a file with its Exif bytes inside and is told it was stripped. SPEC-092's verifier found it (`jpeg-cut-inside-a-segment-strips-unchanged`). ExifTool refuses to write such a file, and so do our PNG and WebP writers.

jysf decided on 2027-01-01: "Fix it before 0.2.0". DEC-013's amendment of the same date has the rule.

**Measured at design, on a prototype.** SPEC-092's 90 JPEG fixtures were cut at every byte from 2 to the end and stripped under `Everything`; the outputs were searched for the fixtures' marker strings.

| | Library today | With the rule |
|---|---|---|
| Fixtures with a cut whose output, unchanged, still holds a marker | 68 | 0 |
| Fixtures with a cut whose output, changed, still holds a marker | 28 | 0 |

The full suite on the prototype failed in three test files only: `fuzz_layout`, `strip_digests` and `strip_write_oracle`.

## Goal

`strip` refuses a JPEG whose walk ended at a segment that runs past the end of the input, and the fuzz harness predicts that refusal.

## Outputs

### The library

- `src/write/jpeg.rs`, `refuse_untrusted_walk`: `Error::Truncated { len, .. }` with `len > 4` becomes `Unstrippable { reason: ChunkPastEnd, offset }`, where the offset is the cut segment's marker. The same form as `webp.rs`.
- **Why `len > 4` is exact.** The walk records `Truncated` in three places: a last `FF` with no marker code (length 2), a marker without its two length bytes (length 4), and a segment past the end (its whole length, at least 5, because a length of 4 always fits once the header was read). Only the third leaves unread bytes that could be metadata. The other two leave at most 3 bytes and still strip. No issue that `jpeg::read` adds after the walk is a `Truncated`.
- A JPEG cut inside its scan data has no `Truncated` issue and still strips, as does one cut exactly between two segments.
- `UnstrippableReason::ChunkPastEnd` is reused, as PNG reuses `BadSegmentLength`. Its doc comment, the one on the module and `Check::Idempotent`'s (below) say so. No public item is added or removed: `just api-check` passes with no new snapshot.
- **A consequence to keep.** Removing a segment can join fill bytes in front of it to stray bytes behind it, and the result can read as a segment that runs past the end. If the input already had a harmless `Truncated`, check (d) sees no new kind of issue. Check (e), which plans the output again, now refuses it: `VerifyFailed { Idempotent }`. Today that output is returned. The refusal is right.

### The fuzz harness

- `fuzz/shared/rewrite_invariants.rs`: the naive walk records `"past-end"` instead of `"truncated"` where a segment's end is past the input, and that sets the refusal (the first refusal wins, as for `"bad-length"`). The reason table maps `ChunkPastEnd` to it. The two short forms stay `"truncated"`, with no refusal.
- `predicted_output_breaks` excuses every self-check failure when predicting the output again is itself a refusal. For the new refusal that is too wide: any failed check on such an input would pass. It takes the name of the failed check, and a second prediction of `Unstrippable("past-end", _)` excuses `"idempotent"` only. In the strictness test on `joined_stray_bytes_input`, `idempotent` is now excused, and the other expectations stay.
- `fuzz/fuzz_targets/rewrite_jpeg.rs`: the module comment's list of refusals.
- Two new seeds in `examples/fuzz_seeds.rs` for `rewrite_jpeg`: a JPEG cut inside its Exif segment, and the joined case above.

Without this change the 24 h run fails: on the prototype, with the library fixed and the harness not, 61,314 of 72,414 cut seeds were reported as crashes. With both, none.

### Tests and records that pin the old behaviour

- `tests/support/exif_records.rs`, `joined_stray_bytes_input`: it ends in a cut-off segment only to have a `Truncated` issue, so it would now be refused before the case it tests. End it with a lone `FF` instead. Its committed seed changes with it.
- **Three verbatim crash seeds** of `rewrite_jpeg` end in a cut-off segment, so each is now refused before the case it was kept for: `crash-mpf-fields-joined-stray`, `crash-entries-joined-stray` and `crash-kept-offset-array-nothing-to-edit`. Keep the files as found, and pin their new refusal (`ChunkPastEnd`, at 848, 977 and 216 under their own policies). Add a variant of each, with the cut segment replaced by a lone `FF`, and pin its result as the original had it: `TooManyMpfImages` at 507, `VerifyFailed { Entries }`, and `Ok` unchanged. So no old case loses its seed. `seed_count_is_pinned` and `REWRITE_SEEDS` follow the five new seeds.
- `tests/golden/` strip digests: bless. Report every seed whose result changed, by name and preset. Each must be a JPEG with a segment past its end whose new result is `Unstrippable { ChunkPastEnd }`, whatever it was before.
- SPEC-092: `joracle-jpeg-truncated-mid-app1` is now refused by us and by ExifTool. Re-record (only that record may change), remove its pins and its special bytes, and adjust the counts that name it. Report each count before and after.

### Documents

- `CHANGELOG.md`: a Fixed entry that says what was returned before, in plain words, and that `strip` now refuses; correct the SPEC-092 entry that calls it not fixed.
- `guidance/questions.yaml`: answer `jpeg-cut-inside-a-segment-strips-unchanged`.
- Anything in `README.md`, `docs/` or `src/` that says a truncated JPEG strips.

## Acceptance Criteria

- [x] AC1: every cut of a JPEG inside a segment (from its 4-byte header present to one byte short of its end) is `Unstrippable { ChunkPastEnd, offset }` under all five presets and under a `Custom` policy that removes nothing, with the cut segment's offset.
- [x] AC2: cuts that leave 1, 2 or 3 bytes of the next marker, cuts between segments, and cuts in the scan data strip as before.
- [x] AC3: over the JPEG fixtures of `write_shapes`, cut at every byte, no `Ok` output under `Everything` holds a byte run of the fixture's Exif signature or a marker string. The test says how many cuts it made and how many were `Ok`, and is shown red by the rule being off.
- [x] AC4: the refusal order is unchanged: an earlier bad length is still reported first.
- [x] AC5: the joined case is refused as `VerifyFailed { Idempotent }`, and the harness accepts it.
- [x] AC6: the harness agrees with the library on every `rewrite_jpeg` seed, each cut at 60 lengths or more; with the harness's rule off, the same test fails.
- [x] AC7: `rewrite_jpeg` runs clean for 30 minutes locally from the committed seeds, and the other 12 targets for the usual 60 s.
- [x] AC8: the golden and the records change only as listed above.
- [x] AC9: `exif-audit` is unchanged. Its preview already says `reliable: false` for these files.

## Failing Tests

Write these first and commit them red:

- `tests/strip.rs`: `a_jpeg_cut_inside_a_segment_is_refused` (AC1), `a_jpeg_cut_elsewhere_still_strips` (AC2), `an_earlier_bad_length_is_reported_first` (AC4), `a_removal_that_makes_a_segment_past_the_end_is_refused` (AC5).
- `tests/strip_write_oracle.rs`, or a file of its own if that is clearer: `no_cut_jpeg_keeps_its_metadata` (AC3).
- `tests/fuzz_layout.rs`: `rewrite_jpeg_harness_holds_on_cut_seeds` (AC6), and the joined case through `check`.

Inputs for AC5, all after `FF D8 FF FF` and a comment segment `FF FE 00 08 "SECRET"`: `41 10 00 FF`; `41 10 00 FF E1 00`; `E1 10 00 FF`. The control `41 00 03 FF` strips to `Ok`.

## Non-Goals

- The audit, its issue channel and the CLI's output.
- Stray bytes between segments (`writer-stray-bytes`).
- Salvaging a cut-off file. The caller can cut the file at the reported offset and strip that.
- The 24 h run itself: jysf starts it after the merge.

## Notes for the Implementer

- The prototype patch for the library is one line; the harness change is three places. The work is in the tests and in accounting for every changed expectation.
- **If a seed, record or count changes that this spec does not name, stop and report it.**

## Changed at build / verify

- **The crash seeds and the golden rule** (architect, 2027-01-01, on HANDOFF-265's first report). The prototype's suite run stopped at the first failing assertion of a test that pins three crash seeds, so the design named one input of that kind and missed these. The builder stopped and reported them, as asked, and proposed the variants.
- **The excuse is narrower than designed** (architect, 2027-01-01, on HANDOFF-265's second report). The design said the existing excuse covered the joined case. It did, and would also have hidden a wrong `preview`, `kept`, `scan` or `scrubbed` failure on any input of that shape. The strictness test caught it, and the builder measured the narrow form.
- **Two more crash inputs** (HANDOFF-267's punch list; architect, 2027-01-02). `fuzz/regressions/rewrite_jpeg/` also holds two inputs with a segment past the end, and the spec did not name them: `crash-0b49845902ca...` (SPEC-085), at 3810, from `VerifyFailed { MpfFields }` to `ChunkPastEnd`, and `crash-35029b51bb62...` (SPEC-086), at 14966, from `Ok` to `ChunkPastEnd`. So `verify_allowed_excuses_a_scrub_inside_a_kept_image` passed without reaching its case, and the harness fault that stopped a 24 h run was no longer caught. Both files stay as found with their new refusal pinned. Their old cases are tested on lone-`FF` variants built in `tests/fuzz_layout.rs`, and `past_end_regressions_keep_their_case_in_a_variant` fails if any other JPEG crash input is refused this way. With the kept-image excuse taken out of the harness two tests fail again; with `0xC614` taken out of its tag table, the variant's replay fails as well as the table test.
- **Optional items of HANDOFF-267.** Done: a 5-byte segment in `cuttable()`, so `len > 5` fails `tests/strip.rs` too; the JPEG-LS question. For the record: results also changed under policies other than a seed's own, which no test pins, for example `mask0040-joined-stray-bytes` under `Everything`, from `Ok` to `VerifyFailed { Idempotent }`. They are right.
- **Verify 2 (HANDOFF-268, Opus): approved at `f3e632c4`.** After it, at ship, two of its optional items were done. `no_cut_jpeg_keeps_its_metadata` shares its work out by cut and searches each output once: 25 s where the verifier measured 236 s, with the same counts as the builder's with the rule on (122,673 cuts, 24,631 `Ok`) and off (121,452 `Ok`, 81,720 holding a marker, 79 fixtures). `tests/strip_digests.rs` says that SPEC-095 re-blessed it. The third, harness excuses that no test needs, is as it was before this spec and is in the signal `stage-022-cleanups`.

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — List what the change reaches before the handoff: log every test, seed and saved crash input that takes the new refusal, over the whole suite. My prototype run stopped at each test's first failure, so three crash seeds surfaced at build and two crash inputs at verify.

2. **Does any template, constraint, or decision need updating?**
   — `docs/fuzzing.md` now says what happens to a crash input that a new refusal catches first. The lesson is in the signal `a-new-refusal-can-empty-a-kept-test`, at N=1.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. A full 24 h fuzz run of all 13 targets is due after the merge and before SPEC-094 ships. JPEG-LS is a question (`jpeg-ls-scan-data-reads-as-markers`).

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
   — Before, `strip` returned `Ok` for a JPEG cut off inside a metadata segment, with that metadata still in it (81,720 of 121,452 `Ok` outputs in our sweep of 122,673 cuts held a marker string). Now it refuses the file and says where the cut segment starts (0 of 24,631).
