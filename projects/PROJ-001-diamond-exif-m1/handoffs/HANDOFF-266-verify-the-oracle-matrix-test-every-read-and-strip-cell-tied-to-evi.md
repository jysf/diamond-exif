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
  id: HANDOFF-266
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2027-01-01
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-093

project:
  id: PROJ-001
  stage: STAGE-022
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
  agent: claude-opus-5-6           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/oracle-matrix
  pr: 143
  completed_at: 2027-01-01               # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are left null for the orchestrator, who has the harness report."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-266: The oracle matrix, every read and strip cell measured against ExifTool (SPEC-093) (verify)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-093 to an independent Opus subagent for **verify**. You did not design or build it. Return exactly one verdict: ✅ approved, ⚠ punch list, or ❌ rejected.

The matrix is the evidence that the release's read and strip claims hold. The harm to look for is a matrix that passes while a strip leaves private data, loses data it must keep, or changes the image; and a cell that looks measured but is not.

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`, branch `spec/oracle-matrix`, draft PR 143. Use absolute paths; never `cd` to the main repository. Change nothing in it but this handoff; experiment in a copy under your scratch directory.
- **Read first:** `AGENTS.md`; the whole spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-093-the-oracle-matrix-test-every-read-and-strip-cell-tied-to-evi.md`, with "Changed at build / verify"; `tests/oracle_matrix.rs`, `tests/support/matrix_records.rs`, `tests/support/matrix_shapes.rs`; `git diff origin/main...HEAD --stat`. HANDOFF-262's handback is the builder's claim, not evidence. HANDOFF-263 and HANDOFF-264 returned punch lists (two required items, then one); their handbacks and "Changed at build / verify" say what they were. The architect fixed them, and nobody else has reviewed the fixes.

## What to check

