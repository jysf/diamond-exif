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
  id: HANDOFF-150
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  status: completed                 # completed | blocked | rejected
  agent: claude-opus-5-5                  # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list                # verify handoffs: approved | punch-list | rejected
  basis: agent-result                  # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 176231             # REAL combined count — recorded by the orchestrator from the harness
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 18
  branch: chore/spec-059-c2pa-detection
  pr: 104
  completed_at: 2026-12-08           # YYYY-MM-DD
  notes: "tokens_total left null by the verifier: the orchestrator records the harness figure. Verdict PUNCH LIST at 7462c9c: P1 to P5 closed, all gates green; 2 S items (two run-termination mutants survive; two measured split differences from ExifTool unrecorded). tokens_total 176,231 and duration_minutes 18 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 65 tool uses, duration_ms 1,040,198, 17.3 minutes rounded up; the agent had written 60)."                  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-08
---

# HANDOFF-150: C2PA detection (SPEC-059) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-059 to an independent `claude-opus-5-5` (verifier) for round 2 of verify. You did not build this, and you are not the round-1 verifier. Review cold, and check every claim against git and disk yourself.

- **PR:** #104, branch `chore/spec-059-c2pa-detection`.
- **Round 1:** HANDOFF-148 verified at `b3ecb3c` → ⚠ PUNCH LIST, 5 S items.
- **Then:**
  - jysf chose (2026-12-08) that the code follows a reworded DEC-006 rule 2, which defines the split-store run, and that the `audit` fuzz seeds go to a follow-up spec. Commit `0d756d0`.
  - Fix round HANDOFF-149: red `c7822fb`, green `6708a18`, handback `3e18a07`.

You make no code changes. Return exactly one verdict.

## Context the Receiving Agent Needs

1. `AGENTS.md` §12 and §15 (during verify; oracle-must-be-shown-red), and `guidance/toolchain-brief.md`.
2. The spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-059-*labe.md`: its fixture table, now 21 rows, and AC1 to AC9.
3. `decisions/DEC-006-*.md`, last amendment: rules 1 to 4 as reworded.
4. HANDOFF-148's Handback (round-1 evidence and punch list) and HANDOFF-149's Handback (the fix claims).

### What to check

1. **Each punch item is closed:**
   - **P1:** `c2pa_regions` in `src/audit/mod.rs` is rule 2 exactly. That covers the run, each way a run ends, other `En` values not ending it, the reassembly, rule 1 on the reassembled box, and only the run named `c2pa`.
   - **P2:** M9 and M10 are killed.
   - **P3:** the six split fixtures and their relations; the record changed only by additions.
   - **P4:** the two comments.
   - **P5:** J5 and its three red-proofs.
2. **Measure the rule yourself.** Build at least three split shapes the fixtures do not hold, compare ExifTool 13.55 with `exif-audit`, and say whether each matches rule 2's prediction and ExifTool. Suggestions:
   - a three-part run with a duplicate in the middle;
   - a run interrupted by a new `Z` = 1 of the same `En` that is itself a C2PA store;
   - `Z` = 1 alone, holding a complete box, followed by a stray `Z` = 2.
3. **Harness model.** `model_c2pa_regions` in `fuzz/shared/audit_invariants.rs` must be an independent restatement, not a copy of `c2pa_regions`. Plant one fault in each and show the other catches it, through `the_audit_fuzz_harness_agrees_on_every_fixture` or a 60 s `audit` smoke.
4. **Bounds.** Is the run logic bounded in time and memory over 4096 segments? Is it panic-free? Run a scratch stress test.
5. **Nothing else changes.** Repeat round 1's comparison at the tip against `origin/main`, over the fuzz seeds and the 21 fixtures: `exif-audit --json`, and `strip` under the 5 presets. The only difference allowed is the region name.
6. **Mutants.** Re-form M1 to M10 in a scratch clone. Add one of your own on run termination.
7. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`;
   - `just oracle-record` in a scratch clone, which must change nothing;
   - `gh pr checks 104`.

   `fuzz/Cargo.lock` is unchanged, and no audit seed was added.
8. **Docs.** DEC-006 rules 2 and 4, the CHANGELOG, the README, and the doc comments match the code.

### Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: run it, never read its source, never pass `-m`.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- Scratch work goes under `/private/tmp/claude-501/spec059-verify2/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`.

## Out of Scope

Fixes; the seeds follow-up; manifest parsing, HEIC and `XLBox`; DEC wording, which you may propose in the handback.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `verdict`;
   - `basis: agent-result`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch, with the message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence for each check.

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

- **Branch / PR:** `chore/spec-059-c2pa-detection`, https://github.com/jysf/diamond-exif/pull/104. Verified at `7462c9c` (merge base with origin/main `7b10c2e`). Round-1 tip `b3ecb3c`; fix round red `c7822fb`, green `6708a18`, handback `3e18a07`.
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** P1 to P5 are closed and every gate is green. Two new S items remain: two run-termination mutants survive (check 6), and two measured split shapes differ from ExifTool with no record (check 2).
- **For `verify`:** ⚠ **PUNCH LIST** (2 items, both S, at the end). Neither changes behaviour outside the region name: category, severity, preview and strip are byte-for-byte unchanged (check 5).

Scratch work: clean clones at `/private/tmp/claude-501/spec059-verify2/tip` (`7462c9c`), `.../main` (`7b10c2e`) and `.../rec` (`7462c9c`, for the record, mutation and fuzz runs), each with its own `CARGO_TARGET_DIR`. Toolchain 1.90.0; clippy on stable 0.1.100; ExifTool 13.55 run only, never with `-m`. Generators: `/private/tmp/claude-501/spec059-verify2/scripts/gen.py`, `stress.py`, `mutants.sh`.

#### Check 1: the punch items are closed

- **P1 (closed).** `c2pa_regions` (`src/audit/mod.rs:582-635`) is rule 2 as reworded:
  - A run starts only at a `Region::Jumbf` with `z: 1`.
  - Other `En` values are skipped with `continue` (`:609`).
  - The run ends with `break` on each of the four ways rule 2 lists:
    - a continuation shorter than 8 bytes (`split_at_checked` fails);
    - `z != next_z`, which covers a gap, a duplicate and a new `Z` = 1;
    - a header that is not the `Z` = 1 segment's first 8 bytes (`:617`).
  - The box is reassembled as the `Z` = 1 data followed by each `body` (the data after the 8 repeated bytes). Only a 32-byte prefix is held, and `total` sums the lengths. `c2pa::is_store` applies rule 1 to it.
  - Only the members of `run` are set to `true` in `named`.
  - Runs cannot overlap, because any `Z` = 1 ends a run.
  - Red commit `c7822fb` checked: `cargo test --lib audit::c2pa` reports 19 passed and 5 failed (the five tests the handback names).
- **P2 (closed).** M9 and M10 are killed (check 6).
- **P3 (closed).**
  - The six split rows are in `FIXTURES` (`tests/support/c2pa_shapes.rs`) and the spec table (rows 196-201), with the relations shown in HANDOFF-149: gap agree, two-first-parts agree, out-of-order **difference**, no-header agree, duplicate-z agree, other-en-between agree.
  - `git diff b3ecb3c HEAD -- tests/oracle-fixtures/` shows `records.txt | 20 +++`, with 0 lines removed.
  - Against `7b10c2e`, the only fixture change is the new `exiftool-c2pa/records.txt` (+68).
  - `c2pa_oracle_live` and `committed_records_match_live` pass with the oracle required.
- **P4 (closed).**
  - The "not measured" comments are gone.
  - The `c2pa_regions` doc (`mod.rs:575-577`) and the test doc above `a_continuation_before_its_first_part_is_jumbf` cite DEC-006 rule 4 and fixture `jpeg-split-out-of-order`.
- **P5 (closed).**
  - J5 (`c2pa_shapes.rs:596-612`): any `CONTAINER_WARNINGS` entry fails the judge, and a row of class `none` needs a `JUMBF_WARNINGS` entry.
  - I disabled both J5 blocks in the `rec` clone (`if false && ...`). All three tests then fail with `the judge accepted the edited section: ()`: `red_j5_a_container_warning_instead_of_the_jumbf_one`, `red_j5_no_warning_on_a_row_of_class_none` and `red_j5_a_container_warning_on_a_row_that_reads`.
  - Restored, all 11 `red_*` tests pass. `red()` asserts that the control judges `Ok` before the edit.

