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
  id: HANDOFF-141
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-07
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-053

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

# HANDOFF-141: Lossless decode in every oracle reader (SPEC-053)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-053 to `claude-sonnet-5-5` (implementer) for the **build** cycle. It is one part: AC1 to AC8, red then green, and it ends with the PR opened.

The change is test-harness only:
- `decode_lossless` moves from the block judge to `tests/support/tools.rs`;
- 33 class A sites switch to it;
- 1 class B site reads strictly;
- every other `from_utf8_lossy(` in `tests/` and `examples/` gets a `// lossy-ok:` mark;
- a new guard, `tests/lossless_decode.rs`, enforces the marks;
- a live red test goes in `tests/strip_oracle.rs`;
- one record is re-recorded;
- one CHANGELOG entry.

The design is measured. The spec's "Measured at design" gives the site table and the prototype re-record: only `exiftool-strip/com-over-embedded.txt` changes, on 6 lines, and the full suite passed on the prototype. If something does not reproduce, add a question to `guidance/questions.yaml`, stop and report. That covers:
- a class A site that turns out not to be ExifTool output;
- a record beyond that one changing;
- a live comparison failing on a doubled backslash.

Do not loosen the decoder or the guard to fit.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §12, §15 ("During build" and the lossless-decode rule).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-053-lossless-decode-in-every-oracle-reader-move-the-remaining-ex.md`**. This is the source of truth: the class table, the class A site table, Outputs, AC1 to AC8, the Failing Tests, Non-Goals and Notes.
4. `tests/support/exif_block_judge.rs`: `decode_lossless` and the module doc.
5. `tests/exif_block.rs` ~1575–1720: `exif_block_judge_is_the_only_copy` and the SPEC-051 sweep guard.
6. `tests/support/tools.rs`: the header, `exiftool_version`, `run_exiftool_raw`, `run_exiftool_full` and the test module.
7. Each class A file at the listed lines, and `tests/jpeg_oracle.rs` ~450–465.
8. `tests/strip_oracle.rs` (`live_gate`, `strip_records_replay_and_reproduce`), `tests/support/strip_records.rs` (`run_exiftool`) and `tests/support/strip_shapes.rs` ~1040–1095 (`com-over-embedded`).

### Decisions that apply

- `DEC-023`: never pass `-m`, and judge what ExifTool prints. ExifTool is run, never read or linked.

### Constraints that apply

- `test-before-implementation`. The red commit holds:
  - `tests/lossless_decode.rs`;
  - the AC5 test;
  - the updated `exif_block_judge_is_the_only_copy`.

  At red:
  - `every_lossy_decode_is_marked` fails, listing the unmarked sites; give the count;
  - `decode_lossless_has_one_definition` fails (the definition is in the judge);
  - AC5 fails (both readings are the same U+FFFD line);
  - `exif_block_judge_is_the_only_copy` fails.

  Record each with its printed line.
- Each file keeps its existing lint `allow`s. `#![forbid(unsafe_code)]`.
- No change to `src/`, `fuzz/` or any DEC. Records: only `com-over-embedded.txt` may change. `just oracle-record` rewrites every oracle, so check `git status` straight after; any other changed file is a deviation to stop on.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also runs on stable 1.100.1: `cargo +stable clippy --all-targets -- -D warnings`.
- ExifTool 13.55 is installed; run live tests with `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
- `just oracle-record` takes about 2 min 40 s.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.

## Expected Deliverables

- AC1 to AC8, red then green.
- **Written into this file's `## Handback` → Execution notes, not only in your reply.** The verifier reads this file:
  1. the red and green SHAs;
  2. each red test with its printed line, and the count of unmarked sites at red;
  3. at green:
     - the exact count of marked class C lines, by reason;
     - the scanned file count;
     - `git diff --stat` of `tests/oracle-fixtures/`;
     - the AC5 lines;
  4. AC8's three variants, on a scratch copy and not committed, with what each printed;
  5. every gate:
     - `just lint`;
     - `just lint-fuzz`;
     - stable clippy;
     - `cargo fmt --check`;
     - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`, with its pass count and `SKIP` count;
     - `just validate`;
     - `git diff --stat origin/main`;
  6. any site you classed differently from the spec, with the reason;
  7. any deviation.

## Out of Scope

- `src/`, `fuzz/`, DECs, AGENTS.md.
- Any change to what a test compares, its selectors, a record format or a comparison rule.
- Lossless decoding of our own processes' output (class C).

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter. Leave `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, the spec's `task.cycle` → `verify`, and the build line in its timeline to `[x]`.
4. Commit, push and open the PR against `main`:
   - Use Conventional Commits naming SPEC-053, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
   - The PR body names HANDOFF-141, SPEC-053, STAGE-014, PROJ-001 and DEC-023, and ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
   - Do not merge or enable auto-merge.

**If blocked:**
1. Fill what you can.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`.
3. Add a question to `guidance/questions.yaml`.
4. Commit and push.

### Housekeeping

- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, on its checked-out branch `chore/spec-053-lossless-decode-every-oracle-reader`. It holds this design and is pushed.
- Never cd to the main repository.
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
