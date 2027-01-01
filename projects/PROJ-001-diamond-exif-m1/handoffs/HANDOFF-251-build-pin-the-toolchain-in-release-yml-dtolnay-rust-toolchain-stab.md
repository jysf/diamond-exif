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
  id: HANDOFF-251
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-31
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-090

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
  duration_minutes: 10
  branch: spec/release-toolchain-pin
  pr: 140
  completed_at: 2026-12-31         # YYYY-MM-DD
  notes: "tokens_total left null: the handoff says the orchestrator fills it from the harness report. AC5 (dry run) is the orchestrator's."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-251: Pin the toolchain in `release.yml` (SPEC-090) (build)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-090 to a Sonnet subagent (implementer) for **build**.

`release.yml` builds the released binaries with `dtolnay/rust-toolchain@stable`, which floats. You make it use the exact version CI's stable jobs use, and add the test that keeps the two equal. Nothing under `src/` changes.

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`. Use absolute paths; never `cd` to the main repository.
- **Branch:** `spec/release-toolchain-pin`, already checked out. A draft PR is open. Do not open another, and do not mark it ready.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-090-pin-the-toolchain-in-release-yml-dtolnay-rust-toolchain-stab.md`. Outputs, Acceptance Criteria and Failing Tests are binding;
  3. the amendments of 2026-12-31 in `decisions/DEC-016-first-binary-release-versioning-and-distribution.md` and `decisions/DEC-028-ci-toolchains-are-pinned.md`. They are written; do not edit them;
  4. `.github/workflows/release.yml`, `tests/ci_layout.rs` (`toolchain_problems`, `rust_stable_problems`, `require_named`, red proofs 1 to 4) and `tests/release_layout.rs` (`ALLOWED_ACTIONS`, `workflow_problems`, `mutated`).

## Work order

1. **Red.** Add the tests and `release_toolchain_problems` to `tests/ci_layout.rs`, and change `ALLOWED_ACTIONS` and add the new red proof in `tests/release_layout.rs`. Leave `release.yml` alone. Run `cargo test --test ci_layout --test release_layout`. Expected red: `release_workflow_uses_the_ci_toolchain`, `release_workflow_triggers_permissions_and_actions_are_as_designed`, and the new red proofs, whose controls need the fixed workflow. Record each failing test and its message. If anything else fails, stop and report. Commit: `test(spec-090): red: ...`.
2. **Green.** Change `release.yml` as Outputs says. Rerun both test files: all pass. Commit: `ci(spec-090): ...`.
3. **Docs.** The `ci.yml` comment, `guidance/toolchain-brief.md` and `CHANGELOG.md`, as Outputs says. Commit: `docs(spec-090): ...`.
4. **Show each rule can fail.** For each of rules 1 to 5, disable that rule in `release_toolchain_problems`, run `cargo test --test ci_layout`, and record which red proof goes red. It must be that rule's own. Restore the rule each time and commit none of this.
5. **Gates.** `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; `just validate`; `./scripts/gate-audit.sh`. Do not run the full test suite; CI runs it.
6. Fill in the handback, commit it as `docs(spec-090): HANDOFF-251 build handback`, and push the branch.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`. For the clippy call, `cargo +stable` overrides it.
- The shell is zsh on macOS: no `timeout`, and BSD `grep` has no `-P`. Use `rtk proxy grep` if `grep` output looks shortened.
- Scratch files go under `/private/tmp/claude-501/spec090-build/`.

## Out of Scope

- Anything in the spec's Non-Goals.
- Dispatching a workflow (the orchestrator runs the dry run), pushing a tag, opening or merging a PR.
- `decisions/INDEX.md` and `fuzz/Cargo.lock`: never commit a change to either.
- Bare `git stash`, and stopping any process you did not start.

Commits end with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line that names the model you ran as. For `tokens_total`, leave null and say that the orchestrator fills it from the harness report.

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

- **Branch / PR:** `spec/release-toolchain-pin`, https://github.com/jysf/diamond-exif/pull/140 (draft, left as draft)
- **Completed at:** 2026-12-31
- **All acceptance criteria met?** AC1 to AC4 yes. AC5 (dry run of `release.yml`) is not run: it is the orchestrator's.
- **Commits:** red `daae08a0`, green `096ae02d`, docs `cdd3f8c6`.
- **Red:** 7 failures in `ci_layout` (`release_workflow_uses_the_ci_toolchain`, and the six `red_proof_release_*` at their control), 2 in `release_layout` (`release_workflow_triggers_permissions_and_actions_are_as_designed`, `red_proof_floating_stable_toolchain_is_rejected` at "subject is not in release.yml"). No other test failed.
- **Each rule disabled in turn** (`cargo test --test ci_layout`), only its own proof went red: 1 → `red_proof_release_1_a_second_toolchain_use`; 2 → `red_proof_release_2_back_to_at_stable` and `_2b_toolchain_stable`; 3 → `_3_targets_dropped`; 4 → `_4_no_patch_version`; 5 → `_5_versions_differ`.
- **Gates:** `cargo fmt --check`, `cargo +stable clippy` (1.101.0) `-D warnings`, `just validate`, `./scripts/gate-audit.sh`: all pass. `ci_layout` 35 passed, `release_layout` 44 passed. The full suite was not run.

### Cost self-report

- **Tokens (total):** null; the orchestrator fills it from the harness report.
- **Estimated USD:** null
- **Duration (minutes):** 10 (estimate)
- **Source of the number:** harness report (to be filled by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none. A rule 4 message reads `[release-toolchain] release.yml: [rust-stable] ...`: the called function's message is carried whole, with its own tag.
- **Follow-up work identified:**
  - none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. "Carry its message after the prefix" could mean with or without the `[rust-stable]` tag; I kept it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Nothing.
