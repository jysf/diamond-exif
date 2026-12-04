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
