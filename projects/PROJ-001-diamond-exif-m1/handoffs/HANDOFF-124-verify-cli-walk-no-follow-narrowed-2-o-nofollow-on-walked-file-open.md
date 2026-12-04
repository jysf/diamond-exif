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
