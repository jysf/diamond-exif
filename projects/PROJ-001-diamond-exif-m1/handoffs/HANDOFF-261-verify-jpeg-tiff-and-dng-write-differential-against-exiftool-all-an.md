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
  id: HANDOFF-261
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
  verdict: approved                # verify handoffs: approved | punch-list | rejected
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

# HANDOFF-261: JPEG, TIFF and DNG write differential against ExifTool's own writer (SPEC-092) (verify, round 5)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-092 to a fifth independent Opus subagent (verifier) for **verify**. Four verifiers returned punch lists (HANDOFF-257 to 260); the architect fixed the fourth in `01364a66`. You wrote none of it. Return exactly one verdict:
- ✅ **approved**. Low findings that do not make the test or the DEC wrong may be listed with an approval; the architect decides on them;
- ⚠ **punch list**: numbered, each with file:line and what would make it pass;
- ❌ **rejected**: the design is wrong, and why.

The M1 matrix will cite this test as evidence that our JPEG, TIFF and DNG strip is right. **The defect that matters most is metadata left in our output that this test passes and DEC-023 does not list as unseen.** If you find one, it is never Low.

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`, branch `spec/jpeg-tiff-write-differential`, draft PR jysf/diamond-exif#142. The fix to review is `01364a66` alone.
- **Read first, in order:** `AGENTS.md`; the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-092-jpeg-tiff-and-dng-write-differential-against-exiftool-all-an.md`; `decisions/DEC-023-png-and-webp-write-parity-judge-differential-and-exit-codes.md`, the amendment of 2027-01-01; the `## Handback` of HANDOFF-260; `git show 01364a66`; then `may_be_left`, `check_alone` and `check_bytes` in `tests/support/write_records.rs`.

## What to check

1. **The three items of HANDOFF-260** are fixed. Repeat its library fault (a JPEG cut inside its scan keeps its Exif segment, IFD0's table zeroed but not its values) on a fresh record.
2. **The same question for the other lines `Everything` may leave.** Can any other line on the closed list be all ExifTool prints of metadata left in: another `File`, `JFIF`, `Adobe` or `Composite` line in a JPEG, or an image IFD line in a TIFF?
3. **Mutations** of the code that `01364a66` changed. Does the right test go red?
4. **The amendment's text,** as a whole and for the last time, is true.
5. **Gates.** `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test strip_write_oracle --test strip_png_webp_oracle --test readme_claims`; `just validate`. Nothing under `src/` or `fuzz/`, nor `Cargo.toml` or `Cargo.lock`, changed. CI: read it once, for `0cdcb62c` and for the tip, with `gh run list --commit <full sha>`; do not poll.

You need not repeat what the earlier rounds passed and `01364a66` did not touch. Two library findings are known and do not count against this build: a JPEG cut inside a segment (HANDOFF-257), and metadata inside a DNG preview (HANDOFF-258). Stop every process you start before you hand back.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`.
- zsh on macOS: no `timeout`; BSD `grep` has no `-P`; use `rtk proxy grep` if output looks shortened.
- ExifTool 13.55 is installed; run it, never read or copy its source.
- Run independent checks in parallel, but one cargo command at a time. Scratch files and worktrees go under `/private/tmp/claude-501/spec092-verify5/`.

## Out of Scope

- Fixing anything: report it. Change no file in the main worktree except this handoff.
- Dispatching a workflow, pushing any other branch or a tag, merging, marking the PR ready, spawning agents, bare `git stash`, and stopping a process you did not start.
- Remove only the scratch worktree you made.

Fill in the handback here, commit it as `docs(spec-092): HANDOFF-261 verify`, and push. End the commit with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line naming the model you ran as. Leave `tokens_total` and `duration_minutes` null; the orchestrator fills them from the harness report.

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
- **Verdict:** ✅ **APPROVED**, at `f5ec6c66` (the code is that of `01364a66`). No findings.
- **All acceptance criteria met?** Yes.

### Answers to the handoff's questions

1. **The three items of HANDOFF-260 are fixed.** I put its library fault into a scratch copy, after the self-check: under `Everything`, a JPEG that does not end in EOI keeps its Exif segment, with IFD0's table zeroed and its values not. After a fresh re-record, `joracle-jpeg-truncated-mid-scan` is red: "left in our output: File:ExifByteOrder=II". Zeroing only the entry count, or only the entries, is red there too. The red test for `check_bytes` now catches a shorter and a changed output, and the DEC names the silent segments.
2. **No other line on the closed list can be all ExifTool prints of metadata left in, on these fixtures.**
   - Where both tools write, any extra printed line changes the pinned difference, whatever the list says. The list decides alone only where ExifTool refuses or neither output reads: 11 `Everything` outputs.
   - 8 of the 11 are compared as bytes. The other three are `jshape-missing-eoi`, `joracle-jpeg-truncated-mid-scan` and `tpass-tiff`. Their only listed input lines are the file type lines, the JFIF header of the first, and the byte order of the last. ExifTool prints those for the clean output as well.
   - The altered outputs below agree: every one that passed has exactly the lines of the real output. What it hides is unprinted, which the DEC lists.
3. **Mutations:** in the table below. The right test goes red each time.
4. **The amendment's text is true.** I recounted 114 `Gps` outputs, and 8 and 7 outputs where ExifTool stops early. No `everything` record of a JPEG has a byte order line. Extended XMP, JUMBF and MPF segments with two bytes zeroed are silent, and were the only kinds that were.
5. **Gates:** below.

### What I tried

- **Altered outputs, read by ExifTool and judged (10,934).**
  - *JPEG:* each removed segment put back whole, with its first bytes zeroed, under another marker, and (Exif) with the count, table, entries, TIFF header, byte order or identifier zeroed. Under `Everything`, also with two bytes zeroed at each of 24 positions.
  - *TIFF and DNG:* each run of edited bytes undone, one at a time, in both pairs.
  - *Caught:* every alteration that changed a line ExifTool prints.
  - *Not caught, all listed in the DEC:* values or dead table bytes that were not zeroed; a segment relabelled as a quantisation table; damaged extended XMP, JUMBF and MPF segments; and a whole MPF segment that the input's reading hides too.
- **Mutations (16; every test but `records_reproduce_live`).**

| Mutated | Red | Survived |
|---|---|---|
| The byte order rule | always allowed; never; inverted; arm removed; `01364a66` reverted | none |
| `check_bytes` | never run; length only; same length, shorter or longer accepted | digest only (equivalent) |
| The other groups of `may_be_left` | any `File`, `JFIF`, `Adobe`, `Composite` or image IFD tag | none |

### Gates

- All pass: `cargo fmt --check`; clippy with `-D warnings`; the three named test files with the oracle required (46, 56 and 12 tests); `just validate`. Nothing changed under `src/`, `fuzz/`, `Cargo.toml` or `Cargo.lock` against `main`. The records are those of `ce602b46`.
- **CI, read once:** at `0cdcb62c`, `CI` and `Process` both succeeded. At `f5ec6c66`, both were still in progress.

### Cost self-report

- **Tokens (total):** null; the orchestrator fills it from the harness report.
- **Estimated USD:** null
- **Duration (minutes):** null, the same.
- **Source of the number:** harness report (orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none.
- **Follow-up work identified:** none new. The two known library findings (HANDOFF-257, HANDOFF-258) stay open.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Nothing: counting first which outputs the closed list judges alone answered question 2 quickly.
