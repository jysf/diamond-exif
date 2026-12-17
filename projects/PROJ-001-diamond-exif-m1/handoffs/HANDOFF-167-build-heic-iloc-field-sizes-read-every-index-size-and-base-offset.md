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
  id: HANDOFF-167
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
  tokens_total: 248920
  estimated_usd: null
  duration_minutes: 47
  branch: chore/spec-064-heic-iloc-field-sizes
  pr: 107
  completed_at: 2026-12-16
  notes: "Build cost from the harness agent result (final task notification): 248,920 subagent tokens, 95 tool uses, 2,780,663 ms (47 min, rounded up), including one resume after the first hand-back stopped before the green commit; it supersedes interim notifications of 231,249 and 235,232. estimated_usd left null."
  synced_at: 2026-12-16
---

# HANDOFF-167: HEIC iloc field sizes (SPEC-064) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-064 to `claude-sonnet-5-5` (implementer) for its **build**.

The HEIC walker refuses an `iloc` whose `base_offset_size` or `index_size` is anything but 0, 4 or 8. ExifTool 13.55 reads the item at every size from 0 to 15, so today we read less than ExifTool, and `HeicMetadata::unread_items()` does not count it.

jysf chose on 2026-12-16 to decode the field and read at least what ExifTool reads. The rule is the **DEC-025 amendment of 2026-12-16**. The one place we read more is **DEC-026 difference 11** (amendment of the same date). Both are proposed in the design commit and accepted when this spec merges.

- **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-064-heic-iloc-field-sizes-read-every-index-size-and-base-offset.md`. Its measured table holds 21 rows (I1 to I6, B1 to B6, X1, O1, O2, L1) with ExifTool's reading, today's, and the expected one after this spec.
- **Branch:** `chore/spec-064-heic-iloc-field-sizes`. The PR is opened with the design commit; its number is in the spec's timeline once pushed, or run `gh pr view --json number`.

## Context the Receiving Agent Needs

### Read, in this order
1. `AGENTS.md` (conventions), `guidance/toolchain-brief.md`.
2. The spec: Goal, Measured, Inputs, Outputs, Acceptance Criteria, Failing Tests and Notes. It names every file and line you need.
3. DEC-025: the `iloc` bullet in "Policy detail" and its amendment at the end.
4. DEC-026: "Issues, halts and bounds", "Recorded differences" and its amendment (difference 11).
5. **The judge apparatus from SPEC-061, to add rows to:**
   - `tests/support/heic_item_shapes.rs` (`Spec`, `Row`, `Rel`, `rows()`);
   - `tests/support/heic_item_judge.rs`;
   - `tests/heic_items_oracle.rs`;
   - `examples/oracle_record.rs` (`record_heic_items`).

### Constraints
- `test-before-implementation`: a red commit first (failing tests, new rows, seeds and the records' new sections), then green.
- `oracle-must-be-shown-red` and `exiftool-never-linked`.
- `panic-free-library`, `forbid-unsafe-code`, `no-io-in-library`.
- `fuzz-target-per-surface`: the model and seeds.
- No new dependency.

### What must not move
- Every existing `records.txt` section, golden file, seed and judge row stays byte-identical. Only additions are allowed.
- Every `heic_walk.rs` expectation for `offset_size` and `length_size` stays as it is.
- If an existing expectation must change, list it in the handback with the reason. If an existing record changes, stop and report.

### Toolchain
- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`, and stable clippy too.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`, and run every ExifTool call under an alarm.
- ExifTool 13.55: run it, never read its source, never pass `-m`. Its Perl "uninitialized value" lines on stderr (row O1) are not ExifTool warnings.
- Re-record with `just oracle-record`. Run it twice: the second run must leave no diff.
- Use `cargo test --no-fail-fast` when looking for every failing expectation; plain `cargo test` stops at the first failing binary.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes:
1. The red and green SHAs, and each red test with its printed failure line.
2. The change, with file and line, for the walker, the error variant and its three index tables, the builders, the rows, the model and the seeds.
3. **AC5's mutants**, each formed in scratch and reverted, with the named tests that fail:
   - today's size check;
   - `be_bytes` for wide fields;
   - a fitting wide value taken as 0;
   - one issue for both fields;
   - an issue for v0's reserved nibble.

   Also the model fault caught by a seed, and `red_j3_difference_11_flipped_to_agree`.
4. **AC4 evidence:** `git diff --stat origin/main -- tests/oracle-fixtures tests/golden fuzz/seeds` (additions only), and the second `just oracle-record` run leaving no diff.
5. "Decided where the DEC is silent", if anything, measured with ExifTool where it can show it.
6. **Gates:**
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass and `SKIP` counts);
   - `just validate`, `just forbid-unsafe`;
   - a 60 s `just fuzz-smoke heic_boxes` (run count);
   - the seed count, and `git status --short fuzz/seeds fuzz/Cargo.lock`.

## Out of Scope

- The `offset_size` and `length_size` rules (measured equal to ExifTool).
- HEIC parity on the full selector set (SPEC-062), its mutated-copy red-proofs (SPEC-065), audit wiring (SPEC-063).
- The TIFF engine (SPEC-066).
- Construction method 2.
- Editing DEC-025 or DEC-026: propose wording in the handback instead.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter, with `tokens_total: null` and a note that the orchestrator records it from the harness. Do not estimate tokens or duration.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, and the spec's `task.cycle` → `verify`.
4. Tick the timeline's build line: `- [x] build — HANDOFF-167 (claude-sonnet-5-5): <date>, red <sha>, green <sha>; …`.
5. Commit and push to the PR branch. Use Conventional Commits naming SPEC-064, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Do not merge or enable auto-merge.

**If blocked:** fill what you can; set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`; add a question to `guidance/questions.yaml`; commit and push.

