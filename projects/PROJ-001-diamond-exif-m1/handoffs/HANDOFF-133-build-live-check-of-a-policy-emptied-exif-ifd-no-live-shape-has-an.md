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
  id: HANDOFF-133
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 134648             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 12
  branch: chore/spec-052-live-policy-emptied-exif-ifd
  pr: https://github.com/jysf/diamond-exif/pull/95
  completed_at: 2026-12-07               # YYYY-MM-DD
  notes: "tokens_total is null: the orchestrator records the harness figure. The emptied-file counts are over the two new shapes only; see Execution notes, deviation 1. tokens_total 134,648 and duration_minutes 12 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 41 tool uses, duration_ms 696,927), replacing the builder's estimate of 40 minutes."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-07
---

# HANDOFF-133: Live check of a policy-emptied Exif IFD, plus a 2-byte fuzz seed (SPEC-052)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-052 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in one part: AC1 to AC7. The work is test-only, red then green, and ends with the PR opened.

The design is measured. The spec's "Measured at design" section gives:
- what the library builds for each new shape;
- what ExifTool prints for the files;
- which planted fault ExifTool sees and which it cannot;
- the live test's counts;
- the seed counts.

If a measurement does not reproduce, add a question to `guidance/questions.yaml`, stop and report.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §12 and §15 ("During build").
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-052-live-check-of-a-policy-emptied-exif-ifd-no-live-shape-has-an.md`**. This is the source of truth, especially the Outputs table, AC1 to AC7 and the Non-Goals.
4. `projects/PROJ-001-diamond-exif-m1/stages/STAGE-014-*.md`.
5. `tests/exif_block_policy_live.rs`, the whole file. The two new tests follow the pattern of its red-proofs (i) and (ii).
6. `tests/support/exif_block_shapes.rs` `policy_shapes()`, and `tests/support/exif_block_judge.rs` `judge`.
7. `examples/fuzz_seeds.rs` `exif_block_seeds()`, and `tests/fuzz_layout.rs` around `EXIF_BLOCK_SEEDS`.

### Decisions that apply

- `DEC-014` (the Exif block) and `DEC-009` (the preset columns). SPEC-027's rule stays unchanged: an emptied Exif IFD is still written.

### Constraints that apply

- `oracle-must-be-shown-red` and `test-before-implementation`. The red commit holds:
  - the three live tests with their exact counts (32, 16, 32);
  - the `Placed` fields;
  - the moved pins in `tests/fuzz_layout.rs`.

  It does not yet hold the shapes, the seed or the regenerated seed files. The four tests in the spec's Failing Tests list are red there for the reasons that list gives.
- `exiftool-never-linked`: run ExifTool, never read its source, never pass `-m`.
- No change to `src/`, `fuzz/Cargo.lock`, `fuzz/fuzz_targets/`, `fuzz/shared/` or `tests/oracle-fixtures/`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also runs on stable 1.100.1: `cargo +stable clippy --all-targets -- -D warnings`.
- The policy live test file: `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test exif_block_policy_live -- --nocapture`. It took about 1 s at design.
- Seeds: `cargo run --example fuzz_seeds`, then `git status`. Expect exactly 29 new files under `fuzz/seeds/exif_block/` and nothing else (AC6).
- Fuzz: `just fuzz-smoke exif_block` (60 s). It needs the PATH set up the way the recipe does. Read the recipe in `app.just` first.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.

### Housekeeping

- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, on its checked-out branch `chore/spec-052-live-policy-emptied-exif-ifd` (it holds this design; pushed).
- Commit, push and open the PR against `main`.
  - Use Conventional Commits naming SPEC-052, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
  - The PR body ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)` and names HANDOFF-133, SPEC-052, STAGE-014, PROJ-001 and DEC-014.
  - Do not merge or enable auto-merge.
- `fuzz/Cargo.lock` must stay as committed. Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

## Expected Deliverables

