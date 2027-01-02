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
  id: HANDOFF-268
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2027-01-02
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
  agent: claude-opus-5-6           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/refuse-cut-jpeg
  pr: 144
  completed_at: 2027-01-02               # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are left null for the orchestrator to fill from the harness report."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-268: Refuse a JPEG cut off inside a segment (SPEC-095) (verify, round 2)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-095's second verify to an independent Opus subagent. You did not design, build or review it before. Return exactly one verdict: ✅ approved, ⚠ punch list, or ❌ rejected.

`strip` now refuses a JPEG that ends inside a segment, and the fuzz harness predicts it. HANDOFF-267 approved the library rule and the harness, and returned one required item: two committed crash inputs are now refused before the case they were kept for, so a harness fault that once stopped a 24 h run was no longer caught. The architect fixed that, and nobody else has reviewed the fix. After the merge a 25-hour fuzz run starts on this code.

- **Worktree:** `/private/tmp/claude-501/s/621862471984/scratchpad/wt-trunc`, branch `spec/refuse-cut-jpeg`, draft PR 144, stacked on `spec/oracle-matrix` (PR 143, approved). Use absolute paths; never `cd` to the main repository or to `.claude/worktrees/musing-wilson-037125`. Change nothing in the worktree but this handoff; experiment in a copy under your scratch directory.
- **Read first:** `AGENTS.md`; the whole spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-095-refuse-a-jpeg-cut-off-inside-a-segment.md`, with "Changed at build / verify"; HANDOFF-267's handback; then the fix, `git diff a2f57ea8..HEAD`, and the whole change, `git diff origin/spec/oracle-matrix...HEAD`.

## What to check

1. **The punch list is closed.** Take the kept-image excuse out of the harness, and `0xC614` out of its tag table, one at a time: the tests named in the spec go red for that reason. Each variant gives the result its original gave with the old library (`origin/spec/oracle-matrix`), under its own policy.
2. **Nothing else lost its case.** This is the kind of gap that was missed twice, so look for a third. Find every test, in any file under `tests/`, and every seed in every `fuzz/seeds/` directory, that reaches the new refusal or the `Idempotent` one it causes, for example by logging each time the library's new arm is taken. For each, say whether the test still tests what its name and comment say.
3. **The guard.** `past_end_regressions_keep_their_case_in_a_variant` leaves out inputs that are not JPEGs. Is that right for the one it leaves out?
4. **The library rule and the harness**, once, with your own eyes: `refuse_untrusted_walk`, the three places in `src/jpeg/mod.rs` that record `Truncated`, and `predicted_output_breaks`. HANDOFF-267 did this at length with 655,824 strips and 20 minutes of fuzzing. Do not repeat that; try what it did not.
5. **The documents** changed since `a2f57ea8`: the spec, `docs/fuzzing.md`, and the new question in `guidance/questions.yaml` say no more than is known.
6. **Gates:** `cargo fmt --check`; clippy as the environment says; `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast --test strip --test strip_digests --test strip_write_oracle --test fuzz_layout --test lossless_decode`; `just validate`; `./scripts/gate-audit.sh`. Not the full suite: CI runs it once PR 144 points at `main`.

A finding on the punch list names the file and line, what is wrong, and how you know. Separate what must change from what may. Check that your runner really runs the tests: a fault that turns nothing red may be a test that did not run.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`. For the clippy call, `cargo +stable` overrides it.
- The shell is zsh on macOS: no `timeout`, and BSD `grep` has no `-P`. Use `rtk proxy grep` if `grep` output looks shortened.
- ExifTool 13.55 is installed. It is run as a separate process; never read or copy its source.
- Fuzzing: `cargo +nightly-2026-07-11 fuzz run <target> <scratch corpus dir> fuzz/seeds/<target> -- -max_total_time=<s>`. **The first directory must be a new one under your scratch directory**: libFuzzer writes to it. Read `app.just` for how the smoke recipe sets the path. Fuzz in your copy, not in the worktree.
- Scratch files go under `/private/tmp/claude-501/spec095-verify2/`. One cargo command at a time.

## Out of Scope

- Fixing anything, dispatching a workflow, pushing any other branch or a tag, opening, readying or merging a PR.
- `decisions/INDEX.md`, `fuzz/Cargo.lock`, a bare `git stash`, and stopping any process you did not start. Stop every process you start.

Fill in the handback here, commit it as `docs(spec-095): HANDOFF-268 verify`, and push. End the commit with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line naming the model you ran as. Leave `tokens_total` and `duration_minutes` null; the orchestrator fills them from the harness report.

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

- **Branch / PR:** `spec/refuse-cut-jpeg`, draft PR 144
- **Completed at:** 2027-01-02
- **All acceptance criteria met?** Yes. I did not repeat AC7's 30-minute run or the 60 s of the other 12 targets.
- **Verdict:** ✅ APPROVED (at `f3e632c4`)

HANDOFF-267's item is closed. I looked for a third lost case and found none.

**Must change:** nothing.

**May change**

1. `tests/strip_digests.rs:10` and `:16`: the comment says the golden file "was blessed once from the writer as it was before SPEC-044" and "Do not re-bless it". It was blessed a second time here (`5efd401d`), as the spec allows, so the comment is no longer true. One sentence that names SPEC-095 fixes it.
2. `tests/strip_write_oracle.rs:1065`, `no_cut_jpeg_keeps_its_metadata`, is slow: 236 s alone on this 14-core machine, in a debug build, for 122,673 cuts. It used one core throughout, so one large fixture sets the time and more cores do not help. The other 46 tests of that file take 8 s. `ci.yml` runs the whole suite in four jobs (`test`, `test-macos`, `test-windows`, `msrv`). I have no CI time for it, because CI has not run on this branch.
3. `fuzz/shared/rewrite_invariants.rs`, `predicted_output_breaks`: taking out the excuse for the scan region, kept findings, leftover findings, a second prediction that has edits, or any other second refusal turns no `fuzz_layout` test red. The same holds for the `MpfUnderflow` arm of `VerifyAllowed`. This was so at the base too, so it is not this change's fault.

