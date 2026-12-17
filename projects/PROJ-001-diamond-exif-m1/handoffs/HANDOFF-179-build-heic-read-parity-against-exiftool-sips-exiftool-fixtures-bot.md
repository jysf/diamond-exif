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
  id: HANDOFF-179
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

# HANDOFF-179: HEIC read parity against ExifTool (SPEC-062) (build, fix round 3)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-062 back to `claude-sonnet-5-5` (implementer) for **fix round 3**.

Verify round 3 (HANDOFF-178, ⚠ punch list at `8cead98a`, handback `fb29ca46`) confirmed that fix round 2 is correct. It found seven more families of places outside items that ExifTool 13.55 reads in a file it calls HEIC, while we count nothing.

jysf chose (2026-12-17) **one pinned representative per family, then stop**. The full survey and every reader change belong to SPEC-067, which is now widened and covers Canon's CMT boxes. Verify round 4 will be narrow. So this round only **adds pinned shapes and fixes wording**. There is no `src/` change.

Before this handoff, the architect committed:
- the DEC-026 amendment bullet "More families outside items";
- SPEC-067 widened;
- the spec's "Verify round 3" subsection.

- **PR #108**, branch `chore/spec-062-heic-read-parity`.
- **The verifier's builders and outputs:** `/private/tmp/claude-501/spec062-verify3/` (`tools/s3.py` to `s6.py`; `p1/` to `p6/` with ExifTool's output). Read them for the exact bytes; rebuild in Rust; do not commit them.

## The punch list

**1. One pinned shape per family (L in the verify; small here).**

Each shape is a valid HEIC (`ftyp heic`, a `meta` with one `hvc1` item, `mdat`) plus the one extra box, built as the verifier built it. Add each to `tests/support/oracle_heic.rs` `shapes()` (near line 673), measure it live, and record it:

| Shape | Box | Expect from ExifTool | Question id |
|---|---|---|---|
| `moov-uuid-canon-cmt1` | `moov/uuid` `85C0B687-820F-11E0-8111-F4CE462B6A48` holding `CMT1` (a TIFF with all 20 selectors) | all 20 | new `heic-quicktime-exif-outside-items` |
| `moov-uuid-canon-cmt1-beside-exif-item` | the same, plus a real Exif item with different values | the outside values; ours are the item's | `heic-quicktime-exif-outside-items` |
| `moov-udta-rmkn` | `moov/udta/RMKN` (raw TIFF) | all 20 | `heic-quicktime-exif-outside-items` |
| `meta-keys-location-iso6709` | `keys` (`mdta` `com.apple.quicktime.location.ISO6709`) + `ilst` inside the HEIC's own top-level `meta` | GPS pair | `heic-quicktime-gps-outside-items` |
| `moov-meta-ilst-xyz` | plain (non-full) `moov/meta` with `hdlr` + `ilst/©xyz` | GPS pair | `heic-quicktime-gps-outside-items` |
| `moov-udta-at-xyz` | `moov/udta/@xyz` | GPS pair | `heic-quicktime-gps-outside-items` |
| `moov-udta-loci` | `moov/udta/loci` (3GPP) | GPS pair | `heic-quicktime-gps-outside-items` |
| `moov-trak-uuid-spherical-xmp` | `moov/trak/uuid` with the SphericalVideoXML UUID, holding a CreatorTool packet | CreatorTool | `heic-xmp-outside-items` |

- **Every mismatch is pinned by exact-selector entries.** No new wildcards: the 20-selector families get one entry per selector.
- **Every shape where ExifTool reads more and we count nothing** goes in `UNCOUNTED` (`tests/heic_oracle.rs:943`) → SPEC-067. Update the count assertion (`:1152`) to what you measure.
- **The beside-an-Exif-item shape** is a value conflict, not reads-less: both sides have values. Pin each differing selector, and add a test asserting that ExifTool's value is the outside one. Our reader does nothing different there; this pin is what SPEC-067 must resolve.
- **If a shape measures differently from the table, the record wins.** Report it under "Decided where the handoff is wrong".

**2. `questions.yaml`, question `heic-exiftool-idat-address-collision` (S, about line 2144).**
- The text calls the v1 control "the same layout with iloc v1", but later lines say it is not the same layout. Make them consistent: it is a layout control.
- It names the old test `iloc_v2_two_idat_boxes_reads_more_and_its_v1_control_agrees`. Use the current name, `the_idat_collision_depends_on_the_layout_and_its_v1_17_byte_control_agrees`.

**3. Add the new question `heic-quicktime-exif-outside-items`.** Model it on `heic-quicktime-gps-outside-items`, and say SPEC-067 resolves it.

**Re-recording** may only add records. If any existing record or any non-HEIC expectation changes, stop and report.

## Context the Receiving Agent Needs

- **Read:**
  - HANDOFF-178's `## Handback`, all of it, including the "Survey for SPEC-067";
  - the spec's "Changed at the verify" section with its subsections for rounds 2 and 3;
  - DEC-026's amendment of 2026-12-17;
  - SPEC-067's frame.
- **Constraints:** `test-before-implementation` (red commits, then green; show each red failure), `oracle-must-be-shown-red`. No `src/` change, no `#[allow]`, no new dependency. Leave `fuzz/Cargo.lock` and the seeds unchanged.
- **Toolchain:**
  - `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`.
  - ExifTool 13.55: run it, never read its source, never pass `-m`, and run every call under `perl -e 'alarm N; exec @ARGV' --`.
  - Prefer perl over BSD `sed` for mutants, and confirm each one took.
- Run the full gates after your last edit, in the foreground. Do not hand back while a run is still going.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes:
1. Red and green SHAs, with each red failure's printed line.
2. Each shape's measured ExifTool output beside ours, and its pins.
3. Counts before and after: fixtures, records, entries, question ids and `(less, gap)`.
4. **Diffs:**
   - `git diff --stat 8cead98a -- tests/oracle-fixtures`;
   - `git diff --stat origin/main -- src fuzz` is empty;
   - `just oracle-record` run twice gives no diff.
5. **Gates:**
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass and `SKIP` counts);
   - `just validate`, `just cost-audit`, `just forbid-unsafe`.

## Out of Scope

- Any reader change (SPEC-067).
- Surveying further places: SPEC-067's design does that.
- Editing DEC files.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter: `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it from the harness. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`, and the spec's `task.cycle` → `verify`.
4. Add the timeline line `- [x] build (fix round 3) — HANDOFF-179 (claude-sonnet-5-5): …` before `- [ ] ship`.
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
