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
  id: HANDOFF-204
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-19
  status: completed                 # pending | accepted | completed | rejected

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
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 45
  branch: spec/exiftool-absence-judges
  pr: 118
  completed_at: 2026-12-19         # YYYY-MM-DD
  notes: "tokens_total is null: a subagent cannot read its own count; the orchestrator records it from the Agent result." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-204: ExifTool read-succeeded check, part 1: the -T parity family (SPEC-071) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-071 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec, not against the builder's account of it. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges`, PR jysf/diamond-exif#118.
  Commits from `911da381` (red) through the build handback and the cost
  commit. Do not commit to it. Write only this handoff's `## Handback

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges`, jysf/diamond-exif#118, verified at `43decee5`.
- **Completed at:** 2026-12-19
- **All acceptance criteria met?** All except one part. AC4's "requires it to equal the record's" is in the code, but no test shows it red (punch item 1). The CHANGELOG names the wrong module (punch item 2).
- **For `verify`:** ⚠ PUNCH LIST (2 items, both small)

**Check 1, the rule holds at every reading.** I grepped the five judges for `parse_record`, `run_exiftool*`, `run_tool`, `read_to_string(record_path` and `fs::read(`.
- Every `-T` record load goes through `load_record` → `read_check::check_read`.
- Every live `-T` run is followed by `live_check` → `check_live_read` before its output is used: each file's `live_run`, the bare TIFF in each container-independence test, and the committed-seed loops in jpeg, png and metadata. The webp and heic seed loops go through `live_run`.
- Two raw `parse_record` calls remain, and both are correct:
  - the three `*-warnings.txt` header reads;
  - the sweep itself (`heic_oracle.rs:2276`).
- `metadata_oracle::live_demo_a_mutated_payload_is_caught` (`metadata_oracle.rs:643`) is unchecked. That is acceptable: it asserts exactly one diff with theirs = `Some("XiamondCam")`, so it cannot pass on an unread file.
- `check_live_read` does require live evidence == record evidence (`read_check.rs:38-46`), but see punch item 1.

**Check 2, the deviations.**
- **`read_check.rs` location:** right. `oracle.rs` must stay free of `tools` for the probe crates. The rule data stays in `oracle.rs`.
- **The three `*-warnings.txt` sites:** right. All three headers are `# command: exiftool -a -G1 -s -n -Warning -Error <file>`, not `-T`.
- **802 vs 804:** right, and it needs a spec note. The cause is not a fixture run twice. I mapped the design log (`/private/tmp/claude-501/absence/rec.log`, 804 lines, no duplicate readings) to record names. The two extra readings are `canon-style-note` and `canon-style-note-moved`, the `-T` records in `tests/oracle-fixtures/exiftool-inventory/real-shapes-canon-style-note{,-moved}-values.txt`, which are outside this spec's directory (Non-Goals). The other 802 log entries match the committed `# filetype:`/`# error:` lines exactly (`comm` shows only those 2). The directory has 808 files = 802 + `two-hop-cycle` (`# outcome:`) + 3 warning records + `audit-tag-names` + `png-text-keywords` (both non-`-T`).
- **Family by name prefix:** right. A record checked against the wrong family can only fail, never pass wrongly. To pass, ExifTool must have read the file as the type the name implies, and then that reading is genuinely read-succeeded. Names that are not prefixed default to TIFF and are swept, so a mislabelled record goes red. `metadata_oracle` hard-codes `Family::Tiff`, which is also right.
- **`without_evidence` in the hash tests:** right. It strips only `# filetype: ` / `# error: ` lines inside the `# ` header. No pre-SPEC-071 record had either line, and the fixtures diff is additions only. I made a scratch edit of one non-evidence header byte (`# source:` in `exif-basic-le.txt`): all three hash tests (`jpeg_oracle`, `budget_oracle`, `inventory_oracle`) went red. Duplicate or edited evidence lines are caught by the sweep instead (B7 below).

**Check 3, `READ_FAILS` is exact and pinned** (scratch worktree, `heic_oracle::read_fails_is_exactly_the_failed_readings`):
- B1, an extra row (`chain`): red (`the 14 measured at design`, left 15).
- B2, a missing row (`webp-seed-form-avi`): red (left 13).
- B5, a swapped row (count kept at 14): red on the set equality, which names `chain` versus `webp-seed-form-avi`.
- B3, a filetype edit (`webp-header-wave` `wav`→`avi`): red, with `check_read: webp-header-wave: ... READ_FAILS pins it to filetype "avi"`.
- B4, an error edit (`webp-seed-short-11`): red the same way.
- B6, a record edited to `# filetype: txt` (`chain.txt`, not exempt): red on the set equality.
- B7, a duplicated `# error:` line: red (`needs exactly one`).
- Everything was restored afterwards.

**Check 4, the red tests are honest.**
- At baseline, all pass under `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
- With both `check_read` and `check_live_read` forced to `return Ok(())`, all 12 go red, each at its own `expect_err` line: in each of the five files, `red_replay_a_record_read_as_txt` and `red_live_plain_text_under_the_family_type`; in webp, also `red_exempt_record_must_match_its_row` and `red_live_random_bytes_read_as_an_error`. The sweep stays green, which is right: it does not use the check.
- With only the row match disabled (`Some(_row) if true => Ok`), only `red_exempt_record_must_match_its_row` goes red (`webp_oracle.rs:1656`). Every test asserts a `check_read:` message.
- With the live equality half disabled (`if false && ...`), all five judge files pass in full under required mode (57+51+37+46+52 passed). Nothing pins that half: punch item 1.

**Check 5, the records.**
- The spec's diff `grep` prints nothing. `--stat` shows 802 files, 1604 insertions, 0 deletions. No file outside `tests/oracle-fixtures/exiftool/` changed.
- Records whose evidence is not (family type, `-`): exactly 14, the spec table's names and fields.
- Live ExifTool 13.55 (alarm 30, no `-m`) on six inputs matched their records: `jpeg_segments/soi-only` (`-`, Unknown file type), `png_chunks/truncated-signature` (`txt`, `-`), `tiff_ifd/chain` (`tif`, `-`), `webp_riff/form-avi` as `.webp` (`avi`, `-`), `heic_boxes/brand-avif` as `.heic` (`avif`, `-`), `webp_riff/minimal` as `.webp` (`webp`, `-`).

**Check 6, the gates.**
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` (1.90.0) exited 0: 2364 passed, 0 failed, 35 ignored across 63 binaries, and 0 `SKIP` lines. This matches the builder's count.
- `just lint`: 0.
- `cargo +stable clippy --all-targets -- -D warnings` (cargo 1.100.1): 0.
- `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`: 0.
- `just validate`: 0.

**Check 7, scope.**
- There is no change to `src/`, `fuzz/`, `Cargo.*` or `decisions/`.
- The only removed lines in `tests/*.rs` are the five `parse_record` loaders and the restructured hash assertion. No hash value, pin, warning table or `oracle::diff` line changed. The `oracle.rs` diff is additions only, after the `tests` module.
- The CHANGELOG line is accurate in substance (802 records, 14 rows, no `src/` change), but it names the wrong module: punch item 2.

### Punch list

1. **The live-evidence-equals-record half has no red test.** The code is `tests/support/read_check.rs:38-46`. Disabling it leaves all five judges green, so AC4's first bullet is unproven, contrary to oracle-must-be-shown-red. **Fix:**
   - Add `red_live_evidence_must_equal_the_record` to `tests/webp_oracle.rs` (after line ~1690).
   - In it, write the real `webp-exif-basic` fixture bytes to a `.webp` temp file and take `read_record("webp-exif-basic")`. Set `rec.error = Some("File format error".into())`, leaving `rec.filetype` as `webp`, so the read-succeeded rule passes on the live run and only the equality can trip.
   - Call `check_live_read`, then assert that `err` contains `check_read`, `webp-exif-basic` and `stale`.
   - Gate it with `live_gate`, and add its name to the list at `tests/webp_oracle.rs:760`.
   - Show it red with the equality removed.
2. **Wrong module name.** `CHANGELOG.md:23` says `oracle::check_read` and `oracle::check_live_read`; they are `read_check::check_read` / `read_check::check_live_read` (`tests/support/read_check.rs`). The same stale name appears in doc comments at `tests/jpeg_oracle.rs:64,74`, `tests/png_oracle.rs:64,74`, `tests/webp_oracle.rs:71,81`, `tests/heic_oracle.rs:67,77`, `tests/metadata_oracle.rs:52,62` and `examples/oracle_record.rs:29`. **Fix:** say `read_check::` (and add "the rule is `oracle::check_evidence`" in the CHANGELOG if wanted).

**For ship, not the builder:**
- The STAGE-021 backlog line for SPEC-071 still describes the pre-design approach ("exit status, stderr ... in `tests/support/tools.rs`"). Rewrite it to the decided rule.
- Add a spec note that the 804 design readings include the 2 `exiftool-inventory` canon `-T` readings, which this spec leaves out of scope, so 802 is correct.

### Cost self-report

- **Tokens (total):** null. A subagent cannot read its own count; the orchestrator records it from the Agent result.
- **Estimated USD:** null
- **Duration (minutes):** about 45
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** I rule all five builder deviations right (see check 2). Only the 802/804 count needs a spec note.
- **Follow-up work identified:** none beyond the punch list. `budget_oracle`, `inventory_oracle` (including the canon `-T` records), `audit_*` and `*_mutation_oracle` still load these records unchecked; that is parts 2 and 3.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing much. "804 readings" without saying they span two directories cost a log-to-record mapping.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The spec should list a red test for every half of a check, not only the headline rule. The equality half of `check_live_read` had none.

3. **If you did this task again, what would you do differently?**
   — Disable each branch of the check separately from the start, not only the whole function. The per-branch run is what found item 1.
