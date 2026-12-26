---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-084
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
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
  decisions: [DEC-028]              # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-082]          # [SPEC-NNN]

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
value_link: "STAGE-021's 24 h fuzz gate: a workflow that fuzzes every target 86,400 s on GitHub and judges the run"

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
  tokens_estimate: 400000
  sessions:
    - cycle: build
      handoff: HANDOFF-236
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 207964
      estimated_usd: null
      duration_minutes: 41
      recorded_at: 2026-12-25
      notes: "From the final task-notification usage: 207964 subagent tokens, 2431027 ms (40.5 min, rounded up to 41)."
    - cycle: verify
      handoff: HANDOFF-237
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 160041
      estimated_usd: null
      duration_minutes: 8
      recorded_at: 2026-12-25
      notes: "From the final task-notification usage: 160041 subagent tokens, 459196 ms (7.7 min, rounded up to 8)."
    - cycle: verify
      handoff: HANDOFF-238
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 97710
      estimated_usd: null
      duration_minutes: 3
      recorded_at: 2026-12-25
      notes: "From the final task-notification usage: 97710 subagent tokens, 137114 ms (2.3 min, rounded up to 3)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-25
      notes: "Main-loop ship; counted in STAGE-021's orchestration cost."
  totals:
    tokens_total: 465715
    estimated_usd: 0.00
    session_count: 4
shipped_at: 2026-12-25
---

# SPEC-084: 24 h fuzz on GitHub Actions: five chained chunks per target, a stats record, a summary judge

## Context

`AGENTS.md` and constraint `fuzz-target-per-surface` say that a 24 h clean
run gates each milestone. STAGE-021's last item is that gate:
- a recipe;
- a 24 h run of all 13 targets on the stage's final code;
- the record.

A crash becomes its own fix spec, followed by a fresh run.

Today, `ci.yml`'s `fuzz-smoke` runs each target for 60 s on `@nightly`
with an unpinned `cargo-fuzz`. Nothing runs longer, and no run is
recorded.

jysf's choices (2026-12-25):
- **Run it on GitHub Actions, as lut-rs did.** A hosted job is cancelled
  after 6 hours, so the 24 h is split into chained jobs.
- **After a fix to library code, every target runs 24 h again.** The
  targets share the library.
- **The run is started on GitHub,** by `workflow_dispatch`.

This spec builds the workflow and proves its wiring with short runs. The
real 24 h run on `main`, and committing its record, is a follow-on spec
(SPEC-085), because it can only start after this one is merged.

## Measured at design (2026-12-25, at `478147cc`)

- **lut-rs's `fuzz-long`** (`jysf/lut-rs`, `.github/workflows/fuzz-long.yml`
  and `docs/fuzzing.md`) is the model.
  - It runs five chained jobs per target, each of 17,280 s (4.8 h), which
    is 86,400 s of fuzzing in all.
  - Each job took 4 h 49 m to 4 h 50 m with setup included, inside a
    330-minute `timeout-minutes`.
  - The corpus is carried between chunks as an artifact. Each chunk writes
    a `key=value` stats record, and a `summary` job judges every record.
  - A push to a branch named `fuzz-long/**` runs 60 s chunks, which proves
    the wiring.
  - Its full run, 49021168841, took 24 h 9 m. Its 60 s trials took about
    13 min each.
  - It uses five copy-pasted chunk jobs.
- **This repository is public**, so hosted Actions minutes are free. 13
  targets × 5 chunks × about 4.85 h is about 315 runner-hours. A free
  account runs 20 jobs at once: one chunk's 13 legs fit, and PR CI queues
  for the rest during the run.
- **The 13 targets**, from the `[[bin]]` names in `fuzz/Cargo.toml`:
  `tiff_ifd`, `jpeg_segments`, `audit`, `audit_render`, `cli_args`,
  `rewrite_jpeg`, `png_chunks`, `webp_riff`, `heic_boxes`, `rewrite_tiff`,
  `rewrite_png`, `rewrite_webp`, `exif_block`. `fuzz-smoke`'s matrix lists
  the same 13, in another order.
