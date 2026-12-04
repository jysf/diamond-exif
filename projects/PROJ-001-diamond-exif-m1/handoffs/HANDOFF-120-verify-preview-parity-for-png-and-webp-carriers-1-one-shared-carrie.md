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
  id: HANDOFF-120
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-04
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-046

project:
  id: PROJ-001
  stage: STAGE-016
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: claude/spec-046-verify2
  pr: https://github.com/jysf/diamond-exif/pull/87
  completed_at: 2026-12-04         # YYYY-MM-DD
  notes: "Re-verify of PR #87 at a9840cd: APPROVED; HANDOFF-118 items 1, 3, 4, 5 closed; 8 plants all red; 4 notes, no punch item. A delegated subagent is not shown its own token count; the orchestrator records the harness figure."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-120: SPEC-046 re-verify after the punch-list build

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-046 to an independent `claude-opus-5-5` verifier for a re-verify of PR #87 (`feat/spec-046-preview-carrier-parity`). HANDOFF-118 returned a punch list: 1 M and 5 L. One run of `claude-sonnet-5-5` fixed items 1, 3 and 5 from HANDOFF-119:
- red `a6af583`;
- green `788be06`;
- handback `cd886de`.

The orchestrator fixed item 4 (DEC-020's path) in `ff0ff12`. Items 2 and 6 were notes and need no action.

You did not write this change. Review it cold: `git diff ff0ff12 origin/feat/spec-046-preview-carrier-parity` for this round, and `git diff origin/main origin/feat/spec-046-preview-carrier-parity` for the whole spec.

**What the builder reported:**
- **The rule:** `png_chunk_rule`, `ChunkRule`, `RuleBy` and `RuleBy::removed_by` live in `src/policy.rs`, all `pub(crate)`.
  - `classify` is now those two calls.
  - `TrailerChunk` records `rule: Option<ChunkRule>` instead of `located`.
  - `trailer_chunk_removed` is the `eXIf` arm plus `removed_by`.
- **Coverage:** six constructed PNG trailers in `tests/preview_strip_parity.rs`, compared under the 22 policies: 218 findings, 0 disagreements. A pinned test, `constructed_png_trailers_are_emptied_exactly_where_the_rules_say`, has 14 hand-typed rows.
- **Faults:**
  - (a), the text arm of `png_chunk_rule` returning `None`, and (b), the same for `iCCP`, pass the comparison, because the planner and the preview move together. The pinned test catches them.
  - (c), the preview ignoring the rule, is red with 12 groups.
  - (d), ignoring `fully_framed`, is red with 43 groups.
- **Fuzz model:** the trailer is out of `Facts`, the always-true `PartialEq` is deleted, and the harness keeps its own rule.
- **Gates:** all pass. 1,754 tests pass. Golden digests are untouched.

## Read first

- `AGENTS.md` §15 "During verify".
- `guidance/toolchain-brief.md`.
- SPEC-046 and DEC-020's 2026-12-03 amendment.
- HANDOFF-118's `## Handback` (the punch list as found), and HANDOFF-119 (the brief and its handback).

## What to establish (evidence for each, not opinion)

Judge against this fixed list. A fault outside it is a note unless it shows a wrong disposition, wrong strip output, a wrong record or a panic.

1. **Item 1 is single-source.**
   - `png_chunk_rule` holds every arm the old `classify` had, unchanged in meaning; compare against `origin/main`'s `classify`.
   - The planner and the audit both call it.
   - `src/audit/preview.rs` has no chunk-type literal but `b"eXIf"`, no `chunk_class` call, and no trailer-specific carrier match.
   - The audit looks up each trailer chunk's `PngRegion` the way the planner does (by offset, from the same reader regions).
2. **No behaviour change.**
   - `tests/golden/`, `fuzz/seeds/` and `fuzz/Cargo.lock` are unchanged against `origin/main`, and the digest test passes.
   - The parity test is still 0 of 6,379 on the seeds.
   - Your HANDOFF-118 constructed probe inputs (`/private/tmp/claude-501/spec046-verify/probe/`, if still present; otherwise rebuild the key ones, A1b, A2, C1, C2 and D1) still give 0 disagreements under the 28 policies.
   - No new public API: `git diff origin/main -- src | grep '^+.*\bpub '` shows nothing that is not `pub(crate)` or `pub(super)`.
3. **The coverage guards.** In scratch copies with their own `CARGO_TARGET_DIR`, re-plant:
   - your HANDOFF-118 faults: the preview's text arm, and the preview's `iCCP` arm (now, the equivalent: the preview ignores the rule for that chunk type);
   - the builder's (a) to (d).

   Each must turn some test red. Say which test catches each, with counts. Check that the six constructed inputs really are what their names say: valid CRCs, unlocated as described, actually after `IEND`. Check that the pinned test's 14 rows are right by the rules in DEC-020's amendment and DEC-021, not just consistent with the code.
4. **Item 3.** `TrailerF`'s always-true `PartialEq` is gone; the trailer still reaches `h_want`; the harness does not call `png_chunk_rule` or any other new `src/` item. Run `just fuzz-smoke` (60 s).
5. **Item 5 and DEC-020.** The preview's module and function docs are accurate. DEC-020's amendment item 3 now names `png::trailer_chunks`.
6. **Red commit.** Judge whether `a6af583` meets `test-before-implementation` as the brief defined it for a no-behaviour-change refactor: the new inputs pass at red, and are shown to reach the arm by a planted fault.
7. **Gates on 1.90.0, plus clippy on latest stable (`rustup run stable cargo clippy --all-targets -- -D warnings`; report the version, which should be 1.100.1):**
   - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips);
   - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`.

   Report PR #87's CI state at the tip.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, **never pass `-m`**.
- Scratch copies under `/private/tmp/claude-501/spec046-verify2/`, each with its own `CARGO_TARGET_DIR`.

## Housekeeping

- Work on your own branch, `claude/spec-046-verify2`, from the PR tip. Commit only the handback (this file and anything `just handback-sync` needs), push it, and say so. Do not push to the feature branch.
- Leave `fuzz/Cargo.lock` unmodified by your runs. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it before you report. Leave no background processes.

## Expected Deliverables

Exactly ONE verdict, written into `## Handback` with evidence per item above:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Leave `tokens_total` null with a note that the orchestrator records the harness figure.

