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
  id: HANDOFF-114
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
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 190586             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: claude/spec-045-verify
  pr: 85
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Verify of PR #85 at bd48a8a by one subagent (claude-opus-5-5) with no token counter: the orchestrator recorded the harness figure (190,586). Verdict PUNCH LIST: one M (the PNG length-check mutant survives every test), one L (no verify_webp unit test catches an input-side flag mask)."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-03
---

# HANDOFF-114: Borrowed chunk comparison in PNG and WebP verify (#4), verify

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-045 to an independent `claude-opus-5-5` verifier. One run of `claude-sonnet-5-5` built it from HANDOFF-113 on `feat/spec-045-borrowed-verify` (PR #85): red `2a0b863`, green `7c0db97`, handback `b51f877`.

The branch is stacked on SPEC-044 (PR #84). Review only SPEC-045's change: `git diff 35ca294 origin/feat/spec-045-borrowed-verify`, where `35ca294` is SPEC-044's ship commit. You did not write this change; review it cold.

**What the builder reported** (verify each; do not take it on trust):
- **Memory tests:** red at 4.10× and 4.09× (debug, 32 MiB), green at 2.09×.
- **Release medians:** 4.04× → 2.04× at 50 MiB and 4.02× → 2.02× at 100 MiB, for PNG and WebP.
- **Planted faults:** each fault caught by a named test. Two mutants were judged uncatchable:
  - dropping the PNG length check, called equivalent because `IEND` is always last;
  - removing the WebP RIFF-header comparison, called dead code because the walk rejects a changed header first.
- **Deviations:**
  - AC2 (vi) asserts `Check::Walk`, not `Scan`;
  - `peak_from` in `tests/support/cli_tree.rs` is now `pub`.

**Read first:**
- `AGENTS.md` §12 and §15 ("During verify").
- `guidance/toolchain-brief.md`.
- **The spec** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-045-*.md`: Design measurements, Design, AC1 to AC6, Failing Tests, Non-Goals.
- HANDOFF-113: the brief and its handback.
- `decisions/DEC-021-*.md` clause 6 and `decisions/DEC-022-*.md` clause 9.

## What to establish (evidence for each, not opinion)

Judge against this list. Faults outside it are notes unless they show a wrong check result, a wrong output or a panic.

1. **The comparison relation is unchanged (the load-bearing point).**
   - Read `webp_same_chunk` and the PNG `png_kept(..).eq(..)` against the old masked-copy code, and argue equivalence case by case:
     - two `VP8X` chunks both holding the flag byte;
     - one holding it and one not;
     - neither holding it;
     - non-`VP8X` chunks;
     - an unequal number of kept chunks.
   - Then test it. In a scratch copy, run the old and new comparison functions side by side over every pair of kept-chunk sequences you can build. At least: every seed of `fuzz/seeds/rewrite_webp` and `rewrite_png`, stripped under the five presets, with the input's and output's chunk lists. Also over hand-made `VP8X` pairs that differ in each bit of the flag byte and in each other byte. Report any disagreement.
2. **The two "uncatchable" mutants.**
   - Confirm or refute that dropping the PNG length check is equivalent. Can a kept-chunk sequence ever be a strict prefix of the other's at check (c)? Think of chunks after `IEND` when `trailer_kept`, and a missing `IEND`.
   - Confirm or refute that the WebP header-word comparison is unreachable. Does any input reach check (c) with a different `RIFF` or `WEBP` word in the output?
   - If either is reachable, write the case. That is a finding with its test.
3. **AC1, memory.**
   - Run the two memory tests at red (expect about 4.1×, red) and at green (about 2.1×).
   - Confirm the child builds its input without a second full-size buffer.
   - Confirm the parent parses the peak with the same function the CLI tests use.
   - Confirm a missing `/usr/bin/time` skips loudly and fails under `DIAMOND_EXIF_REQUIRE_CLI_FS=1`.
   - Reproduce the release medians at 50 MiB, before and after, with a copy of the probe.
   - Judge whether the 2.5× bound is robust on Linux CI. `-v` reports kilobytes, and the parent's own memory is not counted.
4. **AC2, the guards.**
   - Re-plant the builder's faults and confirm the named tests catch them.
   - Plant one more: mask the flag byte of a `VP8X` on only one side. Say which test catches it.
5. **AC3.** `git diff 2a0b863 HEAD -- tests/golden/` is empty, and `strip_digests` passes at the tip.
6. **AC4.** `verify_png` and `verify_webp` hold no `to_vec`, `to_owned`, `clone` or `Vec<Vec<u8>>` of chunk bytes. Nothing else in `src/` changed beyond `verify.rs`.
7. **Lints and safety.**
   - `#![forbid(unsafe_code)]` holds.
   - No new dependencies.
   - The changed library code has no indexing, unchecked arithmetic, `unwrap`, `expect` or new `allow`.
   - No new public item. Check that the `peak_from` visibility change is test-support only.
8. **AC5, the CHANGELOG.** Check every number and claim against your own measurements.
9. **Red commit.** Judge whether `2a0b863` meets `test-before-implementation`.
10. **Gates on 1.90.0, and clippy on latest stable too:**
    - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips);
    - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
    - a 60 s `just fuzz-smoke` of `rewrite_png` and `rewrite_webp`.

    Report PR #85's CI state at the tip.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, **never pass `-m`**.
- Scratch copies with their own `CARGO_TARGET_DIR`s, under `/private/tmp/claude-501/spec045-verify/`.

## Housekeeping

- Work on your own branch, `claude/spec-045-verify`, from the PR tip. Commit only the handback, push it, and say so. Do not push to the feature branch. Return the worktree to `feat/spec-045-borrowed-verify` with `git status` clean.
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
- The README.
- SPEC-046 and SPEC-047.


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

- **Branch / PR:** verified PR #85 (`feat/spec-045-borrowed-verify`) at `bd48a8a`; this handback is on `claude/spec-045-verify`.
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** No. AC1, AC3, AC4, AC5 and AC6 are met. AC2 is met except for one part: the planted fault that drops the PNG length check is caught by no test anywhere in the suite. The builder recorded that fault as an equivalent mutant, and it is not one (punch item 1).
- **For `verify`:** ⚠ **PUNCH LIST**. The library change is correct. It gives the same result as the old code on every pair tested, it peaks at about 2.04 times the input, and every gate is green. The gap is in the tests and in the build record, not in the shipped behaviour.

**Punch list**

1. **(M) Dropping the PNG length check is not an equivalent mutant, and no test catches it.** Mutant: `png_kept(&cin).zip(png_kept(&cout)).all(|(a, b)| a == b)`. Under it, all 36 `write::verify` unit tests pass, and so does the whole `cargo test` suite. I ran both in a scratch copy and nothing failed.
   - **Why it can survive.** One kept-chunk sequence can be a strict prefix of the other at check (c). I built two cases and ran both with the `verify_tests.rs` helpers, `spec(&[Category::Authorship])` and `removed = []`. The real code returns `Err(Check::Scan)` for both; the mutant returns `Ok(())`.
     - (a) **A missing `IEND`.** Input `png(&[png_idat()])`, which has no `IEND`. Output `png(&[png_idat(), png_iend()])`. The output has more kept chunks, and checks (b), (d) and (e) all pass.
     - (b) **A chunk after `IEND` with `trailer_kept`.** Input `png(&[png_idat(), png_iend(), png_text(b"Author", b"xy")])`. Output `png(&[png_idat(), png_iend(), png_chunk(b"zzZZ", <the same 8 data bytes>)])`. The trailer byte count is the same, so check (b) passes. The builder said a chunk after `IEND` is "caught earlier by check (b) as Kept"; that holds only when the trailer bytes change in count, or the chunk carries a kept-category finding.
   - **What still catches it.** The reverse of (a), where `IEND` is dropped from the output, is still refused by check (d) as `Walk`.
   - **Fix.** Add case (a), and if wanted case (b), to `png_an_extra_or_a_missing_kept_chunk_fails_check_scan`, asserting `Err(Check::Scan)`. Correct the HANDOFF-113 fault table: the zip mutant is caught by that test, not "equivalent".
2. **(L) Masking the `VP8X` flag byte on one side only is caught by no `verify_webp` unit test.** Mutant: `masked(a) == b.2.get(FLAGS_AT).copied()`, which masks the input side only.
   - **What catches it.** All 36 verify unit tests pass under it. The integration suite catches it widely: `strip_webp` (several tests), `strip_digests`, `strip`, `no_fixture_or_seed_gives_verify_failed`, `fuzz_layout` (`rewrite_webp_harness_holds_on_every_seed_and_every_policy_byte` and 2 more), `strip_png_webp_oracle` (7 tests), `strip_scaling` and `audit_png_webp`.
   - **The other side.** Masking the output side only is caught by the unit tests: `webp_a_clean_removal_with_the_xmp_flag_cleared_passes_every_check`, `webp_a_changed_vp8x_flag_bit_outside_the_three_fails_check_scan` and `webp_an_extra_or_a_missing_kept_chunk_fails_check_scan`.
   - **Optional fix.** Add a unit guard where a flag bit among the three is kept on both sides, for example `XMP ` kept under `Gps`, and the check passes.

**Evidence per handoff item**

1. **The comparison relation is unchanged. Confirmed.**
   - **By argument.** The walk records a chunk only when its whole declared data is present (truncated chunks halt, `webp/mod.rs:310`). So `c.3.len()` is the size field, and "flagged" (`Vp8x` with data of at least 4 bytes) depends only on frame bytes 0..8. I take the five cases in turn:
     - Both chunks hold the flag byte: old and new are both "same length, bytes equal except offset 8, offset 8 equal under the mask".
     - Only one holds it: the size fields at bytes 4..8 differ, so both old and new are unequal. A 3-byte `VP8X` with its pad byte has the same frame length as a 4-byte one, but its size field still differs.
     - Neither holds it: both compare raw bytes.
     - Non-`VP8X` chunks: both compare raw bytes.
     - An unequal count: `Vec` equality and the `(None, None)` loop both require the same length.
     - The RIFF header words: `Option<Vec>` tuples compared against `Option<&[u8]>` pairs give the same answer.
   - **By test.** In a scratch copy, I ran the old masked-copy functions (35ca294) next to the new ones.
     - **Seeds.** Every seed of `rewrite_webp` (594) and `rewrite_png` (436), with the policy byte dropped, stripped under the 5 presets:
       - WebP: 2,529 input-against-output pairs and 20,736 all-pairs over the 144 distinct parsed sequences (5,542 of them equal), with 0 disagreements. The RIFF word comparison agreed on every natural pair.
       - PNG: 3,974 natural pairs and 14,792 all-pairs, with and without the trailer (7,638 equal), with 0 disagreements.
     - **Hand-made `VP8X` pairs.** I built 23,520 frames:
       - codes `VP8X`, `VP8L`, `vp8x` and `ZZZZ`;
       - data lengths 0, 1, 2, 3, 4, 5, 10 and 11;
       - 7 flag values;
       - every bit of every frame byte flipped.
       Over 52,063,020 pairs (30,768 of them equal), there were 0 disagreements.
2. **The two "uncatchable" mutants.**
   - The PNG length drop is **refuted**: see punch item 1.
   - The WebP header-word comparison is **confirmed unreachable**. `webp_chunks` calls `Webp::parse`, which returns `NotWebp` unless the bytes are exactly `RIFF` and `WEBP` (`webp/mod.rs:422`). A changed word therefore gives `Check::Walk` before check (c). With the comparison removed (`if false`), the full suite (lib and integration) passes with no test failing, consistent with the comparison being unreachable.
3. **AC1, memory. Met.**
   - **Debug, 32 MiB.** At red (`2a0b863`), both tests fail at 4.09× (PNG 137,363,456 B; WebP 137,297,920 B). At the tip, both pass at 2.09× (PNG 70,189,056 B; WebP 70,090,752 B).
   - **The child's input.** It builds its input in place: PNG with `resize` into capacity `n+200`, and WebP with `splice` of the 8-byte head into the same buffer, which has spare capacity of about 116 B. There is no second full-size buffer.
   - **The parser.** The parent parses the peak with `cli_tree::peak_from`, the function `run_measured` and `tests/cli.rs` use.
   - **No `/usr/bin/time`.** With the path pointed at a missing file in a scratch copy, the tests print `SKIP:` and pass. Under `DIAMOND_EXIF_REQUIRE_CLI_FS=1` they panic in `skip` and fail.
   - **Release medians of 3 runs** (copied probe, `/usr/bin/time -l`):

     | Input | Before (35ca294) | After (bd48a8a) |
     |---|---|---|
     | PNG 12 MiB | 52.3 MB (4.16×) | 27.1 MB (2.15×) |
     | PNG 50 MiB | 211.7 MB (4.04×) | 106.8 MB (2.04×) |
     | PNG 100 MiB | 421.4 MB (4.02×) | 211.6 MB (2.02×) |
     | WebP 12 MiB | 52.2 MB (4.15×) | 27.0 MB (2.15×) |
     | WebP 50 MiB | 211.6 MB (4.04×) | 106.7 MB (2.04×) |
     | WebP 100 MiB | 421.3 MB (4.02×) | 211.6 MB (2.02×) |

     They match the builder and the CHANGELOG to the reported precision.
   - **Is the bound robust on Linux CI?** Yes, I judge it is.
     - The child alone is measured; the parent's memory is not counted.
     - `-v` kilobytes are multiplied by 1024 in `peak_from`.
     - On macOS, about 14 MB of the 2.5× limit (83.9 MB) is unused.
     - PR #85's Linux test job ran both tests and passed; there was no SKIP, which `REQUIRE_CLI_FS=1` would have turned into a failure.
     - Note: CI runs without `--nocapture`, so the Linux ratio is not logged. Printing it on the assertion path, or to stderr, would show drift.
4. **AC2, the guards.** I re-planted the faults on the tip code and ran `cargo test --lib write::verify`:

   | Fault | Result |
   |---|---|
   | Mask = 0 (the flag byte ignored entirely) | Caught by `webp_a_changed_vp8x_flag_bit_outside_the_three_fails_check_scan` |
   | WebP length check dropped | Caught by `webp_an_extra_or_a_missing_kept_chunk_fails_check_scan` |
   | Every `VP8X` masked, whatever its data length | Caught by `webp_a_vp8x_without_a_flag_byte_is_compared_whole` |
   | PNG comparison skips `IDAT` | Caught by `png_a_changed_image_chunk_fails_check_scan` |
   | PNG length check dropped | Survives the unit tests and the full suite (punch item 1) |
   | WebP header-word comparison removed | Unreachable (item 2) |
   | Flag byte masked on the input side only (the new one) | Survives the unit tests; the integration suite catches it (punch item 2) |
   | Flag byte masked on the output side only | Caught by 3 unit tests |

5. **AC3. Met.** `git diff 2a0b863 bd48a8a -- tests/golden/` is empty. `strip_digests` passes in the tip test run.
6. **AC4. Met.**
   - `verify_png` uses `png_kept(..).eq(..)` over borrowed `&[u8]`.
   - `verify_webp` uses `get` against `get` for the words, and a pairwise loop over borrowed chunks.
   - Neither function holds a `to_vec`, `to_owned`, `clone` or `Vec<Vec<u8>>`.
   - Only `src/write/verify.rs` and `verify_tests.rs` changed under `src/`.
7. **Lints and safety. Met.**
   - `#![forbid(unsafe_code)]` is at `lib.rs:35`, and `just forbid-unsafe` passes.
   - `Cargo.toml`, `Cargo.lock` and `fuzz/` are unchanged.
   - The new library code uses only `get` and has no `unwrap`, `expect` or `allow`. Its one addition, `FLAGS_AT + 1`, is a constant.
   - There is no new `pub` item in `src/`. `peak_from` became `pub` only in `tests/support/cli_tree.rs`, a test-only module with `#![allow(dead_code)]`.
8. **AC5, the CHANGELOG. Met.** Every number in the entry matches my medians (item 3). Its claims match items 1 and 5:
   - "same relation as before";
   - "only for a `VP8X` whose data holds the flag byte";
   - "the output of every strip is unchanged".
9. **Red commit. Met.** `2a0b863` adds only tests (`verify_tests.rs`, `tests/strip_memory.rs` and the `peak_from` visibility).
   - The two memory tests are red at 4.09×.
   - The seven guards are green on the old verifier, as the spec designs them to be.
   - The implementation follows in `7c0db97`. This meets `test-before-implementation`.
10. **Gates at `bd48a8a`, Rust 1.90.0. All exit 0.**
    - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`.
    - `cargo fmt --check`, `just doc`, `just validate`, `just cost-audit`.
    - Clippy `--all-targets -D warnings` on stable 1.100.1.
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`: 1,740 passed, 0 failed, 26 ignored, 0 `SKIP` lines.
    - 60 s `fuzz-smoke`: `rewrite_png` 433,687 runs and `rewrite_webp` 885,629 runs, both clean.
    - `fuzz/Cargo.lock` is unmodified.
    - **PR #85 CI at `bd48a8a`:** all 28 checks SUCCESS (CI run 47222249616, Process run 47222249778).

### Cost self-report

- **Tokens (total):** null. The verifier has no token counter; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 75
- **Source of the number:** none available to the agent (harness report, recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - AC2 (vi) asserts `Check::Walk`, not `Scan`. This is justified: the header words cannot be reached (item 2).
  - `peak_from` is `pub`, in test support only. This is acceptable.
- **Follow-up work identified:**
  - Punch items 1 and 2: the tests only.
  - Optionally, remove the unreachable WebP header-word comparison, or document it as defence in depth.
  - Log the Linux peak ratio in CI.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The fuzz seeds carry a leading policy byte, so the first equivalence run read 0 sequences until I dropped it. The handoff could say so.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — "Equivalent mutant" claims should come with the search behind them: the prefix-at-end shapes (a missing end marker, chunks after it). The builder argued from the common case only.

3. **If you did this task again, what would you do differently?**
   — Start the full-suite mutant runs first, since they are the long pole, and run the equivalence harness over every pair from the start.
