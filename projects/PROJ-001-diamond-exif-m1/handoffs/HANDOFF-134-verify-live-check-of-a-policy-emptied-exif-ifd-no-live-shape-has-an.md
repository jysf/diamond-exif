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
  id: HANDOFF-134
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-052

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5                # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                 # verify handoffs: approved | punch-list | rejected
  basis: agent-result                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 135204             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 15
  branch: chore/spec-052-live-policy-emptied-exif-ifd
  pr: https://github.com/jysf/diamond-exif/pull/95
  completed_at: 2026-12-07            # YYYY-MM-DD
  notes: "tokens_total is null: the orchestrator records the harness figure. Verdict approved at c576983 (code tip; this handback commit adds only the record). tokens_total 135,204 and duration_minutes 15 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 41 tool uses, duration_ms 906,288), replacing the verifier's estimate of 35 minutes."
  synced_at: 2026-12-07
---

# HANDOFF-134: Live check of a policy-emptied Exif IFD, plus a 2-byte fuzz seed (SPEC-052) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-052 to an independent `claude-opus-5-5` (verifier) for the **verify** cycle. You did not build this; review it cold, and check every claim against git and disk yourself. Do not take the build handback's numbers on trust.

- **PR:** #95, branch `chore/spec-052-live-policy-emptied-exif-ifd`.
- **Build commits:** red `c6bb9d6`, green `d523391`.
- **Design amendment:** `376fd0d`. The build found that the DNG and the JPEG Exif blob are already emptied under `AllPii`, `All` and `Everything`, contrary to the design's Context. The spec now counts every emptied file: 56, then 28 for red-proof (iii) and 56 for (iv).
- **Fix round 1:** `22d89b4`, with handback `d260159`. The tip also carries the orchestrator's cost commits.

You make no code changes: you return one verdict.

## Context the Receiving Agent Needs

### Primary

1. `AGENTS.md` §12 and §15 ("During verify").
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-052-live-check-of-a-policy-emptied-exif-ifd-no-live-shape-has-an.md`**. Read it as amended: Context, Measured at design, the Outputs table, AC1 to AC7, Failing Tests and Non-Goals.
4. The build handback, including its "Fix round 1" subsection: `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-133-*.md`.
5. The question `spec-052-dng-jpeg-blob-already-emptied` in `guidance/questions.yaml`, with its resolution.
6. `tests/exif_block_policy_live.rs`, `tests/support/exif_block_shapes.rs` `policy_shapes()`, `tests/support/exif_block_judge.rs` `judge`, `examples/fuzz_seeds.rs` `exif_block_seeds()`, and `tests/fuzz_layout.rs` around `EXIF_BLOCK_SEEDS`.

### Branch contents you should expect

- **Code diff against `origin/main`:** `tests/exif_block_policy_live.rs`, `tests/support/exif_block_shapes.rs`, `examples/fuzz_seeds.rs`, `tests/fuzz_layout.rs`, and 29 new files under `fuzz/seeds/exif_block/`.
- **Records:** `projects/` and `guidance/questions.yaml`.
- Anything else is a finding.

### What to check

1. **Red then green.** At `c6bb9d6`, the four tests in the spec's Failing Tests list fail. Note that the red commit predates the amendment: its counts were 32/16/32 over the named shapes, with 24 others. At the tip, everything passes.
   - Independently of the red commit, show that the amended assertions are not vacuous. In a scratch clone of the tip, remove the two new shapes from `policy_shapes()`. Then `live` and both new red-proofs must fail on their counts.
2. **AC1, the shapes.** They match the Outputs table byte for byte in intent: tags, values, pointers and order. Existing shapes are unchanged.
3. **AC2, `emptied`.**
   - It is computed from the written block at `exif_position()`, in the plan's byte order: count 0, or count 1 with tag 0xA005.
   - The shape name is used only for the 32 vacuity check.
   - `live` asserts 56 and 32.
   - Re-derive the 24 DNG and blob files yourself. Check the shape lengths, counts and omissions in the spec's table.
4. **AC3, red-proof (iii).** It covers all 28 same-order emptied files. The control passes, and with `omitted_less_policy` the judge reports `entries differ`.
5. **AC4, red-proof (iv).** It covers all 56. The count is raised by 2 at `8 + exif_position()`, in the right byte order, and each copy fails the judge with a `new warning`.
   - Confirm the "+1 is silent" residual on a few files yourself.
   - **The residual is accepted in writing.** Do not report it, and do not ask the guard to grow. Report a finding only if a stated class is unguarded or a check cannot fail.
6. **AC5 and AC6, seeds.**
   - `short-base-word-only` is `08 00`.
   - The three pins in `tests/fuzz_layout.rs` and their doc comments are correct.
   - In a clean clone, `cargo run --example fuzz_seeds` reproduces the committed seed set exactly: `git status` is clean afterwards.
   - `fuzz/Cargo.lock` is untouched.
   - `just fuzz-smoke exif_block` runs clean for 60 s.
7. **AC7, gates.** The builder did not rerun the full gates after fix round 1, so run all of these at the tip:
   - `just lint`;
   - `just lint-fuzz` (then `git status` must be clean);
   - `cargo fmt --check`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (0 `SKIP` lines);
   - `just validate`;
   - `just cost-audit`;
   - `git diff --quiet origin/main -- src/ fuzz/Cargo.lock fuzz/fuzz_targets/ fuzz/shared/ tests/oracle-fixtures/`;
   - `gh pr checks 95`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Clippy also runs on stable 1.100.1.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Do scratch and mutation work under `/private/tmp/claude-501/spec052-verify/`, in a clean clone with its own `CARGO_TARGET_DIR`.
  - In the worktree you may run tests, but you must leave `git status` clean apart from your handback edit.
  - Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST or ❌ REJECTED. A punch list sizes each item S, M or L, names the file and line, and says what would fix it. Write the evidence for each check into this file's `## Handback`.

