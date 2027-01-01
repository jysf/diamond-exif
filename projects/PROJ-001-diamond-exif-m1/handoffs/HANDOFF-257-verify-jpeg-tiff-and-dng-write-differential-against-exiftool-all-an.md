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
  id: HANDOFF-257
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2027-01-01
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-092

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

# HANDOFF-257: JPEG, TIFF and DNG write differential against ExifTool's own writer (SPEC-092) (verify)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-092 to an independent Opus subagent (verifier) for **verify**. A Sonnet agent built it (HANDOFF-256); you wrote none of it. Return exactly one verdict:
- ✅ **approved**;
- ⚠ **punch list**: numbered, each with file:line and what would make it pass;
- ❌ **rejected**: the design is wrong, and why.

The test says our JPEG, TIFF and DNG strip agrees with ExifTool's own writer except for listed differences. The M1 matrix will cite it. **The defect that matters most is a real difference, or metadata left in our output, that this test passes.**

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`, branch `spec/jpeg-tiff-write-differential`, draft PR jysf/diamond-exif#142. The build is everything after the design commit `4b87fe39`.
- **Read first, in order:** `AGENTS.md`; the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-092-jpeg-tiff-and-dng-write-differential-against-exiftool-all-an.md`; `decisions/DEC-023-png-and-webp-write-parity-judge-differential-and-exit-codes.md`, rules 1, 4, 5 and the amendment of 2027-01-01; `decisions/DEC-013-writer-foundation-fail-closed-removal-and-patch-plan.md`, parts 3, B and D; then the code. Read the builder's `## Handback` last.

## What to check

1. **Blind spots of the comparison.** What can differ between two files and not show in a record? Look at what the reading drops (`System`, the version line), binary values ExifTool prints only as a size, duplicate tags, an offset tag that `PAYLOAD_TAGS` does not list, bytes ExifTool does not read at all. Say which matter for a strip test, and whether `strip_oracle.rs`, `strip_tiff_oracle.rs` or the library's own self-check covers them.
2. **The payload substitution.** ExifTool prints some offsets relative to something other than the file start in some cases. For at least one JPEG thumbnail, one MPF image, one TIFF strip, one tile and one DNG preview, check by hand that the digest is of the right bytes in the input and in both outputs. Explain the three `outside 16711708+529` values.
3. **The five classes.** Is each difference explained by the cause the amendment gives, and is each class's condition no wider than its text? W2 takes a bare `SubIFD`, which the amendment's `SubIFD<n>` does not say: decide which should change. Is every tag on W3's closed list really without a category in the library, and harmless? Is anything private in a W1, W3, W4 or W5 line of any record?
4. **The pins.** They were generated from the records. Check a sample of each class against your own ExifTool runs, made without the repository's harness.
5. **Counts.** Reproduce the outcome table and the class counts with your own script from the committed records, or from ExifTool directly.
6. **The red proofs.** Make your own faults: put a tag, a comment or an XMP packet back into our output; change a payload byte; break the comparator in a few ways. For each, does the right test go red for the right reason? At least one should be a fault in a copy of the library (outside the worktree), not an edit of a record.
7. **The move of the write runner.** One copy of the exit-code rule; the PNG and WebP tests and records are unchanged in result. `write_records::refusal_name` repeats `i3_records::variant_name`: does that matter?
8. **Live against replay.** `records_reproduce_live` compares bytes. Is a skip loud, and a failure under `DIAMOND_EXIF_REQUIRE_ORACLE=1`? Will the records reproduce on Linux, where CI runs? Read CI for the tip once with `gh run list --commit <full sha>`; do not poll.
9. **Scope, records and gates.** Nothing under `src/` or `fuzz/`, nor `Cargo.toml` or `Cargo.lock`, changed. README row, CHANGELOG, DEC and spec agree with the code. `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test strip_write_oracle --test strip_png_webp_oracle --test readme_claims`; `just validate`. You need not run the full suite.

If you find what looks like a fault in the library, report it with a file that shows it. That is a finding about the library, not about this build; say which it is.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`.
- zsh on macOS: no `timeout`; BSD `grep` has no `-P`; use `rtk proxy grep` if output looks shortened.
- ExifTool 13.55 is installed; run it, never read or copy its source.
- Run independent checks in parallel, but one cargo command at a time. Scratch files and worktrees go under `/private/tmp/claude-501/spec092-verify/`.

## Out of Scope

- Fixing anything: report it. Change no file in the main worktree except this handoff.
- Dispatching a workflow, pushing any other branch or a tag, merging, marking the PR ready, spawning agents, bare `git stash`, and stopping a process you did not start.
- Remove only the scratch worktree you made.

Fill in the handback here, commit it as `docs(spec-092): HANDOFF-257 verify`, and push. End the commit with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line naming the model you ran as. Leave `tokens_total` and `duration_minutes` null; the orchestrator fills them from the harness report.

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
