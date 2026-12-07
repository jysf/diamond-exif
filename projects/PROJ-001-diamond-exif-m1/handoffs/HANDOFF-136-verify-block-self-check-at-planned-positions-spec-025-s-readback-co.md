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
  id: HANDOFF-136
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-049

project:
  id: PROJ-001
  stage: STAGE-014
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
  status: completed                  # completed | blocked | rejected
  agent: claude-opus-5-5                   # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                 # verify handoffs: approved | punch-list | rejected
  basis: agent-result                   # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 124425             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 19
  branch: chore/spec-049-block-self-check-planned-positions
  pr: https://github.com/jysf/diamond-exif/pull/96
  completed_at: 2026-12-07               # YYYY-MM-DD
  notes: "tokens_total left null by the verifier: the orchestrator records the harness figure. Verdict APPROVED at 707bbee (code at efa975f); tokens_total 124,425 and duration_minutes 19 recorded by the orchestrator from the final harness task-notification <usage> (subagent_tokens, 35 tool uses, duration_ms 1,104,431, 18.4 minutes rounded up), replacing the verifier estimate of 30 minutes."                  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-07
---

# HANDOFF-136: Block self-check at planned positions (SPEC-049) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-049 to an independent `claude-opus-5-5` (verifier) for the **verify** cycle. You did not build this. Review it cold, and check every claim against git and disk yourself; do not take the build handback's numbers on trust.

- **PR:** #96, branch `chore/spec-049-block-self-check-planned-positions`.
- **Design:** `4a28d34`.
- **Build commits:** red `55fe4ce`, green `efa975f`. The handback commits `b286c06` and `a7a9fc7` follow, then the orchestrator's cost commit.

This is the stage's only `src/` change: the last loop of `check_block` in `src/write/block.rs`.

You make no code changes: you return one verdict.

## Context the Receiving Agent Needs

### Primary

1. `AGENTS.md` §12 and §15 ("During verify").
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-049-block-self-check-at-planned-positions-spec-025-s-readback-co.md`**: Context, Measured at design, the Outputs table, AC1 to AC5, Failing Tests and Non-Goals.
4. The build handback: `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-135-*.md`.
5. `src/write/block.rs`:
   - `BlockCheck` (~236), with its `Length` doc;
   - `Kept`;
   - `check_block` (~1270–1490), the whole function, not only the diff;
   - `encode`.
6. `src/tiff/mod.rs`: `Container::payload` and `Container::payload_range` (~831–872).
7. `src/write/block_tests.rs`: the new `twins_source`, `twins_plans`, the two new tests, and the extended `check_block_cross_order_accepts_what_it_wrote`.

### Branch contents you should expect

- **Code diff against `origin/main`:** `src/write/block.rs` (the "Length" loop only), `src/write/block_tests.rs`, and `CHANGELOG.md` (one `[Unreleased] → Fixed` entry).
- **Records:** `projects/`.
- Anything else is a finding.

### What to check

1. **Red then green.**
   - At `55fe4ce`, `block.rs` equals `origin/main`'s, and both new tests fail for the spec's reasons:
     - the redirect test returns `Ok(())`;
     - the sweep reports 16 passes and 0 `Length`.
   - At the tip, everything passes.
2. **AC1, the check.** It compares `payload_range` to the planned range in image coordinates (`base_at + value_at`). Then think adversarially about soundness:
   - Is the `zip` of kept to parsed entries sound at that point in `check_block`? Which earlier checks guarantee equal counts and tags?
   - Can any kept entry legitimately have `value_at == None` but a parsed `Some` range, or the reverse? Consider inline values, count-0 entries, the 0xA005 pointer, and cross-order conversions that change the payload but not its length.
   - Does any block that `exif_block` plans now fail `write`? Cover:
     - every block in `tests/exif_block.rs`;
     - every policy shape;
     - the fuzz smoke run.
   - Is any check from the old loop lost? The old loop ran over every parsed entry; the new one runs over the zipped pairs.
3. **AC2, targeted redirects.** There are 24 cases, each `Err(BlockCheck::Length)`, and the unflipped block passes. The test uses the right byte order for `cross_plan`, and the right table position.
4. **AC3, the sweep.**
   - Re-derive 50,944 from the block lengths yourself.
   - Confirm the asserted `passes == 0` and `length == 16`.
   - Confirm the one-bit-redirect guard reads 84 and 92 from the plan, not from literals, and checks that the two values are byte-identical.
   - **Show red independently of the red commit.** In a scratch clone of the tip, restore the old "inside the block" loop: the sweep and the redirect test must fail.
   - Also try at least two more mutants of the new loop, and record which tests catch each. Candidates:
     - compare only `range.start`;
     - drop the `None` arm (skip entries with no planned place);
     - use `value_at` without `base_at`;
     - iterate only `plan.tables.first()`.
5. **AC4, CHANGELOG.** It is accurate: before and after numbers, and the statement that `write` output is unchanged for every planned block.
6. **AC5, the builder's revert.** The handback records it; compare it with your own red-showing in item 4.
7. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (0 `SKIP` lines);
   - `just validate`;
   - `just cost-audit`;
   - `just fuzz-smoke exif_block`;
   - `git diff --quiet origin/main -- fuzz/ tests/oracle-fixtures/ decisions/`;
   - `gh pr checks 96`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Clippy also runs on stable 1.100.1.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Do scratch and mutation work under `/private/tmp/claude-501/spec049-verify/`, in a clean clone with its own `CARGO_TARGET_DIR`.
  - In the worktree you may run tests, but you must leave `git status` clean apart from your handback edit.
  - Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST or ❌ REJECTED. A punch list sizes each item S, M or L, names the file and line, and says what would fix it. Write the evidence for each check into this file's `## Handback`.

