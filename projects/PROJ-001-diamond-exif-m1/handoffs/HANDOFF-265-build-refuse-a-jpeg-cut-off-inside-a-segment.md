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
  id: HANDOFF-265
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2027-01-01
  status: rejected                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-095

project:
  id: PROJ-001
  stage: STAGE-022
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
  status: blocked                  # completed | blocked | rejected
  agent: claude-sonnet-5-6         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/refuse-cut-jpeg
  pr: null
  completed_at: 2027-01-01               # YYYY-MM-DD
  notes: "Blocked a second time: a harness guard expectation the spec does not name changed. tokens_total and duration_minutes are left null: the orchestrator fills them from the harness report."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-265: Refuse a JPEG cut off inside a segment (SPEC-095) (build)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-095 to a Sonnet subagent (implementer) for **build**.

`strip` returns `Ok` for a JPEG that ends in the middle of a metadata segment, with that metadata still inside. You make it a typed refusal, teach the fuzz harness the same rule, and account for every test and record that pinned the old behaviour. The library change is one line. After the merge a 25-hour fuzz run starts on this code, so a case where library and harness disagree costs a day: that is the risk to look for.

- **Worktree:** `/private/tmp/claude-501/s/621862471984/scratchpad/wt-trunc`. This is not the usual one. Use absolute paths; never `cd` to the main repository or to `.claude/worktrees/musing-wilson-037125`, where another agent is working.
- **Branch:** `spec/refuse-cut-jpeg`, already checked out, stacked on `spec/oracle-matrix`. A draft PR is open. Do not open another, and do not mark it ready.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-095-refuse-a-jpeg-cut-off-inside-a-segment.md`. Outputs, Acceptance Criteria and Failing Tests are binding;
  3. the last amendment of `decisions/DEC-013-writer-foundation-fail-closed-removal-and-patch-plan.md`. It is written; do not edit it;
  4. `src/write/jpeg.rs` to `refuse_capped_mpf`, `src/jpeg/mod.rs` `walk` and `length_marker`, and the same refusal in `src/write/webp.rs`;
  5. `fuzz/shared/rewrite_invariants.rs`: `NWalk`, `walk`, `predicted_output_breaks`, `holds`;
  6. `guidance/toolchain-brief.md`.

## Work order

1. **Red.** The tests of "Failing Tests". Record what fails and its message. Commit: `test(spec-095): red: ...`.
2. **The library and its doc comments.** Commit: `fix(spec-095): ...`.
3. **The harness**, the two seeds, `joined_stray_bytes_input` and its seed. Run `cargo run --example fuzz_seeds` and check with `git status` that only the seeds you meant changed. Commit: `test(spec-095): ...`.
4. **The golden digests and the one record.** First list every seed and record whose result changes, old and new result side by side, from a run of both library versions. Then bless and re-record. Commit: `test(spec-095): ...`.
5. **Documents.** Commit: `docs(spec-095): ...`.
6. **Show each rule can fail.** Turn off, one at a time: the library rule; `len > 4` widened to all lengths; the harness rule; the offset. Record which test goes red. Restore each time; commit none of this.
7. **Fuzz** (AC7). `rewrite_jpeg` for 30 minutes, in the background, then the other targets for 60 s each, one at a time. A crash: keep the input, do not change the harness to accept it until you can say which side is right, and report it.
8. **Gates.** `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; `just api-check`; the full suite once, in the background: `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 cargo test --no-fail-fast` (12 minutes or more); `just validate`; `./scripts/gate-audit.sh`. One cargo command at a time.
9. Stop every process you started. Fill in the handback, commit it as `docs(spec-095): HANDOFF-265 build handback`, and push the branch.

The architect's prototype is in `/private/tmp/claude-501/s/621862471984/scratchpad/`: `proto095.patch` (the library line), `wt-h/fuzz/shared/rewrite_invariants.rs` (the harness change), `wt-h/tests/zz_cuts.rs` (the cut sweep), `trunc2/` (the leak sweep). Read only.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`. For the clippy call, `cargo +stable` overrides it.
- The shell is zsh on macOS: no `timeout`, and BSD `grep` has no `-P`. Use `rtk proxy grep` if `grep` output looks shortened.
- ExifTool 13.55 is installed. It is run as a separate process; never read or copy its source.
- Fuzzing: `cargo +nightly-2026-07-11 fuzz run <target> <scratch corpus dir> fuzz/seeds/<target> -- -max_total_time=<s>`. **The first directory must be a new one under your scratch directory**: libFuzzer writes to it. Read `app.just` for how the smoke recipe sets the path.
- Scratch files go under `/private/tmp/claude-501/spec095-build/`.

## Out of Scope

- Anything in the spec's Non-Goals. If you find what looks like a fault in the library, report it; do not fix it.
- Dispatching a workflow, pushing any other branch or a tag, opening or merging a PR.
- `decisions/INDEX.md` and `fuzz/Cargo.lock`: never commit a change to either.
- Bare `git stash`, and stopping any process you did not start.

