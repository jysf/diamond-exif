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
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5
  verdict: null
  basis: agent-result
  tokens_total: null               # the delegated run cannot see its own spend; the orchestrator records the harness figure
  estimated_usd: null
  duration_minutes: null
  branch: feat/spec-027-exif-block-presets
  pr: null
  completed_at: 2026-12-02
  notes: "tokens_total left null on purpose: the delegated run cannot see its own spend, the orchestrator records the harness figure."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-098: Strip-policy presets while building the Exif block (DEC-009), with the self-check extended to the policy

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-027 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in **one part**: AC1 to AC10, ending with every gate in AC10 green and the PR opened.

The design is done. The spec's *Design measurements* and **DEC-014's amendment of 2026-12-02 (SPEC-027 design)** are normative. Before you start, check that amendment is marked accepted by jysf (two of its points, refusals unchanged and the JPEG difference, were already decided by jysf at the design review); if it still says "Proposed", stop and report.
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
- **A policy must not skip the value read.** `plan_table` `continue`s right after `classify` returns a reason, before `container.payload`. A `Policy` entry must have its value read first, or `refuse-unreadable-gps-value` builds under `Gps` (AC2).
- **The design review's red-proof notes are in AC6** (which guard each doctoring targets, and the recipe for (b)). Keep each red-proof aimed at one guard.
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

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** feat/spec-027-exif-block-presets (PR number in the final report)
- **Completed at:** 2026-12-02
- **All acceptance criteria met?** yes (AC1 to AC10)
- **Red then green:** red 09da901 (tests plus the API surface only: `with_policy`, `policy()`, `OmitReason::Policy`, `BlockCheck::Policy`, the policy stored on the plan, none acting, so the tests failed at run time: 7 of 8 integration tests, 4 unit tests, 2 live tests, 3 fuzz_layout tests; the AC1 and refusal tests assert nothing changes and pass at red). Green 17823c8. Then 5481c58 (changelog, README, two more unit tests, clippy fixes) and 2a94e0c (fuzz-graph dead-code fix).
- **AC2:** 1,012 shapes (grid, DNG, JPEG blobs, `order_shapes()`, policy shapes) x 7 policies x 2 orders = 14,168 checks, 448 of them refusals that stayed the same refusal; 7,898 `Policy` omissions in 4,080 builds. AC1: 1,960 builds and 64 refusals equal with no policy and with the empty set. The refusal test: 224 refusals under a policy equal the shape's key.
- **AC4 table as built:** equals the spec's (typed by hand in `tests/exif_block.rs`; 20 cells: 2 source orders x 2 block orders x 5 presets). Under every preset 0x927C is `MakerNote`; under Everything the Exif IFD holds 0x829A and 0xA005 and the Interop IFD 0x0001.
- **AC6 red-proofs:** control (undoctored plan, built under the policy) returns `Ok` for each; (a), (b), (b'), (b''), (c) each return `Err(BlockCheck::Policy)`. Each guard was then removed alone in `check_policy` and only its own test went red: (a) dropped: `policy_check_fails_on_a_kept_entry_of_a_removed_category`; "not its tag's" dropped: the `(b)` assertion; "not in the set" dropped: the `(b'')` assertion; (c) dropped: `policy_check_fails_on_a_gps_table_under_gps`. An added unit test shows a dropped GPS table's entries must be reported once (missing, doubled or invented: `Omissions`).
- **AC7 (live, ExifTool 13.55, `DIAMOND_EXIF_REQUIRE_ORACLE=1`):** 8 shapes (the spec's six: `policy/every-category`, `dng`, `jpeg-exif-blob`, each in both orders, plus `policy/interop-all-categorised` in both) x 2 block orders x 5 presets = 80 placed files judged (56 with at least one entry), 80 category checks, no failure. Red (i): the judge given the omissions less the `Policy` ones fails with `entries differ` for 10 of 10 (2 source orders x 5 presets), control passing. Red (ii): check (b) on the source's reading reports exactly the preset's tag categories (1, 2, 6, 8, 8 for the five presets, both orders).
- **AC8:** the third leading byte is `b % 8`; five new guards (PolicyEntries, PolicyGps, PolicyPlain, PolicyEmptySet, PolicyCategory), the `placed_clean_holds` GPS rule changed to exactly "no GPS IFD when the source has none or the set holds Gps", refusal parity asserted in `facts()` (policy refuses iff no-policy refuses). `tests/fuzz_layout.rs`: `each_exif_block_policy_guard_goes_red_when_planted` (7 plants over the 5 guards, each with a green control), `exif_block_policy_byte_decodes`, and the refusal-parity function. `EXIF_BLOCK_SEEDS` 1,257 to 1,302: +45 policy seeds (28 policy shapes x bytes 1 to 7, 15 grid shapes x 3 policies, 2 cross-order); every older seed gained the byte 0 and the other fuzz seed sets regenerated byte-identically. `just fuzz-smoke exif_block`: 199,524 runs in 61 s, clean.
- **AC10:** fmt, clippy `-D warnings` on 1.90.0 and on latest stable, fuzz-graph clippy, cargo-deny (both graphs), `-F unsafe_code`, no-allow lint, lint and fuzz-lint red-proofs, `just mutation-oracle`, and the whole `cargo test --all-features` with `DIAMOND_EXIF_REQUIRE_ORACLE=1` (no SKIP, 0 failed). `cargo run --example oracle_record` rewrote nothing (SPEC-026's 610 records and every other record unchanged).

### Cost self-report

- **Tokens (total):** null (the orchestrator records the harness figure)
- **Estimated USD:** null
- **Duration (minutes):** about 120 (a long share was the full test suite)
- **Source of the number:** none available to the delegated run

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - The red commit carries the API surface as non-acting stubs (so tests compile and fail at run time) rather than failing to compile.
  - `policy_shapes()` is a new function in `tests/support/exif_block_shapes.rs`, not part of `grid()` or `order_shapes()`, so SPEC-026's records are unchanged.
  - The live test also judges `policy/interop-all-categorised` (8 shapes, not 6).
  - `POLICY_GUARDS` is in `tests/fuzz_layout.rs`, not the shared harness (the fuzz graph's dead-code lint rejects a constant only tests use).
  - `with_policy`'s doc links `audit::preview`.
- **Follow-up work identified:** none new; the three STAGE-007 backlog items stand.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking. The AC7(ii) wording ("categories among the shape's eight") needed the MakerNote line of the source filtered out; the red-proof of the fuzz refusal-parity half needed a pure function to plant.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The fuzz graph's `-D warnings` dead-code lint on harness items only the layout test uses; it is in the toolchain brief only by implication.

3. **If you did this task again, what would you do differently?**
   — Run the fuzz-graph clippy right after writing the harness, not at the gates; and start the full test suite earlier in the background.
