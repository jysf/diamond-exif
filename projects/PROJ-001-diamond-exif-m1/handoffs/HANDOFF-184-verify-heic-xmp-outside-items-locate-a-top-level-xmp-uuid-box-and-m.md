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
  id: HANDOFF-184
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-067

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

# HANDOFF-184: HEIC metadata outside items: locate XMP and plain TIFFs, count the rest (SPEC-067) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-067 to an independent `claude-opus-5-5` (verifier) for **verify round 2**. You ran neither the build nor round 1. Check every claim against git, disk and live ExifTool 13.55 yourself. You make no code changes, and you return exactly one verdict.

- **PR #109**, branch `chore/spec-067-heic-outside-items`.
- Round 1 (HANDOFF-182) verified `3b676fce` and returned a punch list: (M) `moof/traf/meta` GPS uncounted; (S) `©` atoms outside a `udta` (jysf chose: count them); (S) wording. Read its `## Handback`; its probes are under `/private/tmp/claude-501/spec067-verify1/`.
- The spec's "Changed at verify round 1" section and amended §1/§3 hold the rule changes (commit `516a1350`).
- Fix round 1 (HANDOFF-183): red `a56cb5b1`, green `bfac1c3f`, handback `e0342a37`. Read its handback.
- Also read `AGENTS.md` and the spec in full; round 1 found everything else in order, but the ACs must hold at the tip as a whole.

## What to check

1. **Each punch item is fixed**, live against ExifTool:
   - `traf` is entered inside a `moof` only; the `moof/traf/meta` GPS pair is counted and pinned by exact selector. The builder measured that `moof/trak/meta` is also read by ExifTool: confirm our walk enters `trak` under `moof` and counts it (the spec's table lists `trak` inside the top-level containers), and that `moov/traf` and `meco/traf` are recorded, not entered, and ExifTool reads nothing there.
   - `©` atoms are counted at top level and as direct children of `moov`, `trak`, `mdia`, `minf`, `meco`, `moof`, `traf`, never twice (not under `udta` or `meta` a second time). ExifTool fills none of the 22 selectors on the 7 new shapes.
   - Every wording item in round 1's item 3 is done and accurate, and `heic-xmp-outside-items` is closed in the file's format.
2. **Builder deviations:** `Ctx::Moof`; the `©` rule covering `minf` and `traf`; the two extra seeds and records. Rule on each.
3. **No new gap.** Re-run round 1's sweep (or your own) of container placements under `moof`, `moof/traf`, `moof/trak` and the `©` placements; any place ExifTool reads one of the 22 selectors that we neither locate nor count is a finding. Do not open a new survey beyond the outside walk's containers.
4. **Nothing else moved:** `git diff --name-status origin/main -- tests/oracle-fixtures` only `A`; `git diff --stat 3b676fce -- tests/oracle-fixtures` only the new records; `fuzz/Cargo.lock` unchanged; `just oracle-record` idempotent; the 218 seeds and 8 `sips` files have `unread_boxes() == 0`; `(less, gap)` = (62, 3) recounted from the code.
5. **Mutants:** re-run two of the builder's four and one of your own.
6. **Gates at the tip:** `just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`), a 60 s `heic_boxes` fuzz run, `just validate`, `just cost-audit`, `gh pr checks 109`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`. Run every call under `alarm 30`.
- Scratch under `/private/tmp/claude-501/spec067-verify2/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Evidence per check and a ruling per deviation in this file's `## Handback`.

## Out of Scope

- Decoding QuickTime atoms; SPEC-066, SPEC-065, SPEC-063.
- Making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `verdict`, `basis: agent-result`, `branch`, `pr: 109`, `completed_at`, and `tokens_total: null` with a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch (message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`) and push.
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
