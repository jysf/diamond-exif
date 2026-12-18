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
  id: HANDOFF-186
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-065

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

# HANDOFF-186: HEIC mutated-copy red-proofs for the read parity (SPEC-065) (verify, round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-065 to an independent `claude-opus-5-5` (verifier) for **verify round 1**. You did not design or build it. Check every claim against git and disk yourself. You make no code changes, and you return exactly one verdict.

- **PR #110**, branch `chore/spec-065-heic-mutated-copy-red-proofs`, from `origin/main` `1a761362`. Design `c29a6931`; red `a0580421`; green `0fef01b9`; timeline `c2e0236b`; cost record on top.
- Read first: `AGENTS.md`, the spec (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-065-*parity.md`: "Decided at design", the binding "Measured at design" table H1–H10, AC1–AC7, Failing Tests), the build handoff HANDOFF-185 and its handback, and the pattern it copies, `tests/webp_mutation_oracle.rs`.

## The builder's one deviation (rule on it)

`tests/support/oracle_heic.rs` has items unused by the new test crate (`WARNING_FIXTURES`, `WARNINGS_RECORD`, `unwrapped_name`), which clippy `-D warnings` rejects. The builder made `controls_are_green` assert on them to use them. The sibling modules (`oracle_jpeg.rs`, `oracle_png.rs`, `oracle_tiff.rs`, `oracle_webp.rs`) carry a module-level `#![allow(dead_code)]` instead. Judge which is right under AGENTS.md's lint policy and `just lint-no-allow`, and whether the added assertions are meaningful or only there to silence a lint.

## What to check

1. **Each mutant, independently.** For every H-test: the needle and replacement equal the table's; the fixtures and expected selectors (with their `ours`/`theirs` sides) or stale entry equal the table's; the clean fixtures are asserted clean; the control runs first through a shared helper. Run `cargo test --test heic_mutation_oracle -- --nocapture` and check every printed `MUTANT RESULT` line against the table.
2. **The assertions bite.** Beyond the builder's three, weaken at least two other H-tests (drop one expected selector, or replace an exact-list assert with nothing) in a scratch copy and show they fail; revert. Also form one fault the file does NOT test, and say whether any test catches it (informational, not a punch item unless the spec promised it).
3. **The control is not vacuous.** AC1: the probe's HEIC reading equals the in-process reading on the five named fixtures; the control covers every fixture `read_with` accepts. Confirm the probe's HEIC branch is reached (not the TIFF fallback) and that a non-HEIC fixture still goes to its own branch.
4. **No ExifTool needed (AC5).** Run the file with ExifTool off `PATH`: passes, no `SKIP` line.
5. **Nothing else moved (AC7).** `git diff --stat origin/main -- src tests/oracle-fixtures fuzz/Cargo.lock` empty; `injection_marker_does_not_leak_into_src_or_tests_support` passes; the probe change cannot alter the other three mutation files' results (run `just mutation-oracle`).
6. **Gates at the tip:** `just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just mutation-oracle`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`), `just validate`, `just cost-audit`, `gh pr checks 110`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 if you run it: never read its source, never pass `-m`, every call under `alarm 30`.
- Scratch under `/private/tmp/claude-501/spec065-verify1/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Evidence per check and the deviation ruling in this file's `## Handback`.

## Out of Scope

The spec's Non-Goals (new fixtures or records, byte mutations, live variants, writer mutants, count-only faults, reader changes, audit wiring). Making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `verdict`, `basis: agent-result`, `branch`, `pr: 110`, `completed_at`, and `tokens_total: null` with a note that the orchestrator records it.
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
