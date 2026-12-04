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
  id: HANDOFF-116
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-045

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
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 45
  branch: claude/spec-045-verify2
  pr: 85
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Re-verify of the SPEC-045 punch-list round, PR #85 at 085bd7d, by one subagent (claude-opus-5-5) with no token counter: tokens_total is left null for the orchestrator to record the harness figure. Verdict APPROVED at 085bd7d: both punch items closed by tests that fail under the planted faults, library unchanged, gates green."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-116: SPEC-045 punch-list round, re-verify

## Delegation Summary

`claude-opus-5-5` (architect) hands the SPEC-045 punch-list round to an independent `claude-opus-5-5` verifier.

HANDOFF-114 found the library change correct, with zero disagreements against the old comparison, but returned two test gaps:
1. **(M)** Dropping the PNG kept-chunk length check survived every test, contrary to the builder's "equivalent mutant".
2. **(L)** No `verify_webp` unit test caught an input-side-only `VP8X` flag mask.

jysf asked for a builder round and a re-verify. One run of `claude-sonnet-5-5` added three tests from HANDOFF-115 (commit `e86675d`, handback `480829b`), only in `src/write/verify_tests.rs`, and corrected HANDOFF-113's fault table.

You did not write this change; review it cold. The round's change: `git diff 9182d1a origin/feat/spec-045-borrowed-verify`.

**What the builder reported:**
- **New tests:**
  - `png_an_input_without_iend_and_an_output_with_it_fails_check_scan`
  - `png_a_chunk_after_iend_replaced_by_one_of_the_same_length_fails_check_scan`
  - `webp_a_kept_flag_bit_is_the_same_on_both_sides`
- **Planted faults:** under Plant A (`.zip(..).all(..)` for `.eq(..)`) the two PNG tests fail, and only those. Under Plant B (input-side-only mask) the WebP test fails, and only that one. On the real code all 37 pass.
- **Deviations:**
  - the PNG cases are separate tests, not added to the existing one;
  - the `zzZZ` chunk uses the `tEXt` data length (9 bytes, not 8).
- **Clippy:** the builder reported "latest stable (1.98.0)"; earlier rounds used 1.100.1. Check which toolchain answered.

**Read first:**
- `AGENTS.md` §15 ("During verify").
- HANDOFF-114's `## Handback`: the punch list and the exact constructions.
- HANDOFF-115: the brief and its handback.
- `src/write/verify_tests.rs` and `src/write/verify.rs` (`png_chunks`, `png_kept`, `verify_png`, `webp_same_chunk`).

## What to establish (evidence for each, not opinion)

Judge against this list. Faults outside it are notes unless they show a wrong check result, a wrong output or a panic.

1. **Item 1 is closed.**
   - Re-plant Plant A in a scratch copy, with its own `CARGO_TARGET_DIR`. Confirm the two PNG tests fail under it and pass on the real code.
   - Confirm each one reaches check (c) and is refused there. Neither may be refused by an earlier check, or pass for a reason unrelated to the length check. One way: assert the inputs pass checks (a) and (b), for instance by planting a fault that makes check (c) always pass and seeing `Ok`.
   - Confirm the `zzZZ` construction keeps the trailer byte count equal.
2. **Item 2 is closed.**
   - Re-plant Plant B. Confirm `webp_a_kept_flag_bit_is_the_same_on_both_sides` fails under it and passes on the real code.
   - Also plant an output-side-only mask, and say which unit tests catch it.
