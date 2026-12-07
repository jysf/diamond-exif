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
  status: pending                  # pending | accepted | completed | rejected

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
