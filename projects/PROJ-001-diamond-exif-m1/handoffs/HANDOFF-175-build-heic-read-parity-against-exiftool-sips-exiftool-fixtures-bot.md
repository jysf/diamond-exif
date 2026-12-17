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
  id: HANDOFF-175
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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

# HANDOFF-175: HEIC read parity against ExifTool (SPEC-062) (build, fix round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-062 back to `claude-sonnet-5-5` (implementer) for **fix round 1**.

Verify round 1 (HANDOFF-174, ⚠ punch list at `925b4f65`, handback `027ba277`) found one L item and three S items. Everything else passed: the numeric fallback is sound, the wildcard entries are scoped, the reads-less test covers every entry, your four spec corrections are confirmed, and 23 more `sips` files and 103 hand-built shapes agree.

Before this handoff, the architect committed:
- the spec's new section "Changed at the verify (2026-12-17)", which is the contract for this round;
- DEC-026 differences 1 and 7 reworded, and DEC-026's amendment of 2026-12-17;
- the new spec SPEC-067 (frame).

- **PR #108**, branch `chore/spec-062-heic-read-parity`.
- **The verifier's builders:** `/private/tmp/claude-501/spec062-verify/` (`vb2.py` and `vb3.py` for the `uuid` and `moov` shapes; `probe.sh`, `et.sh`, and its mutants). Read them for the shapes; rebuild in Rust; do not commit them.

## The punch list

**1. XMP outside items (L in the verify; small here, because the reader fix is SPEC-067).**
- Add two shapes to `tests/support/oracle_heic.rs`, each holding an XMP packet with `xmp:CreatorTool`:
  - `uuid-xmp`: a top-level `uuid` box with the XMP UUID `BE7ACFCB-97A9-42E8-9C71-999491E3AFAC` and the packet after it, placed after `meta`;
  - `moov-udta-xmp`: `moov`/`udta`/`XMP_` holding the packet.
- **Measure both live,** and record them.
- **Pin each** under a new question id, `heic-xmp-outside-items`, which says SPEC-067 locates them.
- **Widen the reads-less test** (`tests/heic_oracle.rs`, the `(28, 3)` assertion near line 1221). It currently allows one uncounted exception, `heic-tiff-ifd-without-next-pointer`. Allow exactly these named exceptions, each beside the spec that removes it: `heic-tiff-ifd-without-next-pointer` → SPEC-066, `heic-uuid-xmp` → SPEC-067, `heic-moov-udta-xmp` → SPEC-067. Anything else uncounted still fails.
- Do not change `src/`.

**2. The wildcard pin is shown red (S).**
- **The gap:** mutant G (delete the pin diff, `tests/support/oracle.rs:1970`) and mutant F (`EXIF_ANY` covering a mismatch where both sides have a value, `oracle.rs:1935`) pass all 45 `heic_oracle` tests. The perturb test skips every fixture with a divergence (`tests/heic_oracle.rs:1318`).
- **Fix:** a perturb test over `HEIC_PINS`, control first. For each pinned fixture and each selector, perturb our value, set our value to `None`, and perturb ExifTool's value. Each must name exactly that selector.
- **Show red:** both mutants F and G fail it, and you name the test.

**3. Difference 7's partial read is pinned (S).**
- **The gap:** on `heic-exif-zero-extent-between`, setting any of ExifTool's 10 IFD0 values to `-` stays green, because `EXIF_ANY` (`oracle.rs:839`) absorbs it.
- **Fix:** assert that this record prints exactly the 10 IFD0 selectors, equal to `heic-exif-basic`'s, and nothing else. Or replace the wildcard with explicit per-selector entries; say which.
- **Show red:** blank one value in a scratch copy of the record.

**4. A reads-more shape DEC-026 did not record (S).**
- Add the shape `exif-iloc-v2-idat-two-boxes`: `iloc` v2, construction method 1, two `idat` boxes. Take it from the verifier's builders.
- ExifTool warns "ExifIFD pointer references previous EXIF directory" and prints no ExifIFD selector, while we read all 20.
- Pin it under a new question id, `heic-exiftool-idat-address-collision`, with a reads-more entry, and put its warning in the warning table.
- Also record the `iloc` v1 version of the same layout, which agrees.

**5. Share the numeric fallback (S).**
- Move FLOAT→RATIONAL and signed→unsigned into `read_one` (or its single caller), so JPEG, PNG, WebP and HEIC all use it. `read_ours_heic` then needs no special reader.
- **Confirm no non-HEIC record or expectation changes.** The verifier measured 2,190 passed. If anything else changes, stop and report.

**Also:**
- Re-record with `just oracle-record`. This round may only **add** records (the new shapes) and change `heic-warnings.txt`. If any existing record changes, stop and report.
- Update the counts the tests and the handback assert.

## Context the Receiving Agent Needs

- **Read:**
  - the spec's "Changed at the verify (2026-12-17)";
  - HANDOFF-174's `## Handback`;
  - your HANDOFF-173 handback;
  - DEC-026's amendment of 2026-12-17.
- **Constraints:** `test-before-implementation` (red commits, then green; show each red failure), `oracle-must-be-shown-red`. No `#[allow]`, no new dependency, no `src/` change. Leave `fuzz/Cargo.lock` unmodified and the seeds unchanged.
- **Toolchain:**
  - `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`.
  - ExifTool 13.55: run it, never read its source, never pass `-m`, and run every call under `perl -e 'alarm N; exec @ARGV' --`.
  - Prefer perl over BSD `sed` for mutants, and confirm each one took.
- Run the full gates after your last edit, in the foreground. Do not hand back while a run is still going.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes:
1. Red and green SHAs, with each red failure's printed line.
2. **Per item:** the change, with file and line, and the measured result for the new shapes.
3. **Mutants:** F and G, and "fallback removed", each formed in scratch and reverted, with the named tests that fail.
4. **Counts:** fixtures, records, `KNOWN_DIVERGENCES` entries, question ids and warning rows, before and after.
5. **Diffs:**
   - `git diff --stat 925b4f65 -- tests/oracle-fixtures` shows only additions plus `heic-warnings.txt`;
   - `git diff --stat origin/main -- src fuzz` is empty;
   - `just oracle-record` run twice gives no diff.
6. **Gates:**
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass and `SKIP` counts);
   - `just validate`, `just cost-audit`, `just forbid-unsafe`.

## Out of Scope

- Locating the `uuid` or `moov` XMP (SPEC-067).
- The next-IFD rule (SPEC-066).
- Editing DEC-025 or DEC-026: propose wording in the handback instead.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter: `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it from the harness. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`, and the spec's `task.cycle` → `verify`.
4. Add the timeline line `- [x] build (fix round 1) — HANDOFF-175 (claude-sonnet-5-5): …` before `- [ ] ship`.
5. Commit and push. Use Conventional Commits naming SPEC-062, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Do not merge or enable auto-merge.

**If blocked:** set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`; add a question to `guidance/questions.yaml`; commit and push.

### Housekeeping
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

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
