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
  id: HANDOFF-125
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

# HANDOFF-125: SPEC-047 punch-list build, HANDOFF-124 items 1 and 2

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-047 back to `claude-sonnet-5-5` (implementer) for a second punch-list round on `feat/spec-047-cli-walk-no-follow` (PR #89). The re-verify (HANDOFF-124) confirmed HANDOFF-122's four items fixed, the race closed and every mutant caught, and returned 2 L items. Both are cases HANDOFF-123's item 3 did not cover, where the starting directory is unusable. jysf chose a builder round, then a re-verify. This round fixes both, plus one README sentence.

## Context the Receiving Agent Needs

### Read first

1. `AGENTS.md` §15 ("During build").
2. `guidance/toolchain-brief.md`.
3. SPEC-047 and DEC-011's 2026-12-04 amendment (do not edit DEC-011).
4. HANDOFF-124's `## Handback`: the two items, with the verifier's reproductions under `/private/tmp/claude-501/spec047-verify2/`, if still present.
5. HANDOFF-123: the previous round's brief and handback, item 3.
6. `src/bin/exif-audit/walk.rs`: `Walker::new` (`home: std::env::current_dir().ok()`, about line 181), `named`, `go_home` (about line 399) and `Drop`, plus the item 3 test `a_relative_name_after_a_walk_is_not_found_when_the_starting_directory_is_gone`.

### The rule both items share

The walker resolves a later relative named argument only when the working directory is known to be the starting directory. Otherwise it reports that argument `failed`, with the detail `origin/main` gives for the same case. `origin/main`'s detail comes from resolving the path relative to an unusable starting directory, so it is the error that made the directory unusable. Absolute named arguments always work.

### Item 1 (L). The starting directory becomes unreachable during the run

**The problem.** `go_home` ignores a failed `set_current_dir(home)`, and `named` still trusts `home` because it is `Some`. A relative named argument after a walk is then resolved inside the walked tree.
- The verifier's case: remove the starting directory about 50 ms into `--csv <abs>/big x.jpg`.
- `origin/main` gives `x.jpg failed, not found`.
- The branch gives `x.jpg issues jpeg`: it read `big/x.jpg` under the label `x.jpg`.

**The fix.** When `set_current_dir(home)` fails, the starting directory is no longer known: record that, with the error kind. A later relative named argument is then `failed` with `io_failure(kind, …)`, the same mapping the walker uses elsewhere. For a deleted directory that gives `not found`, matching `origin/main`.

**Test (red first).** It must be deterministic, with no timing. Use a walker unit test under the `CWD` lock:
- start in a scratch directory;
- walk an absolute directory argument;
- remove the starting directory from inside the walk, through the test hook or between `next()` calls;
- name a relative file that exists inside the walked tree;
- assert `failed` with `not found`, and that the file inside the tree is not read.

Show it red at `c2a5f93`.

### Item 2 (L). The starting directory cannot be searched

**The problem.** With the starting directory at mode 000, macOS `current_dir()` fails with `EACCES`, so `home` is `None`. A relative named argument after a walk then reports `not found`, where `origin/main` reports `permission denied`. Both runs exit 3, but the record differs on a tree that is not changing, and DEC-011 lists no such exception.

**The fix.** Keep the `ErrorKind` from `current_dir()`, and report it for a relative named argument once the walker has moved. For example, make `home` a `Result<PathBuf, ErrorKind>`, or a small enum that item 1's failure also sets. Before the first change of directory nothing differs from today: relative names resolve against the real working directory, as on `origin/main`.

**Test (red first).** A walker unit test under the `CWD` lock:
- `chmod 000` the starting directory after entering it;
- walk an absolute directory;
- name a relative file;
- assert `failed` with `permission denied`;
- restore the mode before cleanup.

Under root the mode is bypassed. Detect that and skip loudly, the way the existing filesystem-dependent tests do. If `current_dir()` does not fail on some platform while the mode is 000 (Linux returns the path from the kernel), the test must still assert the same detail as an `origin/main` binary would give there. Say what you observed on macOS, and what you expect on Linux CI.

### The README sentence

`README.md` line 134 says a swapped entry "is reported `failed` with `changed during the scan` (or `symlink not followed`)". Under AC2b as revised, and under AC2c and AC2d, the walk reads the directory it checked and reports nothing. Reword it: a swap is either reported `failed` (with those details) or has no effect, because the walk keeps reading the directory it checked. Either way no file outside the tree is read. Keep it one or two sentences.

### Constraints

- `test-before-implementation`: one red commit with the two new tests, then one green commit with the fix and the README sentence.
- No other behaviour change. Repeat the AC1 `cmp` of `--json fuzz/seeds tests` against an `origin/main` binary: it must be identical.
- Re-plant, in scratch copies with their own `CARGO_TARGET_DIR`, and name the catching test with counts:
  - `go_home`'s failure ignored again;
  - the stored error kind replaced with `NotFound`;
  - HANDOFF-123's item 3 mutant (`home` unknown treated as `"."`).
- `#![forbid(unsafe_code)]`; no new dependencies; the library, `tests/golden/` and `fuzz/` unchanged; `fuzz/Cargo.lock` unmodified.
- In the handback's cost front matter, use `basis: agent-result`. It is one of the documented values; `harness-report` is not.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- Run clippy on latest stable too: `rustup run stable cargo clippy --all-targets -- -D warnings`, and report `rustup run stable rustc --version`.
- macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, never pass `-m`.
- Scratch copies go under `/private/tmp/claude-501/spec047-build3/`, each with its own `CARGO_TARGET_DIR`.

### Housekeeping

- Commit on `feat/spec-047-cli-walk-no-follow` and push; PR #89 picks it up.
  - Commit messages end with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>".
  - Never merge the PR.
- Write your handback under the `## Handback` heading that follows Return Criteria in this file. Do not replace or edit the brief above it.
- Leave `tokens_total` null, with a note that the orchestrator records the harness figure.
- Leave `fuzz/Cargo.lock` unmodified by your runs, and `git status` clean at the end.
- Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background, and wait for it before you report. Leave no background processes.

## Expected Deliverables

In this file's `## Handback`:
- the red and green SHAs;
- per item: the change, the test, its failure at red (quoted) and its pass at green;
- the mutant re-plants, with the catching tests and counts;
- the AC1 `cmp` result;
- the racer test run 5 times in a row;
- gate results:
  - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips), with the count;
  - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
  - clippy on latest stable;
  - PR #89's CI at the tip;
- any deviation.

## Out of Scope

- DEC-011, the library, `tests/golden/`, `fuzz/`.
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
