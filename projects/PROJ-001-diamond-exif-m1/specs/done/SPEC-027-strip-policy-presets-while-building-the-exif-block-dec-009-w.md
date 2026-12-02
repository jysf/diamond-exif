---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-027
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: L                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: L             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-007
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-sonnet-5-5      # HANDOFF-098 (build, one part)
  created_at: 2026-12-02

references:
  decisions: [DEC-008, DEC-009, DEC-014, DEC-015]
  constraints: [panic-free-library, test-before-implementation, oracle-must-be-shown-red]
  related_specs: [SPEC-025, SPEC-041, SPEC-026]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-025]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-007's <capability>". Optional; null is acceptable.
value_link: "Lets STAGE-007's block leave out a DEC-009 preset's categories in the same pass, for a 'remove location' export."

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
  tokens_estimate: 1100000           # this stage's block specs: SPEC-025 1.10M, SPEC-041 1.62M, SPEC-026 1.05M; a new self-check, a live test and a fuzz input-format change (design review)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-02
      notes: "Main-loop design in the orchestrator session (d1fb0ea8): survey of block.rs, the strip's policy path and DEC-009; ExifTool runs on hand-built shapes (Interop category tags, the every-category shape); the spec, the DEC-014 amendment, HANDOFF-098. Not metered per cycle; counted in STAGE-007's orchestration_cost at stage close."
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 188004
      estimated_usd: null
      duration_minutes: 5
      recorded_at: 2026-12-02
      notes: "Independent design review (read-only subagent) of 821fc9d. The orchestrator recorded the harness figure: 188,004 tokens, 40 tool calls, 300 s. 1 blocking (a Policy entry skipped the value read, so a policy turned an UnreadableValue refusal into a block; jysf: refuse as today), 8 should-fix (fuzz GPS guard rule, AC6(c) and AC6(b) red-proofs not aimed at one guard, the JPEG All/Everything difference (jysf: accept), AC4 types, emptied Interop AC, handoff template fragment, estimate low), nits. The AC4 cell table and the design measurements were confirmed."
    - cycle: build
      handoff: HANDOFF-098
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 341463
      estimated_usd: null
      duration_minutes: 31
      recorded_at: 2026-12-02
      notes: "One part, one subagent (claude-sonnet-5-5). The orchestrator recorded the harness figure: 341,463 tokens, 97 tool calls, 1,868 s (the agent kept waking on background work after its report; the orchestrator stopped it at that figure). PR #75 at c48a25e."
    - cycle: verify
      handoff: HANDOFF-099
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 204072
      estimated_usd: null
      duration_minutes: 16
      recorded_at: 2026-12-02
      notes: "Verify subagent; the orchestrator recorded the harness figure: 204,072 tokens, 63 tool calls, 942 s. Approved at ac849cf (code unchanged since 2a94e0c)."
  totals:
    tokens_total: 733539
    estimated_usd: 0.00
    session_count: 4
shipped_at: 2026-12-02
---

# SPEC-027: Strip-policy presets while building the Exif block (DEC-009), with the self-check extended to the policy

## Context

Fourth and last spec of STAGE-007 (PROJ-001), and the consumer's optional request 3: apply an existing strip-policy preset (DEC-009) while building the block, so an export can leave out GPS or device identity without a second pass (monorail-000's `docs/upstream/diamond-exif-requests.md`; consumer decision monorail-000/DEC-075). It is not needed for the consumer's v1. Cross-repo references are context only, never `depends_on` entries.

Today `exif_block` (SPEC-025, SPEC-041) leaves an entry out only for one of four reasons (`MakerNote`, `OffsetCarrying`, `UnknownType`, `ByteOrder`). DEC-014 item 6 already names a fifth, `Policy`, "when SPEC-027 lands". DEC-009 defines a policy as a set of DEC-008 categories, and `audit::categorize(kind, tag)` is the single table from tag to category. The TIFF strip (`src/write/exif.rs`) applies a policy by the audit's findings, removes a GPS IFD whole, and **refuses** (`PayloadUnreadable`) when an Interop IFD holds a tag the table would categorise in the policy's set, because the audit cannot see the Interop IFD (DEC-008: the table is for "non-GPS, non-Interop IFDs").

**Scope limit, settled.** A policy reaches only entries inside the block. IFD0 is never in it, so Make, Model, Artist, Copyright, DateTime, Software and the DNG identity tags are the consumer's to filter: it passes them to irradiance as typed fields (question `exif-block-ifd0-identity-tags`, answered; irradiance/DEC-071 §3a, monorail-000/DEC-077). The doc comment says so.

