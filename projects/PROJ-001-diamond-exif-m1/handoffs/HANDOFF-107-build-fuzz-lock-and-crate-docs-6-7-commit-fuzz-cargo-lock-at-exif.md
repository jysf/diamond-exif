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
  id: HANDOFF-107
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-03
  status: completed                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-043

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
  tokens_total: 105225             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 15
  branch: feat/spec-043-l1-l3
  pr: https://github.com/jysf/diamond-exif/pull/83
  completed_at: 2026-12-03               # YYYY-MM-DD
  notes: "Builder subagent; it cannot see its own token count, so the orchestrator recorded the harness figure (105,225)."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-03
---

# HANDOFF-107: SPEC-043 follow-up build, verify observations L1 to L3

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-043 back to `claude-sonnet-5-5` (implementer) for a short **build** round. The verify of PR #82 (HANDOFF-106) approved SPEC-043 at `5b6c363`, and jysf merged PR #82 (`d8c6ca1`). It also left three low-severity observations, L1 to L3, and jysf asked for them to be fixed before ship. This round fixes exactly those three and nothing else. The test changes in L1 and L2 go red first.

## Context the Receiving Agent Needs

### Read first

1. `AGENTS.md` §11, §12, §15 ("During build").
2. `guidance/toolchain-brief.md`, `guidance/constraints.yaml`.
3. `projects/PROJ-001-diamond-exif-m1/specs/SPEC-043-fuzz-lock-and-crate-docs-6-7-commit-fuzz-cargo-lock-at-exif.md` (AC1 to AC6).
4. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-106-*.md`, `## Handback`: the verifier's evidence for L1 to L3, including the mutants it tried.
5. The code:
   - `tests/release_layout.rs`: `fuzz_lock_problems` (about line 162), `red_proof_fuzz_lock_version_mismatch_is_rejected`, `fuzz_clippy_and_lint_fuzz_read_the_lock_locked` (about line 1015), and the helper `without_comments`;
   - `app.just`, the `lint-fuzz:` recipe;
   - `.github/workflows/ci.yml`, the fuzz clippy step (about line 97);
   - `src/lib.rs`, lines 10 to 12.

### The three fixes

**L1. The `--locked` text test can pass vacuously.** `fuzz_clippy_and_lint_fuzz_read_the_lock_locked` only checks that the CI line and the `lint-fuzz` recipe contain `--locked` somewhere. The verifier found three mutants that pass:
- `--locked` moved after ` -- ` on the CI line, where it is a clippy-driver argument, not a cargo one;
- `--locked` moved to the `printf` `clippy --version` probe line of the recipe;
- the flag removed from the recipe with a `# --locked` comment left behind.

Fix: for CI, `--locked` must appear in the cargo part of the fuzz clippy line, before ` -- `. For `app.just`:
- take the recipe's `cargo +stable clippy` invocation, the continuation lines from the one that starts it, excluding the `printf` probe;
- drop `#` comments;
- require `--locked` before ` -- ` there.

Keep the parsing simple and readable, in the file's existing style. Add a red-proof that runs the check on mutated copies of the real `ci.yml` and `app.just`: each of the three mutants above, plus dropping the flag outright, must be rejected. To get there, factor the check into a function that takes the two texts and returns problems, like `cargo_problems` and `fuzz_lock_problems` do. The green test and the red-proof must call that same function.

**L2. A duplicate `exif-core` entry after the real one passes.** `fuzz_lock_problems` takes the first `[[package]]` section named `exif-core`. Fix: require exactly one such section with the released version; zero or more than one is a problem that names the cause. Add the case to the red-proof: a second `exif-core` entry with version `0.0.0` appended after the real one must be rejected. Keep the existing cases.

**L3. The crate introduction overstates WebP.** `src/lib.rs` line 11 says "XMP, ICC, IPTC and the other regions are located and borrowed from the input". That reads as every container, but IPTC is located only in JPEG and, as a raw-profile text chunk, in PNG; not in WebP. Reword in doc comments only, so it is accurate per container. The verifier's suggested wording is "located wherever the container carries them"; you may be more specific if you check it against the code (`src/webp*`, `src/png*`). Do not add claims you have not checked.

### Constraints

- `test-before-implementation`: one red commit holding the new and changed tests, with L1 and L2 red on mutants and the guard functions not yet strict. Then a green commit. L3 is docs only and goes in the green commit.
- The `src/` diff is doc comments only. `app.just`, `ci.yml` and `fuzz/Cargo.lock` must not change: they are already correct. Only the tests that read them get stricter.
- `#![forbid(unsafe_code)]`; no new dependencies.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 for the oracle tests: run it, never read it, never pass `-m`.

