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
  id: HANDOFF-258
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

# HANDOFF-258: JPEG, TIFF and DNG write differential against ExifTool's own writer (SPEC-092) (verify, round 2)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-092 to a second independent Opus subagent (verifier) for **verify**. The first verifier returned a punch list (HANDOFF-257); the architect fixed it in `6149ffaa`. You wrote none of it. Return exactly one verdict:
- ✅ **approved**;
- ⚠ **punch list**: numbered, each with file:line and what would make it pass;
- ❌ **rejected**: the design is wrong, and why.

The M1 matrix will cite this test as evidence that our JPEG, TIFF and DNG strip is right. **The defect that matters most is metadata left in our output that this test passes.**

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`, branch `spec/jpeg-tiff-write-differential`, draft PR jysf/diamond-exif#142. The build is everything after the design commit `4b87fe39`; the punch-list fix is `6149ffaa` alone.
- **Read first, in order:** `AGENTS.md`; the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-092-jpeg-tiff-and-dng-write-differential-against-exiftool-all-an.md`; `decisions/DEC-023-png-and-webp-write-parity-judge-differential-and-exit-codes.md`, the amendment of 2027-01-01; the `## Handback` of HANDOFF-257; `git show 6149ffaa`; then the code as it is now.

## What to check

1. **The punch list.** Each of the five is fixed, not papered over. Repeat the five record edits of item 1, and the library fault that leaves an XMP packet in a JPEG without SOS, on fresh records.
2. **`check_alone`.** It is new and nobody but its author has read it. Is the closed list for `Everything` no wider than it should be: does any tag on it have a category in the library, or hold something personal? Is the `Gps` rule what the code does? What does dropping warnings and errors hide? The red test adds the line to the input as well; is that a fair proof? Try to leave something in our output that it passes.
3. **The red proofs.** Mutate `check_alone`, `may_be_left`, `minus` and `class_of`. Does the right test go red?
4. **The amendment's new text.** Each statement is true: 114 `Gps` outputs, the closed list, and each row of the table of what the differential cannot see.
5. **Gates.** `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test strip_write_oracle --test strip_png_webp_oracle --test readme_claims`; `just validate`. Nothing under `src/` or `fuzz/`, nor `Cargo.toml` or `Cargo.lock`, changed. CI: read it once, for `ce602b46` (the Linux test and record jobs, which the first verifier could not confirm) and for the tip, with `gh run list --commit <full sha>`; do not poll.

