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
  id: HANDOFF-129
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-06
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-048

project:
  id: PROJ-001
  stage: STAGE-017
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

# HANDOFF-129: exif-core 0.2.0-alpha.2: release the STAGE-016 fixes (Phase 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-048 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in **one part**: AC1 to AC8, the reversible **Phase 1** of a release, ending with every gate green and the PR opened.

**You do not publish anything.** Never run `cargo publish` without `--dry-run`, never create or push a tag, never log in to crates.io, never read or handle a token. Phase 2 is jysf's, after your PR merges.

The design is done and measured: the spec's "Measured at design" section says exactly which tests go red on the bump and what the consumer smoke prints. If a measurement there does not reproduce, add a question to `guidance/questions.yaml`, stop and report.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §11, §12, §13, §15 ("During build" and "During ship", the changelog rule).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-048-exif-core-0-2-0-alpha-2-release-the-stage-016-fixes.md`**: the source of truth.
4. `decisions/DEC-024-*.md` (items 2 to 7 apply unchanged; you change no DEC).
5. `projects/PROJ-001-diamond-exif-m1/specs/done/SPEC-042-*.md` (the last release: its Reflection item 1 is why AC4 checks every claim).
6. `tests/release_layout.rs` (`VERSION`, `changelog_problems`, `changelog_and_readme_carry_the_release`, `mutated` and the red-proof pattern), `README.md` (the five version sites: lines 7, 8, 31, 36, 59), `CHANGELOG.md` (`[Unreleased]` and the `[0.2.0-alpha.1]` section as the model for the first paragraph), `.github/workflows/release.yml` line 236 (the notes extraction; do not change the file).
7. For AC4's claim check: the shipped specs `specs/done/SPEC-043-*.md` to `SPEC-047-*.md` and the source they name.

### Decisions that apply

- `DEC-024`: one tag for both channels, jysf's local publish order, `publish = ["crates-io"]`, nothing stable, rollback by yank.
- `DEC-011` (amendment of 2026-12-04) and `DEC-020` (amendment of 2026-12-03): what the SPEC-047 and SPEC-046 changelog entries describe; check the entries against them.

### Constraints that apply

- `no-new-top-level-deps-without-decision`: `[dependencies]` and `[dev-dependencies]` stay as they are; the README scan in AC3 is hand-written.
- `oracle-must-be-shown-red` / `test-before-implementation`: the red commit holds the `VERSION` bump and the new `readme_problems` tests, red before the manifests, locks, README and changelog move.
- No change to `src/`, `.github/` or `decisions/`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Also run clippy on the latest stable (1.100.1): `cargo +stable clippy --all-targets -- -D warnings` (with `~/.cargo/bin` first).
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 for the oracle tests: run it, never read it, **never pass `-m`**.
- Scratch work (the clean clone, the consumer crate) goes under `/private/tmp/claude-501/spec048-build/`, each with its own `CARGO_TARGET_DIR`.

### Housekeeping

- Commit on `chore/spec-048-release-0-2-0-alpha-2` (it holds the frame and design commit), push, and open the PR against `main`.
- `fuzz/Cargo.lock` changes only by the one `exif-core` line `cargo update` makes; leave it alone after that. Never commit `decisions/INDEX.md`. Never `git stash` bare.
- Commit messages end `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`; the PR body ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
- Run anything over about 2 minutes in the background and wait for it before you report. Leave no background processes. Never kill a process you did not start.

## Expected Deliverables

- AC1 to AC8 met, red then green.
- **The PR** against `main`; its description names HANDOFF-129, SPEC-048, STAGE-017, PROJ-001, DEC-024, and says plainly that nothing was published or tagged.
- **In the handback:**
  - the red and green SHAs, and the red test list (compare with the spec's Failing Tests);
  - the six `readme_problems` red-proof messages;
  - for AC4, a table: each changelog entry, what you checked it against (spec section, file:line), and any wording you changed and why;
  - the `release.yml` line-236 extraction output (line count, first and last lines);
  - the AC6 package list (file count, compressed size) and the dry-run result from a clean clone;
  - the AC7 smoke outputs, green against the package and red against `=0.2.0-alpha.1`;
  - each pre-flight item verified `[now]`, with evidence, and which stay `[cut]`;
  - every gate's result, and any deviation.

## Out of Scope

- The publish, the tag, any crates.io login or token (Phase 2, jysf).
- Any change to `src/`, `.github/`, DECs, or any test other than `tests/release_layout.rs`.
- Guards for other README spellings than AC3's: a stable `0.2.0`, a version in prose. They are accepted residuals; do not add more text checks.
- STAGE-014; telling monorail-000.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block above AND the `## Handback` section below.** Leave `tokens_total` null: the delegated run cannot see its own spend, so the orchestrator records the harness figure. Say so in `notes`.

**On success:**
1. Fill the `handback:` front-matter, with `tokens_total: null` and a note.
2. Fill the `## Handback` section. The reflection is part of it.
3. Set `handoff.status` → `completed`, `handback.status` → `completed`, and the spec's `task.cycle` → `verify`; mark the build line `[x]` in the spec's timeline.
4. Commit, push, open the PR.

**If you cannot complete the task:** fill `## Handback` with what was done and what blocked you, set `handoff.status` → `rejected` and `handback.status` → `blocked`, set the spec's `task.blocked: true`, add a question to `guidance/questions.yaml`, commit and push what you have.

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
