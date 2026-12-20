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
  id: HANDOFF-212
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  agent: claude-sonnet-5-5                     # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                     # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/exiftool-absence-judges-2d
  pr: null
  completed_at: 2026-12-20              # YYYY-MM-DD
  notes: "tokens_total is null: the implementer cannot read its own session transcript; the orchestrator records it."                     # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-212: ExifTool read-succeeded check, part 2d: the inventory judge (SPEC-075) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-075 to `claude-sonnet-5-5`
(implementer) for **build**. The change is test-only:
- the inventory recorders keep the `[File] FileTypeExtension` and
  `[ExifTool] Error` lines of the same `-H` run, and write them as
  `# filetype:` and `# error:` straight after `## name`;
- every record load goes through one checked loader, and every live run
  checks its evidence. A reading passes if it is the expected type
  (`Input::ext()`), or if it matches one of 30 `INVENTORY_READ_FAILS` rows
  exactly. An `Error` on a right-typed reading is recorded, not judged;
- each check gets a red test.

Build it red, then green.

- **Branch:** `spec/exiftool-absence-judges-2d`, from `origin/main`
  `b256df5c`. The design commits are on it. Open no PR.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-075-exiftool-read-succeeded-check-part-2d-the-inventory-judge.md`. Its "Measured at design" and
     "The rule" are binding, including the 30-row table;
  3. `tests/support/inventory.rs` (`parse_stdout`, `Section`,
     `section_text`, `parse_record`), and its header: the probe crate
     copies it, so it stays std plus `exif_core`;
  4. `tests/support/inventory_corpus.rs` (`Input::ext`, `distinct`);
  5. `examples/oracle_record.rs` `record_inventory`, both loops;
  6. the sites the spec lists in `tests/inventory_oracle.rs`,
     `tests/real_shapes.rs` and `tests/mutation_oracle.rs`.

## Work order

1. **Red.**
   - Add the Failing Tests, `INVENTORY_READ_FAILS`, the `Section` fields
     and `evidence_of`, with the check stubbed to return `Ok`.
   - Commit this alone as red, and show the failures.
2. **Helpers.**
   - Parse and write the evidence lines, keeping the round trip exact.
   - Write `evidence_of`, and use it in both recorder loops and every live
     run.
   - Write the check and the checked loader.
3. **Re-record** with `just oracle-record`, once, and apply the spec's two
   diff checks. They must give `1884 0` and empty output; if not, stop and
   report. The full recorder rewrites every oracle's records, and all of
   them except the seven inventory files must come out byte-identical.
4. **Wire** every site (AC7).
5. **Red proofs.**
   - Disable one check at a time: type, missing line, duplicate (record
     and `evidence_of`), exemption match, and not-run.
   - Show that each red test fails only under its own check, at its own
     assertion, and that `right_type_with_an_error_passes` stays green
     throughout.
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`.
   - Restore each change, and report the table.
6. **Full suite and gates** (AC8, AC9), on the commit you hand back.

## Stop and report

Stop and report, rather than working around it, if:
- the re-record diff is anything but the 1884 evidence lines;
- the failed set is not the spec's 30 rows, field for field;
- a listing has two `FileTypeExtension` or two `Error` lines;
- an inventory diff, divergence, class count or mutation result moves.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put
  an alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec075-build/`. Never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- The full suite takes about 12 minutes; run it in the background. **The
  last full-suite run must be on the commit you hand back**: if you change
  code after it, run it again.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

Part 3, the two Canon `-values` records, judging `# error:` on a
right-typed reading, and any change to `parse_stdout`,
`KNOWN_DIVERGENCES`, the command, a listing line or `probe.rs`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null`
     and `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with:
   - the commits and the red output;
   - the evidence for each AC, including the diff numbers and the set of
     30;
   - the red-proof table and the call-site list;
   - the gates, naming the commit the full suite ran on;
   - any deviations.
3. Set both statuses to `completed`. Run `just advance-cycle SPEC-075
   verify`, and tick `- [x] build` in the timeline.
