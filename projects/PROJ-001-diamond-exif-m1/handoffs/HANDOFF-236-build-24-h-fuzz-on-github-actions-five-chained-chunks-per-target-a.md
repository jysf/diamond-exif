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
  id: HANDOFF-236
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-25
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-084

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
  status: completed                     # completed | blocked | rejected
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/fuzz-24h
  pr: "jysf/diamond-exif#132"
  completed_at: 2026-12-25               # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are null: the orchestrator records both."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-236: 24 h fuzz on GitHub Actions: five chained chunks per target, a stats record, a summary judge (SPEC-084) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-084 to `claude-sonnet-5-5`
(implementer) for **build**. You add:
- `.github/workflows/fuzz-long.yml`, which calls a reusable
  `.github/workflows/fuzz-chunk.yml` five times (chunks of 17,280 s, all 13
  targets), carrying the corpus between chunks;
- `scripts/fuzz-long.sh`, with `chunk`, `summary` and `--red-proof` (7
  cases);
- a CI job, `fuzz-long-red-proof`, and two `app.just` recipes;
- checks and 8 red proofs in `tests/ci_layout.rs`;
- `docs/fuzzing.md`.

You prove the wiring with two throwaway 60 s trial runs on GitHub. **You do
not start the 24 h run.** That is SPEC-085, after merge.

Build it red, then green.

- **Branch:** `spec/fuzz-24h`, from `origin/main` `478147cc` plus the
  design and the cycle advance.
- **Draft PR:** jysf/diamond-exif#132, already open. Do not open another,
  and do not mark it ready.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-084-24-h-fuzz-on-github-actions-five-chained-chunks-per-target-a.md`.
     "Measured at design" and "The rule" are binding;
  3. the model, **read-only**: in the sibling checkout
     `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/lut-rs`, read
     `.github/workflows/fuzz-long.yml`, `docs/fuzzing.md`, and the `fuzz`
     and `fuzz-summary` parts of `ci/gates.sh`. Never edit, commit or run
     anything there;
  4. `.github/workflows/ci.yml` (`fuzz-smoke`), `fuzz/Cargo.toml`,
     `app.just` (`fuzz-smoke`), `tests/ci_layout.rs`, and
     `decisions/DEC-028-ci-toolchains-are-pinned.md`.

## Work order

1. **Red.**
   - Add the new `tests/ci_layout.rs` checks and their 8 red proofs.
   - Add `scripts/fuzz-long.sh` with `--red-proof` and a stub `summary`
     that passes everything.
   - Commit those alone as red, and show the failing names.
2. **The script.**
   - Run a local 10 s `tiff_ifd` chunk first, to see libFuzzer's exact
     `Done` and `stat::` lines.
   - Then write `chunk` and `summary`.
   - Show AC1: two chained local 10 s chunks, and the red proof.
3. **The workflows**, the CI job and the recipes. Then run
   `cargo test --test ci_layout --test release_layout --test fuzz_layout`.
4. **Docs:** `docs/fuzzing.md`, the README line, the toolchain brief and
   the CHANGELOG.
5. **Push the PR branch, then read CI once** (AC4), with one background
   `gh run watch <id> --exit-status`. Confirm that `fuzz-long` did not run
   on this push.
6. **The trials** (AC3):
   - push the same commit to `fuzz-long/trial-green`;
   - put a commit on `fuzz-long/trial-crash`, made from it, that adds
     `panic!` on every input in `fuzz/fuzz_targets/tiff_ifd.rs`;
   - wait for each with one background `gh run watch`, and read the
     summary job's log;
   - then delete both remote branches
     (`git push origin --delete fuzz-long/trial-green fuzz-long/trial-crash`)
     and the local ones.

   **The planted panic must never be on `spec/fuzz-24h`.**
7. **Full suite and gates** (AC5), on the commit you hand back.

## Stop and report

Stop and report, rather than working around it, if:
- a reusable workflow cannot pass artifacts between the five calls in one
  run, or `needs` between the calls does not chain. Fall back to lut-rs's
  five jobs only after reporting why;
- libFuzzer's output does not give a key the record needs;
- a trial run fails for a reason other than the planted panic;
- the trial runs would need more than 20 concurrent jobs, or queue for more
  than an hour;
- a fix seems to need any library, fuzz-target or `fuzz-smoke` change.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0` for tests, with `~/.cargo/bin` first in
  PATH.
