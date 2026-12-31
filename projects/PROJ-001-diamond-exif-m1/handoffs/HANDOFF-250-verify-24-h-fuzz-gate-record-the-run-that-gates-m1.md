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
  id: HANDOFF-250
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-30
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-089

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
  status: completed # completed | blocked | rejected
  agent: claude-opus-5-6 # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved # verify handoffs: approved | punch-list | rejected
  basis: agent-result # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/fuzz-gate-run
  pr: "jysf/diamond-exif#138"
  completed_at: 2026-12-30 # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are null: the orchestrator records both from the agent result. The model that ran is claude-opus-5-6, not the to_agent prediction." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-250: Record the 24 h fuzz run that gates M1 (SPEC-089) (verify)

## Delegation Summary

The architect hands SPEC-089 to an independent verifier for **verify**.
You did not write this change. Judge it against the spec, not against the
builder's report. Return exactly one verdict:
- ✅ **approved**;
- ⚠ **punch list**: numbered, each with file:line and what would pass;
- ❌ **rejected**: the design is wrong, and why.

- **Branch:** `spec/fuzz-gate-run`, draft PR jysf/diamond-exif#138. The
  documents are in `1ca8c2e5`, and the architect rewrapped one sentence
  after it. Other commits are project records.
- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`.
  Use absolute paths. Never `cd` to the main repository.
- **Read first:** `AGENTS.md`, then the spec,
  `projects/PROJ-001-diamond-exif-m1/specs/SPEC-089-24-h-fuzz-gate-record-the-run-that-gates-m1.md`,
  then `git diff 1a4c753a -- docs CHANGELOG.md`.

## What to check

1. **The evidence, from GitHub, yourself.** Download run 52613892121's
   `stats-*` artifacts into a new, empty directory under
   `/private/tmp/claude-501/spec089-verify/`. Confirm that there are 65
   records, five for each of the 13 `[[bin]]`s of `fuzz/Cargo.toml`, and
   all `result=clean`. Add up each target's `fuzzed_seconds` with your own
   one-liner, not only the script. Each must be at least 86,400.
2. **AC1.** Run `scripts/fuzz-long.sh summary <dir> 5 86400` and `diff` it
   with the block in `docs/fuzzing.md`. Compare it with the run's own
   `summary` job log as well.
3. **The diff can fail.** Change one digit in a copy of the block and show
   that your comparison reports it.
4. **AC2.** Check every id, commit, date and count in the fifth-run and
   sixth-run paragraphs with `gh run view` and the jobs API. Confirm that
   the fifth run had no crash artifact, and that the text does not claim a
   proven cause.
5. **AC3.** The lost-job policy is there, says what rule 3 says, and does
   not contradict the rest of the document ("The 24 h run", "Reading the
   summary").
6. **AC4.** The code that passed is the code that merges:
   `git diff 1a4c753a -- src fuzz tests scripts .github Cargo.toml Cargo.lock`
   is empty. The run's `headSha` is the full SHA of `1a4c753a`.
7. **Other documents.** Search `README.md`, `docs/`, `guidance/` and
   `AGENTS.md` for text that this run makes false (for example, that no
   24 h run has passed). Report what you find.
8. **Gates:** `just validate`, `./scripts/gate-audit.sh` and
   `cargo test --test ci_layout`. List every run on the branch tip once
   with `gh run list --commit <sha>`. Do not poll or wait.

## Housekeeping

- Put `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"` in
  every shell call.
- Change nothing in the worktree except this handoff's handback.
- Never run a bare `git stash`, commit `decisions/INDEX.md`, or kill a
  process you did not start.
- Never merge, mark the PR ready, or dispatch or cancel a workflow.
- End the commit message with a `Co-Authored-By: Claude <model>
  <noreply@anthropic.com>` line naming the model you are.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent` (the model that
   ran), `verdict`, `basis: agent-result`, `branch`,
   `pr: "jysf/diamond-exif#138"` and `completed_at`. Leave `tokens_total`
   and `duration_minutes` null, with a note that the orchestrator records
   both.
2. Fill the `## Handback` section: the verdict on its own line, the
   evidence for each check, and a punch list if there is one.
3. Commit the handoff alone and push. Do not run `advance-cycle`.

---

## Handback

✅ **APPROVED** at `6b1d3b60` (documents as of `a7b22d4b`).

