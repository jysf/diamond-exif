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
  id: HANDOFF-183
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-17
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-067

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
  status: completed
  agent: claude-sonnet-5-5
  verdict: null
  basis: agent-result
  tokens_total: 270880
  estimated_usd: null
  duration_minutes: 50
  branch: chore/spec-067-heic-outside-items
  pr: 109
  completed_at: 2026-12-17
  notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 270880, duration_ms 2983307 (49.72 min, rounded up to 50). Red a56cb5b1, green bfac1c3f, handback e0342a37."
  synced_at: 2026-12-17
---

# HANDOFF-183: HEIC metadata outside items: locate XMP and plain TIFFs, count the rest (SPEC-067) (build, fix round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-067 back to `claude-sonnet-5-5` (implementer) for **fix round 1** after verify round 1 (HANDOFF-182) returned a punch list. The build (HANDOFF-181) was done by another agent; you share no memory with it.

- **PR #109**, branch `chore/spec-067-heic-outside-items`. Start from the tip after this handoff's commit.
- Read first:
  - `AGENTS.md` (conventions);
  - the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-067-*.md`: "The rule" §1–§5 (amended for this round) and the new section **"Changed at verify round 1"**;
  - HANDOFF-182's `## Handback` (the verifier's evidence, file/line pointers and probe files under `/private/tmp/claude-501/spec067-verify1/`, notably `mine2/k-moof-traf.heic`);
  - HANDOFF-181's handback (what the build did).

## What to do

Red first (failing tests committed alone), then green. The spec is binding. No existing ExifTool record may change (`git diff --name-status origin/main -- tests/oracle-fixtures` must show only `A`). Leave `fuzz/Cargo.lock` unmodified.

1. **(M) Enter `traf`.** Add `traf` to the outside walk's fixed table, inside `moof`, like `minf` (`src/heic/walk.rs` near 693; a `BoxKind` variant in `src/heic/mod.rs` near 147). Mirror it in the independent fuzz model `fuzz/shared/heic_box_invariants.rs` near 349 (keep the model independent: no calls into `src/heic`).
   - Add a shape `moof/traf/meta` (`keys` `location.ISO6709` + `ilst`) to the shapes, record it with `just oracle-record`, and add its counted reads-less GPS pin by exact selector. Measure ExifTool live; the verifier saw `Composite:GPSLatitude` 37.4175 and `GPSLongitude` -122.1.
   - Add a `counted_table()` row and a walk test that `traf` is recorded.
   - Recount `(less, gap)` at `tests/heic_oracle.rs` near 1167 from the code; report before and after.
2. **(S) Count `©` atoms outside a `udta`** (spec §3, last rule, decided by jysf): a box whose type's first byte is 0xA9, at the top level or a direct child of a table container in the outside walk other than `udta`. One `UnreadMetadataBox` each. Add `counted_table()` rows for at least `©xyz` at top level, in `moov`, `trak`, `mdia`, `meco` and `moof`, and `©mak` in `moov`; record at least two of them as shapes, and measure live that ExifTool fills none of the 22 selectors (so no pin). Mirror in the fuzz model. Make sure the 218 seeds and 8 `sips` files still have `unread_boxes() == 0`.
3. **(S) Wording:**
   - `decisions/DEC-026-*.md` near 218: the `uuid` rule covers only a direct child of `moov`. Near 226 (§4 reads-more list): add `XMP_` in a `udta` below `mdia`, `minf`, `meco`, `moof`, `udta/udta` or `udta/trak/udta`, located by us while ExifTool reads nothing. Add the `traf` entry and the `©` rule to the amendment.
   - `decisions/DEC-025-*.md` near 213–216: add `traf`; say a table container at depth 6 is counted once and not entered.
   - `tests/support/oracle.rs` near 2143–2144: "item-ID order" → file order.
   - `tests/heic_oracle.rs` near 1097–1099: no longer name SPEC-067 rows in `UNCOUNTED`.
   - `guidance/questions.yaml` near 2102: close `heic-xmp-outside-items` (resolved by SPEC-067) using the file's existing closed-question format; add `moof/traf` to the narrowed GPS question.
   - README/module docs if they list the walked containers.
4. **Mutants.** Show at least: `traf` not entered, and `©` at top level not counted, each turn a test red; revert from a backup.

Do not edit `decisions/INDEX.md`. Do not change the spec's rule text; if the spec is wrong or ambiguous, report it as a deviation.

