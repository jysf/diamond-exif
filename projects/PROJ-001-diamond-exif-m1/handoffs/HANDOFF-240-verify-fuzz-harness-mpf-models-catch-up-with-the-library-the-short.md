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
  id: HANDOFF-240
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-26
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-085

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
  duration_minutes: null
  branch: spec/mpf-harness-models
  pr: "jysf/diamond-exif#133"
  completed_at: 2026-12-26         # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are null by instruction: the orchestrator records both from the task notification."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-240: Fuzz harness MPF models catch up with the library (SPEC-085) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-085 to `claude-opus-5-5`
(verifier) for **verify**. You did not design, build or fix any of it.
Return exactly one verdict: ✅ APPROVED (at a commit SHA), ⚠ PUNCH LIST,
or ❌ REJECTED.

- **Branch:** `spec/mpf-harness-models`, draft PR jysf/diamond-exif#133.
- **Commits:**
  - `9fab4522`: builder, red;
  - `6d16c7fd`: builder, green (rules 1 and 2, regressions, docs);
  - `7e77c7ad`: builder, handback;
  - `788046f6`: orchestrator, red for the widened rule 1;
  - `082e400c`: orchestrator, the `read_mpf` fix, docs and spec text.
    This is the last code commit.
- **Read first:**
  1. the spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-085-fuzz-harness-mpf-models-catch-up-with-the-library-the-short.md`,
     including "Widened at build" under rule 1;
  2. HANDOFF-239's `## Handback`;
  3. `git diff 351d98b7..082e400c`.

## What to check

1. **The library did not change.** `git diff 351d98b7..082e400c -- src/`
   is empty.
2. **Each model now says what the library does, from its own reading of
   the bytes.**
   - `mpf_images` (`fuzz/shared/jpeg_metadata_invariants.rs`) and
     `read_mpf` (`fuzz/shared/rewrite_invariants.rs`) accept a next word
     0 or 2 bytes short and reject 1 or 3 short. Compare this with
     `src/tiff/mod.rs` at about lines 860–900.
   - Is the `room < 4 && room % 2 == 1` form exactly that rule for every
     `room`, including `room ≥ 4`?
   - Are there other places in the harnesses where the old strict form
     would still disagree?
