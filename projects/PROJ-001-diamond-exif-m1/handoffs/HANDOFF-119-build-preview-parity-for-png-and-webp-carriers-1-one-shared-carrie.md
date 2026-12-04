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
  id: HANDOFF-119
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-04
  status: completed                # pending | accepted | completed | rejected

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
  status: completed
  agent: claude-sonnet-5-5
  verdict: null
  basis: agent-result
  tokens_total: null               # the orchestrator records the harness figure; I have no count
  estimated_usd: null
  duration_minutes: 150
  branch: feat/spec-046-preview-carrier-parity
  pr: 87
  completed_at: 2026-12-04
  notes: "tokens_total left null: a subagent cannot see its own harness total; the orchestrator records it from the agent result."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-119: SPEC-046 punch-list build, HANDOFF-118 items 1, 3 and 5

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-046 back to `claude-sonnet-5-5` (implementer) for a punch-list build round on `feat/spec-046-preview-carrier-parity` (PR #87). The verify (HANDOFF-118) found no wrong behaviour but returned 1 M and 5 L items; jysf chose a builder round, then a re-verify. This round fixes:
- item 1: one source for the PNG per-chunk rule, plus coverage;
- item 3: the fuzz model's always-true `PartialEq`;
- item 5: the preview docs, which this fix makes right.

Items 2 and 6 need no action. Item 4 (DEC-020's stale path) is already fixed by the orchestrator on the branch.

## Context the Receiving Agent Needs

### Read first

1. `AGENTS.md` §15 ("During build").
2. `guidance/toolchain-brief.md`.
3. SPEC-046 (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-046-*.md`), and `decisions/DEC-020-*.md`, its 2026-12-03 amendment.
4. `HANDOFF-118-*.md`, `## Handback

### Execution notes

- **Branch / PR:** `feat/spec-046-preview-carrier-parity`, PR #87 (not merged).
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** yes, with the deviations below.
- **Red commit:** `a6af58328bb0a625807cc6105ce5028ccf148e40` (tests only).
- **Green commit:** `788be06053e42a417cecb7ce04d64eb618cdfdb6` (refactor, fuzz model, docs).
  The handback commit follows it.

### Item 1: where the rule lives, and why

- `png_chunk_rule(ty, region) -> Option<ChunkRule>`, `ChunkRule { by: RuleBy, kind: RemovalKind }`,
  `RuleBy::{Category(Category), Carrier}`, `RuleBy::category()` and the policy step
  `RuleBy::removed_by(self, spec) -> bool` are all `pub(crate)` in `src/policy.rs`, next to
  `removes_carriers` and `removes_exif_whole`. Why: `write` and `audit` both already import `policy`,
  so neither gains a new dependency direction, and the policy step sits beside the carrier rule it
  calls. `src/png` would have had to know `Category` and `RemovalKind`.
- Every arm of the old `classify` moved unchanged, comments included.
- `src/write/png.rs`: `classify` is `png_chunk_rule(..)?` plus `(rule.by.category(), rule.kind,
  rule.by.removed_by(spec))`; the `carriers` local and the now-unused `chunk_class`,
  `ChunkClass`, `text_keyword_category` imports are gone.
- `src/audit/mod.rs`: `TrailerChunk.located` is replaced by `rule: Option<ChunkRule>`.
  `png_trailer_facts` now takes `meta.regions()` and records
  `png_chunk_rule(ty, region at that offset)` per framed chunk.
- `src/audit/preview.rs`: `trailer_chunk_removed` is the `eXIf` arm, then
  `c.rule.is_some_and(|rule| rule.by.removed_by(spec))`. Module docs and the function doc now say the
  chunk's rule is the planner's own classification, without listing chunk types.
- No new public API; the diff over `src/` is +153/-109 across 6 files with the fuzz model
  (`git diff --stat` of the green commit).

`grep -nE 'b"[A-Za-z]{4}"|chunk_class|RegionKind::Carrier \| RegionKind::RawProfile' src/audit/preview.rs`:

```
160:    if &c.ty == b"eXIf" {
192:        RegionKind::Carrier | RegionKind::RawProfile => removes_carriers(spec),
```

Line 192 is `container_rule`'s match on a finding's `RegionKind` (it decides findings, which the
handoff leaves in place). No `chunk_class` call, no other chunk-type literal.

### Parity test summary lines

At red (a6af583, correct preview copy), and identical at green:

```
constructed inputs: 6; region findings compared: 218; strips refused (skipped): 1; disagreeing groups: 0; findings in them: 0
inputs: 131; region findings compared: 6379; strips refused (skipped): 500; disagreeing groups: 0; findings in them: 0
```

The constructed inputs (in `tests/preview_strip_parity.rs`, not in `fuzz/seeds`): `a1-txmp-text-iccp`,
`a1b-txmp-text`, `a1c-txmp-iccp`, `a2-ztxt`, `a2b-itxt`, `a7-time`. I took the names from the
handoff's case labels; I could not read HANDOFF-118's exact shapes for A1b/A1c, so these are my
reading of them (tXMP then unlocated tEXt; tXMP then unlocated iCCP). The test asserts each has a
`Trailer` finding. A second test pins, by hand-typed rows (14), which policy empties which trailer
(preview `Removed` and strip output equals the bare file).

### Faults (scratch copies under `/private/tmp/claude-501/spec046-build2/`, own `CARGO_TARGET_DIR`s)

- **Red-commit fault**: text arm of the preview's own copy returns `false`, in the red commit's tree:
  RED. Constructed comparison: 9 disagreeing groups (all of a1b, a2, a2b under `all_pii`, `all`,
  `custom-FreeText`, "preview removes 0, strip removed 1"); the pinned test also fails; the seed
  comparison stays at 0 disagreements (the seeds do not reach the arm).
- **(a)** `png_chunk_rule` unlocated-text arm returns `None`: the comparison alone PASSED (0 groups,
  the fault moves the planner and the preview together, and an unlocated chunk has no finding), so
  coverage was not enough. I added the hand-typed pinned test
  (`constructed_png_trailers_are_emptied_exactly_where_the_rules_say`); with it, (a) is RED:
  `a2-ztxt under [FreeText]: preview [KeptUnread]`.
- **(b)** unlocated `iCCP` arm returns `None`: same. Comparison passed; pinned test RED:
  `a1c-txmp-iccp under [FreeText, Icc]: preview [KeptUnread]`.
- **(c)** `trailer_chunk_removed` returns `false` for every non-`eXIf` chunk: RED. Comparison: 12
  disagreeing groups (12 findings); pinned test red; the existing seed test
  `a_png_trailer_of_carriers_previews_removed_under_gps` also fails.
- **(d)** `trailer_emptied` ignores `fully_framed`: RED in the existing seed comparison, 43
  disagreeing groups (43 findings; e.g. `rewrite_png/all-pii-trailer-bytes`: preview removes 1,
  strip removed 0). The constructed inputs pass under (d) (they are all fully framed).

The pinned test was added to the red commit (it passes on the correct tree before the refactor).

### Item 3, fuzz model

`Facts` no longer has a `trailer` field and the always-true `PartialEq for TrailerF` is deleted.
`TrailerF` (derive `Clone, Debug, Default`) travels beside `Facts`: `h_want(f, &trailer, removed)`,
new `rederive_trailer(data)`, and `Ctx.want_trailer` in `render_invariants.rs`. The harness keeps its own
framing and its own unlocated-chunk rule; it does not call `png_chunk_rule`. `just fuzz-smoke`: exit 0,
12 targets, each "Done ... runs in 61 second(s)", no crash.

### Golden digests

`git diff origin/main --stat -- tests/golden` is empty; `strip_output_and_records_match_the_golden_digests`
passes. `fuzz/seeds` untouched, `fuzz/Cargo.lock` unmodified.

### Gates (toolchain 1.90.0 unless stated)

- `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`: all exit 0.
  (`deny`/`deny-fuzz` were run on the tree before the final test file edit; neither touches `src`
  or tests, nor dependencies.)
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`: exit 0, 1754 passed, 0 failed, 26
  ignored (the ignored ones are the repo's existing `#[ignore]` tests, not oracle skips; the loud-skip
  tests pass).
- `just doc`, `just validate` (48 artifacts), `just cost-audit`, `cargo fmt --check`: all pass.
- Clippy on latest stable: `rustup run stable cargo clippy --all-targets -- -D warnings` clean;
  `rustc 1.100.1 (20ddd0171 2026-11-25)`, `clippy 0.1.100`.
- `just fuzz-smoke` (60 s per target): exit 0.

### Cost self-report

- **Tokens (total):** null. A subagent has no count of its own harness total; the orchestrator records it from the agent result.
- **Estimated USD:** null
- **Duration (minutes):** about 150
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - Added a second test (pinned expectations), beyond the handoff's list, because faults (a) and (b)
    passed the comparison alone (the handoff asked for this).
  - The red commit was re-made once (reset before pushing) to fold in a clippy `type_complexity`
    fix to the test and the pinned test, so every commit's test file passes clippy.
  - The `deny` and `deny-fuzz` gates were not re-run after the last test edit (see above).
- **Follow-up work identified:** none.

### Reflection

1. **What was unclear?** What HANDOFF-118's A1b/A1c/A2/A7 inputs were exactly; I rebuilt them from the handoff's description.
2. **Constraint not listed?** That a fault inside the shared rule is invisible to a preview-versus-strip comparison; the hand-typed pinned expectations are what guard the rule itself.
3. **Do differently?** Write the pinned test first, since the comparison cannot see shared-rule faults.
