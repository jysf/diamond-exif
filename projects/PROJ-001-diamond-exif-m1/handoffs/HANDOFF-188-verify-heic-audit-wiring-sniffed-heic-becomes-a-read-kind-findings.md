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
  id: HANDOFF-188
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-063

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
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: chore/spec-063-heic-audit-wiring
  pr: 111
  completed_at: 2026-12-18         # YYYY-MM-DD
  notes: "Verified at 538e71ee. tokens_total and duration are null: the verifier subagent has no usage counter; the orchestrator records them from the harness report."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-188: HEIC audit wiring, sniffed HEIC becomes a read kind with findings (SPEC-063) (verify, round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-063 to an independent `claude-opus-5-5` (verifier) for **verify round 1**. You did not design or build it. Check every claim against git and disk yourself. You make no code changes, and you return exactly one verdict.

- **PR #111**, branch `chore/spec-063-heic-audit-wiring`, from `origin/main` `9ca3534c`. Design `e1cdd35b`. Part A red `d9e4e563`, green `c1e5fbbd`. Part B red `2d36650d`, green `5f6ce9db` + `2448ebc7`, fmt `0c69f0aa`, seed pins `845e3955`, handback `49efb2f7`. The cost record is on top.
- Read first: `AGENTS.md`; the spec (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-063-*findings.md`: "Decided at design", the binding "Measured at design" table, AC1–AC11, Failing Tests); the DEC-020 amendment "Amendment (2026-12-17, SPEC-063 ...): HEIC" in `decisions/DEC-020-*.md`; the build handoff HANDOFF-187 and its handback; and the model it copies, `audit_webp` in `src/audit/mod.rs` and `tests/audit_png_webp_oracle.rs`.

## The builder's deviations (rule on each)

1. **AC8 says a HEIC with only an unread box is `issues`; the build reports `unreadable` (exit 3).** The builder argues a counted box is a failed block (AC6, DEC-020 clause 5), and the CLI maps failed blocks to `unreadable` for PNG and WebP carriers too. Check how the CLI status is derived and what a WebP with only a carrier gets. If the build is consistent with the precedent, the spec's AC8 wording is the error (a wording fix I make at ship); otherwise it is a code punch item.
2. **AC1–AC7 tests live in `tests/audit_heic.rs`, not `src/audit`.** Judge whether that is acceptable (fixtures are under `tests/support`). Confirm every test the spec's Failing Tests list names exists somewhere and asserts what its name says, in particular `an_unknown_box_type_is_other_segment` and `a_heic_preview_keeps_everything_and_is_not_strippable`; report any that is missing.
3. **A box inside a `uuid` payload (Canon `CMT1`/`CMT2`/`CMT4`) takes the enclosing `uuid` box index as `Origin.segment`**, and the builder reworded DEC-020 amendment clause 6 for this and for length-0 regions. Check the code and the new wording agree, and that the wording does not change a decision.
4. **`mvhd`/`tkhd`/`mdhd` map to `Timestamps` unconditionally.** The spec's table says "with non-zero times". Find out whether an undated (zero-time) `mvhd`/`tkhd`/`mdhd` ever reaches the audit as an `UnreadMetadataBox` (see `src/heic/walk.rs` and SPEC-067/DEC-026). If the reader only counts dated ones, the unconditional row is correct and the DEC wording "a dated" is accurate; if an undated one is counted, it is mislabelled as `Timestamps` and that is a punch item. Show the evidence (a fixture or a constructed input).
5. **`tests/support/inventory_corpus.rs` skips `heic-` audit seeds** so the pinned inventory and budget records did not move. Judge whether that skip hides anything the inventory oracle should cover (the spec's Non-Goals exclude HEIC tag-level inventory parity), and whether the skip is narrow (prefix only) and documented.
6. **Existing tests changed** (`tests/audit_png_webp.rs`, `tests/strip.rs`, `tests/cli.rs`, `src/audit/mod.rs` unit test, `src/report/render_tests.rs`, `tests/audit_model.rs`, `tests/policy_preview.rs`, `tests/fuzz_layout.rs`, the mutant text in `tests/mutation_oracle.rs`). For each, confirm the change only follows from HEIC becoming a read kind (or the seed count or the new `value: None` field), and that no assertion was weakened.

## What to check

1. **AC1–AC7 against the code.** Read `audit_heic` and the `Builder` changes. In particular:
   - an unsplit block's item values are slices of `data` (pointer range check), a joined block's are all `None`, and the joined and unsplit fixtures give the same tag/category sets;
   - `failed_blocks` equals `unread_items() + unread_boxes() + halt + unparsed blocks` exactly, with no double count (a counted box must not be counted both as a carrier failure and again elsewhere);
   - `HEIC_BOX_CATEGORIES` equals the "Measured at design" table row for row, the default is `OtherSegment`, and `heic-moov-udta-strings` gives its 12 findings with the measured categories;
   - `strip()` refuses HEIC for every policy and the other kinds' strip and preview behaviour is unchanged.
2. **AC9, the oracle test.** Read `tests/audit_heic_oracle.rs`:
   - Every reads-more pin (ExifTool prints GPS/XMP/ICC, the audit has no such finding) is a fixture the audit reports **not clean**. Re-derive the list yourself from the records and the audit rather than trusting the file; an extra or missing pin must fail the test.
   - The builder added a second list, `LOCATES_MORE` (19 inputs where the audit has a finding and ExifTool prints none). Check every entry: is the audit's finding a true location of metadata ExifTool does not print (raw `©xyz` outside a selector, unparsed XMP, unvalidated ICC, Exif shapes we read and ExifTool does not), or a false positive that the list hides? Is this list allowed by AC9 as written ("iff ... except a pinned list where ExifTool reads more")? Rule whether it needs a spec/DEC wording change (S) or is a code problem.
   - The perturbed-record test makes the replay fail naming the fixture. Also weaken one other assertion in a scratch copy (drop one pin, or one `LOCATES_MORE` entry) and show the test goes red; revert.
   - Run the live variant with ExifTool 13.55 and with ExifTool off `PATH` (it must skip loudly, and fail under `DIAMOND_EXIF_REQUIRE_ORACLE=1`).
3. **Spot-check one finding against ExifTool yourself.** For two fixtures of your choice (one counted-box fixture and one joined-Exif fixture), run `exif-audit --json` and `exiftool -a -G1 -s` and compare categories by hand.
4. **AC8 renderers and CLI.** Run `exif-audit` on a HEIC with GPS, on `heic-exif-basic`, on a counted-box-only HEIC and on a GIF; check exit codes and text/JSON/CSV output; README lines say HEIC is read and no longer `unsupported`.
5. **AC10 fuzz.** The `audit` and `audit_render` fuzz models read HEIC independently of the library's code paths (not a call back into the code under test for the oracle side). Seed counts: `fuzz/seeds/audit` 465 (225 `heic-`), `fuzz/seeds/audit_render` 32. Run `just fuzz-smoke audit` and `just fuzz-smoke audit_render` (60 s each).
6. **Gates at the tip:** `just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just mutation-oracle`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`; if `just test` stops at a failing binary, report which one), `just oracle-record` idempotent (`git status` clean after), `just validate`, `just cost-audit`, `gh pr checks 111`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, every call under `alarm 30`.
- Scratch under `/private/tmp/claude-501/spec063-verify1/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Evidence per check and a ruling on each deviation in this file's `## Handback

### Execution notes

- **Branch / PR:** `chore/spec-063-heic-audit-wiring` / PR #111, verified at `538e71ee` in a clean clone (`/private/tmp/claude-501/spec063-verify1/repo`, own `CARGO_TARGET_DIR`), RUSTUP_TOOLCHAIN=1.90.0, ExifTool 13.55.
- **Completed at:** 2026-12-18
- **All acceptance criteria met?** In substance, yes. AC1 to AC7, AC10 and AC11 hold. AC8 holds once its wording is fixed (deviation 1). AC9 holds once the second pinned list is in its wording (check 2). One test-model item (P1) and one test-text item (P2) need a fix.
- **For `verify`:** ⚠ **PUNCH LIST**. Three items, all size S.

#### Punch list

- **P1 (S), `fuzz/shared/render_invariants.rs:362-382`.** The `audit_render` model's HEIC branch takes the expected region items and their payloads from `exif_core::audit::audit(data).items()` (line 378). That is the code under test, so the oracle side of the model calls back into it. A wrong carrier payload (an off-by-one start, the header included) or a missing or extra region item would be accepted by this model. The PNG and WebP branches use `rederive(data).items` instead. **Fix:** derive the HEIC region entries from the model. Walk `rederive(data).items` and push `None` for an `Xmp` or `Icc` region. For a `Carrier`, push the box payload prefix (at most 65 bytes) the way `derive_heic` in `fuzz/shared/audit_invariants.rs` already works out its length: `heic.boxes()[segment].payload()` when the box offset matches, else the payload read from the box header. Add a plant test (for example, a carrier value shifted by one byte is named) beside `heic_model_goes_red_when_the_audit_is_planted` in `tests/fuzz_layout.rs`.
- **P2 (S), `tests/audit_heic_oracle.rs` pin reasons.**
  - (a) Line 238 cites `question heic-quicktime-boxes-counted-not-read`, which does not exist in `guidance/questions.yaml` (the ids there are `heic-icc-profile-not-validated`, `heic-xmp-content-not-parsed`, `heic-dec026-reads-more`, `heic-dec026-reads-less-counted`, `heic-quicktime-gps-outside-items`, `heic-quicktime-exif-outside-items`, ...). Cite `heic-quicktime-exif-outside-items`, the Canon `uuid` question.
  - (b) The `heic-file-sips-exif-xmp` reason (line 314ff) says the XMP is "located, not valid". Live ExifTool prints `XMP-dc:Creator` and `XMP-x:XMPToolkit` from it. The packet is valid and simply has no `CreatorTool`: a selector gap. Say so.
  - (c) The `heic-moov-trak-udta-rmkn` reason (line 349ff) says "no Composite GPS". ExifTool prints `Composite:GPSPosition`, just not the `Composite:GPSLatitude`/`GPSLongitude` selectors. Say "no Composite:GPSLatitude/GPSLongitude".
- **P3 (S, architect wording at ship, no code).**
  - SPEC-063 AC8 (spec line 162): "a HEIC with only an unread box is `issues`" should read `unreadable` (exit 3).
  - AC9 (line 163): add the second list. The audit has a finding where ExifTool prints no selector (`LOCATES_MORE`). Each entry is pinned with a reason, and an extra or missing entry fails.
  - DEC-020 amendment clause 6 (DEC line 147): "the item's `meta` (an XMP item)" omits Exif items. The code (`HeicSource::Item` → `Meta::box_index`) and the test `every_heic_exif_block_is_inventoried_without_merge` give an Exif item the `meta` box too. Write "(an Exif or XMP item)".

#### Rulings on the builder's deviations

1. **AC8, unread-box-only is `unreadable`: the build is right and the spec wording is the error (P3).** `report::status_of` (`src/report/mod.rs:139-153`) gives `Unreadable` whenever `failed_blocks > 0`, and a counted box is a failed block (AC6, clause 4). Precedent, run here: a WebP whose only chunk is an `iXML` carrier gives `unreadable`, `failed_blocks=1`, exit 3. `heic-moov-mak` gives `unreadable`, `failed_blocks=1`, `camera_model`, exit 3.
2. **AC1–AC7 tests in `tests/audit_heic.rs`: acceptable.** The fixture builders live under `tests/support`, and every call there is the public API. Every test the spec's Failing Tests names exists and asserts what its name says:
   - `audit_of_a_heic_is_the_heic_kind`, `an_unreadable_heic_is_never_clean`, `every_heic_exif_block_is_inventoried_without_merge`, `a_joined_exif_block_has_its_tags_and_no_values`, `an_unsplit_block_borrows_the_input`, `heic_xmp_and_icc_are_regions`, `a_counted_box_is_a_carrier_under_its_box_type_category`, `the_user_data_strings_give_twelve_findings`, `anything_unread_makes_a_heic_not_clean`, `a_clean_heic_is_clean` and `a_heic_preview_keeps_everything_and_is_not_strippable` are in `tests/audit_heic.rs`.
   - `heic_box_categories_row_by_row` and `an_unknown_box_type_is_other_segment` are in `src/audit/category.rs`. The second covers `meta`/`ilst`/`keys`/`uuid`/`MVTG`, case changes and neighbours.
   - `strip_refuses_heic_for_every_policy` is in `src/write/mod.rs`. It covers the presets, none, all and every single category, for both `strip` and `sanitize`.
   - The renderer coverage is `a_heic_report_in_all_three_formats` in `tests/report_render.rs`, and the CLI coverage is `a_heic_is_audited_and_read_only_and_gif_is_still_unsupported` in `tests/cli.rs`.
   - The four `tests/audit_heic_oracle.rs` tests and the `tests/fuzz_layout.rs` pins are present.
   - The other formats' preview tests are unchanged: `src/audit/preview.rs` is untouched.
3. **`uuid`-enclosed origin and the clause 6 rewording: code and wording agree, and no decision changes.**
   - The `CMT1` TIFF block takes the enclosing walked `uuid` through `box_index`'s ancestor walk.
   - For `CMT2`/`CMT4`, the walker (`canon_children`, `src/heic/walk.rs`) counts the `uuid` itself: `Outside::Unread` carries the `uuid`'s own offset, so the carrier's segment is the `uuid` by exact match and its value is the `uuid` payload. A `uuid` with others and no `CMT1` counts twice, which gives two identical carrier items (`heic-canon-cmt2-only`: 2 items, `failed_blocks=2`). That mirrors the reader's count.
   - "A length-0 counted box keeps its finding" restates AC5 ("each `UnreadMetadataBox` is one Carrier item and one finding"). The fuzz model asserts the same.
   - The only wording defect is "(an XMP item)" (P3).
4. **`mvhd`/`tkhd`/`mdhd` unconditionally `Timestamps`: correct.** `walk.rs` `has_time` (line 57) counts these boxes only when a creation or modification time is non-zero, or when the header is too short or of an unknown version ("may hold one"). Constructed inputs (`/private/tmp/claude-501/spec063-verify1/mk/`):
   - All three boxes zero-dated: no carrier, no finding (status `issues`, `failed_blocks=0`). ExifTool prints `0000:00:00` dates.
   - All three dated: 3 `timestamps` carriers, `failed_blocks=3`. ExifTool prints `CreateDate`/`ModifyDate`/`Track*`/`Media*` dates.
   - A 6-byte `mvhd`: counted as `timestamps` by the SPEC-067 conservative rule, and ExifTool prints nothing. "A dated" in the DEC is accurate for every well-formed header. The truncated case is SPEC-067's "may hold one", and `Timestamps` is the only category it could hold. Not a punch item.
5. **`inventory_corpus.rs` skips `heic-`: narrow, documented, hides nothing in scope.**
   - The skip is prefix only, `dir == "audit"` only, beside the existing `png-`/`webp-` prefixes, with a SPEC-063 comment.
   - No `heic` seed existed in `fuzz/seeds/audit` at `9ca3534c`, so nothing previously covered is dropped.
   - HEIC tag-level inventory parity is a Non-Goal.
6. **Changed existing tests: each follows only from HEIC becoming a read kind, the seed count or the new field. No assertion is weakened.**
   - `audit_png_webp.rs`: `Unsupported(Heic)` becomes `Heic`, and GIF is still asserted unsupported.
   - `strip.rs`: the refusal kind is now `ContainerKind::Heic`, still refused for every policy.
   - `src/audit/mod.rs`: the `Sniffed::Heic` row was removed from the unsupported-kinds table, and `tests/audit_heic.rs` asserts the kind instead.
   - `render_tests.rs`: `ContainerKind::Heic` was added to the pinned names (`heic`).
   - `audit_model.rs`, `policy_preview.rs` and `fuzz_layout.rs` count pins: `+225`.
   - `fuzz_layout.rs` "no HEIC in the audit corpus" becomes "every HEIC seed is copied byte for byte". It also gains new HEIC prefix/flip and plant tests, and `AUDIT_RENDER_SEEDS` goes from 29 to 32.
   - `mutation_oracle.rs`: the mutant text gains `value: None`, and the mutant is still named.
   - `cli.rs`: the old HEIC-unsupported test was split. Its PNG size-cap half is unchanged, and the HEIC half now asserts the stronger behaviour.

#### Evidence per check

1. **AC1–AC7 against the code (`audit_heic`, `src/audit/mod.rs`).**
   - An unsplit block is re-parsed from `data.get(at..at+len)`. Check: `an_unsplit_block_borrows_the_input` (pointer range). The CLI with `--inventory --values` gives 24/24 values for `heic-exif-basic`.
   - A joined block goes through `add_container_without_values`. The CLI gives 0/24 values for `heic-exif-split-two-extents`. Its tag tuples and categories equal the unsplit fixture's (test), and its 4 GPS findings and clean status hold.
   - `failed` = `unread_items()` + `unread_boxes()` + 1 on `TooManyBoxes`/`TooManyItems` + each block whose `container()` is `Err`. No double count:
     - `unread` (metadata.rs) is set only for items refused by the cap or the join budget, and those items never become an `exif_blocks` entry.
     - `unread_boxes` is incremented once per `Outside::Unread`. The audit pushes exactly one carrier per `Outside::Unread` and adds no separate failed block for it.
     - A failed-parse block is only in `exif_blocks`.
     - The re-parse fallback `+1` is unreachable in practice, because the identical bytes already parsed.
   - `HEIC_BOX_CATEGORIES` is 19 rows and equals the measured table row for row, with the default `OtherSegment`. `heic-moov-udta-strings` gives 12 findings (`camera_model`×4, `device_id`, `timestamps`, `software`×2, `authorship`, `rights`, `free_text`×2) and `failed_blocks=12`.
   - `strip()` returns `Unsupported{kind: Heic}` before any other work (`src/write/mod.rs`). The JPEG/TIFF/PNG/WebP strip and preview paths are untouched.
2. **AC9 oracle.**
   - I re-derived both lists independently: ExifTool 13.55 run live with `-j -a -G1 -n` over the 113 design-dumped fixtures and 225 `heic_boxes` seeds, against `exif-audit --json` (`/private/tmp/claude-501/spec063-verify1/cmp.py`).
   - **READS_MORE:** exactly the 10 pinned inputs, all `gps`, all `unreadable` with `failed_blocks` ≥ 1 (`canon-cmt4-only` has 2).
   - **LOCATES_MORE:** the 18 entries I could re-derive match the pins, and the 19th, `heic-moov-trak-udta-rmkn`, matches once the test's `GPSLatitude`/`GPSLongitude` selectors are used: ExifTool prints `Track1:GPS*` and `Composite:GPSPosition` only. (`heic-warnings` is the one fixture not in the design dump.)
   - Every `LOCATES_MORE` entry is a true location, not a false positive:
     - `©xyz` ×7, which ExifTool prints as `QuickTime:/Track1:UserData_xyz`.
     - The `trak/udta/RMKN` TIFF.
     - The five DEC-026 reads-more Exif shapes, already in `KNOWN_DIVERGENCES` (`tests/support/oracle.rs:815-869`) and question `heic-dec026-reads-more`.
     - The non-empty XMP and ICC regions ExifTool does not validate or has no selector for.
   - AC9's wording covers only the reads-more direction, so the list needs the spec wording fix (P3), not a code change. It mirrors `DIFFERENCES` in `tests/audit_png_webp_oracle.rs`.
   - **Red-proofs:** the perturbed-record test passes, and it flips gps/xmp/icc on four fixtures plus a blanked real record. In a scratch edit (reverted, tree clean), dropping the `heic-moov-meta-ilst-xyz` pin turned replay and live red with the diff naming it. Dropping the `heic-icc-junk` `LOCATES_MORE` entry alone turned replay red ("the audit locates more than ExifTool prints").
   - **Live run:** with ExifTool 13.55, `category_presence_live_on_heic_fixtures` passes (46 s). With ExifTool off PATH it prints `SKIP category_presence_live_on_heic_fixtures — exiftool not on PATH` and passes. With `DIAMOND_EXIF_REQUIRE_ORACLE=1` it panics with "exiftool is not on PATH and DIAMOND_EXIF_REQUIRE_ORACLE=1 makes that a failure".
3. **Spot checks** (`exiftool -a -G1 -s` against `exif-audit --json`).
   - `heic-moov-udta-strings`: ExifTool prints `UserData:` `Make`/`Model` (×2, including `manu`/`modl`), `SerialNumber`, `ContentCreateDate`, `Encoder`, `SoftwareVersion`, `Author`, `Copyright`, `OriginalFileName`, `OriginalFilePath`. The audit's 12 carriers match category for category.
   - `heic-exif-split-two-extents`: ExifTool prints `IFD0` `Make`/`Model`/`Software`/`ModifyDate`/`Artist`/`Copyright`, `ExifIFD:DateTimeOriginal`, 4 GPS tags and Composite GPS. The audit has `camera_model`×2, `software`, `timestamps`×2, `authorship`, `rights`, `gps`×4, all with no value.
4. **AC8 CLI.**

   | Input | Status | Findings | Exit |
   |---|---|---|---|
   | `heic-exif-basic` | `ok`, container `heic` | 11, gps high | 1 |
   | `heic-exif-basic-be` | `ok` | 7, no GPS | 0 |
   | `heic-moov-mak` | `unreadable` | `camera_model` carrier | 3 |
   | GIF | `unsupported` (gif) | none | 0 |

   - The text output says "not strippable: the writer refuses this container ... every finding is kept".
   - The CSV disposition is `not_strippable` with container `heic`. JSON has `"strippable":false`.
   - README lines 22-23 and 121 say HEIC is audited, read-only and not `unsupported`, and the verification line names the HEIC category-presence check.
5. **AC10 fuzz.**
   - The `audit` model (`derive_heic`) re-derives from the HEIC reader and the public issue list, with its own typed box table. That is independent of the audit code, as for PNG/WebP.
   - The `audit_render` model is not independent for HEIC region values (P1).
   - Seeds: `fuzz/seeds/audit` 465 (225 `heic-`), `fuzz/seeds/audit_render` 32.
   - `just fuzz-smoke audit`: exit 0, 178,305 runs in 61 s. `just fuzz-smoke audit_render`: exit 0, 29,623 runs in 61 s.
6. **Gates at `538e71ee`.**
   - Each exits 0: `just lint`, `just lint-fuzz`, `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just mutation-oracle`, `just oracle-record`, `just validate`, `just cost-audit`.
   - `just oracle-record` left `git status` clean. `fuzz/Cargo.lock` md5 is `0654975d...` before and after.
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 2,292 passed, 0 failed, 34 ignored, 61 binaries, 0 `SKIP` lines.
   - `gh pr checks 111`: 29/29 pass, including "test (with pinned ExifTool, oracle REQUIRED)" and the `audit`/`audit_render` fuzz smokes.

#### Nits (optional, not blocking)

- `tests/report_render.rs:307`: the comment "none has a value" is not asserted.
- `tests/audit_heic.rs:289`: the comment says "`CMT2` and `CMT4`" for the `cmt2-only` fixture. Its two items are the same `uuid`, counted twice by the reader.

### Cost self-report

- **Tokens (total):** null. The verifier subagent has no usage counter, and the orchestrator records it from the harness report.
- **Estimated USD:** null
- **Duration (minutes):** null (not measured; the orchestrator records it)
- **Source of the number:** none available (harness report, via the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - AC8 wording (`issues` should be `unreadable`), AC9 wording (the second pinned list) and DEC-020 clause 6 "(an XMP item)": all P3, architect wording at ship.
- **Follow-up work identified:**
  - None beyond the punch list. A possible later idea: count a Canon `uuid` once and report the reason separately, instead of two identical carrier items. That is reader behaviour (SPEC-067), out of scope here.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The checks were concrete. Re-deriving the pins needed the exact selector set (`Composite:GPSLatitude`/`GPSLongitude`, not any `Composite:GPS*`), which only the test file states.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The "model must not call the code under test" rule is in this handoff but not in AGENTS.md or the build handoff, so the builder did not know it for `audit_render`.

3. **If you did this task again, what would you do differently?**
   — Dump the fixtures from the clone myself, rather than reuse the design dump, so the one fixture missing from it (`heic-warnings`) is covered too.
