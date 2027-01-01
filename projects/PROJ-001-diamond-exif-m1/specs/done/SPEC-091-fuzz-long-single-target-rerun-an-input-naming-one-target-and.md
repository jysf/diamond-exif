---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-091
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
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
  to_agent: claude-sonnet-5-6                # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2026-12-31

references:
  decisions: [DEC-029, DEC-028]                   # [DEC-NNN, DEC-MMM]
  constraints: [fuzz-target-per-surface, oracle-must-be-shown-red]                 # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-084, SPEC-089]               # [SPEC-NNN]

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
value_link: "a lost CI job no longer costs a full 13-target fuzz run before a release"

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
      handoff: HANDOFF-253
      agent: claude-sonnet-5-6
      interface: other
      basis: agent-result
      tokens_total: 215354
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2026-12-31
      notes: "From the final task-notification usage: 215,354 subagent tokens, 739,716 ms (12.3 min, rounded up to 13)."
    - cycle: verify
      handoff: HANDOFF-254
      agent: claude-opus-5-6
      interface: other
      basis: agent-result
      tokens_total: 206496
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2026-12-31
      notes: "From the final task-notification usage: 206,496 subagent tokens, 754,543 ms (12.6 min, rounded up to 13)."
    - cycle: verify
      handoff: HANDOFF-255
      agent: claude-opus-5-6
      interface: other
      basis: agent-result
      tokens_total: 174313
      estimated_usd: null
      duration_minutes: 9
      recorded_at: 2026-12-31
      notes: "From the final task-notification usage: 174,313 subagent tokens, 491,730 ms (8.2 min, rounded up to 9)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-6
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2027-01-01
      notes: "Main-loop ship; counted in STAGE-022's orchestration cost."
  totals:
    tokens_total: 596163
    estimated_usd: 0.00
    session_count: 4
shipped_at: 2027-01-01
---

# SPEC-091: `fuzz-long` single-target rerun, joined to an earlier run's records for the same library code

## Context

The 24 h run fuzzes 13 targets in five chained chunks each. In the fifth run (52445438359) `cli_args` lost one job: no crash, no log, no record. The other 12 targets were clean, but the policy was to run everything again, so the sixth run repeated about 315 runner-hours on the same commit. jysf asked on 2026-12-30 for a way to rerun one target. DEC-029 sets the rules. STAGE-022, PROJ-001.

**Measured at design (2026-12-31).** Both runs' stats records are still downloadable: 61 from the fifth (`cli_args` has chunk 1 only), 65 from the sixth, all with `requested_seconds=17280` and `result=clean`, both at `1a4c753a`. So the real case can be replayed: `cli_args` from the sixth joined to the other 12 from the fifth must give 13 clean targets.

## Goal

`fuzz-long` can fuzz one named target for the full 86,400 s, and its summary joins those records to an earlier run's records for the other 12 when all of them are for the same code. The time required per target does not change.

## Inputs

- **Files to read:** `decisions/DEC-029-a-lost-fuzz-job-may-be-rerun-alone.md` (the rules); `scripts/fuzz-long.sh`; `.github/workflows/fuzz-long.yml` and `fuzz-chunk.yml`; `tests/ci_layout.rs`, the "24 h fuzz workflows" section and red proofs 10 to 17; `docs/fuzzing.md`; `app.just` lines 115 to 126.

## Outputs

### `scripts/fuzz-long.sh` (bash 3.2 and awk; must run on macOS and Ubuntu)

- **`code_id <repo-dir>`** and the command **`code`** (prints it for this repository). It prints `uncommitted` if `git status --porcelain -- src fuzz Cargo.toml` prints anything. Otherwise it prints the 40-hex `git hash-object --stdin` of: the output of `git ls-tree HEAD -- src fuzz Cargo.toml`, then the line `toolchain=<FUZZ_TOOLCHAIN>`. It fails if `ls-tree` does not print exactly three lines. `fuzz/corpus` and `fuzz/artifacts` are git-ignored, so fuzzing does not change it.
- **`chunk`** writes `code=<id>` after `requested_seconds`. It takes the id before it starts cargo.
- **`summary <dir> <chunks> <required-seconds>`**: the same arguments and the same lines as today, plus:
  - a record without `code` is `<t> BAD RECORD chunk <n>: code missing`;
  - a `code` that is not 40 characters of `0-9a-f` is `<t> BAD RECORD chunk <n>: code is not a commit's code (<value>)`;
  - a record whose `code` differs from the first valid record's (first in target order, then chunk order) is `<t> OTHER CODE chunk <n>: <code>, want <first>`;
  - a record whose `requested_seconds` differs from that first record's is `<t> OTHER CHUNK LENGTH chunk <n>: <s> s, want <first> s`.
  - The last two are checked for every valid record, crashed targets included, and each fails the run.
  - The command refuses any argument after the third (exit 2), so nobody can pass it the exception below.