3. **The library is unchanged.** `src/write/verify.rs` and every other file under `src/` (except `verify_tests.rs`) are byte-identical to `9182d1a`. The digest file is unchanged since `2a0b863`.
4. **HANDOFF-113's corrected row** is accurate and dated, and the other rows are untouched.
5. **Gates on 1.90.0:**
   - `just lint`, `just lint-no-allow`, `just forbid-unsafe`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips);
   - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`.

   Clippy on the toolchain CI calls latest stable: report its version. Report PR #85's CI state at the tip.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: never pass `-m`.
- Scratch under `/private/tmp/claude-501/spec045-verify2/`, with its own `CARGO_TARGET_DIR`s. Never share a target directory between a planted copy and the repo.

## Housekeeping

- Work on your own branch, `claude/spec-045-verify2`, from the PR tip. Commit only the handback, push it, and say so. Do not push to the feature branch. Return the worktree to `feat/spec-045-borrowed-verify` with `git status` clean.
- Leave `fuzz/Cargo.lock` unmodified. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it. Leave no background processes.

## Expected Deliverables

Exactly ONE verdict, written into `## Handback` with evidence per item above:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Leave `tokens_total` null with a note that the orchestrator records the harness figure.

## Out of Scope

- Changing the build.
- Re-verifying what HANDOFF-114 already established: the comparison relation, memory, the CHANGELOG.
- The README; SPEC-046 and SPEC-047.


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

- **Branch / PR:** verified PR #85 (`feat/spec-045-borrowed-verify`) at `085bd7d`; this handback is on `claude/spec-045-verify2`.
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** Yes. Both HANDOFF-114 punch items are closed by tests that fail under the planted faults and pass on the real code. The library is unchanged, and every gate is green.
- **For `verify`:** ✅ **APPROVED at `085bd7d`**.

**Evidence per handoff item**

All plants were made in separate copies of `085bd7d` (`git archive`) under `/private/tmp/claude-501/spec045-verify2/`, each with its own `CARGO_TARGET_DIR`. Each ran `cargo test --lib write::verify` on Rust 1.90.0.

1. **Item 1 is closed.**
   - **Plant A** (`png_kept(&cin).zip(png_kept(&cout)).all(|(a, b)| a == b)`): 35 passed, 2 failed. The failures are exactly `png_an_input_without_iend_and_an_output_with_it_fails_check_scan` and `png_a_chunk_after_iend_replaced_by_one_of_the_same_length_fails_check_scan`, each with `left: Ok(())`. On the real code both pass (repo test gate below).
   - **They reach check (c) and are refused by the kept-sequence comparison.** Plant C makes only that comparison always pass (`if false && !png_kept(..).eq(..)`). Both new tests then return `Ok(())`, so their inputs pass checks (a), (b), the rest of (c), (d), (g), (h) and (e). The only thing that refuses them on the real code is the length-aware `eq`. Plant C also flips `png_an_extra_or_a_missing_kept_chunk_fails_check_scan` and `png_a_changed_image_chunk_fails_check_scan` to `Ok`, as expected.
   - **The kept sequences** (a probe in the Plant C copy) are prefix pairs:
     - case (a): `[IHDR, IDAT]` against `[IHDR, IDAT, IEND]`;
     - case (b): `[IHDR, IDAT, IEND]` against `[IHDR, IDAT, IEND, zzZZ]`. The input's `tEXt` is removable, so it is filtered out.
   - **The `zzZZ` construction keeps the trailer byte count equal.** The `tEXt` data is `Author\0xy`, 9 bytes. The `tEXt` chunk and the `zzZZ` chunk are both 21 bytes, and both files are 84 bytes. `kept_findings` under `Authorship` gives `trailer_before = 21` and `trailer_after = 21`, with no kept keys on either side. The builder's 9-byte reading is right; HANDOFF-114's "8 data bytes" was a miscount.
2. **Item 2 is closed.**
   - **Plant B** (input side masked only: `masked(a) == b.2.get(FLAGS_AT).copied()`): 36 passed, 1 failed. The failure is exactly `webp_a_kept_flag_bit_is_the_same_on_both_sides` (`left: Err(Scan)`, `right: Ok(())`). It passes on the real code.
   - **Plant D** (output side masked only: `a.2.get(FLAGS_AT).copied() == masked(b)`): 33 passed, 4 failed. It is caught by these tests:
     - `webp_a_kept_flag_bit_is_the_same_on_both_sides` (new);
     - `webp_a_clean_removal_with_the_xmp_flag_cleared_passes_every_check`;
     - `webp_a_changed_vp8x_flag_bit_outside_the_three_fails_check_scan`;
     - `webp_an_extra_or_a_missing_kept_chunk_fails_check_scan` (its `Ok(())` assertion at line 930).
