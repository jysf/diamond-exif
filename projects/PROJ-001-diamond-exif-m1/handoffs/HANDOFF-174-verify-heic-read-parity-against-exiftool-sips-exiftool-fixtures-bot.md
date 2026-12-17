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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 264371               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 45
  branch: chore/spec-062-heic-read-parity
  pr: 108
  completed_at: 2026-12-16         # YYYY-MM-DD
  notes: "Verify cost from the harness agent result (final task notification): 264,371 subagent tokens, 96 tool uses, 2,690,930 ms (45 min, rounded up). Punch list: 1 L (XMP in a top-level uuid box and moov/udta/XMP_ read by ExifTool, uncounted), 3 S. estimated_usd left null."
  synced_at: 2026-12-17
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

- **Branch / PR:** `chore/spec-062-heic-read-parity`, PR #108 (https://github.com/jysf/diamond-exif/pull/108)
- **Completed at:** 2026-12-16
- **All acceptance criteria met?** Every AC holds as written at `925b4f65`, and every gate is green. Two things still block approval. First, a shape where ExifTool reads more and `unread_items() == 0`, which the spec's measurements did not cover (item 1). Second, the wildcard guard the divergences rely on is not red-proofed (items 2 and 3).
- **For `verify`:** ⚠ **PUNCH LIST** (1 L, 3 S), verified at `925b4f65`.

All work was done in clean clones under `/private/tmp/claude-501/spec062-verify/`: `repo/` for probes and mutants, and `gate/` for the gates, each with its own `CARGO_TARGET_DIR`. ExifTool 13.55 was run under `perl -e 'alarm 30; exec @ARGV' --` and never with `-m`. I made no code changes on the branch.

### Punch list

1. **(L) ExifTool reads XMP outside items that we never see, with `unread_items() == 0`.** This is the defect class the handoff ranks first.
   - **Shapes, all `ftyp heic` with a valid `meta`:**
     - a top-level `uuid` box with the XMP UUID `BE7ACFCB-97A9-42E8-9C71-999491E3AFAC`, placed after `meta`, before `meta`, or in a file with no `meta` at all;
     - a top-level `moov/udta/XMP_` box.
   - **ExifTool 13.55:** reads the packet. `XMP-xmp:CreatorTool` is printed, and with `-a -G1` so are `XMP-exif:GPSLatitude -37.4175`, `XMP-exif:GPSLongitude -122.1` and `XMP-tiff:Make`. It warns nothing. `FileType` is HEIC.
   - **`read_with`:** no region, `unread_items() == 0`, and no issue (just `MissingMeta` in the file with no `meta`). An audit would call these files clean.
   - **Why it is missed:**
     - DEC-025 records `uuid` and `moov` as boxes it does not enter (`decisions/DEC-025-…md:85`), and that rule was never measured against ExifTool for XMP.
     - No SPEC-062 shape covers it.
     - `every_divergence_where_exiftool_reads_more_is_counted_in_unread_items` can only see pinned entries.
   - **ExifTool reads nothing from these neighbours:** `moov/uuid` XMP, `moov/udta/meta/XMP_`, a top-level `udta/XMP_`, and a `meta`/`xml ` box. They agree with us.
   - **Fix:**
     1. Add `heic-uuid-xmp` (and a variant with GPS) and `heic-moov-udta-xmp` shapes to `tests/support/oracle_heic.rs` `shapes()`, and record them.
     2. Then jysf chooses between two options:
        - **(a)** Locate these as `HeicRegion::Xmp` by amending DEC-025 and DEC-026, with a regression test in `src/heic`. This is a `src/` change.
        - **(b)** Pin them as a second named uncounted exception beside `heic-tiff-ifd-without-next-pointer`, with a new `questions.yaml` id and a follow-up spec. That needs the `(less, gap) == (28, 3)` assertion at `tests/heic_oracle.rs:1221` widened by name.

     Builder scratch: `/private/tmp/claude-501/spec062-verify/vb2.py`, `vb3.py`. Outputs: `p2.out`, plus `p3` via `probe.sh`.