3. **The kept-image clause is no wider than the library's check.**
   - Compare it with `src/write/verify.rs` `fn mpf_fields`.
   - The library compares embedded images only when the input has an MPF
     index and the policy keeps `EmbeddedImage`. The clause compares the
     embedded-image regions of `jpeg::read` without requiring an index.
     Can those differ, so that the clause excuses a `VerifyFailed` the
     library should not have returned? Try to build one. If you cannot,
     say why not.
   - Check that the new plant ("VerifyFailed mpf-fields where no kept
     image changes") is rejected by `VerifyAllowed` alone.
4. **Red first.** On the red commits, the new tests fail with the panics
   the spec records:
   - at `9fab4522`: the replay, next-word and kept-image tests;
   - at `788046f6`: `rewrite_predictor_reads_an_mpf_index_with_a_short_next_word`.

   Check out each red commit in a **scratch worktree** under
   `/private/tmp/claude-501/spec085-verify/`, with `git worktree add`, and
   remove it afterwards. Do not switch branches in the main worktree.
5. **The regressions.**
   - Each file's SHA-1 matches its name.
   - The replay test fails on an unknown or an empty target directory:
     show both, on a scratch copy.
   - `cargo +nightly-2026-07-11 fuzz run <target> <file>` exits 0 for
     both.
6. **The tests can fail.** Mutate a scratch copy (never the branch) and
   show each relevant test goes red:
   - revert either next-word fix;
   - drop the kept-image clause;
   - widen the clause to excuse every `VerifyFailed`.
7. **Gates:**
   - `cargo test --test fuzz_layout` (121);
   - clippy `+stable --all-targets --all-features -D warnings`;
   - `cargo fmt --check`;
   - `./scripts/gate-audit.sh`;
   - `just validate`;
   - **every** workflow run on `082e400c` or later, listed with
     `gh run list --commit <sha>` and read once. The orchestrator ran the
     full suite on `082e400c` and will report it separately.

## Housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  Fuzz runs as `cargo +nightly-2026-07-11 fuzz run ...` with that PATH.
- **Never pass a `fuzz/seeds/` directory as the corpus.** libFuzzer
  writes new inputs into its first directory. Give a scratch corpus
  first: `cargo fuzz run <t> <scratch> fuzz/seeds/<t> -- -max_total_time=N`.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths, and in scratch worktrees under
  `/private/tmp/claude-501/spec085-verify/`. Never `cd` to the main
  repository.
- **Change no code.** Commit only this handoff's handback, on
  `spec/mpf-harness-models`, and push.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified.
- Never kill a process you did not start, and leave none running.
- Never merge or mark the PR ready. Never dispatch `fuzz-long`, and do
  not touch run 51912806225.
- Do not poll CI in a loop.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `verdict`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#133"` and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section with:
   - the verdict and the commit;
   - the evidence for each check, including each mutation and the test
     it turned red;
   - every workflow run, with its conclusion;
   - the reflection.
3. Commit and push. Do not advance the spec's cycle.

---

## Handback

### Execution notes

- **Branch / PR:** `spec/mpf-harness-models`, draft jysf/diamond-exif#133 (not marked ready, not merged)
- **Completed at:** 2026-12-26
- **All acceptance criteria met?** no. AC3's "a scrub inside a kept image under a policy that removes `EmbeddedImage` does not trigger it" has no test that fails when it is broken (punch item 1). Every other check passes.
- **For `verify`:** ⚠ PUNCH LIST (one item), at code commit `082e400c` (branch tip `15ed2f30`)

**Punch item 1.** `tests/fuzz_layout.rs`, `rewrite_plants()`, after the plant
"VerifyFailed mpf-fields where no kept image changes" (line 6644). Nothing
pins the `!spec.contains(Category::EmbeddedImage)` condition of the new clause
(`fuzz/shared/rewrite_invariants.rs` line 2066). I changed it to `if true {` and
all 121 `fuzz_layout` tests still pass. With that change, any `VerifyFailed`, of
any check, is excused on every MPF input under a policy that removes the
embedded images, because their removal makes `images(input) != images(out)`.
The second half of `verify_allowed_excuses_a_scrub_inside_a_kept_image` only
checks that the library does not return `mpf-fields` there. It never asks
`predicted_output_breaks`. **Fix:** add this plant:

```rust
RewritePlant {
    name: "VerifyFailed mpf-fields where the policy removes the embedded images",
    input: "mpo-late",
    head: &[6, 0x03, 0x20], // Gps | DeviceId | EmbeddedImage (bit 13)
    guard: Guard::VerifyAllowed,
    apply: |f| f.result = Err(ErrFact::VerifyFailed("mpf-fields")),
},
```

I tried it on a scratch copy. It passes on `082e400c`. With the `if true {`
mutation it fails: `each_rewrite_guard_goes_red_alone_when_planted` panics at
`tests/fuzz_layout.rs:6673`, "guard VerifyAllowed did not reject the planted bug".

### Evidence, check by check

1. **The library did not change.** `git diff 351d98b7..082e400c -- src/` is 0 lines.
2. **Next-word models.**
   - The library (`src/tiff/mod.rs` 889–897) works out `left = len - entries_end`.
     If `left` is 0 or 2, the word is `Missing`. Otherwise it calls
     `read_u32(entries_end)`, which fails when `left` is 1 or 3 and reads the
     word when `left` is 4 or more.
   - Both models (`jpeg_metadata_invariants.rs` 393–397, `rewrite_invariants.rs`
     536–540) work out `room = h.len().checked_sub(end)?` and reject
     `room < 4 && room % 2 == 1`. That accepts 0, 2 and every value of 4 or
     more, and rejects 1 and 3. This is exactly the library's rule for every
     `room`.
   - When the table runs past the end, `checked_sub` gives `None`. That matches
     the library's `Truncated` on the table.
   - Other copies of the strict form in `fuzz/shared/`: `TWalk::read_ifd` in
     `rewrite_invariants.rs` (`nu32(self.blob, end, ..)?`, about line 835),
     which reads Exif blobs. It agrees with the library. A missing word makes
     the library's walk record `NextIfdPointerMissing`, so the container is not
     clean. The JPEG Exif writer then refuses with `BlockNotClean`
     (`src/write/exif.rs` 884), and the predictor gives `EntryRefused` when
     `tiff_read` returns `None`. So the strict form is right there.
   - Only the MPF readers changed, because the library's MPF index reader
     (`src/jpeg/metadata.rs` `fn mpf`) does not check that the walk is clean.
3. **The kept-image clause compared with `fn mpf_fields`** (`src/write/verify.rs` 802).
   - The clause differs from the library's check only when the input has no
     MPF index. The clause then compares `[]` with the output's images.
   - `Region::EmbeddedImage` is only pushed together with `mpf_index = Some`
     (`src/jpeg/metadata.rs` 872–897). So if the input has no index,
     `images(input)` is empty, and the clause can fire only if the predicted
     output *gains* located images.
   - In that case `kept_keys` already differs. Each `EmbeddedImage` region is
     an audit finding (`src/audit/category.rs` 218), and the policy keeps that
     category. So the existing arm already returns `true`.
   - The clause can therefore not excuse anything new that differs from the
     library's check. I could not build a counterexample for this reason.
   - If `jpeg::read` fails, the clause returns `true`. But `jpeg::read` fails
     only when `Jpeg::parse` fails (`metadata.rs` 462–464), which the existing
     arm already covers.
   - Like every other arm, the clause excuses a `VerifyFailed` of any check,
     not only `mpf-fields`. That design is older than this spec.
   - The plant "VerifyFailed mpf-fields where no kept image changes"
     (`mpo-late`, head `[1]`) passes on `9fab4522` and on `082e400c`.
     Mutation M6 below shows that only `VerifyAllowed` rejects it.
4. **Red first.** I used scratch worktrees under `/private/tmp/claude-501/spec085-verify/`, each with its own target directory, and removed both afterwards.
   - At `9fab4522`: 117 passed and 3 failed.
     - `fuzz_regressions_replay_through_their_harness` panicked at `jpeg_metadata_invariants.rs:529` "extraction issues", left 11 `MpfImage*` issues, right `[MpfMalformed { at: 3 }]`.
     - `mpf_model_next_word_short_by_0_2_read_1_3_malformed` panicked at the same line, left `[MpfImageNotJpeg { at: 2, index: 1 }]`, right `[MpfMalformed { at: 2 }]`.
     - `verify_allowed_excuses_a_scrub_inside_a_kept_image` panicked at `rewrite_invariants.rs:2128` "guards [VerifyAllowed] failed".
     - `each_rewrite_guard_goes_red_alone_when_planted` passed.
   - At `788046f6`: 120 passed and 1 failed.
     - `rewrite_predictor_reads_an_mpf_index_with_a_short_next_word` panicked at `rewrite_invariants.rs:2150` "guards [Prediction, Records] failed". Facts: `Ok len 82`, a comment removed, patches `(22, 4)`, `(42, 4)`. Prediction: `Ok len 16`, an `other-app` and a `trailer` removed, no patches.
     - These match the spec.
   - A note for future verifiers: my first run at `788046f6` shared a target directory with `9fab4522`, and cargo reused the stale test binary. Give each scratch worktree its own `CARGO_TARGET_DIR`.
5. **The regressions.**
   - `shasum -a1`: `27032fb090977efae8c5abce32f9dd34a47c3f0e` (621 bytes) and `0b49845902ca3acdbcbecf12384dcb1e4f39e39e` (10,565 bytes). Each matches its file name.
   - On a scratch copy, adding `fuzz/regressions/bogus_target/` gives a panic at `tests/fuzz_layout.rs:6743`, "fuzz/regressions/bogus_target: no harness mapped to this target".
   - Emptying `fuzz/regressions/jpeg_segments/` gives a panic at line 6750, "fuzz/regressions/jpeg_segments is empty".
   - Restored, the test passes.
   - `cargo +nightly-2026-07-11 fuzz run jpeg_segments <file>` and `... rewrite_jpeg <file>` both exit 0. Each reports "Executed ... in 1 ms" and "in 2 ms".
6. **Mutations.** Each was applied to a scratch copy at `082e400c` and then restored. The baseline is 121 passed.
   - M1, `mpf_images` reverted to `h.get(table..end.checked_add(4)?)?`: red `fuzz_regressions_replay_through_their_harness`, `mpf_model_next_word_short_by_0_2_read_1_3_malformed` and `rewrite_predictor_reads_an_mpf_index_with_a_short_next_word`.
   - M2, `read_mpf` reverted the same way: red `rewrite_predictor_reads_an_mpf_index_with_a_short_next_word` ("guards [Prediction, Records] failed").
   - M3, kept-image clause dropped: red `fuzz_regressions_replay_through_their_harness` and `verify_allowed_excuses_a_scrub_inside_a_kept_image` (both "guards [VerifyAllowed] failed", policy gps_and_device).
   - M4, clause made `if true { .. if true || .. }`, which excuses every `VerifyFailed`: red `each_rewrite_guard_goes_red_alone_when_planted` and `a_removal_that_joins_stray_bytes_into_a_marker_is_refused_and_excused_exactly`.
   - M5, `if true || images(input) != images(out)`, which excuses every `VerifyFailed` under a keeping policy: the same two tests go red. The first panics on "VerifyFailed on a clean file".
   - M6, `if !images(input).is_empty() || ..`, which excuses every `VerifyFailed` on an MPF input: red `each_rewrite_guard_goes_red_alone_when_planted` only, on "VerifyFailed mpf-fields where no kept image changes". So the new plant is what catches it.
   - M7, the `!spec.contains(EmbeddedImage)` condition made `if true`: **121 passed, so the mutation survives.** This is punch item 1.
7. **Gates** (at `082e400c`, toolchain 1.90.0):
   - `cargo test --test fuzz_layout`: 121 passed.
   - `cargo +stable clippy --all-targets --all-features -- -D warnings`: exit 0.
   - `cargo fmt --check`: exit 0.
   - `./scripts/gate-audit.sh`: 13 scripts, clean.
   - `just validate`: 86 artifacts valid, 381 parse.
   - I did not run the full suite. The orchestrator runs it.

### Workflow runs (read once each, not polled)

| Commit | Run | Workflow | State when read |
|---|---|---|---|
| `082e400c` | 52006432736 | Process | completed, success |
| `082e400c` | 52006432674 | CI | in progress |
| `15ed2f30` | 52006513973 | Process | completed, success |
| `15ed2f30` | 52006513990 | CI | in progress |

When I read the two CI runs, every job had finished green except these five, which were still in progress: the Linux and macOS ExifTool test jobs, MSRV, Windows, and oracle reproducibility. All 13 fuzz-smoke jobs had passed. The final conclusions are for the orchestrator.

### Cost self-report

- **Tokens (total):** null. By instruction, the orchestrator records it from the task notification.
- **Estimated USD:** null
- **Duration (minutes):** null. The orchestrator records it.
- **Source of the number:** harness report (orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none in the build. The test for AC3's "does not trigger it" uses the spec's allowed "or the library returns `Ok`" form, and that form leaves the condition untested (punch item 1).
- **Follow-up work identified:**
  - Punch item 1.
  - Also, minor and not blocking: the replay test treats any entry under `fuzz/regressions/` as a target, so a stray `.DS_Store` would fail it locally. That is harmless in CI.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The spec's "assert `predicted_output_breaks` is false, or that the library returns `Ok`" allowed a form that does not check the AC it serves.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Each scratch worktree needs its own `CARGO_TARGET_DIR`. With a shared one, cargo reused a stale test binary across commits.
3. **If you did this task again, what would you do differently?**
   — Mutate each condition of a new clause separately, not only the whole clause, from the start.