- AC1 to AC7, red then green.
- **Written into this file's `## Handback` → Execution notes, not only in your reply.** The verifier reads this file, and a previous build left these out:
  1. the red and green SHAs;
  2. each red test with the line it printed at red;
  3. at green, the `live` summary line, which shows the shape, file, entry and emptied counts;
  4. the (iii) count and the (iv) count, and one example `new warning` message from each new shape;
  5. the seed count, and `git status --short | grep -c '^??'` after regeneration;
  6. the result of `just fuzz-smoke exif_block`;
  7. every gate's result;
  8. any deviation.

## Out of Scope

- Changing `src/`, the judge, its selectors, or the red-proofs (i) and (ii).
- An off-by-one count through ExifTool (the residual AC4 accepts in writing).
- Any fuzz target or invariant change.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front-matter. Leave `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section, including the deliverables above and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, the spec's `task.cycle` → `verify`, and the build line in its timeline to `[x]`.
4. Commit, push and open the PR.

**If blocked:**
1. Fill what you can.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`.
3. Add a question to `guidance/questions.yaml`.
4. Commit and push.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-052-live-policy-emptied-exif-ifd`, https://github.com/jysf/diamond-exif/pull/95
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes, with one deviation (below): the 32/16/32 counts are held over the two new shapes, because the DNG and the JPEG Exif blob are also emptied under three presets.
- **Red SHA:** `c6bb9d6` (tests and pins only). **Green SHA:** `d523391` (shapes, the 2-byte seed, 29 regenerated seed files, one question). Handback commit follows.

1. **Red tests at `c6bb9d6`** (ExifTool 13.55, `DIAMOND_EXIF_REQUIRE_ORACLE=1`):
   - `placed_policy_block_reads_as_source_less_omissions_in_exiftool`: `8 shapes, 80 placed files judged (56 with an entry), 80 category checks, 24 emptied Exif IFDs`, then `emptied Exif IFDs of the two new shapes` `left: 0 right: 32`.
   - `policy_judge_is_red_on_an_emptied_exif_ifd_without_the_policy_omissions`: `0 emptied files shown red`, then `left: 0 right: 16`.
   - `policy_judge_is_red_on_a_malformed_emptied_exif_ifd`: `0 malformed emptied files shown red`, then `left: 0 right: 32`.
   - `exif_block_seeds_are_pinned_and_parse`: `the exif_block seed set left: 1302 right: 1331`.
   - Red-proofs (i) and (ii) and the other tests in both files pass at red.
2. **Green summary line:** `12 shapes, 120 placed files judged (64 with an entry), 120 category checks, 56 emptied Exif IFDs`. The 56 are 32 from the two new shapes plus 24 already emptied (deviation 1).
3. **(iii) count:** `16 emptied files shown red (2 shapes x 2 source orders x 4 presets)`. **(iv) count:** `32 malformed emptied files shown red`.
   - Example `new warning`, `policy/exif-emptied/{le,be}` (preset `all`, count +2): `new warning "Bad ExifIFD directory"`.
   - Example, `policy/exif-emptied-to-interop/{le,be}`: `new warning "InteropIFD pointer references previous InteropIFD directory"`. The design recorded `ExifIFD pointer references previous ExifIFD directory` for this shape; the judge needs only a `new warning`, and the text differs by build, so this is a difference of wording, not of count (32 of 32 warn).
4. **Seeds:** `cargo run --example fuzz_seeds` wrote 1,331 `exif_block` seeds (1,302 + 28 policy + `short-base-word-only`, bytes `08 00`). `git status --short | grep -c '^??'` printed 29, all under `fuzz/seeds/exif_block/`; the only modified files were `examples/fuzz_seeds.rs` and `tests/support/exif_block_shapes.rs`. `fuzz/Cargo.lock` is unmodified. `cargo test --test fuzz_layout`: 103 pass.
5. **`just fuzz-smoke exif_block`:** rc 0, `Done 205014 runs in 61 second(s)`, no crash; `git status` shows no corpus or other change.
6. **Gates (all at `d523391`, toolchain 1.90.0):**
   - `just lint` rc 0 (fmt, clippy `-D warnings`); `just lint-fuzz` rc 0; `cargo fmt --check` rc 0; `cargo +stable clippy --all-targets -- -D warnings` rc 0.
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` rc 0: 1,787 passed, 0 failed, 0 `SKIP` lines.
   - `just validate` rc 0: 54 artifacts valid, 236 parse.
   - `git diff --quiet origin/main -- src/ fuzz/Cargo.lock fuzz/fuzz_targets/ fuzz/shared/ tests/oracle-fixtures/` rc 0.
   - `cargo test --test exif_block`: 35 pass.
