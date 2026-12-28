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
  id: HANDOFF-246
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-28
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-088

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
  status: completed
  agent: claude-sonnet-5-5
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/harness-empty-keep
  pr: "jysf/diamond-exif#136"
  completed_at: 2026-12-28
  notes: "tokens_total and duration_minutes left null: the orchestrator records both."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-246: Rewrite JPEG harness ignores empty kept ranges (SPEC-088) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-088 to `claude-sonnet-5-5`
(implementer) for **build**.

The fourth 24 h run crashed `rewrite_jpeg`. The input's IFD1 names a
thumbnail of length 0 (`0x0201 = 140`, `0x0202 = 0`). The harness's
naive Exif editor `n_edit` pushes that empty range, `140..140`, into
`keep`. Its overlap check then counts it as touching the scrub of IFD0
Model (`128..146`), so `n_edit` returns `None` and `predict` says
`EntryRefused`. The library drops empty ranges before its check
(`merge_ranges`, `src/write/plan.rs:103`), so it edits the file. The
library is right.

You:
- add a test that builds two small JPEGs by hand (an empty thumbnail and
  a one-byte thumbnail inside Model's value);
- commit the crash input under `fuzz/regressions/rewrite_jpeg/`;
- make `n_edit` drop empty ranges from `keep` before its overlap checks;
- add a note to `docs/fuzzing.md` and a CHANGELOG line.

**`src/` does not change.** Build it red, then green.

- **Branch:** `spec/harness-empty-keep`, from `origin/main` `57cc9a42`
  plus the design and the cycle advance.
- **Draft PR:** jysf/diamond-exif#136, already open. Do not open another,
  and do not mark it ready.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-088-rewrite-jpeg-harness-ignores-empty-kept-ranges.md`.
     "Measured at design" and "The rule" are binding;
  3. the code it names, in `fuzz/shared/rewrite_invariants.rs`:
     - `n_edit` (line 1083), `thumb` (line 1141), the scrub filter (line
       1321), `keep` (lines 1331–1348), the overlap checks (lines
       1349–1360), `overlaps` (line 1078), `check_input` (line 2175) and
       `decode` (line 61);
  4. in `src/`, read only: `src/write/exif.rs`, about lines 324–348 and
     694–737, and `merge_ranges` at `src/write/plan.rs:102`;
  5. in `tests/fuzz_layout.rs`: the `include!` (line 6128),
     `fuzz_regressions_replay_through_their_harness` (line 6740), and
     `jpeg_harness_models_exactly_the_formats_strip_refuses` (line 10756),
     for the style.

## The crash input

It is already downloaded, but it is not in your directory, so **copy**
it and do not change it:
`/private/tmp/claude-501/s/621862471984/scratchpad/crash3_rj/rewrite_jpeg/crash-0e4bbff1d93054788c54f1bf47f7c61e3344d5ff`

- It is 4,913 bytes.
- Bytes 0–2 are `06 4e 05`, a custom policy: DeviceId, Authorship,
  FreeText, Xmp, Jumbf and CameraModel.
- The JPEG starts at byte 3.

If it is missing, run
`gh run download 52256786038 -n crash-rewrite_jpeg-3 -D <new empty dir>`.
Check the SHA-1 with `shasum`: it must equal the hex in the name.

## Work order

1. **Red.**
   - Add the crash input as
     `fuzz/regressions/rewrite_jpeg/crash-0e4bbff1d93054788c54f1bf47f7c61e3344d5ff`.
   - Add the new test `jpeg_harness_ignores_an_empty_kept_thumbnail`
     (spec rule 2):
     - Build each JPEG by hand: SOI, one APP1 `Exif\0\0` with a
       little-endian TIFF, then EOI. In the TIFF, IFD0 holds Model
       (`0x0110`, ASCII, count more than 4, out of line), and its next
       pointer leads to IFD1. IFD1 holds `0x0201` (LONG, count 1)
       pointing strictly inside Model's value, and `0x0202` (LONG, count
       1). Do not use library writers to build the files.
     - Choose a policy that `decode` produces, that includes CameraModel
       and does not include Thumbnail. For example, `6` and a mask with
       only CameraModel's bit (its index in `Category::ALL`).
     - **Empty case** (`0x0202 = 0`): assert that
       `exif_core::write::strip` is `Ok`, then call
       `rewrite_invariants::check_input`.
     - **One-byte case** (`0x0202 = 1`): assert that `strip` is `Err`,
       then call `check_input`.
   - Run `cargo test --test fuzz_layout`. Record which tests fail and
     each panic message. Expected red:
     - `fuzz_regressions_replay_through_their_harness`, with guards
       `[Records, LibraryOkNaiveUnclean]` and prediction `EntryRefused`;
     - `jpeg_harness_ignores_an_empty_kept_thumbnail`, failing in its
       empty case with `EntryRefused`.

     Stop and report if anything else fails, or if the one-byte case
     fails.
   - Commit that alone as red.
2. **Green.**
   - In `n_edit`, add `keep.retain(|r| r.start < r.end);` just before
     the `for m in &merged` loop.
   - Add a short comment on it: an empty range holds no bytes, so it
     cannot be touched. This is the same as the scrub filter above it
     and as the library's `merge_ranges`.
   - Do not change `overlaps`.
   - Rerun `fuzz_layout`. Every test must pass.
3. **Show the test can fail (AC2).**
   - Remove the `retain`. The new test must go red in its empty case.
   - Restore the `retain`, and do not commit the trial.
   - Record the message in the handback.
4. **Probe, then report (do not fix).**
   - Take the empty-thumbnail JPEG from the test and use a policy that
     also includes Thumbnail.
   - Record `strip`'s answer and whether `check_input` passes.
   - If `check_input` panics, stop and report it. Do not change the
     harness for it.
5. **AC3, locally:**
   - `cargo fuzz run rewrite_jpeg <the regression file>` exits 0.
   - Run a 60 s smoke of `rewrite_jpeg`. The **first** directory must be
     a new scratch corpus under `/private/tmp/claude-501/spec088-build/`,
     with `fuzz/seeds/rewrite_jpeg` second. libFuzzer writes new inputs
     into the first directory, so never put `fuzz/seeds/` first.
6. **Docs.**
   - In `docs/fuzzing.md`, "The run that gates M1", after the paragraph
     on the third run 52185955403, add a paragraph on the fourth run:
     - 52256786038, dispatched 2026-12-28 at `57cc9a42`;
     - `rewrite_jpeg` passed chunks 1 and 2, then crashed in chunk 3
       after 25 min. The input's IFD1 names a thumbnail of length 0.
       The harness counted that empty kept range as overlapping a
       Model scrub and predicted a refusal, where the library edits the
       entry;
     - the crash input is under `fuzz/regressions/`, and the harness now
       drops empty kept ranges, as the library does (SPEC-088).
   - Change the placeholder's "after SPEC-087 merges" to "after SPEC-088
     merges", and keep the placeholder.
   - Add a CHANGELOG line under Unreleased, at the top of "Added", the
     way SPEC-087 did.
7. **Push, then read the PR's runs once.**
   - Run `./scripts/gate-audit.sh` locally before pushing.
   - After pushing, list **every** workflow run on the hand-back commit
     with `gh run list --commit <sha>`. Report each run's conclusion, not
     only CI's. Process is the one most often missed.
   - Do not poll. If a run is still going, wait for it with one
     `gh run watch <id>`.
8. **Full suite and gates**, on the commit you hand back.

## Stop and report

Stop and report, rather than working around it, if:
- the red run shows any failure other than the two expected;
- either test case's library answer is not the one rule 2 states;
- the Thumbnail probe makes `check_input` panic;
- a fix seems to need a `src/` change;
- the 60 s smoke finds a new crash. Save the input, report its panic,
  and do not fix it here.

## Toolchain and housekeeping

- Put `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"` in
  every shell call, because shell state does not persist.
- Clippy: `cargo +stable clippy --all-targets --all-features -- -D warnings`.
- Run fuzz locally as
  `~/.cargo/bin/cargo +nightly-2026-07-11 fuzz run <target> <scratch corpus> fuzz/seeds/<target> -- -max_total_time=60`.
  `cargo-fuzz` 0.13.2 is installed.
- macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Never `cd` to the main repository.
- Put scratch files in `/private/tmp/claude-501/spec088-build/`.
- Local fuzz runs write to `fuzz/corpus/` and `fuzz/artifacts/`, which
  are git-ignored. Clean up only what you created.
- Before every commit, `git status --short fuzz/` must show only the
  regression file you added and `fuzz/shared/rewrite_invariants.rs`.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified.
- Never kill a process you did not start, and leave none running.
- Never merge, mark the PR ready, enable auto-merge, or dispatch
  `fuzz-long`. The 24 h run 52256786038 may still be running on GitHub:
  do not cancel or touch it.
- The full suite
  (`DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 cargo test --no-fail-fast`)
  takes about 12 minutes, so run it in the background.
- **The last full-suite run must be on the exact commit you hand back.**
  If you commit after it, say so and say what that commit changes.
- End commit messages with
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

- Any `src/` change.
- Changing `overlaps`, or how the harness treats an empty thumbnail when
  the policy removes the thumbnail (step 4 only reports it).
- The next 24 h rerun, and reading run 52256786038.
- `fuzz/seeds/` and `examples/fuzz_seeds.rs`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#136"` and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section below with:
   - the commits, with the red one named;
   - the red evidence: each failing test's name and panic message on the
     red commit;
   - the AC evidence for AC1–AC4, including the AC2 trial and the step 4
     probe;
   - **every** workflow run on the hand-back commit, with its conclusion;
   - the gates, naming the commit the full suite ran on;
   - deviations from the spec;
   - the reflection.
3. Run `just advance-cycle SPEC-088 verify`, tick the build line of the
   spec's timeline, commit, and push `spec/harness-empty-keep`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/harness-empty-keep`, jysf/diamond-exif#136 (draft, untouched).
- **Completed at:** 2026-12-28
- **All acceptance criteria met?** yes (AC4's CI/Process runs are listed in the final report; they start after the push).
- **Commits:** `328da281` RED (crash input + new test, harness unchanged); `22d9dd8d` GREEN (`keep.retain(|r| r.start < r.end);` with comment); `2a77a074` docs (fuzzing.md fourth run, CHANGELOG). Then the handback commit, which changes only the handoff, spec front matter and timeline.
- **Red evidence (on `328da281`):** two failures, both `rewrite_invariants.rs:2185`, `guards [Records, LibraryOkNaiveUnclean] failed`, prediction `EntryRefused`: `fuzz_regressions_replay_through_their_harness` (policy custom [DeviceId, Authorship, FreeText, Xmp, Jumbf, CameraModel]; facts Ok len 4910, 7 patches) and `jpeg_harness_ignores_an_empty_kept_thumbnail` (policy custom [CameraModel]; facts Ok len 88, patches (20,18),(68,18)). No other failure. The one-byte case sits after the empty case in one test and passes once green; the library answers match rule 2 (`strip` Ok for length 0, Err for length 1).
- **AC1:** `check` passes on the crash input (the replay test is green on `22d9dd8d`).
- **AC2:** new test green; with the `retain` removed it fails again with the same `EntryRefused` message (empty case); restored, not committed.
- **Step 4 probe (not fixed):** same empty-thumbnail JPEG, policy CameraModel + Thumbnail (bytes `06 10 04`): `strip` is `Ok` (88 bytes), `check_input` passes.
- **AC3:** `cargo +nightly-2026-07-11 fuzz run rewrite_jpeg <regression file>` exit 0. 60 s smoke (scratch corpus first, `fuzz/seeds/rewrite_jpeg` second): 93,719 runs, clean.
- **AC4 / gates:** full suite `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 cargo test --no-fail-fast` on `2a77a074`: 65 result lines, 2530 passed, 0 failed, 35 ignored, 0 `SKIP:` markers. `cargo fmt --check`, `cargo +stable clippy --all-targets --all-features -- -D warnings` and `scripts/gate-audit.sh` clean. The suite ran on `2a77a074`; the handback commit after it touches no code.

### Cost self-report

- **Tokens (total):** null (the orchestrator records it)
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** none available to the subagent

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - The test checks the policy with `StripSpec::contains` because `spec_cats` in the harness is private.
  - The spec timeline had no lines, so the build line was added ticked.
- **Follow-up work identified:** none.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking. The `Category::ALL` bit index for CameraModel had to be counted (10, mask `06 00 04`).

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — I started the full suite once without the two required env vars and had to stop and restart it; I would set them first.