2. **(S) The wildcard pin is never shown red.**
   - Two mutants each pass the whole `heic_oracle` suite (45 passed, 0 failed):
     - **G:** `compare_heic`'s pin comparison deleted. This is `cmp.unexplained.extend(diff(s, p…))` at `tests/support/oracle.rs:1970`.
     - **F:** `heic_entry_covers` lets `EXIF_ANY` cover a mismatch where both sides have a value. That means dropping `&& m.theirs.is_none()` at `oracle.rs:1935`.
   - The reason is that `oracle_names_the_one_field_perturbed_in_a_heic_record` skips every fixture that has a divergence (`tests/heic_oracle.rs:1318`). No other test perturbs the six `HEIC_PINS` fixtures.
   - With the pin present, my scratch perturbation shows the guard works. Every changed value, on our side or ExifTool's, goes red, naming that selector. With G applied, `ours→None` and most `ours→other value` changes on all six fixtures stay green.
   - So `questions.yaml` `heic-dec026-reads-more`'s "so our values cannot change unseen" holds in the code, but no test protects it.
   - **Fix:** add a test over `oracle::HEIC_PINS`. Check the control first. Then for each Exif selector, perturb (i) our value to another value, (ii) our value to `None`, and (iii) ExifTool's recorded value to another value, and require exactly that selector to be named. This kills F and G.
3. **(S) The partial read for difference 7 is not pinned.**
   - On `heic-exif-zero-extent-between`, setting any of ExifTool's 10 recorded IFD0 values to `-` keeps the replay clean: 10 of 10 perturbations stay green, absorbed by `EXIF_ANY` at `oracle.rs:839`.
   - That is the safe direction. But the corrected DEC-026 difference 7 below rests on exactly that partial read, and only the live record-equality check would notice it changing.
   - **Fix:** assert in `tests/heic_oracle.rs` (beside the warning table, or as a difference-7 test) that this record prints exactly the 10 IFD0 selectors, equal to `heic-exif-basic`'s, and `-` for the other 10. Alternatively, replace the `EXIF_ANY` entry with 10 explicit per-selector entries.
4. **(S) A reads-more shape that DEC-026 does not record.**
   - **Shape:** `iloc` v2, method 1, two `idat` boxes (the first 5 bytes, the second holding the Exif item).
   - **ExifTool:** warns "ExifIFD pointer references previous EXIF directory" and prints none of the 8 ExifIFD selectors.
   - **We:** read all 20, equal to the bare TIFF.
   - The same layout with `iloc` v1 agrees, so this looks like a collision of directory addresses inside ExifTool, not a rule.
   - **Fix:** record it as an observed difference (we read more) in DEC-026 or `questions.yaml`. A pinned fixture is optional.

### Evidence by check

**1. The HEIC-only numeric fallback** (`read_one_any_numeric_type`, `tests/support/oracle.rs:1628`).
- **Sound.** It fires only when the typed reading returns `None`. The retry uses the same entry with another accessor, so a corrupt value still fails both ways: only the TIFF type differs.
- **Comparison still uses the selector's original norm.**
  - FLOAT compares as f64 with the 1e-9 tolerance. ExifTool prints a RATIONAL `-n` with 10 significant digits (measured: `ExposureTime=1/3` prints `0.3333333333`), which agrees.
  - Sint compares as exact text.
- **Kinds it cannot read come back `None`, and the comparison goes red.** That covers an SRATIONAL stored under a FLOAT selector, and a RATIONAL under a Sint one.
- **Mutant J (fallback removed):** `real_encoder_files_agree_on_every_selector`, the replay, the perturb test and live fixtures all go red. The fallback is therefore needed and exercised.
- **Container independence holds.** `container_independence_every_wrapped_fixture_reads_the_same_bare_and_in_heic` compares the strict bare `read_ours` with the fallback `read_ours_heic` on all 12 wrapped fixtures, and they are equal. The fallback never fires on the hand-built TIFFs.
- **Scope: I recommend sharing it (S).**
  - Mutant K moved the fallback into `read_one` for every format: `cargo test --tests` gave 2,190 passed, 0 failed.
  - No JPEG, PNG, WebP or TIFF record or divergence changes.
  - HEIC-only is an asymmetry with no benefit: the same `sips` TIFF in a JPEG would go red on a typed selector that HEIC passes.
  - The fix is to make `read_one` fall back and have `read_ours_heic` call `read_one`. That is about 10 lines in `oracle.rs`, plus a doc line.
