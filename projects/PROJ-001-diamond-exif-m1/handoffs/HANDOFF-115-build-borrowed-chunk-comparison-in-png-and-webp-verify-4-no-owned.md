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
  id: HANDOFF-115
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-03
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-045

project:
  id: PROJ-001
  stage: STAGE-016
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
  status: completed
  agent: claude-sonnet-5-5
  verdict: null
  basis: agent-result
  tokens_total: null               # no counter in this subagent; the orchestrator records the harness figure
  estimated_usd: null
  duration_minutes: 40
  branch: feat/spec-045-borrowed-verify
  pr: 85
  completed_at: 2026-12-03
  notes: "Tests only, no library change. tokens_total is null because the subagent has no token counter; the orchestrator records the harness figure."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-115: SPEC-045 punch-list build, HANDOFF-114 items 1 and 2

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-045 back to `claude-sonnet-5-5` (implementer) for a punch-list round on `feat/spec-045-borrowed-verify` (PR #85). The verify (HANDOFF-114) found the library change correct, with zero disagreements against the old comparison over every seed and about 52 million `VP8X` pairs. It found two test gaps, and jysf asked for a builder round and a re-verify. Both fixes are tests in `src/write/verify_tests.rs`. **No library code changes.**

## Context the Receiving Agent Needs

### Read first

1. `AGENTS.md` §15 ("During build").
2. `guidance/toolchain-brief.md`.
3. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-114-*.md`, `## Handback`: the two punch items, with the verifier's exact inputs and mutants.
4. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-113-*.md`, `## Handback`: your earlier fault table, which item 1 corrects.
5. `src/write/verify_tests.rs`: the PNG helpers (`png_chunk`, `png`, `png_idat`, `png_iend`, `png_text`, `verify_png`, `rm`), `png_an_extra_or_a_missing_kept_chunk_fails_check_scan` (line 740), and the WebP helpers and tests (line 771 onward).
6. `src/write/verify.rs`: `png_chunks`, `png_kept`, `verify_png` check (c), and `webp_same_chunk`.

### The two fixes

**Item 1 (M). The PNG length check is not an equivalent mutant.**

Add two cases to `png_an_extra_or_a_missing_kept_chunk_fails_check_scan` (or beside it, as named tests). Both run under `Authorship`, with `removed = []`, and both must return `Err(Check::Scan)` from the real verifier:
- **(a) Missing `IEND`:** the input is `png(&[png_idat()])`, with no `IEND`; the output is the same plus `png_iend()`.
- **(b) A chunk after `IEND`:** an `Author` `tEXt` after `IEND`, replaced in the output by a `zzZZ` chunk of the same length, so the trailer byte count is unchanged and check (b) passes.

Use the verifier's exact constructions from HANDOFF-114. If one does not reach check (c) as described (for example, an earlier check refuses it first), stop and report what it returns; do not bend the assertion.

**Item 2 (L). An input-side-only `VP8X` flag mask is caught by no `verify_webp` unit test.**

Add a `verify_webp` unit test where one of the three flag bits is legitimately kept on both sides. The verifier's suggestion: an `XMP ` chunk kept under `Gps`, with the `VP8X` XMP bit set on both sides, the identity strip of a file with nothing to remove, or a removal of something else. It must pass with the real verifier.

### Red and green

This round adds guards to a correct verifier, so the "red" is shown against planted faults in a scratch copy, as in HANDOFF-113:
- **Plant A:** `png_kept(&cin).zip(png_kept(&cout)).all(|(a, b)| a == b)` in place of `.eq(..)`. Both item 1 cases must fail under it, and pass with the real code.
- **Plant B:** mask the `VP8X` flag byte on the input side only. The item 2 test must fail under it, and pass with the real code.

Commit the tests in one commit (`test(spec-045): ...`). The red evidence is the planted-fault runs, recorded in the handback. Then add a docs commit with the handback.

Also correct HANDOFF-113's fault table: the "PNG comparison drops the length check" row said "equivalent mutant"; it now names the tests that catch it. Edit that one row, and note the correction and its date beside it.

### Constraints

- Only `src/write/verify_tests.rs` and the handoff files change. `src/write/verify.rs` and every other library file stay byte-identical. Check with `git diff --stat`.
- Do not re-bless `tests/golden/strip-digests.txt`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, never pass `-m`.
- Scratch (the planted-fault copies) under `/private/tmp/claude-501/spec045-build2/`, with its own `CARGO_TARGET_DIR`.

### Housekeeping

- Commit on `feat/spec-045-borrowed-verify` and push; PR #85 picks it up.
- Commit messages end with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>".
- Never merge the PR. Leave `fuzz/Cargo.lock` unmodified, and `git status` clean at the end. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it before you report. Leave no background processes.

## Expected Deliverables

Write all of this into this file's `## Handback`:
- the commit SHAs;
- **for each new case:** the real verifier's result, and its result under Plant A or Plant B;
- the corrected HANDOFF-113 row;
- the `verify_tests` count;
- `git diff --stat` for the round;
- **gate results:**
  - `just lint`, `just lint-no-allow`, `just forbid-unsafe`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips);
  - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
  - clippy on latest stable;
