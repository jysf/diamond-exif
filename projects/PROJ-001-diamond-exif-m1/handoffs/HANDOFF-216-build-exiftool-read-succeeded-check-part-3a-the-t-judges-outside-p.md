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
  id: HANDOFF-216
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-20
  status: completed                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-076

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
  status: completed                 # completed | blocked | rejected
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 215597             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 32
  branch: spec/exiftool-absence-judges-3
  pr: null
  completed_at: 2026-12-20               # YYYY-MM-DD
  notes: "From the final task-notification usage: 215,597 subagent tokens, 1,905,553 ms (31.8 min, rounded up to 32). One agent over three legs (two stops for architect decisions on seed reading); the usage was cumulative (180,193 then 187,464 then 215,597), so the last is the total."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-20
---

# HANDOFF-216: ExifTool read-succeeded check, part 3a: the -T judges outside part 1 (SPEC-076) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-076 to `claude-sonnet-5-5`
(implementer) for **build**. The change is test-only, with **no re-record**:
- every `-T` record loader in the audit-presence, budget and mutation judges
  calls `read_check::check_read` before returning;
- every live `-T` run is checked: `check_live_read` where there is a
  record, and a new `read_check::check_direct_live_read` on mutated bytes;
- `writer_mutants` sends its record through `i3_records::check_record_read`
  and its live evidence through `check_direct_read`;
- each check gets a red test.

Build it red, then green.

- **Branch:** `spec/exiftool-absence-judges-3`, from `origin/main`
  `75462bcc`. The design commits are on it. Open no PR.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-076-exiftool-read-succeeded-check-part-3a-the-t-judges-outside-p.md`. Its "Measured at design" and "The rule" are
     binding;
  3. `tests/support/read_check.rs` and, in `tests/support/oracle.rs`,
     `check_evidence`, `read_succeeded`, `family_of_record` and
     `READ_FAILS`;
  4. in `tests/support/tools.rs`, `parse_record`, `set_header_line` and
     `exiftool_evidence`; in `tests/support/i3_records.rs`,
     `check_record_read`, `check_direct_read` and `read_bytes`;
  5. the sites the spec lists, in the seven test files and
     `tests/support/writer_mutants.rs`;
  6. a part-1 example of the same wiring: `tests/png_oracle.rs`, around
     its `check_live_read` call (`:76`) and its red tests.

## Work order

1. **Red.** Add the Failing Tests and `check_direct_live_read` stubbed to
   return `Ok`, with the loaders split into text-taking functions and the
   check calls stubbed. Commit this alone as red, and show the failures.
2. **Green.** Wire every site in "The rule", including rule 4 (each live
   presence case read once per test). Report the live presence tests' times
   before and after.
3. **Red proofs.**
   - Disable one check at a time: each loader's check call, the exemption
     match, the direct live check, and each `writer_mutants` check.
   - Show that each red test fails only under its own check, at its own
     assertion.
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`.
   - Restore each change, and report the table.
4. **Full suite and gates** (AC6, AC7), on the commit you hand back.

## Stop and report

Stop and report, rather than working around it, if:
- any committed record or live reading fails the new checks (no table row
  may be added);
- a judge result, pin, count or mutant outcome moves;
- any file under `tests/oracle-fixtures/` would change.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put
  an alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec076-build/`. Never `cd` to the main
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

Parts 3b–3e; `audit_oracle.rs`; the PNG keyword and raw-profile tests in
`audit_png_webp_oracle.rs`; any judge, selector, pin or record.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null`
     and `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with:
   - the commits and the red output;
   - the evidence for each AC;
   - the red-proof table and the call-site list (AC5);
   - the timings;
   - the gates, naming the commit the full suite ran on;
   - any deviations.
3. Set both statuses to `completed`. Run `just advance-cycle SPEC-076
   verify`, and tick `- [x] build` in the timeline.
4. Commit and push.
5. Reply with that summary.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges-3`, no PR.
- **Completed at:** 2026-12-20
- **All acceptance criteria met?** yes
- **Commits:** red `1bf0f9a9` (13 red tests failed, output in the scratch dir `red1.txt`); green wiring `aa3acb8f`; per-family seed reading `dc504af2`; CHANGELOG `6689551c`. The full suite ran on `6689551c`; the commit that fills this handback changes only markdown.
- **AC1:** `red_replay_record_read_as_txt` in all 7 files (`mutation_oracle` also `red_replay_jpeg_record_read_as_txt`, covering `jpeg_theirs_text` and the pin loader `jpeg_theirs_record_text`). **AC2:** `red_audit_heic_pinned_row_must_match`. **AC3:** `red_direct_live_plain_text_png` (names `txt`), `red_direct_live_random_bytes_webp`; both skip loudly without ExifTool and fail under `DIAMOND_EXIF_REQUIRE_ORACLE=1` through `live_gate`. **AC4:** `red_writer_mutant_record_read` (W3, `i3_read:`) plus my extra `red_writer_mutant_output_read`. **AC6:** `git diff --stat origin/main -- tests/oracle-fixtures` is empty.
- **Red-proof table** (one check disabled at a time; red tests that failed):

