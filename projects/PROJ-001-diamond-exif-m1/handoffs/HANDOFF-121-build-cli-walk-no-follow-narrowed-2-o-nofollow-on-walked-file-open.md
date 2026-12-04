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
  id: HANDOFF-121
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

# HANDOFF-121: SPEC-047 build, CLI walk closed against symlink swaps

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-047 to `claude-sonnet-5-5` (implementer) for the **build** cycle.

The CLI walk checks an entry with `symlink_metadata` and then lists or opens it by path. A directory, or any directory above a walked file, swapped for a symlink in between redirects the scan outside the tree: at design, 763 of 3,000 racing runs on macOS.

The design replaces path-based use with a **directory-relative walk**:
- the walker changes the process working directory into each directory;
- it checks the device and inode numbers of `.` against what it recorded;
- it lists `.` and opens entries by relative name, with `O_NOFOLLOW` plus an identity check.

A prototype gave 0 outside files in 3,000 runs in each of three cases, and byte-identical output on 5,602 normal files. jysf chose this over narrowing.

## Context the Receiving Agent Needs

### Read first

1. `AGENTS.md` §11, §12, §15 ("During build").
2. `guidance/toolchain-brief.md`, `guidance/constraints.yaml`.
3. **SPEC-047** (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-047-*.md`), in full. Outputs, AC1 to AC8, Failing Tests, Non-Goals, Notes and the **mutant list** are binding.
4. **`decisions/DEC-011-exif-audit-cli-contract.md`**: part 3, part 4, the 2026-11-07 amendment, and the **2026-12-04 amendment**. It is normative once accepted; the orchestrator confirms acceptance before you start. If its status line still says "proposed", stop and say so.
5. The code:
   - `src/bin/exif-audit/walk.rs`, `read.rs`, `main.rs`, `exit.rs`;
   - `tests/cli.rs` (the symlink, FIFO and loop tests at about lines 740 to 840) and `tests/support/cli_tree.rs`.
6. **The design prototype** (a sketch, not to copy): `/private/tmp/claude-501/spec047-design/cwd/src/bin/exif-audit/{walk,read,main}.rs`, and the racer `/private/tmp/claude-501/spec047-design/race.py`.
   - The prototype has no tests, no hook and no non-Unix fallback.
   - It indexes the stack and uses unchecked arithmetic, which the deny set forbids.
   - Its failure for a file open that fails because the entry became a symlink is `i/o error`. The spec wants `symlink not followed`, found by re-checking `symlink_metadata(name)`.

### What to build

As SPEC-047 Outputs says. In short:
- **`read.rs`:**
  - `O_NOFOLLOW` per target;
  - `CHANGED` added to the closed list (9 texts);
  - `open_entry`;
  - `read_open(file, max_size)`.
- **`walk.rs`:**
  - the directory-relative walker, with identity checks on every change of directory and on every walked file;
  - the walker opens files and `Item::File(File)` carries the handle;
  - the working directory is restored before each named argument, at the end, and on `Drop`;
  - the `#[cfg(test)]` hook.
- **`main.rs`:** use the handle.
- **Docs and records:** the README, `--help` if it states the symlink rule, the CHANGELOG, and question `cli-symlink-swap-window` answered.

### Constraints

- **`test-before-implementation`:** one red commit holds every Failing Test named in the spec. Hook and `open_entry` stubs are allowed if they keep today's behaviour. Each new test must be red for its stated reason. Then a green commit, or a few: name them.
- **No change to the library** (`src/` outside `src/bin/exif-audit/`), `tests/golden/`, `fuzz/`, or dependencies. `#![forbid(unsafe_code)]`; the five-lint deny set.
- **Output on an unchanging tree is byte-identical:**
  1. build `origin/main`'s binary in a scratch copy with its own `CARGO_TARGET_DIR`;
  2. `cmp` its `--json fuzz/seeds tests` output with the branch's.
- **The shared `CWD` lock** in every in-process test that constructs a walker. Report the grep for relative paths elsewhere in the bin's tests.

### Proving the guards

In scratch copies, plant each of the spec's 10 mutant classes one at a time. For each, record which tests fail, with counts where a test counts. A mutant that no test catches is a gap: add the test. Do not argue it is equivalent unless you can show, with an input, that the mutant and the real code give the same result on every input you can construct. Say what you tried.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Run clippy on latest stable too: `rustup run stable cargo clippy --all-targets -- -D warnings`. Report the version; it should be 1.100.1.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, never pass `-m`.
- CI runs the tests on Linux x86-64. You are on macOS, so the Linux `O_NOFOLLOW` value is checked only by CI. Say so in the handback.
- Scratch copies under `/private/tmp/claude-501/spec047-build/`, each with its own `CARGO_TARGET_DIR`.

### Housekeeping

- **Branch:** commit on `feat/spec-047-cli-walk-no-follow`, push, and open a PR against `main`. Its description ends with "🤖 Generated with [Claude Code](https://claude.com/claude-code)". Never merge it.
- **Commit messages** end with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>".
- **Repository hygiene:**
  - leave `fuzz/Cargo.lock` unmodified and `git status` clean;
  - never commit `decisions/INDEX.md`;
  - never bare `git stash`;
  - never kill processes you did not start.
- **Long runs:** run anything over about 2 minutes in the background and wait for it before you report. Leave no background processes.
- **Editing this file:** write your handback under the `## Handback` heading that follows Return Criteria, at the end of the file. Do not replace anything above that heading. Check with `grep -n '^## ' <this file>` before you commit.

## Expected Deliverables

Write all of this into this file's `## Handback`:
- the PR link, the red SHA, and the green SHA(s);
- for every Failing Test: red at the red commit (the failing assertion) and green at the tip;
- the `cmp` of JSON output against `origin/main`;
- the racer test's figures: runs, runs with a `failed` entry, time;
- the 10 mutant plants: which tests catch each;
- the CWD-lock grep;
- gate results:
  - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips), with the test count;
  - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
  - clippy on latest stable, with its version;
- PR CI state;
- any deviation.

## Out of Scope

- Everything in SPEC-047's Non-Goals.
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
