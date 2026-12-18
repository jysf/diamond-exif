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
  id: HANDOFF-189
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-18
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-063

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

# HANDOFF-189: HEIC audit wiring, verify round 1 punch list (SPEC-063) (build, fix round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands the verify round 1 punch list of SPEC-063 to `claude-sonnet-5-5` (implementer). The code is otherwise approved: every gate, 2,292 tests with 0 `SKIP`, the live oracle and both fuzz smokes are green. Fix exactly the items below, red then green, and nothing else.

- **PR #111**, branch `chore/spec-063-heic-audit-wiring`. Work at the tip (the verify handback `1a53a6d3` and the cost record on top).
- Read first: `AGENTS.md`; the verify handoff HANDOFF-188's `## Handback` (the punch list with its evidence); the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-063-*findings.md`.
- The spec and DEC wording item (P3) is the architect's, done at ship. Do not edit the spec body or the DEC.

## P1 (S): the `audit_render` fuzz model must not call the code under test

`fuzz/shared/render_invariants.rs:358-382`, the `"Heic"` arm. The expected region items (and their payloads) come from `exif_core::audit::audit(data).items()` at line 378, which is the audit under test. A wrong carrier payload, or a missing or extra region item, would pass. The PNG and WebP arms (around line 352) build theirs from the independent model, `rederive(data).items`.

Fix: build the HEIC region entries from the model, never from `exif_core::audit`.
- An Xmp or Icc region: `None` (as now).
- A counted box (Carrier): its payload prefix, at most 65 bytes, found from the reader's data the same way `derive_heic` in `fuzz/shared/audit_invariants.rs` (line 958 on) already finds its length: the walked box's `payload()` when the `UnreadMetadataBox` offset matches a walked box, otherwise read from the box header at that offset in `data` (mind the 64-bit `largesize` form and a payload that runs past the end; mirror what `derive_heic` does, do not invent a second rule). If `rederive(data).items` already carries these values in order, using it is the preferred fix; check before writing new code.
- The region items must come out in the same order the audit emits them.
- **Red first:** add a plant test in `tests/fuzz_layout.rs`, next to the existing SPEC-063 red-proofs and in their style, that shows the model catches a carrier value shifted by one byte (and, if cheap, a missing region item). It must fail against the current line 378 code path in the sense the file's other plant tests use (read how they are built before writing it), and pass after the fix. Commit red, then green.
- Then run `just fuzz-smoke audit_render` (60 s, must exit 0) and `just lint-fuzz` (`fuzz/Cargo.lock` must stay unchanged).

## P2 (S): wrong pin reasons in `tests/audit_heic_oracle.rs`

Text only, no logic change:
1. Line 238: the reason cites `question heic-quicktime-boxes-counted-not-read`, which does not exist in `guidance/questions.yaml`. Cite `heic-quicktime-exif-outside-items` (confirm that id exists there first; if the reason fits a different existing id better, use that and say why).
2. Lines 316, 376, 381 (the `heic-file-sips-exif-xmp` reason and the two that copy it): the packet is valid, since ExifTool prints `XMP-dc:Creator` and `XMPToolkit` from it; it only has no `CreatorTool`. Drop "located, not valid" and say that.
3. Line 351 (`heic-moov-trak-udta-rmkn`): ExifTool does print `Composite:GPSPosition`; it lacks only the `GPSLatitude`/`GPSLongitude` selectors the test reads. Say that instead of "no Composite GPS".
Check each new sentence against a real `exiftool -a -G1 -s` run on the fixture (dump it from `tests/support/oracle_heic.rs` fixtures as the earlier work did).

## Two nits (fix, S)
- `tests/report_render.rs:307` comment says the split item's tags have no value, but nothing asserts it. Either assert it (in the JSON render, every item of that file has no value field or a null one, whichever the renderer emits) or reword the comment to what is asserted.
- `tests/audit_heic.rs:289-292` comment says the walker does not record `CMT2`/`CMT4` box by box and places them "at the uuid that holds it". The verifier found the reader counts the `uuid` itself for `CMT2`/`CMT4` (so the item's offset is the `uuid`'s), while `CMT1` finds its enclosing `uuid` by walking up. Reword to match the code.

## Gates before handing back
`just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` (pass count, 0 `SKIP`), `just mutation-oracle`, `just fuzz-smoke audit_render`, `just validate`, `just cost-audit`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, every call under `alarm 30`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` with absolute paths; scratch under `/private/tmp/claude-501/spec063-fix1/`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.
- Commit messages end `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables
Red and green commits for P1; one commit for P2 and the nits; the handback filled; everything pushed.

## Out of Scope
Spec and DEC wording (P3, the architect's). Any other change to `src/`, the audit, the reader, records or seeds.

## Return Criteria — how to hand back
1. Fill the `handback:` front matter: `status`, `agent`, `basis: agent-result`, `branch`, `pr: 111`, `completed_at`, and `tokens_total: null` with a note that the orchestrator records it.
2. Fill the `## Handback` section: each item, its commit, the red failure output for P1, the gate results.
3. Set both statuses → `completed`; run `just advance-cycle SPEC-063 verify`.
4. Commit and push.
5. Reply with a summary per item and the gate results.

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
