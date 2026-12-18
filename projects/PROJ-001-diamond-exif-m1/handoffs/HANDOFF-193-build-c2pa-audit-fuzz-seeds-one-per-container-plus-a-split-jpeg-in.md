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
  id: HANDOFF-193
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-18
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-068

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

# HANDOFF-193: C2PA audit fuzz seeds, one per container plus a split JPEG (SPEC-068) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-068 to `claude-sonnet-5-5` (implementer) for **build**. The spec is designed and measured: four seeds, two inventory records re-recorded (additions only), 13 pins updated, one new test. No library change. Build it red then green.

- **Branch** `chore/spec-068-c2pa-audit-seeds` from `origin/main` `ec8715c6`; the design commit is on it. Open no PR (the architect does).
- Read first, in order: `AGENTS.md`; the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-068-c2pa-audit-fuzz-seeds-one-per-container-plus-a-split-jpeg-in.md` (all of it: "Decided at design", the binding "Measured at design" table, AC1–AC6, Failing Tests, Notes); `tests/support/c2pa_shapes.rs` (`fixture`, `our_names`) and `tests/c2pa_oracle.rs`; `tests/support/inventory_corpus.rs` (how `fuzz/seeds/audit` is split into the `seed-audit` and `png-webp` corpora).
- The design's scratch clone `/private/tmp/claude-501/spec068d/repo` holds the measured state (seeds added, records re-recorded, run logs `run1.txt`/`run2.txt` one level up). Use it to compare, not to copy commits from.

## Work order

1. **Red.** Add the new test `c2pa_audit_seeds_are_the_spec_059_fixtures` in `tests/c2pa_oracle.rs` (AC1). Commit it alone as red (it fails: the seed files are missing). Show the failure.
2. **Seeds and records.** Write the four seeds from `c2pa_shapes::fixture(..)` with a throw-away writer you do not commit (`jpeg-c2pa`←`jpeg-c2pa`, `jpeg-c2pa-split`←`jpeg-split`, `png-c2pa`←`png-c2pa`, `webp-c2pa`←`webp-c2pa`). Run `just oracle-record` once (ExifTool 13.55 on PATH, under an alarm). The diff must be additions only in `tests/oracle-fixtures/exiftool-inventory/seed-audit.txt` and `png-webp.txt`; anything else, stop and report.
3. **Green.** Update the 13 pins in the spec's table to the measured values, and any comment or assertion message that enumerates the corpus. Update the `tests/c2pa_oracle.rs` header comment (the shapes are now also `audit` seeds) and add a SPEC-068 line to the notes of question `spec-059-audit-seeds-vs-pinned-records` in `guidance/questions.yaml`.
4. **AC3 red-proof.** In a scratch copy or in memory (not committed), drop one `JUMDLabel` line from the `jpeg-c2pa` section of `seed-audit.txt` and show the inventory replay fails naming `jpeg-c2pa`; do the same for `audit-png-c2pa` in `png-webp.txt`. Report the output.
5. **Full suite** `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 0 failed, 0 `SKIP`. If any test outside the 13 (and the new one) moves, stop and report it rather than re-pinning it.
6. `just fuzz-smoke audit` (60 s), the AC6 gates, then the handback.

## Deviations

Scope changes are the architect's. If a pin cannot be updated as measured, a record line changes or disappears, or a further test moves, stop at that point and report it in the handback with the evidence.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, every call under an alarm.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` with absolute paths; scratch under `/private/tmp/claude-501/spec068-build/`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.
- `just test` stops at the first failing binary; use `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` for the full count.
- Commit messages end `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables
A red commit, green commit(s), all gates green, the handback filled, everything pushed to `chore/spec-068-c2pa-audit-seeds`.

## Out of Scope
The spec's Non-Goals: library or fuzz-model changes, seeds for other targets, new C2PA oracle fixtures, HEIC/TIFF C2PA, corpus filter changes.

## Return Criteria — how to hand back
1. Fill the `handback:` front matter: `status`, `agent`, `basis: agent-result`, `branch`, `pr: null`, `completed_at`, and `tokens_total: null` with a note that the orchestrator records it.
2. Fill the `## Handback` section: commits, the red failure output, evidence per AC (with the record diff summary and the red-proof output), any further test that moved, gates, deviations.
3. Set both statuses → `completed`; run `just advance-cycle SPEC-068 verify` and tick `- [x] build` in the timeline.
4. Commit and push.
5. Reply with that summary.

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
