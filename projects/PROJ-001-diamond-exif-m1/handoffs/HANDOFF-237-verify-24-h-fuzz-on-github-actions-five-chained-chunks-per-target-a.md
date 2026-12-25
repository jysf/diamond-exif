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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/fuzz-24h
  pr: "jysf/diamond-exif#132"
  completed_at: 2026-12-25         # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are null: the orchestrator records both from the task notification. Verdict at 7daf2ec1 (last code commit 425edb3a)." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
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

*Filled in by the receiving agent (claude-opus-5-5, verifier).*

### Execution notes

- **Branch / PR:** `spec/fuzz-24h`, draft jysf/diamond-exif#132 (left draft, not merged).
- **Completed at:** 2026-12-25
- **All acceptance criteria met?** No. AC1, AC2, AC3 and AC5 hold. AC4 does not: CI is green, but the
  PR's other required workflow, `Process`, is red on `425edb3a`, `d3812ade` and `7daf2ec1`. The build
  handback reported CI only.
- **For `verify`:** ⚠ PUNCH LIST, at `7daf2ec1` (last code commit `425edb3a`).

### Punch list

1. **`scripts/fuzz-long.sh:337`, an existing guard is red (blocking).** `Process` / `cost-capture audit`
   / `gate-audit` fails with `scripts/fuzz-long.sh:337 [unguarded-grep]`. Locally,
   `./scripts/gate-audit.sh` gives rc=1 with the same finding. The grep is
   `"$(printf '%s\n' "${out}" | grep -c ' clean, ')"` inside the control check.
   - **Fix:** change it to `"$(printf '%s\n' "${out}" | grep -c ' clean, ' || true)"`.
   - **Tested on a scratch copy of `scripts/`:** gate-audit then passes (13 scripts, no finding),
     and `--red-proof` still passes.
   - **Then:** confirm that `Process` is green on the PR.
2. **`scripts/fuzz-long.sh:164-166`, a vacuous pass in `summary`.** When `targets()` reads no names
   from `fuzz/Cargo.toml`, `summary` prints nothing and exits 0 on an empty directory. The awk
   wants `name = "x"` with spaces, so `name="x"` is enough to cause this. Reproduced with
   `FUZZ_CARGO_TOML=<a [[bin]] with name="tiff_ifd">` and an empty dir: no output, rc=0.
   - **Why it is not blocking:** in the workflow, every `chunk` would then reject its target, so the
     chunk jobs would fail and the summary's "A chunk job failed" step would turn red. CI's
     `--red-proof` would also fail on its first case.
   - **Fix:** after `list="$(targets | tr '\n' ' ')"`, add
     `if [ -z "${list// /}" ]; then echo "fuzz-long: no [[bin]] names read from ${CARGO_TOML}" >&2; return 1; fi`.
   - **Optional:** add a red-proof case for it.
3. **`projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-236-*.md:250-255`, cosmetic.** The template's
   reflection questions 2 and 3 are left unfilled after the answered ones. **Fix:** delete those
   six lines.

### Evidence per check

**1. Will the workflows run a real 24 h run correctly?** Yes, as far as reading and the trials can
show it.

- **Chaining**
  - `chunk-N` passes `chunk: N` and `seconds: ${{ inputs.chunk_seconds || '60' }}`
    (`fuzz-long.yml:41-78`). `chunk-N` needs `chunk-(N-1)` and runs `if: ${{ !cancelled() }}`.
  - `fuzz-chunk.yml:44-48` computes `number=$((CHUNK - 1))`. Both downloads use
    `stats-<t>-<number>` and `corpus-<t>-<number>`, with no `run-id`, so they come from the same
    run.
  - Trial-green chunk 4 (exif_block) log: `name: stats-exif_block-3`,
    `name: corpus-exif_block-3`, then `INFO: 1143 files found in fuzz/corpus/exif_block`.
  - A missing record, a record not `result=clean`, or an empty corpus sets `run=false`. That
    target writes no record, and the other legs are untouched (`fail-fast: false`).
- **Dispatch**
  - With the default, `inputs.chunk_seconds` is `'17280'`, so each chunk gets 17280. The summary
    gets `5 * CHUNK_SECONDS` = 86400, from the same expression at workflow `env` level
    (`fuzz-long.yml:29,106`). lut-rs's full run proved this expression on a dispatch.
  - **The silent 60 s case:** a dispatch with an empty `chunk_seconds` (for example
    `-f chunk_seconds=`) falls back to `'60'`. The summary then requires only 300 s and goes
    green, with lines that say `305 s in 5 chunks`.
  - A small value, such as `-f chunk_seconds=60`, is also judged against itself.
  - `'0'` means libFuzzer runs with no time limit, so every chunk is killed at 330 min. That
    fails loudly, as MISSING.
  - Advisory for SPEC-085:
    - in the first minutes, check that a chunk-1 leg's log shows `-max_total_time=17280`;
    - accept only summary lines that show ≥ 86400 s.