3. **The library is unchanged.**
   - `git diff --name-only 9182d1a 085bd7d -- src/` lists only `src/write/verify_tests.rs`, so `src/write/verify.rs` and every other file under `src/` are byte-identical to `9182d1a`.
   - `git diff 2a0b863 085bd7d -- tests/golden/` is empty, so `strip-digests.txt` is unchanged.
   - `Cargo.toml`, `Cargo.lock`, `fuzz/` and `tests/` are unchanged in the round.
   - The round adds 46 lines, all tests: 34 to 37 `#[test]` in `verify_tests.rs`.
4. **HANDOFF-113's corrected row is accurate.**
   - Only the "PNG comparison drops the length check (zip)" row changed (commit `480829b`). It names the two new tests, which are the ones Plant A fails.
   - It is dated "Corrected 2026-12-03", and it keeps the old wording ("NOT caught: equivalent mutant") quoted as the reason for the correction.
   - Every other row of the table is byte-identical.
5. **Gates at `085bd7d`, Rust 1.90.0. All exit 0.**
   - `just lint`, `just lint-no-allow` and `just forbid-unsafe`.
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`: 1,743 passed, 0 failed, 26 ignored (the standing per-binary `#[ignore]`), 0 `SKIP` lines. All 37 `write::verify` tests pass.
   - `just doc`; `just validate` (48 artifacts, 212 parse); `just cost-audit`; `cargo fmt --check`.
   - **Clippy on latest stable: 1.100.1** (clippy 0.1.100, 2026-11-25). Both `--all-targets -- -D warnings` and CI's `--all-targets --all-features -- -D warnings` are clean.
     - The builder's "latest stable (1.98.0)" was not latest stable. A `1.98.0` toolchain is installed beside `stable` = 1.100.1, so the builder's clippy run was answered by 1.98.0. It does no harm, since 1.100.1 is clean too.
   - `fuzz/Cargo.lock` is unmodified. The worktree was clean after the gates.
   - **PR #85 CI at `085bd7d`:** all 28 checks SUCCESS (CI run 47232021045, Process run 47232020741).

**Notes (outside the fixed list; none changes a check result, an output or a panic)**

- The comment in `png_a_chunk_after_iend_replaced_by_one_of_the_same_length_fails_check_scan` says the kept chunks "differ only in that last pair". The input's `tEXt` is removable and so is filtered out, which means there is no pair. The output's sequence is longer by one (`zzZZ`). A one-line wording fix would make it read "the output has one kept chunk more", if wanted.
- HANDOFF-114 counted "36" `write::verify` unit tests at `bd48a8a`; there were 34 (`git show 9182d1a:src/write/verify_tests.rs`). The builder's 34 + 3 = 37 is right.

### Cost self-report

- **Tokens (total):** null. The verifier has no token counter; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 45
- **Source of the number:** none available to the agent (harness report, recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - The builder wrote the PNG cases as two separate tests, not as cases in the existing test. This is acceptable: each is named for its shape, and both fail under Plant A.
  - The `zzZZ` data is 9 bytes, not 8. This is correct (item 1).
- **Follow-up work identified:**
  - Optionally, the one-line comment fix above.
  - Optionally, have handoffs say "check `rustc +stable --version`" so the clippy toolchain is unambiguous when pinned toolchains are installed side by side.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The handoff's suggestion to plant "check (c) always passes" gave a direct proof of where each test is refused.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — "Latest stable" should be pinned to the `stable` channel by name (`cargo +stable clippy`), since several numbered toolchains are installed and the builder's run picked 1.98.0.

3. **If you did this task again, what would you do differently?**
   — The same: plant all four faults in parallel copies at once while the full gate runs, then add a probe test for the byte counts.
