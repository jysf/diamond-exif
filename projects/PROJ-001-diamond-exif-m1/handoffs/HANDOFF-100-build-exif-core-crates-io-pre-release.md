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
  id: HANDOFF-100
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-03
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-042

project:
  id: PROJ-001
  stage: STAGE-015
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

# HANDOFF-100: exif-core crates.io pre-release (Phase 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-042 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in **one part**: AC1 to AC8, the reversible **Phase 1** of a release, ending with every gate green and the PR opened.

**You do not publish anything.** Never run `cargo publish` without `--dry-run`, never create or push a tag, never log in to crates.io, never read or handle a token. Phase 2 (the tag and the publish) is jysf's, after your PR merges.

The design is done. **DEC-024** is normative. Before you start, check DEC-024's `status:` says `accepted`. If it still says `proposed`, stop and report. If a measurement in the spec does not reproduce (the package list, the three rustdoc warnings), add a question to `guidance/questions.yaml`, stop and report; do not edit DEC-024 to fit.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §11, §12, §13, §15 ("During build") and "During ship".
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-042-exif-core-crates-io-pre-release.md`**: the source of truth. Context, Release Scope, Decisions, Inputs, Outputs, Release Pre-Flight, AC1 to AC8, Failing Tests, Non-Goals, Notes.
4. `decisions/DEC-024-*.md`, then `decisions/DEC-016-*.md` (the binary release this extends; item 2 is what DEC-024 amends).
5. `Cargo.toml`, `tests/release_layout.rs` (how the current guard and its red-proofs work: `cargo_problems`, `mutated`), `.github/workflows/release.yml` (the notes extraction at "release notes from the CHANGELOG section"; you do **not** change this file), `.github/workflows/ci.yml`, `app.just`.
6. The three rustdoc warning sites: `src/report/mod.rs:20`, `src/audit/preview.rs:116`, `src/lib.rs:6`. Reproduce them first with `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --lib`.
7. `projects/PROJ-001-diamond-exif-m1/specs/done/SPEC-024-*.md` for how the last release spec filled its pre-flight.

### Decisions that apply

- `DEC-024`: version `0.2.0-alpha.1`; one tag for both channels (`release.yml` unchanged); jysf publishes locally; `publish = ["crates-io"]` guarded by the layout test; metadata; nothing stable; rollback by yank.
- `DEC-016`: the binary release process, unchanged apart from item 2.

### Constraints that apply

- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty.
- `#![forbid(unsafe_code)]`; no behaviour change in `src/` (doc comments only).
- `test-before-implementation`: the red commit holds the new layout tests (and `just doc` red on the tree).

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. CI's clippy runs on **latest stable**: run clippy on both.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 for the oracle tests: run it, never read it, **never pass `-m`**.
- Scratch work (the clean clone, the consumer crate) goes under `/private/tmp/claude-501/spec042-build/`, each with its own `CARGO_TARGET_DIR`.

### Housekeeping

- Commit on `feat/spec-042-exif-core-prerelease` (it holds the frame and design commits), push, and open the PR against `main`.
- Restore `fuzz/Cargo.lock` if a run changes it. Never commit `decisions/INDEX.md`. Never `git stash` bare.
- Run anything over about 2 minutes in the background, and **wait for it to finish (or stop it) before you report**. Leave no background processes.

## Expected Deliverables

- AC1 to AC8 met, red then green.
- **The PR** against `main`; its description names HANDOFF-100, SPEC-042, STAGE-015, PROJ-001, DEC-024, and says plainly that nothing was published or tagged.
- **In the handback:**
  - the red and green SHAs;
  - the AC2 red-proof results;
  - the AC3 evidence (`just doc` red before, green after, red with a reintroduced broken link) and the `src/` diff confirming doc comments only;
  - the AC4 package list (file count, compressed size) and the `cargo publish --locked --dry-run` result from a clean clone;
  - the AC5 consumer-smoke output (which fixture, which assertions);
  - the AC6 notes extraction output (first and last lines);
  - each pre-flight item you could verify `[now]`, with evidence, and which stay `[cut]`;
  - any deviation.

## Out of Scope

- The publish, the tag, any crates.io login or token (Phase 2, jysf).
- Any change to `.github/workflows/release.yml`.
- Trusted Publishing, `non_exhaustive` changes, splitting the bin, any library or CLI behaviour change, STAGE-014.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block above AND the `## Handback` section below.** Leave `tokens_total` null: the delegated run cannot see its own spend, so the orchestrator records the harness figure. Say so in `notes`.

**On success:**
1. Fill the `handback:` front-matter, with `tokens_total: null` and a note.
2. Fill the `## Handback` section. The reflection is part of it.
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open the PR.

**If you cannot complete the task:**
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected` and `handback.status` → `blocked`.
3. Set the spec's `task.blocked: true`, and add a question to `/guidance/questions.yaml`.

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