## Goal

`BlockOptions::with_policy(StripPolicy)` makes the builder leave out, as `OmitReason::Policy { category }`, every entry it would otherwise keep whose DEC-008 category the policy contains: in the Exif and GPS IFDs by `categorize` for that IFD, in the Interop IFD by the strip's IFD0 lookup. Under a policy holding `Gps` the GPS IFD is not written at all. The readback self-check independently confirms that no entry left in the block has a category in the policy, that every `Policy` omission's category is in it, and that no GPS IFD was written under `Gps` (`BlockCheck::Policy`). ExifTool reads the placed policy block as the source less the omissions, and prints none of the eight tag categories the policy removes.

## Design measurements (ExifTool 13.55, 2026-12-02)

Hand-built TIFFs in both byte orders (IFD0 → Exif IFD → Interop IFD, and a GPS IFD), read with the judge's selectors (`-a -G1 -s -n -H -u -ec -Warning -ExifIFD:All -GPS:All -InteropIFD:All`). Scripts in the session scratchpad; the build turns them into the live test (AC7).

- **ExifTool reads category tags in the Interop IFD by their Exif names.** 0xA431 (`InteropIFD:SerialNumber`), 0x9003 (`InteropIFD:DateTimeOriginal`) and 0x9286 (`InteropIFD:UserComment`) all print, in both orders. A policy block that kept them would export a serial number under `GpsAndDevice`, and `exif-audit` on the source would not have listed it. So the block removes them (it can delete an entry, unlike the in-place strip, which refuses), using the strip's own lookup: `categorize(IfdKind::Ifd0, tag)`.
- **The eight tag categories print under `ExifIFD`** in a shape holding one tag of each: 0x9003 Timestamps, 0xA431 DeviceId, 0xA430 Authorship, 0x8298 Rights, 0x9286 FreeText, 0xA433 CameraModel, 0xA439 Software (`CameraFirmware`); GPS prints every entry under `GPS`. So ExifTool can confirm their absence from a placed block.
- **The four block categories that can sit in an Exif IFD do not print as `ExifIFD` lines.** 0x02BC (Xmp), 0x83BB (Iptc), 0x8773 (Icc) and 0xC634 DNGPrivateData (MakerNote) are parsed by ExifTool as subdirectories (with a test payload, the source prints `[minor] Empty XMP`, `Bad length ICC_Profile`, `Adobe private data is corrupt`), outside the selectors. Their removal is shown by the library's check and the AC4 cell table, not by ExifTool's listing. 0x927C prints as `ExifIFD:MakerNoteUnknownText` and is already left out as `MakerNote`.
- The readings of the two byte orders are identical.

## Inputs

- **Decisions:** DEC-009 (presets as category sets; amended by SPEC-033: `AllPii` keeps `Rights`), DEC-008 (`categorize`), DEC-014 with its three amendments and the **SPEC-027 amendment proposed with this spec** (must be accepted by jysf before build), DEC-015 (base and budget).
- **Code:** `src/write/block.rs` (`BlockOptions`, `classify`, `plan_table`, `check_block`, `OmitReason`, `BlockCheck`), `src/write/block_tests.rs`, `src/policy.rs` (`StripPolicy::spec`, `StripSpec`), `src/audit/category.rs` (`categorize`), `src/write/exif.rs` (`select`: the `interop_hits` lookup this spec reuses in spirit).
- **Tests and fuzz:** `tests/exif_block.rs`, `tests/support/exif_block_shapes.rs` (shape builder), `tests/exif_block_live.rs` and `tests/support/exif_block_judge.rs` (the shared judge; `judge` takes the omission set as data), `fuzz/shared/exif_block_invariants.rs`, `tests/fuzz_layout.rs`, `examples/fuzz_seeds.rs`.

## Outputs

- **Files modified:** `src/write/block.rs`, `src/write/block_tests.rs`, `src/write/mod.rs` (no new export unless needed), `tests/exif_block.rs`, `tests/support/exif_block_shapes.rs` (the policy shape), `fuzz/shared/exif_block_invariants.rs`, `fuzz/fuzz_targets/exif_block.rs` (header), `tests/fuzz_layout.rs`, `examples/fuzz_seeds.rs`, `CHANGELOG.md`, `decisions/DEC-014-*.md` (only if the build revises the amendment, and only with jysf), AGENTS.md if it lists block reasons.
- **Files created:** `tests/exif_block_policy_live.rs`.
- **New API:**
  - `BlockOptions::with_policy(self, policy: StripPolicy) -> Self` (`#[must_use]`) and `BlockOptions::policy(&self) -> Option<StripPolicy>`. **Default: `None`**, which builds exactly what SPEC-041 builds.
  - `OmitReason::Policy { category: Category }`. Display: `the strip policy removes its category ({category.name()})`.
  - `BlockCheck::Policy`. Display: `policy`.
  - No new dependency, no new public function.

