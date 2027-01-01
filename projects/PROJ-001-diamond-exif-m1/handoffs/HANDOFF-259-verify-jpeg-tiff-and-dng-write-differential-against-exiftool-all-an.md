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
  id: HANDOFF-259
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-6           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/jpeg-tiff-write-differential
  pr: 142
  completed_at: 2027-01-01               # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are left null for the orchestrator, as the handoff asks."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-259: JPEG, TIFF and DNG write differential against ExifTool's own writer (SPEC-092) (verify, round 3)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-092 to a third independent Opus subagent (verifier) for **verify**. Two verifiers returned punch lists (HANDOFF-257, HANDOFF-258); the architect fixed the second in `fd2f5e04`. You wrote none of it. Return exactly one verdict:
- ✅ **approved**;
- ⚠ **punch list**: numbered, each with file:line and what would make it pass;
- ❌ **rejected**: the design is wrong, and why.

The M1 matrix will cite this test as evidence that our JPEG, TIFF and DNG strip is right. **The defect that matters most is metadata left in our output that this test passes and DEC-023 does not list as unseen.**

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`, branch `spec/jpeg-tiff-write-differential`, draft PR jysf/diamond-exif#142. The fix to review is `fd2f5e04` alone.
- **Read first, in order:** `AGENTS.md`; the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-092-jpeg-tiff-and-dng-write-differential-against-exiftool-all-an.md`; `decisions/DEC-023-png-and-webp-write-parity-judge-differential-and-exit-codes.md`, the amendment of 2027-01-01; the `## Handback` of HANDOFF-258; `git show fd2f5e04`; then `check_alone`, `may_be_left`, `skipped_bytes` and `is_gps` in `tests/support/write_records.rs`.

## What to check

1. **The four items of HANDOFF-258** are fixed. Repeat the library fault of item 1 (a whole Exif segment left in a JPEG without SOS, its TIFF byte-order bytes zeroed) on a fresh record, and the record edits.
2. **The warning rules.** Can metadata be left in behind `JPEG format error`, `Missing JPEG SOS` or a "Skipped unknown" warning, in a pair ExifTool refuses? Under `Everything` only the total of skipped bytes is compared, not where they are. Is leaving errors to `check_reads` sound?
3. **Mutations** of the code that `fd2f5e04` changed. Does the right test go red?
4. **The amendment's text and the addition to `preview-outside-ifd1-not-thumbnail`** in `guidance/questions.yaml` are true.
5. **Gates.** `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test strip_write_oracle --test strip_png_webp_oracle --test readme_claims`; `just validate`. Nothing under `src/` or `fuzz/`, nor `Cargo.toml` or `Cargo.lock`, changed. CI: read it once, for `ce602b46` and for the tip, with `gh run list --commit <full sha>`, and name the state of the Linux test and record jobs; do not poll.