- **Seeds:** committed in `fuzz/seeds/<target>/`, from 30 (`cli_args`) to
  1331 (`exif_block`) files. `fuzz/corpus/` and `fuzz/artifacts/` are
  git-ignored.
  - `fuzz-smoke` runs
    `cargo +nightly fuzz run <t> fuzz/corpus/<t> fuzz/seeds/<t> -- -max_total_time=60`,
    with libFuzzer's default flags.
  - libFuzzer writes new units only to the first directory.
- **Toolchain:** locally, `nightly` is `rustc 1.99.0-nightly (be8e82435 2026-07-11)`,
  the same as the pinned `nightly-2026-07-11` that the `api` job uses.
  `cargo-fuzz` is 0.13.2. DEC-028 allows
  `dtolnay/rust-toolchain@master` with `toolchain: nightly-2026-07-11`.

## The rule

1. **The workflow: `.github/workflows/fuzz-long.yml`**, plus a reusable
   `.github/workflows/fuzz-chunk.yml` (`on: workflow_call`, with inputs
   `chunk` and `seconds`).
   - `fuzz-long.yml` runs on `workflow_dispatch`, with input
     `chunk_seconds` (default `17280`). It also runs on `push` to
     `fuzz-long/**`, with 60 s chunks.
   - It has `permissions: contents: read`. Its `concurrency` group is per
     ref with `cancel-in-progress: false`, because a run is evidence.
   - It calls `fuzz-chunk.yml` five times, as jobs `chunk-1` to `chunk-5`.
     Each `chunk-N` `needs` `chunk-(N-1)` and runs `if: ${{ !cancelled() }}`.
     **No chunk is a pasted copy**: the steps live once, in
     `fuzz-chunk.yml`.
   - `fuzz-chunk.yml` is one job, with a matrix of the 13 targets,
     `fail-fast: false`, `runs-on: ubuntu-latest` and
     `timeout-minutes: 330`. Its steps:
     1. checkout;
     2. for chunk N > 1: download `stats-<t>-<N-1>` and
        `corpus-<t>-<N-1>`. If the previous record is missing, is not
        `result=clean`, or the corpus is empty, write a warning, fuzz
        nothing and write no record;
     3. install `nightly-2026-07-11` (`dtolnay/rust-toolchain@master`) and
        `cargo install cargo-fuzz --version 0.13.2 --locked`;
     4. run `scripts/fuzz-long.sh chunk <t> <N> <seconds> fuzz-stats/<t>-<N>.stats`;
     5. upload `stats-<t>-<N>` (always, kept 30 days),
        `corpus-<t>-<N>` (always, kept 7 days), and on failure
        `crash-<t>-<N>` from `fuzz/artifacts/` (kept 30 days).
   - A `summary` job `needs` all five, runs `if: ${{ always() }}`,
     downloads every `stats-*`, runs
     `scripts/fuzz-long.sh summary fuzz-stats 5 <5 × chunk_seconds>`, and
     writes its lines to the log and to `$GITHUB_STEP_SUMMARY`. It is red
     if the summary is red, or if any chunk job failed.
