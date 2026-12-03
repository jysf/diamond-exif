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
  id: HANDOFF-112
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 60
  branch: claude/spec-044-verify
  pr: 84
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Verifier subagent; it cannot read its own token count, so tokens_total is left null for the orchestrator to record the harness figure. Verdict PUNCH LIST at 5e3abe8: three L items, all documentation or AC wording (the WebP LIST release 4N/N is 5.25 on the verifier host against a bound of 5; the CHANGELOG ratios and the output_offset slowdown wording). No code defect, no output change, no panic found."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-112: Strip offset map and the output_offset contract (#3, #5), verify

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-044 to an independent `claude-opus-5-5` verifier. One run of `claude-sonnet-5-5` built it from HANDOFF-111 on `feat/spec-044-strip-offset-map` (PR #84):
- red `c01fd22`;
- green `264dfc1`;
- handback commits after those.

You did not write this change. Review it cold. The change: `git diff origin/main origin/feat/spec-044-strip-offset-map`.

**What the builder reported** (verify each; do not take it on trust):
- **AC1:** red with 35 wrong answers across the three patch-error plans; `None` at green.
- **AC3, debug at red:** 27.3 s, 10.2 s and 20.1 s; at green 0.39 s, 0.13 s and 0.12 s.
- **AC3, release, 64k, before → after:**
  - TIFF 2,152 → 25 ms (4N/N 15.3 → 3.4);
  - WebP LIST 767 → 9.8 ms (15.5 → 4.5);
  - WebP XMP 1,290 → 7.6 ms (15.0 → 4.7);
  - PNG and JPEG unchanged.
- **AC4:** the digest file is unchanged since red.
- **Deviation, AC2:** the enumeration is a union, about 220,000 plans, not the full product.
- **Side effect:** 64,000 public `output_offset` calls on a 64,000-patch plan went from 1,062 ms to 10,372 ms, because each call now validates the whole plan.

**Read first:**
- `AGENTS.md` §12 and §15 ("During verify").
- `guidance/toolchain-brief.md`.
- **The spec** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-044-*.md`: Design measurements, Design, AC1 to AC7, Failing Tests, Non-Goals.
- HANDOFF-111, the brief and its handback.
- `decisions/DEC-013-*.md`, parts 1 and 7.

## What to establish (evidence for each, not opinion)

Judge against this list. Mutants and faults outside it are notes unless they show a wrong output, a wrong record or a panic.

1. **AC4, no output change (the load-bearing guard).**
   - Confirm the golden file was blessed from the unchanged writer: at `c01fd22`, `src/` equals `origin/main`'s.
   - Confirm it is unchanged at the tip.
   - Re-run the digest test at the tip.
   - Show that the digest catches a change. Mutate the writer in a scratch copy so that one record offset is off by one only for PNG (for example in `finish`'s PNG arm), and confirm the digest test goes red.
2. **`OffsetMap` correctness.**
   - Read `OffsetMap::map`, its prefix sum and the boundary cases:
     - an offset equal to a removal's start, or to its end;
     - an offset equal to `input_len`;
     - adjacent removals (merged);
     - no removals at all.
   - Mutate it in scratch copies (an off-by-one in the `partition_point` predicate, `<` for `<=` at the removal start) and confirm AC2's tests go red.
   - Judge whether the AC2 union enumeration covers the cases a full product would. Name any shape it misses that the map could get wrong.
3. **AC1, the contract.**
   - At red: the test fails for the three patch cases.
   - At green: `output_offset` returns `None` for every plan `validate` rejects.
   - Valid plans give the same answers as before. AC2's guard passed at red, so compare at red and at green.
4. **AC3, linearity.**
   - Reproduce the release before and after with a copy of the probe (`/private/tmp/claude-501/spec044-design/probe/`, or the builder's under `/private/tmp/claude-501/spec044-build/`) in your own scratch directory: 4N/N at most 5 for the three shapes, PNG and JPEG no slower.
   - Run the three debug scaling tests at red, where they fail on time, and at green.
   - Judge whether the 4 s bound is robust on a slower CI runner (green's margin is roughly ten times).
5. **AC5, one validation.**
   - `finish` calls `apply_mapped` once and none of `output_offset`, `merged_removals` or `validate`. The PNG and WebP verify get `map.removals()`.
   - `webp::plan` builds one target-range set, and `overlap` and `flags_after` look ranges up in it.
   - `apply` and `apply_mapped` share one implementation.
   - Confirm nothing else in `src/write/` still calls `output_offset` per record. Grep the planners.
6. **The `output_offset` side effect.**
   - Measure it yourself.
   - Judge whether it is acceptable under the spec: Design item 3 accepts O(E log E) per call and makes a batch API a non-goal.
   - Judge whether the CHANGELOG states it clearly enough for a public caller who maps many offsets.
7. **Lints and safety.**
   - `#![forbid(unsafe_code)]` holds, and there are no new dependencies.
   - In the changed `src/` code: no indexing, no unchecked arithmetic, no `unwrap` or `expect`, no new `allow`.
   - No new public item. Check the rustdoc output or the diff for `pub ` beyond `pub(crate)`.
8. **AC6, the CHANGELOG.** Check every number and claim against your measurements and the code.
9. **Red commit.** Judge whether `c01fd22` meets `test-before-implementation`.
10. **Gates on 1.90.0, and clippy on latest stable too:**
    - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (no skips);
    - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
    - a 60 s `just fuzz-smoke` of `rewrite_tiff` and `rewrite_webp`.

    Report PR #84's CI state at the tip.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, **never pass `-m`**.
- Scratch copies and clones with their own `CARGO_TARGET_DIR`s, under `/private/tmp/claude-501/spec044-verify/`.

## Housekeeping

- Work on your own branch, `claude/spec-044-verify`, from the PR tip. Commit only the handback (this file and anything `just handback-sync` needs), push it, and say so. Do not push to the feature branch. Return the worktree to `feat/spec-044-strip-offset-map` with `git status` clean.
- Leave `fuzz/Cargo.lock` unmodified. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it. Leave no background processes.

## Expected Deliverables

Exactly ONE verdict, written into `## Handback` with evidence per item above:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Leave `tokens_total` null with a note that the orchestrator records the harness figure.

## Out of Scope

- Changing the build (you report; you do not fix).
- SPEC-045 to SPEC-047; a public batch offset API.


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

- **Branch / PR:** verdict on `claude/spec-044-verify` (this file only); reviewed PR https://github.com/jysf/diamond-exif/pull/84 at `5e3abe8`.
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** AC1, AC2, AC4, AC5, AC7 yes. AC3: the debug bound and the TIFF and WebP `XMP ` release ratios yes; the WebP `LIST` release ratio is 5.25 on this host against "at most 5" (item P1). AC6: present, but two of its claims need wording (P2, P3).
- **For `verify`:** ⚠ PUNCH LIST at `5e3abe8`. Three items, all L, all documentation or AC wording. No code change is asked for: no wrong output, no wrong record, no panic was found. The code is correct as far as everything below can show.

Scratch: `/private/tmp/claude-501/spec044-verify/` (`git archive` copies `red` = `c01fd22`, `tip` = `5e3abe8`, `main` = `origin/main`; mutant copy `mut`; probes `probe-before` → red, `probe-after` → tip; own `CARGO_TARGET_DIR`s). Rust 1.90.0 unless stated.

**1. AC4, no output change.**
- `git diff origin/main c01fd22 -- src/` touches only `src/write/plan.rs`, and only inside `mod tests` (127 added lines after line 532). The writer at red is `origin/main`'s.
- Re-blessed independently at red (`DIAMOND_EXIF_BLESS_STRIP_DIGESTS=1` in the scratch red copy): byte-identical to the committed `tests/golden/strip-digests.txt`.
- `git diff c01fd22 5e3abe8 -- tests/golden/` is empty. Both digest tests pass at the tip.
- Teeth: in a scratch copy, `finish`'s patch-record offset was shifted by one for PNG only (`at(offset)?.saturating_add(usize::from(matches!(format, Format::Png)))`). Verify does not see this change, so the Ok/Err counts stay the same. The test goes red with `rewrite_png under Gps: golden ... 18e18ee4d86cc8a1 ok=391 err=45, actual ... 72eff62a7359542d ok=391 err=45`. The digest catches a change to the records alone.

**2. `OffsetMap` correctness.**
- Reading: `partition_point(|r| r.end <= offset)` finds the first removal that ends after `offset`. `start <= offset` returns `None` inside it, including at its start. At its end, `end <= offset` skips it, and `removed_before[i]` counts it. `offset == input_len` is allowed and maps to `len - removed`. Adjacent removals are merged by `merge_ranges` before the map is built (via `checked`). With no removals, `i = 0`, `get(0)` is `None` and `removed_before[0] = 0`. The prefix sum uses `checked_add`/`checked_sub`.
- Mutants (scratch copy, `cargo test --lib write::plan`):

  | Mutant | Result |
  |---|---|
  | M1 `r.end < offset` in `partition_point` | red: the naive guard and the `apply_mapped` test |
  | M2 `r.start < offset` | red: both |
  | M3 `removed_before.get(i + 1)` | red: both, plus `patch_overwrites_at_the_same_length` |
  | M4 `offset > input_len + 1` in `map` | red: `apply_mapped_matches_apply_and_output_offset`. `output_offset` masks it with its own check, so only the map test catches it. |
  | M5 `output_offset` back to `merged_removals` only | red: the AC1 test |

- Union coverage: the map depends only on the merged removals; patches only decide validity. The union misses:
  - input lengths other than 12, including 0;
  - empty removals (`s..s`) and empty patches;
  - a removal longer than 9 merged bytes (the whole input `0..12`);
  - three removals together with a patch pair.

  None of these is a shape the map handles differently: it has no length-specific branch, and empty ranges are dropped by `merge_ranges`. To check, a scratch-only test ran a wider enumeration and found no disagreement. It covered every `len` in 0..=8, every removal set of up to three ranges with every start and end (empty and whole-input included), each set alone and with one of four patches (empty, middle, last byte), and valid and invalid plans alike. That is 1,384,932 checks of `output_offset`, plus `apply_mapped`'s map and bytes against `apply` for the valid plans, all against the naive definition (`None` for an invalid plan). The union is adequate.

**3. AC1, the contract.**
- At red: `output_offset_is_none_for_every_plan_validate_rejects` fails with 35 wrong answers (`OutsideInput (patch)` 13, `PatchInsideRemoval` 9, `PatchesOverlap` 13). `InvertedRange` and the removal `OutsideInput` already answered `None`. That is exactly the builder's count.
- At green it passes. `f5` after: every patch-error plan answers `None`.
- Valid plans give the same answers before and after: `output_offset_agrees_with_the_naive_definition` passes at red and at green on the same about 220,000 plans. Both equal the naive answer, so they equal each other.

**4. AC3, linearity.** The design probe was copied twice, release build, one `strip` per row. Before: 2 runs. After: 7 runs for the three shapes, PNG and TIFF inline; 2 runs for JPEG. Medians are in ms.

| Shape | before 16k | before 64k | 4N/N before | after 16k | after 64k | 4N/N after |
|---|---|---|---|---|---|---|
| TIFF out-of-line (AllPii) | 139.2 | 2,130.8 | 15.3 | 5.21 | 24.10 | **4.63** |
| WebP `LIST` (Gps) | 51.0 | 776.3 | 15.2 | 1.99 | 10.42 | **5.25** (P1) |
| WebP `XMP ` (All) | 84.4 | 1,327.2 | 15.7 | 1.66 | 7.42 | **4.48** |
| PNG `tEXt` (linear reference) | 3.26 | 15.38 | 4.7 | 3.16 | 14.83 | 4.69 |
| TIFF inline (untouched path) | 3.87 | 19.05 | 4.9 | 3.91 | 19.83 | 5.07 |
| JPEG XMP 2,000 / 4,000 | 0.74 / 2.39 | | | 0.77 / 2.45 | | |

- PNG and JPEG are no slower (PNG 14.83 against 15.38 ms; JPEG within ±0.06 ms). TIFF inline is 1.04× before.
- The WebP `LIST` ratio was above 5 in all 7 paired runs (5.00 to 5.38). The curve is linear up to 32k (8k 0.98, 16k 2.0, 32k 4.3 ms), with ×2.4 on the last doubling. Over 4k → 64k it grows ×20.8, against ×18.7 for PNG and ×21.4 for the untouched TIFF inline path on the same runs. So this is the large-input step seen in the linear references (TIFF inline is 5.07 here, 5.3 in the design table), not leftover quadratic work. Quadratic work would be about ×256.
- Debug scaling tests:
  - at red (`--test-threads=1`) they fail on time only: TIFF 26.1 s, `LIST` 9.8 s, `XMP ` 19.6 s;
  - at green each passes, 0.39 s, 0.12 s and 0.12 s for the whole test binary run;
  - on CI (ubuntu, PR #84 tip) the whole file finished in 0.45 s with the three tests in parallel.
- The 4 s bound has about 10× margin locally and about 9× on CI's runner. It is robust: a quadratic regression is 25 to 65× over it.

**5. AC5, one validation.**
- `finish` calls `apply_mapped` once and maps through `map.map`. It passes `map.removals()` to `verify_png` and `verify_webp`. It calls none of `output_offset`, `merged_removals` or `validate`.
- `webp::plan` builds one `HashSet<(usize, usize)>` after the sort. `overlap` and `flags_after` take it and use `contains` only, so the result does not depend on iteration order.
- `apply` and `apply_mapped` both go through `checked` plus the private `apply_checked`.
- Grep of `src/`: no `output_offset`, `merged_removals` or `.validate(` outside `plan.rs`. The remaining `removed_in` calls (jpeg.rs, webp.rs `riff_size_after`, verify.rs) are single calls, not per-record. JPEG's per-segment `targets.iter().any` is the non-goal, capped planner.

**6. The `output_offset` side effect.** Measured with `f5` (64,000 calls on a 64,000-patch plan): 8k 17.0 → 167.7 ms; 64k 1,057.5 → 10,124.4 ms. That is about 9.6× per call, from sorting and checking the patches on every call.
- Acceptable under the spec: Design 3 accepts O(E log E) per call and makes a batch API a non-goal, and no in-crate caller loops over it.
- The CHANGELOG says "One public `output_offset` call now costs O(E log E) in the plan's edits, as it validates the whole plan". That is true, but it does not tell a caller who maps many offsets that the method is now about 10× slower per call on a plan with many patches, and that a loop over it is quadratic (P3).

**7. Lints and safety.**
- `#![forbid(unsafe_code)]` holds, and `just forbid-unsafe` passes. No `unsafe` in the diff. `Cargo.toml` and `Cargo.lock` are unchanged; `HashSet` is std.
- The changed non-test `src/` code has no indexing, `unwrap`, `expect` or new `allow`. Its arithmetic is `checked_*`. `just lint-no-allow` passes.
- New items are `pub(crate)` only (`OffsetMap`, `map`, `removals`, `apply_mapped`); `OffsetMap::new` and `apply_checked` are private. No new `pub` item.

**8. AC6, the CHANGELOG.**
- The Fixed entry is accurate. I reproduced `Some(0)` for patch 100 of a 10-byte input at red, and "no strip output was ever wrong" is consistent with `finish` running `apply` first and with the unchanged digests.
- The Changed entry: the "were" figures match mine within 2% (2,152 against 2,131; 767 against 776; 1,290 against 1,327 ms). The "after" times match within 6%.
- The ratios are single-run figures. "4.5 times" for WebP `LIST` is 5.25 here, and "3.4" for TIFF is 4.6 here (P2).
- "Unchanged for every input" is worded as stronger than the evidence, which is the seed corpora under five presets. The parenthesis says so, which is acceptable.

**9. Red commit.**
- `c01fd22` holds only tests and the blessed golden file; there is no `src/` change outside `mod tests`.
- AC1 and AC3 fail at red for the stated reasons. The AC2 guard and AC4 pass, by design.
- `apply_mapped_matches_apply_and_output_offset` arrives in green, as the spec allows.
- It meets `test-before-implementation`.

**10. Gates** at `5e3abe8` on 1.90.0 (clippy 0.1.90):
- These all exit 0: `just lint`, `lint-fuzz`, `lint-no-allow`, `forbid-unsafe`, `deny` (only the existing "not encountered" allowance warnings), `deny-fuzz` (same), `doc`, `validate`, `cost-audit`, and `cargo fmt --check`.
- `cargo +stable clippy --all-targets -- -D warnings` (clippy 0.1.100) is clean.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, 1,731 passed, 0 failed, 25 ignored, no SKIP lines.
- `just fuzz-smoke rewrite_tiff`: 238,786 runs in 61 s. `rewrite_webp`: 923,255 runs in 61 s. No crash.
- `fuzz/Cargo.lock` is unmodified and `git status` is clean after every gate.
- PR #84 CI at `5e3abe8`: all 28 checks SUCCESS, mergeable.

**Punch list**
1. **P1 (L): AC3's release bound is not met for WebP `LIST` on this host.** Evidence: item 4. The median 4N/N is 5.25 and all 7 runs are 5.00 to 5.38. The builder recorded 4.5 from one run, and the untouched TIFF inline path measures 5.07 in the same runs. Suggested fix, no code: the orchestrator restates AC3's bound relative to the linear reference measured in the same run (for example, within 1.2× of PNG's ratio), or as a median of several runs with a bound of 6. Either way, record that the WebP `LIST` ratio is 4.5 to 5.4 depending on the run.
2. **P2 (L): the CHANGELOG states single-run ratios as facts** ("3.4", "4.5", "4.7"). This host measures 4.6, 5.25 and 4.5. Suggested fix: keep the before and after times, and replace the ratios with "about 4 to 5 times, like the linear PNG path" (or drop them).
3. **P3 (L): the CHANGELOG under-states the `output_offset` slowdown for a caller who maps many offsets.** Suggested fix: add one clause, for example "about 10 times slower per call than 0.2.0-alpha.1 on a plan with many patches; a caller mapping many offsets should apply the plan once rather than call it per offset" (or note the batch API as future work).

Notes (not punch-list):
- The branch also carries `c0bca90` (a `guidance/signals.yaml` entry for SPEC-043), which is unrelated to SPEC-044.
- M4 is caught only by the map test, because `output_offset` re-checks `offset > input_len` itself. That is harmless.

### Cost self-report

- **Tokens (total):** null. The verifier subagent cannot read its own token count; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 60 (mostly the oracle-required test run, the release probe repeats and two 60 s smokes)
- **Source of the number:** none available to the executing agent (harness report, recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The fuzz smokes were run for `rewrite_tiff` and `rewrite_webp` only, as the handoff asks. CI ran all twelve and they passed.
- **Follow-up work identified:**
  - The public batch offset API (already a non-goal), if P3's wording is not enough for external callers.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The release ratio bound of 5 sits inside the run-to-run band of linear code on this host. The spec's own design table has TIFF inline at 5.3, so the bound could not be judged from one run, and I had to repeat the probe to tell noise from a regression.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — A rule for wall-clock ratio ACs: state them as a median of N runs, or relative to a linear reference measured in the same run.

3. **If you did this task again, what would you do differently?**
   — Run the after probe 5 to 7 times from the start, and time the untouched reference paths in the same runs.
