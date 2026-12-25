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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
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

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>
