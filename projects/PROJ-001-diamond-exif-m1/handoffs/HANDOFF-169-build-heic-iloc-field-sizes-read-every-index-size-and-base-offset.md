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
  id: HANDOFF-169
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-16
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-064

project:
  id: PROJ-001
  stage: STAGE-020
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
  status: completed
  agent: claude-sonnet-5-5
  verdict: null
  basis: agent-result
  tokens_total: 224397               # the orchestrator records it from the harness; none estimated here
  estimated_usd: null
  duration_minutes: 45
  branch: chore/spec-064-heic-iloc-field-sizes
  pr: "107"
  completed_at: 2026-12-16
  notes: "Fix round 1 cost from the harness agent result (final task notification): 224,397 subagent tokens, 84 tool uses, 2,690,700 ms (45 min, rounded up). estimated_usd left null."
  synced_at: 2026-12-16
---

# HANDOFF-169: HEIC iloc field sizes (SPEC-064) (build, fix round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-064 back to `claude-sonnet-5-5` (implementer) for **fix round 1**.

Verify round 1 (HANDOFF-168, ⚠ punch list at `89373242`, handback `78a70f48`) found a design gap, P1. The base rule you built (decode a nonstandard-size base) reads **less** than ExifTool on files whose extents are absolute offsets beside a non-zero base. ExifTool takes such a base as 0 and reads the item; we miss it, and `unread_items()` stays 0. This held on 99 of 111 files.

On 2026-12-16 jysf chose to **mirror ExifTool for the base**. DEC-025's amendment and DEC-026's amendment are already reworded in the orchestrator commit before this handoff. The spec has a new section, "Changed at the verify (2026-12-16)", plus updated Goal, table rows B2–B8, AC2, AC3 and AC5. **The code now follows them.**

- **PR #107**, branch `chore/spec-064-heic-iloc-field-sizes`.
- **The verifier's files and builders:** `/private/tmp/claude-501/spec064-verify/` (`less/` holds the 111 absolute-extent files, `tools/` the builders). Read them for the shapes, rebuild in Rust, and do not commit them.

## The punch list

**P1 (the rule): a base of a nonstandard size is 0.**
- In `src/heic/walk.rs` (about line 963), when `base_offset_size` is not 0, 4 or 8: read the field's bytes (the entry stays aligned) and use base 0, whatever the bytes hold. Keep the `NonstandardIlocFieldSize` issue for it.
- The index is unchanged: still decoded with `Cur::field`.
- Sizes 4 and 8 are unchanged.
- **Fuzz model:** apply the same rule independently. Extend the model-fault test so that "decode a nonstandard base" is caught by a seed, control first.
- **Judge rows** (`tests/support/heic_item_shapes.rs`, `size_rows`, about line 2730):
  - FB2, FB3 and FB4 become `Agree`, with our reading empty: no block, issue only. Their `warns` keep "Invalid EXIF header" → "none".
  - Add **FB7**: 2-byte base 40, absolute extent offset. Both read Artist.
  - Add **FB8**: 12-byte zero-led base whose low 8 bytes overflow when added to the offset, absolute extent offset. Both read Artist.
  - Update the expected `heic_metadata.rs` row count.
- **Seeds:** add `iloc-base-size-2-absolute` and `iloc-base-size-12-overflow-absolute`. Every existing seed stays byte-identical.
- **Tests:**
  - Replace `red_j3_difference_11_flipped_to_agree` with a red-proof that a decoded nonstandard base fails FB7 and FB8. A scratch mutant is fine if documented, but a committed test is preferred, for example a model-fault test or a row check, control first.
  - Update `wide_base_and_index_decode` and `nonstandard_base_and_index_sizes_are_read` for the base rule. The base is 0 at every nonstandard size; the index decode is unchanged.
- **Docs:** remove every mention of difference 11 from code comments, the `Rel` doc and the CHANGELOG line.
- **Records:** re-record with `just oracle-record`. This should only **add** the FB7 and FB8 sections, because ExifTool's reading of FB2–FB4 does not change. If any existing section changes, stop and report.

