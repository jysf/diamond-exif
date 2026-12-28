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
  id: HANDOFF-244
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-27
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-087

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
  verdict: null
  basis: agent-result
  tokens_total: 128337
  estimated_usd: null
  duration_minutes: 54
  branch: spec/harness-webp-skip
  pr: "jysf/diamond-exif#135"
  completed_at: 2026-12-27
  notes: "From the final task-notification usage: 128337 subagent tokens, 3231415 ms (53.9 min, rounded up to 54)."
  synced_at: 2026-12-27
---

# HANDOFF-244: Rewrite JPEG harness checks only the formats it models (SPEC-087) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-087 to `claude-sonnet-5-5`
(implementer) for **build**. The third 24 h run crashed `rewrite_jpeg` on
a `RIFF....WEBP` input. The library has stripped WebP since SPEC-038, but
the rewrite harness's `check_input` skips only TIFF and PNG, so it
predicted `NotAJpeg` where the library refused the WebP. The library is
right. You:
- add `pub fn models(s: Sniffed) -> bool` to `fuzz/shared/rewrite_invariants.rs`
  and make `check_input` return early when it is false; it becomes an
  allow-list (`Jpeg`, `Empty`, `Unknown`, `BigTiff`, `Heic`, `Gif`);
- add a test in `tests/fuzz_layout.rs` that compares `models` with the
  library's `strip` on one sample input per `Sniffed` variant;
- commit the crash input under `fuzz/regressions/rewrite_jpeg/`;
- add a note to `docs/fuzzing.md` and a CHANGELOG line.

**`src/` does not change.** Build it red, then green.

- **Branch:** `spec/harness-webp-skip`, from `origin/main` `d447b154`
  plus the design and the cycle advance.