Commits end with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line that names the model you ran as. For `tokens_total` and `duration_minutes`, leave null and say in `notes` (a quoted string) that the orchestrator fills them from the harness report.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/refuse-cut-jpeg` (the draft PR already open)
- **Completed at:** 2027-01-01 (stopped, not complete)
- **All acceptance criteria met?** No. Stopped on the "a changed expectation the spec does not name" rule.

**Done:** work-order steps 1 to 3 (`07855ea3` red, `43f65ea9` library, `f4294bcb` harness and seeds).
**Not done:** golden bless, SPEC-092 re-record and counts, documents, the library-side rule-off runs
(all lengths, offset), both fuzz runs, clippy, api-check, validate, gate-audit.

**The block.** Three verbatim crash seeds of `rewrite_jpeg` end in a segment past the end, so their
results changed under their own policy. `a_removal_that_joins_stray_bytes_into_a_marker_is_refused_and_excused_exactly`
(`tests/fuzz_layout.rs`) pins all three and is red. Neither the test nor the seeds were edited.

| Seed | Before | After |
|---|---|---|
| `crash-mpf-fields-joined-stray` | `Unstrippable { TooManyMpfImages, 507 }` | `Unstrippable { ChunkPastEnd, 848 }` |
| `crash-entries-joined-stray` | `VerifyFailed { Entries }` | `Unstrippable { ChunkPastEnd, 977 }` |
| `crash-kept-offset-array-nothing-to-edit` | `Ok`, unchanged | `Unstrippable { ChunkPastEnd, 216 }` |

So all three no longer reach the code they were kept for. In a scratch copy, replacing each cut segment
with a lone `FF` gave the old results again (what was done to `joined_stray_bytes_input`). That is one
option; it was not applied.

The golden strips each seed without its first byte under the five presets, and there
`crash-kept-offset-array-nothing-to-edit` also changes: under `AllPii` from `Uneditable { ThumbnailNotLocated, 94 }`,
not from `Ok` as the spec says every change must be (the other four presets: `Ok` to `ChunkPastEnd`, 216).
No other existing `rewrite_*` seed changes under the golden's reading. The two new seeds do, as meant.
Outside the golden, `jpeg_segments/app1-past-eof` and `audit/jpeg-app1-past-eof` go from `Ok` to
`ChunkPastEnd` at 2 under all five presets; no test pins either.

**Full suite** at `f4294bcb`, oracle and CLI FS required, 4 targets failed:
- `fuzz_layout`, 1 test: the block above.
- `strip_digests`, 1: not blessed yet.
- `strip_write_oracle`, 5: `every_fixture_has_a_record_with_the_expected_sections`, `records_replay_and_bind_to_todays_output_bytes`,
  `records_reproduce_live` and the differential name `joracle-jpeg-truncated-mid-app1` (expected);
  `red_when_bytes_are_left_in_where_exiftool_stops_early` also fails and was not analysed.
- `lossless_decode`, `every_lossy_decode_is_marked`: `tests/support/matrix_records.rs:382` has a lossy decode
  without `lossy-ok:`. Not from this spec: the file was last changed by `3dee556e` (SPEC-093), on the base branch.

**Evidence so far.**
- AC1, AC2, AC4, AC5: the four tests in `tests/strip.rs` pass with the rule; AC1, AC2's control and AC5 were red without it
  (`a_jpeg_cut_elsewhere_still_strips` first failed on a wrong expectation of mine, JFIF kept; AC2 and AC4 pass either way).
- AC3: `no_cut_jpeg_keeps_its_metadata`, rule off: 122,673 cuts, 121,452 `Ok`, 81,720 holding a marker in 79 fixtures.
  Rule on: passes in the full suite (counts not captured).
- AC6: passes (75,155 cut seeds at the red commit). Harness rule off with the library rule on: both new
  `fuzz_layout` tests fail (the harness failed on a cut of all 1101 seeds then present in that run's list).
- `REWRITE_SEEDS` 1101 to 1103 and the `- 2` in `seed_count_is_pinned`: follows from the two named seeds.

### Second run, after `7009afeb`

The three crash seeds are pinned and have their variants: `ChunkPastEnd` at 848, 977 and 216 for the
originals; `TooManyMpfImages` at 507, `VerifyFailed { Entries }` and `Ok` unchanged for the variants.
`REWRITE_SEEDS` is 1106. `fuzz_layout`: 125 pass, 1 fails.

**The new block.** The same test ends with a loop that asks, for the XMP removal on
`joined_stray_bytes_input`, which `VerifyFailed` checks the `VerifyAllowed` guard excuses. The earlier
failure hid it. Expected: `mpf-fields`, `walk`, `entries` excused; `preview`, `kept`, `scan`, `scrubbed`,
`idempotent` not. Now all are excused (`preview` is the first to fail).

Cause: the removal makes a segment past the end, so the harness's second prediction is a refusal, and
`predicted_output_breaks` answers true for any refusal, which excuses every check. So the guard is now
blind on every input of this shape, not only in this test.

Two options, neither applied:
1. Keep the harness; change the five `false` to `true`. The guard stays wide for this shape.
2. In `predicted_output_breaks`, let a past-end re-prediction excuse only `idempotent`
   (`Pred::Unstrippable("past-end", _) => check == "idempotent"`, with `check` passed in), and change the
   one expectation for `idempotent` to `true`. Tried temporarily and restored: `fuzz_layout` then fails only
   on that one expectation, cut seeds included. Recommended.

A third probe (a past-end re-prediction excuses nothing) failed on `idempotent` refusals only, so the
excuse for `idempotent` is needed.

Golden bless, the SPEC-092 re-record, documents, step 6, both fuzz runs and the gates are still not done.

### Cost self-report

- **Tokens (total):** null; the orchestrator fills it from the harness report
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** harness report

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - The AC3 markers are `Exif\0\0`, `CANARY`, `SERIAL`, `Diamond`; no fixture holds `Canon`.
- **Follow-up work identified:**
  - The `lossy-ok:` mark in `tests/support/matrix_records.rs` (SPEC-093).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The spec's list of pins came from a prototype run that did not show the three crash seeds, which one test checks in sequence.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — What to do with a verbatim crash seed whose bytes a new refusal now catches first.

3. **If you did this task again, what would you do differently?**
   — Compare every seed's result under its own policy, old and new, before writing any code.