### Housekeeping

- Commit on `feat/spec-043-l1-l3` (from `main` after the PR #82 merge; it holds this handoff), push, and open a PR against `main` naming HANDOFF-107, SPEC-043, STAGE-016 and PROJ-001; end its description with "🤖 Generated with [Claude Code](https://claude.com/claude-code)". Commit messages end with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>".
- `fuzz/Cargo.lock` is committed and correct. Do not change it, and leave it unmodified by your runs (`git status` clean at the end). Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it before you report. Leave no background processes.

## Expected Deliverables

- L1 to L3 fixed, red then green.
- Gates on 1.90.0:
  - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (no skips);
  - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
  - clippy on latest stable.
- In the handback:
  - the red and green SHAs;
  - for each mutant, red at the red commit and rejected at green;
  - the new `release_layout` test count;
  - the `src/` diff;
  - the L3 wording and what you checked it against;
  - gate results;
  - any deviation.

## Out of Scope

- Any change to `app.just`, `ci.yml`, `fuzz/Cargo.lock`, the library's behaviour, or anything outside L1 to L3.
- STAGE-016's other specs (SPEC-044 to SPEC-047).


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

- **Branch / PR:** `feat/spec-043-l1-l3`, PR: https://github.com/jysf/diamond-exif/pull/83
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** yes. Red `dc681d4`, green `afaf06a`. L1: new `fuzz_clippy_locked_problems(ci, just)` (green test and red-proof share it). L2: `fuzz_lock_problems` requires exactly one `exif-core` entry. L3: `src/lib.rs` crate intro reworded (doc comments only).
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Evidence (transcribed by the orchestrator from the builder's final report, after HANDOFF-108 punch item 3)

- **Red `dc681d4`:** two tests fail, `red_proof_fuzz_lock_version_mismatch_is_rejected` and `red_proof_fuzz_clippy_locked_check_rejects_mutants`. Mutants accepted at red, each rejected at green:
  - CI: `--locked` after ` -- `;
  - recipe: `--locked` after ` -- `;
  - recipe: `--locked` only on the `clippy --version` probe;
  - recipe: flag removed, trailing `# --locked` left behind;
  - recipe: flag removed, whole-line `# --locked` comment left behind.

  Already rejected at red (the old check caught them): the flag dropped outright from CI, and from the recipe. L2 at red: a second `exif-core` entry (`0.0.0`) appended after the real one was accepted (`[]`).
- **Green `afaf06a`:** `release_layout` has 37 tests, all passing (36 before, plus `red_proof_fuzz_clippy_locked_check_rejects_mutants`; the duplicate-entry case went into the existing lock red-proof).
- **`src/` diff:** doc comments in `src/lib.rs` only. "XMP, ICC, IPTC and the other regions are located and borrowed from the input, never decoded" became "The other regions are located and borrowed from the input, never decoded, and only where the container carries them: the JPEG, PNG and WebP readers locate XMP and ICC; IPTC is located in JPEG and, as a raw-profile text chunk, in PNG, but not in WebP; in TIFF such blocks are ordinary IFD entries."
- **L3 checked against:** `src/jpeg/metadata.rs` (`Region::Xmp`, `Icc`, `Iptc`), `src/png/metadata.rs` (`Xmp`, `Icc`, `RawProfile` with an `iptc` profile name), `src/webp/metadata.rs` (`Xmp`, `Icc`, no IPTC), and `src/audit/category.rs` (TIFF tags 0x02BC, 0x83BB, 0x8649).
- **Gates on 1.90.0, all exit 0:**
  - `just lint`, `lint-fuzz`, `lint-no-allow`, `forbid-unsafe`;
  - `just deny`, `deny-fuzz`;
  - `just doc`, `validate`, `cost-audit`, `cargo fmt --check`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 1,723 passed, 0 failed, no oracle skips;
  - `cargo +stable clippy --all-targets -- -D warnings` clean.

  `app.just`, `ci.yml` and `fuzz/Cargo.lock` unchanged; `git status` clean.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null (no count exposed to this agent; orchestrator records the harness figure)
- **Estimated USD:** null
- **Duration (minutes):** 15
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none. L3 wording also names TIFF (IFD entries) and PNG/WebP/JPEG per checked code.
- **Follow-up work identified:**
  - none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — none; the handoff was clear.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — none.

3. **If you did this task again, what would you do differently?**
   — I would check the container claims in the L3 wording first; my first draft said XMP and ICC in all four, which the code does not support for TIFF.