## Out of Scope

- Making fixes (the orchestrator routes them).
- Changes to `src/`, the judge, or red-proofs (i) and (ii).
- Guards for the off-by-one count residual that AC4 accepts.

## Return Criteria — how to hand back

1. Fill the `handback:` front-matter:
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

- **Branch / PR:** `chore/spec-052-live-policy-emptied-exif-ifd`, https://github.com/jysf/diamond-exif/pull/95
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ APPROVED at `c576983` (the code tip; the handback commit adds only this record).

Toolchain: `RUSTUP_TOOLCHAIN=1.90.0`, `~/.cargo/bin` first, ExifTool 13.55 (never `-m`). Scratch clones under `/private/tmp/claude-501/spec052-verify/` (`red` at `c6bb9d6`, `mut` and `seeds` at `c576983`), each with its own `CARGO_TARGET_DIR`.

1. **Red then green.**
   - At `c6bb9d6` (`DIAMOND_EXIF_REQUIRE_ORACLE=1`): `placed_policy_block_reads_as_source_less_omissions_in_exiftool` fails (`8 shapes, 80 placed files judged (56 with an entry), 80 category checks, 24 emptied Exif IFDs`, then `left: 0 right: 32`); (iii) fails `left: 0 right: 16`; (iv) fails `left: 0 right: 32`; `exif_block_seeds_are_pinned_and_parse` fails `the exif_block seed set left: 1302 right: 1331`. Red-proofs (i), (ii) and the category check pass. These are the pre-amendment counts (32/16/32 over the named shapes), as the handoff says.
   - At the tip, in the worktree: `exif_block_policy_live` 15 pass, 1 ignored; summary `12 shapes, 120 placed files judged (64 with an entry), 120 category checks, 56 emptied Exif IFDs`; `28 emptied files shown red (16 of the new shapes + 12 of the DNG and the blob)`; `56 malformed emptied files shown red`. `fuzz_layout` 103 pass.
   - **Amended assertions are not vacuous.** In the `mut` clone, the two new shapes removed from `policy_shapes()` (21 lines): `live` fails `emptied Exif IFDs of the two new shapes left: 0 right: 32` (summary `24 emptied`); (iii) fails `left: 12 right: 28`; (iv) fails `left: 24 right: 56`. These are exactly the red reasons in the amended Failing Tests.
2. **AC1, the shapes.** `policy_shapes()` gains `policy/exif-emptied` (IFD0 `[ptr(0x8769, 1)]`; Exif `[c.ascii(0xA431, "EXIF-SERIAL")]`) and `policy/exif-emptied-to-interop` (IFD0 `[ptr(0x8769, 1)]`; Exif `[c.ascii(0xA431, "EXIF-SERIAL"), ptr(0xA005, 2)]`; Interop `[c.ascii(0xA431, "INTEROP-SERIAL")]`), in that order, after the existing two, inside the `for be in [false, true]` loop (so both orders). The diff to `tests/support/exif_block_shapes.rs` is additions only (24 lines: shapes plus a doc bullet); existing shapes are unchanged.
3. **AC2, `emptied`.** `is_emptied(&block, plan.exif_position(), be)` reads the `write(8)` block at `exif_position()` in `plan.byte_order()`: count 0, or count 1 with the next u16 == 0xA005. `is_emptied_shape` (name prefix) is used only for `emptied_shapes`, asserted 32; `live` asserts `emptied == 56`. Summary line gains `, {emptied} emptied Exif IFDs`; the file's doc comment names both shapes, the DNG/blob 24 and the AC4 residual.
   - **Re-derived independently** (a probe test in the `mut` clone printing every plan, 120 rows): emptied per shape: dng/le 6, dng/be 6, jpeg-exif-blob/le 6, jpeg-exif-blob/be 6 (both build orders × `all_pii`, `all`, `everything`; len 6, count 0; 2 and 9 omissions), exif-emptied/{le,be} 8 each, exif-emptied-to-interop/{le,be} 8 each: total 56, 32 of the new shapes.
   - Spec table reproduced exactly: `exif-emptied` `gps` len 30 count 1 0 omissions, other presets len 6 count 0 one `Policy{DeviceId}` omission (Exif 0xA431); `exif-emptied-to-interop` `gps` len 76 0 omissions, other presets len 24 count 1 (0xA005), two `Policy{DeviceId}` omissions (Exif and Interop 0xA431; len 24 implies the Interop IFD is count 0). `exif_position() == Some(0)`, `gps_position() == None` throughout; same in both build orders.
