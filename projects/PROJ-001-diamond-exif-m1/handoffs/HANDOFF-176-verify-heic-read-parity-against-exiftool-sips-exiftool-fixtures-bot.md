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
  id: HANDOFF-176
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-062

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

# HANDOFF-176: HEIC read parity against ExifTool (SPEC-062) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-062 to an independent `claude-opus-5-5` (verifier) for **verify round 2**. You did not design or build this, and you did not run round 1. Review it cold and check every claim against git, disk and live ExifTool 13.55 yourself. You make no code changes, and you return exactly one verdict.

**History.**
- **Verify round 1** (HANDOFF-174, ⚠ punch list at `925b4f65`) found one L item and three S items:
  - **L:** XMP in a top-level XMP `uuid` box and in `moov/udta/XMP_` is read by ExifTool and is uncounted by us.
  - **S:** the wildcard pin was never shown red.
  - **S:** difference 7's partial read was not pinned.
  - **S:** an unrecorded reads-more `idat` shape.
  - It also recommended sharing the numeric fallback.
- **jysf chose (2026-12-17)** that the uuid/moov XMP is located by a new spec, SPEC-067, before SPEC-063. Here it is pinned as a named uncounted exception.
- **Fix round 1** (HANDOFF-175): red `8287cc4f`, green `c3dccb6d`, handback `95dfc9c7`.
  - It closes all five items, with no `src/` change.
  - It found that the `idat` collision depends on byte layout (a 17-byte first `idat`).
  - It pins difference 7 by an assertion, not per-selector entries.
- **The architect** reworded DEC-026's differences 1 and 7 and added its amendment of 2026-12-17, corrected after fix round 1.

- **PR #108**, branch `chore/spec-062-heic-read-parity`. The tip is the commit after `95dfc9c7` that carries this handoff.

## Context the Receiving Agent Needs

### Read
1. **The spec,** with "Changed at the verify (2026-12-17)": `projects/PROJ-001-diamond-exif-m1/specs/SPEC-062-heic-read-parity-against-exiftool-sips-exiftool-fixtures-bot.md`.
2. **The `## Handback` sections** of HANDOFF-173, -174 and -175.
3. **DEC-026:** differences 1 and 7, clarification 6, and the amendment of 2026-12-17. **DEC-025:** its "containers the walker descends" bullet. **SPEC-067's** frame.

### What to check
1. **Every round-1 item is closed, and so is its class.**
   - **uuid and moov XMP.** Re-measure the two shapes live. Then try their neighbours, and report any new shape where ExifTool reads more and we count nothing as a finding. Each one needs SPEC-067's scope, or a pin.
     - the `uuid` box before `meta`, or with no `meta`;
     - two `uuid` boxes;
     - a `uuid` box with another UUID;
     - `moov/udta/XMP_` beside `moov/meta`;
     - GPS in the packet.
   - **The reads-less test's `UNCOUNTED` table** allows exactly the three named fixtures. Another uncounted entry fails, and a named one that stops being uncounted fails too (or explain why not).
   - **Wildcard pin.** Re-form mutants F and G, and confirm only `oracle_names_the_one_selector_perturbed_in_every_pinned_heic_fixture` fails. Look for a third way the pin can be loosened that no test catches; the builder notes the test does not blank ExifTool's value on wildcard fixtures.
   - **Difference 7.** The assertion holds and is shown red. Is the assertion as strong as per-selector entries would be?
   - **`idat` collision.** Re-measure the v2 17-byte shape and its v1 control. Check that the DEC-026 amendment's account (layout-dependent: lengths 5–39 swept, warning at 17 only) is accurate. Is the pin exact, at 12 selectors?
   - **Shared fallback.** No non-HEIC record or expectation changed. Removing it turns the named tests red.
2. **Nothing else moved.**
   - `git diff --stat 925b4f65 -- tests/oracle-fixtures` shows 4 new records and `heic-warnings.txt`.
   - `git diff --stat origin/main -- src fuzz` is empty.
   - `just oracle-record` is idempotent.
   - No `#[allow]`; the seeds and `fuzz/Cargo.lock` are unchanged.
3. **Parity, re-run live:** all fixtures and the 218 seeds. Add your own spot checks: `sips` + ExifTool files, and multi-item and tiled files. Any reads-less with `unread_items() == 0` outside the three named exceptions is the defect that matters most.
4. **DEC-026's wording** for differences 1 and 7, clarification 6 and the amendment matches what you measure. Propose corrections if not.
5. **Gates at the tip:**
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`, `just cost-audit`, `just forbid-unsafe`;
   - `gh pr checks 108`.

### Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: run it, never read its source, never pass `-m`. Run every call under `perl -e 'alarm 30; exec @ARGV' --`.
- `sips` may be used in scratch only.
- Prefer perl over BSD `sed` for mutants, and confirm each mutant took.
- Scratch work goes under `/private/tmp/claude-501/spec062-verify2/`, in a clean clone with its own `CARGO_TARGET_DIR`. Round 1's tools are under `/private/tmp/claude-501/spec062-verify/`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`. Wording-only nits go under "nits", and DEC wording proposals under their own heading.

## Out of Scope

- Locating the `uuid` or `moov` XMP (SPEC-067).
- The next-IFD rule (SPEC-066).
- Mutated-copy red-proofs (SPEC-065).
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
