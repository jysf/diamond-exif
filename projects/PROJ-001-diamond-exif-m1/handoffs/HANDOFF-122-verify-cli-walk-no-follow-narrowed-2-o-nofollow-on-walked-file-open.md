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