2. **The script: `scripts/fuzz-long.sh`**, bash plus `set -euo pipefail`,
   like the other gates.
   - **`chunk <target> <n> <seconds> <stats>`:**
     - `mkdir -p fuzz/corpus/<t>`, and count its files as `corpus_start`;
     - run `cargo +nightly-2026-07-11 fuzz run <t> fuzz/corpus/<t> fuzz/seeds/<t> -- -max_total_time=<seconds> -print_final_stats=1`.
       These are the smoke's directories and flags, only longer;
     - write the record, with these `key=value` lines:
       - `target`, `chunk`, `requested_seconds`;
       - `fuzzed_seconds`, from libFuzzer's `Done N runs in S second(s)`;
       - `runs`, `new_units` and `peak_rss_mb`, from the final stats;
       - `corpus_start`, and `corpus_end` (files in `fuzz/corpus/<t>`
         afterwards);
       - `result=clean` or `result=crash`, with `crash_file` for a crash;
     - a crash still writes its record, and then exits non-zero.
   - **`summary <dir> <chunks> <required_seconds>`:** for each of the 13
     targets, read from `fuzz/Cargo.toml`, print one line and exit
     non-zero if any target is not clean:
     - `<t> clean, <S> s in 5 chunks, <R> runs, corpus <a> -> <b> files, peak rss <M> MB`;
     - `<t> CRASH in chunk <n> (<crash_file>)`;
     - `<t> MISSING chunk <n> of 5`;
     - `<t> CHAIN BROKEN: chunk <n> starts from <x> files, chunk <n-1> ended with <y>`;
     - `<t> TOO FEW SECONDS: <s> s fuzzed, <r> s required`;
     - `<t> BAD RECORD chunk <n>: <reason>`, for a missing key or a
       non-number.

     A target is clean when all of these hold:
     - it has all five records;
     - none of them crashed;
     - each chunk's `corpus_start` equals the previous chunk's
       `corpus_end`;
     - the `fuzzed_seconds` add up to at least the required seconds.

     A record for a target that is not in `fuzz/Cargo.toml` is a
     `BAD RECORD` too.
   - **`--red-proof`:** runs `summary` on canned records in a temporary
     directory.
     - A control of 13 clean targets must pass.
     - Each of these must fail, naming the target and the reason:
       1. a crash in chunk 3;
       2. chunk 4 missing;
       3. a chain broken at chunk 2;
       4. 86,399 s against 86,400 required;
       5. a record without `fuzzed_seconds`;
       6. one of the 13 targets with no records at all;
       7. a record for a target not in `fuzz/Cargo.toml`.
   - `app.just` gets `fuzz-long-summary DIR` and `fuzz-long-red-proof`.
     `ci.yml` gets a job, `fuzz-long-red-proof` (ubuntu, the pinned stable,
     no fuzzing), that runs the red proof on every PR.
3. **The guard: extend `tests/ci_layout.rs`**, std only, reading the two
   workflow files as text. It asserts:
   - `fuzz-chunk.yml`'s matrix lists exactly the 13 `[[bin]]` names of
     `fuzz/Cargo.toml`, as a set, and so does `ci.yml`'s `fuzz-smoke`
     matrix. **A new target must be added to both, or the test fails;**
   - `fuzz-long.yml` has exactly `chunk-1` to `chunk-5`. Each calls
     `./.github/workflows/fuzz-chunk.yml`, each `chunk-N` for N > 1 needs
     `chunk-(N-1)`, and `summary` needs all five with `always()`;
   - the toolchain in `fuzz-chunk.yml` is `@master` with
     `nightly-2026-07-11`, and `cargo-fuzz` is installed with
     `--version 0.13.2 --locked`;
   - `timeout-minutes: 330`, and the default `chunk_seconds` is `17280`.
     5 × 17,280 = 86,400, and the test computes that product;
   - `cancel-in-progress: false`.

   **Red proofs**, in `ci_layout.rs`'s style. Each mutates a copy, must
   fail its own check, naming it, and must pass the others:
   1. a target removed from `fuzz-chunk.yml`'s matrix;
   2. a target added to `fuzz/Cargo.toml`'s text but to neither matrix;
   3. `chunk-4`'s `needs` changed to `chunk-2`;
   4. `summary` without `always()`;
   5. `toolchain: nightly`;
   6. `cargo install cargo-fuzz --locked`, with no version;
   7. `chunk_seconds` default `17000`;
   8. `cancel-in-progress: true`.
4. **The wiring, shown on GitHub** (AC3), from throwaway branches that are
   never merged:
   - **green:** push the build commit to `fuzz-long/trial-green`. The
     60 s run is green, and the summary prints 13 `clean` lines, each with
     `in 5 chunks`;
   - **red:** on `fuzz-long/trial-crash`, a commit that plants
     `panic!` on every input in one harness (`tiff_ifd`). The run is red:
     `tiff_ifd CRASH in chunk 1 (...)`, `tiff_ifd`'s chunks 2–5 fuzz
     nothing, the other 12 lines are `clean`, and `crash-tiff_ifd-1` is
     uploaded;
   - delete both branches after reading them.
