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
  id: HANDOFF-221
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-20
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-078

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

# HANDOFF-221: ExifTool read-succeeded check, part 3c: the PNG and WebP strip live tests (SPEC-078) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-078 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec, not against the builder's account of it. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges-3c`, PR jysf/diamond-exif#125.
  Do not commit code. Write only this handoff's `## Handback` and front
  matter, then commit and push that file alone.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-078-exiftool-read-succeeded-check-part-3c-the-png-and-webp-strip.md`;
  3. HANDOFF-220's `## Handback`, the builder's claims and notes;
  4. `git diff 537b7c27...HEAD -- tests CHANGELOG.md`.

## What to check

1. **Every reading is checked.** By grep, not from the handback: every
   ExifTool call in `tests/strip_png_live.rs` and
   `tests/strip_webp_live.rs` goes through `try_listing` (and so through
   `check_listing_read` before parsing), except the WebP flags test.
   - Confirm with a mutation: make `check_listing_read` require `txt`
     instead of the family's type. Every live test in both files should fail.
2. **The rule matches the spec.**
   - There is exactly one `[File]` `FileTypeExtension` line.
   - `[ExifTool]` `Error` lines are matched by their group and name parts,
     not by text search. An `Error` inside a value, or a `Warning` line,
     does not count.
   - No `Error` line means `-`; two lines fail.
   - The decision is `oracle::read_succeeded`, with no exemption.
   - Check the parsing against real ExifTool output, including a listing
     whose value contains ` : ` or the word `Error`.
3. **The red tests are honest.** In a scratch worktree
   (`git worktree add /private/tmp/claude-501/verify078 HEAD`):
   - disable each check alone: the type comparison, the missing-type check,
     the doubled-type check, the error check, the doubled-error check, and
     the call in each file's `try_listing`;
   - confirm each test fails under its own check, at its own assertion;
   - rule on the builder's note that `red_listing_bad_png_signature` is
     caught by both the missing-type and the error checks, and on the unit
     tests living in `strip_png_live.rs`.
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`. Then remove the worktree.
4. **Nothing else moves.** The printed counts in both files are the same at
   `537b7c27` and at HEAD. The judges, `has_error` and the shapes are
   unchanged. No record changes
   (`git diff --stat origin/main...HEAD -- tests/oracle-fixtures` is
   empty).
5. **Gates.** The builder ran the full suite on `0cc819b4`; the later
   commits change only markdown. Run
   `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` yourself in
   the background (0 failed, 0 SKIP), plus `just lint`,
   `cargo +stable clippy --all-targets -- -D warnings`,
   `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`.
6. **Text.** The CHANGELOG, the comments and the spec are accurate.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool: run it, never read its source, never pass `-m`, and put an
  alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put mutations only in the scratch worktree. Write
  scratch files under `/private/tmp/claude-501/verify078-scratch/`.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status: completed`,
   `basis: agent-result`, `pr: 125`; `tokens_total: null`, with a note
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
