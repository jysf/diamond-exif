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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model)
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # the orchestrator records it from the harness agent result
  estimated_usd: null
  duration_minutes: null
  branch: chore/spec-062-heic-read-parity
  pr: 108
  completed_at: 2026-12-17
  notes: "Verify round 2 at 7731481e: punch list, 1 L (QuickTime GPS in moov/udta read by ExifTool as Composite:GPSLatitude/Longitude, uncounted) and 3 S. tokens_total and duration left null: the orchestrator records them from the harness agent result; not estimated."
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

- **Branch / PR:** `chore/spec-062-heic-read-parity`, PR #108 (https://github.com/jysf/diamond-exif/pull/108). Not merged, and auto-merge is not enabled.
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** Every round-1 item is closed as written, and every gate is green. Two things are still open. First, a new shape outside the three named exceptions: ExifTool reads more there and `unread_items() == 0`, on two of the compared selectors (item 1). Second, one more way to loosen the wildcard pin that no test catches (item 2).
- **For `verify`:** ⚠ **PUNCH LIST** (1 L, 3 S), verified at `7731481e`.

All work was done in clean clones under `/private/tmp/claude-501/spec062-verify2/`:
- `repo/` for probes and mutants, with `CARGO_TARGET_DIR=target/`;
- `gate/` for the gates, with `CARGO_TARGET_DIR=target-gate/`.

