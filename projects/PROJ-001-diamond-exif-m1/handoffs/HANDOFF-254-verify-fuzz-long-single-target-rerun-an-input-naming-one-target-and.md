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
  id: HANDOFF-254
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  agent: claude-opus-5-6           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/fuzz-long-single-target
  pr: 141
  completed_at: 2026-12-31         # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are left for the orchestrator, as this handoff asks."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-254: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-091 to an independent Opus subagent (verifier) for **verify**. You did not write this. Judge it against the spec, not against the builder's report. Return exactly one verdict:
- ✅ **approved**;
- ⚠ **punch list**: numbered, each with file:line and what would make it pass;
- ❌ **rejected**: the design is wrong, and why.

This code decides whether fuzz evidence for a release is good. **The defect that matters most is a set of records that passes and should not.** A false refusal costs time; a false pass ships unproven code.

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`, branch `spec/fuzz-long-single-target`, draft PR jysf/diamond-exif#141. The build is everything after the design commit `c55ed60b`. The commit titled "refuse a rerun when the earlier run left a crash artifact" is the architect's own; check it as hard as the rest.
- **Read first, in order:** `AGENTS.md`; the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-091-fuzz-long-single-target-rerun-an-input-naming-one-target-and.md`; `decisions/DEC-029-a-lost-fuzz-job-may-be-rerun-alone.md`; `git diff c55ed60b..HEAD`; last, the `## Handback` of HANDOFF-253, as claims to check.

## What to check

1. **Scope.** Nothing under `src/` or `fuzz/`, nor `Cargo.toml` or `Cargo.lock`, changed.
2. **Try to get a bad set through.** With your own records, not the red proof's, attack `summary`, `check-join`, `join` and `check-crash-artifacts`. At least: a crash record with odd whitespace, CRLF line ends, repeated keys or an unexpected case; a target name holding regular-expression characters; a record with two `target=` or two `code=` lines, where the awk and the shell might read different ones; a record with no final newline; an empty record file; file names with spaces or newlines; nested directories; `chunk=01`; a rerun whose records mix two codes; an earlier run that is itself a one-target rerun; an earlier and a rerun directory that are the same. For each that passes and should not, say whether the real workflow could produce it.
3. **`code_id`.** Does it change for everything that changes what is fuzzed, and is anything fuzzed left out of it (`Cargo.lock`, `fuzz/Cargo.lock`, paths a fuzz target includes, the `cargo-fuzz` version, environment or `RUSTFLAGS`)? Does `chunk` itself, or a step before it in `fuzz-chunk.yml`, dirty those paths on a runner? Chunks 2 to 5 download artifacts into the checkout before `chunk` runs.
4. **The real case (AC5).** Repeat it from `/private/tmp/claude-501/s/621862471984/scratchpad/join/fifth` and `.../join/sixth` (read only; copy first; those records have no `code`, so add one).
5. **The workflows, by reading.** GitHub's rules for: `if:` with a skipped `needs`; a job's `permissions` replacing the workflow's; `fromJSON` in a matrix; a push, where `inputs` is empty; `download-artifact@v4` with `run-id` and `github-token`; `continue-on-error` and `steps.<id>.outcome`. Trace four runs by hand: a push; a full dispatch; a good rerun; a refused rerun. Is each green or red as it should be, and does a refused one fuzz nothing? Look for a path where `summary` is green though `check`, the download or `join` failed.
6. **The red is real, and the checks can fail (AC1 to AC4).** In a scratch worktree, confirm the red at `c65de4fc`. Then make your own mutations of the script and both workflows, and say what caught each.
7. **Portability.** The script runs on a GitHub Ubuntu runner (`mawk`, bash 5) and macOS (bash 3.2, BSD tools). If `mawk` or a container is at hand, use it; install nothing. Read the CI job `fuzz-long-red-proof` on the branch tip once.
8. **The docs.** `docs/fuzzing.md`, DEC-029, the toolchain brief and the changelog agree with the code. Look for live text that still says a lost job means every target runs again.
9. **Gates.** `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; `cargo test --test ci_layout --test release_layout --test fuzz_layout`; `./scripts/fuzz-long.sh --red-proof`; `just validate`. Read CI for the tip once with `gh run list --commit <full sha>`; do not poll. You need not run the full suite.

AC6 (a trial on GitHub) is open on purpose: the orchestrator runs it with jysf after your verdict. Do not count it as a defect.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`.
- zsh on macOS: no `timeout`; BSD `grep` has no `-P`; use `rtk proxy grep` if output looks shortened.
- Run independent checks in parallel, but one cargo command at a time. Scratch files and worktrees go under `/private/tmp/claude-501/spec091-verify/`.
- To read a job log: `gh api --allow-escape-sequences repos/jysf/diamond-exif/actions/jobs/<id>/logs`.

