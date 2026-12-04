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
  id: HANDOFF-124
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
  tokens_total: 202792             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 15
  branch: claude/spec-047-verify2
  pr: 89
  completed_at: 2026-12-04         # YYYY-MM-DD
  notes: "tokens_total 202,792 recorded by the orchestrator from the harness task-notification <usage> subagent_tokens (82 tool uses). duration_minutes 15 is the harness duration_ms 910,412 / 60,000, rounded; the verifier had estimated 50. Verdict PUNCH LIST at c2a5f93: 2 L (starting-directory residuals of item 3)." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-04
---

# HANDOFF-124: SPEC-047 re-verify after the punch-list build

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-047 to an independent `claude-opus-5-5` verifier for a re-verify of PR #89 (`feat/spec-047-cli-walk-no-follow`). HANDOFF-122 returned a punch list of 1 M and 3 L. Before the build round the orchestrator clarified DEC-011's 2026-12-04 amendment, items 1 and 2, in `8c8f11b`. One `claude-sonnet-5-5` run then fixed all four items from HANDOFF-123:
- red `65800a7`;
- green `a89f098`;
- handback `37414b1`.

After the build the orchestrator revised SPEC-047's AC2b in `ed0dd80`.

You did not write this change. Review it cold:
- this round: `git diff 47a1e66 origin/feat/spec-047-cli-walk-no-follow -- src tests CHANGELOG.md README.md decisions`;
- the whole spec: `git diff origin/main origin/feat/spec-047-cli-walk-no-follow`.

**What the builder reported** (claims to check):
- **Item 1.** `Cwd::{Top, Level, Child, Elsewhere}` replaces `at_top`.
  - The walker returns by `..`, checks `.` in place if the change into the child failed, and otherwise falls back to the level's full path.
  - Every way into a level is followed by the identity check.
  - Test: `a_still_tree_whose_absolute_path_exceeds_the_path_limit_is_read_in_full`, a walker unit test sized from the platform limit.
- **Item 2.** The CHANGELOG states the permission exception as an exception. `a_directory_with_read_but_no_search_permission_is_one_failed_entry` is in `tests/cli.rs`; it skips under root through `skip()`, which fails under `DIAMOND_EXIF_REQUIRE_CLI_FS=1`.
- **Item 3.** `home: Option<PathBuf>`. With an unknown starting directory, a relative named path after a walk has moved is `failed` `not found`. Test: `a_relative_name_after_a_walk_is_not_found_when_the_starting_directory_is_gone`.
- **Item 4.** The AC3a test expects `symlink not followed` when `O_NOFOLLOW != 0`, and `changed during the scan` otherwise. `O_NOFOLLOW` is now `pub(crate)`.
- **A behaviour change the orchestrator accepted**, and revised AC2b for (`ed0dd80`): when the level above is renamed aside and replaced by a symlink while the walker is in a child, `..` is still the checked level, so the rest of that level is read from it. It used to be reported `changed during the scan`.
  - `a_level_swapped_while_in_a_child_is_still_read_from_the_checked_directory` replaces the old AC2b test.
  - `a_level_swapped_and_its_child_moved_is_reported_changed_and_not_read` keeps the "changed, names unread" guarantee for the case where `..` is not the level.
  - `an_ancestor_swapped_before_a_file_open_reads_the_checked_directory` no longer expects a trailing `changed` entry.
- **Mutants** 1, 2, the new "return skips the check after `..` and/or the fallback", and 5 are all caught.
- **AC1:** JSON, CSV and text output are byte-identical to `origin/main`.
- **The racer:** 10 of 10 runs pass, 2.5 to 3.0 s each, with no outside file.
- **Gates:** all pass, 1,770 tests. CI's Linux test job was still pending at hand-off.

## Read first

- `AGENTS.md` §15 "During verify".
- `guidance/toolchain-brief.md`.
- SPEC-047, as revised.
- DEC-011's 2026-12-04 amendment, as clarified.
- HANDOFF-122's `## Handback`: the punch list as found, and your predecessor's reproductions under `/private/tmp/claude-501/spec047-verify/`, if still present.
- HANDOFF-123: the brief and its handback.

