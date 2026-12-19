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
  id: HANDOFF-195
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-18
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-069

project:
  id: PROJ-001
  stage: STAGE-021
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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/heic-c2pa
  pr: null
  completed_at: 2026-12-18         # YYYY-MM-DD
  notes: "tokens_total is null: the build ran as a sub-agent whose harness exposes no token count to it; the orchestrator records it from the agent result."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-195: HEIC C2PA manifest box: locate and name it (SPEC-069) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-069 to `claude-sonnet-5-5`
(implementer) for **build**. The spec is designed and measured. The change:
- the HEIC walker locates the JUMBF of a top-level C2PA `uuid` box (purpose
  `manifest`) as a new public `HeicRegion::Jumbf`;
- the audit names it `c2pa` or `jumbf` with the existing `is_c2pa_store`;
- `tests/c2pa_oracle.rs` judges 32 new HEIC fixtures, with two new relations
  (J6, J7);
- both fuzz models learn the rule;
- three seeds are added;
- the DEC-026 and DEC-006 amendments are written.

Build it red, then green.

- **Branch:** `spec/heic-c2pa`, from `origin/main` `0a9ce3bc`. The design
  commit is on it. Open no PR; the architect does.
- **Read first, in order:**
  1. `AGENTS.md`.
  2. The whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-069-heic-c2pa-manifest-box-locate-and-name-it.md`.
     Its "Measured at design" table and "The rule" are binding.
  3. `tests/support/c2pa_shapes.rs` and `tests/c2pa_oracle.rs`.
  4. `src/heic/walk.rs`: the `(Ctx::Top, BoxKind::Uuid)` arm and `locate_xmp`.
  5. `src/heic/metadata.rs`: `Pending`, `position`, and the `Outside` match.
  6. `fuzz/shared/heic_box_invariants.rs`: the outside-walk model.
  7. `fuzz/shared/audit_invariants.rs`: `derive_heic`.
- **Design scratch, for comparing only; do not copy it:**
  - probe files and the probe builders:
    - `/private/tmp/claude-501/stage021d/*.heic`;
    - `/private/tmp/claude-501/s/621862471984/scratchpad/probe.py`, `probe2.py`
      and `probe3.py`;
  - a rough scratch build of the walker, metadata and audit change:
    `/private/tmp/claude-501/s/621862471984/scratchpad/mut069`. It has no
    fixtures or models.
  - the full-suite log of that build:
    `/private/tmp/claude-501/s/621862471984/scratchpad/mut069-test.log`.

## Work order

1. **Red.**
   - Add the Failing Tests in `tests/heic_metadata.rs` and `tests/audit_heic.rs`.
   - Add the HEIC rows and fixtures, the `Unread { control }` and `OursOnly`
     relations, and the J6/J7 checks, with their red tests, in
     `tests/support/c2pa_shapes.rs` and `tests/c2pa_oracle.rs`.
   - Leave the record unchanged for now.
   - Commit this alone as red, and show the failures. The reader tests fail
     because no `Jumbf` region exists. The replay fails on the missing
     `## heic-…` sections.
2. **Library.**
   - `src/heic/walk.rs`: a `C2PA_BMFF_UUID` constant and the payload function
     of rule 2. Use only `get` and checked arithmetic.
   - `src/heic/mod.rs`: `Outside::Jumbf`.
   - `src/heic/metadata.rs`: `HeicRegion::Jumbf`, placed at its own offset in
     file order. Its rustdoc states the rule.
   - `src/audit/mod.rs`: `audit_heic` maps the region. Also update the
     `RegionKind` docs and the module docs.
3. **Record.**
   - Run `just oracle-record` once, with ExifTool 13.55 on PATH and under an
     alarm.
   - `git diff tests/oracle-fixtures/exiftool-c2pa/records.txt` must show only
     the 32 new `## heic-…` sections, matching the spec's table, and no changed
     or deleted line. If anything else differs, stop and report.
   - Then check the other records `oracle-record` rewrites. Any change outside
     the seed additions of step 5 is a stop.
4. **Fuzz models.**
   - `heic_box_invariants`: type the rule again from the spec, not from the
     reader. That means the user-type constant, the purpose and offset checks,
     and the top level only. Compare the new region's `offset`, its bytes and
     its pointer, as the `XmpBox` arm does.
   - `audit_invariants::derive_heic`: map `HeicRegion::Jumbf` with
     `model_is_c2pa`.
   - AC5's mutant: drop the `manifest` comparison from the `heic_boxes` model
     in a scratch copy, show a named test failing, and restore it.
5. **Seeds.**
   - Add `c2pa-manifest`, `c2pa-other` and `c2pa-merkle` to
     `fuzz/seeds/heic_boxes`, byte for byte the fixtures `heic-c2pa`,
     `heic-other` and `heic-purpose-merkle`. Use whatever generator writes that
     directory (`examples/fuzz_seeds.rs`), so regenerating it reproduces them.
   - Their `heic-` copies in `fuzz/seeds/audit` follow from the existing copy.
   - Extend `c2pa_audit_seeds_are_the_spec_059_fixtures`.
   - Update every count and record that pins either directory, by additions
     only. SPEC-068's commit `80b932a0` and HANDOFF-193's handback show the
     kind of pins involved, and that `budget_oracle`'s `check_dir` filters
     some prefixes.
6. **Docs.**
   - `CHANGELOG.md`, under Unreleased, and the README's HEIC bullet.
   - In `decisions/DEC-026-…`, a new
     `## Amendment (2026-12-18, SPEC-069; proposed, accepted on merge): C2PA manifest box`.
     It is the spec's "The rule" clauses 1–5, in prose.
   - In `decisions/DEC-006-…`, one `**HEIC:**` bullet under rule 2 of the
     2026-12-08 amendment, pointing at it.
   - Never commit `decisions/INDEX.md`.
7. **Full suite.**
   - Run `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`. It must
     give 0 failed and 0 `SKIP`.
   - The tests the design's mutation run moved are listed under "Expected to
     move" below. A test outside that list and the seed pins that moves is a
     stop: report it rather than re-pinning it.
8. **Gates, then the handback.** Run the AC7 gates, then
   `just fuzz-smoke heic_boxes` and `just fuzz-smoke audit`, 60 s each.

## Expected to move

**None.** The design ran the scratch change against the whole suite (62
binaries, 2304 passed, 0 failed). Only the seed pins of step 5 may change,
and only by additions. Any other test that moves is a stop.

## Rules you decide where the spec is silent

The spec means to leave no gap. If you still decide a rule it does not state,
measure it against ExifTool before handback; above all, measure any rule that
could make us read less. Examples are a placement, a byte layout, or an edge of
the payload. List each such rule in the handback with its measurement: the
file, the ExifTool lines, and ours. The verify re-runs them.

## Deviations

Scope changes are the architect's. Stop at that point and report it in the
handback, with the evidence, when any of these happens:
- a row of the table cannot be met as measured;
- a record line outside the new sections changes;
- a further test moves.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS
  has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put every
  call under an alarm.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`
  with absolute paths. Put scratch files under
  `/private/tmp/claude-501/spec069-build/`. Never `cd` to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never
  merge or enable auto-merge. Leave no background processes.
- `just test` stops at the first failing binary. Use
  `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` for the full count;
  it takes about 12 minutes.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables

- a red commit;
- green commit(s);
- every gate green;
- the handback filled;
- everything pushed to `spec/heic-c2pa`.

## Out of Scope

The spec's Non-Goals, in short:
- manifest parsing;
- C2PA in items, `idat` or nested `uuid`s;
- the `merkle` and `update` purposes;
- HEIC writing;
- Exif `0xCD41`;
- any change to `is_c2pa_store` or to JPEG, PNG or WebP.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null` and
     `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill the `## Handback` section:
   - the commits and the red failure output;
   - the evidence for each AC: the record diff summary, the J6/J7 red-test
     output and AC5's mutant output;
   - every rule you decided, with its measurement;
   - any further test that moved;
   - the gates and any deviations.
3. Set both statuses to `completed`. Run `just advance-cycle SPEC-069 verify`
   and tick `- [x] build` in the timeline.
4. Commit and push.
5. Reply with that summary.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/heic-c2pa`; no PR (the architect opens it).
- **Completed at:** 2026-12-18
- **All acceptance criteria met?** yes (AC1 to AC7; evidence below)
- **For `verify`:** not applicable (build handoff)

**Commits** (on top of the design commits `cb79e06f`, `75fafc71`):

- `63c4afbf` test(spec-069): red. The reader tests in `tests/heic_metadata.rs` did not compile (`E0599: no variant named Jumbf found for enum HeicRegion`, four sites); `audit_heic` failed `c2pa_box_is_one_jumbf_finding_and_the_file_stays_clean` (`left: []`, `right: [Jumbf]`); `c2pa_oracle` failed 11 tests (`c2pa_oracle_live`, `c2pa_records_replay`, `committed_records_match_live`, `c2pa_audit_seeds_are_the_spec_059_fixtures`, `red_j5_the_heic_container_warning`, `red_j6_*` x4, `red_j7_*` x2), for example `heic-c2pa: J1 our names: ours [], want ["c2pa"]` and `heic-gap-before-jumb: J7 ours only: want ours[0] jumbf, have None`. The record was unchanged.
- `430ea1cc` feat(heic): library, record, seeds, both fuzz models, pins, docs.
- the closing commit: handback, `advance-cycle`, timeline.

**Evidence per AC**

- **AC1:** `heic_metadata` (52 passed): `c2pa_box_is_located_at_its_offset` (A, H, Y; offset and data pointer from the builder's arithmetic, Y's 16-byte header included), `c2pa_boxes_in_file_order_with_xmp`, `c2pa_payload_rule_each_check` (every check of rule 2, 19 cases), `c2pa_uuid_not_top_level_is_not_located` (F, U, G, and a `trak`), `a_not_located_c2pa_box_does_not_stop_the_walk` (AH). Each case also asserts the base file's issues, `unread_boxes()`, Exif blocks and other regions are unchanged.
- **AC2:** `c2pa_oracle` (40 passed, live with `DIAMOND_EXIF_REQUIRE_ORACLE=1`, and replay). Record diff: `git diff` of `tests/oracle-fixtures/exiftool-c2pa/records.txt` is 67 added lines, 0 removed, exactly the 32 `## heic-...` sections, none before them; the 23 older sections are byte-identical. The only warning lines in the new sections are `Truncated JPEG 2000 box` on `heic-trailing-bytes`, `heic-truncated` and `heic-purpose-no-nul`, as the table says. Relations are those of the spec: Agree 13, Difference 2 (E, AG), OursOnly 1 (T), `Unread { control: "heic-c2pa" }` 16. `heic-in-moov` has `ours ["carrier"]` (J1 compares the whole list; J6 only forbids `c2pa` and `jumbf`).
- **AC3, red proofs** (each edits the committed record, or `ours`, in memory; the control judges Ok first):
  - `red_j6_ours_names_a_region_on_an_unread_row`: `heic-purpose-merkle: J6 unread: ours names a "jumbf" region where ExifTool reads none` (and for `"c2pa"`); J1 also.
  - `red_j6_a_jumd_type_on_an_unread_row`: `heic-purpose-merkle: J6 unread: ExifTool shows a JUMDType, "(c2pa)-0011-0010-800000aa00389b71"` (and J2).
  - `red_j6_the_control_does_not_read`: all 16 Unread rows fail `<row>: J6 control: section heic-c2pa has class Some("none"), want c2pa`; `heic-c2pa: J2 ExifTool class: first JUMDType None is none, want c2pa`.
  - `red_j6_a_jumbf_warning_on_an_unread_row`: `heic-in-meta: J6 unread: ExifTool shows a JUMBF warning, "Truncated JPEG 2000 box", so it read the box`.
  - `red_j7_exiftool_reads_an_ours_only_row`: `heic-gap-before-jumb: J7 ours only: ExifTool shows a JUMDType, "(c2pa)-0011-0010-800000aa00389b71"` (and J2).
  - `red_j7_ours_names_nothing`: `heic-gap-before-jumb: J7 ours only: want ours[0] jumbf, have None` (and J1).
  - `red_j5_the_heic_container_warning`: `heic-c2pa: J5 container warning: "Truncated 'meta' data (missing 1 bytes)", so ExifTool did not read the file as built`.
  - J6's control part is `judge_control` (it needs the whole record); `judge_record` and the J6 red tests call it. `judge`'s signature is unchanged. J5's "class none needs a JUMBF warning" is skipped for `Unread` and `OursOnly` rows.
- **AC4:** `audit_heic` `c2pa_box_is_one_jumbf_finding_and_the_file_stays_clean`: A has one finding (category `jumbf`, region `c2pa`, segment = the index of the `uuid` box), `clean: true`, `failed_blocks` 0; B one finding, region `jumbf`; AC no finding and clean; F one `carrier` finding, not clean, `failed_blocks` 1.
- **AC5:** the `heic_boxes` model (`fuzz/shared/heic_box_invariants.rs`) types the rule again from the bytes (`C2PA_BMFF_USER_TYPE`, `c2pa_jumbf_start`; top level only; it never calls the reader for it) and compares each region's offset, bytes and pointer (kind 4, as the `XmpBox` arm does). `audit_invariants::derive_heic` maps `HeicRegion::Jumbf` with `model_is_c2pa`. A new `the_heic_box_fuzz_model_agrees_on_every_heic_fixture` runs `check` and `compare_with` over the 32 fixtures (18 located boxes). **Mutant** (a scratch edit of `fuzz/shared/heic_box_invariants.rs`, since restored byte for byte from a copy): dropping the `!= b"manifest"` return from `c2pa_jumbf_start` gives
  - `heic_item_model_agrees_and_its_faults_are_caught`: `c2pa-merkle: 0 regions, the model has 1`;
  - `heic_harness_holds_on_every_seed_prefix_and_flip`: `0 regions, the model has 1`.
- **AC6:** `c2pa-manifest`, `c2pa-other`, `c2pa-merkle` are in `fuzz/seeds/heic_boxes` and as `heic-c2pa-manifest`, `heic-c2pa-other`, `heic-c2pa-merkle` in `fuzz/seeds/audit`. They come from `examples/fuzz_seeds.rs` (it now calls `c2pa_shapes::heic_seeds()`); running it again rewrote every other seed identically (`git status` showed only the six new files). `c2pa_audit_seeds_are_the_spec_059_fixtures` is extended to 10 seeds with their region names (`c2pa`; `jumbf`; none). Records: three new `tests/oracle-fixtures/exiftool/heic-seed-c2pa-*.txt` files (additions); the inventory and budget records did not change.
- **AC7:** see Gates.

**Pins that moved, by additions only** (all seed counts; no other test moved): `tests/fuzz_layout.rs` (`HEIC_SEEDS` 225 to 228 with the three names; the builder test; `audit_harness_holds_on_every_seed_and_degenerate_inputs` 473 to 476; `preview_guards_hold_on_every_seed_and_degenerate_inputs` 571 to 574; `tiff_harness_entry_budget_invariants_hold_on_every_seed` 509 to 512), `tests/audit_model.rs` and `tests/policy_preview.rs` (225 to 228), `tests/heic_oracle.rs` (225 to 228 seeds). The first run of `fuzz_layout` showed the three fuzz_layout counts; the other three I found by `grep 225` and the full run confirmed.

**Full suite:** `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 62 binaries, 2318 passed, 0 failed, 34 ignored, 0 `SKIP` (the design's 2304 plus 14 new tests: 8 in `c2pa_oracle`, 5 in `heic_metadata`, 1 in `audit_heic`). `heic_metadata`, `heic_oracle`, `c2pa_oracle`, `fuzz_layout`, `audit_heic`, `audit_model` and `policy_preview` were run again after the last formatting and clippy edits: all green.

**Rules I decided where the spec is silent** (measured against ExifTool 13.55, run only, under an alarm, no `-m`; files in `/private/tmp/claude-501/spec069-build/m/` built from `sips-bare.heic` + one appended box; command `exiftool -a -G1 -s -u -JUMBF:JUMDType -Warning`). None of them makes us read less than ExifTool:
  1. An empty purpose (`\0` right after version/flags; the box is not located): ExifTool prints nothing (`empty-purpose.heic`).
  2. Version/flags `FF FF FF FF` (located; the bytes are not checked): ExifTool prints `(c2pa)` and `(c2ma)` (`vf-ff.heic`).
  3. Offset `FF FF FF FF FF FF FF FF` (located; not checked): `(c2pa)`, `(c2ma)` (`offset-ff.heic`).
  4. The C2PA `uuid` inside `moov/trak` (not located): nothing (`in-trak.heic`).
  5. An empty-purpose box, then a good box: one `(c2pa)`, `(c2ma)` pair (`empty-then-ok.heic`); ours locates only the second.
  Cases 1, 2 and 4 are asserted in `c2pa_payload_rule_each_check` and `c2pa_uuid_not_top_level_is_not_located`; they are not fixtures.

**Gates** (all run on the final tree): `just lint` (fmt, `rustfmt --check fuzz/shared/*.rs`, clippy `-D warnings`), `just lint-fuzz`, `just deny`, `just deny-fuzz`, `just doc`, `cargo rustc --lib -- -F unsafe_code`, `just validate`, `just fuzz-smoke heic_boxes` (43,587 runs in 61 s, no crash) and `just fuzz-smoke audit` (121,239 runs in 61 s, no crash). `fuzz/Cargo.lock` and `decisions/INDEX.md` are unmodified. The payload function `c2pa_jumbf` in `src/heic/walk.rs` uses only `get` and checked arithmetic.

### Cost self-report

- **Tokens (total):** null. The harness does not give this sub-agent a token count; the orchestrator records it.
- **Estimated USD:** null
- **Duration (minutes):** about 130 (an estimate; most of it the 12-minute full suite and four test-binary runs of 2 to 3 minutes).
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none. The DEC-026 amendment (2026-12-18, SPEC-069) and the DEC-006 `**HEIC:**` bullet are the design's, written into the existing records, both marked proposed, accepted on merge.
- **Deviations from spec:**
  - `fuzz_layout`'s `heic_boxes_seeds_are_the_builders_byte_for_byte` does not compare the three `c2pa-*` seeds with a builder (it only checks `built.len() + 3 == HEIC_SEEDS.len()`); `c2pa_audit_seeds_are_the_spec_059_fixtures` compares them byte for byte with `c2pa_shapes`, and `fuzz_layout` already compares every `audit/heic-*` copy with its `heic_boxes` seed.
  - `tests/c2pa_oracle.rs` now includes `fuzz/shared/heic_box_invariants.rs` too (with a file-level `#![allow(dead_code)]`) for the new fixture test; this is beyond the spec's text.
  - `examples/fuzz_seeds.rs` includes `c2pa_shapes` (and its four support modules) to write the seeds.
- **Follow-up work identified:** none.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Three things. Which test would fail for the AC5 mutant was not named; it is in `fuzz_layout`, not `c2pa_oracle`. J6's control part needs the whole record, so `judge(row, ours, got)` could not hold it; I added `judge_control`. And the seed-count pins were listed only by example (`80b932a0`); six files held a 225.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Clippy's `type_complexity` and the `dead_code` of an `include!`d model apply to new test code; `just lint` is not part of the red commit's gate.

3. **If you did this task again, what would you do differently?**
   — Run `grep -rn 225 tests/` and the fuzz_layout binary right after writing the seeds, instead of waiting for the full suite; and run `just lint` before the first green commit.
