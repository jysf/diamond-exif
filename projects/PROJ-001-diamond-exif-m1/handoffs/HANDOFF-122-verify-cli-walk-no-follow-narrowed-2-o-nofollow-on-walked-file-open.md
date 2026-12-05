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
  id: HANDOFF-122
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
  tokens_total: 198972             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 16
  branch: claude/spec-047-verify
  pr: 89
  completed_at: 2026-12-04         # YYYY-MM-DD
  notes: "tokens_total 198,972 recorded by the orchestrator from the harness task-notification <usage> subagent_tokens (65 tool uses). duration_minutes 16 is the harness duration_ms 972,856 / 60,000, rounded; the verifier had estimated 60. Verdict PUNCH LIST at 47a1e66: 1 M, 3 L."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-04
---

# HANDOFF-122: SPEC-047 verify, CLI walk closed against symlink swaps

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-047 to an independent `claude-opus-5-5` verifier for PR #89 (`feat/spec-047-cli-walk-no-follow`). One run of `claude-sonnet-5-5` built it from HANDOFF-121:
- red `d96c3f2`;
- green `6c28096`;
- handback `48e0316`;
- the orchestrator recorded the build cost in `edf7b3b`.

You did not write this change. Review it cold: `git diff origin/main origin/feat/spec-047-cli-walk-no-follow`.

**What the builder reported** (claims to check, not facts):
- **The walk** changes into each directory and checks the directory's `(dev, ino)` on entry and on every return, lists `.`, and opens walked files by name with `O_NOFOLLOW` plus an identity and regular-file check on the handle. A mismatch is `changed during the scan`. Named paths are still followed.
- **Racer test:** at `origin/main`'s walk 55 of 200 runs read an outside file; on the branch 0 of 200, about 3 s.
- **Still tree:** `exif-audit --json fuzz/seeds tests` byte-identical to `origin/main` (5,602 files), and text and `--csv` over two trees identical.
- **The 10 mutant plants** all caught, but mutant 1 (entry check dropped) only by the deterministic AC2a test: the racer does not catch it, because the window from `symlink_metadata` to the `chdir` is about a microsecond.
- **Gates** all pass; 1,766 tests; CI green on the green commit, including the Linux test job (the first run of the Linux `O_NOFOLLOW` value).
- **Deviations it named:**
  1. the AC6 test passes at red (the old walk never changes directory), and the AC7 test gained a mid-walk assertion to be red at red;
  2. a stronger racer than the spec sketched (16 toggled directories of 12 files, plus "no file below a toggled directory fails");
  3. at red, `Item::File` already carries the handle;
  4. **a directory with read but no search permission is now one failed entry for the directory (`permission denied`), where before it was one per entry**, noted in the CHANGELOG, no test;
  5. a level whose path exceeds the platform path limit reports `i/o error` on return, documented in `walk.rs`.

## Read first

