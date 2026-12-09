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
  id: HANDOFF-154
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-060

project:
  id: PROJ-001
  stage: STAGE-020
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

# HANDOFF-154: HEIC box walker (SPEC-060) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-060 to an independent `claude-opus-5-5` (verifier) for the **verify** cycle. You did not build this. Review cold, and check every claim against git and disk yourself.

- **PR #105**, branch `chore/spec-060-heic-box-walker`.
- **Design:** `5f3a4b8`.
- **Build:** red `ff9f5ea`, green `3856884`, handback `21d08d5`.
- **Orchestrator commit:** the build cost, nine build clarifications folded into DEC-025, and this handoff.

The change adds:
- `src/heic/`: a tolerant ISOBMFF walker, about 1,500 lines;
- 12 `Error` variants;
- the `heic_boxes` fuzz target with an independent model (583 lines) and 57 seeds;
- `tests/heic_walk.rs` (45 tests) and `tests/support/heic_shapes.rs`;
- two real `sips` HEIC fixtures;
- docs and wiring.

The contract is the proposed DEC-025, including its "Clarifications from the SPEC-060 build" section. You make no code changes; you return one verdict.

## Context the Receiving Agent Needs

### Read

1. `AGENTS.md` §12 and §15 ("During verify"), the lint rules, and `guidance/toolchain-brief.md`.
2. **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-060-*-full-boxes.md`. It holds the measured table of 58 shapes, the API, and AC1 to AC12.
3. **DEC-025:** all of it, clarifications included. Also DEC-017 and DEC-019 for the discipline, and DEC-001 and DEC-002.
4. **The build handback** (`HANDOFF-153`): the deviations, the nine clarifications, and the cap mutants.

### What to check

1. **The walker is DEC-025.**
   - Read `src/heic/walk.rs` against every policy bullet and clarification: the headers (`largesize`, `size` 0, `uuid`), what ends a container, what is omitted, the trailer, the fixed descent, the `ftyp`/`meta`/`pitm`/`hdlr`/`iinf`/`infe`/`iloc`/`iref` field layouts, versions and field sizes, extents and their bounds, duplicates, the caps and progress.
   - Is it free of recursion and panics under the five-lint deny set?
   - Judge each of the nine clarifications. Is it sound? Does any of them make the walker read **less** than ExifTool on a shape ExifTool reads? That is the privacy-relevant direction. Clarification 5 (first `idat` wins) is one to look at.
2. **The measured table, reproduced independently.**
   - Rebuild at least 8 of the 58 shapes yourself in a scratch directory. At least 3 should be hostile shapes the build modelled differently from the design; the `infe` size-10 row is one.
   - Run ExifTool 13.55 (`-a -G1 -s -n -Warning -GPSLatitude -Artist -XMP-dc:Creator`) and the walker on each.
   - Confirm the table's ExifTool column and DEC-025's outcome.
   - Then build at least 5 **new** shapes not in the table, and report walker against ExifTool. Suggested:
     - `meta` holding two `iinf` boxes;
     - `iloc` with `extent_count` 0;
     - an `iref` child with count 0;
     - `infe` v2 with no NUL after its name;
     - `size` 0 inside `ipco`;
     - a `uuid` box at the end of the file.
3. **The real fixtures.** `tests/fixtures/heic/` hashes:
   - `sips-bare.heic`: `652b61f6…edf4b`;
   - `sips-exif-xmp.heic`: `d019630f…b498`.

   AC2's asserted tree matches what your own reading of the bytes gives.
4. **The fuzz model is independent.**
   - `fuzz/shared/heic_box_invariants.rs` must not call into `src/heic`.
   - Plant a fault in each of the walker and the model (one box-size rule, one `iloc` field-size rule), and show the other catches it.
   - Run a 60 s smoke of `heic_boxes`.
   - Seeds: 57 in `fuzz/seeds/heic_boxes/`, names pinned; no other seed directory changed against `origin/main`; nothing was copied into `fuzz/seeds/audit`.
5. **Caps and bounds.**
   - Re-form the four cap-removal mutants on a scratch clone; each must fail `caps_at_the_edge`.
   - Run your own stress shapes: 4096 nested containers is not possible, so use a 16 MiB file of 8-byte boxes, an `iloc` with 65,535 items of all-zero field sizes, and `largesize` 2^64−1. Time and peak memory against the input size.
6. **Mutants on the walker.** At least six of your own, each of which must fail a named test:
   - `size` 0 meaning "zero";
   - the `iloc` v2 item ID read as u16;
   - the construction method read from the wrong nibble;
   - the extent bound off by one at end of file;
   - the second `meta` ignored;
   - `ItemCountMismatch` never raised.
7. **Wiring and docs.**
   - `Error` variants have `Display` and fields as the spec says.
   - The three `Error` index tables are complete.
   - README ("thirteen" targets, the HEIC line), CHANGELOG, CI and `app.just` lists.
   - `fuzz/Cargo.lock` is unchanged and `[dependencies]` is empty.
   - DEC-025 matches the code.
8. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`;
   - `gh pr checks 105`.

### Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. ExifTool 13.55: run it, never read its source, never pass `-m`. macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- Scratch work goes under `/private/tmp/claude-501/spec060-verify/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`. Wording-only nits go under a "nits" heading, not on the punch list.

## Out of Scope

Item data and resolution (SPEC-061), parity (SPEC-062), audit wiring (SPEC-063), and making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `verdict`, `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch, with the message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence for each check.

## Handback` section below.** An unfilled handback is an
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
