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
  id: HANDOFF-180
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

# HANDOFF-180: HEIC read parity against ExifTool (SPEC-062) (verify, round 4, narrow)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-062 to an independent `claude-opus-5-5` (verifier) for **verify round 4**. You ran none of the earlier rounds. Check every claim against git, disk and live ExifTool 13.55 yourself. You make no code changes, and you return exactly one verdict.

**This round is narrow by jysf's decision (2026-12-17).** Rounds 1 to 3 each found new places outside HEIC items where ExifTool reads metadata. jysf chose one pinned representative per family, then stop. SPEC-067 (widened, Canon included) owns the full survey and every reader change.

So **do not survey for new places outside items**. If you happen on one, list it under "For SPEC-067" and do not count it against this spec.

**Fix round 3** (HANDOFF-179): red `3f3ff92b`, green `0795c14e`, handback `4f6586cb` and `9801e11b`. It added eight shapes:
- `moov-uuid-canon-cmt1`;
- `moov-uuid-canon-cmt1-beside-exif-item`;
- `moov-udta-rmkn`;
- `meta-keys-location-iso6709`;
- `moov-meta-ilst-xyz`;
- `moov-udta-at-xyz`;
- `moov-udta-loci`;
- `moov-trak-uuid-spherical-xmp`.

Each is pinned by exact selector and listed in `UNCOUNTED`, which now counts `(28, 74)`. It also added the question `heic-quicktime-exif-outside-items` and fixed the `idat` wording.

The builder reported two deviations where the record won over the handoff's table:
- On the beside-an-item shape, ExifTool keeps the item's values for the four first-block-wins selectors and takes the outside values for the other 16, so there are 16 pins.
- `@xyz` gives only a raw `Composite:GPSLatitude`, so there is one pin.

- **PR #108**, branch `chore/spec-062-heic-read-parity`.

## What to check

1. **Fix round 3 is correct:**
   - Re-measure the eight shapes live, including both deviations.
   - The pins are exact selectors, with no new wildcard.
   - `UNCOUNTED` allows exactly the named fixtures: remove one, and a test fails.
   - The beside-an-item test asserts the outside and item values as described.
   - Mutants F, F′ and G still each fail the perturb test.
   - The new question and the `idat` wording are accurate.
2. **Nothing else moved:**
   - `git diff --stat 8cead98a -- tests/oracle-fixtures` shows only the 8 new records.
   - After `git fetch`, `git diff --stat origin/main -- src fuzz` is empty. The builder reported it non-empty against a stale ref, and the architect found it empty.
   - `just oracle-record` is idempotent.
   - No `#[allow]`.
3. **Parity, live:** all 77 fixtures, and the 218 seeds on the 20 Exif selectors. Exactly the spec's 8 seeds differ.
4. **The spec's acceptance criteria as a whole:** read the ACs and confirm each is met at the tip, given the decisions recorded in "Changed at the verify".
5. **Gates at the tip:**
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`, `just cost-audit`, `just forbid-unsafe`;
   - `gh pr checks 108`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: run it, never read its source, never pass `-m`. Run every call under `perl -e 'alarm 30; exec @ARGV' --`.
- Scratch work goes under `/private/tmp/claude-501/spec062-verify4/`, in a clean clone with its own `CARGO_TARGET_DIR`. Earlier rounds' tools are under `spec062-verify*/`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`.

## Out of Scope

- New places outside items (SPEC-067).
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
