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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model)
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # not estimated: the orchestrator records it from the harness
  estimated_usd: null
  duration_minutes: null
  branch: chore/spec-062-heic-read-parity
  pr: 108
  completed_at: 2026-12-17
  notes: "tokens_total and duration_minutes are null on purpose: the build agent does not estimate them, and the orchestrator records both from the harness agent result."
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
  - HANDOFF-174's `## Handback

### Execution notes

- **Branch / PR:** chore/spec-062-heic-read-parity, PR #108 (not merged, no auto-merge)
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** yes, with one finding that corrects the verifier's description of the idat shape (item 4 below)

**Commits (red, then green):**

| | SHA | What |
|---|---|---|
| Red | 8287cc4f | shapes `uuid-xmp`, `moov-udta-xmp`, `exif-iloc-v2-idat-two-boxes`, `exif-iloc-v1-idat-two-boxes`; the new and widened tests; no records, entries or fallback yet |
| Green | c3dccb6d | the four records and `heic-warnings.txt`, three entries, `HEIC_PINS` +1, two questions, `read_one` shared |
| Docs | the commit that carries this handback | handoff, spec cycle, timeline |

**Red failures at 8287cc4f (`cargo test --test heic_oracle`, 11 failed, 37 passed):**
- `read_one_reads_a_numeric_tag_of_another_type_for_every_format`: `left: None, right: Some("0.125")`.
- `every_divergence_where_exiftool_reads_more_is_counted_in_unread_items`: `assertion left == right failed: reads-less selectors, uncounted  left: (28, 3) right: (28, 5)`.
- `every_known_divergence_has_a_question_entry`: `missing divergence heic-xmp-outside-items on heic-uuid-xmp`.
- `warning_table_pins_our_issue_kinds_beside_exiftools_warnings`: `heic-warnings.txt must hold the table's fixtures` (28 sections, 30 rows).
- `the_heic_record_set_is_exactly_the_fixtures_and_the_seeds`, `replay_heic_records_are_clean_on_an_unmodified_reading`, `replay_heic_headers_record_command_version_and_stderr`, `live_heic_parity_on_fixtures`, `oracle_names_the_one_field_perturbed_in_a_heic_record`, `xmp_outside_the_items_is_read_by_exiftool_and_not_located_by_us`, `iloc_v2_two_idat_boxes_reads_more_and_its_v1_control_agrees`: no record for the four new shapes (`cannot read .../heic-uuid-xmp.txt (...; run just oracle-record)`).
- Pass at the red commit and shown red by mutants, below: `oracle_names_the_one_selector_perturbed_in_every_pinned_heic_fixture`, `difference_7_partial_read_is_exactly_the_ten_ifd0_selectors`.

**Per item:**

1. **XMP outside items.**
   - Shapes in `tests/support/oracle_heic.rs` (`Cfg.after_meta`, a `uuid` box with the XMP UUID, and `moov/udta/XMP_`, each after `meta`, each holding `oracle_png::xmp_packet()`).
   - Measured live: ExifTool 13.55 prints `XMP-xmp:CreatorTool = DiamondTool` and nothing else on both (`heic-uuid-xmp`, `heic-moov-udta-xmp`); we locate no region and `unread_items()` is 0.
   - Pinned with an exact-selector entry on each under the new question `heic-xmp-outside-items`.
   - Widened the reads-less test (`tests/heic_oracle.rs`): `UNCOUNTED` is a table `(fixture, question id, removing spec)` with `heic-ifd0-without-next-pointer` / SPEC-066, `heic-uuid-xmp` / SPEC-067, `heic-moov-udta-xmp` / SPEC-067. The assertion is `(less, gap) == (28, 5)` and the set of uncounted fixtures seen must equal the table, so anything else uncounted fails.
   - No `src/` change.
2. **The wildcard pin is shown red.** New test `oracle_names_the_one_selector_perturbed_in_every_pinned_heic_fixture`, over every `HEIC_PINS` fixture (now 7), control first (clean and the divergence exercised). Per fixture and selector: our value perturbed, our value `None`, ExifTool's value perturbed; each must name exactly that selector (duplicates from the two diffs collapsed). Cases by derivation from the records (6 wildcard fixtures read all 20 of ours; `heic-exif-extent-twice` reads none of ours): 120 with our value changed, 120 with our value gone, 42 with ExifTool's value changed (10 + 12 + 20); the test asserts at least 80, equal, and at least 20. Both mutants fail it:
   - Mutant F (`heic_entry_covers`: `EXIF_ANY` also covers a mismatch where ExifTool has a value, `&& m.theirs.is_none()` removed): only this test fails, `heic-exif-zero-extent-between IFD0:ImageWidth (ExifTool's value changed): ... left: [] right: ["IFD0:ImageWidth"]`.
   - Mutant G (the pin `diff` in `compare_heic` deleted): only this test fails, `heic-dup-infe-exif-then-mime IFD0:ImageWidth (our value changed): ... left: [] right: ["IFD0:ImageWidth"]`.
