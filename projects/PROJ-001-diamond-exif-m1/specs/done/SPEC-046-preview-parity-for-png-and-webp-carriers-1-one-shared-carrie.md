---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-046
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-016
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-009, DEC-020, DEC-021, DEC-022]
  constraints: [test-before-implementation, no-new-top-level-deps-without-decision]
  related_specs: [SPEC-039, SPEC-044]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-044]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-016's <capability>". Optional; null is acceptable.
value_link: "Closes review finding #1: the strip preview of a PNG or WebP now says what the strip will remove for carriers, raw profiles and an emptied PNG trailer: 1,635 of 6,379 region findings disagreed over 131 inputs x 22 policies, now 0, with every strip output unchanged."

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 500000            # S: shared rule, preview carrier and trailer rules, a parity test, changed expectations; build plus one verify
  sessions:
    - cycle: build
      handoff: HANDOFF-117
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 229976
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-03
      notes: "One part, one subagent (claude-sonnet-5-5); it is not shown its own token count, so the orchestrator recorded the harness figure: 229,976 tokens, 70 tool calls, 1,315 s. PR #87, red c054c40, green 8d5c9f2."
    - cycle: verify
      handoff: HANDOFF-118
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 216414
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-03
      notes: "Verify of PR #87 at c2d36ef: PUNCH LIST, 1 M and 5 L; no wrong disposition, strip output, refusal or panic found. A delegated subagent is not shown its own token count; the orchestrator recorded the harness figure (216,414)."
    - cycle: build
      handoff: HANDOFF-119
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 173942
      estimated_usd: null
      duration_minutes: 150
      recorded_at: 2026-12-04
      notes: "tokens_total 173,942 is the harness subagent_tokens from the agent result, recorded by the orchestrator."
    - cycle: verify
      handoff: HANDOFF-120
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 217816
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-04
      notes: "Re-verify of PR #87 at a9840cd: APPROVED; HANDOFF-118 items 1, 3, 4, 5 closed; 8 plants all red; 4 notes, no punch item. tokens_total 217,816 is the harness subagent_tokens, recorded by the orchestrator."
  totals:
    tokens_total: 838148
    estimated_usd: 0.00
    session_count: 4
shipped_at: 2026-12-04
---

# SPEC-046: Preview parity for PNG and WebP carriers (#1): one shared carrier rule for the preview, both planners and verify; DEC-020 amendment; a preview-vs-strip test over every region kind and preset

## Context

Review finding #1 (STAGE-016, PROJ-001). The preview decides PNG and WebP carriers (`Carrier`, `RawProfile`, region kind `OtherSegment`) by the DEC-009 rule 2 category lookup and shows them `KeptUnread`, while the writer and verify remove them under every preset by `removes_carriers` (`src/write/png.rs:61`): a WebP LIST/INFO previews kept with `reliable: true` and the strip removes it. DEC-020's 2026-11-24 amendment and DEC-020/021/022's carrier clauses disagree. Triage evidence: STAGE-016 Design Notes item 1. The second external prompt (2026-12-03) asks the same, and asks for regression tests that compare dispositions with actual strip results.

## Goal

One shared carrier rule decides the preview, both planners and verify, so for every PNG and WebP region kind and preset the preview disposition equals what `strip` does; DEC-020 is amended to say so.

## Design measurements (2026-12-03, at `9fc78fc`)

**The probe.** `/private/tmp/claude-501/spec046-design/probe/src/parity.rs`, run on Rust 1.90.0.
- **Inputs:** the distinct inputs of `fuzz/seeds/rewrite_png` and `rewrite_webp`, each seed less its first (policy) byte: 131 files.
- **Policies, 22 in all:** the five presets, the 16 single-category `Custom` policies, and `Custom(none)`.
- **What it compares:** for each strip that succeeds, per region kind and category, the number of findings the preview marks `Removed` against the number the output's audit no longer has. A group whose findings the strip removed only in part counts as a disagreement.
- **Refused strips** are skipped and counted: 18 to 26 per policy.

**Today: 1,635 of 6,379 region findings disagree,** in exactly three classes. Every one is `KeptUnread` in the preview and removed by the strip.

