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
  id: HANDOFF-200
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-19
  status: completed                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-070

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
  branch: spec/heic-udta
  pr: null
  completed_at: 2026-12-19         # YYYY-MM-DD
  notes: "The build ran as a subagent of the orchestrator session, which records tokens_total and duration from its own harness; this agent had no token counter."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-200: HEIC top-level udta: count each child ExifTool prints (SPEC-070) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-070 to `claude-sonnet-5-5`
(implementer) for **build**. The spec is designed and measured. The change:
- the HEIC walker enters a top-level `udta`;
- it counts each direct child except a `uuid` and an empty one, with SPEC-067's
  existing `UnreadMetadataBox`, and enters, decodes and locates nothing;
- a new ExifTool judge (`tests/heic_udta_oracle.rs`) compares ExifTool's
  `[FLIR]` values with our counted types over 40 fixtures, with checks U1–U4
  and their red tests;
- the `heic_boxes` fuzz model learns the rule;
- two seeds are added;
- a DEC-026 amendment is written.

Build it red, then green.

- **Branch:** `spec/heic-udta`, from `origin/main` `0ecc8efa`. The design
  commit is on it. Open no PR; the architect does.
- **Read first, in order:**
  1. `AGENTS.md`.
  2. The whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-070-heic-top-level-udta-count-each-child-exiftool-prints.md`.
     Its "Measured at design", "The rule", "The fixtures" table and "The judge"
     are binding.
  3. `tests/support/c2pa_shapes.rs` and `tests/c2pa_oracle.rs`, the model for
     the new judge and its red tests.
  4. `examples/oracle_record.rs`, to see how the C2PA record is written.
  5. `src/heic/walk.rs`: `Ctx`, `dispatch`, `enter_outside`, `outside_child`
     and `pop`.
  6. `fuzz/shared/heic_box_invariants.rs`: the outside-walk model.
- **Design scratch, for comparing only; do not copy it:**
  - the 40 rows as files, `/private/tmp/claude-501/udta-rows/*.heic`, named
    `<row>-<shape>.heic`. Their builder is
    `/private/tmp/claude-501/s/621862471984/scratchpad/udta_rows.py`.
  - a scratch build of the walker change, with an example that prints each
    row's counted types:
    `/private/tmp/claude-501/mut070` (`src/heic/walk.rs`,
    `examples/udta_rows.rs`). This is a git worktree; do not commit in it.
  - the full-suite log of that build:
    `/private/tmp/claude-501/s/621862471984/scratchpad/mut070_test.log`.

## Work order

1. **Red.**
   - Create `tests/support/heic_udta_shapes.rs` with the 40 rows and their
     builders, `ours`, `theirs` and the judge (U1–U4). Build each fixture in
     Rust from the spec's table.
   - Create `tests/heic_udta_oracle.rs` with every test under the spec's
     Failing Tests.
   - Move the `"a top-level udta"` case out of
     `tests/heic_metadata.rs::zero_dates_empty_moov_and_unread_places_are_not_counted`.
     AC1's test covers that shape as row A.
   - Create no record file yet.
   - Commit this alone as red, and show the failures. The reader and audit
     tests fail because nothing is counted. The replay fails because the
     record file is missing.
2. **Library.**
   - In `src/heic/walk.rs`, add the `Ctx::TopUdta` frame, the
     `(Ctx::Top, BoxKind::Udta)` arm that enters it with `enter_outside`, and
     the `(Ctx::TopUdta, _)` arm that counts by rule 2. List the new context in
     `pop`.
   - Write doc comments that state the rule and differences D1–D4.
   - In `src/heic/metadata.rs`, add the top-level `udta` to the rustdoc where
     SPEC-067's places are listed (`unread_boxes` and the module docs).
   - Reword the comment in SPEC-069's `c2pa_uuid_not_top_level_is_not_located`
     (near `tests/heic_metadata.rs:2634`) as the spec's "Mutation at design"
     says. Its assertion stays.
3. **Record.**
   - Add the new section to `examples/oracle_record.rs`. It writes
     `tests/oracle-fixtures/exiftool-heic-udta/records.txt` with the spec's
     command and header.
   - Run `just oracle-record` once, with ExifTool 13.55 on PATH and under an
     alarm.
   - `git diff --stat tests/oracle-fixtures` must show only the new file,
     plus the seed additions of step 5. If any other record changes, stop and
     report it.
   - Check that every section matches the table's ExifTool column. If a row
     differs, stop and report it.
4. **Fuzz model.**
   - In `heic_box_invariants`, type rule 2 again from the spec, not from the
     reader. A top-level `udta` is entered, and each child is counted unless
     its type is `uuid` or its payload is empty.
   - Add `the_heic_box_fuzz_model_agrees_on_every_udta_fixture`.
   - AC5's mutant: in a scratch copy, drop the empty-payload check from the
     model. Show that a named test fails, then restore it.
5. **Seeds.**
   - Add `udta-xyz` and `udta-mak-uuid-too` to `fuzz/seeds/heic_boxes`, byte
     for byte rows A and V. Use the generator that writes that directory
     (`examples/fuzz_seeds.rs`), so regenerating it reproduces them.
   - Their `heic-` copies in `fuzz/seeds/audit` come from the existing copy.
   - Update every count and record that pins either directory, by additions
     only. SPEC-069's build commit `430ea1cc` shows the kind of pins involved,
     such as `tests/fuzz_layout.rs` and the inventory and budget records.
   - If `tests/audit_heic_oracle.rs` or `tests/heic_oracle.rs` covers the new
     seeds, they will need a pin. Row A's seed prints `UserData_xyz` and no
     Composite GPS, while the audit has a `gps` finding. That is the same
     shape as the existing `heic-toplevel-xyz` pin; add one like it, with the
     same wording.
6. **Docs.**
   - `CHANGELOG.md`, under Unreleased, and the README's HEIC bullet.
   - In `decisions/DEC-026-…`, add a new
     `## Amendment (2026-12-19, SPEC-070; proposed, accepted on merge): top-level udta`.
     It is the spec's "The rule" clauses 1–5, in prose.
   - In the same file, add the one clause to the "Measured to agree" sentence,
     as the spec's Outputs say.
   - Never commit `decisions/INDEX.md`.
7. **Full suite.**
   - Run `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`. It must
     give 0 failed and 0 `SKIP`.
   - The only tests that may move are those under "Expected to move" below
     and the seed pins of step 5. If any other test moves, stop and report it;
     do not re-pin it.
8. **Gates, then the handback.**
   - Run the AC7 gates.
   - Run `just fuzz-smoke heic_boxes` and `just fuzz-smoke audit`, 60 s each.

## Expected to move

The design ran the scratch change against the whole suite: 62 binaries, 2317
passed, 1 failed, 0 SKIP.
- **The one failure:**
  `tests/heic_metadata.rs::zero_dates_empty_moov_and_unread_places_are_not_counted`,
  case `"a top-level udta"`, which now counts 1. Step 1 moves it.
- **A comment:** the comment in `c2pa_uuid_not_top_level_is_not_located`.
  Step 2 rewords it.
- **Seed pins:** the pins of step 5.

## Rules you decide where the spec is silent

The spec means to leave no gap. If you still decide a rule it does not state,
measure it against ExifTool before handback. Measure above all any rule that
could make us count less than ExifTool prints. List each such rule in the
handback with its measurement: the file, the ExifTool lines, and ours. The
verify re-runs them.

## Deviations

Scope changes are the architect's. Stop and report in the handback, with the
evidence, when any of these happens:
- a row of the table cannot be met as measured;
- a record other than the new one changes;
- a further test moves.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS
  has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put every
  call under an alarm.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`
  with absolute paths. Put scratch files under
  `/private/tmp/claude-501/spec070-build/`. Never `cd` to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never
  merge or enable auto-merge. Leave no background processes.
- `just test` stops at the first failing binary. For the full count, run
  `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`; it takes about
  12 minutes.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables

- a red commit;
- green commit(s);
- every gate green;
- the handback filled;
- everything pushed to `spec/heic-udta`.

## Out of Scope

The spec's Non-Goals, in short:
- decoding any atom, or locating or entering anything in a top-level `udta`;
- any change to the `udta` rule under `moov`, `trak`, `mdia`, `meco` or
  `moof`;
- changes to `HEIC_BOX_CATEGORIES`, `src/audit` or the report schema;
- a `udta` inside a box the walk does not enter;
- HEIC writing.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null` and
     `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill the `## Handback` section with:
   - the commits and the red failure output;
   - the evidence for each AC: the record diff summary, the U1–U4 red-test
     output and AC5's mutant output;
   - every rule you decided, with its measurement;
   - any further test that moved;
   - the gates and any deviations.
3. Set both statuses to `completed`. Run `just advance-cycle SPEC-070 verify`,
   and tick `- [x] build` in the timeline.
4. Commit and push.
5. Reply with that summary.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/heic-udta`; no PR (the architect opens it).
- **Completed at:** 2026-12-19
- **All acceptance criteria met?** Yes, AC1 to AC7. One deviation in a red test's
  example string (below); nothing else.
- **For `verify`:** not applicable.

**Commits** (all pushed to `spec/heic-udta`):

1. `53b287a3`, red: the 40-row table, judge and red tests
   (`tests/support/heic_udta_shapes.rs`, `tests/heic_udta_oracle.rs`), the
   model accessor `counted` (no rule yet), the `"a top-level udta"` case moved out
   of `heic_metadata.rs`. No record file, no seeds.
2. `ebb6d612`, library: `Ctx::TopUdta`, the two `dispatch` arms,
   `count_top_udta_child`, `pop`, rustdoc (`walk.rs`, `heic/mod.rs`,
   `heic/metadata.rs`, `error.rs`), and the reworded comment in
   `c2pa_uuid_not_top_level_is_not_located`.
3. `44c2dc18`, green: the record, the `record_heic_udta` section, the fuzz model
   rule, the two seeds and their audit copies, the seed pins, DEC-026 amendment,
   CHANGELOG, README.
4. The handback commit (this file, the cycle advance).

**Red run (commit 1, `cargo test --test heic_udta_oracle`):** 16 passed,
17 failed. Failed: the 8 `red_*` tests (record missing), `heic_udta_records_replay`,
`committed_records_match_live`, `heic_udta_oracle_live` (live: every row's ours
side was `[]`: `heic-udta-xyz: U2 agree: the ours side moved: ours [], the row has
["©xyz"]`, and the same for 25 more rows; Z, AA: `U4 issue: ours has [], the row
names ["BadBoxSize"]` / `["Truncated"]`),
`top_level_udta_children_are_counted_at_their_offsets` (`A heic-udta-xyz: the
counted types: left [] right [©xyz]`), `top_level_udta_audit_findings`
(`findings().len()` 0, want 1), `a_counted_child_is_in_the_box_list_under_its_udta`,
`a_bad_child_ends_the_udta_and_the_walk_goes_on`,
`the_heic_box_fuzz_model_agrees_on_every_udta_fixture` (the model counted
nothing) and `the_udta_seeds_are_fixtures_a_and_v` (seed missing).
`heic_metadata` stayed green (the moved case only left its list).

### Evidence per AC

- **AC1 (reader):** `top_level_udta_children_are_counted_at_their_offsets` checks
  all 40 rows: counted types in order, each `offset` equal to the one the builder
  computed from how the fixture was built, `unread_boxes()` equal to the list's
  length, the non-`UnreadMetadataBox` issue (Z `BadBoxSize`, AA and AC
  `Truncated`), and no block or region located (K, L, M included; the two
  controls AM and AN locate exactly one block and one region, by SPEC-067's
  rule). `a_bad_child_ends_the_udta_and_the_walk_goes_on` appends a `free` box
  after Z's and AA's `udta` and finds it at depth 0; AC's box list ends at `mdat`
  (the `udta` past the file is not recorded, as any top-level box). The base file
  has no issue and counts nothing (asserted).
- **AC2 (oracle):** record header is the spec's command and
  `# exiftool-version: 13.55`; 40 sections. Every section matches the table's
  ExifTool column (all 40, no row differs; the replay judge, the live judge with
  `DIAMOND_EXIF_REQUIRE_ORACLE=1` and `committed_records_match_live` all pass).
  Warnings: Z `Invalid atom size`, AA `Truncated '\\xa9xyz' data (missing 188 bytes)`,
  AC `Truncated 'udta' data (missing 471 bytes)`; decoded lines only in AM and AN.
- **Record diff (`just oracle-record`, once, ExifTool 13.55, under an alarm):**
  `git status` shows only new files: `tests/oracle-fixtures/exiftool-heic-udta/records.txt`,
  `tests/oracle-fixtures/exiftool/heic-seed-udta-xyz.txt` and
  `heic-seed-udta-mak-uuid-too.txt` (the two seeds' 22-selector records, all `-`).
  No existing record changed.
- **AC3 (red-proofs), each names the fixture and the check:**
  - U1: `heic-udta-xyz: U1 names: cannot map the [FLIR] name "Unknown_0x00001"`
  - U2 (ExifTool side): `heic-udta-xyz: U2 agree: the ExifTool side moved: ExifTool prints [], the row has ["©xyz"]`
  - U2 (ours side): `heic-udta-mak-uuid-too: U2 agree: the ours side moved: ours ["©mak", "©too", "©mak"], the row has ["©mak", "©too"]`
  - U2 (closed): `heic-udta-empty-abcd-then-mak: U2 difference D1 closed: both sides are ["©mak"], a Difference row must still differ`
  - U3 (decoded): `heic-udta-rmkn: U3 decoded: a line that is neither [FLIR] nor a Warning, "[IFD0] Make : X"`
  - U3 (blind): `heic-udta-control-moov-rmkn: U3 blind control: no line in [IFD0], [GPS], [Composite] or [XMP-*], ...`
  - U4 (dropped): `heic-udta-overrun: U4 warning: ExifTool's warnings [] but ours has other issues ["Truncated"]`
  - U4 (added): `heic-udta-xyz: U4 warning: ExifTool's warnings ["Truncated 'udta' data (missing 1 bytes)"] but ours has other issues []`
  Each test first judges the unedited section Ok (control).
- **AC4 (audit):** `top_level_udta_audit_findings`: A one `gps` finding, segment
  the `©xyz` box's index (offset checked), status `unreadable`, not clean,
  `failed_blocks` 1; V `[camera_model, software]`, 2; S, P, Q no finding, `ok`,
  clean; H, K, I one `other_segment` finding each (`unreadable`, 1).
- **AC5 (fuzz model):** rule 2 typed again in `heic_box_invariants` (`Ctx::TopUdta`;
  counted unless type `uuid` or payload empty). The test also compares the model's
  `(type, offset)` list with the row's. Mutant (scratch edit of the file, restored
  byte for byte): dropping `&& !payload.is_empty()` from the model gave
  `the_heic_box_fuzz_model_agrees_on_every_udta_fixture ... FAILED`, panic `extraction
  issues differ (join true): library [], model ["UnreadMetadataBox { box_type:
  [169, 120, 121, 122], offset: 541 }"]` (row U, `©xyz` of size 8). The check
  `compare_with` and `check` also pass on all 40 rows with the rule in place.
- **AC6 (seeds):** `udta-xyz` and `udta-mak-uuid-too` in `fuzz/seeds/heic_boxes`
  (571 and 602 bytes) and `heic-` copies in `fuzz/seeds/audit`, written by
  `examples/fuzz_seeds.rs`; regenerating changed nothing else.
  `the_udta_seeds_are_fixtures_a_and_v` checks all four byte for byte.
  Inventory and budget records need no change: they skip the `heic-` names.
- **AC7 (gates):** `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 62
  binaries plus doctests, 2351 passed, 0 failed, 0 `SKIP` (35 ignored, as
  before). `just lint` and `just lint-fuzz` clean; `cargo rustc --lib -- -F
  unsafe_code` clean; `just validate` ok; `just fuzz-smoke heic_boxes` (42342 runs,
  60 s) and `just fuzz-smoke audit` (127709 runs, 60 s) exit 0.
  `decisions/INDEX.md` and `fuzz/Cargo.lock` untouched.

### Tests that moved

- `heic_metadata.rs::zero_dates_empty_moov_and_unread_places_are_not_counted`,
  case `"a top-level udta"`: removed (step 1), as the handoff says.
- Comment in `c2pa_uuid_not_top_level_is_not_located` reworded; assertion unchanged.
- Seed pins (step 5), by additions: `audit_model.rs`, `policy_preview.rs`,
  `fuzz_layout.rs` (three counts and the sorted `HEIC_SEEDS`, 228 to 230, and the
  builder count), `heic_oracle.rs` (seed count 228 to 230, and
  `seeds_and_sips_files_have_no_unread_boxes`, which now expects 1 and 2 counted
  boxes for the two `udta-` seeds as it does for the `outside-` ones),
  `audit_heic_oracle.rs` (one `LOCATES_MORE` pin, `heic-seed-udta-xyz`, with the
  `heic-toplevel-xyz` wording).
- No other test moved. The first full run also failed `lossless_decode::
  every_lossy_decode_is_marked`, because my new shapes file used
  `String::from_utf8_lossy`; fixed in my file (not a pin, not a moved test).

### Rules I decided where the spec is silent (with measurements)

None makes us count less than ExifTool prints beyond D1. Each was run against
the record:

1. **U1, an `x` not followed by two hex digits is itself.** The spec's `x40xyz`
   is `@xyz`: the second `x` is followed by `yz`. Measured: `heic-udta-at-xyz`
   prints `Unknown_x40xyz`, which maps to `@xyz` only under this reading. Also,
   `UserData_` names take the three bytes as they are.
2. **The trailing space of an empty value is dropped from the record.** ExifTool
   prints `Unknown_abcd                    : ` (rows O, AE, AF); the record
   and the judge's lines are trimmed at the end (`trim_end`), so the file has no
   trailing whitespace. The three lines are otherwise verbatim.
3. **Controls AM and AN locate exactly one Exif block and one XMP region**
   respectively (SPEC-067's `moov/udta/RMKN` and `XMP_` rule), measured on the
   reader; the test pins it so a control cannot silently stop reading.
4. **U4's "named issue" is the issue's variant name** (`BadBoxSize`, `Truncated`),
   exactly one per row, so a row cannot hide a second one.

### Cost self-report

- **Tokens (total):** null. The build ran as a subagent; its harness reports no
  token count to the agent. The orchestrator records it.
- **Estimated USD:** null
- **Duration (minutes):** not measured by the agent; the orchestrator records it.
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none. The DEC-026 amendment is proposed, accepted on
  merge.
- **Deviations from spec:**
  - The spec's U1 red test replaces `UserData_xyz` with `Unknown_0x0001`. Under
    U1 as written, that name maps: `0`, `x00` (a NUL), `0`, `1` are four bytes
    (`the_name_of_a_type` pins it). The red test uses `Unknown_0x00001` (five
    bytes), which is unmappable. U1 itself is unchanged.
  - The record's three empty-value lines have no trailing space (rule 2 above).
- **Follow-up work identified:** none.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — U1's `x` rule for a name such as `x40xyz`, and its red example
   `Unknown_0x0001`, which U1 maps. The scratch builder made the rows' bytes exact.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — `tests/lossless_decode.rs` forbids an unmarked `from_utf8_lossy` in test
   support files; and `heic_oracle.rs::seeds_and_sips_files_have_no_unread_boxes`
   pins that a non-`outside-` seed counts nothing, so a new counted seed needs a
   case there. Neither was in "Expected to move".

3. **If you did this task again, what would you do differently?**
   — Update the seed pins before the first full run, and run the full suite once
   at the end instead of twice.