#### Check 2: the rule measured on shapes the fixtures do not hold

Each file was built by `gen.py` from the bytes of the `jpeg-c2pa` and `jpeg-other` fixtures. Here `a` is the first 20 bytes of the store; `b` and `c` are header + bytes 20..50 and header + bytes 50..; `rest` is header + bytes 20... ExifTool was run as `exiftool -a -G1 -s -u -JUMBF:JUMDType -Warning`. Every run exited 0 with an empty stderr.

| shape | rule 2 predicts | ours (tip) | ExifTool 13.55 (first `JUMDType`; warnings) | vs rule | vs ExifTool |
|---|---|---|---|---|---|
| S1 `Z` 1 a, 2 b, **2 b**, 3 c (duplicate before the box is whole) | run ends at the duplicate, cut short: all `jumbf` | jumbf ×4 | **c2pa**; `Duplicate JUMBF sequence number` | matches | **differs, unrecorded** |
| S1b `Z` 1 a, 2 b, 3 c (control) | c2pa ×3 | c2pa ×3 | c2pa | matches | agree |
| S2 `Z` 1 a, **`Z` 1 whole store**, 2 rest | first cut short; the second run joins `rest` and is a store | jumbf, c2pa, c2pa | c2pa; `Duplicate JUMBF sequence number` | matches | agree (class) |
| S2b `Z` 1 a, `Z` 1 store, 2 b, 3 c | jumbf, c2pa ×3 | jumbf, c2pa, c2pa, c2pa | c2pa; duplicate warning | matches | agree (class) |
| S3 `Z` 1 whole store, stray `Z` 2 (header + 8 bytes) | joined, still a store: c2pa ×2 | c2pa, c2pa | c2pa; `Invalid JUMBF size or missing JUMBF chunk` | matches | agree (class) |
| S3b same, stray `Z` 2 without the header | c2pa, jumbf | c2pa, jumbf | c2pa; same warning | matches | agree (class) |
| S4 `Z` 1 a, **`Z` 0** rest, `Z` 2 rest | `Z` 0 ends the run: jumbf ×3 | jumbf ×3 | none; `Incorrect JUMBF sequence numbering ...`, `Truncated JPEG 2000 box`, `Invalid JUMBF size ...` | matches | agree |
| S5 interleaved `En` 1 and 2 split stores (1/1, 2/1, 1/2, 2/2) | c2pa ×4 | c2pa ×4 | c2pa; duplicate and size warnings | matches | agree |
| S6 `Z` 2 of 5 bytes (shorter than the header) | jumbf ×2 | jumbf ×2 | none; `[minor] Unknown APP11 'JP' segment`, `Invalid JUMBF size ...` | matches | agree |
| S7 json `Z` 1, then a store's `Z` 2 (header differs) | jumbf ×2 | jumbf ×2 | json (other) | matches | agree |
| S8 `Z` 1 a, **3 c, 2 b** (continuations out of order) | run ends at `Z` 3, cut short: jumbf ×3 | jumbf ×3 | **c2pa** (no warning) | matches | **differs, unrecorded** |
| S9 `Z` 1 a, 2 b, 4 c (gap, cut short) | jumbf ×3 | jumbf ×3 | none; `Invalid JUMBF size ...` | matches | agree |
| S10 `Z` 1 a, 2 b, 2 rest (duplicate that would complete it) | jumbf ×3 | jumbf ×3 | none; duplicate and size warnings | matches | agree |

The code is exactly rule 2 on all 13 shapes.

ExifTool 13.55 behaves as if it keeps the first segment of each `Z` (it warns on later duplicates, apparently across `En` too, see S5) and orders the parts by `Z`. Rule 2 instead ends the run at the first same-`En` segment out of order. That gives two differences not listed in DEC-006 rule 4: S1 and S8. Rule 4 records only "a continuation that comes before its `Z` = 1 segment". Both differences are naming only, because category, preview and strip are the same for `c2pa` and `jumbf`.

#### Check 3: the harness model

