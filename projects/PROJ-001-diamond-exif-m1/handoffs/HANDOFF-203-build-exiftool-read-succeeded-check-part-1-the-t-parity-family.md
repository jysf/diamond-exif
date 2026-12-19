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
  id: HANDOFF-203
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/exiftool-absence-judges
  pr: null
  completed_at: 2026-12-19               # YYYY-MM-DD
  notes: "tokens_total is null on purpose: a subagent has no token count in its own transcript; the orchestrator records it from the Agent result. Ran about 45 minutes, of which about 25 were two full-suite runs."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-203: ExifTool read-succeeded check, part 1: the -T parity family (SPEC-071) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-071 to `claude-sonnet-5-5`
(implementer) for **build**. The change is test-only:
- every `-T` record of the JPEG, PNG, WebP, HEIC and TIFF families gains two
  evidence lines, `# filetype:` and `# error:`;
- a shared `check_read` makes every replay and live reading in those five
  judges prove that ExifTool read the file;
- an exact table names the 14 readings measured not to be read-succeeded;
- each judge gets red tests on an unreadable output.

Build it red, then green.

- **Branch:** `spec/exiftool-absence-judges`, from `origin/main` `40e4fc16`.
  The design commit is on it. Open no PR; the architect does.
- **Read first, in order:**
  1. `AGENTS.md`.
  2. The whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-071-exiftool-read-succeeded-check-part-1-the-t-parity-family.md`.
     Its "Measured at design" table and "The rule" are binding.
  3. `tests/support/tools.rs`: `Record`, `parse_record` and `record_text`.
  4. `tests/support/passthrough_shapes.rs::read_file`, the model.
  5. `examples/oracle_record.rs`, lines 120–210.
  6. The `read_record` function and the live tests in the five oracle files.

## Work order

1. **Red.**
   - Add the Failing Tests and `READ_FAILS`.
   - Use stub signatures where needed so the code compiles.
   - The replay red tests fail because records have no evidence lines and
     `check_read` does not exist yet, or is a stub returning `Ok`.
   - Commit this alone as red, and show the failures.
2. **Helpers.** Add these in `tools.rs`, using `run_tool`, so the alarm and
   limit apply:
   - `exiftool_evidence`, which runs `-T -FileTypeExtension -Error`;
   - `check_read`;
   - the `Record` fields, and `parse_record`.
3. **Recorder.** In `oracle_record.rs`, write the two lines for the five
   families' `-T` records only.
4. **Re-record.**
   - Run `just oracle-record` once, under ExifTool 13.55.
   - Apply the spec's two `git diff` checks. The second must print nothing.
   - Count the records whose `# filetype:` is not the family type, or whose
     `# error:` is not `-`. There must be exactly the 14 in the table. If
     there are not, stop and report.
5. **Wire the check.**
   - Every `read_record` and other `parse_record` call site in the five
     files calls `check_read`, including `png_oracle.rs:1278`,
     `webp_oracle.rs:1356` and `heic_oracle.rs:1358`.
   - Every live test runs `exiftool_evidence` on its input, applies the
     check, and requires the live evidence to equal the record's.
6. **Red proofs.**
   - Show each red test failing with `check_read`'s message.
   - With `check_read` stubbed to return `Ok`, show that each replay and
     live red test fails as it should. Then restore it.
7. **Full suite and gates.**
   - Run `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`, with 0
     failed and 0 SKIP.
   - Run `just lint`, `cargo +stable clippy --all-targets -- -D warnings`,
     `cargo fmt --check` and `just validate`.

## Expected to move

- **Allowed:** tests that compare a record's full text, or its header lines,
  against a regenerated one (for example `committed_records_match_live`).
  They may need the two new lines. List each one in the handback.
- **A stop:** any change to a comparison result, a pin, or a warning table.
  Report it rather than adapting to it.

## Rules you decide where the spec is silent

