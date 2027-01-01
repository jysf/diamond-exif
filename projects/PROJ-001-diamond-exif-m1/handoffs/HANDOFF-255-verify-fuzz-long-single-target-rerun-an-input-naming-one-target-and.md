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
  id: HANDOFF-255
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
  agent: claude-opus-5-6                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/fuzz-long-single-target
  pr: https://github.com/jysf/diamond-exif/pull/141
  completed_at: 2026-12-31               # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are left for the orchestrator to fill from the harness report."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-255: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-091 to a second independent Opus subagent (verifier) for **verify**. The first verifier returned a punch list (HANDOFF-254); the architect fixed it in `000e2e23`. You wrote none of it. Return exactly one verdict:
- ✅ **approved**;
- ⚠ **punch list**: numbered, each with file:line and what would make it pass;
- ❌ **rejected**: the design is wrong, and why.

This code decides whether fuzz evidence for a release is good. **The defect that matters most is a set of records that passes and should not.**

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`, branch `spec/fuzz-long-single-target`, draft PR jysf/diamond-exif#141. The build is everything after the design commit `c55ed60b`; the punch-list fix is `000e2e23` alone.
- **Read first, in order:** `AGENTS.md`; the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-091-fuzz-long-single-target-rerun-an-input-naming-one-target-and.md`; `decisions/DEC-029-a-lost-fuzz-job-may-be-rerun-alone.md`; the `## Handback` of HANDOFF-254; `git show 000e2e23`; then the scripts and workflows as they are now.

## What to check

1. **The punch list.** Findings 1 to 4 are fixed, not papered over. Finding 5 was accepted and is stated in DEC-029.
2. **`gh` in the workflow.** For `gh run download` and `gh api --paginate`: does `gh` list every artifact of a run with more than 100; what does it do with expired artifacts, with two artifacts of one name, and when nothing matches; is the token and its `actions: read` enough; does a failure of either command fail the step under GitHub's default shell, also inside the `for` loop? Read `gh`'s source or documentation where you can, and use the real runs (below) for the rest.
3. **The new summary step.** It lists the artifacts of the run it is in, while that run is still going. Is there a run that should be green and that this step turns red, or the reverse? Trace a push, a full dispatch, a good rerun, a refused rerun and a full run with a crash.
4. **`rerun_refusal`.** Try to get a crash of the target through it, and try to get a genuine lost job refused.
5. **`JUDGING_LINES` and `red_proof_rerun_6`, `_7`, and the changed `summary lacks` check in `tests/ci_layout.rs`.** Mutate the workflows yourself, including by adding `continue-on-error: true` or `if: false` to a step that refuses. Say what is caught. For what is not, say whether it matters: the check guards against accident, not against a determined editor.
6. **The real runs, read only.** 52445438359 (lost `cli_args`, 122 artifacts), 52613892121 (clean, 130), 52256786038 (crashed in `rewrite_jpeg`). Run the workflow's own commands on them in scratch. Their records have no `code`; add one to copies.
7. **Scope, records and gates.** Nothing under `src/` or `fuzz/`, nor `Cargo.toml` or `Cargo.lock`, changed. The docs, DEC-029 and the spec agree with the code as it is now. `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; `cargo test --test ci_layout --test release_layout --test fuzz_layout`; `./scripts/fuzz-long.sh --red-proof`; `shellcheck`; `actionlint`; `just validate`. Read CI for the tip once with `gh run list --commit <full sha>`; do not poll. You need not run the full suite.

You need not repeat what HANDOFF-254 passed and `000e2e23` did not touch. AC6 (a trial on GitHub) is open on purpose: the orchestrator runs it with jysf after your verdict. Do not count it as a defect.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`.
- zsh on macOS: no `timeout`; BSD `grep` has no `-P`; use `rtk proxy grep` if output looks shortened.
- Run independent checks in parallel, but one cargo command at a time. Scratch files and worktrees go under `/private/tmp/claude-501/spec091-verify2/`.
- To read a job log: `gh api --allow-escape-sequences repos/jysf/diamond-exif/actions/jobs/<id>/logs`.

## Out of Scope

- Fixing anything: report it. Change no file in the main worktree except this handoff.
- Dispatching a workflow, pushing any other branch or a tag, merging, marking the PR ready, spawning agents, bare `git stash`, and stopping a process you did not start.
- Remove only the scratch worktree you made.

Fill in the handback here, commit it as `docs(spec-091): HANDOFF-255 verify`, and push. End the commit with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line naming the model you ran as. Leave `tokens_total` and `duration_minutes` null; the orchestrator fills them from the harness report.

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
- **All acceptance criteria met?** AC1 to AC5 yes. AC6 is open on purpose.
- **Verdict:** ✅ APPROVED, at `ff5d8c31`. HANDOFF-254's findings 1 to 4 are fixed. I found no set of records that the
  workflow as written passes and should not. The four findings below do not block.