| Class | Container | Policies where it disagrees |
|---|---|---|
| `Carrier/OtherSegment` | WebP (70 per policy) and PNG (20 or 21) | 16 policies: `Gps`, `GpsAndDevice`, `AllPii`, `All`, and the 12 single-category policies other than `Icc`, `Jumbf`, `EmbeddedImage` and `OtherSegment`. `Everything` and `Custom(OtherSegment)` already agree, by category. `Icc`, `Jumbf`, `EmbeddedImage` and `none` agree because the strip keeps carriers under them. |
| `RawProfile/OtherSegment` | PNG (11 per policy) | the same 16 |
| `Trailer/OtherSegment` | PNG | when the strip empties the trailer: seeds `all-after-iend-carriers` (carrier chunks after `IEND`), `all-after-iend-exif` and `all-exif-three-places` (an `eXIf` after `IEND`, removed whole under `All`) |

The review's named case reproduces: the WebP seed `gps-carrier-list-info` (a `LIST`/`INFO` chunk) previews `kept_unread` with `reliable: true` under `Gps`, and `strip(Gps)` removes the `LIST`.

**The prototype.** A scratch tree, `/private/tmp/claude-501/spec046-design/tree/`. In it, the preview marks a PNG or WebP `Carrier` or `RawProfile` finding `Removed` when `removes_carriers(spec)` holds. That leaves 18 disagreements, all of them the trailer class. So the carrier rule closes the first two classes exactly, and the trailer needs its own rule.

**Where the rules live today:**
- The preview: `disposition_of` (`src/audit/preview.rs:127`), a category lookup with no container or region kind.
- The carrier rule: `removes_carriers` (`src/write/png.rs:61`, `pub(super)`), used by `write/png.rs:140`, `write/webp.rs:80`, `write/verify.rs:274` and `:468`.
- The Exif mode: `mode` and `exif10` (`src/write/exif.rs:808` onward), used by the PNG planner for `eXIf` (whole when the policy holds every Exif category).
- The trailer framing: `write::png::trailer_chunks`, which the reader also uses (`png/metadata.rs`, "Trailer chunks").
- How the planner treats the bytes after `IEND`: DEC-021 clause 4 and the PNG planner. They go whole with `OtherSegment`; otherwise each framed chunk is decided on its own and unframed bytes stay.

## Design

**Normative:** DEC-020's amendment of 2026-12-03 (proposed; jysf accepts it before the build).

1. **The shared rule moves.**
   - `removes_carriers` moves to `crate::policy`, as `pub(crate)` with the same body and doc. The PNG and WebP planners and both self-checks call it there.
   - If the trailer rule needs the Exif mode, the same applies to the function that says whether a policy removes an `eXIf` whole: one definition, called by the planner and the preview.
   - No behaviour of the writer changes.
2. **The preview, for PNG and WebP** (`audit.kind()` is `Png` or `Webp`, and strippable):
   - A finding on a `Region { kind: Carrier | RawProfile }` is `Removed` when the carrier rule holds. Otherwise it follows `disposition_of`.
   - **The PNG trailer finding** (`Region { kind: Trailer }`) is `Removed` when the policy holds `OtherSegment`, which is rule 2 today, or when the strip leaves no trailer bytes. That second case means two things:
     - the trailer is entirely framed chunks, with no unframed tail and no cap stop;
     - every framed chunk is one the planner removes under the policy, by the same per-chunk rules: a located region by its category or the carrier rule, an `eXIf` by the Exif mode.

     Otherwise it follows `disposition_of`.
   - How the preview learns the trailer's makeup is the build's choice within these limits:
     - no new public API;
     - no I/O;
     - a crate-private fact recorded by the audit (or a crate-private accessor) that comes from the same framing the planner uses, not a re-implementation of it.

     The design's suggestion is a crate-private record on the PNG audit: whether the trailer is fully framed, and, for each framed chunk, its type and the finding indices it produced. The preview applies the shared rules to that record.
3. **Nothing else changes:**
   - JPEG and TIFF previews;
   - tag findings;
   - every other region kind;
   - `reliable` and `strippable`;
   - the writer's bytes and refusals (SPEC-044's digest stays unchanged).
4. **The docs say it.** The preview module's docs, and the `Disposition` and `Preview` docs where they describe rule 2, name the carrier rule and the trailer rule for PNG and WebP. The README's PNG and WebP strip paragraphs say the preview shows carriers as removed under every preset.

## Inputs