## Out of Scope

- Making fixes (the orchestrator routes them).
- Other self-checks (`src/write/verify.rs`), new `BlockCheck` variants, check order, oracle or fuzz changes.
- Pinning the sweep's `Entries` / `Parse` / `Positions` counts (a spec Non-Goal).

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `verdict`;
   - `basis: agent-result`;
   - `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section.
3. Set `handoff.status` and `handback.status` → `completed`.
4. Commit on the branch, ending the message with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence for each check.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-049-block-self-check-planned-positions`; https://github.com/jysf/diamond-exif/pull/96
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes (AC1 to AC5, each checked below)
- **For `verify`:** ✅ APPROVED at `707bbee` (code at `efa975f`; `src/` and `CHANGELOG.md` are identical at both).

Toolchain: `RUSTUP_TOOLCHAIN=1.90.0`; stable is `cargo 1.100.1`. Scratch work was done in a clean clone at `/private/tmp/claude-501/spec049-verify/repo` with `CARGO_TARGET_DIR=/private/tmp/claude-501/spec049-verify/target`. Every mutant was restored with `git checkout`, and the clone's `git status` is clean.

**Branch contents.** `git diff --name-only origin/main HEAD` (origin/main = `dadf812`) lists:
- `CHANGELOG.md`;
- `src/write/block.rs`: the "Length" loop only, +18 −7;
- `src/write/block_tests.rs`;
- four files under `projects/`: HANDOFF-135, HANDOFF-136, the SPEC-049 spec and its timeline.

Nothing else is on the branch. `git diff --quiet origin/main -- fuzz/ tests/oracle-fixtures/ decisions/` exits 0.

**1. Red then green.**
- At `55fe4ce`, `git diff --quiet origin/main 55fe4ce -- src/write/block.rs` exits 0. The red commit touches only `block_tests.rs`, and `block_tests.rs` is unchanged from `55fe4ce` to the tip.
- Run at `55fe4ce`, both new tests fail for the spec's reasons:
  - `self_check_rejects_an_offset_redirected_to_an_identical_value`: `left: Ok(())`, `right: Err(Length)`.
  - `every_single_bit_flip_fails_the_self_check`: `sweep: total 50944, passes 16, length 0`. The passing flips are all twins, at base 16 or 4096, bit 3, on bytes 10/22 (LE block) or 13/25 (BE block).
  - `check_block_cross_order_accepts_what_it_wrote` passes.
