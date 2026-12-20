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
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 40
  branch: spec/exiftool-absence-judges-2d
  pr: 122
  completed_at: 2026-12-20         # YYYY-MM-DD
  notes: "The verifier cannot read its own token count; the orchestrator records it from the task-notification usage. Duration is the agent's estimate."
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

- **Branch / PR:** `spec/exiftool-absence-judges-2d`, jysf/diamond-exif#122
- **Completed at:** 2026-12-20
- **All acceptance criteria met?** yes. The rule, the records, the red proofs, the live paths and the gates all hold. One code comment is now false (punch item 1).
- **For `verify`:** ⚠ PUNCH LIST at `a7914d60` (code last changed at `04fb33a0`). One required item, a comment-only fix, and one optional spec wording item.

**Check 1: the rule is the corrected rule 3.**
- `check_read` (`tests/support/inventory.rs:615`) is three independent guards, in this order:
  1. type: a wrong type with no row fails;
  2. error (new, `:627`): `right && ev.error != "-"` fails with "read it as … but reports error …";
  3. exemption: a wrong type with a row must match it in both fields.
- So a right-typed reading passes only with `-`, and a wrong-typed reading passes only on its exact row.
- The new guard reads only `right` and `ev.error`. It cannot make any other guard pass, and it never applies to a wrong-typed reading, so the type and exemption messages are unchanged.
- A right-typed reading that still has a stale row passes `check_read`, but the sweep catches it (`inventory_read_fails_is_exactly_the_failed_readings`). This is unchanged from round 1.
- The sweep still defines "failed" as a wrong type only. This is correct: rule 3 gives no exemption for an error on a right-typed reading, so the table holds only wrong-typed rows, and `checked_record` judges the error on every load.

**Check 2: no committed reading moves.**
- The seven records have 942 `# filetype:` lines: 41 + 71 + 638 + 17 + 95 + 45 + 35, with 0 in the two Canon `-T` records.
- The `# error:` values are 925 `-`, 16 `File format error` and 1 `File is empty`.
- An awk pass printed every section whose error is not `-`. There are 17, and every one has filetype `-` (wrong-typed). All are rows of `INVENTORY_READ_FAILS` with the same error.
- So every right-typed run section has `# error: -`.
- The full suite is green, so the sweep still counts 942 and matches the 30 rows.

**Check 3: the red proof.**
- The scratch worktree was `/private/tmp/claude-501/verify075b`, detached at `a7914d60`.
- Each check was disabled alone by an exact string replace; the file was restored before the next mutation.
- The error check ran against `inventory_oracle`, `real_shapes` and `mutation_oracle`. The others ran against `inventory_oracle` and `real_shapes`.

