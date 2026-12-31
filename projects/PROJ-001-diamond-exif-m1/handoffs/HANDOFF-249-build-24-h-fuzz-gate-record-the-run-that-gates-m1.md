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
  id: HANDOFF-249
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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

# HANDOFF-249: Record the 24 h fuzz run that gates M1 (SPEC-089) (build)

## Delegation Summary

The architect hands SPEC-089 to an implementer for **build**. It is a
documentation change to two files. Read `AGENTS.md`, then the whole spec
(`projects/PROJ-001-diamond-exif-m1/specs/SPEC-089-24-h-fuzz-gate-record-the-run-that-gates-m1.md`).
"Measured at design" and "The rule" are binding.

- **Branch:** `spec/fuzz-gate-run`. **Draft PR:** jysf/diamond-exif#138,
  already open. Do not open another or mark it ready.
- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`.
  Use absolute paths. Never `cd` to the main repository.

## Work order

1. **Get the records.** Download them into a new, empty directory under
   `/private/tmp/claude-501/spec089-build/`:
   `gh run download 52613892121 -p 'stats-*' -D <dir>`. There must be 65
   `.stats` files.
2. **Judge them.** `./scripts/fuzz-long.sh summary <dir> 5 86400 > judge.txt`
   (in the scratch directory) must exit 0 with 13 lines.
3. **Edit `docs/fuzzing.md`:**
   - In "The run that gates M1", after the paragraph on the fourth run,
     add a paragraph on the fifth run (rule 1).
   - Replace the placeholder (the last paragraph, in italics) with the
     sixth run (rule 2) and one `text` block holding `judge.txt`,
     unchanged.
   - In "The policy after a crash", add the lost-job paragraph (rule 3).
   - Match the surrounding style: plain sentences, wrapped at about 100
     columns, run ids and commits as the other paragraphs give them.
4. **CHANGELOG:** one line at the top of "Added" under Unreleased.
5. **Check the ACs.** For AC1, extract the new block from the document
   and `diff` it with `judge.txt`. Check each fact with `gh run view`.
6. Run `just validate`, `./scripts/gate-audit.sh` and
   `cargo test --test ci_layout`. The full suite is not needed locally,
   because no code changes and CI runs it.
7. Commit the documents, fill the handback, run
   `just advance-cycle SPEC-089 verify`, add a ticked build line to the
   spec's timeline, commit and push. Then list every run on that commit
   once with `gh run list --commit <sha>`. Do not poll or wait.

## Stop and report

Stop if the judge's lines differ from the spec's, if a fact in the spec
does not match GitHub, or if anything seems to need a change outside
`docs/fuzzing.md`, `CHANGELOG.md` and the project's own records.

## Housekeeping

- Put `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"` in
  every shell call.
- Never run a bare `git stash`, commit `decisions/INDEX.md`, modify
  `fuzz/Cargo.lock`, or kill a process you did not start.
- Never merge, enable auto-merge, or dispatch or cancel a workflow.
- End commit messages with
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`,
   `basis: agent-result`, `branch`, `pr: "jysf/diamond-exif#138"` and
   `completed_at`. Leave `tokens_total` and `duration_minutes` null, with
   a note that the orchestrator records both.
2. Fill the `## Handback` section: the commits, the evidence for each AC,
   the runs on the commit, deviations, and the reflection.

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