**P2 (S): the judge's stderr tolerance only where declared.**
- `tests/support/heic_item_judge.rs` (about line 269) tolerates "Use of uninitialized value" stderr lines on every row.
- Limit it to rows that declare it (O1, as FO1), for example a row flag.
- Show it red: a row without the flag fails on that line, control first.

**Nits:**
- The `NonstandardIlocFieldSize` doc says `size` is "1 to 15, not 4 or 8".

**Do not change** anything outside these items, except what they force.

## Context the Receiving Agent Needs

- **Read:**
  - DEC-025's amendment (as reworded) and DEC-026's amendment ("no new difference");
  - the spec's "Changed at the verify" section;
  - HANDOFF-168's `## Handback`;
  - your HANDOFF-167 handback.
- **Constraints:** `test-before-implementation` (a red commit, then green), `oracle-must-be-shown-red`, `panic-free-library`, `forbid-unsafe-code`, `fuzz-target-per-surface`, `no-io-in-library`. No new dependency, and no `#[allow]`.
- **Toolchain:**
  - `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`, and stable clippy too.
  - macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`, and run every ExifTool call under an alarm.
  - ExifTool: run it, never read its source, never pass `-m`.
  - Use `cargo test --no-fail-fast` to see every failing expectation.
- **Run the full gates after your last edit, not before.** Last round, the full suite ran before two small edits.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes:
1. The red and green SHAs, and each red failure with its printed line.
2. The change, with file and line, for P1, P2 and the nits.
3. Mutants, each formed in scratch and reverted, with the named tests that fail:
   - decode a nonstandard base (the round-1 rule);
   - the old refusal;
   - P2's tolerance applied to every row.
4. Every existing expectation that changed, with its reason.
5. **AC4 evidence:**
   - `git diff --stat origin/main -- tests/oracle-fixtures tests/golden fuzz/seeds` shows additions only.
   - `records.txt` against `ec505429` gains only the FB7 and FB8 sections.
   - `just oracle-record` run twice leaves no diff.
6. "Decided where the DEC is silent", if anything.
7. **Gates, all after the last edit:**
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass and `SKIP` counts);
   - `just validate`, `just forbid-unsafe`;
   - a 60 s `just fuzz-smoke heic_boxes` (run count);
   - the seed count, and `git status --short fuzz/seeds fuzz/Cargo.lock`.

## Out of Scope

- The `offset_size` and `length_size` rules.
- SPEC-062, SPEC-063, SPEC-065 and SPEC-066.
- Editing DEC-025 or DEC-026: propose wording in the handback instead.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter, with `tokens_total: null` and a note that the orchestrator records it from the harness. Do not estimate tokens or duration.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, and the spec's `task.cycle` → `verify`.
4. Add the timeline line `- [x] build (fix round 1) — HANDOFF-169 (claude-sonnet-5-5): …` before `- [ ] ship`.
5. Commit and push to the PR branch. Use Conventional Commits naming SPEC-064, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Do not merge or enable auto-merge.

**If blocked:** fill what you can; set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`; add a question to `guidance/questions.yaml`; commit and push.

