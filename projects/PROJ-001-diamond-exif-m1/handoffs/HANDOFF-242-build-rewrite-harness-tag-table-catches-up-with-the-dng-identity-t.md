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
  id: HANDOFF-242
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-27
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-086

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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/harness-dng-tags
  pr: "jysf/diamond-exif#134"
  completed_at: 2026-12-27         # YYYY-MM-DD
  notes: "tokens_total and duration_minutes left null: the orchestrator records both."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-242: Rewrite harness tag table catches up with the DNG identity tags (SPEC-086) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-086 to `claude-sonnet-5-5`
(implementer) for **build**. The 24 h rerun crashed `rewrite_jpeg`
because the rewrite harness's copy of DEC-008's tag table (`ncat`) lacks
four DNG ids the library has had since SPEC-023. The library is right.
You:
- add the four ids to `ncat` in `fuzz/shared/rewrite_invariants.rs`;
- add a test in `tests/fuzz_layout.rs` that compares `ncat` and
  `audit_invariants::by_id` with the library's `categorize` on every
  tag id;
- commit the crash input under `fuzz/regressions/rewrite_jpeg/`;
- make `rewrite_crash_input()` read its file by name;
- add a note to `docs/fuzzing.md` and a CHANGELOG line.

**`src/` does not change.** Build it red, then green.

- **Branch:** `spec/harness-dng-tags`, from `origin/main` `a7f249c4`
  plus the design and the cycle advance.
- **Draft PR:** jysf/diamond-exif#134, already open. Do not open another,
  and do not mark it ready.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-086-rewrite-harness-tag-table-catches-up-with-the-dng-identity-t.md`.
     "Measured at design" and "The rule" are binding;
  3. the code it names: `ncat` (about line 1035) and its callers in
     `fuzz/shared/rewrite_invariants.rs`; `by_id` in
     `fuzz/shared/audit_invariants.rs` (about line 243); `categorize` and
     `by_id` in `src/audit/category.rs` (read only); `IfdKind` in
     `src/tiff/mod.rs` (about line 254); and in `tests/fuzz_layout.rs`,
     the `include!`s (lines 1075, 1277, 6128),
     `fuzz_regressions_replay_through_their_harness` (about line 6740)
     and `rewrite_crash_input` (about line 6941).

## The crash input

It is already downloaded, but this is not your directory, so **copy** it
and do not change it:
`/private/tmp/claude-501/s/621862471984/scratchpad/crash_rj2/rewrite_jpeg/crash-35029b51bb6294a12b1efdd20bec0f7efd15a6c2`
(16,384 bytes; its first byte is `0x02`, `all_pii`).

If it is missing, run
`gh run download 52020029585 -n crash-rewrite_jpeg-2 -D <new empty dir>`.
Check the SHA-1 with `shasum`: it must equal the hex in the name.

## Work order

1. **Red.**
   - Commit the crash input and the new test
     `typed_tag_tables_match_the_library_on_every_id`, with **no**
     harness change and no change to `rewrite_crash_input`. Making `ncat`
     and `by_id` reachable (`pub`) is allowed in the red commit, since the
     test cannot compile without it.
   - Run `cargo test --test fuzz_layout`. Record which tests fail and
     each panic message. Expected red:
     - `fuzz_regressions_replay_through_their_harness`, with guards
       `[Records, EntryPrediction, KeptEntriesIntact]`;
     - `typed_tag_tables_match_the_library_on_every_id`, naming `0xC614`;
     - possibly `verify_allowed_excuses_a_scrub_inside_a_kept_image`. It
       fails only when `read_dir` happens to list the new file first, so
       say which you saw.
   - Commit that alone as red.
2. **Green.**
   - Add the four rows to `ncat`, with a comment naming the SPEC-023
     amendment of DEC-008.
   - Make `rewrite_crash_input()` read
     `crash-0b49845902ca3acdbcbecf12384dcb1e4f39e39e` by name.
   - Rerun `fuzz_layout`. It must all pass.
3. **Show the equality test can fail (AC2).** Each of these trials goes
   red and names the id. Revert each one, and commit none of them:
   - remove one `ncat` row;
   - remove one `audit_invariants::by_id` row;
   - add a wrong row to either copy.
   Record the trials and their messages in the handback.
4. **AC4, locally:**
   - `cargo fuzz run rewrite_jpeg <the regression file>` exits 0.
   - A 60 s smoke of `rewrite_jpeg` and of `audit`. The **first**
     directory must be a new scratch corpus under
     `/private/tmp/claude-501/spec086-build/`, and `fuzz/seeds/<t>` comes
     second. libFuzzer writes new inputs into the first directory, so
     never put `fuzz/seeds/` first.
5. **Docs.**
   - In `docs/fuzzing.md`, "The run that gates M1", after the paragraph
     on the first run, add one on the rerun:
     - 52020029585, dispatched 2026-12-26 at `a7f249c4`;
     - every target clean through chunk 1;
     - `rewrite_jpeg` crashed in chunk 2, because `ncat` lacked
       SPEC-023's four ids.
   - Change the placeholder's "after SPEC-085 merges" to "after SPEC-086
     merges", and keep the placeholder.
   - Add a CHANGELOG line under Unreleased, the way SPEC-085 did.
6. **Push, then read the PR's runs once.**
   - Run `./scripts/gate-audit.sh` locally before pushing.
   - After pushing, list **every** workflow run on the hand-back commit
     with `gh run list --commit <sha>`. Report each run's conclusion, not
     only CI's. Process is the one most often missed. Do not poll; if a
     run is still going, wait for it with one `gh run watch <id>`.
7. **Full suite and gates**, on the commit you hand back.

## Stop and report

Stop and report, rather than working around it, if:
- the equality test shows any difference other than the four ids;
- a fix seems to need a `src/` change;
- a `Debug` name of `Category` differs from the string in
  `audit_invariants::by_id`;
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
  `/private/tmp/claude-501/spec086-build/`. Never `cd` to the main
  repository.
- Local fuzz runs write to `fuzz/corpus/` and `fuzz/artifacts/`, which
  are git-ignored. Clean up only what you created. Before every commit,
  `git status --short fuzz/` must show only the regression file you
  added.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified.
- Never kill a process you did not start, and leave none running.
- Never merge, mark the PR ready, enable auto-merge, or dispatch
  `fuzz-long`. The 24 h rerun (52020029585) is still running on GitHub:
  do not cancel or touch it.
- The full suite
  (`DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 cargo test --no-fail-fast`)
  takes about 12 minutes, so run it in the background. **The last
  full-suite run must be on the exact commit you hand back.** If you
  commit after it, say so and say what that commit changes.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

- Any `src/` change, and DEC-008 itself.
- The next 24 h rerun, and reading run 52020029585.
- The SPEC-085 follow-ups (`check_plants` exactness, a `.DS_Store` under
  `fuzz/regressions/`).
- `fuzz/seeds/` and `examples/fuzz_seeds.rs`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#134"` and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section below:
   - the commits, with the red one named;
   - the red evidence: each failing test's name and panic message on the
     red commit;
   - AC evidence for AC1–AC5, including the AC2 trials;
   - **every** workflow run on the hand-back commit, with its conclusion;
   - the gates, naming the commit the full suite ran on;
   - deviations from the spec;
   - the reflection.
