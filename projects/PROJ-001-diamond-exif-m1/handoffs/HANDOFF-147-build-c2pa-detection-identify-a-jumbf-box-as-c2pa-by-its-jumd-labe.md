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
  id: HANDOFF-147
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-059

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

# HANDOFF-147: C2PA detection (SPEC-059) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-059 to `claude-sonnet-5-5` (implementer) for the **build** cycle. It is one part, AC1 to AC9, red then green, and it ends with the PR opened.

The change adds a small `src/` detector and wiring:
- `is_c2pa_store`, in a new `src/audit/c2pa.rs`;
- `RegionKind::C2pa`, reported as `c2pa`, with category `Jumbf`;
- naming in the audit for JPEG (including split stores), PNG and WebP;
- an ExifTool oracle test over 15 code-built fixtures, with one record file;
- fuzz seeds, docs and a CHANGELOG entry.

What the presets keep or remove does not change.

The rule is the proposed DEC-006 amendment (2026-12-08, SPEC-059), already in `decisions/DEC-006-*.md`. Implement it exactly. Twelve fixture shapes were measured with ExifTool at design. Three were not:
- `jpeg-split-other`;
- `png-other` and `webp-other`;
- the `jpeg-two-stores` ordering.

If any fixture reads differently from its row, add a question to `guidance/questions.yaml`, stop and report. That covers the three unmeasured ones too. Do not change a row to match.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §12 and §15 ("During build", the lossless-decode rule, oracle-must-be-shown-red), and the lint rules (five-lint deny set, `forbid(unsafe_code)`, no panics on untrusted input).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-059-c2pa-detection-identify-a-jumbf-box-as-c2pa-by-its-jumd-labe.md`**: the source of truth. It holds the measured table, Outputs, the fixture table, AC1 to AC9, the Failing Tests, Non-Goals and Notes.
4. `decisions/DEC-006-jpeg-segment-walk-and-issue-channel.md`, its last amendment (the rule); DEC-020 clauses 2 and 3; DEC-010.
5. The code paths in the spec's Inputs:
   - `src/jpeg/metadata.rs` `Region::Jumbf`;
   - `src/audit/mod.rs` `RegionKind` and the three region builders;
   - `src/audit/category.rs`;
   - `src/report/mod.rs` and `render_tests.rs`;
   - every `match` on `RegionKind` (`rtk proxy grep -rn "RegionKind::Jumbf" src`).
6. The SPEC-058 oracle pattern to copy: `tests/passthrough_oracle.rs`, `tests/support/passthrough_shapes.rs` (`read_file`'s three success checks), and the passthrough section of `examples/oracle_record.rs`.
7. `examples/fuzz_seeds.rs` `audit_seeds` (~1261).

### Decisions that apply

- The DEC-006 amendment (the rule). DEC-008/DEC-009: the category, severity and presets are unchanged. DEC-010: the report contract gains region name `c2pa`. DEC-020. DEC-023: never pass `-m`, and judge what ExifTool prints. ExifTool is run, never read or linked.

### Constraints that apply

- `test-before-implementation`. The red commit holds:
  - the detector as a stub returning `false`;
  - `RegionKind::C2pa` with its name;
  - the unit tests, the wiring tests and the oracle test with its fixtures, `expect` and judge;
  - the record, made by the recorder from a run at red. The record holds ExifTool's output, which does not depend on our code.

  At red, the AC1 true cases, the AC2 wiring tests and `c2pa_oracle_live`/`c2pa_records_replay` fail (our names are all `jumbf`). Record each with its printed line. The AC6 red-proofs and `nothing_else_changes` are green from the start: they plant the fault or guard the unchanged behaviour. If the record cannot be made at red, say why in the handback. SPEC-058's red had the same gap, and the verifier accepted a measured local red.
- `oracle-must-be-shown-red`: AC6 and AC7.
- No change to the writer's output, the presets, the preview's counts, `fuzz/Cargo.lock` or any existing record. `just oracle-record` rewrites every oracle; check `git status` straight after. A changed file outside `tests/oracle-fixtures/exiftool-c2pa/` is a deviation to stop on.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also runs on stable 1.100.1: `cargo +stable clippy --all-targets -- -D warnings`. Also run `just lint-fuzz`.
- The fuzz smoke needs nightly: `just` has the recipe; see `guidance/toolchain-brief.md`. Run `audit` and `jpeg_segments` for 60 s each.
- ExifTool 13.55 is installed; run live tests with `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
- `just oracle-record` takes about 3 min.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.

## Expected Deliverables

- AC1 to AC9, red then green.
- **Write these into this file's `## Handback` → Execution notes, not only in your reply.** The verifier reads this file.
  1. The red and green SHAs.
  2. Each red test with its printed line.
  3. At green:
     - the 15 fixtures' ExifTool first `JUMDType` class, and our names, as a table;
     - the three unmeasured rows' readings;
     - `git diff --stat` of `tests/oracle-fixtures/`;
     - `just oracle-record`'s c2pa line.
  4. AC7's seven mutants, run on a scratch copy and not committed, with the first failure line of each.
  5. Every gate, with the `just test` pass count and `SKIP` count, and the two fuzz smokes' run counts.
  6. Every `match` on `RegionKind` you changed, by file and line.
  7. Any deviation, and any wording you propose for the DEC-006 amendment.

## Out of Scope

- Manifest parsing; JUMBF in Exif or XMP; HEIC; `XLBox` support; any change to which presets keep a store.
- Other DECs beyond what the spec names; AGENTS.md.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter. Leave `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, the spec's `task.cycle` → `verify`, and the build line in its timeline to `[x]`.
4. Commit, push and open the PR against `main`:
   - Use Conventional Commits naming SPEC-059, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
   - The PR body names HANDOFF-147, SPEC-059, STAGE-020, PROJ-001 and the DEC-006 amendment (proposed, for jysf to accept on merge), and ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
   - Do not merge or enable auto-merge.

**If blocked:**
1. Fill what you can.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`.
3. Add a question to `guidance/questions.yaml`.
4. Commit and push.

### Housekeeping

- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, on its checked-out branch `chore/spec-059-c2pa-detection`. It holds this design and is pushed.
- Never cd to the main repository.
- `fuzz/Cargo.lock` must stay as committed. Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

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
