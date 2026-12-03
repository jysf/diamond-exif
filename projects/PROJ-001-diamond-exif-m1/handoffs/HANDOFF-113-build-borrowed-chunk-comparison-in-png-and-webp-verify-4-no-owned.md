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
  id: HANDOFF-113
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
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 175633             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: feat/spec-045-borrowed-verify
  pr: null
  completed_at: 2026-12-03               # YYYY-MM-DD
  notes: "One part, one subagent (claude-sonnet-5-5); it has no token counter, so the orchestrator recorded the harness figure: 175,633 tokens, 64 tool calls, 907 s. PR #85, red 2a0b863, green 7c0db97."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-03
---

# HANDOFF-113: Borrowed chunk comparison in PNG and WebP verify (#4), build

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-045 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in one part: AC1 to AC6, ending with every gate green and the PR opened.

The design is done and measured, and a prototype in a scratch tree confirmed the target. The spec is the source of truth. If a measurement does not reproduce (about 4.05× today, about 2.05× with borrowed comparisons), stop and report; do not change the design to fit. No decision record is needed: DEC-021 clause 6 and DEC-022 clause 9 keep their meaning.

**Branch base.** This branch, `feat/spec-045-borrowed-verify`, is stacked on SPEC-044's branch: PR #84 may not be merged yet, and SPEC-045 depends on it. Open the PR against `main` anyway. Its diff will include SPEC-044's commits until #84 merges; say so in the PR description.

## Context the Receiving Agent Needs

### Read first, in this order

1. `AGENTS.md` §11, §12, §13, §15 ("During build" and "During ship", for the CHANGELOG rule).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-045-borrowed-chunk-comparison-in-png-and-webp-verify-4-no-owned.md`**: Design measurements, Design, Inputs, Outputs, AC1 to AC6, Failing Tests, Non-Goals, Notes for the Implementer.
4. `decisions/DEC-021-*.md` clause 6 and `decisions/DEC-022-*.md` clause 9: the self-checks whose meaning must not change.
5. The code named under the spec's Inputs. In particular:
   - `src/write/verify.rs` (`verify_png`, `verify_webp`);
   - `src/write/verify_tests.rs` (the PNG helpers);
   - `tests/support/cli_tree.rs` (`peak_from`, `run_measured`, `skip`);
   - `tests/support/tools.rs:600` onward (the self-spawning child test).
6. The probe: `/private/tmp/claude-501/spec045-design/probe/src/f4.rs` (the in-place input builders) and the prototype diff in `/private/tmp/claude-501/spec045-design/tree/src/write/verify.rs`. Compare the latter with the repo's; it is a sketch, not code to copy. Copy the probe into your own scratch directory and do not edit the original.

### Order of work

1. **Red commit.**
   - It holds `tests/strip_memory.rs` and the AC2 unit tests.
   - Show both memory tests red, at about 4.05×.
   - Show the AC2 guards green on the unchanged verifier.
2. **Prove the guards.** In a scratch copy, plant each fault the spec names, and record which AC2 test catches which:
   - a WebP comparison that ignores the flag byte entirely;
   - one that drops the sequence-length check;
   - one that masks every `VP8X` regardless of its data length;
   - a PNG comparison that drops a chunk.
3. **Release "before" figures** with the copied probe at the red commit: 12, 50 and 100 MiB, PNG and WebP, the median of 3 runs.
4. **Green commit(s).** The borrowed comparisons in `verify.rs`, and the CHANGELOG entry.
5. **Release "after" figures,** the same runs at green.
6. Gates, push, PR.

### Constraints

- `test-before-implementation`: the red commit first, as above.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty.
- `#![forbid(unsafe_code)]`, and the five-lint deny set in `src/`.
- Do not re-bless `tests/golden/strip-digests.txt`. A changed digest is a finding to report.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. CI's clippy runs on latest stable: run clippy on both.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 for the oracle tests: run it, never read it, **never pass `-m`**.
- Scratch work (the probe copy, the planted-fault copies) goes under `/private/tmp/claude-501/spec045-build/`, with its own `CARGO_TARGET_DIR`s.

### Housekeeping

- Commit on `feat/spec-045-borrowed-verify` (it holds the design commit), push, and open the PR against `main`. Its description names HANDOFF-113, SPEC-045, STAGE-016, PROJ-001, DEC-021 and DEC-022, and notes the stacking on PR #84. It ends with "🤖 Generated with [Claude Code](https://claude.com/claude-code)".
- Commit messages end with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>". Never merge the PR.
- `fuzz/Cargo.lock` is committed and read `--locked`. Leave it unmodified by your runs. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background, and wait for it to finish before you report. Leave no background processes.

## Expected Deliverables

Write all of this into this file's `## Handback`, not only into your final message:
- the red and green SHAs;
- **red evidence:** both memory tests' peak ratio at red, and the AC2 guards green at red;
- **the planted-fault table:** fault → the test that caught it;
- **the release table, before and after:** PNG and WebP at 12, 50 and 100 MiB, medians of 3;
- the debug ratios of the two memory tests at green;
- **AC3:** the digest file unchanged;
- **AC4:** the comparison code in `verify_png` and `verify_webp`;
- the CHANGELOG text;
- **gate results,** including the two 60 s fuzz smokes and `DIAMOND_EXIF_REQUIRE_CLI_FS=1`;
- any deviation.

