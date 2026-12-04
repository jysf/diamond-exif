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
  id: HANDOFF-123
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
  agent: claude-sonnet-5-5
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: harness-report
  tokens_total: 166918             # recorded by the orchestrator from the harness
  estimated_usd: null
  duration_minutes: 29
  branch: feat/spec-047-cli-walk-no-follow
  pr: 89
  completed_at: 2026-12-04
  notes: "tokens_total 166,918 recorded by the orchestrator from the harness task-notification <usage> subagent_tokens (49 tool uses). duration_minutes 29 is the harness duration_ms 1,754,440 / 60,000, rounded."
  synced_at: 2026-12-04
---

# HANDOFF-123: SPEC-047 punch-list build, HANDOFF-122 items 1 to 4

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-047 back to `claude-sonnet-5-5` (implementer) for a punch-list build round on `feat/spec-047-cli-walk-no-follow` (PR #89). The verify (HANDOFF-122) confirmed the race is closed and all 10 mutant classes are guarded, but returned 1 M and 3 L items; jysf chose a builder round, then a re-verify. This round fixes all four.

The orchestrator has already clarified DEC-011's 2026-12-04 amendment for items 1 and 2 (items 1 and 2 of the amendment; see `git diff` of `decisions/DEC-011-*.md` in the commit that adds this handoff). Do not edit DEC-011.

## Context the Receiving Agent Needs

### Read first

1. `AGENTS.md` §15 ("During build").
2. `guidance/toolchain-brief.md`.
3. SPEC-047 and DEC-011's 2026-12-04 amendment (as clarified).
4. HANDOFF-122's `## Handback`: the punch list, with the verifier's reproductions (scratch under `/private/tmp/claude-501/spec047-verify/`, if still present).
5. HANDOFF-121 (your earlier brief and handback).
6. `src/bin/exif-audit/walk.rs`: `Walker::new` (`home`), `return_to_top`, `found`, `named`, `go_home`, `Drop`, the module docs (about line 32), and the AC3a test `a_file_swapped_for_a_symlink_before_open_is_symlink_not_followed`.

### Item 1 (M). Return by `..`, not by the full path

**The problem.** `return_to_top` changes into `top.dir`, which is `home.join(label)`: its length counts the starting directory and every name below it. On an unchanging tree whose absolute path exceeds the platform limit (1,024 bytes on macOS, 4,096 on Linux), the branch reports the level `failed` `i/o error` and drops its remaining names, exit 3, where `origin/main` reads every file, exit 0. The verifier's case: a level label of 996 bytes, absolute path 1,041.

**The fix.** Return to a level by `set_current_dir("..")`, then the existing identity check against the level's recorded `(dev, ino)`.
- `..` is right only when the working directory is the child the walker entered. Track that explicitly; do not infer it from `at_top`. In particular:
  - if the change into the child failed, the working directory is still the level: check `.` instead of moving;
  - if the child's entry check failed (`changed during the scan`), the working directory is the swapped-in directory, whose `..` is not the level.
- When `..` does not match the level's identity (or errors), fall back to the level's full path, then the same identity check. Report `changed during the scan` (or the I/O failure) only if the fallback also fails. This keeps AC2a's result exactly as it is: the swapped child fails, its parent level carries on.
- The identity check is never skipped on any path into a level. A level entered as a named argument (depth 0, no recorded identity, `id: None`) keeps today's behaviour, since a walker never returns above it.
- Update the `walk.rs` module docs (the path-limit sentence, about line 32) and, if they mention it, the README and CHANGELOG.

**Test (red first).** A still tree whose absolute path from the starting directory exceeds the platform's path limit, walked by a relative argument, reads every file with no `failed` entry. It must fail at `47a1e66` (show the failure) and pass after. It must work on macOS and on Linux (CI runs Linux): size it from the limit, or build it deep enough for 4,096. Creating and deleting such a tree needs relative operations (`create_dir` and `set_current_dir` step by step, and the same in reverse for cleanup). Put it where the `CWD` lock is held, as a walker unit test in `walk.rs`, or as a `tests/cli.rs` test that runs the binary with `current_dir` set (building the tree in a child process if it needs a working-directory change; an integration test must not change the test process's working directory). Your choice; say why.

### Item 2 (L). The permission exception: CHANGELOG and a test

