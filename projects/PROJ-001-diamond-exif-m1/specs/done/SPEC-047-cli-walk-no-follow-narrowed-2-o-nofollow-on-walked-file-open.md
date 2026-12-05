---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-047
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: L             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: punch-list  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, punch-list, punch-list, punch-list]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-016
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-011, DEC-010]
  constraints: [test-before-implementation, no-new-top-level-deps-without-decision]
  related_specs: [SPEC-016]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-016's <capability>". Optional; null is acceptable.
value_link: "Closes review finding #2: a symlink swapped into a walked tree during a scan can no longer make exif-audit read a file outside the tree (763 of 3,000 racing runs before, 0 in the design prototype)."

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 600000          # M: walker rewrite with hook tests, racer test, docs; build plus one verify
  sessions:
    - cycle: build
      handoff: HANDOFF-121
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 284569
      estimated_usd: null
      duration_minutes: 42
      recorded_at: 2026-12-04
      notes: "tokens_total 284,569 recorded by the orchestrator from the harness task-notification <usage> subagent_tokens (132 tool uses). duration_minutes 42 is the harness duration_ms 2,503,465 / 60,000, rounded; the builder had estimated 330."
    - cycle: verify
      handoff: HANDOFF-122
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 198972
      estimated_usd: null
      duration_minutes: 16
      recorded_at: 2026-12-04
      notes: "tokens_total 198,972 recorded by the orchestrator from the harness task-notification <usage> subagent_tokens (65 tool uses). duration_minutes 16 is the harness duration_ms 972,856 / 60,000, rounded; the verifier had estimated 60. Verdict PUNCH LIST at 47a1e66: 1 M, 3 L."
    - cycle: build
      handoff: HANDOFF-123
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 166918
      estimated_usd: null
      duration_minutes: 29
      recorded_at: 2026-12-04
      notes: "tokens_total 166,918 recorded by the orchestrator from the harness task-notification <usage> subagent_tokens (49 tool uses). duration_minutes 29 is the harness duration_ms 1,754,440 / 60,000, rounded."
    - cycle: verify
      handoff: HANDOFF-124
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 202792
      estimated_usd: null
      duration_minutes: 15
      recorded_at: 2026-12-04
      notes: "tokens_total 202,792 recorded by the orchestrator from the harness task-notification <usage> subagent_tokens (82 tool uses). duration_minutes 15 is the harness duration_ms 910,412 / 60,000, rounded; the verifier had estimated 50. Verdict PUNCH LIST at c2a5f93: 2 L (starting-directory residuals of item 3)."
    - cycle: build
      handoff: HANDOFF-125
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 115541
      estimated_usd: null
      duration_minutes: 25
      recorded_at: 2026-12-04
      notes: "tokens_total 115,541 recorded by the orchestrator from the harness task-notification <usage> subagent_tokens (32 tool uses). duration_minutes 25 is the harness duration_ms 1,490,744 / 60,000, rounded; the builder had estimated 40."
    - cycle: verify
      handoff: HANDOFF-126
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 177920
      estimated_usd: null
      duration_minutes: 17
      recorded_at: 2026-12-04
      notes: "tokens_total 177,920 recorded by the orchestrator from the harness task-notification <usage> subagent_tokens (61 tool uses). duration_minutes 17 is the harness duration_ms 1,039,621 / 60,000, rounded; the verifier had estimated 20. Verdict PUNCH LIST at 5fde21a: 2 L (the starting directory re-entered by path)."
    - cycle: build
      handoff: HANDOFF-127
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 170077
      estimated_usd: null
      duration_minutes: 26
      recorded_at: 2026-12-04
      notes: "tokens_total 170,077 recorded by the orchestrator from the harness task-notification <usage> subagent_tokens (131 tool uses). duration_minutes 26 is the harness duration_ms 1,535,050 / 60,000, rounded."
    - cycle: verify
      handoff: HANDOFF-128
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 153779
      estimated_usd: null
      duration_minutes: 18
      recorded_at: 2026-12-04
      notes: "PUNCH LIST at 83cd7c9, 1 L: before any walk, go_home still re-enters the start by path and named ignores the mismatch (outside x.jpg read 100/100; origin/main not found). tokens_total 153,779 recorded by the orchestrator from the harness task-notification <usage> subagent_tokens (61 tool uses); duration_minutes 18 is the harness duration_ms 1,059,208 / 60,000, rounded; the verifier had estimated 20."
  totals:
    tokens_total: 1470568
    estimated_usd: 0.00
    session_count: 8
