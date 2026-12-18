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
  id: HANDOFF-194
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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

# HANDOFF-194: C2PA audit fuzz seeds, one per container plus a split JPEG (SPEC-068) (verify, round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-068 to an independent `claude-opus-5-5` (verifier) for **verify round 1**. You did not design or build it. Check every claim against git and disk yourself. You make no code changes, and you return exactly one verdict.

- **PR #113**, branch `chore/spec-068-c2pa-audit-seeds`, from `origin/main` `ec8715c6`. Design `d929e428`. Red `7ccb4dd2`, seeds and records `80b932a0`, re-pins `ca49487e`, handback `e95ad004`. The build cost record is on top.
- Read first: `AGENTS.md`; the spec (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-068-*.md`: "Decided at design", the "Measured at design" table, AC1–AC6); the build handoff HANDOFF-193 and its handback; `tests/support/c2pa_shapes.rs`, `tests/support/inventory_corpus.rs`, `tests/support/inventory.rs` (how a region is compared).

## The builder's deviations (rule on each)

1. **AC3's red-proof as the spec wrote it does not go red.** The spec said to drop one `JUMDLabel` line from a new section and see the replay fail. The builder reports the replay stays green after dropping one or both `JUMDLabel` lines, and only the live tests go red. My reading at handover: the replay compares region *presence* (`inventory.rs` around line 363, `LibRegionKind::Jumbf | C2pa => RegionKind::Jumbf` into a set), so a section stays a JUMBF region while any `JUMBF` line remains. Check this. Then do the red-proof that should work: in a scratch copy, drop **every** `JUMBF` line of the `jpeg-c2pa` section of `seed-audit.txt` and of `audit-png-c2pa` in `png-webp.txt`, and show the replay fails naming the input. If it does, the spec's AC3 example is the error (S, wording at ship). If it does not, say what the new records actually guard.
2. **`budget_oracle::existing_records_and_seeds_are_byte_identical` gained 2 names, not 4,** because `check_dir` filters `png-*`/`webp-*`. Confirm the filter is pre-existing (at `ec8715c6`) and that the two PNG/WebP seeds are covered by some other pin.
3. **Further pins inside three of the 13 tests** (`distinct_inputs_are_counted_once...`: seed-audit 94→96, distinct 202→204, audit-only canonical shapes 13→15; `class_s_region_kinds_...`: distinct 202→204; `inventory_probe_control_run_is_clean_before_every_mutant`: keys 201→203). Confirm each follows from the four seeds and nothing was weakened. In particular, explain "audit-only canonical shapes 13→15".

## What to check

1. **AC1:** the four seeds are byte-identical to `c2pa_shapes::fixture("jpeg-c2pa" | "jpeg-split" | "png-c2pa" | "webp-c2pa")` (check yourself, for example by hashing both), and the new test asserts bytes and region names.
2. **AC2:** `git diff ec8715c6 HEAD -- tests/oracle-fixtures` is additions only in the two named files; `just oracle-record` leaves `git status` clean. Spot-check one new section against `exiftool -a -u -G1 -H -s` run by you.
3. **AC4:** every changed assertion in the six test files only follows from the four seeds; no assertion removed or weakened (read the diff of `ca49487e` line by line).
4. **AC5/AC6 gates at the tip:** `just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just mutation-oracle`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`), `just validate`, `just cost-audit`, `just fuzz-smoke audit` (60 s), `gh pr checks 113`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, every call under `alarm 30`.
- Scratch under `/private/tmp/claude-501/spec068-verify1/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Evidence per check and a ruling on each deviation in this file's `## Handback` section. Fill the `handback:` front matter (`status`, `agent`, `verdict`, `basis: agent-result`, `tokens_total: null` with a note that the orchestrator records it, `completed_at`). Commit only this handoff file to the branch, then push.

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
