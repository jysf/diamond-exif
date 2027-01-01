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
  id: HANDOFF-257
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
  notes: "tokens_total and duration_minutes are left null for the orchestrator, as the handoff asks."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-257: JPEG, TIFF and DNG write differential against ExifTool's own writer (SPEC-092) (verify)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-092 to an independent Opus subagent (verifier) for **verify**. A Sonnet agent built it (HANDOFF-256); you wrote none of it. Return exactly one verdict:
- ✅ **approved**;
- ⚠ **punch list**: numbered, each with file:line and what would make it pass;
- ❌ **rejected**: the design is wrong, and why.

The test says our JPEG, TIFF and DNG strip agrees with ExifTool's own writer except for listed differences. The M1 matrix will cite it. **The defect that matters most is a real difference, or metadata left in our output, that this test passes.**

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`, branch `spec/jpeg-tiff-write-differential`, draft PR jysf/diamond-exif#142. The build is everything after the design commit `4b87fe39`.
- **Read first, in order:** `AGENTS.md`; the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-092-jpeg-tiff-and-dng-write-differential-against-exiftool-all-an.md`; `decisions/DEC-023-png-and-webp-write-parity-judge-differential-and-exit-codes.md`, rules 1, 4, 5 and the amendment of 2027-01-01; `decisions/DEC-013-writer-foundation-fail-closed-removal-and-patch-plan.md`, parts 3, B and D; then the code. Read the builder's `## Handback` last.

## What to check

1. **Blind spots of the comparison.** What can differ between two files and not show in a record? Look at what the reading drops (`System`, the version line), binary values ExifTool prints only as a size, duplicate tags, an offset tag that `PAYLOAD_TAGS` does not list, bytes ExifTool does not read at all. Say which matter for a strip test, and whether `strip_oracle.rs`, `strip_tiff_oracle.rs` or the library's own self-check covers them.
2. **The payload substitution.** ExifTool prints some offsets relative to something other than the file start in some cases. For at least one JPEG thumbnail, one MPF image, one TIFF strip, one tile and one DNG preview, check by hand that the digest is of the right bytes in the input and in both outputs. Explain the three `outside 16711708+529` values.
3. **The five classes.** Is each difference explained by the cause the amendment gives, and is each class's condition no wider than its text? W2 takes a bare `SubIFD`, which the amendment's `SubIFD<n>` does not say: decide which should change. Is every tag on W3's closed list really without a category in the library, and harmless? Is anything private in a W1, W3, W4 or W5 line of any record?
4. **The pins.** They were generated from the records. Check a sample of each class against your own ExifTool runs, made without the repository's harness.
5. **Counts.** Reproduce the outcome table and the class counts with your own script from the committed records, or from ExifTool directly.
6. **The red proofs.** Make your own faults: put a tag, a comment or an XMP packet back into our output; change a payload byte; break the comparator in a few ways. For each, does the right test go red for the right reason? At least one should be a fault in a copy of the library (outside the worktree), not an edit of a record.
7. **The move of the write runner.** One copy of the exit-code rule; the PNG and WebP tests and records are unchanged in result. `write_records::refusal_name` repeats `i3_records::variant_name`: does that matter?
8. **Live against replay.** `records_reproduce_live` compares bytes. Is a skip loud, and a failure under `DIAMOND_EXIF_REQUIRE_ORACLE=1`? Will the records reproduce on Linux, where CI runs? Read CI for the tip once with `gh run list --commit <full sha>`; do not poll.
9. **Scope, records and gates.** Nothing under `src/` or `fuzz/`, nor `Cargo.toml` or `Cargo.lock`, changed. README row, CHANGELOG, DEC and spec agree with the code. `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test strip_write_oracle --test strip_png_webp_oracle --test readme_claims`; `just validate`. You need not run the full suite.

