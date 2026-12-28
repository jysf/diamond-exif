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
  id: HANDOFF-248
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-28
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-088

project:
  id: PROJ-001
  stage: STAGE-021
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
  duration_minutes: null
  branch: spec/harness-empty-keep
  pr: "jysf/diamond-exif#136"
  completed_at: 2026-12-28         # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are recorded by the orchestrator from the agent result."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-248: Rewrite JPEG harness ignores empty kept ranges (SPEC-088) (re-verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-088 to an independent
`claude-opus-5-5` (verifier) for a **re-verify** after one punch item.
You did not write this code, and you are not the agent that wrote the
punch list. Judge the branch against the spec. Return exactly one
verdict:
- ✅ **approved**;
- ⚠ **punch list**: numbered, each with file:line and what would make it
  pass;
- ❌ **rejected**: the design is wrong, and why.

- **Branch:** `spec/harness-empty-keep`, draft PR jysf/diamond-exif#136.
- **Commits to judge:**
  - the build's code: `328da281` (red), `22d9dd8d` (green) and
    `2a77a074` (docs);
  - the punch-list fix: `5db95118`, a change to `tests/fuzz_layout.rs`
    only.

  Every other commit on the branch is a handoff or cost record.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-088-rewrite-jpeg-harness-ignores-empty-kept-ranges.md`.
     "The rule" and the ACs are what you check;
  3. the first verify's `## Handback` in
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-247-verify-rewrite-jpeg-harness-ignores-empty-kept-ranges.md`.
     Its punch item: mutation M3 stayed green, because `check_input`'s
     guards accept a library refusal against any prediction;
  4. `git diff 57cc9a42..HEAD -- src/ fuzz/ tests/ docs/ CHANGELOG.md`.

## What to check

1. **The punch item is closed.**
   - `jpeg_harness_ignores_an_empty_kept_thumbnail` asserts
     `rewrite_invariants::predict` is `Pred::Ok { .. }` for the empty
     case and `Pred::EntryRefused` for the one-byte case, along with the
     library's answers and `check_input`.
   - Rerun these mutations in `fuzz/shared/rewrite_invariants.rs`. Revert
     each one, then run `cargo test --test fuzz_layout`:
     - M1: remove the `retain`. The empty case and the replay must go
       red.
     - M3: change the `retain` to keep only ranges longer than 1 byte.
       The one-byte case must go red.
2. **Your own mutation.** Design at least one more change, to the
   harness or to the test, that a careless fix might make. Report
   whether the test catches it.
3. **Nothing else moved.**
   - `src/` is unchanged from `57cc9a42`.
   - `fuzz/shared/` differs from `57cc9a42` only by the `retain` and its
     comment.
   - The regression file has SHA-1
     `0e4bbff1d93054788c54f1bf47f7c61e3344d5ff` and is 4,913 bytes.
   - `fuzz/Cargo.lock` is unmodified.
4. **Gates.**
   - `cargo test --test fuzz_layout` passes in full.
   - `cargo fmt --check` and clippy are clean.
   - `cargo +nightly-2026-07-11 fuzz run rewrite_jpeg <the regression file>`
     exits 0.
5. **CI.** Read the runs on the branch tip once with
   `gh run list --commit <sha>`. List every run with its conclusion. Do
   not poll; if CI is still going, say so.

You need not rerun the full suite or repeat the first verify's checks on
the diagnosis, the test's layout, or the docs.

## Housekeeping

- Put `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"` in
  every shell call.
- Clippy: `cargo +stable clippy --all-targets --all-features -- -D warnings`.
- macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
  Use absolute paths, and never `cd` to the main repository.
- Do mutations in the worktree and revert each one with
  `git checkout -- <file>`.
- When you finish, `git status --short` must be empty apart from your
  handback edit.
- If you fuzz, never put a `fuzz/seeds/` directory first.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
- Never merge, mark the PR ready, enable auto-merge, or dispatch or
  cancel any workflow.
- End commit messages with
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `verdict`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#136"` and `completed_at`;
   - leave `tokens_total: null` and `duration_minutes: null`, with a note
     that the orchestrator records both.
2. Fill the `## Handback` section:
   - the verdict, on its own line;
   - the evidence for each of the five checks, including each mutation
     and its result;
   - a punch list, if there is one.
