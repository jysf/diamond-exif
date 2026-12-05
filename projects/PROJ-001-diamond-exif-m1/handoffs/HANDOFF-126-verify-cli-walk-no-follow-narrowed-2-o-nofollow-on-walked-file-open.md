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
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 177920             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 17
  branch: claude/spec-047-verify3
  pr: 89
  completed_at: 2026-12-04         # YYYY-MM-DD
  notes: "tokens_total 177,920 recorded by the orchestrator from the harness task-notification <usage> subagent_tokens (61 tool uses). duration_minutes 17 is the harness duration_ms 1,039,621 / 60,000, rounded; the verifier had estimated 20. Verdict PUNCH LIST at 5fde21a: 2 L (the starting directory re-entered by path)." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-04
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

### Execution notes

- **Branch / PR:** verdict on `claude/spec-047-verify3` (from `5fde21a`), for PR #89 (https://github.com/jysf/diamond-exif/pull/89). Not merged; nothing pushed to the feature branch.
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** Yes for AC1 to AC8 as revised. HANDOFF-124's items 1 and 2 are fixed, on macOS by test and CLI reproduction, and on Linux by CI. Probing the other ways the starting directory can be lost gave two more wrong records (items 1 and 2 below). Both exist at `c2a5f93` too, so this round did not introduce them.
- **For `verify`:** ⚠ **PUNCH LIST** at `5fde21a`: 2 L.

