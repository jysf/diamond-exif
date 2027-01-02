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
  id: HANDOFF-268
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2027-01-02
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

# HANDOFF-268: Refuse a JPEG cut off inside a segment (SPEC-095) (verify, round 2)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-095's second verify to an independent Opus subagent. You did not design, build or review it before. Return exactly one verdict: ✅ approved, ⚠ punch list, or ❌ rejected.

`strip` now refuses a JPEG that ends inside a segment, and the fuzz harness predicts it. HANDOFF-267 approved the library rule and the harness, and returned one required item: two committed crash inputs are now refused before the case they were kept for, so a harness fault that once stopped a 24 h run was no longer caught. The architect fixed that, and nobody else has reviewed the fix. After the merge a 25-hour fuzz run starts on this code.

- **Worktree:** `/private/tmp/claude-501/s/621862471984/scratchpad/wt-trunc`, branch `spec/refuse-cut-jpeg`, draft PR 144, stacked on `spec/oracle-matrix` (PR 143, approved). Use absolute paths; never `cd` to the main repository or to `.claude/worktrees/musing-wilson-037125`. Change nothing in the worktree but this handoff; experiment in a copy under your scratch directory.
- **Read first:** `AGENTS.md`; the whole spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-095-refuse-a-jpeg-cut-off-inside-a-segment.md`, with "Changed at build / verify"; HANDOFF-267's handback; then the fix, `git diff a2f57ea8..HEAD`, and the whole change, `git diff origin/spec/oracle-matrix...HEAD`.

## What to check

1. **The punch list is closed.** Take the kept-image excuse out of the harness, and `0xC614` out of its tag table, one at a time: the tests named in the spec go red for that reason. Each variant gives the result its original gave with the old library (`origin/spec/oracle-matrix`), under its own policy.
2. **Nothing else lost its case.** This is the kind of gap that was missed twice, so look for a third. Find every test, in any file under `tests/`, and every seed in every `fuzz/seeds/` directory, that reaches the new refusal or the `Idempotent` one it causes, for example by logging each time the library's new arm is taken. For each, say whether the test still tests what its name and comment say.
3. **The guard.** `past_end_regressions_keep_their_case_in_a_variant` leaves out inputs that are not JPEGs. Is that right for the one it leaves out?
4. **The library rule and the harness**, once, with your own eyes: `refuse_untrusted_walk`, the three places in `src/jpeg/mod.rs` that record `Truncated`, and `predicted_output_breaks`. HANDOFF-267 did this at length with 655,824 strips and 20 minutes of fuzzing. Do not repeat that; try what it did not.
5. **The documents** changed since `a2f57ea8`: the spec, `docs/fuzzing.md`, and the new question in `guidance/questions.yaml` say no more than is known.
6. **Gates:** `cargo fmt --check`; clippy as the environment says; `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast --test strip --test strip_digests --test strip_write_oracle --test fuzz_layout --test lossless_decode`; `just validate`; `./scripts/gate-audit.sh`. Not the full suite: CI runs it once PR 144 points at `main`.

A finding on the punch list names the file and line, what is wrong, and how you know. Separate what must change from what may. Check that your runner really runs the tests: a fault that turns nothing red may be a test that did not run.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`. For the clippy call, `cargo +stable` overrides it.
- The shell is zsh on macOS: no `timeout`, and BSD `grep` has no `-P`. Use `rtk proxy grep` if `grep` output looks shortened.
- ExifTool 13.55 is installed. It is run as a separate process; never read or copy its source.
- Fuzzing: `cargo +nightly-2026-07-11 fuzz run <target> <scratch corpus dir> fuzz/seeds/<target> -- -max_total_time=<s>`. **The first directory must be a new one under your scratch directory**: libFuzzer writes to it. Read `app.just` for how the smoke recipe sets the path. Fuzz in your copy, not in the worktree.
- Scratch files go under `/private/tmp/claude-501/spec095-verify2/`. One cargo command at a time.

## Out of Scope

- Fixing anything, dispatching a workflow, pushing any other branch or a tag, opening, readying or merging a PR.
- `decisions/INDEX.md`, `fuzz/Cargo.lock`, a bare `git stash`, and stopping any process you did not start. Stop every process you start.

Fill in the handback here, commit it as `docs(spec-095): HANDOFF-268 verify`, and push. End the commit with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line naming the model you ran as. Leave `tokens_total` and `duration_minutes` null; the orchestrator fills them from the harness report.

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