| check disabled | failing tests (only these) | where it fails | vs round 1 |
|---|---|---|---|
| error: `if false && (right && ev.error != "-")` | `red_replay_right_type_with_an_error` | `expect_err`, `:3325` | new; `mutation_oracle` 71/71 and `real_shapes` 21/21 green |
| type | `red_replay_jpg_read_as_txt`, `red_replay_png_with_no_type`, `red_live_plain_text_png` | `:3212`, `:3226`, `:3369` | same tests, same points (round 1's `:3371` is now `:3369` because the file moved by 2 lines) |
| missing line: `[] => Ok(String::new())` | `red_replay_section_without_a_filetype`, `red_replay_section_without_an_error` | `:3242` message assertion; **`:3258` message assertion** | same tests; **`without_an_error` moved from `expect_err` (`:3255`) to the message assertion** |
| duplicate, record: `[x, ..]` | `red_replay_duplicate_error` | `:3276` | same |
| duplicate, `evidence_of` | `red_evidence_of_duplicate_filetype` | `:3347` | same |
| exemption | `red_exempt_row_must_match` | `:3309` | same |
| not-run | `red_replay_not_run_with_evidence` | `:3296` | same |

- The new check does not change which test turns red under any mutation.
- It does change *where* one test fails. With the missing-line check off, a deleted `# error:` line gives error `""`. The section is right-typed, so the new error check now rejects it with the message `reports error ""`. `red_replay_section_without_an_error` therefore fails at its `no # error: line` message assertion, not at `expect_err`.
- So there is no longer a clean `expect_err` red for the missing-line check. Both missing-line tests now tell the causes apart by their message, as round 1 accepted for the filetype one. That is still sound, but the test's doc comment now says the opposite (punch item 1).
- The scratch worktree has been removed (`git worktree remove` and `prune`).

**Check 4: the live paths.**
- Every live path calls the same `inventory::check_read`:
  - `inventory_oracle.rs:180` (`live_check`, used by `live_checked`, `live_lines`, `live_parity` and `png_webp_live_parity`);
  - `real_shapes.rs:92` (`live_lines`).
- The replay path is `inventory_corpus.rs:608` (`checked_record_text`).
- There is no second copy of the rule. So a live right-typed reading with an `Error` fails through the new guard.

**Check 5: text.**
- The `rtk proxy grep -rn "not judged"` hits are all in other judges or done specs: `strip_webp_live`, `i3_judge`, `exif_block_records`, `c2pa_shapes`, SPEC-059 and SPEC-060. None is in the SPEC-075 code, the spec or the CHANGELOG.
- These are accurate and consistent with the code:
  - the CHANGELOG entry;
  - the `check_read` doc;
  - the section comment `inventory_oracle.rs:3072`;
  - the test doc at `:3314`;
  - the spec's corrected measurement, rule 3, decisions, out-of-scope line, AC5 and Failing Tests (with the error check added to the red list).
- Two leftovers:
  - The doc comment at `tests/inventory_oracle.rs:3245-3246` (punch item 1).
  - The spec's "Measured at design" bullet still reads **"755 readings are the expected type with no error"**, and the next bullet then corrects it to 831 (optional item 2).
- The timeline line that says "76 right type with an Error" is a historical log. I left it.

**Check 6: gates** (all on `a7914d60`):
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` (1.90.0, my own background run): 63 binaries, 2424 passed, 0 failed, 35 ignored, 0 `SKIP` lines.
- `just lint`: 0, run with `RUSTUP_TOOLCHAIN=1.90.0` exported. Without the export it picks nightly, which has no rustfmt. That is environment, not a defect.
- `cargo +stable clippy --all-targets -- -D warnings`: 0.
- `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`: 0.
- `just validate`: 0.
- The tree is clean afterwards. `fuzz/Cargo.lock` is unmodified.

### Punch list

1. **Required.** `tests/inventory_oracle.rs:3245-3246`. The doc comment of `red_replay_section_without_an_error` says "Its filetype is right, so only the missing-line check can fail it." Since `04fb33a0` that is false: with the missing-line check off, the error check also fails the section (error `""`), and the test is told apart only by its `no # error: line` message assertion.
   - **Fix:** reword it to say both checks would reject the section and the message assertion is what pins the missing-line check. For example: "Its filetype is right. With the missing-line check off, the error check would still reject the empty error, so the message assertion is what pins this check."
   - Comment only; no code change.
2. **Optional.** The SPEC-075 spec's "Measured at design" bullet "**755 readings are the expected type with no error.**" is contradicted by the next bullet (831).
   - **Fix:** prefix it, e.g. "755 readings were counted at design as the expected type with no error (831 after the correction below)", or fold the two bullets together.

### Cost self-report

- **Tokens (total):** null. The verifier cannot read its own token count, so the orchestrator records it from the task-notification usage.
- **Estimated USD:** null
- **Duration (minutes):** about 40. The full suite and the seven mutation runs ran in the background, in parallel.
- **Source of the number:** harness report (the orchestrator's task notification)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in code.
- **Follow-up work identified:** none beyond the punch list.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — "The other five checks" counts the two duplicate checks as one. I re-ran all six from round 1 to be safe.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — A new guard can change *where* an existing red test fails even when it does not change *which* test fails. The red-proof check should ask for the failing line as well as the test name.

3. **If you did this task again, what would you do differently?**
   — Pass the extra `--test` flags as separate words. zsh does not word-split `$extra`, so my first error-check run failed to start and had to be redone.