**What I checked**

| Check | My evidence |
|---|---|
| 1. Kept-image excuse out | Two `fuzz_layout` tests fail: `past_end_regressions_keep_their_case_in_a_variant` and `verify_allowed_excuses_a_scrub_inside_a_kept_image` |
| 1. `0xC614` out of `ncat` | Two fail: `past_end_regressions_...` and `typed_tag_tables_match_the_library_on_every_id` |
| 1. Variants | For all five inputs, the variant in the new library gives what the original gave in the old one under its own policy: same error, or same records and bytes up to the cut. Under 39 policies, four of the five match everywhere. `crash-entries-joined-stray` differs in 8 (`All`, `Everything` and six masks): `Ok` before, `VerifyFailed { Idempotent }` now. That is the joined case, and right |
| 2. Tests that reach the refusal | I logged each time the new arm is taken, over the full suite (all green). Table below |
| 2. Seeds | Every file in `fuzz/seeds/`, `fuzz/regressions/` and `tests/fixtures/` that holds a JPEG, old library against new, under its own policy, the presets, each single category and none. Eight existing files changed: the five crash inputs, `mask0040-joined-stray-bytes` (the input itself changed), and `app1-past-eof` with its copy `audit/jpeg-app1-past-eof`. Those last two belong to targets that do not call `strip` |
| 2. Harness faults, base against here | 18 faults in the harness, each run on both sides. Each one that turned a `fuzz_layout` test red at `bdca5e2a` still does |
| 3. The guard | Right. `crash-105c67ba7ef1...` starts `BRIFF`: one policy byte (read as `All`), then a WebP. Its case is that the harness must skip a WebP, and the result is the same in both libraries. With WebP added to `models`, its replay still fails |
| 4. Library rule | Read by eye, then 7,147,070 random JPEGs built from fill, stray bytes, standalone markers, bad lengths, seed segments and counts at both caps, in old and new library, with my own walk as the judge. 2,857,230 were refused, each at the offset my walk gives. 1,247 became `Idempotent`, each with an old output that ends in a segment past the end. All others gave the same result as before. No `Ok` output walks past its end |
| 4. Harness | `check_input` on all of those: no failure |
| 4. CHANGELOG's advice | Cutting at the reported offset never gives `ChunkPastEnd` again. About one in nine of these hostile files is then refused for another reason |
| 4. Fuzz | All 13 targets build. `rewrite_jpeg` from the seeds and the crash inputs: 316,062 runs in 241 s, no crash |
| 5. Documents | The spec's new section, `docs/fuzzing.md` and the JPEG-LS question match what I measured or what HANDOFF-267 reports, and claim no more |
| 6. Gates | `cargo fmt --check`, clippy, `just lint-fuzz`, `just validate`, `gate-audit.sh`: pass. The five test files: 290 passed, 1 ignored, oracle required. The seed generator leaves the tree clean |

**Tests that reach the new refusal, or the `Idempotent` one it causes**

| Test | Still tests its case? |
|---|---|
| `strip`: `a_jpeg_cut_inside_a_segment_is_refused`, `a_removal_that_makes_a_segment_past_the_end_is_refused` | Yes, written for it |
| `strip`: `no_fixture_or_seed_gives_verify_failed` | Yes. The two `app1-past-eof` seeds reach it; they were `Ok` and unchanged before |
| `strip_digests`: `strip_output_and_records_match_the_golden_digests` | Yes, and it pins the refusals |
| `strip_write_oracle`: `no_cut_jpeg_keeps_its_metadata` | Yes, written for it |
| `strip_write_oracle`: `records_replay_and_bind_to_todays_output_bytes`, `every_fixture_has_a_record_with_the_expected_sections` | Yes. Only `joracle-jpeg-truncated-mid-app1`, as the spec says |
| `fuzz_layout`: `rewrite_jpeg_harness_holds_on_cut_seeds`, `rewrite_jpeg_harness_accepts_the_refusal_of_joined_fill_and_stray_bytes` | Yes, written for it |
| `fuzz_layout`: `a_removal_that_joins_stray_bytes_into_a_marker_is_refused_and_excused_exactly` | Yes. It pins the refusals and tests the old cases on the variants |
| `fuzz_layout`: `past_end_regressions_keep_their_case_in_a_variant` | Yes, written for it |
| `fuzz_layout`: `fuzz_regressions_replay_through_their_harness` | Yes for its name. Two of its files no longer reach their old case; the test above does that |
| `fuzz_layout`: `rewrite_jpeg_harness_holds_on_every_seed_including_the_entry_seeds` | Yes. The three crash seeds are refused early, and their variants are seeds too |
| `fuzz_layout`: `entry_seeds_are_committed_and_cover_every_fixture_leak_input_and_policy_family` | Yes. The three crash seeds only pass through its count of `Ok` and `Uneditable` |

### Cost self-report

- **Tokens (total):** null; the orchestrator fills it from the harness report
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** harness report

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none. All experiments ran in copies under `/private/tmp/claude-501/spec095-verify2/`. The gates ran in a clean clone at `f3e632c4`, not in the worktree.
- **Follow-up work identified:** tests for the harness excuses in "May change" 3, if wanted.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run the same harness faults on the base and the branch first. It answers "did any test lose its case" directly.
