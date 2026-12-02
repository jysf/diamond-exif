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

Write it into the `## Handback` section and into `handback.verdict` (approved | punch-list | rejected). Set `handback.agent`, `basis: agent-result`, `branch`, `pr: 75` and `completed_at`. Leave `tokens_total` null with a note; the orchestrator records the harness figure. Commit the handback on your branch and push it.

## Budget

About 150 tool calls or 350k context. If you get near either, report what you established and what you did not, then stop. Do not leave background work running when you report.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block above AND the `## Handback` section below.**

1. Fill the `handback:` front-matter (verdict, agent, basis, branch, pr, completed_at; `tokens_total: null` with a note).
2. Fill the `## Handback` section, the reflection included.
3. Set `handoff.status` → `completed` and `handback.status` → `completed` (or `blocked` if you could not finish, saying what blocked you).
4. Commit on `claude/spec-027-verify`, push, and return your verdict.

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