5. **Docs: a new `docs/fuzzing.md`.**
   - The targets, and the 60 s smoke.
   - The 24 h run: how to start it (`gh workflow run fuzz-long.yml --ref main`),
     how long it takes (about 25 h), what the summary lines mean, where the
     corpus, crashes and records are, and how to reproduce a crash
     (`cargo +nightly-2026-07-11 fuzz run <t> <file>`).
   - The policy: a crash becomes its own fix spec, with the crashing input
     committed as a seed, and then **every** target runs 24 h again.
   - An empty section, `## The run that gates M1`, for SPEC-085 to fill.

   Also:
   - `README.md`'s Build and test lists `just fuzz-long-red-proof` and
     links `docs/fuzzing.md`;
   - the toolchain brief gets one bullet;
   - the CHANGELOG gets an entry under `### CI`.

## Decided at design (2026-12-25)

- **GitHub Actions, five chained chunks of 17,280 s** (jysf, after
  lut-rs).
- **Every target reruns after a library fix** (jysf).
- **The run is started by `workflow_dispatch` on `main`** (jysf), in
  SPEC-085 and after this spec merges.
- **A reusable workflow, not five pasted jobs.** lut-rs's five copies
  differ only in the chunk number, and its comment says so. One copy
  cannot drift from another.
- **Same directories and flags as the smoke, only longer.** Seeds are read
  from `fuzz/seeds/<t>`, and new units go to `fuzz/corpus/<t>`. Nothing
  minimizes or merges the corpus between chunks.
- **The summary's red proof uses canned records.** The trial branches show
  the real chain, crash and artifacts once.
- **`fuzz-smoke` is not changed.** Pinning its nightly stays a STAGE-021
  close follow-up. Only the new workflow is pinned.

## Goal

Anyone can start the 24 h fuzz gate with one command on GitHub. It fuzzes
every target for 86,400 s in five chained chunks, carries the corpus, and
ends in a summary that is green only when every target has all five clean
chunks, an unbroken chain and enough seconds. The summary and the workflow
layout are both shown red.

## Non-Goals

- The 24 h run itself and its record (SPEC-085).
- Any change to a fuzz target, the library or `fuzz-smoke`.
- Corpus minimization or a committed corpus.
- Self-hosted runners, or another machine.

## Inputs

- lut-rs's `.github/workflows/fuzz-long.yml`, `docs/fuzzing.md` and
  `ci/gates.sh` (`fuzz` and `fuzz-summary`), read-only, in the sibling
  checkout `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/lut-rs`.
- `.github/workflows/ci.yml` (`fuzz-smoke`), `fuzz/Cargo.toml`,
  `app.just` (`fuzz-smoke`) and `tests/ci_layout.rs`.
- DEC-028 (the toolchain forms) and DEC-004 (the fuzz graph).

## Outputs

- `.github/workflows/fuzz-long.yml` and `.github/workflows/fuzz-chunk.yml`.
- `scripts/fuzz-long.sh`, two `app.just` recipes, and the CI job
  `fuzz-long-red-proof`.
- `tests/ci_layout.rs`: the new checks and 8 red proofs.
- `docs/fuzzing.md`, a README line, the toolchain brief and the CHANGELOG.

## Acceptance Criteria

- [x] **AC1, the script.** `just fuzz-long-red-proof` passes: the control
  passes, and the 7 cases each fail naming their target and reason.
  - A local `scripts/fuzz-long.sh chunk tiff_ifd 1 10 <file>` writes a
    record with every key, `result=clean`, `fuzzed_seconds` ≥ 10 and
    `corpus_end` ≥ `corpus_start`. Show it.
  - A second chunk run from that corpus writes `corpus_start` equal to the
    first chunk's `corpus_end`.
- [x] **AC2, the guard.** `cargo test --test ci_layout` passes. Each of
  the 8 new red proofs fails its own check and passes the others. Report
  them.
- [x] **AC3, the wiring on GitHub.**
  - Give the trial-green run's id and its 13 summary lines.
  - Give the trial-crash run's id, its `tiff_ifd CRASH` line and its 12
    `clean` lines, and confirm the `crash-tiff_ifd-1` artifact was
    uploaded and that `tiff_ifd`'s chunks 2–5 fuzzed nothing.
  - Give each run's duration.
  - Both branches are deleted afterwards.
- [x] **AC4, the PR's CI** is green on the last code commit, including
  `fuzz-long-red-proof`. A push to the PR branch must not start
  `fuzz-long`.
