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
  id: HANDOFF-149
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-059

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
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 168388             # REAL combined count — recorded by the orchestrator from the harness
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 22
  branch: chore/spec-059-c2pa-detection
  pr: 104
  completed_at: 2026-12-08               # YYYY-MM-DD
  notes: "tokens_total and estimated_usd left null: the agent cannot read its own usage, the orchestrator records the harness figure. Red c7822fb8, green 6708a18b. tokens_total 168,388 and duration_minutes 22 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 49 tool uses, duration_ms 1,273,534, 21.2 minutes rounded up)."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-08
---

# HANDOFF-149: C2PA detection (SPEC-059) (build, fix round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-059's verify punch list to `claude-sonnet-5-5` (implementer). It is a fix round on PR #104, branch `chore/spec-059-c2pa-detection`.

- **The verify:** HANDOFF-148, verified at `b3ecb3c`, handback commit `24b2828`.
- **Its verdict:** ⚠ PUNCH LIST, 5 items, all S.
- **What is sound already:**
  - Nothing outside the region name changes. The verifier compared `exif-audit` and `strip` over 4,209 files.
  - All seven named mutants are killed.
  - All gates pass.

Two decisions by jysf (2026-12-08) shape this round:
1. **The code follows DEC-006 rule 2 as now reworded.** Read the rule in `decisions/DEC-006-*.md`, last amendment, rule 2; the orchestrator rewrote it in this round's commit. In short:
   - A split store is the `Z` = 1 segment plus the run of later same-`En` segments with `Z` = 2, 3, … in order, with no gap, each repeating the 8-byte `LBox`/`TBox` header.
   - The run ends at the first same-`En` segment that breaks this: a gap, a duplicate, no header, or a new `Z` = 1. Segments of other `En` values in between do not end it.
   - The box is reassembled from the run and judged by rule 1.
   - Only the run's segments are named `c2pa`.
2. **The `audit` fuzz seeds are a follow-up spec, not this round.** The question is answered in `guidance/questions.yaml`. Do not add seeds.

## Context the Receiving Agent Needs

### Read first

1. `AGENTS.md` §12 and §15, and the lint rules.
2. `guidance/toolchain-brief.md`.
3. The spec: `projects/PROJ-001-diamond-exif-m1/specs/SPEC-059-c2pa-detection-identify-a-jumbf-box-as-c2pa-by-its-jumd-labe.md`.
4. **`projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-148-*.md` → `## Handback`.** It is the verifier's evidence, with the 10 split shapes it measured with ExifTool and the punch list's file and line references.
5. The reworded DEC-006 amendment (rules 2 and 4).
6. The build handback, HANDOFF-147.

### The punch list, as routed

1. **P1 (rule 2 in code).** Change the split-store logic in `src/audit/mod.rs` (`is_split_c2pa_store` and the naming near lines 500 to 530) to rule 2 exactly. This replaces the verifier's item 3.
   - Update the unit test that pins today's behaviour (`src/audit/c2pa.rs` ~413): it names a non-header continuation `c2pa`, and rule 2 now says `jumbf`.
   - Add wiring unit tests for each way a run ends:
     - a gap;
     - a duplicate `Z`;
     - no header;
     - a new `Z` = 1 of the same `En`;
     - an other-`En` segment in between, which does **not** end the run.
2. **P2 (kill M9 and M10).** Add the two tests in the verifier's items 1 and 2:
   - a continuation that carries 8 non-header bytes, so the reassembled length would reach `LBox`;
   - a repeated `LBox` 1 to 8 bytes beyond the reassembled data.

   Both expect `[jumbf, jumbf]`. Re-run M9 (drop the header-repeat check) and M10 (count the repeated header into the total) on a scratch copy; each must fail a named test.
3. **P3 (record the split shapes against ExifTool).** Add the verifier's split shapes to the oracle test as code-built fixtures, measured live. The spec names 15 fixtures; this makes it 15 + N.
   - **Required:**
     - the `Z` gap (1, 3);
     - two `Z` = 1 boxes sharing an `En`;
     - `Z` = 2 before `Z` = 1;
     - a continuation that does not repeat the header;
     - a duplicate `Z`.
   - **Optional:** any other of the verifier's shapes.
   - Under the new rule, the first two should now **agree** with ExifTool (the verifier measured jumbf/no `JUMDType` for the gap, and json for the second box).
   - `Z` = 2 before `Z` = 1 is a **difference** (ExifTool reads c2pa; ours `[jumbf, jumbf]`). Rule 4 records it.
   - For the duplicate and the no-header cases, the verifier measured agreement under the old code. Measure them under the new rule.
   - **If any fixture reads differently from the relation you expect from rule 2: stop.** Add a question to `guidance/questions.yaml` and report. Do not change the rule or the fixture to make it pass.
   - Re-record with `just oracle-record`. Only `tests/oracle-fixtures/exiftool-c2pa/records.txt` may change.
   - Add these rows to the spec's fixture table, and update the fixture count in the spec, the test docs and the CHANGELOG if they state it.
