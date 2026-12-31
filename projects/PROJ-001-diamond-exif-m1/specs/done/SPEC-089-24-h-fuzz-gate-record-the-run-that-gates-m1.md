---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-089
  type: chore                      # epic | story | task | bug | chore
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
  from_agent: claude-opus-5-6  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: []                    # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-084, SPEC-085, SPEC-086, SPEC-087, SPEC-088] # [SPEC-NNN]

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
value_link: "Closes STAGE-021's 24 h fuzz gate: records the first run in which every target is clean for 86,400 s."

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
  tokens_estimate: 120000
  sessions:
    - cycle: build
      handoff: HANDOFF-249
      agent: claude-sonnet-5-6
      interface: other
      basis: agent-result
      tokens_total: 96201
      estimated_usd: null
      duration_minutes: 4
      recorded_at: 2026-12-30
      notes: "From the final task-notification usage: 96,201 subagent tokens, 204,383 ms (3.4 min, rounded up to 4)."
    - cycle: verify
      handoff: HANDOFF-250
      agent: claude-opus-5-6
      interface: other
      basis: agent-result
      tokens_total: 113666
      estimated_usd: null
      duration_minutes: 3
      recorded_at: 2026-12-30
      notes: "From the final task-notification usage: 113,666 subagent tokens, 178,627 ms (3.0 min, rounded up to 3)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-6
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-30
      notes: "Main-loop ship; counted in STAGE-021's orchestration cost."
  totals:
    tokens_total: 209867
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-30
---

# SPEC-089: 24 h fuzz gate: record the run that gates M1

## Context

STAGE-021's last item: every fuzz target has a recorded 24 h clean run on
the stage's final code. Four runs crashed on harness models (SPEC-085 to
SPEC-088), and a fifth lost one job. The sixth, 52613892121, passed.
`docs/fuzzing.md` ("The run that gates M1") still ends with a placeholder
for it. GitHub keeps the logs and artifacts only for a limited time, so
the summary lines copied there are the lasting record.

## Measured at design (2026-12-30, at `1a4c753a`)

Read from GitHub with `gh run view`, times in UTC:

| | Fifth run | Sixth run |
|---|---|---|
| Id | 52445438359 | 52613892121 |
| Dispatched | 2026-12-29 04:01 | 2026-12-29 21:06 |
| Commit | `1a4c753a` | `1a4c753a` |
| Chunk 1 started | 2026-12-29 04:36 | 2026-12-30 05:31 |
| Finished | 2026-12-30 05:31 | 2026-12-31 05:40 |
| Conclusion | cancelled (`summary` failed) | success, all 66 jobs, attempt 1 |
| Stats records | 61 of 65 | 65 of 65 |

- **The fifth run had no crash.** Its other 12 targets are each clean for
  at least 86,405 s. The `cli_args` leg of chunk 2 ran from 09:26 to 15:01
  on 2026-12-29 and was stopped by the 330-minute job timeout. Its upload
  steps have no conclusion, its log is missing (`BlobNotFound`), and it
  left no stats record or corpus. So chunks 3 to 5 of `cli_args` fuzzed
  nothing, and the summary printed `cli_args MISSING chunk 2 of 5` to
  `chunk 5 of 5`.
- **Its cause is not proven.** A lost runner fits best. libFuzzer reports
  a single input that runs for 1,200 s, by default. `cli_args` passed
  chunk 2 in the second, fourth and sixth runs. A 300 s local run from the
  fifth run's chunk 1 corpus was clean (10,736,977 runs, slowest unit
  0 s).
- **The sixth run was judged twice.** I downloaded all 65 records and ran
  `scripts/fuzz-long.sh summary <dir> 5 86400` on them: exit 0, and the
  same 13 lines as the run's `summary` job. They are:

```text
tiff_ifd clean, 86405 s in 5 chunks, 627491362 runs, corpus 0 -> 4220 files, peak rss 590 MB
jpeg_segments clean, 86405 s in 5 chunks, 66125495 runs, corpus 0 -> 19867 files, peak rss 691 MB
audit clean, 86405 s in 5 chunks, 58163991 runs, corpus 0 -> 23714 files, peak rss 894 MB
audit_render clean, 86405 s in 5 chunks, 2880863 runs, corpus 0 -> 9687 files, peak rss 937 MB
cli_args clean, 86405 s in 5 chunks, 1362671186 runs, corpus 0 -> 3409 files, peak rss 671 MB
rewrite_jpeg clean, 86405 s in 5 chunks, 18765775 runs, corpus 0 -> 25563 files, peak rss 941 MB
png_chunks clean, 86405 s in 5 chunks, 706061602 runs, corpus 0 -> 7537 files, peak rss 686 MB
webp_riff clean, 86405 s in 5 chunks, 1606085461 runs, corpus 0 -> 6606 files, peak rss 714 MB
heic_boxes clean, 86405 s in 5 chunks, 12629892 runs, corpus 0 -> 4263 files, peak rss 740 MB
rewrite_tiff clean, 86405 s in 5 chunks, 116204534 runs, corpus 0 -> 37738 files, peak rss 890 MB
rewrite_png clean, 86405 s in 5 chunks, 128236953 runs, corpus 0 -> 13653 files, peak rss 714 MB
rewrite_webp clean, 86405 s in 5 chunks, 328709590 runs, corpus 0 -> 14363 files, peak rss 743 MB
exif_block clean, 86407 s in 5 chunks, 10749762 runs, corpus 0 -> 3648 files, peak rss 882 MB
```

