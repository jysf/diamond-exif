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
  id: HANDOFF-183
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-17
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-067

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

# HANDOFF-183: HEIC metadata outside items: locate XMP and plain TIFFs, count the rest (SPEC-067) (build, fix round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-067 back to `claude-sonnet-5-5` (implementer) for **fix round 1** after verify round 1 (HANDOFF-182) returned a punch list. The build (HANDOFF-181) was done by another agent; you share no memory with it.

- **PR #109**, branch `chore/spec-067-heic-outside-items`. Start from the tip after this handoff's commit.
- Read first:
  - `AGENTS.md` (conventions);
  - the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-067-*.md`: "The rule" §1–§5 (amended for this round) and the new section **"Changed at verify round 1"**;
  - HANDOFF-182's `## Handback` (the verifier's evidence, file/line pointers and probe files under `/private/tmp/claude-501/spec067-verify1/`, notably `mine2/k-moof-traf.heic`);
  - HANDOFF-181's handback (what the build did).

## What to do

Red first (failing tests committed alone), then green. The spec is binding. No existing ExifTool record may change (`git diff --name-status origin/main -- tests/oracle-fixtures` must show only `A`). Leave `fuzz/Cargo.lock` unmodified.

1. **(M) Enter `traf`.** Add `traf` to the outside walk's fixed table, inside `moof`, like `minf` (`src/heic/walk.rs` near 693; a `BoxKind` variant in `src/heic/mod.rs` near 147). Mirror it in the independent fuzz model `fuzz/shared/heic_box_invariants.rs` near 349 (keep the model independent: no calls into `src/heic`).
   - Add a shape `moof/traf/meta` (`keys` `location.ISO6709` + `ilst`) to the shapes, record it with `just oracle-record`, and add its counted reads-less GPS pin by exact selector. Measure ExifTool live; the verifier saw `Composite:GPSLatitude` 37.4175 and `GPSLongitude` -122.1.
   - Add a `counted_table()` row and a walk test that `traf` is recorded.
   - Recount `(less, gap)` at `tests/heic_oracle.rs` near 1167 from the code; report before and after.
2. **(S) Count `©` atoms outside a `udta`** (spec §3, last rule, decided by jysf): a box whose type's first byte is 0xA9, at the top level or a direct child of a table container in the outside walk other than `udta`. One `UnreadMetadataBox` each. Add `counted_table()` rows for at least `©xyz` at top level, in `moov`, `trak`, `mdia`, `meco` and `moof`, and `©mak` in `moov`; record at least two of them as shapes, and measure live that ExifTool fills none of the 22 selectors (so no pin). Mirror in the fuzz model. Make sure the 218 seeds and 8 `sips` files still have `unread_boxes() == 0`.
3. **(S) Wording:**
   - `decisions/DEC-026-*.md` near 218: the `uuid` rule covers only a direct child of `moov`. Near 226 (§4 reads-more list): add `XMP_` in a `udta` below `mdia`, `minf`, `meco`, `moof`, `udta/udta` or `udta/trak/udta`, located by us while ExifTool reads nothing. Add the `traf` entry and the `©` rule to the amendment.
   - `decisions/DEC-025-*.md` near 213–216: add `traf`; say a table container at depth 6 is counted once and not entered.
   - `tests/support/oracle.rs` near 2143–2144: "item-ID order" → file order.
   - `tests/heic_oracle.rs` near 1097–1099: no longer name SPEC-067 rows in `UNCOUNTED`.
   - `guidance/questions.yaml` near 2102: close `heic-xmp-outside-items` (resolved by SPEC-067) using the file's existing closed-question format; add `moof/traf` to the narrowed GPS question.
   - README/module docs if they list the walked containers.
4. **Mutants.** Show at least: `traf` not entered, and `©` at top level not counted, each turn a test red; revert from a backup.

Do not edit `decisions/INDEX.md`. Do not change the spec's rule text; if the spec is wrong or ambiguous, report it as a deviation.

## Gates (after the last source edit)

`just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`), a 60 s `heic_boxes` fuzz smoke, `just oracle-record` twice with no diff, then `just validate` and `just cost-audit` after the handback edit.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`. Run every call under `alarm 30`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository. Scratch under `/private/tmp/claude-501/spec067-fix1/`.
- Never run a bare `git stash`. Never kill a process you did not start. Never merge, open a PR or enable auto-merge. Leave no background processes.
- Commits end `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables

Red and green commits, pushed; the handback filled with SHAs, the printed red failures, evidence per item, counts before and after, mutants, diff evidence, gates and deviations.

## Out of Scope

- Decoding QuickTime atoms.
- The next-IFD rule (SPEC-066), mutated-copy red-proofs (SPEC-065), audit wiring (SPEC-063).
- Anything else the verifier did not punch.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `basis: agent-result`, `branch`, `pr: 109`, `completed_at`, and `tokens_total: null` with a note that the orchestrator records it. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`. Advance the spec: `just advance-cycle SPEC-067 verify`.
4. Commit and push.
5. Reply with the SHAs, evidence per item, gates and deviations.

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
