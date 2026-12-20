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
  id: HANDOFF-216
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-20
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-076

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
  status: blocked                  # completed | blocked | rejected
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/exiftool-absence-judges-3
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: "BLOCKED at step 2 (stop condition 1): audit_png_webp_oracle live_presence runs ExifTool on a .png temp copy of the seed png_chunks/bad-signature; ExifTool then says Error File format error, but the committed record (recorded on the extensionless seed file) and READ_FAILS say Unknown file type. Red commit 1bf0f9a9 and the green wiring are pushed; red proofs, full suite, AC7 and the rest of the handback are not done. tokens_total not recorded."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-216: ExifTool read-succeeded check, part 3a: the -T judges outside part 1 (SPEC-076) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-076 to `claude-sonnet-5-5`
(implementer) for **build**. The change is test-only, with **no re-record**:
- every `-T` record loader in the audit-presence, budget and mutation judges
  calls `read_check::check_read` before returning;
- every live `-T` run is checked: `check_live_read` where there is a
  record, and a new `read_check::check_direct_live_read` on mutated bytes;
- `writer_mutants` sends its record through `i3_records::check_record_read`
  and its live evidence through `check_direct_read`;
- each check gets a red test.

Build it red, then green.

- **Branch:** `spec/exiftool-absence-judges-3`, from `origin/main`
  `75462bcc`. The design commits are on it. Open no PR.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-076-exiftool-read-succeeded-check-part-3a-the-t-judges-outside-p.md`. Its "Measured at design" and "The rule" are
     binding;
  3. `tests/support/read_check.rs` and, in `tests/support/oracle.rs`,
     `check_evidence`, `read_succeeded`, `family_of_record` and
     `READ_FAILS`;
  4. in `tests/support/tools.rs`, `parse_record`, `set_header_line` and
     `exiftool_evidence`; in `tests/support/i3_records.rs`,
     `check_record_read`, `check_direct_read` and `read_bytes`;
  5. the sites the spec lists, in the seven test files and
     `tests/support/writer_mutants.rs`;
  6. a part-1 example of the same wiring: `tests/png_oracle.rs`, around
     its `check_live_read` call (`:76`) and its red tests.

## Work order

1. **Red.** Add the Failing Tests and `check_direct_live_read` stubbed to
   return `Ok`, with the loaders split into text-taking functions and the
   check calls stubbed. Commit this alone as red, and show the failures.
2. **Green.** Wire every site in "The rule", including rule 4 (each live
   presence case read once per test). Report the live presence tests' times
   before and after.
3. **Red proofs.**
   - Disable one check at a time: each loader's check call, the exemption
     match, the direct live check, and each `writer_mutants` check.
   - Show that each red test fails only under its own check, at its own
     assertion.
   - To disable a compound condition, wrap all of it:
     `if false && (a || b)`.
   - Restore each change, and report the table.
4. **Full suite and gates** (AC6, AC7), on the commit you hand back.

## Stop and report

Stop and report, rather than working around it, if:
- any committed record or live reading fails the new checks (no table row
  may be added);
- a judge result, pin, count or mutant outcome moves;
- any file under `tests/oracle-fixtures/` would change.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put
  an alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec076-build/`. Never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- The full suite takes about 12 minutes; run it in the background. **The
  last full-suite run must be on the commit you hand back**: if you change
  code after it, run it again.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

Parts 3b–3e; `audit_oracle.rs`; the PNG keyword and raw-profile tests in
`audit_png_webp_oracle.rs`; any judge, selector, pin or record.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null`
     and `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with:
   - the commits and the red output;
   - the evidence for each AC;
   - the red-proof table and the call-site list (AC5);
   - the timings;
   - the gates, naming the commit the full suite ran on;
   - any deviations.
3. Set both statuses to `completed`. Run `just advance-cycle SPEC-076
   verify`, and tick `- [x] build` in the timeline.
4. Commit and push.
5. Reply with that summary.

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