- **Time**
  - Trial step timings over 65 legs per run:
    - set up job 0–5 s;
    - checkout 0–5 s;
    - nightly install 6–11 s;
    - `cargo install cargo-fuzz` 13–22 s;
    - Fuzz step 82–109 s for 60 s, so the ASan build is about 25–48 s;
    - uploads 0–4 s;
    - whole leg ≤ 154 s.
  - A 17,280 s chunk is therefore about 17,281 s of fuzzing plus 2–5 min, or about 4 h 50 m to
    4 h 53 m. The extra minutes allow for zipping and moving a corpus of tens of thousands of files.
  - The margin is about 37–40 min to `timeout-minutes: 330` and about 67–70 min to GitHub's 6 h
    limit. This matches lut-rs's 4 h 49 m to 4 h 50 m.
  - The whole run is about 5 × 4.85 h ≈ 24.3 h, because every chunk waits for the slowest leg
    of the one before.
- **Artifacts**
  - Names are `stats|corpus|crash-<t>-<chunk>`, unique. Retention: corpus 7 days (outlives
    25 h), stats and crash 30 days.
  - From chunk 2 on, the corpus is never empty: the downloaded corpus is in the directory.
  - A chunk-1 corpus can be empty only if libFuzzer added no unit in 4.8 h. That fails loudly
    (chunk 2 skips, then MISSING), never green. In both trials every target added units within
    60 s; the smallest was heic_boxes, 1029 files after 5 chunks.
  - Trial-crash artifact count: 122 = 130 − 4 stats − 5 corpus (tiff_ifd 1–5) + 1 crash.
- **Concurrency and triggers**
  - `group: fuzz-long-${{ github.ref }}`, with `cancel-in-progress: false`.
  - The triggers are only `workflow_dispatch` and `push` to `fuzz-long/**`.
  - `gh run list --workflow fuzz-long.yml` shows only the two trial runs. The pushes of
    `425edb3a`, `d3812ade` and `7daf2ec1` to `spec/fuzz-24h` started only CI and Process.
- **Actions at `@v4`**
  - DEC-028 covers toolchains only: `dtolnay/rust-toolchain@master` with `nightly-2026-07-11`,
    and the red-proof job uses `${{ env.RUST_STABLE }}`.
  - `every_toolchain_use_is_an_allowed_pinned_form` passes.
  - Runners force the `@v4` actions onto Node 24 and warn about it. The trials worked
    regardless.
  - The only existing guard broken is gate-audit (punch item 1).
- **Advisory, resource limits**
  - The run uses libFuzzer's default `-rss_limit_mb=2048` (the smoke's flags, as the spec
    decided). Peak RSS at 60 s was already up to 815 MB (rewrite_jpeg).
  - An OOM, a slow unit or a leak exits non-zero and writes `oom-`/`timeout-`/`leak-` with the
    same `Test unit written to` line. The record then says `result=crash`, and the summary says
    `CRASH (oom-...)`.
  - That is loud and correctly attributed, but `docs/fuzzing.md` could say that the prefix
    tells which.

**2. The script**

- **`just fuzz-long-red-proof`** passes. The control of 13 clean targets passes, and all 7 cases
  fail with the expected lines (same text as the build handback).
- **Vacuous-pass review of `summary`:**
  - zero records: every target prints MISSING, rc≠0;
  - target list read wrongly: punch item 2;
  - non-numbers: every key must match `^[0-9]+$`, otherwise BAD RECORD (line 204), and values
    are compared numerically (`+0`);
  - `chunks` and `required` are validated;
  - chunk ≥ 6 or 0: BAD RECORD, "chunk is not a number from 1 to 5" (line 186), and the
    target is failed;
  - duplicate records: BAD RECORD;
  - `corpus_start` of chunk 1: not checked. That is harmless, because a fresh runner starts at
    0 (both trials show `corpus 0 -> ...`) and the line prints it.
- **`chunk` parsing**
  - `Done N runs in S second(s)` and the `stat::` lines are read by field.
  - A clean exit that lacks any field writes no record and exits 1, so it fails loudly.
  - A non-zero exit (crash, OOM, timeout, leak, or a build failure) writes `result=crash`,
    missing fields as 0, and `crash_file` from `Test unit written to` (or `none`). Then it
    returns the status.
  - A job killed at `timeout-minutes` writes no record, which the summary reports as MISSING.
- **Local runs** (my `fuzz/corpus/tiff_ifd` held 705 files beforehand)
  - Chunk 1, 10 s: `fuzzed_seconds=11 runs=188483 new_units=106 peak_rss_mb=442 corpus_start=705 corpus_end=799 result=clean`,
    with every key present.
  - Chunk 2 from that corpus: `corpus_start=799 corpus_end=905 result=clean`.
  - Restored exactly: the directory was copied aside beforehand and put back. The SHA-1 digest of
    the sorted file shasums is the same before and after (`704aed21…`, 705 files).
    `fuzz/artifacts/tiff_ifd` is still empty, and no fuzz process is left.

**3. The guard**

