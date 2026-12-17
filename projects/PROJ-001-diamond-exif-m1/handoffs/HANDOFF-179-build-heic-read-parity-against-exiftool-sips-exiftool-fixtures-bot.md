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
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5
  verdict: null
  basis: agent-result
  tokens_total: 181281               # the orchestrator records it from the harness; not estimated here
  estimated_usd: null
  duration_minutes: 29
  branch: chore/spec-062-heic-read-parity
  pr: 108
  completed_at: 2026-12-17
  notes: "Fix round 3 cost from the harness agent result (final task notification): 181,281 subagent tokens, 54 tool uses, 1,690,455 ms (29 min, rounded up). The builder reported a non-empty src/fuzz diff against origin/main; the orchestrator re-checked after git fetch and both the tip and merge-base diffs are empty (stale ref). estimated_usd left null."
  synced_at: 2026-12-17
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

- **Branch / PR:** `chore/spec-062-heic-read-parity`, PR #108.
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** yes. No `src/` or `fuzz/` change, no `#[allow]`, no new wildcard, no existing record or non-HEIC expectation changed.

**SHAs.** Red `3f3ff92b` (shapes, records, tests; no KNOWN_DIVERGENCES entries). Green `0795c14e` (entries, questions). Bookkeeping commit follows.

**Red failures** (`DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test heic_oracle`: 44 passed, 9 failed), first printed line of each:
- `exif_outside_the_items_is_read_by_exiftool_and_not_located_by_us`: `heic-moov-uuid-canon-cmt1: exact-selector entries, no wildcard` (left: [], right: the 20 selectors).
- `canon_cmt1_beside_an_exif_item_gives_exiftools_outside_values_for_sixteen_selectors`: `heic-moov-uuid-canon-cmt1-beside-exif-item: exact-selector entries, no wildcard` (left: [], right: 16).
- `quicktime_gps_in_more_places_is_read_by_exiftool_and_not_located_by_us`: `heic-meta-keys-location-iso6709: exact-selector entries, no wildcard` (left: [], right: [lat, lon]).
- `xmp_in_a_trak_uuid_is_read_by_exiftool_and_not_located_by_us`: `heic-moov-trak-uuid-spherical-xmp: exact-selector entries, no wildcard` (left: [], right: [CreatorTool]).
- `every_known_divergence_has_a_question_entry`: `missing divergence heic-quicktime-exif-outside-items on heic-moov-uuid-canon-cmt1`.
- `replay_heic_records_are_clean_on_an_unmodified_reading`: `heic-moov-uuid-canon-cmt1: unexplained [IFD0:ImageWidth: ours=None theirs=Some("100"); ...`.
- `oracle_names_the_one_field_perturbed_in_a_heic_record`: `control heic-moov-uuid-canon-cmt1`.
- `every_divergence_where_exiftool_reads_more_is_counted_in_unread_items`: `reads-less selectors, uncounted` left (28, 10), right (28, 74).
- `live_heic_parity_on_fixtures`: `heic-moov-uuid-canon-cmt1: IFD0:ImageWidth: ours=None theirs=Some("100")`.
After the entries were added the only failure was `every_known_divergence_has_a_question_entry` (`no question heic-quicktime-exif-outside-items in guidance/questions.yaml`); the question made it green (53 passed).

**Shapes** (ExifTool `-T -n -s3` of the 22 selectors; ours reads nothing and `unread_items()` is 0 on all but the item in the beside shape):

| Shape | ExifTool printed | Entries (exact selectors) | Question |
|---|---|---|---|
| `moov-uuid-canon-cmt1` | all 20, equal to `heic-exif-basic` (100, 50, MakeOne, ... GPS 31.4252083333333 / 121.096916666667) | 20 | `heic-quicktime-exif-outside-items` |
| `moov-uuid-canon-cmt1-beside-exif-item` | 20 selectors, MIXED: ImageWidth 200, ImageHeight 100, Orientation 8, XResolution 144 are the item's; the other 16 are the outside (CMT1) values | 16 (value conflicts) | same |
| `moov-udta-rmkn` | all 20, equal to `heic-exif-basic` | 20 | same |
| `meta-keys-location-iso6709` | GPS 37.4175 / -122.1 | 2 | `heic-quicktime-gps-outside-items` |
| `moov-meta-ilst-xyz` | GPS 37.4175 / -122.1 | 2 | same |
| `moov-udta-at-xyz` | Composite:GPSLatitude = the raw atom text (two length/language bytes, then `+37.4175-122.1000/`); no longitude | 1 (latitude) | same |
| `moov-udta-loci` | GPS 37.41750 / -122.09999 | 2 | same |
| `moov-trak-uuid-spherical-xmp` | CreatorTool DiamondTool | 1 | `heic-xmp-outside-items` |

All eight are in `UNCOUNTED` (SPEC-067). New tests assert, per shape, what ExifTool prints and the exact entry set; the beside test asserts ExifTool's value on each of the 16 is the outside one (equal to `heic-exif-basic`'s) and the four first-block-wins ones are the item's.

**Counts, before (06d7caf3) and after:** fixtures 69 to 77; records 288 to 296 (files `heic-*.txt` in `tests/oracle-fixtures/exiftool`, warnings file included in both); KNOWN_DIVERGENCES HEIC entries 39 to 103 (+56 Exif, +7 GPS, +1 XMP); question ids 8 to 9 (`heic-quicktime-exif-outside-items`); `(less, gap)` (28, 10) to (28, 74).

**Diffs.** `git diff --stat 8cead98a -- tests/oracle-fixtures` shows only added files (8 new records, 0 changed). `git diff --stat origin/main -- src fuzz` is empty. `just oracle-record` run after the green commit, twice: no diff either time.

**Gates** (after the last code edit, foreground, tip 4f6586cb): `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy `-D warnings`, `just validate` (64 artifacts, 296 parse), `just cost-audit`, `just forbid-unsafe`, `just lint-no-allow`: all exit 0. `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, 2176 passed, 0 failed, 31 ignored (pre-existing `#[ignore]`), 0 `SKIP` lines (ExifTool 13.55 present).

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
  - Decided where the handoff is wrong (the record wins): (1) `moov-uuid-canon-cmt1-beside-exif-item`: ExifTool does not return the outside values for all 20; it keeps the item's value for the four first-block-wins selectors and takes the outside value for 16, so 16 entries, not 20. (2) `moov-udta-at-xyz`: ExifTool prints only the raw atom text as `Composite:GPSLatitude` and no longitude, not a GPS pair; one entry. (3) The table's "ours are the item's" holds for all 20.
  - The `loci` position prints as 37.41750 / -122.09999 (16.16 fixed point), pinned as measured.
- **Follow-up work identified:**
  - SPEC-067 removes the 64 new entries and the 8 `UNCOUNTED` rows; for the beside shape it must decide which Exif block an audit reports.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The table's expectations for two shapes (the beside shape and `@xyz`) were guesses; measuring first settled them. `timeout` is not on this macOS, so a command meant to be bounded was not.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Whether new shapes join `WARNING_FIXTURES`; I left them out, as the handoff did not ask.

3. **If you did this task again, what would you do differently?**
   — Nothing material: measure all eight shapes before writing any test.
