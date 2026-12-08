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
  id: HANDOFF-144
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-058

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

# HANDOFF-144: IPTC and ICC passthrough check (SPEC-058) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-058 to an independent `claude-opus-5-5` (verifier) for the **verify** cycle. You did not build this. Review it cold, and check every claim against git and disk yourself; do not take the build handback's numbers on trust.

- **PR:** #103, branch `chore/spec-058-iptc-icc-passthrough`.
  - The branch also carries STAGE-020's frame commits from PR #102, which is not merged. Judge only the SPEC-058 diff.
- **Design:** `0c1d0d4`.
- **Build commits:** red `1477e58`, green `b9d5711`, handback `7113b08`. The orchestrator's cost and handoff commit follows.

The change is test-only:
- `tests/support/passthrough_shapes.rs`: four code-built fixtures, the hand-typed expectation table, and the judge over two ExifTool runs;
- `tests/passthrough_oracle.rs`: the live grid, the replay, the seven red-proofs and the table cross-check;
- 4 records under `tests/oracle-fixtures/exiftool-passthrough/`;
- a section of `examples/oracle_record.rs`;
- one CHANGELOG entry.

You make no code changes: you return one verdict.

## Context the Receiving Agent Needs

### Primary

1. `AGENTS.md` §12 and §15 ("During verify", oracle-must-be-shown-red, the lossless-decode rule).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-058-iptc-and-icc-passthrough-check-measure-what-each-preset-does.md`**: Measured at design (the 20-cell table), Outputs, AC1 to AC8, Failing Tests, Non-Goals.
4. The build handback, `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-143-*.md`, including its three deviations:
   1. AC6 M4 is caught by the JPEG writer's own self-check before ExifTool sees it;
   2. the red commit holds no records, so the red-proofs failed on a missing file;
   3. an extra test, `committed_records_match_live`.
5. `src/policy.rs` (`StripPolicy::spec`, `removes_carriers`, `png_chunk_rule`), DEC-009, DEC-021 clause 4, DEC-022.

### What to check

1. **The expectation table is right and independent.**
   - Check every one of the 20 cells of `expect` against DEC-009 and DEC-021 yourself, not against the code.
   - Is `expect_table_matches_policy` a real second typing? Or does it derive the answer from the same source as `expect`, so that both would agree when wrong? Plant a wrong cell in a scratch copy and confirm a test fails.
2. **The fixtures are what AC1 says.**
   - Run ExifTool on each fixture yourself. Each must read the same ICC bytes (`oracle_png::icc_profile()`, 161 bytes), `ProfileDescription` abcd, `GPSLatitude` 10, and `Keywords`/`By-line` in JPEG, TIFF and PNG; WebP must read no IPTC.
   - Check that each carrier is where the spec puts it: APP2 and APP13, tags 0x8773 and 0x83BB, `iCCP` and `zTXt` `Raw profile type iptc`, `ICCP` with the `VP8X` flag.
   - No existing shape's bytes may change.
3. **The judge enforces each rule as written.** Read `judge` against R1 to R6:
   - Is R1 a byte comparison of the full profile (not a length, prefix or description only)?
   - Does R4 or R5 match any `IPTC` group line, or only the two tags? Is that enough?
   - Does an empty or failed ExifTool run read as "removed" when it should be an error? Try a run that prints nothing at all for a kept cell.
   - Name every rule you can make pass wrongly.
4. **Red-proofs and mutants.**
   - Confirm each `red_*` test edits what its name says and that its control passes. The strong red is "the stub accepts the edit": reproduce it on the tip, in a scratch copy, by stubbing `judge`.
   - Re-run AC6's mutants M1 to M3 in a scratch clone.
   - Judge deviation 1, M4. Is the self-check's refusal acceptable evidence, or should the test also see ExifTool's reading? Run M4 with the self-check off, as the builder did.
   - Try at least two mutants of your own in the judge, for example comparing the ICC length only, or ignoring `By-line`.
5. **Records.**
   - Do they hold what Outputs says?
   - In a scratch clone, `just oracle-record` must change nothing anywhere.
   - `committed_records_match_live` (deviation 3): is it sound, and does it fail on a stale record?
6. **Lossless decode.** The new files pass `tests/lossless_decode.rs`. Check that no ExifTool output reaches a comparison by any lossy or `unwrap_or` decode.
7. **CHANGELOG** (AC8).
8. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP` lines);
   - `just validate`;
   - `git diff --quiet origin/main -- src/ fuzz/ decisions/`;
   - `gh pr checks 103`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Clippy also runs on stable 1.100.1.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Do scratch and mutation work under `/private/tmp/claude-501/spec058-verify/`, in a clean clone with its own `CARGO_TARGET_DIR`.
  - In the worktree you may run tests, but you must leave `git status` clean apart from your handback edit.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST or ❌ REJECTED. A punch list sizes each item S, M or L, names the file and line, and says what would fix it. Write the evidence for each check into this file's `## Handback`.

## Out of Scope

- Making fixes (the orchestrator routes them).
- `src/`, `fuzz/`, DECs, AGENTS.md; behaviour outside the 4 × 5 grid (the spec's Non-Goals).

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `verdict`;
   - `basis: agent-result`;
   - `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section.
3. Set `handoff.status` and `handback.status` → `completed`.
4. Commit on the branch, ending the message with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push. Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch; never cd to the main repository.
5. Reply with the verdict and the evidence for each check.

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