One part of AC4 was still open when I looked: CI run 52912103769 on `6b1d3b60`
was in progress. CI must be green on the final tip before merge.

### Evidence

1. **The evidence.** `gh run download 52613892121 -p 'stats-*'` into a new
   directory gave 65 records: chunks 1 to 5 for each of the 13 `[[bin]]`s of
   `fuzz/Cargo.toml`, all `result=clean` and `requested_seconds=17280`. My own
   awk sum of `fuzzed_seconds` is 86,405 for 12 targets and 86,407 for
   `exif_block`. The run is attempt 1, `success`, with all 66 jobs `success`.
2. **AC1: met.** `scripts/fuzz-long.sh summary <dir> 5 86400` exits 0. Its 13
   lines equal the new block in `docs/fuzzing.md` (`cmp`), and the block equals
   the 13 lines in the run's `summary` job log (`diff`).
3. **The diff can fail.** With `1362671186` changed to `1362671187` in a copy
   of the block, `diff` reports line 5 and exits 1. At `1a4c753a` the document
   does not mention 52613892121 (0 matches).
4. **AC2: met.** Times are UTC.
   - Fifth run, 52445438359: created 2026-12-29T04:01:11Z at `1a4c753a`,
     conclusion `cancelled`. Of 66 jobs, 64 succeeded, one was cancelled
     (`cli_args` chunk 2) and one failed (`summary`).
   - The cancelled leg ran from 09:26:12 to 15:01:13. Its annotation says "The
     job has exceeded the maximum execution time of 5h30m0s". Its log is a 404
     (`BlobNotFound`), and `Fuzz` was still `in_progress` with the uploads
     `pending`.
   - Its artifacts are 61 stats and 61 corpus, with no `crash-*`. Judging the
     61 records again gives 12 clean targets (86,405 s, `exif_block` 86,410 s)
     and `cli_args MISSING` for chunks 2 to 5, as in the job log. The logs of
     chunks 3 to 5 each warn that there is no stats record and the chunk does
     not run.
   - Sixth run, 52613892121: created 2026-12-29T21:06:49Z at `1a4c753a`,
     finished 2026-12-31T05:40:46Z.
   - The text says "The cause is not proven" and offers a lost runner only as
     the best fit. The placeholder is gone.
5. **AC3: met.** The paragraph in "The policy after a crash" says what rule 3
   says. It agrees with "The 24 h run" (a chunk with no record before it fuzzes
   nothing) and "Reading the summary" (`MISSING` is red).
6. **AC4, the code: met.** `git diff --exit-code 1a4c753a -- src fuzz tests
   scripts .github Cargo.toml Cargo.lock` exits 0. The run's `headSha` is
   `1a4c753a7e951079f41156d7b4e296adb9bbc0da`, which is also `origin/main`.
7. **Other documents.** I searched `README.md`, `AGENTS.md`,
   `GETTING_STARTED.md`, `docs/` and `guidance/` with grep and found nothing
   that this run makes false. Outside those, STAGE-021 line 87 says "No recipe
   and no record exists for a 24 h run". It is in that stage's list of
   conditions before the work, so it needs no edit.
8. **Gates.** `just validate`, `./scripts/gate-audit.sh` and
   `cargo test --test ci_layout` (28 passed) all exit 0. On `6b1d3b60`, listed
   once: Process 52912103788 `success`, CI 52912103769 `in_progress`.

### Execution notes

- **Branch / PR:** `spec/fuzz-gate-run`, jysf/diamond-exif#138 (draft)
- **Completed at:** 2026-12-30
- **All acceptance criteria met?** AC1 to AC3 yes. AC4 yes except CI, which was
  still running.
- **Not checked:** the spec's 300 s local run of `cli_args`. It is not cited in
  `docs/fuzzing.md`.

### Cost self-report

- **Tokens (total):** null; the orchestrator records it from the agent result
- **Estimated USD:** null
- **Duration (minutes):** null; the orchestrator records it
- **Source of the number:** agent result

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Note, not a punch-list item:** STAGE-021 line 142 still lists SPEC-089 as
  "(build)" while the spec is in verify. Ship can correct it.
- **Follow-up work identified:** none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — `fuzz-target-per-surface` is the rule this record satisfies, and the
   spec's `references.constraints` is empty.

3. **If you did this task again, what would you do differently?**
   — Nothing; the records and the jobs API settle every claim.