0. **The punch lists are closed.** In a scratch copy of the library, zero the latitude only in part (each form in HANDOFF-264's item 1, and all but the first or last 4 bytes), re-record, and see M7 fail in every `gps` cell. The architect ran the last two. Then HANDOFF-263's two faults again. Read `pieces` and the red proof for a value or a remainder that is skipped and is not stated as a limit. **Check that your runner really runs the tests**: an earlier pass looked green because it did not.
1. Each acceptance criterion, by your own run. `git diff origin/main...HEAD -- src fuzz Cargo.toml Cargo.lock` is empty.
2. **The fixtures are what they claim**, by your own ExifTool run over files you write out with the builders. Look at each condition in each container.
3. **The hand-typed lists** (M3, M5, M7) against the presets' documentation in `src/` and DEC-008. Is anything on a list that a preset should keep, or the reverse? Does any test derive an expectation from the library it judges?
4. **Fool it.** In a scratch copy, put faults of your own choice into the library's writers, at least one per container, and re-record there. Report each fault that only the digest catches, or nothing. Consider the PNG offset rule, the DNG, duplicates, a wrong value kept, and a refusal that turns into an `Ok`.
5. **The red proofs** fail for the stated reason and not for another.
6. **The documents**: the README row, CHANGELOG entry and design §8 claim no more than the test shows. The limits (previews outside IFD1, damaged files, C2PA in a TIFF) are stated.
7. **Gates:** `cargo fmt --check`; clippy as the environment says; `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test oracle_matrix --test strip_write_oracle --test passthrough_oracle --test c2pa_oracle --test readme_claims --test crate_policy --test lossless_decode`; `just validate`; `./scripts/gate-audit.sh`. Not the full suite: CI runs it on the PR.

A finding on the punch list names the file and line, what is wrong, and how you know. Separate what must change from what may.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`. For the clippy call, `cargo +stable` overrides it.
- The shell is zsh on macOS: no `timeout`, and BSD `grep` has no `-P`. Use `rtk proxy grep` if `grep` output looks shortened.
- ExifTool 13.55 is installed. It is run as a separate process; never read or copy its source.
- Scratch files go under `/private/tmp/claude-501/spec093-verify3/`.

## Out of Scope

- Fixing anything, dispatching a workflow, pushing any other branch or a tag, opening, readying or merging a PR.
- `decisions/INDEX.md`, `fuzz/Cargo.lock`, a bare `git stash`, and stopping any process you did not start. Stop every process you start.

Fill in the handback here, commit it as `docs(spec-093): HANDOFF-266 verify`, and push. End the commit with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line naming the model you ran as. Leave `tokens_total` and `duration_minutes` null; the orchestrator fills them from the harness report.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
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

- **Branch / PR:** `spec/oracle-matrix`, draft PR https://github.com/jysf/diamond-exif/pull/143
- **Completed at:** 2027-01-01
- **All acceptance criteria met?** yes
- **Verdict:** ✅ APPROVED (at `9c62e43e`)

Both punch lists are closed. Every partial scrub of the latitude from HANDOFF-264 now fails M7 after a re-record, in all 13 measured `gps` cells. Both faults of HANDOFF-263 fail too.

**Must change:** nothing.

**May change**

1. `tests/oracle_matrix.rs:18-21` and the CHANGELOG entry say removed values are searched for "piece by piece" and "in pieces", without the sizes. The limits are stated only in the spec (fewer than 4 bytes of a value) and at `pieces` in `tests/support/matrix_records.rs` (runs of 8, runs of few different bytes skipped). One sentence in the module comment would do.
2. The skipped runs matter only for the ICC profile: 95 of its 161 bytes (from offset 38) can be left and only the digest differs. They are zeros and the two letters `sp`, so nothing private is missed. SPEC-093 does not mention this skip; the code comment does.
3. A non-zero pad byte after an odd WebP chunk is seen only by the digest here. ExifTool does not report it and M4 reads only `VP8L`. `tests/strip.rs` or `strip_digests` catches it.
4. The fixture thumbnail is not a whole JPEG: asked for `-ThumbnailImage` by name, ExifTool gives a minor warning. The record's command does not ask that way, so M1's "no `Warning`" holds as recorded.

| AC | My evidence |
|---|---|
| 1 | Passes: 108 cells, 18 / 45 / 20 / 10 / 15. HEIC, and TIFF and DNG with C2PA, made to return `Ok`: `every_cell_is_measured_or_refused` is red |
| 2 | Passes. My own ExifTool run over the 18 written-out inputs: the 11 values, latitude 10.51, and its own condition in each; DNGVersion in the DNGs only |
| 3 | Passes; faults below turn M3 and M4 red in each container |
| 4 | Passes: 18 / 8 / 4. Both pin faults are in `red_m5_...`, which passes |
| 5 | Passes: 25 refused. One pin's reason changed in the test: two tests red |
| 6 | Live re-record gives the same text. Without ExifTool: `SKIP` and pass; with `DIAMOND_EXIF_REQUIRE_ORACLE=1`: `records_reproduce_live` fails |
| 7 | Seven rules broken one at a time in the test code, each red: whole values only, runs of 5, the latitude cut as a long value, a stricter "telling" threshold, first half only, SOF0 left out of M4, `IFD0:Make` off M3's list |
| 8 | Passes, whole and in runs of 4 and 8 |

`git diff origin/main...HEAD -- src fuzz Cargo.toml Cargo.lock` is empty. The lists of M3 and M7 agree with `src/policy.rs`, DEC-008 (with its `Rights` amendment) and DEC-009. No expectation is derived from the library's categories.

**How the faults were run.** A scratch copy of the library changes its finished output according to an environment variable, with CRCs made right again after a partial scrub in a PNG. For each fault I first ran the digest test on the committed records, which had to fail (so the fault was real and the test ran), then re-recorded and ran all 46 tests. The control with no fault passes 46.

| Fault | Caught, after a re-record, by |
|---|---|
| Latitude: first 4, 8, 12 or 16 bytes left; last 4 left; only the first 4 or 12, or the last 8, zeroed; middle 16 left | M7 |
| Latitude: first 3 or last 3 bytes left | digest only (stated limit) |
| All values: only the first 4 bytes zeroed (HANDOFF-263); first 4, last 4 or last 5 left | M7 |
| Thumbnail: first 8 or last 8 left / first 7 left | M7 / digest only (stated) |
| TIFF profile: first 16 or last 16 left / its zero stretch left | M7 / digest only (item 2) |
| Removed IFD tables: not zeroed, or only the first 2 bytes zeroed | M7 |
| Removed IFD tables: only the first 2 bytes left, or only the first 4 zeroed | digest only (no value left but the letter `N`) |
| JPEG: DQT, SOF0, DHT removed under `everything` (HANDOFF-263) | M3, M4, M5 |
| JPEG: comment with the serial / other comment / second Exif segment | M3, M5, M7 / M3, M5 / M3, M5 |
| JPEG: bytes after EOI / EOI lost | M4 |
| JPEG: C2PA segment lost / one profile byte changed | M3, M5, M7 / M2, M3, M5, M7 |
| PNG: `tEXt` with the serial / bytes after `IEND` | M3, M4, M5, M7 |
| PNG: second `eXIf` / `eXIf` lost | M2, M3, M5 / M3, M5, M7 |
| PNG: thumbnail offset moved by 8 | M2, M3, M5 |
| PNG: profile name changed / `IDAT` byte changed, CRC right | M3, M5, M7 / M4 |
| WebP: wrong animation, Exif or reserved flag | M3, M5 |
| WebP: pixel byte changed / bytes after the RIFF | M3, M4, M5 |
| WebP: second `EXIF` / `ICCP` lost | M2, M3, M5 / M3, M5, M7 |
| WebP: non-zero pad byte | digest only (item 3) |
| TIFF, DNG: strip bytes changed, in both or in the DNG only | M3, M4, M5 |
| TIFF, DNG: PhotometricInterpretation changed / DNGVersion changed | M3, M5 |
| All: kept Orientation changed to 1 | M3, M5 |
| All: ISO's field type SHORT to LONG | digest only (stated) |
| `everything`, or `gps`, returns the input | M3, M5, M7 |
| `gps` also removes the serial | M3, M5, M7 |
| HEIC returns `Ok` / TIFF and DNG with C2PA return `Ok` | M6, the cell check, M3, M7 and others |

Five kinds of digest-only fault (3 bytes left, 7 thumbnail bytes left, table remains, field type, pad byte) also turn `tests/strip.rs` and `tests/strip_digests.rs` red, so they are limits of the matrix and not of the suite. I did not run the profile's zero stretch there.

**Documents:** the README row and design §8 claim what the test shows, with the limits on IFD1 and refused cells. The CHANGELOG entry states previews, damaged files and the refused TIFF and DNG cells. Only the sizes of the pieces are missing, item 1.

**Gates** (run in the scratch copy, the last two in the worktree): `cargo fmt --check`, clippy on stable with all targets and features, the seven test files with `DIAMOND_EXIF_REQUIRE_ORACLE=1`, `just validate`, `./scripts/gate-audit.sh`: all pass. The full suite was not run; CI on the PR had jobs pending when I looked.

### Cost self-report

- **Tokens (total):** null; the orchestrator fills it from the harness report
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** harness report (held by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none by me
- **Follow-up work identified:** none that blocks; the four optional items above

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The warning about a runner that runs no test was useful: each fault had to fail the digest test first.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — The same harness from the start: one build and a fault chosen by a variable made about 50 faults cheap.
