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
  id: HANDOFF-202
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-19
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-070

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

# HANDOFF-202: HEIC top-level udta: count each child ExifTool prints (SPEC-070) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-070 to an independent
`claude-opus-5-5` (verifier) for **verify round 2**. You did not design or
build it, and you did not run round 1. Check every claim against git, disk and
ExifTool yourself. You make no code changes. You return exactly one verdict.

Round 1 (HANDOFF-201, at `89b55f17`) found the behaviour right and returned a
punch list of four size-S items. The architect fixed them in one commit,
3696d006. Your job:
- confirm each fix;
- confirm that nothing else changed;
- re-run the gates.

You need not repeat round 1's full fixture and ExifTool sweep. Do check
anything the fix commit could have affected.

- **PR #117**, branch `spec/heic-udta`.
- **Read first:**
  1. `AGENTS.md`.
  2. The spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-070-heic-top-level-udta-count-each-child-exiftool-prints.md`,
     including "Changed at build" and "Changed at verify round 1".
  3. HANDOFF-201's `## Handback`, which has the punch list.
  4. `git show 3696d006`.

## What to check

1. **P1.** Stable clippy is clean:
   `cargo +stable clippy --all-targets -- -D warnings`. Check `type_of_name` in
   `tests/support/heic_udta_shapes.rs`:
   - its behaviour is unchanged;
   - `the_name_of_a_type` still passes;
   - it still returns `None` for a name with neither prefix.
2. **P2.** In `src/heic/walk.rs` and `decisions/DEC-026-…md`, D2 no longer
   lists an empty payload. Check every remaining claim in both against rule 2
   and rows U and AG–AJ. Also check the CHANGELOG, the README and the
   `metadata.rs` rustdoc for the same error.
3. **P3.** The `heic-seed-udta-xyz` pin in `tests/audit_heic_oracle.rs` says
   `FLIR:UserData_xyz`. Run ExifTool on `fuzz/seeds/heic_boxes/udta-xyz` and
   confirm it.
4. **P4.** Read the new `red_u2_difference_closed` in
   `tests/heic_udta_oracle.rs`.
   - Run it.
   - In scratch, disable the "closed" check in `judge`, and confirm the test
     fails.
   - Confirm the test still judges the unedited section `Ok` first.
   - The test adds `#[derive(Clone, Copy)]` to `Row`. Confirm nothing relies on
     `Row` not being `Copy`.
5. **Nothing else.** `git diff 30a030ac HEAD --stat` must show only:
   - the fix commit's files;
   - the spec and handoff bookkeeping (the verify cost, the cycle and the
     "Changed at verify round 1" note);
   - this handoff.
6. **Gates at the tip:**
   - `just lint` and `just lint-fuzz` (the lockfile unchanged);
   - `cargo fmt --check` and stable clippy;
   - `just lint-no-allow`, `just forbid-unsafe` and `just doc`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: report the
     count. It must show 0 failed and 0 `SKIP`; round 1 reported 2351.
   - `just validate` and `just cost-audit`;
   - `just fuzz-smoke heic_boxes`, 60 s;
   - `gh pr checks 117`. If CI is still running, say so; don't wait on it.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS
  has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and run every
  call under `alarm 30`.
- Put scratch work under `/private/tmp/claude-501/spec070-verify2/`, in a clean
  clone with its own `CARGO_TARGET_DIR`.
- The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
  Never `cd` to the main repository.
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
   - `status`, `agent`, `verdict`, `basis: agent-result`, `branch`, `pr: 117`
     and `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with the verdict and the evidence.
3. Set both statuses to `completed`. Commit this file only, and push to
   `spec/heic-udta`. Do not advance the cycle; the architect does.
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
