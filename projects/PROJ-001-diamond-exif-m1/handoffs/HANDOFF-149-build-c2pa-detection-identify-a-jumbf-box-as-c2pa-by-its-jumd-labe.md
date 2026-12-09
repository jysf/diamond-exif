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
  id: HANDOFF-149
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: pending                  # pending | accepted | completed | rejected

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

# HANDOFF-149: C2PA detection (SPEC-059) (build, fix round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-059's verify punch list to `claude-sonnet-5-5` (implementer). It is a fix round on PR #104, branch `chore/spec-059-c2pa-detection`.

- **The verify:** HANDOFF-148, verified at `b3ecb3c`, handback commit `24b2828`.
- **Its verdict:** ⚠ PUNCH LIST, 5 items, all S.
- **What is sound already:**
  - Nothing outside the region name changes. The verifier compared `exif-audit` and `strip` over 4,209 files.
  - All seven named mutants are killed.
  - All gates pass.

Two decisions by jysf (2026-12-08) shape this round:
1. **The code follows DEC-006 rule 2 as now reworded.** Read the rule in `decisions/DEC-006-*.md`, last amendment, rule 2; the orchestrator rewrote it in this round's commit. In short:
   - A split store is the `Z` = 1 segment plus the run of later same-`En` segments with `Z` = 2, 3, … in order, with no gap, each repeating the 8-byte `LBox`/`TBox` header.
   - The run ends at the first same-`En` segment that breaks this: a gap, a duplicate, no header, or a new `Z` = 1. Segments of other `En` values in between do not end it.
   - The box is reassembled from the run and judged by rule 1.
   - Only the run's segments are named `c2pa`.
2. **The `audit` fuzz seeds are a follow-up spec, not this round.** The question is answered in `guidance/questions.yaml`. Do not add seeds.

## Context the Receiving Agent Needs

### Read first

1. `AGENTS.md` §12 and §15, and the lint rules.
2. `guidance/toolchain-brief.md`.
3. The spec: `projects/PROJ-001-diamond-exif-m1/specs/SPEC-059-c2pa-detection-identify-a-jumbf-box-as-c2pa-by-its-jumd-labe.md`.
4. **`projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-148-*.md` → `## Handback`.** It is the verifier's evidence, with the 10 split shapes it measured with ExifTool and the punch list's file and line references.
5. The reworded DEC-006 amendment (rules 2 and 4).
6. The build handback, HANDOFF-147.

### The punch list, as routed

1. **P1 (rule 2 in code).** Change the split-store logic in `src/audit/mod.rs` (`is_split_c2pa_store` and the naming near lines 500 to 530) to rule 2 exactly. This replaces the verifier's item 3.
   - Update the unit test that pins today's behaviour (`src/audit/c2pa.rs` ~413): it names a non-header continuation `c2pa`, and rule 2 now says `jumbf`.
   - Add wiring unit tests for each way a run ends:
     - a gap;
     - a duplicate `Z`;
     - no header;
     - a new `Z` = 1 of the same `En`;
     - an other-`En` segment in between, which does **not** end the run.
2. **P2 (kill M9 and M10).** Add the two tests in the verifier's items 1 and 2:
   - a continuation that carries 8 non-header bytes, so the reassembled length would reach `LBox`;
   - a repeated `LBox` 1 to 8 bytes beyond the reassembled data.

   Both expect `[jumbf, jumbf]`. Re-run M9 (drop the header-repeat check) and M10 (count the repeated header into the total) on a scratch copy; each must fail a named test.