## What to establish (evidence for each, not opinion)

Judge against the four punch items, SPEC-047's ACs (as revised) and its fixed mutant list, plus the new return mutant. A fault outside those is a note, unless it shows an outside file read, a wrong record, a wrong exit code, a panic or a hang.

1. **Item 1 is fixed.**
   - Rebuild the verifier's deep-path case: a level label of about 996 bytes with an absolute path over 1,024 on macOS. With the branch binary and the `origin/main` binary, show exit 0 and no failed entry for both.
   - Read the `Cwd` state machine: every transition, every way into a level, and that the identity check follows each one.
   - Name any state where `..` is taken from a directory that is not the entered child.
   - Show the new test fails at `47a1e66`'s walker.
2. **The AC2b revision is sound.**
   - Confirm that when the level is renamed aside, `..` from the child really is the checked level, so the rest of it is read from the real directory under its old labels and no outside file is read.
   - Judge whether reading under the old labels is acceptable, and whether the revised AC2b, DEC-011's clarified item 2 and the tests say the same thing.
   - Check `a_level_swapped_and_its_child_moved_is_reported_changed_and_not_read` really drives the fallback, and the fallback's mismatch.
3. **Items 2, 3 and 4.**
   - Reproduce item 3 with both binaries.
   - Check item 2's test fails under `DIAMOND_EXIF_REQUIRE_CLI_FS=1` when it skips (simulate the skip, don't run as root).
   - Check the CHANGELOG and DEC-011 wording agree.
4. **Mutants.** In scratch copies with their own `CARGO_TARGET_DIR`, re-plant:
   - classes 1, 2, 3, 6 and 9 from the spec;
   - the new return mutant (the check skipped after `..`, after the fallback, and after both);
   - the item 3 mutant (`home` unknown treated as `"."`).

   Make sure CLI tests run the mutated binary. Name the catching test and give counts.
5. **AC1 and the race.**
   - Repeat the `cmp` of `--json fuzz/seeds tests` against an `origin/main` binary.
   - Run the racer test 10 times.
   - If `/private/tmp/claude-501/spec047-design/race.py` and its `race/` tree are present, run it against a branch binary for `dir`, `ancestor` and `file` at 3,000 runs each; it must find no outside file.
6. **Red commit.** `65800a7` meets `test-before-implementation`: the new tests are red for the stated reason; item 2's passes at red, as the brief allowed.
7. **Scope.** The library, `tests/golden/`, `fuzz/` and `Cargo.toml` dependencies are unchanged against `origin/main`, with no `unsafe`. `O_NOFOLLOW` becoming `pub(crate)` is not public API.
8. **Gates on 1.90.0, plus clippy on latest stable** (`rustup run stable cargo clippy --all-targets -- -D warnings`; report `rustup run stable rustc --version`):
   - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips), with the count;
   - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`, `just decisions-audit --changed`.

   Report PR #89's CI state at the tip, including the Linux test job: the deep-path test sizes itself to 4,096 there.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, **never pass `-m`**.
- Scratch copies go under `/private/tmp/claude-501/spec047-verify2/`, each with its own `CARGO_TARGET_DIR`.

## Housekeeping

- Work on your own branch, `claude/spec-047-verify2`, from the PR tip. Commit only the handback (this file, and anything `just handback-sync SPEC-047` needs), push it, and say so. Do not push to the feature branch.
- Write under the `## Handback` heading that follows Return Criteria. Do not edit the brief above it.
- Leave `fuzz/Cargo.lock` unmodified by your runs. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background, and wait for it before you report. Leave no background processes.
- At the end, switch the worktree back to `feat/spec-047-cli-walk-no-follow` with a clean `git status`.

## Expected Deliverables

Exactly ONE verdict, written into `## Handback` with evidence for each item above:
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