- **Wider check:** across my 23 extra `sips` + ExifTool files (including 1/3, 1/7, 0.0003, 123456.789, 0.5 and −2.333), no wrong-type value passed. They agree on all 22 selectors.

**2. The wildcards.**
- `compare_heic` filters entries by `d.fixture == name`, so a wildcard covers only its own fixture.
- `a_divergence_that_stops_being_one_fails` checks the "stranger" case: the same differences under `heic-exif-basic` are unexplained.
- `EXIF_ANY` covers only `ours=Some`, `theirs=None`, and our 20 values are pinned to `heic-exif-basic`'s ExifTool record. `EXIF_UNREAD` covers only the reverse, with ExifTool's values pinned.
- **My perturbation** (scratch test `zz_verifier_wildcard_perturb`, 370 cases over all six `HEIC_PINS` fixtures):
  - every changed value, ours or theirs, and every invented ExifTool value goes red, naming the selector;
  - every one of our values set to `None` goes red;
  - the only greens are ExifTool's 10 values on `zero-extent-between` set to `-` (item 3).
- The guard works, but nothing tests it (item 2).

**3. Reads-less is counted.**
- The test counts 28 reads-less selectors plus 3 for the SPEC-066 gap, and asserts `unread > 0` for each. That includes the `EXIF_UNREAD` wildcard (`heic-exif-extent-twice`, 20 selectors) and the three seed pairs.
- Mutant H (`unread_items()` returns 0) turns it red. Mutant I (always at least 1) turns it red too, through the gap exception.
- **My own probe** (`tests/zz_probe.rs` in scratch) ran fresh ExifTool on all 61 fixtures, 218 seeds, the design's 139 scratch files, and 142 shapes and `sips` files of my own. Every file where ExifTool reads more with `unread_items() == 0` is one of:
  - `heic-ifd0-without-next-pointer` and the design's `nonext.heic`, both T1 (pinned, SPEC-066);
  - the top-level `uuid` and `moov/udta/XMP_` XMP shapes (item 1);
  - a `crx ` brand (CR3) file with a Canon `uuid`/`CMT1`, which ExifTool reads as CR3. That one is a format-dispatch question for SPEC-063, not a HEIC parity gap.
- One more file, `split-dup-piece`, is not a reads-less case. One extent is listed twice, so both tools read the same garbage `Make`: ExifTool prints `...` and we print the raw bytes.

**4. The four "spec was wrong" findings,** re-measured live.

| Finding | Measured | Verdict |
|---|---|---|
| X1 `xmp-past-eof` | CreatorTool read, no warning | builder right |
| Difference 7, `zero-extent-between` | IFD0's 10 selectors read; warnings "Bad ExifIFD directory" and "Bad GPSInfo SubDirectory start" | builder right |
| H1 `exif-camera-prefix` | ExifTool reads it silently; we raise no issue | builder right, but see below |
| Both `dup-infe` shapes | nothing printed; warnings "Item info entries are out of order" and "[minor] Empty XMP" | builder right |

- **Difference 7 is "we read more" on every selector, not a mix.** All 10 differing selectors (8 ExifIFD, 2 GPS) are `ours=Some`, `theirs=None`, and ExifTool's 10 values equal ours.
- **What ExifTool actually does with a length-0 extent** (measured, cut at 100 and 300 bytes): it stops there and reads exactly the extents before it. The result is identical to listing the first extent alone, wherever the empty extent points. A length-0 extent at the end changes nothing on either side.
- This explains seed `item-z4`: its first extent is 10 bytes, so ExifTool reads nothing.
- **H1 was never a spec error.** The spec's table never claimed `MissingExifOffset` for H1; this is a clarification.
- **S1 re-measured:** exactly 8 of the 218 seeds differ on the Exif selectors, the 8 the spec lists.