- **Draft PR:** jysf/diamond-exif#135, already open. Do not open another,
  and do not mark it ready.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-087-rewrite-jpeg-harness-checks-only-the-formats-it-models.md`.
     "Measured at design" and "The rule" are binding;
  3. the code it names: `check_input` (about line 2150), `predict`
     (about line 1418), `flatten_err` (about line 158) and `decode` in
     `fuzz/shared/rewrite_invariants.rs`; the allow-lists at
     `fuzz/shared/rewrite_png_invariants.rs:933` and
     `fuzz/shared/rewrite_webp_invariants.rs:1055`; `src/audit/sniff.rs`
     and `fn strip` in `src/write/mod.rs` (about lines 404–437), both
     read only; and in `tests/fuzz_layout.rs`, the `include!` of
     `rewrite_invariants` (about line 6128) and
     `fuzz_regressions_replay_through_their_harness` (about line 6740).

## The crash input

It is already downloaded, but this is not your directory, so **copy** it
and do not change it:
`/private/tmp/claude-501/s/621862471984/scratchpad/run3_art/rewrite_jpeg/crash-105c67ba7ef13e7e4b8fd12b6a9394be80e79884`
(403 bytes; its first byte is `0x42`, policy `all`; then `RIFF`).

If it is missing, run
`gh run download 52185955403 -n crash-rewrite_jpeg-1 -D <new empty dir>`.
Check the SHA-1 with `shasum`: it must equal the hex in the name.

## Work order

1. **Red.**
   - Add `models` holding the **old** rule (false for `Tiff` and `Png`,
     true otherwise, wildcard included), and make `check_input` call it,
     so behaviour is unchanged.
   - Add the crash input and the new test
     `jpeg_harness_models_exactly_the_formats_strip_refuses` (spec rule
     2). Its samples: one per `Sniffed` variant, built from the magic
     bytes in `src/audit/sniff.rs` and padded with zeros to at least 12
     bytes, plus `&[]` (`Empty`) and a few bytes no magic matches
     (`Unknown`). Assert each sample's `sniff` is the intended variant,
     and that the samples cover nine distinct variants. Then, for each
     sample and each policy `decode` can produce: `models(sniff(x))` is
     true iff the sniff is `Jpeg` or `strip(x, policy)` is
     `Err(StripError::NotJpeg)` or `Err(StripError::Unsupported { .. })`.
     The failure message names the variant and the policy.
   - Run `cargo test --test fuzz_layout`. Record which tests fail and
     each panic message. Expected red:
     - `fuzz_regressions_replay_through_their_harness`, with guards
       `[ErrClass]`, facts `Err Unstrippable("other", 20)`, prediction
       `NotAJpeg`;
     - `jpeg_harness_models_exactly_the_formats_strip_refuses`, naming
       `Webp`.
     Any other failure: stop and report.
   - Commit that alone as red.
2. **Green.**
   - Change `models` to the allow-list: true for `Jpeg`, `Empty`,
     `Unknown`, `BigTiff`, `Heic` and `Gif`; the wildcard arm is false.
     Its comment names the spec that made each skipped format strippable
     (TIFF SPEC-022, PNG SPEC-037, WebP SPEC-038) and says why a new
     sniff is skipped.
   - Update the comment above the early return in `check_input` to
     match.
   - Rerun `fuzz_layout`. It must all pass.
3. **Show the equality test can fail (AC2).** Each of these trials goes
   red and names the variant. Revert each one, and commit none of them:
   - make `models` true for `Png` (a strippable format);
   - make `models` false for `Heic` (a refused one);
   - make `models` false for `Jpeg`.
   Record the trials and their messages in the handback.
4. **AC3, locally:**
   - `cargo fuzz run rewrite_jpeg <the regression file>` exits 0.
   - A 60 s smoke of `rewrite_jpeg` and of `rewrite_webp`. The **first**
     directory must be a new scratch corpus under
     `/private/tmp/claude-501/spec087-build/`, and `fuzz/seeds/<t>`
     comes second. libFuzzer writes new inputs into the first directory,
     so never put `fuzz/seeds/` first.
5. **Docs.**
   - In `docs/fuzzing.md`, "The run that gates M1", after the paragraph
     on the rerun 52020029585, add one on the third run:
     - 52185955403, dispatched 2026-12-27 at `d447b154`;
     - `rewrite_jpeg` crashed in chunk 1, after 1 h 19 min, on a WebP
       input: the harness's skip list predated the WebP strip
       (SPEC-038), so it predicted "not a JPEG" where the library
       refused the WebP;
     - the crash input is under `fuzz/regressions/`, and the harness now
       checks only the formats it models, tested against the library's
       strip dispatch.
   - Change the placeholder's "after SPEC-086 merges" to "after SPEC-087
     merges", and keep the placeholder.
   - Add a CHANGELOG line under Unreleased, at the top of "Added", the
     way SPEC-086 did.
6. **Push, then read the PR's runs once.**
   - Run `./scripts/gate-audit.sh` locally before pushing.
   - After pushing, list **every** workflow run on the hand-back commit
     with `gh run list --commit <sha>`. Report each run's conclusion, not
     only CI's. Process is the one most often missed. Do not poll; if a
     run is still going, wait for it with one `gh run watch <id>`.
7. **Full suite and gates**, on the commit you hand back.

## Stop and report

Stop and report, rather than working around it, if:
- the equality test shows any difference other than `Webp`;
- the library's answer for a sample differs by policy;
- a fix seems to need a `src/` change;
- the 60 s smoke on either target finds a new crash. Save the input,
  report its panic, and do not fix it here.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"` in every
  shell call: the shell state does not persist. Clippy:
  `cargo +stable clippy --all-targets --all-features -- -D warnings`.
- Fuzz runs locally as
  `~/.cargo/bin/cargo +nightly-2026-07-11 fuzz run <target> <scratch corpus> fuzz/seeds/<target> -- -max_total_time=60`.
  `cargo-fuzz` 0.13.2 is installed.
- macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec087-build/`. Never `cd` to the main
  repository.
- Local fuzz runs write to `fuzz/corpus/` and `fuzz/artifacts/`, which
  are git-ignored. Clean up only what you created. Before every commit,
  `git status --short fuzz/` must show only the regression file you
  added (and `fuzz/shared/rewrite_invariants.rs`).
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified.
- Never kill a process you did not start, and leave none running.
- Never merge, mark the PR ready, enable auto-merge, or dispatch
  `fuzz-long`. The 24 h run 52185955403 may still be running on GitHub:
  do not cancel or touch it.
- The full suite
  (`DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 cargo test --no-fail-fast`)
  takes about 12 minutes, so run it in the background. **The last
  full-suite run must be on the exact commit you hand back.** If you
  commit after it, say so and say what that commit changes.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

- Any `src/` change, and DEC-020 or DEC-022.
- Naming WebP refusal reasons in `flatten_err`.
- The next 24 h rerun, and reading run 52185955403.
- `fuzz/seeds/` and `examples/fuzz_seeds.rs`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#135"` and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section below:
   - the commits, with the red one named;
   - the red evidence: each failing test's name and panic message on the
     red commit;
   - AC evidence for AC1–AC4, including the AC2 trials;
   - **every** workflow run on the hand-back commit, with its conclusion;
   - the gates, naming the commit the full suite ran on;
   - deviations from the spec;
   - the reflection.
