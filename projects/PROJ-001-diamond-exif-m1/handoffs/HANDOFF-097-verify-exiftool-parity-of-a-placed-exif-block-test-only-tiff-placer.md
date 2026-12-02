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
  id: HANDOFF-097
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-01
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-026

project:
  id: PROJ-001
  stage: STAGE-007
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

# HANDOFF-097: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-026 to an independent `claude-opus-5-5` verifier for the **verify** cycle. Two runs of `claude-sonnet-5-5` built it from HANDOFF-096: Part A covered AC1 to AC4, AC6 and AC9, and Part B covered AC5, AC7, AC8 and AC10. You did not write this code, these tests or these records. Review them cold.

This spec is test-only: no file under `src/` may change. Its whole value is that the ExifTool comparison of a placed block is recorded, replayable and **shown red**. So your main question is whether each red-proof fails for the reason it claims, and what the judge still cannot see.

**What happened during the build, so you know where to look hardest:**
- **Part A stopped on the 1.5 MB record limit,** at 21.8 MB, raising question `exif-block-records-over-size-limit`. jysf chose to leave `shared-2k-x1000/` out. The architect made that change and re-recorded in `d5e3be7` (608 records, 798,805 bytes).
- **Part A wrote the records module before committing its red tests.** The red commit `3cd9238` fails by compile error.
- **Part B's red commit `ded9c33` was red only for AC8.** AC5 and AC7 passed at once, because they check machinery that already existed.
- **AC8 checks for 0xF20C by comparing the two ExifTool readings per group,** not by searching the judge's message, because the message prints both whole lists.

**Read first:**
- `AGENTS.md`: §12, §15 "During verify", and the oracle paragraphs (SPEC-005, SPEC-008, and the new SPEC-026 one).
- `guidance/toolchain-brief.md` and `guidance/constraints.yaml` (`oracle-must-be-shown-red`).
- The SPEC-026 spec: Context, *Design measurements*, Outputs (the record format, and the recorded set with its revision note), AC1 to AC10, Failing Tests and Non-Goals.
- `HANDOFF-096-*.md`: the build brief and Part B's handback.
- DEC-014's amendment of 2026-11-27, item 2 (the `precedence` pin); DEC-015; DEC-023.
- Question `exif-block-records-over-size-limit`.

