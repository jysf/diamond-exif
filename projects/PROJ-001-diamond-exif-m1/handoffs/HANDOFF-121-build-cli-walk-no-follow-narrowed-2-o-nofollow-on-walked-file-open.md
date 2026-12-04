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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 330
  branch: feat/spec-047-cli-walk-no-follow
  pr: 89
  completed_at: 2026-12-04
  notes: "tokens_total is null: this implementer session exposes no token count; the orchestrator records the harness figure. Duration is an estimate (wall clock, including about 60 minutes of waiting for the full test suite and mutant runs)."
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

### Execution notes

- **Branch / PR:** `feat/spec-047-cli-walk-no-follow`, PR #89: https://github.com/jysf/diamond-exif/pull/89 (not merged).
- **Commits:** red `d96c3f2`, green `6c28096`, handback commit: the tip of the branch (its SHA is in the final report; a file cannot name its own commit).
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** Yes, with three things to know. (1) `relative_named_paths_resolve_from_the_starting_directory_after_a_walk` passes at red (it guards a regression only the new design can have; see below). (2) Mutant 1 is caught by AC2a but not by the racer (AC5). (3) The Linux `O_NOFOLLOW` value (`0o400000`) was checked only by the unit test's `cfg`, never run: this host is macOS; CI on Linux x86-64 is the check.
- **Spec cycle:** `just advance-cycle SPEC-047 verify` run (front-matter only).

### What was built

- `read.rs`: `O_NOFOLLOW` per target beside `O_NONBLOCK` (0x100 macOS and BSDs; 0o400000 Linux x86, x86-64, RISC-V 64; 0o100000 Linux ARM, AArch64; 0 elsewhere); `CHANGED`; `CLOSED_LIST` of 9; `open_entry`, `open_named`, `read_open(file, max_size)` (the sniff-first and size-cap code and comments unchanged, applied to the handle; its own regular-file re-check stays).
- `walk.rs`: the directory-relative walker as in the spec, plus the `#[cfg(test)]` hook (`Point::{BeforeEnter, BeforeReturn, BeforeList, BeforeOpen}`, `Hook` type alias). Identity is `Option<(u64, u64)>` (`cfg(unix)` only), compared with `differs` (unequal only when both are `Some`). `Item::File(File)`; `Candidate` and `Item` lose `Clone`/`PartialEq`/`Eq`. `Drop` restores the working directory.
- `main.rs`: `Item::File(file) => read::read_open(file, opts.max_size)`.
- README privacy paragraph, CHANGELOG (Fixed with the 763/3,000 and 178/3,000 figures, Changed with the new text), question `cli-symlink-swap-window` set to `answered`.
- **`--help` and the README's copy of it are unchanged.** The help says "a symlink found in a walk is reported, not followed", which stays true; it does not list the failure texts; `tests/golden/usage.txt` pins it and the spec says `tests/golden/` is not modified. So the "about line 97" sentence (the help copy) was left alone and the README change is in the privacy paragraph only.
- **grep for relative paths while a walk is live:** `grep -rn "current_dir\|Walker::new\|read_file\|Item::File" src/bin tests/*.rs` finds: `main.rs` (the one `Walker::new` loop and `Item::File(file) => read_open(file, ...)`), `walk.rs` (the walker and its tests), `read.rs` (tests only). `main.rs` opens nothing else, `args.rs` and `exit.rs` do no I/O, and the only `std::fs` code is `walk.rs` and `read.rs`. `tests/cli.rs` runs the binary as a child process (`current_dir` there is `Command::current_dir`).
- **CWD-lock grep:** every in-process test that constructs a `Walker` holds `cwd_lock()` (one `static CWD: Mutex<()>` in `read::tests`, recovering from poisoning): `grep -n "cwd_lock\|Walker::new" src/bin/exif-audit/walk.rs` shows `cwd_lock()` in the two old tests (`order_is_sorted...`, `depth_limit...`), the five hook tests through `drive`/`file_swap`, and the AC7 test; `Walker::new` appears in `labels`, `drive`, and the AC7 test, all under a lock held by the caller. No bin test outside `walk.rs` uses the working directory (the `read.rs` tests use absolute temp paths).

### Failing Tests: red and green

Red = `d96c3f2`, green = tip. Assertion at red, then green.