- **Branch / PR:** verdict on `claude/spec-047-verify2` (from `c2a5f93`), for PR #89 (https://github.com/jysf/diamond-exif/pull/89). Not merged; nothing pushed to the feature branch.
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** Yes for AC1 to AC8 as revised, and all four HANDOFF-122 punch items are fixed. Item 3's fix is incomplete in two pathological settings, each of which gives a wrong record (items 1 and 2 below).
- **For `verify`:** ⚠ **PUNCH LIST** at `c2a5f93`: 2 L. The race fix, the `..` return and the mutant guards all hold.

Scratch work is under `/private/tmp/claude-501/spec047-verify2/`:
- `main`, `branch`, `prev` (`47a1e66`) and `red` (`65800a7`) are `git archive` copies. Release builds are in `t-main` and `t-branch`; the red tests are in `t-red`.
- `mut/` holds `plant.py`, `run.sh`, the per-mutant logs and a cold `t-<mutant>` target directory for each mutant.
- The `long/`, `i3*/` and `racer/` directories hold the reproductions; `gates/` holds the gate logs.

Toolchain 1.90.0, macOS.

### Punch list

1. **L: item 3's fix misses a starting directory that becomes unreachable during the run.** `go_home` ignores a failed `set_current_dir(home)`. The working directory then stays in the walked tree, and `named` still trusts `home`, because it is `Some`. So a relative named argument after a walk is resolved inside the walked tree.
   - **Evidence** (`i3d/`): from an empty `home`, run `exif-audit --csv <abs>/big x.jpg`, where `big` (about 5,600 files) also holds `x.jpg`. Remove `home` 50 ms into the run.
     - `origin/main`: `x.jpg,failed,…,not found`.
     - Branch: `x.jpg,issues,jpeg`. That is `big/x.jpg`, reported under the label `x.jpg`.
     - Both runs exit 3, because of other failures in `big`. In a tree without failures the branch would give 1 or 0 where `origin/main` gives 3.
   - It is a wrong record, not an outside file: the file read is inside the walked tree. It needs the user's own starting directory removed, renamed or made unsearchable while the run is going, so it is L.
   - **Fix:** when `go_home`'s `set_current_dir` fails, set `self.home = None`. `moved` is already true, so the existing item-3 rule then reports the relative name `not found`. Add a unit test that removes the start directory between two arguments. The hook cannot do this, but a two-argument `labels` call under the lock, with removal after the first walk, can.
2. **L: a still-tree record changes when the starting directory cannot be searched.** On macOS, `current_dir()` fails with `EACCES` when the starting directory, or one above it, has no search permission. `home` is then `None`, and a relative named argument after a walk is `not found`. `origin/main` reports `permission denied`.
   - **Evidence** (`i3b/`): start directory mode 000, run `exif-audit --csv <abs>/tree x.jpg`.
     - `origin/main`: `x.jpg,failed,…,permission denied`.
     - Branch: `x.jpg,failed,…,not found`.
     - Both exit 3.
   - This is a still-tree output change that DEC-011's amendment does not list as an exception. With the parent at mode 000 instead, both binaries say `not found`.
   - **Fix:** keep `current_dir()`'s `ErrorKind`, for example `home: Result<PathBuf, ErrorKind>`, and report that kind through `io_failure`. A deleted directory then stays `not found`, and an unsearchable one becomes `permission denied`, as on `origin/main`.

### Evidence per brief item

