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
  id: HANDOFF-222
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-20
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 25
  branch: spec/exiftool-absence-judges-3c
  pr: 125
  completed_at: 2026-12-20         # YYYY-MM-DD
  notes: "tokens_total null: the verifier subagent has no token count of its own; the orchestrator records it from the agent result."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-222: ExifTool read-succeeded check, part 3c: the PNG and WebP strip live tests (SPEC-078) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-078 to an independent
`claude-opus-5-5` verifier for **round 2**. Round 1 (HANDOFF-221) approved
the code, rule and red tests. It returned one punch item, and only for text:
the module doc of `tests/support/read_check.rs` (`:1-10`) described only
the `-T` check. The architect fixed it in `5b3d836e`. Return exactly one
verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges-3c`, PR jysf/diamond-exif#125.
  Do not commit code. Write only this handoff's `## Handback` and front
  matter, then commit and push that file alone.
- **Read first:**
  1. the spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-078-exiftool-read-succeeded-check-part-3c-the-png-and-webp-strip.md`;
  2. HANDOFF-221's `## Handback` (round 1);
  3. `git diff fae1f02d..HEAD -- tests CHANGELOG.md`.

## What to check

1. **The punch item is closed.** The module doc now names
   `check_listing_read`, and is accurate against the code and the files
   that include it.
2. **Nothing else changed in code.** The diff since `fae1f02d` touches
   only that comment under `tests/`, and nothing in `src/`. Everything
   else is project metadata.
3. **Gates on HEAD:**
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`, in the
     background: 0 failed, 0 SKIP;
   - `just lint` and `cargo +stable clippy --all-targets -- -D warnings`;
   - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`.
4. **Round 1's optional note** (a `[PNG] - Error : Error` line in the unit
   fixture would pin the group match): say whether it should block. The
   architect plans to record it, not change it.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  For ExifTool: run it, never read its source, use an alarm, no `-m`.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Never `cd` to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status: completed`,
   `basis: agent-result`, `pr: 125`; `tokens_total: null`, with a note
   that the orchestrator records it.
2. Fill `## Handback`: the verdict first, then the evidence.
3. Set both statuses to `completed`. Commit and push only this file.
4. Reply with the verdict and a short summary.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

**Verdict: ✅ APPROVED at `14506dc2`.**

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges-3c`, jysf/diamond-exif#125
- **Completed at:** 2026-12-20
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ APPROVED (at `14506dc2f89d67e8904c88dd934c52224420997e`)

Evidence:

1. **Punch item closed.** `tests/support/read_check.rs:10-12` now names
   [`check_listing_read`], describes it as `oracle::read_succeeded` with no
   exemption on the `-a -u -G1 -H -s` listing of the PNG and WebP strip live
   tests. That matches the code: the function's doc (`:75-84`) says "There is no
   exemption table", it calls `read_succeeded`, and its only callers are
   `tests/strip_png_live.rs:127` and `tests/strip_webp_live.rs:169`, both using
   `ARGS = ["-a", "-u", "-G1", "-H", "-s"]` (`strip_png_live.rs:64`,
   `strip_webp_live.rs:98`), plus the unit tests at `strip_png_live.rs:391,398`.
2. **Nothing else changed in code.** `git diff --stat fae1f02d..HEAD`: only
   `tests/support/read_check.rs` (+3/-1, the comment) plus the HANDOFF-221,
   HANDOFF-222, SPEC-078 and SPEC-078 timeline metadata. Nothing in `src/` or
   `CHANGELOG.md`.
3. **Gates on HEAD:**
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` (1.90.0): exit 0,
     63 test binaries, 2454 passed, 0 failed, 35 ignored, 0 `SKIP` lines;
   - `just lint`: exit 0; `cargo +stable clippy --all-targets -- -D warnings`: exit 0;
   - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`: exit 0; `just validate`: pass
     (79 artifacts with valid front matter, 354 parse).
   - Working tree clean afterwards; `fuzz/Cargo.lock` untouched.
4. **Round 1's optional note does not block.** The unit fixture already has
   `[PNG] ... Comment : Error : not a line` (`strip_png_live.rs:386`), which
   pins that a value saying `Error` is not an `Error` line. A `[PNG] - Error :
   Error` line would also pin the group match (`group == "ExifTool"`). That is a
   gap in the unit tests, not a defect: the code checks the group. Recording it
   and not changing it is right.


### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null. This subagent cannot see its own token count; the orchestrator records it from the agent result.
- **Estimated USD:** null
- **Duration (minutes):** about 25 (most of it the oracle-required suite)
- **Source of the number:** agent-result (the orchestrator records it)

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none
- **Follow-up work identified:**
  - optional: add a `[PNG] - Error : Error` line to the `check_listing_read` unit fixture to pin the group match (non-blocking)

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The handoff named the diff range and the gates exactly.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Start the suite first and run the lint gates afterwards. The live sweeps take most of the time.
