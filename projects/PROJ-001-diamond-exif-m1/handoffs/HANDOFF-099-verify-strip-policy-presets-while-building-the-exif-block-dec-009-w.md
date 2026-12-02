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
  id: HANDOFF-099
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: claude/spec-027-verify
  pr: 75
  completed_at: 2026-12-02               # YYYY-MM-DD
  notes: "Verify subagent; tokens_total left null for the orchestrator to record the harness figure. Approved at ac849cf (code unchanged since 2a94e0c)."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-099: Strip policy presets while building the Exif block (DEC-009 within DEC-014)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-027 to an independent `claude-opus-5-5` verifier for the **verify** cycle. One run of `claude-sonnet-5-5` built it from HANDOFF-098. You did not write this code or these tests. Review them cold.

The spec adds `BlockOptions::with_policy(StripPolicy)`: the Exif block builder leaves out entries of the policy's categories, reports each as `OmitReason::Policy { category }`, and the self-check (`check_block`) reads the block back and fails with `BlockCheck::Policy` if the policy was not honoured. Two rules were decided by jysf and are not open for review, only for checking:
- **A policy never changes whether a source builds.** The value is read before the policy is applied, so an unreadable value still refuses, under any policy.
- **Uncategorised entries are kept under every preset, `All` and `Everything` included.** This differs from the JPEG strip and is accepted.

