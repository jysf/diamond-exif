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
  id: HANDOFF-142
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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

# HANDOFF-142: Lossless decode in every oracle reader (SPEC-053) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-053 to an independent `claude-opus-5-5` (verifier) for the **verify** cycle. You did not build this. Review it cold, and check every claim against git and disk yourself; do not take the build handback's numbers on trust.

- **PR:** #99, branch `chore/spec-053-lossless-decode-every-oracle-reader`.
- **Design:** `d167616`.
- **Build commits:** red `3a5e7a2`, green `96a586a`. The handback commits `8d0daa6` and `b425213` follow, then the orchestrator's cost commit.

The change is test-harness only. It does five things:
- moves `decode_lossless` from the block judge to `tests/support/tools.rs`;
- decodes the 33 class A sites (ExifTool output that a test compares or records) losslessly;
- reads 1 record file strictly;
- marks every other `from_utf8_lossy(` in `tests/` and `examples/` with `// lossy-ok:`, enforced by the new `tests/lossless_decode.rs`;
- re-records one file, `exiftool-strip/com-over-embedded.txt`, on 6 lines.

You make no code changes: you return one verdict.

## Context the Receiving Agent Needs

### Primary

1. `AGENTS.md` §12, and §15 ("During verify" and the lossless-decode rule).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-053-lossless-decode-in-every-oracle-reader-move-the-remaining-ex.md`**: Measured at design (the class table and the class A table), Outputs, AC1 to AC8, Failing Tests, Non-Goals.
4. The build handback, `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-141-*.md`, including its three deviations.
5. `tests/lossless_decode.rs`, `tests/support/tools.rs`, `tests/support/exif_block_judge.rs`, and the diff of every class A file.

### Branch contents you should expect

- **Code diff against `origin/main`:**
  - `tests/` and `examples/` files: the class A and B sites, the class C marks, the guard and the AC5 test;
  - `CHANGELOG.md`, one entry.
- **Records:** only `tests/oracle-fixtures/exiftool-strip/com-over-embedded.txt`, 6 lines, plus `projects/`.
- Nothing under `src/`, `fuzz/` or `decisions/`. Anything else is a finding.

### What to check

1. **Classification is right.** This is the heart of the spec. Read every remaining `lossy-ok:` line (72 at green) and judge its class.
   - Is any of them ExifTool output that a test compares or records? Such a site is mis-marked, and the punch list should name it.
   - Check the reason chosen, `not ExifTool output` or `diagnostic only`.
   - Check in the other direction too: find any ExifTool run (`run_tool("exiftool"`, `run_tool_with_limit("exiftool"`, `Command::new("exiftool")`, `"perl"` wrappers) whose output reaches a comparison or a record by any decode at all. That includes `std::str::from_utf8(...).unwrap_or`, `String::from_utf8(...).unwrap_or_default()`, and hand-rolled loops, which the guard does not see. These are what the spec's goal covers and the guard cannot catch.
2. **The guard.**
   - Does `every_lossy_decode_is_marked` scan all of `tests/` and `examples/`, recursively, and nothing it should not?
   - Can a mark on the wrong line, a mark in a string, or a lossy call split across lines (`from_utf8_lossy` then a newline then `(`) slip through? Record each as a residual or a finding.
   - Is the red-proof test real? Plant in a scratch clone and confirm.
   - **Deviation 1:** the spec's 100-file floor was set at design without counting, and there are 87 `.rs` files. Check that the floor of 80 still catches a guard that silently scans a subset, for example only `tests/` (how many files is that?).
3. **One decoder.** There is exactly one `fn decode_lossless(`, in `tools.rs`. The judge re-exports it. The valid-prefix step decodes strictly. The 4 unit tests cover valid UTF-8, an invalid byte, a truncated tail and a backslash.
   - **Deviation 3:** `tests/exif_block.rs` has no `mod tools`. Confirm it does not `#[path]`-include the judge (only `include_str!`).
4. **AC3, records.**
   - `git diff origin/main -- tests/oracle-fixtures/` is the 6 lines, and the escapes match the `com-over-embedded` shape's COM bytes in `tests/support/strip_shapes.rs`.
   - Run `just oracle-record` in a scratch clone; it must change nothing.
   - No file under `tests/oracle-fixtures/` holds U+FFFD.
5. **AC5 and AC8, red.**
   - In a scratch clone of the tip, revert `strip_records::run_exiftool` to lossy: AC5 and the replay must fail.
   - Show the guard red on a planted unmarked site in a class A file.
   - Try at least two more mutants, for example:
     - `decode_lossless` not escaping `\`;
     - `decode_lossless` dropping invalid bytes;
     - `run_exiftool_full`'s stderr reverted to lossy.

     Record which tests catch each.
6. **AC7 CHANGELOG**, and the updated docs of `run_exiftool_raw` and `run_exiftool_full`.
7. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP` lines);
   - `just validate`;
   - `just cost-audit`;
   - `git diff --quiet origin/main -- src/ fuzz/ decisions/`;
   - `gh pr checks 99`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Clippy also runs on stable 1.100.1.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Do scratch and mutation work under `/private/tmp/claude-501/spec053-verify/`, in a clean clone with its own `CARGO_TARGET_DIR`.
  - Do not use `/private/tmp/claude-501/spec053-design/`, the design's prototype.
  - In the worktree you may run tests, but you must leave `git status` clean apart from your handback edit.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST or ❌ REJECTED. A punch list sizes each item S, M or L, names the file and line, and says what would fix it. Write the evidence for each check into this file's `## Handback`.

## Out of Scope

- Making fixes (the orchestrator routes them).
- `src/`, `fuzz/`, AGENTS.md, and lossless decoding of our own processes' output (class C).

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `verdict`;
   - `basis: agent-result`;
   - `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section.
3. Set `handoff.status` and `handback.status` → `completed`.
4. Commit on the branch, ending the message with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence for each check.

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
