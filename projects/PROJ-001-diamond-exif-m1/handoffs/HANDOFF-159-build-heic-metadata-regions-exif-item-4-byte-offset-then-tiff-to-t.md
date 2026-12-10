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
  id: HANDOFF-159
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-09
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-061

project:
  id: PROJ-001
  stage: STAGE-020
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

# HANDOFF-159: HEIC metadata regions (SPEC-061) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-061 to `claude-sonnet-5-5` (implementer) for the **build** cycle, as one part: AC1 to AC12, red then green, ending with the PR opened.

The build adds `src/heic/metadata.rs`. It turns SPEC-060's walk into:
- Exif blocks for the unchanged TIFF engine;
- located XMP regions (`mime` `application/rdf+xml`);
- located ICC regions (`colr` `prof`/`rICC`).

Both entry points share one item resolution: `read(data)` reports split items and does not read them, while `read_with(data, &mut scratch)` joins them into the caller's buffer (jysf's choice at design). The build also adds:
- eight `Error` variants;
- an oracle test with a judge and a pinned ExifTool record;
- an independent join model in the `heic_boxes` fuzz harness, with new seeds;
- tests and docs.

**The contract** is the proposed DEC-026 (`decisions/DEC-026-heic-item-resolution-metadata-regions-and-split-items.md`). Implement it exactly. The spec's measured table (97 shapes, ExifTool 13.55) is the specification. If a rule looks wrong on a shape, add a question to `guidance/questions.yaml` and stop. Do not change a rule or a row.

**Where DEC-026 is silent, you do not decide alone.** List each such case in the handback under "Decided where the DEC is silent", with its shape. Where you can, measure it with ExifTool and add it as an oracle fixture, so the record decides. This comes from SPEC-060: the walker's build made 9 such choices, and 2 of them read less than ExifTool. They were caught only at verify.

## Context the Receiving Agent Needs

