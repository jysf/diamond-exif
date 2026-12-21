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
  id: HANDOFF-224
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-21
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-079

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

# HANDOFF-224: ExifTool read-succeeded check, part 3d: the batch sweeps (SPEC-079) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-079 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec, not against the builder's account of it. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges-3d`, PR jysf/diamond-exif#126.
  Do not commit code. Write only this handoff's `## Handback` and front
  matter, then commit and push that file alone.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-079-exiftool-read-succeeded-check-part-3d-the-batch-sweeps.md`;
  3. HANDOFF-223's `## Handback`, the builder's claims and deviations;
  4. `git diff 82fe355e...HEAD -- tests CHANGELOG.md`.

## What to check

1. **Every batch is checked and counted.** By grep, not from the handback:
   - every ExifTool directory run in `tests/strip_png_sweep_live.rs`,
     `tests/strip_webp_sweep_live.rs` and the reader pass of
     `tests/exif_block_sweep_live.rs` goes through `check_batch_read`
     before its listing is used;
   - each of the six counts is asserted against the number of files
     written, not a typed constant.

   Name any ExifTool call left out, and say whether the spec puts it out of
   scope (the writer pass, the nested-RIFF test).
2. **The rule matches the spec.**
   - Sections are split as `parse_listing` splits them.
   - There is exactly one `[File]` `FileTypeExtension` line.
   - `[ExifTool]` `Error` lines are matched by group and name.
   - A `Warning`, a value containing `Error`, or another group's `Error`
     tag does not count.
   - Every failing file is collected into one message.
   - `DNG_SOURCES` is exactly the two `c612` names.
   - Check this against real ExifTool batch output (with `-r`, and with
     `-n`).
3. **The red tests are honest.** In a scratch worktree
   (`git worktree add /private/tmp/claude-501/verify079 HEAD`):
   - disable each check alone, as the spec lists them, including each
     call-site check and each count assertion;
   - confirm each test fails under its own check, at its own assertion;
   - rule on the builder's count proof (a helper returning count − 1), and
     on whether a dropped section would really fail each sweep.
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`. For a match arm, add a guard arm before it.
     Then remove the worktree.
4. **Nothing else moves.**
   - The printed lines of the three files are the same at `82fe355e` and
     at HEAD.
   - No table, pin, shape or judge changed.
   - `git diff --stat origin/main...HEAD -- tests/oracle-fixtures src` is
     empty.
5. **Gates.** The builder ran the full suite on `a46de0d6`; `076f5fd9`
   changes only the handback. Run
   `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` yourself in
   the background (0 failed, 0 SKIP), plus `just lint`,
   `cargo +stable clippy --all-targets -- -D warnings`,
   `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`.
6. **Text.**
   - The CHANGELOG, the comments and the spec are accurate.
   - The spec lists the module docs of `tests/support/sweep.rs` and the
     three test files as outputs, so check that each names the new check.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool: run it, never read its source, never pass `-m`, and put an
  alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put mutations only in the scratch worktree. Write
  scratch files under `/private/tmp/claude-501/verify079-scratch/`.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status: completed`,
   `basis: agent-result`, `pr: 126`. Set `tokens_total` and
   `duration_minutes` to `null`, with a note that the orchestrator
   records both.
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
