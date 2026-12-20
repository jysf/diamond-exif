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
  id: HANDOFF-211
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-20
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-074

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
  tokens_total: 145045             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 13
  branch: spec/exiftool-absence-judges-2c
  pr: 121
  completed_at: 2026-12-20         # YYYY-MM-DD
  notes: "From the final task-notification usage: 145,045 subagent tokens, 774,440 ms (12.9 min, rounded up to 13); the agent estimated about 45 before the orchestrator recorded it."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-20
---

# HANDOFF-211: ExifTool read-succeeded check, part 2c: the exif-block judge (SPEC-074) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-074 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec, not against the builder's account of it. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges-2c`, PR jysf/diamond-exif#121.
  Do not commit code. Write only this handoff's `## Handback` and front
  matter, then commit and push that file alone.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-074-exiftool-read-succeeded-check-part-2c-the-exif-block-judge.md`;
  3. HANDOFF-210's `## Handback`, the builder's claims and deviations;
  4. `git diff origin/main...HEAD -- tests examples CHANGELOG.md`, the
     records excepted.

## What to check

1. **Every reading is checked.** By grep, not from the handback: every
   `check_record`, `parse_record`, `record_all`/`record_shape`,
   `read_live` and `read_live_checked` use in `tests/exif_block_oracle.rs`
   either goes through a read check before any judging, or only edits a
   record that is then checked.
   - Confirm that the replay of every committed record runs the read check
     on every run section.
   - Confirm that the live re-record checks its fresh records.
2. **The evidence run.**
   - Rows are matched to files by `FileName`, never by position.
   - A file with no row fails.
   - It covers the same files the listing read, in the same directory,
     before they are removed.
   - Same for `read_live`.
3. **The rule matches the spec.**
   - `dng` applies only to the source of a `dng/` shape, and `tif` to
     everything else.
   - Values are compared exactly.
   - Missing and duplicate lines fail.
   - `EXIF_BLOCK_READ_FAILS` is exactly two rows, keyed by (shape,
     section).
   - Show by temporary edits that an extra row, a missing row, a changed
     field and a moved section each fail the sweep.
4. **The red tests are honest.** In a scratch worktree (`git worktree add
   /private/tmp/claude-501/verify074 HEAD`):
   - disable each check alone: type, error, missing line, duplicate,
     exemption match, and the per-section type rule;
   - confirm that each red test fails under its own check, at its own
     assertion, and asserts `exif_block_read:`;
   - rule on the builder's note that, with the missing-line check disabled,
     the test still fails, but only on its message (the type check then
     catches it).
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`.

   Then remove the worktree.
5. **The records.**
   - `git diff --numstat origin/main...HEAD -- tests/oracle-fixtures`
     sums to `6096 0`.
   - Every added line is an evidence line, placed straight after
     `# input:` or `# output:`.
   - The 2 not-run sources have none.
   - Every record round-trips.
   - Spot-check five readings against live ExifTool 13.55, including a
     `dng/*` source and a `no-ifd0` source, with an alarm and no `-m`.
6. **Gates.** The builder did **not** re-run the full suite after the
   `ReadFail` struct fix (`75629019`). The architect ran it; still, run
   `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` yourself in
   the background (0 failed, 0 SKIP). Also run `just lint`,
   `cargo +stable clippy --all-targets -- -D warnings`,
   `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`.
7. **Scope:** no change to `src/`, `judge`, the selectors, any omission,
   pin or listing line. The CHANGELOG is accurate. Rule on the `ReadFail`
   struct deviation and on `exif_block_judge_is_the_only_copy`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  Use `perl -e 'alarm N; exec @ARGV' --` for alarms. For ExifTool: run it,
  never read its source.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put mutations only in the scratch worktree.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status: completed`, `basis: agent-result`, `pr: 121`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback`: the verdict first, then the evidence per check, then
   the punch list (if any).
3. Set both statuses to `completed`. Commit and push only this file.
4. Reply with the verdict and a short summary.

---

## Handback

