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
  id: HANDOFF-111
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-03
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-044

project:
  id: PROJ-001
  stage: STAGE-016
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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result
  tokens_total: null               # not exposed to the executing agent; the orchestrator records the harness figure
  estimated_usd: null
  duration_minutes: 45
  branch: feat/spec-044-strip-offset-map
  pr: https://github.com/jysf/diamond-exif/pull/84
  completed_at: 2026-12-03
  notes: "tokens_total is null because the executing agent has no token counter; the orchestrator records the harness-reported figure for this run."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-111: Strip offset map and the output_offset contract (#3, #5), build

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-044 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in one part: AC1 to AC7, ending with every gate green and the PR opened.

The design is done and measured. The spec is the source of truth. If a measurement in it does not reproduce (the release or debug times, the `output_offset` table), stop and report; do not change the design to fit. No decision record is needed: this makes the documented `output_offset` contract true and changes no format rule (DEC-013 parts 1 and 7 unchanged).

## Context the Receiving Agent Needs

### Read first, in this order

1. `AGENTS.md` §11, §12, §13, §15 ("During build" and "During ship", for the CHANGELOG rule).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-044-strip-offset-map-and-the-output-offset-contract-3-5-validate.md`**: Design measurements, Design, Inputs, Outputs, AC1 to AC7, Failing Tests, Non-Goals, Notes for the Implementer.
4. `decisions/DEC-013-*.md` parts 1 and 7.
5. The code named under the spec's Inputs: `src/write/plan.rs`, `src/write/mod.rs` (`finish`), `src/write/webp.rs` (`plan`, `flags_after`, `overlap`), `src/write/png.rs` (about line 450, the `HashSet` pattern), `src/write/verify.rs` (the `verify_png` and `verify_webp` signatures), and `src/write/exif_tests.rs:1657` (the wall-clock test pattern).
6. The probe crate `/private/tmp/claude-501/spec044-design/probe/` (`src/f3.rs`, `src/f5.rs`). Copy it into your own scratch directory and point its path dependency at your checkout. Do not edit the original.

### Order of work

1. **Red commit.** It holds:
   - the AC1 and AC2 unit tests in `plan.rs`; AC2's `apply_mapped` test comes later, in green;
   - `tests/strip_scaling.rs`;
   - `tests/strip_digests.rs`, with `tests/golden/strip-digests.txt` blessed from the **unchanged** writer (`DIAMOND_EXIF_BLESS_STRIP_DIGESTS=1`).

   Show red: AC1's three patch cases fail; the three scaling tests exceed 4 s (run them in the background, about 60 s). Show AC2's guard and AC4 green at red.
2. **Release "before" figures.** Build and run the copied probe at the red commit (`f3 tiff`, `f3 webp`, `f3 webpxmp`, `f3 png`, `f3 jpegxmp`, plus `f5`), and keep the output.
3. **Green commit(s).** `OffsetMap` and `apply_mapped`; `finish`; `output_offset`; the WebP target set; the `apply_mapped` test; the CHANGELOG entries.
4. **Release "after" figures.** Run the same probe at green and fill the AC3 table (4N/N per shape; PNG and JPEG against "before").
5. Gates, push, PR.

### Constraints

- `test-before-implementation`: red commit first, as above.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty.
- `#![forbid(unsafe_code)]`; the five-lint deny set in `src/` (checked arithmetic, no indexing, no panics).
- Never re-bless the digest file after the red commit. A changed digest is a finding to report.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. CI's clippy runs on latest stable: run clippy on both.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 for the oracle tests: run it, never read it, **never pass `-m`**.
- Scratch work (the probe copy) goes under `/private/tmp/claude-501/spec044-build/`, with its own `CARGO_TARGET_DIR`.

### Housekeeping

- Commit on `feat/spec-044-strip-offset-map` (it holds the design commit), push, and open the PR against `main`. Its description names HANDOFF-111, SPEC-044, STAGE-016, PROJ-001 and DEC-013, and ends with "🤖 Generated with [Claude Code](https://claude.com/claude-code)". Commit messages end with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>". Never merge the PR.
- `fuzz/Cargo.lock` is committed and read `--locked`. Leave it unmodified by your runs. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background, and wait for it to finish before you report. Leave no background processes.

## Expected Deliverables

Write all of this into this file's `## Handback`, not only into your final message:
- **SHAs:** the red and green commits.
- **Red evidence:**
  - AC1, per case;
  - the three scaling times;
  - AC2 guard and AC4 green at red.
- **The AC3 release table,** before and after:
  - for each of the five probe shapes, n = 16,000 and 64,000;
  - 4N/N;
  - the debug times of the three scaling tests at green.
- **The `f5` output after:** every patch-error plan now gives `None`.
- **AC4:** the digest file's 20 lines are unchanged since the red commit (`git diff <red> HEAD -- tests/golden/strip-digests.txt` is empty).
- **AC5:** the call sites in `finish` and in `webp::plan`.
- **The CHANGELOG text.**
- **Gate results,** including the four 60 s fuzz smokes.
- **Any deviation.**

## Out of Scope

- Everything under the spec's Non-Goals.
- STAGE-016's other specs (SPEC-045 to SPEC-047).


## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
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

- **Branch / PR:** `feat/spec-044-strip-offset-map`, https://github.com/jysf/diamond-exif/pull/84
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** yes (AC1 to AC7)
- **SHAs:** red `c01fd22c15511eef92486757f8d02323d87cd6fe`; green `264dfc192dbad1af7341628191ced20c718cb864`.

**Red evidence (at `c01fd22`, writer unchanged)**

- AC1 (`output_offset_is_none_for_every_plan_validate_rejects`) fails with 35 wrong answers: `OutsideInput (patch)` 13 (`Some(o)` for o in 0..=12), `PatchInsideRemoval` 9 (for example `Some(2)` at 6), `PatchesOverlap` 13. `InvertedRange` and `OutsideInput (removal)` already answered `None`.
- AC3 scaling (debug, 64,000 records, bound 4 s): TIFF 27.3 s, WebP `LIST` 10.2 s, WebP `XMP ` 20.1 s (all three fail on time only; the length and count asserts passed).
- AC2 guard `output_offset_agrees_with_the_naive_definition` and the two AC4 tests are green at red.
- Release "before" figures from the copied probe at the red commit match the design measurements (table below).

**AC3 release table (n = 64,000 and 16,000; probe, release, one `strip` call per row)**

| Shape | before 16k | before 64k | 4N/N before | after 16k | after 64k | 4N/N after |
|---|---|---|---|---|---|---|
| TIFF out-of-line Artist (AllPii) | 141.1 ms | 2,152.2 ms | 15.3 | 7.41 ms | 24.94 ms | 3.4 |
| WebP `LIST` (Gps) | 49.5 ms | 766.9 ms | 15.5 | 2.20 ms | 9.83 ms | 4.5 |
| WebP `XMP ` (All) | 86.0 ms | 1,289.7 ms | 15.0 | 1.62 ms | 7.61 ms | 4.7 |
| PNG `tEXt` (AllPii) | 3.69 ms | 15.36 ms | 4.2 | 3.37 ms | 14.76 ms | 4.4 |
| TIFF inline Artist (AllPii) | 4.10 ms | 19.29 ms | 4.7 | 5.45 ms | 19.47 ms | 3.6 |
| JPEG XMP (All), 2,000 / 4,000 | 0.76 / 2.44 ms | | | 0.79 / 2.37 ms | | |

PNG and JPEG are within 1.2x (or 2 ms) of before. The TIFF inline row at 16k is 4.10 vs 5.45 ms (inside the 2 ms band under 10 ms; run-to-run noise, the code path is not touched). Debug times of the scaling tests at green (whole test including building the input): TIFF 0.39 s, WebP `LIST` 0.13 s, WebP `XMP ` 0.12 s (bound 4 s).

**`f5` after** (every patch-error plan now `None`; the inverted removal was already):

```
validate(10)       = Err(OutsideInput { start: 100, len: 10 })
output_offset(10,0)= None
output_offset(10,5)= None
overlap: validate=Err(PatchesOverlap { offset: 1 }) output_offset(4,3)=None
patch-in-removal: validate=Err(PatchInsideRemoval { offset: 3 }) output_offset(8,7)=None
inverted removal: validate=Err(InvertedRange { start: 5, end: 2 }) output_offset(8,1)=None
```

Cost of the public method called in a loop (the f5 tail, 64,000 calls on a plan of 64,000 patches): 1,062 ms before, 10,372 ms after. This is the documented cost of validating the whole plan on every public call (spec Design 3: one call O(E log E); a batch API is a non-goal). `strip` no longer calls it.

**AC4:** `git diff c01fd22 HEAD -- tests/golden/strip-digests.txt` is empty; the 20 digests and Ok/Err counts are unchanged at green (seed counts 1,101, 203, 436, 594 reproduce). The red-proof test names `rewrite_png under AllPii` for a changed digest.

**AC5:** `finish` (`src/write/mod.rs`) calls `planned.plan.apply_mapped(data)` once, maps every patch and scrub through `map.map(offset)`, and passes `map.removals()` to `verify_png` and `verify_webp`; it calls none of `output_offset`, `merged_removals` or `validate`. `webp::plan` builds one `HashSet<(usize, usize)>` (`target_ranges`) after the sort and passes it to `overlap(&meta, &target_ranges, ..)` and `flags_after(&meta, &target_ranges)`, which use `contains`. `EditPlan::apply` is now `checked` plus a private `apply_checked`, shared with `apply_mapped`.

**CHANGELOG text** (`[Unreleased]`):

- Fixed: "`EditPlan::output_offset` now returns `None` for every plan `EditPlan::validate` rejects (SPEC-044, review finding #5). Its documentation promised that, but it checked only the removals: a patch outside the input, two overlapping patches, or a patch inside a removal gave `Some` (for example `Some(0)` for a patch at offset 100 of a 10-byte input). No strip output was ever wrong, because the writer validates before it maps; the defect was in the public method."
- Changed: "Strip bookkeeping is linear in the number of records (SPEC-044, review finding #3). ... In a release build, 64,000 out-of-line TIFF `Artist` entries under `AllPii` take 25 ms (were 2,152 ms; 4 times the entries took 3.4 times as long, was 15.3), 64,000 WebP `LIST` chunks under `Gps` take 9.8 ms (were 767 ms; 4.5 times, was 15.5) and 64,000 WebP `XMP ` chunks under `All` take 7.6 ms (were 1,290 ms; 4.7 times, was 15.0). The output bytes and every removal, patch, entry and scrub record are unchanged for every input (checked on all seeds of the four rewrite corpora under the five presets). One public `output_offset` call now costs O(E log E) in the plan's edits, as it validates the whole plan." (full text in `CHANGELOG.md`)

**Gates (all at green `264dfc1`):** `just lint` (clippy 1.90.0, rustfmt of `fuzz/shared`), `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz` (only the existing "unmatched license allowance" warning, "licenses ok"), `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`, and `cargo +stable clippy --all-targets -- -D warnings` (cargo 1.100.1) all clean. `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, 1,731 passed, 0 failed, 25 ignored (the pre-existing `#[ignore]`d child-process tests such as `tools::tests::env_limit_child`; no oracle skip). Four 60 s fuzz smokes, no crash: `rewrite_tiff` 212,392 runs; `rewrite_webp` 823,608; `rewrite_png` 345,399; `rewrite_jpeg` 142,600. `fuzz/Cargo.lock` unmodified; `decisions/INDEX.md` not committed.

### Cost self-report

- **Tokens (total):** null. The executing agent has no token counter; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 45 (mostly the oracle test run and four 60 s smokes)
- **Source of the number:** none available to the executing agent

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - AC2's enumeration is a union, not a full product: removal sets of up to three ranges (every start, lengths 1 to 3) alone and with one patch, plus patch pairs with up to one removal; valid plans only (about 220,000 plans, asserted above 100,000). The full product of three removals and two patches over every length is billions of checks in a debug test. The naive answer is computed per byte, so overlapping and adjacent removals are exercised.
  - The AC1 test collects every wrong answer before failing (so the red run names all cases) rather than failing at the first.
  - `strip_scaling.rs` and the digest test live in `tests/` with `unwrap` (test crates are outside the `src/` lint set); no allow attributes were added in `src/`.
- **Follow-up work identified:** a batch offset-mapping API for external callers (non-goal here): the public `output_offset` in a loop is now about 10x slower than before (see f5 above), though no in-crate caller does that.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking. "Up to three removals and two patches, every start and length" is not tractable as a full product in a debug test; I chose a union and said so.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The cost of the public `output_offset` after the fix (about 10x slower per call in a loop) is a consequence of "validate fully on every call"; the spec accepts it, but a note beside the CHANGELOG entry would help readers.

3. **If you did this task again, what would you do differently?**
   — Nothing material. Having the design probe and exact counts in the spec made the red/green evidence quick.
