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
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 148981             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 16
  branch: chore/spec-053-lossless-decode-every-oracle-reader
  pr: https://github.com/jysf/diamond-exif/pull/99
  completed_at: 2026-12-07               # YYYY-MM-DD
  notes: "tokens_total left null: the orchestrator records the harness figure. See Execution notes for deviations (guard file-count floor 80, not 100). tokens_total 148,981 and duration_minutes 16 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 51 tool uses, duration_ms 901,239, 15.0 minutes rounded up), replacing the builder estimate of 60 minutes. estimated_usd null."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-07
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

- **Branch / PR:** chore/spec-053-lossless-decode-every-oracle-reader / https://github.com/jysf/diamond-exif/pull/99
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes (AC4's file-count floor is 80, not the spec's 100: see Deviations)
- **Red SHA:** `3a5e7a2` (tests only). **Green SHA:** `96a586a`.
- **Red, at `3a5e7a2`** (ExifTool 13.55, `DIAMOND_EXIF_REQUIRE_ORACLE=1`):
  - `every_lossy_decode_is_marked`: `108 unmarked or mis-marked lossy decode(s):` = 107 unmarked `from_utf8_lossy(` lines + `tests/support/exif_block_judge.rs:78: defines decode_lossless outside tests/support/tools.rs`.
  - `decode_lossless_has_one_definition`: `exactly one file defines decode_lossless, and it is tests/support/tools.rs` with `left: ["tests/support/exif_block_judge.rs"]`.
  - `strip_reader_sees_a_changed_non_utf8_byte`: `assertion left != right failed: a changed invalid byte must change the line` (both lines `before-` then four U+FFFD).
  - `exif_block_judge_is_the_only_copy`: `the judge lost pub use crate::tools::decode_lossless;`.
  - `the_guard_is_red_on_a_planted_lossy_decode` and `the_guard_sees_every_file` pass at red (the latter after the floor change).
- **Green, at `96a586a`:**
  - Marked class C lines: 72 (the guard prints `scanned 87 files, 72 marked lines`). `not ExifTool output` 69: the test binary re-running itself 21; a chunk code, carrier or canary in a name or message 33; our probe child or cargo output 6; the /usr/bin/time child 2; our CLI 2; a timeout test child 1; `ps` 1; our own file bytes 1; our own fixture bytes 1; our own label bytes 1. `diagnostic only` 3: the render checker's message 2, the planted fault in `exif_block.rs` 1.
  - Scanned files: 87 (`.rs` under `tests/` and `examples/`).
  - `git diff --stat tests/oracle-fixtures/` after `just oracle-record` (2 min 12 s): `exiftool-strip/com-over-embedded.txt | 12 ++++++------`, 1 file, 6 insertions, 6 deletions; `git status` showed no other change; no file under `tests/oracle-fixtures/` holds U+FFFD (`grep -c` gives 0 on the re-recorded file).
  - AC5 at green: `strip_reader_sees_a_changed_non_utf8_byte ... ok`; the original's Comment holds `\xff\xd8`, the changed copy's holds `\xff\xd9`, so the lines differ.
- **AC8, in the committed tree then reverted with `git checkout --`, nothing committed:**
  1. `strip_records::run_exiftool` stdout back to `String::from_utf8_lossy`: `strip_reader_sees_a_changed_non_utf8_byte` FAILED and `strip_records_replay_and_reproduce` FAILED (`tests/strip_oracle.rs:295`, the live-vs-committed comparison); `36 passed; 2 failed`.
  2. `tests/support/sweep.rs:155` back to an unmarked `from_utf8_lossy`: `every_lossy_decode_is_marked` FAILED naming `tests/support/sweep.rs:155: lossy decode without lossy-ok:`.
  3. A second `fn decode_lossless(` appended to `tests/support/sweep.rs`: `decode_lossless_has_one_definition` FAILED, `left: ["tests/support/sweep.rs", "tests/support/tools.rs"]`; `every_lossy_decode_is_marked` also named it.
- **Gates (all at the green tree):** `just lint` clean; `just lint-fuzz` clean (stable clippy 0.1.100); `cargo +stable clippy --all-targets -- -D warnings` clean; `cargo fmt --check` clean; `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 52 `test result: ok` lines (51 binaries and the doctests), 1903 tests passed, 0 failed, 0 `SKIP` lines; `just validate` passed (54 artifacts, 244 parse); `git diff --stat origin/main`: 43 files, 763 insertions, 124 deletions (design docs included); `src/`, `fuzz/`, `decisions/`: no change.
- **Sites classed differently from the spec:** none. Class A: 33 converted (tools.rs 4 (175, 211, 230, 231), strip_records 2, tiff_records 2, i3_records 3, sweep 1, audit_tags 2, inventory_oracle 2, oracle_record 7, strip_png_sweep_live 1, strip_webp_sweep_live 2, strip_png_live 1, strip_webp_live 2, audit_png_webp_oracle 2, real_shapes 1, strip_png_webp_oracle 1). Class B: `jpeg_oracle.rs` (strict `from_utf8`, naming the record).

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null (the orchestrator records the harness figure)
- **Estimated USD:** null
- **Duration (minutes):** about 60
- **Source of the number:** none available to the implementer

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - AC4 `the_guard_sees_every_file`: the spec's floor of 100 `.rs` files does not reproduce: `tests/` plus `examples/` hold 87 at this commit (`find tests examples -name '*.rs'`). The floor is 80; the other floors (the two named files, at least 70 marked lines, here 72) are as specified.
  - The doc comment above `block_sweeps_guard_is_red_on_a_planted_lossy_decode` in `tests/exif_block.rs` held the call shape, so it was reworded (no `(`); only the planted line carries a mark.
  - The `exif_block.rs` crate-root `mod tools` the spec mentions was not needed: that file does not include the judge, only reads it with `include_str!`.
- **Follow-up work identified:**
  - none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The spec's 100-file floor; the measured population (108 sites) was exact but the file count was not.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run the guard at red before writing the spec's thresholds into it, so a floor is measured, not copied.
