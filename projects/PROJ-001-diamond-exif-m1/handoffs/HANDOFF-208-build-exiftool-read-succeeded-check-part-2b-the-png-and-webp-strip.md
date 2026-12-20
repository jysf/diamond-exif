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
  id: HANDOFF-208
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/exiftool-absence-judges-2b
  pr: null
  completed_at: 2026-12-19               # YYYY-MM-DD
  notes: "tokens_total is null: the implementer cannot read its own transcript; the orchestrator records it."                       # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-208: ExifTool read-succeeded check, part 2b: the PNG and WebP strip judge (SPEC-073) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-073 to `claude-sonnet-5-5`
(implementer) for **build**. The change is test-only:
- the I3 (PNG/WebP strip) recorder keeps ExifTool's `FileTypeExtension` and
  `Error`, from the same `-t` run, as `# filetype:` and `# error:`
  lines in every read section;
- a check at every record load and every direct reading in
  `tests/strip_png_webp_oracle.rs` requires the fixture's type and no
  error, or an exact match with one of four `I3_READ_FAILS` rows;
- each check gets a red test.

Build it red, then green.

- **Branch:** `spec/exiftool-absence-judges-2b`, from `origin/main`
  `022405d9`. The design commit is on it. Open no PR.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-073-exiftool-read-succeeded-check-part-2b-the-png-and-webp-strip.md`, whose "Measured at design" and "The rule" are
     binding;
  3. `tests/support/i3_records.rs`;
  4. the load sites and direct readings in
     `tests/strip_png_webp_oracle.rs` that the spec lists;
  5. `tests/support/read_check.rs`, for style.

## Work order

1. **Red.**
   - Add the Failing Tests, `I3_READ_FAILS` and the `Section` fields,
     with the check stubbed to return `Ok`.
   - Commit this alone as red, and show the failures.
2. **Helpers.**
   - Extract the evidence in `read_path` from the same stdout.
   - `read_path` and `read_bytes` return it.
   - `record_text` writes the two lines.
   - `parse_record` reads them.
3. **Re-record** with `just oracle-record`, once, and apply the spec's two
   diff checks. They must give `6738 0` and empty output; if not, stop
   and report.
4. **Wire** the check at every load and direct read (AC6).
5. **Red proofs.**
   - Disable one check at a time: type, error, missing line, duplicate,
     exemption match.
   - Show that each red test fails only under its own check, at its own
     assertion.
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`.
   - Restore each change, and report the table.
6. **Full suite and gates** (AC7, AC8).

## Stop and report

Stop and report, rather than working around it, if:
- the re-record diff is anything but the 6738 evidence lines;
- the set of readings that are not read-succeeded is not the spec's four;
- a judge result, pair, pin or warning moves;
- a test outside the whole-record hash/byte-compare kind moves.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put
  an alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec073-build/`. Never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- The full suite takes about 12 minutes; run it in the background.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

2c, part 3, the live-only `strip_*_live.rs` and sweep files, any change to
`judge` or `compare`, and any tag line in any record.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null`
     and `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with:
   - the commits and the red output;
   - the evidence for each AC, including the diff numbers and the set of
     four;
   - the red-proof table and the call-site list;
   - the tests that moved;
   - the gates;
   - any deviations.
3. Set both statuses to `completed`. Run `just advance-cycle SPEC-073
   verify`, and tick `- [x] build` in the timeline.
4. Commit and push.
5. Reply with that summary.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges-2b`, no PR opened.
- **Completed at:** 2026-12-19
- **All acceptance criteria met?** yes (AC6 with one note: `run_tool` at `:780` is a write, see the call-site list)

**Commits:** `f64d4dbf` red (tests, `I3_READ_FAILS`, `Section` fields, check stubbed); `5b97ed53` green (evidence helpers, re-record of 247 records, wiring); a final commit with CHANGELOG, backlog line and this handback.