- Fuzz runs locally as
  `PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly-2026-07-11 fuzz run ...`,
  because of the Homebrew cargo trap in the toolchain brief.
  `cargo-fuzz` 0.13.2 is installed.
- macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec084-build/`. Never `cd` to the main
  repository.
- Your local fuzz runs write to `fuzz/corpus/` and `fuzz/artifacts/`, which
  are git-ignored. Clean up only what you created.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified.
- Never kill a process you did not start, and leave none running.
- Never merge, mark the PR ready, enable auto-merge, or dispatch
  `fuzz-long` with `workflow_dispatch`.
- The full suite takes about 12 minutes, so run it in the background. **The
  last full-suite run must be on the exact commit you hand back.** If you
  commit after it, say so and say what that commit changes.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

- The 24 h run and its record (SPEC-085).
- Any change to the library, a fuzz target (except the trial-crash
  branch's throwaway commit) or `fuzz-smoke`.
- Corpus minimization.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#132"` and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section below:
   - the commits;
   - AC evidence for AC1–AC5: both trial run ids, durations and summary
     lines; the PR's CI run id and commit;
   - the 7 summary red proofs and the 8 guard red proofs, with the check
     each trips;
   - the gates, naming the commit the full suite ran on;
   - deviations from the spec;
   - the reflection.
3. Run `just advance-cycle SPEC-084 verify`, tick the build line of the
   spec's timeline, commit, and push `spec/fuzz-24h`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/fuzz-24h`, draft jysf/diamond-exif#132.
