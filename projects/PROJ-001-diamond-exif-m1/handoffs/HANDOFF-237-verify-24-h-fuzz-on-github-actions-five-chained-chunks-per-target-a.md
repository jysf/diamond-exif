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
  id: HANDOFF-237
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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

# HANDOFF-237: 24 h fuzz on GitHub Actions: five chained chunks per target, a stats record, a summary judge (SPEC-084) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-084 to `claude-opus-5-5`
(verifier) for **verify**. You did not build this. Review it cold. Return
exactly one verdict: ✅ APPROVED (at a commit SHA), ⚠ PUNCH LIST, or
❌ REJECTED.

- **Branch:** `spec/fuzz-24h`, draft PR jysf/diamond-exif#132.
  - The build is `a8061ce6` (red), `425edb3a` (build, the last code commit)
    and `d3812ade` (the handback).
  - PR CI ran on `425edb3a` as run 51856727579.
  - Trial runs: 51856777803 (green) and 51858587823 (planted `tiff_ifd`
    panic). Their branches are deleted, but the runs and their logs
    remain.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-084-24-h-fuzz-on-github-actions-five-chained-chunks-per-target-a.md`;
  3. the build handoff's handback,
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-236-*.md`. Treat
     its claims as claims to check;
  4. `git diff 405da342..d3812ade`;
  5. for comparison only, **read-only**: lut-rs's
     `.github/workflows/fuzz-long.yml` in
     `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/lut-rs`.

## What to check

1. **The workflows will do a real 24 h run correctly.** The real run
   (SPEC-085) costs a day, so find its failure modes now.
   - **Chaining.** Each `chunk-N` calls `fuzz-chunk.yml` with the right
     `chunk` and `seconds`. Each downloads exactly `stats-<t>-<N-1>` and
     `corpus-<t>-<N-1>` of **the same run**. Check the computed previous
     chunk number. A crash or a missing record stops only that target's
     chain.
   - **Dispatch.** `seconds` is `inputs.chunk_seconds || '60'`. Confirm
     that a `workflow_dispatch` with the default sends 17280 to every
     chunk, and that the summary's required seconds is 5 × that value.
     Read the expression for a case where a dispatch would silently fuzz
     60 s.
   - **Time.** 17,280 s of fuzzing plus setup must fit
     `timeout-minutes: 330`. lut-rs measured 4 h 49 m to 4 h 50 m. Here,
     setup includes `cargo install cargo-fuzz --version 0.13.2 --locked`
     and up to 1331 seeds. Read the trial jobs' step timings, and estimate
     the margin.
   - **Artifacts.** The names are unique per target and chunk. Check the
     retention (corpus 7 days, which must outlive a 25 h run), and that
     the corpus upload is not empty when fuzzing found nothing new.
   - **Concurrency.** `cancel-in-progress: false`, and a push to
     `spec/fuzz-24h` or `main` does not start the workflow (check the
     triggers).
   - **Actions at `@v4`.** The spec did not require pinned SHAs. Note
     anything that breaks DEC-028 (toolchains only) or an existing guard.
2. **The script (`scripts/fuzz-long.sh`).**
   - Run `just fuzz-long-red-proof`.
   - Read `summary` for a way to pass vacuously:
     - zero records;
     - a target list read wrongly from `fuzz/Cargo.toml`;
     - a non-number compared as a string;
     - `corpus_start` of chunk 1 not checked;
     - records for chunks 6 and above ignored.
   - Read `chunk`'s parsing of libFuzzer's `Done` and `stat::` lines, and
     what happens if a line is absent: a timeout or out-of-memory (OOM)
     exit, which libFuzzer reports differently from a crash.
   - Run one local 10 s `tiff_ifd` chunk yourself, then restore
     `fuzz/corpus/tiff_ifd` exactly as you found it.
3. **The guard (`tests/ci_layout.rs`).**
   - `cargo test --test ci_layout` passes 28.
   - Each of red proofs 10–17 mutates the text, fails its own check, and
     passes the other fuzz checks.
   - The matrix check compares sets with `fuzz/Cargo.toml`'s `[[bin]]`
     names, for both `fuzz-chunk.yml` and `fuzz-smoke`.
4. **The trials (AC3).** Read both runs with `gh run view`:
   - the summary lines;
   - in the crash run, that `tiff_ifd`'s chunks 2–5 fuzzed nothing, that
     its crash artifact exists, and that the other 12 targets are clean.
5. **Docs.** `docs/fuzzing.md` is accurate against the workflow and the
   script, including the crash policy (every target reruns) and the empty
   `## The run that gates M1` section.
6. **Gates:**
   - `just lint`, `just lint-fuzz`;
   - `cargo +stable clippy --all-targets --all-features -- -D warnings`;
   - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`;
   - `just validate`;
   - `shellcheck scripts/fuzz-long.sh`;
   - `actionlint`, if installed.

   You need not rerun the full suite unless something puts the builder's
   run in doubt.
7. **Decision drift:** `just decisions-audit --changed`.

## Housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- Local fuzzing:
  `PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly-2026-07-11 fuzz run ...`.
- macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`
  with absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec084-verify/`.
- **Change no code.** Commit only this handoff's handback, then push.
- **Never dispatch `fuzz-long`, and push no branch other than
  `spec/fuzz-24h`.**
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified.
- Never kill a process you did not start, and leave none running.
- Never merge or mark the PR ready.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `verdict`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#132"` and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section:
   - the verdict and its commit;
   - the evidence for each check;
   - for a punch list, each item with its file, line and fix;
   - the reflection.
3. Commit and push. Do not advance the spec's cycle.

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