shipped_at: 2026-12-04
---

# SPEC-047: CLI walk closed against symlink swaps (#2): a directory-relative walk with identity checks, `O_NOFOLLOW` on walked file opens; DEC-011 amendment

## Context

Review finding #2 (STAGE-016, PROJ-001).
- **How the walk works today:** `src/bin/exif-audit/walk.rs` checks each entry with `symlink_metadata` and then lists it (`fs::read_dir(&dir)`) or hands its path to `read.rs`, which opens it by path (`read_file`). Every use resolves the whole path again.
- **The race:** swapping a walked directory, or any directory above it, for a symlink between the check and the use redirects the scan outside the tree.
- **Measured at design** on macOS at `1db2414`, release build. The racer `/private/tmp/claude-501/spec047-design/race.py` toggles a tree between a directory and a symlink to an outside tree with the same names; only the outside files are JPEGs. Over 3,000 runs per case:

  | Case | Runs with an outside file | Outside files |
  |---|---|---|
  | Directory swap (`root/sub`) | 763 | 2,374 |
  | Ancestor swap (`root2/a`, files in `a/sub`) | 178 | 643 |
  | Per-file swap | 0 | 0 |

  The per-file case shows 0 here only because this racer is slow; the SPEC-016 verifier measured 18 in 1,500.
- **What is already decided:** DEC-011's 2026-11-07 amendment item 3 accepts only the file-swap window (question `cli-symlink-swap-window`).
- **Why the frame changed:**
  - The frame said "narrowed", because std has no fd-based directory API.
  - At design, a prototype walked with the process working directory as the directory handle. It changes into each directory, checks the device and inode numbers of `.`, and lists and opens names relative to it.
  - Results:
    - 0 outside files in all three cases over 3,000 runs each;
    - JSON output byte-identical to `1db2414` over the 5,602 files of `fuzz/seeds` and `tests`.
  - jysf chose to close the race this way (2026-12-04), instead of the narrowed design.
- **The prototype** is at `/private/tmp/claude-501/spec047-design/cwd/src/bin/exif-audit/{walk,read,main}.rs`. It is a sketch to learn from, not to copy: it has no tests, no hook, and no non-Unix fallback.

## Goal

A directory found in a walk, or any directory above a walked entry, swapped for a symlink at any moment can no longer make `exif-audit` read a file outside the tree. On an unchanging tree, labels, order and output are unchanged. Named paths are still followed. There is no new dependency and no `unsafe`. DEC-011 states the rule and its limits.

## Inputs

- **Files to read:**
  - `src/bin/exif-audit/walk.rs`, `read.rs`, `main.rs` (the loop at about line 95), `exit.rs`;
  - `tests/cli.rs`: the symlink, FIFO and loop tests at about lines 740 to 840, and the helpers in `tests/support/cli_tree.rs`.
- **Decisions:**
  - DEC-011: part 3 "Symlinks", part 4 (the closed list), the 2026-11-07 amendment item 3, and the 2026-12-04 amendment (proposed, normative once accepted).
  - DEC-010: failure wording.
- **Questions:** `cli-symlink-swap-window` (answered by this spec).

## Outputs

- **`src/bin/exif-audit/walk.rs`:**
  - The walker owns the process working directory while it runs. It captures the starting directory in `new`, returns to it before each named argument, and returns to it when the walk ends, including on `Drop`.
  - Each `Level` records its label, the path used to return to it, and its identity: `Option<(u64, u64)>`, device and inode, from `std::os::unix::fs::MetadataExt` under `cfg(unix)`, and `None` elsewhere. Identities compare unequal only when both are `Some` and differ.
  - **Entering a directory found in a walk:**
    1. `set_current_dir(name)`, relative to the checked level;
    2. compare `metadata(".")` with the `symlink_metadata(name)` identity;
    3. on a match, list `.`;
    4. on a mismatch, report the label failed with `changed during the scan`, and push no level.
  - **Entering a named directory:** followed, as today. Resolve it from the starting directory, then record the identity of `.` after the change.
  - **Returning to a level after its child:** `set_current_dir` to the level's path, then compare with the recorded identity. On a mismatch, report the level's label failed with `changed during the scan` and drop its remaining names.
  - **A walked regular file is opened by the walker:**
    - `read::open_entry(name)`, relative, with `O_NONBLOCK | O_NOFOLLOW`;
    - the handle's metadata must be a regular file with the walk's identity;
    - `Item::File` carries the open `File`.
  - **When the walked file's open or check fails:**
    - the open fails and `symlink_metadata(name)` now shows a symlink: `symlink not followed`;
    - any other open error: `io_failure` as today;
    - the handle is not a regular file: `not a regular file`;
    - the identity differs: `changed during the scan`.
  - **A named regular file** is opened by the walker too (followed, `O_NONBLOCK`), with the regular-file check on the handle.
