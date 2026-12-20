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
  id: HANDOFF-209
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-19
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-073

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
  branch: spec/exiftool-absence-judges-2b
  pr: 120
  completed_at: 2026-12-19         # YYYY-MM-DD
  notes: "tokens_total null: the verifier cannot read its own usage; the orchestrator records it from the task notification. Approved at f1ffed46."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-209: ExifTool read-succeeded check, part 2b: the PNG and WebP strip judge (SPEC-073) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-073 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec, not against the builder's account of it. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges-2b`, PR jysf/diamond-exif#120.
  Do not commit code. Write only this handoff's `## Handback` and front
  matter, then commit and push that file alone.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-073-exiftool-read-succeeded-check-part-2b-the-png-and-webp-strip.md`;
  3. HANDOFF-208's `## Handback`, the builder's claims and deviations;
  4. `git diff origin/main...HEAD -- tests examples CHANGELOG.md`, the
     records excepted.

## What to check

1. **Every reading is checked.** By grep, not from the handback: every
   `parse_record`, `read_bytes`, `read_path` and `run_tool` use in
   `tests/strip_png_webp_oracle.rs` either goes through a read check
   before any judging or differential, or reads nothing. Rule on the
   builder's claim that the `run_tool` near line 780 is a classified write
   with no read.
2. **The deviations.** Rule on each:
   - `evidence_dup`;
   - the family taken from the fixture name prefix: can a record be checked
     against the wrong family and pass?
   - the error checked before the type;
   - `check_direct_read` with no exemption table;
   - `writer_mutants.rs` left unchecked, as part 3's scope;
   - the part 3 backlog line.
3. **`I3_READ_FAILS` is exact and pinned.**
   - The sweep compares every field, keyed by (fixture, section), and counts
     3369 read sections.
   - Show by temporary edits that an extra row, a missing row, a changed
     field, and a row moved to another section each fail.
4. **The red tests are honest.** In a scratch worktree (`git worktree add
   /private/tmp/claude-501/verify073 HEAD`):
   - disable each check alone: type, error, missing line, duplicate, and
     exemption match;
   - confirm that each red test fails only under its own check, at its own
     assertion, and asserts `i3_read:`.
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`.

   Then remove the worktree.
5. **The records.**
   - `git diff --numstat origin/main...HEAD -- tests/oracle-fixtures`
     sums to `6738 0`.
   - Every added line is `# filetype:` or `# error:`.
   - Refused sections got none.
   - Spot-check five sections' evidence against live ExifTool 13.55, with an
     alarm and no `-m`.