## Out of Scope

- Changing the build (you report; you do not fix).
- SPEC-047 and STAGE-016's other work.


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

*Filled in by the receiving agent (independent verifier, claude-opus-5-5). Reviewed cold at `a9840cd` (PR #87 tip; `src`, `tests` and `fuzz` identical to the green commit `788be06`).*

### Execution notes

- **Branch / PR:** handback on `claude/spec-046-verify2` (from `a9840cd`); the change under review is https://github.com/jysf/diamond-exif/pull/87 (`feat/spec-046-preview-carrier-parity`, not touched).
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** yes. Items 1 to 7 of this handoff hold; the notes below are outside the fixed list and none shows a wrong disposition, strip output, record or panic.
- **For `verify`:** ✅ **APPROVED at `a9840cdd56d80815d997ee03499d1de56aa5d6ea`**.

#### Evidence per handoff item

1. **Item 1 is single-source.**
   - `png_chunk_rule` (`src/policy.rs`) against `origin/main`'s `classify` (`src/write/png.rs:255`): every arm is the same, in the same order, comments included: `Xmp`→`Xmp`, `Icc`→`Icc`, `Text` by `text_keyword_category`, `RawProfile` and `ExifCarrier | XmlCarrier` → carrier, `Time`→`Timestamps`, `Jumbf`→`Jumbf`, other located chunk → `OtherSegment`/`OtherChunk`; unlocated `tEXt | zTXt | iTXt` → `FreeText`, `iCCP` → `Icc`, a `Time`-class type → `Timestamps`, else `None`. The policy step `RuleBy::removed_by` is `spec.contains(c)` or `removes_carriers(spec)`, and `RuleBy::Carrier.category()` is `OtherSegment`, so `classify`'s `(category, kind, remove)` triple is the one `origin/main` returned.
   - Callers: `grep -rn 'png_chunk_rule\|removed_by' src` gives `write/png.rs:225-226` (`classify`, both planner call sites go through it), `audit/mod.rs:710` (`png_trailer_facts`) and `audit/preview.rs:163`. `removes_carriers` has one definition (`policy.rs:218`), called by `removed_by`, the preview's `container_rule`, `write/webp.rs:79` and `write/verify.rs:274`, `:468`.
   - `src/audit/preview.rs` (non-test part): the only chunk-type literal is `b"eXIf"` (line 160); no `chunk_class`/`ChunkClass` (the import is gone); the only `RegionKind::Carrier | RegionKind::RawProfile` match is `container_rule`'s on a finding's kind (line 192), not a trailer chunk.
   - Lookup: the audit builds `BTreeMap<offset, &PngRegion>` from `meta.regions()` with `r.offset()` and looks up each `trailer_chunks` start `at`; the planner builds the same map from the same `meta.regions()` and looks up `c.range_start`, which for trailer chunks is the same `trailer_chunks` start. Same reader regions, same key, same collision rule.
2. **No behaviour change.**
   - `git diff --stat origin/main a9840cd -- tests/golden fuzz/seeds fuzz/Cargo.lock` is empty; `strip_output_and_records_match_the_golden_digests` passes in the gate run.
   - Parity on the seeds at the tip: `inputs: 131; region findings compared: 6379; strips refused (skipped): 500; disagreeing groups: 0`.
   - My HANDOFF-118 probe (`tests/verify_probe.rs`, all of A1 to A12, B1 to B4, C1 to C4, D1 to D5 and the 144 WebP carrier seeds, 28 policies), copied unchanged into a scratch clone of the tip (`/private/tmp/claude-501/spec046-verify2/probe`, own target): `TOTAL compared 254686 refused 305 disagreeing 0`, the same totals as at `c2d36ef`.
   - `git diff origin/main a9840cd -- src | grep '^+.*\bpub ' | grep -v 'pub(crate)\|pub(super)'` is empty. New items `RuleBy`, `ChunkRule`, `png_chunk_rule`, `TrailerChunk.rule` are all `pub(crate)`.
3. **Coverage guards.** Scratch clone `/private/tmp/claude-501/spec046-verify2/plant` (own `CARGO_TARGET_DIR`), one plant at a time, full `cargo test --no-fail-fast` on 1.90.0. Every plant is red:

   | Plant | Red tests (count) | Parity counts |
   |---|---|---|
   | p1 preview ignores the rule for `tEXt`/`zTXt`/`iTXt` (H118 text fault) | 4: seed parity, constructed parity, pinned rows, `a_png_trailer_of_carriers_previews_removed_under_gps` | seeds 16 groups/16 findings; constructed 9 groups |
   | p2 preview ignores the rule for `iCCP` (H118 iCCP fault) | 1: `constructed_png_trailers_are_emptied_exactly_where_the_rules_say` (`a1c-txmp-iccp under [FreeText, Icc]`) | seeds 0; constructed 0 |
   | (a) `png_chunk_rule` unlocated text → `None` | 8: pinned rows, golden digests, `rewrite_png_harness_holds_…`, the unit test `a_text_chunk_the_reader_cannot_locate_is_still_free_text`, strip-oracle replay/live, writer agreement, judge | comparisons 0 (both sides move) |
   | (b) `png_chunk_rule` unlocated `iCCP` → `None` | 3: pinned rows, golden digests, `rewrite_png_harness_holds_…` | comparisons 0 |
   | (c) `trailer_chunk_removed` false for every non-`eXIf` | 4 (as p1) | seeds 16; constructed 12 |
   | (d) `trailer_emptied` ignores `fully_framed` | 7: seed parity plus the audit, preview and render fuzz-harness tests and the PNG/WebP report golden | seeds 43 groups/43 findings; constructed 0 (all framed) |
   | extra (e) audit looks up the region at `at + 1` | 4 (as p1) | seeds 16; constructed 3 |
   | extra (f) `tXMP`/`zxIf` classed `OtherSegment`, not carrier | 20 (carrier, oracle, harness, digest tests) | seed parity fails its >6,000 floor (4,952 compared) |

   The builder's counts for (c) (12) and (d) (43) reproduce exactly.
   - **The six constructed inputs** (dumped from the test's own `constructed_inputs()`, checked by an independent Python walk with `zlib.crc32`): each is signature, `IHDR`, `IDAT`, `IEND`, then the named chunks, ending exactly at EOF, every CRC valid. Trailers: `a1` `tXMP<x/>`, `tEXt abc`, `iCCP abc`; `a1b` `tXMP`, `tEXt`; `a1c` `tXMP`, `iCCP`; `a2` `zTXt abc`; `a2b` `iTXt abc`; `a7` `tIME` 2025-12-04 01:02:03. The audit's region findings: the text and `iCCP` chunks are unlocated (no `Text`/`Icc` finding, only `Trailer`); `tXMP` is located as `Carrier/OtherSegment`; the `tIME` is located (`Time/Timestamps`). ExifTool 13.55 (no `-m`) reads every one as `Trailer` tags after IEND.
   - **The 14 pinned rows are right by the rules**, not just the code: DEC-021 clause 2 (a text chunk with no keyword is `FreeText`; `iCCP` is `Icc`; `tIME` is `Timestamps`), clause 4 and its clarifications (a carrier goes with any tag category, `Xmp`, `Iptc` or `OtherSegment`; `FreeText` is one of the ten Exif tag categories, `Icc` is not), and DEC-020's amendment item 3 (emptied only when every framed chunk goes). Each row checked by hand: `a2`/`a2b` emptied by `FreeText` only; `a1b` by `FreeText` (carrier and text both go) not `Gps` (text stays); `a1c`/`a1` need `FreeText`+`Icc` (`FreeText` alone leaves `iCCP`, `Icc` alone leaves the carrier); `a7` by `Timestamps` only.
4. **Item 3.** `impl PartialEq for TrailerF` is deleted and `Facts` no longer has a `trailer` field. `rederive_trailer(data)` feeds `h_want(f, &trailer, removed)` in `preview_input` and, via `Ctx.want_trailer`, in all three `render_invariants` call sites. `grep` of `fuzz/` finds no `png_chunk_rule`, `RuleBy`, `ChunkRule`, `removed_by`, `removes_carriers`, `removes_exif_whole` or `trailer_chunks`; the harness keeps its own framing, `REACH`, `EXIF10` and unlocated-chunk rule. Plant (d) turns the audit, preview and render harness tests red, so the trailer reaches `h_want`. `just fuzz-smoke`: exit 0, 12 targets (`audit`, `audit_render`, `cli_args`, `exif_block`, `jpeg_segments`, `png_chunks`, `rewrite_jpeg`, `rewrite_png`, `rewrite_tiff`, `rewrite_webp`, `tiff_ifd`, `webp_riff`), each "Done … runs in 61 second(s)" (one 64 s), no crash.
5. **Item 5 and DEC-020.** The `preview.rs` module docs and `trailer_chunk_removed`'s doc now say the chunk's rule is the planner's classification (`png_chunk_rule`), recorded by the audit, plus the policy step, with only `eXIf` decided apart; that is what the code does. DEC-020's amendment item 3 names `png::trailer_chunks` (fixed in `ff0ff12`).
6. **Red commit.** `a6af583` touches only `tests/preview_strip_parity.rs`, and the green commit does not touch it. In a scratch clone of `a6af583` (own target): unplanted, all 7 tests pass (constructed 0 of 218, seeds 0 of 6,379). With the preview's own text arm planted `false`: `constructed_png_trailers_match_what_strip_removed` fails with 9 groups (`a1b`, `a2`, `a2b` under `all_pii`, `all`, `custom-FreeText`) and the pinned test fails, while the seed comparison stays at 0. The new inputs reach the arm the seeds did not. `test-before-implementation` is met as the brief defined it for a no-behaviour-change refactor.
7. **Gates** (worktree at `a9840cd`, `RUSTUP_TOOLCHAIN=1.90.0`, clippy 0.1.90), all exit 0:
   - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`, `cargo fmt --all -- --check`, `just doc`;
   - `just validate` (48 artifacts), `just cost-audit`;
   - `rustup run stable cargo clippy --all-targets -- -D warnings`: clean on **rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1, clippy 0.1.100 (20ddd01716 2026-11-25)**;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`: **1,754 passed, 0 failed, 26 ignored** (the existing `#[ignore]`s), no skips;
   - `git status` clean afterwards; `fuzz/Cargo.lock` unmodified.

   **PR #87 CI at `a9840cd`: 28 of 28 checks SUCCESS, mergeable.**

#### Notes (not punch items: outside the fixed list, no wrong behaviour)

1. **HANDOFF-119's brief was overwritten by its handback commit.** In `cd886de`, the text from "Read first" item 4 ("`HANDOFF-118-*.md`, `## Handback`: punch items 1, 3 and 5 …") through the original `## Handback` heading was replaced. That removes items 5 onward, the whole brief for items 1, 3 and 5, Constraints, Toolchain, Housekeeping, Expected Deliverables, Out of Scope and Return Criteria. It looks like an edit anchored on the first `## Handback`. *Suggest:* the orchestrator restores the brief from `ff0ff12` above the handback.
2. **The comparison over the constructed inputs cannot see the `iCCP` arm; only the pinned rows can.** Both constructed `iCCP` trailers also hold a `tXMP`, so emptying them needs `Icc` plus a carrier category, and none of the 22 policies has both. Plants p2 and (b) are caught only by `constructed_png_trailers_are_emptied_exactly_where_the_rules_say`. The guard holds. An `iCCP`-alone trailer would also let the comparison catch them, under `Custom(Icc)`.
3. **Two descriptions overclaim "unlocated".** The constructed-inputs doc comment ("Constructed trailers whose chunks the reader cannot locate") and the red commit message ("unlocated … tIME") are wrong for `tXMP` and `tIME`, which the reader locates. The reader locates every `tIME`, so the unlocated `Time` arm in `png_chunk_rule` is defensive and no input can reach it; `a7-time` exercises the located `Time` arm. The test names also differ from HANDOFF-118's labels (its A1b is `tEXt` alone, A2 is `tXMP`+`iCCP`), as the builder said.
4. **DEC-020 amendment item 3** says the reader shares `png::trailer_chunks`. The reader (`png/metadata.rs`) runs its own loop over the shared `frame` primitive with the same cap; only the audit, the planner and `verify.rs` call `trailer_chunks`. "The framing" is accurate; "the function" is not. Wording only.

### Cost self-report

- **Tokens (total):** null. A delegated subagent is not shown its own token count; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 90 (estimate; most of it was full-suite plant runs and the 12-minute fuzz smoke)
- **Source of the number:** none available to the agent (harness report, recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in the build. I added two extra plants, (e) and (f), beyond the list.
- **Follow-up work identified:**
  - note 1: restore HANDOFF-119's brief;
  - optional: an `iCCP`-alone constructed trailer (note 2), and the doc and DEC wording of notes 3 and 4, at the next touch.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?** — Little. "Re-plant the preview's text and `iCCP` arm" needed a reading once the arm had gone. I planted "the preview ignores the rule for that chunk type".
2. **Was there a constraint or decision that should have been listed but wasn't?** — The unlocated-chunk rule (no keyword → `FreeText`) is implied by DEC-021 clause 2 ("everything else FreeText"), but no decision states it for a chunk with no keyword at all. The pinned rows now encode it.
3. **If you did this task again, what would you do differently?** — Run each plant against only the relevant test binaries first and the full suite after. Eight full-suite runs on top of the gates took most of the time.