- At the tip, `cargo test --lib` gives 455 passed, and the sweep prints `total 50944, passes 0, length 16`.

**2. AC1, the check.** The new loop compares `parsed.payload_range(entry)` with `Some(base_at + value_at .. + kept.payload.len())`, or with `None` when `value_at` is `None`. The arithmetic is checked (`checked_add`, `try_from`) with no indexing, so the five-lint set holds.

Soundness:
- **The `zip` is sound.** Parse checks `parsed.ifds().len() == plan.tables.len() + 1`. `found` gets one IFD per table, in plan order, each at its planned offset. The Entries loop checks `ifd.entries().len() == table.kept.len()` and, by index, that tag, type and count match. So both `zip`s pair like with like, and neither drops an element.
- **`value_at` and `payload_range` agree on every block that passes Entries.**
  - `value_at` is `Some` exactly when the planned payload is longer than 4 bytes (the interop pointer counts as 0).
  - `payload_range` is `Some` exactly when `count × size > 4` and the range lies in the blob.
  - Entries has already checked type and count equal, and `parsed.payload(entry) == kept.payload`. So the lengths are equal, and the range was readable.
  - Inline values and count-0 entries are `None`/`None`. 0xA005 (LONG, count 1, 4 bytes) is `None`/`None`.
  - A cross-order conversion keeps the length, and Entries' payload comparison already proves it.
  - So no planned entry can be `None` on one side and `Some` on the other. The only new way to fail is a range at another place.
- **No old check is lost.** The old loop ran over every entry of every `found` IFD. `found` holds only the block's IFDs, never the scratch IFD0. The new loop covers exactly those entries, because the counts are equal. A planned range lies in `[base_at, base_at + len)`, and len was checked first, so "inside the block" still follows.
- **No planned block fails `write`.** `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` exits 0: 1789 passed, 0 failed, 26 ignored, 0 `SKIP` lines.
  - `tests/exif_block.rs`: 35 passed.
  - `exif_block_policy_live`: 15 passed, 1 ignored. It covers every policy shape.
  - `exif_block_live`, `_oracle`, `_order_sweep_live` and `_sweep_live` are all green.
  - `just fuzz-smoke exif_block`: `Done 32768 runs in 61 second(s)`, exit 0, no crash.

**3. AC2, targeted redirects.** There are 3 pairs × 2 directions × 2 source orders × 2 build orders = 24 cases. The test asserts `cases == 24` and `Ok(())` on the unflipped block.
- `twins_plans` pairs `plan` with `be` and `cross_plan` with `!be`. That is the byte order of the block each one writes.
- `table_at` is `exif_position()` for the Exif pairs and `gps_position()` for the GPS pair.
- `entry_at` `unwrap`s the tag search. A wrong order or position would therefore panic, not pass.

**4. AC3, the sweep.**
- **The total, re-derived.** A scratch test printed `write(8).len()` for every source × order × build order: sample 154, slack 56, twins 188, the same in every combination. (154 + 56 + 188) = 398 bytes; 398 × 2 × 2 × 4 bases × 8 bits = **50,944**.
- **The layout.** The scratch print matches the spec's table:
  - twins `exif_position` is `Some(0)` and `gps_position` is `Some(54)`;
  - the Exif `value_at`s are 0x829A→84, 0x829D→92, 0x9003→100 and 0x9004→120, the RATIONALs 8 bytes each and the dates 20.
- **The asserts.** The test asserts `total == 50_944`, `passes == 0` and `length == 16`.
- **The guard** reads `value_at` of 0x829A and 0x829D from the plan's Exif table, not from literals. It asserts `x.payload == y.payload` and `(16 + vx) ^ (16 + vy) == 8`: 100 ^ 108 = 8.
- **Red, shown independently, and mutants.** Each mutant was applied to a clean clone of the tip and checked with the full `cargo test --lib` (455 tests):