## Out of Scope

- Fixing anything: report it. Change no file in the main worktree except this handoff.
- Dispatching a workflow, pushing any other branch or a tag, merging, marking the PR ready, spawning agents, bare `git stash`, and stopping a process you did not start.
- Remove only the scratch worktree you made.

Fill in the handback here, commit it as `docs(spec-091): HANDOFF-254 verify`, and push. End the commit with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line naming the model you ran as. Leave `tokens_total` and `duration_minutes` null; the orchestrator fills them from the harness report.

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
- **All acceptance criteria met?** AC1, AC3, AC4, AC5 yes. AC2 holds for the script but not in the workflow (finding 1). AC6 is open on purpose.
- **Verdict:** ⚠ PUNCH LIST, at `1667a3d7`. Finding 1 blocks. Findings 2 to 5 do not; 2 needs a decision.

**1. (blocking; a false refusal) The workflow cannot read the records of a real earlier run.**
`.github/workflows/fuzz-long.yml:101` and `:209`. With `github-token` and `run-id`,
`actions/download-artifact@v4` (4.3.0, `@actions/artifact` 2.3.2) lists artifacts through the REST API
and drops the last page: `dist/index.js`, `listArtifactsPublic`, reads page 1, sets the page number to 2
and loops while `currentPageNumber < numberOfPages`. A run of 101 to 200 artifacts gives only its first 100.
A run that lost one target's job has at least 120 (12 targets x 5 chunks x stats and corpus).
The fifth run has 122, and its first page holds 51 of its 61 stats records.
Reproduced: I kept only the records named on that page, added `code`, and ran `check-join` for `cli_args`:
exit 1, chunk 1 `MISSING` for nine other targets. I read the action's code and did not run it on GitHub.
Every rerun this spec is for would be refused while the corpus artifacts are still listed.
AC6 would meet it too: the 60 s trial runs have 130 artifacts.
Passes when both steps get every record, for example `gh run download "$JOIN_RUN" -p 'stats-*' -D earlier-stats`
(the script searches subdirectories) or `download-artifact@v6` or later, where the loop is `<=` (v5's is still `<`).
The download of the run's own records (`:198`) passes no token and uses another listing; it is not affected.

**2. (a false pass; older than this spec) GitHub's "Re-run failed jobs" can replace a crash.**
`fuzz-long.yml:196-202`, `:205-215`, `:116-123`. After a crash, that button runs the crashed leg again in the
same run. `download-artifact` asks for `latest: true`, which keeps only the newest artifact of each name, so a
clean second `stats-<t>-<n>` hides the crash record and `summary` can be green.
`check-crash-artifacts` looks only at the earlier run and only at `<target>`. It sees neither a crash of another
target there, nor a crash in the rerun itself. From the action's code; not reproduced on GitHub.
The real workflow can produce it, but only if a person presses the button. Full runs had this before SPEC-091;
DEC-029 rule 2 now says a crash is never replaced. Would pass: `summary` refuses on any `crash-*` artifact in
this run or the joined one, or `docs/fuzzing.md` forbids the button and a follow-up is recorded.

**3. (low; fails open) A damaged crash record of the target counts as a lost job.**
`scripts/fuzz-long.sh:192`, with `:261` skipping the target. `check-join`, `join` and `summary` all pass when the
earlier record of the target has `result=crash` followed by a space or CR, ` result=crash`, `result=CRASH`, a NUL
before `result`, or no `result` line beside a `crash_file`. They also pass when the crash record is a symlink, is
in a directory that cannot be read, or is not named `*.stats`. `chunk` writes none of these; a record cut short by a full
disk could lack `result`, and then the crash artifact is the only guard. Would pass: refuse unless every earlier
record of the target says exactly `result=clean`.

**4. (low) Several rules have no red proof.** My mutants that nothing caught:
- script: `git status` in `code_id` without `fuzz`, or without `Cargo.toml` (`fuzz-long.sh:62`; the proof dirties only
  `src/`); `record_value` taking the first line (`:184`); `chunk` not writing `code` (`:161`; that one fails closed);
- `fuzz-long.yml`: `check-join ... || true`; the check-join step under `if: false`; `continue-on-error` on `check`;
  no both-or-neither test; no `run-id` in `check`; `EARLIER_OUTCOME` ignored; `summary` judging `fuzz-stats` instead
  of `joined-stats`; required seconds 1; `exit 0` at the end; the "A needed job failed" step off;
- `fuzz-chunk.yml`: the stats upload only on success; the crash artifact renamed, which makes
  `check-crash-artifacts` see nothing.

AC4 asks only for the listed rules, and those are shown. The two worth adding are the crash artifact's name and
`exit "$status"`.

**5. (note) `code` leaves out how the code was fuzzed.** `fuzz-long.sh:73`. The `cargo-fuzz` version, the libFuzzer
flags and the workflow's environment are not in it, so a commit that changes them still joins. DEC-029 rule 1
defines it this way. `join_run` is also not checked to be a `fuzz-long` run.

**What passed**

- **Scope:** nothing under `src/` or `fuzz/`, nor `Cargo.toml` or `Cargo.lock`, changed.
- **Attacks that were refused:** a plain crash, all lines CRLF, no final newline, two `result=` lines, two `target=` lines
  in either order, nested directories, file names with spaces or a newline, an empty file on either side, two codes in
  the rerun, the rerun at 60 s, chunks `1` and `01` together, an earlier run that is itself a rerun, the earlier
  records given as the rerun, and a target with a regular-expression character. Passed and harmless: `chunk=01` alone; `code=` twice
  with the right one last (the shell and the awk both take the last).
- **`code_id`:** `fuzz/Cargo.lock` is in it. The root `Cargo.lock` is not, and the fuzz build does not use it. Every `include!` and
  `#[path]` of a target is under `src/` or `fuzz/`. Files in `previous-stats`, `fuzz-stats`, `earlier-stats`,
  `fuzz/corpus`, `fuzz/artifacts` and `fuzz/target` leave it unchanged.
- **AC5:** 13 clean lines at 86,405 s or more; the fifth run alone is red on `cli_args` chunks 2 to 5.
- **Workflow traces, by reading:** push green; full dispatch green; refused rerun red and fuzzes nothing; a good rerun
  would be green but for finding 1. I found no path where `summary` is green though `check`, the earlier download or
  `join` failed.
- **Red at `c65de4fc`:** 40 red-proof failures, and 19 of 44 `ci_layout` tests failed.
- **Docs:** no live text still says that one lost job means every target runs again.
- **Gates:** fmt, stable clippy, `ci_layout` 44, `release_layout` 44, `fuzz_layout` 124, the red proof, `just validate`,
  `shellcheck`, `actionlint`. On CI at `1667a3d7`, `fuzz-long-red-proof` passed (Ubuntu 26.04); when last read,
  MSRV and the three test jobs (Linux, macOS, Windows) were still running and every other job was green.

**Not checked:** anything run on GitHub (AC6), including findings 1 and 2; `mawk` locally (not installed, and Docker was not
running), nor which awk the runner uses; a real `chunk` run; the full test suite; whether expired corpus artifacts leave the listing.

### Cost self-report

- **Tokens (total):** null; the orchestrator fills it from the harness report
- **Estimated USD:** null
- **Duration (minutes):** null; the same
- **Source of the number:** harness report (orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** the spec names `actions/download-artifact@v4` for the earlier run; finding 1 is a fault of that choice, not of the build
- **Follow-up work identified:** finding 2, if it is not fixed here

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — What GitHub's "Re-run failed jobs" means for the rule that a crash is never replaced.

3. **If you did this task again, what would you do differently?**
   — Read the action's source first: the blocking fault was there, not in the script.