You need not repeat what the earlier rounds passed and `fd2f5e04` did not touch. Two library findings are known and do not count against this build: a JPEG cut inside a segment (HANDOFF-257), and metadata inside a DNG preview (HANDOFF-258).

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`.
- zsh on macOS: no `timeout`; BSD `grep` has no `-P`; use `rtk proxy grep` if output looks shortened.
- ExifTool 13.55 is installed; run it, never read or copy its source.
- Run independent checks in parallel, but one cargo command at a time. Scratch files and worktrees go under `/private/tmp/claude-501/spec092-verify3/`.

## Out of Scope

- Fixing anything: report it. Change no file in the main worktree except this handoff.
- Dispatching a workflow, pushing any other branch or a tag, merging, marking the PR ready, spawning agents, bare `git stash`, and stopping a process you did not start.
- Remove only the scratch worktree you made.

Fill in the handback here, commit it as `docs(spec-092): HANDOFF-259 verify`, and push. End the commit with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line naming the model you ran as. Leave `tokens_total` and `duration_minutes` null; the orchestrator fills them from the harness report.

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

- **Branch / PR:** `spec/jpeg-tiff-write-differential`, https://github.com/jysf/diamond-exif/pull/142 (draft, untouched)
- **Completed at:** 2027-01-01
- **Verdict:** ⚠ **PUNCH LIST**, at `1f88bdf8b777202374c1c4d790a7f45400027599` (the code is that of `fd2f5e04`). One Medium, one Low. No output of today's 139 fixtures is shown to leak anything new.
- **All acceptance criteria met?** AC1 to AC7 pass as written. Item 1 is about `check_alone` and the amendment's claim for it.

### Punch list

1. **Medium. Metadata can still be left behind the two warnings on the list, and behind the pinned error, and DEC-023 does not say so.** `tests/support/write_records.rs:660` (`LEFT_WARNINGS`, whose comment says "with no metadata behind them"), `:709` (`check_alone` drops errors) and `:396` (`check_reads` asks only whether the pinned error is there); `decisions/DEC-023-*.md:213`.
   - **Behind `JPEG format error`.** Fault: under `Everything`, a JPEG without SOS keeps its whole Exif segment with the two length bytes zeroed. Fresh records: `joracle-jpeg-exif-eoi-no-sos` 4 to 348 bytes, `joracle-jpeg-truncated-between-app1-and-sos` 71 to 415, make and model included. ExifTool prints only `JPEG format error`, which the input has too. `judge_fixture` and `check_reads` report nothing for either. (Two other fixtures go red, only because they are pinned in `READ_FAILS`.)
   - **Behind `File format error`.** Fault: a comment that follows stray bytes is not removed. `joracle-jpeg-stray-bytes` under `Everything` goes from 19 to 25 bytes and holds the comment `ho`. Nothing is reported. In the same way `joracle-jpeg-exif-then-com-at-eof` can keep its comment's text (2 to 6 bytes).
   - **The cover the DEC names does not see the first two.** With each fault on, all of `tests/strip.rs` (106), `tests/strip_oracle.rs` (50) and the library's own tests (489) pass: they do not use these fixtures. So the table row "Bytes ExifTool does not print" does not cover it. In the whole suite the comment fault is red only in `records_replay_and_bind_to_todays_output_bytes` and `records_reproduce_live`, which a re-record clears; the Exif fault also in `tests/strip_digests.rs`, which pins output digests of the fuzz seeds and is not named as a cover. I skipped the writer's self-check where a fault fired, as it may share a fault.
   - **Passes when** these outputs are judged by their bytes, not by their reading. Only eight `everything` outputs read with one of these three messages, so a pinned or computed expected output for each would do, with a red test. `joracle-jpeg-truncated-mid-app1` is among them and keeps its cut segment: that is the known library finding, so pin it as such. Or, at the least, the DEC's table gets this row with "nothing" as its cover, and line 213 and the comment at `:660` stop implying that a warning always shows.
2. **Low. Two conditions of the new warning rules can be opened with every test green.** `tests/support/write_records.rs:679` and `:739`.
   - `LEFT_WARNINGS` matched by substring instead of by the whole value.
   - Any warning, not only a skipped-bytes one, excused from "the input does not print it" under `all`. So a strip that newly causes `JPEG format error` is not shown red.
   - **Passes when** the table test has a longer warning that contains a listed one, and a red test adds `JPEG format error` to `everything` of `jshape-missing-eoi` only.

### Answers to the handoff's questions

- **Item 1 of HANDOFF-258, repeated:** fixed. With the byte-order bytes zeroed, both `joracle-jpeg-exif-eoi-no-sos` and `joracle-jpeg-truncated-between-app1-and-sos` are red on fresh records (`Malformed APP1 EXIF segment`). Items 2 and 4 are fixed in the DEC; item 3 has its table test, and each widening HANDOFF-258 listed is now red.
- **"Skipped unknown" and the total.** Sound today. No `everything` pair that ExifTool refuses has such a warning in its input, so any skipped byte is red; `jshape-missing-sos` keeping 18 bytes of a payload is caught. `jshape-fill-bytes` has the exact warning pinned. In principle a payload could take the place of fill bytes of the same length.
- **Errors left to `check_reads`:** not sound for the pinned failures (item 1). Sound elsewhere: any other error is red.
- **The amendment and the question:** apart from item 1, true. The preview of the crafted DNG of HANDOFF-258 does hold a make and a GPS position. I did not repeat the CLI run.

### Mutations tried (every test but `records_reproduce_live`)

| Mutated | Red | Survived |
|---|---|---|
| `LEFT_WARNINGS` | an entry swapped or dropped; any warning; warnings in a TIFF; errors | item 2, substring |
| `skipped_bytes` | not allowed at all; any `[minor]` text | its group and tag checks (harmless: no other line has that text) |
| the total | off; `>=`; count or maximum for the sum | none |
| the `continue` for skipped bytes | removed | any warning (item 2); also for `gps` (equivalent: the lost line is reported) |
| `is_gps` | no warning; any warning | its tag check (harmless: errors are dropped before) |
| the error filter | drops warnings too; off | none |
| other lists | any `Composite`, `JFIF` or `Adobe`; image IFD or W3 tags in a JPEG; `Artist` listed | `Software` listed (the table names four of the identity tags) |

### Gates

- All pass: `cargo fmt --check`; clippy with `-D warnings`; the three named test files with the oracle required (45, 56 and 12 tests); `just validate`. Nothing changed under `src/`, `fuzz/`, `Cargo.toml` or `Cargo.lock`.
- **CI, read once.** `ce602b46`: every job succeeded, including "test (with pinned ExifTool, oracle REQUIRED)" on Linux and "oracle records are reproducible", so reproduction on Linux is confirmed for the records, which have not changed since. `1f88bdf8`: both of those jobs were still in progress; no job had failed.

### Cost self-report

- **Tokens (total):** null; the orchestrator fills it from the harness report.
- **Estimated USD:** null
- **Duration (minutes):** null, the same.
- **Source of the number:** harness report (orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none.
- **Follow-up work identified:** none beyond the punch list.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The second question pointed straight at the main finding.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Start from the eight outputs ExifTool cannot read properly and ask what each byte is, before reading the rules.
