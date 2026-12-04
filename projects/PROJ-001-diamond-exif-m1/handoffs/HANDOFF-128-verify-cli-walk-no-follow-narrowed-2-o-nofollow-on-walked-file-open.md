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
  id: HANDOFF-128
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-04
  status: completed                  # pending | accepted | completed | rejected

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
  tokens_total: 153779             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 18
  branch: claude/spec-047-verify4
  pr: 89
  completed_at: 2026-12-04         # YYYY-MM-DD
  notes: "PUNCH LIST at 83cd7c9, 1 L: before any walk, go_home still re-enters the start by path and named ignores the mismatch (outside x.jpg read 100/100; origin/main not found). tokens_total 153,779 recorded by the orchestrator from the harness task-notification <usage> subagent_tokens (61 tool uses); duration_minutes 18 is the harness duration_ms 1,059,208 / 60,000, rounded; the verifier had estimated 20."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-04
---

# HANDOFF-128: SPEC-047 final re-verify, scoped to the HANDOFF-127 round

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-047 to an independent `claude-opus-5-5` verifier for a final, **scoped** re-verify of PR #89 (`feat/spec-047-cli-walk-no-follow`).

HANDOFF-126 returned 2 L items. jysf chose:
- **Item 1: fix it.** Check the starting directory's identity when the walker goes back to it.
- **Item 2: record it as a limit.** The orchestrator wrote it into DEC-011's 2026-12-04 amendment, item 4, last bullet, in `c2fcc9f`.

One `claude-sonnet-5-5` run built item 1 from HANDOFF-127:
- red `ad3caec`;
- green `c4d17de`;
- handback `25ebb33`.

**Scope.** jysf asked that this be the last round. Judge only:
- this round's diff: `git diff 5fde21a origin/feat/spec-047-cli-walk-no-follow -- src tests CHANGELOG.md README.md decisions`;
- whether it regresses anything the earlier verifies (HANDOFF-122, 124, 126) confirmed.

A new finding about the starting directory, or any other edge outside this round's change, goes under **Notes for a follow-up**, not into the punch list. The exception is an outside file read, a panic or a hang: those always go in the punch list.

**What the builder reported** (claims to check):
- **The fix.** `Walker::new` records the starting directory's path and the identity of `.` (`Home`, `starting_directory()`). `go_home` calls `set_current_dir(path)`, then `fs::metadata(".")`.
  - A mismatch gives `Gone::Changed`, so a later relative named path is `failed` with `changed during the scan`.
  - An error from either call gives `Gone::Error(kind)`.
  - Where `identity` is `None`, nothing changes.
- **The test.** `a_relative_name_after_a_walk_is_changed_when_the_starting_directory_is_swapped` is red at `ad3caec`, where it read `outside/x.jpg`, and green after.
- **The mutants.** The dropped check and the walked-top identity each turn exactly the new test red. The `/` identity turns 6 red.
- **AC1.** The `cmp` is identical.
- **The racer.** 3 of 3 runs pass.
- **Gates.** All pass, 1,773 tests.
- **Docs.** The `walk.rs` module docs and the CHANGELOG now describe the check and the two DEC-011 limits.

## Read first

- `AGENTS.md` §15, "During verify".
- `guidance/toolchain-brief.md`.
- DEC-011's 2026-12-04 amendment, especially item 4's last bullet.
- HANDOFF-126's `## Handback`. Its reproductions are under `/private/tmp/claude-501/spec047-verify3/`, if still present.
- HANDOFF-127, the brief and its handback.

## What to establish (evidence for each, not opinion)

1. **HANDOFF-126 item 1 is fixed.**
   - Repeat the verifier's reproduction, 100 runs each with the branch binary and the `5fde21a` binary. Start in `home`, run `--csv <abs>/big x.jpg`, and during the run rename `home` and put `home -> outside` in its place.
   - The branch must never read `outside/x.jpg`. Report its records.
   - Check that the new test drives the real `go_home` path.
2. **The code.**
   - Read `Home`, `Gone`, `starting_directory()`, `go_home`, `named` and `Drop`. Name any path where a relative named argument is resolved without the identity having matched, on a target where `identity` is `Some`.
   - Nothing changes before the first change of directory.
   - The non-unix behaviour is as the amendment says.
