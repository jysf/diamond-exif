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
  id: HANDOFF-135
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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

# HANDOFF-135: Block self-check at planned positions (SPEC-049)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-049 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in one part: AC1 to AC5, red then green, ending with the PR opened.

The change is one loop in `src/write/block.rs` `check_block`, plus three unit tests in `src/write/block_tests.rs` and one CHANGELOG entry. The design is measured: the spec's "Measured at design" section gives the planned layout of the new `twins_source`, the sweep's population (50,944 flips), the 16 flips that pass before the fix, and the result after (0 passes, exactly 16 `Length` failures, all 24 targeted redirects `Err(BlockCheck::Length)`). If a number does not reproduce, add a question to `guidance/questions.yaml`, stop and report. Do not change the asserted numbers to fit.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §12 and §15 ("During build").
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-049-block-self-check-at-planned-positions-spec-025-s-readback-co.md`**. This is the source of truth, above all the Outputs table, AC1 to AC5, the Failing Tests and the Non-Goals.
4. `src/write/block.rs`: `BlockCheck` (~236), `Kept` and `Table` (~750), and `check_block` (~1270–1477), the whole function.
5. `src/tiff/mod.rs` `Container::payload_range` (~863).
6. `src/write/block_tests.rs`: the encoder at the top (`build`, `e`, `ptr`, `ascii`, `rationals`), `sample`, `slack_source`, `plan`, `cross_plan`, `entry_at`, and `check_block_cross_order_accepts_what_it_wrote` (~1193).

### Decisions that apply

- `DEC-015` (the clarification on how the self-check reads the block at its base) and `DEC-014`. Neither changes: the fix makes the code keep what `BlockCheck::Length`'s doc already says ("or a value's place, is not the plan's").

### Constraints that apply

- `test-before-implementation`. The red commit holds `twins_source`, the two new tests and the extended accept test, with `src/write/block.rs` unchanged. At red, both new tests fail:
  - the redirect test, because the identical values pass (the result is `Ok(())`, not `Err(Length)`);
  - the sweep, with `passes == 16` and `length == 0`.

  The extended accept test passes at red.
- `src/` lint set: `#![forbid(unsafe_code)]` and the five-lint deny set (no indexing, no `unwrap`/`expect`, no `panic`, no unchecked arithmetic). Follow the `checked_add` / `saturating_add` / `ok_or(BlockCheck::…)?` style around the loop.
- No other change to `src/`, and none to `fuzz/`, `tests/` (integration), `tests/oracle-fixtures/` or any DEC.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also runs on stable 1.100.1: `cargo +stable clippy --all-targets -- -D warnings`.
- The unit tests: `cargo test --lib -- --nocapture self_check_rejects_an_offset every_single_bit_flip check_block_cross_order_accepts`. The whole `--lib` suite took about 3 s at design.
- Fuzz: `just fuzz-smoke exif_block` (60 s). It needs the PATH set up the way the recipe does; read the recipe in `app.just` first.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.

### Housekeeping

- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, on its checked-out branch `chore/spec-049-block-self-check-planned-positions`. The branch holds this design and is pushed.
- Commit, push and open the PR against `main`.
  - Use Conventional Commits naming SPEC-049, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
  - The PR body ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)` and names HANDOFF-135, SPEC-049, STAGE-014, PROJ-001 and DEC-015.
  - Do not merge or enable auto-merge.
- `fuzz/Cargo.lock` must stay as committed. Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

## Expected Deliverables

- AC1 to AC5, red then green.
- **Written into this file's `## Handback` → Execution notes, not only in your reply.** The verifier reads this file:
  1. the red and green SHAs;
  2. each red test with the line it printed at red (the sweep's `total`, `passes`, `length`, and the first passing tuples);
  3. at green, the sweep's `total`, `passes` and `length`, and the redirect test's case count;
  4. AC5: with the new loop reverted to the old one on a scratch copy (not committed), what each new test printed;
  5. the result of `just fuzz-smoke exif_block`;
  6. every gate's result (`just lint`, `just lint-fuzz`, stable clippy, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` with its pass count and `SKIP` count, `just validate`, and `git diff --stat origin/main` limited to the files you touched);
  7. any deviation.

## Out of Scope

- Any other self-check (`src/write/verify.rs`), any new `BlockCheck` variant, any change of check order.
- Pinning the `Entries` / `Parse` / `Positions` counts of the sweep.
- Oracle tests, fuzz targets, seeds and pins.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter. Leave `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section, including the deliverables above and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, the spec's `task.cycle` → `verify`, and the build line in its timeline to `[x]`.
4. Commit, push and open the PR.

**If blocked:**
1. Fill what you can.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`.
3. Add a question to `guidance/questions.yaml`.
4. Commit and push.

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