Scratch work is under `/private/tmp/claude-501/spec047-verify3/`:
- `main`, `branch` (`5fde21a`) and `red` (`700be75`) are `git archive` copies. Release builds are in `t-main` and `t-branch`.
- `i1/` holds the item-1 racer, with `exif-audit-c2a5f93` (HANDOFF-124's `c2a5f93` release build) as the control. `i2/` and `i2p/` hold the mode-000 runs, `i5/` the swapped start path and `i6/` the long start path.
- `mut/` holds `plant.py`, `run.sh`, the per-mutant logs and a cold `t-<m>` for each mutant. `gates/` holds the gate logs. `ci-linux-test-*.log` are the CI Linux test-job logs.

Toolchain 1.90.0, macOS.

### Punch list

1. **L: the starting directory is re-entered by its path, with no identity check.** `go_home` calls `set_current_dir(home)` and, if that succeeds, trusts that it is back where the run started. If the start directory's path now names a different directory, the walker goes there. A relative named argument after a walk is then resolved in that other directory.
   - **Evidence** (`i5/swap.py`, 100 runs per binary): start in an empty `home` and run `exif-audit --csv <abs>/big x.jpg`. 5 to 62 ms into the run, rename `home` to `home.old` and put a symlink `home -> outside` in its place. `outside` holds a JPEG `x.jpg`.
     - `origin/main`: `x.jpg,failed,…,not found` in 100 of 100 runs. Its working directory is still the original directory.
     - Branch: `x.jpg,issues,jpeg` in 100 of 100 runs. That is `outside/x.jpg`, read under the label `x.jpg`.
   - This is a file outside both the walked tree and the starting directory. It needs write access to the start directory's parent while the run is going, so it is L. The same code is at `c2a5f93`. DEC-011 item 4's "a change to a named path while it is being resolved" covers the argument `x.jpg`, not the start directory's path.
   - **Fix:** in `Walker::new`, record `identity(&fs::metadata(".")?)`. This works even where `current_dir()` fails. After `go_home`'s `set_current_dir` succeeds, compare `metadata(".")` with it. On a mismatch, set `home = Err(NotFound)`, which is what a renamed start directory already gives. Test: a `BeforeList` hook renames `start` and puts a symlink to a directory holding `x.jpg` in its place. Assert `x.jpg failed:not found`.
2. **L: on a tree that is not changing, a start directory that cannot be re-entered by its path changes the record and the exit code.** The walker's only way back to the start is its absolute path. When that path cannot be used, a relative named argument after a walk fails. `origin/main` never leaves the directory, so it reads the file.
   - **Evidence**, a directory above the start at mode 000 (`i2p/`). The start directory itself is searchable and holds `x.jpg`. Run `exif-audit --csv <abs>/tree x.jpg`:
     - `origin/main`: `x.jpg,issues,jpeg`, **exit 0**;
     - branch: `x.jpg,failed,…,permission denied`, **exit 3**;
     - `c2a5f93`: `not found`, exit 3.
     - The cause on macOS is that `current_dir()` fails with EACCES. On Linux `getcwd` succeeds, but `chdir(home)` fails with EACCES on the ancestor, so the result is the same.
     - With no `x.jpg` in the start directory, `origin/main` says `not found` and the branch says `permission denied`.
   - **Evidence**, a start path longer than the platform limit (`i6/`). The path is 1,248 bytes on macOS, and the start directory holds `x.jpg`:
     - `origin/main`: `x.jpg,issues,jpeg`, **exit 0**;
     - branch: `x.jpg,failed,…,i/o error`, **exit 3**. `set_current_dir(home)` fails with `ENAMETOOLONG`.
     - `c2a5f93` gave `issues,jpeg` here, but only because `go_home`'s failure was ignored. It read `tree/x.jpg`, the walked tree's file, which is HANDOFF-124 item 1's bug.
   - DEC-011 amendment item 1 says every result on an unchanging tree is byte-identical, with one listed exception. This is a second exception. It needs an unusual start location, so it is L.
   - **Fix, for the architect to choose:**
     - The long path can be re-entered in pieces: change to a prefix under the limit, then to the rest by relative path, as the deep-path test's `Drop` does. Then check the start directory's identity, as in item 1.
     - An unsearchable ancestor cannot be re-entered with std and without `unsafe` or a new dependency, because there is no `fchdir`. Record it as a limit in DEC-011 item 4 and in the CHANGELOG: a relative path named after a walk fails with the error of the return.
     - Or record both cases as limits.

### Evidence per brief item

1. **HANDOFF-124 item 1 is fixed.**
   - **CLI racer** (`i1/race.py`): HANDOFF-124's `big` tree, 5,628 entries, which also holds `x.jpg`. Start in an empty `home`, run `--csv <abs>/big x.jpg`, and remove `home` after 0 to 117 ms. A run takes about 85 to 110 ms. 200 runs per binary:

     | Binary | `x.jpg` row | Runs | Exit |
     |---|---|---|---|
     | `origin/main` | `failed`, `not found` | 200 of 200 | 3 |
     | Branch | `failed`, `not found` | **200 of 200** | 3 |
     | `c2a5f93` (control) | `issues`, `jpeg` (`big/x.jpg` read as `x.jpg`) | **189 of 200** | 3 |

     The control shows the window was hit in 189 runs. No branch run read `big/x.jpg` under the label `x.jpg`.
   - **The new test removes the directory at the right point.** Its `BeforeList` hook fires once the walker is inside `walked`, before it lists that directory. That is after the move and before `go_home`. At red `700be75`, whose walker is `c2a5f93`'s, it fails with `left: [".../walked/x.jpg file", "x.jpg file"]`. So the old logic read `walked/x.jpg` under the label `x.jpg`, on both macOS (my run) and Linux (CI run 47409855761).
2. **HANDOFF-124 item 2 is fixed.**
   - **Start directory at mode 000** (`i2/`), `--csv <abs>/tree x.jpg`: `origin/main` and the branch both give `x.jpg,failed,…,permission denied`, exit 3, and their CSVs are identical under `cmp`. `c2a5f93` gave `not found`.
   - **Linux, from the code.**
     - `getcwd` asks the kernel for the path, so it does not need search permission. `current_dir()` succeeds, and `home` is `Ok(path)`.
     - The walk of the absolute `tree` moves the working directory.
     - `go_home`'s `chdir(home)` then needs search permission on `home` itself, and fails with `EACCES`. So `home` becomes `Err(PermissionDenied)`.
     - `named` reports `x.jpg` as `permission denied`. `origin/main` stats `x.jpg` from the mode-000 directory and also gets `EACCES`.
   - **What CI's Linux job ran.** I read the logs with `gh run view --log`.
     - The `test (with pinned ExifTool, oracle REQUIRED)` job sets `DIAMOND_EXIF_REQUIRE_CLI_FS: 1` for the job. Under that setting a root bypass would fail the test, not skip it.
     - At `a26aad3`, run 47411760420, the log shows `a_relative_name_after_a_walk_is_permission_denied_when_the_starting_directory_cannot_be_searched ... ok`, so the test ran and passed on Linux.
     - At red `700be75`, run 47409855761, the same test failed on Linux with `left: [..., "x.jpg file"]`. Linux at `c2a5f93` read the walked tree's `x.jpg`, not `not found`. That confirms the code path above: `current_dir()` succeeded and the return failed. The goes-during-the-walk test also failed there, and passes at `a26aad3`.
3. **No regression elsewhere.**
   - **Every use of `home`:**
     - `new` stores `current_dir()` or its error kind.
     - `named`'s guard refuses a relative argument once `moved` is true and `home` is `Err`.
     - `named`'s level path is `home.join(label)` when `home` is `Ok`. When it is `Err`, it is the bare label, and that case is reachable only before any move. That path is used only by `return_to_top`'s fallback, which is followed by the identity check, so a wrong fallback is reported `changed during the scan` and never read.
     - `go_home` changes to `home`, and a failure makes `home` `Err` for the rest of the run.
   - **Where a relative named argument can still be resolved from somewhere other than the starting directory:** only through punch item 1, a `set_current_dir(home)` that succeeds into a different directory. I found no other way.
   - **Before any move:** no record changes. `moved` is false, so the guard is skipped, and a relative name resolves against the process working directory, as on `origin/main`. `go_home` still runs before the first argument, as at `c2a5f93`. If that call fails, the stored error is only read after a move. If it succeeds into a swapped path, that is item 1's window, which is microseconds wide before the first argument.
   - **Mutants.** Each ran in its own copy with a cold `CARGO_TARGET_DIR`, three at a time. For every mutant, `strings` on the `cli` test binary shows `CARGO_BIN_EXE` pointing at that mutant's own `t-<m>/debug/exif-audit`. There are 39 bin tests and 35 CLI tests.

     | Mutant | Bin tests red | CLI tests red |
     |---|---|---|
     | 1: entry check dropped | AC2a (1) | 0 (the racer misses it by chance, as before) |
     | 2: return check dropped | `a_level_swapped_and_its_child_moved…` (1) | 0 |
     | 3: open by full path | AC2b-still-read, AC2c, AC2d, deep path (4) | the racer (903 failed file entries) |
     | 6: file identity check dropped | AC3b (1) | 0 |
     | 9a: `Drop` does not restore | AC7 (1) | 0 |
     | 9b: `go_home` after `args.next()` | AC7 (1) | 0 |
     | Return: no check after `..` | `a_level_swapped_and_its_child_moved…` (1) | 0 |
     | Return: no check after the fallback | the same (1) | 0 |
     | Return: both checks skipped | the same (1) | 0 |
     | HANDOFF-123 item 3: an unknown `home` becomes `Ok(".")` | `…_starting_directory_is_gone` (1) | 0 |
     | This round, a: `go_home`'s failure ignored | `…_goes_during_it` (1) | 0 |
     | This round, b: the stored kind replaced with `NotFound` | `…_cannot_be_searched` (1) | 0 |

     All are caught. The HANDOFF-123 mutant is planted at `new` only, as HANDOFF-123 defined it, so only `_is_gone` catches it. The builder's 3-test count was for a wider plant that removed the guard.
4. **AC1 and the race.**
   - **AC1:** I ran `exif-audit {--json, --csv, text} fuzz/seeds tests` in the worktree with the `origin/main` and branch release binaries. All three outputs are identical under `cmp`: JSON 4,610,199 bytes, CSV 1,478,068 and text 2,221,902. Every run exits 3.
   - **The racer test, 5 runs** with `DIAMOND_EXIF_REQUIRE_CLI_FS=1`: all passed. Each run had 0 outside files and 0 failed file entries. Runs with a failed entry: 120, 111, 125, 126 and 114 of 200. Times: 2.56, 2.77, 2.80, 2.58 and 2.63 s.
5. **The README sentence is accurate.** It says a symlink swapped in for a directory or a file "is either reported `failed` (with `changed during the scan` or `symlink not followed`) or has no effect … Either way no file outside the tree is read".
   - AC2a: `changed during the scan`.
   - AC2b: no effect when `..` is the checked level, and `changed during the scan` when the child was moved too.
   - AC2c and AC2d: no effect.
   - AC3a: `symlink not followed`.
   - AC3b and AC3c are a regular file and a FIFO, not symlinks, so the sentence does not cover them, and it does not contradict them.
   - Wording note, not an item: under a live race the failed detail can also be `not found`, or rarely `i/o error` (HANDOFF-124's racer figures). So the parenthesis gives examples, not a complete list.
6. **The red commit `700be75` meets `test-before-implementation`.** It adds 96 lines inside `mod tests` of `walk.rs` and nothing else: there is one hunk, at `mod tests`, with no `-` lines. At red, 2 of 39 bin tests fail, each for its stated reason (quoted in items 1 and 2). Green `9f1d775` changes `walk.rs` outside the tests, and the README.
7. **Scope.**
   - `git diff --stat origin/main 5fde21a -- src ':!src/bin/exif-audit' tests/golden fuzz Cargo.toml Cargo.lock` is empty.
   - This round touches only `src/bin/exif-audit/walk.rs` and `README.md`, plus the handoffs and the spec.
   - No added line in `src` or `tests` contains `unsafe`. `#![forbid(unsafe_code)]` is in `lib.rs` and `main.rs`.
   - `fuzz/Cargo.lock` is unchanged.
8. **Gates**, run in this worktree at `5fde21a` on 1.90.0. All exit 0:
   - `just lint`, `lint-fuzz`, `lint-no-allow`, `forbid-unsafe`, `deny` and `deny-fuzz`.
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`: 51 binaries, **1,772 passed, 0 failed, 26 ignored**, and 0 `SKIP` lines.
   - `just doc`, and `just validate` (48 artifacts).
   - `just cost-audit`, and `cargo fmt --all -- --check`.
   - `just decisions-audit --changed`: advisory only. It flags DEC-001/002/003/007/011/020/024 by path, and none is contradicted.
   - Latest stable: `rustc 1.100.1 (20ddd0171 2026-11-25)`, and `cargo clippy --all-targets -- -D warnings` passes.
   - **PR #89's CI.**
     - At the tip `5fde21a`, run 47414037549: 27 of 28 checks pass. The Linux `test (with pinned ExifTool, oracle REQUIRED)` job was still pending when I last read it, at 15:15 EST.
     - `git diff a26aad3 5fde21a -- src tests Cargo.* fuzz README.md CHANGELOG.md` is empty, so the tip only adds docs to `a26aad3`.
     - CI at `a26aad3`, run 47411760420, passed in full, including the Linux test job.

### Notes (not punch items)

- The README's parenthesis lists example details, not a complete list (item 5).
- Mutant 1's AC5 guard still holds only by chance. Mutant 2, the three return mutants and each of this round's two mutants rest on a single unit test.
- The module docs (`walk.rs` lines 34 to 36) and the CHANGELOG still describe only a start directory "removed before the run". Since this round, a start directory that is removed or unsearchable, or that cannot be returned to, all give the error of that failure. The doc comments on `home` and `go_home` were updated; these two places were not.

### Cost self-report

- **Tokens (total):** 177,920, recorded by the orchestrator from the harness task-notification (`subagent_tokens`; 61 tool uses).
- **Estimated USD:** null
- **Duration (minutes):** 17, from the harness `duration_ms` 1,039,621. The verifier had estimated 20.
- **Source of the number:** the harness task-notification, recorded by the orchestrator (basis `agent-result`).

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. `just handback-sync` was not run: the orchestrator records the cost.
- **Follow-up work identified:**
  - Punch items 1 and 2. Item 1 is a small identity check in `new` and `go_home`. Item 2 needs a decision: re-enter a long path in pieces, record the limit, or both.
  - The module doc and CHANGELOG wording (notes).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. Item 1 says "an `origin/main` binary" for the comparison, but the useful control was `c2a5f93`, which shows the window being hit. `origin/main` never reads `big/x.jpg`.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The rule for the starting directory itself. DEC-011 checks every walked directory by identity, but says nothing about the directory the walker returns to by path. Both findings come from that gap.
3. **If you did this task again, what would you do differently?**
   — I would list every way `set_current_dir(home)` can succeed into the wrong place or fail on a tree that is not changing (swapped, renamed, ancestor without search permission, path too long), and test each case against `origin/main` first.