| Test | Red (failing assertion at `d96c3f2`) | Green |
|---|---|---|
| `a_found_directory_swapped_before_entry_is_reported_changed` (AC2a) | `no outside file may be read`: got `in.jpg` and `only-outside.jpg` read as `File(OUT)`, wanted `[root/sub Failed(changed during the scan)]` | pass |
| `a_level_swapped_while_in_a_child_is_reported_changed_and_not_read` (AC2b) | got `deep/x` then `root/sub/zz` read; wanted `root/sub` `changed during the scan` (the old walk has no return step) | pass |
| `an_ancestor_swapped_before_a_file_open_reads_the_checked_directory` (AC2c) | got `File(OUT)` (the outside file) for `root/a/b/f.jpg`; wanted `File(IN)` then `root/a` changed | pass |
| `a_directory_swapped_before_listing_lists_the_checked_directory` (AC2d) | `only-outside.jpg` appeared as a label | pass |
| `a_file_swapped_for_a_symlink_before_open_is_symlink_not_followed` (AC3a) | got `File(OUT)`; wanted `Failed(symlink not followed)` | pass |
| `a_file_replaced_before_open_is_reported_changed` (AC3b) | got `File(OTHER)`; wanted `Failed(changed during the scan)` | pass |
| `a_file_swapped_for_a_fifo_before_open_is_not_a_regular_file` (AC3c) | got `File([])` (FIFO handed over); wanted `Failed(not a regular file)`; no hang | pass |
| `the_working_directory_is_restored_after_a_full_and_a_partial_walk` (AC7) | mid-walk: `the walker works inside the directory it lists`: cwd was the starting directory, wanted `root/sub` | pass |
| `open_entry_refuses_a_symlink_and_opens_a_file` (AC4) | `O_NOFOLLOW must refuse a symlink to a regular file` (stub flag is 0) | pass |
| `o_nofollow_is_0x100_on_macos_and_the_bsds` (AC4, platform pin) | `left: 0, right: 256` | pass |
| `failure_texts_are_the_closed_list_...` (closed list, 9 texts) | list of 8 vs 9 (`changed during the scan` missing) | pass |
| `a_directory_swapped_for_a_symlink_during_the_scan_never_reads_outside_the_tree` (AC5) | at the red commit (single toggled directory, 30 files): 52 of 200 runs read an outside file. The racer was strengthened in the green commit (16 toggled directories, 12 files each, plus a "no file entry below a toggled directory may fail" invariant); that final test against origin/main's walk (scratch copy of `1db2414`): 55 of 200 runs with an outside file, 10,993 failed file entries | pass: 12 repeats, 0 of 200 runs with an outside file, 0 failed file entries, 2.8 to 3.2 s each, 104 to 126 runs with a failed entry (the toggled directory's own entry: `changed during the scan`, `symlink not followed` or `not found`) |
| `relative_named_paths_resolve_from_the_starting_directory_after_a_walk` (AC6) | **passes at red**: the old walk never changes directory, so it cannot get this wrong. It guards mutant 8 (below: red under that mutant) | pass |

Platform-named pins: `o_nofollow_is_0x100_on_macos_and_the_bsds`, `o_nofollow_is_0o400000_on_linux_x86_and_riscv64`, `o_nofollow_is_0o100000_on_linux_arm_and_aarch64` (each `cfg`'d to its target) and the binding-named `open_entry_refuses_a_symlink_and_opens_a_file` (cfg'd to every target with a non-zero constant, so it runs on macOS here and on Linux x86-64 in CI).

### Output on an unchanging tree

- `origin/main` (`1db2414`, built in `/private/tmp/claude-501/spec047-build/base`, own `CARGO_TARGET_DIR`, release) against this branch's release binary, from the repository root: `exif-audit --json fuzz/seeds tests`: **`cmp` identical**, 4,610,199 bytes each, 5,602 files, exit 3 for both. Also identical for default text and `--csv` over `fuzz/seeds/audit tests/golden`.

### The racer test's figures

