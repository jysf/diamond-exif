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
  id: HANDOFF-260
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
  completed_at: 2027-01-01         # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are left null for the orchestrator, as the handoff asks."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-260: JPEG, TIFF and DNG write differential against ExifTool's own writer (SPEC-092) (verify, round 4)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-092 to a fourth independent Opus subagent (verifier) for **verify**. Three verifiers returned punch lists (HANDOFF-257 to 259); the architect fixed the third in `f16fab01`. You wrote none of it. Return exactly one verdict:
- ✅ **approved**;
- ⚠ **punch list**: numbered, each with file:line and what would make it pass;
- ❌ **rejected**: the design is wrong, and why.

The M1 matrix will cite this test as evidence that our JPEG, TIFF and DNG strip is right. **The defect that matters most is metadata left in our output that this test passes and DEC-023 does not list as unseen.**

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`, branch `spec/jpeg-tiff-write-differential`, draft PR jysf/diamond-exif#142. The fix to review is `f16fab01` alone.
- **Read first, in order:** `AGENTS.md`; the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-092-jpeg-tiff-and-dng-write-differential-against-exiftool-all-an.md`; `decisions/DEC-023-png-and-webp-write-parity-judge-differential-and-exit-codes.md`, the amendment of 2027-01-01; the `## Handback` of HANDOFF-259; `git show f16fab01`; then `check_bytes`, `structural_output` and `stopped_early` in `tests/support/write_records.rs`.

## What to check

1. **Both items of HANDOFF-259** are fixed. Repeat its three library faults on fresh records (an Exif segment left with zeroed length bytes, twice; a comment left after stray bytes).
2. **The expected bytes.** Is each of the eight the right answer for its input, apart from `joracle-jpeg-truncated-mid-app1`, which pins a known fault and says so? Do none of the seven `Gps` inputs hold GPS data? Does any other output stop ExifTool early under another message?
3. **Mutations** of the code that `f16fab01` changed. Does the right test go red?
4. **The amendment's new text** is true.
5. **Gates.** `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test strip_write_oracle --test strip_png_webp_oracle --test readme_claims`; `just validate`. Nothing under `src/` or `fuzz/`, nor `Cargo.toml` or `Cargo.lock`, changed. CI: HANDOFF-259 confirmed Linux reproduction at `ce602b46`, and the records have not changed since. Read CI once for the tip with `gh run list --commit <full sha>`; do not poll.