3. Commit the handoff alone, and push `spec/harness-empty-keep`. Do not
   run `advance-cycle`: the orchestrator records the verdict.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/harness-empty-keep`, jysf/diamond-exif#136 (draft, untouched).
- **Completed at:** 2026-12-28
- **All acceptance criteria met?** yes. The HANDOFF-247 punch item is closed. CI on the tip was still queued when read (see check 5).
- **For `verify`:** the verdict:

✅ APPROVED (code at `5db95118`, branch tip `e791eda7`)

**Evidence per check.** All at tip `e791eda7`, in this worktree. Each mutation was reverted with `git checkout -- <file>`, and `cargo test --test fuzz_layout --no-fail-fast` was run for each.

1. **The punch item is closed.** `5db95118` changes only `tests/fuzz_layout.rs` (+17). `jpeg_harness_ignores_an_empty_kept_thumbnail` now asserts `predict(&empty, spec)` is `Pred::Ok { .. }` (`:10867`) and `predict(&one, spec)` is `Pred::EntryRefused` (`:10881`). It still asserts the library's two `strip` answers and calls `check_input` for both cases.
   - M1 (`retain` removed): red, 122/2. Exactly `fuzz_regressions_replay_through_their_harness` (`rewrite_invariants.rs:2188`) and the new test at `:10867`, "the harness edits an empty thumbnail inside a scrub".
   - M3 (`keep.retain(|r| r.end - r.start > 1)`): **red**, 123/1. The new test fails at `:10881`, "the harness refuses a one-byte thumbnail inside a scrub". This was green in HANDOFF-247 and is now caught.
2. **My own mutations:**
   - M5 (harness, careless fix: drop the thumbnail from `keep` entirely, `keep.extend(thumb.clone())` removed): green, 124/124. This is correct, not a gap. The prediction for this input does not change, because `kept_targets` (`rewrite_invariants.rs:726`) already keeps the target of the kept IFD1 0x0201/0x0202 pair when it is non-empty (`if at < end`). So the one-byte case still predicts `EntryRefused`, and the test's new assertion holds. Today `thumb` in `keep` is redundant with `kept_targets` for this layout.
   - M6 (harness, misplaced fix: the `retain` moved before `keep.extend(thumb.clone())`, so the empty thumbnail is added after the filter): red, 122/2. The replay and the new test fail at `:10867`.
   - M7 (test fixture: `0x0201` = 74, the end of Model's value, so it is no longer inside the scrub): red, 123/1. The test fails at `:10877`, "the library refuses a one-byte thumbnail inside a scrub". The fixture's placement is guarded.
3. **Nothing else moved.**
   - `git diff 57cc9a42..HEAD --stat -- src/` is empty.
   - `git diff 57cc9a42..HEAD -- fuzz/shared/` is exactly the `keep.retain(|r| r.start < r.end);` and its two-line comment (`rewrite_invariants.rs:1349-1351`).
   - The regression file `fuzz/regressions/rewrite_jpeg/crash-0e4bbff1d93054788c54f1bf47f7c61e3344d5ff` has SHA-1 `0e4bbff1d93054788c54f1bf47f7c61e3344d5ff` and is 4,913 bytes.
   - `fuzz/Cargo.lock` has no diff, neither from `57cc9a42` nor in the worktree, including after the fuzz run.
4. **Gates.**
   - `cargo test --test fuzz_layout`: 124 passed, 0 failed.
   - `cargo fmt --check` is clean.
   - `cargo +stable clippy --all-targets --all-features -- -D warnings` is clean.
   - `cargo +nightly-2026-07-11 fuzz run rewrite_jpeg fuzz/regressions/rewrite_jpeg/crash-0e4bbff1...` exits 0: "Executed ... in 2 ms".
5. **CI** (read once, not polled):
   - tip `e791eda7`: Process 52400437873 success; CI 52400437780 **queued**.
   - `5db95118`: no runs (it was pushed together with later commits).

`git status --short` was empty before this handback edit.

**Punch list:** none.

### Cost self-report

- **Tokens (total):** null (the orchestrator records it from the agent result)
- **Estimated USD:** null
- **Duration (minutes):** null (the orchestrator records it)
- **Source of the number:** harness report, read by the orchestrator

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:**
  - none required. Observation only: on this layout `thumb`'s entry in `keep` duplicates `kept_targets` (M5 green). That matters only if a later spec relies on `thumb` alone.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing; the brief named the commits, the mutations and the invariants exactly.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That `kept_targets` also keeps a non-empty thumbnail target, so removing `thumb` from `keep` does not change the one-byte case's prediction. Knowing this up front would have saved working out why M5 stayed green.

3. **If you did this task again, what would you do differently?**
   — Grep every path that pushes into `keep` before I design my own mutations. That way I can predict which ones are equivalent.
