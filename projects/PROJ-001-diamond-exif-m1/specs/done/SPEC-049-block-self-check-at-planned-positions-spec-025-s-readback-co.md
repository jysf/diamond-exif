---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-049
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: XS                   # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: XS            # stamped at ship: what it ACTUALLY took, same scale.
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
  stage: STAGE-014
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-sonnet-5-5      # HANDOFF-135
  created_at: 2026-12-07

references:
  decisions: [DEC-015, DEC-014]
  constraints: [test-before-implementation]
  related_specs: [SPEC-025, SPEC-041]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-014's <capability>". Optional; null is acceptable.
value_link: "The block self-check catches an offset redirected to an identical value (STAGE-014: a stronger self-check)."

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
  tokens_estimate: 250000            # XS, one check in src/ plus two unit tests; SPEC-052 (XS) took 277,784
  sessions:
    - cycle: build
      handoff: HANDOFF-135
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 104517
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2026-12-07
      notes: "tokens_total left null by the builder: the orchestrator records the harness figure. tokens_total 104,517 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens) of a later notification that arrived after ship and superseded the 103,325 (751,527 ms) and 102,752 (623,094 ms) figures; corrected at the STAGE-014 close (2026-12-07). duration_minutes stays 13 (751,527 ms, 12.5 minutes rounded up, the builder's working time): the later notification's duration_ms of 23,798,397 (397 minutes) counts idle wall-clock time after the build ended. Replaces the builder estimate of 25 minutes. estimated_usd null."
    - cycle: verify
      handoff: HANDOFF-136
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 124425
      estimated_usd: null
      duration_minutes: 19
      recorded_at: 2026-12-07
      notes: "tokens_total left null by the verifier: the orchestrator records the harness figure. Verdict APPROVED at 707bbee (code at efa975f); tokens_total 124,425 and duration_minutes 19 recorded by the orchestrator from the final harness task-notification <usage> (subagent_tokens, 35 tool uses, duration_ms 1,104,431, 18.4 minutes rounded up), replacing the verifier estimate of 30 minutes."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-07
      notes: "Main-loop, not separately metered (design and ship are counted in STAGE-014's orchestration cost at its close)."
  totals:
    tokens_total: 228942
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-07
---

# SPEC-049: Block self-check at planned positions: SPEC-025's readback compares each value where its offset points, not where the plan placed it, so 4 of 28,304 single-bit flips pass (an offset redirected to another entry with an identical value); found at SPEC-041 verify round 2, pre-existing

## Context

The Exif block's self-check (SPEC-025, `check_block` in `src/write/block.rs`) parses the written block back. For each kept entry it compares the tag, type, count and payload, reading the payload with `Container::parse` + `parsed.payload(entry)`, which follows the entry's own offset. It never checks that the offset is the one the plan gave the value (`Kept::value_at`). Its last loop ("Length") checks only that every out-of-line value lies inside the block.

So a block whose entry points at another entry's value passes, as long as the two values are byte-identical. The redirected entry still reads the right value, but the block is not the one planned, and the bytes at the planned place are unreferenced. SPEC-041's verify (HANDOFF-095) found 4 of 23,712 single-bit flips that pass in round 1, and 4 of 28,304 in round 2. Two entries holding identical values is ordinary: DateTimeOriginal equals DateTimeDigitized in most camera files.

The public doc of `BlockCheck::Length` already promises the check: "The block's length, or a value's place, is not the plan's." The code does not keep it. This spec makes the code keep the documented promise. No API, DEC or error-variant change is needed.

Pre-existing since SPEC-025; moved from STAGE-007's backlog.

### Measured at design (scratch on `dadf812`, Rust 1.90.0, probes reverted)

**The sweep population.** Every single-bit flip of every byte of the written block, passed to `check_block(&plan, base, &flipped)`, over:
- three unit-test sources: `sample(be)`, `slack_source(be)`, and the new `twins_source(be)` (below);
- both source orders (`be` in `[false, true]`);
- both build orders (`plan(&data)` and `cross_plan(&data, be)`);
- four bases: `[8, 16, 1000, 4096]`.

Block lengths, the same in every order: `sample` 154, `slack_source` 56, `twins_source` 188. Then 398 bytes × 4 (order × build order) × 4 bases × 8 bits = **50,944 flips**.

**`twins_source(be)`**, in the planned layout (block-relative `value_at`, lengths in bytes):

| IFD | entry | value | `value_at`, length |
|---|---|---|---|
| Exif | 0x829A ExposureTime RATIONAL 1 | 1/250 | 84, 8 |
| Exif | 0x829D FNumber RATIONAL 1 | 1/250 | 92, 8 |
| Exif | 0x9003 DateTimeOriginal ASCII 20 | `2031:02:03 04:05:06\0` | 100, 20 |
| Exif | 0x9004 DateTimeDigitized ASCII 20 | the same | 120, 20 |
| GPS | 0x0002 GPSLatitude RATIONAL 3 | 50/1 4/1 0/1 | 140, 24 |
| GPS | 0x0004 GPSLongitude RATIONAL 3 | the same | 164, 24 |