## Out of Scope

- Everything under the spec's Non-Goals.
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

- **Branch / PR:** feat/spec-045-borrowed-verify (stacked on PR #84); PR URL in the final report.
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** yes (see evidence below).

**SHAs.** Red `2a0b863`; green `7c0db97`.

**Red evidence (debug, 32 MiB input).** `png_strip_peak_memory_is_about_twice_the_input` 4.10x (137,412,608 B), `webp_...` 4.09x (137,281,536 B): both red. All 7 new verify unit tests (6 WebP, 1 PNG) green on the unchanged verifier.

**Planted faults** (scratch copy of the red tree, `cargo test --lib write::verify::tests`):

| Fault | Caught by |
|---|---|
| WebP comparison zeroes the VP8X flag byte (ignores it entirely) | `webp_a_changed_vp8x_flag_bit_outside_the_three_fails_check_scan` |
| WebP comparison drops the sequence-length check (zip) | `webp_an_extra_or_a_missing_kept_chunk_fails_check_scan` |
| WebP masks every VP8X regardless of data length | `webp_a_vp8x_without_a_flag_byte_is_compared_whole` |
| PNG comparison drops the IDAT chunk | `png_a_changed_image_chunk_fails_check_scan` |
| PNG comparison drops the length check (zip) | `png_an_input_without_iend_and_an_output_with_it_fails_check_scan` and `png_a_chunk_after_iend_replaced_by_one_of_the_same_length_fails_check_scan` (added in HANDOFF-115). **Corrected 2026-12-03:** this row first read "NOT caught: equivalent mutant"; HANDOFF-114 showed it is not equivalent (a missing `IEND`, or a chunk after `IEND` swapped for one of the same length, leaves one kept sequence a prefix of the other). |
| WebP header-word comparison removed | NOT caught: dead check. `Webp::parse` rejects any non-`RIFF`/`WEBP` header, so a changed word yields `Check::Walk` before check (c). AC2 (vi) therefore asserts `Walk`, not `Scan`. |

**Release peak resident memory, median of 3** (probe copy, `/usr/bin/time -l`):

| Input | Before | After |
|---|---|---|
| PNG 12 MiB | 52.3 MB (4.16x) | 27.1 MB (2.15x) |
| PNG 50 MiB | 211.7 MB (4.04x) | 106.8 MB (2.04x) |
| PNG 100 MiB | 421.4 MB (4.02x) | 211.6 MB (2.02x) |
| WebP 12 MiB | 52.2 MB (4.15x) | 27.0 MB (2.15x) |
| WebP 50 MiB | 211.6 MB (4.04x) | 106.7 MB (2.04x) |
| WebP 100 MiB | 421.3 MB (4.02x) | 211.6 MB (2.02x) |

**Debug ratios at green:** PNG 2.09x (70,172,672 B), WebP 2.09x (70,107,136 B); both tests pass (limit 2.5x).

**AC3:** `git diff 2a0b863 HEAD -- tests/golden/` is empty; `strip_digests` passes.

**AC4:** `verify_png` compares `png_kept(&cin).eq(png_kept(&cout))`, an iterator of borrowed `&[u8]`. `verify_webp` compares the RIFF words with `get` against `get`, and the kept chunks pairwise through `webp_same_chunk` (borrowed; VP8X with flag byte on both sides: same frame length, bytes equal except offset 8, offset 8 equal under the 3-bit mask; any other pair byte-equal; same count). No `to_vec`, `to_owned`, `clone` or `Vec<Vec<u8>>` remains in either function.

**CHANGELOG** (`[Unreleased]` / Changed): entry "A PNG or WebP strip no longer copies the image data to verify it (SPEC-045, review finding #4)" with the 50 and 100 MiB medians above.

**Gates (all green at `7c0db97`):** `just lint` (fmt, fuzz/shared fmt, clippy -D warnings, 1.90.0), clippy on latest stable (1.100.1), `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`, `just doc`, `just validate`, `just cost-audit`; `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` exit 0, no FAILED, no SKIP; 60 s smokes `rewrite_png` (430,244 runs) and `rewrite_webp` (930,243 runs), clean. `fuzz/Cargo.lock` unmodified.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null: the orchestrator records the harness figure
- **Estimated USD:** null
- **Duration (minutes):** about 60
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - AC2 (vi) asserts `Check::Walk`, not `Scan`: the walk refuses a changed `WEBP` word first (the words comparison is unreachable).
  - `peak_from` in `tests/support/cli_tree.rs` made `pub` (sole change there).
  - PNG zip-without-length-check mutant is equivalent; recorded above.
- **Follow-up work identified:**
  - The WebP header-words comparison is dead code given the walk; could be removed in a later cleanup.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking; the spec's AC2 (vi) and the fault list assumed reachable checks that are not.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Test-guard planted faults should be checked for equivalence before being listed.

3. **If you did this task again, what would you do differently?**
   — Plant faults first in the design to find equivalent mutants.