- **`check-join <earlier-dir> <target> <chunks> <chunk-seconds>`**: run before fuzzing. Exit 0 and one line saying the rerun can be joined, or exit 1 with every reason. The reasons:
  1. `<target>` is not a `[[bin]]`;
  2. the earlier run has a record of `<target>` with `result=crash`: `<target> crashed in the earlier run; a crash is never replaced (DEC-029)`. A record of it that says anything but exactly `result=clean` is refused too, as it may have been a crash;
  3. an earlier record's `code` is not this checkout's `code` (name both);
  4. an earlier record's `requested_seconds` is not `<chunk-seconds>`;
  5. the earlier run's other targets do not all pass the summary's rules with `<chunks>` and `<chunks> x <chunk-seconds>` (print the summary's own lines).

  Reason 5 reuses the summary's awk, with an internal "do not judge this target" parameter. Do not copy the awk.
- **`check-crash-artifacts`** (added after the build; see "Changed at build"): reads one run's artifact names on stdin. It refuses any `crash-*` name, and an empty list. The `check` job runs it on the earlier run's listing, `summary` on this run's and the earlier one's.
- **`join <earlier-dir> <rerun-dir> <target> <out-dir>`**: builds the joined set, for `summary` to judge. `<out-dir>` must not exist. It reads the target from each record's `target=` line, never from the file name. It copies the earlier run's records of every other target, and the rerun's records of `<target>`. It gives each copy a unique name, so that two records for one chunk both arrive and `summary` reports the duplicate. It refuses (exit 1, no `<out-dir>` left behind) when reason 2 above applies, when the rerun holds a record of any other target, or when the rerun holds no record of `<target>`.
- **`--red-proof`**: the canned records gain a `code`. The control and the seven cases stay. New cases are listed under Failing Tests.

### `.github/workflows/fuzz-long.yml`

- Two new inputs. `target`: `type: choice`, `default: all`, options `all` and the 13 targets. `join_run`: `type: string`, `default: ''`, described as the id of the earlier `fuzz-long` run.
- A new first job **`check`** (`ubuntu-latest`, 15 minutes). It fails unless `chunk_seconds` is a number, `join_run` is empty or a number, and `target` and `join_run` are given together or not at all (`all` counts as not given). For a rerun it downloads the earlier run's `stats-*` artifacts with `gh run download` (not `actions/download-artifact@v4`; see "Changed at build") and runs `check-join`. A failed download fails the job.
- `chunk-1` needs `check`. `chunk-2` to `chunk-5` have `if: ${{ !cancelled() && needs.chunk-<n-1>.result != 'skipped' }}`, so a refused run fuzzes nothing and starts no later legs.
- Every chunk call passes `target: ${{ inputs.target || 'all' }}` (a push has no inputs).
- **`summary`**: for a rerun, it downloads the earlier run's records to their own directory, runs `join`, and judges the joined directory. The required seconds are `5 x chunk_seconds`, as now. The step summary then also says which run the target came from and which run the other 12 came from. A failed join is red and its reason is in the step summary. Without a rerun it behaves as today. It also needs `check`, and it fails if any needed job failed.
- `permissions`: the workflow keeps `contents: read`. Only `check` and `summary` get `actions: read` (needed to read another run's artifacts). Nothing gets `write`.
- Inputs reach shell code only through `env:`, never as `${{ }}` inside `run:`.
- The header comment says how to start a rerun.

### `.github/workflows/fuzz-chunk.yml`

- A `target` input (string, required). The matrix is the one target, or all 13 when it is `all`:
  `target: ${{ fromJSON(inputs.target != 'all' && format('["{0}"]', inputs.target) || '["tiff_ifd", ..., "exif_block"]') }}` on one line. Nothing else changes, artifact names included.

### The rest

- **`tests/ci_layout.rs`**: see Failing Tests. `fuzz_chain_problems` and `matrix_targets` follow the new forms; the module doc's list gains the rule.
- **`app.just`**: `fuzz-long-check-join DIR TARGET` and `fuzz-long-join EARLIER RERUN TARGET OUT`, with the defaults 5 and 17280; the red-proof recipe's comment.
- **`docs/fuzzing.md`**: the `code` field; the new summary lines; "Rerunning one target" (when it is allowed, the command, what it costs, the 30-day limit, and that a rerun which crashes must be fixed, not joined over); the policy paragraph on a lost job (now: rerun that target alone; two or more targets lost, or any crash: every target runs again); the adding-a-target note, which now names three lists; the red-proof section. The command is
  `gh workflow run fuzz-long.yml --ref main -f target=<target> -f join_run=<run id>`.
  The history of the six runs stays as it is.
- **`guidance/toolchain-brief.md`**: one sentence in the 24 h fuzz item. **`CHANGELOG.md`**: one entry under `[Unreleased]`, `### Changed`. **`ci.yml`**: only if the comment on `fuzz-long-red-proof` becomes untrue.

## Acceptance Criteria

- [x] AC1: every record names its code; `summary` fails on a missing, uncommitted or differing `code` and on differing chunk lengths, and its other lines are unchanged.
- [x] AC2: `check-join` passes on a run that only lost one target's job, and refuses for each of its five reasons, naming it.
- [x] AC3: `join` then `summary` gives 13 clean targets on the canned lost-job case, and refuses each case listed below. No crash record of the target can be replaced.
- [x] AC4: `tests/ci_layout.rs` checks the new wiring, each rule shown red by a mutated copy; the existing fuzz red proofs still pass.
- [x] AC5: the real case. With the same `code` line added to scratch copies of the fifth and sixth runs' records, `check-join` for `cli_args` passes on the fifth, and `join` then `summary` prints 13 clean lines at 86,400 s. `summary` on the fifth alone still fails on `cli_args`.
- [x] AC6: on GitHub, with 60 s chunks: a full run on the branch is green; a rerun of one target joined to it is green and fuzzes only that target; a rerun that must be refused stops at `check`. The orchestrator runs this with jysf; it is not the builder's job.

## Failing Tests

Write these first and commit them red.

- **`scripts/fuzz-long.sh --red-proof`**, new cases, each on a copy of the control, each naming its target and reason:
  - 8: a record without `code`; 9: a record with `code=uncommitted`; 10: one record with another `code` (`OTHER CODE`); 11: one record with `requested_seconds=60` (`OTHER CHUNK LENGTH`);
  - 12: `summary` with a fourth argument exits 2;
  - join control: the earlier run lacks `cli_args` chunks 2 to 5; `check-join` passes, `join` passes, and `summary` on the result prints 13 clean lines;
  - join 1: the earlier run has a crash record of `cli_args`: `check-join` and `join` both refuse, and `join` leaves no output directory;
  - join 2: another target of the earlier run also lacks a chunk: `check-join` refuses and names it, and `summary` on the joined set is red;
  - join 3: the rerun's records have another `code`: `summary` on the joined set is red;
  - join 4: the earlier records' `code` is not the one given to `check-join`: refused;
  - join 5: the earlier run used 60 s chunks: `check-join` refuses;
  - join 6: the rerun also holds a record of `audit`: `join` refuses;
  - join 7: the rerun holds no record of `cli_args`: `join` refuses;
  - join 8: the rerun lost chunk 4: `summary` on the joined set is red, even though the earlier run holds a clean `cli_args` chunk 4;
  - join 9: an unknown target: `check-join` refuses;
  - `code_id`, in a scratch git repository: the same twice; the same after a commit that touches only `docs/`; different after a commit in each of `src/`, `fuzz/` and `Cargo.toml`; `uncommitted` after an unstaged edit, and after a new untracked file in `src/`.
- **`tests/ci_layout.rs`**, a new check `fuzz-rerun` (`fuzz_rerun_problems`) with its test `fuzz_long_can_rerun_one_target`, and a red proof for each rule. As with the other fuzz checks, a mutant must fail only its own check:
  1. the `target` choice options are `all` and exactly the `[[bin]]`s, and the default is `all`;
  2. every chunk call passes `target: ${{ inputs.target || 'all' }}`;
  3. `check` runs `check-join`, and `summary` runs `join`;
  4. `actions: read` is on exactly `check` and `summary`, and no `write` permission appears in either workflow;
  5. no `run:` block in either workflow contains `${{ inputs.` or `${{ github.event.inputs`.
  - `fuzz-chain` changes: `chunk-1` needs exactly `check`; chunks 2 to 5 have the new `if`; `summary` needs `check` and the five chunks. New red proofs: `chunk-1` no longer needs `check`; `chunk-3` has the old `if`.
  - `fuzz-matrix` reads the JSON list in `fuzz-chunk.yml`; red proofs 10 and 11 keep their meaning.

## Non-Goals

- Changing the 86,400 s requirement, the chunk layout or the targets.
- Retrying a crashed target: a crash stays a failure.
- Rerunning two or more targets in one join, or only the missing chunks of one.
- Fuzzing one target on GitHub without joining it to a run.
- Changing `src/` or anything under `fuzz/`. The M1 evidence is for that code.

## Notes for the Implementer

- In `mawk` (Ubuntu) `{40}` in a regular expression may not work: test the length and the character class separately.
- `check-join` takes the checkout's code from `code_id`; the red proof has to pass a canned one. Use an internal function with the code as a parameter, and let only the command line call `code_id`.
- In the red proof, use `git -c user.name=... -c user.email=...` with made-up values; a runner has no git identity.
- The scratch repository's `git` must not pick up this repository: unset `GIT_DIR` and friends, or use `git -C`.

## Changed at build / verify

- **Build (HANDOFF-253, Sonnet):** red `c65de4fc`, script `c41e3ece`, workflows `048d50e5`, docs `5cf8f3bd`, then `76e3b994` and `951c1d8c`. Each new rule disabled in turn: its own case went red. AC5 passed on the real records.
- **Crash artifacts (orchestrator).** The builder reported that `check-join` and `join` see a crash only through a stats record, so a crash whose stats upload failed would look like a lost job. A crashed leg uploads its input in a separate step, so the `check` job now also refuses on that artifact. Shown on real listings: run 51912806225 is refused for `rewrite_jpeg` (`crash-rewrite_jpeg-1`); run 52445438359 is allowed for `cli_args`.
- **Verify 1 (HANDOFF-254, Opus): punch list at `1667a3d7`.** The orchestrator fixed findings 1 to 4:
  1. *(blocking)* `actions/download-artifact@v4` drops the last page when it lists another run's artifacts, so a run with 101 to 200 artifacts gives only its first 100. Every real run has more. Both steps now use `gh run download`; on the fifth run (122 artifacts) it fetched all 61 records. `ci_layout` rejects `run-id:`.
  2. GitHub's "Re-run failed jobs" could replace a crash record with a clean one. `summary` is now red on any `crash-*` artifact in either run. `docs/fuzzing.md` says not to use the button.
  3. A damaged crash record of the target counted as a lost job. Now only `result=clean`, exactly, does.
  4. Rules without a red proof: `ci_layout` now pins the nine lines a refusal hangs on, whole (`JUDGING_LINES`), and the script has cases for edits in `fuzz/` and `Cargo.toml` and for a repeated key.
  5. `code` leaves out the `cargo-fuzz` version, the libFuzzer flags and the workflow environment. Accepted, and said in DEC-029.
- **Verify 2 (HANDOFF-255, Opus): approved at `ff5d8c31`.** `860a82f6` then fixed three of its non-blocking notes: `ci_layout` rejects `continue-on-error` on a judging step, and two wordings. Left as they are: `ci_layout` misses `if: false` on a judging step (in the signal `stage-022-cleanups`), and a network failure inside `cargo fuzz run` is recorded as a crash, which fails closed.
- **Trial on GitHub (AC6), at `f01d9169`, 60 s chunks, dispatched by jysf:**

  | Run | Inputs | Result |
  |---|---|---|
  | 53097594993 | `cli_args` joined to 52445438359 | Refused at `check`: the older records have no `code` and another chunk length. All five chunks skipped, `summary` red. |
  | 53097642283 | full run | Green: 13 targets clean at 305 s each, about 14 minutes. |
  | 53180235728 | `cli_args` joined to 53097642283 | Green: only `cli_args` fuzzed, one leg per chunk. 5 of its records joined to 60 earlier ones, 13 targets clean at 305 s each, no crash artifact in either run, about 12 minutes. |

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Try each GitHub action against a real run's size at design. The design named `actions/download-artifact` for another run's records, and it silently drops artifacts past the first 100; every real run has more.

2. **Does any template, constraint, or decision need updating?**
   — DEC-029 is new, accepted when this merges. The `if: false` gap is added to the signal `stage-022-cleanups`.

3. **Is there a follow-up spec I should write now before I forget?**
   — No.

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
   — A maintainer whose 24 h fuzz run lost one target's CI job can rerun that target alone, about 24 runner-hours, where before the whole 13-target run had to be repeated, about 315.