3. **Difference 7's partial read.** Chose the assertion, not twenty explicit entries. New test `difference_7_partial_read_is_exactly_the_ten_ifd0_selectors`: `heic-exif-zero-extent-between` prints exactly the ten `IFD0:` selectors and no other, each equal to `heic-exif-basic`'s, and we read all 20. Red by blanking `IFD0:Make` in a scratch copy of the record (restored): the test fails with `the selectors ExifTool printed left: [0, 1, 3, 4, 5, 6, 7, 8, 9] right: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]` and `live_heic_parity_on_fixtures` fails; every replay test stays green, which is the gap the test closes.
4. **The idat shape.** `exif-iloc-v2-idat-two-boxes` and the control `exif-iloc-v1-idat-two-boxes` (`Cfg.idat_decoy`: a decoy first `idat`, the items in the second). Measured: v2 prints the ten IFD0 selectors and the two GPS ones (12), no ExifIFD selector, and warns `ExifIFD pointer references previous EXIF directory`; v1 prints all 20, silent; we read all 20 on both. Pinned: `EXIF_ANY` entry under `heic-exiftool-idat-address-collision`, `HEIC_PINS` +1 (so the perturb test covers it), a warning-table row for each shape, new question, and test `iloc_v2_two_idat_boxes_reads_more_and_its_v1_control_agrees` (the record prints exactly the twelve).
   - **Finding that corrects the verifier's description:** `iloc` v2 + method 1 + two `idat` boxes is not enough. With a 5-byte first `idat` and `tiff_full(1)` ExifTool agrees on all 20. The warning depends on the layout: a sweep of the first idat's length (5 to 39 bytes, v2) warned only at 17, and a sweep of the ExifIFD pointer at a 5-byte decoy warned only at 218 (and 8, which is IFD0 itself, and 376); 17 + 213 = 230, the ExifIFD's TIFF offset. The verifier's file had the ExifIFD at 218. The shape uses a 17-byte decoy for that reason (comment in `shapes()`). The v1 control at the same 17 bytes agrees. I did not measure v1 across other lengths.
5. **Shared fallback.** `read_one` (`tests/support/oracle.rs`) now tries the selector's own type, then FLOAT as RATIONAL and signed as unsigned (`read_one_typed` is the old body); `read_one_any_numeric_type` is deleted and `read_ours_heic` passes `read_one`, so there is no HEIC-only reader. Test `read_one_reads_a_numeric_tag_of_another_type_for_every_format` (a RATIONAL ExposureTime and FocalLength, SHORT ExposureProgram, LONG ExifImageWidth read through `read_one`; and `read_ours_heic` equals `read_one` for each selector on the real `sips-full-ii` file). No non-HEIC record or expectation changed: every test crate that includes `support/oracle.rs` (`audit_png_webp_oracle`, `budget_oracle`, `heic_oracle`, `jpeg_oracle`, `metadata_oracle`, `mutation_oracle`, `png_mutation_oracle`, `png_oracle`, `strip_png_live`, `strip_webp_live`, `webp_mutation_oracle`, `webp_oracle`) passes unchanged with `DIAMOND_EXIF_REQUIRE_ORACLE=1`.

**Mutants** (each formed in scratch with perl, confirmed to take, reverted; `git status` clean after):

| Mutant | Edit | Fails |
|---|---|---|
| F | `exif:*` covers a mismatch where both sides have a value (`oracle.rs` `heic_entry_covers`) | `oracle_names_the_one_selector_perturbed_in_every_pinned_heic_fixture` (the only one) |
| G | the pin diff of `compare_heic` deleted | `oracle_names_the_one_selector_perturbed_in_every_pinned_heic_fixture` (the only one) |
| fallback removed | `read_one`'s `Norm::Float` and `Norm::Sint` arms return `None` | `read_one_reads_a_numeric_tag_of_another_type_for_every_format`, `real_encoder_files_agree_on_every_selector`, `replay_heic_records_are_clean_on_an_unmodified_reading`, `oracle_names_the_one_field_perturbed_in_a_heic_record`, `live_heic_parity_on_fixtures` |
| record blanked | `IFD0:Make` set to `-` in `heic-exif-zero-extent-between.txt` | `difference_7_partial_read_is_exactly_the_ten_ifd0_selectors`, `live_heic_parity_on_fixtures` |

