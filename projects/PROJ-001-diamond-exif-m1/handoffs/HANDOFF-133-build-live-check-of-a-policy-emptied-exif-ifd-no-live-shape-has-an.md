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
  id: HANDOFF-133
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-07
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-052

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

# HANDOFF-133: Live check of a policy-emptied Exif IFD, plus a 2-byte fuzz seed (SPEC-052)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-052 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in one part: AC1 to AC7. The work is test-only, red then green, and ends with the PR opened.

The design is measured. The spec's "Measured at design" section gives:
- what the library builds for each new shape;
- what ExifTool prints for the files;
- which planted fault ExifTool sees and which it cannot;
- the live test's counts;
- the seed counts.

If a measurement does not reproduce, add a question to `guidance/questions.yaml`, stop and report.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §12 and §15 ("During build").
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-052-live-check-of-a-policy-emptied-exif-ifd-no-live-shape-has-an.md`**. This is the source of truth, especially the Outputs table, AC1 to AC7 and the Non-Goals.
4. `projects/PROJ-001-diamond-exif-m1/stages/STAGE-014-*.md`.
5. `tests/exif_block_policy_live.rs`, the whole file. The two new tests follow the pattern of its red-proofs (i) and (ii).
6. `tests/support/exif_block_shapes.rs` `policy_shapes()`, and `tests/support/exif_block_judge.rs` `judge`.
7. `examples/fuzz_seeds.rs` `exif_block_seeds()`, and `tests/fuzz_layout.rs` around `EXIF_BLOCK_SEEDS`.

### Decisions that apply

- `DEC-014` (the Exif block) and `DEC-009` (the preset columns). SPEC-027's rule stays unchanged: an emptied Exif IFD is still written.

### Constraints that apply

- `oracle-must-be-shown-red` and `test-before-implementation`. The red commit holds:
  - the three live tests with their exact counts (32, 16, 32);
  - the `Placed` fields;
  - the moved pins in `tests/fuzz_layout.rs`.

  It does not yet hold the shapes, the seed or the regenerated seed files. The four tests in the spec's Failing Tests list are red there for the reasons that list gives.
- `exiftool-never-linked`: run ExifTool, never read its source, never pass `-m`.
- No change to `src/`, `fuzz/Cargo.lock`, `fuzz/fuzz_targets/`, `fuzz/shared/` or `tests/oracle-fixtures/`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also runs on stable 1.100.1: `cargo +stable clippy --all-targets -- -D warnings`.
- The policy live test file: `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test exif_block_policy_live -- --nocapture`. It took about 1 s at design.
- Seeds: `cargo run --example fuzz_seeds`, then `git status`. Expect exactly 29 new files under `fuzz/seeds/exif_block/` and nothing else (AC6).
- Fuzz: `just fuzz-smoke exif_block` (60 s). It needs the PATH set up the way the recipe does. Read the recipe in `app.just` first.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.

### Housekeeping

- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, on its checked-out branch `chore/spec-052-live-policy-emptied-exif-ifd` (it holds this design; pushed).
- Commit, push and open the PR against `main`.
  - Use Conventional Commits naming SPEC-052, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
  - The PR body ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)` and names HANDOFF-133, SPEC-052, STAGE-014, PROJ-001 and DEC-014.
  - Do not merge or enable auto-merge.
- `fuzz/Cargo.lock` must stay as committed. Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

## Expected Deliverables

- AC1 to AC7, red then green.
- **Written into this file's `## Handback` → Execution notes, not only in your reply.** The verifier reads this file, and a previous build left these out:
  1. the red and green SHAs;
  2. each red test with the line it printed at red;
  3. at green, the `live` summary line, which shows the shape, file, entry and emptied counts;
  4. the (iii) count and the (iv) count, and one example `new warning` message from each new shape;
  5. the seed count, and `git status --short | grep -c '^??'` after regeneration;
  6. the result of `just fuzz-smoke exif_block`;
  7. every gate's result;
  8. any deviation.

## Out of Scope

- Changing `src/`, the judge, its selectors, or the red-proofs (i) and (ii).
- An off-by-one count through ExifTool (the residual AC4 accepts in writing).
- Any fuzz target or invariant change.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front-matter. Leave `tokens_total: null`, with a note that the orchestrator records the harness figure.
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
