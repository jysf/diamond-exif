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
  id: HANDOFF-127
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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

# HANDOFF-127: SPEC-047 last punch-list build: identity check on the way back to the starting directory

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-047 back to `claude-sonnet-5-5` (implementer) for a third and last punch-list round on `feat/spec-047-cli-walk-no-follow` (PR #89).

The second re-verify, HANDOFF-126, returned 2 L items. jysf chose:
- **fix item 1**: the walker goes back to the starting directory by path and never checks that it is the same directory;
- **record item 2 as limits**: the starting directory cannot be re-entered by its path.

The orchestrator has already written item 2 into DEC-011's 2026-12-04 amendment, item 4 ("Going back to the starting directory"), in the commit that adds this handoff. That bullet also states the rule this round implements. Do not edit DEC-011.

This round is deliberately small: one check, one test, and the docs.

## Context the Receiving Agent Needs

### Read first

1. `AGENTS.md` §15 ("During build").
2. `guidance/toolchain-brief.md`.
3. DEC-011's 2026-12-04 amendment, item 4, the new last bullet.
4. HANDOFF-126's `## Handback`: item 1, with the verifier's reproduction under `/private/tmp/claude-501/spec047-verify3/`, if still present.
5. HANDOFF-125: the brief and its handback.
6. In `src/bin/exif-audit/walk.rs`:
   - `Walker::new` (`home`);
   - `go_home`;
   - `named`;
   - the module docs, lines 34 to 36;
   - the two HANDOFF-125 tests.

### The fix

- In `Walker::new`, record the identity of `.` with `fs::metadata(".")` and `identity(..)` alongside `home`, when `current_dir()` succeeds.
  - If that metadata fails, treat the starting directory as unknown, with that error kind, as `current_dir()` failing does today.
  - On a target where `identity` is `None`, no check is possible: keep today's behaviour, as the amendment's non-unix limit says.
- In `go_home`, after `set_current_dir(home)` succeeds, compare `fs::metadata(".")`'s identity with the recorded one.
  - On a mismatch, the starting directory is no longer known. A later relative named argument is reported `failed` with `changed during the scan`, the existing `CHANGED` text (reason `unreadable`).
  - If that metadata call errors, use its error kind, as for a failed `set_current_dir`.
- Absolute named arguments are unaffected. Nothing changes before the first change of directory.
- Keep it to that. Do not re-enter long paths in pieces, and do not try to handle unsearchable ancestors: those are now documented limits.

### Test (red first)

A walker unit test under the `CWD` lock, deterministic through the hook:
- Set up `start/`, an absolute walked directory `big/` holding `x.jpg`, and `outside/` holding a different `x.jpg`. The two `x.jpg` files must be distinguishable in the result: either `start/` has no `x.jpg` and `outside/` has one, or the contents differ.
- Start in `start/`. At a hook point inside the walk of `big/`, rename `start/` aside and create a symlink at its old path to `outside/`.
- After the walk, name the relative `x.jpg`. Assert:
  - it is `failed` with `changed during the scan`;
  - `outside/x.jpg` is not read.
- Restore and clean up.

Show it red at `5fde21a`: it reads `outside/x.jpg`.

### Docs

- **`walk.rs` module docs (lines 34 to 36).** Say what the walker now does when it goes back to the starting directory, and name the two limits from DEC-011 item 4: an unsearchable ancestor, and a path over the limit.
- **`CHANGELOG.md`, the SPEC-047 Fixed entry.**
  - Replace "and when the starting directory has been removed a relative path named after a walk is `not found`" with one or two sentences matching DEC-011 item 4's new bullet:
    - a relative path named after a walk is resolved only in the starting directory, checked by identity;
    - otherwise it is `failed`;
    - name the two setups that now give exit 3 where they gave 0.
  - Keep "Not covered: device and inode reuse".
- **README:** no change unless it mentions the starting directory. Check and say.

### Constraints

- `test-before-implementation`: one red commit with the test, then one green commit with the fix and the docs.
- No other behaviour change. Repeat AC1's `cmp` of `--json fuzz/seeds tests` against an `origin/main` binary: it must be identical.
- Re-plant, in a scratch copy with its own `CARGO_TARGET_DIR`:
  - the new check dropped;
  - the check comparing against the wrong identity (for example, the walked top level's).

  Each must turn the new test red. Name the test and give the counts.
- `#![forbid(unsafe_code)]`; no new dependencies.
- The library, `tests/golden/` and `fuzz/` stay unchanged, and `fuzz/Cargo.lock` stays unmodified.
- Use `basis: agent-result` in the handback.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- Run clippy on latest stable as well: `rustup run stable cargo clippy --all-targets -- -D warnings`. Report `rustup run stable rustc --version`.
- macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, never pass `-m`.
- Put scratch copies under `/private/tmp/claude-501/spec047-build4/`, each with its own `CARGO_TARGET_DIR`.

### Housekeeping

- Commit on `feat/spec-047-cli-walk-no-follow` and push; PR #89 picks it up. Commit messages end with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>". Never merge the PR.
- Write your handback under the `## Handback` heading that follows Return Criteria in this file. Do not replace or edit the brief above it.
- Leave `tokens_total` null, with a note that the orchestrator records the harness figure.
- Leave `fuzz/Cargo.lock` unmodified by your runs, and `git status` clean at the end.
- Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background, and wait for it before you report. Leave no background processes.

## Expected Deliverables

In this file's `## Handback`:
- the red and green SHAs;
- the change;
- the test's failure at red (quoted) and its pass at green;
- the two mutant re-plants;
- the AC1 `cmp`;
- the racer test run 3 times;
- the docs changes;
- gate results:
  - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips), with the count;
  - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
  - clippy on latest stable;
- PR #89's CI at the tip;
- any deviation.

## Out of Scope

- DEC-011, which is already updated.
- The library, `tests/golden/` and `fuzz/`.
- Re-entering long paths in pieces, and unsearchable ancestors: both are documented limits.
- Any other change to the walk.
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
