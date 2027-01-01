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
  id: HANDOFF-256
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2027-01-01
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-092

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
  status: completed                     # completed | blocked | rejected
  agent: claude-sonnet-5-6                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/jpeg-tiff-write-differential
  pr: 142
  completed_at: 2027-01-01               # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are left null: the orchestrator fills them from the harness report"                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-256: JPEG, TIFF and DNG write differential against ExifTool's own writer (SPEC-092) (build)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-092 to a Sonnet subagent (implementer) for **build**.

PNG and WebP strip output is already compared with what ExifTool itself writes for the same operation. You add the same comparison for JPEG, TIFF and DNG: test code, 139 committed records, and a pinned table of differences. The danger is a comparison that passes without comparing, so each rule has to be seen to fail. Nothing under `src/` or `fuzz/` changes.

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`. Use absolute paths; never `cd` to the main repository.
- **Branch:** `spec/jpeg-tiff-write-differential`, already checked out. A draft PR is open. Do not open another, and do not mark it ready.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-092-jpeg-tiff-and-dng-write-differential-against-exiftool-all-an.md`. Outputs, Acceptance Criteria and Failing Tests are binding;
  3. `decisions/DEC-023-png-and-webp-write-parity-judge-differential-and-exit-codes.md`: rules 1, 4 and 5, and the amendment of 2027-01-01. It is written; do not edit it;
  4. `tests/strip_png_webp_oracle.rs` from "AC5: the differential" to the end of AC6, and `tests/support/i3_records.rs` up to the carriers section;
  5. `guidance/toolchain-brief.md`.

## Work order

