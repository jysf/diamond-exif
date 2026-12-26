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
  id: HANDOFF-241
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-26
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-085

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
  status: completed
  agent: claude-opus-5-5
                                   #   to_agent above is a prediction from tier_map
  verdict: approved
  basis: agent-result
  tokens_total: null
  estimated_usd: null
  duration_minutes: null
  branch: spec/mpf-harness-models
  pr: "jysf/diamond-exif#133"
  completed_at: 2026-12-26
  notes: "Tokens and duration are null by instruction: the orchestrator records both from the task notification. Approved at code commit dd34ddd2 (branch tip 2d62ddd7); both CI runs were queued when read, so their conclusions are for the orchestrator."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-241: Fuzz harness MPF models catch up with the library (SPEC-085) (re-verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-085 to `claude-opus-5-5`
(verifier) to **re-verify** the fix for HANDOFF-240's punch list. You did
not build or fix this. Return exactly one verdict: ✅ APPROVED (at a commit
SHA), ⚠ PUNCH LIST, or ❌ REJECTED.

- **Branch:** `spec/mpf-harness-models`, draft PR jysf/diamond-exif#133.
  - The fix is `dd34ddd2`.
  - HANDOFF-240 verified `082e400c` and returned one item.
- **Read first:**
  1. HANDOFF-240's `## Handback`, in
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-240-*.md`;
  2. `git show dd34ddd2`;
  3. the spec's AC3,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-085-fuzz-harness-mpf-models-catch-up-with-the-library-the-short.md`.

## The fix

`tests/fuzz_layout.rs`, `rewrite_plants()`, adds the plant HANDOFF-240
proposed: "VerifyFailed mpf-fields where the policy removes the embedded
images". It runs on input `mpo-late` with head `[6, 0x03, 0x20]`
(`Gps | DeviceId | EmbeddedImage`) and must be rejected by
`VerifyAllowed`.

The orchestrator's evidence:
- `fuzz_layout`: 121 passed.
- With `fuzz/shared/rewrite_invariants.rs`'s
  `if !spec.contains(Category::EmbeddedImage) {` mutated to `if true {`,
  `each_rewrite_guard_goes_red_alone_when_planted` fails at
  `tests/fuzz_layout.rs:6676`, "guard VerifyAllowed did not reject the
  planted bug".

## What to check

1. **The plant is right.**
   - The head bytes decode to a custom policy of exactly `Gps`,
     `DeviceId` and `EmbeddedImage`.
   - The unplanted control passes every guard.
   - Only `VerifyAllowed` rejects the plant.
2. **It can fail.** Redo the `if true` mutation on a scratch copy, and
   redo HANDOFF-240's M1–M6. All seven must be red.
3. **Nothing else changed:** `git diff 082e400c..dd34ddd2` touches only
   `tests/fuzz_layout.rs` and process files.
4. **Gates:**
   - `cargo test --test fuzz_layout`;
   - clippy `+stable --all-targets --all-features -D warnings`;
   - `cargo fmt --check`;
   - `./scripts/gate-audit.sh`;
   - `just validate`;
   - **every** workflow run on `dd34ddd2` or later, listed with
     `gh run list --commit <sha>` and read once.

## Housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- Mutate only scratch copies or scratch worktrees under
  `/private/tmp/claude-501/spec085-reverify/`, each with its own target
  directory, and remove any worktree you add. Never pass a `fuzz/seeds/`
  directory as the first corpus directory.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Never `cd` to the main repository. The
  orchestrator may be running the full suite there.
- **Change no code.** Commit only this handoff's handback, on
  `spec/mpf-harness-models`, and push.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`.
- Never kill a process you did not start, and leave none running.
- Never merge or mark the PR ready. Never dispatch `fuzz-long`, and do
  not touch run 51912806225. Do not poll CI in a loop.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `verdict`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#133"` and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section with the verdict, the commit, the
   evidence for each check, every workflow run and the reflection.
3. Commit and push. Do not advance the spec's cycle.

---

## Handback

### Execution notes

- **Branch / PR:** `spec/mpf-harness-models`, draft jysf/diamond-exif#133 (not marked ready, not merged)
- **Completed at:** 2026-12-26
- **All acceptance criteria met?** yes for everything this re-verify checks. HANDOFF-240's punch item 1 is closed: AC3's "a scrub inside a kept image under a policy that removes `EmbeddedImage` does not trigger it" now has a test that fails when it is broken. AC5's "PR CI green" is still open: both CI runs were queued when I read them (see the table).
- **For `verify`:** ✅ APPROVED at code commit `dd34ddd2` (branch tip `2d62ddd7`, which adds only process files). The orchestrator still has to confirm that CI runs 52007840499 and 52007947515 pass.

### Evidence, check by check

I used one scratch worktree, `/private/tmp/claude-501/spec085-reverify/wt`, with its own `CARGO_TARGET_DIR`, and toolchain 1.90.0. I removed both afterwards.

1. **The plant is right.**
   - `rewrite_invariants::decode` maps byte 0 = 6 to `Custom` from the little-endian mask in bytes 1 and 2, with bit i meaning `Category::ALL[i]`. `[6, 0x03, 0x20]` gives mask `0x2003`, which is bits 0, 1 and 13. `Category::ALL` (`src/audit/category.rs` 66–83) is `Gps`, `DeviceId`, …, with index 13 `EmbeddedImage`.
   - A scratch test, not committed, confirmed this. The policy decodes to `Custom(StripSpec(8195))`, and its spec contains exactly `Gps`, `DeviceId` and `EmbeddedImage`.
   - The control's `failures(..)` is `[]`. The library returns `Ok`, removing the MPF index and both embedded images.
   - The plant's `failures(..)` is exactly `[VerifyAllowed]`. `check_plants` itself only asserts `others.contains(&p.guard)`, so I checked this with `assert_eq!`.
2. **It can fail.** Each mutation was applied to a scratch copy at `dd34ddd2` and then restored. The baseline is 121 passed. All seven are red:
   - M7, the `!spec.contains(Category::EmbeddedImage)` condition made `if true {`: 120 passed, 1 failed. `each_rewrite_guard_goes_red_alone_when_planted` panics at `tests/fuzz_layout.rs:6676`: "VerifyFailed mpf-fields where the policy removes the embedded images: guard VerifyAllowed did not reject the planted bug". This mutation survived before.
   - M1, `mpf_images` made strict (`h.get(table..end.checked_add(4)?)?`): 3 failed. They are `fuzz_regressions_replay_through_their_harness`, `mpf_model_next_word_short_by_0_2_read_1_3_malformed` and `rewrite_predictor_reads_an_mpf_index_with_a_short_next_word`, all at `jpeg_metadata_invariants.rs:536`.
   - M2, `read_mpf` made strict the same way: 1 failed, `rewrite_predictor_reads_an_mpf_index_with_a_short_next_word` ("guards [Prediction, Records] failed").
   - M3, the kept-image clause disabled (`if false {`): 2 failed, `fuzz_regressions_replay_through_their_harness` and `verify_allowed_excuses_a_scrub_inside_a_kept_image`, both "guards [VerifyAllowed] failed".
   - M4, `if true { .. if true || images(input) != images(out)`: 2 failed. `each_rewrite_guard_goes_red_alone_when_planted` fails on "VerifyFailed on a clean file", and `a_removal_that_joins_stray_bytes_into_a_marker_is_refused_and_excused_exactly` fails at line 7223.
   - M5, `if true || images(input) != images(out)`: the same two tests fail.
   - M6, `if !images(input).is_empty() || ..`: 1 failed, `each_rewrite_guard_goes_red_alone_when_planted`, on "VerifyFailed mpf-fields where no kept image changes".
3. **Nothing else changed.**
   - `git diff --name-only 082e400c..dd34ddd2` lists `tests/fuzz_layout.rs` (+10 lines, the plant only) and the HANDOFF-240 and SPEC-085 process files.
   - `dd34ddd2..2d62ddd7` touches only the HANDOFF-241 and SPEC-085 files.
4. **Gates**, at `2d62ddd7` (the code is the same as `dd34ddd2`):
   - `cargo test --test fuzz_layout`: 121 passed.
   - `cargo +stable clippy --all-targets --all-features -- -D warnings`: exit 0.
   - `cargo fmt --check`: exit 0.
   - `./scripts/gate-audit.sh`: 13 scripts scanned, clean.
   - `just validate`: 86 artifacts valid, 382 parse.
   - I did not run the full suite. The orchestrator runs it.

### Workflow runs (read once each, not polled)

| Commit | Run | Workflow | State when read |
|---|---|---|---|
| `dd34ddd2` | 52007840484 | Process | completed, success |
| `dd34ddd2` | 52007840499 | CI | queued (34 jobs: 1 in progress, 33 queued) |
| `2d62ddd7` | 52007947492 | Process | completed, success |
| `2d62ddd7` | 52007947515 | CI | queued (34 jobs, all queued) |

No CI job had a conclusion when I read the runs. Their final conclusions are for the orchestrator. My push of this handback will start one more Process run and one more CI run.

### Cost self-report

- **Tokens (total):** null. By instruction, the orchestrator records it from the task notification.
- **Estimated USD:** null
- **Duration (minutes):** null. The orchestrator records it.
- **Source of the number:** harness report (orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:**
  - Optional and not blocking: `check_plants` (`tests/fuzz_layout.rs` 6685–6686) asserts only that the planted guard is among the failures, not that it is the only one. So a plant's "only this guard rejects it" is checked by hand, not by the test. Making that an equality, with each plant's allowed extras listed, would pin it.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. HANDOFF-240's mutation list was precise enough to reproduce each one.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The session scratchpad is shared with the orchestrator, and it already holds files with generic names. A verifier should write only under its own `spec085-reverify/` directory.
3. **If you did this task again, what would you do differently?**
   — I would write the handback body under my own scratch directory from the start, and not reuse any name in the shared scratchpad.