- **`src/bin/exif-audit/read.rs`:**
  - Add `O_NOFOLLOW`, typed per target beside `O_NONBLOCK`, with the same comment style:
    - `0x100`: macOS, iOS, FreeBSD, OpenBSD, NetBSD, DragonFly;
    - `0o400000`: Linux x86, x86-64, RISC-V 64;
    - `0o100000`: Linux ARM, AArch64;
    - `0`: any other target.
  - Add `CHANGED: &str = "changed during the scan"`. Add it to `CLOSED_LIST` (now 9) and to the module docs.
  - Split `read_file` into the walker's opens and `read_open(file: File, max_size) -> Loaded`. The sniff-first and size-cap logic stays as it is, applied to the handle.
- **`src/bin/exif-audit/main.rs`:** `Item::File(file) => read::read_open(file, opts.max_size)`. Nothing else in the binary uses a relative path while the walk runs; confirm with a grep and state it in the handback.
- **`README.md`:** the CLI walk sentence (about line 97) and the privacy paragraph (about line 134) say that the walk works inside each directory and that a symlink swapped in during the scan is not followed; they also name the new detail. If `--help` text lists the failure texts or the symlink rule, update it the same way.
- **`CHANGELOG.md` `[Unreleased]`:** a Fixed entry with the before and after race figures from this spec's measurement, and the new detail text under Changed.
- **`guidance/questions.yaml`:** `cli-symlink-swap-window` → `status: answered`, with a note pointing to DEC-011's 2026-12-04 amendment and SPEC-047.
- **Not modified:** the library (`src/` outside `src/bin/exif-audit/`), `tests/golden/`, `fuzz/` (the `cli_args` target covers parsing only), `Cargo.toml` dependencies.

## Acceptance Criteria

