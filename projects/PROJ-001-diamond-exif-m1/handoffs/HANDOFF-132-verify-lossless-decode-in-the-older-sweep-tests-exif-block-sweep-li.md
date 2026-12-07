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
  id: HANDOFF-132
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-051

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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 123950             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 11
  branch: chore/spec-051-lossless-sweep-decode
  pr: https://github.com/jysf/diamond-exif/pull/94
  completed_at: 2026-12-07
  notes: "tokens_total null: the verifier cannot see its own spend; the orchestrator records the harness figure. Approved at 0563a8c (code unchanged since 40a3671). tokens_total 123,950 and duration_minutes 11 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 43 tool uses, duration_ms 678,234), replacing the verifier's estimate of 40 minutes."
  synced_at: 2026-12-07
---

# HANDOFF-132: Lossless decode in the older sweep tests (exif_block_sweep_live, exif_block_order_sweep_live) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-051 to an independent `claude-opus-5-5` (verifier) for the **verify** cycle: PR #94, branch `chore/spec-051-lossless-sweep-decode`, build red `a4e7053`, green `40a3671`, build records `9d3bcb2` and `8914cf8`, plus the orchestrator's cost commit on top. You did not build this; review it cold. Check every claim yourself against git and disk; do not take the build handback's numbers on trust.

You make no code changes: you return one verdict.

## Context the Receiving Agent Needs

### Primary

1. `AGENTS.md` §12 and §15 ("During verify"; the lossless-decode and guard-every-class rules for oracle readers).
2. `guidance/toolchain-brief.md`, `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-051-lossless-decode-in-the-older-sweep-tests-exif-block-sweep-li.md`**: Measured at design, the decode-site table (D1 to D4), AC1 to AC6, Failing Tests, Non-Goals.
4. `projects/PROJ-001-diamond-exif-m1/stages/STAGE-014-*.md` (Design Notes: why `tests/support/sweep.rs` and the other readers are SPEC-053, not this spec).
5. The build handback: `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-131-*.md`.
6. `tests/support/exif_block_judge.rs` (`decode_lossless`, and its own guard `exif_block_judge_is_the_only_copy`).

### Branch contents you should expect

The branch also carries the STAGE-014 frame commit `4c1837d` (stage file, brief, and the stub specs SPEC-049, 050, 052, 053 with timelines) and the design commit `6de9143`. Those are planning files under `projects/`, not part of the build; do not report them as scope creep. The code diff should be only `tests/exif_block.rs`, `tests/exif_block_sweep_live.rs`, `tests/exif_block_order_sweep_live.rs`.

### What to check

1. **Red then green.** At `a4e7053`, the red tests the spec's Failing Tests name fail for the stated reason (`read_listing_keeps_a_non_utf8_byte`: listings equal; `json_text_refuses_a_non_utf8_byte`: `Ok`; `block_sweeps_decode_losslessly`: names a file); the control and the red-proof pass. At the tip all pass. The live sweeps need ExifTool; the unit tests do not — run them with `--test <file> <name>`.
2. **AC1, AC2: the four sites.** Read D1 to D4 at the tip. Is every ExifTool output in the two files decoded by `decode_lossless` or the strict `json_text`, with nothing lossy left? Does `json_text`'s `Err` name the offset, and does `exiftool_json` propagate it so the test fails loudly rather than skipping or comparing a replaced string? Is the JSON path really strict (no escaping that would corrupt JSON backslashes)?
3. **AC3 by behaviour.** Put D1 back to `from_utf8_lossy` on a scratch copy and confirm `read_listing_keeps_a_non_utf8_byte` goes red; same for D3 and `json_text_refuses_a_non_utf8_byte`. Are the test inputs shaped like real ExifTool `-s -G1`/listing output so the parser actually reaches the differing byte (the test is not vacuous if the parser drops the line)?
4. **AC4, the closed guard.** Read `block_sweeps_decode_losslessly` and its red-proof. The build wrote **one** red-proof test looping over both files instead of two tests (a recorded deviation): judge whether it still proves, per file, that a planted `String::from_utf8_lossy(&x)` fails naming that file, and that the clean text passes. The three rules and two files are the whole guard; the residuals (alias, re-export, hand-rolled loop) are **accepted in writing**: do not report them, and do not ask the guard to grow. Report a finding only if one of the three rules or one of the two files is unguarded, or a check is wrong (for example a rule that can never fail).
5. **The judge's own guard.** `exif_block_judge_is_the_only_copy` must still pass and must not have been edited to admit the sweep files (the spec explains why they are not added: `exif_block_sweep_live.rs` has its own `fn listing(`).
6. **AC5.** Run both live sweeps yourself under `DIAMOND_EXIF_REQUIRE_ORACLE=1` and compare the summary lines with the spec's baseline (SPEC-025 sweep, three lines) and the handback's (order sweep, three lines). Run them with `-- --nocapture` to see the lines.
7. **AC6, gates.** `just lint`, `just lint-fuzz` (then `git status` clean, `fuzz/Cargo.lock` included), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (0 `SKIP` lines), `just validate`, `just cost-audit`, and `git diff --quiet origin/main -- src/ fuzz/ tests/oracle-fixtures/ tests/support/`. CI status of PR #94 (`gh pr checks 94`).

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on stable 1.100.1.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Scratch and mutation work under `/private/tmp/claude-501/spec051-verify/` (a clean clone with its own `CARGO_TARGET_DIR`). In the worktree you may run tests but must leave `git status` clean apart from your handback edit. Never `git stash` bare; never commit `decisions/INDEX.md`; never kill a process you did not start; never merge or enable auto-merge.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA) / ⚠ PUNCH LIST / ❌ REJECTED. A punch list sizes each item S, M or L, names the file and line, and says what would fix it.