3. **The DEC-011 limit is accurate.**
   - Item 4's last bullet describes what the code does.
   - Its two named setups really give the records it states: an ancestor at mode 000 gives `permission denied`; a start path over 1,024 bytes on macOS gives `i/o error`.
   - The CHANGELOG and the `walk.rs` docs agree with it.
4. **No regression.**
   - Repeat AC1's `cmp` against an `origin/main` binary.
   - Run the racer test 3 times.
   - In scratch copies with their own `CARGO_TARGET_DIR`, re-plant this round's dropped-check mutant and two earlier ones: HANDOFF-125's "`go_home` failure ignored", and the return-check mutant. Check that the CLI tests run the mutated binary.
5. **Red commit `ad3caec`** meets `test-before-implementation`.
6. **Scope.** The library, `tests/golden/`, `fuzz/` and the Cargo files are unchanged. There is no `unsafe`.
7. **Gates on 1.90.0, plus clippy on latest stable** (report `rustup run stable rustc --version`):
   - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`, with no skips; give the count;
   - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`, `just decisions-audit --changed`;
   - PR #89's CI state at the tip, including the Linux test job.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, **never pass `-m`**.
- Scratch copies go under `/private/tmp/claude-501/spec047-verify4/`, each with its own `CARGO_TARGET_DIR`.

## Housekeeping

- Work on your own branch, `claude/spec-047-verify4`, from the PR tip. Commit only the handback, plus anything `just handback-sync SPEC-047` needs. Push it and say so. Do not push to the feature branch.
- Write under the `## Handback` heading that follows Return Criteria. Do not edit the brief above it.
- Use `basis: agent-result`.
- Leave `fuzz/Cargo.lock` unmodified by your runs. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background, and wait for it before you report. Leave no background processes.
- At the end, switch the worktree back to `feat/spec-047-cli-walk-no-follow` with a clean `git status`.

## Expected Deliverables

Exactly ONE verdict, written into `## Handback` with evidence per item above:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix, and only in-scope ones;
- ❌ REJECTED.

Then a separate **Notes for a follow-up** list for out-of-scope findings.

Leave `tokens_total` null, with a note that the orchestrator records the harness figure.

## Out of Scope

- Changing the build: you report, you do not fix.
- The limits DEC-011 accepts: named-path following, device and inode reuse, non-unix targets, and the starting directory re-entered by path.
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

- **Branch / PR:** verdict on PR #89 (`feat/spec-047-cli-walk-no-follow`, tip `83cd7c9`); this handback is on `claude/spec-047-verify4`.
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** No. HANDOFF-126 item 1 is fixed as briefed, and nothing the earlier verifies confirmed has regressed. One in-scope outside file read remains: the same re-entry by path, before any walk, where the new identity check is computed but not used (punch item 1).
- **For `verify`:** ⚠ **PUNCH LIST** at `83cd7c9`: 1 item (L). It is an outside file read, so the scope rule puts it here.

Reproductions, scripts and logs are under `/private/tmp/claude-501/spec047-verify4/`. Binaries: release builds of the tip (`t-branch`), `5fde21a` (`t-prev`) and `origin/main` `1db2414` (`t-main`), each with its own `CARGO_TARGET_DIR`.

#### Punch list

