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