If you find what looks like a fault in the library, report it with a file that shows it. That is a finding about the library, not about this build; say which it is.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`.
- zsh on macOS: no `timeout`; BSD `grep` has no `-P`; use `rtk proxy grep` if output looks shortened.
- ExifTool 13.55 is installed; run it, never read or copy its source.
- Run independent checks in parallel, but one cargo command at a time. Scratch files and worktrees go under `/private/tmp/claude-501/spec092-verify/`.

## Out of Scope

- Fixing anything: report it. Change no file in the main worktree except this handoff.
- Dispatching a workflow, pushing any other branch or a tag, merging, marking the PR ready, spawning agents, bare `git stash`, and stopping a process you did not start.
- Remove only the scratch worktree you made.

Fill in the handback here, commit it as `docs(spec-092): HANDOFF-257 verify`, and push. End the commit with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line naming the model you ran as. Leave `tokens_total` and `duration_minutes` null; the orchestrator fills them from the harness report.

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

### Execution notes

- **Branch / PR:** `spec/jpeg-tiff-write-differential`, https://github.com/jysf/diamond-exif/pull/142 (draft, untouched)
- **Completed at:** 2027-01-01
- **Verdict:** ⚠ **PUNCH LIST**, at `ce602b46526916603b49f8ec4200e79eea04d57b`. One Medium and four Low on this build. One High on the library, which predates this build.
- **All acceptance criteria met?** AC1 to AC7 pass as written. Item 1 is a hole that no criterion names.

### Punch list (this build)

1. **Medium. When only ExifTool refuses, nothing judges our output.** `tests/support/write_records.rs:1403` checks only ExifTool's `Error:` line. In those 23 pairs the record holds ExifTool's reading of our output and no test looks at it. They include the fullest TIFF fixtures under `Gps` (`texif-full-le`, `-be`, `-makernote-canon-style`, `-at-the-ceiling`, `tshape-stripped-le`, `-be`) and `tpass-tiff` under `Everything`. The one `BothUnread` pair has the same hole.
   - Shown by record edit: `GPS:GPSLatitude` added to `gps` of `texif-full-le` and of `tshape-stripped-le`, `IFD0:Artist` to `everything` of `tpass-tiff`, `File:Comment` to `everything` of `jshape-missing-eoi`, an XMP line to `everything` of `joracle-jpeg-stray-bytes`: no fault from `judge_fixture` or `check_reads` in any of the five.
   - Shown by library fault: a copy that leaves the XMP packet in a JPEG without SOS passes the differential on fresh records. Only the digest of the old record is red, and a re-record clears that. `strip_oracle` and `strip` do catch this one.
   - No leak exists today: I read our output in all 23 pairs and none prints a removed tag.
   - **Passes when** our reading in these pairs is judged without ExifTool's side (for example, lines missing from and added to the input's reading are pinned, or no line of a removed kind is allowed), with a red test on a `gps` and an `everything` pair.
2. **Low. W1 takes any `JFIF` tag, a thumbnail included.** `tests/support/write_records.rs:564`; `decisions/DEC-023-*.md:199`. The code follows the condition, but the reason given covers only a segment without a thumbnail, and ExifTool prints `JFIF:ThumbnailTIFF` in that group. In a library copy that keeps the JFIF thumbnail, those lines are unpinned but get class W1, so regenerating the pins would hide it. **Passes when** W1 is a closed list (`JFIFVersion`, `ResolutionUnit`, `XResolution`, `YResolution`) in both places, with `JFIF:ThumbnailTIFF` in the `no` table.
3. **Low. W2 and a bare `SubIFD`: change the DEC, not the code.** `decisions/DEC-023-*.md:200`; `tests/support/write_records.rs:587`. ExifTool prints the first SubIFD without a number, and five fixtures need it. **Passes when** the amendment says `SubIFD` or `SubIFD<n>`, and `classes_refuse_each_condition_they_name` has a bare `SubIFD` line.
4. **Low. Nothing shows that the comparison counts duplicates.** `tests/support/write_records.rs:440`. With `minus` changed to compare sets, all 40 tests pass. A second copy of a line left in our output would then be missed. **Passes when** a red test adds a second copy of a line both sides have.
5. **Low. The DEC does not say what the differential cannot see,** and SPEC-093 will cite it. See "Blind spots". **Passes when** the amendment lists them and names what covers each.

### Library finding (not this build)

**High. A JPEG cut inside a segment strips to `Ok` with everything left in.** `src/write/jpeg.rs:119` (`refuse_untrusted_walk`) skips `Error::Truncated`. The walk omits the cut segment (`src/jpeg/mod.rs:340`), so the audit has no finding, the plan is empty, the self-check passes, and the output is the input.
- **File that shows it:** the first 960 bytes of fixture `jexif-full-le` (SHA-1 `7f9f72406aca6d42606c373bbb5c68d17bef1a31`). `Everything` returns `Ok`, byte-identical, with make, model, artist, serial numbers, user comment, GPS area and thumbnail as plain bytes. `All` and `Gps` do the same at every cut from 194 to 966 bytes.
- ExifTool refuses to write such a file. Our PNG and WebP writers refuse it too (`ChunkPastEnd`). `exif-audit` says "preview not reliable", but a caller of `strip` alone gets no sign. DEC-013 rule 2 says it fails closed; part 10 does not mention this case, and I found no open question for it.
- The committed record `joracle-jpeg-truncated-mid-app1` already shows it: 46 bytes in, the same 46 out, the Exif header included. That fixture holds nothing private.
- It needs its own spec or patch, and a decision, because a fix changes `src/` and so the code the 24 h fuzz evidence is for.

### What I checked

- **Counts and pins.** My own script ran ExifTool directly on dumped fixtures and outputs, with its own writer runs and classes typed from the DEC. It gave the whole outcome table, W1 36, W2 37, W3 9, W4 2, W5 2, no line of no class and no invented line. Groups, tags and counts match the committed records in every section. I compared pinned values by eye for eight pairs covering W1 to W5.
- **Nothing private is kept.** No `CANARY` bytes in any `Everything` output, and no GPS line in any `Gps` reading. W1, W3, W4 and W5 lines hold no personal value. Every W3 tag is uncategorised (the self-check passes with it kept) and harmless.
- **Payloads.** With my own TIFF and MPF parsers: a JPEG thumbnail, an MPF image, and a strip, tiles and preview of `tshape-dng` in both byte orders. The digest is of the right bytes in the input and in each output that keeps them.
- **`outside 16711708+529`.** `mpf-malformed-entry` sets entry 2's offset to 0x00FF0000 (16711680); ExifTool adds the MPF header's position, 28. It is past the end of a 1,389-byte file. The three are the input and the two `gps` outputs.
- **JPEG bytes the records do not show.** In the 141 JPEG pairs both tools write, scan, trailer and every segment other than APP0 and APP1 are equal in the two outputs, apart from W4's fill bytes.
- **Move of the write runner.** One copy of the exit-code rule, text unchanged; no PNG or WebP record changed; those tests pass. The copy of `variant_name` is harmless: it only names a pin, and a drift would fail the pin.
- **Skips.** Without ExifTool both live tests print `SKIP`; with `DIAMOND_EXIF_REQUIRE_ORACLE=1` both fail.
- **Gates, all pass:** `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; the three named test files with the oracle required (40, 56 and 12 tests); `just validate`. Nothing changed under `src/`, `fuzz/`, `Cargo.toml` or `Cargo.lock`. README and CHANGELOG agree with the code.
- **CI at `ce602b46`:** Process succeeded. CI was still in progress when I read it, its Linux test and record jobs included, so **reproduction on Linux is not confirmed here**. Read it before merging.