1. **L: before the first change of directory, the walker still re-enters the starting directory by path, and a relative named argument is then read from wherever that path leads.**
   - **Cause.** `Iterator::next` calls `go_home` before every command-line argument, including when no walk has happened yet. `go_home` calls `set_current_dir(&home.path)`, so the process leaves its starting directory even when `moved` is false. If the path now leads elsewhere, the new check sets `home = Err(Gone::Changed)`. But `named` uses `home` only `if self.moved && label.is_relative()`. With `moved` false, the error is ignored and `fs::metadata(&label)` / `open_named` resolve the name in the other directory.
   - **Evidence** (`i2/bigfirst2.py`, 100 runs per binary). Start in `home`, which holds `big.jpg` (a 400 MiB file, hard-linked) and no `x.jpg`. Run `exif-audit --csv --max-size 1G big.jpg x.jpg`. 50 ms in, while `big.jpg` is being read, rename `home` to `home.old` and put a symlink `home -> outside` in its place. `outside` holds a JPEG `x.jpg`.
     - `origin/main`: `x.jpg,failed,…,not found`, exit 3, 100 of 100.
     - `5fde21a`: `x.jpg,issues,jpeg`, exit 0, 100 of 100.
     - Tip `83cd7c9`: `x.jpg,issues,jpeg`, exit 0, 100 of 100. That is `outside/x.jpg`, read under the label `x.jpg`, with no failed entry and exit 0.
   - The same happens without a large file. With 3,000 or 10,000 small relative file arguments and the swap timed into the run (`i2/premove.py`), the tip read `outside/x.jpg` in 6 of 100 and 2 of 50 runs, and `origin/main` and `5fde21a` in none. Most swaps there land while arguments are being parsed, before `Walker::new` records the start, which is why the rate is low.
   - **Not new in this round**: `5fde21a` does the same, so it entered with SPEC-047's working-directory walker. It is a regression against `origin/main`, which never changes directory. This round's check does detect it (`home` becomes `Err(Changed)`); only the `moved` guard throws the result away. DEC-011's named-path limit does not cover it: the argument `x.jpg` is not changed, the starting directory is. The amendment's own text says a named path "is resolved from the directory the run started in", which this breaks. Same attacker as HANDOFF-126 item 1 (write access to the start directory's parent during the run), so L.
   - **Suggested fix:** make `go_home` a no-op on the working directory while `moved` is false (the process has never left the start, so there is nothing to give back), and keep setting `cwd = Cwd::Elsewhere`. Test, no timing needed: `Walker::new(&[<abs file>, "x.jpg"])`, call `next()` once, swap the start directory for a symlink to a directory holding `x.jpg`, call `next()` again. Assert `x.jpg` is not the other directory's file (with the fix it resolves in the renamed original, so `not found` there, as on `origin/main`).

#### Evidence per brief item

1. **HANDOFF-126 item 1 is fixed.** `i1/swap.py`, HANDOFF-126's reproduction on its `big` tree (5,628 entries, copied from `spec047-verify3/i1/big`): start in an empty `home`, run `--csv <abs>/big x.jpg`, and 5 to 62 ms in rename `home` and put `home -> outside` in its place. 100 runs per binary.
   - `5fde21a`: `x.jpg,issues,jpeg` 99 of 100 (`outside/x.jpg`), `not found` 1.
   - Tip: `x.jpg,failed,…,changed during the scan` 99 of 100, `not found` 1. Never `outside/x.jpg`. All exit 3 (the tree has failed entries on both). The one `not found` per binary is a swap that landed before the start was recorded.
   - **The new test drives the real `go_home`.** It iterates the `Walker` itself: after `big` is exhausted, `next()` calls `go_home` and then `named("x.jpg")`; the `BeforeList` hook swaps the start while inside `big`, after the move and before the return. At red `ad3caec` it fails with `left: [… big/x.jpg File([120]), ("x.jpg", File([111, 117, 116, 115, 105, 100, 101]))]`, that is `b"outside"`: it read the other directory's file. CI's Linux test job at the tip ran it: `…_starting_directory_is_swapped ... ok`.
2. **The code.** Read `Home`, `Gone`, `starting_directory()`, `go_home`, `named`, `Drop` and `next`.
   - After a walk (`moved` true): a relative named argument is resolved only when `home` is `Ok`, and `home` stays `Ok` only if the last `go_home` changed to the path and `.` matched the recorded identity. I found no path around that.
   - **Before the first change of directory: not unchanged.** `go_home` runs before every argument and changes to `home.path` even when `moved` is false; a mismatch is recorded but not acted on. That is punch item 1. On a tree that does not change, records are unchanged (AC1 below).
   - `named`'s level path is `home.path.join(label)` when `Ok`, the bare label when `Err`; as HANDOFF-126 found, it feeds only `return_to_top`'s fallback, which is identity-checked.
   - **Non-unix:** `identity` is `None`, so `differs` is false and `go_home` behaves as at `5fde21a`: re-entry by path, unchecked. That matches the amendment's "directory-relative but unchecked".
3. **The DEC-011 limit is accurate** for what happens after a walk.
   - Item 4's last bullet describes `go_home` and `named` for the after-a-walk case. It is silent on the before-a-walk re-entry of punch item 1.
   - **Ancestor at mode 000** (`i3/`): in `anc/home` with `anc` at 000, `--csv <abs>/clean x.jpg` (a one-file tree). `origin/main`: `x.jpg,issues,jpeg`, exit 0. Tip: `x.jpg,failed,…,permission denied`, exit 3.
   - **Start path over 1,024 bytes** (`i3/long.py`, 1,254 bytes): `origin/main`: `x.jpg,issues,jpeg`, exit 0. Tip: `x.jpg,failed,…,i/o error`, exit 3.
   - The CHANGELOG entry and the `walk.rs` module docs say the same: `changed during the scan` on a mismatch, the error of the failed return otherwise, absolute paths unaffected, and these two setups.
4. **No regression.**
   - **AC1:** `exif-audit {--json, --csv, text} fuzz/seeds tests` with the `origin/main` and tip release binaries: identical under `cmp` (JSON 4,610,199 bytes, CSV 1,478,068, text 2,221,902). Every run exits 3.
   - **Racer test**, 3 runs with `DIAMOND_EXIF_REQUIRE_CLI_FS=1`: all pass. 200 runs each; 0 with an outside file and 0 failed file entries; 121, 105 and 116 runs with a failed entry; 2.96, 3.48 and 3.16 s.
   - **Mutants**, each in its own copy with its own `CARGO_TARGET_DIR`; `strings` on each `cli` test binary shows `CARGO_BIN_EXE` at that mutant's `t-<m>/debug/exif-audit`. 40 bin tests, 35 CLI tests.

     | Mutant | Bin tests red | CLI tests red |
     |---|---|---|
     | This round: the `differs` arm in `go_home` dropped | `…_changed_when_the_starting_directory_is_swapped` (1) | 0 |
     | HANDOFF-125: `go_home`'s failure ignored (`Err(_) => {}`) | `…_not_found_when_the_starting_directory_goes_during_it` (1) | 0 |
     | Return check dropped (both `return_to_top` checks) | `a_level_swapped_and_its_child_moved_is_reported_changed_and_not_read` (1) | 0 |

     All caught, each by one unit test, as before.
5. **Red commit `ad3caec` meets `test-before-implementation`.** One hunk, `@@ -1109,4 +1109,68 @@ mod tests`, 64 added lines and no removed ones, in `walk.rs` only. At red 39 of 40 bin tests pass and the new one fails for the stated reason (item 1). Green `c4d17de` changes `walk.rs` outside the tests and the CHANGELOG.
6. **Scope.** `git diff origin/main..83cd7c9` touches nothing in the library (`src/` outside `src/bin/`), `tests/golden/`, `fuzz/` or the Cargo files. This round's diff is `walk.rs`, `CHANGELOG.md` and DEC-011. No `unsafe` in `src/bin/exif-audit/`. `fuzz/Cargo.lock` is unmodified by my runs.
7. **Gates** on 1.90.0, all exit 0: `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`, `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`, `just decisions-audit --changed` (advisory). `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`: **1,773 passed, 0 failed**, no SKIP lines; the 26 ignored are the by-design helper children (such as `tools::tests::env_limit_child`, "run by …"). `cargo clippy --all-targets -- -D warnings` on stable `rustc 1.100.1 (20ddd0171 2026-11-25)`: clean. **PR #89 CI at `83cd7c9`:** all 28 checks pass, including `rust / test (with pinned ExifTool, oracle REQUIRED)` (Linux, 12m25s), which ran the new test and the racer.

#### Notes for a follow-up

- Each of the three mutants above is caught by one unit test and by no CLI test. The CLI racer does not exercise the starting directory.
- I did not re-plant the builder's walked-top identity and `/` identity mutants; the brief did not ask for them.

### Cost self-report

- **Tokens (total):** 153,779, recorded by the orchestrator from the harness task-notification (`subagent_tokens`; 61 tool uses).
- **Estimated USD:** null
- **Duration (minutes):** 18, from the harness `duration_ms` 1,059,208. The verifier had estimated 20.
- **Source of the number:** the harness task-notification, recorded by the orchestrator (basis `agent-result`).

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. `just handback-sync` was not run: the orchestrator records the cost.
- **Follow-up work identified:**
  - Punch item 1: skip the path re-entry in `go_home` until the walker has moved, plus one deterministic unit test.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the brief. My first CLI reproduction of item 1 hit rarely because most swaps landed during argument parsing, before the start is recorded; a slow first file argument made it deterministic.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-011 item 4 could state when the walker changes back to the starting directory (only after it has moved), not only what it does after a walk.

3. **If you did this task again, what would you do differently?**
   — Start from the call sites of `go_home`, not from `named`: the gap was in when the return runs, not in how its result is checked.