- [ ] **AC1. Unchanged on a still tree.** Every existing `tests/cli.rs` test and every bin unit test passes, with only the edits named in Failing Tests: the closed list goes from 8 to 9, and types change where `Candidate` or `Item` lose `Clone`/`Eq`. Among them, `symlink_in_a_walk_is_reported_not_followed`, `named_symlink_is_followed` and `symlink_loop_does_not_hang` are unchanged. In the handback, report a `cmp` of `exif-audit --json fuzz/seeds tests` output between `origin/main` and the branch: it must be identical.
- [ ] **AC2. Directory checks, deterministic.** Through a test-only hook (Notes), each swap below, made at the named point, produces no `container: jpeg` entry (no outside file read) and the stated failure:
  - (a) a found directory swapped for a symlink to an outside tree after its `symlink_metadata` and before the change into it: the directory label fails `changed during the scan`.
  - (b) the level above swapped while the walker is inside a child, before it returns: no outside file is read. *(Revised 2026-12-04 after the HANDOFF-122 verify, with DEC-011's clarified item 2: the walker returns by `..`.)* If `..` is still the checked level (the level was renamed aside and a symlink put in its place), the rest of the level is read from that checked directory, under its labels. If `..` is not the level (the child was moved too) and the full-path fallback does not match, the level fails `changed during the scan` and none of its remaining names is read.
  - (c) an ancestor two levels up swapped after a file's `symlink_metadata` and before its open: the file is read from the checked directory. Its result is the in-tree file's, because the walker's working directory is the checked directory, not the path.
  - (d) a directory swapped after the change into it and before the listing: the listing is of the checked directory. The swapped-in tree's extra name `only-outside.jpg` never appears as a label.
- [ ] **AC3. File checks, deterministic.** Through the hook, at the point after `symlink_metadata` of a walked regular file and before its open:
  - (a) the file is replaced by a symlink to an outside JPEG: `symlink not followed`;
  - (b) the file is replaced by a different regular file: `changed during the scan`;
  - (c) the file is replaced by a FIFO: `not a regular file`, with no hang.
- [ ] **AC4. `O_NOFOLLOW` really is the flag.** On every `cfg` with a non-zero constant (run on macOS and Linux x86-64 in CI), `open_entry` of a symlink to a regular file fails, and `open_entry` of a regular file succeeds. Test names state the platform.
- [ ] **AC5. Racer regression (integration).** In `tests/cli.rs`, `cfg(unix)`, a racer thread toggles `root/sub` between a directory and a symlink to an outside tree of JPEGs with the same names, while the test runs the release or debug binary 200 times on `root`. No run reports a `jpeg` entry. The test must fail at `origin/main`'s walker (the red commit shows it): at design, 763 of 3,000 runs. It finishes in under 30 s.
- [ ] **AC6. Named paths still followed.** A named symlink to a directory is walked, and a named symlink to a file is read (`named_symlink_is_followed`). A relative named path is resolved from the starting directory even after a previous argument's walk: a test with two relative arguments, the first a directory with subdirectories.
- [ ] **AC7. Working directory restored.** After a `Walker` is driven to the end, and after one is dropped part-way, `std::env::current_dir()` equals the value before `new` (unit tests, under the shared lock).
- [ ] **AC8. Docs and decisions.**
  - DEC-011's 2026-12-04 amendment is accepted before the red commit. If jysf changes it, the build follows the accepted text.
  - The README, CHANGELOG and `--help` changes are as in Outputs.
  - `cli-symlink-swap-window` is answered.
  - Every line of the closed list matches between `read.rs`, DEC-011 part 4 as amended, and README.

## Failing Tests

Written into the red commit before any `src/` change. Names are binding; bodies are the builder's.

- **`tests/cli.rs`:**
  - `a_directory_swapped_for_a_symlink_during_the_scan_never_reads_outside_the_tree` (AC5). The racer and 200 runs; assert no `"container":"jpeg"` in any run, and report the number of runs that had a `failed` entry.
  - `relative_named_paths_resolve_from_the_starting_directory_after_a_walk` (AC6). Two relative arguments; the second is a file beside the first directory.
- **`src/bin/exif-audit/walk.rs` `#[cfg(test)] mod tests`, under the shared lock:**
  - `a_found_directory_swapped_before_entry_is_reported_changed` (AC2a)
  - `a_level_swapped_while_in_a_child_is_still_read_from_the_checked_directory` and `a_level_swapped_and_its_child_moved_is_reported_changed_and_not_read` (AC2b as revised; they replaced the original `a_level_swapped_while_in_a_child_is_reported_changed_and_not_read` in HANDOFF-123)
  - `an_ancestor_swapped_before_a_file_open_reads_the_checked_directory` (AC2c)
  - `a_directory_swapped_before_listing_lists_the_checked_directory` (AC2d)
  - `a_file_swapped_for_a_symlink_before_open_is_symlink_not_followed` (AC3a)
  - `a_file_replaced_before_open_is_reported_changed` (AC3b)
  - `a_file_swapped_for_a_fifo_before_open_is_not_a_regular_file` (AC3c)
  - `the_working_directory_is_restored_after_a_full_and_a_partial_walk` (AC7)
- **`src/bin/exif-audit/read.rs` tests:**
  - `open_entry_refuses_a_symlink_and_opens_a_file` (AC4), under `cfg` for the targets with a non-zero constant;
  - the closed-list tests updated to 9 texts.

At red: the hook point and `open_entry` may exist as stubs that keep today's behaviour, so the tests compile and fail for the stated reason. Name each failing assertion in the handback.

## Non-Goals

- **Following symlinks inside walks, or a `--follow-symlinks` option** (DEC-011 part 6).
- **Closing the window for named paths.** They are followed on purpose.
- **Windows-specific identity**, which std has not stabilised, and any non-Unix release target.
- **Defending against device and inode reuse.** DEC-011 names it as a limit.
- **Parallel scanning**, or any other change to output, order, exit codes or the report.
- **Library changes; STAGE-016's other work.**

## Notes for the Implementer

- **The hook.** Add a `#[cfg(test)]` field on `Walker`: `hook: Option<Box<dyn FnMut(Point, &Path)>>`, where `Point` is an enum of the named points:
  - `BeforeEnter(name)`;
  - `BeforeReturn(level label)`;
  - `BeforeList`;
  - `BeforeOpen(name)`.

  The walker calls it with the relative name or label. The field is compiled out of non-test builds. Do not add a runtime switch, an environment variable, or a feature for it.
- **The shared lock.** The process working directory is global, so every in-process test that constructs a `Walker`, or relies on the working directory, holds one `static CWD: Mutex<()>`, recovering from poisoning. Grep the bin's tests for any relative-path use outside the walker and say what you found. `tests/cli.rs` runs the binary as a child process and is unaffected.
- **Identity on non-Unix.** `fn identity(m: &Metadata) -> Option<(u64, u64)>`: under `cfg(unix)`, `Some((m.dev(), m.ino()))`; otherwise `None`. A `None` never reports `changed`. Keep the code compiling on non-Unix (`cargo check --target` is not required; a `cfg` review is enough), but do not add Windows CI.
- **Unwrapping.** The five-lint deny set and `forbid(unsafe_code)` apply. The prototype's `self.stack[...]` and `len() - 1` must become `last()`/`get()` and checked arithmetic.
- **Reading the code.** `read_open` keeps the existing comments about the sniff and the size cap. Keep `walk.rs` and `read.rs` as the only `std::fs` code of the binary (their module docs say so), and update those module docs to describe the directory-relative walk.
- **Racer test timing.** Use the built binary (`env!("CARGO_BIN_EXE_exif-audit")`) and a racer thread that stops on a flag. Rename-based toggling, as in the design racer:
  1. `rename(sub, hold)`;
  2. `symlink(outside, sub)`;
  3. `remove_file(sub)`;
  4. `rename(hold, sub)`.

  Tolerate `not found` failures in runs.

## Mutant classes the guards must reject

Verify judges against this list. A fault outside it is a note unless it shows an outside file read, a wrong label, a hang or a panic.

1. **The entry check is dropped:** no identity check after entering a found directory. AC2a, AC5.
2. **The return check is dropped:** no identity check when returning to a level. AC2b.
3. **Files are opened by label path, not by relative name.** AC2c, AC5.
4. **The listing is by label path, not `.`.** AC2d.
5. **`O_NOFOLLOW` is 0 on macOS or Linux x86-64.** AC4. AC3a then reports `changed during the scan` instead.
6. **The file identity check is dropped.** AC3b.
7. **The handle's regular-file check is dropped.** AC3c.
8. **The working directory is not restored before a named argument.** AC6.
9. **The working directory is not restored at the end or on drop.** AC7.
10. **Named paths are no longer followed.** AC6, `named_symlink_is_followed`.

---

## Reflection

*Appended during **ship**.*

1. **What would I do differently next time?**
   — List the states the design creates, not only the faults it guards. Making the walker own the process working directory created a new state, the starting directory, and the design never listed its edge cases. The mutant list of 10 covered the walk itself, and every verify confirmed it: the race was closed at the first build. But each verify found the next starting-directory case that gave a wrong record:
   - a path over the limit on return (M);
   - a deleted starting directory;
   - an unsearchable starting directory;
   - a starting directory swapped after a walk;
   - a starting directory swapped before any walk.

   That took four verify rounds and three builder rounds. The orchestrator fixed the last item directly: `04fd70a` red, then `5867afd` green. At design, a table of the starting directory's cases (present, deleted, unsearchable, unsearchable ancestor, over the limit, swapped before or after a walk), each with the record `origin/main` gives, would have closed this in one build. Cost: 1,470,568 tokens against a 600,000 estimate; the rounds after the first verify took 987,027.

2. **Does any template, constraint, or decision need updating?**
   — DEC-011's 2026-12-04 amendment was clarified twice during build, with jysf's choices recorded in the text:
   - return by `..`;
   - the permission exception;
   - the starting-directory limits, in item 4.

   I recorded a new lesson, `design-must-tabulate-the-state-it-introduces` (N=1, watch), in `guidance/signals.yaml`.

3. **Is there a follow-up spec I should write now before I forget?**
   — No spec. These are cleanup notes for STAGE-016's close:
   - each starting-directory fault is caught by only one unit test, and no `tests/cli.rs` test covers the starting directory (HANDOFF-128 note);
   - mutant 1 (the entry check dropped) has the deterministic AC2a test as its only reliable guard; the racer catches it by chance.

4. **Where was the worst defect caught?**
   — verify

5. **What can a user do now that they couldn't before?**
   — Before: a directory, or a directory above a walked file, swapped for a symlink during an `exif-audit` scan made it read files outside the tree. That happened in 763 of 3,000 racing runs, and 178 of 3,000 for an ancestor swap, on macOS at `1db2414`. After: 0 of 3,000 in each of the three cases (directory, ancestor and file), measured against the shipped walk by two independent verifiers. Output on an unchanging tree is byte-identical to before over 5,602 files, apart from the exceptions DEC-011 names.
