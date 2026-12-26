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
