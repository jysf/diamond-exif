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
  id: HANDOFF-104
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

# HANDOFF-104: exif-core crates.io pre-release (Phase 1), punch-list round 2

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-042 back to `claude-sonnet-5-5` (implementer) for a **build** round on PR #78: fix the four [L] items of verify round 2 (HANDOFF-103, at `a11345c`; jysf: send to the builder). All four are wording errors in the `## [0.2.0-alpha.1]` → `### Added` PNG/WebP entries of `CHANGELOG.md`, which become the GitHub release notes. **Only `CHANGELOG.md` changes** (plus this handback and the spec timeline's build line). No test, `src/`, manifest or workflow change.

**You do not publish anything.** Never run `cargo publish` (even `--dry-run` is not needed this round), never create or push a tag, never handle a token.

## The four items (each checked by the orchestrator against the code)

1. **"and the reader models that"** (the WebP several-`EXIF`-chunks sentence) is wrong about the library: `webp::read(..).exif()` returns the first block whose container parsed (`src/webp/metadata.rs:262`); the first-4/last-16 model lives only in the test oracle (`tests/webp_oracle.rs`). Say the comparison models it and the library's `exif()` is the first block.
2. **"A third inventory corpus, `png-webp`"**: it is one of seven (`tests/support/inventory_corpus.rs`: 5 `CORPORA` plus `NEW_CORPORA = ["real-shapes", "png-webp"]`). Say "A new inventory corpus".
3. **The PNG text-keyword sentence ending "the rest `free_text`"** is false for some keywords. Rewrite it from `src/audit/category.rs` (the keyword table near line 239), as the code stood after this release's changes: e.g. Artist and Author → `authorship`, Copyright → `rights`, Creation Time, `create-date`, `modify-date` and TimeStamp → `timestamps`, Software → `software`, Make and Model → `camera_model`, other keywords → `free_text`. Read the table yourself; list what it says, not this example. Keep it consistent with the `### Changed` bullets (SPEC-033 moved Copyright to `rights`; SPEC-039 moved Make, Model and TimeStamp).
4. **"every Exif block is inventoried"** overstates it: at most 16 per file (`MAX_PNG_EXIF_BLOCKS`, `MAX_WEBP_EXIF_BLOCKS` = 16); `tests/audit_png_webp.rs` near line 439 pins that a 17th block is not listed. Say the first 16 are inventoried, and what happens past that as that test pins it.

Read HANDOFF-103's `## Handback` for the verifier's evidence. Change nothing else in the section unless it is false for the same reasons; if you find another such error, fix it and list it in the handback.

## Checks

- `export RUSTUP_TOOLCHAIN=1.90.0`, `~/.cargo/bin` first in PATH.
- `cargo test --test release_layout` (33 pass), `just validate`, `just cost-audit`.
- Run `release.yml`'s exact awk extraction (copy the line from the workflow) with `VERSION=0.2.0-alpha.1`; record first and last lines and confirm it stops before `## [0.1.0-alpha.1]`.
- Never commit `decisions/INDEX.md`; never `git stash` bare; leave no background processes. Commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables

- One commit on `feat/spec-042-exif-core-prerelease` with the four fixes, pushed to PR #78; then the handback commit.
- In the handback: the SHA, each sentence before and after, the code line each rests on, the awk result, any other error found.

## Out of Scope

- The publish, the tag, any token. Any file other than `CHANGELOG.md` (and the handback and timeline).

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