1. **Move the write runner** to `tests/support/exiftool_write.rs`. Every file that includes `i3_records.rs` by `#[path]` needs the new module too. Run `cargo test --test strip_png_webp_oracle` and the other tests that include it. Commit: `test(spec-092): one shared ExifTool write runner`.
2. **Red.** Add `write_shapes.rs`, the types and signatures of `write_records.rs`, and the whole of `tests/strip_write_oracle.rs`, with no records and with the comparator, payload substitution and classes as stubs. Record what fails and its message. Commit: `test(spec-092): red: ...`.
3. **Green.** The records code, then `just oracle-record` (only the 139 new files may appear; `git status --porcelain -- tests/oracle-fixtures/` must show nothing else), then the pins generated from the records, then the checks. Commit: `test(spec-092): ...`.
4. **Compare your counts with the spec's table and the class counts.** If one differs, stop and report it with the fixture names. Do not change a count, a class or a pin to fit.
5. **Docs:** the README row and the CHANGELOG entry. `cargo test --test readme_claims` checks the first. Commit: `docs(spec-092): ...`.
6. **Show each rule can fail.** Disable, one at a time, each rule of the comparator (read check, `BothUnread`, pins equal, stale pins, the class rule, W3's closed list, the input rule of AC5, the digest, the payload substitution) and record which test goes red. Restore each time; commit none of this. A rule that can be disabled with nothing going red needs a test.
7. **Gates.** `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test strip_write_oracle --test strip_png_webp_oracle --test strip_oracle --test strip_tiff_oracle --test readme_claims --test crate_policy`; any other test that includes a file you changed; `just validate`; `./scripts/gate-audit.sh`. One cargo command at a time. Do not run the full suite; CI runs it. Say how long `strip_write_oracle` takes, live and replay.
8. Fill in the handback, commit it as `docs(spec-092): HANDOFF-256 build handback`, and push the branch.

The architect's measurement is in `/private/tmp/claude-501/s/621862471984/scratchpad/m1diff/`: `out3/` holds every input, both outputs and our refusals, and `diff2.py` and `cls.py` classify them. Read only. Use it to find the cause of a count that differs, not as a source for the pins.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`. For the clippy call, `cargo +stable` overrides it.
- The shell is zsh on macOS: no `timeout`, and BSD `grep` has no `-P`. Use `rtk proxy grep` if `grep` output looks shortened.
- ExifTool 13.55 is installed. It is run as a separate process; never read or copy its source.
- Scratch files go under `/private/tmp/claude-501/spec092-build/`.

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

- **Branch / PR:** `spec/jpeg-tiff-write-differential`, https://github.com/jysf/diamond-exif/pull/142 (draft, left as it was)
- **Completed at:** 2027-01-01
- **All acceptance criteria met?** yes
- **For `verify`:** not applicable (build).

**Counts: every one matched the spec.** Per family (JPEG, TIFF and DNG): same
101, 35; neither readable 1, 0; different 39, 37; only ExifTool refuses 16, 7;
only we refuse 14, 17; both refuse 9, 2. Pairs per class: W1 36, W2 37, W3 9,
W4 2, W5 2. No line without a class, none that the input does not print outside
W4. `just oracle-record` added the 139 files and changed no other record.

**Each rule disabled in turn** (in `tests/support/write_records.rs`, restored
after each, none committed), with the tests that went red:

| Disabled | Red |
|---|---|
| read check | `red_when_a_pinned_read_failure_reads`, `red_when_an_unread_output_is_not_pinned` |
| read check: pinned section must say the error | `red_when_a_pinned_read_failure_reads` |
| read check: pinned section must have a reading | `red_when_a_pinned_read_failure_reads` |
| `BothUnread` | the differential, `red_when_only_one_side_is_a_pinned_read_failure` |
| `BothUnread` on either side alone | `red_when_only_one_side_is_a_pinned_read_failure` |
| pins equal: unpinned lines | `red_when_a_comment_is_left_in`, `red_when_a_gps_tag_is_left_in`, `red_when_a_strip_payload_changes`, `red_when_an_outcome_is_not_the_pinned_one` |
| pins equal: refusal detail | `red_when_an_outcome_is_not_the_pinned_one` |
| stale: lines of a pair that still differs | `red_on_a_stale_pin` (nothing went red at first; the case was added) |
| stale: pin on a pair that agrees | `red_on_a_stale_pin` |
| stale: refusal pin on a differing pair, or wrong refusal pin | `red_when_an_outcome_is_not_the_pinned_one` |
| stale: pin that names no pair | `red_when_a_pin_names_no_pair` |
| class rule | `red_when_a_kept_exif_tag_is_not_on_the_w3_list` |
| W3 closed list | the same, and `classes_refuse_each_condition_they_name` |
| AC5 input rule | `red_when_a_line_is_in_neither_the_pin_nor_the_input` |
| AC5 W4 exemption | the differential |
| digest | `red_when_an_output_digest_differs` |
| payload substitution | the differential, `payload_lines_follow_the_bytes_not_the_offset`, `records_reproduce_live` |

**Gates:** `cargo fmt --check`; `cargo +stable clippy --all-targets
--all-features -- -D warnings`; with `DIAMOND_EXIF_REQUIRE_ORACLE=1`,
`strip_write_oracle`, `strip_png_webp_oracle`, `strip_oracle`,
`strip_tiff_oracle`, `readme_claims`, `crate_policy`, `strip_png_live`,
`strip_webp_live`, `strip_png_sweep_live`, `png_mutation_oracle`,
`webp_mutation_oracle`, `passthrough_oracle`, `ci_layout`, `release_layout`,
`lossless_decode`; `just validate`; `./scripts/gate-audit.sh`. All passed. The
full suite was not run.

**Time of `strip_write_oracle`** (built binary, this host): replay about 1 s,
most of it the timeout tests of `tools.rs`; live about 7 to 8 s (the record of
139 fixtures on 8 threads).

### Cost self-report

- **Tokens (total):** null; the orchestrator fills it from the harness report.
- **Estimated USD:** null
- **Duration (minutes):** null, the same.
- **Source of the number:** harness report (orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - Tests beyond the spec's list, so each check can fail:
    `classes_refuse_each_condition_they_name`,
    `red_when_only_one_side_is_a_pinned_read_failure`,
    `red_when_an_outcome_is_not_the_pinned_one`,
    `red_when_a_pin_names_no_pair`.
  - `write_records::refusal_name` repeats `i3_records::variant_name` (the spec
    does not move it, and including `i3_records` would bring its fixtures).
  - The W2 rule accepts a bare `SubIFD` group: ExifTool prints the first SubIFD
    without a number (`tshape-dng-*`).
- **Follow-up work identified:** none. Nothing seen that looks like a fault in
  the library.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The red test for a GPS tag left in a TIFF needs a fixture ExifTool
   does not refuse under `-gps:all=`; the full-shape `texif` ones are refused
   for their maker notes.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run the disable-each-rule pass before writing the red tests' fixtures, so
   each arm of the stale-pin rule has its own case from the start.
