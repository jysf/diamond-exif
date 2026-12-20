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
  id: HANDOFF-206
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-19
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-072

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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/exiftool-absence-judges-2
  pr: null
  completed_at: 2026-12-19               # YYYY-MM-DD
  notes: "tokens_total not exposed to the implementer; the orchestrator records it"                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-206: ExifTool read-succeeded check, part 2a: the JPEG and TIFF strip judges (SPEC-072) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-072 to `claude-sonnet-5-5`
(implementer) for **build**. The change is test-only. A pure
`check_listing` makes every section that the JPEG and TIFF/DNG strip judges
read, from committed records, live-made records and direct listings, prove
that ExifTool read the file as the expected type. No record changes, and
there is no exemption table. Build it red, then green.

- **Branch:** `spec/exiftool-absence-judges-2`, from `origin/main`
  `b20e520a`. The design commit is on it. Open no PR.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-072-exiftool-read-succeeded-check-part-2a-the-jpeg-and-tiff-stri.md`, whose "Measured at design" and "The rule" are
     binding;
  3. `tests/support/strip_records.rs` and `tests/support/tiff_records.rs`;
  4. the load sites in `tests/strip_oracle.rs` and
     `tests/strip_tiff_oracle.rs`;
  5. `tests/support/read_check.rs`, for style.

## Work order

1. **Red.** Add the Failing Tests, with `check_listing` as a stub that
   returns `Ok`. Commit this alone as red, and show the failures.
2. **Green.**
   - Implement `check_listing`.
   - Add a per-module helper that checks every section of a parsed record.
     The TIFF one maps the shape to its type, by an exact prefix table that
     fails on an unknown prefix.
   - Wire every `parse_record` and `run_exiftool` call site in the two
     judge files (AC5).
3. **Red proofs.**
   - With `check_listing` stubbed to return `Ok`, show each red test
     failing.
   - With the type comparison alone disabled, then the `Error`-line check
     alone, then the exactly-one-line check alone, show that each red test
     fails only when its own check is disabled. To disable a compound
     condition, wrap all of it: `if false && (a || b)`.
   - Restore each change. Report a table: each red test against each
     disabled check.
4. **Full suite and gates** (AC6, AC7). Confirm
   `git diff --stat origin/main -- tests/oracle-fixtures` is empty.

## Stop and report

Stop and report, rather than working around it, if:
- any committed section fails the check;
- any existing test changes its result;
- the rule needs an exemption.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put
  an alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec072-build/`. Never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- The full suite takes about 12 minutes; run it in the background.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

2b (PNG/WebP i3), 2c (exif-block and inventory), part 3, any record change,
and any change to a comparison or policy.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null`
     and `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with:
   - the commits and the red output;
   - the evidence for each AC;
   - the red-proof table and the call-site list;
   - the gates;
   - any deviations.
3. Set both statuses to `completed`. Run `just advance-cycle SPEC-072
   verify`, and tick `- [x] build` in the timeline.