3. **P3 (record the split shapes against ExifTool).** Add the verifier's split shapes to the oracle test as code-built fixtures, measured live. The spec names 15 fixtures; this makes it 15 + N.
   - **Required:**
     - the `Z` gap (1, 3);
     - two `Z` = 1 boxes sharing an `En`;
     - `Z` = 2 before `Z` = 1;
     - a continuation that does not repeat the header;
     - a duplicate `Z`.
   - **Optional:** any other of the verifier's shapes.
   - Under the new rule, the first two should now **agree** with ExifTool (the verifier measured jumbf/no `JUMDType` for the gap, and json for the second box).
   - `Z` = 2 before `Z` = 1 is a **difference** (ExifTool reads c2pa; ours `[jumbf, jumbf]`). Rule 4 records it.
   - For the duplicate and the no-header cases, the verifier measured agreement under the old code. Measure them under the new rule.
   - **If any fixture reads differently from the relation you expect from rule 2: stop.** Add a question to `guidance/questions.yaml` and report. Do not change the rule or the fixture to make it pass.
   - Re-record with `just oracle-record`. Only `tests/oracle-fixtures/exiftool-c2pa/records.txt` may change.
   - Add these rows to the spec's fixture table, and update the fixture count in the spec, the test docs and the CHANGELOG if they state it.
4. **P4 (comments).** At `src/audit/mod.rs` ~504–507 and `src/audit/c2pa.rs` ~424–425, the comments say the out-of-order case is "not measured". Cite rule 4's recorded difference instead.
5. **P5 (judge gap for the no-`JUMDType` fixtures).** In `tests/support/c2pa_shapes.rs`, `judge` (~438):
   - For a fixture whose expected class is `none`, require at least one JUMBF-specific warning. The recorded strings are:
     - `Truncated JUMD directory` and `Unrecognized JUMBFDescr box` for the short `jumd`;
     - `Invalid JUMBF segment` and `Invalid JUMBF size or missing JUMBF chunk` for `LBox` 0.
   - Reject any container-level warning, on every fixture: `JPEG format error`, `Corrupted PNG image`, `Error reading RIFF file`. More generally, take a list and document it.
   - Add a red-proof: swap `jpeg-short-jumd`'s warnings for `JPEG format error` in an in-memory copy of the record; it must be judged `Err`. Its control is the unedited section, judged `Ok`.

### Constraints

- `test-before-implementation`: one red commit, then green.
  - **The red commit holds:** P1's new and changed unit tests, P2's tests, P3's fixtures with their expectations and the re-recorded record, and P5's judge change with its red-proof.
  - **At red these fail:** P1's run-end tests, P2's tests (if M9/M10 is the live behaviour), and the P3 fixtures whose naming changes. Record each with its printed line.
  - **The green commit holds** the `src/audit` change and P4.
- `oracle-must-be-shown-red`: P5's red-proof, and M9 and M10.
- Do not touch the writer, presets, preview, seeds, `fuzz/Cargo.lock`, or any record other than the c2pa one.
- The fuzz harness model (`fuzz/shared/audit_invariants.rs`) must follow rule 2. Update it if it models the split run, and check that `the_audit_fuzz_harness_agrees_on_every_fixture` still covers the new fixtures.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also runs on stable: `cargo +stable clippy --all-targets -- -D warnings`.
- ExifTool 13.55: run it, never read its source, never pass `-m`.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.

## Expected Deliverables

Write these in this file's `## Handback` → Execution notes:
1. The red and green SHAs.
2. Each red test with its printed line.
3. The new fixtures as a table: ExifTool's class and warnings, ours, and the relation.
4. M9 and M10, with first failure lines. Re-run M5 and M6 too.
5. The gates:
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just lint`, `just lint-fuzz`, stable clippy, `cargo fmt --check`;
   - the 60 s smokes of `audit` and `jpeg_segments`;
   - `just validate`;
   - `git diff --stat` of `tests/oracle-fixtures/`.
6. Any deviation.

## Out of Scope

- The `audit` fuzz seeds (follow-up spec).
- Manifest parsing, HEIC, `XLBox`.
- Any DEC wording change. Propose wording in the handback if the code shows the rule is wrong.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter. Leave `tokens_total: null`, with a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`, the spec's `task.cycle` → `verify`, and the timeline's line for this round to `[x]`.
4. Commit and push to the same branch and PR (Conventional Commits naming SPEC-059, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`).
5. Comment on PR #104 with a one-paragraph summary. Do not merge or enable auto-merge.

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
