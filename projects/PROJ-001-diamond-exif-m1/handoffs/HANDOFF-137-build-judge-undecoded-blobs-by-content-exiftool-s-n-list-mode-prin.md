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
  id: HANDOFF-137
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-07
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-050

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

# HANDOFF-137: Judge undecoded blobs by content (SPEC-050)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-050 to `claude-sonnet-5-5` (implementer) for the **build** cycle. It is one part: AC1 to AC8, red then green, and it ends with the PR opened.

The change is test-harness only:
- new helpers in `tests/support/exif_block_judge.rs`: `BLOB_SELECTORS`, `blob_selector_args`, `has_blob`, `fill_blobs`, `read_block_text`, plus `skip_value` and `json_text` moved from the order sweep;
- the five ExifTool call sites switched to `read_block_text`;
- the two `precedence` pins updated;
- 4 records re-recorded (16 lines);
- new tests in `tests/exif_block_oracle.rs`;
- one CHANGELOG entry.

The design is measured against ExifTool 13.55: see the spec's "Measured at design". If a measured fact does not reproduce, add a question to `guidance/questions.yaml`, stop and report. Facts that would not reproduce include JSON key order, the `CopyN` keys, the `base64:` or plain-string form, and which records change. Do not loosen a check to fit.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §12 and §15 ("During build").
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-050-judge-undecoded-blobs-by-content-exiftool-s-n-list-mode-prin.md`**. This is the source of truth, above all the Outputs table, the `fill_blobs` steps, AC1 to AC8, the Failing Tests and the Non-Goals.
4. `tests/support/exif_block_judge.rs`, the whole file (425 lines).
5. `tests/exif_block_order_sweep_live.rs`, lines ~230–425: `skip_value`, `parse_json`, `blob_len`, `exiftool_json`, `json_text`, and its tests `json_text_passes_valid_json_unchanged` and `json_text_refuses_a_non_utf8_byte`.
6. The five call sites:
   - `tests/exif_block_live.rs` ~155–205;
   - `tests/exif_block_oracle.rs` `read_live` ~420–440;
   - `tests/exif_block_policy_live.rs` ~285–315 and ~545–560;
   - `tests/support/exif_block_records.rs` `record_shape` ~593–640.
7. `tests/exif_block_oracle.rs`: `exif_block_records_replay` (~77), `must_fail` / `section_mut` / `first_entry` and the comparator red tests (~214–380), `judge_is_red_on_shape` (~511) and `exif_value_offset` (~588).
8. `tests/support/exif_block_shapes.rs` ~1360–1405: the `oecf-sfr-dsd` and `precedence` shapes.
9. The 4 records: `tests/oracle-fixtures/exiftool-exif-block/precedence-{le,be}.txt` and `oecf-sfr-dsd-{le,be}.txt`.

### Decisions that apply

- `DEC-023`: never pass `-m` to ExifTool, and judge what ExifTool prints. The blob run follows both. ExifTool is run, never read or linked.

### Constraints that apply

- `test-before-implementation`. The red commit holds the new tests, plus stubs of the new judge items, so the tests compile:
  - `fill_blobs` returns `Err("unimplemented")`;
  - `has_blob` returns `false`;
  - `read_block_text` returns the plain decoded text;
  - the call sites are already switched to `read_block_text`.

  At red:
  - the AC1 unit tests fail;
  - AC2 and AC3 fail, because the judge passes the corrupted file;
  - AC5 fails, because the record has no hex;
  - the replay's new no-`use -b` assertion fails.

  Record each with its printed line.
- Five-lint deny set in tests too, where the file already denies; follow each file's existing `allow`s. `#![forbid(unsafe_code)]`.
- No change to `src/`, `fuzz/` or any DEC. Records: only the 4 named files may change, and only their `(Binary data` lines. `just oracle-record` rewrites every oracle, so check `git status` and `git diff --stat` after it; any other file it changes is a deviation to stop on and report.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also runs on stable 1.100.1: `cargo +stable clippy --all-targets -- -D warnings`.
- ExifTool 13.55 is installed. The live tests need `DIAMOND_EXIF_REQUIRE_ORACLE=1` so that a missing ExifTool fails rather than skips.
- Focused runs:
  - `cargo test --test exif_block_oracle -- --nocapture`;
  - `cargo test --test exif_block_live --test exif_block_policy_live --test exif_block_order_sweep_live`.
  - Read each file's header for its `#[ignore]` tests, and run those named in AC6 with `--ignored` where the file says so.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.

### Prior related work

- SPEC-026 verify round 1 found the blind spot and added `decode_lossless` and `-ec`.
- SPEC-041 added the JSON scanner in the order sweep.
- SPEC-051 moved the sweeps onto `decode_lossless`.

## Expected Deliverables

- AC1 to AC8, red then green.
- **Written into this file's `## Handback` → Execution notes, not only in your reply.** The verifier reads this file:
  1. The red and green SHAs.
  2. Each red test with the line it printed at red.
  3. At green:
     - the 16 new record lines, or the 8 distinct values with their counts;
     - `git diff --stat` of `tests/oracle-fixtures/`;
     - the records' total bytes against `SIZE_LIMIT`;
     - the AC2 and AC3 red messages.
  4. AC8: with `read_block_text` made to skip the blob run, on a scratch copy and not committed, what each of AC2, AC3, AC5 and the replay printed.
  5. How many live runs made the blob run, per test file. Count with a temporary print or a counter; do not commit the counter.
  6. Every gate's result:
     - `just lint`;
     - `just lint-fuzz`;
     - stable clippy;
     - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`, with its pass count and `SKIP` count;
     - `just validate`;
     - `git diff --stat origin/main`.
  7. Any deviation.

## Out of Scope

- The list-mode selectors and the `# args:` line.
- `exif_block_sweep_live.rs` and its own `listing`.
- The order sweep's `parse_json` and `blob_len`. They stay in the order sweep; only `skip_value` and `json_text` move.
- `from_utf8_lossy` in the other oracle readers (SPEC-053).
- `src/`, fuzz, DECs.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter. Leave `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section, including the deliverables above and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, the spec's `task.cycle` → `verify`, and the build line in its timeline to `[x]`.
4. Commit, push and open the PR against `main`:
   - Use Conventional Commits naming SPEC-050, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
   - The PR body names HANDOFF-137, SPEC-050, STAGE-014, PROJ-001 and DEC-023, and ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
   - Do not merge or enable auto-merge.

**If blocked:**
1. Fill what you can.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`.
3. Add a question to `guidance/questions.yaml`.
4. Commit and push.

### Housekeeping

- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, on its checked-out branch `chore/spec-050-judge-binary-blobs-by-content`. It holds this design and is pushed.
- `fuzz/Cargo.lock` must stay as committed. Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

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
