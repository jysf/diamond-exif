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
  id: HANDOFF-156
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-060

project:
  id: PROJ-001
  stage: STAGE-020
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

# HANDOFF-156: HEIC box walker (SPEC-060) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-060 to an independent `claude-opus-5-5` for round 2 of verify, on PR #105, branch `chore/spec-060-heic-box-walker`. You did not build this and did not run round 1. Review cold.

- **Round 1** (HANDOFF-154, at `d7782fc`) returned ⚠ PUNCH LIST with 3 items:
  1. (M) A `uuid` box too small for its user type, placed before `meta`, ended the walk. ExifTool reads past it.
  2. (S) The first `idat` won; ExifTool uses the last.
  3. (S) The `iloc` loop kept recording after a halt.

  There were also five wording nits.
- **The orchestrator** reworded DEC-025 clarifications 2 and 5 and added 10 (commit `b034344`), then added a note to clarification 2 on a `uuid` box of `size` 0 (this round's commit).
- **Fix round** (HANDOFF-155): red `4054b69`, green `13cc3b1`, handback `1420c97`.

This round is scoped: check that round 1's items are closed and that nothing regressed. Round 1's evidence (HANDOFF-154's Handback) covers the rest at `d7782fc`. Check that the code change since then is limited to the three items and the doc nits. You make no code changes and return one verdict.

## Context the Receiving Agent Needs

Read:
- HANDOFF-154's Handback (round 1) and HANDOFF-155's Handback (the fix);
- DEC-025, especially clarifications 2, 5 and 10;
- the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-060-*-full-boxes.md`;
- `AGENTS.md` §15, "During verify".

### What to check

1. **The diff is what it claims.** Check `git diff d7782fc HEAD -- src fuzz tests`. Any change outside the three items, their tests, the new seed and the doc nits is a finding.
2. **Item 1.**
   - Build `uuid` boxes of `size` 8, 12, 16 and 23, and of `largesize` 16 and 24, each placed before `meta`. In each, the walker reads `meta` and its items, and ExifTool 13.55 reads GPS, Artist and XMP. Confirm both yourself.
   - `size` 2 to 7 and `largesize` below 16 stay `BadBoxSize`, for `uuid` and for `free`. Measure ExifTool on one of each.
   - The model's rule is restated, not copied.
   - The new seed `uuid-size-16-before-meta` is pinned and equals its builder.
   - Check the `size` 0 `uuid` note in clarification 2 against the code.
3. **Item 2.**
   - Last `idat` wins in walker, model and doc, with first-wins kept for `hdlr`, `pitm` and `ipma`.
   - Rebuild a two-`idat` and a three-`idat` file with Exif under construction method 1, and confirm against ExifTool.
4. **Item 3.**
   - Every table loop checks the halt: `iloc` entries and extents, `iinf` children, `iref` children.
   - Plant a removed halt check in each loop in a scratch clone. Each must fail a named test, or the model must catch it.
   - The test's counts are correct and explained.
5. **Mutants.** Re-form the fix round's three mutants and confirm each is killed. Add two of your own:
   - `uuid` small-size framing applied to `free` too;
   - halt ignored in `iref`.
6. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`;
   - a 60 s `heic_boxes` smoke;
   - `gh pr checks 105`.

   `fuzz/Cargo.lock` and every other seed directory are unchanged against `origin/main`.

### Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: run it, never read its source, never pass `-m`.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- Scratch work goes under `/private/tmp/claude-501/spec060-verify2/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence in this file's `## Handback`. Wording-only nits go under "nits".

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `verdict`, `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch, with the message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence for each check.

## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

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
