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
  id: HANDOFF-264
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
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/oracle-matrix
  pr: https://github.com/jysf/diamond-exif/pull/143
  completed_at: 2027-01-01               # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are left null for the orchestrator, as the handoff says."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-264: The oracle matrix, every read and strip cell measured against ExifTool (SPEC-093) (verify)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-093 to an independent Opus subagent for **verify**. You did not design or build it. Return exactly one verdict: ✅ approved, ⚠ punch list, or ❌ rejected.

The matrix is the evidence that the release's read and strip claims hold. The harm to look for is a matrix that passes while a strip leaves private data, loses data it must keep, or changes the image; and a cell that looks measured but is not.

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`, branch `spec/oracle-matrix`, draft PR 143. Use absolute paths; never `cd` to the main repository. Change nothing in it but this handoff; experiment in a copy under your scratch directory.
- **Read first:** `AGENTS.md`; the whole spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-093-the-oracle-matrix-test-every-read-and-strip-cell-tied-to-evi.md`, with "Changed at build / verify"; `tests/oracle_matrix.rs`, `tests/support/matrix_records.rs`, `tests/support/matrix_shapes.rs`; `git diff origin/main...HEAD --stat`. HANDOFF-262's handback is the builder's claim, not evidence. HANDOFF-263 returned a punch list with two required items; its handback and "Changed at build / verify" say what they were. The architect fixed them, and nobody else has reviewed the fixes.

## What to check

0. **The punch list is closed.** Put both faults back into a scratch copy of the library (only the first 4 bytes of each removed value zeroed; DQT, SOF0 and DHT deleted under `everything`), re-record, and see the judges fail. Read `pieces`, `image_region` and the new tests for a rule that cannot fail or a skipped case that matters.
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
- Scratch files go under `/private/tmp/claude-501/spec093-verify2/`.

## Out of Scope

- Fixing anything, dispatching a workflow, pushing any other branch or a tag, opening, readying or merging a PR.
- `decisions/INDEX.md`, `fuzz/Cargo.lock`, a bare `git stash`, and stopping any process you did not start. Stop every process you start.

Fill in the handback here, commit it as `docs(spec-093): HANDOFF-264 verify`, and push. End the commit with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line naming the model you ran as. Leave `tokens_total` and `duration_minutes` null; the orchestrator fills them from the harness report.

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
- **All acceptance criteria met?** AC8 not in full: the partial-value rule does not hold for the latitude. The others yes.
- **Verdict:** ⚠ PUNCH LIST (at `2277c8a8`), one required item

The unmodified library is clean in every cell. Both faults of HANDOFF-263 are now caught after a re-record: the 4-byte scrub by M7, the lost DQT, SOF0 and DHT by M4. The required item is what is left of the first one.

**Must change**

1. **M7 does not see a latitude that is only partly zeroed.** `tests/support/matrix_records.rs:933-943`, `pieces`: a run of 8 bytes counts only with 4 different bytes in it. The fixture's latitude is 10/1 0/1 0/1 (`tests/support/matrix_shapes.rs:109`), and no run of it has more than 3, so only the whole 24 bytes are searched for. I made the library zero only the last 8 of them. All 46 matrix tests passed after a re-record, and 47 of the 65 outputs, every `gps` output among them, still held `0a 00 00 00 01 00 00 00 00 00 00 00 01 00 00 00`: the degrees and the minutes. Leaving the first 8, the first 12 or the last 4 bytes passes too, and so does zeroing only the first 4 or 12. The latitude and its reference are all that the `gps` preset removes, so no `gps` cell judges a partial scrub. The red proof leaves the latitude out (`tests/oracle_matrix.rs:997-1000`, "Of a coordinate nothing telling is left then"), which is true only when the start is what was zeroed. SPEC-093's M7 ("no piece of it may be left"), the CHANGELOG entry ("whole and in pieces") and the module comment (`tests/oracle_matrix.rs:18-21`) say more than the test does.
   What is needed: a latitude zeroed from either end but not wholly goes red, with a red proof for both ends. The degrees `0a 00 00 00 01 00 00 00` are in none of the 65 unmodified outputs, so that rational can be a piece today. Minutes and seconds of 0/1 can never be told from other bytes: give them non-zero values and re-record, or state that limit.

**May change**