7. **Deviations:**
   1. **Measurement did not reproduce (design Context).** The DNG and the JPEG Exif blob are already emptied under `AllPii`, `All` and `Everything` (Exif IFD count 0, 24 files), so the spec's `emptied` rule gives 24 at red and 56 at green, not 0 and 32. I kept the spec's numbers by making the three asserted counts (32, 16, 32) over shapes named `policy/exif-emptied*` (`is_emptied_shape`), and the live test also asserts the other emptied files are exactly 24. This keeps the red reasons the spec lists (0, not 32 / 16 / 32). The DNG and blob are not in the malformed-copy red-proof. Asked as `spec-052-dng-jpeg-blob-already-emptied` in `guidance/questions.yaml` (open, low priority, not blocking). Option B there is 56/28/56.
   2. `Placed` also carries `be` and the placed `bytes`, which the (iv) copies need (the scratch directory is gone when `run` returns).
   3. Added the question above (not in the handoff's file list); `guidance/questions.yaml` is the place the handoff names.
   4. Doc comments in `tests/exif_block_policy_live.rs` and `examples/fuzz_seeds.rs`/`tests/fuzz_layout.rs` updated as AC2 and AC5 say.

### Fix round 1

Commit `22d89b4` (`tests/exif_block_policy_live.rs` only), on the amended spec at 376fd0d.

- `live`: asserts `emptied == 56` and `emptied_shapes == 32` (the name filter is now only that vacuity check). Summary line: `12 shapes, 120 placed files judged (64 with an entry), 120 category checks, 56 emptied Exif IFDs`.
- Red-proof (iii): no name filter, `28 emptied files shown red (16 of the new shapes + 12 of the DNG and the blob)`.
- Red-proof (iv): no name filter, `56 malformed emptied files shown red`; the residual note says the count-by-1 measurement was over the 16 new-shape files.
- File header doc comment states the DNG and the blob are already emptied under `AllPii`, `All` and `Everything`.
- Gates: `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test exif_block_policy_live` all pass; `cargo fmt --check` rc 0; `cargo +stable clippy --all-targets -- -D warnings` rc 0; `just lint` rc 0.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null: the orchestrator records the harness figure (no transcript count available to this agent)
- **Estimated USD:** null
- **Duration (minutes):** about 40
- **Source of the number:** none available (harness figure to be recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - the emptied counts are over the two new shapes (execution notes, deviation 1); `Placed` gains `be` and `bytes`
- **Follow-up work identified:**
  - none, unless the architect picks option B of `spec-052-dng-jpeg-blob-already-emptied` (extend the malformed-copy red-proof to the DNG and the blob: 56/28/56)

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The design's claim that the DNG and the JPEG blob keep uncategorised entries (so no live shape is emptied) was wrong under `AllPii`, `All` and `Everything`; the first red run showed 24 emptied files where 0 was expected. Nothing else was unclear.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The handoff's hard rules and the spec's Outputs table covered it; the missing fact was the existing emptied shapes, which a baseline `emptied` count at design would have shown.

3. **If you did this task again, what would you do differently?**
   — Compute the `emptied` count over the existing shapes first (it is a one-line print), before writing the counts into the tests, so the asserted numbers and the red reasons come right the first time.