## Acceptance Criteria

- [ ] **AC1. No policy, no change.** With no policy, and with `StripPolicy::Custom(StripSpec::none())`, every shape of `exif_block_shapes::grid()` plus `order_shapes()`, `dng/le`, `dng/be` and the JPEG Exif blobs gives, in the source's order and in the other order, the same `Result` as today: equal bytes at base 8, equal positions, equal omissions, or the same refusal. `BlockOptions::default().policy()` is `None`.
- [ ] **AC2. Which entries `Policy` takes.** An entry is classified as today (`UnknownType`, then `MakerNote`, then `OffsetCarrying`, then `ByteOrder`); only an entry those four keep is tested against the policy. **Its value is read first, exactly as for a kept entry** (`Container::payload`), so an unreadable value refuses with `UnreadableValue` whatever the policy (jysf, 2026-12-02: a policy never changes whether a source builds). Then it is left out as `Policy { category }` when `category` is in `policy.spec()`, where `category` is `categorize(IfdKind::Exif, tag)` in the Exif IFD, `categorize(IfdKind::Gps, tag)` (always `Gps`) in the GPS IFD, and `categorize(IfdKind::Ifd0, tag)` in the Interop IFD. 0xA005 in the Exif IFD is never left out by a policy (it has no category). Consequence, tested over every AC1 shape × the five presets and two custom sets (`StripSpec::all().exclude(Category::Gps)`, `StripSpec::none()`) × both orders: a shape that refuses with no policy refuses with the same error under every policy (`refuse-unreadable-gps-value` under `Gps` included); for the others, the non-`Policy` omissions equal the no-policy omissions exactly, and the `Policy` omissions are exactly the no-policy kept entries whose category is in the set.
- [ ] **AC3. The GPS IFD under `Gps`.** When `policy.spec()` contains `Gps`, the GPS IFD is not written: `gps_position()` is `None`, the block holds no GPS table, and every source GPS entry is reported exactly once (as `Policy { category: Gps }` unless one of the four earlier reasons took it). A GPS-only source then gives an empty result (`len() == 0`, both positions `None`), which DEC-014 item 1 already tells the consumer to pass as no block. An Exif IFD the policy empties is still written, with zero entries (or holding only 0xA005), and `exif_position()` is `Some`: the source had it, and the strip leaves an emptied IFD in place too. An empty GPS IFD in the source is not written under `Gps` either. An Interop IFD the policy empties is written with zero entries and the Exif IFD's 0xA005 is kept: a shape `policy/interop-all-categorised` (Exif IFD 0x829A and 0xA005; Interop IFD 0x9003 ASCII and 0xA431 ASCII only) under `AllPii` gives an Interop IFD of zero entries, both entries reported as `Policy`. (ExifTool, checked at the design review: an empty Exif or Interop IFD prints no line and no warning under the judge's selectors, in both orders.) A result emptied by the policy (a GPS-only source under `Gps`) is never read back, since `write` returns early on an empty block; the test asserts its omissions directly, and `is_empty`'s doc comment changes from "the source has neither IFD" to "nothing is left to write".
- [ ] **AC4. Cell table on the policy shape.** A new shape `policy/every-category` (built little- and big-endian) holds:
  - Exif IFD: 0x829A ExposureTime (RATIONAL, no category), 0x9003 (ASCII, Timestamps), 0xA431 (ASCII, DeviceId), 0xA430 (ASCII, Authorship), 0x8298 (ASCII, Rights), 0x9286 (UNDEFINED, `ASCII\0\0\0` code, FreeText), 0xA433 (ASCII, CameraModel), 0xA439 (ASCII, Software), 0xC634 (BYTE, MakerNote), 0x02BC (BYTE, Xmp), 0x83BB (UNDEFINED, Iptc), 0x8773 (UNDEFINED, Icc), 0x927C (UNDEFINED), 0xA005 → Interop.
  - Interop IFD: 0x0001 InteropIndex `R98` (ASCII, no category), 0x9003 (ASCII, Timestamps), 0x9286 (UNDEFINED, `ASCII\0\0\0` code, FreeText), 0xA431 (ASCII, DeviceId).
  - GPS IFD: 0x0000 GPSVersionID (BYTE × 4), 0x0001 GPSLatitudeRef (ASCII), 0x0002 GPSLatitude (RATIONAL × 3).

  The types matter: a multi-byte type on 0x8298, 0x83BB or 0x9286 would make it a `ByteOrder` omission in cross order (DEC-014, 2026-11-28 amendment item 3). With these types none of the four earlier reasons takes any entry but 0x927C, in either order (checked at the design review).

  The test types out, **by hand from DEC-009's table** (not from `spec()` or `categorize`), the `(IFD, tag)` set left out as `Policy` under each preset, in both orders and both target orders:

  | Preset | `Policy` omissions added over the preset before it |
  |---|---|
  | `Gps` | GPS 0x0000, 0x0001, 0x0002 |
  | `GpsAndDevice` | Exif 0xA431; Interop 0xA431 |
  | `AllPii` | Exif 0x9003, 0xA430, 0x9286, 0xA433, 0xC634; Interop 0x9003, 0x9286 |
  | `All` | Exif 0x8298, 0xA439, 0x02BC, 0x83BB |
  | `Everything` | Exif 0x8773 |

  Under every preset 0x927C is left out as `MakerNote` (never `Policy`), and 0x829A, 0xA005 and Interop 0x0001 are kept. Each `Policy` omission carries the category the table row names. Under `Everything` the Exif IFD holds 0x829A and 0xA005 and the Interop IFD 0x0001.