### Housekeeping
- Worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Leave `fuzz/Cargo.lock` unchanged. Never kill a process you did not start. Leave no background processes, and do not hand back while a test run is still going.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-064-heic-iloc-field-sizes`, PR #107.
- **Completed at:** 2026-12-16
- **All acceptance criteria met?** yes.
- **SHAs:** red `29b583ee`, green `21b7df1f` (then a lint-only edit and this handback in the commit that follows).

**1. Red failures (at `29b583ee`, old walker, ExifTool 13.55, `DIAMOND_EXIF_REQUIRE_ORACLE=1`)**
- `heic_walk::nonstandard_base_and_index_sizes_are_read`: `assertion left == right failed: v0 base_offset_size 1  left: 3  right: 0`.
- `heic_walk::wide_base_and_index_decode`: `v1 size 12 lead [] value 40: base  left: 40  right: 0`.
- `heic_metadata::iloc_size_rows_fi1_to_fl1`: `f-b2-base-2-nonzero: read_with: block count  left: 1  right: 0`.
- `heic_items_oracle::heic_items_records_replay`: `assertion left == right failed: sections` (FB7 and FB8 not recorded yet).
- `heic_items_oracle::heic_items_oracle_live`: `f-b2-base-2-nonzero: J1 our reading: ours Ours { artists: ["Tester"], ... }, want Ours { artists: [], ...`, and the same J3 agree line for FB3 and FB4.
- `heic_items_oracle::committed_records_match_live`: `the committed record is stale (run \`just oracle-record\`)`.
- `heic_items_oracle::red_j3_a_decoded_nonstandard_base_misses_b7_and_b8`: `no section f-b7-base-2-absolute`.
- `heic_items_oracle::stderr_uninitialized_value_is_tolerated_only_when_declared`: `assertion failed: heic_item_judge::stray_stderr(uninit, false)` (the red commit has the old tolerance for every row).
- `heic_items_oracle::a_row_without_the_flag_fails_on_the_uninitialized_value_line`: `an undeclared uninitialized-value line must fail: Reading { lines: [] }`.
- `fuzz_layout::heic_model_agrees_with_the_walker_on_every_seed`: `iloc-base-size-12-overflow-absolute: the model and the walker disagree`.
- `fuzz_layout::heic_item_model_agrees_and_its_faults_are_caught`: `iloc-base-size-12-overflow-absolute: extraction issues differ (join true): library ["EmptyItem { item_id: 2 }", "EmptyItem { item_id: 3 }"], model []`.
- `fuzz_layout::heic_model_decoded_base_is_caught_by_the_base_seeds` and `heic_model_old_size_rule_is_caught_by_the_size_seeds`: `iloc-base-size-2-nonzero: control`; `heic_harness_holds_on_every_seed_prefix_and_flip`: `the walker disagrees with the independent model`.

**2. The change**
- P1: `src/heic/walk.rs` `read_loc_entry` (about line 964): the base field is read with `Cur::field` (entry stays aligned) and its value is used only at size 0, 4 or 8; otherwise 0. The index is unchanged. `NonstandardIlocFieldSize` stays.
- Fuzz model: `fuzz/shared/heic_box_invariants.rs` `iloc` takes the base as 0 at a nonstandard size, written independently; new planted fault `decode_base` and `compare_decoding_base` (cfg(test)). Test `fuzz_layout::heic_model_decoded_base_is_caught_by_the_base_seeds` (control first: unplanted model agrees; the planted model disagrees on eight seeds and agrees on eight whose base is 0 or standard).
- Judge rows: FB2 to FB4 `Agree`, our reading empty; FB7 (2-byte base 40, absolute offset) and FB8 (12-byte zero-led base `u64::MAX - 15`, absolute offset) added as `Agree`, both Artist. `Rel::OursReadsMore` doc no longer names difference 11. `heic_metadata.rs` row count 21 to 23, FB7 and FB8 in the group list.
- Seeds: `iloc-base-size-2-absolute`, `iloc-base-size-12-overflow-absolute` (builders in `heic_shapes.rs`) and, from the rows, `item-f-b7-base-2-absolute`, `item-f-b8-base-12-overflow-absolute`. 214 to 218.
- Tests: `red_j3_difference_11_flipped_to_agree` replaced by `red_j3_a_decoded_nonstandard_base_misses_b7_and_b8` (control first); `nonstandard_base_and_index_sizes_are_read` and `wide_base_and_index_decode` updated (base is 0 at every nonstandard size, exactly one issue, entry stays aligned).
- P2: `Row::uninit_stderr` flag (set on FO1 only); `heic_item_judge::stray_stderr(stderr, tolerate)`, `read_file(path, uninit_stderr)`. Tests: `stderr_uninitialized_value_is_tolerated_only_when_declared` (pure, control first), `only_the_offset_size_row_declares_uninitialized_stderr`, `a_row_without_the_flag_fails_on_the_uninitialized_value_line` (live, control first).
- Nit: `src/error.rs` `size` doc "1 to 15, not 4 or 8"; the variant doc now says the base is taken as 0.
- Docs: difference 11 removed from the CHANGELOG line, code comments and the `Rel` doc; CHANGELOG now says 23 rows, 31 seeds.

**3. Mutants (formed in scratch, reverted)**
- Decode a nonstandard base (round 1 rule), in the walker: fails `heic_walk::nonstandard_base_and_index_sizes_are_read`, `heic_walk::wide_base_and_index_decode`, `heic_metadata::iloc_size_rows_fi1_to_fl1`, `heic_items_oracle::{heic_items_records_replay, heic_items_oracle_live}`, the five `fuzz_layout` heic model tests, and `heic_items_oracle::red_j3_a_decoded_nonstandard_base_misses_b7_and_b8` (its library-reading lines).
- The old refusal (return after recording a base or index issue): fails `heic_metadata::iloc_size_rows_fi1_to_fl1` and `heic_walk::{nonstandard_base_and_index_sizes_are_read, wide_base_and_index_decode, base_and_index_both_nonstandard_give_two_issues_in_order}`.
- P2 tolerance for every row, in `stray_stderr`: fails `stderr_uninitialized_value_is_tolerated_only_when_declared` and `a_row_without_the_flag_fails_on_the_uninitialized_value_line`. With `Row::new` defaulting the flag to true: fails `only_the_offset_size_row_declares_uninitialized_stderr`. Gap: a `read_bytes` that passes `true` for every row is not caught by a named test (the record would still be made; nothing asserts which flag it used).

**4. Existing expectations that changed**
- FB2, FB3, FB4: `Rel::OursReadsMore(11)` to `Agree`; our artists empty (was `Tester`); issues `[NonstandardIlocFieldSize, ExifOffsetOutOfRange]` (the Exif offset read from the wrong bytes is past the item, not in the old table); warn mapping `("Invalid EXIF header", "ExifOffsetOutOfRange")` (was `"none"`). The handoff said "issue only"; the second issue is what the walker records, and the warn mapping follows it.
- `heic_walk` two tests: base expectation 0, absolute `offset` not `base + offset`, one issue.
- `heic_metadata` row count 21 to 23; `fuzz_layout` `HEIC_SEEDS` 214 to 218.

**5. AC4 evidence**
- `git diff --stat origin/main -- tests/oracle-fixtures tests/golden fuzz/seeds`: additions only (the four new seeds; `records.txt` +4 lines).
- `records.txt` against `ec505429`: `1 file changed, 4 insertions(+)`, the sections `f-b7-base-2-absolute` and `f-b8-base-12-overflow-absolute` only.
- `just oracle-record` run twice: no diff the second time. No existing record section changed.

**6. Decided where the DEC is silent**
- FB2 to FB4 issue list includes `ExifOffsetOutOfRange` (above).
- FB8's base is `u64::MAX - 15` in 12 bytes (zero-led, low 8 bytes overflow when added to any offset).
- Proposed wording for DEC-025's amendment, if the orchestrator wants it explicit: "A base of a size other than 0, 4 or 8 has its bytes read and its value is 0; the wrong place it then reads can add `ExifOffsetOutOfRange`."

**7. Gates (run after the last code edit; the commit after them changes only this handback, the spec and the timeline)**
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 2122 passed, 0 failed, 30 ignored (the pre-existing `#[ignore]`s), 0 `SKIP`.
- `just lint`, `just lint-fuzz` (tree clean after), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just forbid-unsafe`, `just validate` (63 artifacts): all pass.
- `just fuzz-smoke heic_boxes`: `Done 44752 runs in 61 second(s)`, no crash (run before a lint-only test-support edit; no fuzz code changed after).
- Seeds in `fuzz/seeds/heic_boxes`: 218; `git status --short fuzz/seeds fuzz/Cargo.lock` is empty after commit.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null: the orchestrator records it from the harness
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** none available to me; not estimated

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - FB2 to FB4 also expect `ExifOffsetOutOfRange` (see Execution notes 4).
  - The red commit carries the old P2 tolerance in `stray_stderr`, so P2's tests are red there; the green commit fixes it.
- **Follow-up work identified:** none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — "Issue only" for FB2 to FB4: the walker also records `ExifOffsetOutOfRange`; found at the live run.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run the clippy lint right after writing the new boolean helper, and `touch` a file restored from a backup before the next cargo run.