2. The freed tail of a rewritten IFD table is not judged. With the deleted 12-byte entries left there, only the digest differs. No value of these fixtures lies inline in a deleted IFD0 or ExifIFD entry, so nothing private was left here, but an artist of up to 3 letters would be. One short inline value in the fixture would cover it.
3. Carrier order is seen only by the digest: `iCCP` moved after `IDAT` in a PNG (not allowed there; a decoder may ignore the profile), `VP8L` after `EXIF` in a WebP, the Exif segment after the tables in a JPEG. The writer moves nothing today.
4. Remains shorter than a run pass: the first 3 or last 4 bytes of each value, or the first 7 of the thumbnail. That is the stated granularity.

Items 1 and 2 do turn other tests red (`write::exif` unit tests, `strip`, `strip_digests`), so these are gaps in the matrix, not in the whole suite.

| AC | My evidence |
|---|---|
| 1 | Passes: 108 cells, 18 / 45 / 20 / 10 / 15. A DNG with C2PA, and HEIC, made to return `Ok`: red |
| 2 | Passes. My own ExifTool run over the 18 written-out inputs: 11 values right in each, its own condition and no other, no warning |
| 3 | Passes; the faults below turn M3 and M4 red in each container |
| 4 | Passes: 18 / 8 / 4, with both pin faults in `red_m5_...` |
| 5 | Passes: 25 refused, by variant and reason |
| 6 | Live re-record gives the same text. Without ExifTool: `SKIP` and pass; with `DIAMOND_EXIF_REQUIRE_ORACLE=1`: `records_reproduce_live` fails |
| 7 | Nine rules or list entries broken one at a time in the test code (pieces, JPEG tables, PNG CRC, PNG chunks, RIFF size, TIFF length, two of M7's entries, one of M3's): each red, for its own reason |
| 8 | Whole values: passes. Pieces: not for the latitude, finding 1 |

`git diff origin/main...HEAD -- src fuzz Cargo.toml Cargo.lock` is empty. The hand-typed lists agree with `src/policy.rs` and DEC-008 (with its `Rights` amendment); none is derived from the library.

**Faults injected** (scratch copy; the column is what fails after a re-record)

| Fault | Caught by |
|---|---|
| Scrub: only the first 4 bytes of each value zeroed (HANDOFF-263) | M7 |
| Scrub: first 4, or last 5, bytes of each value left | M7 |
| Scrub: first 3, or last 4, bytes of each value left | digest only |
| Scrub: latitude not zeroed at all | M7 |
| Scrub: latitude's first 8, 12 or 16 bytes or last 4 left, or only its first 4 or 12 zeroed | digest only |
| Scrub: thumbnail, only the first 8 bytes zeroed / first 7 left | M7 / digest only |
| Scrub: TIFF profile, first 16, last 16 or first half left | M7 |
| Removed IFD tables not zeroed, or only their first 2 bytes | M7 |
| Deleted entries left in the freed tail of a table (two forms) | digest only |
| Kept ISO changed to 201 / kept copyright changed | M3, M5 / M3, M5, M7 |
| JPEG: DQT, SOF0, DHT removed under `everything` (HANDOFF-263) | M4, M3, M5 |
| JPEG: DHT alone removed / one DQT byte changed | M4 |
| JPEG: unknown APP5 added / the serial as UTF-16 in an APP5 | M3, M5 |
| JPEG: `everything` returns the input | M3, M5, M7 |
| JPEG: Exif segment moved after the tables | digest only |
| PNG: thumbnail offset in `eXIf` off by one | M2, M3, M5 |
| PNG: wrong `IEND` CRC / `IHDR` colour type changed | M4 / M3, M4, M5 |
| PNG: `iCCP` moved after `IDAT` | digest only |
| WebP: stale RIFF size | M4 |
| WebP: unknown chunk added (two forms) / canvas changed / `VP8X` dropped | M3, M5 |
| WebP: `VP8L` moved to the end | digest only |
| TIFF, DNG: 8 zero bytes appended | M4 |
| TIFF, DNG: `StripOffsets` off by one / bytes written into the zeroed space | M3, M4, M5 / M3, M5 |
| DNG: a strip byte changed / DNGVersion's type changed | M3, M4, M5 / M3, M5 |
| DNG with C2PA, and HEIC, return `Ok` | M6, the cell check, M3, M7 and others |

**Documents:** the README row, design §8 and the CHANGELOG entry state the limits (IFD1 thumbnail, damaged files, TIFF and DNG with C2PA refused). Only "in pieces" claims too much, finding 1.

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
   — Nothing in them. My own fault runner first ran no test at all and so showed every fault as passing; I saw it because the digest test was green too, and ran everything again.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That a fixture value must be recognisable in part, not only whole. Zeros and ones in a coordinate are not.

3. **If you did this task again, what would you do differently?**
   — Start with a fault that must be caught, so that a broken runner shows at once.
