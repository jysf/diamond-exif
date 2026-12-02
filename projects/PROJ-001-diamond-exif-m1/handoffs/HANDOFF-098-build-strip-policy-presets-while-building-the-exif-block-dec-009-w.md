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
  id: HANDOFF-098
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-02
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-027

project:
  id: PROJ-001
  stage: STAGE-007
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

# HANDOFF-098: Strip-policy presets while building the Exif block (DEC-009), with the self-check extended to the policy

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-027 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in **one part**: AC1 to AC10, ending with every gate in AC10 green and the PR opened.

The design is done. The spec's *Design measurements* and **DEC-014's amendment of 2026-12-02 (SPEC-027 design)** are normative. Before you start, check that amendment is marked accepted by jysf; if it still says "Proposed", stop and report.
- **If something contradicts them** (a measurement does not reproduce, the AC4 cell table disagrees with DEC-009, an AC1 shape changes bytes with no policy, or ExifTool prints a removed category in a placed block), add a question to `guidance/questions.yaml`, stop, and report it. Do not edit DEC-009, DEC-014 or the AC4 table to make a test pass.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §11, §12, §13 and §15 ("During build"), and its oracle paragraphs.
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-027-*-w.md`.** The source of truth: Context, *Design measurements*, Outputs (the API and its defaults), AC1 to AC10, Failing Tests, Non-Goals and Notes.
4. `decisions/DEC-014-*.md`: the decision, the 2026-11-27 and 2026-11-28 amendments (the four existing reasons, their order, the self-check), and the 2026-12-02 amendment (this spec). Then `decisions/DEC-009-*.md` (the preset table, amended by SPEC-033 for `Rights`) and DEC-008's category table in `src/audit/category.rs` (`categorize`).
5. `src/write/block.rs` in full: `BlockOptions`, `classify`, `plan_table`, `exif_block`, `encode`, `check_block`. And `src/write/block_tests.rs` for how the self-check is unit-tested with doctored plans.
6. `src/write/exif.rs` `select` (the `interop_hits` loop: `categorize(IfdKind::Ifd0, tag)` on Interop entries) and `plan_block` (the strip removes a GPS IFD whole, refuses on Interop hits). The block reuses the lookup but removes instead of refusing.
7. `src/policy.rs` (`StripPolicy`, `PRESETS`, `spec()`, `StripSpec`).
8. Tests: `tests/exif_block.rs`, `tests/support/exif_block_shapes.rs` (`grid`, `order_shapes`, the builder helpers), `tests/exif_block_live.rs` and `tests/support/exif_block_judge.rs` (`judge`, `omitted_of`, `listing`, `selector_args`, `decode_lossless`), `tests/support/sweep.rs` (`live_gate`).
9. Fuzz: `fuzz/fuzz_targets/exif_block.rs`, `fuzz/shared/exif_block_invariants.rs`, `tests/fuzz_layout.rs` (how each guard is planted and shown red), `examples/fuzz_seeds.rs`.

### Decisions that apply

- `DEC-014` (2026-12-02 amendment): `Policy` is the last reason; the Interop IFD's lookup is IFD0's; GPS goes whole under `Gps`; an emptied Exif IFD is still written; inventory-only entries are kept; refusals unchanged; the self-check reads the block.
- `DEC-009`: a policy is a set of categories; use `StripPolicy::spec()`, never a hand-typed column in `src` or `fuzz`.
- `DEC-008`: `categorize` is the one table from tag to category.
- `DEC-015`: base and budget, unchanged.
- `DEC-023`: never `-m`.

### Constraints that apply

- `panic-free-library`, `#![forbid(unsafe_code)]`, the five-lint deny set.
- `test-before-implementation`: commit the failing tests of the spec's Failing Tests list red before the code, and give the SHAs.
- `oracle-must-be-shown-red`: AC6 and AC7 red-proofs run their control first.
- `exiftool-never-linked`: ExifTool is run, never read.
- `no-new-top-level-deps-without-decision`: none, dev ones included.
- Loud skips: without ExifTool, a live test prints `SKIP <test> — exiftool not on PATH` (em dash) and passes, unless `DIAMOND_EXIF_REQUIRE_ORACLE=1`.

### Hazards (do not rediscover them)

- **The omissions check and a GPS IFD that is not written.** `check_block` zips `plan.tables` with the IFDs found in the readback. Under `Gps` there is no GPS IFD in the block but there are GPS omissions. Account for them explicitly (every source GPS entry reported exactly once); do not loosen the `accounted != plan.omissions.len()` guard.
- **Block categories are invisible to ExifTool's listing.** 0x02BC, 0x83BB, 0x8773 and 0xC634 in the Exif IFD are parsed by ExifTool as subdirectories and print no `ExifIFD` line (the source prints warnings such as `[minor] Empty XMP` and `Bad length ICC_Profile`). AC7(b) and (ii) therefore cover the eight tag categories only; the AC4 table and AC6 cover the four block categories. Do not widen the judge's selectors.
- **ExifTool hangs or recurses** on 0x014A whose value is not a real IFD, on SubIFD cycles, and on `fuzz/seeds/tiff_ifd/two-hop-cycle`. Never give it any of these. Every run has a limit (`tools::run_tool_with_limit`; macOS has no `timeout`).
- **Changing the fuzz input format** (a third leading byte) changes what every seed means: regenerate the seeds with `cargo run --example fuzz_seeds` and keep `tests/fuzz_layout.rs` in step. Restore `fuzz/Cargo.lock` if a fuzz build rewrites it.
- **Toolchains.** Gates run on `RUSTUP_TOOLCHAIN=1.90.0` with `~/.cargo/bin` first in PATH; CI's clippy runs on latest stable, so run that too.
- **SPEC-026's records must not change.** With no policy the builder is unchanged (AC1), so `just oracle-record` must rewrite nothing. If it does, stop and report.

### Prior related work

- **SPEC-025 (PR #71), SPEC-041 (PR #73):** the block, its four reasons, the self-check and its red-proofs, the fuzz invariants.
- **SPEC-026 (PR #74):** the shared judge and its lossless decode, the records, the live tests' gating.
- **The TIFF strip (SPEC-021, SPEC-022):** how a policy is applied to Exif entries in place.
- Signals `oracle-probe-filters-hide-differences` (N=4) and `hand-typed-mirrors-of-a-decision-table-drift`: vary every dimension the rule names, compare the whole output, keep one definition.

## Expected Deliverables

- Code and tests implementing SPEC-027 AC1 to AC10.
- **Branch and PR:** commit on `feat/spec-027-exif-block-presets` (it already holds the design commit), push, and open the PR against `main`. The description names HANDOFF-098, SPEC-027, STAGE-007, PROJ-001 and any question ids you added.
- **In the handback:**
  - the red-then-green SHAs;
  - the AC2 counts (shapes × policies × orders checked, and how many `Policy` omissions in all);
  - the AC4 table as the build observed it (it must equal the spec's);
  - the AC6 red-proof results with their control;
  - the AC7 counts (placed files judged) and the two red-proofs' failure counts;
  - the AC8 fuzz-smoke result and the `fuzz_layout` red tests;
  - any deviation.

## Out of Scope

- IFD0, may-hold reporting, removing inventory-only entries, relaxing any refusal (the spec's Non-Goals).
- New ExifTool records; any change to SPEC-026's records or judge selectors.
- The three STAGE-007 backlog items (self-check at planned positions, blind blobs, lossless decode in the old sweeps).
- A CLI flag; release work.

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