4. Commit and push.
5. Reply with that summary.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges-2d`; no PR opened.
- **Completed at:** 2026-12-20
- **All acceptance criteria met?** yes.

**Commits (oldest first)**
- `1668952f` red: the tests, `INVENTORY_READ_FAILS`, the `Section` fields, `evidence_of` and the checked loader, with `check_read`, `Section::evidence` and the `evidence_of` duplicate check stubbed to pass. The records were not yet re-recorded. Red output: 11 of the 18 tests of the new group failed (7 others in the filter passed) (`inventory_read_fails_is_exactly_the_failed_readings`: 944 sections where 942 run sections were expected; `every_record_round_trips_with_its_evidence`; the five `red_replay_*`; `red_exempt_row_must_match`; `right_type_with_an_error_passes`; `red_evidence_of_duplicate_filetype` ("two FileTypeExtension lines" did not fail); `red_live_plain_text_png` ("a plain-text file read as txt must fail the live check")). Most failed only because the records had no evidence yet; the last two failed because the stubbed check let the bad input through.
- `aca51454` green: real checks, 1884 evidence lines from one `just oracle-record`, the wiring, and the restructured `check_read`.
- `a0be4a9b` docs: CHANGELOG and the STAGE-021 backlog line. **The full suite ran on this commit.** The only commit after it is this handback (a doc-only change).

**AC1, evidence.**
- Re-record diff `git diff --numstat tests/oracle-fixtures | awk '{a+=$1; d+=$2} END {print a, d}'` printed `1884 0`. The second check (`grep '^+[^+]' | grep -v '^+# \(filetype\|error\): '`) printed nothing.
- Added per file: `audit-tags` 82, `fixtures` 142, `png-webp` 1276, `real-shapes` 34, `seed-audit` 190, `seed-jpeg_segments` 90, `seed-tiff_ifd` 70. No other record file changed (all other oracles byte-identical).
- `every_record_round_trips_with_its_evidence` rebuilds every record from `parse_record` and `section_text` and requires equal text; it counts 942 run sections and 2 not-run.
- No listing had two `FileTypeExtension` or two `Error` lines (the recorder would have panicked).

**AC2, exemptions.** `INVENTORY_READ_FAILS` holds the 30 rows. `inventory_read_fails_is_exactly_the_failed_readings` counts 942 run sections, requires the failed set to equal the table field for field, and passes: the re-recorded records gave exactly the spec's 30 rows, so nothing was adjusted. Temporary edits, each reverted:
| edit | result |
|---|---|
| an extra row (`fixtures/exif-basic-le`) | fails at the table-length assertion (`left == right`, 30) |
| a missing row (`audit-empty-marker`) | fails at the same table-length assertion |
| a changed field (`"File is empty!"`) | fails at the set difference, naming the row and the unmatched reading |
| a row moved to another section (`seed-tiff_ifd/audit-empty-marker`) | fails at the set difference, naming both |

**AC3 to AC6.** Each is a test in `tests/inventory_oracle.rs`, asserting the `inventory_read:` prefix, the section and the cause: `red_replay_jpg_read_as_txt`, `red_replay_png_with_no_type`, `red_replay_section_without_a_filetype`, `red_replay_duplicate_error`, `red_replay_not_run_with_evidence`, `red_exempt_row_must_match`, `right_type_with_an_error_passes`, `red_evidence_of_duplicate_filetype`, `red_live_plain_text_png`. One extra test, `red_replay_section_without_an_error`, is added (see deviations). The live test skips loudly through `live_gate` and fails under `DIAMOND_EXIF_REQUIRE_ORACLE=1` without ExifTool (the same gate as its siblings). The existing live parity and `real_shapes` live tests pass.

**Red proofs (AC red-proof step).** One check disabled at a time, running the new-group tests (19 tests):
| check disabled | tests that fail (and where) | control and sweep |
|---|---|---|
| type comparison: `if false && (!right && row.is_none())` | `red_replay_jpg_read_as_txt` (`expect_err`), `red_replay_png_with_no_type` (`expect_err`), `red_live_plain_text_png` (live check `panic!`) | green |
| missing-line: the `[]` arm returns `Ok(String::new())` | `red_replay_section_without_an_error` (`expect_err`); `red_replay_section_without_a_filetype` fails at its message assertion (see deviations) | green |
| duplicate, record: `[x, ..]` | `red_replay_duplicate_error` (`expect_err`) | green |
| duplicate, `evidence_of`: `if false && found.is_some()` | `red_evidence_of_duplicate_filetype` (`expect_err`) | green |
| exemption match: `if false && (row.1 != ev.filetype || row.2 != ev.error)` | `red_exempt_row_must_match` (`expect_err`) | green |
| not-run: `if false && (!self.filetype.is_empty() || !self.error.is_empty())` | `red_replay_not_run_with_evidence` (`expect_err`) | green |

`right_type_with_an_error_passes` and `inventory_read_fails_is_exactly_the_failed_readings` stayed green under all six. Every edit was reverted with `git checkout`.

**AC7, call sites.** Grep of `inventory::parse_record`, `RECORD_DIR`, `live_lines` and `COMMAND_ARGS` in `tests/` and `examples/`:
- checked loader: `inventory_oracle.rs` `records()`, `shape_record()`, `png_webp_record()`; `real_shapes.rs` `recorded()`; `mutation_oracle.rs` `inv_theirs`, and `inventory_pair_probe` (checks the `png-webp` record before it hands the path to the probe);
- live check: `inventory_oracle.rs` `live_lines` (via `live_checked`), `live_parity` and `png_webp_live_parity` (`live_read` plus `live_check` by the canonical key, plus the evidence compared with the committed section); `real_shapes.rs` `live_lines` (checks for `jpg`, no table);
- not checked, by design: the recorder (`examples/oracle_record.rs`, writes the evidence), `probe.rs:260` (the code under mutation), the sweep and round-trip tests, which read `parse_record` themselves and judge each section's evidence (`Section::evidence`), and the synthetic text of `replay_inventory_headers_record_command_version_and_stderr`. `real_shapes.rs:406` reads a `-T -n -s3` Canon record, not an inventory record (a non-goal).

**AC8, nothing else moves.** The full suite passes with no inventory diff, divergence, class count or mutation result changed.

**AC9, gates (on commit `a0be4a9b`).**
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` (toolchain 1.90.0): 63 test binaries, 2424 passed, 0 failed, 35 ignored, 0 SKIP lines.
- `just lint`, `cargo +stable clippy --all-targets -- -D warnings`, `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` all pass.