- `CHANGELOG.md`: the Fixed entry says "Output on a tree that does not change is unchanged" and then names the permission change. Reword so the exception is stated as the exception, matching DEC-011's clarified item 1.
- Add a test: a directory with read but no search permission (mode `0o444` or `0o644`) holding two files gives exactly one `failed` entry for the directory, detail `permission denied`, and exit 3. Restore the mode before cleanup. Under root the permission is bypassed: detect it (for example, if the files can be read despite the mode) and skip loudly with `eprintln!`, as the existing filesystem-dependent CLI tests do. Check that `DIAMOND_EXIF_REQUIRE_CLI_FS=1` turns that skip into a failure, if the existing skips do.

### Item 3 (L). An unknown starting directory

**The problem.** `home` falls back to `"."` when `current_dir()` fails (the starting directory was deleted). After a walk the walker cannot go back, so a relative named argument is resolved inside the walked tree. Verifier's case: `x.jpg` reported `issues jpeg`, exit 0, where `origin/main` reports `not found`, exit 3.

**The fix.** `home: Option<PathBuf>`.
- With `None`, the walker still walks, but once it has changed directory it never resolves a later **relative** named argument: report it `failed` with the detail `origin/main` gives for this case (`not found`; confirm with the old binary). Absolute named arguments still work.
- Before the first change of directory, nothing differs from today.
- `Drop` and the end of the walk cannot restore an unknown directory: document it in `go_home`'s doc.
- Test (red first): a walker unit test under the `CWD` lock that removes its own starting directory, walks a directory, then names a relative file. Show red at `47a1e66`.

### Item 4 (L). AC3a assumes a non-zero `O_NOFOLLOW`

Make `a_file_swapped_for_a_symlink_before_open_is_symlink_not_followed` expect `symlink not followed` when `O_NOFOLLOW != 0` and `changed during the scan` when it is 0. No outside file is read either way. Mutant 5 (`O_NOFOLLOW` = 0 on macOS) must still be caught: by `o_nofollow_is_0x100_on_macos_and_the_bsds` and `open_entry_refuses_a_symlink_and_opens_a_file`. Show it.

### Constraints

- `test-before-implementation`: one red commit with the new tests (items 1, 2 where it can be red, and 3) and the item 4 change, then one green commit. Item 2's test passes at red (the behaviour is already there): say so.
- No other behaviour change. Re-run the AC1 `cmp` of `exif-audit --json fuzz/seeds tests` against an `origin/main` binary: identical.
- Re-plant mutants 1 and 2 (entry and return identity checks dropped) after your change, plus a new one: **the return skips the identity check after `..`** (and after the fallback). Each must turn a test red; name it, with counts.
- Re-run the AC5 racer 10 times in a row: report times and outside files (must be 0).
- `#![forbid(unsafe_code)]`; no new dependencies; the library, `tests/golden/` and `fuzz/` unchanged; `fuzz/Cargo.lock` unmodified.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Clippy also on latest stable: `rustup run stable cargo clippy --all-targets -- -D warnings`; report `rustup run stable rustc --version`.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, never pass `-m`.
- Scratch copies under `/private/tmp/claude-501/spec047-build2/`, each with its own `CARGO_TARGET_DIR`. When a CLI test must run a mutated binary, check the binary path it runs (the verifier found a copied target directory left the tests running the unmutated binary).

### Housekeeping

- Commit on `feat/spec-047-cli-walk-no-follow` and push; PR #89 picks it up. Commit messages end with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>". Never merge the PR.
- Write your handback under the `## Handback` heading that follows Return Criteria in this file. Do not replace or edit the brief above it.
- Leave `tokens_total` null with a note that the orchestrator records the harness figure.
- Leave `fuzz/Cargo.lock` unmodified by your runs, and `git status` clean at the end. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it before you report. Leave no background processes.

## Expected Deliverables