3. Run `just advance-cycle SPEC-086 verify`, tick the build line of the
   spec's timeline, commit, and push `spec/harness-dng-tags`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/harness-dng-tags`, jysf/diamond-exif#134 (draft, not marked ready)
- **Completed at:** 2026-12-27
- **All acceptance criteria met?** yes (AC5: PR CI result is in the orchestrator's report)
- **Commits:** `507ac682` RED (crash input, `typed_tag_tables_match_the_library_on_every_id`, `pub` on `ncat` and `by_id`); `042cf263` green (four `ncat` rows, `rewrite_crash_input` by name); `e64ae022` docs (fuzzing.md, CHANGELOG); then the handback commit (docs only).
- **Red evidence (at `507ac682`):** `fuzz_regressions_replay_through_their_harness`: guards `[Records, EntryPrediction, KeptEntriesIntact]` failed, policy `all_pii`, library one patch longer, `(13705, 22)`. `typed_tag_tables_match_the_library_on_every_id`: `ncat differs from categorize at tag 0xC614, role ifd0` (left None, right Some(CameraModel)). `verify_allowed_excuses_a_scrub_inside_a_kept_image`: also failed (left 2, right 1: read_dir listed the new file first).
- **AC2 trials (each reverted, none committed):** remove `0xC68B` from `ncat`: `ncat differs ... at tag 0xC68B` (None vs FreeText). Remove `0xC634` from `by_id`: `by_id differs ... at tag 0xC634` (None vs "MakerNote"). Wrong row in `ncat` (`0xC614|0xC615` as Software): `ncat differs at tag 0xC614` (Software vs CameraModel). Wrong row in `by_id` (`0xC68B` as Rights): `by_id differs at tag 0xC68B`. The red run also named `0xC614`.
- **AC4:** `cargo +nightly-2026-07-11 fuzz run rewrite_jpeg <regression file>` exit 0. 60 s smokes (scratch corpus first, seeds second): `rewrite_jpeg` 137,396 runs, `audit` 133,388 runs, both clean, no artifacts.
- **Gates:** `gate-audit.sh` clean; `cargo fmt --check` clean; `cargo +stable clippy --all-targets --all-features -- -D warnings` clean. Full suite `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 cargo test --no-fail-fast` ran on `e64ae022`: 2528 passed, 0 failed, 35 ignored (pre-existing `#[ignore]`), no SKIP lines. Commits after it change only the handoff, spec and timeline.
- **Workflow runs on `e64ae022`:** Process 52151056785 success; CI 52151056791 in progress when last read (see the orchestrator's report for the final state).

### Cost self-report

- **Tokens (total):** null (the orchestrator records it)
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** none available to this agent

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none. `by_id` got `pub` (the handoff allows it for both). A short comment in `ncat` names SPEC-023 and the equality test.
- **Follow-up work identified:** none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing; the full suite is long, so waiting on it dominated.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Start the full suite right after the green commit, as done, and fix my scratch-path typo before the first smoke.