- **Code:**
  - `src/audit/preview.rs`: `disposition_of`, `preview`, and the module docs.
  - `src/policy.rs`: `StripSpec`, `may_hold`, and the presets.
  - `src/write/png.rs`: `removes_carriers` (61), `trailer_start`, `trailer_chunks` (81), and `plan`, whose trailer handling is at 116 to 160.
  - `src/write/webp.rs`: `plan`, `classify`.
  - `src/write/exif.rs`: `Mode`, `exif10`, `mode` (808 onward).
  - `src/write/verify.rs`: `verify_png` (274), `verify_webp` (468).
  - `src/audit/mod.rs`: `ItemKind::Region`, `RegionKind`, the PNG audit wiring around line 638 (`meta.png().trailer()`), and `FileAudit`.
  - `src/png/metadata.rs`: "Trailer chunks".
- **Decisions:**
  - DEC-009, rule 2;
  - DEC-020, the 2026-11-24 amendment and the proposed 2026-12-03 one;
  - DEC-021, clause 4 and its SPEC-037 clarifications;
  - DEC-022, clause 4.
- **The probe:** `/private/tmp/claude-501/spec046-design/probe/` (`src/parity.rs`) and its outputs `parity-main-all.txt` (today) and `parity-proto.txt` (the carrier-only prototype). Copy it; do not edit it in place.
- **Tests that assert today's preview of carriers, raw profiles or the trailer.** These will change, and each change must be listed in the handback:
  - `tests/policy_preview.rs`, `tests/audit_png_webp.rs`, `tests/report_formats.rs`, `tests/report_render.rs`, `tests/cli.rs`, `tests/strip_png.rs`, `tests/fuzz_layout.rs`;
  - the `tests/golden/report-png-webp.*` files.

## Outputs

- **`src/policy.rs`:** the carrier rule, plus the Exif-whole rule if the trailer rule needs it, both `pub(crate)`.
- **`src/write/{png,webp,verify,exif}.rs`:** call the shared rule; no behaviour change.
- **`src/audit/preview.rs`, plus `src/audit/mod.rs` if the trailer record lives there:** the carrier and trailer dispositions, and the docs.
- **`tests/preview_strip_parity.rs`** (new): AC2.
- **Existing tests and goldens** that encoded the old preview: updated, each change listed in the handback with its reason.
- **`README.md`:** the preview sentence in the PNG and WebP strip paragraphs.
- **`CHANGELOG.md` `[Unreleased]` → `### Fixed`:** the preview now shows carriers, raw profiles and an emptied trailer as removed, as the strip does. Give the before figure (1,635 of 6,379 region findings disagreed, over 131 inputs and 22 policies) and name the WebP `LIST` case.
- **`decisions/DEC-020-*.md`:** the 2026-12-03 amendment's status line, changed by jysf's acceptance, and nothing else.
- **No new public item, dependency or `unsafe`.**

## Acceptance Criteria

- [ ] **AC1. Unit tests in `src/audit/preview.rs`.**
  - For a PNG and a WebP audit holding a `Carrier` and a `RawProfile` finding (PNG) or a `Carrier` finding (WebP), the finding is `Removed` under each preset and under `Custom(OtherSegment)`, `Custom(Gps)` and `Custom(Xmp)`.
  - It follows rule 2 under `Custom(Icc)`, `Custom(Jumbf)` and `Custom(none)`.
  - A JPEG audit is unchanged.
  - Shown red first.
- [ ] **AC2. The parity test.** `tests/preview_strip_parity.rs`:
  - **Run:** it runs the probe's comparison over every seed of `fuzz/seeds/rewrite_png` and `rewrite_webp` (less the first byte, de-duplicated), under the five presets, the 16 single-category `Custom` policies and `Custom(none)`.
  - **Assert:** for every strip that succeeds, per region kind and category, the preview's removed count equals the count of findings the output's audit lost, and no group is removed only in part.
  - **Print:** the compared and refused totals. It also asserts the compared total is above 6,000, so a walk that finds nothing cannot pass.
  - **Named cases:**
    - `gps-carrier-list-info` under `Gps`: the `LIST` finding is `Removed` and the preview is `reliable`;
    - `all-after-iend-carriers` under `Gps`: the trailer finding is `Removed`;
    - `all-after-iend-exif` under `All`: the trailer finding is `Removed`;
    - a PNG whose trailer holds a carrier and a kept chunk, under `Gps`: the trailer finding is `KeptUnread`, and the strip leaves the kept chunk's bytes. Build it in the test if no seed has it.
  - **Red:** 1,635 disagreements today.
- [ ] **AC3. One rule.**
  - `removes_carriers` has exactly one definition, in `src/policy.rs`, called by the preview, `write/png.rs`, `write/webp.rs` and `write/verify.rs`. The same holds for the Exif-whole rule if the preview uses it.
  - Checked by grep in the handback.
  - The writer is unchanged: `tests/strip_digests.rs` passes with `tests/golden/strip-digests.txt` unchanged.
