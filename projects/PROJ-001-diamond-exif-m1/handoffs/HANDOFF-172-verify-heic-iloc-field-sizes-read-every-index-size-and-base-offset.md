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
  id: HANDOFF-172
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-16
  status: completed                  # pending | accepted | completed | rejected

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
  status: completed                        # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: chore/spec-064-heic-iloc-field-sizes
  pr: 107
  completed_at: 2026-12-16               # YYYY-MM-DD
  notes: "Approved at eaea06c5. tokens_total is null: the orchestrator records it from the harness agent result; tokens and duration not estimated by the verifier."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-172: HEIC iloc field sizes (SPEC-064) (verify, round 3: narrow)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-064 to an independent `claude-opus-5-5` (verifier) for **verify round 3**. This round is **narrow**: it checks only fix round 2 (HANDOFF-171), which closes the single item that verify round 2 (HANDOFF-170, ⚠ punch list at `47d51f1c`) left open.

Rounds 1 and 2 already checked the rest of SPEC-064 at length: the base and index rule, parity on 7,947 files, mutants, records and seeds. Do not repeat that work; rely on HANDOFF-170's handback for it.

- **P2-a (from HANDOFF-170):** `record_text` in `tests/support/heic_item_judge.rs:321` passes each row's `uninit_stderr` flag to `read_bytes`. A mutant that passes `true` there (W3b) survived every test.
- **Fix round 2:** red `9cd514d6`, green `b88aae45`, handback `43d513a0`. It adds `the_record_path_passes_each_rows_own_uninitialized_flag` to `tests/heic_items_oracle.rs` (after line 560). The test is live-gated. Its control is that `record_text` on row f-o1-offset-2 is Ok; a clone with the flag false must give an Err containing "Use of uninitialized value".
- **PR #107**, branch `chore/spec-064-heic-iloc-field-sizes`.

## What to check

1. **The new test catches W3b.** In a clean clone, form W3b and confirm the new test fails with `DIAMOND_EXIF_REQUIRE_ORACLE=1`. Restore the code and confirm the test passes.
2. **The test is sound.**
   - The control runs first and really reads through live ExifTool. It does not pass merely because the live gate skips it.
   - The error asserted is the stderr line, not some other failure.
   - It does not depend on test order or on a shared temp path.
3. **Nothing else changed.**
   - `git diff da7babc7 HEAD -- src tests/oracle-fixtures fuzz tests/support` is empty.
   - Since `db218486`, the only code change is in `tests/heic_items_oracle.rs`.
   - No `#[allow]` was added.
4. **Gates at the tip:**
   - `just lint`, `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`;
   - `gh pr checks 107`.
5. **Open findings:** say whether anything from HANDOFF-170 or earlier remains open.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and run every call under `perl -e 'alarm 20; exec @ARGV' --`.
- BSD `sed -i` needs `''`; prefer perl for mutants, and confirm each mutant actually took.
- Scratch work goes under `/private/tmp/claude-501/spec064-verify3/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST, or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`.

## Out of Scope

- Everything verify rounds 1 and 2 already checked.
- SPEC-062, SPEC-063, SPEC-065 and SPEC-066.
- Making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `verdict`, `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch, with the message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-064-heic-iloc-field-sizes`, PR #107. I verified tip `eaea06c5`. It is the PR head; `gh pr view` says OPEN, MERGEABLE.
- **Completed at:** 2026-12-16
- **All acceptance criteria met?** Yes. P2-a is closed, and nothing from HANDOFF-170 or earlier remains open.
- **For `verify`:** ✅ APPROVED at `eaea06c5`.

Scratch work: a clean clone at `eaea06c5` under `/private/tmp/claude-501/spec064-verify3/repo`, with its own target dirs (`target`, and `target-stable` for clippy). Toolchain 1.90.0 except for the stable clippy run. ExifTool 13.55 (`/opt/homebrew/bin/exiftool`). No call passed `-m`. The clone's tree was clean after every step.

#### Evidence per check