| Disabled | Red tests that failed |
|---|---|
| `check_read` in `audit_heic_oracle` `load_record` | `red_replay_record_read_as_txt`, `red_audit_heic_pinned_row_must_match` (the pinned test also needs the loader check) |
| same, `audit_png_webp_oracle` | `red_replay_record_read_as_txt` |
| same, `budget_oracle` | `red_replay_record_read_as_txt` |
| same, `png_mutation_oracle` | `red_replay_record_read_as_txt` only |
| same, `webp_mutation_oracle` | `red_replay_record_read_as_txt` only |
| same, `heic_mutation_oracle` | `red_replay_record_read_as_txt` only |
| `mutation_oracle` `theirs_text` | `red_replay_record_read_as_txt` only |
| `mutation_oracle` `jpeg_theirs_text` | `red_replay_jpeg_record_read_as_txt` only |
| `mutation_oracle` `jpeg_theirs_record_text` | `red_replay_jpeg_record_read_as_txt` only |
| exemption match in `check_evidence` (`Some(row) if true \|\| (...)`) | `red_audit_heic_pinned_row_must_match` only |
| `check_direct_live_read` (`if false && (...)`) | `red_direct_live_plain_text_png`, `red_direct_live_random_bytes_webp` |
| `writer_mutants` `check_record_read` | `red_writer_mutant_record_read` only |
| `writer_mutants` `check_direct_read` | `red_writer_mutant_output_read` only |

  Output is in the scratch dir `/private/tmp/claude-501/spec076-build/proof1.txt` and `proof2.txt`. Every file was restored with `git checkout`.
- **AC5, call sites** (every reading goes through a check):
  - records: `audit_heic_oracle.rs:69`, `audit_png_webp_oracle.rs:70`, `budget_oracle.rs:57`, `mutation_oracle.rs:97/806/827`, `png_/webp_/heic_mutation_oracle` `theirs_text`, `writer_mutants.rs:105` (`parse_record`, then `check_record_read`);
  - live with a record (`check_live_read`): `audit_heic_oracle` and `audit_png_webp_oracle` `live_presence`, `budget_oracle.rs` live run;
  - live without a record (`check_direct_live_read`): `mutation_oracle.rs:638` and `:1426`, `png_mutation_oracle.rs` and `webp_mutation_oracle.rs` `live_run`;
  - `writer_mutants.rs:81` `read_bytes` goes through `check_direct_read`.
  - Excluded as the spec says: `audit_png_webp_oracle.rs:820` and `:908` (`run_tool` in the keyword and raw-profile tests) and `budget_oracle`'s `check_dir`.
- **Timings:** `category_presence_live_on_heic_fixtures` 44.70 s before, 41.21 s after. PNG/WebP live presence 36.65 s before, 31.79 s after.
- **Gates:** `cargo test --no-fail-fast` with `DIAMOND_EXIF_REQUIRE_ORACLE=1` on `6689551c`: 2437 passed, 0 failed, 0 SKIP (35 ignored). `just lint`, `cargo +stable clippy --all-targets -- -D warnings`, `cargo fmt --check`, `just validate`: all pass.

### Cost self-report

- **Tokens (total):** null, the orchestrator records it
- **Estimated USD:** null
- **Duration (minutes):** not measured
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - Architect decision 1 (after my first stop): seeds were to be read from the committed file in both presence judges. That broke HEIC and WebP seeds.
  - Architect decision 2 (approved per-family rule): live presence reads each input as `examples/oracle_record.rs` recorded it. Only `png_chunks` seeds are read from the committed extensionless file (`Case.source`, recorder `:441-455`, `png_oracle.rs:746`); `webp_riff` seeds, HEIC seeds and hand-built fixtures use a temp copy with the family extension. Reason, measured on 13.55: PNG `bad-signature` is `Unknown file type` extensionless and `File format error` as `.png`; WebP `bad-magic` and `short-11` are `Unknown file type` extensionless; HEIC `ftyp-empty` is `mov` extensionless. `audit_heic_oracle` therefore keeps its temp copies and has no `source` field. No `READ_FAILS` or record changed.
  - `red_writer_mutant_output_read` is an extra red test (not in the spec list); its assert is case-insensitive on `txt` because the I3 evidence prints `TXT`.
  - `writer_mutants::run` now wraps new `run_on_record` and `read_output`, so the record check can be tested without a probe build.
  - The handoff's per-file red table is merged for `audit_heic_oracle`: its pinned-row test depends on both the loader check and the exact exemption match.
- **Follow-up work identified:** none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The spec assumed live readings equal the records, but the recorder reads PNG seeds extensionless and others as temp copies; I had to measure that.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That ExifTool's type and `Error` depend on the file extension, so a live check must read each input as the recorder did.

3. **If you did this task again, what would you do differently?**
   — Compare every live reading with its record by shell before wiring, to find the three extension cases up front.