### Primary
1. `AGENTS.md` §12 and §15 ("During build"; the lint rules: five-lint deny set, `forbid(unsafe_code)`, no panics on untrusted input, no `#[allow]`).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-061-heic-metadata-regions-exif-item-4-byte-offset-then-tiff-to-t.md`. Read the measured table, Outputs (the API), AC1 to AC12, Failing Tests and Notes.
4. **DEC-026**, then DEC-025 (the walker, especially clarifications 5 and 10), DEC-018 (PNG regions: nothing inflated), DEC-019 (WebP regions) and DEC-006 (fatal TIFF errors as data).
5. **The walker:** `src/heic/mod.rs`, `src/heic/walk.rs`, `src/heic/issue.rs`.
6. **The pattern to mirror:** `src/webp/metadata.rs` (the closest shape: `read`, `Extract::record`, blocks, regions, `AnyWebpIssue`, halts) and `src/png/metadata.rs` (the `compressed` flag).
7. **The oracle pattern:** `tests/c2pa_oracle.rs`, `tests/support/c2pa_shapes.rs`, `tests/oracle-fixtures/exiftool-c2pa/records.txt`, `examples/oracle_record.rs` (add a HEIC section; `just oracle-record` runs it) and `tests/support/tools.rs` (`run_exiftool_raw`, `decode_lossless`).
8. **Shapes and fuzz:** `tests/support/heic_shapes.rs`, `tests/heic_walk.rs`, `fuzz/fuzz_targets/heic_boxes.rs`, `fuzz/shared/heic_box_invariants.rs`, `examples/fuzz_seeds.rs` and `tests/fuzz_layout.rs`.
9. **`tests/fixtures/heic/`:** the two real files and their README.

### Decisions that apply
- **DEC-026** (proposed; the contract), **DEC-025** (accepted 2026-12-09), DEC-002, DEC-006, DEC-018 and DEC-019.

### Constraints that apply
- **`test-before-implementation`:**
  - **Red commit:**
    - the stubs: `read` and `read_with` return the walk with no blocks, no regions and no extraction issues, with the API types and `Error` variants declared;
    - the shapes;
    - every test in Failing Tests;
    - the oracle test, its judge and the record.

    Record the record at red: it is ExifTool's answer and does not depend on our code.
  - **Green commit:** the implementation, the join model, the seeds and the docs.
  - Record each red failure with its printed line.
- **`oracle-must-be-shown-red`:** the AC5 `red_*` tests, control first.
- **`exiftool-never-linked`:** run ExifTool, never read its source, never pass `-m`.
- **`fuzz-target-per-surface`, `panic-free-library`, `forbid-unsafe-code`, `no-io-in-library`:** apply as written. No dependency goes in `[dependencies]`, and nothing is inflated.
- **The `Error` index tables:** every new variant goes into each exhaustive table of `Error` variants. Find them with `rtk proxy grep -rn "ExtentOutOfRange" --exclude-dir=target .`.
- **Test helpers:** `from_utf8_lossy` in `tests/` or `examples/` needs a `lossy-ok: <reason>` marker, or use `decode_lossless`. `tests/lossless_decode.rs` enforces it.
- **Leave unchanged:** every pre-existing seed and record, and `fuzz/Cargo.lock`. **Do not copy seeds into `fuzz/seeds/audit`.**

### Prior related work
- SPEC-060 (the walker, PR #105, merged): its handback lists the nine DEC-025 clarifications and the round-1 defects.
- SPEC-059 (C2PA, PR #104): the oracle judge and record pattern, and the lesson that a stop condition needs a test with a valid element after it.
- SPEC-030 (WebP regions): the module shape.

### Toolchain
- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also runs on stable: `cargo +stable clippy --all-targets -- -D warnings`. Run `just lint-fuzz` as well.
- The fuzz smoke needs nightly (see `guidance/toolchain-brief.md`). Run `heic_boxes` for 60 s.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 is installed (`exiftool -ver`). **ExifTool hang:** at design, a probe whose file ended in 16 bytes of `0x26` made ExifTool report a "LigoGPS trailer" and once hang. Give the fake `hvc1` item varied bytes, not a run of one value. Run every ExifTool call under the alarm.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes, not only in your reply:
1. Red and green SHAs.
2. Each red test with its printed line.
3. For each measured-table row id (P1 to C6), the test and the shape builder that cover it, and the oracle fixture name.
4. The API as built: any name or signature that differs from the spec's Outputs, and why.
5. **"Decided where the DEC is silent":** each case, its shape, what you chose, and whether ExifTool was measured (and its answer).
6. The budget-removal mutant run on a scratch copy, with its failing test (AC11).
7. Seeds: the count and names, and `git status --short fuzz/seeds` showing only `heic_boxes/` additions.
8. Every gate, with the pass count and `SKIP` count, and the `heic_boxes` smoke run count.
9. Any deviation, and any wording you propose for DEC-026.

## Out of Scope

- Inflating or decoding anything. Validating ICC.
- Parity on real-world fixtures and replay-and-perturb (SPEC-062).
- Audit wiring, CLI and reports (SPEC-063).
- C2PA in HEIC, thumbnails, grids, `ipma` association.
- Write or strip.
- Changing DEC-025, other DECs, or AGENTS.md.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter, with `tokens_total: null` and a note that the orchestrator records it from the harness.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, the spec's `task.cycle` → `verify`, and the timeline's build line → `[x]`.
4. Commit, push and open the PR against `main`:
   - Conventional Commits naming SPEC-061, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
   - The PR body names HANDOFF-159, SPEC-061, STAGE-020, PROJ-001 and DEC-026 (proposed, for jysf to accept on merge), and ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
   - Do not merge or enable auto-merge.

**If blocked:** fill what you can; set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`; add a question to `guidance/questions.yaml`; commit and push.

### Housekeeping
- Worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, branch `chore/spec-061-heic-metadata-regions` (checked out, holds the design). Never cd to the main repository.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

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
