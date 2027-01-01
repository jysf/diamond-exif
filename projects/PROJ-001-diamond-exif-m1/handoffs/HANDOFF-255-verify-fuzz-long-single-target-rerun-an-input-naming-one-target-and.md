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
  status: pending                  # pending | accepted | completed | rejected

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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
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

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>