### Housekeeping
- Worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository. Use absolute paths.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Leave `fuzz/Cargo.lock` unchanged. Never kill a process you did not start. Leave no background processes.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** chore/spec-064-heic-iloc-field-sizes, PR #107
- **Completed at:** 2026-12-16
- **All acceptance criteria met?** yes
- **SHAs:** red 3eab59a7, green 981ff5d8.

**Red (3eab59a7).** The `NonstandardIlocFieldSize` variant (Display, index 68 in the three tables) is in the red commit so the tests compile; the walker rule is not. Printed failures:
- `nonstandard_base_and_index_sizes_are_read`: "v0 base_offset_size 1 left: [BadIlocField { field: "base_offset_size", size: 1, at: 291 }] right: [NonstandardIlocFieldSize ...]"
- `base_and_index_both_nonstandard_give_two_issues_in_order`: left one BadIlocField, right two NonstandardIlocFieldSize.
- `wide_base_and_index_decode`: "index out of bounds: the len is 0 but the index is 0".
- `iloc_size_rows_fi1_to_fl1`: "f-i1-index-2: read_with: block count left 0 right 1".
- `heic_items_records_replay` / `heic_items_oracle_live`: "f-i1-index-2: J1 our reading ... want artists [Tester]"; "J1 our issues: ours [BadIlocField, NoItemExtents], want [NonstandardIlocFieldSize]"; "J3 agree".
- `heic_model_agrees_with_the_walker_on_every_seed`: "iloc-base-size-12-overflow: the model and the walker disagree"; `heic_harness_holds_on_every_seed_prefix_and_flip`, `heic_item_model_agrees_and_its_faults_are_caught` and `heic_model_old_size_rule_is_caught_by_the_size_seeds` ("iloc-index-size-2: control") also red.
- `v0_reserved_nibble_is_still_ignored` and `red_j3_difference_11_flipped_to_agree` pass at red: they guard mutants, and the second is itself a control-then-edit red-proof.

**The change.**
- `src/heic/walk.rs`: `read_iloc` refuses only offset and length sizes outside {0,4,8}; base then index each record one non-halting issue and the walk reads on (returns if the issue cap halted); new `Cur::field` decodes 1 to 8 bytes big-endian, 9 to 15 bytes as the last 8 when the leading bytes are zero, else 0; used for the base and the index.
- `src/error.rs`: variant, Display, `BadIlocField` doc; index 68 in `src/jpeg/mod.rs`, `src/jpeg/metadata.rs`, `src/tiff/mod.rs`.
- Builders: `be_n` writes up to 15 bytes; `iloc_wide`, `wide_n` and six seed builders in `tests/support/heic_shapes.rs`; `IlocCfg`, `At::Below` and `size_rows` in `tests/support/heic_item_shapes.rs` (21 rows, ids FI1..FL1; B2 to B4 are `OursReadsMore(11)`).
- Model: `be_field`, the new rule, a `refuse` plant and `compare_refusing` in `fuzz/shared/heic_box_invariants.rs`.
- 27 seeds in `fuzz/seeds/heic_boxes` (6 named, 21 `item-f-*`); `HEIC_SEEDS` 187 -> 214. CHANGELOG line.

