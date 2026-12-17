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
  id: HANDOFF-178
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-062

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

# HANDOFF-178: HEIC read parity against ExifTool (SPEC-062) (verify, round 3)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-062 to an independent `claude-opus-5-5` (verifier) for **verify round 3**. You did not design or build this, and you ran neither earlier round. Review it cold and check every claim against git, disk and live ExifTool 13.55 yourself. You make no code changes, and you return exactly one verdict.

**History.**
- **Round 1** (HANDOFF-174) found XMP outside items, the top-level `uuid` and `moov/udta/XMP_`. jysf made that SPEC-067.
- **Round 2** (HANDOFF-176) found QuickTime `©xyz` GPS and `moov/trak/udta/XMP_`. jysf widened SPEC-067 to every place outside items where ExifTool reads XMP or GPS, still before SPEC-063.
- In this spec those shapes are pinned as named uncounted exceptions, each beside the spec that removes it.
- **Fix round 2** (HANDOFF-177): red `ac96ce4b` and `4607c54b`, green `06d7caf3`, handback `2106a130`. It:
  - added three shapes (`moov-udta-gps-coordinates`, `moov-udta-meta-ilst-gps-coordinates` and `moov-trak-udta-xmp`) to the `UNCOUNTED` table, which now counts `(28, 10)`;
  - closed mutant F′ with an "ours `None`, ExifTool `Some`" perturb arm;
  - reworded the `idat` collision (layout, not version) and added `exif-iloc-v1-idat-two-boxes-23`.

- **PR #108**, branch `chore/spec-062-heic-read-parity`. The tip is the commit after `2106a130` that carries this handoff.

## Context the Receiving Agent Needs

### Read
1. **The spec,** with "Changed at the verify (2026-12-17)" and its "Verify round 2" subsection.
2. **The `## Handback` sections** of HANDOFF-176 and HANDOFF-177. Read HANDOFF-174's for the earlier history.
3. **DEC-026's amendment of 2026-12-17,** DEC-025's walker-containers bullet, and **SPEC-067's frame** (widened).

### What to check
1. **Fix round 2 is correct:**
   - The three shapes are re-measured live.
   - The pins are exact, and `UNCOUNTED` allows exactly the named fixtures.
   - Mutants F, F′ and G each fail the perturb test.
   - The `idat` wording matches the measurements, including the new v1 23-byte fixture.
2. **The class is closed, which is the main task.** Rounds 1 and 2 each found a new place outside items where ExifTool reads metadata and we count nothing. Those places are now SPEC-067's scope. Your job here is to find whether any place remains that is neither agreeing nor pinned.
   - Survey `moov` and `uuid` systematically: `udta`, `meta` and `ilst` atoms; `trak` children; `keys`/`mdta`; `©mak`, `©mod`, `©day`, `©xyz`, `©too`, `©swr` and `©cmt`; Apple `mdta` location keys; and `uuid` with known UUIDs (XMP, PROF, Canon, Sony).
   - **Report any place where ExifTool fills one of the 22 compared selectors** while we count nothing. That is a punch item: a pin here, SPEC-067's scope there.
   - **Report other privacy-relevant fields** ExifTool reads there that the 22 selectors do not compare, such as QuickTime Make, Model and dates. Do not count these as SPEC-062 failures. List them for SPEC-067's design survey.
3. **Nothing else moved.**
   - `git diff --stat 7731481e -- tests/oracle-fixtures` shows only the 4 new records and `heic-warnings.txt`.
   - `git diff --stat origin/main -- src fuzz` is empty.
   - `just oracle-record` is idempotent.
   - No `#[allow]`.
4. **Parity, re-run live** on all fixtures and the 218 seeds.
5. **Gates at the tip:**
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`, `just cost-audit`, `just forbid-unsafe`;
   - `gh pr checks 108`.

### Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: run it, never read its source, never pass `-m`. Run every call under `perl -e 'alarm 30; exec @ARGV' --`.
- `sips` may be used in scratch only.
- Prefer perl over BSD `sed` for mutants, and confirm each mutant took.
- Scratch work goes under `/private/tmp/claude-501/spec062-verify3/`, in a clean clone with its own `CARGO_TARGET_DIR`. Earlier rounds' tools are under `/private/tmp/claude-501/spec062-verify/` and `spec062-verify2/`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`. Put the survey for SPEC-067 under its own heading.

## Out of Scope

- Locating anything outside items (SPEC-067).
- The next-IFD rule (SPEC-066).
- Mutated-copy red-proofs (SPEC-065).
- Making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `verdict`, `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch, with the message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence for each check.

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
