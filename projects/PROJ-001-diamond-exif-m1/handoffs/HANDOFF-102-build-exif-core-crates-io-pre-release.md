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
  id: HANDOFF-102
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

# HANDOFF-102: exif-core crates.io pre-release (Phase 1), punch-list round

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-042 back to `claude-sonnet-5-5` (implementer) for a **build** round on PR #78: fix the three items of the verify punch list (HANDOFF-101, verdict at `2c1d2dc`; jysf: fix all three). Nothing else changes. DEC-024 stays normative and accepted.

**You do not publish anything.** Never run `cargo publish` without `--dry-run`, never create or push a tag, never log in to crates.io, never read or handle a token.

## Context the Receiving Agent Needs

Read first:
1. `AGENTS.md` §12, §13, §15 "During build".
2. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-101-verify-exif-core-crates-io-pre-release.md`, its `## Handback` (the punch list and its evidence).
3. `projects/PROJ-001-diamond-exif-m1/specs/SPEC-042-exif-core-crates-io-pre-release.md`: Release Notes, AC2, AC6.
4. `CHANGELOG.md` (the `[0.2.0-alpha.1]` and `[0.1.0-alpha.1]` sections) and `tests/release_layout.rs` (`cargo_problems`, `changelog_problems`, the existing red-proofs).

### The three items

1. **[M] The release section omits PNG and WebP.** `v0.1.0-alpha.1` (2026-11-20) read only JPEG, TIFF and DNG; since then the crate gained PNG and WebP walking, reading, audit and library strip, and none of it has a CHANGELOG entry (the specs shipped without one). Add entries under `## [0.2.0-alpha.1]` → `### Added`, written from the shipped specs in `projects/PROJ-001-diamond-exif-m1/specs/done/`:
   - SPEC-028 PNG chunk walker; SPEC-029 PNG metadata regions; SPEC-030 WebP RIFF walker and regions;
   - SPEC-031 and SPEC-034 PNG and WebP read parity against ExifTool; SPEC-036 tag-level inventory parity;
   - SPEC-032 audit wiring (the CLI now audits PNG and WebP);
   - SPEC-037 PNG strip and SPEC-038 WebP strip (library).
   Read each spec's Context/Outputs and its timeline's ship line; state only what shipped, in the style of the existing entries (what a user can now do, the checks behind it, the DEC references). Two or three entries (e.g. read and audit; library strip) are fine; one per spec is not needed. Keep the existing `### Changed` bullet for SPEC-039 consistent with what you add (it already says PNG and WebP became strippable in the preview). Check the section's opening paragraph still reads right, and that README and SPEC-042's Release Notes agree (SPEC-042's notes already list "PNG and WebP strip (library)"). If a spec's behaviour is unclear, say so in the handback rather than guess.
2. **[L] The `[Unreleased]` check matches prose.** `changelog_problems` uses `log.find("## [Unreleased]")`, which matches the intro paragraph (line 5). Make it find a line that equals `## [Unreleased]` exactly (after trimming trailing whitespace), and the release heading likewise by line. Add red-proofs on mutated copies of the real `CHANGELOG.md`: the real heading deleted (only the prose left), and the heading moved below the release section. Each must fail for that reason.
3. **[L] The publish line is not tied to `[package]`.** `cargo_problems` accepts the single `publish = ["crates-io"]` line in any table. Require exactly one `publish` line, equal to `publish = ["crates-io"]`, and inside the `[package]` table (between the `[package]` header and the next `[` table header). Add a red-proof: the line moved into a `[package.metadata.x]` table (and no `publish` in `[package]`) must fail. Keep every existing red-proof green-as-red.

### Constraints

- Only `CHANGELOG.md` and `tests/release_layout.rs` should change (plus the handback and spec timeline). No `src/`, no `Cargo.toml`, no workflow change.
- `test-before-implementation`: commit the new red-proofs (and the tightened checks) first, showing they would have caught the faults; then the CHANGELOG entries. A single commit is acceptable for item 1, since it is prose.
- Run `release.yml`'s exact awk extraction on the new changelog (copy the line from the workflow) with `VERSION=0.2.0-alpha.1`; record first and last lines.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, `~/.cargo/bin` first in PATH; clippy also on latest stable.
- Never pass `-m` to ExifTool. Restore `fuzz/Cargo.lock` if a run changes it. Never commit `decisions/INDEX.md`. Never `git stash` bare.
- Run anything over about 2 minutes in the background and wait for it; leave no background processes.

## Expected Deliverables

- Commits on `feat/spec-042-exif-core-prerelease`, pushed to PR #78.
- Gates: `cargo test --test release_layout`, `just lint`, `just lint-no-allow`, `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`, clippy on stable. (The full oracle test run is not needed: no code changed; say so.)
- A fresh-clone `cargo publish --locked --dry-run` still passes (CHANGELOG is not packaged, so the list must still be 54 files).
- In the handback: SHAs, each new red-proof's failure message, the new CHANGELOG entries listed by spec, the awk extraction's first and last lines, and any deviation.

## Out of Scope

- The publish, the tag, any token. Any change outside `CHANGELOG.md` and `tests/release_layout.rs`. STAGE-014.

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