`exif_position() == Some(0)`, `gps_position() == Some(54)`, `len() == 188`. IFD0 holds 0x8769 → Exif and 0x8825 → GPS.

**Before the fix (code at `dadf812`):** 16 of 50,944 flips pass `check_block`. Every one is in `twins_source`, at base 16 or 4096, and flips bit 3 of a RATIONAL's offset:
- `base + 84` and `base + 92` differ in bit 3 alone for those two bases.
- So one flip sends 0x829A to 0x829D's value, or the reverse.
- That gives 2 flips per (order, build order, base): 2 × 4 × 2 = 16.

The ASCII pair (20 apart) and the GPS pair (24 apart) cannot be reached by one bit flip. A targeted rewrite of the offset reaches them.

**After the fix:** the "Length" loop compares each kept entry's parsed range with its planned one. All 454 lib tests, `--test exif_block` (35) and `--test exif_block_policy_live` (15 + 1 ignored) pass. The sweep gives 0 passes. Each flip fails one of four checks:

| check | flips |
|---|---|
| `Entries` | 48,160 |
| `Parse` | 2,430 |
| `Positions` | 338 |
| `Length` | 16 |
| total | 50,944 |

`Length` is reached by exactly the 16 redirects; before the fix no flip in the sweep failed `Length`. The 24 targeted redirects all fail with `Err(BlockCheck::Length)`: each identical-value pair in each direction, at base 8, in 2 orders × 2 build orders. A variant that compared positions inside the entries loop (failing `Entries`) also gave 0 passes. It was rejected, because `BlockCheck::Length`'s doc names "a value's place".

## Goal

`check_block` compares every out-of-line value at the place the plan gave it, as `BlockCheck::Length` documents. The sweep's 16 passing flips become 16 `Length` failures, and a permanent unit test holds the sweep at 0 passes.

## Inputs

- `src/write/block.rs`:
  - `check_block` (line ~1270), above all its last loop "Length: every out-of-line value lies inside the block" (~1464);
  - `Kept::value_at` and `Kept::payload` (~750);
  - the `BlockCheck` doc (~236).
- `src/tiff/mod.rs`: `Container::payload_range` (~863). It returns `None` for a value of at most 4 bytes (inline), else `Some(at..at + len)` in image coordinates.
- `src/write/block_tests.rs`: `build`, `e`, `ptr`, `ascii`, `rationals`, `sample`, `slack_source`, `plan`, `cross_plan`, `entry_at`, and `check_block_cross_order_accepts_what_it_wrote` (~1193).

## Outputs

The new state, tabulated:

| what | where | value |
|---|---|---|
| the "Length" loop | `check_block` | for each `(table, ifd)` in `plan.tables.iter().zip(&found)`, and each `(kept, entry)` in `table.kept.iter().zip(ifd.entries())`: `parsed.payload_range(entry)` must equal `Some(base_at + value_at .. base_at + value_at + kept.payload.len())` when `kept.value_at` is `Some`, and `None` when it is `None`; otherwise `Err(BlockCheck::Length)`. It replaces the "inside the block" loop: a planned range lies inside the block, so the old property follows. |
| loop comment | `check_block` | `// Length: every out-of-line value is at the place the plan gave it (so inside the block).` |
| `twins_source(be: bool) -> Vec<u8>` | `block_tests.rs` | `build(be, &[ifd0, exif, gps])` with IFD0 `[ptr(0x8769, 1), ptr(0x8825, 2)]`; Exif `[e(0x9003, ASCII, n, dt.clone()), e(0x9004, ASCII, n, dt), e(0x829A, RATIONAL, 1, rationals(be, &[(1, 250)])), e(0x829D, RATIONAL, 1, rationals(be, &[(1, 250)]))]` where `(n, dt) = ascii("2031:02:03 04:05:06")`; GPS `[e(0x0002, RATIONAL, 3, rationals(be, &[(50, 1), (4, 1), (0, 1)])), e(0x0004, RATIONAL, 3, rationals(be, &[(50, 1), (4, 1), (0, 1)]))]` |
| sweep total | new test | 50,944 |
| sweep passes | new test | 0 |
| sweep `Length` failures | new test | exactly 16 |
| targeted redirects | new test | 24, each `Err(BlockCheck::Length)` |
| CHANGELOG | `[Unreleased] → Fixed` | one entry (AC4) |

Nothing else changes: no public item, no DEC, no fuzz seed or pin, no integration test.

## Acceptance Criteria

