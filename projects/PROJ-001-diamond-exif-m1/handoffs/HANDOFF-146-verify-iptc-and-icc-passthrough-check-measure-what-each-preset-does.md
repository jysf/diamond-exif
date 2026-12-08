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
  id: HANDOFF-146
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: completed                 # pending | accepted | completed | rejected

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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                 # verify handoffs: approved | punch-list | rejected
  basis: agent-result        # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 136119               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 14
  branch: chore/spec-058-iptc-icc-passthrough
  pr: 103
  completed_at: 2026-12-08         # YYYY-MM-DD
  notes: "Approved at 78d218f (code tip 68faadb). tokens_total is null: a delegated verifier has no transcript or cost figure; the orchestrator records the harness figure. tokens_total 136,119 and duration_minutes 14 recorded by the orchestrator from the final harness task-notification <usage> (subagent_tokens, 40 tool uses, duration_ms 819,047, 13.7 minutes rounded up; it superseded an interim 124,848), replacing the verifier estimate of about 70 minutes. estimated_usd null."
  synced_at: 2026-12-08
---

# HANDOFF-146: IPTC and ICC passthrough check (SPEC-058) — verify round 2

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-058's fix round to an independent `claude-opus-5-5` (verifier). Verify round 1 (HANDOFF-144, at `9225558`) found the library right in all 20 cells. It returned a punch list of two S items:
- **P1:** a failed or empty ExifTool run read as "removed".
- **P2:** four of the judge's sub-checks were never shown red.

Fix round 1 (HANDOFF-145) committed `3e5a8c6`; the tip is `68faadb` plus this handoff. Review the fix cold and check every claim yourself. You make no code changes: you return one verdict.

- **PR:** #103, branch `chore/spec-058-iptc-icc-passthrough`. It also carries STAGE-020's frame commits from PR #102, which is unmerged; judge only the SPEC-058 diff.

## Context the Receiving Agent Needs

### Primary

1. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-144-verify-*.md`, its `## Handback`: the punch list and round 1's evidence.
2. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-145-build-*.md`: the fix brief and its `## Handback`. It records one deviation. ExifTool 13.55 exits 0 with empty stderr on a text file named `.jpg` (it reads it as `txt`), so the fix added a third run, `exiftool -s3 -FileTypeExtension`, which must equal the file's extension.
3. The spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-058-iptc-and-icc-passthrough-check-measure-what-each-preset-does.md`: AC2 (R1 to R6), AC5.
4. `git diff 4e13323 68faadb -- tests/`.

### What to check

1. **P1 is closed.**
   - `read_file` returns `Err` on a non-zero exit, on any stderr, and on a file-type mismatch, from any of its runs.
   - Reproduce the builder's deviation yourself: the exit status and stderr of ExifTool on the text-as-`.jpg` case.
   - Is the `-FileTypeExtension` check sound for all four containers, including `.tif` against `TIF`, and case?
   - Can an output that ExifTool reads as the right type, yet with nothing readable, still pass a removed cell? An example is a JPEG cut right after SOI. If so, is that acceptable here (the library's own self-check runs first), or a finding? Try it.
   - The replay path (`oracle_record`) goes through the same `read_file`. Confirm.
   - `a_non_image_reads_as_an_error` honours `DIAMOND_EXIF_REQUIRE_ORACLE`.
2. **P2 is closed.**
   - Each of the five new red-proofs edits what its name says, and its control passes.
   - Re-form round 1's four judge mutants, plus R1 skipping `ProfileDescription`, in a scratch clone. Each must turn exactly its test red.
   - Re-run round 1's library mutants M1 to M3; each must still be red.
3. **No collateral.**
   - The records are unchanged.
   - In a scratch clone, `just oracle-record` changes nothing.
   - `src/`, `fuzz/`, the fixtures and the DECs are unchanged.
   - The lossless-decode guard passes, and no ExifTool output reaches a comparison by a lossy or `unwrap_or` decode, including the new third run.
4. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP` lines);
   - `just validate`;
   - `git diff --quiet origin/main -- src/ fuzz/ decisions/`;
   - `gh pr checks 103`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Clippy also runs on stable 1.100.1.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Do scratch and mutation work under `/private/tmp/claude-501/spec058-verify2/`, in a clean clone with its own `CARGO_TARGET_DIR`. In the worktree you may run tests, but leave `git status` clean apart from your handback edit.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST or ❌ REJECTED. A punch list sizes each item S, M or L, names the file and line, and says what would fix it. Write the evidence for each check into this file's `## Handback`.

## Out of Scope