4. **P4 (comments).** At `src/audit/mod.rs` ~504–507 and `src/audit/c2pa.rs` ~424–425, the comments say the out-of-order case is "not measured". Cite rule 4's recorded difference instead.
5. **P5 (judge gap for the no-`JUMDType` fixtures).** In `tests/support/c2pa_shapes.rs`, `judge` (~438):
   - For a fixture whose expected class is `none`, require at least one JUMBF-specific warning. The recorded strings are:
     - `Truncated JUMD directory` and `Unrecognized JUMBFDescr box` for the short `jumd`;
     - `Invalid JUMBF segment` and `Invalid JUMBF size or missing JUMBF chunk` for `LBox` 0.
   - Reject any container-level warning, on every fixture: `JPEG format error`, `Corrupted PNG image`, `Error reading RIFF file`. More generally, take a list and document it.
   - Add a red-proof: swap `jpeg-short-jumd`'s warnings for `JPEG format error` in an in-memory copy of the record; it must be judged `Err`. Its control is the unedited section, judged `Ok`.

### Constraints

- `test-before-implementation`: one red commit, then green.
  - **The red commit holds:** P1's new and changed unit tests, P2's tests, P3's fixtures with their expectations and the re-recorded record, and P5's judge change with its red-proof.
  - **At red these fail:** P1's run-end tests, P2's tests (if M9/M10 is the live behaviour), and the P3 fixtures whose naming changes. Record each with its printed line.
  - **The green commit holds** the `src/audit` change and P4.
- `oracle-must-be-shown-red`: P5's red-proof, and M9 and M10.
- Do not touch the writer, presets, preview, seeds, `fuzz/Cargo.lock`, or any record other than the c2pa one.
- The fuzz harness model (`fuzz/shared/audit_invariants.rs`) must follow rule 2. Update it if it models the split run, and check that `the_audit_fuzz_harness_agrees_on_every_fixture` still covers the new fixtures.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also runs on stable: `cargo +stable clippy --all-targets -- -D warnings`.
- ExifTool 13.55: run it, never read its source, never pass `-m`.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.

## Expected Deliverables