6. **Gates.**
   - Run `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` in the
     background: 0 failed and 0 SKIP.
   - Run `just lint`, `cargo +stable clippy --all-targets -- -D
     warnings`, `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and
     `just validate`.
7. **Scope:** no change to `src/`, `judge`, `compare`, any pin or any
   tag line. The CHANGELOG is accurate.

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
   - `status: completed`, `basis: agent-result`, `pr: 120`;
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

- **Branch / PR:** `spec/exiftool-absence-judges-2b`, jysf/diamond-exif#120
- **Completed at:** 2026-12-19
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ APPROVED at `f1ffed46`

**1. Every reading is checked (AC6), by grep of `tests/strip_png_webp_oracle.rs`:**
- `parse_record` :104, inside `checked()`, which calls `check_record_read` before returning. `committed()` :110 and `live()` :129 both go through it, so every judge and differential load is checked. `records_reproduce_live` :295 also checks the live text.
- `parse_record` :1624, in `replay_failure` (the red tests), followed by `check_record_read` at once.
- `read_bytes` :1413 (additivity probe) and :1534 (SEAL probe): each is followed by `check_direct_read` before its lines are used.
- `read_bytes` :1728, in `live_direct` (the three live red tests), followed by `check_direct_read`.
- `run_tool` :782: the builder is right. It runs `exiftool -all= -o <existing>` and passes only status, existence and stderr to `classify_write`. It is a write, and it reads no tags, so no read check applies. (The spec's ":769, a direct reading" was a misdescription.)
- `read_path`: not used in the file. In `i3_records.rs` the recorder's `read_bytes`/`read_path` output reaches a test only through `live()` or `records_reproduce_live`, both checked.

**2. The deviations:**
- `evidence_dup`: accepted. The parser keeps the first value and sets the flag on any repeat, so the check sees duplicates without the raw text. It is checked first for every read section, exempt rows included.
- Family from the name prefix: accepted. It cannot check a record against the wrong family and pass. `record_path` puts each fixture under its `ext`'s directory, and all 96 PNG records are `png-*` and all 151 WebP records `webp-*`. `every_i3_fixture_has_a_record_with_the_expected_sections` asserts `rec.fixture == fx.name`. The sweep takes the family from `fx.ext` on its own, so a prefix that disagreed with `ext` would fail either the check or the sweep. It could never pass both.
- Error checked before type: accepted. It is needed so the random-bytes test can name `File format error` (`-` type plus an error), and both conditions still fail.
- `check_direct_read` has no exemption table: accepted. The direct readings are of our own outputs and synthetic inputs, and none may be a failed read. That is stricter than the spec, not looser.
- `writer_mutants.rs` left unchecked: accepted as part 3. Its live `read_bytes` (`writer_mutants.rs:130`) feeds the mutation cut rows. The part 3 backlog line already names "the PNG/WebP mutation cut rows". The handback records the unchecked call.
- The part 3 backlog line: accurate. It adds `strip_png_live`, `strip_webp_live` and the two `*_sweep_live` files, per the Non-Goals.

**3. `I3_READ_FAILS` is exact and pinned.** The sweep keys on (fixture, section, filetype, error) and compares that set with the table. It asserts `table.len() == 4` and `read_sections == 3369`. Temporary edits in the scratch worktree, each run with `DIAMOND_EXIF_REQUIRE_ORACLE=1` on the 9 new tests:
- an extra row that matches a read-succeeded section (`png-no-ihdr/input`, `PNG`, `-`) fails the sweep at the set assertion (:1672). Only the sweep catches this case.
- an extra row with a mismatched type fails through `checked()`, which says the row's pin disagrees.
- a missing row (`wave`) fails: `ExifTool read it as "WAV", not "WEBP"`.
- a changed field (`WAV` to `WAVE`; `File format error` to `File format err`) fails, naming the pin.
- a row moved to another section (`avi`, `input` to `everything`) fails the sweep. `red_exempt_row_must_match` also fails, as expected, because the edited `avi/input` is no longer exempt.

**4. The red tests are honest.** One check was disabled at a time in `/private/tmp/claude-501/verify073`, with the full condition wrapped `if false && (...)`, and only the 9 new tests run:
| Check disabled | Failed | Where |
|---|---|---|
| type | `red_replay_section_read_as_txt`, `red_live_plain_text_png`, `red_live_plain_text_webp` | `expect_err` :1626, :1737, :1746 |
| error | `red_replay_section_with_an_error`, `red_live_random_bytes_webp` | `expect_err` :1626; `assert_i3_read` :1632 (the message names `"-"` type, not `File format error`) |
| missing line (`let`-`else` replaced by `unwrap_or(want)` / `unwrap_or("-")`) | `red_replay_section_without_a_filetype` | `expect_err` :1626 |
| duplicate | `red_replay_duplicate_evidence` | `expect_err` :1626 |
| exemption match | `red_exempt_row_must_match` | `expect_err` :1626 |

No other new test failed in any row. Each red test asserts that the message `starts_with("i3_read:")` and names the fixture or label, the section and the value. The worktree was removed afterwards.

**5. The records.**
- `git diff --numstat origin/main...HEAD -- tests/oracle-fixtures` sums to `6738 0` over 247 files (96 PNG, 151 WebP). No other directory changed.
- No added or removed line is anything but `# filetype:` / `# error:`.
- A per-section awk over every record: 3369 read sections each hold exactly one `# filetype:` and one `# error:`, in that order, before any tag line. The 59 refused sections hold neither.
- Values: `PNG` 1348, `WEBP` 2017, `-` 2, `AVI` 1, `WAV` 1. `error: -` 3368, `File format error` 1.
- Live ExifTool 13.55 (`exiftool -a -u -G1 -s -t -n`, `perl alarm 30`, no `-m`) matched the record on 6 sections: `png-exif-basic-le` `input` and `everything` (our output), `png-no-ihdr/input`, `webp-simple-vp8-exif/gps` (our output), `webp-header-avi/input` (`AVI`, `-`) and `webp-header-11-bytes/input` (`-`, `File format error`).

**6. Gates.**
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` exited 0: 63 result lines, 2401 passed, 0 failed, 0 `SKIP`.
- `just lint`, `cargo +stable clippy --all-targets -- -D warnings`, `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` all exited 0.

**7. Scope.**
- No `src/`, `i3_judge.rs`, `compare` or pin change. The diff hunks in `strip_png_webp_oracle.rs` are only the load sites, the two probes and the new tests.
- No tag line in any record changed.
- `fuzz/Cargo.lock` and `decisions/INDEX.md` were not touched.
- The CHANGELOG entry is accurate: 247 records, 3369 sections, 6738 lines, four rows, the red tests listed, `judge`/`compare`/pins unchanged, no `src/` change.

**Nits (not blocking, no punch list):**
- `tests/support/i3_records.rs:256` holds an empty `impl Evidence {}` left over before the real `impl Evidence`. It can be deleted at ship or in 2c.
- `Evidence::from_stdout` takes the first `FileTypeExtension`/`Error` line and does not flag a second one in live stdout. ExifTool prints at most one of each in `-t` mode, and `records_reproduce_live` would show any change, so this is acceptable.
- AC5's "added to the file's skip list": the file has no separate list. The three live tests use `live_gate`, which prints `SKIP` and panics under `DIAMOND_EXIF_REQUIRE_ORACLE=1`, the same as every other live test there.

### Cost self-report

- **Tokens (total):** null. The verifier cannot read its own usage, so the orchestrator records it from the task notification.
- **Estimated USD:** null
- **Duration (minutes):** about 30
- **Source of the number:** none available (the harness report goes to the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none by the verifier. The builder's five deviations were all accepted (see check 2).
- **Follow-up work identified:** part 3 should name `tests/support/writer_mutants.rs:130` (the unchecked live `read_bytes` of the mutation cut rows) explicitly. The current wording ("mutation cut rows") covers it.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Two things. The spec calls the `run_tool` at :769 a direct reading, but it is a write. AC5's "the file's skip list" does not exist as a list.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The handoff could have said that the sweep calls `committed()`, which runs the check. Most table edits therefore fail in `checked()` before the set comparison. Only an extra row matching a read-succeeded section reaches the set assertion.

3. **If you did this task again, what would you do differently?**
   — I would script the fixture-byte dump for the live spot-check into the mutation script from the start.