### Cost self-report

- **Tokens (total):** null. The implementer cannot read its own session transcript; the orchestrator records it.
- **Estimated USD:** null
- **Duration (minutes):** about 75 (including the 4-minute re-record and the 12-minute full suite)
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - **`check_read` is structured as two independent guards** (a wrong type with no row fails; a wrong type with a row must match it field for field), so each check can be disabled alone. A right-typed reading never consults the table.
  - **One extra test**, `red_replay_section_without_an_error`. Deleting `# filetype:` (the spec's test) also makes the type wrong, so with the missing-line check off it still fails the type check; only the message assertion (`no `# filetype:` line`) tells the two apart. The new test deletes `# error:` on a right-typed section, which only the missing-line check can fail.
  - `Section` holds `filetype: Vec<String>` and `error: Vec<String>` (the raw lines) so a record with two still parses and the checked loader judges it; `Section::evidence()` returns the single `Evidence`. `ParseError` gains an `Evidence(String)` variant for `evidence_of`. `section_text` gains an `Option<&Evidence>` parameter.
  - Messages from `Section::evidence()` name the bare section name; those from `check_read` name `corpus/name`.
- **Follow-up work identified:** none.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking. "Disable the check, show only its own red test fails" is not literally possible for the missing-`# filetype:` test, since the deleted line is also a wrong type; I added a test on `# error:` for a clean proof.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Write `check_read` as independent guards from the start, so the red proofs need no restructuring.
