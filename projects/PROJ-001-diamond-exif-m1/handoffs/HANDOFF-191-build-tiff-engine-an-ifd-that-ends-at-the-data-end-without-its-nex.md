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
  id: HANDOFF-191
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-18
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-066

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

# HANDOFF-191: TIFF engine, an IFD that ends at the data end without its next-IFD word (SPEC-066) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-066 to `claude-sonnet-5-5` (implementer) for **build**. The spec is designed and measured; the rule and its tests are fixed. Build it red then green.

- **Branch** `chore/spec-066-tiff-next-ifd-rule` from `origin/main` `25fe924e`; the design commit is on it. Open no PR (the architect does).
- Read first, in order: `AGENTS.md`; the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-066-tiff-engine-an-ifd-that-ends-at-the-data-end-without-its-nex.md` (all of it: "Decided at design", the binding "Measured at design" table, AC1–AC9, Failing Tests, Notes); the DEC-001 amendment "Amendment (2026-12-18, SPEC-066 …)" in `decisions/DEC-001-tolerant-walk-policy.md`; `guidance/toolchain-brief.md`.
- The design's generator scripts are `/private/tmp/claude-501/spec066d/gen.py` and `gen2.py` (raw shapes, ExifTool-checked). Use them to understand the shapes; build committed fixtures with each family's own helpers.

## The rule, in one paragraph

In `read_ifd`, after the table bounds and the entry budget: let `left` = bytes from the end of the entry table to the end of the data. `left` 0 or 2 → the IFD is read with `next = 0` and the caller records one `ParseIssue(Error::NextIfdPointerMissing { at, len: left }, Link::Next, from_ifd = this IFD's index, offset: None)` after pushing the IFD (the walk continues, its pointer tags are followed). `left` 1 or 3 → `Truncated` exactly as today, before any entry is decoded. `left` ≥ 4 → today's behaviour. `table_range()` for a read-with-missing-word IFD ends at the data end; `next_at()` is `None`.

## Work order

1. **Red.** Write the spec's new tests (unit tests in `src/tiff/mod.rs` and `src/error.rs`; the HEIC cost test `pointerless_tiff_items_are_capped`; audit and strip tests per container; fixtures + oracle tests per family) and change the nine listed tests to the new rule. Run them against the unchanged engine and save the failure output to `/private/tmp/claude-501/spec066-build/red.txt`. Commit red. (The oracle tests for new fixtures need records: generate them with `just oracle-record` in the red commit if the family's convention requires records before replays; say which way you did it.)
2. **Green.** Implement the rule, the new `Error` variant and its `Display`, the range accessors and docs. Remove the three `KNOWN_DIVERGENCES` entries for `heic-ifd0-without-next-pointer` and the `TIFF_GAP` lists in `tests/heic_oracle.rs` (or empty them, whichever the file's structure needs; a list that may be empty must still be checked for staleness). Answer the question `heic-tiff-ifd-without-next-pointer` in `guidance/questions.yaml` (status answered, an answer naming SPEC-066 and the rule, `answered_at`).
3. **Fuzz.** Add the four TIFF shapes as `fuzz/seeds/tiff_ifd` seeds (and the `exif_block` corpus if its seed script copies TIFF seeds); update `tests/fuzz_layout.rs` pins; make the `tiff_ifd` model accept the new issue (its invariants: the IFD lies within the input, `next()` is 0, exactly one such issue for it). `just fuzz-smoke tiff_ifd` and `just fuzz-smoke exif_block` 60 s each.
4. **Re-run the whole suite** with the flagged version. The design measured nine flipping tests with an unflagged rule; the issue may move more (audit health, issue-count assertions, inventory corpus records). For each further test that moves, update it only if the move follows from the rule, and list it in the handback with one line of why. **If any existing ExifTool record would change, stop and report** (the spec requires byte-identical records).
5. Gates (AC9), then the handback.

## Deviations

Rule changes are the architect's. If something in the spec is wrong or impossible (a test that cannot be written as specified, a strip path that does not refuse through `is_clean`, a record that moves), stop at that point, commit what is green, and report it in the handback with evidence rather than inventing a rule.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, every call under `alarm 30`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` with absolute paths; scratch under `/private/tmp/claude-501/spec066-build/`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.
- `just test` stops at the first failing binary; use `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` for the full count.
- Commit messages end `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables
Red and green commits (more green commits are fine), all gates green, the handback filled, everything pushed to `chore/spec-066-tiff-next-ifd-rule`.

## Out of Scope
The spec's Non-Goals: other DEC-001 rules, following a 2-byte word, HEIC item rules, writer source changes, a new `Link` variant, category or flag, a release.

## Return Criteria — how to hand back
1. Fill the `handback:` front matter: `status`, `agent`, `basis: agent-result`, `branch`, `pr: null`, `completed_at`, and `tokens_total: null` with a note that the orchestrator records it.
2. Fill the `## Handback` section: commits, the red failure output (summarised per test), evidence per AC, the list of further tests that moved and why, gates, deviations.
3. Set both statuses → `completed`; run `just advance-cycle SPEC-066 verify` and tick `- [x] build` in the timeline.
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