- **Independence.** `model_c2pa_regions` (`fuzz/shared/audit_invariants.rs:558-615`) has the same loop shape as the library, as rule 2 dictates. It is not a copy:
  - it builds the whole joined box with `to_vec()`/`extend_from_slice` and indexes the bytes directly;
  - it tests the header with `first.len() < 8 || data.len() < 8 || data[..8] != first[..8]`;
  - it judges with its own `model_is_c2pa`, which has fixed offsets, a literal UUID and no 32-byte prefix logic.
  `model_is_c2pa` is equivalent to rule 1. Its `len >= 32` and `inner >= 24`/`inner <= outer - 8` imply the library's checks.
- **Planted faults.** Each was planted alone in the `tip` clone and run with `cargo test --test c2pa_oracle the_audit_fuzz_harness`, then restored with `git checkout`. The control passes.

| plant | where | result |
|---|---|---|
| L1: another `En` ends the run (`continue` → `break`) | library `mod.rs:609` | FAILED: `items[0]: got ... kind: "Jumbf" ..., want ... kind: "C2pa"` (fixture `jpeg-split-other-en-between`) |
| F1: same fault | model | FAILED: `got ... "C2pa" ..., want ... "Jumbf"` |
| L2: a gap continues (`z != next_z` → `z < next_z`) | library `mod.rs:617` | FAILED: `got ... "C2pa", want ... "Jumbf"` (fixture `jpeg-split-gap`) |
| F2: same fault | model | FAILED: `got ... "Jumbf", want ... "C2pa"` |

- **Fuzz smoke.** `just fuzz-smoke audit` (`rec` clone) printed `Done 99006 runs in 61 second(s)` with exit 0 and no crash. `git status` was clean after.

#### Check 4: bounds

- **Code.** There is no indexing, no `unwrap` and no unchecked arithmetic (`saturating_add`, `get_mut`, `split_at_checked`), and clippy's deny set is clean. Per `Z` = 1 start the code holds at most a 32-byte prefix and a `Vec<usize>` of run members (≤ n), plus one `Vec<bool>` of n. Time is O(n²) in regions, and n is capped by `MAX_JPEG_SEGMENTS` = 4096 (`src/jpeg/mod.rs:55`).
- **Stress files** (`stress.py`). Each was run through the release `exif-audit --json` with `/usr/bin/time -l`, at the tip and at main:

| file | tip: wall / max RSS | main: max RSS | result |
|---|---|---|---|
| A: 4096 × `Z` = 1, same `En` | 0.00 s / 5.9 MB | 5.9 MB | jumbf ×4096 |
| B: 2048 starts of distinct `En`, then 2048 of another `En` (each run scans to the end, about 4.2 M steps) | 0.00 s / 5.1 MB | 5.1 MB | jumbf ×4096 |
| C: one run of 4096 in-order continuations | 0.00 s / 5.3 MB | 5.2 MB | c2pa ×4096 |
| D: 512 continuations of 60 KB (30 MB file) | 0.00 s / 33.2 MB | 33.2 MB | jumbf ×512, health clean |
| E: 4096 whole stores, distinct `En` | 0.00 s / 5.3 MB | 5.3 MB | c2pa ×4096 |
| F: 6000 continuations (over the cap) | 0.00 s / 5.4 MB | 5.4 MB | c2pa ×4096, one JPEG issue (the cap) |

  All exited 0 with no panic. Memory equals main's, so nothing grows with the box: D's RSS is the 30 MB input itself.

#### Check 5: nothing else changes

- **Inputs.** 4,220 files: the 4,186 `fuzz/seeds/**` files (identical between the clones, `shasum` compare), the 21 fixtures (dumped by a scratch test, not committed) and my 13 shapes.
- **`exif-audit --json --inventory --policy all-pii`** at the tip (`7462c9c`) and at main (`7b10c2e`), one run per file:
  - 15 files differ, all fixtures or shapes, with no seed among them;
  - the outputs are identical, exit codes included, once `"c2pa"` is replaced by `"jumbf"`.
- **Directory runs** over `fuzz/seeds`, the fixtures and the shapes, under all 6 `--policy` values × 3 formats (18 runs): identical once the name is replaced; exit 3 in both trees.
- **`exif_core::strip`** under the 5 presets on every one of the 4,220 files, via a scratch example that prints an FNV-64 of the output and `removals()` (21,100 results, 1,987 `Ok`): `strip-tip.txt` and `strip-main.txt` are byte-identical.

