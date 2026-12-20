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
  id: HANDOFF-213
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
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 174448             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 15
  branch: spec/exiftool-absence-judges-2d
  pr: 122
  completed_at: 2026-12-20         # YYYY-MM-DD
  notes: "From the final task-notification usage: 174,448 subagent tokens, 876,688 ms (14.6 min, rounded up to 15); the agent estimated about 50 before the orchestrator recorded it."
  # notes: double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-20
---

# HANDOFF-213: ExifTool read-succeeded check, part 2d: the inventory judge (SPEC-075) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-075 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec, not against the builder's account of it. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges-2d`, PR jysf/diamond-exif#122.
  Do not commit code. Write only this handoff's `## Handback` and front
  matter, then commit and push that file alone.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-075-exiftool-read-succeeded-check-part-2d-the-inventory-judge.md`;
  3. HANDOFF-212's `## Handback`, the builder's claims and deviations;
  4. `git diff origin/main...HEAD -- tests examples CHANGELOG.md`, the
     records excepted.

## What to check

1. **Every reading is checked.** By grep, not from the handback: every
   `inventory::parse_record`, `RECORD_DIR` read, `COMMAND_ARGS` run and
   `live_lines` in `tests/` and `examples/` goes through
   `inventory_corpus::checked_record` or the live check before any judging.
   - The only exceptions allowed are the recorder, `probe.rs` (its record
     must be checked by the harness first), the sweep and round-trip tests,
     and the Canon `-T` record. Rule on each exception the builder lists.
   - Confirm with a mutation that drops the evidence from live runs that
     the live paths fail.
2. **The evidence.**
   - `evidence_of` reads the same run's stdout, takes the value after the
     first `: ` after the tag name, and fails on a second line of either.
   - `parse_stdout` is unchanged.
   - The expected type is `Input::ext()` for every section, including
     `real-shapes` and `png-webp`.
3. **The rule matches the spec.**
   - A right-typed reading passes whatever its `# error:` says.
   - A reading of any other type passes only on an exact row.
   - Missing, duplicate, and not-run-with-evidence lines fail.
   - `INVENTORY_READ_FAILS` is exactly the spec's 30 rows, keyed by
     section.
   - Show by temporary edits that an extra row, a missing row, a changed
     field and a moved row each fail the sweep, and that it counts 942.
4. **The red tests are honest.** In a scratch worktree (`git worktree add
   /private/tmp/claude-501/verify075 HEAD`):
   - disable each check alone: type, missing line, duplicate (record and
     `evidence_of`), exemption match, not-run;
   - confirm each red test fails under its own check, at its own
     assertion, and asserts `inventory_read:`;
   - confirm `right_type_with_an_error_passes` stays green throughout;
   - rule on the builder's extra `red_replay_section_without_an_error` and
     on `red_replay_section_without_a_filetype` failing only at its message
     assertion when the missing-line check is off;
   - rule on `check_read` written as two independent guards.
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`.

   Then remove the worktree.
5. **The records.**
   - `git diff --numstat origin/main...HEAD -- tests/oracle-fixtures`
     sums to `1884 0`, in the seven inventory files only.
   - Every added line is an evidence line straight after `## name`; the 2
     not-run sections have none; every record round-trips.
   - Spot-check five readings against live ExifTool 13.55 with the
     inventory command, including an exempt row, a right-typed reading
     with an `Error`, a `real-shapes` input and a duplicate `seed-audit`
     section. Use an alarm and no `-m`.
6. **Gates.** Run `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`
   yourself in the background (0 failed, 0 SKIP), plus `just lint`,
   `cargo +stable clippy --all-targets -- -D warnings`,
   `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`.
