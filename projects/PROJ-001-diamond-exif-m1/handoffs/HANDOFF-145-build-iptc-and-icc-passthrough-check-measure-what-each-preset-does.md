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
  id: HANDOFF-145
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: estimate                  # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 188464               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 12
  branch: chore/spec-058-iptc-icc-passthrough
  pr: 103
  completed_at: 2026-12-08
  notes: "tokens_total null: a delegated implementer has no transcript or /cost figure of its own; the orchestrator records the harness figure. P1 needed a third ExifTool run (-s3 -FileTypeExtension) because ExifTool exits 0 with empty stderr on a text file named .jpg; see Deviations. tokens_total 188,464 and duration_minutes 12 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 167 tool uses, duration_ms 676,721, 11.3 minutes rounded up). estimated_usd null."
  synced_at: 2026-12-08
---

# HANDOFF-145: IPTC and ICC passthrough check (SPEC-058) — fix round 1

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-058's punch-list fix to `claude-sonnet-5-5` (implementer). The verifier (HANDOFF-144, at `9225558`) found the library right in all 20 cells and the fixtures, records, CHANGELOG and gates sound. It returned two S items, both in the test harness, about how much the judge proves. **No change to `src/`, `fuzz/`, DECs, the fixtures or the four records' content**; if a fix would change a committed record, stop and report.

- **PR:** #103, branch `chore/spec-058-iptc-icc-passthrough`. It is checked out in the worktree and pushed, and its tip holds the verify handback and this handoff.

## Context the Receiving Agent Needs

### Primary

1. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-144-verify-*.md`: its `## Handback`, above all P1, P2 and the mutant evidence.
2. The spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-058-iptc-and-icc-passthrough-check-measure-what-each-preset-does.md`: AC2 (R1 to R6) and AC5.
3. `tests/support/passthrough_shapes.rs`: `read_file` (~247), `judge` and its rule checks (~420–480).
4. `tests/passthrough_oracle.rs`: the `red_*` tests and their controls (~250–330).
5. `tests/support/tools.rs`: `run_tool` and the `Output` it returns (exit status and stderr).

### The two items

**P1 (S): a failed or empty ExifTool run reads as "removed".** `read_file` ignores both runs' exit status and stderr. Replacing the `everything` output with `not an image at all` passes all 26 tests, because empty stdout is what a removed profile and IPTC look like.
- Fix: `read_file` returns `Err` naming the file, the run (1 or 2), the exit status and the stderr text (through `decode_lossless`) when either run exits non-zero or writes anything to stderr.
- The verifier measured that all 24 real files (4 sources, 20 outputs) exit 0 with empty stderr, so no record changes. Confirm this with `just oracle-record`, which must change nothing.
- New live test `a_non_image_reads_as_an_error`, honouring `DIAMOND_EXIF_REQUIRE_ORACLE`: `read_file` on a `.jpg` holding `not an image at all` is `Err`, and so is a truncated `.webp`. The verifier saw ExifTool exit 0 with a warning on a broken WebP, which the stderr rule catches.
- If the replay path has an equivalent gap (a record section that is empty because the recording failed), say so in the handback. `oracle_record` uses the same `read_file`, so P1's fix should cover it. Confirm.

**P2 (S): half the judge's sub-checks are never shown red.** Each existing red-proof edits one line, so four judge mutants pass 26/26. Add to `tests/passthrough_oracle.rs` one red-proof per uncovered sub-check, each with its control, in the existing style:
- `red_r3_byline_lost` deletes the `By-line` line from `all_pii` (jpeg). It catches R3 ignoring `By-line`.
- `red_r4_byline_only_kept` adds only the source's `By-line` line to `all` (tiff). It catches R4 checking only `Keywords`.
- `red_r2_icc_bytes_only` sets `everything`'s `icc-hex` to the source's hex without adding the `ICC_Profile` line (webp). It catches R2 checking only the line.
- `red_r2_icc_line_only` adds the source's `ICC_Profile` line to `everything` with empty `icc-hex` (webp). It catches R2 checking only the bytes.
- `red_r1_description_changed` changes `ProfileDescription` in `gps` (png) while leaving the hex equal. It catches R1 skipping the description.

### Show each new test catches its mutant

On a scratch copy under `/private/tmp/claude-501/spec058-fix1/`, not committed, apply each mutant to `passthrough_shapes.rs` and run the new tests:
- P1: `read_file` ignores the exit status and stderr (today's code);
- R3 ignores `By-line`;
- R4 checks only `Keywords`;
- R2 checks only the bytes;
- R2 checks only the line;
- R1 skips `ProfileDescription`.

Each mutant must turn its test red. Quote the printed line.

### Toolchain and gates

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`.
- Run `just lint`, `cargo fmt --check` and `cargo +stable clippy --all-targets -- -D warnings`.
- Run `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`, and give the pass count and the `SKIP` count.
- Run `just validate`, and `just oracle-record` with `git status` checked after it (no change).
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool: never pass `-m`, never read its source.

