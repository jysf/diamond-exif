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
  id: HANDOFF-143
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-058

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

# HANDOFF-143: IPTC and ICC passthrough check (SPEC-058) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-058 to `claude-sonnet-5-5` (implementer) for the **build** cycle. It is one part, AC1 to AC8, red then green, and it ends with the PR opened.

The change is test-only:
- four code-built fixtures (JPEG, TIFF, PNG, WebP), each carrying one ICC profile, IPTC and GPS;
- a hand-typed expectation table;
- a judge over two ExifTool runs per file;
- a live grid of 20 stripped outputs;
- four committed records, a replay test, and one red-proof per rule;
- an `oracle_record` section;
- one CHANGELOG entry.

The library is believed right in every cell. The design measured all 20 outputs against DEC-009 and DEC-021, using ExifTool-written files with the same ICC bytes. If something does not reproduce, stop and report: add a question to `guidance/questions.yaml`. That covers:
- a cell that disagrees;
- a fixture that ExifTool reads differently from AC1;
- any record outside `exiftool-passthrough/` changing.

Do not change the expectation to match the output.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §12 and §15 ("During build", the lossless-decode rule, oracle-must-be-shown-red).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-058-iptc-and-icc-passthrough-check-measure-what-each-preset-does.md`**: the source of truth. It holds the measured table, Outputs, AC1 to AC8, the Failing Tests, Non-Goals and Notes.
4. `src/policy.rs`: `StripPolicy::PRESETS`, `spec`, `name`, `removes_carriers` (~218), `png_chunk_rule` (~280–310).
5. Fixture helpers:
   - `tests/support/oracle_png.rs`: `icc_profile` (~221), `iccp`, `raw_profile_body` and the chunk builders;
   - `tests/support/oracle_jpeg.rs`: `icc_profile`, `icc_app2` (~415–450, private);
   - `tests/support/strip_shapes.rs`: `iptc_seg` (~296, private, 2:120 only);
   - `tests/support/tiff_shapes.rs` (~311–359);
   - `tests/support/oracle_webp.rs`.
6. `tests/support/tools.rs`: `run_exiftool_raw`, `decode_lossless`, `exiftool_version`, and the require-oracle convention as used by `tests/strip_oracle.rs` (`live_gate`).
7. `examples/oracle_record.rs`: how a section writes its records and prints `wrote N … records`.
8. `tests/lossless_decode.rs`: the guard your new files must pass.

### Decisions that apply

- `DEC-009`: the presets. `DEC-021` clause 4: PNG raw profiles are carriers. `DEC-022`: WebP chunks. `DEC-023`: never pass `-m`, and judge what ExifTool prints. ExifTool is run, never read or linked.

### Constraints that apply

- `test-before-implementation`. The red commit holds `tests/passthrough_oracle.rs`, the fixtures and the expectation table, with `judge` a stub returning `Ok(())` and no records yet. At red:
  - the seven `red_*` tests fail (the stub accepts the edited text). The replay test needs the records, so at red it fails on the missing file;
  - record the printed line of each.
- `oracle-must-be-shown-red`: AC5 and AC6.
- Keep each file's lint `allow`s as the neighbouring test files do. `#![forbid(unsafe_code)]`.
- No change to `src/`, `fuzz/`, any DEC or any existing shape's bytes. `just oracle-record` rewrites every oracle; check `git status` straight after. A changed file outside `tests/oracle-fixtures/exiftool-passthrough/` is a deviation to stop on.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also runs on stable 1.100.1: `cargo +stable clippy --all-targets -- -D warnings`.
- ExifTool 13.55 is installed; run live tests with `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
- `just oracle-record` takes about 2 min 40 s.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.

## Expected Deliverables

- AC1 to AC8, red then green.
- **Write these into this file's `## Handback` → Execution notes, not only in your reply.** The verifier reads this file.
  1. The red and green SHAs.
  2. Each red test with its printed line.
  3. At green:
     - AC1's source readings for the four fixtures (the run-1 lines and the ICC length);
     - the 20-cell outcome as a table;
     - `git diff --stat` of `tests/oracle-fixtures/`;
     - `just oracle-record`'s passthrough line.
  4. AC6's four mutants, run on a scratch copy and not committed, with the first failure line of each.
  5. Every gate:
     - `just lint`, `just lint-fuzz`, stable clippy, `cargo fmt --check`;
     - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`, with its pass count and `SKIP` count;
     - `just validate`;
     - `git diff --stat origin/main -- src fuzz tests/oracle-fixtures`.
  6. Any deviation.

## Out of Scope

- `src/`, `fuzz/`, DECs, AGENTS.md; any existing test, shape or record.
- Custom policies, PNG `Raw profile type icc`, other Photoshop IRB resources, multi-segment ICC, HEIC and C2PA.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter. Leave `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, the spec's `task.cycle` → `verify`, and the build line in its timeline to `[x]`.
4. Commit, push and open the PR against `main`:
   - Use Conventional Commits naming SPEC-058, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
   - The PR body names HANDOFF-143, SPEC-058, STAGE-020, PROJ-001 and DEC-009/021/022/023, and ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
   - Do not merge or enable auto-merge.

**If blocked:**
1. Fill what you can.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`.
3. Add a question to `guidance/questions.yaml`.
4. Commit and push.

### Housekeeping

- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, on its checked-out branch `chore/spec-058-iptc-icc-passthrough`. It holds this design and is pushed. It also carries STAGE-020's frame commits, from PR #102, which is not merged yet.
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
