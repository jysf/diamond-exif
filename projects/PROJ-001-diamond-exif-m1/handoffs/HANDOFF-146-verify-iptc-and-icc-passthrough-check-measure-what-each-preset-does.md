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
  id: HANDOFF-146
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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

# HANDOFF-146: IPTC and ICC passthrough check (SPEC-058) — verify round 2

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-058's fix round to an independent `claude-opus-5-5` (verifier). Verify round 1 (HANDOFF-144, at `9225558`) found the library right in all 20 cells. It returned a punch list of two S items:
- **P1:** a failed or empty ExifTool run read as "removed".
- **P2:** four of the judge's sub-checks were never shown red.

Fix round 1 (HANDOFF-145) committed `3e5a8c6`; the tip is `68faadb` plus this handoff. Review the fix cold and check every claim yourself. You make no code changes: you return one verdict.

- **PR:** #103, branch `chore/spec-058-iptc-icc-passthrough`. It also carries STAGE-020's frame commits from PR #102, which is unmerged; judge only the SPEC-058 diff.

## Context the Receiving Agent Needs

### Primary

1. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-144-verify-*.md`, its `## Handback`: the punch list and round 1's evidence.
2. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-145-build-*.md`: the fix brief and its `## Handback`. It records one deviation. ExifTool 13.55 exits 0 with empty stderr on a text file named `.jpg` (it reads it as `txt`), so the fix added a third run, `exiftool -s3 -FileTypeExtension`, which must equal the file's extension.
3. The spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-058-iptc-and-icc-passthrough-check-measure-what-each-preset-does.md`: AC2 (R1 to R6), AC5.
4. `git diff 4e13323 68faadb -- tests/`.

### What to check

1. **P1 is closed.**
   - `read_file` returns `Err` on a non-zero exit, on any stderr, and on a file-type mismatch, from any of its runs.
   - Reproduce the builder's deviation yourself: the exit status and stderr of ExifTool on the text-as-`.jpg` case.
   - Is the `-FileTypeExtension` check sound for all four containers, including `.tif` against `TIF`, and case?
   - Can an output that ExifTool reads as the right type, yet with nothing readable, still pass a removed cell? An example is a JPEG cut right after SOI. If so, is that acceptable here (the library's own self-check runs first), or a finding? Try it.
   - The replay path (`oracle_record`) goes through the same `read_file`. Confirm.
   - `a_non_image_reads_as_an_error` honours `DIAMOND_EXIF_REQUIRE_ORACLE`.
2. **P2 is closed.**
   - Each of the five new red-proofs edits what its name says, and its control passes.
   - Re-form round 1's four judge mutants, plus R1 skipping `ProfileDescription`, in a scratch clone. Each must turn exactly its test red.
   - Re-run round 1's library mutants M1 to M3; each must still be red.
3. **No collateral.**
   - The records are unchanged.
   - In a scratch clone, `just oracle-record` changes nothing.
   - `src/`, `fuzz/`, the fixtures and the DECs are unchanged.
   - The lossless-decode guard passes, and no ExifTool output reaches a comparison by a lossy or `unwrap_or` decode, including the new third run.
4. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP` lines);
   - `just validate`;
   - `git diff --quiet origin/main -- src/ fuzz/ decisions/`;
   - `gh pr checks 103`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Clippy also runs on stable 1.100.1.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Do scratch and mutation work under `/private/tmp/claude-501/spec058-verify2/`, in a clean clone with its own `CARGO_TARGET_DIR`. In the worktree you may run tests, but leave `git status` clean apart from your handback edit.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST or ❌ REJECTED. A punch list sizes each item S, M or L, names the file and line, and says what would fix it. Write the evidence for each check into this file's `## Handback`.

## Out of Scope

- Making fixes (the orchestrator routes them).
- The shared helper `tests/support/tools.rs` ignoring exit status in other judges (round 1's note, a possible later spec). Record it as a note only.
- `src/`, `fuzz/`, DECs, AGENTS.md.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `verdict`;
   - `basis: agent-result`;
   - `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section.
3. Set `handoff.status` and `handback.status` → `completed`.
4. Commit on the branch, ending the message with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push. Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch; never cd to the main repository.
5. Reply with the verdict and the evidence for each check.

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