#### Check 6: mutants

Each mutant was applied with `perl` in the `tip` clone. I then ran `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast --lib --test c2pa_oracle --test webp_carriers --test strip_webp` and restored the tree with `git checkout` (status clean after each). The spec defines M1-M7, and round 1 added M9 and M10. No M8 is defined anywhere for SPEC-059, so "M1 to M10" is read as those nine.

| mutant | result: first failure (others) |
|---|---|
| M1 label `c2pa`, not UUID (`PREFIX_LEN` 64) | killed: `a_short_description_box_is_not_a_store`: `assertion failed: is_c2pa_store(&b)` (+ `the_type_decides_not_the_label`, `a_label_alone_is_not_a_store`, `c2pa_oracle_live`, `c2pa_records_replay`, harness; 11 in all) |
| M2 first 4 UUID bytes | killed: `a_uuid_differing_anywhere_is_not_a_store`: `byte 4 differs` (only that test, as in round 1) |
| M3 every child (`PREFIX_LEN` 4096) | killed: `the_description_box_must_be_the_first_child`: `assertion failed: !is_c2pa_store(&b)` (+ live, replay, harness) |
| M4 nested superboxes | killed: `a_store_inside_another_superbox_is_not_detected`: `assertion failed: !is_c2pa_store(&b)` (+ live, replay, harness) |
| M5 name only the `Z` = 1 segment | killed: `a_split_store_is_judged_on_the_data_without_the_repeated_headers`: `left: [C2pa, Jumbf] right: [C2pa, C2pa]` (+ 8 unit tests, live, replay, harness) |
| M6 any `En` continues the run | killed: `a_split_store_needs_every_part_to_repeat_the_header`: `left: [C2pa, C2pa] right: [Jumbf, Jumbf]` (+ `a_segment_of_another_en_does_not_end_the_run`, live, replay, harness) |
| M7 accept `LBox` 0 | killed: `the_outer_length_must_be_a_real_length`: `LBox 0` (+ live, replay, harness) |
| M9 drop the header-repeat check | killed: `a_split_store_needs_every_part_to_repeat_the_header`: `left: [C2pa, C2pa] right: [Jumbf, Jumbf]` (+ `a_segment_without_the_header_ends_the_run`) |
| M10 `total` counts the repeated header | killed: `a_split_store_is_judged_on_the_data_without_the_repeated_headers`: `1 beyond`, `left: [C2pa, C2pa] right: [Jumbf, Jumbf]` |
| own O1: a new `Z` = 1 of the same `En` is skipped, not an end | killed: `a_new_z_1_of_the_same_en_ends_the_run`: `left: [C2pa, Jumbf, C2pa] right: [Jumbf, Jumbf, Jumbf]` (+ live, replay, harness) |
| own O2: a duplicate `Z` is skipped, not an end | killed: `a_duplicate_z_ends_the_run`: `left: [C2pa, C2pa, Jumbf, C2pa] right: [Jumbf ×4]` (unit test only) |
| **own O3: a segment without the header is skipped, not an end** (`mod.rs:617`: `if z != next_z { break; } if header != Some(repeated) { continue; }`) | **survives** (exit 0) |
| **own O4: a gap is skipped, not an end** (`if z > next_z { continue; }` before `:614`) | **survives** (exit 0) |

O3 and O4 survive for the same reason. Every test of those two endings has no in-order same-`En` segment after the breaking one, so "end" and "skip" give the same names.

#### Check 7: gates at `7462c9c` (`tip` clone; tree identical to the worktree HEAD)

- `just lint` exit 0; `just lint-fuzz` exit 0, with `git status` clean after; `cargo fmt --check` exit 0; `cargo +stable clippy --all-targets -- -D warnings` exit 0 (clippy 0.1.100).
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, 54 suites, **1,990 passed, 0 failed, 28 ignored, 0 `SKIP` lines**. This matches HANDOFF-149's 1,990.
- `just validate`: exit 0 (`60 artifact(s) ... valid`).
- `just oracle-record` in the `rec` clone: exit 0, ending `wrote the c2pa record`. `git status --short` is empty after it, so no record changes.
- `gh pr checks 104`: 28 of 28 pass, head `7462c9c`, `OPEN MERGEABLE`.
- `git diff 7b10c2e HEAD -- fuzz/Cargo.lock fuzz/seeds decisions/INDEX.md` is empty: the lock is unchanged and no audit seed was added.

