---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-253
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-31
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-091

project:
  id: PROJ-001
  stage: STAGE-022
repo:
  id: diamond-exif

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-6         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/fuzz-long-single-target
  pr: 141
  completed_at: 2026-12-31         # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are left null: the orchestrator fills them from the harness report"
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-253: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-091 to a Sonnet subagent (implementer) for **build**.

A 24 h fuzz run that lost one CI job has to be repeated in full today. You add a way to rerun one target and join its records to the earlier run's. It is release evidence, so the danger is a join that passes when it should not. Nothing under `src/` or `fuzz/` changes.

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`. Use absolute paths; never `cd` to the main repository.
- **Branch:** `spec/fuzz-long-single-target`, already checked out. A draft PR is open. Do not open another, and do not mark it ready.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-091-fuzz-long-single-target-rerun-an-input-naming-one-target-and.md`. Outputs, Acceptance Criteria and Failing Tests are binding;
  3. `decisions/DEC-029-a-lost-fuzz-job-may-be-rerun-alone.md`. It is written; do not edit it;
  4. the files the spec's Inputs name.

## Work order

1. **Red.** Add the new red-proof cases to `scripts/fuzz-long.sh` and the new checks, tests and red proofs to `tests/ci_layout.rs`, with no behaviour or workflow change yet (a stub that returns "not implemented" is fine). Run `./scripts/fuzz-long.sh --red-proof` and `cargo test --test ci_layout`. Record what fails and its message. Commit: `test(spec-091): red: ...`.
2. **Green, script.** Implement `code`, the `summary` rules, `check-join` and `join`. Commit: `feat(spec-091): ...`.
3. **Green, workflows.** `fuzz-long.yml`, `fuzz-chunk.yml`. Commit: `ci(spec-091): ...`.
4. **Docs.** As the spec's "The rest" says. Commit: `docs(spec-091): ...`.
5. **Show each rule can fail.** Disable, one at a time, each new rule in `summary`, `check-join` and `join`, and each of the five `fuzz-rerun` rules. Record which case or red proof goes red; it must be that rule's own. Restore each time; commit none of this. A rule that can be disabled with nothing going red needs a case.
6. **The real case (AC5).** The downloaded records are in `/private/tmp/claude-501/s/621862471984/scratchpad/join/fifth` and `.../join/sixth`: read only, copy them to your scratch directory first. Add a `code=` line with the value `./scripts/fuzz-long.sh code` prints to every copy, and run the three commands AC5 names. Put the output in your handback.
7. **Gates.** `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; `cargo test --test ci_layout --test release_layout --test fuzz_layout`; `shellcheck scripts/fuzz-long.sh` if it is installed; `just validate`; `./scripts/gate-audit.sh`. Parse both workflow files as YAML (and run `actionlint` if it is installed; install nothing). Run independent gates in parallel, but only one cargo command at a time. Do not run the full test suite; CI runs it.
8. Fill in the handback, commit it as `docs(spec-091): HANDOFF-253 build handback`, and push the branch.

One real `chunk` run is worth doing, in a scratch clone so that this worktree's `fuzz/corpus` stays as it is: `./scripts/fuzz-long.sh chunk tiff_ifd 1 5 <file>`, and check that the record has the right `code`. In the clone, `code` must equal this worktree's at the same commit.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`. For the clippy call, `cargo +stable` overrides it.
- The shell is zsh on macOS: no `timeout`, and BSD `grep` has no `-P`. Use `rtk proxy grep` if `grep` output looks shortened. `/bin/bash` is 3.2, and CI runs the script with `mawk` on Ubuntu.
- Scratch files go under `/private/tmp/claude-501/spec091-build/`.

## Out of Scope

- Anything in the spec's Non-Goals.
- Dispatching any workflow, pushing any other branch (a push to `fuzz-long/**` starts a run), pushing a tag, opening or merging a PR.
- `decisions/INDEX.md` and `fuzz/Cargo.lock`: never commit a change to either.
- Bare `git stash`, and stopping any process you did not start.