- `AGENTS.md` §15 "During verify".
- `guidance/toolchain-brief.md`.
- SPEC-047 (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-047-*.md`): the ACs, Failing Tests, Notes and the fixed list "Mutant classes the guards must reject".
- `decisions/DEC-011-exif-audit-cli-contract.md`: the 2026-11-07 amendment and the 2026-12-04 amendment (accepted).
- HANDOFF-121 (the brief and its `## Handback`).

## What to establish (evidence for each, not opinion)

Judge against the spec's fixed mutant list and ACs. A fault outside them is a note unless it shows an outside file read, a wrong record, a wrong exit code, a panic or a hang.

1. **The race is closed.** Reread `src/bin/exif-audit/walk.rs` and `read.rs` for every place a path is used while the walk runs: each listing, open and `symlink_metadata` must be relative to a directory whose identity was checked after the change into it. Name any path use that is not. Run the racer test yourself on the branch and at `origin/main`'s walk (scratch copy), and, if `/private/tmp/claude-501/spec047-design/race.py` and its `race/` tree are still present, run it against a branch binary for the three cases (`dir`, `ancestor`, `file`) at 3,000 runs each: there must be no outside file in any run.
2. **Each AC**, AC1 to AC8, met or not, with evidence. For AC1, repeat the `cmp` against an `origin/main` binary yourself.
3. **The mutant list.** In scratch copies with their own `CARGO_TARGET_DIR`, re-plant all 10 classes yourself and say which test catches each, with counts. Then judge mutant 1: the spec lists AC2a and AC5 as its guards and only AC2a catches it. Is the deterministic test, with its hook at the real point in the code, enough? Is the hook placed so that a builder could not satisfy the test without the check (for example, does the hook run between the real `symlink_metadata` and the real `chdir`)? Recommend either accepting it with a spec note, or a change.
4. **The `O_NOFOLLOW` values** for every target arm, checked against a primary source you can read locally (the `libc` crate source under `~/.cargo/registry/src`, or system headers), not memory: macOS and the BSDs, Linux x86 / x86-64 / RISC-V 64, Linux ARM / AArch64. The `0` fallback must leave no reachable panic and must still be caught by the identity check.
5. **Deviation 4 (permission semantics).** Confirm the before and after with both binaries in a scratch tree (run as yourself, not root). Is this a behaviour change that AC1 forbids, a defensible consequence of the design, or a defect? Does the amendment, the README or `--help` need to say it? Same question, shorter, for deviation 5.
6. **The working directory.** It is restored after a full walk, a partial walk and on drop, and before each named argument; relative named paths after a walk resolve from the starting directory. Every in-process test that walks takes the `CWD` lock: show the grep. Nothing else in the binary uses a relative path during the walk: show the grep.
7. **Red commit.** `d96c3f2` meets `test-before-implementation`: the new tests are red for the stated reason (spot-check at least four, including the racer and AC2a). Judge deviation 1.
8. **Scope.** The library (`src/` outside `src/bin/exif-audit/`), `tests/golden/`, `fuzz/` and `Cargo.toml` dependencies are unchanged against `origin/main`; no `unsafe`; README, CHANGELOG and `guidance/questions.yaml` say what the spec asks.
9. **Gates on 1.90.0, plus clippy on latest stable** (`rustup run stable cargo clippy --all-targets -- -D warnings`; report `rustup run stable rustc --version`, expected 1.100.1):
   - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips), with the count;
   - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`, `just decisions-audit --changed`.

   Run the racer test 10 times in a row and report the times and any failure (flakiness). Report PR #89's CI state at the tip.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, **never pass `-m`**.
- Scratch copies under `/private/tmp/claude-501/spec047-verify/`, each with its own `CARGO_TARGET_DIR`.

## Housekeeping

- Work on your own branch, `claude/spec-047-verify`, from the PR tip. Commit only the handback (this file and anything `just handback-sync SPEC-047` needs), push it, and say so. Do not push to the feature branch.
- Write under the `## Handback` heading that follows Return Criteria. Do not edit the brief above it.
- Leave `fuzz/Cargo.lock` unmodified by your runs. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it before you report. Leave no background processes.

## Expected Deliverables

Exactly ONE verdict, written into `## Handback` with evidence per item above:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Leave `tokens_total` null with a note that the orchestrator records the harness figure.

## Out of Scope

- Changing the build (you report; you do not fix).
- Named-path following, device/inode reuse and non-unix targets: the amendment accepts these limits.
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

- **Branch / PR:** verdict on `claude/spec-047-verify` (from `47a1e66`), for PR #89 (https://github.com/jysf/diamond-exif/pull/89, not merged, nothing pushed to the feature branch).
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** No. AC2 to AC8 are met, and the `cmp` AC1 asks for is identical. But the Goal's and AC1's "on an unchanging tree, labels, order and output are unchanged" fails on a still tree whose paths come near the platform path limit: a missing record and exit 3 where `origin/main` gives exit 0 (item 1).
- **For `verify`:** ⚠ **PUNCH LIST** at `47a1e66`: 1 M, 3 L. The race fix is sound and the mutant guards hold.

