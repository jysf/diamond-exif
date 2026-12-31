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
