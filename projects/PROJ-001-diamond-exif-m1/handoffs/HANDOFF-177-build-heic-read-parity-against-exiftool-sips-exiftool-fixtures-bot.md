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
  id: HANDOFF-177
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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: chore/spec-062-heic-read-parity
  pr: 108
  completed_at: 2026-12-17               # YYYY-MM-DD
  notes: "tokens_total and duration are null: the orchestrator records them from the harness result; the agent does not estimate. "                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-177: HEIC read parity against ExifTool (SPEC-062) (build, fix round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-062 back to `claude-sonnet-5-5` (implementer) for **fix round 2**.

Verify round 2 (HANDOFF-176, ⚠ punch list at `7731481e`, handback `7106a99d`) confirmed that all five fix-round-1 items are closed. It found:
- one new L: QuickTime GPS in `moov`;
- three S items, plus nits.

jysf chose (2026-12-17) to widen SPEC-067 to every place outside items where ExifTool reads XMP or GPS. So here, as in round 1, the new shapes are only **pinned as named uncounted exceptions** that SPEC-067 removes. There is no `src/` change.

Before this handoff, the architect committed:
- DEC-025 and DEC-026 (amendment of 2026-12-17) reworded;
- SPEC-067 widened;
- the spec's "Verify round 2" subsection.

- **PR #108**, branch `chore/spec-062-heic-read-parity`.
- **The verifier's builders and tests:** `/private/tmp/claude-501/spec062-verify2/` (`tools/vb9.py` and `tools/vb10.py` for the QuickTime shapes, plus its 20-case scratch test for F′). Read them for the shapes; rebuild in Rust; do not commit them.

## The punch list

**1. QuickTime GPS and trak XMP: pin as named exceptions (L in the verify; small here).**
- **Add three shapes to `tests/support/oracle_heic.rs` `shapes()`** (about line 653):
  - `moov-udta-gps-coordinates`: `moov`/`udta`/`©xyz`, holding `+37.4175-122.1000/` in the atom's string form; take it from `vb9.py`/`vb10.py`.
  - `moov-udta-meta-ilst-gps-coordinates`: `moov`/`udta`/`meta`/`ilst`/`©xyz`.
  - `moov-trak-udta-xmp`: `moov`/`trak`/`udta`/`XMP_`, holding the `xmp:CreatorTool` packet.
- **Measure them live and record them.** Expect ExifTool to print `Composite:GPSLatitude` and `GPSLongitude` on the first two, and CreatorTool on the third. We read nothing, with `unread_items() == 0`.
- **Pin them:**
  - the GPS pair under a new question id, `heic-quicktime-gps-outside-items`;
  - `moov-trak-udta-xmp` under the existing `heic-xmp-outside-items`;
  - both questions say SPEC-067 locates them.
- **Add all three to `UNCOUNTED`** (`tests/heic_oracle.rs:938`) → SPEC-067, and update the count `(28, 5)` (line 1135) to what you measure. With 2+2+1 new selectors that is `(28, 10)`; assert the measured value.
- **Widen `HEIC_OUTSIDE_MEASURED`** (`tests/support/oracle.rs`) with the three places.

**2. Mutant F′ (S).**
- **The mutant:** drop `m.ours.is_none() &&` from the `EXIF_UNREAD` clause in `heic_entry_covers` (`tests/support/oracle.rs:1973`). Under it, all 48 `heic_oracle` tests still pass, because the perturb test (`tests/heic_oracle.rs:1641`) only perturbs values we read.
- **Fix:** add an arm to `oracle_names_the_one_selector_perturbed_in_every_pinned_heic_fixture`. Where ours is `None` and ExifTool's is `Some`, set ours to `perturb(theirs)` and require exactly that selector to be named.
- **Show red:** F′ fails it, and F and G still fail it.

**3. The `idat` collision wording (S).**
- The trigger is the ExifIFD's position in the file, not the `iloc` version: version 2 warns only at a 17-byte first `idat`, and version 1 only at 23.
- Reword `guidance/questions.yaml` (about lines 2121 and 2132) to match DEC-026's corrected amendment bullet. The v1 17-byte fixture is a **layout** control, not a version control.
- **Optional:** add `exif-iloc-v1-idat-two-boxes-23`, which warns, as a second pinned fixture under the same question. Measure it first.

**Nits:**
- `tests/heic_oracle.rs:1518`: replace "Difference 11" with "the unnumbered `idat` collision (DEC-026 amendment of 2026-12-17)".

**Re-recording** may only add records and change `heic-warnings.txt` if a warning row is added. If any existing record or any non-HEIC expectation changes, stop and report.

## Context the Receiving Agent Needs

- **Read:**
  - HANDOFF-176's `## Handback`;
  - the spec's "Changed at the verify" section with its "Verify round 2" subsection;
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
2. Per item, the change with file and line, and the measured results of the new shapes.
3. **Mutants:** F, F′ and G, each formed in scratch, reverted, with the named failing tests.
4. Counts before and after.
5. **Diffs:**
   - `git diff --stat 7731481e -- tests/oracle-fixtures`;
   - `git diff --stat origin/main -- src fuzz` is empty;
   - `just oracle-record` run twice gives no diff.
6. **Gates:**
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass and `SKIP` counts);
   - `just validate`, `just cost-audit`, `just forbid-unsafe`.

## Out of Scope

- Locating any of these places (SPEC-067).
- Editing DEC files: propose wording in the handback instead.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter: `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it from the harness. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`, and the spec's `task.cycle` → `verify`.
4. Add the timeline line `- [x] build (fix round 2) — HANDOFF-177 (claude-sonnet-5-5): …` before `- [ ] ship`.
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
- **All acceptance criteria met?** yes
- **SHAs:** red `ac96ce4b` (tests for the three shapes, the ours-None arm), red `4607c54b` (the v1 23-byte layout test), green `06d7caf3`.

