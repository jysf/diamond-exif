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
  id: HANDOFF-187
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-17
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-063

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

# HANDOFF-187: HEIC audit wiring (SPEC-063) (build, part A then part B)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-063 to `claude-sonnet-5-5` (implementer) for the **build** cycle. You share no memory with the architect; this file and the files it names are your whole context.

- **Branch** `chore/spec-063-heic-audit-wiring`, from `origin/main` `9ca3534c`; the design commit is on it. The architect opens the PR.
- Read first, in order:
  1. `AGENTS.md` (conventions; the five-lint deny set and `lint-no-allow` apply to `src/` (`--lib`); test support files may carry `#![allow(dead_code)]` like their siblings);
  2. the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-063-heic-audit-wiring-sniffed-heic-becomes-a-read-kind-findings.md`, all of it. "Decided at design" and the box-type table in "Measured at design" are binding; jysf chose both HEIC rules;
  3. the DEC-020 amendment of 2026-12-17 at the end of `decisions/DEC-020-*.md` (proposed; check it against your code and report any mismatch);
  4. SPEC-032's archived spec (`projects/PROJ-001-diamond-exif-m1/specs/done/SPEC-032-*.md`) and the code it produced: `audit_webp` in `src/audit/mod.rs`, `TEXT_KEYWORDS` in `src/audit/category.rs`, `tests/audit_png_webp_oracle.rs`.

## What to do

Tests first (red), then the code (green), in two parts:

- **Part A:** `src/audit` (kind, `audit_heic`, the value-less mode for joined blocks, the box-type table) and `src/write` (`strip` refusal), with their unit tests from "Failing Tests". Red commit, then green commit. **Stop point:** if your budget is near after Part A, run the gates, fill the handback (say Part B is not done) and hand back.
- **Part B:** report renderers, CLI read gate and exit codes, fuzz seeds for `audit` and `audit_render` (from `fuzz/seeds/heic_boxes`, by the existing seed script) with `tests/fuzz_layout.rs` pins, `tests/audit_heic_oracle.rs` (category presence: replay, perturbation red-proof, live gated, exact reads-more pins), README. Red commit, then green commit.

Rules:
- Do not change an assertion to fit an outcome. A measured result that differs from the spec (for example a box-type row ExifTool names differently, or a fixture the category-presence rule does not fit) is reported as a deviation with the evidence.
- The reads-more pins in `tests/audit_heic_oracle.rs` are computed from the replay and listed exactly; each must be a fixture where the audit is **not clean**. A pin where the audit is clean is a defect to report, not to pin.
- No ExifTool record changes (`just oracle-record` twice leaves no diff). Leave `fuzz/Cargo.lock` unmodified. Do not edit `decisions/INDEX.md`.

## Gates (after the last source edit)

`just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`), `just mutation-oracle`, `just oracle-record` twice (no diff), `just fuzz-smoke audit`, `just fuzz-smoke audit_render`, then `just validate` and `just cost-audit` after the handback edit.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`. BSD `sed -i` needs `''`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, every call under `alarm 30`. The design's fixture dumps are at `/private/tmp/claude-501/spec063d/fx/` (read-only for you).
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository. Scratch under `/private/tmp/claude-501/spec063-build/`.
- Never run a bare `git stash`. Never kill a process you did not start. Never merge, open a PR or enable auto-merge. Leave no background processes.
- Commits end `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables

Red and green commits per part, pushed; the handback filled with SHAs, the printed red failures, evidence per AC, the reads-more pin list with each fixture's `failed_blocks`, the box-type table test output, diff evidence, gates and deviations.

## Out of Scope

The spec's Non-Goals: strip or sanitise HEIC, decoding QuickTime/XMP/ICC, C2PA in HEIC, HEIC inventory parity, new categories or flags, a release, SPEC-066.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `basis: agent-result`, `branch`, `pr` (given by the architect, or null), `completed_at`, and `tokens_total: null` with a note that the orchestrator records it. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`. If both parts are done: `just advance-cycle SPEC-063 verify` and mark `- [x] build` in the spec timeline.
4. Commit and push.
5. Reply with SHAs, red failures, evidence per AC, gates and deviations.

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