**5. Parity breadth.**
- **Shipped harness:** `DIAMOND_EXIF_REQUIRE_ORACLE=1` live tests pass (4 of 4, 0 SKIP): fixtures, seeds, and container independence.
- **My independent run:** fixture Exif differences are exactly the pinned set, and region differences are exactly the pinned ICC and XMP set.
- **My `sips` + ExifTool files**, II and MM:
  - sizes 1×1, 16×16, 1100×64, 1200×900, 513², 2048² (tiled) and 4000×30, each with all 20 selectors and CreatorTool;
  - GPS-only, ExifIFD-only, 300-byte and Unicode strings, odd rationals, a twice-rewritten file, Exif deleted and re-added, XMP GPS, ICC deleted, and a thumbnail.
  - All 23 agree on all 22 selectors.
- **My hand-built item-table shapes (79 + 14 + 10 files; the other 16 are the outside-item shapes of item 1 and their neighbours) all agree except item 4:**
  - `iloc` v0, v1 and v2, with offset and length sizes 4/8 in every pair, base 4 and 8, offset size 0 with a base, length size 0, and index sizes 4 and 8;
  - `idat` (v1 and v2, with a base, `idat` before `iinf`, two `idat`);
  - split pieces (three, reversed, v2 with an index);
  - 32-bit IDs (`infe` v3, `iinf` v1);
  - `iinf` counts low, 0 and high; a hidden Exif item; Exif header variants;
  - brands `mif1`, `heix`, `avif`, `msf1`, `hevc` and `jpeg`; `largesize` `mdat`; `meta` v1;
  - `dref` self-contained; `hdlr` `null`, and no `hdlr`; two `iinf`, two `iloc`; item ID 0; `meta` not a full box; `meta` inside `meta`; `iinf` inside `iprp`.

**6. Red-proofs.**
- **Replay-and-perturb:** `oracle_names_the_one_field_perturbed_in_a_heic_record` passes. It checks the control first, names exactly the perturbed selector for the Exif selectors (all 7 norms), CreatorTool and the ICC signature, and covers both directions for the regions.
- **The builder's two mutants, re-formed:**
  - D (region diff off): 6 tests red, including the perturb test.
  - E (`IFD0:Make` loosened): the perturb test red.
- **Mine:**
  - A (first block wins on all 20): 5 red, including `several_exif_model_is_per_selector_by_item_id_and_pinned`.
  - L (last block wins on all 20): 4 red.
  - C (region diff ignores ICC): 5 red.
  - N (stale check off): `a_divergence_that_stops_being_one_fails` red. That test does fail when a pinned divergence disappears.
  - B (empty regions count): **equivalent**. The library never emits an empty region, and `empty_regions_never_count_as_present` asserts `regions().is_empty()`, so the filter in `read_heic_regions` cannot be reached.
  - F and G **survive** (item 2).
- **The skip is loud:** `live_heic_skip_is_loud_and_required_mode_fails` re-runs the test binary with an empty PATH. It requires the `SKIP` line plus a pass, and in required mode a failure with the message. It passed.