## Gates (after the last source edit)

`just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`), a 60 s `heic_boxes` fuzz smoke, `just oracle-record` twice with no diff, then `just validate` and `just cost-audit` after the handback edit.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`. Run every call under `alarm 30`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository. Scratch under `/private/tmp/claude-501/spec067-fix1/`.
- Never run a bare `git stash`. Never kill a process you did not start. Never merge, open a PR or enable auto-merge. Leave no background processes.
- Commits end `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables

Red and green commits, pushed; the handback filled with SHAs, the printed red failures, evidence per item, counts before and after, mutants, diff evidence, gates and deviations.

## Out of Scope

- Decoding QuickTime atoms.
- The next-IFD rule (SPEC-066), mutated-copy red-proofs (SPEC-065), audit wiring (SPEC-063).
- Anything else the verifier did not punch.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `basis: agent-result`, `branch`, `pr: 109`, `completed_at`, and `tokens_total: null` with a note that the orchestrator records it. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`. Advance the spec: `just advance-cycle SPEC-067 verify`.
4. Commit and push.
5. Reply with the SHAs, evidence per item, gates and deviations.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-067-heic-outside-items`, PR #109. Red `a56cb5b1`, green `bfac1c3f`.
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** yes: items 1 to 4 of the handoff are done; the spec's rule text is unchanged.
- **For `verify`:** not applicable (build fix round).

### Cost self-report

- **Tokens (total):** null. The implementer cannot see its token count; the orchestrator records it from the task-notification usage.
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** none available to the implementer

### What was done, with evidence

**Red (`a56cb5b1`, tests and records only).** Failures printed on the old source:
- `heic_metadata`: `metadata_boxes_outside_items_are_counted_with_an_issue_each` panicked at 2161, "G2 moof/traf/meta (plain): the issues", left `[]`, right `[(meta, 315)]`.
- `heic_oracle` (4): `copyright_sign_atoms_outside_a_udta_fill_no_selector_and_are_counted` (left `(0, 0)`, right `(1, 0)`); `quicktime_gps_outside_the_items_is_read_by_exiftool_and_counted_by_us` (same); `every_divergence_where_exiftool_reads_more_is_counted_in_unread_items` ("heic-moof-traf-meta-keys-location Composite:GPSLatitude: ExifTool reads more, unread_items() is 0" at the `(62, 3)` recount); `outside_items_shapes_agree_or_are_pinned_and_counted` (left `(0, 0, 0, 0)`, right `(0, 0, 1, 1)`).
- `heic_walk`: `traf_is_entered_inside_a_moof_and_nowhere_else` (rows ended at `traf`, `meta` and `ilst` missing).

**1. (M) `traf`.** `BoxKind::Traf` (`src/heic/mod.rs`), a `Ctx::Moof` and `BoxKind::Traf if ctx == Ctx::Moof` in the outside table (`src/heic/walk.rs`), so a `traf` is entered inside a `moof` only. Measured with ExifTool 13.55 (probes in `/private/tmp/claude-501/spec067-fix1/`): `moof/traf/meta` reads the pair (37.4175, -122.1), `moof/trak/meta` reads it, and `moov/traf/meta`, `meco/traf/meta` read nothing; so `moov/traf` and `meco/traf` stay recorded and not entered (rows "traf in a moov", "traf in a meco" in `zero_dates_empty_moov_and_unread_places_are_not_counted`). New shape `heic-moof-traf-meta-keys-location` recorded; two exact-selector pins (`Composite:GPSLatitude`, `GPSLongitude`) under `heic-quicktime-gps-outside-items`. `counted_table()` rows: moof/traf/meta plain and full, moof/traf/udta/©xyz; walk test records `traf` at depth 1 with parent `moof`. Mirrored in `fuzz/shared/heic_box_invariants.rs` with no call into `src/heic`.
- **Recount `(less, gap)`:** `(60, 3)` before, `(62, 3)` after (the pair of the new shape; the recount comment now reads 13 in place of 11).

