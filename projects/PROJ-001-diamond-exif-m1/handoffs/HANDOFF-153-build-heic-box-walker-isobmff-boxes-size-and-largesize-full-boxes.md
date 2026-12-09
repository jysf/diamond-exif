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
  id: HANDOFF-153
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-060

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

# HANDOFF-153: HEIC box walker (SPEC-060) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-060 to `claude-sonnet-5-5` (implementer) for the **build** cycle, as one part: AC1 to AC12, red then green, ending with the PR opened.

The build adds a new module `src/heic/`, a tolerant ISOBMFF walker for HEIC:
- boxes;
- `ftyp`;
- per `meta`: `hdlr`, `pitm`, `iinf`/`infe`, `iloc` with checked extents, `iref`, and borrowed `idat`/`ipco`/`ipma`;
- the issue channel, `Error` variants and caps.

It also adds the `heic_boxes` fuzz target with an independent model, seeds and every wiring point, plus tests and docs.

It does not read item data and is not wired into the audit.

**The contract** is the proposed DEC-025 (`decisions/DEC-025-heic-isobmff-box-walk-item-tables-and-issue-channel.md`). Implement it exactly. The spec's measured table (58 shapes, ExifTool 13.55) is the specification of the hostile shapes. If a rule looks wrong on a shape, add a question to `guidance/questions.yaml` and stop. Do not change a rule or a row.

## Context the Receiving Agent Needs

### Read in this order
1. `AGENTS.md` §12 and §15 ("During build"; the lint rules: five-lint deny set, `forbid(unsafe_code)`, no panics on untrusted input, no `#[allow]`).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-060-heic-box-walker-isobmff-boxes-size-and-largesize-full-boxes.md`. Read the measured section, Outputs (the API), AC1 to AC12, Failing Tests and Notes.
4. **DEC-025**, then DEC-017 (PNG walk) and DEC-019 (WebP walk) for the discipline, and DEC-001 and DEC-002.
5. **The pattern to mirror:** `src/png/mod.rs` and `src/png/issue.rs`, `src/webp/mod.rs`, `src/error.rs`, and the completed SPEC-028 (`projects/PROJ-001-diamond-exif-m1/specs/done/SPEC-028-*.md`).
6. **Fuzz:** `fuzz/fuzz_targets/png_chunks.rs` and `webp_riff.rs`, `fuzz/shared/png_chunk_invariants.rs`, `examples/fuzz_seeds.rs`, and `tests/fuzz_layout.rs`.
7. **`tests/fixtures/heic/`:** the two real files and their README.

### Constraints that apply
- **`test-before-implementation`:**
  - **Red commit:** the stub walker (`parse` returns `Err(NotIsobmff)` for every input, with the API types and `Error` variants declared), the shapes builder, every test in Failing Tests, and the fuzz target files.
  - **Green commit:** the implementation, seeds and wiring.
  - Record each red failure with its printed line.
- **`fuzz-target-per-surface`, `panic-free-library` and `forbid-unsafe-code`:** apply as written.
- **No dependency** goes in `[dependencies]`.
- **Do not copy `heic_boxes` seeds into `fuzz/seeds/audit`.** The audit corpus is pinned by the inventory and budget records, and the audit cannot read HEIC until SPEC-063.
- **Leave unchanged:** every existing seed and record, and `fuzz/Cargo.lock`. If adding a target makes cargo want to change the lock, stop and report.

### Toolchain
- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also runs on stable: `cargo +stable clippy --all-targets -- -D warnings`. Run `just lint-fuzz` as well.
- The fuzz smoke needs nightly (see `guidance/toolchain-brief.md`). Run `heic_boxes` for 60 s.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool is not needed. If you run it: run it, never read its source, never pass `-m`.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes, not only in your reply:
1. Red and green SHAs.
2. Each red test with its printed line.
3. For each measured-table row, the test that covers it.
4. The API as built: any name or signature that differs from the spec's Outputs, and why.
5. Caps:
   - how `MAX_HEIC_EXTENTS` is enforced (AC8);
   - the cap-removal mutant run on a scratch copy, with its failing test.
6. Seeds: the count and names, and `git status --short fuzz/seeds` showing only `heic_boxes/` additions.
7. Every gate, with the pass count and `SKIP` count, and the `heic_boxes` smoke run count.
8. Any deviation, and any wording you propose for DEC-025.

## Out of Scope

- Item data, regions, parity, audit wiring, CLI, reports, write or strip.
- `ipma` decoding, grids, `moov`.
- Other DECs, and AGENTS.md.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter, with `tokens_total: null` and a note that the orchestrator records it.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, the spec's `task.cycle` → `verify`, and the timeline's build line → `[x]`.
4. Commit, push and open the PR against `main`:
   - Conventional Commits naming SPEC-060, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
   - The PR body names HANDOFF-153, SPEC-060, STAGE-020, PROJ-001 and DEC-025 (proposed, for jysf to accept on merge), and ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
   - Do not merge or enable auto-merge.

**If blocked:** fill what you can; set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`; add a question to `guidance/questions.yaml`; commit and push.

### Housekeeping
- Worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, branch `chore/spec-060-heic-box-walker` (checked out, holds the design). Never cd to the main repository.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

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