- [ ] **AC1. The check.** `check_block`'s last loop is the "Length" loop in the Outputs table, and it fails `Err(BlockCheck::Length)` on a kept entry whose parsed range is not its planned one. Every block the plan writes still passes. All existing lib, `exif_block`, `exif_block_policy_live` and fuzz-smoke tests pass unchanged.
- [ ] **AC2. Targeted redirects.** For `twins_source`, in both source orders and both build orders, at base 8: for each identical-value pair `(0x829A, 0x829D)`, `(0x9003, 0x9004)` and `(0x0002, 0x0004)`, in each direction, copy the target entry's 4 offset bytes over the other's. `check_block` returns `Err(BlockCheck::Length)` for all 24. The unflipped block passes (`Ok(())`).
- [ ] **AC3. The sweep.** The population in "Measured at design" (3 sources × 2 orders × 2 build orders × 4 bases × every bit of every byte) is exactly 50,944 flips. None passes `check_block`, and exactly 16 fail with `BlockCheck::Length`. Before the sweep, the test asserts that the population contains a one-bit redirect: for `twins_source`, `(base + 84) ^ (base + 92) == 8` at base 16. It reads 84 and 92 from the plan (the `value_at` of 0x829A and 0x829D), not as literals, and also asserts the two values are byte-identical.
- [ ] **AC4. CHANGELOG.** One `[Unreleased] → Fixed` entry. It states that the block self-check now checks each out-of-line value at its planned place, gives the before/after numbers (16 of 50,944 flips passed before, 0 after; SPEC-041's verify saw 4 of 28,304), and says `write` output is unchanged for every block the plan builds.
- [ ] **AC5. Red without the fix.** With the new loop reverted to the "inside the block" loop, AC2 fails (the entries pass, since the values are identical) and AC3 fails (16 passes, 0 `Length`). The builder runs this and records both outcomes in the handback.

## Failing Tests

Written in design; the builder adds them to `src/write/block_tests.rs` first, sees them red, then changes `check_block`.

- **`src/write/block_tests.rs`**
  - `twins_source` (helper; the Outputs table gives it exactly).
  - `self_check_rejects_an_offset_redirected_to_an_identical_value`: asserts AC2.
    - The helper `entry_at(order_be, &block, table_at, tag)` finds each entry. Use the block's order (`be` for `plan`, `!be` for `cross_plan`), and the table position `p.exif_position()` or `p.gps_position()`.
    - The test copies `block[ey + 8..ey + 12]` over `block[ex + 8..ex + 12]`.
    - It asserts `check_block(&p, 8, &corrupted) == Err(BlockCheck::Length)` and counts 24 cases.
  - `every_single_bit_flip_fails_the_self_check`: asserts AC3. It runs the full population, counting the total, the passes and the `Length` failures, then asserts `total == 50_944`, `passes == 0` and `length == 16`. On failure it prints the first few passing `(source, be, cross, base, byte, bit)` tuples.
  - `check_block_cross_order_accepts_what_it_wrote`: extend its source list with `twins_source(src_be)`.

## Non-Goals

- Pinning any other part of the flip distribution (`Entries`, `Parse`, `Positions`): those counts depend on check order, not on this fix.
- Changing which check fires first, or adding a `BlockCheck` variant.
- The strip, TIFF or JPEG self-checks (`src/write/verify.rs`): other code, not reported to have this gap.
- Oracle or fuzz changes; the `exif_block` fuzz target already runs `write`, and so runs the stronger check.
- SPEC-050 and SPEC-053 (oracle judging), the rest of STAGE-014.

## Notes for the Implementer

- `payload_range` works in image coordinates, so the planned range is `base_at + value_at`, not `value_at`. `base_at` is already bound in `check_block`.
- The interop pointer (`kept.interop_pointer`) has `value_at == None`, and its 4-byte LONG gives `payload_range == None`, so the same rule covers it. An inline value (at most 4 bytes) has `value_at == None` too.
- `zip` matches kept entries to parsed entries by index. That is sound because the entries loop above has already checked the counts and that each tag matches.
- Keep the five-lint deny set: no indexing, no `unwrap`, no arithmetic overflow in `src/` (use `checked_add` / `saturating_add` as the surrounding code does). The test module already allows them.
- `cargo test --lib` runs the sweep in about a second in debug; no `#[ignore]`.

---

## Reflection

1. **What would I do differently next time?**
   — Nothing material. The design measured the population first (block lengths, the 16 passing flips and where they sit, the distribution after the fix), so every number the build asserted reproduced and the verify found nothing. SPEC-052's lesson (measure what already exists, not only what you add) was applied: the sweep counted the existing sources' flips, not only the new twins source's.

2. **Does any template, constraint, or decision need updating?**
   — No. `BlockCheck::Length`'s doc already promised the check; the code now keeps it. The verifier showed two mutants (compare only the range start; skip `None` entries) equivalent once the Entries check has passed, not gaps.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. The other self-checks (`src/write/verify.rs`) were out of scope and have no reported gap of this kind.

4. **Where was the worst defect caught?**
   — none

5. **What can a user do now that they couldn't before?**
   — Before, a block whose entry pointed at another entry's byte-identical value passed the write self-check (16 of 50,944 single-bit flips passed; SPEC-041's verify saw 4 of 28,304); now every one of the 50,944 fails, the 16 as `BlockCheck::Length`, so `write` returns only bytes laid out exactly as planned.