- Making fixes (the orchestrator routes them).
- The shared helper `tests/support/tools.rs` ignoring exit status in other judges (round 1's note, a possible later spec). Record it as a note only.
- `src/`, `fuzz/`, DECs, AGENTS.md.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `verdict`;
   - `basis: agent-result`;
   - `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section.
3. Set `handoff.status` and `handback.status` → `completed`.
4. Commit on the branch, ending the message with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push. Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch; never cd to the main repository.
5. Reply with the verdict and the evidence for each check.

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
- **All acceptance criteria met?** yes. P1 and P2 from round 1 are closed; AC2 (R1 to R6) and AC5 hold with every sub-check now shown red.
- **For `verify`:** ✅ APPROVED at `78d218f` (code tip `68faadb`; `78d218f` adds docs only).

**Where the work ran.** Gates in the worktree (`git status` clean after each, this handback apart). Probes, mutants and `oracle-record` in a clean clone at `78d218f` under `/private/tmp/claude-501/spec058-verify2/repo` with `CARGO_TARGET_DIR=/private/tmp/claude-501/spec058-verify2/target`. Each mutant: `perl -0pi`, checked to have changed the file, `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test passthrough_oracle`, `git checkout .`. Rust 1.90.0, ExifTool 13.55, never `-m`.

#### Check 1: P1 is closed

- `read_file` (`tests/support/passthrough_shapes.rs:253-292`) runs run 1, run 2 and a third `-s3 -FileTypeExtension`. It returns `Err` when run 3's answer (trimmed, via `decode_lossless`) differs from the path's extension, and when any of the three runs exits non-zero or writes to stderr.
- **Builder's deviation reproduced by hand:** `printf 'not an image at all' > t.jpg`; `exiftool -s3 -FileTypeExtension t.jpg` prints `txt`, exit 0; run 1 prints nothing, exit 0; run 2 prints 0 bytes, exit 0; stderr empty on all three. So the type check is needed.
- **Type check across the four containers:** all 24 real files (4 sources, 20 outputs, dumped from a scratch test) read `jpg`, `tif`, `png`, `webp`, matching `extension()` (`:141-148`); every run exits 0 with empty stderr. `-FileTypeExtension` is lowercase (`FileType` is `TIFF`, the extension tag `tif`). An uppercase path `.JPG` gives `Err` (`reads the file as extension "jpg", not "JPG"`): case-sensitive, but it fails safe, and `extension()` only produces lowercase.
- **Mutants on `read_file`** (each exactly one test red, `a_non_image_reads_as_an_error`):
  - all checks off: red at `:179` (`a non-image must not read as an empty reading: Reading { lines: [], icc: [] }`);
  - type check off only: red at `:179`;
  - exit-status and stderr off: red at `:193` (the truncated WebP);
  - stderr off only: red at `:193`.
  - exit-status off only: 32/32 pass. Not a finding: every failing ExifTool run measured also writes to stderr, so the exit-status half is redundant belt-and-braces.
- **Round 1's E1 is now red:** `everything` output replaced by `not an image at all` fails `passthrough_grid_live`, `committed_records_match_live` and `fixtures_read_as_intended` with `jpeg everything: …everything.jpg: exiftool reads the file as extension "txt", not "jpg"` (and the same for tiff).
- **A recognised-type file with nothing readable.** Probes through `read_file`:
  - JPEG cut after SOI (2 bytes): `Err` (extension `""`).
  - JPEG cut to 20 bytes, and to half: `Err` (`Warning: JPEG format error`).
  - TIFF header only: `Err` (`Warning: Bad IFD0 directory`). PNG signature only: `Err` (`Warning: Truncated PNG image`).
  - **`RIFF\x04\0\0\0WEBP` (a bare RIFF shell): `Ok(Reading { lines: [], icc: [] })`.** `FF D8 FF D9` (SOI+EOI) also reads as `jpg` with exit 0. Such a file would pass an `everything` removed cell.
  - Judged acceptable, not a finding. The library's self-check runs first and requires every non-removable chunk/segment byte-identical (e.g. `verify_webp` check (c), `src/write/verify.rs`). Mutant W1 (WebP planner also removes every non-metadata chunk under a spec containing `Icc`) is refused: `webp everything: strip: the output failed its own audit (MpfFields)`, 4 tests red. Such outputs cannot reach ExifTool, and the kept cells catch any truncation shared across presets.
- **Replay path:** `examples/oracle_record.rs:263` and the live tests call `record_text` → `read_bytes` → `read_file` (`passthrough_shapes.rs:297-301, 339-353`). `passthrough_records_replay` judges committed text and does not call ExifTool, as before.
- **Live gate:** `a_non_image_reads_as_an_error` begins with `live_gate`. With ExifTool off PATH: `DIAMOND_EXIF_REQUIRE_ORACLE=1` panics (`exiftool is not on PATH and DIAMOND_EXIF_REQUIRE_ORACLE=1 makes that a failure`); unset, it prints `SKIP a_non_image_reads_as_an_error — exiftool not on PATH` and passes.

#### Check 2: P2 is closed

- The five new red-proofs (`tests/passthrough_oracle.rs:356-424`) edit what their names say, through `red`, which first asserts the control (unedited record judges `Ok`), asserts the edit changed the text, then requires an `Err` naming container, preset and rule:
  - `red_r3_byline_lost`: drops `By-line` from `jpeg`/`all_pii` → R3.
  - `red_r4_byline_only_kept`: inserts only the source's `By-line` into `tiff`/`all` → R4.
  - `red_r2_icc_bytes_only`: replaces `webp`/`everything`'s `icc-hex` with the source's, no ICC line → R2.
  - `red_r2_icc_line_only`: adds the source's `ICC_Profile` lines, keeps `icc-hex` empty → R2.
  - `red_r1_description_changed`: changes only `ProfileDescription` in `png`/`gps` → R1.
  - All controls pass at the tip (33 tests in the file: 32 passed, 1 ignored).
- **Round 1's judge mutants, re-formed** (each exactly its test red, 31 passed / 1 failed, `the judge accepted the edited record: ()`):
  - J2, R3 checks `["Keywords"]` only → `red_r3_byline_lost`.
  - J3, R4 checks `got.value("IPTC","Keywords").is_some()` → `red_r4_byline_only_kept`.
  - J4, R2 checks only `!got.icc.is_empty()` → `red_r2_icc_line_only`.
  - J5, R2 checks only `has_group("ICC_Profile")` → `red_r2_icc_bytes_only`.
  - J6, R1 skips `ProfileDescription` → `red_r1_description_changed`.
- **Library mutants still red** (`src/policy.rs`):
  - M1, `All` also holds `Icc`: `passthrough_grid_live` (`jpeg all: R1 ICC kept: -b -ICC_Profile is 0 bytes ()…`, also tiff), `expect_table_matches_policy`, `committed_records_match_live`.
  - M2, `All` drops `Iptc`: `jpeg all: R4 IPTC removed: an IPTC line remains` (also tiff), plus the same two others.
  - M3, `removes_carriers` false for the `Gps` spec: `png gps: R4 IPTC removed: an IPTC line remains`, plus `committed_records_match_live`.

#### Check 3: no collateral

- `git diff --stat 4e13323 78d218f -- tests/oracle-fixtures/ src/ fuzz/ decisions/ examples/ tests/support/oracle_*.rs`: empty. The fix touches only `tests/passthrough_oracle.rs` and `tests/support/passthrough_shapes.rs`, plus docs.
- `just oracle-record` in the scratch clone (2m10s): `wrote 4 passthrough records`; `git status --short` empty across the tree.
- `git diff --quiet origin/main -- src/ fuzz/ decisions/`: exit 0 (after `git fetch`).
- Lossless decode: run 3's stdout and every stderr are decoded with `tools::decode_lossless`; no `from_utf8_lossy`/`to_string_lossy` in either file. The one new `unwrap_or_default` (`passthrough_shapes.rs:265`) is on the path's extension, not ExifTool output, and an empty value can only produce a mismatch (an `Err`). `tests/lossless_decode.rs` passes in the full run.

#### Check 4: gates at `78d218f`

- `just lint`: exit 0.
- `just lint-fuzz`: exit 0; `git status` clean after.
- `cargo fmt --check`: exit 0.
- `cargo +stable clippy --all-targets -- -D warnings` (cargo 1.100.1): exit 0.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0; **1935 passed, 0 failed, 27 ignored** summed over every `test result` line (round 1: 1929, +6 matches the builder's count); **0 `SKIP` lines**. `passthrough_oracle`: 32 passed, 1 ignored.
- `just validate`: `60 artifact(s) … valid; 257 artifact(s) … parse`.
- `git diff --quiet origin/main -- src/ fuzz/ decisions/`: exit 0.
- `gh pr checks 103` (head `78d218f`): every check passes, including `oracle records are reproducible` and MSRV 1.90.0, except `rust / test (with pinned ExifTool, oracle REQUIRED)`, still **pending** when this was written. The same suite passed locally with the oracle required; the orchestrator should confirm it is green before merge.

### Cost self-report

- **Tokens (total):** null. A delegated verifier has no transcript or `/cost` figure of its own; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 70, including the full `just test` and one `oracle-record` run.
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. The builder's third ExifTool run (`-FileTypeExtension`) is judged sound and necessary (reproduced above).
- **Follow-up work identified (notes only):**
  - `tests/support/tools.rs` still ignores exit status for the other judges (round 1's note; out of scope).
  - `read_file` accepts a structurally valid empty container of the right type (bare RIFF shell, SOI+EOI JPEG). Unreachable here because the library's self-check runs first; a later spec that hardens the shared helper could add a positive structural tag (e.g. `ImageWidth`) as well.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing; the handoff named every mutant and probe to re-form.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Write the mutant runner script first, as round 1 suggested; with it every check was one line.
