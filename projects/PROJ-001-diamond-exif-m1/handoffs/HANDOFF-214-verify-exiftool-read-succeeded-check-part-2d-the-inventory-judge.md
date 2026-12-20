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
  id: HANDOFF-214
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-20
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-075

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

# HANDOFF-214: ExifTool read-succeeded check, part 2d: the inventory judge (SPEC-075) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-075 to an independent
`claude-opus-5-5` verifier for **round 2**. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

Round 1 (HANDOFF-213) approved the build at `bd10c98b`, but found that the
design's "76 right-typed readings with an `Error`" were `[ExifTool] Warning`
values. No right-typed reading has an `Error`. On 2026-12-20 jysf chose
"Require no Error". The architect made the change in `04fb33a0`:
- `check_read` (`tests/support/inventory.rs`) gains an error check: a
  right-typed reading must have `error == "-"`;
- `right_type_with_an_error_passes` became
  `red_replay_right_type_with_an_error` (`tests/inventory_oracle.rs`);
- the spec's measurement, rule 3, decisions, AC5 and Failing Tests were
  corrected, as was the CHANGELOG entry.

The architect ran the full suite on `04fb33a0`: 2424 passed, 0 failed,
0 SKIP. Lint and clippy pass.

- **Branch:** `spec/exiftool-absence-judges-2d`, PR jysf/diamond-exif#122.
  Do not commit code. Write only this handoff's `## Handback` and front
  matter, then commit and push that file alone.
- **Read first:** `AGENTS.md`; the spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-075-exiftool-read-succeeded-check-part-2d-the-inventory-judge.md`; HANDOFF-213's
  `## Handback`; and `git diff bd10c98b 04fb33a0`.

## What to check

1. **The rule is the spec's corrected rule 3.**
   - A right-typed reading passes only with `# error: -`.
   - A wrong-typed reading passes only on its exact row.
   - The error check does not weaken any other check, and the order of the
     checks gives each failure the right message.
2. **No committed reading moves.**
   - Every right-typed run section in the seven records has `# error: -`.
   - The sweep still finds exactly the 30 rows and counts 942.
3. **The red proof.** In a scratch worktree
   (`/private/tmp/claude-501/verify075b`):
   - disable the error check alone, wrapping the whole condition. Only
     `red_replay_right_type_with_an_error` must fail, at its own
     assertion;
   - re-disable the other five checks one at a time, and confirm the new
     check did not change which test each one turns red.

   Remove the worktree.
4. **The live paths** use the same `check_read`, so a live right-typed
   reading with an `Error` would fail. Show this by grep, or with a
   mutation.
5. **Text.** The spec's corrected sections, the CHANGELOG and the code
   comments are accurate and consistent. No remaining text says an `Error`
   on a right-typed reading is not judged
   (`rtk proxy grep -rn "not judged" tests CHANGELOG.md projects/PROJ-001-diamond-exif-m1/specs`).
   The STAGE-021 backlog line is fixed at ship; leave it.
6. **Gates.** Run `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`
   in the background (0 failed, 0 SKIP), plus `just lint`,
   `cargo +stable clippy --all-targets -- -D warnings`,
   `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  For ExifTool: run it, never read its source, use an alarm, no `-m`.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put mutations only in the scratch worktree.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status: completed`,
   `basis: agent-result`, `pr: 122`; `tokens_total: null`, with a note
   that the orchestrator records it.
2. Fill `## Handback`: the verdict first, then the evidence per check, then
   the punch list (if any).
3. Set both statuses to `completed`. Commit and push only this file.
4. Reply with the verdict and a short summary.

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