1. **Item 1 is fixed.**
   - **The deep-path case** (`long/`) is the verifier's shape: `t/d…(200)×4/e…(190)/{s/x.jpg, z.jpg}`, with a real JPEG (`fuzz/seeds/jpeg_segments/sos-no-eoi`). The level label is **996 bytes** and its absolute path **1,041**.

     | Binary | Rows | Exit |
     |---|---|---|
     | `origin/main` | `…/s/x.jpg` `issues jpeg`, `…/z.jpg` `issues jpeg` | **0** |
     | Branch | the same | **0** |
     | `47a1e66` (control) | the level `failed` | 3 |

     `cmp` of the `origin/main` and branch CSV: identical.
   - **The `Cwd` state machine.** Every assignment:
     - `new`, `named` (before the change), `go_home`, `drop_top`, and both failure arms of `list_here` set `Elsewhere`.
     - `list_here` on success sets `Top`, after `metadata(".")` has been compared with `expect`.
     - `found` sets `Level` when `set_current_dir(rel)` fails: the change is atomic, so the directory has not moved. It sets `Child` transiently after the change succeeds, and `list_here` immediately overwrites that with `Top` or `Elsewhere`.
     - `next` sets `Child` after popping an exhausted level. Names are taken only while `cwd == Top`, because `next` calls `return_to_top` first otherwise. So the popped level was the checked working directory, and it was entered by relative name from the level below.
     - `return_to_top` sets `Top` only after a check.
   - **Ways into a level.** Each is followed by an identity check:
     - entering: `list_here` (`differs(expect, here)`; a named level has `expect = None` by design, and records `here`);
     - `Top` or `Level`: `here_is(id)` on `.`;
     - `Child`: `..`, then `here_is(id)`;
     - otherwise, or when either check fails: the fallback `set_current_dir(dir)`, then `metadata(".")` against `id`.
   - **`..` from the wrong directory.** I found no state where `..` is taken from a directory other than the entered child. `..` is taken only in `Child`. The only persistent `Child` is set after the pop, when the process working directory is the popped level, a checked child of the new top. If that child has been moved, `..` is wherever it now lives, and the check sends the walker to the fallback.
   - **The new test is red at `47a1e66`'s walker.** Red `65800a7` changes only tests and the visibility of `O_NOFOLLOW` in `src/`, so its walker is `47a1e66`'s. There `a_still_tree_whose_absolute_path_exceeds_the_path_limit_is_read_in_full` fails with `2 entries are not files; the first is Some("i/o error")`. It passes at the tip.
2. **The AC2b revision is sound.**
   - **`..` is the checked level.** A directory's `..` is its current parent inode. Renaming `sub` aside leaves `deep`'s `..` as the same inode, and `here_is(id)` confirms it.
   - **No outside file is read.** `a_level_swapped_while_in_a_child_is_still_read_from_the_checked_directory` reads `zz` as `ZZ`, not `OUT-ZZ`. After that level is exhausted, the walker reaches `root` by `..` from the renamed directory, or by the fallback, again checked.
   - **Reading under the old labels is acceptable.** A label is where the walk found the entry, and the bytes are those of the directory it found and checked. It is the same as a file renamed after being listed. `origin/main` read `outside/zz` in this case.
   - **The texts agree.** The revised AC2b, DEC-011 item 2 as clarified, and the two tests say the same thing. One wording nit: DEC-011 says "(the subdirectory was swapped)" where AC2b and the module docs say moved. It is moved, or swapped out of its parent, that sends `..` elsewhere.
   - **The fallback test drives the fallback and its mismatch.** `a_level_swapped_and_its_child_moved_is_reported_changed_and_not_read` moves `deep` to `<tmp>/moved-deep`, so `..` is `<tmp>` and fails the check. The fallback `<tmp>/root/sub` is the symlink to `outside`, so the mismatch reports `root/sub` `changed during the scan`, with `zz` unread. The mutants confirm it: dropping only the `..` check, only the fallback check, or both turns exactly this test red.
3. **Items 2, 3 and 4.**
   - **Item 3, with both binaries.** Start in a removed directory and run `exif-audit --csv <abs>/tree x.jpg`. Both binaries give `x.jpg,failed,…,not found`, exit 3. The residual cases are punch items 1 and 2.
   - **Item 2's skip.** I simulated it with the root probe forced true (`mut/skip`).
     - Plain run: `SKIP: …`, then ok.
     - Under `DIAMOND_EXIF_REQUIRE_CLI_FS=1`: it panics at `tests/support/cli_tree.rs:217` ("DIAMOND_EXIF_REQUIRE_CLI_FS=1 and a filesystem feature is unavailable…"), exit 101.
     - Unforced, it runs and passes.
   - **Item 2's wording.** The CHANGELOG ("unchanged, with one exception: a directory with read but no search permission is now one `failed` entry (`permission denied`)… exit 3, either way") and DEC-011 amendment item 1 ("One exception: … one `failed` entry, `permission denied`… the run is incomplete (3) either way") agree.
   - **Item 4.** The AC3a test branches on `crate::read::O_NOFOLLOW != 0`. `O_NOFOLLOW` is `pub(crate)` in the private `read` module of a binary crate, so it is not public API.
