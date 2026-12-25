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
  id: HANDOFF-235
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-25
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-083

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

# HANDOFF-235: README parity claim and evidence, an axum upload example, and the README's CLI help checked (SPEC-083) (re-verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-083 to `claude-opus-5-5`
(verifier) to **re-verify** the fix for HANDOFF-234's punch list. You did not
build or fix this. Return exactly one verdict: ✅ APPROVED (at a commit SHA),
⚠ PUNCH LIST, or ❌ REJECTED.

- **Branch:** `spec/readme-examples`, draft PR jysf/diamond-exif#131.
  - The fix is `e7163cd8`.
  - Before it, `fe90a46f` was the last code commit, verified in HANDOFF-234
    with a punch list.
- **Read first:**
  1. HANDOFF-234's `## Handback`, the punch list, in
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-234-*.md`;
  2. `git show e7163cd8`;
  3. the spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-083-readme-parity-claim-and-evidence-an-axum-upload-example-and.md`,
     rule 3 (the README).

## The punch list and the fix

1. **The README's "174" had no assertion.**
   - The fix adds an assertion to
     `ours_and_exiftools_writer_agree_except_the_pinned_differences` in
     `tests/strip_png_webp_oracle.rs`. It counts the fixtures of
     `oracle_png::fixtures()` and `oracle_webp::fixtures()` that are not
     SPEC-066 next-word shapes, and asserts that this equals
     `i3_shapes::ORACLE_COUNT`, labelled `core oracle fixtures`.
   - **The verifier's suggested fix was circular.** It counted through
     `is_core`, whose prefix length, `ORACLE_LISTS_COUNT`, is derived from
     `ORACLE_COUNT`. With the constant set to 175, that version still
     passed.
   - The orchestrator showed the new one red: with `ORACLE_COUNT = 175` it
     fails `core oracle fixtures` (left 174, right 175).
2. **The claim's second sentence overreached.** The README now says which
   comparison covers which format: category presence only for PNG, WebP and
   HEIC; for TIFF, the audit's tag names; for JPEG, its `c2pa` naming.

## What to check

1. **The assertion can fail, and only for the right reason.**
   - In a scratch copy, set `ORACLE_COUNT` to 173 and to 175, and confirm
     that `core oracle fixtures` fails each time.
   - Confirm the counted set is the design's 174: it must not double-count,
     and the suffix filter must drop exactly the 8 next-word fixtures.
   - Confirm the test still passes on the branch with
     `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
2. **The README sentence.** Every format/comparison pair in it must be
   backed by the test its table row cites, and the sentence must claim
   nothing the tests do not check. Also confirm that no other sentence of
   `## Parity with ExifTool` changed.
3. **Nothing else changed.** `git diff fe90a46f..e7163cd8` touches only
   `README.md` and `tests/strip_png_webp_oracle.rs`, apart from process
   files.
4. **Gates:**
   - `cargo test --test readme_claims` passes 12;
   - `just lint`;
   - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`;
   - `cargo +stable clippy --all-targets --all-features -- -D warnings`;
   - `just validate`.
5. **CI and the full suite.**
   - Read the PR's CI run on `e7163cd8` or later, once, with
     `gh run list --branch spec/readme-examples` and `gh run view`. Do not
     poll. If it is still running, say so and judge from the rest.
   - The orchestrator is running the full suite on `e7163cd8` and will add
     the result.

## Housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: never read its source, never pass `-m`, and put a time
  limit on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`
  with absolute paths. Put scratch copies in
  `/private/tmp/claude-501/spec083-reverify/`, and restore nothing in the
  worktree by hand: mutate only copies.
- **Change no code.** Commit only this handoff's handback, then push.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`.
- Never kill a process you did not start, and leave none running.
- Never merge or mark the PR ready.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `verdict`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#131"` and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section with the verdict, the commit, the
   evidence for each check, and the reflection.
3. Commit and push. Do not advance the spec's cycle.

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