**Verdict: ✅ APPROVED at `ea8a38f0`.** No punch list.

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges-2c`, jysf/diamond-exif#121
- **Completed at:** 2026-12-20
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ APPROVED (at `ea8a38f0`)

**Evidence per check**

1. **Every reading is checked** (grep over `tests/exif_block_oracle.rs`):
   - `check_record` `:110` is the replay, and it runs `check_read_evidence` on every run section (`exif_block_records.rs:639`) before judging. `:228`/`:231` (`must_fail`) check the control and the edited record.
   - `parse_record`: `:115` round-trips a record that just passed `check_record`. `:227` edits, then checks. `:292` only picks an edit target for `must_fail`. `:431` checks each fresh live record with `check_read_evidence`. `:765` is the AC2 sweep.
   - `record_all`: `:426` only; its records are compared byte for byte (so the evidence is compared too) and checked at `:431`. `record_shape` is only called by `record_all`; `examples/oracle_record.rs:357` only writes records.
   - `read_live` `:616`, `:1280` and `read_live_checked` `:914`, `:919` all go through the evidence run and `check_reading` with no exemptions.
   - Mutation E1 (the evidence run drops the `_s0.tif` and `bad.tif` rows) failed `exif_block_records_reproduce_live` ("the evidence run has no row for 0000_s0.tif") and all 7 `exif_block_judge_is_red_on_*` callers of `read_live` ("bad.tif: the evidence run has no row"). So every live path runs the check.
2. **The evidence run** (`exif_block_records.rs:809-834`): rows are keyed by the `FileName` column in a map, and a duplicate name is an error. A short row is an error. A missing row fails (`evidence_of` in `record_shape`, and `read_live_checked`; see E1). It runs on the same `paths`, in the same `dir`, before `remove_file`. `read_live_checked` does the same in its `Scratch` dir.
3. **The rule** (`:478`, `:532-573`): `dng` only for `section == "source"` of a `dng/` shape, else `tif`. Values are compared exactly, and missing or doubled lines fail. `EXIF_BLOCK_READ_FAILS` has two rows keyed by (shape, section). Temporary edits each failed `exif_block_read_fails_is_exactly_the_failed_readings` at `:797`:
   - A1, an extra row (`sample/le` source);
   - A2, a missing row (`no-ifd0/be`);
   - A3, a changed field (`File format errorX`);
   - A4, a moved section (`placed same 8`).

   A2, A3 and A4 also failed replay and the live re-record.
4. **The red tests are honest** (scratch worktree `/private/tmp/claude-501/verify074`, `DIAMOND_EXIF_REQUIRE_ORACLE=1`, one check disabled at a time, compound conditions wrapped; now removed):
   - **Type check off:** `red_replay_placed_read_as_txt`, `red_replay_dng_source_read_as_tif`, `red_replay_dng_placed_read_as_dng` ("still passes", `:232`) and `red_live_plain_text_tif` (`:920`) failed.
   - **Error check off:** `red_replay_placed_with_an_error` (`:232`) failed. `red_live_random_bytes_tif` failed at `:927`; the type check still refuses the file, but the message lacks `File format error`.
   - **Missing-line check off:** only `red_replay_section_without_a_filetype` failed, at its own `what` assertion (`:832`), with the message `filetype "" is not "tif"`. **Ruling: acceptable.** The type check is a second, independent guard on a missing line. The test pins the specific message, so it does tell the missing-line check apart and goes red when that check is off.
   - **Duplicate check off:** only `red_replay_duplicate_evidence` (`:232`) failed.
   - **Exemption match off** (`if true || (...)`): only `red_exempt_row_must_match` (`:232`) failed.
   - **Per-section rule off** (`if false && (...)`): the AC2 sweep (both `dng` sources appear as failures), replay, the live re-record and the two `dng` red tests failed. The `dng` red tests fail at their control (`:229`), not at their edit assertion. That is inherent: with the rule off, the committed `dng` source is itself refused. The rule is shown red by the sweep and by replay.
   - Every message asserted contains `exif_block_read:` and names the shape and section.
5. **The records:**
   - `git diff --numstat origin/main...HEAD -- tests/oracle-fixtures` sums to `6096 0` over 610 files, all in `exiftool-exif-block/`. No added line is anything but `# filetype:`/`# error:`.
   - All 3048 `# filetype:` lines directly follow an unchanged `# input:`/`# output:` line, and all 3048 `# error:` lines directly follow a `# filetype:` line.
   - The `# not run` sources of `ok-subifd-loop-{le,be}` have none.
   - The values are 3044 `tif`, 2 `dng`, 2 `-`; the errors are 3046 `-` and 2 `File format error`.
   - Replay round-trips all 610.
   - Live check: 25 readings, run one file at a time with `exiftool -s3 -f -FileTypeExtension -Error` under a 30 s alarm and no `-m`, all equal the records: every section of `dng/le`, `dng/be` (sources `dng`), `no-ifd0/be` (source `-`/`File format error`, placed `tif`), `sample/le` and `a005-type13/be`. The files were dumped by a scratch test from `recorded_shapes`/`plan_shape`.
6. **Gates** (in this worktree at `ea8a38f0`):
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 2411 passed, 0 failed, 35 ignored (pre-existing), 0 `SKIP`, EXIT 0.
   - `just lint`, `cargo +stable clippy --all-targets -- -D warnings`, `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` all pass. `just lint` needs `RUSTUP_TOOLCHAIN=1.90.0`: without it, rustfmt is missing for nightly.
   - `just decisions-audit --changed`: advisory only (DEC-024 on CHANGELOG.md; the change is consistent with it).
7. **Scope:**
   - No change to `src/`, `examples/`, `fuzz/`, `decisions/` or `tests/support/exif_block_judge.rs`. No selector, omission, pin or listing line moved.
   - The CHANGELOG entry is accurate: 610 records, 3048 readings, the type rule and the two exemptions.
   - **`ReadFail` as a struct: accepted.** It is clearer than a 4-tuple, and it keeps `exif_block_judge_is_the_only_copy` meaningful (that guard forbids a pin-shaped 4-tuple outside the judge). The guard was not weakened.
   - **`read_live_checked`: accepted**, as a thin `Result` layer under `read_live` that lets the live red tests assert the message.

**Non-blocking observations**
- Evidence lines on a `# refused:` section, or evidence placed mid-listing, are caught by replay's round-trip check (`exif_block_oracle.rs:115`), not by `check_record` itself. No committed record has a refused section, and replay always does both, so this is not a gap today.

### Cost self-report

- **Tokens (total):** null. The verifier has no token count; the orchestrator records it from the agent result.
- **Estimated USD:** null
- **Duration (minutes):** about 45
- **Source of the number:** none available to the agent (harness report via orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** the builder's two (`ReadFail` struct, `read_live_checked`), both accepted above. The STAGE-021 line was set at design, not by the builder.
- **Follow-up work identified:** none beyond 2d and part 3 (the live-only exif-block tests go on part 3's line at ship).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. `just lint` needs `RUSTUP_TOOLCHAIN=1.90.0` exported; the handoff says so, but it is easy to miss for `just`.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That a disabled per-section rule can only redden the `dng` red tests at their control, so "fails at its own assertion" cannot hold for that one check.

3. **If you did this task again, what would you do differently?**
   — Use `perl -0pi` with `/m` from the start; my first mutation batch silently skipped edits anchored on `^`, and the "did not apply" guard is what caught it.
