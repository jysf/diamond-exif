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
  id: HANDOFF-225
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-21
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/exiftool-absence-judges-3d
  pr: 126
  completed_at: 2026-12-21         # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are null: the orchestrator records both from the task notification."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-225: ExifTool read-succeeded check, part 3d: the batch sweeps (SPEC-079) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-079 to an independent
`claude-opus-5-5` verifier for **round 2**. Round 1 (HANDOFF-224) found
AC1–AC5 held, and returned one punch item:
- `tests/exif_block_sweep_live.rs` `try_read_pass` decoded the reader
  pass inline instead of through `read_listing`;
- so SPEC-051's guard `read_listing_keeps_a_non_utf8_byte` no longer covered
  it.

The architect fixed it in `b7535e9d`: `try_read_pass` returns
`read_listing(&out.stdout)`. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges-3d`, PR jysf/diamond-exif#126.
  Do not commit code. Write only this handoff's `## Handback` and front
  matter, then commit and push that file alone.
- **Read first:**
  1. the spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-079-exiftool-read-succeeded-check-part-3d-the-batch-sweeps.md`;
  2. HANDOFF-224's `## Handback` (round 1);
  3. `git diff a73576cd..HEAD -- tests CHANGELOG.md`.

## What to check

1. **The punch item is closed.**
   - The reader pass's listing comes from `read_listing`.
   - In a scratch worktree
     (`git worktree add /private/tmp/claude-501/verify079b HEAD`), a lossy
     decode in `read_listing` (`String::from_utf8_lossy`) fails
     `read_listing_keeps_a_non_utf8_byte`.
   - The reader pass still passes its check and its counts, and its printed
     lines are unchanged.
   - `read_listing`'s doc is accurate again.
   - Remove the worktree afterwards.
2. **Nothing else changed in code** since `a73576cd`.
3. **Gates on HEAD:**
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`, in the
     background: 0 failed, 0 SKIP;
   - `just lint` and `cargo +stable clippy --all-targets -- -D warnings`;
   - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  For ExifTool: run it, never read its source, use an alarm, no `-m`.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put mutations only in the scratch worktree. Never
  `cd` to the main repository.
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
2. Fill `## Handback`: the verdict first, then the evidence.
3. Set both statuses to `completed`. Commit and push only this file.
4. Reply with the verdict and a short summary.

---

## Handback

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges-3d`, jysf/diamond-exif#126
- **Completed at:** 2026-12-21
- **All acceptance criteria met?** yes. The round 1 punch item is closed,
  and AC1–AC5 (held in round 1) are untouched: the only code change since
  `a73576cd` is the one line in `try_read_pass`.
- **For `verify`:** ✅ APPROVED at `f646d80b`

#### Verdict: ✅ APPROVED

#### Evidence per check

**1. The punch item is closed.**
- `tests/exif_block_sweep_live.rs:278`: `try_read_pass` returns
  `Ok((read_listing(&out.stdout), checked))`. The check keeps its own
  `decode_lossless` text (`:274-275`), as the round 1 fix allowed.
- `read_listing` (`:245`) is called by the reader pass again, so its doc
  ("The reader pass's listing of ExifTool's raw stdout, decoded without
  loss") is accurate again.
- Shown red, in the scratch worktree `/private/tmp/claude-501/verify079b`
  at `f646d80b`: replacing `listing(&decode_lossless(stdout))` with
  `listing(&String::from_utf8_lossy(stdout))` in `read_listing` fails
  `read_listing_keeps_a_non_utf8_byte` (`:551`, `assert_ne!` failed; both
  sides `ab\u{FFFD}cd`). Reverted; worktree removed.
- The reader pass still passes and its printed lines are unchanged: in the
  scratch worktree, `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test
  exif_block_sweep_live -- --nocapture --test-threads=1` at `f646d80b`
  and at `a73576cd` both give 28 passed, 0 failed, 1 ignored (the
  `env_limit_child` helper, run by its own parent test), and the printed
  output, less cargo and libtest lines, diffs identical
  (`reader pass: 2 sources whose listing changes`;
  `sweep: 1178 sources; ExifTool offset-carrying 24; 4 further omissions, ...`).

**2. Nothing else changed in code since `a73576cd`.**
- `git diff --name-only a73576cd..HEAD`: `tests/exif_block_sweep_live.rs`
  (+3/-1, the fix and its comment) plus four project docs (HANDOFF-224,
  HANDOFF-225, the SPEC-079 spec and timeline). No `src/`, no
  `CHANGELOG.md`, no other test file.

**3. Gates on HEAD (`f646d80b`).**
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` (1.90.0, in the
  background): exit 0; 63 test binaries, 2,471 passed, 0 failed,
  35 ignored; 0 `SKIP` lines in the log.
- `just lint`: green (fmt, fuzz/shared rustfmt, clippy `-D warnings`).
- `cargo +stable clippy --all-targets -- -D warnings`: green.
- `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`: green.
- `just validate`: 80 artifacts valid, 358 parse.
- Working tree clean afterwards (`fuzz/Cargo.lock` untouched).

### Cost self-report

- **Tokens (total):** null (the orchestrator records it from the task notification)
- **Estimated USD:** null
- **Duration (minutes):** null (recorded by the orchestrator)
- **Source of the number:** harness report, read by the orchestrator

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:**
  - Optional, not a punch item: `try_read_pass` now decodes stdout twice
    (once for the check, once in `read_listing`). Harmless at this size; a
    later spec could have `read_listing` take the decoded text, if the
    guard test is moved with it.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing; the checks were concrete and each had a command.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Nothing material; running the base and head sweeps in the scratch
   worktree while the full suite ran kept the two builds from contending.