- [ ] **AC5. Custom sets.** `Custom(StripSpec::all().exclude(Category::Gps))` keeps the GPS IFD whole (position `Some`, all three entries) and removes every other category of the shape. `Custom` of `{Rights}` alone removes only Exif 0x8298. `Custom` of `{Gps}` gives the same bytes and omissions as `StripPolicy::Gps`.
- [ ] **AC6. The self-check covers the policy, and is shown red.** `check_block`, after the existing checks, parses the block it is checking and fails with `BlockCheck::Policy` when: (a) an entry left in the block's Exif, Interop or GPS IFD has a category in the policy's set (same lookup as AC2, applied to the **readback**, not to the plan); (b) a `Policy` omission's category is not in the set, or is not the category the lookup gives its tag; (c) the policy holds `Gps` and a GPS IFD was written. `ExifBlock` stores the policy so `check_block` can see it. Red-proofs in `src/write/block_tests.rs` hand `check_block` a doctored plan and the bytes it encodes; each targets one guard, so removing that guard alone turns its test green:
  - (a) under `GpsAndDevice`, a plan that keeps 0xA431 and reports no omission for it (the `Omissions` check passes, the `Policy` check fails);
  - (b) under `AllPii`, a plan that reports the uncategorised 0x829A as `Policy { category: Timestamps }`. Recipe: plan a source **without** 0x829A, then push `(0x829A, 5)` into that table's `source` and the omission into `omissions` (removing a kept out-of-line entry from a plan would need a new layout);
  - (b') under `AllPii`, a plan that reports 0x9003 as `Policy { category: DeviceId }` (category not its tag's);
  - (b'') under `Gps`, a plan that reports 0xA431 as `Policy { category: DeviceId }` (its tag's category, but not in the set);
  - (c) under `Gps`, the grid shape `empty-exif-and-gps` with its (empty) GPS table kept: only guard (c) can fire, since an empty table has no entry for guard (a) to see.

  Each returns `Err(BlockCheck::Policy)`; the undoctored plan returns `Ok`. With no policy the check does nothing new.
- [ ] **AC7. ExifTool, live, shown red.** `tests/exif_block_policy_live.rs`, gated like `exif_block_live.rs` (prints `SKIP` without ExifTool unless `DIAMOND_EXIF_REQUIRE_ORACLE=1`; runs in CI's oracle-required job), uses the shared judge. For `policy/every-category`, `dng/le`, `dng/be` and the two JPEG Exif blobs, in the source's order and the other order, placed at base 8, under each of the five presets:
  - (a) `judge(...)` passes with the library's omissions (`omitted_of(block.omissions())`);
  - (b) no line of ExifTool's reading of the placed file is in the policy's set by the AC2 lookup (`ExifIFD` → Exif kind, `GPS` → Gps, `InteropIFD` → IFD0 kind; warnings aside), and under `Gps` no `GPS` line is printed at all.
  - Red: (i) for each preset, the judge on the policy shape given the omissions **less the `Policy` ones** fails with `entries differ`; (ii) check (b) run on the **source's** reading reports, for each preset, exactly the categories among the shape's eight tag categories that the preset holds (so it can see each of them).
- [ ] **AC8. Fuzz.** The `exif_block` target's input gains a third leading byte choosing the policy: `b % 8` → 0 none, 1–5 `StripPolicy::PRESETS[b-1]`, 6 `Custom(everything but Gps)`, 7 `Custom(empty)`. New invariants in `fuzz/shared/exif_block_invariants.rs`, each checked on the placed readback with the crate's walk and the public `categorize`: no entry of a category in the set (AC2 lookup); no GPS IFD under `Gps`; the policy build refuses exactly when the no-policy build does, and otherwise its non-`Policy` omissions equal the no-policy ones; `Custom(StripSpec::none())` gives the no-policy bytes and omissions. The no-policy comparison build uses the **default** budget (the small budget can refuse it where the policy build fits). The existing guard in `placed_clean_holds` (`sg.is_some() == pg.is_some()`) becomes: the placed file has no GPS IFD exactly when the source has none **or** the set contains `Gps`. Change it to that rule, no looser. Say in the handback whether the seed count pinned as `EXIF_BLOCK_SEEDS` (236) changes and why. `tests/fuzz_layout.rs` plants each guard's bug and shows it red, as for SPEC-025's. Seeds regenerated by `cargo run --example fuzz_seeds`; `just fuzz-smoke exif_block` 60 s clean.
- [ ] **AC9. Documentation.** `BlockOptions::with_policy`'s doc comment says: a policy reaches only the block (IFD0's identity tags are the caller's); inventory-only entries (no category) are kept under every preset, `All` and `Everything` included (a caller who wants no Exif passes no block); a kept block-category entry is not reported as may-hold (run `audit::preview` on the source for that); the Interop lookup. CHANGELOG entry under Unreleased.
- [ ] **AC10. Gates.** Every gate passes on 1.90.0, clippy on latest stable, the full test run with `DIAMOND_EXIF_REQUIRE_ORACLE=1` has no skips, `#![forbid(unsafe_code)]` untouched, no new dependency. SPEC-026's records replay unchanged (no record is rewritten).

## Failing Tests

Written at design; the build makes them pass.

- **`src/write/block_tests.rs`**
  - `policy_none_and_empty_custom_build_what_spec_041_builds` — AC1 on the unit shapes.
  - `policy_check_fails_on_a_kept_entry_of_a_removed_category` — AC6(a).
  - `policy_check_fails_on_a_policy_omission_outside_the_set` — AC6(b), (b'), (b'').
  - `policy_check_fails_on_a_gps_table_under_gps` — AC6(c).
  - `policy_check_passes_the_undoctored_plan` — AC6 control.
- **`tests/exif_block.rs`**
  - `exif_block_policy_none_is_unchanged_over_every_shape` — AC1.
  - `exif_block_policy_adds_only_policy_omissions` — AC2 over every shape × 7 policies × both orders.
  - `exif_block_policy_gps_leaves_the_gps_ifd_out` — AC3, including the GPS-only source → empty result and the emptied Exif IFD.
  - `exif_block_policy_cells_on_every_category_shape` — AC4, the hand-typed table.
  - `exif_block_policy_custom_sets` — AC5.
  - `exif_block_policy_never_changes_a_refusal` — AC2's refusal half, including `refuse-unreadable-gps-value` under `Gps`.
  - `exif_block_policy_empties_interop_and_keeps_its_pointer` — AC3, `policy/interop-all-categorised`.
  - `omit_reason_policy_and_block_check_policy_display` — the two Display strings.
- **`tests/exif_block_policy_live.rs`**
  - `placed_policy_block_reads_as_source_less_omissions_in_exiftool` — AC7(a), (b).
  - `policy_judge_is_red_without_the_policy_omissions` — AC7(i).
  - `policy_category_check_sees_every_tag_category_in_the_source` — AC7(ii).
- **`tests/fuzz_layout.rs`** — one red test per new invariant (AC8).

## Non-Goals

- IFD0 and its identity tags (the consumer's; see Context).
- Reporting may-hold or `KeptUnread` for a kept block-category entry: that is the preview's job (DEC-009), run on the source.
- Removing inventory-only entries under `All` or `Everything`; emptying or dropping the Exif IFD because a policy emptied it. The JPEG strip differs here: when a policy holds all ten Exif categories it removes the whole Exif segment, uncategorised tags such as ExposureTime included; the block keeps them (jysf, 2026-12-02).
- Relaxing any DEC-014 refusal under a policy (a broken GPS pointer, or an unreadable value of an entry the policy removes, still refuses).
- Recorded ExifTool fixtures for policy blocks: SPEC-026's records stay as they are; the policy parity is live, red-proofed, and run in CI's oracle-required job.
- A CLI flag (the `exif-audit` binary does not build blocks).
- The three STAGE-007 backlog items (self-check at planned positions, blind blobs, lossless decode in the old sweeps).

## Notes for the Implementer

- **Read the DEC-014 SPEC-027 amendment first**; it is the normative statement of AC2, AC3 and AC6.
- `Policy` is the **last** reason. Do not move it ahead of the four: AC2's "non-`Policy` omissions are unchanged" property depends on it.
- **The omissions check must still account for a GPS IFD that is not written.** Today `check_block` zips `plan.tables` with the IFDs found; a GPS table left out by the policy has omissions but no block IFD. Account for them (every source GPS entry reported once) rather than skipping them, or the `accounted != plan.omissions.len()` guard will fail, or worse, be loosened.
- The AC6 check must read the **readback** container, not the plan's tables, so it does not share the plan's decision. It does share `categorize`: that table is the single definition by DEC-008/DEC-009, and is tested cell by cell elsewhere.
- `StripSpec::none()` is the empty set; `StripSpec::all().exclude(c)` removes one category.
- No hand-typed copy of DEC-009's columns in `src` or `fuzz`: use `StripPolicy::spec()` and `categorize` (signal `hand-typed-mirrors-of-a-decision-table-drift`). The AC4 table is a test oracle and is the only typed copy; say so in its comment.
- Test payloads that ExifTool parses as subdirectories (0x02BC, 0x83BB, 0x8773, 0xC634) print warnings for the source; the judge only rejects warnings the source did not print, so that is fine. Make the payloads small and fixed.
- ExifTool rules as before: run, never read, no `-m`, `alarm` on every run, never give it 0x014A or the `two-hop-cycle` seed.
- Gates on `RUSTUP_TOOLCHAIN=1.90.0` with `~/.cargo/bin` first in PATH; restore `fuzz/Cargo.lock` if a fuzz build rewrites it.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Write the value-read ordering into the design from the start. The first design let a `Policy` entry skip `Container::payload`, so a policy would have turned an `UnreadableValue` refusal into a successful block; the design review caught it and jysf ruled that a policy never changes whether a source builds. A new omission reason should be placed in the existing classification order at design, with its refusal behaviour stated. Also: a builder that leaves background work running keeps waking and adding cost after its report; tell builders to finish or stop their background runs before reporting.

2. **Does any template, constraint, or decision need updating?**
   — No decision change beyond DEC-014's accepted amendment, and no signal gets a new data point. The plan and the self-check share one lookup helper (`policy_category`), so a wrong Interop lookup passes the self-check, but the hand-typed AC4 table, the tests' and the fuzz harness's own lookups, and ExifTool's reading all catch it (verify's fault matrix): the design working, not a recurrence of `hand-typed-mirrors-of-a-decision-table-drift`. Worth adding to the toolchain brief at stage close: the fuzz graph's `-D warnings` dead-code lint rejects harness items that only `tests/` use (the builder's reflection).

3. **Is there a follow-up spec I should write now before I forget?**
   — One new XS item for the STAGE-007 backlog, from verify: a live shape whose Exif IFD the policy empties, so ExifTool also judges that case (today the unit tests, AC1 and the fuzz presence check see it), plus a 2-byte `exif_block` fuzz seed. STAGE-007's four framed specs are now all shipped; the stage close is next.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — design
   *(Design review: a `Policy` entry skipped the value read, so a policy would have turned an `UnreadableValue` refusal into a block; fixed before the build. Verify approved in one round with no punch list; every planted fault went red.)*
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
   — A caller building the Exif block for another TIFF writer can now pass a strip policy (`BlockOptions::with_policy`) and get a block with the preset's categories removed and each removal reported, checked by the readback self-check and by ExifTool (80 placed files across the five presets, no failure); before, the block kept every category and the caller had no way to apply DEC-009's presets to it.