**1. (low; an accident could make it a false pass) `ci_layout` does not see a judging step being switched off.**
`tests/ci_layout.rs:930` (`JUDGING_LINES`) pins lines, not the steps that hold them. I ran the compiled test on mutants.
Not caught: `continue-on-error: true` on any of the six steps that refuse, or on the job `check` or `summary`; `if: false`
on `check` or on four of those steps (`actionlint` objects to that, but CI does not run it); `judged=joined-stats` changed to
`fuzz-stats`; `EARLIER_OUTCOME` ignored; `status=0` before `exit "$status"`; the both-or-neither rule dropped; `|| true` on
the artifact listing, or no `--paginate`; `exit 1` dropped from "A needed job failed"; in `fuzz-chunk.yml`, the crash upload
under `success()`, the stats upload only on success, and `continue-on-error` on "Fuzz".
Caught, as controls: a wrong `needs`, `exit "$status" || true`, `run-id:`, a renamed crash artifact.
The real workflow has none of these. The one worth closing is `continue-on-error`: two download steps in the same job have it
with good reason, so a copy is a plausible slip, and on "Judge the run" it turns a red run green. `tests/release_layout.rs:436`
already forbids it for the release. Would pass: allow it only on those two steps.

**2. (low; fails closed) A network failure inside `cargo fuzz run` is recorded as a crash, so that lost job cannot be rerun alone.**
`scripts/fuzz-long.sh:142`, `chunk`: any non-zero exit writes `result=crash`. Reproduced with a stub `cargo` that exits 101 as on a
failed download: the record says `result=crash`, `crash_file=none`, and `check-join` refuses the target. The real workflow can
produce it, because each leg fetches the fuzz crates with no cache. It costs a full run, never false evidence. DEC-029 does not mention it.

**3. (low) A crash record with no crash artifact can still be replaced by "Re-run failed jobs".**
`decisions/DEC-029-a-lost-fuzz-job-may-be-rerun-alone.md:57`, rule 2, says the button "cannot replace a crash". The guard is the
`crash-*` artifact. With `crash_file=none` (finding 2's case, or the process killed from outside), or if the crash upload failed,
there is none, and a clean repeat would pass. From the code, not run on GitHub. It needs a person to press the button that
`docs/fuzzing.md` forbids, and libFuzzer writes a file for the crashes it catches itself. Would pass: one sentence in DEC-029.

**4. (note) Two stale texts.** SPEC-091:218 says run 51912806225 is "allowed for `audit`"; `check-crash-artifacts` no longer takes
a target and now refuses that run outright (reproduced). PR #141's description still says "build in progress".

**What I checked**

- **Punch list.** 1: both steps use `gh run download`; on 52445438359 (122 artifacts) it fetched all 61 records, on 52613892121
  (130) all 65, on 52256786038 (66) all 27. 2: the new step is red on a crash artifact in either run. 3: trailing space, CR, UTF-16,
  a cut record, an empty one, a missing or wrong `target=`, and an unreadable file are all refused by `check-join`. 4: the new proofs
  are there and go red. 5: stated in DEC-029.
- **`gh`** (source at v2.108.0, my local version, and the real runs). It follows every page. It skips expired artifacts without a
  word, so they end as `MISSING`. Of two with one name it takes the first listed. No match exits 1, and so does an unknown run. A
  failing `gh api` inside the `for` loop stops the step under `bash -e`. I read the token as enough; no run has used it yet.
- **Re-runs, on public repositories.** Artifacts of attempt 1 stay listed after attempt 2 (`astral-sh/uv` 51110116404, 63 of 63), and
  a run in progress already lists its artifacts (`pytorch/pytorch`).
- **The summary steps**, by running the workflow's own shell blocks on the real records with a stub `gh`: a full clean run and a good
  rerun are green. A lost job, a crash, a crash repeated clean, a refused rerun, a crash artifact that appears later in the earlier
  run, a failed download and a failed listing are red.
- **`rerun_refusal`:** a plain lost job passes, with one clean chunk, none or all five. The only crash I got past the records was a
  file not named `.stats`, which `chunk` never writes and the artifact check covers.
- **AC5:** 13 clean lines at 86,405 s or more; the fifth run alone is red on `cli_args` chunks 2 to 5.
- **Scope and gates:** nothing under `src/` or `fuzz/`, nor `Cargo.toml` or `Cargo.lock`, changed. fmt, stable clippy, `ci_layout` 46,
  `release_layout` 44, `fuzz_layout` 124, the red proof, `shellcheck` and `just validate` pass. `actionlint` is clean on both fuzz
  workflows; its two notes are in `release.yml`, which this branch does not touch.
- **CI at `ff5d8c31`, when last read:** five jobs still running (MSRV, the three test jobs, oracle records); every other job green,
  `fuzz-long-red-proof` included.

**Not checked:** anything run on GitHub (AC6), including the token's permission and the runner's `gh` version; `mawk` locally; a real
`chunk` run; the full test suite; whether GitHub still lists an artifact after it expires (this repository has none yet).

### Cost self-report

- **Tokens (total):** null; the orchestrator fills it from the harness report
- **Estimated USD:** null
- **Duration (minutes):** null; the same
- **Source of the number:** harness report (orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none found
- **Follow-up work identified:** finding 1's `continue-on-error` rule, if it is not added here

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That `release_layout` already forbids `continue-on-error`; the fuzz workflows have no such rule.

3. **If you did this task again, what would you do differently?**
   — Put mutants that must be caught into the first run. Mine had none, so I could not trust its all-missed result until I added them.
