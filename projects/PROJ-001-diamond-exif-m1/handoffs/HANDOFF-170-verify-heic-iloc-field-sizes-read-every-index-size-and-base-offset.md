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
  id: HANDOFF-170
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-16
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-064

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

# HANDOFF-170: HEIC iloc field sizes (SPEC-064) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-064 to an independent `claude-opus-5-5` (verifier) for **verify round 2**. You did not design or build this, and you did not run round 1. Review it cold and check every claim against git, disk and live ExifTool yourself.

**History.**
- The design rule decoded an `iloc` base of a nonstandard size: anything but 0, 4 or 8 bytes, from 1 to 15.
- **Verify round 1** (HANDOFF-168, at `89373242`) found **P1**: with a non-zero base at such a size and **absolute** extent offsets, ExifTool 13.55 takes the base as 0 and reads the item. We decoded the base and missed it, and `unread_items()` stayed 0. This held on 99 of 111 files under `/private/tmp/claude-501/spec064-verify/less/`.
- It also found **P2**: the judge tolerated Perl's "Use of uninitialized value" stderr on every row.
- jysf chose on 2026-12-16 to **mirror ExifTool for the base**: its bytes are read, and its value is 0 at any size but 0, 4 or 8. The index decode is unchanged. Difference 11 is withdrawn.
- DEC-025's amendment, DEC-026's amendment ("no new difference") and the spec's "Changed at the verify" section were reworded to match.

**Fix round 1** (HANDOFF-169): red `29b583ee`, green `21b7df1f`, handback `da7babc7`.
- The handback commit also carries a clippy rewrite of `stray_stderr` in the judge.
- Rows FB2–FB4 are now `Agree`, and FB7 and FB8 (absolute extents) are added.
- A `decode_base` model fault is planted.
- The judge's stderr flag (`Row::uninit_stderr`) is set on FO1 only.

You make no code changes; you return one verdict.

- **PR #107**, branch `chore/spec-064-heic-iloc-field-sizes`. The tip is the commit after `da7babc7`, with this handoff.

## Context the Receiving Agent Needs

### Read
1. `AGENTS.md` §12 and §15, and `guidance/toolchain-brief.md`.
2. **The spec,** especially "Changed at the verify (2026-12-16)" and table rows B1–B8: `projects/PROJ-001-diamond-exif-m1/specs/SPEC-064-heic-iloc-field-sizes-read-every-index-size-and-base-offset.md`.
3. **DEC-025:** the `iloc` bullet and the amendment of 2026-12-16 as reworded. **DEC-026:** its amendment of 2026-12-16.
4. **The `## Handback` sections of HANDOFF-168 and HANDOFF-169.**

### What to check
1. **P1 is closed, and the class is closed.**
   - Rerun round 1's 111 absolute-extent files and its 2,736-file grid, or rebuild equivalents with your own builder. Round 1's builders are under `/private/tmp/claude-501/spec064-verify/tools/`. Run live ExifTool 13.55 (`-a -G1 -s -IFD0:Artist -Warning`) and the library on each.
   - **The defect that matters:** any shape where we read less than ExifTool with `unread_items() == 0`. Also report shapes where we read more: there should be none now, so any you find is a finding.
   - Cover `iloc` versions 0–2, base and index sizes 0–15, zero, non-zero and wide bases, absolute and lowered extents, construction method 1 (`idat`), and XMP items as well as Exif.
2. **The base bytes stay aligned.** With a base of 1–15 bytes, the rest of the entry (extent count, index, offset, length) and the next entry read correctly. Try two items with different base sizes, and many entries.
3. **FB2–FB4 now carry `ExifOffsetOutOfRange`**, mapped to ExifTool's "Invalid EXIF header". Confirm this is DEC-026's Exif-payload rule applied to the wrong bytes, not a new rule, and that the records match live ExifTool.
4. **P2.** The tolerance applies only to rows with `uninit_stderr`, and only FO1 has it.
   - The builder reports a gap: a `read_bytes` that passes `true` for every row is caught by no named test. Decide whether that leaves P2 unproven. If so, give a punch item; if not, explain why.
   - Show red, control first: a row without the flag, a mixed real error, and a non-zero exit.
5. **Mutants.** Re-form the builder's (decode a nonstandard base, the old refusal, tolerance on every row) and add your own:
   - base decoded only for sizes 1–3;
   - base value kept but its bytes skipped by a wrong length;
   - index taken as 0.
6. **Nothing else moved.**
   - `git diff --stat origin/main -- tests/oracle-fixtures tests/golden fuzz/seeds`: additions only.
   - `records.txt` against `ec505429`: only the FB7 and FB8 sections, +4 lines.
   - `just oracle-record` is idempotent.
   - 218 `heic_boxes` seeds, all earlier ones byte-identical.
   - `fuzz/Cargo.lock` unchanged, and no `#[allow]` added.
   - Difference 11 is gone everywhere: code, docs, CHANGELOG and DECs.
7. **Gates at the tip** (the judge changed after the green commit, so run them yourself):
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`, `just forbid-unsafe`;
   - a 60 s `heic_boxes` smoke;
   - `gh pr checks 107`.

### Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool: run it, never read its source, never pass `-m`. Run every call under `perl -e 'alarm 20; exec @ARGV' --`.
- Scratch work goes under `/private/tmp/claude-501/spec064-verify2/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`. Wording-only nits go under a "nits" heading.

## Out of Scope

- The `offset_size` and `length_size` rules.
- SPEC-062, SPEC-063, SPEC-065 and SPEC-066.
- Making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `verdict`, `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch, with the message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence for each check.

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
