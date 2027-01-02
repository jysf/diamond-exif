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
  id: HANDOFF-263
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
  agent: claude-opus-5-6                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/oracle-matrix
  pr: https://github.com/jysf/diamond-exif/pull/143
  completed_at: 2027-01-01               # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are left null on the handoff's instruction; the orchestrator fills them from the harness report."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-263: The oracle matrix, every read and strip cell measured against ExifTool (SPEC-093) (verify)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-093 to an independent Opus subagent for **verify**. You did not design or build it. Return exactly one verdict: ✅ approved, ⚠ punch list, or ❌ rejected.

The matrix is the evidence that the release's read and strip claims hold. The harm to look for is a matrix that passes while a strip leaves private data, loses data it must keep, or changes the image; and a cell that looks measured but is not.

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`, branch `spec/oracle-matrix`, draft PR 143. Use absolute paths; never `cd` to the main repository. Change nothing in it but this handoff; experiment in a copy under your scratch directory.
- **Read first:** `AGENTS.md`; the whole spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-093-the-oracle-matrix-test-every-read-and-strip-cell-tied-to-evi.md`, with "Changed at build / verify"; `tests/oracle_matrix.rs`, `tests/support/matrix_records.rs`, `tests/support/matrix_shapes.rs`; `git diff origin/main...HEAD --stat`. HANDOFF-262's handback is the builder's claim, not evidence. M7 was added by the architect after the build and nobody else has reviewed it.

## What to check

1. Each acceptance criterion, by your own run. `git diff origin/main...HEAD -- src fuzz Cargo.toml Cargo.lock` is empty.
2. **The fixtures are what they claim**, by your own ExifTool run over files you write out with the builders. Look at each condition in each container.
3. **The hand-typed lists** (M3, M5, M7) against the presets' documentation in `src/` and DEC-008. Is anything on a list that a preset should keep, or the reverse? Does any test derive an expectation from the library it judges?
4. **Fool it.** In a scratch copy, put faults of your own choice into the library's writers, at least one per container, and re-record there. Report each fault that only the digest catches, or nothing. Consider the PNG offset rule, the DNG, duplicates, a wrong value kept, and a refusal that turns into an `Ok`.
5. **The red proofs** fail for the stated reason and not for another.
6. **The documents**: the README row, CHANGELOG entry and design §8 claim no more than the test shows. The limits (previews outside IFD1, damaged files, C2PA in a TIFF) are stated.
7. **Gates:** `cargo fmt --check`; clippy as the environment says; `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test oracle_matrix --test strip_write_oracle --test passthrough_oracle --test c2pa_oracle --test readme_claims --test crate_policy`; `just validate`; `./scripts/gate-audit.sh`. Not the full suite: CI runs it on the PR.