- **Completed at:** 2026-12-25
- **All acceptance criteria met?** yes.
- **Commits:** `a8061ce6` red (ci_layout checks, 8 red proofs, summary stub); `425edb3a` build (script, two workflows, CI job, recipes, docs, README, brief, CHANGELOG); a final handback commit (handoff, spec cycle, timeline; no code).
- **Red (a8061ce6):** 15 tests failed in `ci_layout` (the 5 new checks, red proofs 10-17, and the two script-job tests); `--red-proof` printed 7 `FAIL: ...: the summary passed` lines, with the control passing on the stub.
- **AC1:** `just fuzz-long-red-proof` passes (control of 13 clean targets, 7 cases red). Local chunks on an empty corpus: chunk 1 `fuzzed_seconds=11 runs=273128 new_units=1758 peak_rss_mb=475 corpus_start=0 corpus_end=506 result=clean`; chunk 2 from that corpus `corpus_start=506 corpus_end=860 result=clean`. A planted panic locally gave `result=crash crash_file=crash-da39a3ee...` and exit 1 (reverted).
- **AC2:** `cargo test --test ci_layout` 28 passed. Guard red proofs (each fails its own check, naming it, and the other four fuzz checks pass on the mutant): 10 target removed from chunk matrix (`fuzz-matrix`); 11 target added to Cargo.toml only (`fuzz-matrix`, names both matrices); 12 chunk-4 needs chunk-2 (`fuzz-chain`); 13 summary without always() (`fuzz-chain`); 14 `toolchain: nightly` (`fuzz-toolchain`); 15 cargo-fuzz without version (`fuzz-toolchain`); 16 default 17000 (`fuzz-timing`, 5 x 17000 = 85000); 17 cancel-in-progress true (`fuzz-concurrency`).
- **Summary red proofs (script `--red-proof`):** 1 crash in chunk 3 -> `tiff_ifd CRASH in chunk 3 (crash-0123abcd)`; 2 chunk 4 missing -> `jpeg_segments MISSING chunk 4 of 5`; 3 chain broken -> `audit CHAIN BROKEN: chunk 2 starts from 0 files, chunk 1 ended with 50`; 4 86,399 s -> `audit_render TOO FEW SECONDS: 86399 s fuzzed, 86400 s required`; 5 no fuzzed_seconds -> `cli_args BAD RECORD chunk 2: fuzzed_seconds missing`; 6 no records -> `rewrite_jpeg MISSING chunk 1 of 5`; 7 unknown target -> `not_a_target BAD RECORD chunk 1: not a target in fuzz/Cargo.toml`.
- **AC3:** trial-green run 51856777803, 13m15s, success; 13 lines such as `tiff_ifd clean, 305 s in 5 chunks, 2162394 runs, corpus 0 -> 1519 files, peak rss 463 MB` (305 s = 5 x 61 s). trial-crash run 51858587823, 13m20s, failure as planned: `tiff_ifd CRASH in chunk 1 (crash-da39a3ee5e6b4b0d3255bfef95601890afd80709)`, 12 other targets `clean ... in 5 chunks`, artifacts `crash-tiff_ifd-1` and `stats-tiff_ifd-1` uploaded, and tiff_ifd's chunks 2-5 had the Fuzz step skipped. Both remote branches and the local trial-crash branch are deleted; the planted panic was never on `spec/fuzz-24h`.
- **AC4:** PR CI run 51856727579 on `425edb3a`: success, including `rust / fuzz-long summary red proof (canned records)`. The push to `spec/fuzz-24h` started only CI and Process, not `fuzz-long`.
- **AC5:** full suite on `425edb3a` (`cargo test --all-features`, `DIAMOND_EXIF_REQUIRE_ORACLE=1`, `DIAMOND_EXIF_REQUIRE_CLI_FS=1`, 1.90.0): 2523 passed, 0 failed, 0 SKIP lines. Later commits change only handoff, spec and timeline markdown. `just lint` (with RUSTUP_TOOLCHAIN=1.90.0), `just lint-fuzz`, stable clippy `-D warnings`, `cargo fmt --check`, `just validate` and `shellcheck scripts/fuzz-long.sh` all pass; `actionlint` is clean on the three workflows.

### Cost self-report

- **Tokens (total):** null (the orchestrator records it)
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The reusable workflow computes the previous chunk number in a step (`steps.previous.outputs.number`), because expressions cannot subtract; inputs are still `chunk` and `seconds`.
  - Actions are `@v4` (checkout, upload, download), like `release.yml`, not lut-rs's pinned SHAs. GitHub warns they run on Node 24.
  - The `chunk` jobs' `seconds` use `inputs.chunk_seconds || '60'` in `with:` because the `env` context is not available there.
  - I added `fuzz-long-red-proof` to the existing `script_job_problems` check (so CI must keep running the red proof), not one of the 8 new proofs; existing `red_proof_9` still covers that check.
  - Summary lines have no prefix (as the spec shows). A chunk's `new_units` can exceed the corpus growth (libFuzzer counts replaced units); documented.
  - The unit tests of the script's `chunk` crash path were run locally with a temporary panic in `tiff_ifd` (reverted, artifact and corpus cleaned; my pre-existing local `fuzz/corpus/tiff_ifd` was moved aside and restored).
- **Follow-up work identified:** `fuzz-smoke` still uses unpinned `@nightly` and `cargo install cargo-fuzz --locked` (already a STAGE-021 follow-up). SPEC-085 runs the 24 h on main.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking. The spec's `chunk` was silent on the previous-chunk arithmetic and on the `env` context in `with:`; both are small GitHub expression limits.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — A pre-existing local `fuzz/corpus/` makes `corpus_start` non-zero in a local chunk run; the handoff only said to clean up what I created.

3. **If you did this task again, what would you do differently?**
   — Start the PR CI and the green trial together as I did, but run the full suite first so nothing contends for the cargo lock.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>
