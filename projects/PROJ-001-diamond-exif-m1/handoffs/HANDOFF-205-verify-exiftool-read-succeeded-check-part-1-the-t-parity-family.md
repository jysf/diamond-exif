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
  id: HANDOFF-205
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-19
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-071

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

# HANDOFF-205: ExifTool read-succeeded check, part 1: the -T parity family (SPEC-071) (verify round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-071 to an independent
`claude-opus-5-5` verifier for **verify round 2**. Round 1 (HANDOFF-204)
returned a punch list of two items, which the architect fixed in `3a02a001`.
Judge the fixes, and re-run the gates. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges`, PR jysf/diamond-exif#118.
  Do not commit code. Write only this handoff's `## Handback` and its
  front matter, then commit and push that file alone.
- **Read first:**
  1. `AGENTS.md`;
  2. the spec, including "Changed at build" and "Changed at verify round 1";
  3. HANDOFF-204's `## Handback`, the round-1 punch list;
  4. `git show 3a02a001`.

## What to check

1. **P1.** `red_live_evidence_must_equal_the_record` in
   `tests/webp_oracle.rs` covers the "live evidence equals the record's"
   half of `check_live_read` (`tests/support/read_check.rs`).
   - In a scratch worktree (`git worktree add
     /private/tmp/claude-501/verify071b HEAD`), disable the **whole**
     equality condition, `if false && (... || ...)`. Mind the precedence:
     `false && a || b` still checks `b`.
   - Show that the new test, and only it, fails at its own `expect_err`.
     Run all five judge files.
   - Restore it, and show the test passes.
   - Confirm the test is in the skip-is-loud list, and that it skips loudly
     without ExifTool.
2. **P2.** No `oracle::check_read` or `oracle::check_live_read` is left in
   `CHANGELOG.md`, `tests/` or `examples/`.
3. **Nothing else moved** since round 1: `git diff c8be878e..HEAD --stat`
   shows only the fix, the spec and the handoff files.
4. **Gates:**
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` in the
     background (about 12 minutes): 0 failed, 0 SKIP, 2365 passed;
   - `just lint`, `cargo +stable clippy --all-targets -- -D warnings`,
     `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`.
5. **The spec's "Changed at build" and "Changed at verify round 1"** are
   accurate against the code.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  Use `perl -e 'alarm N; exec @ARGV' --` for alarms. For ExifTool: run it,
  never read its source, never pass `-m`.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put mutations only in the scratch worktree, and
  remove it afterwards.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status: completed`, `basis: agent-result`, `pr: 118`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback`: the verdict first, then the evidence per check.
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