**Red failures (printed):**
- `ac96ce4b`: `missing fixture heic-moov-trak-udta-xmp` (heic_oracle.rs:239); `missing divergence heic-xmp-outside-items on heic-moov-trak-udta-xmp` (:1047); `cannot read .../heic-moov-udta-gps-coordinates.txt (No such file or directory ...; run just oracle-record)`; `reads-less selectors, uncounted left: (28, 5) right: (28, 10)` (:1150). 44 passed, 5 failed.
- `4607c54b`: `missing fixture heic-exif-iloc-v1-idat-two-boxes-23`; `missing divergence heic-exiftool-idat-address-collision on heic-exif-iloc-v1-idat-two-boxes-23`; `cannot read .../heic-exif-iloc-v1-idat-two-boxes-23.txt`; `heic-warnings.txt must hold the table's fixtures`. 45 passed, 4 failed.

**Items:**
1. Three shapes in `tests/support/oracle_heic.rs` `shapes()`: `moov-udta-gps-coordinates`, `moov-udta-meta-ilst-gps-coordinates` (ISO 6709 `+37.4175-122.1000/`, from vb9/vb10) and `moov-trak-udta-xmp`. Measured live: ExifTool prints `Composite:GPSLatitude` 37.4175 and `GPSLongitude` -122.1 on the two GPS ones and `XMP-xmp:CreatorTool` DiamondTool on the third, nothing else; we read nothing, `unread_items() == 0`, no regions. GPS pair is pinned under new question `heic-quicktime-gps-outside-items` (4 entries); the trak XMP under `heic-xmp-outside-items` (1 entry). All three are in `UNCOUNTED` to SPEC-067; count is `(28, 5)` to `(28, 10)` (measured). `HEIC_OUTSIDE_MEASURED` widened and `HEIC_QT_GPS_*` added in `tests/support/oracle.rs`. New test `quicktime_gps_outside_the_items_is_read_by_exiftool_and_not_located_by_us`; the XMP test covers the third fixture.
2. Perturb test (`tests/heic_oracle.rs`) gains the arm "ours None, ExifTool Some: set ours to `perturb(theirs)`, require exactly that selector".
3. `guidance/questions.yaml`: the idat question now says the trigger is the layout, not the version (v2 warns at a 17-byte first idat, v1 at 23, 6-byte gap), and that the v1 17-byte file is a layout control. Optional fixture added: `exif-iloc-v1-idat-two-boxes-23` (measured: warns "ExifIFD pointer references previous EXIF directory", prints exactly the twelve non-ExifIFD selectors); pinned under the same question with the `exif:*` wildcard to `heic-exif-basic`; a `heic-warnings.txt` row and a warning-table row added. The idat test is now `the_idat_collision_depends_on_the_layout_and_its_v1_17_byte_control_agrees`; `HEIC_IDAT_MEASURED` reworded.
4. Nit: "Difference 11" replaced with "The unnumbered `idat` collision (DEC-026 amendment of 2026-12-17)".

**Mutants** (formed with perl, confirmed by diff, reverted with `git checkout`; each fails only `oracle_names_the_one_selector_perturbed_in_every_pinned_heic_fixture`, 48 passed, 1 failed):
- F: `EXIF_ANY` clause without `&& m.theirs.is_none()`.
- F': `EXIF_UNREAD` clause without `m.ours.is_none() &&`. Fails at the new arm: `heic-exif-extent-twice IFD0:ImageWidth (ours absent, ExifTool's present: ours set): stale []  left: [] right: ["IFD0:ImageWidth"]`. Before the arm: all 48 passed (verify round 2).
- G: the pin `diff` in `compare_heic` replaced by `let _ = (s, p);`.

**Counts, before (7731481e) to after:** fixtures 65 to 69; heic records 284 to 288; `KNOWN_DIVERGENCES` HEIC entries 33 to 39; question ids 7 to 8; warning rows 30 to 31; `heic_oracle` tests 48 to 49 passed (+1 ignored both times); `(less, gap)` (28, 5) to (28, 10).

**Diffs:** `git diff --stat 7731481e -- tests/oracle-fixtures`: 5 files, 19 insertions, 1 deletion (4 new records plus `heic-warnings.txt`: `fixtures 30` to `31` and one new section). No existing record changed. `git diff --stat origin/main -- src fuzz` is empty. `cargo run --example oracle_record` run twice after green: no diff either time (and a third run: none).

**Gates (after the last code edit):** `just lint` 0, `just lint-fuzz` 0 (tree clean after), `cargo fmt --check` 0, stable `cargo clippy --all-targets -- -D warnings` 0, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` 0 (2172 passed, 0 failed, 31 ignored, 0 SKIP lines), `just forbid-unsafe` 0, `just validate` 0, `just cost-audit` 0.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null: the orchestrator records it from the harness result
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** none available to the agent (harness report, recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - None. No `src/` change. Optional v1-23 fixture added (the handoff offered it). The perturb arm's count assertion is `>= 1`, not a fixed number.
- **Follow-up work identified:**
  - SPEC-067 must locate `moov/udta/©xyz`, `moov/udta/meta/ilst/©xyz` and `moov/trak/udta/XMP_` and remove 5 `UNCOUNTED` rows (the two GPS fixtures, and the uuid, udta and trak XMP ones) and their 7 `KNOWN_DIVERGENCES` entries (4 GPS, 3 XMP), and the question ids `heic-quicktime-gps-outside-items` and `heic-xmp-outside-items`.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>
