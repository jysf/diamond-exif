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
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-6         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 323939               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 129
  branch: spec/refuse-cut-jpeg
  pr: null
  completed_at: 2027-01-02               # YYYY-MM-DD
  notes: "From the task-notification usage of three runs of one agent. The token figure is cumulative, so the last one is recorded: 323939 subagent tokens (243504 after run 1, 269584 after run 2). The time is per run, so it is summed: 1881570 + 132697 + 5669855 = 7684122 ms (128.1 min, rounded up to 129; about 45 min of it is fuzzing). Stopped twice on expectations the spec did not name; the spec was amended both times."
  synced_at: 2027-01-02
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

- **Branch / PR:** `spec/refuse-cut-jpeg` (the draft PR already open; not marked ready)
- **Completed at:** 2027-01-02
- **All acceptance criteria met?** Yes. One test in the full suite is red for a reason outside this spec (below).

**Stopped twice.** (1) Three verbatim crash seeds and their pins changed; spec amended in `7009afeb`.
(2) The harness excused every `VerifyFailed` check on the joined case; spec amended in `d111c5b1`.

| AC | Evidence |
|---|---|
| AC1 | `a_jpeg_cut_inside_a_segment_is_refused`, six policies |
| AC2 | `a_jpeg_cut_elsewhere_still_strips` |
| AC3 | `no_cut_jpeg_keeps_its_metadata`. Rule on: 122,673 cuts, 24,631 `Ok`, none holds a marker. Rule off: 121,452 `Ok`, 81,720 holding a marker in 79 fixtures |
| AC4 | `an_earlier_bad_length_is_reported_first` |
| AC5 | `a_removal_that_makes_a_segment_past_the_end_is_refused`, `rewrite_jpeg_harness_accepts_the_refusal_of_joined_fill_and_stray_bytes` |
| AC6 | `rewrite_jpeg_harness_holds_on_cut_seeds`; red with the harness rule off |
| AC7 | Below |
| AC8 | Below |
| AC9 | `src/` differs only in `write/jpeg.rs` and `write/mod.rs` |

**Step 6, one rule off at a time** (`strip`, `strip_digests`, `fuzz_layout`, `strip_write_oracle`; all restored):
- Library rule off: AC1, AC5, `no_cut_jpeg_keeps_its_metadata`, the golden, four record tests and six `fuzz_layout` tests.
- `len > 4` widened to all lengths: `a_jpeg_cut_elsewhere_still_strips`, AC5, the golden, four `fuzz_layout` tests.
- Harness rule off: six `fuzz_layout` tests, `rewrite_jpeg_harness_holds_on_cut_seeds` among them.
- Offset moved by one: AC1, the golden, five `fuzz_layout` tests.
- Narrow excuse widened to every check: `a_removal_that_joins_stray_bytes_into_a_marker_is_refused_and_excused_exactly` only.

**Fuzz** (`nightly-2026-07-11`, scratch corpus first, committed seeds second; no crash): `rewrite_jpeg`
1,619,503 runs in 1801 s. 61 s each: `tiff_ifd` 1,382,041; `jpeg_segments` 159,742; `rewrite_tiff` 284,088;
`rewrite_png` 628,032; `rewrite_webp` 755,794; `exif_block` 227,438; `audit` 119,970; `audit_render` 27,275;
`cli_args` 1,804,802; `png_chunks` 1,487,971; `webp_riff` 2,131,524; `heic_boxes` 71,948.

**Gates:** `cargo fmt --check` and `rustfmt` on `fuzz/shared`, clippy (stable, all targets and features),
`just api-check` (no new snapshot), `just lint-fuzz`, `just validate`, `./scripts/gate-audit.sh`: pass.
Full suite with the oracle and CLI FS required: 2648 passed, 1 failed, 37 ignored. The failure is
`lossless_decode::every_lossy_decode_is_marked` (`tests/support/matrix_records.rs:382`), a SPEC-093 fault
to be fixed on `spec/oracle-matrix`.

**Changed results (AC8), library before and after.**

Golden, which strips each seed without its first byte (5 lines blessed). No other `rewrite_*` seed's result changed.

| Seed | Presets | Before | After |
|---|---|---|---|
| `crash-kept-offset-array-nothing-to-edit` | Gps, GpsAndDevice, All, Everything | `Ok` | `ChunkPastEnd`, 216 |
| `crash-kept-offset-array-nothing-to-edit` | AllPii | `Uneditable { ThumbnailNotLocated, 94 }` | `ChunkPastEnd`, 216 |
| `everything-spec095-cut-inside-exif` (new) | all five | `Ok` | `ChunkPastEnd`, 2 |
| `everything-spec095-joined-past-end` (new) | AllPii, All, Everything | `Ok` | `VerifyFailed { Idempotent }` |

The last one has no segment past its end in the input, so it is not a case of the golden rule; it is AC5's.

Under each seed's own policy: `crash-mpf-fields-joined-stray` `TooManyMpfImages` 507 to `ChunkPastEnd` 848;
`crash-entries-joined-stray` `VerifyFailed { Entries }` to `ChunkPastEnd` 977;
`crash-kept-offset-array-nothing-to-edit` `Ok` to `ChunkPastEnd` 216. The three `-lone-ff` variants give the old results.
`mask0040-joined-stray-bytes` changed bytes (ends in a lone `FF`).

Not pinned by a test: `jpeg_segments/app1-past-eof` and `audit/jpeg-app1-past-eof`, `Ok` to `ChunkPastEnd` 2
under all five presets.

Record: only `exiftool-write/joracle-jpeg-truncated-mid-app1.txt` changed; it lost its `everything` and `gps`
sections. Its two pins, its `structural_output` arm and `MID_APP1_TIFF` are removed.

| Count | Before | After |
|---|---|---|
| `REWRITE_SEEDS` | 1101 | 1106 |
| `seed_count_is_pinned`, entry-seed subtrahend | 188 + 6 + 56 | 188 + 6 + 56 + 2 |
| JPEG pairs "only exiftool refuses" | 16 | 14 |
| JPEG pairs "both refuse" | 9 | 11 |
| "both refuse" in the comment on `checked` | 11 | 13 |
| sections checked against today's output | 236 | 234 |
| outputs judged by bytes (`Everything`, `Gps`) | [8, 7] | [7, 6] |
| `VerifyAllowed` excuses `idempotent` (strictness test) | false | true |

No expectation was changed under the "one more" allowance.

### Cost self-report

- **Tokens (total):** null; the orchestrator fills it from the harness report
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** harness report

### Drift and new artifacts

- **New decisions emitted:** none (the DEC-013 amendment was written at design)
- **Deviations from spec:**
  - The AC3 markers are `Exif\0\0`, `CANARY`, `SERIAL`, `Diamond`; no fixture holds `Canon`.
- **Follow-up work identified:**
  - The `lossy-ok:` mark in `tests/support/matrix_records.rs` (SPEC-093).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The list of pins came from a prototype run that stopped at each test's first failing assertion, so the crash seeds and the strictness loop were not on it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — What to do with a verbatim crash seed whose bytes a new refusal now catches first.

3. **If you did this task again, what would you do differently?**
   — Compare every seed's result under its own policy, old and new, before writing any code.