- any deviation.

## Out of Scope

- Any library change.
- The README (PR #86).
- SPEC-046 and SPEC-047.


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

- **Branch / PR:** `feat/spec-045-borrowed-verify`, PR #85 (not merged).
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** yes. Both punch items are closed by tests; no library file changed.
- **Commits:** `e86675d` (`test(spec-045)`: the three tests, plus the HANDOFF-113 row correction left for the docs commit below); the docs commit with this handback follows it on the branch.

**Per-case results** (`cargo test --lib write::verify`; both PNG constructions reach check (c) as HANDOFF-114 described, and the real verifier returns `Err(Check::Scan)` for each):

| Test | Real verifier | Planted fault |
|---|---|---|
| `png_an_input_without_iend_and_an_output_with_it_fails_check_scan` (item 1a: input `png(&[idat])`, output `png(&[idat, iend])`, Authorship, no removals) | pass (`Err(Scan)` asserted) | Plant A (`.zip(..).all(..)` for `.eq(..)`): FAILED |
| `png_a_chunk_after_iend_replaced_by_one_of_the_same_length_fails_check_scan` (item 1b: `Author` tEXt after `IEND` swapped for a `zzZZ` chunk of the same data length) | pass (`Err(Scan)` asserted) | Plant A: FAILED |
| `webp_a_kept_flag_bit_is_the_same_on_both_sides` (item 2: `VP8X` with XMP and alpha bits, `XMP ` chunk kept under `Gps`, identity strip, `Ok(())` asserted) | pass | Plant B (`masked(a) == b.2.get(FLAGS_AT).copied()`, input side masked only): FAILED |

Plant A: 35 passed, 2 failed (exactly the two PNG cases). Plant B: 36 passed, 1 failed (exactly the WebP case). Real code: 37 passed, 0 failed. The plants were applied to a scratch copy at `/private/tmp/claude-501/spec045-build2/wt`; the repo's `src/write/verify.rs` is byte-identical to HEAD~1 (`git diff --stat` on `src` shows only `verify_tests.rs`). Plants were rerun with a fresh `CARGO_TARGET_DIR` for the final numbers above.

**`write::verify` test count:** 37 (34 before, plus these 3). The full `cargo test` run is 1743 passed, 0 failed.

**Corrected HANDOFF-113 row** (one row edited, dated 2026-12-03):

`| PNG comparison drops the length check (zip) | png_an_input_without_iend_and_an_output_with_it_fails_check_scan and png_a_chunk_after_iend_replaced_by_one_of_the_same_length_fails_check_scan (added in HANDOFF-115). Corrected 2026-12-03: this row first read "NOT caught: equivalent mutant"; HANDOFF-114 showed it is not equivalent (a missing IEND, or a chunk after IEND swapped for one of the same length, leaves one kept sequence a prefix of the other). |`

**`git diff --stat` for the round (code commit):** `src/write/verify_tests.rs | 46 ++++++` (1 file, 46 insertions). The docs commit changes only the HANDOFF-113 row and this file.

**Gates** (rustc 1.90.0 pinned; all green):
- `just lint` exit 0; `just lint-no-allow` exit 0; `just forbid-unsafe` exit 0.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`: exit 0, 1743 passed, 0 failed. The 26 "ignored" are one standing `#[ignore]` in each of 26 integration binaries, unchanged by this round; no test reported a skip.
- `just doc` exit 0; `just validate` exit 0 (48 artifacts, 211 parsed); `just cost-audit` exit 0; `cargo fmt --check` exit 0.
- `cargo clippy --all-targets -- -D warnings` on latest stable (1.98.0): clean.

### Cost self-report

- **Tokens (total):** null. This subagent has no token counter; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 40
- **Source of the number:** none available to the subagent

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - First attempt at the gates ran with a shared `CARGO_TARGET_DIR` between the repo and the scratch copy and failed the WebP test once (`Err(Scan)`): cargo reused a stale artifact built with Plant B. A fresh target directory gave the correct pass, and every number above comes from fresh or separate target directories. Lesson: give the scratch copy its own `CARGO_TARGET_DIR`, not just its own directory.
  - Item 1 is two named tests, not two cases inside the existing test.
- **Follow-up work identified:** none.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?** Nothing material. The verifier's exact constructions were enough. The "same 8 data bytes" for case (b) did not match the 9-byte `tEXt` data; I built the `zzZZ` chunk from the `tEXt` chunk's own data length, which keeps the frame length equal.
2. **Was there a constraint or decision that should have been listed but wasn't?** The scratch copy needs its own `CARGO_TARGET_DIR` separate from the repo's; the handoff said "its own" and I reused one across both.
3. **If you did this task again, what would you do differently?** Use a distinct target directory for the repo gates and for each plant from the start, and write the two PNG cases as separate tests before the first run.
