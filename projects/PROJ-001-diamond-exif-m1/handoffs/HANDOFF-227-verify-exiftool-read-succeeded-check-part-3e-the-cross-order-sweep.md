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
  id: HANDOFF-227
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-23
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-080

project:
  id: PROJ-001
  stage: STAGE-021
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

# HANDOFF-227: ExifTool read-succeeded check, part 3e: the cross-order sweep (SPEC-080) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-080 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec, not against the builder's account of it. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges-3e`, PR jysf/diamond-exif#127.
  Do not commit code. Write only this handoff's Handback section and its
  `handback:` front matter, then commit and push that alone.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-080-exiftool-read-succeeded-check-part-3e-the-cross-order-sweep.md`.
     Its "Measured at design", "The rule" and Acceptance Criteria are what
     you verify;
  3. the diff: `git diff 60026850..HEAD` (the design commit is
     `60026850`; the code is in `tests/exif_block_order_sweep_live.rs`);
  4. the build handback in
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-226-build-exiftool-read-succeeded-check-part-3e-the-cross-order-sweep.md`,
     as a claim to check, not as evidence.

## What to check

1. **Every file is checked and counted.** Find every ExifTool run in the
   file (grep, not the handback), and every use of `parse_json` and
   `read_all`. Show that each file the sweep and `rule_cases` read goes
   through `check_reading`, and that the counts (112,896 with 180 `DNG`;
   1,248) are computed from what was written, not typed in, except the
   pinned 180.
2. **The rule matches the spec.**
   - The reading is taken before the `File:` keys are dropped.
   - The keys are matched by whole key text.
   - `expected_type` is the measured rule.
   - The tag maps and every comparison are unchanged.
   - Check it against real ExifTool 13.55 output that you produce yourself.
     Include at least: a text file, an empty file and a 4-byte `MM\0*` file
     named `.tif`; a real one-entry source; and a 0xC612 source of type 2
     whose value starts with a NUL.
3. **The red tests are honest.** In a scratch worktree, plant each fault the
   spec's Red proofs list gives, one at a time. Show which tests go red, at
   which assertion, and that each trips only its own check. Add at least one
   realistic fault of your own, for example a reading taken after the
   `retain`, or a fallback path in `read_all` that drops readings.
4. **Guards kept.** Every ExifTool run still goes through `exiftool_json`
   and `json_text`, then `parse_json`. Show that
   `json_text_refuses_a_non_utf8_byte` still guards the path: a lossy
   decode in `json_text`'s use must turn it red. Grep for any function the
   diff stopped calling (the lesson `a-refactor-keeps-its-call-sites-guards`,
   from SPEC-079).
5. **Nothing else moves.** Compare the printed lines before (`60026850`) and
   after. Check that no table, pin, shape, judge or tolerance changed, and
   that `src/` and `tests/oracle-fixtures` are untouched.
6. **Gates, your own runs on HEAD.**
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 0 failed and
     0 SKIP lines;
   - `just lint`, `cargo +stable clippy --all-targets -- -D warnings`,
     `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`.
7. **Text.** The CHANGELOG entry, the module doc and the comments match the
   code.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put
  an alarm on every call.
- The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
  Plant faults only in a scratch worktree under
  `/private/tmp/claude-501/spec080-verify/` (`git worktree add --detach`),
  and remove it when done. Use absolute paths, and never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- The full suite takes about 12 minutes; run it in the background.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`,
   `basis: agent-result`, `branch`, `pr: 127` and `completed_at`. Set
   `tokens_total` and `duration_minutes` to `null`, with a note that the
   orchestrator records both.
2. Fill the Handback section below: the verdict first, then the evidence
   for each check above, the cost self-report, drift and the reflection.
3. Commit only this handoff, and push.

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
