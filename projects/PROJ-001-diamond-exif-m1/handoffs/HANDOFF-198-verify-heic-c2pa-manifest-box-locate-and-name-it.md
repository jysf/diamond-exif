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
  id: HANDOFF-198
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

# HANDOFF-198: HEIC C2PA manifest box: locate and name it (SPEC-069) (verify, round 3)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-069 to an independent
`claude-opus-5-5` (verifier) for **verify round 3**. Rounds 1 and 2 found the
code, tests and gates sound (2318 passed, 0 failed, 0 `SKIP`). Each returned
one documentation item:
- **P1** (HANDOFF-196): a nested C2PA `uuid` was said to be "neither located
  nor counted", but one under `moov` is counted.
- **P2** (HANDOFF-197, `19dd440b`): the P1 fix said "any other is neither
  located nor counted", but one in a `udta` is counted too. SPEC-067 counts
  every `udta` child (`src/heic/walk.rs`, `(Ctx::Udta, _)`).

Round 3 checks only the P2 fix in commit `5fc0baff`. You make no code changes.
You return exactly one verdict.

- **PR #116**, branch `spec/heic-c2pa`. The advance to verify and this handoff
  are on top of `5fc0baff`.

## What to check

1. Read `git diff 19dd440b 5fc0baff`. Confirm it touches only:
   - the doc text in `CHANGELOG.md`, `README.md`, `src/audit/mod.rs` and
     `src/heic/metadata.rs`;
   - the spec (its bullet and a "Changed at verify round 2" note);
   - the HANDOFF-197 cost fields;
   - one test, `c2pa_uuid_not_top_level_is_not_located` in
     `tests/heic_metadata.rs`.
   No library code, record, seed or fuzz file may change.
2. **The claim, stated exactly.** Every placement of a C2PA `uuid` must now be
   described correctly, against `src/heic/walk.rs`'s outside walk (every
   `Ctx` arm, not only `Moov` and `Udta`). The cases:
   - top level: located, or else nothing;
   - directly under `moov`: counted;
   - in a `udta` at any depth the walk enters: counted;
   - under `trak`, `mdia`, `minf`, `meco`, `moof`, `traf` or the top-level
     `meta`: nothing;
   - in an outside `meta` (`moov/meta`, `udta/meta`): check what the walk does
     with the children of `Ctx::OutMeta`.
   Probe each case with the tip's `exif-audit`, and with ExifTool 13.55 under
   `alarm 30` (it must print no C2PA for any nested one). If any text still
   misstates a case, that is a punch item. Quote the text and the measurement.
3. **The test.** The new `moov/udta` case asserts a count of +1 and one issue,
   and the `meta`, bare-`jumb` and `trak` cases assert neither. Show that the
   `udta` assertion goes red in scratch: make `(Ctx::Udta, _)` skip `uuid`
   boxes, run the test, and restore.
4. Gates at the tip:
   - `cargo fmt --check`, `just lint`, `just doc`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `just validate` and `just cost-audit`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 0 failed and
     0 `SKIP`;
   - `gh pr checks 116`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS
  has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- Put scratch work in a fresh clone under
  `/private/tmp/claude-501/spec069-verify3/`, with its own `CARGO_TARGET_DIR`.
  Never `cd` to the main repository. The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
- ExifTool 13.55: never pass `-m`, and run every call under `alarm 30`.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never
  merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict:
- ✅ APPROVED, at a SHA;
- ⚠ PUNCH LIST, with items sized S/M/L, each with its file, line and fix;
- ❌ REJECTED.

Put the evidence in this file's `## Handback`.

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
