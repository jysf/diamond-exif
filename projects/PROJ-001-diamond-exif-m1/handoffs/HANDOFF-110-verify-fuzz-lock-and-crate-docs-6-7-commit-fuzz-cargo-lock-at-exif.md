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
  id: HANDOFF-110
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-043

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
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 40
  branch: claude/spec-043-verify3
  pr: 83
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Verifier subagent; it cannot read its own token count, so tokens_total is null and the orchestrator records the harness figure. Verdict APPROVED at 91a8836, with five L residual findings in the text check (R1-R5), none opened by this round, judged not worth another round."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-110: SPEC-043 punch-list fix, re-verify

## Delegation Summary

`claude-opus-5-5` (architect) hands the SPEC-043 punch-list fix to an independent `claude-opus-5-5` verifier.

HANDOFF-108 returned three low-severity items on PR #83:
1. A comment the `--locked` check does not recognise (tab-led in the recipe, YAML trailing in CI) can hide a missing flag.
2. A second, unlocked fuzz clippy after the locked one passes.
3. HANDOFF-107's handback is thin.

jysf asked for a fix round. The orchestrator did item 3 by transcribing the builder's evidence into HANDOFF-107 (commit `100a708`). One run of `claude-sonnet-5-5` fixed items 1 and 2 from HANDOFF-109 on `feat/spec-043-l1-l3`: red `bf31079`, green `a7cbf5c`, handback `d424542`.

You did not write this change. Review it cold. The round's change is `git diff 100a708 origin/feat/spec-043-l1-l3`; the whole PR is `git diff origin/main origin/feat/spec-043-l1-l3`.

**What the builder reported:**
- New `code_tokens` (whitespace tokens up to the first `#` token) and `cargo_args_are_locked` (`--locked` or `--frozen` before the first `--` token).
- Every matching CI line and every recipe invocation is checked, and at least one of each must exist.
- 11 mutants in the red-proof: the four new ones were accepted at red, and all are rejected at green.
- 37 `release_layout` tests; all gates green.
- `--frozen` accepted; the parser was not widened for `run: |` blocks or a split `PATH=` line.

**Read first:**
- `AGENTS.md` §15 "During verify".
- `guidance/toolchain-brief.md`.
- HANDOFF-108's `## Handback` (the punch list, with its mutants).
- HANDOFF-109 (the brief and its handback).
- HANDOFF-107's handback "Evidence" section (item 3).

## What to establish (evidence for each, not opinion)

1. **Items 1 and 2 are closed.** In scratch copies of the real `ci.yml` and `app.just`, run HANDOFF-108's two item-1 mutants and its CI and recipe item-2 mutants through the real function. Confirm every earlier mutant (HANDOFF-106 and HANDOFF-108) is still rejected and the real files pass. Then look for what the new tokenizer may have opened:
   - a `#` inside a token that is not a comment, such as a quoted string or a URL fragment;
   - `--locked` as part of a longer token;
   - a recipe invocation whose continuation ends in `\` followed by trailing whitespace;
   - a line `--` that is not the separator.

   A guard that rejects an equivalent correct form is a note; one that accepts a wrong form is a finding. Judge whether the residual risk is worth another round. The cargo `--locked` failure itself remains the real protection.
2. **Item 3.** HANDOFF-107's handback now carries the evidence its brief asked for. HANDOFF-109's handback carries what its own brief asked for.
3. **Red commit.** Judge whether `bf31079` meets `test-before-implementation`: the red-proof fails at red, listing exactly the four new mutants.
4. **Scope.** This round changed only `tests/release_layout.rs` and handoff and spec files. `src/`, `app.just`, `ci.yml` and `fuzz/Cargo.lock` are unchanged against `origin/main`, except the `src/lib.rs` doc change from HANDOFF-107.
5. **Gates on 1.90.0, and clippy on latest stable too:**
   - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (no skips);
   - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`.

   Report PR #83's CI state at the tip.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, **never pass `-m`**.
- Scratch copies with their own `CARGO_TARGET_DIR`s, under `/private/tmp/claude-501/spec043-verify3/`.

## Housekeeping

- Work on your own branch, `claude/spec-043-verify3`, from the PR tip. Commit only the handback, push it, and say so. Do not push to the feature branch. Return the worktree to `feat/spec-043-l1-l3` with `git status` clean.
- Leave `fuzz/Cargo.lock` unmodified. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it. Leave no background processes.

## Expected Deliverables

Exactly ONE verdict, written into `## Handback` with evidence per item above:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Leave `tokens_total` null with a note that the orchestrator records the harness figure.

## Out of Scope

- Changing the build (you report; you do not fix).
- STAGE-016's other specs.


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

- **Branch / PR:** verified PR https://github.com/jysf/diamond-exif/pull/83 (`feat/spec-043-l1-l3`) at `91a8836`; this handback is on `claude/spec-043-verify3`.
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** yes. HANDOFF-108 items 1, 2 and 3 are closed. The new tokenizer accepts no wrong form that the old check rejected. Five residual wrong forms are still accepted (findings R1 to R5 below). All of them were accepted before this round too, and I judge them not worth another round.
- **For `verify`:** ✅ **APPROVED at `91a8836`**. R1 to R5 are recorded as known limits of a text check, all L. The orchestrator may turn them into a punch list if jysf wants a fourth round. I do not recommend one.