Write these in this file's `## Handback` → Execution notes:
1. The red and green SHAs.
2. Each red test with its printed line.
3. The new fixtures as a table: ExifTool's class and warnings, ours, and the relation.
4. M9 and M10, with first failure lines. Re-run M5 and M6 too.
5. The gates:
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just lint`, `just lint-fuzz`, stable clippy, `cargo fmt --check`;
   - the 60 s smokes of `audit` and `jpeg_segments`;
   - `just validate`;
   - `git diff --stat` of `tests/oracle-fixtures/`.
6. Any deviation.

## Out of Scope

- The `audit` fuzz seeds (follow-up spec).
- Manifest parsing, HEIC, `XLBox`.
- Any DEC wording change. Propose wording in the handback if the code shows the rule is wrong.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter. Leave `tokens_total: null`, with a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`, the spec's `task.cycle` → `verify`, and the timeline's line for this round to `[x]`.
4. Commit and push to the same branch and PR (Conventional Commits naming SPEC-059, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`).
5. Comment on PR #104 with a one-paragraph summary. Do not merge or enable auto-merge.

**If blocked:** set `handoff.status` → `rejected` and `handback.status` → `blocked`, add a question to `guidance/questions.yaml`, commit and push.

### Housekeeping

- Worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, on its checked-out branch. Never cd to the main repository.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-059-c2pa-detection`, https://github.com/jysf/diamond-exif/pull/104
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** yes. P1 to P5 are met.
- **SHAs:** red `c7822fb8`, green `6708a18b` (the handback commit follows).

#### P1 (rule 2 in code)

`src/audit/mod.rs`: `is_split_c2pa_store` and the `c2pa_ens` carry are replaced by `c2pa_regions(regions) -> Vec<bool>`. A `Z` = 1 segment starts a run; later same-`En` segments continue it while `Z` = 2, 3, ... in order and the 8 header bytes repeat; any other same-`En` segment ends it (other `En` values are skipped). The box is the first segment plus each continuation without its header, judged by rule 1 (`c2pa::is_store`, still only a 32-byte prefix and a length). Only the run's segments are `c2pa`. The fuzz harness model (`fuzz/shared/audit_invariants.rs`: `model_c2pa_regions`, typed again) follows the same rule and `the_audit_fuzz_harness_agrees_on_every_fixture` covers all 21 fixtures.

Red tests (`cargo test --lib audit::c2pa` at `c7822fb8`: 19 passed, 5 failed):

| test | printed line |
|---|---|
| `a_continuation_follows_only_a_c2pa_first_part_with_its_own_en` (changed: the `Z` = 2 without a header is now `jumbf`) | `left: [C2pa, Jumbf, C2pa]` / `right: [C2pa, Jumbf, Jumbf]` |
| `a_gap_in_z_ends_the_run` | `left: [C2pa, C2pa, C2pa]` / `right: [C2pa, C2pa, Jumbf]` |
| `a_duplicate_z_ends_the_run` | `left: [C2pa, C2pa, C2pa]` / `right: [C2pa, C2pa, Jumbf]` |
| `a_segment_without_the_header_ends_the_run` | `left: [C2pa, C2pa, C2pa]` / `right: [C2pa, C2pa, Jumbf]` |
| `a_new_z_1_of_the_same_en_ends_the_run` | `left: [C2pa, Jumbf, C2pa]` / `right: [Jumbf, Jumbf, Jumbf]` |

Passing at red, by design (controls): `a_run_is_c2pa_when_every_part_follows_in_order`, `a_segment_of_another_en_does_not_end_the_run`, `a_continuation_before_its_first_part_is_jumbf`, the gap test's `Z` = 1, 3 case.

At red, also failing: `c2pa_records_replay` and `c2pa_oracle_live` (J1 on `jpeg-split-gap`, `jpeg-two-first-parts`, `jpeg-split-duplicate-z`; J3 on the gap), and `the_audit_fuzz_harness_agrees_on_every_fixture` (the library names `jpeg-split-gap`'s segment `C2pa`, the model `Jumbf`). All green at `6708a18b`.

#### P2 (M9 and M10)

New cases: in `a_split_store_needs_every_part_to_repeat_the_header`, a continuation with 8 `0xAA` bytes where the header goes; new test `a_split_store_is_judged_on_the_data_without_the_repeated_headers` (`LBox` 1, 4 and 8 beyond, in both segments; control with the right `LBox`). Mutants run on the new code (`c2pa_regions`) with `cargo test --no-fail-fast --lib --test c2pa_oracle --test webp_carriers --test strip_webp`:

| mutant | first failure |
|---|---|
| M9: drop the header-repeat check (`header != Some(repeated)` removed) | `a_split_store_needs_every_part_to_repeat_the_header` at `c2pa.rs:473`: `left: [C2pa, C2pa]` / `right: [Jumbf, Jumbf]` (also `a_segment_without_the_header_ends_the_run`) |
| M10: `total` counts the repeated header (`body.len()` to `data.len()`) | `a_split_store_is_judged_on_the_data_without_the_repeated_headers` at `c2pa.rs:493`: `left: [C2pa, C2pa]` / `right: [Jumbf, Jumbf]` (the only failure) |
| M5: no carry to `Z` > 1 (the run's later members are not named) | 8 failures, first `a_split_store_is_judged_on_the_data_without_the_repeated_headers` (also `a_run_is_c2pa_when_every_part_follows_in_order`, `a_split_store_names_both_segments`, the gap, duplicate and new-`Z` = 1 tests) |
| M6: carry whatever `En` (the `En` filter removed) | `a_segment_of_another_en_does_not_end_the_run`: `left: [Jumbf x5]` / `right: [C2pa, Jumbf, C2pa, Jumbf, C2pa]`; also `a_split_store_needs_every_part_to_repeat_the_header` at `c2pa.rs:464` |

`src/audit/mod.rs` was restored from a backup after each (cmp clean).

#### P3 (split shapes against ExifTool 13.55)

Measured live (`just oracle-record`; only `tests/oracle-fixtures/exiftool-c2pa/records.txt` changed, +20 lines, nothing removed). Every fixture read as rule 2 predicts; no question was needed.

| fixture | ExifTool class and warning | ours | relation |
|---|---|---|---|
| `jpeg-split-gap` (`Z` 1, 3) | none; `Invalid JUMBF size or missing JUMBF chunk` | `[jumbf, jumbf]` | agree (old code: `c2pa, c2pa`) |
| `jpeg-two-first-parts` (`En` 1: store, then a split json box) | c2pa, c2ma, json, c2ma | `[c2pa, jumbf, jumbf]` | first agrees (old code: `c2pa, jumbf, c2pa`) |
| `jpeg-split-out-of-order` (`Z` 2, then `Z` 1) | c2pa, c2ma | `[jumbf, jumbf]` | **difference** (rule 4) |
| `jpeg-split-no-header` | none; `Invalid JUMBF size or missing JUMBF chunk` | `[jumbf, jumbf]` | agree |
| `jpeg-split-duplicate-z` (`Z` 1, 2, 2) | c2pa, c2ma; `Invalid JUMBF size or missing JUMBF chunk` | `[c2pa, c2pa, jumbf]` | first agrees (old code: `c2pa x3`) |
| `jpeg-split-other-en-between` (`En` 2 box between `Z` 1 and 2) | c2pa, c2ma; `Duplicate JUMBF sequence number` | `[c2pa, jumbf, c2pa]` | first agrees |

The last one is an optional shape added. The fixture count is now 21 (15 + 6): the spec's table and counts, `CHANGELOG.md` ("21 fixtures with three recorded differences") and the doc comments in `tests/c2pa_oracle.rs`, `tests/support/c2pa_shapes.rs` and `examples/oracle_record.rs` say so.

#### P4 (comments)

The "not measured" comments are gone: the `mod.rs` comment is replaced by the `c2pa_regions` doc, which cites rule 4's recorded difference and fixture `jpeg-split-out-of-order`; the `c2pa.rs` test doc says the same.

#### P5 (judge gap)

`judge` has a fifth check, J5: any `Warning` containing a `CONTAINER_WARNINGS` entry (`JPEG format error`, `Corrupted PNG image`, `Error reading RIFF file`) fails on every fixture, and a row whose class is `none` needs a `JUMBF_WARNINGS` entry (`Truncated JUMD directory`, `Unrecognized JUMBFDescr box`, `Invalid JUMBF segment`, `Invalid JUMBF size or missing JUMBF chunk`). Both lists are documented; the container list is to be extended. Red-proofs (control judges Ok, edit judges Err naming `J5`): `red_j5_a_container_warning_instead_of_the_jumbf_one` (`jpeg-short-jumd` and `jpeg-lbox0` warnings swapped for `JPEG format error`), `red_j5_no_warning_on_a_row_of_class_none`, `red_j5_a_container_warning_on_a_row_that_reads` (jpeg, png, webp). With the J5 code disabled, all three fail with `the judge accepted the edited section: ()`.

#### Gates (at `6708a18b`)

- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, **1,990 passed, 0 failed, 28 ignored, 0 `SKIP`** (was 1,980).
- `just lint` exit 0; `just lint-fuzz` exit 0; `cargo +stable clippy --all-targets -- -D warnings` exit 0; `cargo fmt --check` exit 0.
- `just fuzz-smoke audit`: `Done 146598 runs in 61 second(s)`; `just fuzz-smoke jpeg_segments`: `Done 156303 runs in 61 second(s)`; both exit 0.
- `just validate`: exit 0 (60 artifacts valid).
- `git diff --stat c7822fb8~1 HEAD -- tests/oracle-fixtures/`: `records.txt | 20 +++` (1 file, 20 insertions). `fuzz/Cargo.lock` and `decisions/INDEX.md` unchanged.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null. The agent cannot read its own usage; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 50
- **Source of the number:** none available (harness report to be recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - `rustfmt` for `fuzz/shared/*.rs` is checked by `just lint` but not by `cargo fmt`, so the red commit holds `audit_invariants.rs` unformatted; the green commit carries the formatting. Both commits are pushed.
  - One optional extra fixture (`jpeg-split-other-en-between`); the count is 21, not 20.
  - The first `just oracle-record` ran without `RUSTUP_TOOLCHAIN=1.90.0` set (a shell chaining slip); it only runs ExifTool and writes the record, which the later runs under 1.90.0 compared equal.
- **Follow-up work identified:** the `audit` fuzz seeds (already routed to a follow-up spec).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking. That `just lint` formats `fuzz/shared` separately from `cargo fmt` cost one extra pass.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Whether a continuation shorter than 8 bytes ends the run. I read it as "no header", so it does.

3. **If you did this task again, what would you do differently?**
   — Run `just lint` before the red commit, so the fuzz harness is formatted there.
