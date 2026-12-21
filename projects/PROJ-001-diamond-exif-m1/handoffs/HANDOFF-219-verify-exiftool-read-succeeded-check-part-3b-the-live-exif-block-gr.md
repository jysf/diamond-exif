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
  id: HANDOFF-219
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-20
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-077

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
  duration_minutes: 45
  branch: spec/exiftool-absence-judges-3b
  pr: 124
  completed_at: 2026-12-20         # YYYY-MM-DD
  notes: "tokens_total is null: the verifier sees no token count of its own; the orchestrator records it from the task-notification usage. Verdict at 2cad9159."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-219: ExifTool read-succeeded check, part 3b: the live exif-block grid and policy tests (SPEC-077) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-077 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec, not against the builder's account of it. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges-3b`, PR jysf/diamond-exif#124.
  The branch also holds SPEC-076's ship commit (`38804b4a`, documents
  only); it is out of scope. Do not commit code. Write only this handoff's
  `## Handback

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges-3b`, PR jysf/diamond-exif#124
- **Completed at:** 2026-12-20
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ APPROVED at `2cad9159` (code head `84f61550`; the two later commits touch only the handoffs and the spec's cost line)

**Check 1, every batch is checked.** `grep -n 'read_block_text\|check_live_batch'` over the two live files gives three `read_block_text` call sites, each with `check_live_batch` over the same `paths` on the line before it, while the files still exist: `tests/exif_block_live.rs:188` (before `:189`, the `live` worker of both grid tests), `tests/exif_block_policy_live.rs:302` (before `:303`, `run`, five tests) and `:582` (before `:587`, the malformed copies). The grid and `run` results are taken before any judging (`:215-241` and `:328-348`). Mutation M0 (`evidence_run` reports `txt` for every row) fails all seven live tests: both grid tests at `exif_block_live.rs:230` (`run_failures`) and all five `run` tests at `exif_block_policy_live.rs:340` (`policy/every-category/le source: filetype "txt" is not "tif"`).

**Check 2, the rule matches the spec.**
- Rows are matched by `FileName` (`evidence_run`, SPEC-074, unchanged); a file with no row fails with `exif_block_read: <shape> <section>: the evidence run has no row for <file>` (`tests/support/exif_block_records.rs:876-881`).
- `live_section` maps `<n>_src.tif` to `source` and every other name to its suffix (`b8`, `b1000`, `same_<preset>`, `other_<preset>`), never `source`.
- `expected_type`, `check_reading`, `read_succeeded` and `EXIF_BLOCK_READ_FAILS` are unchanged: the diff to `exif_block_records.rs` is one added hunk after `evidence_run` (`:836-913`).
- Exactness: each grid run asserts `read_checked == written` (2926) and `by_row == ["no-ifd0/be source", "no-ifd0/le source"]` (`exif_block_live.rs:234-240`); `run` asserts every batch's `by_row` is empty and `read_checked == written` (`exif_block_policy_live.rs:333-348`); the malformed test asserts `by_row` empty per batch and 56 files checked in all (`:584-586`, `:615`).
- **Ruling on the extra files-checked count: accepted, and needed.** An empty expected `by_row` set cannot see a skipped helper call, so without it the policy and malformed sites could not be shown red (M6, M7 below). It is a strengthening, not a drift.

**Check 3, the red tests are honest** (scratch worktree `/private/tmp/claude-501/verify077`, one change at a time, `cargo test --test exif_block_live --test exif_block_policy_live` with `DIAMOND_EXIF_REQUIRE_ORACLE=1`; control: 40 tests, 0 failed):

| Disabled | Failed (where) |
|---|---|
| M1 type comparison (`if false && (ft != expected)`) | `red_live_batch_source_plain_text` and `red_live_batch_dng_source_as_tif`, both at `:341` "the batch check passed a bad reading"; nothing else |
| M2 missing-row check (the push wrapped in `if false`) | only `red_live_batch_missing_row`, at `:433` |
| M3 per-section type rule (`if false && (...)` in `expected_type`) | `red_live_batch_dng_source_as_tif` at its control (`:402`, `filetype "dng" is not "tif"`), both grid tests (`shape 200 dng/le`) and all five policy tests (`shape 8 dng/le`) |
| M4 exemption match (`.find(\|r\| false && (...))`) | `live_batch_no_ifd0_source_passes_by_its_row` (`:463`) and both grid tests (the two `no-ifd0` sources, shapes 5 and 105) |
| M5 helper call, grid `live` | both grid tests at `:234`, files checked 0 vs 2926 |
| M6 helper call, policy `run` | all five policy tests at `:348`, files checked 0 vs written |
| M7 helper call, malformed copies | only `policy_judge_is_red_on_a_malformed_emptied_exif_ifd`, at `:584` (files checked, first batch `policy/exif-emptied/le`) |

- **Ruling on `red_live_batch_placed_random_bytes` staying red under M1:** acceptable. Its file carries `File format error`, so the error half of `check_reading` (SPEC-074's, which the spec does not list for disablement) still rejects it; the test asserts the section and `File format error`, which is what it is named for. The type comparison is shown red by the other two tests.
- **Ruling on `red_live_batch_dng_source_as_tif` failing at its control under M3:** acceptable and correct. With every expected type `tif`, a `tif` file given as a `dng/le` source is genuinely read-succeeded, so the red assertion cannot fire; the control (a real `dng/le` source must pass) is exactly what detects the lost per-section rule, and it fails naming `dng` vs `tif`.
- Each red test failed at its own assertion under its own check; no red test failed under an unrelated disablement except as listed. Scratch worktree removed afterwards.

**Check 4, nothing else moves.** `git diff --stat origin/main...HEAD -- tests/oracle-fixtures` is empty. Code unchanged outside the added hunks: the grid's shape, compared, with-entries and converted assertions (`exif_block_live.rs:282-295`) and all policy count assertions are untouched by the diff. Run with `--nocapture` at `2cad9159` and at `df2b8c03`, the printed output is identical (968 non-empty cross-order blocks; the categories-per-preset line; 56 malformed emptied files shown red), and both pass every test (the new five aside). Timings on this host, the two binaries: 19.9 s and 3.9 s at base, 34.7 s and 5.0 s at head (`--test-threads=1`).

**Check 5, gates** (run by me, on `2cad9159`): `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` with `RUSTUP_TOOLCHAIN=1.90.0`: 63 binaries, 2442 passed, 0 failed, 0 `SKIP`, exit 0. `just lint`, `cargo +stable clippy --all-targets -- -D warnings`, `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` (78 artifacts) all exit 0.

**Check 6, text.** The CHANGELOG entry is accurate (helper, call sites, exact table use, five red tests, no record or count change). The spec's rule, ACs and failing-test names match the code. One non-blocking note: the comments "One ExifTool run per shape" (`exif_block_live.rs:162`, `exif_block_policy_live.rs:278`) now sit above code that makes two runs per shape (the evidence run and the listing); the SPEC-077 comment beside each call says so, so I do not hold the verdict on it.

**Punch list:** none.

### Cost self-report

- **Tokens (total):** null; this agent sees no token count of its own, and the orchestrator records it from the task notification.
- **Estimated USD:** null
- **Duration (minutes):** about 45
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** the builder's two (two functions for the helper; an added files-checked count) are accepted above. The STAGE-021 backlog line is left for ship, as the builder said.
- **Follow-up work identified:** none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing; the handoff named every disablement and both rulings to make.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The grid's exact counts (976, 1952, 1660/1656) are not printed or asserted exactly, only as thresholds, so "unchanged" rests on the unchanged code plus the 2926 files-checked assertion.

3. **If you did this task again, what would you do differently?**
   — Run the base and head `--nocapture` comparison in the same pass as the mutants.
