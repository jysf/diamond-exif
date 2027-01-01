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
  id: HANDOFF-252
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  agent: claude-opus-5-6           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/release-toolchain-pin
  pr: "jysf/diamond-exif#140"
  completed_at: 2026-12-31         # YYYY-MM-DD
  notes: "tokens_total is left null on purpose: the orchestrator fills it from the harness report." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-252: Pin the toolchain in `release.yml` (SPEC-090) (verify)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-090 to an independent Opus subagent (verifier) for **verify**. You did not write this. Judge it against the spec, not against the builder's report. Return exactly one verdict:
- ✅ **approved**;
- ⚠ **punch list**: numbered, each with file:line and what would make it pass;
- ❌ **rejected**: the design is wrong, and why.

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`, branch `spec/release-toolchain-pin`, draft PR jysf/diamond-exif#140. The build is `3144de84..850352a9`; later commits are records only.
- **Read first, in order:** `AGENTS.md`; the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-090-pin-the-toolchain-in-release-yml-dtolnay-rust-toolchain-stab.md`; the amendments of 2026-12-31 in `decisions/DEC-016-*.md` and `decisions/DEC-028-*.md`; `git diff 3144de84..850352a9`; last, the `## Handback` of HANDOFF-251, as claims to check.

## What to check

1. **AC1 and AC4.** The `release.yml` diff is the `env` block and the toolchain step only. `ci.yml` changes only in a comment. Nothing under `src/`, `fuzz/`, `Cargo.toml` or `Cargo.lock` changed.
2. **The red is real.** In a scratch worktree at `daae08a0` under `/private/tmp/claude-501/spec090-verify/`, run `cargo test --no-fail-fast --test ci_layout --test release_layout`. Nine tests fail, as the handback lists, and no others.
3. **The checks can fail (AC2, AC3).** Make your own mutations of `release.yml` in the scratch worktree, run the two test files, and say which test caught each. Try at least: a floating `@nightly`; `toolchain: 1.101.0` written literally; `RUST_STABLE` moved into job `build`; a second `RUST_STABLE` in a job; the toolchain step moved to job `check`; `targets:` naming one fixed target; the two values differing only in quotes; a later `run: rustup default stable` or a `cargo +stable build`. For one that stays green, say whether the spec claims to cover it and whether it matters. The last two are not in the spec's five rules; judge whether they should be.
4. **Each red proof trips only its own rule.** Read `require_only`, and disable each rule once yourself.
5. **The dry run (AC5).** Read run 53080990263 (`gh run view`): a `workflow_dispatch` on this branch at `850352a9`, all jobs green, `create the pre-release` skipped, `rustc 1.101.0` in all three build logs, and no new entry in `gh release list`.
6. **The records.** The two amendments agree with the code and with each other, and nothing in either DEC now contradicts them without saying it is replaced. Look for other live text that still says the release uses `@stable` (`AGENTS.md`, `guidance/`, `docs/`, `README.md`, `release.yml`'s header). History (shipped specs, changelog sections) may say so.
7. **Gates.** `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; `just validate`. Read CI for the branch tip once with `gh run list --commit <full sha>`; do not poll. You need not run the full suite.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`.
- zsh on macOS: no `timeout`; BSD `grep` has no `-P`; use `rtk proxy grep` if output looks shortened.
- To read a job log: `gh api --allow-escape-sequences repos/jysf/diamond-exif/actions/jobs/<id>/logs`.

## Out of Scope

- Fixing anything: report it. Change no file in the main worktree except this handoff.
- Dispatching a workflow, pushing a tag, merging, marking the PR ready, spawning agents, bare `git stash`, and stopping a process you did not start.
- Remove only the scratch worktree you made.

Fill in the handback here, commit it as `docs(spec-090): HANDOFF-252 verify`, and push. End the commit with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line naming the model you ran as. Leave `tokens_total` null; the orchestrator fills it from the harness report.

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

- **Branch / PR:** `spec/release-toolchain-pin`, https://github.com/jysf/diamond-exif/pull/140 (left as draft)
- **Completed at:** 2026-12-31
- **All acceptance criteria met?** yes, AC1 to AC5.
- **Verdict:** ✅ APPROVED at `c887183b` (build `3144de84..850352a9`; later commits are records only). CI at the tip was still running when read; see Gates.

**AC1, AC4.** `release.yml`'s diff is the `env` block and the toolchain step only. `ci.yml` gains one comment line. Nothing under `src/`, `fuzz/`, `Cargo.toml` or `Cargo.lock` changed. Both values are `"1.101.0"`.

**The red.** At `daae08a0`: 7 failures in `ci_layout`, 2 in `release_layout`, the nine HANDOFF-251 lists and no others.

**AC2, rules disabled one at a time** (`ci_layout` 35 and `release_layout` 44 pass unmodified). Only the rule's own proof failed: 1 → `red_proof_release_1`; 2 → `_2` and `_2b`; 3 → `_3`; 4 → `_4`; 5 → `_5`. `require_only` asserts a count of one, then the prefix and the needle.

**AC3.** `release_layout` accepts `@master`, its new red proof rejects `@stable`, and all 44 tests pass.

**My mutations of the real files.** U = `release_workflow_uses_the_ci_toolchain` (`ci_layout`), W = `release_workflow_triggers_permissions_and_actions_are_as_designed` (`release_layout`). A mutated real file also fails the red proofs at their control; those are not counted as catches.

| Mutation | Caught by |
|---|---|
| `@nightly`, no `toolchain:` | U (rule 2), W |
| `@v1` | U (rule 2), W |
| `uses: "dtolnay/rust-toolchain@stable"`, quoted | U (rule 1), W |
| `toolchain: 1.101.0` written literally | U (rule 2) |
| `RUST_STABLE` moved into job `build` | U (rule 4) |
| a second `RUST_STABLE:` in job `build` | U (rule 4) |
| toolchain step moved to `check` | U (rule 1) |
| toolchain step deleted | U (rule 1) |
| `targets:` one fixed target | U (rule 3) |
| `release.yml` value single-quoted, or unquoted | U (rules 4 and 5) |
| `ci.yml` alone bumped to 1.102.0 | U (rule 5) |
| `cargo +stable build` | W ("no cargo build step", by the literal text `cargo build`) |
| `if: false` on the toolchain step | no real check; only `red_proof_release_2_back_to_at_stable`, by accident (its literal text no longer matches) |
| later `run: rustup default stable` | **none, green** |
| `RUSTUP_TOOLCHAIN: stable` in the top-level `env` | **none, green** |
| toolchain step moved after the `cargo build` step | **none, green** |
| a second `"RUST_STABLE":` (quoted key) in job `build` | **none, green** |
| `env: { RUST_STABLE: "1.100.1" }` in job `build` | **none, green** |
| both files bumped to 1.102.0 | green, as it should be |

None of the green ones blocks. The first three are outside the five rules, though the Goal's "a test fails if the release toolchain floats" reads wider than the rules. The last two are YAML spellings that get past rule 4's "set once"; that is `rust_stable_problems` from SPEC-082, which the spec says to call and not copy, so `ci.yml` has the same gap. All need a deliberate, visible edit.

**AC5.** Run 53080990263: `workflow_dispatch`, this branch, head `850352a9`, five jobs green, `create the pre-release` skipped. All three build logs show `rustc 1.101.0 (4fe83d837 2026-12-22)` and `smoke checks passed`. The releases are still the three alphas, with no draft visible.

**Records.** The two amendments agree with the code and with each other. No live text says the release uses `@stable`, except DEC-028's old consequence, which its amendment says is replaced, and the STAGE-022 backlog line that describes this spec. Nits, not blocking:
1. `decisions/DEC-028-ci-toolchains-are-pinned.md`, Consequences: "The bump is a one-line change" is now one line in each of two files. The amendment says so but names only the `release.yml` consequence as replaced.
2. DEC-028's `affected_scope` does not list `.github/workflows/release.yml`.
3. Both amendment headings still say "proposed"; settle that at ship.
4. Older than this spec: `scripts/lint-fuzz-red-proof.sh` lines 69 and 73 say CI uses a floating `@stable`; stale since SPEC-082.

**Gates.** `cargo fmt --check`, `cargo +stable clippy --all-targets --all-features -- -D warnings` (1.101.0) and `just validate` pass. CI for `c887183b`, read once: `Process` green, `CI` (run 53081217501) still in progress. Its result must be checked before merge. The full suite was not run here.

### Cost self-report

- **Tokens (total):** null; the orchestrator fills it from the harness report.
- **Estimated USD:** null
- **Duration (minutes):** null; not measured
- **Source of the number:** harness report (to be filled by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none found
- **Follow-up work identified:**
  - One small check for both workflows: no `rustup default`, `rustup override` or `RUSTUP_TOOLCHAIN`, the toolchain step unconditional and before the first `cargo`, and `RUST_STABLE` counted in any YAML spelling.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The Goal is wider than the five rules, so I judged the criteria by the rules and reported the rest.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Nothing.
