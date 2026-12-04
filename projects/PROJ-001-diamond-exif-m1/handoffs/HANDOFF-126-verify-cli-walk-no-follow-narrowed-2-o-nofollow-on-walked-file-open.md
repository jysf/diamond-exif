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
  id: HANDOFF-126
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-04
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-047

project:
  id: PROJ-001
  stage: STAGE-016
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

# HANDOFF-126: SPEC-047 second re-verify, after the HANDOFF-125 build

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-047 to an independent `claude-opus-5-5` verifier for a second re-verify of PR #89 (`feat/spec-047-cli-walk-no-follow`). HANDOFF-124 found HANDOFF-122's items fixed and returned 2 L items, both about an unusable starting directory. One `claude-sonnet-5-5` run fixed them from HANDOFF-125:
- red `700be75`;
- green `9f1d775`;
- handback `a26aad3`.

You did not write this change. Review it cold:
- this round: `git diff c2a5f93 origin/feat/spec-047-cli-walk-no-follow -- src tests README.md CHANGELOG.md`;
- the whole spec: `git diff origin/main origin/feat/spec-047-cli-walk-no-follow`.

**What the builder reported** (claims to check):
- **The fix.** `home` is `Result<PathBuf, ErrorKind>`.
  - `Walker::new` stores `current_dir()`'s error kind.
  - `go_home` stores the kind when `set_current_dir(home)` fails.
  - `named` fails a relative argument with `io_failure(kind)` once the walker has moved and `home` is `Err`.
  - Before any move, nothing changes.
- **The README swap sentence:** an entry is either reported `failed` or the swap has no effect, and either way no outside file is read.
- **The tests:**
  - `a_relative_name_after_a_walk_is_not_found_when_the_starting_directory_goes_during_it`, where a `BeforeList` hook removes the starting directory;
  - `a_relative_name_after_a_walk_is_permission_denied_when_the_starting_directory_cannot_be_searched`, at mode 000, which skips loudly under root.
- **Platforms.** On macOS `current_dir()` fails with `EACCES`. On Linux the builder *expects* `current_dir()` to succeed and the return to fail with `EACCES`, giving the same detail. The builder did not run it on Linux or read CI's logs.
- **Mutants:** the three re-plants were each caught.
- **Output:** AC1's `cmp` is identical.
- **Racer:** 5 of 5 runs passed.
- **Gates:** all pass, with 1,772 tests. All 28 CI checks are green at `a26aad3`.

## Read first

- `AGENTS.md` §15, "During verify".
- `guidance/toolchain-brief.md`.
- SPEC-047.
- DEC-011's 2026-12-04 amendment.
- HANDOFF-124's `## Handback`, with its reproductions under `/private/tmp/claude-501/spec047-verify2/`, if still present.
- HANDOFF-125: the brief and its handback.

## What to establish (evidence for each, not opinion)

Judge against HANDOFF-124's two items, SPEC-047's ACs (as revised), and its fixed mutant list. A fault outside those is a note, unless it shows an outside file read, a wrong record, a wrong exit code, a panic or a hang.

1. **HANDOFF-124 item 1 is fixed.**
   - Repeat the verifier's reproduction with the branch binary and an `origin/main` binary: remove the starting directory during `--csv <abs>/big x.jpg`.
   - Show that no run of the branch reads `big/x.jpg` under the label `x.jpg`. Use enough runs to hit the window.
   - Check that the new test removes the directory at a point where `origin/main`'s logic would have read inside the tree.
2. **HANDOFF-124 item 2 is fixed.** With the start directory at mode 000, the branch binary and an `origin/main` binary give the same record for a relative named argument after a walk.
   - Reason through Linux from the code: which call fails, and with what kind. Check what CI's Linux test job actually ran for this test: pass, or a skip.
   - The repo's GitHub runs are readable with `gh run view --log` (read-only). Say what you found.
3. **No regression elsewhere.**
   - Re-read every use of `home`. Name any path where a relative named argument can still be resolved from somewhere other than the starting directory.
   - Name any change in the before-any-move case.
   - Re-run HANDOFF-124's mutant planter, if present, or re-plant: classes 1, 2, 3, 9, the return mutant, HANDOFF-123's item 3 mutant, and this round's two. Check that CLI tests run the mutated binary.
4. **AC1 and the race.**
   - Repeat the `cmp` of `--json fuzz/seeds tests` against an `origin/main` binary.
   - Run the racer test 5 times.
5. **The README sentence** is accurate for AC2a to AC2d and AC3a to AC3c, as revised.
6. **The red commit, `700be75`,** meets `test-before-implementation`.
7. **Scope:** the library, `tests/golden/`, `fuzz/` and Cargo files are unchanged, with no `unsafe`.
8. **Gates on 1.90.0, plus clippy on latest stable.** Report `rustup run stable rustc --version`.
   - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`.
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`, with no skips. Give the count.
   - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`, `just decisions-audit --changed`.
   - PR #89's CI state at the tip.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, **never pass `-m`**.
- Put scratch copies under `/private/tmp/claude-501/spec047-verify3/`, each with its own `CARGO_TARGET_DIR`.

## Housekeeping

- Work on your own branch, `claude/spec-047-verify3`, from the PR tip. Commit only the handback (this file and anything `just handback-sync SPEC-047` needs), push it, and say so. Do not push to the feature branch.
- Write under the `## Handback` heading that follows Return Criteria. Do not edit the brief above it. Use `basis: agent-result`.
- Leave `fuzz/Cargo.lock` unmodified by your runs. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background, and wait for it before you report. Leave no background processes.
- At the end, switch the worktree back to `feat/spec-047-cli-walk-no-follow` with a clean `git status`.

## Expected Deliverables

Write exactly ONE verdict into `## Handback`, with evidence for each item above:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Leave `tokens_total` null, with a note that the orchestrator records the harness figure.

## Out of Scope

- Changing the build: you report, you do not fix.
- Named-path following, device and inode reuse, and non-unix targets: the amendment accepts these limits.
- STAGE-016's other work.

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
