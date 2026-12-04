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
  id: HANDOFF-118
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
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
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: claude/spec-046-verify
  pr: https://github.com/jysf/diamond-exif/pull/87
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Verify of PR #87 at c2d36ef: PUNCH LIST, 1 M and 5 L; no wrong disposition, strip output, refusal or panic found. A delegated subagent is not shown its own token count; the orchestrator records the harness figure."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-118: Preview parity for PNG and WebP carriers (#1), verify

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-046 to an independent `claude-opus-5-5` verifier. One run of `claude-sonnet-5-5` built it from HANDOFF-117 on `feat/spec-046-preview-carrier-parity` (PR #87): red `c054c40`, green `8d5c9f2`, handback commits after.

You did not write this change; review it cold. The change: `git diff origin/main origin/feat/spec-046-preview-carrier-parity`.

**What the builder reported** (verify each; do not take it on trust):
- **Parity:** 1,635 of 6,379 region findings disagree at red, 0 at green, over 131 inputs and 22 policies, with 500 refused strips skipped.
- **Shared rules:** `removes_carriers`, `removes_exif_whole` (new) and `exif10` (moved) each have one definition, in `src/policy.rs`.
- **Trailer framing:** `trailer_chunks` moved to `src/png/mod.rs`.
- **Trailer record:** `FileAudit` gained a crate-private `png_trailer` record, which the preview uses for the trailer rule.
- **Changed expectations:**
  - one test in `tests/strip_webp.rs`: the removed count goes from 1 to 2 under `All`;
  - the fuzz harness's independent preview model `h_want` in `fuzz/shared/audit_invariants.rs`, which `tests/fuzz_layout.rs`, `tests/report_render.rs` and the `audit` and `audit_render` targets share.
- **No change:** the strip digests.

**Read first:**
- `AGENTS.md` §12 and §15 ("During verify").
- `guidance/toolchain-brief.md`.
- `guidance/signals.yaml`, the lesson `hand-typed-mirrors-of-a-decision-table-drift`.
- **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-046-*.md` (Design measurements, Design, AC1 to AC6, Non-Goals).
- HANDOFF-117: the brief and its handback.
- **The decisions:**
  - `decisions/DEC-020-*.md`, the 2026-12-03 amendment (accepted);
  - `decisions/DEC-021-*.md`, clause 4 and the SPEC-037 clarifications;
  - `decisions/DEC-022-*.md`, clause 4;
  - `decisions/DEC-009-*.md`, rule 2.

## What to establish (evidence for each, not opinion)

Judge against this list. Faults outside it are notes unless they show a wrong disposition, a wrong strip output or refusal, or a panic.

1. **Parity (the load-bearing point).**
   - Run `tests/preview_strip_parity.rs` at red (expect 1,635) and at green (expect 0).
   - Read its counting: per region kind and category, removed count against findings lost, with "partial" counted as a disagreement. Confirm it cannot pass vacuously: the compared total must be over 6,000, and it must fail if the preview marked everything `Removed`. Plant that fault in a scratch copy.
   - Beyond the seeds, build inputs the seeds may lack and compare the preview with the strip:
     - a PNG trailer that is fully framed but holds a chunk with no located region;
     - a trailer cut short (an unframed tail after framed chunks);
     - a trailer past the trailer-chunk cap;
     - an `eXIf` after `IEND` under a partial-Exif policy;
     - a WebP carrier under `Custom(Icc)`.

     Report every disagreement as a finding with its input.
2. **One rule, not mirrors.**
   - Confirm each shared rule has exactly one definition, and that the preview, both planners and both self-checks call it.
   - Read the preview's trailer rule against the PNG planner's per-chunk decision (`write/png.rs`, `classify` and the trailer handling). Is it the same decision, or a second copy of it?
   - If the preview re-implements part of `classify`, for instance "an unlocated `tEXt`, `zTXt`, `iTXt`, `iCCP` or `tIME` by the category the planner gives it", say whether that copy can drift from the planner's, and propose the single-source fix. The lesson `hand-typed-mirrors-of-a-decision-table-drift` applies.
3. **The fuzz harness model.** The harness's `h_want` is meant to be an independent model, written from the DECs and never from `src/`.
   - Read the change. Does the new carrier rule and trailer rule in `fuzz/shared/audit_invariants.rs` come from DEC-020's amendment, DEC-021 and DEC-022, or was it copied from the library? Look at shared constants, shared helpers and identical structure.
   - Its `Facts` gained a `trailer` field whose `PartialEq` is always true. Judge whether that hides a difference the invariants should check.
4. **The writer is unchanged.**
   - `tests/golden/strip-digests.txt` is unchanged, and `strip_digests` passes.
   - The `src/write/` diff only moves functions and changes imports: no logic change in `png.rs`, `webp.rs`, `verify.rs`, `exif.rs` or `jpeg.rs`. Show each moved function is byte-identical apart from visibility.
5. **AC1, AC2 named cases, AC4.**
   - The unit tests and the four named cases are red or green at the red commit, as the spec says.
   - The changed-expectations table is complete: no other test or golden changed. Check with `git diff --stat` over `tests/`.
6. **Public API.** There is no new public item: compare the rustdoc output, or grep for `pub ` (not `pub(crate)`) in the diff. The `FileAudit` field and accessor are crate-private.
7. **Docs.**
   - The README's two new sentences, the CHANGELOG entry (including the 1,635 of 6,379 figure) and the preview module docs are accurate against the code.
   - DEC-020's amendment reads "accepted (jysf, 2026-12-03)", and `decisions/INDEX.md` is not committed.
8. **Red commit.** Judge whether `c054c40` meets `test-before-implementation`.
9. **Gates on 1.90.0:**
   - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips);
   - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
   - `rustup run stable cargo clippy --all-targets -- -D warnings` (report the version);
   - 60 s `just fuzz-smoke` of `audit` and `rewrite_png`.

   Report PR #87's CI state at the tip.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, **never pass `-m`**.
- Scratch copies under `/private/tmp/claude-501/spec046-verify/`, with their own `CARGO_TARGET_DIR`s. Never share a target directory between a planted copy and the repo.

## Housekeeping

- Work on your own branch, `claude/spec-046-verify`, from the PR tip. Commit only the handback, push it, and say so. Do not push to the feature branch. Return the worktree to `feat/spec-046-preview-carrier-parity` with `git status` clean.
- Leave `fuzz/Cargo.lock` unmodified. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it. Leave no background processes.

## Expected Deliverables

Exactly ONE verdict, written into `## Handback` with evidence per item above:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Leave `tokens_total` null with a note that the orchestrator records the harness figure.

## Out of Scope

- Changing the build.
- SPEC-047.
- Changing what the writer removes.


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

*Filled in by the receiving agent (independent verifier, claude-opus-5-5). Reviewed cold at `c2d36ef` (PR #87 tip; src, tests and fuzz identical to the green commit `8d5c9f2`).*

### Execution notes

- **Branch / PR:** handback on `claude/spec-046-verify` (from `c2d36ef`); the change under review is https://github.com/jysf/diamond-exif/pull/87 (`feat/spec-046-preview-carrier-parity`, not touched).
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** yes for AC1 to AC6 as written. The punch list is item 2 of this handoff: the preview's trailer rule re-types part of the planner's `classify`, and no parity seed exercises the re-typed branch.
- **For `verify`:** ⚠ **PUNCH LIST** (1 M, 5 L). No wrong disposition, strip output, refusal or panic was found.

#### Punch list

1. **(M) The preview's trailer rule is a second copy of the planner's per-chunk decision, and the parity test does not guard the copied part.**
   - *Evidence.* `trailer_chunk_removed` (`src/audit/preview.rs`) re-states `write/png.rs` `classify`: a located `Carrier`/`RawProfile` by `removes_carriers`, another located region by its category, and the `region == None` arm (an unlocated `tEXt`/`zTXt`/`iTXt` by `FreeText`, `iCCP` by `Icc`, a `Time`-class chunk by `Timestamps`, anything else kept), typed a second time. The located-category arm is safe: the audit takes its `(RegionKind, Category)` from the same `meta.regions()` with the same mapping `classify` uses. The `None` arm and the "which kinds are carriers" mapping are mirrors, and can drift: a new unlocated type or category in `classify` would not reach the preview. The `eXIf` arm is single-source (`removes_exif_whole`, which `mode` calls first).
   - *Planted in a scratch copy (`/private/tmp/claude-501/spec046-verify/plant`, own target):* with the unlocated-text arm changed to `false`, `preview_dispositions_match_what_strip_removed` still passes (0 of 6,379); with the `iCCP` arm changed to `false`, it also passes. No `rewrite_png` seed has an unlocated text or `iCCP` chunk after `IEND`, so the copy is unguarded. (Planting "ignore `fully_framed`" does turn it red: 43 findings.)
   - *Today it agrees:* my constructed unlocated `tEXt`, `zTXt`, `iTXt` and `iCCP` trailers (below) match the strip under 28 policies.
   - *Suggested fix (single source):* split `classify` into a policy-free `pub(crate)` classification, for example `png_chunk_rule(ty, located) -> Option<(Category, carrier: bool)>`, keyed by what the audit can record (the chunk type and the located `RegionKind`). Then the planner computes `remove = if carrier { removes_carriers(spec) } else { spec.contains(category) }` from it. The audit stores its result per `TrailerChunk`, or the preview calls it, and applies the same two-line rule. Add a `rewrite_png` seed whose trailer is an unlocated `tEXt` plus an unlocated `iCCP` (my cases A1b and A2), so that the parity test covers the arm whichever way the fix goes.
2. **(L) The two moved rule bodies are rewritten, not byte-identical.** `trailer_chunks` and `TrailerScan` are identical apart from `pub(super)` → `pub(crate)` (diffed). `exif10` changed from an inline `fold` to `StripSpec::of(&[..])` (`of` is the same fold). `removes_carriers` changed from a `fold` to `.include(Xmp).include(Iptc)`. `mode` now calls `removes_exif_whole` before binding `all10`. All three are equivalent, and the strip digests are unchanged. A note for the "moves only" claim; no fix is needed.
3. **(L) `TrailerF`'s always-true `PartialEq` (fuzz harness).** It hides nothing checkable: the library record is crate-private, and any difference that matters reaches the `h_want` comparison of dispositions. But it makes `Facts` equality lie about a field, and `preview_input` re-derives the trailer anyway, so the copy `rederive` stores matters only to `render_invariants`. *Suggest:* keep the trailer out of `Facts` and pass it to `h_want` beside the facts (or give `rederive`'s result a wrapper).
4. **(L) Stale path in DEC-020's 2026-12-03 amendment, item 3.** It names `write::png::trailer_chunks`, which is now `png::trailer_chunks`. The orchestrator can fix it with the next DEC touch.
5. **(L) The preview module docs omit the unlocated-chunk arm.** They list "a located region by its category or the carrier rule, an `eXIf` whole only when…", but not the unlocated `tEXt`/`zTXt`/`iTXt`/`iCCP`/`tIME` rule. The function doc of `trailer_chunk_removed` has it. This goes away with fix 1.
6. **(L) `tests/strip_webp.rs` expectation changed in the green commit, not the red one.** The 1 → 2 change of `a_working_strip_and_strippable_true_agree_for_webp` is a consequence of the fix and is listed in the AC4 table, so `test-before-implementation` is met by the spec's Failing Tests. A note only.

#### Evidence per handoff item

1. **Parity.**
   - Red (`c054c40`, scratch copy `/private/tmp/claude-501/spec046-verify/red`, own target, 1.90.0): `inputs: 131; region findings compared: 6379; strips refused (skipped): 500; disagreeing groups: 707; findings in them: 1635`, FAILED.
   - Green (tip, worktree): `… compared: 6379; refused: 500; disagreeing groups: 0; findings in them: 0`, all 5 tests pass.
   - *Counting, read:* findings are grouped per `(RegionKind, Category)`. A group is a disagreement when `removed ∉ {0, n}` (partial) or when the preview's `Removed` count differs from the findings the output audit lost. The total must be above 6,000.
   - *Plant (scratch `plant` copy, own target):* the preview marks every finding of a strippable file `Removed`. Result: 4,008 of 6,379 disagree (2,544 groups), FAILED. So the test cannot pass vacuously.
   - *Weakness (not a finding):* the comparison is by count per group, so a swap inside one group would pass.
   - *Constructed inputs* (`/private/tmp/claude-501/spec046-verify/probe/tests/verify_probe.rs`, own target). Each was compared under 28 policies: the 22 of the parity test, plus `Icc+Jumbf`, `Icc+Gps`, `Icc+EmbeddedImage+Jumbf`, `exif10`, `exif10` less `Gps`, and `FreeText+Icc`. Same counting. **0 disagreements over 254,686 compared findings (305 refused strips skipped).** Per input:
     - A1 a `tXMP`, then an unlocated `tEXt` (no NUL): 0 disagreements.
     - A1b, A1c, A1d an unlocated `tEXt`, `zTXt` or `iTXt` alone: 0. The preview gives `Removed` and the strip empties the trailer under `all_pii`, `all`, `everything`, `FreeText`, `OtherSegment` and `exif10`. Both say `KeptUnread`, with 21 bytes left, under `gps`, `Xmp` and `Icc`.
     - A2 a `tXMP`, then an unlocated `iCCP`: 0. `Removed` only with `Icc+FreeText`, `OtherSegment` or `everything`.
     - A3 a `tXMP`, then `pHYs`: 0.
     - A4 a `tXMP`, then the unknown `abCD`: 0.
     - A5 a lower-case `txmp`: 0.
     - A6 a `tXMP`, then a located `tEXt Comment`: 0.
     - A7 a `tXMP`, then `tIME`: 0.
     - A8 a `tXMP`, then `dSIG`: 0.
     - A9 a `tXMP`, then `caBX`: 0.
     - A10 a `Copyright` text, then a raw profile: 0.
     - A11 a `tXMP`, then a second `IEND`: 0.
     - A12 an empty `tXMP`: 0.
     - B1 a `tXMP`, then a 5-byte unframed tail: 0. `KeptUnread` and 5 bytes stay except under `OtherSegment` and `everything`.
     - B2 a `tXMP`, then a chunk cut short: 0.
     - B3 a `tXMP`, then a bad length word: 0.
     - B4 a `tXMP`, then 11 zero bytes: 0.
     - C1 4,096 `tXMP` (exactly the cap): 0. `Removed`, and the trailer is emptied under every carrier-removing policy.
     - C2 4,097 and C3 5,000 `tXMP` (past the cap): 0. Both say `KeptUnread` and the strip refuses `TooManySegments` except under `OtherSegment` and `everything`, where both remove it whole.
     - C4 4,096 `tXMP` and a 3-byte tail: 0.
     - D1 an `eXIf` after `IEND` (Make and Artist): 0. Under the partial-Exif policies (`all_pii`, `gps`, `gps_and_device`, `FreeText+Icc`, …) both say `KeptUnread` and 50 bytes stay; under `all`, `everything` and `exif10` both say `Removed`. `custom-OtherSegment` refuses `Overlap`.
     - D2 an `eXIf` and a `tXMP` after `IEND`: 0.
     - D3 an `EXIF` (case spelling, a carrier) after `IEND`: 0.
     - D4 an unparseable `eXIf` after `IEND`: 0. Partial policies refuse `Uneditable(BlockNotClean)`; whole-Exif policies agree with `Removed`.
     - D5 an `eXIf` in the walk and one after `IEND`: 0.
     - E, WebP under `Custom(Icc)` and the other 27 policies: every `fuzz/seeds/rewrite_webp/*carrier*` seed (144 files, among them `gps-carrier-list-info`, `all-carrier-list-info`, `-id3`, `-idit`, `-xml`, `-riff-nested`): 0 disagreements. `*-riff-short-size` refuses under every policy.
2. **One rule, not mirrors.**
   - `grep -rn 'fn removes_carriers\|fn removes_exif_whole\|fn exif10' src` gives one definition of each, in `src/policy.rs`.
   - `removes_carriers` is called by `audit/preview.rs` (×2), `write/png.rs` (`plan`), `write/webp.rs`, and `write/verify.rs` `verify_png` and `verify_webp`.
   - `removes_exif_whole` is called by `audit/preview.rs` and `write/exif.rs` `mode` (all planners).
   - `trailer_chunks` has one definition (`src/png/mod.rs`); the audit, the planner and `verify.rs` call it.
   - The trailer's per-chunk decision is partly a second copy: punch item 1.
3. **Fuzz harness model.**
   - Not copied from `src/`. The harness frames the trailer itself (its own length, type, data and CRC walk, with the literals 4096 and `0x7FFF_FFFF`) and types `EXIF10` and `REACH` as strings. Its unlocated-text and `iCCP` rule matches the pre-existing independent `rewrite_png_invariants.rs` (`None => FreeText`; `iCCP` → `Icc`).
   - The structure of `h_trailer_emptied` is close to `trailer_chunk_removed` (same arm order). DEC-020 amendment item 3 spells out that order, so this is acceptable.
   - It reads `meta.regions()` from the reader, as `derive_png` already did.
   - `render_invariants` takes its `Facts` from `rederive`, so its trailer is populated.
   - The always-true `PartialEq`: punch item 3.
4. **The writer is unchanged.**
   - `git diff origin/main c2d36ef --stat -- tests/golden` is empty, and `strip_output_and_records_match_the_golden_digests` passes (in the gate run).
   - The `src/write/` diff is imports, the removals of the moved items, and `verify.rs` calling `crate::png::trailer_chunks` and `removes_carriers`.
   - Moved bodies: punch item 2 (`trailer_chunks` is byte-identical apart from visibility; `exif10`, `removes_carriers` and `mode` are equivalent rewrites). `jpeg.rs` only changes an import.
5. **AC1, AC2 named cases, AC4.**
   - At `c054c40`:
     - red: `png_carriers_and_raw_profiles_…` and `webp_carriers_…`;
     - red: the `LIST`, carrier-trailer and `eXIf`-trailer named cases, and the parity test;
     - green, as the guards they are: `a_jpeg_audit_is_unchanged_by_the_carrier_rule` and the mixed-trailer case.
   - All are green at the tip.
   - `git diff --stat origin/main c2d36ef -- tests/ fuzz/` shows only `tests/preview_strip_parity.rs` (new), `tests/strip_webp.rs` (+3/−2, the 1 → 2 listed) and `fuzz/shared/audit_invariants.rs` (listed). No golden changed. The table is complete.
6. **Public API.** `git diff origin/main c2d36ef -- src | grep '^+.*\bpub ' | grep -v 'pub(crate)\|pub(super)'` gives nothing. `PngTrailer`, `TrailerChunk` and their fields, the `png_trailer` field and accessor, `trailer_chunks`, `TrailerScan`, `exif10`, `removes_exif_whole` and `removes_carriers` are all `pub(crate)` or private. `just doc` is clean.
7. **Docs.**
   - The README's two sentences and the CHANGELOG entry (1,635 of 6,379, 131 inputs, the `gps-carrier-list-info`/`LIST` case, digests unchanged) are accurate against the code and my measurements.
   - The `Disposition::Removed` doc is updated. The module docs are accurate except punch item 5.
   - DEC-020 reads "**Status: accepted (jysf, 2026-12-03).**" (commit `f085f71`, before red); its stale path is punch item 4.
   - `decisions/INDEX.md` is not tracked and was not touched in `origin/main..c2d36ef`.
8. **Red commit.** `c054c40` adds only test code: the AC1 tests in the `#[cfg(test)]` module of `preview.rs`, and `tests/preview_strip_parity.rs`. Re-run, it fails with exactly the design's 1,635. `test-before-implementation` is met (see punch item 6).
9. **Gates on 1.90.0** (clippy 0.1.90), worktree at `c2d36ef`, all exit 0:
   - `just lint`, `just lint-fuzz` (it uses clippy 0.1.100), `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`, `cargo fmt --all -- --check`, `just doc`;
   - `just validate`: 48 artifacts;
   - `just cost-audit`;
   - `rustup run stable cargo clippy --all-targets -- -D warnings`: clean on **rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1, clippy 0.1.100 (20ddd01716 2026-11-25)**;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`: 1,752 passed, 0 failed, 26 ignored (the pre-existing `#[ignore]`s), no skips;
   - 60 s `just fuzz-smoke`, all clean: `audit` 158,121 runs, `rewrite_png` 380,097, `audit_render` 32,366, `rewrite_webp` 876,939.

   `fuzz/Cargo.lock` is unmodified and `git status` is clean after the gates.

   `just decisions-audit --changed` is advisory only (DEC-020/021/022/024 touch the files, and the change is consistent with them).

   **PR #87 CI at `c2d36ef`: all 28 checks SUCCESS, mergeable.**

### Cost self-report

- **Tokens (total):** null. A delegated subagent is not shown its own token count; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 45 (estimate)
- **Source of the number:** none available to the agent (harness report, recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in the build beyond those the build handback lists (the fuzz harness update, `trailer_chunks` moved to `png`).
- **Follow-up work identified:**
  - punch item 1: single-source the PNG per-chunk rule, and add an unlocated-text/`iCCP` trailer seed;
  - punch item 4: the DEC-020 path;
  - for the lesson `hand-typed-mirrors-of-a-decision-table-drift`: this is a mirror inside `src/`, not an intentional independent model. Record it as a data point at the next walk (no recurrence of a miss yet).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?** — Little. Item 4's "byte-identical apart from visibility" did not anticipate that the spec allowed `exif10` and `removes_carriers` to be re-expressed when moved. I judged them by equivalence plus the digests.
2. **Was there a constraint or decision that should have been listed but wasn't?** — The unlocated-chunk rule (text → `FreeText`, `iCCP` → `Icc`) lives only in `write/png.rs` and in the `rewrite_png` harness. Neither DEC-021 clause 2 nor DEC-020's amendment states it outright, so the preview had to copy it from code.
3. **If you did this task again, what would you do differently?** — Plant a fault in each arm of the new rule first, before constructing inputs. The surviving plants showed the coverage gap faster than the inputs did.