**Counts, before (d6c1ce7f) to after:**

| | Before | After |
|---|---|---|
| HEIC fixtures | 61 (12 wrapped, 41 shapes, 8 files) | 65 (45 shapes) |
| Seeds | 218 | 218 |
| `heic-*` records | 280 | 284 (65 + 218 + `heic-warnings.txt`) |
| HEIC `KNOWN_DIVERGENCES` entries | 30 | 33 (all entries 68 to 71) |
| HEIC question ids | 5 | 7 (`questions.yaml` entries 111 to 113) |
| Warning-table rows | 28 | 30 |
| `HEIC_PINS` | 6 | 7 |
| reads-less selectors, uncounted | 28, 3 | 28, 5 |
| `heic_oracle` tests | 43 passed, 1 ignored | 48 passed, 1 ignored |

**Diffs:**
- `git diff --stat 925b4f65 -- tests/oracle-fixtures`: 5 files, 20 insertions, 1 deletion: the four new records (4 lines each) and `heic-warnings.txt` (`# source: fixtures 28` to `30`, two new sections). No existing record changed.
- `git diff --stat origin/main -- src fuzz`: empty. `fuzz/Cargo.lock` and `fuzz/seeds` unchanged. No `#[allow]` added.
- `just oracle-record` run a second time after the green commit: `git status` clean.

**Gates (after the last code edit, foreground):**
- `just lint` (fmt, `rustfmt` of `fuzz/shared`, clippy `--all-targets -D warnings`): pass. `cargo fmt --check`: pass. `just lint-fuzz` (clippy 0.1.100 stable, `--locked`): pass, `git status` clean after. `cargo +stable clippy --all-targets -- -D warnings`: pass.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, 2,171 passed, 0 failed, 31 ignored (the pre-existing `#[ignore]`s), 0 `SKIP` lines.
- `just forbid-unsafe`, `just lint-no-allow`: pass.
- `just validate` (64 artifacts valid, 292 parse), `just cost-audit`: pass.
- All of the above were run once after the last code edit and again after the last documentation edit, with the same results.

**Proposed wording for DEC-026's amendment of 2026-12-17 (not edited):** replace the first bullet with: "**Not numbered, we read more:** an Exif item in the second of two `idat` boxes (`iloc` version 2, construction method 1) can make ExifTool warn 'ExifIFD pointer references previous EXIF directory' and print none of the ExifIFD selectors, while we read all 20. It depends on the layout, not on the version and the box count alone: with the first `idat` 17 bytes long and an ExifIFD at TIFF offset 230 it warns; with 5 bytes it does not, and the warning returns when the ExifIFD pointer is 218. The same layout with `iloc` version 1 agrees. It looks like an address collision inside ExifTool. Pinned in SPEC-062 (`heic-exiftool-idat-address-collision`)." Add that SPEC-062 pins the two XMP shapes (`heic-uuid-xmp`, `heic-moov-udta-xmp`) under `heic-xmp-outside-items` as named uncounted exceptions, removed by SPEC-067.

### Cost self-report

- **Tokens (total):** null: not estimated; the orchestrator records it from the harness
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** harness report (orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The idat shape needs a 17-byte first `idat` (see item 4); "v2, method 1, two idat boxes" alone reads clean on `tiff_full(1)`.
  - Difference 7 is pinned with an assertion rather than explicit entries (the handoff allowed either).
  - The perturb test skips the "ExifTool prints nothing" side (it cannot be perturbed) and does not blank ExifTool's value: that is difference 7's gap, pinned by its own test.
- **Follow-up work identified:** SPEC-067 removes the two `heic-xmp-outside-items` entries and the two `UNCOUNTED` rows; SPEC-066 removes the third. If the DEC-026 wording is accepted, the DEC amendment should note the layout dependence.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — That the verifier's idat shape depends on the layout: the first build of it agreed on all 20 and had to be swept to find the trigger.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Whether the perturb test should also blank ExifTool's value for a wildcard fixture; it cannot (the wildcard absorbs it), which is why item 3 exists.

3. **If you did this task again, what would you do differently?**
   — Measure the verifier's shape against my own TIFF before writing the fixture and the tests around it.