### Faults tried

In a library copy (output changed after the self-check). "Differential" is the live one, which is what a re-record would leave. The digest test was red for every one.

| Fault | Differential |
|---|---|
| comment, XMP packet, JFIF thumbnail or unknown APP7 put back (`Everything`) | red |
| GPS put back (`Gps`); a TIFF strip byte changed | red |
| a scan byte changed | red, only through an MPF image's digest |
| XMP left in a JPEG without SOS | **not caught** (item 1) |
| text added after EOI | **not caught** |
| a quantisation table byte changed | **not caught** |
| old GPS values not zeroed (`Gps`) | **not caught** |
| a `DNGPrivateData` byte changed, same length (`Gps`) | **not caught** |

In the comparator: ignoring `File` (when recording, and when comparing), `BothUnread` on one side, a constant payload digest, W1 for any group, W3 open, no AC5, no stale check, no bare `SubIFD`: each red in the expected test. Comparing sets: **not caught** (item 4).

### Blind spots

- **Bytes ExifTool does not print:** scan, tables, text after EOI, zeroed or unreferenced values. `tests/strip.rs` caught all four of those faults; `strip_oracle.rs` missed the trailer, table and zeroing ones.
- **Binary values shown only as a size:** `DNGPrivateData`, `HDRGainCurve`, `JFIF:ThumbnailTIFF`. `strip_oracle`, `strip_tiff_oracle` and `strip` missed the `DNGPrivateData` fault; the library's self-check (g) compares kept entry values.
- **Metadata inside an embedded MPF image** under `Gps`: kept by both tools and not printed (DEC-013 C).
- The dropped `System` group and version line do not matter. No recorded value is `unpaired`.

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
   — Nothing much. "Same reading" could be taken as "our output is clean", which is not what the differential proves.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-006, which says a cut JPEG segment is omitted. It explains the library finding.

3. **If you did this task again, what would you do differently?**
   — Look first at the pairs where one tool refuses. Both main findings were there.