**7. Independence and hygiene.**
- `oracle_heic.rs` uses only `crate::oracle_png` and `crate::oracle_tiff`; there is no `exif_core`, `heic_shapes`, `heic_item_shapes` or fuzz import.
- The 8 committed `.heic` files are byte-equal to the `heic-file-*` fixture bytes. Six are new on this branch.
- `git diff --stat origin/main...HEAD -- fuzz/seeds tests/oracle-fixtures/exiftool-heic-items src fuzz Cargo.toml Cargo.lock` is empty.
- No record outside `heic-` changed. There were 0 `heic-*` records on `origin/main` and there are 280 on the branch.
- `just oracle-record` was run twice in a clean clone (279 HEIC records plus warnings); `git status` was clean after each run.
- No `#[allow]` was added.
- The `heic-` filters in `budget_oracle.rs`, `jpeg_oracle.rs` and `inventory_oracle.rs` hide nothing: there were no `heic-*` records before.
- The branch also flips DEC-025's and DEC-026's SPEC-064 amendment statuses from proposed to accepted (PR #107 merged). That is in scope.

**8. Gates** (clean clone at `925b4f65`).
- Green: `just lint`, `cargo fmt --check`, stable `clippy --all-targets -D warnings`, `just forbid-unsafe`, `just validate` (63 and 290 artifacts) and `just cost-audit`.
- `just lint-fuzz` is clean, and the tree was clean after it.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 2,166 passed, 0 failed, 31 ignored across 58 binaries, 0 `SKIP`.
- `gh pr checks 108`: every check passes. The PR is OPEN and MERGEABLE at `925b4f65`.

### DEC-026 wording proposals (the architect edits the DEC)

- **Difference 1** (line 132). Replace it with:

  > A duplicate `infe` ID with an `Exif` entry and a `mime` `application/rdf+xml` entry is read as both: an Exif block and an XMP region. ExifTool treats the item as XMP only. When its bytes are Exif it reads nothing from it, and warns "Item info entries are out of order" and "[minor] Empty XMP". We read every Exif selector, and locate an XMP region ExifTool cannot parse. Measured at SPEC-062: `heic-dup-infe-exif-then-mime`, `-mime-then-exif`, seeds `item-s10-*`.

- **Difference 7** (line 138). Replace it with:

  > An extent of length 0 is skipped and the extents after it are read. ExifTool stops at the first extent of length 0 and reads only the bytes of the extents before it, wherever the empty extent points. With the empty extent first, it reads nothing. Between two extents, the TIFF is cut at that point: ExifTool reads the tags whose data lies in the bytes before it, and warns "Bad ExifIFD directory" or "Bad GPSInfo SubDirectory start" for pointers past the cut. Every value ExifTool reads there equals ours, so we read a superset. A length-0 extent last changes nothing on either side. Measured at SPEC-062 and its verify: `heic-exif-zero-extent-between` prints the 10 IFD0 selectors; seed `item-z4` (first extent 10 bytes) and `heic-exif-zero-extent-first` print nothing.

- **Clarification 6, the difference 7 bullet** (line 179). Change "or when a length-0 extent sits between two end-to-end extents (Z4)" to:

  > and, when a length-0 extent sits between two extents, reads only the extents before it: nothing in Z4, whose first extent is 10 bytes, and IFD0 in SPEC-062's `heic-exif-zero-extent-between`.

- **Optional, for item 4.** Add an unnumbered note:

  > Observed, not a rule: with `iloc` v2, method 1 and two `idat` boxes, ExifTool 13.55 warned "ExifIFD pointer references previous EXIF directory" and dropped the ExifIFD, which we read.

- **If jysf chooses 1(a)**, DEC-025 line 85 and DEC-026 "Which items are read" gain the XMP `uuid` and `moov/udta/XMP_` sources. **If 1(b)**, DEC-026's opening "Every item those three leave unread counts in `unread_items()`" needs a named exception.

### Nits

- `questions.yaml` `heic-dec026-reads-more`: "so our values cannot change unseen" is true only while the pin stands. Add "(red-proofed by …)" once item 2 lands.
- The handback's finding 4 ("H1 gives no `MissingExifOffset`") corrects nothing in the spec. It restates DEC-026 rule 4.
- `read_heic_regions`'s `!data.is_empty()` cannot be reached (mutant B). Either keep it with a comment saying the library guarantees non-empty regions, or drop it.

### Cost self-report

- **Tokens (total):** null. The orchestrator records it from the harness agent result; I do not estimate it.
- **Estimated USD:** null
- **Duration (minutes):** null (not estimated)
- **Source of the number:** harness report (orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none. Item 1 needs jysf's choice and then a DEC-025/026 amendment.
- **Deviations from spec:** none in the build. The spec's measured table did not include XMP outside items.
- **Follow-up work identified:**
  - If 1(b) is chosen, a spec to locate top-level `uuid` and `moov/udta/XMP_` XMP.
  - SPEC-063 must not route a `crx ` (CR3) `ftyp` file to the HEIC reader as if it were clean: ExifTool reads all 20 selectors from its Canon `uuid`/`CMT*` boxes, and we read none, with `unread_items() == 0`.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   - Nothing blocking. The handoff's "Exif in `idat`, `iloc` v0/v1/v2" pointed the search at item tables. The gap was outside them, in boxes DEC-025 chose not to enter.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   - DEC-025's "`uuid` and `moov` not entered" should have carried an ExifTool measurement, as every other DEC-025 rule does. It was a structural choice that was never checked against parity.
3. **If you did this task again, what would you do differently?**
   - Write the generic probe first: our 22 selectors and `unread_items()` beside a live ExifTool sidecar, over any directory. Every corpus then became a one-line run.
