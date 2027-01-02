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
  id: HANDOFF-265
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2027-01-01
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-095

project:
  id: PROJ-001
  stage: STAGE-022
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

# HANDOFF-265: Refuse a JPEG cut off inside a segment (SPEC-095) (build)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-095 to a Sonnet subagent (implementer) for **build**.

`strip` returns `Ok` for a JPEG that ends in the middle of a metadata segment, with that metadata still inside. You make it a typed refusal, teach the fuzz harness the same rule, and account for every test and record that pinned the old behaviour. The library change is one line. After the merge a 25-hour fuzz run starts on this code, so a case where library and harness disagree costs a day: that is the risk to look for.

- **Worktree:** `/private/tmp/claude-501/s/621862471984/scratchpad/wt-trunc`. This is not the usual one. Use absolute paths; never `cd` to the main repository or to `.claude/worktrees/musing-wilson-037125`, where another agent is working.
- **Branch:** `spec/refuse-cut-jpeg`, already checked out, stacked on `spec/oracle-matrix`. A draft PR is open. Do not open another, and do not mark it ready.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-095-refuse-a-jpeg-cut-off-inside-a-segment.md`. Outputs, Acceptance Criteria and Failing Tests are binding;
  3. the last amendment of `decisions/DEC-013-writer-foundation-fail-closed-removal-and-patch-plan.md`. It is written; do not edit it;
  4. `src/write/jpeg.rs` to `refuse_capped_mpf`, `src/jpeg/mod.rs` `walk` and `length_marker`, and the same refusal in `src/write/webp.rs`;
  5. `fuzz/shared/rewrite_invariants.rs`: `NWalk`, `walk`, `predicted_output_breaks`, `holds`;
  6. `guidance/toolchain-brief.md`.

## Work order

1. **Red.** The tests of "Failing Tests". Record what fails and its message. Commit: `test(spec-095): red: ...`.
2. **The library and its doc comments.** Commit: `fix(spec-095): ...`.
3. **The harness**, the two seeds, `joined_stray_bytes_input` and its seed. Run `cargo run --example fuzz_seeds` and check with `git status` that only the seeds you meant changed. Commit: `test(spec-095): ...`.
4. **The golden digests and the one record.** First list every seed and record whose result changes, old and new result side by side, from a run of both library versions. Then bless and re-record. Commit: `test(spec-095): ...`.
5. **Documents.** Commit: `docs(spec-095): ...`.
6. **Show each rule can fail.** Turn off, one at a time: the library rule; `len > 4` widened to all lengths; the harness rule; the offset. Record which test goes red. Restore each time; commit none of this.
7. **Fuzz** (AC7). `rewrite_jpeg` for 30 minutes, in the background, then the other targets for 60 s each, one at a time. A crash: keep the input, do not change the harness to accept it until you can say which side is right, and report it.
8. **Gates.** `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; `just api-check`; the full suite once, in the background: `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 cargo test --no-fail-fast` (12 minutes or more); `just validate`; `./scripts/gate-audit.sh`. One cargo command at a time.
9. Stop every process you started. Fill in the handback, commit it as `docs(spec-095): HANDOFF-265 build handback`, and push the branch.

The architect's prototype is in `/private/tmp/claude-501/s/621862471984/scratchpad/`: `proto095.patch` (the library line), `wt-h/fuzz/shared/rewrite_invariants.rs` (the harness change), `wt-h/tests/zz_cuts.rs` (the cut sweep), `trunc2/` (the leak sweep). Read only.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`. For the clippy call, `cargo +stable` overrides it.
- The shell is zsh on macOS: no `timeout`, and BSD `grep` has no `-P`. Use `rtk proxy grep` if `grep` output looks shortened.
- ExifTool 13.55 is installed. It is run as a separate process; never read or copy its source.
- Fuzzing: `cargo +nightly-2026-07-11 fuzz run <target> <scratch corpus dir> fuzz/seeds/<target> -- -max_total_time=<s>`. **The first directory must be a new one under your scratch directory**: libFuzzer writes to it. Read `app.just` for how the smoke recipe sets the path.
- Scratch files go under `/private/tmp/claude-501/spec095-build/`.

## Out of Scope

- Anything in the spec's Non-Goals. If you find what looks like a fault in the library, report it; do not fix it.
- Dispatching a workflow, pushing any other branch or a tag, opening or merging a PR.
- `decisions/INDEX.md` and `fuzz/Cargo.lock`: never commit a change to either.
- Bare `git stash`, and stopping any process you did not start.

Commits end with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line that names the model you ran as. For `tokens_total` and `duration_minutes`, leave null and say in `notes` (a quoted string) that the orchestrator fills them from the harness report.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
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