**2. (S) © atoms.** `is_copyright_atom` (first byte 0xA9): counted at the top level (`dispatch`) and as a direct child of `moov`, `trak`, `mdia`, `moof`, `meco`, `minf` and `traf` (the `outside_child` fallback arm, after the `udta` arm). `meta` children are not counted again. Shapes recorded (7): `heic-toplevel-xyz`, `heic-moov-xyz`, `heic-moov-trak-xyz`, `heic-moov-trak-mdia-xyz`, `heic-meco-xyz`, `heic-moof-xyz`, `heic-moov-mak`. Measured live: all print `-` for all 22 selectors, so no pin (asserted with no entries). `counted_table()` rows: top level, moov, moov©mak, trak, mdia, minf, meco, moov/meco, moof, moof/traf, two in one moov. The 218 seeds and 8 sips files still have `unread_boxes() == 0` (`seeds_and_sips_files_have_no_unread_boxes`, passing). Two `heic_boxes` seeds added, `outside-moof-traf-meta` and `outside-copyright-atoms` (builders in `tests/support/heic_shapes.rs`, names in `tests/fuzz_layout.rs`, count 223 to 225, `tests/heic_oracle.rs` 223 to 225, two `heic-seed-*` records). `cargo run --example fuzz_seeds` changed nothing else.

**3. Wording.** DEC-026 (uuid rule for a direct child of `moov`; the `XMP_`-in-deep-`udta` reads-more bullet; the `traf` bullet; the © rule), DEC-025 (`traf`, depth-6 container counted once), `tests/support/oracle.rs` ("item-ID order" now file order, GPS text names `moof/traf/meta`), `tests/heic_oracle.rs` (the `UNCOUNTED` doc and the seeds comment), `guidance/questions.yaml` (`heic-xmp-outside-items` answered, a fix-round-1 paragraph on `heic-quicktime-gps-outside-items`), README, rustdoc of `unread_boxes`, `UnreadMetadataBox` and the module. `decisions/INDEX.md` untouched.

**4. Mutants** (each from a backup of `walk.rs`, restored and compared after):
- A: `traf` not entered: red in `heic_metadata` (counted table, "G2 moof/traf/meta (plain): the issues"), `heic_walk` (`traf_is_entered...`), `heic_oracle` and `fuzz_layout` (model disagrees on the new seed).
- B: top-level © not counted: red in `heic_metadata` ("© top-level ©xyz: the issues"), `heic_oracle` (2) and `fuzz_layout` (2).
- C: © in a container not counted: red in `heic_metadata` ("© moov/©xyz: the issues").
- D: `traf` entered outside a `moof`: red in `zero_dates_...` ("traf in a moov") and `traf_is_entered...`.

**Diff evidence.** `git diff --name-status origin/main -- tests/oracle-fixtures` shows only `A`. `fuzz/Cargo.lock` unchanged (`cmp` against a copy taken before). `just oracle-record` run twice: no diff after either run.

**Gates (after the last source edit, commit `bfac1c3f`):** `just lint` 0, `just lint-fuzz` 0, `cargo fmt --check` 0, `cargo +stable clippy --all-targets -- -D warnings` 0, `just lint-no-allow` 0, `just forbid-unsafe` 0, `just doc` 0, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 2189 passed, 0 failed, 31 ignored, 0 `SKIP`; `just fuzz-smoke heic_boxes` 61 s, 37,880 runs, clean; `just validate` and `just cost-audit` run after this edit (see the reply).

### Drift and new artifacts

- **New decisions emitted:** none (the DEC-025 and DEC-026 amendments were edited in place, still proposed).
- **Deviations from spec:**
  - `traf` is entered through a new `Ctx::Moof` (a `moof` is no longer `Ctx::Other`), so the spec's "`traf` (in a `moof`)" holds literally: a `traf` under `moov` or `meco` is recorded and not entered (ExifTool reads nothing there, measured). The spec's table text is unchanged and already says "in a `moof`".
  - The © rule counts directly under `minf` and `traf` too, as they are table containers; the handoff listed the minimum set.
  - Two fuzz seeds and two records were added beyond the handoff's list (the spec's AC9 asks for a seed per family).
- **Follow-up work identified:** none.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Seed counts (223) were pinned in three test files, found only when the first test run failed to compile; the handoff did not list them.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — `rustfmt --edition 2021 fuzz/shared/*.rs` (run by `just lint`) lays out differently from `cargo fmt`; run it on the fuzz model after `cargo fmt`.

3. **If you did this task again, what would you do differently?**
   — Run `cargo run --example fuzz_seeds` and the record step together in one pass, and run every test binary with `--no-fail-fast` so that all red failures print at once.