4. **Mutants.** Each mutant ran in its own copy with a cold `CARGO_TARGET_DIR`. For every mutant, `strings` on the `cli` test binary shows `CARGO_BIN_EXE` pointing at that mutant's own `t-<m>/debug/exif-audit`. Bin tests total 37 and CLI tests 35.

   | Mutant | Bin tests red | CLI tests red |
   |---|---|---|
   | 1: entry check dropped (`expect = None`) | AC2a (1) | the racer, **by chance**: 1 of 200 runs read an outside file |
   | 2: return check dropped (`here_is` and fallback always accept) | `a_level_swapped_and_its_child_moved…` (1) | 0 |
   | 3: open by full path (`open_entry(&dir)`) | AC2b-still-read, AC2c, AC2d, deep path (4) | the racer (`not found` file entries) |
   | 6: file identity check dropped | AC3b (1) | 0 |
   | 9a: `Drop` does not restore | AC7 (1) | 0 |
   | 9b: `go_home` after `args.next()`, so not at the end | AC7 (1) | 0 |
   | Return: check skipped after `..` | `a_level_swapped_and_its_child_moved…` (1) | 0 |
   | Return: check skipped after the fallback | the same (1) | 0 |
   | Return: both skipped | the same (1) | 0 |
   | Item 3: `home` unknown → `"."` | `a_relative_name_after_a_walk_is_not_found…` (1) | 0 |

   All are caught. Mutant 2 and the three return mutants rest on a single unit test. That is enough for the fixed list, but it is a thin guard.
5. **AC1 and the race.**
   - **AC1:** with `exif-audit {--json, --csv, text} fuzz/seeds tests` run in the same tree, `origin/main` and branch release binaries give identical output. JSON is 4,610,199 bytes (5,602 files), CSV 1,478,068 and text 2,221,902; every run exits 3.
   - **The racer test, 10 runs:** all passed, with 0 outside files and 0 failed file entries in each. Runs with a failed entry ranged from 109 to 121 of 200. Times were 2.69, 2.78, 2.69, 3.02, 2.69, 2.77, 2.90, 2.58, 2.61 and 2.92 s.
   - **The design racer** (`race.py` and its `race/` tree copied to `racer/`), branch release binary:

     | Case | Runs | Outside files | Runs with a failed entry | Failures by text | Time |
     |---|---|---|---|---|---|
     | `dir` | 3,000 | **0** | 619 | `symlink not followed` 378, `not found` 240, `i/o error` 1 | 30.5 s |
     | `ancestor` | 3,000 | **0** | 714 | `symlink not followed` 399, `not found` 313, `changed during the scan` 2 | 25.9 s |
     | `file` | 3,000 | **0** | 2,152 | `not found` 1,542, `symlink not followed` 618 | 29.5 s |

     The control, `origin/main` in the `dir` case: **65 of 300** runs read an outside file (283 files). It also shows `i/o error` (8), so the branch's one `i/o error` under the race is not new.
6. **Red commit `65800a7`** meets `test-before-implementation`. At red, 4 of 37 bin tests fail for the stated reasons:

   | Test | Failing assertion |
   |---|---|
   | AC2b, still read | got `root/sub` `changed during the scan`, wanted `root/sub/zz` `File(ZZ)` |
   | Deep path | `2 entries are not files; the first is Some("i/o error")` |
   | AC2c | got a trailing `root/a` `changed during the scan` |
   | Item 3 | got `x.jpg file`, wanted `x.jpg failed:not found` |

   - `a_level_swapped_and_its_child_moved…` and the AC3a variant pass at red. They pin behaviour that `47a1e66` already had.
   - Item 2's CLI test passes at red, as the brief allowed.