4. **AC3, red-proof (iii).** Filters `p.emptied && !p.cross` with no name filter; control `judge(.., &p.omitted, ..)` must pass (`unwrap_or_else(panic)`), then `omitted_less_policy` must `expect_err` with `entries differ`; asserts 28. Green: 28; without the new shapes: 12 (the same-order DNG/blob files), so all 28 are covered and the 12 pass the red-proof on their own.
5. **AC4, red-proof (iv).** All `p.emptied` (56), count read and rewritten at `exif_count_at = 8 + exif_position()` in `p.be` order, +2; one ExifTool run per shape with `selector_args()`, 60 s limit, own scratch (`block-policy-live-iv-copies`); `judge` with `p.omitted` must fail with `new warning`; asserts 56.
   - Own ExifTool run on 168 probe copies (+0, +1, +2 of every emptied file, same selectors): +0 prints nothing in 56/56; **+1 prints nothing in 56/56** (the residual holds on all 56, not only the 16 measured at design); +2 warns in 56/56: `Bad ExifIFD directory` (DNG, blob, `exif-emptied`, 40 files) and `ExifIFD pointer references previous ExifIFD directory` plus `InteropIFD pointer references previous InteropIFD directory` (`exif-emptied-to-interop`, 16 files). The residual is documented in the test's doc comment and accepted; no finding.
6. **AC5 and AC6, seeds.** `short-base-word-only` is `vec![8, 0]`, pushed after `short-one-byte`; the file is `08 00` (xxd). Doc comment reads "an empty input, a one-byte one and a two-byte one (the base word alone)". Pins: `478 + ORDER + POLICY`, `EXIF_BLOCK_POLICY_SEEDS = 8 * 7 + 5 * 3 + 2` with the doc naming the eight shapes, `short == 3`; both doc comments updated. Clean `seeds` clone at the tip: `cargo run --example fuzz_seeds` → `git status --porcelain` empty, 1,331 files in `fuzz/seeds/exif_block/`, 28 `exif-emptied` policy seeds; branch diff is exactly 29 added seed files and no other seed change; `fuzz/Cargo.lock` untouched. `just fuzz-smoke exif_block` in that clone: rc 0, `#1331 INITED`, `Done 152335 runs in 61 second(s)`, no crash, `git status` clean afterwards.
7. **AC7, gates at the tip (worktree):** `just lint` rc 0; `just lint-fuzz` rc 0 and `git status` clean; `cargo fmt --check` rc 0; `cargo +stable clippy --all-targets -- -D warnings` rc 0 (cargo 1.100.1); `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` rc 0: 1,787 passed, 0 failed, 26 ignored over 51 binaries, 0 `SKIP` lines; `just validate` rc 0 (54 artifacts valid, 237 parse); `just cost-audit` rc 0; `git diff --quiet origin/main -- src/ fuzz/Cargo.lock fuzz/fuzz_targets/ fuzz/shared/ tests/oracle-fixtures/` rc 0 (origin/main `83dff13`, an ancestor of the tip); `gh pr checks 95`: 28 of 28 pass at `c576983` (after the MSRV and oracle-REQUIRED test jobs finished).
   - Branch contents match the handoff: code diff is the four listed files plus 29 seeds; records are `projects/` and `guidance/questions.yaml` (question `spec-052-dng-jpeg-blob-already-emptied`, status resolved, resolution matches the amendment). Nothing else. `just decisions-audit --changed` is advisory; no `src/` change, so no decision drift.
   - Build handback (HANDOFF-133) reflection answered with substance; `cost.sessions` has both build entries.

**Non-blocking observation (no fix round needed):** four doc-comment lines added in fix round 1 are not wrapped like the rest of the file (rustfmt does not wrap comments, so the gates pass): `tests/exif_block_policy_live.rs` lines 470 (137 cols), 508 (136), 513 (116), and `tests/fuzz_layout.rs` line 9206 (110). The orchestrator may rewrap them at ship if it wishes.

### Cost self-report

- **Tokens (total):** null: the orchestrator records the harness figure (this agent has no transcript count).
- **Estimated USD:** null
- **Duration (minutes):** about 35
- **Source of the number:** harness report, to be recorded by the orchestrator

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none found. `Placed` gains `be` and `bytes` beyond the Outputs table; they are needed for the (iv) copies and are recorded in HANDOFF-133.
- **Follow-up work identified:**
  - none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The Failing Tests list states the amended red reasons (24/12/24), while the red commit predates the amendment (0/0/0); the handoff flagged this, and the shape-removal mutation is what actually checks the amended reasons.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. One small gap: `cargo test --test a --test b` stops at the first failing binary, so a red run over two test files needs `--no-fail-fast` or two runs; a line in the toolchain brief would save a rerun.

3. **If you did this task again, what would you do differently?**
   — Start with the probe that prints every plan's length, count and omissions: it re-derived the spec table, the 24 and the mutation copies in one pass, and the +1 residual check then cost one ExifTool loop.