Commits end with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line that names the model you ran as. For `tokens_total` and `duration_minutes`, leave null and say in `notes` (a quoted string) that the orchestrator fills them from the harness report.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/fuzz-long-single-target`, https://github.com/jysf/diamond-exif/pull/141 (draft)
- **Completed at:** 2026-12-31
- **All acceptance criteria met?** AC1 to AC5 yes. AC6 (the run on GitHub) is the orchestrator's; nothing was dispatched.
- **Commits:** red `c65de4fc`; green `c41e3ece` (script), `048d50e5` (workflows); docs `5cf8f3bd`;
  `76e3b994` (a redundant `failed = 1` removed); `951c1d8c` (two cases that step 5 showed were missing).

**Red at `c65de4fc`.** In `--red-proof`, the seven old cases passed and every new one failed: cases
8 to 12 (the summary passed, or printed no such line, or exit 0 for the fourth argument), the join
control and joins 1 to 11 (`check-join: not implemented`, `join: not implemented`), and the `code`
cases (`code: not implemented`). In `ci_layout`, 19 of 44 failed: `fuzz_matrices_list_exactly_the_fuzz_bins`
(no `fromJSON` matrix line), `fuzz_long_is_five_chained_calls_and_a_summary` (chunk-1 needs nothing,
old `if`, summary without `check`), `fuzz_long_can_rerun_one_target`, and the 16 fuzz red proofs,
whose control could not pass.

**Rule to red proof** (each rule disabled alone, on a scratch copy of the script or, for the last
five, in `tests/ci_layout.rs` and then restored):

| Rule disabled | What went red |
|---|---|
| summary: code missing | a record without code |
| summary: code length | a code of 39 characters |
| summary: code characters | a code with a letter outside 0-9a-f |
| summary: OTHER CODE | one record of another code; on a crashed target; join 3 |
| summary: OTHER CHUNK LENGTH | one record of another chunk length |
| summary: a mismatch fails the run | both of the above; join 3 |
| summary: crashed targets compared too | another code on a crashed target |
| summary: the reference is the first valid record | the first record has another code |
| summary: refuses a fourth argument | summary with a fourth argument |
| check-join 1: not a `[[bin]]` | join 9 |
| check-join 2: a crash | join 1 (check-join) |
| check-join 3: code | join 4 |
| check-join 4: chunk length | join 5 |
| check-join 5: other targets judged | joins 2 and 2b |
| check-join 5: the target itself not judged | join control |
| check-join 5: required = chunks x seconds | join 2b |
| join: out-dir must not exist | join 10 |
| join: a crash | joins 1 and 1b |
| join: another target in the rerun | join 6 |
| join: a rerun without the target | join 7 |
| join: the earlier target records left out | join control; joins 3 and 8 |
| join: unique names, earlier | join 11b |
| join: unique names, rerun | join 11 |
| code: uncommitted | the unstaged edit; the untracked file |
| code: three `ls-tree` lines | a tree without `fuzz/` |
| code: the toolchain is hashed | with another toolchain |
| fuzz-rerun 1 | `red_proof_rerun_1_the_choice_differs_from_the_bins` |
| fuzz-rerun 2 | `red_proof_rerun_2_a_chunk_call_without_the_target` |
| fuzz-rerun 3 | `red_proof_rerun_3_the_join_is_not_checked_or_not_made` |
| fuzz-rerun 4 | `red_proof_rerun_4_permissions` |
| fuzz-rerun 5 | `red_proof_rerun_5_an_input_pasted_into_a_run_block` |

**AC5, the real case** (scratch copies of the fifth run's 61 records and the sixth's 5 `cli_args`
records, each given `code=6fc469da4b19867728ba2da5e1fbe0ea2f4ecd2d`):

```text
fuzz-long: check-join: the rerun of cli_args can be joined (code 6fc469da4b19867728ba2da5e1fbe0ea2f4ecd2d, 17280 s chunks)
fuzz-long: join: 5 records of cli_args from the rerun and 60 of the other targets from the earlier run, in .../joined