**1. The new test catches W3b.**
- Control at the tip: `cargo test --test heic_items_oracle the_record_path` with `DIAMOND_EXIF_REQUIRE_ORACLE=1` passes. Its `--nocapture` output prints the real ExifTool stderr for the undeclared clone: `f-o1-offset-2: …: exiftool run 1 exited exit status: 0 with stderr "Use of uninitialized value in addition (+) at …/QuickTime.pm line 9435.…"`.
- W3b, applied with perl: `read_bytes(row.name, row.bytes(), row.uninit_stderr)` became `read_bytes(row.name, row.bytes(), true)` in `record_text`. `git diff` showed exactly that one-line change.
  - `cargo test --no-fail-fast --test heic_items_oracle` with the oracle required: 33 passed, 1 failed. The one failure is `the_record_path_passes_each_rows_own_uninitialized_flag`, at `tests/heic_items_oracle.rs:583` (the `expect_err`).
- Restored with `git checkout`, tree clean: the same binary gives 34 passed, 0 failed, 1 ignored.

**2. The test is sound.**
- **The control reads through live ExifTool.** A second mutant, W3c, passes `false` for every row. The test then fails at line 577, the control's `expect("the declaring row must record")`. So the control is a real live read of f-o1-offset-2, and it does need the declared tolerance.
- **It does not pass on a skip.** With ExifTool off PATH and `DIAMOND_EXIF_REQUIRE_ORACLE=1`, `live_gate` panics ("exiftool is not on PATH and DIAMOND_EXIF_REQUIRE_ORACLE=1 makes that a failure"). It does not print a `SKIP`.
- **The asserted error is the stderr line.** `read_file` puts the stderr text into the Err only on the stray-stderr or non-zero-exit branch. The test asserts `err.contains("Use of uninitialized value")`, and the captured Err above is that branch, with exit status 0. A temp-file or wrong-type failure would not contain the string.
- **No dependence on order or on a shared path.** The test passes alone, in the full binary, and in a shuffled run (`--shuffle`, seed 1797486025745098000: 34 passed). `tools::temp_file_with_ext` names each file with the pid and a per-process atomic counter, and `read_bytes` removes it afterwards. The test clones the row, so it does not change the static `all_rows()`.

**3. Nothing else changed.**
- `git diff da7babc7 HEAD -- src tests/oracle-fixtures fuzz tests/support` is empty.
- `git diff --name-only db218486 HEAD` lists four markdown files (HANDOFF-171, HANDOFF-172, the SPEC-064 spec and its timeline) and `tests/heic_items_oracle.rs` (+21 lines, the new test only).
- No `#[allow]` was added. The only `+` line that mentions it since `db218486` is prose in HANDOFF-171. `git diff da7babc7 HEAD` has no added `allow(` line.

**4. Gates at `eaea06c5`.**
- `just lint`: exit 0. `cargo fmt --check`: exit 0. `cargo clippy --all-targets -- -D warnings` on stable (rustc 1.100.1): exit 0.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, 2,123 passed, 0 failed, 30 ignored, 0 `SKIP` lines. The new test ran and passed. That is HANDOFF-170's 2,122 plus this one.
- `just validate`: 63 artifacts valid, exit 0, and no advisory. HANDOFF-170's `basis='harness'` advisory is gone; SPEC-064's cost sessions now say `agent-result`.
- `gh pr checks 107`: 29 of 29 pass at head `eaea06c5`, including "test (with pinned ExifTool, oracle REQUIRED)", "oracle records are reproducible" and "MSRV (1.90.0)".

**5. Open findings.**
- P2-a is closed (check 1).
- HANDOFF-170's two nits are closed too:
  - the cost basis now says `agent-result`;
  - the spec's superseded "Outputs" and "Failing Tests" passages now carry "*(Superseded at the verify: see "Changed at the verify".)*".
- Nothing from HANDOFF-170 or earlier remains open. HANDOFF-170's note on the XMP packet cut at the end of the file is for SPEC-062. It is out of scope here and is not a SPEC-064 finding.

### Cost self-report

- **Tokens (total):** null. The orchestrator records it from the harness agent result.
- **Estimated USD:** null
- **Duration (minutes):** null (not estimated)
- **Source of the number:** none available to the verifier

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none.
- **Follow-up work identified:** none for SPEC-064.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The narrow scope and the named lines made this direct.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — I would also run the opposite mutant (W3c, `false`) from the start. It is the cheapest proof that the control really reads through ExifTool.
