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
  id: HANDOFF-238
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

# HANDOFF-238: 24 h fuzz on GitHub Actions: five chained chunks per target, a stats record, a summary judge (SPEC-084) (re-verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-084 to `claude-opus-5-5`
(verifier) to **re-verify** the fix for HANDOFF-237's punch list. You did
not build or fix this. Return exactly one verdict: ✅ APPROVED (at a commit
SHA), ⚠ PUNCH LIST, or ❌ REJECTED.

- **Branch:** `spec/fuzz-24h`, draft PR jysf/diamond-exif#132.
  - The fix is `aaeeaf2e`. Before it, `425edb3a` was the last code commit,
    and HANDOFF-237 verified it with a punch list.
  - The orchestrator pushed `aaeeaf2e` to the throwaway branch
    `fuzz-long/trial-green-2` (run 51861549711) to check the push path
    after the seconds-expression change. The orchestrator deletes that
    branch.
- **Read first:**
  1. HANDOFF-237's `## Handback` (the punch list), in
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-237-*.md`;
  2. `git show aaeeaf2e`;
  3. the spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-084-24-h-fuzz-on-github-actions-five-chained-chunks-per-target-a.md`.

## The fix

1. **`gate-audit [unguarded-grep]`** at `scripts/fuzz-long.sh:337`: the red
   proof's control count is now `grep -c ' clean, ' || true`.
2. **An empty target list** now fails `summary` with
   `no [[bin]] names read from fuzz/Cargo.toml`. The orchestrator showed it
   red on a scratch copy, with `name="x"` lines and an empty record
   directory: exit 1. Before the fix, it exited 0.
3. **The dispatch footgun the verifier found.** An empty `chunk_seconds`
   used to fall back to 60 s, against a 300 s requirement, and go green.
   The seconds expression is now
   `${{ github.event_name == 'push' && '60' || inputs.chunk_seconds }}`
   wherever it appears. A push still gets 60. A dispatch passes its input
   as given, so an empty one fails the number checks.
4. **`docs/fuzzing.md`**: after a crash, only the next chunk finds a record
   that is not clean; the chunks after it find none.
5. **HANDOFF-236**: two unfilled template questions are removed.

## What to check

1. **Each fix does what it says, and can fail:**
   - `./scripts/gate-audit.sh` passes;
   - `just fuzz-long-red-proof` passes;
   - redo the empty-list proof on a scratch copy (set `FUZZ_CARGO_TOML` to
     a file with no readable names);
   - read the new expression in every place it appears (`env` and the five
     `seconds:` inputs).
2. **The expression on each path.**
   - A `push` gives `'60'`.
   - A `workflow_dispatch` with the default gives `'17280'`, so the
     summary requires 86,400.
   - A dispatch with `chunk_seconds` empty or non-numeric makes both
     `scripts/fuzz-long.sh chunk` and the summary's number check fail
     loudly, and goes red, never green. Say which step fails first.
   - Read GitHub's `a && b || c` semantics for the case where `b` is
     falsy (`'60'` is not).
3. **The push path still works.** Read run 51861549711 once with
   `gh run view`; do not poll. If it has finished, check for 13 `clean`
   lines with `305 s in 5 chunks`. If it has not, say so and judge from
   the rest.
4. **Nothing else changed.** `git diff 425edb3a..aaeeaf2e` touches only
   `scripts/fuzz-long.sh`, `.github/workflows/fuzz-long.yml`,
   `docs/fuzzing.md` and process files.
5. **Gates:**
   - `cargo test --test ci_layout` (28), `--test fuzz_layout` and
     `--test release_layout`;
   - `shellcheck scripts/fuzz-long.sh`;
   - `actionlint` on the workflows;
   - `just validate`;
   - the PR's CI and Process runs on `aaeeaf2e` or later, read once.

## Housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`
  with absolute paths. Make scratch copies in
  `/private/tmp/claude-501/spec084-reverify/`, and mutate only copies.
- **Change no code.** Commit only this handoff's handback, on
  `spec/fuzz-24h`, then push.
- Never dispatch `fuzz-long`. Push no other branch, and do not delete
  `fuzz-long/trial-green-2`: the orchestrator does that.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`.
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
2. Fill the `## Handback` section with the verdict, the commit, the
   evidence for each check, and the reflection.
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
