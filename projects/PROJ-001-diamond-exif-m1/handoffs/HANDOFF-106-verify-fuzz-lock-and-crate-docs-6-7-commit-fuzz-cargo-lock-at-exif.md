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
  id: HANDOFF-106
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: pending                  # pending | accepted | completed | rejected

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

# HANDOFF-106: Fuzz lock and crate docs, verify

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-043 to an independent `claude-opus-5-5` verifier. One `claude-sonnet-5-5` run built it from HANDOFF-105: PR #82, with red commit `42c7bd3` and green commit `b591355`. You did not write this change, so review it cold.

The spec addresses findings #6 and #7 of an external review (STAGE-016):
- **#6:** `fuzz/Cargo.lock` recorded `exif-core 0.0.0`.
- **#7:** the crate introduction said the audit does not read PNG or WebP.

**What the builder reported:**
- The lock diff is one line, made with `cargo update -p exif-core`.
- There are three new layout tests. One of them, `fuzz_clippy_and_lint_fuzz_read_the_lock_locked`, is a deviation the builder added.
- CI fuzz clippy and `just lint-fuzz` now pass `--locked`.
- `just doc` and the CI `doc` job dropped `--lib`.
- The crate introduction was rewritten, and the `src/` diff is `//!` lines only.
- The red-proof `red_proof_fuzz_lock_version_mismatch_is_rejected` is green at the red commit by construction.
- The fuzz smoke step (`cargo fuzz run`) was left unlocked.

**Read first:**
- `AGENTS.md` §12 and §15 "During verify".
- `guidance/toolchain-brief.md`.
- SPEC-043: Design measurements, Outputs, AC1 to AC6, Failing Tests and Non-Goals.
- HANDOFF-105: the build brief and its handback.
- STAGE-016 Design Notes, items 6 and 7.

**The change:** `git diff origin/main origin/feat/spec-043-fuzz-lock-docs` (PR #82).

## What to establish (evidence for each, not opinion)

1. **AC1, the lock.**
   - In a fresh clone of the PR tip under `/private/tmp/claude-501/spec043-verify/`, run `cargo check --locked --manifest-path fuzz/Cargo.toml --all-targets` on 1.90.0 and on stable.
   - Confirm the lock diff against `origin/main` is exactly one line.
   - Confirm that a `cargo +stable clippy --locked` on the fuzz graph leaves the lock byte-identical.
2. **AC2, the guard.**
   - Read the new tests. Confirm that the green test and the red-proof call the same check function on the real files.
   - Try mutants on scratch copies:
     - a second `exif-core` package entry in the lock;
     - the version line moved under a different `[[package]]`;
     - `Cargo.toml` bumped while the fuzz lock is not.
   - For each, say whether the guard goes red, and whether it should.
   - Judge the red-proof that is green at red. Is the real-lock test enough to show red?
3. **AC3, `--locked`.**
   - Confirm that the stale lock makes `just lint-fuzz` fail. Put the old lock in a scratch clone to test this.
   - Check whether the `--locked` test can pass vacuously: for example, if it only greps for `--locked` anywhere in `ci.yml`.
   - Judge the builder's choice to leave the fuzz smoke step unlocked: does `cargo fuzz run` read `fuzz/Cargo.lock`, and could a stale lock break CI there?
4. **AC4, docs.**
   - Run `just doc` on 1.90.0 and stable.
   - Confirm that every intra-doc link in the new introduction resolves to the intended item. Open the generated `target/doc/exif_core/index.html`.
   - Check every claim in the introduction against the code, and flag anything overstated. In particular:
     - "every output is checked before it is returned": `strip` and `sanitize` for all four containers;
     - "XMP, ICC, IPTC and the other regions are located": IPTC in PNG and WebP;
     - "five presets in `policy`";
     - `jpeg::read`.
   - Confirm the `src/` diff is doc comments only.
5. **AC5.** Confirm that the script comment and the toolchain-brief line are accurate.
6. **AC6, gates on 1.90.0.** Run each of these:
   - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`;
   - `just deny`, `just deny-fuzz`, `just doc`;
   - `just validate`, `just cost-audit`;
   - `cargo fmt --check` on both graphs;
   - `cargo test --test release_layout`.

   Also run clippy on stable for both graphs, and confirm `git status` is clean afterwards. Report PR #82's CI at the tip.
7. **Red commit.** Judge whether `42c7bd3` meets `test-before-implementation`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Give scratch copies their own `CARGO_TARGET_DIR`s.
- `fuzz/Cargo.lock` is now committed. Do not restore it. If a run changes it, that is a finding.
- Never pass `-m` to ExifTool. Never commit `decisions/INDEX.md`. Never `git stash` bare.
- Work on your own branch, `claude/spec-043-verify`, from the PR tip. Commit only this handoff's handback, push it, then switch the worktree back to `feat/spec-043-fuzz-lock-docs`.
- Leave no background processes.

## Expected Deliverables

Write exactly ONE verdict in `## Handback`, with evidence for each item:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

## Out of Scope

- Fixing anything: report only.
- The other STAGE-016 findings.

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