## Expected Deliverables

Written into this file's `## Handback` → Execution notes:
1. the commit SHA;
2. the `read_file` change and the new tests;
3. each mutant, with the test that went red and the line it printed;
4. the gates;
5. any deviation.

## Out of Scope

- `src/`, `fuzz/`, DECs, the fixtures, the record content, CHANGELOG.
- The shared helper `tests/support/tools.rs`, which also ignores the exit status (verifier note). That is a possible later spec across all judges, not this one.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter. Leave `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, and the spec's `task.cycle` → `verify`.
4. In the spec's timeline, add a line `- [x] fix round 1 — HANDOFF-145 (claude-sonnet-5-5): <sha>; P1 and P2 closed`.
5. Commit with a Conventional Commit naming SPEC-058, ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`, and push. Do not merge or enable auto-merge.

### Housekeeping

- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`; never cd to the main repository.
- Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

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

- **Branch / PR:** `chore/spec-058-iptc-icc-passthrough`, PR #103
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** yes: P1 and P2 closed; no change to `src/`, `fuzz/`, DECs, fixtures or record content.
- **Commit SHA:** see the spec timeline line for this round (the commit that carries this handback).
- **`read_file` change (P1):** `tests/support/passthrough_shapes.rs::read_file` now returns `Err` naming the file, the run (1, 2 or 3), the exit status and the stderr text (through `decode_lossless`) when a run exits non-zero or writes to stderr. It also runs a third command, `exiftool -s3 -FileTypeExtension <file>` (not part of the records), and returns `Err` unless the answer equals the file's extension.
- **New tests:** `a_non_image_reads_as_an_error` (live, honours `DIAMOND_EXIF_REQUIRE_ORACLE`: a `.jpg` of `not an image at all` is `Err`, and so is a WebP cut to half its length); `red_r3_byline_lost` (jpeg all_pii), `red_r4_byline_only_kept` (tiff all), `red_r2_icc_bytes_only` (webp everything), `red_r2_icc_line_only` (webp everything), `red_r1_description_changed` (png gps), each with the existing `red` control.
- **Replay path:** `oracle_record` and the live tests go through `read_file`, so a recording that fails or reads as the wrong type is now an error at record time. A committed record can still have an empty section only if it was recorded before this fix; `just oracle-record` after the fix changed nothing, so none of the four does.
- **Mutants** (scratch copy under `/private/tmp/claude-501/spec058-fix1/`, deleted after, never committed; each applied to `passthrough_shapes.rs`, then `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test passthrough_oracle`; each run had exactly one failure):
  - `read_file` ignores exit status, stderr and file type: `a_non_image_reads_as_an_error` red, printed `a non-image must not read as an empty reading: Reading { lines: [], icc: [] }`.
  - R3 ignores `By-line`: `red_r3_byline_lost` red, printed `the judge accepted the edited record: ()`.
  - R4 checks only `Keywords`: `red_r4_byline_only_kept` red, same line.
  - R2 checks only the bytes: `red_r2_icc_line_only` red, same line.
  - R2 checks only the line: `red_r2_icc_bytes_only` red, same line.
  - R1 skips `ProfileDescription`: `red_r1_description_changed` red, same line.
  - Live evidence for the real P1 fix (unmutated): `.../not_an_image.jpg: exiftool reads the file as extension "txt", not "jpg"`; truncated WebP: `exiftool run 1 exited exit status: 0 with stderr "Warning: Error reading RIFF file (corrupted?) - ..."`.
- **Gates:** `just lint` clean; `cargo fmt --check` clean; `cargo +stable clippy --all-targets -- -D warnings` clean; `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 1,935 passed, 0 failed, 0 SKIP (was 1,929; +6: 1 live test and 5 red-proofs); `just validate` OK (60 artifacts); `just oracle-record` then `git status`: no record changed.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null: no transcript or `/cost` figure is available to a delegated implementer; the orchestrator records the harness figure
- **Estimated USD:** null
- **Duration (minutes):** not measured
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - The handoff predicted that the stderr rule catches a non-image. Measured: ExifTool 13.55 exits 0 with empty stderr on a text file named `.jpg` (it reads it as TXT, and `-Error` prints nothing for it), so the exit-status and stderr rule alone left the headline case green. Added a third run, `-s3 -FileTypeExtension`, which must equal the file's extension. The stderr rule does catch the truncated WebP (a `Warning:` line). The records and their commands are unchanged.
- **Follow-up work identified:**
  - `tests/support/tools.rs` still ignores exit status for every other judge (already noted by the verifier).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff said ExifTool's stderr would flag a non-image; it does not for a text file named .jpg, which I only found by running it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Nothing missing; the Out of Scope list was clear.

3. **If you did this task again, what would you do differently?**
   — Run the non-image case by hand against ExifTool before choosing the check, since it fixed the design.