tiff_ifd clean, 86405 s in 5 chunks, 656784284 runs, corpus 0 -> 4262 files, peak rss 560 MB
jpeg_segments clean, 86405 s in 5 chunks, 69851022 runs, corpus 0 -> 21658 files, peak rss 686 MB
audit clean, 86405 s in 5 chunks, 63975609 runs, corpus 0 -> 23921 files, peak rss 887 MB
audit_render clean, 86405 s in 5 chunks, 2659775 runs, corpus 0 -> 9095 files, peak rss 939 MB
cli_args clean, 86405 s in 5 chunks, 1362671186 runs, corpus 0 -> 3409 files, peak rss 671 MB
rewrite_jpeg clean, 86405 s in 5 chunks, 18831453 runs, corpus 0 -> 29044 files, peak rss 978 MB
png_chunks clean, 86405 s in 5 chunks, 589463514 runs, corpus 0 -> 7889 files, peak rss 710 MB
webp_riff clean, 86405 s in 5 chunks, 1492116334 runs, corpus 0 -> 9488 files, peak rss 751 MB
heic_boxes clean, 86405 s in 5 chunks, 14451367 runs, corpus 0 -> 4759 files, peak rss 769 MB
rewrite_tiff clean, 86405 s in 5 chunks, 103180883 runs, corpus 0 -> 30524 files, peak rss 799 MB
rewrite_png clean, 86405 s in 5 chunks, 150824666 runs, corpus 0 -> 13931 files, peak rss 710 MB
rewrite_webp clean, 86405 s in 5 chunks, 312632324 runs, corpus 0 -> 13515 files, peak rss 775 MB
exif_block clean, 86410 s in 5 chunks, 8312314 runs, corpus 0 -> 3481 files, peak rss 943 MB

summary of the fifth alone (exit 1):
cli_args MISSING chunk 2 of 5
cli_args MISSING chunk 3 of 5
cli_args MISSING chunk 4 of 5
cli_args MISSING chunk 5 of 5
```

**Real `chunk` run** (scratch clone at `76e3b994`, `tiff_ifd 1 5`): `result=clean`,
`code=6fc469da4b19867728ba2da5e1fbe0ea2f4ecd2d`, equal to `code` in the clone and in the worktree.

**Gates:** `cargo fmt --check`; stable clippy `-D warnings`; `ci_layout` 44, `release_layout` 44,
`fuzz_layout` 124, all passing; `shellcheck`; `actionlint` on the three workflows; both fuzz
workflows parse as YAML; `just validate`; `gate-audit.sh`. The full suite is left to CI.

### Cost self-report

- **Tokens (total):** null; the orchestrator fills it from the harness report
- **Estimated USD:** null
- **Duration (minutes):** null; the same
- **Source of the number:** harness report (orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none. DEC-029 is not edited; it is still `proposed`.
- **Deviations from spec:**
  - `code_id` passes `--untracked-files=normal` to `git status`, so a user's
    `status.showUntrackedFiles=no` cannot hide a new file, and unsets git's local environment
    variables so `GIT_DIR` cannot point it elsewhere.
  - Red-proof cases beyond the listed ones: 9b, 9c, 10b, 10c, 1b, 2b, 10, 11, 11b, and for `code`
    another toolchain and a tree without `fuzz/`.
  - Red proof 11 also adds the new name to the `target` options, so that only `fuzz-matrix` fails.
  - In `summary`, the earlier run's download is `continue-on-error` and its outcome is checked, so
    that a failed download is red with its reason in the step summary. The step "A chunk job
    failed" is now "A needed job failed".
- **Follow-up work identified:**
  - `check-join` and `join` see a crash only through a stats record. A leg that uploaded a
    `crash-<target>-<n>` artifact but lost its stats upload would be joined over. Having `check`
    also refuse on that artifact would close it. Not built: the spec names records only.
  - `tests/ci_layout.rs` checks that `check-join` and `join` are run, not the download steps
    (`run-id`, token, path) or the input checks of `check`. Only AC6 exercises those.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking. "First valid record" and "unique names" needed cases that the Failing Tests list did not have.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Write the glob removals in test code as `"${dir:?}"/*` from the start; the harness's safety check refused the first draft.