7. **Scope:** no change to `src/`, `parse_stdout`, `KNOWN_DIVERGENCES`,
   the command, any listing line, `probe.rs`, or any inventory diff or
   mutation result. `inventory.rs` stays std plus `exif_core`. The
   CHANGELOG is accurate. Rule on the type changes (`Vec<String>` fields,
   `ParseError::Evidence`, `section_text`'s new argument).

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
   - `status: completed`, `basis: agent-result`, `pr: 122`;
   - `tokens_total: null`, with a note that the orchestrator records it.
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
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ APPROVED at `bd10c98b` (code last changed at `a0be4a9b`; the later commits are records only). There is one finding for the orchestrator, about the spec's design measurement rather than the build. See "Finding" below.

**Check 1: every reading is checked.**
- I grepped `parse_record`, `RECORD_DIR`, `COMMAND_ARGS`, `live_lines`, `live_read(`, `record_file(` and `parse_stdout(` across `tests/` and `examples/`:
  - **Checked loader:** `inventory_oracle.rs` `records()`, `shape_record()`, `png_webp_record()`; `real_shapes.rs` `recorded()`; `mutation_oracle.rs` `inv_theirs` and `inventory_pair_probe`.
  - **Live check:**
    - `inventory_oracle.rs` `live_read` (`:158`, the only `COMMAND_ARGS` run in the file). It is called by `live_lines` (via `live_checked`, used at `:1839` and `:1951`), by `live_parity` and by `png_webp_live_parity`. The last two call `live_check` by the canonical key and compare the evidence with the committed section.
    - `real_shapes.rs` `live_lines` (`:83`) uses `check_read` for `jpg`.
- **Rulings on the exceptions:**
  - **Recorder** (`oracle_record.rs` `:820` and `:870`): allowed. It writes, and it fails on a duplicate through `evidence_of`.
  - **`probe.rs:260`:** allowed. It is unchanged, and the harness loads the same `png-webp` record through `checked_record` before it runs the probe (`mutation_oracle.rs:2045`).
  - **The sweep and round-trip tests:** allowed. They call `Section::evidence()` on every section, and the sweep judges each reading against the table.
  - **`inventory_oracle.rs:671`:** allowed. It parses synthetic text.
  - **`real_shapes.rs:406`:** allowed. It is the Canon `-T` record (`tools::parse_record`).
  - **`inventory_oracle.rs:429` and `theirs()`:** allowed. Both run on synthetic listings in unit tests.
- **Mutation:** I replaced `evidence_of` in both live paths with `Evidence { "-", "-" }`. Seven `inventory_oracle` tests failed:
  - `live_inventory_parity_on_hand_built_fixtures`, `_on_the_seed_corpora` and `_on_the_audit_tag_fixtures`;
  - `png_webp_live_parity`, `new_fixture_records_replay_and_reproduce` and `mpimage_group_count_equals_embedded_image_regions_on_the_mpo_fixtures`;
  - `red_live_plain_text_png`.

  `real_shapes::every_builder_is_read_by_exiftool_as_intended` also failed. The log has 1162 lines with `inventory_read:`.

**Check 2: the evidence.**
- `evidence_of` reads the stdout of the same run (`live_read`, `real_shapes::live_lines`, and both recorders). It matches the tag as the second whitespace word after `[group]`, so a `Warning : Error ...` value is never taken for an `Error` tag. The value is the text after the first `: ` that follows the tag name. A second line of either tag fails.
- It also adds an empty-value check, which the spec did not ask for. It is harmless.
- `parse_stdout` is unchanged: the only removed lines in `inventory.rs` are the doc comment and signature of `section_text`.
- The expected type is `Input::ext()` everywhere:
  - `expected_types` in the checked loader and the sweep;
  - `input.ext()` in `live_check`;
  - `png-webp` and `real-shapes` included. `real_shapes::live_lines` passes `"jpg"`, and its temporary file is `.jpg`.

**Check 3: the rule.**
- `check_read`:
  - a right-typed reading never consults the table;
  - a wrong type with no row fails;
  - a wrong type with a row must match it in both fields.
- `Section::evidence()` fails on a missing line, on two lines, and on a not-run section that carries evidence.
- **The table:** `INVENTORY_READ_FAILS` equals the spec's 30 rows, in the same order. I checked this by script (spec table == code table == the wrong-typed readings in the records).
- **Sweep edits** (each reverted):

  | edit | where it fails |
  |---|---|
  | extra row | `table.len() == 30` (31) |
  | missing row | `table.len() == 30` (29) |
  | changed field | the set difference, naming both sides |
  | moved row | the set difference, naming both sides |

  With the length assertion also removed, the extra row still fails at the set difference.
- The sweep counts 942, and the round-trip test counts (942, 2).

**Check 4: the red tests** (scratch worktree, one check disabled at a time; each run covered the 19 tests the builder named):

| check disabled | failing tests, at their own assertion |
|---|---|
| type: `if false && (!right && row.is_none())` | `red_replay_jpg_read_as_txt` (expect_err, `:3212`), `red_replay_png_with_no_type` (expect_err, `:3226`), `red_live_plain_text_png` (`Ok(_)` panic, `:3371`) |
| missing line: `[] => Ok(String::new())` | `red_replay_section_without_an_error` (expect_err, `:3255`), `red_replay_section_without_a_filetype` (message assertion `no # filetype: line`, `:3242`) |
| duplicate, record: `[x, ..] => Ok(x.clone())` | `red_replay_duplicate_error` (expect_err, `:3276`) |
| duplicate, `evidence_of`: `if false && found.is_some()` | `red_evidence_of_duplicate_filetype` (first expect_err, `:3349`) |
| exemption: `if false && (row.1 != … \|\| row.2 != …)` | `red_exempt_row_must_match` (expect_err, `:3309`) |
| not-run: `if false && (!filetype.is_empty() \|\| !error.is_empty())` | `red_replay_not_run_with_evidence` (expect_err, `:3296`) |

- `right_type_with_an_error_passes` and the sweep stayed green under all six. Every red test asserts `inventory_read:`.
- **Rulings:**
  - **The extra test `red_replay_section_without_an_error`:** accepted. It is the only clean red for the missing-line check, because a deleted `# filetype:` is also a wrong type.
  - **`red_replay_section_without_a_filetype` failing only at its message assertion:** accepted. With the missing-line check off, the type check still catches the deleted line, and the message assertion tells the two causes apart.
  - **`check_read` as two independent guards:** accepted. It is equivalent to the spec's rule, it is what lets each check be disabled alone, and it keeps the table off the right-typed path.
- The scratch worktree has been removed.

**Check 5: the records.**
- `git diff --numstat origin/main...HEAD -- tests/oracle-fixtures` sums to `1884 0`, in the seven inventory files only. The two Canon `-T` records are unchanged.
- I parsed the diff by script: there are 942 `# filetype:`/`# error:` pairs, each straight after a `## ` context line, and no other added line.
- The two not-run sections (`seed-tiff_ifd/two-hop-cycle` and `seed-audit/tiff-two-hop-cycle`) have no evidence. No record file has a duplicate section name.
- `every_record_round_trips_with_its_evidence` passes.
- **Live ExifTool 13.55, all 942 run sections, not only five** (`perl -e 'alarm 30'`, no `-m`, `exiftool -a -u -G1 -H -s`, inputs dumped from `inventory_corpus::inputs`): parsed strictly, every (section, filetype, error) equals the record.
- **The five named spot-checks:**

  | reading | live | record |
  |---|---|---|
  | exempt `seed-audit/audit-empty-marker` | `Error : File is empty` | `-` / `File is empty` |
  | right-typed `png-webp/png-shape-meta-iccp` | `Warning : Error inflating iCCP`, `FileTypeExtension : png` | `png` / `-` |
  | `real-shapes/mpo-two-le` | `jpg` | `jpg` / `-` |
  | duplicate `seed-audit/tiff-truncated-header` | `Error : File format error` | `-` / `File format error` |
  | `png-webp/webp-header-rifx` | no type, no error | `-` / `-` |

**Check 6: gates.** All ran on `bd10c98b`:
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` (1.90.0, my own background run): 63 binaries, 2424 passed, 0 failed, 35 ignored, 0 `SKIP` lines.
- `just lint`, `cargo +stable clippy --all-targets -- -D warnings`, `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`: all exit 0.
- The tree is clean afterwards, and `fuzz/Cargo.lock` is unmodified.

**Check 7: scope.**
- Untouched: `src/`, `probe.rs`, `parse_stdout`, `KNOWN_DIVERGENCES`, `COMMAND_ARGS` and every listing line. No inventory diff or mutation result moved (the full suite is green).
- `inventory.rs` still imports only std and `exif_core`, and the checked loader lives in `inventory_corpus.rs`.
- The CHANGELOG is accurate (942, 1884, 30, `Input::ext()`, test-only).
- **Type changes:** accepted.
  - `Vec<String>` fields let a duplicated line parse so the checked loader can name it.
  - `ParseError::Evidence` carries the `inventory_read:` message.
  - `section_text(.., Option<&Evidence>, ..)` is the writer for the new field.
- `just decisions-audit --changed` gives advisories only (DEC-012, DEC-023, DEC-024). None is affected by a test-only change.

**Finding for the orchestrator (not a build defect).** The spec's "76 readings are the expected type with an `Error` line" does not hold in ExifTool 13.55:
- **The measurement.** Across all 942 live listings, the only `[ExifTool] Error` tags are the 17 in the table: 16 `File format error` and 1 `File is empty`. The "Error inflating ...", "Error reading RIFF file (corrupted?)" and "Error reading value for IFD0 entry N" texts are values of `[ExifTool] Warning` lines. 81 right-typed sections carry one.
- **The likely cause.** The design's scratch recorder probably matched "Error" in the Warning values. My own first, loose grep did the same.
- **What it does not change.** The rule, the 30 rows, AC5 (still a valid synthetic pin) and the build.
- **What it does change:**
  - jysf's "Right type is enough" choice was presented with 76 errored readings that do not exist.
  - The "Decided at design" claim, that such errors are "kept in the record, so a change shows in live parity", is false for them: the Warning lines are in neither `# error:` nor `# stderr:`.
- **Recommended:**
  - correct the spec's "Measured at design" and "Decided at design" text at ship;
  - ask jysf whether `[ExifTool] Warning` lines of a right-typed reading should be recorded (a possible follow-up spec).

### Cost self-report

- **Tokens (total):** null. The verifier cannot read its own token count, so the orchestrator records it from the task-notification usage.
- **Estimated USD:** null
- **Duration (minutes):** about 50 (the full suite took about 15 of it, run in the background)
- **Source of the number:** harness report (the orchestrator's task notification)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The builder's deviations are all accepted: two-guard `check_read`, the extra red test, `Vec<String>` fields, `ParseError::Evidence`, and the new `section_text` argument.
  - `evidence_value` rejects an empty value. The spec did not ask for this, and it is harmless.
- **Follow-up work identified:**
  - Correct SPEC-075's design measurement (the 76 "Error" readings are `Warning` lines).
  - Possibly record `[ExifTool] Warning` evidence for right-typed readings (needs jysf's decision).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff asked for a spot-check of "a right-typed reading with an `Error`". None exists, and confirming that took a full live pass.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The difference between ExifTool's `Error` and `Warning` tags. A design measurement should grep the tag column, not the value.

3. **If you did this task again, what would you do differently?**
   — Dump the inputs and run the strict full live pass first, so that it settles the records check and the spot-checks together.