You need not repeat what HANDOFF-257 passed and `6149ffaa` did not touch. The library finding in HANDOFF-257 (a JPEG cut inside a segment) is known and gets its own spec; do not count it against this build.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`.
- zsh on macOS: no `timeout`; BSD `grep` has no `-P`; use `rtk proxy grep` if output looks shortened.
- ExifTool 13.55 is installed; run it, never read or copy its source.
- Run independent checks in parallel, but one cargo command at a time. Scratch files and worktrees go under `/private/tmp/claude-501/spec092-verify2/`.

## Out of Scope

- Fixing anything: report it. Change no file in the main worktree except this handoff.
- Dispatching a workflow, pushing any other branch or a tag, merging, marking the PR ready, spawning agents, bare `git stash`, and stopping a process you did not start.
- Remove only the scratch worktree you made.

Fill in the handback here, commit it as `docs(spec-092): HANDOFF-258 verify`, and push. End the commit with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line naming the model you ran as. Leave `tokens_total` and `duration_minutes` null; the orchestrator fills them from the harness report.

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
- **Verdict:** ⚠ **PUNCH LIST**, at `a5606a8586f6ffc7081e0b856b94203f0b25ff50` (the code is that of `6149ffaa`). Two Medium and two Low. No output of today's 139 fixtures is shown to leak.
- **All acceptance criteria met?** AC1 to AC7 pass as written. The items are about `check_alone` and the amendment's new text.

### Punch list

1. **Medium. `check_alone` drops every warning, and a warning can be the only sign of metadata left in.** `tests/support/write_records.rs:677` (`is_message`) and `:689` (`real`); `decisions/DEC-023-*.md:212`, the `Everything` bullet of "Our output is also judged on its own", which says every line left is on a closed list and does not mention warnings.
   - Shown by library fault: a copy that leaves the whole Exif segment in a JPEG without SOS or EOI, with the two byte-order bytes of its TIFF header zeroed. Fresh record of `joracle-jpeg-exif-eoi-no-sos` under `Everything`: 348 bytes, make and model included. ExifTool prints `Malformed APP1 EXIF segment` and no tag. `judge_fixture` and `check_reads` report nothing for it. Over all fixtures the same fault is red only because two others are pinned in `READ_FAILS`; the digest of the old record is red, and a re-record clears that.
   - Shown by record edit: `ExifTool:Warning=[minor] Unknown APP1 'Exif' segment` added to `everything` of `jshape-missing-eoi`, `tpass-tiff` and `joracle-jpeg-stray-bytes`, and to `gps` of `texif-full-le`: no fault, whether or not the input has the line.
   - Where both tools write, the comparison does see warnings. So the gap is exactly in the pairs `check_alone` was added for.
   - **Passes when** warnings are judged too. In the pairs ExifTool refuses, our `everything` readings hold only `JPEG format error` and `Missing JPEG SOS` (each also in the input), and every `gps` warning is also in the input, so a closed list plus W4, and an equal multiset for `Gps`, should fit. Add a red test, and make the DEC say what is done.
2. **Medium. Metadata inside a preview JPEG of a TIFF or DNG is not in the table of what the differential cannot see.** `decisions/DEC-023-*.md:220`, "What the differential cannot see"; `tests/support/write_records.rs:651`, `LEFT_IMAGE_IFD` (`PreviewImage`, `PreviewImageStart`, `PreviewImageLength`).
   - The table names only MPF images. These three tags have no category, but what they point at is a picture that can hold its own Exif.
   - Shown: fixture `tshape-dng-le` with its 400-byte preview replaced by a JPEG whose Exif has a make and a GPS position. `Everything` returns `Ok`, and ExifTool reads `Make=SECRETMAKE` and `GPSLatitude=12.58` from the preview in our output. Our reading has only tags on the closed list. ExifTool's `-all=` keeps it too.
   - **Passes when** the table has this row, with "nothing" as its cover. See the library finding below.
3. **Low. Most conditions of `may_be_left` can be widened with every test green.** `tests/support/write_records.rs:658`, `may_be_left` and its lists. Survived: any `Composite`, any `JFIF`, any `Adobe`, image IFD tags in a JPEG, the W3 list in a JPEG, and `Artist` added to `LEFT_IMAGE_IFD`. `Composite` matters most: `Composite:GPSPosition` would be let through. **Passes when** it has a table test like `classes_refuse_each_condition_they_name`.
4. **Low. The first row of that table names the wrong test for TIFF.** `decisions/DEC-023-*.md:218`. It says `tests/strip.rs` covers a deleted value that was not zeroed. With a fault that puts back the zeroed values of a TIFF, all 106 tests of `strip.rs` pass; six of `tests/strip_tiff.rs` fail. **Passes when** the row names `tests/strip_tiff.rs` for TIFF and DNG.

### Library finding (not this build)

**A preview JPEG in a SubIFD keeps its own Exif under `Everything`, and nothing says so.** On the file of item 2 (SHA-1 in "What I checked") `exif-audit --policy everything` reports `residual findings 0`. The open question `preview-outside-ifd1-not-thumbnail` (`guidance/questions.yaml`) covers the missing category, but speaks of `AllPii` and of the picture, not of a GPS position left under `Everything`. SPEC-093 should not claim a clean DNG cell without this limit.

### What I checked

- **The five items of HANDOFF-257.** All fixed as asked; item 1 leaves the gap above. The five record edits, on fresh records, are now red, with and without the line in the input. Leaving the XMP packet in a JPEG without SOS or EOI is red on fresh records (`jshape-missing-eoi`, `jshape-missing-sos`).
- **The closed list.** I compared it with `src/audit/category.rs`: no tag on it has a category in a TIFF. Strips in IFD1 are a `Thumbnail` only inside a JPEG, where the list allows no IFD tag. Apart from the preview, nothing on it is personal.
- **The `Gps` rule** is what the code does, warnings aside. It looks only at the groups `GPS` and `Composite`: a position in XMP stays and passes, which is the preset's design (DEC-009). No fixture has one.
- **Adding the line to the input as well is a fair proof.** It switches off the "input does not print it" rule, so only the rule under test can object.
- **The amendment.** 114 `gps` sections: right. The other rows of the table agree with the code and with HANDOFF-257's faults; I did not repeat those.
- **The crafted DNG:** SHA-1 `34bc2fdb97bf7a7a5142c30d1a57bb057026e576`, left at `/private/tmp/claude-501/spec092-verify2/crafted.dng`.
- **Gates, all pass:** `cargo fmt --check`; clippy with `-D warnings`; the three named test files with the oracle required (43, 56 and 12 tests); `just validate`. Nothing changed under `src/`, `fuzz/`, `Cargo.toml` or `Cargo.lock`.
- **CI, read once:** at `ce602b46` Process succeeded and CI was still in progress; at `a5606a85` Process succeeded and CI was queued. **Reproduction on Linux is still not confirmed.** Read it before merging.

### Mutations tried (every test but `records_reproduce_live`)

| Mutated | Red in the right test | Survived |
|---|---|---|
| `check_alone` | each of its three rules off; `Everything` or `Gps` unjudged; `File` dropped | dropping all of group `ExifTool` (harmless: it holds only messages) |
| `is_gps` | without `GPS`, without `Composite`, any `Composite` | none |
| `may_be_left` | any `File`, any image IFD tag, any other group; `Make` or `Comment` listed | item 3 |
| `minus` | sets, always empty, value ignored | none |
| `class_of` | W1 to W5 each opened | none |

### Cost self-report

- **Tokens (total):** null; the orchestrator fills it from the harness report.
- **Estimated USD:** null
- **Duration (minutes):** null, the same.
- **Source of the number:** harness report (orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none.
- **Follow-up work identified:** the library finding above.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The question about dropped warnings pointed at the main finding.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The open question `preview-outside-ifd1-not-thumbnail`; it bears on what the closed list may hold.

3. **If you did this task again, what would you do differently?**
   — Read `git show 6149ffaa` for what is filtered out before what is checked.
