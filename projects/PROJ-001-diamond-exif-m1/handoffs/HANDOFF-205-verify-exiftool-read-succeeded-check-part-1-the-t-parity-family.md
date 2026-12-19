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
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 30
  branch: spec/exiftool-absence-judges
  pr: 118
  completed_at: 2026-12-19         # YYYY-MM-DD
  notes: "tokens_total is null: a subagent cannot read its own count; the orchestrator records it from the Agent result." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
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

- **Branch / PR:** `spec/exiftool-absence-judges`, jysf/diamond-exif#118, verified at `18c7f880`.
- **Completed at:** 2026-12-19
- **All acceptance criteria met?** yes. Both round-1 punch items are fixed.
- **For `verify`:** ✅ APPROVED (at `18c7f880`)

**Check 1, P1: the equality half is shown red.**
- In the scratch worktree `/private/tmp/claude-501/verify071b` (at `18c7f880`), I replaced the condition at `tests/support/read_check.rs:38-39` with `if false && (rec.filetype... != ... || rec.error... != ...)`. The parentheses cover the whole OR.
- I ran all five judge files under `DIAMOND_EXIF_REQUIRE_ORACLE=1`. heic 57, jpeg 51, metadata 37 and png 46 passed. webp had 52 passed and 1 failed. The only failure was `red_live_evidence_must_equal_the_record`, at `tests/webp_oracle.rs:1686:19`, its own `expect_err` ("... must fail: ()").
- After restoring the file (`git checkout`), `red_live_evidence_must_equal_the_record` and `live_webp_skip_is_loud_and_required_mode_fails` both pass.
- The test is in the skip-is-loud list (`tests/webp_oracle.rs:761`).
- I ran the test binary directly with `PATH=/nonexistent`:
  - without required mode, it prints `SKIP red_live_evidence_must_equal_the_record — exiftool not on PATH`;
  - with `DIAMOND_EXIF_REQUIRE_ORACLE=1`, it panics (`webp_oracle.rs:123`).
- I removed the scratch worktree afterwards.

**Check 2, P2: no stale names.** `grep -rn "oracle::check_read\|oracle::check_live_read" CHANGELOG.md tests/ examples/` prints nothing.

**Check 3, nothing else moved.** `git diff c8be878e..HEAD --stat` shows 11 files:
- the fix: `CHANGELOG.md`, `examples/oracle_record.rs`, and the five judges (one-word doc edits in four of them, plus the new test and list entry in `webp_oracle.rs`);
- the spec and its timeline;
- the HANDOFF-204 cost fields and this handoff.

No other file changed: no `src/`, no records and no `oracle.rs`.

**Check 4, the gates** (toolchain 1.90.0, ExifTool 13.55):
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` exited 0: 63 binaries, 2365 passed, 0 failed, 35 ignored, and 0 `SKIP` lines. That is round 1's 2364 plus the new test.
- `just lint`: 0.
- `cargo +stable clippy --all-targets -- -D warnings` (cargo 1.100.1): 0.
- `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`: 0.
- `just validate`: 0.

**Check 5, the spec's change sections are accurate.**
- **Changed at build:**
  - `read_check.rs` holds `check_read` and `check_live_read`, and `READ_FAILS` stays in `oracle.rs` (line 2531).
  - The three `*-warnings.txt` loads are unchecked, at `png_oracle.rs:1303`, `webp_oracle.rs:1379` and `heic_oracle.rs:1379`.
  - `without_evidence` is used in `jpeg_oracle`, `budget_oracle` and `inventory_oracle`.
  - Exactly 802 files in `tests/oracle-fixtures/exiftool/` carry `# filetype:` and `# error:`. Exactly 14 are not (family type, `-`), and they are the table's names.
- **Changed at verify round 1:** it matches the code and the CHANGELOG. The test uses `webp-exif-basic`, passes unedited, then sets `error = "File format error"`, and asserts `check_read`, the name and `stale`.

**Observation, not blocking.** The new test changes only `error`, so it pins the OR as a whole, not its `filetype` operand alone. A stale `filetype` on a non-exempt record is still caught: replay `check_read` rejects any filetype other than the family's. So I am not making it a punch item.

### Cost self-report

- **Tokens (total):** null. A subagent cannot read its own count; the orchestrator records it from the Agent result.
- **Estimated USD:** null
- **Duration (minutes):** about 30 (mostly the full suite)
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none.
- **Follow-up work identified:** none. Round 1's two "for ship" notes still apply: the STAGE-021 backlog line, and the 804/802 note, which is already in "Changed at build".

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The precedence warning on `false && a || b` was useful.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Build the scratch worktree at the same time as the full suite, as I did here; the overlap saved most of the wait.