**The change:** `git diff origin/main origin/feat/spec-026-exif-block-parity` (PR #74). It touches:
- `tests/support/exif_block_judge.rs` and `tests/support/exif_block_records.rs`;
- `tests/exif_block_oracle.rs`, `tests/exif_block_live.rs` and `tests/exif_block.rs`;
- `tests/support/probe.rs` and `examples/oracle_record.rs`;
- `tests/oracle-fixtures/exiftool-exif-block/`;
- `.github/workflows/ci.yml`, `AGENTS.md` and `CHANGELOG.md`.

**Toolchain:**
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. CI's clippy runs on **latest stable**: check both toolchains.
- macOS has no `timeout`, so use `perl -e 'alarm 8; exec @ARGV' --` (a longer alarm for batches).
- ExifTool 13.55 is installed. Run it, never read its source. **Never pass `-m`.** Never give it a 0x014A probe or `fuzz/seeds/tiff_ifd/two-hop-cycle`.
- **Staged crate copies need separate `CARGO_TARGET_DIR`s.** At design, two copies built into one target dir ran the first copy's binary for both.

**Housekeeping:**
- Work on a branch of your own, `claude/spec-026-verify`, from the feature branch's tip.
- Restore `fuzz/Cargo.lock` after any run that changes it. Never commit `decisions/INDEX.md`, and never `git stash` bare.
- Run anything over about 2 minutes in the background. Leave no background processes behind.
- Keep scratch scripts outside the repo, in `/private/tmp/claude-501/spec026-verify/`.

## Decisions that apply

- **`DEC-014`**, amendment 2026-11-27, item 2: type 0 in entry 0 makes ExifTool drop the IFD silently. That is the `precedence` pin.
- **`DEC-015`:** the placer's contract.
- **`DEC-023`:** no `-m`; FNV-1a digests written out, with no dependency.

## Constraints that apply

- `oracle-must-be-shown-red`: the reason this spec exists.
- `exiftool-never-linked`.
- `test-before-implementation`: the red commits are `c33fe87` (assertion), `3cd9238` (compile) and `ded9c33` (AC8 only).
- `no-new-top-level-deps-without-decision`.
- No change under `src/`.

## What to establish (evidence for each, not opinion)

1. **The judge moved without changing.**
   - Diff the comparison logic in `exif_block_live.rs` at `801ef3b` against `tests/support/exif_block_judge.rs`. The only intended changes are `-u` and the `precedence` pin.
   - Is the pin as narrow as AC2 says? It should be same order only, that shape only, those two lines only.
   - Show that removing it turns the same-order live run red on exactly the 4 `precedence` cases.
   - Confirm `exif_block_judge_is_the_only_copy` would catch a second selector array or pin table.
2. **The records are honest.**
   - Reproduce them: run `cargo run --example oracle_record` twice, and `git status --porcelain -- tests/oracle-fixtures` must be empty.
   - Read a sample of records against the format in the spec. Confirm a record holds no omissions, and that replay recomputes them from the library.
   - Confirm replay checks `# input` and `# output` before it judges, and refuses a section for a block that is now refused, or a missing section for one that now builds.
   - Is the recorded set what the spec says? Count it yourself: all of `all_shapes()` that builds, less `shared-2k-x1000/`, plus the named families.
3. **Every red-proof fails for the reason it claims.**
   - **AC6:** for each of the six, check that the edit reaches the judge (or, for the digest, that it stops before the judge) and that the failure names the shape and section. Could any of them pass vacuously, for example an edit that hits nothing or a control that is never run?
   - **AC7:** confirm each corruption lands where the test says, and that the judge's failure is the corrupted entry, not a side effect.
   - **AC8:** read `run_probe_block` and the staging.
     - Confirm the control and the mutant really are different builds (separate target directories), that the control's file equals the repo library's, and that the mutant's `write` succeeds.
     - Confirm the 0xF20C check compares readings, and would fail if the mutant's readings matched.
     - Re-run AC8 yourself.
4. **What the judge still cannot see.** Its options are `-a -G1 -s -n -H -u -Warning -ExifIFD:All -GPS:All -InteropIFD:All`. Probe its blind spots with your own faults in scratch copies:
   - **Undecoded blobs.** `-n` prints `(Binary data N bytes, use -b option to extract)` for UNDEFINED or BYTE values ExifTool does not decode. Does that mean a corrupted blob of the same length is invisible?
     - Flip a byte inside such a value in a placed file and see whether the judge fails.
     - If it does not, say how much of the recorded set's content sits behind that line, and whether `-b` (as SPEC-041's sweep used) would close it without breaking determinism or the 1.5 MB budget.
   - **A second shared fault, other than DOUBLE.** Try, for example, SRATIONAL or SSHORT sized wrong in `type_size`, or the walk reading one count off. Does the self-check pass while ExifTool and the judge catch it?
   - **An omission fault.** Have the library report an omission for an entry it actually kept. The judge filters omitted entries from the source side only, so does it see that? Then the reverse: an entry dropped without being reported.
5. **Coverage asserts (AC9) are computed, not typed.** Remove one coverage item from the recorded set in a scratch copy, for example the DNG or `gps-only`, and confirm the matching assert fails.
6. **CI.**
   - Confirm the widened `oracle-records` check covers every directory the recorder writes.
   - Confirm the live tests in CI run under `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
   - Read PR #74's checks (`gh pr checks 74`) once they finish, and report any failure.
7. **Red commits.** Judge whether `3cd9238` (compile error) and `ded9c33` (red for AC8 only; AC5 and AC7 green at once) meet `test-before-implementation` for a test-only spec. Then say whether AC5 and AC7 were ever shown red against something: AC7 by its corruptions, AC5 by an edited record.
8. **Docs.** The AGENTS.md paragraph and the CHANGELOG line against what the tests do. Confirm the spec's numbers (976 shapes, 1,952 files, 1,660 with an entry; 608 records, 2,432 sections, 1,844 with an entry; per pair 462, 460, 460, 462) by your own run.
9. **Gates on 1.90.0, and clippy on latest stable too:**
   - `just lint`, `just lint-no-allow`, `just forbid-unsafe`;
   - `just deny`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`, with no skips;
   - `just mutation-oracle`;
   - `just validate`, `just cost-audit`;
   - `cargo fmt --check`.

Output exactly ONE verdict:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Write it into the `## Handback` section and into `handback.verdict` (approved | punch-list | rejected). Set `handback.agent`, `basis: agent-result`, `branch`, `pr: 74` and `completed_at`. Leave `tokens_total` null with a note; the orchestrator records the harness figure. Commit the handback on your branch and push it.

## Budget

About 150 tool calls or 350k context. If you get near either, report what you established and what you did not, then stop. Do not wait on background work at the end.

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