**Mutants** (each formed in scratch, reverted, walk.rs diffed identical):
- M1 today's size check on all four nibbles: `nonstandard_base_and_index_sizes_are_read`, `base_and_index_both_nonstandard_give_two_issues_in_order`, `wide_base_and_index_decode`, `iloc_size_rows_fi1_to_fl1`, `heic_items_records_replay`, the model and harness tests.
- M2 `be_bytes` for wide fields: `wide_base_and_index_decode`, `iloc_size_rows_fi1_to_fl1`, `heic_items_records_replay`, the model and harness tests.
- M3 a fitting wide value taken as 0: `wide_base_and_index_decode`, `nonstandard_base_and_index_sizes_are_read`, `iloc_size_rows_fi1_to_fl1`, `heic_items_records_replay`, the model tests.
- M4 one issue for both fields: `base_and_index_both_nonstandard_give_two_issues_in_order`, `iloc_size_rows_fi1_to_fl1`, `heic_items_records_replay`.
- M5 issue for v0's reserved nibble: `v0_reserved_nibble_is_still_ignored`, `iloc_size_rows_fi1_to_fl1`, `heic_items_records_replay`.
- Model fault (old rule planted in the model): `heic_model_old_size_rule_is_caught_by_the_size_seeds`, control first. `red_j3_difference_11_flipped_to_agree` for the judge.

**AC4.** `git diff --stat origin/main -- tests/oracle-fixtures tests/golden fuzz/seeds`: 28 files, 40 insertions, 0 deletions (records.txt +40, 27 new seed files). `just oracle-record` run twice after green: no diff either time (records were also identical to the red commit's). `git status --short fuzz/Cargo.lock` is empty.

**Existing expectations changed.**
- `tests/heic_walk.rs`: `bad_iloc_field_sizes` became `bad_iloc_offset_and_length_sizes` (offset and length only, `seen` 9*(3+3)).
- `tests/heic_metadata.rs`: non-real row count `94+16+13` became `94+16+13+21`.
- `tests/fuzz_layout.rs`: `HEIC_SEEDS` additions only.

**Gates.**
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 2118 passed, 0 failed, 30 ignored, 0 SKIP lines. It ran before two small last edits (items a and b below); after them `just lint`, `just lint-fuzz`, `heic_items_oracle` (30 passed), `heic_walk` (50) and the `fuzz_layout` heic tests (8) were rerun green.
- `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy, `just lint-no-allow`, `just forbid-unsafe`, `just validate`: pass.
- `just fuzz-smoke heic_boxes` 60 s: 45,824 runs, no crash. Seeds: 214. `fuzz/Cargo.lock` unchanged.

**Decided where the DEC is silent.**
- Row ids carry an `F` prefix because the spec's X1 and L1 collide with the existing X and L groups; the size rows are appended after the real rows so every earlier record section keeps its place.
- ExifTool's text for B2 and B4 on these files is "Invalid EXIF header" (the design-time files were silent: the bytes 40 before the item differ). All of B2 to B4 map that warning to "none".
- O1's issues are BadIlocField then NoItemExtents(2); the layout drops entries for a refused iloc so offsets are right.
- a) `compare_refusing` is `#[cfg(test)]` in the shared fuzz file: it is used only by the layout test, so no `#[allow]` is needed (my earlier `#[allow(dead_code)]` was removed).
- b) The judge's `read_file` tolerates only stderr lines that start with "Use of uninitialized value" (tightened from a substring match); any other non-empty stderr line, or a failed exit status, still fails.

**Proposed DEC wording.** None needed beyond the proposed amendments already in the design commit.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null: the orchestrator records it from the harness
- **Estimated USD:** null
- **Duration (minutes):** not estimated
- **Source of the number:** none available to the implementer

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - The red commit carries the `Error` variant so the tests compile.
  - The spec's row ids X1 and L1 became FX1 and FL1.
- **Follow-up work identified:**
  - none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — see the verify notes; nothing blocking.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — see the verify notes; nothing blocking.

3. **If you did this task again, what would you do differently?**
   — see the verify notes; nothing blocking.