#### Check 8: docs

- DEC-006 rule 2 (`decisions/DEC-006-...md:98-100`) matches `c2pa_regions` clause for clause: run, the four ends, other `En`, reassembly, rule 1, only the run is named.
- Rule 4 matches the code for what it lists. It does not list the S1 and S8 differences (punch item 2).
- The CHANGELOG entry and the README line match the code. The CHANGELOG's "three recorded differences" is correct: not-first, nested, out-of-order. Two wording nits, not punch items:
  - the CHANGELOG sentence has a comma splice ("... a WebP `C2PA` chunk, a split store is ...");
  - `RegionKind::C2pa`'s doc says a split store "is `C2pa` in every segment", which means every segment of its run.
- `Region::Jumbf`'s doc (`jpeg/metadata.rs:181-183`) and the `is_c2pa_store`/`c2pa` module docs are accurate.
- The spec table still says "not measured" for `jpeg-split-other`, `png-other` and `webp-other`. All three are now measured live (`records.txt` has their sections). This is a nit for the orchestrator.

#### Punch list

1. **S. Kill O3 and O4, the two run endings no test separates from skipping.**
   - In `src/audit/c2pa.rs:526` (`a_gap_in_z_ends_the_run`), add `jpeg(&[app11(1, 1, &a), app11(1, 3, &c), app11(1, 2, &rest)])` and expect `[Jumbf, Jumbf, Jumbf]`, where `rest` is header + `whole[20..]`.
   - In `:562` (`a_segment_without_the_header_ends_the_run`), add `jpeg(&[app11(1, 1, &a), app11(1, 2, &whole[20..]), app11(1, 2, &rest)])` and expect `[Jumbf, Jumbf, Jumbf]`.
   - Today, skipping instead of ending at `src/audit/mod.rs:614-619` passes every test.
2. **S. Record the two measured split differences.** S1 is a duplicate `Z` before the box is whole, then the rest in order (`Z` 1, 2, 2, 3). S8 is continuations out of order (`Z` 1, 3, 2). ExifTool 13.55 reads both as C2PA, and we name every segment `jumbf`.
   - Add them to DEC-006 rule 4 (`decisions/DEC-006-...md:112`, next to the out-of-order bullet) and to the `c2pa_regions` doc (`src/audit/mod.rs:575-577`).
   - Better, add them as `Difference` rows in `FIXTURES` and the spec table (for example `jpeg-split-duplicate-before-whole`, `jpeg-split-z-1-3-2`), then run `just oracle-record`, which should add only lines. The S8 row would then also kill O4 through `c2pa_records_replay`.
   - Whether rule 2 should instead follow ExifTool (keep the first of each `Z` and order by `Z`) is jysf's call, since the DEC is still proposed. As written, the code is the rule.

Evidence only, not punch items: M2 and O2 are each killed by one unit test, with no oracle fixture behind them. M9 is killed only by unit tests: the `jpeg-split-no-header` fixture is cut short with or without the header check.

### Cost self-report

- **Tokens (total):** null. The verifier cannot read its own usage; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 60
- **Source of the number:** harness report (to be recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - None by the verifier. "M1 to M10" was read as M1-M7, M9 and M10, because no M8 is defined for SPEC-059.
  - All scratch work was in `/private/tmp/claude-501/spec059-verify2/`. The worktree was left clean apart from this file.
- **Follow-up work identified:**
  - the two punch items;
  - the `audit` seeds follow-up, already routed;
  - DEC wording for jysf: whether rule 2 should model ExifTool's keep-first-by-`Z` reassembly.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — "M1 to M10" with no M8 defined anywhere. Otherwise nothing.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Whether rule 2 means to model ExifTool's reassembly or to be stricter than it. The rule is stricter, so each stricter clause yields a difference that needs a record. Rule 4 lists one of three.
3. **If you did this task again, what would you do differently?**
   — Write the run-termination mutants as "skip instead of end" from the start. The shapes that separate them are the same ones where ExifTool differs.