You need not repeat what the earlier rounds passed and `f16fab01` did not touch. Two library findings are known and do not count against this build: a JPEG cut inside a segment (HANDOFF-257), and metadata inside a DNG preview (HANDOFF-258).

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`.
- zsh on macOS: no `timeout`; BSD `grep` has no `-P`; use `rtk proxy grep` if output looks shortened.
- ExifTool 13.55 is installed; run it, never read or copy its source.
- Run independent checks in parallel, but one cargo command at a time. Scratch files and worktrees go under `/private/tmp/claude-501/spec092-verify4/`.

## Out of Scope

- Fixing anything: report it. Change no file in the main worktree except this handoff.
- Dispatching a workflow, pushing any other branch or a tag, merging, marking the PR ready, spawning agents, bare `git stash`, and stopping a process you did not start.
- Remove only the scratch worktree you made.

Fill in the handback here, commit it as `docs(spec-092): HANDOFF-260 verify`, and push. End the commit with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line naming the model you ran as. Leave `tokens_total` and `duration_minutes` null; the orchestrator fills them from the harness report.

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
- **Verdict:** ⚠ **PUNCH LIST**, at `0cdcb62c` (the code is that of `f16fab01`). One Medium, two Low. No output of today's 139 fixtures is shown to leak anything new.
- **All acceptance criteria met?** AC1 to AC7 pass as written. Item 1 is about `check_alone`.

### Punch list

1. **Medium. `Everything` may leave `File:ExifByteOrder` in a JPEG, and that line can be all ExifTool prints of a whole Exif segment.** `tests/support/write_records.rs:622` (`LEFT_FILE`) and `:677` (`may_be_left`).
   - **Fault, in a scratch copy of the library:** under `Everything`, a JPEG cut inside its scan keeps its Exif segment with IFD0's table zeroed and its values not. `joracle-jpeg-truncated-mid-scan` goes from 13 to 357 bytes and holds the make, model, artist and dates as text. ExifTool prints `ExifByteOrder` and no warning.
   - **Nothing is red after a re-record:** `strip_write_oracle` (live tests included), `strip`, `strip_oracle`, `strip_digests` and the library's own tests all pass. The fault was added after the writer's self-check.
   - **Why only here.** Where ExifTool writes the file, the line is an unpinned difference. Here it refuses (no EOI), and ExifTool does not stop early in our output, so `check_bytes` does not run. DEC-023 lists "a deleted value that was not zeroed" as covered by `tests/strip.rs`, which does not use this fixture.
   - **Passes when** `ExifByteOrder` is allowed only in a TIFF, with a row in `what_everything_may_leave_is_a_closed_list`. No `everything` record of a JPEG has the line today. I tried it: every test passes, and the fault is then red.
2. **Low. `check_bytes` can be reduced to a length check with every test green.** `tests/support/write_records.rs:814`; the red test, `tests/strip_write_oracle.rs:832`, only adds bytes. Accepting a shorter output also survives.
   - **Passes when** the red test also changes one byte at the same length, and removes one.
3. **Low. The DEC's table does not say that a damaged segment before the scan can be silent.** `decisions/DEC-023-*.md:220`. An extended XMP segment left in `everything` of `joracle-jpeg-extended-xmp-pair`, with two bytes of its signature zeroed, changes no line. Damaged JUMBF and MPF segments can do the same. The kitchen-sink shapes of `tests/strip.rs` do cover these kinds.
   - **Passes when** the first row of the table names it.

### Answers to the handoff's questions

- **Both items of HANDOFF-259 are fixed.** I put its faults into a scratch library and re-recorded. Zeroed length bytes: red for `joracle-jpeg-exif-eoi-no-sos` and `joracle-jpeg-truncated-between-app1-and-sos` (and two others). A comment after stray bytes: red for `joracle-jpeg-stray-bytes`. Each says "its bytes are not the expected".
- **The expected bytes are right.** I compared each of the eight with its fixture's builder: seven are the input less its metadata, and the eighth is the known fault and says so. The seven `Gps` inputs hold no GPS: no GPS pointer tag in either byte order, and the one XMP packet has only a creator tool.
- **No other message stops ExifTool early in an `Everything` output.** The only other warning there is the pinned `Skipped unknown 6 bytes`. In `Gps` outputs, every other warning is also in the input.
- **The amendment's new text is true.**

### What I tried

- **Leftovers, read by ExifTool (about 16,000 altered outputs).** Each removed segment put back whole, without its header, in half, or with two bytes zeroed at each of its first 48 positions; each patch and zeroed range undone. Caught: every segment before the scan that was left whole, except an unindexed MPF segment that the input's reading hides too; every output with all GPS edits undone. Not caught, and listed in the DEC: data after EOI, and values not zeroed. Not caught and not listed: items 1 and 3.
- **Mutations (20; every test but `records_reproduce_live`).**

| Mutated | Red | Survived |
|---|---|---|
| `stopped_early` | no warnings; no error; only `Missing JPEG SOS` | only `JPEG format error` (equivalent today: the two come together); any error; no group check (both only stricter) |
| `check_bytes` | not called; `Gps` skipped; no expected bytes accepted | length only, shorter accepted (item 2); digest only (equivalent); no output line accepted (`check_digest` catches it) |
| `structural_output` | all five edits, the pinned fault among them | none |
| HANDOFF-259 item 2 | warnings by substring; any new warning | none |

### Gates

- All pass: `cargo fmt --check`; clippy with `-D warnings`; the three named test files with the oracle required (46, 56 and 12 tests); `just validate`. Nothing changed under `src/`, `fuzz/`, `Cargo.toml` or `Cargo.lock`. The records are those of `ce602b46`.
- **CI at `0cdcb62c`:** `Process` succeeded. In `CI`, "test (with pinned ExifTool, oracle REQUIRED)" on Linux and on macOS were still in progress; every other job had succeeded, "oracle records are reproducible" among them.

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
   — Nothing. `just oracle-record` takes about three minutes because it records every corpus; recording only this one takes eight seconds.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Start with the altered outputs in bulk: they found item 1 without a guess about where to look.