| mutant | result | caught by |
|---|---|---|
| M0: the old "inside the block" loop restored from `dadf812` | FAILED, 453 pass / 2 fail; sweep `passes 16, length 0` | redirect test, sweep |
| M1: compare only `range.start` | 455 pass, **survives** | none (equivalent, see below) |
| M2: `None => continue` (skip entries with no planned place) | 455 pass, **survives** | none (equivalent, see below) |
| M3: `value_at` without `base_at` (`start = 0`) | FAILED, 423 / 32 | redirect test, sweep, plus 30 others |
| M4: only the first table (`.take(1)`) | FAILED, 454 / 1 | redirect test only (its GPS pair); the sweep's one-bit redirects are in the Exif table, which is first |
| M5: end = start (`checked_add(0)`) | FAILED, 423 / 32 | redirect test, sweep, plus 30 others |

- **M1 is equivalent.** Once Entries has passed, the parsed length equals `kept.payload.len()`, so the end follows from the start.
- **M2 is equivalent.** As shown in item 2, `value_at == None` implies `payload_range == None` on every block that passes Entries.

These two are not test gaps: no input can tell them apart from the real code.

**5. AC4, the CHANGELOG.** There is one `[Unreleased] → ### Fixed` entry. It is accurate:
- **What changed:** each value is now checked at its planned place.
- **Before and after:** 16 of 50,944 passed before and 0 after, with all 16 now failing `Length`.
- **SPEC-041's numbers:** "4 of 28,304" matches HANDOFF-095 line 480.
- **`write` output:** "unchanged for every block the plan builds" holds. `encode` is untouched, and the check is only stricter on blocks that every suite and the fuzz smoke still accept.

**6. AC5, the builder's revert.** HANDOFF-135 records the old loop restored and both outcomes: the redirect test fails at `0x829a -> 0x829d` with `Ok(())`, and the sweep prints `total 50944, passes 16, length 0`. My M0 reproduces this exactly.

**7. Gates at the tip (`707bbee`).**

| gate | result |
|---|---|
| `just lint` | exit 0 |
| `just lint-fuzz` | exit 0; `git status` clean afterwards |
| `cargo fmt --check` | exit 0 |
| `cargo +stable clippy --all-targets -- -D warnings` (1.100.1) | exit 0 |
| `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` | exit 0: 1789 passed, 0 failed, 26 ignored, 0 `SKIP` |
| `just validate` | ok: 54 artifacts have valid front matter, 239 parse |
| `just cost-audit` | ok |
| `just fuzz-smoke exif_block` | 32,768 runs in 61 s, exit 0; `fuzz/Cargo.lock` unchanged |
| `git diff --quiet origin/main -- fuzz/ tests/oracle-fixtures/ decisions/` | exit 0 |
| `gh pr checks 96` | 28 of 28 pass on `707bbee`, including MSRV 1.90.0, `test (with pinned ExifTool, oracle REQUIRED)` and the 60 s `exif_block` fuzz smoke |

PR #96 is OPEN and MERGEABLE, with head `707bbee` and auto-merge off.

### Cost self-report

- **Tokens (total):** null. The orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 30 (estimate)
- **Source of the number:** none available to the agent; the harness report goes through the orchestrator

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none. The builder added one test helper, `twins_plans`, which the spec did not list; it is test-only and harmless.
- **Follow-up work identified:**
  - none. M1 and M2 survive only because they are equivalent mutants (see item 4).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The measured numbers reproduced exactly.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. A note that some suggested mutants (start-only, skip-`None`) are equivalent, given the Entries check, would have saved a soundness pass.

3. **If you did this task again, what would you do differently?**
   — Start `just test` in the background straight away, and script the mutants from the beginning, as I did here.