## The rule

1. **The record says what happened, including what is not known.** The
   fifth run gets a paragraph like the four before it. It says that no
   target crashed, that 12 targets were clean, that `cli_args` lost a job,
   and that the cause is not proven.
2. **The passing run replaces the placeholder:** its id, commit, dispatch
   and finish dates, the fact that all 13 targets are clean, and the 13
   summary lines, copied exactly and in order, in one `text` block.
3. **The policy covers a lost job.** One short paragraph in "The policy
   after a crash": a leg that ends with no stats record and no crash
   artifact (a timeout or a lost runner) is not a crash and gets no fix
   spec, but the run does not pass (`MISSING` in the summary), and every
   target runs again. If the same target loses a job again, investigate
   it as a hang.
4. **Documentation only.** `src/`, `fuzz/`, `tests/`, `scripts/` and
   `.github/` do not change, so the code that passed is the code that
   merges.

## Decided at design (2026-12-30)

- **A full rerun, not `cli_args` alone** (jysf dispatched 52613892121 on
  2026-12-29): one clean record for all 13 targets at one commit.
- **No new test.** A test that every target has a line in this record
  would fail when a later target is added, though the record would still
  be right for its commit. The check is AC1: judge the downloaded records
  again and compare.

## Goal

`docs/fuzzing.md` records the 24 h run that passes M1's fuzz gate, so the
evidence outlives GitHub's logs.

## Non-Goals

- Closing STAGE-021 or ticking the brief.
- A workflow input that reruns one target.
- Finding the cause of the fifth run's lost job.

## Inputs

- `docs/fuzzing.md`: "The policy after a crash" and "The run that gates
  M1".
- The `stats-*` artifacts of runs 52613892121 and 52445438359.

## Outputs

- **Modified:** `docs/fuzzing.md` (rules 1 to 3) and `CHANGELOG.md` (one
  line at the top of Added, under Unreleased).

## Acceptance Criteria

- [x] **AC1** The 13 lines in `docs/fuzzing.md` are byte for byte the
  output of `scripts/fuzz-long.sh summary <dir> 5 86400` on the 65
  records downloaded from run 52613892121, which exits 0.
- [x] **AC2** Every id, commit, date and count in the two new paragraphs
  matches `gh run view`. The placeholder is gone.
- [x] **AC3** The lost-job policy (rule 3) is in "The policy after a
  crash".
- [x] **AC4** `git diff 1a4c753a -- src fuzz tests scripts .github
  Cargo.toml Cargo.lock` is empty. `just validate`,
  `scripts/gate-audit.sh` and the PR's CI and Process are green.

## Failing Tests

No new test (see "Decided at design"). AC1's comparison is red before the
build: the document has no summary line for run 52613892121.

## Notes for the Implementer

- Copy the lines from the judge's output, not by hand.
- The document's example block under "Reading the summary" also has a
  `tiff_ifd clean` line. Leave it alone, and compare only the new block.

## Changed at build / verify

- **Build (HANDOFF-249, Sonnet):** `1ca8c2e5`. The block equals the
  judge's output on the 65 downloaded records. `src/`, `fuzz/`, `tests/`,
  `scripts/` and `.github/` are unchanged from `1a4c753a`.
- **After the build (`a7b22d4b`, architect):** one sentence reworded,
  because a line began with "5." and could render as a list item.
- **Verify (HANDOFF-250, Opus): approved at `6b1d3b60`.** The verifier
  downloaded the records again, summed the seconds independently (86,405 s
  for 12 targets, 86,407 s for `exif_block`), and compared the block with
  both the judge's output and the run's `summary` log. One changed digit
  made the comparison fail.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Give the workflow a way to rerun one target. One lost job cost the
   fifth run a full day, though its other 12 targets were clean.

2. **Does any template, constraint, or decision need updating?**
   — `docs/fuzzing.md` now has a policy for a lost job. No template,
   constraint or decision changes.

3. **Is there a follow-up spec I should write now before I forget?**
   — Not a spec yet. A single-target rerun for `fuzz-long` joins the
   STAGE-021 close list, for jysf to keep or drop.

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
   — before, no 24 h fuzz run had passed; now `docs/fuzzing.md` shows one
   where all 13 targets fuzzed clean for at least 86,405 s each.
