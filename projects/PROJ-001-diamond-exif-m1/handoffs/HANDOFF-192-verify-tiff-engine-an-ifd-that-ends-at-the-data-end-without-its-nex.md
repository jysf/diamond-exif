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
  id: HANDOFF-192
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: chore/spec-066-tiff-next-ifd-rule
  pr: 112
  completed_at: 2026-12-18         # YYYY-MM-DD
  notes: "Approved at 7826eeba (code tip 9070a5d5). tokens_total and duration left null for the orchestrator to record from the task-notification usage (the verifier has no token meter). Three non-blocking ship notes (N1 AC6 wording, N2 handback wording, N3 TIFF refusal offset); no punch items."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-192: TIFF engine, an IFD that ends at the data end without its next-IFD word (SPEC-066) (verify, round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-066 to an independent `claude-opus-5-5` (verifier) for **verify round 1**. You did not design or build it. Check every claim against git and disk yourself. You make no code changes, and you return exactly one verdict.

- **PR #112**, branch `chore/spec-066-tiff-next-ifd-rule`, from `origin/main` `25fe924e`. Design `958d37cf`. Red `08df142b`, green `5a716092`, handback with lint and format fixes `9070a5d5`. The build cost record is on top.
- Read first: `AGENTS.md`; the spec (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-066-*.md`: "Decided at design", the binding "Measured at design" table, AC1–AC9, Failing Tests); the DEC-001 amendment "Amendment (2026-12-18, SPEC-066 ...)" in `decisions/DEC-001-*.md`; the build handoff HANDOFF-191 and its handback.

## The rule under test, in one paragraph

An IFD whose entry table is whole and is followed by exactly 0 or 2 bytes before the end of the data is read with `next() == 0`, plus one non-halting `ParseIssue(Error::NextIfdPointerMissing { at, len }, Link::Next, from_ifd = its index, offset None)`. Its sub-IFD pointers are still followed; the 2 bytes are never followed. 1 or 3 trailing bytes stay `Truncated` (IFD0 fatal, other IFDs omitted with an issue), decided before any entry is decoded. ExifTool 13.55 does exactly this (0/2 read silently, 1/3 "Illegal ... directory size"). The writer refuses such a block through its existing `is_clean` gate, with no writer source change.

## The builder's deviations (rule on each)

1. **Seed names differ from fixture names** (`next-word-missing`, `next-word-two-bytes`, `exif-ifd-next-word-missing`, `next-word-three-bytes`) because seeds and fixtures share one record directory. Confirm the collision is real and the seeds are the same shapes as the fixtures (or say how they differ).
2. **`strip_refuses_a_pointerless_block` covers `Gps` and `GpsAndDevice` only.** The builder says `All` and `Everything` remove a JPEG's whole Exif region without reading it, so they return `Ok`. AC6 says `strip()` of each container's shape refuses "writing no bytes". Rule: is dropping an unreadable Exif region whole under `All`/`Everything` the existing behaviour for every other not-clean block (show a pre-existing test or run one on `25fe924e`), so the AC6 wording is what needs narrowing (S, architect at ship)? Or does the build change behaviour, or leave a policy that writes a pointerless block back out (a code punch item)? Check PNG, WebP and TIFF as well as JPEG, for every policy.
3. **The builder says `strip_refuses_a_pointerless_block` passes in red because "the 3-byte shape is refused today for another reason".** Find out which shape the test uses. AC6 is about the 0-byte (read) shape; if the test only exercises the 3-byte shape it does not guard AC6, and that is a punch item.
4. **Writer-parity counts:** `i3_shapes::ORACLE_COUNT` stays 174, and `ORACLE_LISTS_COUNT` and `NEXT_WORD_SHAPES` were added so the eight new png/webp strip shapes stay out of the "core" counts. Confirm no existing count or assertion was weakened, and that the eight new shapes are pinned as `Uneditable(BlockNotClean)` beside ExifTool's write.
5. **`heic_oracle::uncounted_is_empty` was dropped** (clippy `const_is_empty`). Confirm the `UNCOUNTED` staleness assertion still runs and still fails if a stale entry is added.
6. **The 3-byte fixture is a designed parse failure** (`DESIGNED_PARSE_FAILURES`) and is skipped in some controls (`metadata_oracle`, `mutation_oracle`, `audit_model`). Confirm the skips are by exact name, and that ExifTool's record for it reads nothing (so parity is "both read nothing", not a hidden divergence).
7. **Record counts.** The handback says 36 new ExifTool records; `git diff --name-status 958d37cf HEAD -- tests/oracle-fixtures` shows 32 added files (24 `exiftool/`, 4 `exiftool-strip-png/`, 4 `exiftool-strip-webp/`) and four modified inventory lists (`fixtures.txt`, `png-webp.txt`, `seed-audit.txt`, `seed-tiff_ifd.txt`), which I checked are additions only. Reconcile the count and confirm the spec's five families × four shapes plus `heic-ifd0-next-two-bytes` are all recorded (or say what is missing).

## What to check

1. **AC1–AC4 against the code** (`src/tiff/mod.rs`: `read_ifd`, `NextWord`, `push_ifd`, `table_range`, `next_at`; `src/error.rs`).
   - The check order in `read_ifd` keeps a failure O(1): count, table bounds, entry budget, trailing bytes, then entries.
   - The issue is recorded once per IFD, with the right `at`, `len`, `from_ifd` and `offset: None`, for IFD0 and for a followed IFD.
   - `table_range` ends at the data end and is within the input; `next_at` is `None`; every other IFD's ranges are unchanged.
   - `parse_strict` gives `Err(NextIfdPointerMissing)`.
   - Every new test the spec's Failing Tests names exists and asserts what its name says, including `one_or_three_trailing_bytes_still_fail` (the handback's red list does not name it).
   - Search every consumer of `next_at()` and `table_range()` (writer `src/write/exif.rs` around lines 446, 504, 642, 699, 795, the audit, fuzz models) for a place that now meets `None` or a range shorter than `2 + 12n + 4` and could mis-handle it. The writer should never reach them for this shape because of the `is_clean` gate (around line 884); confirm that.
2. **AC5 parity.** For two families of your choice, revert the engine rule in a scratch copy and show the new parity tests go red naming the fixture; revert. Confirm the three `heic-ifd0-without-next-pointer` `KNOWN_DIVERGENCES` entries and the `TIFF_GAP` lists are gone and the HEIC tests pass on the real reading. Run `just oracle-record` and confirm `git status` is clean.
3. **Spot-check ExifTool yourself.** Build one 2-byte BE IFD0 and one 0-byte ExifIFD shape in JPEG, run `exiftool -a -G1 -s` and `exif-audit --json`, and compare.
4. **AC6 audit and CLI.** Run `exif-audit` on each container's 0-byte IFD0 fixture: status `issues`, `camera_model` finding, exit code as for other `issues` files; the 3-byte one is `unreadable`.
5. **AC7 cost.** Run `failed_tiff_parses_cost_o1` and `pointerless_tiff_items_are_capped`; report timings and that the latter asserts 16 blocks and `unread_items() == 21_784`.
6. **AC8 fuzz.** The `tiff_ifd` model's new invariants derive from the input bytes, not from the code under test. `just fuzz-smoke tiff_ifd` and `just fuzz-smoke exif_block` (60 s each).
7. **Further moved tests** (the handback's list: `fuzz_layout`, `audit_model`, `policy_preview`, `budget_oracle`, `jpeg_oracle`, `png_oracle`, `inventory_oracle`, `mutation_oracle`, `heic_oracle`, `metadata_oracle`, `strip_png_webp_oracle`). For each, confirm the change only follows from the corpus growing or the rule changing, and that no assertion was weakened.
8. **DEC-001 amendment** matches the code (clauses 1–5) and was not edited by the build.
9. **Gates at the tip:** `just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just mutation-oracle`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`; if it stops at a failing binary, report which one), `just oracle-record` idempotent, `just validate`, `just cost-audit`, `gh pr checks 112`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, every call under `alarm 30`.
- Scratch under `/private/tmp/claude-501/spec066-verify1/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Evidence per check and a ruling on each deviation in this file's `## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-066-tiff-next-ifd-rule`, PR #112 (not merged, no auto-merge)
- **Completed at:** 2026-12-18
- **All acceptance criteria met?** yes. AC6's wording needs narrowing at ship (ship note N1). No code change is needed.
- **For `verify`:** ✅ **APPROVED at `7826eeba`**. The code tip is `9070a5d5`; `dafb1d09` and `7826eeba` are docs only.

Verified in a fresh clone (`/private/tmp/claude-501/spec066-verify1/repo`, its own `CARGO_TARGET_DIR`), with toolchain 1.90.0 and ExifTool 13.55. Scratch copies `s-head` (the tip) and `s-base` (`25fe924e`) were used for the probes and red runs. The branch got no code changes.

### Evidence per check

1. **AC1–AC4 against the code.**
   - **Check order.** `read_ifd` (`src/tiff/mod.rs` ~845–910) checks the count word, then the table slice (`Truncated`), then the budget (`TooManyEntries`). Next it looks at `left = data.len() - entries_end`: 0 or 2 gives `NextWord::Missing`, anything else goes to `read_u32`, so 1 or 3 is `Truncated`. Only after that is the `Vec` allocated and the entries decoded, so a failure stays O(1).
   - **Issue recording.** `push_ifd` pushes the IFD first and then the single `ParseIssue(NextIfdPointerMissing { at: entries_end, len }, Link::Next, index, None)`. Both callers use it: the IFD0 path in `Container::parse` and `follow`.
   - **Accessors.** `table_range` adds `next_word_present.unwrap_or(4)`. `next_at` is `None` when the word is missing. `parse_strict` returns `Err(NextIfdPointerMissing)` (asserted in `a_table_ending_at_the_data_end_is_read_and_flagged`).
   - **New tests.** All present, and each asserts what its name says:
     - `a_table_ending_at_the_data_end_is_read_and_flagged`: IFD0/Exif/IFD1 × LE/BE × 0/2. It checks offset, entries, `next()==0`, `table_range == start..len`, `next_at None`, one issue with exact `at`/`len`/link/`from_ifd`/offset, `!is_clean`, and strict `Err`.
     - `one_or_three_trailing_bytes_still_fail`: IFD0 `Err(Truncated)`. A sub-IFD or IFD1 is omitted, with one `Truncated` issue at its offset.
     - `four_trailing_bytes_read_the_word_as_before` and `a_normal_ifd_keeps_its_ranges`.
     - `a_missing_next_word_does_not_halt_the_walk`: the ExifIFD at 100 is followed from a pointerless IFD0 at 200.
     - `a_two_byte_word_is_never_followed`: the 2 bytes name offset 8, where an IFD exists, and it is not read.
     - `error::tests::next_ifd_pointer_missing_names_the_offset_and_the_bytes_present`.
     - `ifd0_with_one_or_three_next_word_bytes_is_still_fatal`, and `a_bad_subifd_is_omitted_atomically` now cuts 1 or 3 bytes.
   - **Consumers of `next_at()` / `table_range()`.**
     - `src/write/exif.rs` 446/485/505/642/676/699 are all reached through `plan_block`/`protected_ranges`, and every caller gates first:
       - JPEG `plan_entries` (~884, `is_clean`).
       - PNG (~310) and WebP (~275), both `is_clean`.
       - TIFF `write/tiff.rs:43–51`, which refuses on any `issues().first()` before `protected_ranges`/`plan_block`.
     - `src/write/jpeg.rs:484` (MPF index forbidden ranges) now gets a range that ends at the data end, never past it. That is more conservative than before, when the parse failed and the table was not forbidden at all.
     - `fuzz/shared/rewrite_invariants.rs:1291` and `tests/support/exif_layout.rs:538` work on clean or rewritten blobs.
     - No consumer can meet `None` or a short range unguarded.

2. **AC5 parity.**
   - **Red runs.** I reverted the rule in `s-head` (`if false && (left == 0 || left == 2)`). These went red, each naming the fixture, and I restored the rule afterwards:
     - `replay_jpeg_records_are_clean_on_an_unmodified_reading`: `jpeg-ifd0-next-missing: unexplained [IFD0:Make: ours=None theirs=Some("Abc"); …Model…; …Orientation…]`.
     - `replay_png_records_…`: `png-ifd0-next-missing` (same).
     - `replay_heic_records_…`: `heic-ifd0-next-missing` (same).
   - **HEIC divergences.** `grep TIFF_GAP|HEIC_GAP|heic-tiff-ifd-without-next-pointer` in `tests/` and `src/` finds nothing. The three `KNOWN_DIVERGENCES` entries are gone. The question is `answered` in `guidance/questions.yaml`, and the HEIC tests pass on the real reading.
   - **Records.** `just oracle-record` leaves `git status --porcelain` empty.

3. **ExifTool spot-check.** I generated two JPEGs independently (`spot/gen.py`, not the builder's helpers):
   - A BE IFD0 with 2 trailing bytes `00 08` (Make inline, Model out of line, Orientation). ExifTool `-a -G1 -s` gives `Make Spt`, `Model SpotModel X1`, `Orientation Rotate 180`, with no warning. `exif-audit --json` gives `status issues`, `exif_issues 1`, `failed_blocks 0`, `inventory_items 3`, and 2 `camera_model` findings.
   - An LE ExifIFD that is last in the data, with 0 bytes. ExifTool gives `Make`, `ExifIFD ISO 400` and `ExifImageWidth 640`, with no warning. exif-audit gives `issues`, `inventory_items 4` (the same three tags plus the pointer), and 1 `camera_model`.
   - Both readers agree on both files.

4. **AC6 audit and CLI.** I ran `exif-audit` on every dumped shape of the five containers:
   - `ifd0-next-missing`, `-two-bytes` and `exif-ifd-next-missing` give `issues`, 0 failed blocks, 1 exif issue, `camera_model` 2 (IFD0) or 1 (exif-ifd), and exit 0.
   - `ifd0-next-three-bytes` gives `unreadable`, exit 3.
   - Existing `issues` files (`*-gps-corrupt-exif-ok`, `*-ifd1-corrupt`) also exit 0 with the same `preview.strippable`, so the exit code is the one other `issues` files get.

5. **AC7 cost.**
   - `failed_tiff_parses_cost_o1` (3 bytes): 0.14 s debug.
   - `pointerless_tiff_items_are_capped` (0 bytes): 0.49 s debug.
   - Both together in release: 0.04 s. The bounds are 10 s debug and 1 s release.
   - The new test asserts `parsed == MAX_HEIC_EXIF_BLOCKS` (16, `src/heic/metadata.rs:22`), `exif_blocks().len() == 16` and `unread_items() == 21_800 - 16` (= 21,784).

6. **AC8 fuzz.**
   - **Invariants** (`fuzz/fuzz_targets/tiff_ifd.rs`, mirrored in `tests/fuzz_layout.rs::exercise`). The containment check is now `table_range().end <= data.len()` for every IFD. For a missing word it also requires `range.end == data.len()` and `at + len == data.len()`, both checked against the input length rather than the engine. It also requires `len` ∈ {0, 2}, `next() == 0`, `next_at().is_none()` ⇔ exactly one missing-word issue, and at most one such issue per IFD.
   - **Smoke runs** (in `s-head`, tree clean):
     - `just fuzz-smoke tiff_ifd`: 562,623 runs in 61 s, rc 0, seed corpus 36 files.
     - `just fuzz-smoke exif_block`: 187,841 runs in 61 s, rc 0.
   - **CI.** The fuzz smoke jobs pass on CI too.

7. **Further moved tests.** I read each diff. Every change follows from the corpus growing or from the rule:
   - `fuzz_layout` (tiff_ifd 32→36, audit +4, the new `next_word_seeds_have_the_shapes_they_claim`).
   - `audit_model` and `policy_preview` (seed counts; the 3-byte shape is asserted unreadable bare and wrapped, not skipped).
   - `budget_oracle` (new names added to the "additions" lists).
   - `jpeg_oracle` and `png_oracle` (+4 fixtures; warning rows `issues=1` ×3 and `fatal` + `Illegal IFD0 directory size`).
   - `inventory_oracle` (271→287, 194→202, `[71,41,36,45,94]`, png-webp 628→636 / 367→375). Its records-identical filter prefixes match no record that existed at `958d37cf`; I checked with `git ls-tree`.
   - `mutation_oracle` (distinct 194→202, keys 193→201, controls filter the designed failure by exact name).
   - `heic_oracle` (`(62, 3)` → `(62, 0)`, warning row `fatal` → `issues=1`).
   - `metadata_oracle` (a designed failure maps to all-`None`, then is diffed against the record. That is a real comparison, not a skip).
   - `strip_png_webp_oracle` (247 fixtures). No `DESIGN_*` constant changed, and the unpinned/stale exactness checks still cover every fixture, the new ones included.
   - I found no weakened assertion.

8. **DEC-001 amendment.** `git log 958d37cf..HEAD -- decisions/DEC-001-*` is empty, so the build did not edit it. Clauses 1–5 match the code: the 0/2 read with `next()` 0 and the issue fields; no halt plus strict/audit/writer; 1/3 decided before decode; `table_range`/`next_at`; and the why.

9. **Gates at `7826eeba`.** All rc 0:
   - `just lint`, `just lint-fuzz` (`fuzz/Cargo.lock` unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`.
   - `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just mutation-oracle`.
   - `just oracle-record`: idempotent, porcelain empty.
   - `just validate` (68 artifacts) and `just cost-audit`.
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: **2,303 passed, 0 failed, 34 ignored, 0 `SKIP`**, over 62 result lines. The builder's 2,304 came from its earlier run, which still had `uncounted_is_empty`, so one fewer is expected.
   - `gh pr checks 112`: 29/29 pass on `7826eeba`.

### Rulings on the seven deviations

1. **Seed names: accepted.**
   - The collision is real. Seed records and fixture records share `tests/oracle-fixtures/exiftool/<name>.txt`, with different commands (`# source: seed next-word-missing` is a 3-selector record; `# source: fixture ifd0-next-missing` is the 20-selector one).
   - The four seeds are **byte-identical** to the TIFF fixtures (`cmp`: `next-word-missing` = `ifd0-next-missing`, `next-word-two-bytes` = `ifd0-next-two-bytes`, `exif-ifd-next-word-missing` = `exif-ifd-next-missing`, `next-word-three-bytes` = `ifd0-next-three-bytes`). Each `fuzz/seeds/audit/tiff-*` copy is identical to its `tiff_ifd` seed.

2. **`All`/`Everything` not in `strip_refuses_a_pointerless_block`: accepted. This is existing behaviour, and AC6's wording is what needs narrowing (S, architect at ship; N1).**
   - I probed all 5 presets × 16 shapes (JPEG, PNG, WebP, TIFF × the four shapes, the 3-byte one included) on the tip and on `25fe924e`. At `25fe924e` every one of these shapes was already a not-clean block, because the parse failed.
   - The outputs are **identical** apart from one refusal offset (N3).
   - Results:
     - JPEG, PNG and WebP refuse `BlockNotClean` under `Gps`, `GpsAndDevice` and `AllPii`.
     - Under `All` and `Everything` they return `Ok` and drop the Exif region whole. There is no TIFF header in the output (16/70/44 bytes left), before and after.
     - TIFF refuses `BlockNotClean` under all five.
   - No policy writes a pointerless block back out. The build changed no writer behaviour.
   - PNG and WebP refusals are also pinned in `i3_records::REFUSALS` under 8 policy names, plus `OUTCOMES` under `gps`.

3. **Builder's red explanation: the test does guard AC6. The builder's reason is inaccurate, and no punch item is needed.**
   - `strip_refuses_a_pointerless_block` uses `ifd0-next-missing`, `ifd0-next-two-bytes` and `exif-ifd-next-missing`, the read shapes. It does **not** use the 3-byte shape.
   - It passes in red because the old engine failed those shapes, which made them not-clean blocks. That makes it a regression guard for exactly AC6's 0- and 2-byte shapes.

4. **Writer-parity counts: accepted.**
   - `ORACLE_COUNT` stays 174 and `DESIGN_PAIRS = 174*2` is unchanged. `ORACLE_LISTS_COUNT = 182` only moves the "prefix" bound.
   - `is_core` excludes `NEXT_WORD_SHAPES` by suffix. I checked that no older fixture matches those suffixes.
   - `refusals_are_exactly_the_pinned_table` and the diff test keep their exact unpinned/stale checks over **all** 247.
   - The eight png/webp shapes are pinned `Uneditable(BlockNotClean)` in `REFUSALS`, and in `OUTCOMES` as `we-refuse` under `gps` beside ExifTool's write. The four webp ones join the D1 keys list.

5. **`uncounted_is_empty` dropped: accepted.**
   - The staleness assertion `uncounted_seen == named_ones` still runs in `every_divergence_where_exiftool_reads_more_is_counted_in_unread_items`.
   - Red-proved: I put a stale row (`heic-ifd0-without-next-pointer`) back into `UNCOUNTED` in `s-head`. The test fails with `left: [] right: ["heic-ifd0-without-next-pointer"]`. Then I reverted it.
   - The test removed was `uncounted_holds_only_the_spec_066_row`; the builder's interim `uncounted_is_empty` never landed.

6. **3-byte designed failure: accepted.**
   - All skips and branches match the exact name, through `oracle_tiff::DESIGNED_PARSE_FAILURES.contains(..)` (one entry, `ifd0-next-three-bytes`). That covers `metadata_oracle`, `mutation_oracle` controls, `audit_model`, and the `*_oracle` container-independence tests.
   - ExifTool's records read nothing:
     - The bare TIFF record (`ifd0-next-three-bytes.txt`) and the seed record are all `-`.
     - The jpeg/png/webp/heic records are all `-` with `# stderr: Warning: Illegal IFD0 directory size (3 entries)`.
   - Parity is "both read nothing", and `metadata_oracle` diffs it rather than skipping it.

7. **Record counts: reconciled.**
   - `git diff --name-status 958d37cf HEAD -- tests/oracle-fixtures` has 32 added files and 4 modified, which makes the "36". The modified inventory lists have additions only (0 removed lines). They gained 24 sections: fixtures.txt 8, png-webp.txt 8, seed-audit 4, seed-tiff_ifd 4.
   - The 24 `exiftool/` files are the 5 families × 4 shapes (20) plus the 4 `tiff_ifd` seed records. The 8 strip records are png/webp × 4.
   - **All 20 family records exist.** `heic-ifd0-next-two-bytes` is one of HEIC's four, so "five families × four plus `heic-ifd0-next-two-bytes`" is 20 files, not 21, and nothing is missing.
   - `heic-ifd0-without-next-pointer.txt` is unchanged.

### Ship notes (non-blocking, for the architect)

- **N1 (S, spec text):** narrow AC6 to: "`strip()` under a policy that edits entries (`Gps`, `GpsAndDevice`, `AllPii`) refuses `BlockNotClean`. `All`/`Everything` drop a JPEG/PNG/WebP Exif region whole, as for every not-clean block, and a TIFF refuses under all five." Optionally, extend `tests/pointerless_ifd.rs::strip_refuses_a_pointerless_block` (the `for policy in [Gps, GpsAndDevice]` loop) with `AllPii`, plus an `All`/`Everything` arm asserting `Ok` and no `II*\0`/`MM\0*` left in the output. Today `AllPii` refuses (probed) but is pinned only for PNG/WebP.
- **N2 (spec/handback wording):** HANDOFF-191's "passes in red because the 3-byte shape is refused" should read "because the old engine failed the 0/2-byte shapes (not-clean)".
- **N3 (observation):** the TIFF writer's refusal offset for `exif-ifd-next-missing` moved from 38 (the omitted IFD's offset on `25fe924e`) to 0. The new issue has `offset: None` by design, and `src/write/tiff.rs:49` falls back to 0. The refusal is the same; only the diagnostic offset is less specific. No change is needed unless the architect wants `Some(ifd offset)` there.

### Cost self-report

- **Tokens (total):** null. The verifier has no token meter; the orchestrator records it from the task-notification usage.
- **Estimated USD:** null
- **Duration (minutes):** null (orchestrator records it)
- **Source of the number:** harness report (orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none beyond the seven ruled on above; AC6 wording (N1).
- **Follow-up work identified:** none required (N1–N3 are ship-time notes).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The spec's "plus `heic-ifd0-next-two-bytes`" reads as a 21st record. It is one of HEIC's four shapes.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — AC6 should have said which presets read the block: `All`/`Everything` never parse a JPEG/PNG/WebP Exif region.

3. **If you did this task again, what would you do differently?**
   — Dump the fixture bytes once and run one probe on both `25fe924e` and the tip, at the start. That settled deviations 1–3 in a single pass.