Toolchains: 1.90.0 (`RUSTUP_TOOLCHAIN`) and stable 1.100.1 (clippy 0.1.100). just 1.58.0. ExifTool 13.55, run only by the test suite.

Scratch under `/private/tmp/claude-501/spec043-verify3/`, each copy with its own `CARGO_TARGET_DIR`:
- `red/` at `bf31079`;
- `mut/` at the tip `91a8836`;
- `old/` at `100a708`, the check before this round.

The mutant table is a throwaway test appended to `tests/release_layout.rs` in `mut/` and `old/` only. It runs 51 cases through the real `fuzz_clippy_locked_problems`, each built from the real `ci.yml` and `app.just`. Running it on both copies shows what the round changed. Gates ran in this worktree.

**1. Items 1 and 2 are closed.**
- **The four HANDOFF-108 mutants** are each rejected at the tip and each accepted at `100a708`:
  - CI `--all-targets # --locked`;
  - recipe `--all-targets<TAB># --locked`;
  - a second unlocked CI `run:` after the real one;
  - a second unlocked `PATH=... cargo +stable clippy` invocation after the real one.
- **Every earlier mutant is still rejected:**
  - CI and recipe `--locked` after `--`;
  - the flag dropped from CI and from the recipe;
  - `--locked` only on the `clippy --version` probe;
  - the recipe's ` # --locked` trailing comment and whole-line `# --locked` comment;
  - `--locked` or `echo --locked` on a recipe line after the invocation;
  - `--` on its own continuation line, with `--locked` after it;
  - a `# note \` line in the middle of the continuation;
  - a second unlocked CI step or recipe invocation placed before the real one;
  - `--locked` only in a CI step `name:`.
- **The real files pass.** Correct forms still accepted:
  - the recipe on one line;
  - `--locked` on its own continuation line, or on the `PATH=` line;
  - a tab between arguments;
  - a real trailing comment after a locked command;
  - `--frozen` in CI and in the recipe. This one is new: it was rejected at `100a708`.
- **What the tokenizer might have opened.** Each case is a scratch mutant through the real function:
  - *A `#` inside a token that is not a comment.* `--config 'x="a#b"'` and `--config http://x/y#frag` before `--locked` are accepted, which is right. A quoted value containing ` #`, such as `--config 'a #b' --locked`, is rejected although correct. **Note**, newly rejected by this round.
  - *`--locked` inside a longer token.* `--locked=true`, `--lockedx` and `x--locked` are now rejected; all three were accepted at `100a708`. A quoted `"--locked"` is rejected although the shell passes `--locked`. **Note**, newly rejected.
  - *A continuation `\` followed by trailing whitespace.* The check accepts it: `\` is its own token, so the next line, which has `--locked`, is joined. In reality, just 1.58.0 refuses the whole justfile ("recipe line has extra leading whitespace"; tested with a scratch justfile). That is a loud failure, not a silent drop. **Note.**
  - *A `--` that is not the separator,* such as `--target-dir -- --locked -- -D warnings`. It is rejected, because the check stops at the first `--`. That is the safe direction. **Note.**
- **Residual wrong forms, still accepted.** Each one was also accepted at `100a708`:
  - **R1 (L).** A shell comment glued to an operator: `--all-targets;# --locked`, in CI and in the recipe. YAML does not see ` #`, so the shell gets `;` and then a comment. The token `--all-targets;#` does not start with `#`.
  - **R2 (L).** `--locked` in another command on the same line: `...; echo --locked` (CI and recipe) and `echo --locked && cargo clippy ...` (CI).
  - **R3 (L).** `--locked` inside a quoted value: `--features ' --locked '`.
  - **R4 (L).** A second, unlocked CI fuzz clippy that does not contain the exact substring `clippy --manifest-path fuzz/Cargo.toml`:
    - arguments reordered (`clippy --all-targets --manifest-path fuzz/Cargo.toml`);
    - `--manifest-path=fuzz/Cargo.toml`;
    - `cd fuzz && cargo clippy`.

    A `run: |` block with an unlocked second line is now rejected; it was accepted at `100a708`.
  - **R5 (L).** A second, unlocked recipe invocation that does not start with a `PATH=` token containing `cargo +stable clippy`:
    - no `PATH=` prefix;
    - a just `@PATH=` or `-PATH=` prefix;
    - `cargo clippy` without `+stable`.

  R1 to R3 need shell parsing; a whitespace tokenizer cannot close them. R4 and R5 are the item-2 class in spellings the matcher does not recognise.
- **Judgement.** Every residual is a deliberate-looking edit, not a likely accident. Anyone adding a second fuzz clippy would copy the locked line. The locked command that is present still runs and fails on a stale lock. If the orchestrator wants R4 and R5 closed cheaply, one fix would do it: treat every `ci.yml` line, and every `lint-fuzz` recipe line other than the probe, that contains both `clippy` and `fuzz` as an invocation to check. That would not reach R1 to R3. I do not recommend a round for it.

