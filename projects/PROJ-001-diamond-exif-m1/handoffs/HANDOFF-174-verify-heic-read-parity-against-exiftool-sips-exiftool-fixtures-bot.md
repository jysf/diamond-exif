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
  id: HANDOFF-174
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-16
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

# HANDOFF-174: HEIC read parity against ExifTool (SPEC-062) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-062 to an independent `claude-opus-5-5` (verifier). You did not design or build this. Review it cold and check every claim against git, disk and live ExifTool 13.55 yourself. You make no code changes, and you return exactly one verdict.

- **PR #108**, branch `chore/spec-062-heic-read-parity`. The build was red/green from `96744249` to `57f8460f`. The tip is the commit after `57f8460f` that carries this handoff.
- **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-062-heic-read-parity-against-exiftool-sips-exiftool-fixtures-bot.md`. Read all of it: the measured table, fixtures, what is compared, the ACs and the failing tests.
- **The build's report:** HANDOFF-173's `## Handback`.
- **What was built:**
  - 61 fixtures: 12 wrapped TIFFs, 41 shapes and 8 committed `heic-file-*`;
  - 218 seeds and 280 records;
  - 30 `KNOWN_DIVERGENCES` entries across 5 question ids;
  - a 28-row warning table.
  - The builder found no reader bug and reports the spec's table wrong in four places.

## What to check (the architect's concerns first)

1. **The HEIC-only numeric fallback.**
   - `oracle::read_ours_heic` uses `read_one_any_numeric_type`: a FLOAT selector falls back to RATIONAL, and a signed one to unsigned. The builder added it because the `sips` + ExifTool files store `ExposureTime` and `FocalLength` as RATIONAL, and `ExposureProgram` and `ExifImageWidth` as unsigned.
   - Decide whether this is sound, or whether it hides anything.
   - Does it make HEIC compare differently from JPEG, PNG and WebP on the same TIFF bytes? Container independence would show that: check that the wrapped fixtures still read the same bare and in HEIC.
   - Could a wrong-type value now pass? For example, a RATIONAL `FocalLength` that ExifTool prints differently from our `Norm::Rational`.
   - Is HEIC-only the right scope, or should the fallback be shared? Recommend one, sized.
2. **The wildcard entries.**
   - HEIC uses the existing `EXIF_ANY` (`exif:*`) and `EXIF_UNREAD` (`exif:unread`) wildcards for the DEC-026 difference shapes. WebP had none, by design.
   - Confirm that each wildcard entry covers only the fixture it names, and that it cannot absorb a new, unrelated mismatch on that fixture.
   - Show it: perturb one selector on a wildcard fixture's record and see whether the comparison still goes red. If it doesn't, that's a finding.
3. **Reads-less is counted.**
   - Every pinned entry where ExifTool reads more must have `unread_items() > 0` on our side. The exception is `heic-tiff-ifd-without-next-pointer` (SPEC-066's gap).
   - Check that the test enforces this for every such entry, including wildcard and seed entries. Then check it independently with your own probe.
4. **The four "spec was wrong" findings.** Re-measure each with live ExifTool:
   - X1 is silent;
   - difference 7 (`zero-extent-between`): ExifTool reads the 10 IFD0 selectors before the empty extent and warns "Bad ExifIFD directory";
   - H1 gives no `MissingExifOffset`;
   - the dup-infe shapes: ExifTool prints nothing.

   Judge whether DEC-026's text for differences 1 and 7 is now wrong, and propose corrected wording; the architect edits the DEC. For difference 7, ExifTool reads a subset where we read all. Confirm that this is still "we read more" on every selector, not a mix.
5. **Parity breadth.** Rerun the live comparison yourself on all fixtures and seeds. Then build your own extra HEIC files and compare them on the 22 selectors:
   - `sips` + ExifTool on other images, sizes and tag mixes; make them yourself in scratch, and do not commit them;
   - multi-item and tiled files;
   - Exif in `idat`;
   - `iloc` v0, v1 and v2.

   Any shape where we read less than ExifTool with `unread_items() == 0` is the defect that matters most. A shape where we read more that DEC-026 does not record is also a finding.
6. **Red-proofs.**
   - Replay-and-perturb names exactly the perturbed selector, for an Exif selector, CreatorTool and the ICC signature, control first.
   - `a_divergence_that_stops_being_one_fails` really fails when a pinned divergence disappears.
   - The skip is loud, and required mode fails.
   - Re-form the builder's two perturb mutants and add your own, for example: model first-wins on all 20; regions counting empty data; the region diff ignoring ICC.
7. **Independence and hygiene.**
   - `oracle_heic.rs` shares no code with `src/`, the fuzz models, `heic_shapes.rs` or `heic_item_shapes.rs`.
   - The 8 committed `.heic` files are read from disk unchanged.
   - `git diff --stat origin/main -- fuzz/seeds tests/oracle-fixtures/exiftool-heic-items` is empty.
   - The records other than HEIC's are unchanged.
   - `just oracle-record` is idempotent.
   - No `#[allow]` was added.
   - The edits to `budget_oracle.rs`, `jpeg_oracle.rs` and `inventory_oracle.rs` (a `heic-` filter) hide nothing those tests checked before.
8. **Gates at the tip:**
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`, `just cost-audit`, `just forbid-unsafe`;
   - `gh pr checks 108`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool: run it, never read its source, never pass `-m`. Run every call under `perl -e 'alarm 30; exec @ARGV' --`.
- `sips` may be used in scratch only.
- Prefer perl over BSD `sed` for mutants, and confirm each mutant took.
- Scratch work goes under `/private/tmp/claude-501/spec062-verify/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The design's scratch builders are under `/private/tmp/claude-501/spec062d/` and `/private/tmp/claude-501/spec062/hb.py`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`. Wording-only nits go under a "nits" heading. Put the DEC-026 wording proposals under their own heading.

## Out of Scope

- Mutated-copy red-proofs (SPEC-065).
- Fixing the next-IFD rule (SPEC-066).
- Audit wiring (SPEC-063).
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
