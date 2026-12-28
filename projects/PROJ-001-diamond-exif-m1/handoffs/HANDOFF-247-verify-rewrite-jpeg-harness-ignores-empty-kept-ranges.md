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
  id: HANDOFF-247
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

# HANDOFF-247: Rewrite JPEG harness ignores empty kept ranges (SPEC-088) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-088 to an independent
`claude-opus-5-5` (verifier) for **verify**. You did not write this code.
Judge it against the spec, not against the builder's report. Return
exactly one verdict:
- ✅ **approved**;
- ⚠ **punch list**: numbered, each with file:line and what would make it
  pass;
- ❌ **rejected**: the design is wrong, and why.

- **Branch:** `spec/harness-empty-keep`, draft PR jysf/diamond-exif#136.
  The hand-back commit is `f004f327`; the build's code is `328da281`
  (red), `22d9dd8d` (green) and `2a77a074` (docs). Later commits on the
  branch are handback and cost records only.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-088-rewrite-jpeg-harness-ignores-empty-kept-ranges.md`.
     "The rule" and the ACs are what you check;
  3. the build handback, the `## Handback` section of
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-246-build-rewrite-jpeg-harness-ignores-empty-kept-ranges.md`.
     Treat it as claims to check, not as evidence;
  4. `git diff 70e3a8f0..f004f327`.

## What to check

1. **`src/` is unchanged** from `57cc9a42`.
2. **The red is real.**
   - Check out `328da281` in a scratch worktree under
     `/private/tmp/claude-501/spec088-verify/`. Never use this worktree's
     branch for it.
   - Run `cargo test --test fuzz_layout`. The replay and
     `jpeg_harness_ignores_an_empty_kept_thumbnail` must fail as the
     handback says, and nothing else may fail.
   - Confirm that `fuzz/shared/` at `328da281` is identical to
     `57cc9a42`.
3. **The diagnosis is right.** Confirm that on `57cc9a42` the crash
   input's refusal comes from the overlap check in `n_edit`, against the
   empty range `thumb` gives (`0x0201 = 140`, `0x0202 = 0`). Confirm also
   that the library drops empty ranges before its own check
   (`merge_ranges`, `src/write/plan.rs:102`; `first_touch`,
   `src/write/exif.rs:344`). Instrument it if needed, and revert.
4. **The test can fail (AC2).** Make your own mutations, run
   `fuzz_layout`, and revert each one. At least these:
   - M1: remove the `retain`. The empty case and the replay must go red.
   - M2: filter only `thumb` instead of all of `keep` (for example,
     `thumb.clone().filter(|r| r.start < r.end)`). Report whether
     anything goes red. Green is acceptable if you can name no other
     source of an empty kept range, but say what you looked at.
   - M3: make the harness also drop **non-empty** kept ranges of length 1
     (for example `r.end - r.start > 1`). The one-byte case must go red,
     which shows the guard still bites.
   - M4: in the test, change the one-byte case to length 0. Its
     `strip(...).is_err()` assertion must go red.

   If any of M1, M3 or M4 stays green, say what the test does not cover.
5. **The test is sound.**
   - The JPEGs are built by hand, not with library writers.
   - `0x0201` points strictly inside Model's out-of-line value.
   - The policy comes from `decode`. It includes CameraModel and excludes
     Thumbnail.
   - The library's two answers are asserted, not only `check_input`.
6. **The fix is minimal.** It is one `retain` with a comment, placed just
   before the overlap loop. `overlaps` is unchanged, and the harness does
   not call library code to decide what to keep.
7. **The regression file** is byte for byte the artifact: SHA-1
   `0e4bbff1d93054788c54f1bf47f7c61e3344d5ff`, 4,913 bytes.
8. **Docs.** `docs/fuzzing.md` states the fourth run's facts correctly:
   - run 52256786038, dispatched 2026-12-28 at `57cc9a42`;
   - `rewrite_jpeg` passed chunks 1 and 2, then crashed in chunk 3 after
     25 min, on an IFD1 thumbnail of length 0;
   - the placeholder is kept and now says "after SPEC-088 merges".

   The CHANGELOG line exists.
9. **AC3:** `cargo +nightly-2026-07-11 fuzz run rewrite_jpeg <the regression file>`
   exits 0. You need not repeat the 60 s smoke.
10. **CI:** read the runs on the branch tip once with
    `gh run list --commit <sha>`. List every run and its conclusion. Do
    not poll.

You need not rerun the full suite: `fuzz_layout`, clippy and
`cargo fmt --check` are enough.

## Housekeeping

- Put `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"` in
  every shell call.
- Clippy: `cargo +stable clippy --all-targets --all-features -- -D warnings`.
- macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
  Use absolute paths, and never `cd` to the main repository.
- Do mutations in the worktree and revert them with
  `git checkout -- <file>`, or do them in a scratch worktree.
- When you finish:
  - `git status --short` in the worktree must be empty apart from your
    handback edit;
  - remove any scratch worktree with `git worktree remove`.
- If you fuzz, never put a `fuzz/seeds/` directory first.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
- Never merge, mark the PR ready, enable auto-merge, or dispatch or
  cancel any workflow.
- End commit messages with
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#136"` and `completed_at`;
   - leave `tokens_total: null` and `duration_minutes: null`, with a note
     that the orchestrator records both.
2. Fill the `## Handback` section:
   - the verdict, on its own line;
   - the evidence for each of the ten checks, including each mutation
     and its result;
   - a punch list, if there is one.
3. Commit the handoff alone, and push `spec/harness-empty-keep`. Do not
   run `advance-cycle`: the orchestrator records the verdict.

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