If you decide a rule the spec does not state, measure it against ExifTool,
and list it in the handback with that measurement.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS
  has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put an
  alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files under
  `/private/tmp/claude-501/spec071-build/`. Never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never
  merge or enable auto-merge. Leave no background processes.
- The full suite takes about 12 minutes; run it in the background.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables

- a red commit;
- green commit(s);
- the gates green;
- the handback filled;
- everything pushed to `spec/exiftool-absence-judges`.

## Out of Scope

- Parts 2 and 3: the strip, i3, inventory, exif-block, audit-presence and
  mutation judges.
- Changing `oracle::diff`.
- Using the exit status.
- Any record outside `tests/oracle-fixtures/exiftool/`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null` and
     `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with:
   - the commits and the red failure output;
   - the evidence for each AC: the diff checks, the count of 14, and the red
     proofs;
   - the tests that moved;
   - the gates;
   - any deviations.
3. Set both statuses to `completed`. Run `just advance-cycle SPEC-071
   verify`, and tick `- [x] build` in the timeline.
4. Commit and push.
5. Reply with that summary.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges`; no PR (the architect opens it).
- **Completed at:** 2026-12-19
- **All acceptance criteria met?** yes (AC1 to AC7; the deviations below are about where code lives and three call sites, not about a criterion)
- **For `verify`:** not applicable (build)

**Commits**
- `911da381` red: the tests, `READ_FAILS`, `check_read` and `check_live_read` as stubs returning `Ok`, records unchanged. 10 of the new tests fail: the 5 `red_replay_a_record_read_as_txt` (`a record read as txt must fail check_read: Record {..., filetype: Some("txt")}`, the stub returned `Ok`), the 5 `red_live_plain_text_under_the_family_type` (live, ExifTool 13.55), `red_exempt_record_must_match_its_row` and `red_live_random_bytes_read_as_an_error` (webp), and `read_fails_is_exactly_the_failed_readings` (`heic-seed-outside-copyright-atoms: needs exactly one # filetype: and one # error: line`).
- `26102dbc` green: real checks, recorder, 802 re-recorded records, CHANGELOG.
- `3d022a1c` fix: `check_read` moved to `tests/support/read_check.rs`; three hash tests hash without the two lines.

