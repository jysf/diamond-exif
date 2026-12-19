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
  id: HANDOFF-197
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-18
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-069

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

# HANDOFF-197: HEIC C2PA manifest box: locate and name it (SPEC-069) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-069 to an independent
`claude-opus-5-5` (verifier) for **verify round 2**. Round 1 (HANDOFF-196,
`06a7f719`) found the code, tests and gates sound at `addfe8b1`. It returned a
punch list with one documentation item, P1 (S). Round 2 checks only that fix,
and that nothing else moved. You make no code changes. You return exactly one
verdict.

- **PR #116**, branch `spec/heic-c2pa`. The fix is commit `bb767771`; the advance
  to verify and this handoff are on top.
- **P1**, from HANDOFF-196's handback: four places said a nested C2PA `uuid` is
  "neither located nor counted", but one directly under `moov` is counted as an
  unread `moov/uuid` (SPEC-067), with an `UnreadMetadataBox` issue and a
  `carrier` finding. The places are `CHANGELOG.md`, `README.md` (the HEIC
  bullet), `src/heic/metadata.rs` (the `HeicRegion::Jumbf` doc) and
  `src/audit/mod.rs` (the module doc). The spec's "Mirror ExifTool's placement"
  bullet, where the wording came from, was also fixed. A "Changed at verify
  round 1" note was added.

## What to check

1. Read `git diff addfe8b1 bb767771`. Confirm:
   - it touches only those five texts, the spec's new note, and the HANDOFF-196
     cost fields;
   - no code, test, record, seed or fuzz file changed.
2. Each fixed sentence must agree with the code and with DEC-026's 2026-12-18
   amendment clause 1:
   - a top-level C2PA `uuid` that is not located is neither counted nor an
     issue;
   - one directly under `moov` is a counted `moov/uuid` with an issue;
   - one anywhere else is neither.
   Check this against `src/heic/walk.rs`, and against fixture F
   (`heic-in-moov`) and U (`heic-in-meta`) in
   `tests/oracle-fixtures/exiftool-c2pa/records.txt` and the reader tests.
3. Search the branch for any other statement of the same claim that still
   overstates it: docs, rustdoc, the DEC texts and the spec.
4. Gates at the tip:
   - `cargo fmt --check` and `just doc`;
   - `just lint`;
   - `just validate` and `just cost-audit`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`, which must
     give 0 failed and 0 `SKIP`; round 1 had 2318 passed;
   - `gh pr checks 116`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS
  has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- Put scratch work in a fresh clone under
  `/private/tmp/claude-501/spec069-verify2/`, with its own `CARGO_TARGET_DIR`.
  Never `cd` to the main repository. The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
- ExifTool 13.55, if you run it: never pass `-m`, and run it under `alarm 30`.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never
  merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict:
- ✅ APPROVED, at a SHA;
- ⚠ PUNCH LIST, with items sized S/M/L, each with its file, line and fix;
- ❌ REJECTED.

Put the evidence for each check in this file's `## Handback`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: 116` and
     `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with the verdict and the evidence.
3. Set both statuses to `completed`. Commit this file only, and push to
   `spec/heic-c2pa`. Do not advance the cycle.
4. Reply with the verdict and a summary.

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