7. **Scope.**
   - `git diff --stat origin/main c2a5f93 -- src ':!src/bin/exif-audit' tests/golden fuzz Cargo.toml Cargo.lock` is empty.
   - No added line contains `unsafe`. `#![forbid(unsafe_code)]` is present in `main.rs` and `lib.rs`.
   - No `fs::`, `File::`, `OpenOptions`, `current_dir`, `canonicalize`, `Path::new` or `PathBuf::from` appears in the bin outside `walk.rs` and `read.rs`.
   - `O_NOFOLLOW` is `pub(crate)` in a private module of the binary, so it is not public API.
8. **Gates**, run in this worktree at `c2a5f93` on 1.90.0. All exit 0:
   - `just lint`, `lint-fuzz`, `lint-no-allow`, `forbid-unsafe`, `deny` and `deny-fuzz`.
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`: 51 binaries, **1,770 passed, 0 failed, 26 ignored**, and 0 `SKIP` lines.
   - `just doc` and `just validate` (48 artifacts). `validate` prints an advisory: HANDOFF-123's cost session uses `basis: harness-report`, which is not in the documented set; the other sessions use `agent-result`.
   - `just cost-audit`, and `cargo fmt --all -- --check`.
   - `just decisions-audit --changed`: advisory only. It flags DEC-001/002/003/007/011/020/024 by path, and none is contradicted.
   - Latest stable: `rustc 1.100.1 (20ddd0171 2026-11-25)`, and `cargo clippy --all-targets -- -D warnings` passes.
   - `fuzz/Cargo.lock` is unchanged, and `git status` is clean.
   - **PR #89 CI.** At the tip `c2a5f93`, every check is SUCCESS except the Linux `test (with pinned ExifTool, oracle REQUIRED)` job, which was still running when I read it at about 19:10 UTC (typical length 14 to 18 minutes). MSRV 1.90.0 passed. `c2a5f93` and `ed0dd80` change only docs: `git diff 37414b1 c2a5f93 -- src tests Cargo.* fuzz` is empty. CI at `37414b1`, run 47399615836, passed **including the Linux test job**. So the deep-path test, which sizes itself to 4,096 on Linux, is green on Linux for this code.

### Notes (not punch items)

- **README overstates what is reported.** The privacy paragraph says a swapped symlink's "entry is reported `failed` with `changed during the scan` (or `symlink not followed`)". In AC2b's revised case, in AC2c and in AC2d, nothing is reported: the rest is read from the checked directory. "No file outside the tree is read" is the accurate promise. Suggest "…is not followed: no file outside the tree is read, and an entry that can no longer be read as found is reported `failed`…".
- **The spec's Failing Tests list still names `a_level_swapped_while_in_a_child_is_reported_changed_and_not_read` (AC2b).** `ed0dd80` revised the AC but not the binding names. The tests are now `…_is_still_read_from_the_checked_directory` and `a_level_swapped_and_its_child_moved_is_reported_changed_and_not_read`.
- **Mutant list wording.** Entry 1's AC5 guard holds only by chance (1 of 200 here), as HANDOFF-122 said.

### Cost self-report

- **Tokens (total):** 202,792, recorded by the orchestrator from the harness task-notification (`subagent_tokens`; 82 tool uses).
- **Estimated USD:** null
- **Duration (minutes):** 15, from the harness `duration_ms` 910,412. The verifier had estimated about 50.
- **Source of the number:** the harness task-notification `<usage>` block (basis `agent-result`).

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. I accept the builder's AC2b and AC2c change, as revised in `ed0dd80`. `just handback-sync` was not run: the orchestrator records the cost.
- **Follow-up work identified:** punch items 1 and 2, which could be one small change in `Walker::new` and `go_home`. Also the README sentence and the spec's binding test names (notes).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The brief's item list matched the work. The `CARGO_BIN_EXE` gotcha from HANDOFF-122 was avoided by using cold target directories and checking the path with `strings`.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — "The starting directory" needs its states listed once: unknown at start, unsearchable at start, and lost during the run. Item 3 fixed only the first, and the other two gave the findings.
3. **If you did this task again, what would you do differently?**
   — I would probe every failure path of `set_current_dir`, not only the walker's states, before running the mutants. That is where both findings came from.
