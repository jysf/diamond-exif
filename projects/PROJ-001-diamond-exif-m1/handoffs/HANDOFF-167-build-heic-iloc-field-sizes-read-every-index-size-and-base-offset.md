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
  id: HANDOFF-167
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-16
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-064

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

# HANDOFF-167: HEIC iloc field sizes (SPEC-064) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-064 to `claude-sonnet-5-5` (implementer) for its **build**.

The HEIC walker refuses an `iloc` whose `base_offset_size` or `index_size` is anything but 0, 4 or 8. ExifTool 13.55 reads the item at every size from 0 to 15, so today we read less than ExifTool, and `HeicMetadata::unread_items()` does not count it.

jysf chose on 2026-12-16 to decode the field and read at least what ExifTool reads. The rule is the **DEC-025 amendment of 2026-12-16**. The one place we read more is **DEC-026 difference 11** (amendment of the same date). Both are proposed in the design commit and accepted when this spec merges.

- **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-064-heic-iloc-field-sizes-read-every-index-size-and-base-offset.md`. Its measured table holds 21 rows (I1 to I6, B1 to B6, X1, O1, O2, L1) with ExifTool's reading, today's, and the expected one after this spec.
- **Branch:** `chore/spec-064-heic-iloc-field-sizes`. The PR is opened with the design commit; its number is in the spec's timeline once pushed, or run `gh pr view --json number`.

## Context the Receiving Agent Needs

### Read, in this order
1. `AGENTS.md` (conventions), `guidance/toolchain-brief.md`.
2. The spec: Goal, Measured, Inputs, Outputs, Acceptance Criteria, Failing Tests and Notes. It names every file and line you need.
3. DEC-025: the `iloc` bullet in "Policy detail" and its amendment at the end.
4. DEC-026: "Issues, halts and bounds", "Recorded differences" and its amendment (difference 11).
5. **The judge apparatus from SPEC-061, to add rows to:**
   - `tests/support/heic_item_shapes.rs` (`Spec`, `Row`, `Rel`, `rows()`);
   - `tests/support/heic_item_judge.rs`;
   - `tests/heic_items_oracle.rs`;
   - `examples/oracle_record.rs` (`record_heic_items`).

### Constraints
- `test-before-implementation`: a red commit first (failing tests, new rows, seeds and the records' new sections), then green.
- `oracle-must-be-shown-red` and `exiftool-never-linked`.
- `panic-free-library`, `forbid-unsafe-code`, `no-io-in-library`.
- `fuzz-target-per-surface`: the model and seeds.
- No new dependency.

### What must not move
- Every existing `records.txt` section, golden file, seed and judge row stays byte-identical. Only additions are allowed.
- Every `heic_walk.rs` expectation for `offset_size` and `length_size` stays as it is.
- If an existing expectation must change, list it in the handback with the reason. If an existing record changes, stop and report.

### Toolchain
- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`, and stable clippy too.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`, and run every ExifTool call under an alarm.
- ExifTool 13.55: run it, never read its source, never pass `-m`. Its Perl "uninitialized value" lines on stderr (row O1) are not ExifTool warnings.
- Re-record with `just oracle-record`. Run it twice: the second run must leave no diff.
- Use `cargo test --no-fail-fast` when looking for every failing expectation; plain `cargo test` stops at the first failing binary.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes:
1. The red and green SHAs, and each red test with its printed failure line.
2. The change, with file and line, for the walker, the error variant and its three index tables, the builders, the rows, the model and the seeds.
3. **AC5's mutants**, each formed in scratch and reverted, with the named tests that fail:
   - today's size check;
   - `be_bytes` for wide fields;
   - a fitting wide value taken as 0;
   - one issue for both fields;
   - an issue for v0's reserved nibble.

   Also the model fault caught by a seed, and `red_j3_difference_11_flipped_to_agree`.
4. **AC4 evidence:** `git diff --stat origin/main -- tests/oracle-fixtures tests/golden fuzz/seeds` (additions only), and the second `just oracle-record` run leaving no diff.
5. "Decided where the DEC is silent", if anything, measured with ExifTool where it can show it.
6. **Gates:**
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass and `SKIP` counts);
   - `just validate`, `just forbid-unsafe`;
   - a 60 s `just fuzz-smoke heic_boxes` (run count);
   - the seed count, and `git status --short fuzz/seeds fuzz/Cargo.lock`.

## Out of Scope

- The `offset_size` and `length_size` rules (measured equal to ExifTool).
- HEIC parity on the full selector set (SPEC-062), its mutated-copy red-proofs (SPEC-065), audit wiring (SPEC-063).
- The TIFF engine (SPEC-066).
- Construction method 2.
- Editing DEC-025 or DEC-026: propose wording in the handback instead.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter, with `tokens_total: null` and a note that the orchestrator records it from the harness. Do not estimate tokens or duration.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, and the spec's `task.cycle` → `verify`.
4. Tick the timeline's build line: `- [x] build — HANDOFF-167 (claude-sonnet-5-5): <date>, red <sha>, green <sha>; …`.
5. Commit and push to the PR branch. Use Conventional Commits naming SPEC-064, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Do not merge or enable auto-merge.

**If blocked:** fill what you can; set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`; add a question to `guidance/questions.yaml`; commit and push.

### Housekeeping
- Worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository. Use absolute paths.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Leave `fuzz/Cargo.lock` unchanged. Never kill a process you did not start. Leave no background processes.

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