- `cargo test --test ci_layout`: 28 passed.
- Red proofs 10–17 each mutate a copy. `fuzz_red` requires the named check to fail with each
  needle, and every other fuzz check to pass.
  - 10: fuzz-matrix;
  - 11: fuzz-matrix, naming both `fuzz-chunk.yml's matrix lacks` and `fuzz-smoke's matrix lacks`;
  - 12, 13: fuzz-chain;
  - 14, 15: fuzz-toolchain;
  - 16: fuzz-timing, naming 17000 and 85000;
  - 17: fuzz-concurrency.
- `fuzz_matrix_problems` compares sets in both directions (lacks, extra, twice) against
  `fuzz_bins` of `fuzz/Cargo.toml`, for `fuzz-chunk.yml` and for `ci.yml`'s `fuzz-smoke` job.

**4. The trials (AC3)**

- **Green, 51856777803** (push, `fuzz-long/trial-green`, `425edb3a`): success in 13 m 15 s.
  - 13 lines, each `clean, 305 s in 5 chunks`, for example
    `tiff_ifd clean, 305 s in 5 chunks, 2162394 runs, corpus 0 -> 1519 files, peak rss 463 MB`.
- **Crash, 51858587823** (push, `fuzz-long/trial-crash`, `0742943d`): failure in 13 m 20 s.
  - `tiff_ifd CRASH in chunk 1 (crash-da39a3ee5e6b4b0d3255bfef95601890afd80709)`, from a panic
    at `fuzz_targets/tiff_ifd.rs:196:5`.
  - The other 12 targets are all `clean, 305 s in 5 chunks`.
  - tiff_ifd's chunks 2–5 ran no install or Fuzz step.
    - Chunk 2 warned `chunk 1 did not end clean`.
    - Chunks 3–5 warned `no stats record from chunk N-1`.
  - Artifacts `crash-tiff_ifd-1` (226 B) and `stats-tiff_ifd-1` exist. The summary also failed on
    "A chunk job failed".
- No `fuzz-long/*` branch remains, locally or on origin.

**5. Docs**

- `docs/fuzzing.md` matches the workflows and the script on these points:
  - the chain;
  - the carry rule;
  - the record keys;
  - the summary lines;
  - retention;
  - triggers;
  - the reproduce command;
  - the policy: a crash becomes a fix spec with the input as a seed, then **every** target reruns;
  - an empty `## The run that gates M1`.
- One small inaccuracy in wording: line 45 says that the later chunks "find a record that is not
  `result=clean`". Only the next chunk does; chunks after it find no record. The behaviour is the
  same.

**6. Gates** (`RUSTUP_TOOLCHAIN=1.90.0`, `~/.cargo/bin` first)

- Passed:
  - `just lint`;
  - `just lint-fuzz`;
  - `cargo +stable clippy --all-targets --all-features -- -D warnings`;
  - `cargo fmt --check`;
  - `just validate` (85 artifacts);
  - `shellcheck scripts/fuzz-long.sh`;
  - `actionlint` on `fuzz-long.yml`, `fuzz-chunk.yml` and `ci.yml`.
- **Failed:** `./scripts/gate-audit.sh` (punch item 1).
- PR CI 51856727579 on `425edb3a` is success. Process 51856727672 on `425edb3a` is **failure**.
- The full suite was not rerun: nothing puts the builder's 2523-passed run in doubt, and the
  later commits are markdown only.

**7. Decision drift**

- `just decisions-audit --changed` is advisory and lists DEC-001, 004, 007, 024, 027 and 028.
- DEC-028 holds: only the two allowed toolchain forms are used. DEC-004 holds: `fuzz/` stays its
  own graph, and `fuzz/Cargo.lock` is untouched. The others are touched only through shared files
  (ci_layout, ci.yml, README, CHANGELOG), with no conflict.

### Cost self-report

- **Tokens (total):** null. The orchestrator records it from the task notification.
- **Estimated USD:** null
- **Duration (minutes):** null. The orchestrator records it.
- **Source of the number:** harness report (the orchestrator's)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none found beyond those the build declared. All of them are sound:
  - the previous-chunk number computed in a step;
  - `inputs.chunk_seconds || '60'` in `with:`;
  - `@v4` actions.
- **Follow-up work identified:**
  - SPEC-085:
    - check that the chunk-1 log shows `-max_total_time=17280` early;
    - read the summary for ≥ 86400 s;
    - treat an `oom-`/`timeout-` CRASH as a resource finding.
  - Optional: a red-proof case for a `fuzz/Cargo.toml` that yields no target names.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. "PR CI is green" in AC4 does not say whether the `Process` workflow counts.
   It runs on every PR and was red, and the build handback reported only CI.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The gate-audit (SPEC-023, AGENTS.md §16 rule 3) applies to every new `scripts/*.sh`.
   Build handoffs that add a gate script should list `just gate-audit` among the gates.

3. **If you did this task again, what would you do differently?**
   — List every workflow run on the PR head (`gh run list --branch`) first, before reading the
   code. That is how the red `Process` showed up.