3. Run `just advance-cycle SPEC-087 verify`, tick the build line of the
   spec's timeline, commit, and push `spec/harness-webp-skip`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/harness-webp-skip`, jysf/diamond-exif#135 (draft, untouched)
- **Completed at:** 2026-12-27
- **All acceptance criteria met?** yes (AC4's full-suite and workflow-run lines are below)
- **Commits:**
  - `7c017066` RED: `models()` holds the old list, crash input committed, equality test added.
  - `70126ed5` GREEN: `models()` becomes the allow-list; `check_input` comment updated.
  - `72fd53d4` docs: `docs/fuzzing.md` (third run, placeholder now "after SPEC-087 merges"), CHANGELOG.
  - the hand-back commit(s) after those: spec cycle advance, timeline, this handback only.
- **Red evidence (`cargo test --test fuzz_layout` at `7c017066`: 121 passed, 2 failed, nothing else):**
  - `fuzz_regressions_replay_through_their_harness`: panicked at `rewrite_invariants.rs:2170`: `guards [ErrClass] failed`, policy `all`, facts `"Err Unstrippable(\"other\", 20)"`, prediction `"NotAJpeg"`.
  - `jpeg_harness_models_exactly_the_formats_strip_refuses`: `Webp under policy gps: models = true, strip refuses whole = false` (the first policy tried; no other variant differed before it).
- **AC1:** the replay test passes at `70126ed5` and fails on the old list as above.
- **AC2:** the equality test passes at green; each trial below was run and reverted, none committed (`git status` clean after):
  - `models` true for `Png`: `Png under policy gps: models = true, strip refuses whole = false`.
  - `models` false for `Heic`: `Heic under policy gps: models = false, strip refuses whole = true`.
  - `models` false for `Jpeg`: `Jpeg under policy gps: models = false, strip refuses whole = false`.
- **AC3:** `cargo +nightly-2026-07-11 fuzz run rewrite_jpeg <regression file>` exit 0. 60 s smokes (scratch corpus first under `/private/tmp/claude-501/spec087-build/`, `fuzz/seeds/<t>` second): `rewrite_jpeg` exit 0, 57,265 runs; `rewrite_webp` clean, 925,076 runs. No new crash, `fuzz/artifacts/rewrite_*` empty.
- **AC4:** `fuzz_layout` 123/123, clippy (`+stable`, `-D warnings`) and `cargo fmt --check` clean, `scripts/gate-audit.sh` clean. Full suite and workflow runs: see "Gates and runs" below.

### Gates and runs

- **Full suite** (`DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 cargo test --no-fail-fast`) ran on `c5d6bbc9` (the handback commit before this one): exit 0, 65 test binaries, 2,529 passed, 0 failed, 35 ignored (pre-existing `#[ignore]`), 0 SKIP lines. This commit changes only this file, so it does not change what the suite ran.
- **Workflow runs on the hand-back commit:** listed in the implementer's report (they cannot be known before the push).

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null (orchestrator records it)
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** none available to the implementer; the orchestrator records tokens and duration from the agent result

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - The spec timeline had no build line to tick (it holds only a placeholder); I replaced the placeholder with a build line and a `verify` line.
  - `models` is a `matches!` over the six true variants, not a `match` with a wildcard arm (clippy `match_like_matches_macro` rejects the latter); the effect is the same, other sniffs are false.
  - The equality test builds its policies as `decode(&[b, 0xFF, 0xFF, 0xFF])` for `b` in 0..=7 (five presets, `Custom(none)`, `Custom(full mask)`, fall-through to `All`).
- **Follow-up work identified:**
  - none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Whether "tick the build line" meant adding one: the timeline file is only a placeholder.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Nothing material: write the equality test first, since its Webp failure alone found the cause.
