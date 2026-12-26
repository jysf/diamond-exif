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
  id: HANDOFF-240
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

# HANDOFF-240: Fuzz harness MPF models catch up with the library (SPEC-085) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-085 to `claude-opus-5-5`
(verifier) for **verify**. You did not design, build or fix any of it.
Return exactly one verdict: ✅ APPROVED (at a commit SHA), ⚠ PUNCH LIST,
or ❌ REJECTED.

- **Branch:** `spec/mpf-harness-models`, draft PR jysf/diamond-exif#133.
- **Commits:**
  - `9fab4522`: builder, red;
  - `6d16c7fd`: builder, green (rules 1 and 2, regressions, docs);
  - `7e77c7ad`: builder, handback;
  - `788046f6`: orchestrator, red for the widened rule 1;
  - `082e400c`: orchestrator, the `read_mpf` fix, docs and spec text.
    This is the last code commit.
- **Read first:**
  1. the spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-085-fuzz-harness-mpf-models-catch-up-with-the-library-the-short.md`,
     including "Widened at build" under rule 1;
  2. HANDOFF-239's `## Handback`;
  3. `git diff 351d98b7..082e400c`.

## What to check

1. **The library did not change.** `git diff 351d98b7..082e400c -- src/`
   is empty.
2. **Each model now says what the library does, from its own reading of
   the bytes.**
   - `mpf_images` (`fuzz/shared/jpeg_metadata_invariants.rs`) and
     `read_mpf` (`fuzz/shared/rewrite_invariants.rs`) accept a next word
     0 or 2 bytes short and reject 1 or 3 short. Compare this with
     `src/tiff/mod.rs` at about lines 860–900.
   - Is the `room < 4 && room % 2 == 1` form exactly that rule for every
     `room`, including `room ≥ 4`?
   - Are there other places in the harnesses where the old strict form
     would still disagree?
3. **The kept-image clause is no wider than the library's check.**
   - Compare it with `src/write/verify.rs` `fn mpf_fields`.
   - The library compares embedded images only when the input has an MPF
     index and the policy keeps `EmbeddedImage`. The clause compares the
     embedded-image regions of `jpeg::read` without requiring an index.
     Can those differ, so that the clause excuses a `VerifyFailed` the
     library should not have returned? Try to build one. If you cannot,
     say why not.
   - Check that the new plant ("VerifyFailed mpf-fields where no kept
     image changes") is rejected by `VerifyAllowed` alone.
4. **Red first.** On the red commits, the new tests fail with the panics
   the spec records:
   - at `9fab4522`: the replay, next-word and kept-image tests;
   - at `788046f6`: `rewrite_predictor_reads_an_mpf_index_with_a_short_next_word`.

   Check out each red commit in a **scratch worktree** under
   `/private/tmp/claude-501/spec085-verify/`, with `git worktree add`, and
   remove it afterwards. Do not switch branches in the main worktree.
5. **The regressions.**
   - Each file's SHA-1 matches its name.
   - The replay test fails on an unknown or an empty target directory:
     show both, on a scratch copy.
   - `cargo +nightly-2026-07-11 fuzz run <target> <file>` exits 0 for
     both.
6. **The tests can fail.** Mutate a scratch copy (never the branch) and
   show each relevant test goes red:
   - revert either next-word fix;
   - drop the kept-image clause;
   - widen the clause to excuse every `VerifyFailed`.
7. **Gates:**
   - `cargo test --test fuzz_layout` (121);
   - clippy `+stable --all-targets --all-features -D warnings`;
   - `cargo fmt --check`;
   - `./scripts/gate-audit.sh`;
   - `just validate`;
   - **every** workflow run on `082e400c` or later, listed with
     `gh run list --commit <sha>` and read once. The orchestrator ran the
     full suite on `082e400c` and will report it separately.

## Housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  Fuzz runs as `cargo +nightly-2026-07-11 fuzz run ...` with that PATH.
- **Never pass a `fuzz/seeds/` directory as the corpus.** libFuzzer
  writes new inputs into its first directory. Give a scratch corpus
  first: `cargo fuzz run <t> <scratch> fuzz/seeds/<t> -- -max_total_time=N`.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths, and in scratch worktrees under
  `/private/tmp/claude-501/spec085-verify/`. Never `cd` to the main
  repository.
- **Change no code.** Commit only this handoff's handback, on
  `spec/mpf-harness-models`, and push.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified.
- Never kill a process you did not start, and leave none running.
- Never merge or mark the PR ready. Never dispatch `fuzz-long`, and do
  not touch run 51912806225.
- Do not poll CI in a loop.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `verdict`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#133"` and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section with:
   - the verdict and the commit;
   - the evidence for each check, including each mutation and the test
     it turned red;
   - every workflow run, with its conclusion;
   - the reflection.
3. Commit and push. Do not advance the spec's cycle.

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
