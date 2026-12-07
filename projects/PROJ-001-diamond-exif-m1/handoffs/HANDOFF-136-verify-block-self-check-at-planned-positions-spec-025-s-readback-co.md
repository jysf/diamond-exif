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
  id: HANDOFF-136
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-049

project:
  id: PROJ-001
  stage: STAGE-014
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

# HANDOFF-136: Block self-check at planned positions (SPEC-049) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-049 to an independent `claude-opus-5-5` (verifier) for the **verify** cycle. You did not build this. Review it cold, and check every claim against git and disk yourself; do not take the build handback's numbers on trust.

- **PR:** #96, branch `chore/spec-049-block-self-check-planned-positions`.
- **Design:** `4a28d34`.
- **Build commits:** red `55fe4ce`, green `efa975f`. The handback commits `b286c06` and `a7a9fc7` follow, then the orchestrator's cost commit.

This is the stage's only `src/` change: the last loop of `check_block` in `src/write/block.rs`.

You make no code changes: you return one verdict.

## Context the Receiving Agent Needs

### Primary

1. `AGENTS.md` §12 and §15 ("During verify").
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-049-block-self-check-at-planned-positions-spec-025-s-readback-co.md`**: Context, Measured at design, the Outputs table, AC1 to AC5, Failing Tests and Non-Goals.
4. The build handback: `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-135-*.md`.
5. `src/write/block.rs`:
   - `BlockCheck` (~236), with its `Length` doc;
   - `Kept`;
   - `check_block` (~1270–1490), the whole function, not only the diff;
   - `encode`.
6. `src/tiff/mod.rs`: `Container::payload` and `Container::payload_range` (~831–872).
7. `src/write/block_tests.rs`: the new `twins_source`, `twins_plans`, the two new tests, and the extended `check_block_cross_order_accepts_what_it_wrote`.

### Branch contents you should expect

- **Code diff against `origin/main`:** `src/write/block.rs` (the "Length" loop only), `src/write/block_tests.rs`, and `CHANGELOG.md` (one `[Unreleased] → Fixed` entry).
- **Records:** `projects/`.
- Anything else is a finding.

### What to check

1. **Red then green.**
   - At `55fe4ce`, `block.rs` equals `origin/main`'s, and both new tests fail for the spec's reasons:
     - the redirect test returns `Ok(())`;
     - the sweep reports 16 passes and 0 `Length`.
   - At the tip, everything passes.
2. **AC1, the check.** It compares `payload_range` to the planned range in image coordinates (`base_at + value_at`). Then think adversarially about soundness:
   - Is the `zip` of kept to parsed entries sound at that point in `check_block`? Which earlier checks guarantee equal counts and tags?
   - Can any kept entry legitimately have `value_at == None` but a parsed `Some` range, or the reverse? Consider inline values, count-0 entries, the 0xA005 pointer, and cross-order conversions that change the payload but not its length.
   - Does any block that `exif_block` plans now fail `write`? Cover:
     - every block in `tests/exif_block.rs`;
     - every policy shape;
     - the fuzz smoke run.
   - Is any check from the old loop lost? The old loop ran over every parsed entry; the new one runs over the zipped pairs.
3. **AC2, targeted redirects.** There are 24 cases, each `Err(BlockCheck::Length)`, and the unflipped block passes. The test uses the right byte order for `cross_plan`, and the right table position.
4. **AC3, the sweep.**
   - Re-derive 50,944 from the block lengths yourself.
   - Confirm the asserted `passes == 0` and `length == 16`.
   - Confirm the one-bit-redirect guard reads 84 and 92 from the plan, not from literals, and checks that the two values are byte-identical.
   - **Show red independently of the red commit.** In a scratch clone of the tip, restore the old "inside the block" loop: the sweep and the redirect test must fail.
   - Also try at least two more mutants of the new loop, and record which tests catch each. Candidates:
     - compare only `range.start`;
     - drop the `None` arm (skip entries with no planned place);
     - use `value_at` without `base_at`;
     - iterate only `plan.tables.first()`.
5. **AC4, CHANGELOG.** It is accurate: before and after numbers, and the statement that `write` output is unchanged for every planned block.
6. **AC5, the builder's revert.** The handback records it; compare it with your own red-showing in item 4.
7. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (0 `SKIP` lines);
   - `just validate`;
   - `just cost-audit`;
   - `just fuzz-smoke exif_block`;
   - `git diff --quiet origin/main -- fuzz/ tests/oracle-fixtures/ decisions/`;
   - `gh pr checks 96`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Clippy also runs on stable 1.100.1.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Do scratch and mutation work under `/private/tmp/claude-501/spec049-verify/`, in a clean clone with its own `CARGO_TARGET_DIR`.
  - In the worktree you may run tests, but you must leave `git status` clean apart from your handback edit.
  - Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST or ❌ REJECTED. A punch list sizes each item S, M or L, names the file and line, and says what would fix it. Write the evidence for each check into this file's `## Handback`.

## Out of Scope

- Making fixes (the orchestrator routes them).
- Other self-checks (`src/write/verify.rs`), new `BlockCheck` variants, check order, oracle or fuzz changes.
- Pinning the sweep's `Entries` / `Parse` / `Positions` counts (a spec Non-Goal).

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `verdict`;
   - `basis: agent-result`;
   - `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section.
3. Set `handoff.status` and `handback.status` → `completed`.
4. Commit on the branch, ending the message with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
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
