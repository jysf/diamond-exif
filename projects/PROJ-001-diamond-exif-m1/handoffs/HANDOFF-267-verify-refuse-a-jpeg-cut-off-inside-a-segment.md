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
  id: HANDOFF-267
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

# HANDOFF-267: Refuse a JPEG cut off inside a segment (SPEC-095) (verify)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-095 to an independent Opus subagent for **verify**. You did not design or build it. Return exactly one verdict: ✅ approved, ⚠ punch list, or ❌ rejected.

`strip` used to return `Ok` for a JPEG that ends in the middle of a metadata segment, with that metadata still inside. It is now a typed refusal, and the fuzz harness predicts it. Three harms to look for:

1. a cut-off JPEG that still strips to `Ok` with its metadata inside;
2. a good JPEG that is now refused;
3. a case where the library and the harness disagree. After the merge a 25-hour fuzz run starts on this code, and one such case costs that day. The opposite is as bad: a harness that now excuses a real fault.

- **Worktree:** `/private/tmp/claude-501/s/621862471984/scratchpad/wt-trunc`, branch `spec/refuse-cut-jpeg`, draft PR 144, stacked on `spec/oracle-matrix` (PR 143, approved, not merged yet). Use absolute paths; never `cd` to the main repository or to `.claude/worktrees/musing-wilson-037125`. Change nothing in the worktree but this handoff; experiment in a copy under your scratch directory.
- **Read first:** `AGENTS.md`; the whole spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-095-refuse-a-jpeg-cut-off-inside-a-segment.md`, with "Changed at build / verify"; the amendment of 2027-01-01 to `decisions/DEC-013-writer-foundation-fail-closed-removal-and-patch-plan.md`; `git diff origin/spec/oracle-matrix...HEAD`. HANDOFF-265's handback is the builder's claim, not evidence.

## What to check

1. **Each acceptance criterion**, by your own run. Is `len > 4` exact? Read every place in `src/jpeg/` that makes an `Error::Truncated`, and say whether one of them can carry a length over 4 for anything but a segment past the end, or 4 or less for one.
2. **Look for a cut file that still leaks.** Use your own inputs, not only the repository's fixtures: fill bytes before the cut segment, stray bytes, a cut in a second Exif, XMP, ICC, IPTC or Multi-Picture segment, a cut inside an embedded preview or a later Multi-Picture image, a cut after SOS in a progressive file (segments between scans), every preset and a few `Custom` policies. Search the `Ok` outputs for the removed values. Separate a leak of this kind from a limit that is already documented, and say where it is documented.
3. **Look for a good file that is now refused.** Real cameras write trailing bytes after EOI, padding and odd segments. `strip` on every fixture and seed of the repository, before and after the change: the list of changed results is complete in HANDOFF-265, and each has a segment that runs past the end.
4. **The harness.** Turn the library's rule off, and then make it slightly wrong in ways of your own choice (offset, order against a bad length, one policy left out, the wrong reason): the harness must report each. Read `predicted_output_breaks` for what the new excuse can hide. Then fuzz `rewrite_jpeg` for 20 minutes from the committed seeds, plus a corpus of your own cut files; the builder did 30 minutes.
5. **The crash seeds.** The three originals are byte for byte as they were, and each `-lone-ff` variant reaches the case its original was kept for.
6. **The counts and the record.** Only `joracle-jpeg-truncated-mid-app1` changed among the records; re-record it live and get the same text. The changed counts follow from that one fixture and the five new seeds. No assertion got weaker in `git diff origin/spec/oracle-matrix...HEAD -- tests`.
7. **The documents.** The CHANGELOG, the doc comments, the DEC-013 amendment and the answered question say what the code does. Look in `README.md`, `docs/`, `src/` and the CLI's help for any other text that says or implies a cut-off JPEG strips.
8. **Gates:** `cargo fmt --check`; clippy as the environment says; `just api-check`; `just lint-fuzz`; `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast --test strip --test strip_digests --test strip_write_oracle --test fuzz_layout --test oracle_matrix --test lossless_decode`; `just validate`; `./scripts/gate-audit.sh`. Not the full suite: the builder ran it, and CI runs it once PR 144 points at `main`. CI has not run on this branch.

A finding on the punch list names the file and line, what is wrong, and how you know. Separate what must change from what may. Check that your runner really runs the tests: a fault that turns nothing red may be a test that did not run.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`. For the clippy call, `cargo +stable` overrides it.
- The shell is zsh on macOS: no `timeout`, and BSD `grep` has no `-P`. Use `rtk proxy grep` if `grep` output looks shortened.
- ExifTool 13.55 is installed. It is run as a separate process; never read or copy its source.
- Fuzzing: `cargo +nightly-2026-07-11 fuzz run <target> <scratch corpus dir> fuzz/seeds/<target> -- -max_total_time=<s>`. **The first directory must be a new one under your scratch directory**: libFuzzer writes to it. Read `app.just` for how the smoke recipe sets the path. Fuzz in your copy, not in the worktree.
- Scratch files go under `/private/tmp/claude-501/spec095-verify/`. One cargo command at a time.

## Out of Scope

- Fixing anything, dispatching a workflow, pushing any other branch or a tag, opening, readying or merging a PR.
- `decisions/INDEX.md`, `fuzz/Cargo.lock`, a bare `git stash`, and stopping any process you did not start. Stop every process you start.

Fill in the handback here, commit it as `docs(spec-095): HANDOFF-267 verify`, and push. End the commit with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line naming the model you ran as. Leave `tokens_total` and `duration_minutes` null; the orchestrator fills them from the harness report.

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