- [ ] **AC4. Changed expectations are listed.** Every existing test or golden whose expectation changes is listed in the handback with the old and new disposition and the reason. A change outside the three classes is a finding to report, not an expectation to update.
- [ ] **AC5. Docs and decision.**
  - DEC-020's 2026-12-03 amendment is accepted by jysf before the build starts. The build checks its status line and stops if it still says proposed.
  - The preview docs and the README sentence are updated.
  - The CHANGELOG entry is written.
  - `decisions/INDEX.md` is not committed.
- [ ] **AC6. Gates.**
  - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips);
  - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
  - clippy on latest stable (`rustup run stable cargo clippy`; report the version that answered);
  - 60 s smokes of `audit`, `audit_render`, `rewrite_png` and `rewrite_webp`.

## Failing Tests

Written first, in the red commit:
- **`src/audit/preview.rs`:** the AC1 unit tests. Red: carriers and raw profiles are `KeptUnread` today.
- **`tests/preview_strip_parity.rs`:**
  - `preview_dispositions_match_what_strip_removed`, AC2: red at 1,635 disagreements;
  - the four named cases: the `LIST`, carrier-trailer and `eXIf`-trailer cases are red; the mixed trailer is a guard.

## Non-Goals

- **Changing what the writer removes, or any refusal.** DEC-021 and DEC-022 clause 4 stand.
- **Making `reliable` account for strip refusals.** A refused strip is skipped by the parity test and stays a typed refusal at strip time (2026-11-24 amendment, item 2).
- **Tag findings and JPEG and TIFF previews.**
- **A WebP equivalent of the trailer rule.** WebP has no trailer finding today. If the parity test finds a WebP class not listed here, report it.
- **The CLI walk (SPEC-047).**

## Notes for the Implementer

- Probe first. Copy the probe and point it at your checkout, then reproduce 1,635 at the red commit and 0 at green. The parity test is the probe made permanent; keep its counting rules, including "partial is a disagreement".
- **Getting the trailer facts.** Do not re-frame the trailer in the preview. Take the facts from the audit, recorded where it already frames the trailer, so the preview and the planner can never disagree about where the chunks are.
- The five-lint deny set holds in `src/`: no indexing, checked arithmetic, no panics.
- If an existing test changes outside the three classes, stop and report.


## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Make "one rule" mean one classification, not one policy step. The design moved `removes_carriers` and
   `removes_exif_whole` into `policy` and stopped there; the preview's trailer rule then re-typed the policy-free
   half of the planner's `classify` (the unlocated text, `iCCP` and `tIME` arms, and which kinds are carriers). No
   input reached those arms, so the parity test could not see the copy. The verify found it by planting faults in
   each arm first. A design step "for every rule the preview applies, name the planner function it calls; a match on
   chunk types in the preview is a copy" would have caught it at design. Cost: one builder round and one re-verify,
   391,758 of the 838,148 tokens.

2. **Does any template, constraint, or decision need updating?**
   — DEC-020's 2026-12-03 amendment is accepted and now names `policy::png_chunk_rule` and the framing that
   `png::trailer_chunks` shares with the audit, the planner and `write::verify` (fixed at ship). No AGENTS.md change.
   Signal `hand-typed-mirrors-of-a-decision-table-drift`: a data point, not a miss. The mirror here was inside `src/`
   and gave no wrong answer; the verify found it unguarded and the fix removed it. Stays watch at N=1.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. Two cleanups for whoever next edits `tests/preview_strip_parity.rs`: an `iCCP`-only constructed
   trailer would let the comparison itself, not only the pinned test, catch a fault in the `iCCP` arm; and its doc
   calls the located `tXMP` and `tIME` chunks "unlocated". STAGE-016 continues with SPEC-047.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — verify

   *(A Medium test gap: the preview's copy of the planner's unlocated-chunk rule was right but unguarded. No wrong
   disposition, strip output, record or panic was found in either round.)*
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)*

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — Before, a PNG or WebP strip preview called opaque carriers, raw profiles and an emptied PNG trailer kept or
   kept-unread while the strip removed them (1,635 of 6,379 region findings over 131 inputs x 22 policies); now the
   preview and the strip agree on every one (0 of 6,379, plus 218 constructed trailer findings), with every strip
   output unchanged.
