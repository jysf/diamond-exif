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
  id: HANDOFF-140
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-050

project:
  id: PROJ-001
  stage: STAGE-014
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

# HANDOFF-140: Judge undecoded blobs by content (SPEC-050) (verify round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-050 to an independent `claude-opus-5-5` (verifier) for **verify round 2**. You did not build this, and you did not run round 1. Review it cold, and check every claim against git and disk yourself.

- **PR:** #97, branch `chore/spec-050-judge-binary-blobs-by-content`.
- **Round 1** (HANDOFF-138) verified the code at `0197860` as sound. It returned a ⚠ punch list of 3 S test-only items: mutants M5 (match the file by its last path component), M6 (ignore the group in the key match) and M7 (lax base64) passed the whole suite.
- **Fix round 1** (HANDOFF-139) added tests in commit `a95f247`, touching only `tests/exif_block_oracle.rs` (+65 lines). The handback commit `f192259` and the orchestrator's cost commit follow.

You make no code changes: you return one verdict.

## Context the Receiving Agent Needs

### Primary

1. `AGENTS.md` §12 and §15 ("During verify").
2. The spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-050-judge-undecoded-blobs-by-content-exiftool-s-n-list-mode-prin.md`: the `fill_blobs` steps, ACs and Notes.
3. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-138-*.md` `## Handback`: the punch list and the mutant table.
4. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-139-*.md`: the fix brief and its handback.
5. `tests/support/exif_block_judge.rs` (`fill_blobs` and its helpers), and the `fill_blobs_*` tests in `tests/exif_block_oracle.rs`.

### What to check

1. **Scope of the fix.** `git diff 0197860..HEAD` changes only:
   - `tests/exif_block_oracle.rs` (test additions);
   - `projects/` records.
   It does not change the judge, the records, `src/`, `fuzz/`, `decisions/` or `CHANGELOG.md`.
2. **Each punch item is closed.**
   - Re-form M5, M6 and M7 yourself in a scratch clone of the tip (do not reuse the earlier scratch clones), and confirm that each new or extended test turns red.
   - Check that the test data is what the brief asked for:
     - the Interop key is `InteropIFD:Copy1:` and comes first in the JSON;
     - `/d2` comes first, and the two files hold different bytes;
     - each bad base64 case uses an N that a lax decode would satisfy, so only strictness rejects it.
3. **No regression.** Re-run round 1's caught mutants M1 (pair every line with the last key), M3 (accept any JSON value) and M8 (no named tags), and confirm they are still caught.
4. **Gates at the tip:**
   - `just lint`;
   - `cargo fmt --check`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP` lines);
   - `just validate`;
   - `gh pr checks 97`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Do scratch work under `/private/tmp/claude-501/spec050-verify2/`, in a clean clone with its own `CARGO_TARGET_DIR`. Leave the worktree's `git status` clean apart from your handback edit.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST or ❌ REJECTED. Write the evidence for each check into this file's `## Handback`.

## Out of Scope

- Re-verifying round 1's approved findings beyond item 3 above.
- The cosmetic notes from round 1: the doubled `group:name` in messages, and the bare `e` number token.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `verdict`;
   - `basis: agent-result`;
   - `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section.
3. Set `handoff.status` and `handback.status` → `completed`.
4. Commit on the branch, ending the message with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence.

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