4. Commit and push.
5. Reply with that summary.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges-2`, no PR opened
- **Completed at:** 2026-12-19
- **All acceptance criteria met?** yes

Commits: `f752b2e3` red (check_listing stubbed to Ok, helpers and wiring in
place), then green (real `check_listing`), then docs and handback.

**Red output (stub):** `strip_oracle` 10 failed (5 `listing_read::tests`,
`red_replay_section_read_as_txt`, `_with_an_error_line`, `_without_a_type`,
`red_live_plain_text_jpg`, `red_live_random_bytes_jpg`); `strip_tiff_oracle` 12
failed (the same 5 unit tests, the 3 replay tests, `red_dng_shape_read_as_tif`,
`red_tif_shape_read_as_dng`, `red_live_plain_text_tif`, `red_live_random_bytes_tif`).
`red_unknown_shape_prefix` passes under the stub, because the prefix table is
not part of `check_listing`; it is proven red below by disabling the table.

**AC evidence**
- AC1: 6 unit tests in `tests/support/listing_read.rs` (missing line, two lines,
  `TXT`, right type plus Error line, lower-case `want`, plus a pass case).
- AC2: `every_committed_section_reads_as_a_jpeg` (39 records, all sections, via
  `committed` and `exif_committed`) and `every_committed_section_reads_as_its_shapes_type`
  (16 records) pass; the three `red_replay_*` tests in each judge edit a
  section's text (`kitchen-sink`/`all`, `dng-le`/`gps`) and fail the checked
  load naming record and section.
- AC3: `red_dng_shape_read_as_tif`, `red_tif_shape_read_as_dng`,
  `red_unknown_shape_prefix` (shape `pagejpeg-le`, named in the message).
- AC4: four live tests (`red_live_plain_text_jpg/tif`, `red_live_random_bytes_jpg/tif`)
  use `live_gate` or the same skip block, so they print SKIP without ExifTool and
  panic under `DIAMOND_EXIF_REQUIRE_ORACLE=1`. No judge has a separate skip list.
- AC5: call sites below.
- AC6: `git diff origin/main -- tests/oracle-fixtures` is empty; no existing test
  changed result (full suite below).
- AC7: `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 2392 passed,
  0 failed, 35 ignored (pre-existing), 0 SKIP lines; `just lint`, `cargo +stable
  clippy --all-targets -- -D warnings`, `cargo fmt --check` (1.90.0) and
  `just validate` pass.

**Red-proof table** (check disabled alone, tests that failed, both judges)

| Disabled check | Failed tests |
|---|---|
| type comparison (`[_one] if true`) | `a_wrong_type_fails_and_names_it`, `the_wanted_type_is_compared_exactly_so_lower_case_fails`, `red_replay_section_read_as_txt`, `red_live_plain_text_jpg/tif`, `red_dng_shape_read_as_tif`, `red_tif_shape_read_as_dng` |
| Error-line check (`if false && ...`) | `a_right_type_with_an_error_line_fails_and_names_the_error`, `red_replay_section_with_an_error_line`, `red_live_random_bytes_jpg/tif` |
| exactly-one-line check (`[]` and many arms to Ok) | `a_missing_type_line_fails`, `two_type_lines_fail`, `red_replay_section_without_a_type` |
| TIFF prefix table (unknown to `TIF`) | `red_unknown_shape_prefix` |

Each test failed only under its own check (no cross-failures). All scratch
edits were reverted.

**Call sites (AC5)**
- `strip_oracle.rs`: `committed` (parse_checked), `live` (parse_checked),
  `exif_committed` (parse_checked, label `exif-<name>`), `exif_live` (parse_checked),
  and the direct `strip_records::run_exiftool` in the COM `comment` closure
  (`check_section_read`, type JPG). The only other `run_exiftool` callers are
  `record_text` and `exif_record_text` (recorders; their output is read back
  through the checked loads).
- `strip_tiff_oracle.rs`: `replay` (parse_checked), the live closure in
  `live_exiftool_agrees_with_every_stripped_output` and the `live` closure in
  `live_exiftool_agrees_on_the_spec_023_fixtures` (both parse_checked), and the
  two live red tests via `run_exiftool` + `check_lines_read`.
- `parse_record` is no longer called directly by either judge.

### Cost self-report

- **Tokens (total):** null; not exposed to the implementer, the orchestrator records it
- **Estimated USD:** null
- **Duration (minutes):** about 45 (the 12-minute suite included)
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - `examples/oracle_record.rs` also includes `listing_read.rs`, because it
    `#[path]`-includes `strip_records.rs` and `tiff_records.rs`, which now use it.
  - The listing-read unit tests run in both judges (the module is shared).
  - Replay red tests edit the record text and go through `parse_checked` (the
    real load path) rather than editing a parsed `Record`.
- **Follow-up work identified:** none beyond 2b, 2c and part 3.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The red stub: the spec says stub `check_listing`, so helpers and wiring had to exist in the red commit.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The example binary shares the record modules and needed the new module too.

3. **If you did this task again, what would you do differently?**
   — Nothing material.