- [x] **AC5, gates.**
  - `just lint` and `just lint-fuzz`;
  - `cargo +stable clippy --all-targets --all-features -- -D warnings`;
  - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`;
  - `just validate`;
  - `shellcheck scripts/fuzz-long.sh`;
  - the full suite on macOS with `DIAMOND_EXIF_REQUIRE_ORACLE=1`: 0
    failed, 0 SKIP lines.

## Failing Tests

Commit these first, red:
- the new `tests/ci_layout.rs` checks and red proofs. The two workflow
  files do not exist yet;
- `scripts/fuzz-long.sh --red-proof`, with a stub `summary` that passes
  everything, so the control passes and the 7 cases fail to fail.

## Notes for the Implementer

- Read lut-rs's files for the shape, then write this repository's own. Its
  gates are `scripts/*.sh`, not `ci/gates.sh`, and its targets and seeds
  differ.
- libFuzzer's `-print_final_stats=1` prints `stat::number_of_executed_units`,
  `stat::new_units_added` and `stat::peak_rss_mb`. Check the exact lines
  from a local 10 s run before you parse them.
- The trial branches run 65 short jobs and take roughly 15–25 minutes.
  Wait for each with one background `gh run watch`, and never poll.
- The planted panic lives only on `fuzz-long/trial-crash`. It must never
  reach the PR branch.

## Changed at build / verify

- **Build (HANDOFF-236, Sonnet):** `a8061ce6` red, `425edb3a` build.
  - Trials: green run 51856777803 (13 m 15 s, 13 `clean, 305 s in 5
    chunks`), crash run 51858587823 (13 m 20 s, `tiff_ifd CRASH in chunk 1`,
    12 clean, `crash-tiff_ifd-1` uploaded, chunks 2–5 skipped).
  - Full suite on `425edb3a`: 2523 passed, 0 failed, 0 SKIP.
  - Deviations, accepted: the previous chunk number is computed in a step
    (expressions cannot subtract); actions at `@v4` as in `release.yml`;
    `fuzz-long-red-proof` added to `script_job_problems`.
- **Verify (HANDOFF-237, Opus): punch list.**
  1. The PR's `Process` workflow was red (`gate-audit [unguarded-grep]` at
     `scripts/fuzz-long.sh:337`); the build handback reported only CI.
  2. `summary` exited 0 when no target names were read.
  3. Docs wording, and two unfilled template questions in HANDOFF-236.

  It also found that a dispatch with an empty `chunk_seconds` fell back to
  60 s against a 300 s requirement and went green. It measured setup at most
  154 s per trial job, so a 17,280 s chunk leaves about 37–40 min inside
  the 330-minute timeout (about 24.3 h in all).
- **Fix (`aaeeaf2e`, orchestrator):** the guarded grep; the empty-list
  failure (shown red on a copy: exit 1, where the old script exited 0);
  `seconds` is `'60'` only for a push, so an empty dispatch input fails the
  number checks; the docs sentence; the handoff leftovers. Trial
  51861549711 on the fix: success, 13 `clean` lines.
- **Re-verify (HANDOFF-238, Opus): approved at `0ed0bb06`** (code as
  `aaeeaf2e`). An empty or non-numeric dispatch fails chunk 1's fuzz steps
  and the summary: red, never green.
- **Follow-ups, not blocking:** the empty-list message names
  `fuzz/Cargo.toml` rather than `${CARGO_TOML}` (`scripts/fuzz-long.sh:168`);
  no red-proof case for an empty target list; `fuzz-smoke` still on an
  unpinned `@nightly`.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — For a workflow whose input sets the evidence's size, design the empty and default input paths and name what each does; the 60 s fallback was a design gap.

2. **Does any template, constraint, or decision need updating?**
   — Yes: a new lesson, `a-handback-reads-every-workflow-on-its-commit`, at N=1. Handoffs that push should say: report every workflow run on the hand-back commit, not only CI.

3. **Is there a follow-up spec I should write now before I forget?**
   — Yes: SPEC-085, the 24 h run on `main` and its record, after this merges.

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
   — Before, the 24 h fuzz gate had no way to run (a hosted job stops at 6 h); now one dispatch fuzzes all 13 targets for 86,400 s each in five chained chunks and a summary judges it, shown green and red by 60 s trials.
