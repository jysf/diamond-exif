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
  id: HANDOFF-151
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-059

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
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 105538             # REAL combined count — recorded by the orchestrator from the harness
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 12
  branch: chore/spec-059-c2pa-detection
  pr: 104
  completed_at: 2026-12-08               # YYYY-MM-DD
  notes: "tokens_total and estimated_usd left null: the agent cannot read its own usage, the orchestrator records the harness figure. tokens_total 105,538 and duration_minutes 12 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 24 tool uses, duration_ms 719,534, 12.0 minutes rounded up)."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-08
---

# HANDOFF-151: C2PA detection (SPEC-059) (build, fix round 2)

## Delegation Summary

`claude-opus-5-5` hands SPEC-059's round-2 verify punch list to `claude-sonnet-5-5`. It is a small fix round on PR #104, branch `chore/spec-059-c2pa-detection`.

- **The verify:** HANDOFF-150, at `7462c9c`, returned ⚠ PUNCH LIST with 2 S items.
- **What it confirmed:** round 1's five items are closed and every gate passes.
- **The rule is unchanged.** DEC-006 rule 2 keeps its contiguous-run wording (jysf's choice). The orchestrator has added the two newly measured differences to rule 4 in this round's commit. **Read rule 4 first.**

## Context the Receiving Agent Needs

Read:
1. **HANDOFF-150's `## Handback`**: the verifier's evidence. It holds the S1 and S8 shapes, the surviving mutants O3 and O4, and the file and line references.
2. The spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-059-*labe.md`, now with 21 fixture rows.
3. `decisions/DEC-006-*.md`, last amendment, rules 2 and 4.
4. HANDOFF-149's Handback, the previous round.
5. `AGENTS.md` §12 and §15, and `guidance/toolchain-brief.md`.

### Items

1. **Kill O3 and O4.** Today, changing `src/audit/mod.rs` ~614–619 so a run *skips* a breaking segment instead of *ending* passes every test.
   - In `src/audit/c2pa.rs` `a_gap_in_z_ends_the_run` (~526), add the case `Z` 1 `a`, `Z` 3 `c`, `Z` 2 `rest` → `[Jumbf, Jumbf, Jumbf]`.
   - In `a_segment_without_the_header_ends_the_run` (~562), add the case `Z` 1 `a`, `Z` 2 without header, `Z` 2 `rest` → `[Jumbf, Jumbf, Jumbf]`.
   - The bytes must be such that *skipping* would complete a C2PA store. Then the mutant names the segments `c2pa` and the test fails.
   - On a scratch copy, not committed, show that O3 (skip a no-header segment) and O4 (skip a gap) each fail a named test. Quote the first failure lines.
2. **Record S1 and S8 as oracle differences.**
   - Add two fixtures to `FIXTURES` in `tests/support/c2pa_shapes.rs`, with relation `Difference`; ExifTool's class is c2pa:
     - `jpeg-split-duplicate-early`: `Z` 1, 2, 2, 3, where the duplicate comes before the box is complete. Ours is all `jumbf`.
     - `jpeg-split-z-out-of-order`: `Z` 1, 3, 2. Ours is all `jumbf`.
   - Build them as the verifier described. Run `just oracle-record`; only `tests/oracle-fixtures/exiftool-c2pa/records.txt` may change, and only by additions.
   - Add the rows to the spec's fixture table, and update the count (21 → 23) in the spec, the CHANGELOG and the test docs.
   - Update the `c2pa_regions` doc comment (`src/audit/mod.rs` ~575–577) to cite rule 4's three split differences.
   - **If ExifTool reads either fixture differently from c2pa:** stop, add a question to `guidance/questions.yaml`, and report.
3. **Fix the verifier's three wording nits:**
   - The CHANGELOG entry's comma splice.
   - The `RegionKind::C2pa` doc: "every segment" means "every segment of the store's run".
   - The spec's fixture table still says "not measured" for `jpeg-split-other`, `png-other` and `webp-other`. Mark them measured at the SPEC-059 build.

### Constraints

- **Red first.** Make one red commit that adds the two new fixtures and the records, then a green commit. It is acceptable if the red commit fails nothing. The new unit cases pass on the current code, since O3 and O4 are mutants, not today's behaviour, and the new fixtures are differences ours already produces. Say so in the handback. The mutant runs are this round's red evidence.
- Do not change rule 2 behaviour, the writer, presets, preview, seeds, `fuzz/Cargo.lock`, or any other record.
- Toolchain:
  - `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`;
  - ExifTool 13.55: run it, never read its source, never pass `-m`;
  - macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.

## Expected Deliverables

Write these in this file's `## Handback` → Execution notes:
- the SHAs;
- the O3 and O4 failure lines;
- the two fixtures' ExifTool readings;
- the gates:
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
  - `just lint`;
  - `just lint-fuzz`;
  - stable clippy;
  - `cargo fmt --check`;
  - `just validate`;
  - `git diff --stat` of `tests/oracle-fixtures/`;
- any deviation.

No fuzz smoke is needed: `src/` changes only in doc comments.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter. Leave `tokens_total: null`, with a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`, the spec's `task.cycle` → `verify`, and the timeline line → `[x]`.
4. Commit and push to the same branch, with Conventional Commits naming SPEC-059, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
5. Comment on PR #104. Do not merge or enable auto-merge.

**If blocked:** set `handoff.status` → `rejected` and `handback.status` → `blocked`, add a question to `guidance/questions.yaml`, commit and push.

### Housekeeping

- Worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, on its checked-out branch. Never cd to the main repository.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-059-c2pa-detection`, PR #104.
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** yes (items 1 and 2, and the three wording nits).
- **SHAs:** red `11047176` (fixtures, records, unit cases), green `32d36bd3` (docs, counts, nits); handback commit follows.
- **Red evidence:** the new unit cases and fixtures pass on current code (O3/O4 are mutants; the two fixtures are differences ours already produces). The mutant runs are the red. On a scratch edit of `src/audit/mod.rs` (reverted, never committed; `git status` showed only intended files):
  - O3 (skip a no-header segment: `continue` on the short-data and header-mismatch exits, `break` only on a Z mismatch): `a_segment_without_the_header_ends_the_run` FAILED at `src/audit/c2pa.rs:583:9`, `left: [C2pa, Jumbf, C2pa]`, `right: [Jumbf, Jumbf, Jumbf]` (the new case). `a_new_z_1_of_the_same_en_ends_the_run` also failed.
  - O4 (skip a gap: `continue` when `z != next_z`): `a_gap_in_z_ends_the_run` FAILED at `src/audit/c2pa.rs:545:9`, `left: [C2pa, Jumbf, C2pa]`, `right: [Jumbf, Jumbf, Jumbf]` (the new case). `a_duplicate_z_ends_the_run` and `a_new_z_1_of_the_same_en_ends_the_run` also failed.
- **ExifTool 13.55 readings (via `just oracle-record`):**
  - `jpeg-split-duplicate-early` (Z 1, 2, 2, 3): first JUMDType `(c2pa)`, then `(c2ma)`, plus `Warning: Duplicate JUMBF sequence number`. Class c2pa, as expected.
  - `jpeg-split-z-out-of-order` (Z 1, 3, 2): `(c2pa)` then `(c2ma)`, no warning. Class c2pa, as expected.
- **Records:** `git diff --stat tests/oracle-fixtures/`: `exiftool-c2pa/records.txt | 7 +++++++`, additions only. `fuzz/Cargo.lock` unmodified.
- **Gates:** `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` pass (1990 passed, 0 failed, 28 ignored, 0 `SKIP`); `just lint` pass; `just lint-fuzz` pass; `cargo +stable clippy --all-targets` clean; `cargo fmt --check` clean; `just validate` pass (60 artifacts). No fuzz smoke (src changed only in doc comments).
- **Nits:** CHANGELOG comma splice split into two sentences (and "21 fixtures with three recorded differences" is now "23 fixtures with five"); `RegionKind::C2pa` doc says "every segment of the store's run (rule 2)"; the spec's `jpeg-split-other`, `png-other`, `webp-other` rows now say measured at the SPEC-059 build.
- **Deviation:** none. The `c2pa_regions` doc comment now cites all three split differences (the handoff said "three"; the third is the original out-of-order one).

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null: the agent cannot read its own usage; the orchestrator records it
- **Estimated USD:** null
- **Duration (minutes):** about 25
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none
- **Follow-up work identified:**
  - none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Build the mutants first to size the unit cases; the handoff's case recipe worked as written.
