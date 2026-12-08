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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 185097               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 20
  branch: chore/spec-053-lossless-decode-every-oracle-reader
  pr: https://github.com/jysf/diamond-exif/pull/99
  completed_at: 2026-12-07         # YYYY-MM-DD
  notes: "Approved at 5adbc7e (code identical to green 96a586a); guard-shape residuals listed in the Handback. tokens_total 185,097 and duration_minutes 20 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 51 tool uses, duration_ms 1,192,224, 19.9 minutes rounded up), replacing the verifier estimate of 45 minutes. estimated_usd null."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-07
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

*Filled in by the receiving agent (independent verifier, claude-opus-5-5). Every number below was measured by the verifier, in a clean clone of the tip at `/private/tmp/claude-501/spec053-verify/repo` with its own `CARGO_TARGET_DIR`, RUSTUP_TOOLCHAIN=1.90.0, ExifTool 13.55 (never `-m`). Each mutant was reverted with `git checkout -- .`; nothing from the clone was committed.*

### Execution notes

- **Branch / PR:** chore/spec-053-lossless-decode-every-oracle-reader / https://github.com/jysf/diamond-exif/pull/99
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes (AC4's file floor is 80, not 100: deviation 1, accepted, see check 2)
- **For `verify`:** ✅ APPROVED at `5adbc7e` (code, tests and records identical to green `96a586a`; the three commits after it touch only `projects/`).

**1. Classification.**
- All 72 `lossy-ok:` lines outside `tests/lossless_decode.rs` were read. By reason: `not ExifTool output` 69 (chunk code, carrier or canary in a name or message 33; the test binary re-running itself 21; probe child or cargo output 6; `/usr/bin/time` child 2; our CLI 2; timeout test child 1; `ps` 1; own label, fixture and file bytes 1 each); `diagnostic only` 3 (render checker message 2; planted fault in `exif_block.rs` 1). That matches the build handback.
- No marked line is ExifTool output that a test compares or records. The codes in `strip_png_sweep_live.rs` 317, 343, 367 and 377 and in `strip_webp_sweep_live.rs` are our own `[u8; 4]` codes from the sweep table, not parsed from the listing. The `probe.rs` sites are our probe's stderr in `Err` messages. Both reasons are correct as chosen.
- The reverse direction: every ExifTool run in `tests/` and `examples/` was traced. That covers every `run_tool`/`run_tool_with_limit("exiftool"|"perl")`, `Command::new("exiftool")` in `sweep.rs`, and every caller of `tools::run_exiftool`, `run_exiftool_raw` and `run_exiftool_full`. Each run reaches text through one of three paths, all lossless or strict:
  - `decode_lossless`;
  - `read_block_text` or `read_listing`, both of which call `decode_lossless`;
  - `json_text`, which is strict and returns an `Err` on a byte that is not UTF-8.
- I also searched for decodes the guard cannot see: `std::str::from_utf8(..).unwrap_or`, `String::from_utf8(..).unwrap_or_default()`, `as char`/`char::from` loops, `from_utf8_lossy` without `(`, and `to_string_lossy`. None is applied to ExifTool output. `String::from_utf8` appears only on our probe's stdout, strict, and `to_string_lossy` only on file names.

**2. The guard (`tests/lossless_decode.rs`).**
- Scope: it walks `tests/` and `examples/` recursively from `CARGO_MANIFEST_DIR`, `.rs` only, and nothing else. `--nocapture` prints `scanned 87 files, 72 marked lines`. `find`: 84 in `tests/`, 3 in `examples/`; 49 top-level tests and 35 in `tests/support`; `tests/golden` holds no `.rs`.
- Deviation 1: the floor of 80 by itself does **not** catch a guard that scans only `tests/` (84 files). The named-file check catches it.

  | scan mutant | fails with |
  |---|---|
  | `tests/` only (S1) | `examples/oracle_record.rs not scanned` |
  | non-recursive (S2) | `scanned only 52 files` (floor and `tools.rs` named) |
  | `examples/` only (S3) | `scanned only 3 files` |

  The floor plus the two named files is adequate; I accept the deviation.
- Red-proof: planting an unmarked `String::from_utf8_lossy(&out.stdout)` in class A file `tests/support/sweep.rs:155` (G1) makes `every_lossy_decode_is_marked` fail with `tests/support/sweep.rs:155: lossy decode without lossy-ok:`. A plain second `pub fn decode_lossless(` in `sweep.rs` (G6) makes `decode_lossless_has_one_definition` fail with `left: ["tests/support/sweep.rs", "tests/support/tools.rs"]`.
- Residuals: the guard passes on each of these, each planted in `sweep.rs`. All are outside the spec's defined call shape, and no current site uses any of them:
  - G2: a call split across lines (`from_utf8_lossy` then a newline then `(`);
  - G3: a function-pointer use, `.map(String::from_utf8_lossy)`;
  - G4: `lossy-ok:` inside a string literal on the same line;
  - G5: a second definition as `pub(crate) fn decode_lossless(`. The SPEC-051 guard in `exif_block.rs` matches `fn decode_lossless(` by substring, but only over the block files;
  - G7: `String::from_utf8(out.stdout).unwrap_or_default()`. By design, the guard does not see strict-or-default decodes;
  - a mark on the line above a call that belongs to another line also counts.
- Residual on false marks: in M5b, a mutant marks `run_exiftool_full`'s stderr `diagnostic only`, and no live test catches it, because no recorded stderr holds an invalid byte. A false mark is caught only at review.

**3. One decoder.**
- `grep` finds exactly one `fn decode_lossless(`: `tests/support/tools.rs:178`.
- The judge holds `pub use crate::tools::decode_lossless;`, and every `#[path]` includer of the judge also includes `tools` (5 tests and `examples/oracle_record.rs`). `exif_block_records.rs` is included after both.
- The valid-prefix step is `std::str::from_utf8(good).expect("valid prefix")`; it is strict.
- 4 unit tests in `tools.rs` cover valid UTF-8 (and empty input), an invalid byte, a truncated tail (1 byte and 2 bytes), and the backslash.
- Deviation 3 confirmed: `tests/exif_block.rs` has no `#[path]` to the judge; it reads the judge only through `include_str!("support/exif_block_judge.rs")`, so it needs no `mod tools`.

**4. AC3, records.**
- `git diff origin/main -- tests/oracle-fixtures/` shows 1 file, `exiftool-strip/com-over-embedded.txt`: 6 `File\tComment` lines, 6+/6-.
- Each `Comment` line changes from `before-` plus four U+FFFD to `before-\xff\xd8\xff\xe1.ihttp://ns.adobe.com/xap/1.0/…`, and the later runs become `\xff\xe2\x94ICC_PROFILE`, `\x84`, `\xff\xda` and `\xff\xd9-after`. That fits the shape in `strip_shapes.rs` (`com_over_embedded`): COM payload `before-` + an embedded JPEG (SOI `FF D8`, APP1 `FF E1` XMP, APP2 ICC, SOS `FF DA`, EOI `FF D9`) + `-after`. The live AC5 test also asserts `0xff 0xd8` right after `before-`.
- `just oracle-record` in the scratch clone took 122 s, exit 0; `git status` was clean afterwards, so it changed nothing.
- `LC_ALL=C grep -rl $'\xef\xbf\xbd' tests/oracle-fixtures/` finds 0 files.

**5. AC5 and AC8, red.** The mutants, run with DIAMOND_EXIF_REQUIRE_ORACLE=1:

| mutant | result |
|---|---|
| M1: `strip_records::run_exiftool` stdout back to `from_utf8_lossy`, unmarked | the guard fails: `tests/support/strip_records.rs:112: lossy decode without lossy-ok:` |
| M1': the same with a `lossy-ok: diagnostic only` mark, to isolate the live tests | `strip_reader_sees_a_changed_non_utf8_byte` FAILED at `strip_oracle.rs:343` (the lines compare equal); `strip_records_replay_and_reproduce` FAILED at `strip_oracle.rs:295`, `com-over-embedded: re-record`, left `before-\xff\xd8\xff\xe1`, right `before-����`; 36 passed, 2 failed |
| M3: `decode_lossless` stops escaping `\` | `tools::tests::decode_lossless_doubles_a_backslash` FAILED (in each binary that includes `tools`); `exif_block_records_reproduce_live` FAILED (the block records hold backslashes) |
| M4: `decode_lossless` drops invalid bytes | `decode_lossless_escapes_an_invalid_byte`, `decode_lossless_escapes_a_truncated_sequence_at_the_end`, `exif_block_judge_is_red_on_non_utf8_byte`, `exif_block_records_reproduce_live`, `strip_reader_sees_a_changed_non_utf8_byte` and `strip_records_replay_and_reproduce` all FAILED |
| M5a: `run_exiftool_full` stderr back to lossy, unmarked | the guard fails: `tests/support/tools.rs:272: lossy decode without lossy-ok:` |
| M5b: the same, marked | survives: jpeg, png, webp, audit_png_webp and budget oracles all pass. This is the residual above. |

**6. AC7.**
- CHANGELOG has one entry under `[Unreleased] → Changed`. It says that:
  - every ExifTool reader in the tests decodes losslessly;
  - `com-over-embedded.txt` was re-recorded on 6 lines and holds no U+FFFD;
  - the remaining lossy decodes are marked and `tests/lossless_decode.rs` enforces the marks.
- The docs of `run_exiftool_raw` and `run_exiftool_full` now say "decoded by [`decode_lossless`]"; the old "lossy UTF-8" wording is gone.

**7. Gates at the tip (`5adbc7e`).**
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0 in 399 s. 52 `test result: ok` lines, 1903 passed, 0 failed, 0 `SKIP` lines.
- `just lint`: clean.
- `just lint-fuzz`: clean, and `git status` is clean after it.
- `cargo fmt --check`: clean.
- `cargo +stable clippy --all-targets -- -D warnings` (cargo 1.100.1): clean.
- `just validate`: ✓, 54 artifacts and 245 parse.
- `just cost-audit`: ✓.
- `git diff --quiet origin/main -- src/ fuzz/ decisions/`: no change.
- Branch contents match the handoff: `tests/`, `examples/`, `CHANGELOG.md`, the one record and `projects/`; nothing else.
- `gh pr checks 99`: 28/28 pass on `5adbc7e`, including `test (with pinned ExifTool, oracle REQUIRED)` (18m14s) and `oracle records are reproducible` (4m40s).

### Cost self-report

- **Tokens (total):** null. The orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 45
- **Source of the number:** harness report (to be recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - The build's three deviations are each confirmed, and I accept them: the floor of 80 (adequate together with the named files), the reworded doc comment in `exif_block.rs`, and no `mod tools` in `exif_block.rs`.
- **Follow-up work identified:**
  - Optional, size S: harden `lossy_faults` in `tests/lossless_decode.rs` (lines 59-62 and 71) to cover the residuals:
    - match the bare token `from_utf8_lossy`, excluding comment lines and string-needle lines, so it catches split calls and function-pointer uses;
    - accept a mark only in a `//` comment;
    - have `defines` accept any `pub(...)` visibility.

    No current site exploits any of these, so this is not a blocker.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The handoff's "Branch contents" list and the class tables made the audit direct.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The mark guard cannot detect a false mark. AGENTS.md could say that a `lossy-ok:` reason is a review item at every verify.

3. **If you did this task again, what would you do differently?**
   — I would script the guard-bypass probes (split call, function pointer, mark in a string) as one table from the start. Most of the guard's risk sits there.