**Red output (at `f64d4dbf`):** all 9 new tests fail. Eight panic at `edit_evidence` ("no `# key:` line in section ...") because the records hold no evidence yet; the sweep fails on set inequality (every section's evidence is missing). The `red_live_*` three fail at `expect_err` (the stub returns Ok). The panics at the edit helper are the pre-record reason, not the check's.

**AC1:** `git diff --numstat tests/oracle-fixtures | awk ...` printed `6738 0`; the grep for any added line that is not `# filetype:` or `# error:` printed nothing; 247 files changed. Counts in the records: `# filetype:` PNG 1348, WEBP 2017, `-` 2, AVI 1, WAV 1 (3369 in all; 3365 family type, 4 not). No directory outside `exiftool-strip-png` and `exiftool-strip-webp` changed.

**AC2:** the four rows: `webp-header-11-bytes/input` (`-`, File format error), `webp-header-rifx/input` (`-`, `-`), `webp-header-avi/input` (AVI, `-`), `webp-header-wave/input` (WAV, `-`). The sweep also asserts 3369 read sections. Temporary edits to the table each failed the sweep: an extra row (`png-no-ihdr/input`), a missing row (`wave`), a changed field (`WAV` to `WAVE`).

**AC3/AC4:** `red_replay_section_read_as_txt` (PNG `input`, WebP `gps`), `red_replay_section_with_an_error` (PNG `all`, WebP `input`), `red_replay_section_without_a_filetype`, `red_replay_duplicate_evidence` (both keys) and `red_exempt_row_must_match` (`rifx` error to `x`; `avi` type to `WEBP`) pass; each asserts the `i3_read:` message and names fixture and section.

**AC5:** `red_live_plain_text_png`, `red_live_plain_text_webp` (name `TXT`) and `red_live_random_bytes_webp` (256 LCG bytes; names `File format error`) pass; each uses `live_gate`, so skips loudly and fails under `DIAMOND_EXIF_REQUIRE_ORACLE=1`.

**Red-proof table** (one check disabled at a time, in `i3_records.rs`; tests run: the 9 new ones):

| Check disabled | Tests that failed | Where |
|---|---|---|
| type comparison (`if false && filetype != want`) | `red_replay_section_read_as_txt`, `red_live_plain_text_png`, `red_live_plain_text_webp` | `expect_err`: the edit must fail the check / names TXT |
| error check (`if false && error != "-"`) | `red_replay_section_with_an_error`, `red_live_random_bytes_webp` | `expect_err`; the live one reaches the type message, which does not name `File format error` |
| missing-line check (both `let ... else` replaced by defaults) | `red_replay_section_without_a_filetype` | `expect_err` |
| duplicate check (`if false && s.evidence_dup`) | `red_replay_duplicate_evidence` | `expect_err` |
| exemption match (`if false && (a \|\| b)`) | `red_exempt_row_must_match` | `expect_err` |

No other new test failed in any row. All changes restored (`git status` clean after).

**Call-site list (AC6), `strip_png_webp_oracle.rs`:**
- `parse_record` in `checked()` (the one load for `committed()` and `live()`; every `Record` load goes through it, including `records_reproduce_live`, which also calls `checked` on the live text);
- `parse_record` in `replay_failure` (a red test; the check is called on the result);
- `read_bytes` in the additivity probe and the SEAL probe (two closures, each followed by `check_direct_read`);
- `read_bytes` in `live_direct` (the three live red tests, then `check_direct_read`);
- `run_tool` at the write-to-existing-path test: a write whose output is classified, nothing is read, so no read check applies (note).
- No `read_path` use in the file; the recorder's `read_path`/`read_bytes` are in `i3_records.rs` and their output is read back through `checked()`.
- Outside the file: `tests/support/writer_mutants.rs` (used by `png_mutation_oracle` and `webp_mutation_oracle`) calls `parse_record` and `read_bytes`; only its tuple pattern changed (`(lines, _, _)`). It is not checked (mutation cut rows are part 3).

**Tests that moved:** none. Nothing hashes or byte-compares whole I3 records except `records_reproduce_live`, which compares committed to live text and passes with the new lines.

**AC7:** no judge result, pair, pin or warning moved; the full suite's judge and differential tests pass unchanged.

**AC8:** `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 63 result lines, all ok, 0 failed, no SKIP (exit 0). `just lint` ok, `cargo +stable clippy --all-targets -- -D warnings` ok, `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` ok, `just validate` ok.

### Cost self-report

- **Tokens (total):** null: the agent cannot read its own transcript; the orchestrator records it.
- **Estimated USD:** null
- **Duration (minutes):** about 45
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - `Section` has a third new field, `evidence_dup: bool`, so the duplicate check works on the parsed record; `check_record_read` takes only the `Record` and finds the family from the fixture name prefix (`png-`/`webp-`, every I3 fixture has one).
  - The error is checked before the type, so a failed read that names no type reports the error (AC5 names `File format error` for the random bytes).
  - `read_path` and `read_bytes` return a triple `(lines, stderr, Evidence)`, not a pair; `writer_mutants.rs` gained a `_`.
  - The `:769` `run_tool` is a write and has no read check (see the call-site list).
  - `check_direct_read` is a separate fn and has no exemption table.
- **Follow-up work identified:** part 3 line now names the live-only `strip_*_live` and sweep files.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking. "`run_tool` at `:769`" is a write, not a reading.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The tests that use `writer_mutants.rs` also call `read_bytes`; a signature change touches them.

3. **If you did this task again, what would you do differently?**
   — Nothing material.