**AC evidence**
- **AC1:** `just oracle-record` once under ExifTool 13.55. `git diff --stat tests/oracle-fixtures`: 802 files changed, 1604 insertions, 0 deletions (2 lines each). `git diff tests/oracle-fixtures | grep '^[-+][^-+]' | grep -v '^+# \(filetype\|error\): '` printed nothing. No file outside `tests/oracle-fixtures/exiftool/` changed. 802 `-T` records carry the lines; the other 5 files of that directory are not `-T` records and `two-hop-cycle` is not run.
- **AC2, the count of 14:** counted from the committed records with a shell loop (family type from the name prefix, `# error:` must be `-`): exactly the 14 of the spec table, each with the `filetype` and `error` of the table (`/private/tmp/claude-501/spec071-build/fails.txt`). 788 of the 802 are read-succeeded. `read_fails_is_exactly_the_failed_readings` passes.
- **AC3 and AC4:** one `red_replay_a_record_read_as_txt` and one `red_live_plain_text_under_the_family_type` in each of the five files; plus `red_live_random_bytes_read_as_an_error` (webp; message contains `File format error`). Each asserts the `check_read:` message. With `oracle::check_evidence` forced to return `Ok`, all of them fail (jpeg 2, png 2, webp 4, heic 2, metadata 2); with it restored they pass. (First attempt: the live red tests still failed with the check stubbed, because the live-evidence-equals-record half tripped. Fixed by giving the red test a record whose evidence equals the live output, so only the read-succeeded rule can fail it.)
- **AC5:** `red_exempt_record_must_match_its_row` (`# error: Error: x`, and the `# filetype:` line deleted; both name `webp-header-rifx`).
- **AC6:** no comparison result, pin or warning table changed. Full suite: 2364 passed, 0 failed, 35 ignored, 0 SKIP lines. (The first full run had 66 failures, all mine, fixed in `3d022a1c`: see Deviations.)
- **AC7:** `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 0 failed, 0 SKIP. `just lint`, `cargo +stable clippy --all-targets -- -D warnings`, `cargo fmt --check` and `just validate` pass.

**Tests that moved (all allowed)**
- `jpeg_oracle::tiff_records_are_byte_identical_to_the_committed_set` (41 TIFF record hashes).
- `budget_oracle::existing_records_and_seeds_are_byte_identical` (121 record hashes).
- `inventory_oracle::existing_oracle_records_are_byte_identical_to_the_committed_set` (125 record hashes).
- Each hashed a whole record. They now hash it through `tools::without_evidence`, so the original hashes are unchanged and still prove nothing else moved. No hash value was edited.

### Cost self-report

- **Tokens (total):** null. A subagent cannot read its own token count; the orchestrator records it from the Agent result.
- **Estimated USD:** null
- **Duration (minutes):** about 45
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  1. **Where the check lives.** `check_read` and `check_live_read` are in the new `tests/support/read_check.rs`, not in `tools.rs`. Reason: `oracle.rs` is copied into the mutation probe crates (`mutation_oracle`, `*_mutation_oracle`, `exif_block_oracle`), which have no `tools` module, so a `crate::tools` reference in `oracle.rs` broke 66 of their tests (found in the first full run). The data and the string rule (`Family`, `family_of_record`, `ReadFail`, `READ_FAILS`, `read_succeeded`, `check_evidence`) stay in `oracle.rs`. `tools.rs` has `exiftool_evidence`, `set_header_line`, `with_evidence`, `without_evidence`, and the `Record` fields. The signature is `check_read(name, &Record, Family)`: it needs the record name for the table lookup.
  2. **`png_oracle.rs:1278`, `webp_oracle.rs:1356`, `heic_oracle.rs:1358` are not wired.** They parse `png-warnings.txt`, `webp-warnings.txt` and `heic-warnings.txt`, which are `-a -G1 -s -n -Warning -Error` records, not `-T` readings; they have no evidence lines and are not in the sweep. Adding the check there would only fail. Every other `parse_record` call of the five files goes through `load_record`.
  3. **Family from the record name.** `read_record` picks the family by the name prefix (`jpeg-`, `png-`, `webp-`, `heic-`, else TIFF), because the container-independence tests read the bare TIFF record from the JPEG, PNG, WebP and HEIC files.
  4. **Live paths.** The evidence check runs inside each file's `live_run` and on the bare TIFF in container independence, on the committed-seed runs in `jpeg_oracle` and `png_oracle`, and in all `metadata_oracle` live tests except `live_demo_a_mutated_payload_is_caught` (a mutated copy, not a record).
  5. **Counts.** The spec says 804 readings; the directory holds 803 `-T` records, `two-hop-cycle` is not run, so 802 carry the lines (the 14 and the 788 add up to 802). I did not find the 2 others; the 14 match exactly.
  6. `hostile-subifds-overlap` is a TIFF record in this directory; it carries the lines, is `tif` and read-succeeded, and is in the sweep. No judge of the five files loads it (`budget_oracle` does, out of scope).
  7. I added the new live red tests to the `*_skip_is_loud_and_required_mode_fails` lists.
- **Follow-up work identified:** parts 2 and 3 as already planned. `budget_oracle`, `audit_*_oracle` and the `*_mutation_oracle` files also call `tools::parse_record` on these records and do not check them (part 3's scope, or a part of its own for `budget_oracle`).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Where `check_read` should live and that `oracle.rs` is copied into probe crates; the three call sites on warning records.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That tests hash whole records (three of them) and that `oracle.rs` must not depend on `tools`.

3. **If you did this task again, what would you do differently?**
   — Run the mutation oracles after the first change to `oracle.rs`, before the long full run.
