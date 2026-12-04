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
  id: HANDOFF-118
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-046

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

# HANDOFF-118: Preview parity for PNG and WebP carriers (#1), verify

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-046 to an independent `claude-opus-5-5` verifier. One run of `claude-sonnet-5-5` built it from HANDOFF-117 on `feat/spec-046-preview-carrier-parity` (PR #87): red `c054c40`, green `8d5c9f2`, handback commits after.

You did not write this change; review it cold. The change: `git diff origin/main origin/feat/spec-046-preview-carrier-parity`.

**What the builder reported** (verify each; do not take it on trust):
- **Parity:** 1,635 of 6,379 region findings disagree at red, 0 at green, over 131 inputs and 22 policies, with 500 refused strips skipped.
- **Shared rules:** `removes_carriers`, `removes_exif_whole` (new) and `exif10` (moved) each have one definition, in `src/policy.rs`.
- **Trailer framing:** `trailer_chunks` moved to `src/png/mod.rs`.
- **Trailer record:** `FileAudit` gained a crate-private `png_trailer` record, which the preview uses for the trailer rule.
- **Changed expectations:**
  - one test in `tests/strip_webp.rs`: the removed count goes from 1 to 2 under `All`;
  - the fuzz harness's independent preview model `h_want` in `fuzz/shared/audit_invariants.rs`, which `tests/fuzz_layout.rs`, `tests/report_render.rs` and the `audit` and `audit_render` targets share.
- **No change:** the strip digests.

**Read first:**
- `AGENTS.md` §12 and §15 ("During verify").
- `guidance/toolchain-brief.md`.
- `guidance/signals.yaml`, the lesson `hand-typed-mirrors-of-a-decision-table-drift`.
- **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-046-*.md` (Design measurements, Design, AC1 to AC6, Non-Goals).
- HANDOFF-117: the brief and its handback.
- **The decisions:**
  - `decisions/DEC-020-*.md`, the 2026-12-03 amendment (accepted);
  - `decisions/DEC-021-*.md`, clause 4 and the SPEC-037 clarifications;
  - `decisions/DEC-022-*.md`, clause 4;
  - `decisions/DEC-009-*.md`, rule 2.

## What to establish (evidence for each, not opinion)

Judge against this list. Faults outside it are notes unless they show a wrong disposition, a wrong strip output or refusal, or a panic.

1. **Parity (the load-bearing point).**
   - Run `tests/preview_strip_parity.rs` at red (expect 1,635) and at green (expect 0).
   - Read its counting: per region kind and category, removed count against findings lost, with "partial" counted as a disagreement. Confirm it cannot pass vacuously: the compared total must be over 6,000, and it must fail if the preview marked everything `Removed`. Plant that fault in a scratch copy.
   - Beyond the seeds, build inputs the seeds may lack and compare the preview with the strip:
     - a PNG trailer that is fully framed but holds a chunk with no located region;
     - a trailer cut short (an unframed tail after framed chunks);
     - a trailer past the trailer-chunk cap;
     - an `eXIf` after `IEND` under a partial-Exif policy;
     - a WebP carrier under `Custom(Icc)`.

     Report every disagreement as a finding with its input.
2. **One rule, not mirrors.**
   - Confirm each shared rule has exactly one definition, and that the preview, both planners and both self-checks call it.
   - Read the preview's trailer rule against the PNG planner's per-chunk decision (`write/png.rs`, `classify` and the trailer handling). Is it the same decision, or a second copy of it?
   - If the preview re-implements part of `classify`, for instance "an unlocated `tEXt`, `zTXt`, `iTXt`, `iCCP` or `tIME` by the category the planner gives it", say whether that copy can drift from the planner's, and propose the single-source fix. The lesson `hand-typed-mirrors-of-a-decision-table-drift` applies.
3. **The fuzz harness model.** The harness's `h_want` is meant to be an independent model, written from the DECs and never from `src/`.
   - Read the change. Does the new carrier rule and trailer rule in `fuzz/shared/audit_invariants.rs` come from DEC-020's amendment, DEC-021 and DEC-022, or was it copied from the library? Look at shared constants, shared helpers and identical structure.
   - Its `Facts` gained a `trailer` field whose `PartialEq` is always true. Judge whether that hides a difference the invariants should check.
4. **The writer is unchanged.**
   - `tests/golden/strip-digests.txt` is unchanged, and `strip_digests` passes.
   - The `src/write/` diff only moves functions and changes imports: no logic change in `png.rs`, `webp.rs`, `verify.rs`, `exif.rs` or `jpeg.rs`. Show each moved function is byte-identical apart from visibility.
5. **AC1, AC2 named cases, AC4.**
   - The unit tests and the four named cases are red or green at the red commit, as the spec says.
   - The changed-expectations table is complete: no other test or golden changed. Check with `git diff --stat` over `tests/`.
6. **Public API.** There is no new public item: compare the rustdoc output, or grep for `pub ` (not `pub(crate)`) in the diff. The `FileAudit` field and accessor are crate-private.
7. **Docs.**
   - The README's two new sentences, the CHANGELOG entry (including the 1,635 of 6,379 figure) and the preview module docs are accurate against the code.
   - DEC-020's amendment reads "accepted (jysf, 2026-12-03)", and `decisions/INDEX.md` is not committed.
8. **Red commit.** Judge whether `c054c40` meets `test-before-implementation`.
9. **Gates on 1.90.0:**
   - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips);
   - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
   - `rustup run stable cargo clippy --all-targets -- -D warnings` (report the version);
   - 60 s `just fuzz-smoke` of `audit` and `rewrite_png`.

   Report PR #87's CI state at the tip.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, **never pass `-m`**.
- Scratch copies under `/private/tmp/claude-501/spec046-verify/`, with their own `CARGO_TARGET_DIR`s. Never share a target directory between a planted copy and the repo.

## Housekeeping

- Work on your own branch, `claude/spec-046-verify`, from the PR tip. Commit only the handback, push it, and say so. Do not push to the feature branch. Return the worktree to `feat/spec-046-preview-carrier-parity` with `git status` clean.
- Leave `fuzz/Cargo.lock` unmodified. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it. Leave no background processes.

## Expected Deliverables

Exactly ONE verdict, written into `## Handback` with evidence per item above:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Leave `tokens_total` null with a note that the orchestrator records the harness figure.

## Out of Scope

- Changing the build.
- SPEC-047.
- Changing what the writer removes.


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
