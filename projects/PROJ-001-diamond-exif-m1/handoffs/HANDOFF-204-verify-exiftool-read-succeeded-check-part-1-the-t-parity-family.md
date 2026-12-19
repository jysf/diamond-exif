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
  id: HANDOFF-204
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-19
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-071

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

# HANDOFF-204: ExifTool read-succeeded check, part 1: the -T parity family (SPEC-071) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-071 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec, not against the builder's account of it. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges`, PR jysf/diamond-exif#118.
  Commits from `911da381` (red) through the build handback and the cost
  commit. Do not commit to it. Write only this handoff's `## Handback` and
  its front matter, then commit and push that alone.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-071-exiftool-read-succeeded-check-part-1-the-t-parity-family.md`;
  3. HANDOFF-203's `## Handback`, the builder's claims and deviations;
  4. `git diff origin/main...HEAD -- src tests examples CHANGELOG.md`, the
     records excepted.

## What to check

1. **The rule holds at every reading.**
   - Every place in the five judges (`jpeg_oracle`, `png_oracle`,
     `webp_oracle`, `heic_oracle`, `metadata_oracle`) that loads a `-T`
     record, or runs ExifTool `-T` live, goes through `check_read` or
     `check_live_read`.
   - Find any that does not, by grep, not by the handback.
   - The live path must also require the live evidence to equal the
     record's evidence.
2. **The deviations.** Rule on each of the builder's deviations: right,
   wrong, or needs a spec note.
   - **The check's location:** `read_check.rs`, because the mutation probe
     crates copy `oracle.rs`.
   - **The three unwired `*-warnings.txt` call sites:** confirm that they
     really are non-`-T` records.
   - **The counts:** 802 or 803 records, against the spec's 804 readings.
     Find where the difference comes from; a fixture run twice is likely.
   - **The family chosen by name prefix:** can a record be checked against
     the wrong family, and pass?
   - **`without_evidence` in three hash tests:** do those tests still prove
     that nothing else in the record moved?
3. **`READ_FAILS` is exact and pinned.**
   - The sweep compares the whole set and every field.
   - An extra row fails, a missing row fails, and a field edit fails. Show
     each by a temporary in-memory or scratch edit, then restore it.
4. **The red tests are honest.**
   - With `check_read`/`check_live_read` forced to return `Ok`, each red
     test fails.
   - With them restored, each passes.
   - Each asserts the check's own message, so it trips only its own check
     (signal `a-red-test-must-trip-only-its-own-check`).
   - Do this in a scratch worktree (`git worktree add
     /private/tmp/claude-501/verify071 HEAD`), never on the branch.
5. **The records.**
   - `git diff origin/main...HEAD -- tests/oracle-fixtures | grep '^[-+][^-+]' | grep -v '^+# \(filetype\|error\): '`
     prints nothing.
   - Count the records whose evidence is not the family type with `-`: it
     must be 14, matching the spec table.
   - Spot-check five evidence lines against live ExifTool 13.55. Put an
     alarm on every call, and never pass `-m`.
6. **Gates.**
   - Run `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` in the
     background (about 12 minutes): 0 failed and 0 SKIP.
   - Run `just lint`, `cargo +stable clippy --all-targets -- -D warnings`,
     `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`.
7. **Scope.** There must be no change to `src/`, `oracle::diff`, any pin,
   or any warning table. The CHANGELOG line must be accurate.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool: run it, never read its source.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put your mutations only in the scratch worktree,
  and remove it when you are done (`git worktree remove --force`).
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status: completed`, `agent`, `basis: agent-result`, `branch`,
     `pr: 118` and `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with the verdict first, then the evidence for each of
   the seven checks, then the punch list (if any), each item with file:line.
3. Set both statuses to `completed`. Commit and push only the handoff file.
4. Reply with the verdict and a short summary.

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