**What the builder reported, so you know where to look hardest:**
- **The red commit `09da901` carries the API as non-acting stubs**, so tests compile and fail at run time. The AC1 and refusal tests pass at red, because they assert that nothing changes.
- **AC2:** 14,168 checks (1,012 shapes × 7 policies × 2 orders), 448 refusals unchanged, 7,898 `Policy` omissions.
- **AC6:** each guard removed alone turns only its own test green-to-red.
- **AC7:** 80 placed files, no failure; red (i) 10 of 10; red (ii) reports 1, 2, 6, 8, 8 categories.
- **AC8:** `EXIF_BLOCK_SEEDS` 1,257 → 1,302; every older seed gained a leading byte 0; fuzz smoke 199,524 runs clean.
- **Deviations:** `policy_shapes()` is separate from `grid()` (so SPEC-026's records are unchanged); the live test judges 8 shapes, not 6; `POLICY_GUARDS` lives in `tests/fuzz_layout.rs`.
- **The builder's AC4 table is typed by hand in `tests/exif_block.rs`.** Check it is typed from DEC-009's table, not derived from `spec()` or `categorize`.

**Read first:**
- `AGENTS.md`: §12, §15 "During verify", and the oracle paragraphs.
- `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
- The SPEC-027 spec: Context, *Design measurements*, Outputs, AC1 to AC10, Failing Tests, Non-Goals.
- `HANDOFF-098-*.md`: the build brief and its handback.
- DEC-014's amendment "a strip policy while building" (2026-12-02); DEC-009 (the category table); DEC-008; DEC-015.

**The change:** `git diff origin/main origin/feat/spec-027-exif-block-presets` (PR #75). Code and tests: `src/write/block.rs`, `src/write/block_tests.rs`, `tests/exif_block.rs`, `tests/exif_block_policy_live.rs` (new), `tests/fuzz_layout.rs`, `tests/support/exif_block_shapes.rs`, `fuzz/shared/exif_block_invariants.rs`, `fuzz/seeds/exif_block/`, `CHANGELOG.md`, `README.md`.

**Toolchain:**
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. CI's clippy runs on **latest stable**: check both toolchains.
- macOS has no `timeout`, so use `perl -e 'alarm 8; exec @ARGV' --` (a longer alarm for batches).
- ExifTool 13.55 is installed. Run it, never read its source. **Never pass `-m`.** Never give it a 0x014A probe or `fuzz/seeds/tiff_ifd/two-hop-cycle`.
- Staged crate copies need separate `CARGO_TARGET_DIR`s.

**Housekeeping:**
- Work on a branch of your own, `claude/spec-027-verify`, from the feature branch's tip.
- Restore `fuzz/Cargo.lock` after any run that changes it. Never commit `decisions/INDEX.md`, and never `git stash` bare.
- Run anything over about 2 minutes in the background, and wait for it to finish before you report. Leave no background processes behind.
- Keep scratch scripts outside the repo, in `/private/tmp/claude-501/spec027-verify/`.

## Decisions that apply

- **`DEC-014`**, amendment 2026-12-02 (items 1–5): the option, which entries it takes, GPS goes whole, what a policy doesn't reach, the self-check.
- **`DEC-009`:** the categories and presets. The AC4 table must be typed from it.
- **`DEC-008`:** the strip's policy model, which the block reuses.
- **`DEC-015`:** the placer's contract (positions, base 8).

## Constraints that apply

- `oracle-must-be-shown-red`: AC6 and AC7.
- `exiftool-never-linked`.
- `test-before-implementation`: red `09da901`, green `17823c8`.
- `no-new-top-level-deps-without-decision`; `#![forbid(unsafe_code)]`; no panics on untrusted input.

## What to establish (evidence for each, not opinion)

1. **AC2's ordering is real.**
   - Read the classification in `src/write/block.rs`. Confirm the value is read (`Container::payload`) before the policy test, for every IFD, so `UnreadableValue` cannot be hidden by a policy.
   - Make a scratch source whose categorised entry has an unreadable value (for example, an offset past the end), and confirm it refuses identically with and without each preset.
   - Confirm the four earlier reasons still win over `Policy` (a cross-order multi-byte categorised entry is `ByteOrder`, 0x927C is `MakerNote`).
2. **The lookups are right.** Exif by `categorize(IfdKind::Exif, …)`, GPS always `Gps`, Interop by `categorize(IfdKind::Ifd0, …)`. Confirm the self-check (AC6a), the live check (AC7b) and the fuzz invariant use the same lookup and do not share a single helper that could be wrong for all three at once. If they do share one, say whether ExifTool's reading (AC7) is an independent check on it.
3. **The AC4 table is independent.** Compare `tests/exif_block.rs`'s typed table with DEC-009's table line by line. Confirm the test does not compute any cell from `spec()`/`categorize`.
4. **Every red-proof fails for the reason it claims.**
   - **AC6:** for (a), (b), (b'), (b''), (c), remove that one guard in a scratch copy and confirm only its test goes red. Could any test pass vacuously (for example a doctored plan that `check_block` refuses for a different `BlockCheck` reason)? Each must return `Err(BlockCheck::Policy)` specifically.
   - **AC7:** re-run `tests/exif_block_policy_live.rs` with `DIAMOND_EXIF_REQUIRE_ORACLE=1`. For red (i), confirm the failure is `entries differ` on the removed entries and not a side effect. For red (ii), confirm the category counts (1, 2, 6, 8, 8) are what DEC-009 says the preset holds among the shape's eight.
   - **AC8:** confirm each of the 7 plants in `each_exif_block_policy_guard_goes_red_when_planted` exercises the real invariant code (not a copy of it), and the green control runs.
5. **Faults the checks might miss.** In scratch copies of `src/write/block.rs`, try at least:
   - the Interop IFD looked up with `IfdKind::Exif` instead of `IfdKind::Ifd0`;
   - the GPS IFD dropped but its entries not reported (or reported twice);
   - a policy entry removed but reported with the wrong category;
   - the Exif IFD not written at all when the policy empties it;
   - the policy applied before the value read.
   For each, say which test, fuzz invariant or live check goes red. A fault nothing catches is a finding.
6. **AC3 edge cases.** A GPS-only source under `Gps` gives an empty block with both positions `None`; an empty GPS IFD in the source is not written under `Gps`; `policy/interop-all-categorised` under `AllPii` gives a zero-entry Interop IFD with 0xA005 kept. Confirm ExifTool prints no line and no warning for the zero-entry IFDs, in both orders.
7. **The fuzz change.**
   - The GPS rule in `placed_clean_holds` is exactly "no GPS IFD when the source has none or the set holds `Gps`", no looser.
   - The no-policy comparison build uses the default budget.
   - The seed count change (1,257 → 1,302) is explained by the +45 policy seeds, and the older seeds differ only by the leading byte. `cargo run --example fuzz_seeds` reproduces them with an empty porcelain.
   - Run `just fuzz-smoke exif_block` yourself.
8. **No change for callers without a policy (AC1, AC10).** `cargo run --example oracle_record` rewrites nothing. SPEC-026's live and replay tests pass unchanged.
9. **Docs.** `with_policy`'s doc comment covers the four points AC9 lists; `is_empty`'s doc says "nothing is left to write"; CHANGELOG and README match the behaviour.
10. **Red commit.** Judge whether `09da901` (stubs, AC1 and refusal tests green at red) meets `test-before-implementation`.
11. **Gates on 1.90.0, and clippy on latest stable too:**
    - `just lint`, `just lint-no-allow`, `just forbid-unsafe`;
    - `just deny`;
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`, with no skips;
    - `just mutation-oracle`;
    - `just validate`, `just cost-audit`;
    - `cargo fmt --check`.
    - PR #75's CI was green at `a38b315` when this brief was written; report its state at your tip.

Output exactly ONE verdict:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Write it into the `## Handback

### Execution notes

- **Branch / PR:** `claude/spec-027-verify` (from `ac849cf`); PR #75 (https://github.com/jysf/diamond-exif/pull/75)
- **Completed at:** 2026-12-02
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ APPROVED at `ac849cf` (code unchanged since `2a94e0c`).

**Verdict: ✅ APPROVED (at `ac849cf`).** No punch-list items. The notes below are observations, not defects.

Evidence per item. Fault injection was done in a scratch copy (`/private/tmp/claude-501/spec027-verify/copy`, its own target dir), with one fault at a time, reverted between runs. Each fault ran `--lib policy`, `--test exif_block policy`, `--test fuzz_layout exif_block`, `--test exif_block_policy_live` and `--test exif_block_live`, all with `DIAMOND_EXIF_REQUIRE_ORACLE=1`. The unmutated control was green on all five.

1. **AC2 ordering is real.** In `plan_table`, `container.payload(entry)` (which can fail with `UnreadableValue`) comes before the `policy_category` test. The four earlier reasons are all handled first, each with `continue`. This holds for every IFD, because the one function plans all three. Evidence:
   - Running a scratch source (GPSLatitude RATIONAL×3 at offset 0xFFFFF0) under none, `Gps` and `Everything` refuses identically. This is the builder's `policy_reads_the_value_before_leaving_an_entry_out`, and `refuse-unreadable-gps-value` × 7 policies does the same in `exif_block_policy_never_changes_a_refusal`.
   - Fault "policy before the value read" goes red in the unit test, AC2, the refusal test, the fuzz harness test and the seed sweep.
   - In AC4, 0x927C stays `MakerNote` under every preset. AC2's "non-Policy omissions equal" holds over 1,012 shapes × 7 × 2 orders, the `ByteOrder` shapes in `order_shapes()` included.
2. **The lookups.** The code uses Exif → `IfdKind::Exif`, GPS → `IfdKind::Gps`, Interop → `IfdKind::Ifd0`.
   - The plan and `check_block` share one helper, `policy_category`. So a fault in that mapping is invisible to the self-check: with the Interop IFD mutated to `IfdKind::Interop`, `check_block` still passes.
   - Independent lookups catch that fault:
     - the test's own `lookup` (AC2/AC3/AC5);
     - the hand-typed AC4 table;
     - the fuzz `lookup(code, tag)` in `exif_block_invariants.rs`, which is separate code (seed sweep red);
     - the live `violations()`, keyed on ExifTool's group name (AC7(a) red).
   - ExifTool's reading (AC7) is therefore a real independent check on the Interop mapping.
   - Mutating Interop to `IfdKind::Exif` turns nothing red, and cannot: `categorize(Exif, t) == categorize(Ifd0, t)` for every tag, since both fall to `by_id`. It is an equivalent mutant.
3. **The AC4 table is independent.** `ADDED` in `tests/exif_block.rs` matches DEC-009 line by line, `Rights` under `All` included (SPEC-033 amendment):
   - Gps: GPS×3
   - GpsAndDevice: +0xA431 Exif and Interop
   - AllPii: +0x9003, 0xA430, 0x9286, 0xA433, 0xC634 (MakerNote), Interop 0x9003 and 0x9286
   - All: +0x8298 Rights, 0xA439, 0x02BC, 0x83BB
   - Everything: +0x8773

   Categories and tags are literals. No cell is computed from `spec()` or `categorize`; the test only reads `preset.name()` to check the order.
4. **Red-proofs fail for the claimed reason.**
   - **AC6:** removing guard (a), (b) "not in set", (b) "not its tag's", or (c) alone turns only its own unit test red. With each guard removed, the doctored plan returns `Ok(())`, which means no other `BlockCheck` fires, so none of the proofs is vacuous.
     - Clause "not in set" fails at (b'').
     - Clause "not its tag's" fails at (b), and (b') targets the same clause.
   - **AC7:** re-run live with `DIAMOND_EXIF_REQUIRE_ORACLE=1`:
     - 8 shapes, 80 placed files judged (56 with an entry), 80 category checks.
     - Red (i): 10 of 10, asserting `entries differ`.
     - Red (ii): 1, 2, 6, 8, 8 per preset in both orders. This equals DEC-009's count of the 8 tag categories in each preset: Gps; +DeviceId; +Authorship, FreeText, Timestamps, CameraModel; +Rights, Software; the same 8.
   - **AC8:** all 7 plants call the real `exif_block_invariants::failures` (the file is `include!`d), and each has a green control on a policy seed.
5. **Faults the checks might miss.** Every fault but the equivalent mutant goes red:
   - Interop looked up as `Ifd0` → `Interop`: AC2, AC4, AC5 and AC3 interop tests; the fuzz seed sweep and plants; the live test.
   - Interop looked up as `Exif`: equivalent mutant (item 2), not a gap.
   - GPS dropped and its entries unreported, or reported twice: the self-check (`Omissions`) fails the write, so the unit, AC2/3/4, fuzz layout and live tests go red.
   - GPS IFD discarded along with its omissions, so the plan stays self-consistent: the self-check cannot see this. AC2, AC3, AC4, both unit GPS tests and the fuzz harness and seeds go red.
   - Wrong category (DeviceId reported as Timestamps): self-check (b) fails the write, so the unit, AC2, AC4, AC5, fuzz and live tests go red.
   - Exif IFD not written when the policy empties it: the self-check passes, but the AC3 test, AC1 (the empty custom set) and the fuzz seed sweep (`placed_clean_holds` presence) go red. The live test does not, because no live shape empties the Exif IFD.
   - Policy applied before the value read: see item 1.
   - GPS IFD kept under `Gps`: unit (c), AC2/3/4/5, fuzz and live tests go red.
6. **AC3 edge cases.** Covered by `exif_block_policy_gps_leaves_the_gps_ifd_out` and `..._empties_interop_and_keeps_its_pointer`, all green:
   - GPS-only under `Gps` gives `len 0` with both positions `None`.
   - An empty source GPS IFD is not written under `Gps`.
   - `interop-all-categorised` under `AllPii` gives a zero-entry Interop IFD, and 0xA005 is kept.

   ExifTool 13.55 was run with the judge's selectors on placed files in both byte orders (same and other) for `policy/interop-all-categorised` (le, be) under AllPii and an emptied Exif IFD (le, be). It printed only `ExifIFD:ExposureTime` (or nothing at all), and no Interop line and no warning for the zero-entry IFDs.
7. **The fuzz change.**
   - The GPS rule is exactly `pg.is_none() == (sg.is_none() || gps_gone)`.
   - The no-policy comparison builds use `options(asked, None)`, which is the default budget (no `with_max_len`).
   - Seeds go from 1,257 to 1,302 = +45 files, all `policy-*`. Every older seed is the old file with byte 0 inserted at index 2, except `short-empty` and `short-one-byte` (0 and 1 bytes), which are unchanged as expected.
   - `cargo run --example fuzz_seeds` left a clean porcelain (only `fuzz/Cargo.lock`, which was restored).
   - `just fuzz-smoke exif_block`: 89,676 runs in 61 s, clean.
8. **No change without a policy.** `cargo run --example oracle_record` re-recorded all 610 exif-block records (and the others) with no diff. SPEC-026's replay and live tests (`exif_block_oracle`, `exif_block_live`) pass. AC1 is green over every shape, with no policy and with the empty set.
9. **Docs.**
   - `with_policy`'s doc covers all four AC9 points (block only and IFD0 is the caller's; no-category entries kept under `All`/`Everything`; no may-hold, so use `audit::preview`; the Interop lookup), and also GPS-whole and the refusal rule.
   - `is_empty` says "nothing is left to write".
   - CHANGELOG (Unreleased → Added) and README match the behaviour.
10. **Red commit `09da901`.** All 17 tests in the spec's Failing Tests list (by name, the AC8 plant test included) exist at `09da901`, with non-acting API stubs so they compile. The AC1 and refusal tests pass at red because they assert "nothing changes", which is inherent to their content. The behaviour tests fail at run time. Implementation followed in `17823c8`. This meets `test-before-implementation`.
11. **Gates.**
    - On 1.90.0, all pass: `just lint`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just mutation-oracle`, `just validate`, `just cost-audit`, `cargo fmt --check`.
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` passes: 1,711 passed, 0 failed, no SKIP. The 25 ignored are all the `env_limit_child` timeout helper, ignored by design.
    - Clippy `-D warnings` on stable 1.100.1 passes for the crate and the fuzz graph.
    - No dependency change; `#![forbid(unsafe_code)]` untouched.
    - PR #75 CI at `ac849cf`: every job passed except `test (with pinned ExifTool, oracle REQUIRED)`, which was still pending when checked. The orchestrator should confirm it before merge.

### Cost self-report

- **Tokens (total):** null. This is a verify subagent, and the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** ~60
- **Source of the number:** harness report (to be recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none beyond those the builder reported. `policy_shapes()` is separate from `grid()`, the live test judges 8 shapes, and `POLICY_GUARDS` lives in `tests/fuzz_layout.rs`. All three are reasonable.
- **Follow-up work identified:**
  - Optional: a live shape whose Exif IFD a policy empties, so ExifTool, and not only the library tests and fuzz, would catch "emptied Exif IFD not written".
  - Optional: a 2-byte seed (base word, no policy byte).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The brief's fault "Interop looked up with `IfdKind::Exif`" is an equivalent mutant: `categorize` gives the same result for Exif and IFD0. The fault that matters is `IfdKind::Interop`, which I tested instead.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — I would start the scripted fault matrix first, in a scratch copy with its own target dir, as I did here, and read code while it runs. It was the biggest time cost.