- `tests/cli.rs` `a_directory_swapped_for_a_symlink_during_the_scan_never_reads_outside_the_tree`, debug binary, 200 runs: **0 runs with an outside file**, 0 failed file entries; runs with a `failed` entry 104 to 126 over 12 repeats (all on the toggled directories' own entries); 2.8 to 3.2 s. At origin/main's walk: 55 of 200 runs with an outside file.
- It also asserts no failed entry below a toggled directory (three or more path components). That second invariant is what catches mutant 3 (file opened by path): a path-opened outside file fails the file identity check, so no JPEG is ever read, and the first assertion alone cannot see it.

### The 10 mutant plants (scratch copy `/private/tmp/claude-501/spec047-build/mut`, own `CARGO_TARGET_DIR`; plants applied to the non-test part of `walk.rs` / `read.rs`; each run is `cargo test --bin exif-audit` then `cargo test --test cli`)

| # | Plant | Failing tests |
|---|---|---|
| 1 | no identity check after entering a found directory (`if false && differs(expect, here)`) | bin: `a_found_directory_swapped_before_entry_is_reported_changed` (1 failed of 34). cli: **no failure** (racer 0 outside files in 200 runs) |
| 2 | no identity check when returning to a level | bin: `a_level_swapped_while_in_a_child_is_reported_changed_and_not_read`, `an_ancestor_swapped_before_a_file_open_reads_the_checked_directory` (2). cli: none (not required) |
| 3 | files opened by the walker's absolute path, not the relative name | bin: `a_directory_swapped_before_listing_lists_the_checked_directory`, `an_ancestor_swapped_before_a_file_open_reads_the_checked_directory` (2). cli: the racer test (11,751 failed file entries, 0 outside files) |
| 4 | listing by path, not `.` | bin: `a_directory_swapped_before_listing_lists_the_checked_directory` (1) |
| 5 | `O_NOFOLLOW` is 0 on macOS | bin: `o_nofollow_is_0x100_on_macos_and_the_bsds`, `open_entry_refuses_a_symlink_and_opens_a_file`, `a_file_swapped_for_a_symlink_before_open_is_symlink_not_followed` (3; the last reports `changed during the scan`) |
| 6 | file identity check dropped | bin: `a_file_replaced_before_open_is_reported_changed` (1) |
| 7 | handle's regular-file check dropped in the walker | bin: `a_file_swapped_for_a_fifo_before_open_is_not_a_regular_file` (1; the FIFO then reports `changed during the scan`) |
| 8 | working directory not restored before a named argument (and not at the end) | bin: `the_working_directory_is_restored_after_a_full_and_a_partial_walk` (1). cli: `relative_named_paths_resolve_from_the_starting_directory_after_a_walk`, `missing_path_is_failed_and_others_still_run`, `report_equals_the_library_render_in_every_format` (3 of 34) |
| 9a | not restored at the end of a walk (restored only before the next argument) | bin: the AC7 test (1) |
| 9b | `Drop` does not restore | bin: the AC7 test (1) |
| 10 | named paths not followed (`symlink_metadata` for a named path) | cli: `named_symlink_is_followed`, `symlink_loop_does_not_hang` (2 of 34); bin: none |

**Mutant 1 and the racer (a gap in AC5, not in the guard).** The spec lists "AC2a, AC5". AC2a catches it deterministically. The racer cannot: the window is from the walker's `symlink_metadata(sub)` to its `chdir(sub)`, about a microsecond, and the swap needs a rename and a symlink (tens of microseconds on APFS), with the name absent in between (the `chdir` then fails with not found, which is safe). Measured: the design racer (`race.py`, 1 toggled directory, release binary of mutant 1) found an outside file in **1 of 3,000 runs**; my Rust racer, 200 runs: 0 in each of 5 runs. Making the window larger needs either a hook (test-only) or an atomic directory/symlink exchange (not in std). I did not argue it equivalent: it is reachable (the 1 in 3,000), just not in 200 runs. The unit test is the guard. If verify wants AC5 to catch mutant 1, the options are a larger run count (tens of thousands: minutes) or accepting AC2a as the guard.

### Gate results (all at the green commit `6c28096`; the handback commit changes only spec/handoff files)

- `just lint` (fmt, fuzz/shared rustfmt, clippy `-D warnings` on 1.90.0): pass.
- `just lint-fuzz`: pass (clippy 0.1.100, `--locked`); `fuzz/Cargo.lock` untouched.
- `just lint-no-allow`: pass. `just forbid-unsafe`: pass.
- `just deny`, `just deny-fuzz`: `licenses ok` (the existing "unmatched license allowance" warning for Zlib is unchanged).
- `just doc` (`RUSTDOCFLAGS='-D warnings'`): pass.
- `just validate`: pass (48 artifacts, 217 parsed). `just cost-audit`: pass.
- `cargo fmt --all -- --check`: pass.
- clippy on latest stable: `rustup run stable cargo clippy --all-targets -- -D warnings`: pass, **clippy 0.1.100 (20ddd01716 2026-11-25)**. The handoff expected "1.100.1"; the installed stable reports 0.1.100.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`: exit 0; 51 test binaries (including doc tests), **1,766 passed, 0 failed, 26 ignored** (the ignored are the by-design `env_limit_child` re-entry tests and similar, as before); no skips (a skip with those variables set would fail). Bin: 34 tests (was 23 + 11 new). `tests/cli.rs`: 34 tests (2 new).
- PR CI state (PR #89, checked on the green commit after the push): fmt, clippy, fuzz-graph clippy, doc, lint red-proof, cost-capture audit and the release build and smoke run on macOS and Ubuntu passed; the 60 s fuzz smokes and the Linux test job were still running when this was written. The final report to the orchestrator states the state at hand-off.

### Cost self-report

- **Tokens (total):** null. This implementer session exposes no token count to me; the orchestrator records the harness figure.
- **Estimated USD:** null.
- **Duration (minutes):** about 330 (an estimate, wall clock; about an hour of it was waiting on the full suite and the mutant runs).
- **Source of the number:** none available (basis `agent-result` in the front-matter, with `tokens_total: null`).

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  1. `relative_named_paths_resolve_from_the_starting_directory_after_a_walk` is not red at the red commit (see the table); it is red under mutant 8.
  2. The AC7 test has an extra mid-walk assertion (the working directory is the listed directory after the first candidate) so it is red at the red commit; the spec's AC7 states only the restore.
  3. The racer test is stronger than the spec's sketch (16 toggled directories, 12 files each, second invariant on failed file entries) so that mutant 3 is caught; the red commit has the first, weaker racer (52 of 200 red), the green commit the final one (55 of 200 red at origin/main's walk).
  4. At red, `Item::File` already carries the handle (opened by label path), `main.rs` already calls `read_open`, and `read_file` is gone: the tests could not compile otherwise. The hook calls exist at the old walk's equivalent points.
  5. **Behaviour difference on an unchanging tree:** a directory with read but no search permission (mode 0444) is now one `failed` entry for the directory (`permission denied`), where it used to be one per entry (the walker cannot change into it). Checked with both binaries on a two-file directory: `t/d/a.txt` and `t/d/b.txt` before, `t/d` after. Exit code stays 3. Recorded in the CHANGELOG. No test (a root-run would bypass the permission).
  6. `--help` and the README's copy of it are unchanged (see above); the privacy paragraph carries the README change.
  7. `Walker` return to a level resolves the level's path again, so a tree whose path exceeds the platform path limit reports that level `i/o error` on return (noted in the `walk.rs` module docs). The old walk would have failed to list the same too-long path.
- **Follow-up work identified:**
  - Decide whether AC5 needs to catch mutant 1 (see the mutant section), or accept AC2a as its guard.
  - Verify should run the Linux x86-64 CI check for `O_NOFOLLOW = 0o400000` and the FIFO/no-hang tests on Linux; nothing here ran on Linux.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Two things. The mutant list says AC5 catches mutants 1 and 3, but with the file identity check in place a path-opened outside file is reported `changed`, never read as a JPEG, and the entry window of mutant 1 is too short for a std-only racer; I had to find that out by planting. Also "test names state the platform" collides with the binding name `open_entry_refuses_a_symlink_and_opens_a_file`; I kept the binding name and added platform-named constant pins.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That `tests/golden/usage.txt` pins `--help` and the README's copy of it, so "update `--help` if it states the symlink rule" and "not modified: `tests/golden/`" pull against each other when the rule is stated in the help. Also the read-without-search-permission difference above should be a line in DEC-011's amendment.

3. **If you did this task again, what would you do differently?**
   — Start the mutant runs early, in a scratch copy, while the long suite builds (I did later, and it found the racer gap that cost a rewrite of the test), and write the racer's second invariant (no failed entry below a toggled directory) from the start.