Other details:
- ExifTool 13.55 ran under `perl -e 'alarm 30; exec @ARGV' --`, never with `-m`.
- Builders are in `tools/` (`vb6.py` to `vb10.py`, on top of round 1's `vb.py` and `vb2.py`). The probe is `tools/probe.sh` plus a scratch `tests/zz_probe.rs`. Mutant runners are `tools/mut.sh` and `tools/recmut.sh`.
- Every mutant was formed with perl, confirmed by `git diff`, and reverted. `git status` was clean after each one (apart from the scratch probe file).
- No code change on the branch.

### Punch list

1. **(L) ExifTool reads QuickTime GPS from `moov/udta` as `Composite:GPSLatitude` and `Composite:GPSLongitude`. We count nothing.** This is the defect class the handoff ranks first. It is outside the three named exceptions, and outside SPEC-067's frame, which is XMP only.
   - **Shapes.** Each is `ftyp heic` with a valid `meta` (`hvc1` item only) plus one of these:
     - `moov/udta/©xyz` holding `+37.4175-122.1000/` (a QuickTime `©xyz` atom: 2-byte length, 2-byte language, string);
     - `moov/udta/meta/ilst/©xyz/data` with the same string;
     - the first shape placed before `meta`;
     - the first shape with no `meta` at all.
   - **ExifTool 13.55 (`-T -n -s3`, the record command)** prints `Composite:GPSLatitude 37.4175` and `Composite:GPSLongitude -122.1` on all four. With `-a -G1` it shows `[UserData] GPSCoordinates : 37.4175 -122.1` and `[Composite] GPSPosition`. It gives no warning, and `FileType` is HEIC.
   - **`read_with`:** no block, no region, `unread_items() == 0`. There is no issue, apart from `MissingMeta` in the file with no `meta`. The probe tags all four `LESS-UNCOUNTED`, on the two GPS selectors.
   - **Related, not visible on the 22 selectors:**
     - `moov/trak/udta/©xyz`: ExifTool prints `[Track1UserData] Track1GPSCoordinates` (raw) and no Composite.
     - `moov/udta/meta/ilst/©ART`: ExifTool prints `[ItemList] Artist`, which is not `IFD0:Artist`.
   - **Neither tool reads:** top-level `udta/©xyz`; `moov/meta/ilst/©xyz`; my `moov/meta` `keys` + `ilst` `com.apple.quicktime.location.ISO6709` (possibly a builder fault).
   - **ExifTool will not write these into a HEIC.** `-UserData:GPSCoordinates=`, `-Keys:GPSCoordinates=` and `-ItemList:GPSCoordinates=` on `sips-bare.heic` all leave nothing. So the shape is hand-built or comes from another writer, the same standing as round 1's `moov/udta/XMP_`.
   - **Why it is missed:**
     - DEC-025 does not enter `moov` (`decisions/DEC-025-…md:85`).
     - Round 1 and the DEC-026 amendment looked only for XMP under `moov`.
     - `every_divergence_where_exiftool_reads_more_is_counted_in_unread_items` sees only pinned entries.
   - **Fix:**
     1. Add the shape `moov-udta-gps-coordinates` (`moov/udta/©xyz`, after `meta`) to `tests/support/oracle_heic.rs` `shapes()`, beside `moov-udta-xmp` (about line 653). Record it.
     2. Pin `Composite:GPSLatitude` and `Composite:GPSLongitude` under a question id. Either extend `heic-xmp-outside-items` or, better, add a new `heic-quicktime-metadata-outside-items`.
     3. Add the fixture to `UNCOUNTED` (`tests/heic_oracle.rs:938`) with its removing spec, and make the count `(28, 7)` (`tests/heic_oracle.rs:1135`).
     4. jysf chooses the removing spec. Either widen SPEC-067's Goal (`specs/SPEC-067-…md:95`) from "XMP" to "the metadata ExifTool reads under `moov`", including QuickTime `©xyz` GPS (as a located region, or as a counted unread item), or frame a new spec that also ships before SPEC-063.
     5. Add a third bullet to DEC-026's amendment (line 203), and note it at DEC-025:85.

     Builders: `/private/tmp/claude-501/spec062-verify2/tools/vb9.py` and `vb10.py`, with outputs in `p9/` and `p11/`.

2. **(S) A third way to loosen the wildcard pin that no test catches: the mirror of mutant F on `EXIF_UNREAD`.**
   - **Mutant F′:** in `heic_entry_covers` (`tests/support/oracle.rs:1973`), drop `m.ours.is_none() &&` from the `EXIF_UNREAD` clause. All 48 `heic_oracle` tests pass (48 passed, 0 failed).
   - Under F′, if our reading of `heic-exif-extent-twice` gained a WRONG value for any selector, that mismatch would be "explained", and the comparison would stay green:
     - `compare_heic` pins only ExifTool's side for `EXIF_UNREAD`;
     - the perturb test perturbs our value only `if let Some(v) = &ours[i]` (`tests/heic_oracle.rs:1641`), and on that fixture all 20 of ours are `None`.
   - **Shown:** a scratch test (`zz_verifier_unread_wildcard_ours_gains_a_wrong_value`) sets each of the 20 `None`s to `perturb(theirs[i])`. It passes clean at the tip (20 of 20 name exactly that selector). It fails under F′: `heic-exif-extent-twice IFD0:ImageWidth left: [] right: ["IFD0:ImageWidth"]`.
   - **Fix:** in `oracle_names_the_one_selector_perturbed_in_every_pinned_heic_fixture`, add an `else if let Some(v) = &theirs[i]` arm (ours `None`) that sets our value to `oracle::perturb(norm, v)` and requires exactly that selector. Count it: 20 cases, from `heic-exif-extent-twice`.

3. **(S) A second XMP place outside SPEC-067's frame: `moov/trak/udta/XMP_`.**
   - ExifTool prints `XMP-xmp:CreatorTool` (CreatorTool packet), and `XMP-exif:GPSLatitude/GPSLongitude` (GPS packet). We count nothing, and `unread_items() == 0`.
   - **Neither tool reads:** `moov/trak/uuid`, `moov/trak/mdia/udta/XMP_`, `moov/trak/mdia/minf/udta/XMP_`, `moov/trak/meta/XMP_`, `moov/trak/udta/meta/XMP_`, `moov/trak/XMP_`, `moov/meta/XMP_`, `moov/XMP_`, `moov/udta/uuid`, `moov/trak/udta/uuid`.
   - **Fix:** name `moov/trak/udta/XMP_` in SPEC-067's Goal (`specs/SPEC-067-…md:95`), in DEC-026's amendment (line 203) and in `questions.yaml` `heic-xmp-outside-items` (line 2103). A pinned fixture is optional. Builder: `tools/vb8.py`, outputs in `p8/`.

4. **(S) The `idat` collision does not depend on the `iloc` version. DEC-026's amendment and the question say it does.**
   - **The sweep:** I swept the decoy `idat` length from 1 to 64 for both `iloc` versions, using the branch's own builder (`Cfg.idat_decoy` and `tiff_full(1)`; a scratch `pub fn` in the clone).
     - Version 2 warns only at 17, which confirms "5–39 swept, warning at 17 only" and extends it.
     - Version 1 warns only at **23**: "ExifIFD pointer references previous EXIF directory", the same 12 selectors, no ExifIFD. We read all 20, and `unread_items()` is 0.
     - The difference, 6 bytes, is how much longer version 2's `iloc` is (4-byte item count and item IDs). So the trigger is the absolute position of the ExifIFD, not the version.
   - The 17-byte version-1 file is a layout control, not a version control.
   - The committed fixtures are byte-equal to my `v2-d17` and `v1-d17`.
   - I did not re-run the ExifIFD-pointer sweep (218, 8, 376).
   - **Fix (wording only):**
     - DEC-026:202: see "DEC wording proposals" below.
     - `guidance/questions.yaml:2121`: "(iloc v2)" becomes "(at one layout; iloc v1 at another)".
     - Line 2132: "Control: … the same layout with iloc v1" becomes "the same decoy length with iloc v1, which does not collide (v1 collides at a 23-byte decoy)".
     - Optionally record `v1-d23` as a second pinned fixture.

### Evidence by check

**1a. uuid and moov XMP, re-measured live, and their neighbours** (probe: fresh ExifTool against `read_with`, 22 selectors and `unread_items()`).
- **`heic-uuid-xmp` and `heic-moov-udta-xmp` (the committed bytes):**
  - ExifTool prints only `XMP-xmp:CreatorTool = DiamondTool`, with no warning.
  - We have no region, and `unread_items() == 0`.
  - The probe tags exactly these two plus `heic-ifd0-without-next-pointer` `LESS-UNCOUNTED` among the 65 fixtures.
- **Neighbours (29 files, `vb6.py`).** ExifTool reads XMP that we do not count in all of these:
  - `uuid` before `meta`;
  - `uuid` with no `meta` (and with `mdat`);
  - two XMP `uuid`s (a then b, garbage then a, a then garbage);
  - another UUID then the XMP `uuid`;
  - `uuid` after `mdat`;
  - `moov/udta/XMP_` beside `moov/meta` (either order), beside `moov/udta/meta`, before `meta`, and with no `meta`;
  - two `moov`s, and two `udta`s;
  - `uuid` plus `moov`;
  - a `mif1` brand.

  All are within SPEC-067's two named places.
- **ExifTool reads nothing from:**
  - a `uuid` with another UUID (random, or Canon's) holding XMP;
  - a `uuid` of size 0 at the end;
  - a `uuid` inside `free`;
  - a `uuid` inside `meta`;
  - `moov/XMP_`.
- **GPS in the packet.** ExifTool reads a GPS-only packet in a `uuid` (with or without `meta`) and in `moov/udta/XMP_`. With `-a -G1` it prints `[XMP-exif] GPSLatitude -37.4175`, `GPSLongitude -122.1` and Composite `GPSPosition`. It does NOT fill `Composite:GPSLatitude` (that needs `GPS:` tags), so the 22-selector comparator calls these files AGREE.
  - **SPEC-067 must therefore test a GPS-only packet** and not rely on CreatorTool. DEC-026's amendment already says "and GPS in `XMP-exif`", which is right.
- **Coexistence (`vb7.py`).**
  - An Exif item plus a `uuid` or `moov` packet: `LESS-UNCOUNTED` on CreatorTool, as expected.
  - An XMP item plus a `uuid`/`moov` packet: presence agrees. We locate the item and never see the outside packet, which the comparator cannot show. SPEC-067 should pin which packet ExifTool keeps.
- **New, outside the frame:** `moov/trak/udta/XMP_` (item 3) and QuickTime `©xyz` GPS (item 1).

**1b. The reads-less test's `UNCOUNTED` table** (`tests/heic_oracle.rs:938`).
- It lists exactly the three named fixtures, and the count is `(28, 5)`.
- The set of uncounted fixtures seen must equal the table.
- **Mutants:**
  - **U1:** add `heic-exif-17-items-gps-last` to `UNCOUNTED`. The reads-less test goes red.
  - **U2:** remove `heic-moov-udta-xmp` from it. The reads-less test and `xmp_outside_the_items_is_read_by_exiftool_and_not_located_by_us` go red.
  - **I:** `unread_items()` returns `unread.max(1)`, so a named one stops being uncounted. The reads-less test, `xmp_outside_…` and `every_wrapped_tiff_fixture_…` go red.
  - **H:** `unread_items()` returns 0. The reads-less test goes red.
- When SPEC-067 lands, a named one that stops diverging goes stale (replay red), and the seen-set no longer equals the table. That is correct.

**1c. Wildcard pin.**
- **Mutant F**, re-formed (`EXIF_ANY` without `&& m.theirs.is_none()`): only `oracle_names_the_one_selector_perturbed_in_every_pinned_heic_fixture` fails (47 passed, 1 failed).
- **Mutant G**, re-formed (the pin `diff` in `compare_heic` replaced by `let _ = (s, p);`): only the same test fails.
- **The builder's note** that the test does not blank ExifTool's value is covered for the two `EXIF_ANY` fixtures where ExifTool prints anything, by `assert_prints_exactly`. On the other four, ExifTool prints nothing.
- **Removing a fixture from `HEIC_PINS`** makes `compare_heic` report the wildcard as stale, so the replay goes red.
- **The third way, which survives:** F′ (item 2).

**1d. Difference 7.**
- The assertion holds at the tip.
- **Record mutants on `heic-exif-zero-extent-between.txt`, each red:**
  - R1 (`IFD0:Make` → `-`) and R2 (`ExifIFD:ISO` → `100`): `difference_7_…` and `live_heic_parity_on_fixtures`.
  - R3 (`IFD0:Make` → `MakeTwo`): six tests, including the replay.
- **As strong as per-selector entries?** Yes, or stronger.
  - With the wildcard, the pin and the assertion together, every mismatch must be one of the 10 non-IFD0 selectors, with `ours=Some` and `theirs=None`. That is exactly what 10 explicit entries allow.
  - An explicit entry alone (`heic_entry_covers`, exact selector) would also cover a VALUE mismatch on that selector. The pin plus the assertion forbids that.
  - Loss of a difference (ExifTool starting to print an ExifIFD value) fails `assert_prints_exactly`, as a stale explicit entry would.

**1e. `idat` collision.**
- **v2-17 and the v1-17 control, live:**
  - v2 prints the 10 IFD0 selectors and the 2 GPS ones, and warns. v1 prints all 20, silently. Both are byte-equal to the committed fixtures.
- **The pin is exact at 12.**
  - Record mutants R4 (`GPSLatitude` → `-`), R5 (`ISO` → `100`) and R6 (`Make` → `-`) each fail `iloc_v2_two_idat_boxes_…` and `live_heic_parity_on_fixtures`.
- **The amendment's account:** "lengths 5–39 swept, warning at 17 only" is accurate for v2 (my sweep, 1–64: only 17). Its "with `iloc` version 2" / "version 1 agrees" is not accurate as a rule (item 4).

**1f. Shared fallback.**
- `read_one` tries the typed reading, then FLOAT→RATIONAL and Sint→Uint (`tests/support/oracle.rs:155`). `read_one_any_numeric_type` is gone.
- **Mutant J** (the fallback returns `None`) fails exactly the five named tests:
  - `read_one_reads_a_numeric_tag_of_another_type_for_every_format`;
  - `real_encoder_files_agree_on_every_selector`;
  - `replay_heic_records_are_clean_on_an_unmodified_reading`;
  - `oracle_names_the_one_field_perturbed_in_a_heic_record`;
  - `live_heic_parity_on_fixtures`.
- **No non-HEIC record changed.** `git diff --name-only origin/main -- tests/oracle-fixtures | grep -v /heic-` is empty.
- `git diff 925b4f65 HEAD -- tests/support/oracle.rs` touches only the fallback, three HEIC entries, two HEIC constant pairs and `HEIC_PINS`. No other expectation changed.
- The full suite passes (gate 5).

**2. Nothing else moved.**
- `git diff --stat 925b4f65 -- tests/oracle-fixtures` lists 5 files: 4 new records (4 lines each) and `heic-warnings.txt` (+4, −1).
- `git diff --stat origin/main...HEAD -- src fuzz Cargo.toml Cargo.lock` is empty, so `fuzz/seeds` and `fuzz/Cargo.lock` are unchanged.
- `just lint-no-allow` passes, and no `#[allow]` was added in `src`, `tests` or `examples`.
- `just oracle-record` was run twice in `gate/`: both runs exited 0, and `git status` was clean after each one.
- **Note:** `origin/main` has moved to `29ba95c3` (#98, stage-012 docs only). The PR is MERGEABLE. `mergeStateStatus` read UNSTABLE while one check was still pending; all 29 have since passed.

**3. Parity, re-run live.**
- **Fixtures (65):**
  - 48 AGREE;
  - 12 MORE, exactly the pinned reads-more set;
  - 2 LESS-counted (`17-items-gps-last`, `extent-twice`);
  - 3 LESS-UNCOUNTED, exactly the named three.
- **Seeds (218), on the 20 Exif selectors:** exactly the 8 seeds the spec names differ.
  - 5 read more: `s10` ×2, `z4`, `z6`, `z8`.
  - 3 read less, all with `unread_items() == 1`: `v5`, `v7`, `v8`.
  - No seed is `LESS-UNCOUNTED` on any selector.
- **`sips` + ExifTool, mine** (15 files). The sources:
  - 257×129;
  - 3000×2000, a 24-tile grid with primary item 25;
  - 64×1100, a 3-tile grid;
  - 300×200 with alpha, 2 items with `auxC`;
  - 1500×900 with alpha, 14 items.

  Each source was written with all 20 selectors plus CreatorTool, in II and MM. Five variants: GPS-only, GPS removed, XMP removed, Exif removed then re-added, XMP GPS.

  All 15 AGREE on the 22 selectors. `unread_items()` is 0, and no issue is raised except `EmptyItem` after `-XMP:all=`.
- **The shipped live tests** pass under `DIAMOND_EXIF_REQUIRE_ORACLE=1` (gate 5).
- **The defect that matters:** outside the three named exceptions, reads-less with `unread_items() == 0` was found only in the new shapes of items 1 and 3.

**4. DEC-026 wording against measurement.**
- **Difference 1:** matches. Both `dup-infe` shapes print nothing, and warn "Item info entries are out of order" and "[minor] Empty XMP".
- **Difference 7 and clarification 6:** match. `zero-extent-between` prints the 10 IFD0 values (equal to `exif-basic`'s) and warns "Bad ExifIFD directory" and "Bad GPSInfo SubDirectory start"; `zero-extent-first` prints nothing.
- **The amendment:**
  - The XMP bullet is right for what it names, but incomplete (items 1 and 3).
  - The `idat` bullet overstates the version (item 4).

**5. Gates at the tip** (`gate/`, `7731481e`).
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, 58 binaries, 2,171 passed, 0 failed, 31 ignored, 0 `SKIP` lines. `heic_oracle` reported 48 passed, 1 ignored.
- `just lint`, `cargo fmt --check` and `cargo +stable clippy --all-targets -- -D warnings`: exit 0.
- `just lint-fuzz`: exit 0, with `git status` clean after.
- `just lint-no-allow` and `just forbid-unsafe`: exit 0.
- `just validate`: 64 artifacts valid, 293 parse. `just cost-audit`: pass.
- `gh pr checks 108`: all 29 checks pass at `7731481e`, including `rust / test (with pinned ExifTool, oracle REQUIRED)`.

### DEC wording proposals (the architect edits the DECs)

- **DEC-026 amendment, first bullet (line 202).** Replace "with `iloc` version 2, construction method 1 and two `idat` boxes, ExifTool can warn … The same layout with `iloc` version 1 agrees." with:

  > with construction method 1 and the Exif item in the second of two `idat` boxes, ExifTool can warn "ExifIFD pointer references previous EXIF directory" and drop the 8 ExifIFD selectors, keeping IFD0 and GPS. We read all 20. It depends on where the ExifIFD lands in the file, not on the `iloc` version: with `tiff_full(1)`, version 2 warns only at a 17-byte first `idat` (lengths 1–64 swept), and version 1 only at 23, 6 bytes later, which is how much longer version 2's `iloc` is. `heic-exif-iloc-v1-idat-two-boxes` (version 1, 17 bytes) is a layout control.

- **DEC-026 amendment, second bullet (line 203).** Add `moov/trak/udta/XMP_` to the places ExifTool reads XMP, and move `moov/trak/uuid`, `moov/trak/meta/XMP_` and the `mdia`/`minf` `udta` boxes to "measured to agree".
- **DEC-026 amendment, a third bullet (item 1).** Add:

  > **QuickTime metadata outside items, ExifTool reads more, uncounted today:** ExifTool reads `moov/udta/©xyz` and `moov/udta/meta/ilst/©xyz` as `UserData:GPSCoordinates` and fills `Composite:GPSLatitude`/`GPSLongitude`. It does so before or after `meta`, or with no `meta`. We locate nothing and `unread_items()` stays 0.

  Name the spec jysf chooses.
- **DEC-025:85.** After "`uuid`, `dinf`, `moov`", add:

  > (ExifTool reads XMP and QuickTime user data from some of these: DEC-026 amendment of 2026-12-17)

### Nits

- `tests/heic_oracle.rs:1518`: the doc comment calls the `idat` shape "Difference 11". DEC-026 (amendment of 2026-12-16) says there is no difference 11, and its 2026-12-17 amendment says "Not numbered". Say "the unnumbered `idat` collision (DEC-026 amendment of 2026-12-17)".
- `HEIC_OUTSIDE_MEASURED` (`tests/support/oracle.rs`) names only the two committed places. Widen it with item 3.

### Cost self-report

- **Tokens (total):** null. The orchestrator records it from the harness agent result; I do not estimate it.
- **Estimated USD:** null
- **Duration (minutes):** null (not estimated)
- **Source of the number:** harness report (orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none. Item 1 needs jysf's choice of the removing spec, then a DEC-025/026 amendment.
- **Deviations from spec:** none in the build. The spec's measured table and round 1 did not cover metadata ExifTool reads under `moov` other than `moov/udta/XMP_`.
- **Follow-up work identified:**
  - SPEC-067's frame should cover `moov/trak/udta/XMP_`, GPS-only packets, and which packet wins when an XMP item and an outside packet coexist.
  - jysf should decide whether QuickTime `moov/udta` user data (`©xyz` GPS) is SPEC-067's or its own spec. Either way it ships before SPEC-063.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   - Nothing blocking. The handoff's neighbour list was XMP-shaped. Asking "what else does ExifTool read under `moov`" is what found item 1.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   - DEC-025's "not entered" list (`uuid`, `moov`) still carries no measurement of what ExifTool reads there in general. Each round finds one more place. One sweep over the QuickTime atoms ExifTool knows would close the class.
3. **If you did this task again, what would you do differently?**
   - Start from ExifTool's view (`-a -G1` over a file that carries every QuickTime and user-data atom) rather than from the XMP neighbours. Then the comparator's 22 selectors only decide what is visible, not what is searched.