In this file's `## Handback`:
- the red and green SHAs;
- per item: the change, the test, its failure at red (quoted) and pass at green;
- the mutant re-plants with the catching tests and counts;
- the AC1 `cmp` result and the 10 racer runs;
- gate results: `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips, with the count), `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`, clippy on latest stable; PR #89's CI at the tip;
- any deviation.

## Out of Scope

- DEC-011 (already clarified), the library, `tests/golden/`, `fuzz/`.
- Any other change to the walk's design.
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

- **Branch / PR:** `feat/spec-047-cli-walk-no-follow`, PR #89 (not merged).
- **Commits:** red `65800a7`, green `a89f098`, handback commit: the tip of the branch (a file cannot name its own commit).
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** Yes, with the deviation below (AC2b and AC2c expectations change).

**Items**

1. **Item 1 (M), return by `..`.** `Walker` tracks where the working directory is (`Cwd::{Top, Level, Child, Elsewhere}`, replacing `at_top`). `return_to_top` goes `..` from a child, stays put (checks `.`) when the change into the child failed, and goes straight to the level's full path when the cwd is `Elsewhere` (a child that failed its entry check, or a dropped level). The identity check follows every way in (`..`, in place, fallback). `Level.id` is recorded for every level, named arguments included, so no path skips the check. Module docs updated; the README and CHANGELOG did not mention the limit (the CHANGELOG sentence is reworded under item 2).
   - Test `a_still_tree_whose_absolute_path_exceeds_the_path_limit_is_read_in_full` (walker unit test, `CWD` lock held, because it must change the process working directory; a `tests/cli.rs` test would need a child process). It builds, by relative steps only, a chain whose second-deepest label is `LIMIT - 12` bytes (LIMIT 4,096 on Linux, 1,024 elsewhere; names of 200 bytes, a last 1-byte directory, files `a` and `z` at every level), so the label is under the limit and the absolute path is over it, the verifier's shape. Cleanup is by relative steps too.
   - Red at `65800a7`: `2 entries are not files; the first is Some("i/o error")`. Green: pass. Checked on the binaries: a tree of the same shape (macOS, 1,024) gives exit 0, no failed entry, on both `origin/main` and the branch.
2. **Item 2 (L), permission exception.** CHANGELOG reworded: "unchanged, with one exception: a directory with read but no search permission is now one `failed` entry ... for the directory, where it used to be one per entry (exit 3 either way)", plus the `..` and unknown-start sentences. Test `a_directory_with_read_but_no_search_permission_is_one_failed_entry` in `tests/cli.rs` (mode `0o444`, two files, one `failed` entry `dir` / `permission denied`, exit 3; a drop guard restores the mode; root is detected by opening a file in the directory, then `skip()`, which is the existing loud skip and fails under `DIAMOND_EXIF_REQUIRE_CLI_FS=1`). **It passes at red** (the behaviour already exists), as the brief says.
3. **Item 3 (L), unknown starting directory.** `home: Option<PathBuf>` plus `moved: bool`. With `None`, once the walker has changed directory a relative named argument is `failed` / `not found` (the detail `origin/main` gives: confirmed with the old binary on a removed start directory); absolute ones work; before the first change nothing differs. `go_home`'s doc says an unknown directory cannot be restored. Test `a_relative_name_after_a_walk_is_not_found_when_the_starting_directory_is_gone`. Red at `65800a7`: `left: [..., "x.jpg file"]` vs `right: [..., "x.jpg failed:not found"]`. Green: pass. The binary: `x.jpg` reports `not found` exit 3 on both `origin/main` and the branch.
4. **Item 4 (L), AC3a without `O_NOFOLLOW`.** `a_file_swapped_for_a_symlink_before_open_is_symlink_not_followed` expects `SYMLINK` when `O_NOFOLLOW != 0` and `CHANGED` when it is 0 (`O_NOFOLLOW` is now `pub(crate)` for the test). Passes at red and green. Mutant 5 (`O_NOFOLLOW` = 0 on macOS) is still caught: `o_nofollow_is_0x100_on_macos_and_the_bsds` and `open_entry_refuses_a_symlink_and_opens_a_file` (2 of 37 bin tests red; cli 35 of 35 pass), and AC3a still passes under the mutant, as intended.

**Mutant re-plants** (each in its own copy and cold `CARGO_TARGET_DIR` under `/private/tmp/claude-501/spec047-build2/mut-*`, bin tests 37 and cli tests 35, run with the copy's own target directory so the CLI tests run the mutated binary):

| Mutant | Bin tests red | CLI tests red |
|---|---|---|
| 1 entry identity check dropped | `a_found_directory_swapped_before_entry_is_reported_changed` (1) | 0 |
| 2 return identity checks dropped (after `..` and after the fallback) | `a_level_swapped_and_its_child_moved_is_reported_changed_and_not_read` (1) | 0 |
| 3 (new) skip the check after `..` and after the fallback | same test (1) | 0 |
| 3a skip the check after `..` only | same test (1) | 0 |
| 3b skip the check after the fallback only | same test (1) | 0 |
| 5 `O_NOFOLLOW` = 0 | `o_nofollow_is_0x100_on_macos_and_the_bsds`, `open_entry_refuses_a_symlink_and_opens_a_file` (2) | 0 |

The racer cannot catch 1 to 3 (known from HANDOFF-121); the unit tests are their guards.

**AC1:** `exif-audit --json`, `--csv` and text over `fuzz/seeds tests`, `origin/main` binary vs branch binary: `cmp` identical for all three (4,610,199 / 1,478,068 / 2,221,902 bytes; exit 3 on both).

**AC5 racer** (`a_directory_swapped_for_a_symlink_during_the_scan_never_reads_outside_the_tree`, 200 runs each), 10 runs in a row: 2.77, 2.73, 2.77, 2.56, 2.62, 2.62, 2.56, 2.54, 2.76, 2.99 s; all passed, 0 outside files, 0 failed file entries (the test asserts both).

**Gates** (on green `a89f098` for the code; `just lint`, `just lint-no-allow` and clippy re-run after the last test edit): `just lint` ok; `just lint-fuzz` ok (clippy 0.1.100 pinned); `just lint-no-allow` ok; `just forbid-unsafe` ok; `just deny` and `just deny-fuzz` ok (licenses ok; the existing "unmatched license allowance" warning); `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`: 1,770 passed, 0 failed, 26 ignored (doc tests and the existing ignores), no skip; cli suite 35 of 35 and bin 37 of 37 re-run after the last edit; `just doc` ok; `just validate` ok (48 artifacts); `just cost-audit` ok; `cargo fmt --check` ok; clippy on latest stable (`rustc 1.100.1 (20ddd0171 2026-11-25)`) `-D warnings` ok. PR #89 CI at the tip: see the final report (read after the push).

### Cost self-report

- **Tokens (total):** 166,918, recorded by the orchestrator from the harness task-notification (`subagent_tokens`; 49 tool uses).
- **Estimated USD:** null
- **Duration (minutes):** 29, from the harness `duration_ms` 1,754,440.
- **Source of the number:** the harness task-notification `<usage>` block (basis `agent-result`).

### Drift and new artifacts

- **New decisions emitted:** none. DEC-011 not edited.
- **Deviations from spec:**
  1. **AC2b and AC2c change expectation, because the walker now returns by `..`.** When the level above is renamed aside and replaced by a symlink while the walker is in a child, `..` is still the checked level (now moved aside), so the walk reads the rest of that level from it, with no outside file read, where before it reported the level `changed during the scan`. Updated tests: `a_level_swapped_while_in_a_child_is_still_read_from_the_checked_directory` (was `..._is_reported_changed_and_not_read`) and `an_ancestor_swapped_before_a_file_open_reads_the_checked_directory` (no trailing `changed` entry for `a`). The original "reported changed, names unread" guarantee is kept for the case where `..` is not the level, by the new `a_level_swapped_and_its_child_moved_is_reported_changed_and_not_read` (the child is moved away and the level swapped for a symlink to an outside tree; the fallback reaches the outside tree and the identity check refuses it). This is consistent with DEC-011's clarified item 2 ("only when `..` is not that level ... does it fall back") but it is a visible change in what is reported under a race. Not a safety change: both read only checked directories. The orchestrator should confirm or reverse it.
  2. The first red commit had a long-path test whose label itself exceeded the path limit (so `origin/main` fails it too); I replaced it before pushing with the verifier's shape (label under the limit, absolute path over it). The local branch history was rewritten for that before any push; PR #89's history is only extended.
- **Follow-up work identified:** none.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   - The handoff says the `..` return keeps AC2a's result but does not say what happens to AC2b and AC2c, where the level (not the child) is the thing swapped; with `..` those no longer report `changed`. I had to decide and report it (deviation 1).

2. **Was there a constraint or decision that should have been listed but wasn't?**
   - "Still tree over the path limit" needed a precise shape: the label must be under the limit for `origin/main` to read it, so the test only fails at red for a tree whose absolute path, not its label, is over the limit.

3. **If you did this task again, what would you do differently?**
   - Build the long-path test against the `origin/main` binary first, to confirm the shape reads there, before writing the red commit.