**2. Item 3, the handback records.**
- HANDOFF-107's handback now has an "Evidence" section, transcribed by the orchestrator. It covers everything its "Expected Deliverables" asks for:
  - the red and green SHAs (`dc681d4`, `afaf06a`);
  - each mutant's result at red and at green, including the two already rejected at red and the L2 duplicate-entry case;
  - the test count (37, from 36);
  - the `src/` diff (the old and new `src/lib.rs` sentence);
  - what L3 was checked against;
  - the gate results;
  - deviations.

  The only leftover is cosmetic: its `For verify:` line is still the template placeholder. That line is not applicable to a build handoff.
- HANDOFF-109's handback carries everything its brief asked for:
  - the red and green SHAs;
  - an 11-row mutant table, giving each mutant's red and green result;
  - the `release_layout` count (37);
  - the `--frozen` choice (accepted);
  - all the listed gates;
  - deviations (a lost first gate run, which it reran).
- The facts I checked hold:
  - 37 `release_layout` tests at the tip;
  - the red-proof message at `bf31079`;
  - `--frozen` is accepted;
  - `run: |` blocks and a split `PATH=` line are still rejected.

**3. Red commit.** `bf31079` meets `test-before-implementation`.
- It changes only `tests/release_layout.rs`, adding 34 lines: the four mutants and nothing else.
- `git diff bf31079 a7cbf5c` touches only the doc comment and body of `fuzz_clippy_locked_problems`, plus the new `code_tokens` and `cargo_args_are_locked`. The red-proof body is identical between the two commits.
- At `bf31079` (1.90.0), `cargo test --test release_layout` gives 36 passed and 1 failed. The failing test is `red_proof_fuzz_clippy_locked_check_rejects_mutants`, with exactly: `mutants accepted: ["CI: flag removed, YAML trailing comment left", "CI: second, unlocked fuzz clippy after the real one", "recipe: flag removed, tab-led trailing comment left", "recipe: second, unlocked invocation after the real one"]`.

**4. Scope.**
- `git diff --name-only 100a708 91a8836` lists only these files:
  - `tests/release_layout.rs`;
  - HANDOFF-109 and HANDOFF-110;
  - the SPEC-043 spec.
- Against `origin/main` (`d8c6ca1`), these are unchanged (`git diff --quiet` exit 0): `app.just`, `.github/workflows/ci.yml` and `fuzz/Cargo.lock`.
- `src/` differs only in `src/lib.rs`, the 7-line doc change from HANDOFF-107.
- SPEC-043 front matter:
  - cycle is `verify`;
  - the HANDOFF-109 session records 110,685;
  - the totals are right: 516,615 + 110,685 = 627,300, over 5 sessions.

  Cosmetic: that session's `notes` begins "tokens_total is null on purpose" while its `tokens_total` is 110685. It means the handback's field, not this one. HANDOFF-109's own front-matter note is worded correctly.
- No new `DEC-*` is needed.

**5. Gates.** These ran at `91a8836` on 1.90.0 unless noted, and every one exited 0:
- `just lint`, `just lint-fuzz` (clippy 0.1.100, `--locked`), `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`:
  - 47 `test result: ok` lines, 1,723 passed, 0 failed;
  - no oracle SKIP line; the only `skip` matches are test names;
  - 25 ignored, all designed: `tools::tests::env_limit_child` ×24, run by its parent, and `largest_output_at_the_caps_is_measured`;
  - `release_layout`: 37 passed;
- `just doc`, `just validate` (48 artifacts; 206 parse), `just cost-audit`, `cargo fmt --check`;
- stable 1.100.1: `just lint` (`cargo clippy --all-targets -- -D warnings`) and `just lint-fuzz`.

After the runs, `fuzz/Cargo.lock` shasum was `1992c9d7…`, the same as `origin/main`, and `git status --porcelain` was empty.

**PR #83 CI at `91a8836`:** OPEN, MERGEABLE. 27 of 28 checks were SUCCESS. `rust / test (with pinned ExifTool, oracle REQUIRED)` was still pending when this was written. None had failed.

### Cost self-report

- **Tokens (total):** null. A subagent cannot read its own token count; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 40
- **Source of the number:** harness report, recorded by the orchestrator

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the builder. The verifier reports residual findings R1 to R5 with an APPROVED verdict, by the handoff's "judge whether the residual risk is worth another round".
- **Follow-up work identified:** optional only. Close R4 and R5 by matching on `clippy` plus `fuzz` instead of one exact spelling. No new spec.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff calls a wrong form accepted "a finding" and also asks me to judge whether the residual risk is worth a round. It does not say which verdict follows when the findings are real but not worth a round. I chose APPROVED, with the findings listed.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — A stated limit for this check. A text check over shell and YAML cannot be complete, short of a shell parser. Saying "guards the likely accidents, not deliberate evasion" would stop the rounds from chasing spellings.

3. **If you did this task again, what would you do differently?**
   — The same. Run the identical mutant table against the check before the round and after it, so "opened by the tokenizer" is measured, not argued. Start the gates in the background first.