A finding on the punch list names the file and line, what is wrong, and how you know. Separate what must change from what may.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`. For the clippy call, `cargo +stable` overrides it.
- The shell is zsh on macOS: no `timeout`, and BSD `grep` has no `-P`. Use `rtk proxy grep` if `grep` output looks shortened.
- ExifTool 13.55 is installed. It is run as a separate process; never read or copy its source.
- Scratch files go under `/private/tmp/claude-501/spec093-verify/`.

## Out of Scope

- Fixing anything, dispatching a workflow, pushing any other branch or a tag, opening, readying or merging a PR.
- `decisions/INDEX.md`, `fuzz/Cargo.lock`, a bare `git stash`, and stopping any process you did not start. Stop every process you start.

Fill in the handback here, commit it as `docs(spec-093): HANDOFF-263 verify`, and push. End the commit with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line naming the model you ran as. Leave `tokens_total` and `duration_minutes` null; the orchestrator fills them from the harness report.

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
- **All acceptance criteria met?** yes, as written. The punch list is about two faults the criteria let through.
- **Verdict:** ⚠ PUNCH LIST (at `3747149c`)

The unmodified library is clean in every cell. The findings are about what the matrix would let pass.

**Must change**

1. **M7 passes a strip that leaves most of each removed value.** `tests/support/matrix_records.rs`, `judge_m7` (`let held = bytes.windows(value.len())...`) looks only for a whole copy. I made `src/write/exif.rs` zero only the first 4 bytes of each removed value and thumbnail. The library still returned `Ok`, because its self-check uses the planner's own ranges. After a re-record all matrix tests passed. The `all_pii` outputs of JPEG, TIFF, DNG, PNG and WebP still held `:05:06 07:08:08`, `tist`, `rial` and `NARY-THUMBNAIL-0012`. Only the digest sees it, and a re-record clears that. Look for fragments of each removed value (the unmodified outputs have no 4-byte fragment of any text value or the thumbnail, so there is room), and add a red proof with a partly zeroed value. CHANGELOG and the module comment ("each removed value is also searched for") then hold.
2. **No JPEG cell can show a lost image header.** `tests/support/matrix_shapes.rs`, `build`, `"jpeg"`: `clean_for_tests` makes a JPEG with no SOF, DQT or DHT, and M4 (`image_region`, `"jpeg"`) starts at SOS. I made `everything` remove SOF, DQT and DHT segments. Nothing went red, the digest included, before or after a re-record; on a real file the image would be destroyed. CHANGELOG says "with the image bytes unchanged". Put SOF, DQT and DHT in the JPEG fixtures, have M4 compare them, add a red proof, and re-record.

**May change**

3. M4 compares only `IDAT` in a PNG and only `VP8L` in a WebP. A wrong CRC on `IHDR` or `eXIf`, or a stale RIFF size, put in after the library's self-check, is caught only by the digest. Put in the planner alone, the self-check refuses and M6 fails, so this needs two faults at once.
4. An entry dropped from `REMOVED_BYTES` turns nothing red (tried with `artist`): `red_m7_...` iterates the same list. An assertion that the list covers the tags in `LOST` would close it.
5. A kept entry's field type is not judged: ISO changed from SHORT to LONG passes all but the digest. So does a changed APP11 box number in a JPEG with C2PA, and bytes appended to a TIFF in a form M7 does not list.
6. `README.md`, the matrix row, and design §8 say "a thumbnail" and not "an IFD1 thumbnail". The limit is in CHANGELOG and the module comment only. For a DNG the row can be read as covering previews.

| AC | My evidence |
|---|---|
| 1 | Test passes: 108 cells, 18 / 45 / 20 / 10 / 15. TIFF C2PA and HEIC made to return `Ok`: red |
| 2 | Passes. My own ExifTool run over the 18 written-out fixtures: 11 values right in each, the condition and no other, no warning, thumbnail offsets point at the thumbnail (inside `eXIf` in the PNG) |
| 3 | Passes. My own parser over the 65 outputs: image bytes the same, all PNG CRCs right, all RIFF sizes right |
| 4 | Passes: 18 / 8 / 4; `red_m5_...` covers both pin faults |
| 5 | Passes: 25 refused, by variant and reason |
| 6 | Live re-record gives the same text. Without ExifTool: `SKIP` and pass; with `DIAMOND_EXIF_REQUIRE_ORACLE=1`: `records_reproduce_live` fails |
| 7 | Red proofs read, and seven rules or lists broken one at a time: each went red for its own reason, except finding 4 |
| 8 | Passes as written (whole values); see finding 1 |

`git diff origin/main...HEAD -- src fuzz Cargo.toml Cargo.lock` is empty. The hand-typed lists agree with `src/policy.rs` and DEC-008 (with its `Rights` amendment); no expectation is derived from the library.

**Faults injected** (scratch copy, records re-made each time)

| Fault | Caught by |
|---|---|
| Value and thumbnail scrubs cut to 4 bytes; 4 bytes short at the end; missing the first byte; thumbnail 8 bytes short | digest only |
| JPEG: SOF, DQT, DHT removed under `everything` | nothing |
| JPEG: Exif copied after EOI / Exif segment twice | M4, M7 / M3, M5 |
| JPEG: APP11 box number changed | digest only |
| PNG: CRC not patched, in the planner | M6, M5, cell check |
| PNG: wrong `eXIf` or `IHDR` CRC after the self-check | digest only |
| PNG: no `IEND` / Exif after `IEND` / `eXIf` after `IDAT` | M3, M5 / M2, M3, M5, M7 / M3, M5 |
| PNG: `caBX` kept under `everything` | M6, M5, cell check |
| WebP: RIFF size or `VP8X` flags not patched, in the planner | M6, M5, cell check |
| WebP: stale RIFF size after the self-check | digest only |
| WebP: reserved byte / chunks twice / second `VP8L` | M3, M5 / M2, M3, M5, M7 / M3, M5 |
| TIFF, DNG: strip byte changed in the DNG / DNGVersion changed | M3, M4, M5 / M3, M5 |
| TIFF, DNG: bytes appended, or the serial as UTF-16 | digest only |
| Removed IFD tables not zeroed | M7 |
| Orientation 6 kept as 1 / thumbnail offset moved / one ICC byte changed | M3, M5 / M2, M3, M5 / M2, M3, M5, M7 |
| ISO type changed to LONG | digest only |
| TIFF and DNG with C2PA, and HEIC, return `Ok` | M6, M3, M7 and others |
| PNG offsets resolved against the file | `records_reproduce_live` |

The short scrubs (the last three kinds) and the SOF, DQT, DHT fault do turn other strip tests red (`strip`, `strip_digests` and the writer's unit tests among them), so these are gaps in the matrix, not in the whole suite.

**Gates:** `cargo fmt --check`, clippy on stable, the six test files with `DIAMOND_EXIF_REQUIRE_ORACLE=1`, `just validate`, `./scripts/gate-audit.sh`: all pass. The full suite was not run.

### Cost self-report

- **Tokens (total):** null; the orchestrator fills it from the harness report
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** harness report (held by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none by me
- **Follow-up work identified:** none beyond the punch list

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Whether a fault the library's own self-check refuses counts as caught. I counted it: the cell stops being measured and fails.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That the JPEG fixture has no frame header, so M4's "image" is the scan only.

3. **If you did this task again, what would you do differently?**
   — Keep one scratch copy per purpose. I first wrote the outputs out from a copy that held a fault at the time; a missing file showed it, and I repeated that check from a clean copy.