## Out of Scope

- Making fixes (the orchestrator routes them).
- `tests/support/sweep.rs` and every other oracle reader (SPEC-053).
- Guards for the residuals AC4 accepts.

## Return Criteria — how to hand back

Fill the `handback:` front-matter (`verdict`, `basis: agent-result`, `tokens_total: null` with a note that the orchestrator records the harness figure) and the `## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** chore/spec-051-lossless-sweep-decode, https://github.com/jysf/diamond-exif/pull/94
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes (AC5's order-sweep record was missing from the build handback; this handback records it, measured, below)
- **For `verify`:** ✅ APPROVED at `0563a8c` (code unchanged since green `40a3671`; `tests/exif_block.rs` identical between red `a4e7053` and tip)

Every check was run by the verifier, in a scratch clone at `/private/tmp/claude-501/spec051-verify/` (own `CARGO_TARGET_DIR`) for red, mutations and AC5, and in the worktree for the gates. Rust 1.90.0, clippy stable 1.100.1, ExifTool 13.55, no `-m`.

1. **Red then green.** At `a4e7053`: `read_listing_keeps_a_non_utf8_byte` fails at `assert_ne!` with both listings `ab\u{FFFD}cd` (equal); `json_text_refuses_a_non_utf8_byte` fails with `a non-UTF-8 byte must be refused: "[{\"a\": \"ab\u{FFFD}cd\"}]\n"` (the stub's `Ok`); `block_sweeps_decode_losslessly` fails naming `tests/exif_block_sweep_live.rs decodes with from_utf8_lossy`. The control `json_text_passes_valid_json_unchanged` and the red-proof `block_sweeps_guard_is_red_on_a_planted_lossy_decode` pass. At the tip all five pass.
2. **AC1, AC2.** D1 `read_listing` = `listing(&decode_lossless(stdout))`, used by the reader pass; D2 `decode_lossless(&wrote.stderr)`; D3 `exiftool_json` returns `json_text(&out.stdout)?`; D4 `decode_lossless(&out.stderr)`. No `from_utf8_lossy` left in either file. `json_text` is strict `std::str::from_utf8` (no escaping, so JSON `\"` is untouched; the valid-JSON control holds `\"x\"` and returns it unchanged); its `Err` names `offset {valid_up_to}` and a ±8-byte window through `decode_lossless`. The `Err` propagates: `read_all` retries one file at a time, a second `Err` lands in `failed`, and both sweep tests fold `failed` into the asserted problem list, so a non-UTF-8 listing fails the test naming the file, never skipped or compared. (The files' other reader, `sweep::exiftool_listx`, is lossy and is SPEC-053's by the spec's Non-Goals.)
3. **AC3 by behaviour.** Mutations at the tip: D1 back to `String::from_utf8_lossy` → `read_listing_keeps_a_non_utf8_byte` red (and the guard red); `json_text` short-circuited to `Ok(String::from_utf8_lossy(..))` → `json_text_refuses_a_non_utf8_byte` red with the replaced text. Input shape checked against the real tool: a hand-built TIFF with IFD0 Artist `ab\xFFcd` gives `======== shape/a.tif` then `[IFD0]          Artist   ...: ab\xFFcd` from `exiftool -a -G1 -s -n -u` — raw `0xFF` on a `[`-led value line, the shape the test uses, so the parser reaches the byte. (Under `-j -b` ExifTool base64-encodes that value, so `json_text`'s refusal is defensive, as the spec says.)
4. **AC4.** The one looped red-proof still proves per file: for each of the two files it first asserts the cleaned text passes (control, labelled with the file), then that a planted `String::from_utf8_lossy(&x)` fails with a message containing that file's path. Extra mutations at the tip show every rule reachable on a real file: a lossy call appended to only the order sweep → fails naming `tests/exif_block_order_sweep_live.rs`; `// fn decode_lossless(` appended → `holds its own fn decode_lossless(`; `mod exif_block_judge;` → `mod exif_block_judge ;` in the SPEC-025 sweep → `does not include the judge`. No rule is unguarded or unfailable. Residuals not reviewed, as accepted.
5. **Judge guard.** `exif_block_judge_is_the_only_copy` passes; the diff to `tests/exif_block.rs` is additions after it only; the sweep files are not in its list; `tests/support/` unchanged against `origin/main`.
6. **AC5.** Both live sweeps under `DIAMOND_EXIF_REQUIRE_ORACLE=1 -- --nocapture`, at the tip and at the design commit `6de9143` (before the build): all six summary lines byte-identical. SPEC-025 sweep, matching the spec's baseline: `writer pass: 1178 sources; 26 refused (22 with `No size tag`), 2 changed, 1 lost, 1149 unchanged` / `reader pass: 2 sources whose listing changes` / `sweep: 1178 sources; ExifTool offset-carrying 24; 4 further omissions, all MakerNotes or documented extras`. Order sweep (not recorded in HANDOFF-131's handback; measured here): `sweep: 1176 keys, 56448 pairs (112896 files); 1544 pairs differ; sensitive set 724 triples (Exif 356, Interop 356, GPS 12); less rule cases 710 (Exif 351, Interop 351, GPS 8); table 782 triples, of which 72 not seen by the sweep` / `sensitive but never converted, by the plan's own omissions or refusal: []` / `rule cases: 14 places, 624 cases (624 pairs: source and placed output); 0 differ`.
7. **AC6.** `just lint` 0; `just lint-fuzz` 0 (`git status` clean after, `fuzz/Cargo.lock` included); `cargo fmt --check` 0; `cargo +stable clippy --all-targets -- -D warnings` (clippy 0.1.100) 0; `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` exit 0, 51 test binaries, 1785 passed, 0 failed, 26 ignored, 0 `SKIP` lines; `just validate` ✓; `just cost-audit` ✓; `git diff --quiet origin/main -- src/ fuzz/ tests/oracle-fixtures/ tests/support/` holds. PR #94 CI at review time: 27 pass, 1 pending (`rust / test (with pinned ExifTool, oracle REQUIRED)`, the same suite run locally green above).

### Cost self-report

- **Tokens (total):** null (the verifier cannot see its own spend; the orchestrator records the harness figure)
- **Estimated USD:** null
- **Duration (minutes):** about 40
- **Source of the number:** none available to the agent; harness report via the orchestrator

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - AC4's red-proofs are one looped test, not two (the build's recorded deviation); judged equivalent, per check 4.
  - HANDOFF-131's handback omits what its handoff asked for "In the handback" (AC3 red output, AC4 red-proof messages, AC5 before/after lines, gate results). Not blocking: every item is reproduced above, and the order-sweep lines AC5 asks to record are recorded here.
- **Follow-up work identified:**
  - none beyond SPEC-053 (both sweeps still read through the lossy `sweep::exiftool_listx`, already in its scope)

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Check 6 compares against "the handback's (order sweep, three lines)", which do not exist; I had to run the pre-build commit to get a before.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. One fact worth carrying to SPEC-053: ExifTool's `-s -G1` listing prints a non-UTF-8 value byte raw, but `-j -b` base64-encodes it, so JSON readers are unlikely ever to see one.

3. **If you did this task again, what would you do differently?**
   — Start the pre-build sweep run in parallel with the tip run at the outset, since the build handback's before/after record was the one thing not to be trusted or found.