Scratch work is in `/private/tmp/claude-501/spec047-verify/`: `main` and `branch` copies with release builds in `t-main` and `t-branch`; `red` at `d96c3f2`; `main-race` (origin/main plus the branch's `tests/cli.rs`); `mut/` with the mutant planter `plant.py`, the per-mutant logs and `t-m*` target directories. Every copy has its own `CARGO_TARGET_DIR`. Toolchain 1.90.0, macOS.

### Punch list

1. **M: returning to a level by its absolute path changes output on a still tree, including the exit code.** `return_to_top` runs `set_current_dir(top.dir)`, where `dir` is `home.join(label)`, so a level is reached again by a path of length `len(home) + len(label)`. The old walk used the label as written: relative to the starting directory for a relative argument.
   - **Evidence.** A still tree `/private/tmp/claude-501/spec047-verify/long2/t/d…(200)/×4/e…(190)/{s/x.jpg, z.jpg}`. The level's label is 996 bytes and its absolute path 1,041, above macOS `PATH_MAX` 1024.
     - `exif-audit --csv t` at origin/main: `…/s/x.jpg` ok, `…/z.jpg` ok, **exit 0**.
     - The same command on the branch: `…/s/x.jpg` ok, then the level `…eeee` `failed` `i/o error`, `z.jpg` never reported, **exit 3**.
   - **The builder's deviation 7 does not hold** ("the old walk would have failed to list the same too-long path"). For a relative argument the old walk never resolved the absolute path. A second tree (`long/`, label 1,207 bytes) also shows the branch reporting a level `failed` (label 1,006) after every name in it had been read.
   - **Why this is in scope.** It is outside the fixed mutant list, but it shows a wrong record and a wrong exit code on an unchanging tree. It also contradicts the amendment's item 1 ("every result on an unchanging tree [is] byte-identical to before").
   - **Suggested fix:** return with `set_current_dir("..")`, then the same identity check. `..` of a directory the walker entered and checked is its parent, which is the recorded level. If the child was moved meanwhile, `..` lands elsewhere and the check reports `changed during the scan`, just as now. That takes path length out of the walk entirely and removes deviation 7. Add a still-tree test where `len(home) + len(label)` exceeds `PATH_MAX` and the label does not (a unit test can make `home` long under the CWD lock). If the orchestrator keeps the absolute-path return instead, DEC-011's amendment item 4, the README and the CHANGELOG ("Output on a tree that does not change is unchanged") must name this limit.
2. **L: deviation 4 (read but no search permission) is a defensible consequence, but the decision text contradicts it.**
   - **Confirmed as myself (uid 501)** on `perm/t/{noexec (0644), noread (0311), ok}`:
     - origin/main: `t/noexec/a.jpg`, `t/noexec/b.jpg` and `t/noexec/c`, each `failed` `permission denied`;
     - branch: one entry, `t/noexec` `failed` `permission denied`;
     - both binaries: `t/noread` is one `permission denied` entry, and the exit code is 3.
   - **Judgement.** It is not a defect. The walker cannot change into a directory it may not search, the run is still incomplete (3), and the new output stops reporting names the scan could not read. It is a still-tree output change all the same.
     - The CHANGELOG records it, but in the same entry that says output on an unchanging tree is unchanged.
     - DEC-011's amendment item 1 says byte-identical, and nothing in the amendment names the exception.
   - **Fix.** Add a line to amendment item 4 (or item 1): "a directory that can be read but not searched is one `failed` entry, `permission denied`". Reword the CHANGELOG sentence to "unchanged, except …". Add a unit test that pins one entry, skipped loudly when run as root. README and `--help` need nothing: neither lists per-entry permission behaviour.
3. **L: if the starting directory cannot be read, the walker cannot give the working directory back.** `Walker::new` falls back to `home = "."` when `current_dir()` fails (for example, the directory was deleted), so `go_home` does nothing. A relative named argument after a walked directory is then resolved inside the walked tree.
   - **Evidence.** Start in a deleted directory, run `exif-audit --csv /abs/tree x.jpg`:
     - origin/main: `x.jpg failed not found`, exit 3;
     - branch: `x.jpg issues jpeg` (it read `/abs/tree/x.jpg` under the label `x.jpg`), **exit 0**.
   - This is a wrong record and a wrong exit code, in a pathological setting.
   - **Fix.** Make `home` an `Option<PathBuf>`. When it is `None`, report a relative named argument that follows a directory walk as `failed` (`i/o error`), or do not change directory at all.
4. **L: the AC3a unit test assumes a non-zero `O_NOFOLLOW`.** `a_file_swapped_for_a_symlink_before_open_is_symlink_not_followed` is `cfg(unix)`, but on a Unix target that falls back to `O_NOFOLLOW = 0`, the identity check reports `changed during the scan` instead. Mutant 5 shows this on macOS. Examples are Android, and Linux on mips, powerpc or s390x. None is a release target, so this is a note. **Fix:** expect `CHANGED` under the fallback `cfg`, or gate the test like the AC4 test.

### Evidence per brief item

1. **The race is closed.** I reread every path use in `walk.rs`, `read.rs` and `main.rs`:
   - `found` uses only the relative name, inside the level's checked directory: `symlink_metadata(rel)`, `set_current_dir(rel)` and then `list_here`'s `metadata(".")` against the `symlink_metadata` identity, `open_entry(rel)` with `O_NOFOLLOW` then `checked(handle, identity)`, and the diagnostic `symlink_metadata(rel)`.
   - `list_here` lists `.` only after the identity check.
   - `return_to_top` resolves `top.dir` by full path and then checks identity. It is the only full-path resolution during a walk, it is safe because of the check, and it is the cause of item 1.
   - Outside the walk, `named` follows by design after `go_home`, and `go_home` uses `home`.
   - No path use is unchecked.
   - **The design racer** (`race.py`, copied tree, release binaries), branch at 3,000 runs per case, no outside file in any run:

     | Case | Runs with an outside file | Runs with a failed entry | Time |
     |---|---|---|---|
     | `dir` | **0** | 581 | 10.5 s |
     | `ancestor` | **0** | 1,132 | 9.5 s |
     | `file` | **0** | 2,162 | 16.5 s |

     The control, origin/main in the `dir` case: **70 of 300** runs read an outside file (389 files).
   - **The AC5 test** passed on the branch 10 times in a row (table under item 9). With the same test file, origin/main's walk is red: 16 of 200 and 3 of 200 runs read an outside file, with 4,142 and 1,320 failed file entries.
2. **Acceptance criteria.**
   - **AC1:** `cmp` of `exif-audit --json fuzz/seeds tests` between my origin/main build and my branch build: **identical**, 4,610,199 bytes, 5,602 files, exit 3 for both. Text and `--csv` over the same two trees are identical too. Every pre-existing `tests/cli.rs` and bin test passes. The still-tree exceptions are items 1 and 2.
   - **AC2a to AC2d and AC3a to AC3c:** the hook tests pass at the tip and fail at red with the stated outcomes (item 7). The hook points are at the real code points: `BeforeEnter` runs between `symlink_metadata(rel)` and `set_current_dir(rel)`, `BeforeOpen` between `symlink_metadata(rel)` and `open_entry(rel)`, `BeforeList` after the entry check and before `read_dir(".")`, and `BeforeReturn` before `set_current_dir(dir)`.
   - **AC4:** `open_entry_refuses_a_symlink_and_opens_a_file` plus three platform-named constant pins. The macOS ones pass here, and CI's Linux test job passed at the tip.
   - **AC5:** item 1.
   - **AC6:** `named_symlink_is_followed` (unchanged) and `relative_named_paths_resolve_from_the_starting_directory_after_a_walk` pass.
   - **AC7:** passes, and is red under mutants 8, 9a and 9b.
   - **AC8:**
     - the amendment was accepted in `1fa9ad2`, before red `d96c3f2`;
     - `cli-symlink-swap-window` is answered;
     - the closed list has 9 texts in `read.rs`, in DEC-011 part 4 plus amendment item 5, and in the CHANGELOG. The README does not list the texts.
     - README `--help` copy (line 97) and `--help` are unchanged. That is justified, because `tests/golden/usage.txt` pins it and the rule it states is still true. I accept the builder's reading.
3. **Mutants.** I planted 12 variants of the 10 classes (`mut/plant.py`), each in its own copy and target directory, and ran `cargo test --bin exif-audit` and `cargo test --test cli`. My first CLI pass was invalid: the cloned target directory kept the base `CARGO_BIN_EXE` path, so every CLI test ran the unmutated binary. I re-ran it with `tests/cli.rs` touched and checked the binary path. Failing tests per mutant:

   | # | Plant | Bin tests failing | CLI tests failing |
   |---|---|---|---|
   | 1 | entry check: `expect` = `None` | AC2a (1/34) | the racer, by chance: 1 of 200 runs read an outside file in my one valid run, under load from parallel builds; the builder saw 0 in 5 × 200 |
   | 2 | return check: always accept | AC2b, AC2c (2) | 0 |
   | 3 | open by the full path `dir` | AC2c, AC2d (2) | racer (9,255 failed file entries; 0 outside) |
   | 4 | `read_dir(&dir)` | AC2d (1) | 0 |
   | 5 | `O_NOFOLLOW = 0` on macOS | `o_nofollow_is_0x100…`, `open_entry_refuses…`, AC3a (3) | 0 |
   | 6 | file identity check dropped | AC3b (1) | 0 |
   | 7 | handle regular-file check dropped | AC3c (1) | 0 |
   | 8 | no `go_home` before a named argument | AC7 (1) | AC6 relative test, `missing_path_is_failed_and_others_still_run`, `report_equals_the_library_render_in_every_format` (3) |
   | 9a | `Drop` does not restore | AC7 (1) | 0 |
   | 9b | restore only before a next argument, not at the end | AC7 (1) | 0 |
   | 10a | `symlink_metadata` for a named path | 0 | `named_symlink_is_followed`, `symlink_loop_does_not_hang` (2) |
   | 10b | `O_NOFOLLOW` on a named open | `open_entry_refuses…` (1) | `named_symlink_is_followed` (1) |

   All 10 classes are caught.

   **Mutant 1: accept, with a spec note.**
   - AC2a's hook runs between the real `symlink_metadata(rel)` and the real `set_current_dir(rel)`, and the test expects `changed during the scan`. Only a check after the change produces that; the hook does not supply it. With the hook earlier, `symlink_metadata` would see the symlink and report `symlink not followed`, and the test would fail.
   - A builder could satisfy it with a weaker re-check, for example a second `lstat` by path after the change. That is outside the fixed list, and review sees it.
   - The racer reaches the window only by chance: 1 of 200 in my one run, 0 in each of the builder's 5 runs of 200, and 1 of 3,000 with the design racer. So AC5 cannot be a deterministic guard here.
   - **Recommend:** amend the spec's list to read "1. … AC2a (AC5 only by chance: the window is about a microsecond)".
4. **The `O_NOFOLLOW` values**, from the `libc` 0.2.191 source in `~/.cargo/registry` and the macOS SDK header:

   | Target | Source | Value | `read.rs` |
   |---|---|---|---|
   | macOS SDK | `sys/fcntl.h:123` | `0x00000100` | |
   | Apple, FreeBSD, NetBSD, OpenBSD, DragonFly | `libc` `src/unix/bsd/mod.rs:276` | `0x100` | ✓ |
   | Linux gnu x86 | `gnu/b32/x86/mod.rs:265` | `0x20000` | `0o400000` ✓ |
   | Linux gnu x86-64 | `gnu/b64/x86_64/mod.rs:448` | `0x20000` | `0o400000` ✓ |
   | Linux gnu riscv64 | `gnu/b64/riscv64/mod.rs:385` | `131072` | `0o400000` ✓ |
   | Linux musl x86-64, riscv64 | musl sources | `0x20000` | ✓ |
   | Linux gnu arm | `gnu/b32/arm/mod.rs:220` | `0x8000` | `0o100000` ✓ |
   | Linux gnu aarch64 | `gnu/b64/aarch64/mod.rs:359` | `0x8000` | `0o100000` ✓ |
   | Linux musl arm, aarch64 | musl sources | `0x8000` | ✓ |

   - **The `0` fallback** has no reachable panic: it is a flag OR'd into `custom_flags`.
   - **The identity check still catches a swap there:** a symlink followed to another file has a different `(dev, ino)` from the entry's `symlink_metadata`, so it is reported `changed`. Mutant 5 shows this on macOS: AC3a then reports `changed during the scan`, and no outside bytes are handed over.
   - **No mis-valued arm:** the Linux targets whose values differ (mips, sparc, powerpc, s390x, loongarch) fall to `0`, not to a wrong value.
5. **Deviation 4:** item 2 (defensible; document it and add a test).
   - **Deviation 5:** item 1. It is not merely the limit the builder describes. It turns an exit-0 still tree into exit 3, so either fix it with `..` or document it in the amendment, the README and the CHANGELOG.
6. **The working directory.**
   - **Restore:** `go_home` runs before each named argument and at the end (inside `next()`, before `args.next()`), and in `Drop`. AC7 covers the end of a walk, part-way and drop. The AC6 CLI test checks a relative named path after a walk.
   - **CWD lock:** `grep -n "Walker::new\|cwd_lock()" src/bin/exif-audit/*.rs` finds `Walker::new` only in `main.rs:95`, `labels` (walk.rs:408), `drive` (502) and the AC7 test (746, 752). Every caller holds `cwd_lock()`: lines 421, 461, 539, 564, 597, 625, 650 (`file_swap`, which serves AC3a to AC3c) and 735.
   - **No other relative path:** `grep -n "fs::\|File::\|OpenOptions\|current_dir\|canonicalize\|Path::new\|PathBuf::from"` over the bin's files other than `walk.rs` and `read.rs` matches nothing. The `read.rs` tests use absolute `temp_dir()` paths. The exception is the item 3 edge case, where `home` is `"."`.
7. **Red commit `d96c3f2`** (its own copy and target directory), with all 11 new and changed bin tests red for the stated reason:

   | Test | Failing assertion |
   |---|---|
   | AC2a | got `in.jpg` and `only-outside.jpg` as `File(b"OUT")`, wanted `root/sub` `changed during the scan` |
   | AC2b | got `root/sub/zz` read, wanted `root/sub` `changed during the scan` |
   | AC2c | got `File(b"OUT")` |
   | AC2d | `only-outside.jpg` listed |
   | AC3a | got `File(OUT)` |
   | AC3b | got `File(OTHER)` |
   | AC3c | got `File([])` |
   | AC7 | the working directory was the starting directory mid-walk |
   | AC4 | `open_entry` did not refuse |
   | constant pin | `0` vs `256` |
   | closed list | 8 texts vs 9 |

   - The racer at red: **14 of 200** runs read an outside file.
   - `relative_named_paths…` passes at red.
   - **Deviation 1 is acceptable.** That test guards a regression that only the new design can introduce (mutant 8 turns it red), and AC7 gained a mid-walk assertion so that it is red at red. `test-before-implementation` is met.
8. **Scope.**
   - `git diff --stat origin/main 47a1e66 -- src ':!src/bin/exif-audit' tests/golden fuzz Cargo.toml Cargo.lock` is empty.
   - No added line introduces `unsafe`, and the bin keeps `#![forbid(unsafe_code)]`.
   - README (privacy paragraph), CHANGELOG (Fixed with 763/3,000 and 178/3,000; Changed with the new text) and `questions.yaml` (answered) are as the spec asks, apart from the decision-text gaps in items 1 and 2.
9. **Gates**, run in this worktree at `47a1e66` on 1.90.0 (clippy 0.1.90): all pass.
   - `just lint`, `lint-fuzz`, `lint-no-allow`, `forbid-unsafe`, `deny`, `deny-fuzz`, `doc`, `validate` (48 artifacts) and `cost-audit`.
   - `cargo fmt --all -- --check`.
   - `just decisions-audit --changed`: advisory only. It flags DEC-011 (the governing decision, amended), and DEC-001/002/003/007/020/024 by path; none is contradicted.
   - Latest stable: `rustup run stable rustc --version` is **rustc 1.100.1 (20ddd0171 2026-11-25)**, clippy 0.1.100, and `cargo clippy --all-targets -- -D warnings` passes.
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`: exit 0, 51 binaries, **1,766 passed, 0 failed, 26 ignored**, no SKIP lines.
   - `fuzz/Cargo.lock` and the worktree are unchanged (`git status` clean).
   - **The racer test 10 times in a row:** all pass, 0 outside files and 0 failed file entries in every run, with 81 to 106 runs per run having a failed entry:

     | Run | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
     |---|---|---|---|---|---|---|---|---|---|---|
     | Time (s) | 3.68 | 3.32 | 3.33 | 6.63 | 3.56 | 3.26 | 3.22 | 3.45 | 3.17 | 3.21 |

     It is not flaky, and every run is well under the 30 s bound.
   - **PR #89 CI at `47a1e66`:** every check is SUCCESS, including the Linux test job with the oracle required, MSRV 1.90.0, the oracle records and all fuzz smokes.

### Cost self-report

- **Tokens (total):** 198,972, recorded by the orchestrator from the harness task-notification (`subagent_tokens`; 65 tool uses).
- **Estimated USD:** null
- **Duration (minutes):** 16, from the harness `duration_ms` 972,856. The verifier had estimated about 60.
- **Source of the number:** harness report (recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. On the builder's deviations: 1 and 2 accepted; 3 (stronger racer) accepted and useful, because it is the only guard that turns mutant 3 red at the CLI level; 4 (`Item::File` carries the handle at red) accepted; 5 (permissions) is item 2; 6 (help unchanged) accepted; 7 (path limit) is item 1.
- **Follow-up work identified:** items 1 to 4 above. The spec's mutant list entry 1 should name AC2a as the sole deterministic guard.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the brief. Cloning a warmed target directory into each mutant copy kept the old `CARGO_BIN_EXE_exif-audit` path in the CLI test binary, so my first mutant CLI pass silently tested the unmutated binary. A `toolchain-brief` gotcha line would save the next verifier that.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The spec's "unchanged on a still tree" goal needed its known exceptions measured at design: path length near `PATH_MAX`, directories without search permission, and an unreadable starting directory. These are the hostile-edge still trees of signal `design-must-measure-hostile-edges-not-only-the-happy-keys`.
3. **If you did this task again, what would you do differently?**
   — I would build each mutant copy from a cold target directory, or touch `tests/cli.rs` from the start, and probe the still-tree edges (long paths, permissions, cwd) before the gates, since they produced the only findings.
