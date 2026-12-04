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
  id: HANDOFF-117
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model)
  verdict: null                    # verify handoffs only
  basis: agent-result
  tokens_total: null               # not exposed to the subagent; the orchestrator records the harness figure
  estimated_usd: null
  duration_minutes: null
  branch: feat/spec-046-preview-carrier-parity
  pr: https://github.com/jysf/diamond-exif/pull/87
  completed_at: 2026-12-03
  notes: "tokens_total is null on purpose: a delegated subagent is not shown its own token count, so the orchestrator records the harness figure."
  synced_at: null                  # stamped by `just handback-sync` - do not edit
---

# HANDOFF-117: Preview parity for PNG and WebP carriers (#1), build

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-046 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in one part: AC1 to AC6, ending with every gate green and the PR opened.

The design is measured and prototyped. **DEC-020's amendment of 2026-12-03 is normative.** Before you start, check its status line in `decisions/DEC-020-*.md`. If it still says "proposed", stop and report.

The spec is the source of truth. If a measurement does not reproduce, stop and report; do not change the design to fit. The measurements to check:
- 1,635 of 6,379 region findings disagree today;
- the carrier rule alone leaves 18 trailer cases.

The same applies to an expectation that changes outside the three classes (`Carrier`, `RawProfile`, an emptied PNG trailer).

## Context the Receiving Agent Needs

### Read first, in this order

1. `AGENTS.md` §11, §12, §13, §15 ("During build" and "During ship", for the CHANGELOG rule).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-046-preview-parity-for-png-and-webp-carriers-1-one-shared-carrie.md`. Read the Design measurements, Design, Inputs, Outputs, AC1 to AC6, Failing Tests, Non-Goals and Notes.
4. **The decisions:**
   - `decisions/DEC-020-*.md`, the 2026-11-24 and 2026-12-03 amendments;
   - `decisions/DEC-021-*.md`, clause 4 and the SPEC-037 clarifications;
   - `decisions/DEC-022-*.md`, clause 4;
   - `decisions/DEC-009-*.md`, rule 2.
5. The code named under the spec's Inputs.
6. **The probe:** `/private/tmp/claude-501/spec046-design/probe/src/parity.rs`, with its outputs `parity-main-all.txt` and `parity-proto.txt`, and the prototype change in `/private/tmp/claude-501/spec046-design/tree/src/audit/preview.rs`. The prototype is a sketch: it calls the rule through `write`, and the build moves the rule to `policy`. Copy the probe to your own scratch directory and point its path dependency at your checkout.

### Order of work

1. **Red commit.** It holds:
   - the AC1 unit tests;
   - `tests/preview_strip_parity.rs`, the AC2 test and its four named cases.

   Show red, all with the writer and preview unchanged:
   - 1,635 disagreements;
   - the carrier and raw-profile unit tests;
   - the `LIST`, carrier-trailer and `eXIf`-trailer named cases.
2. **Green commit(s):**
   - move the rule;
   - apply it in the preview;
   - record the trailer facts in the audit and apply the trailer rule;
   - update the docs and the README sentence;
   - write the CHANGELOG entry.
3. **Expectations.** Update the existing tests and goldens that encoded the old preview. Each change goes in the handback table: file, test or golden line, old disposition, new disposition, class.
4. **Prove it.** The probe shows 0 disagreements at green, and the parity test passes.
5. Gates, push, PR.

### Constraints

- `test-before-implementation`: the red commit comes first.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty.
- `#![forbid(unsafe_code)]`, and the five-lint deny set in `src/`.
- No new public item. Do not re-bless `tests/golden/strip-digests.txt`: the writer must not change.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- Clippy on latest stable with `rustup run stable cargo clippy --all-targets -- -D warnings`. Report the version that answered; a 1.98.0 toolchain is also installed and is not latest.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 for the oracle tests: run it, never read it, **never pass `-m`**.
- Scratch work goes under `/private/tmp/claude-501/spec046-build/`, with its own `CARGO_TARGET_DIR`.

### Housekeeping

- Commit on `feat/spec-046-preview-carrier-parity` (it holds the design commit), push, and open the PR against `main`.
  - The PR description names HANDOFF-117, SPEC-046, STAGE-016, PROJ-001, DEC-009, DEC-020, DEC-021 and DEC-022, and ends with "🤖 Generated with [Claude Code](https://claude.com/claude-code)".
  - Commit messages end with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>".
  - Never merge the PR.
- Leave `fuzz/Cargo.lock` unmodified. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background, and wait for it to finish before you report. Leave no background processes.

## Expected Deliverables

Write all of this into this file's `## Handback

### Execution notes

- **Branch / PR:** `feat/spec-046-preview-carrier-parity`, https://github.com/jysf/diamond-exif/pull/87 (not merged).
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** yes (AC1 to AC6). DEC-020's 2026-12-03 amendment read "accepted (jysf, 2026-12-03)" before the build.
- **Commits:** red `c054c40710348ad5d9cb25e9234fd6bc1feb3b4b`; green `8d5c9f2f8b13d82ddd1d04725a00ef6df48bc8ed`; a third commit holds this handback.

**Red evidence (c054c40, writer and preview unchanged).**
- `tests/preview_strip_parity.rs`: 131 inputs, 6,379 region findings compared, 500 strips refused (skipped), **1,635 findings in 707 disagreeing groups**. The test reports findings and groups; the 1,635 is the design's figure, reproduced.
- Red: `preview_dispositions_match_what_strip_removed`, `a_webp_list_info_chunk_previews_removed_under_gps_as_the_strip_removes_it` (`[KeptUnread]`), `a_png_trailer_of_carriers_previews_removed_under_gps` (`[KeptUnread]`), `a_png_trailer_exif_chunk_previews_removed_under_all` (`[KeptUnread]`).
- Guard, green at red as designed: `a_png_trailer_with_a_carrier_and_a_kept_chunk_stays_kept_unread_under_gps`.
- Unit tests in `src/audit/preview.rs`: `png_carriers_and_raw_profiles_are_removed_where_the_strip_removes_them` and `webp_carriers_are_removed_where_the_strip_removes_them` red; `a_jpeg_audit_is_unchanged_by_the_carrier_rule` is a guard.

**Green.**
- The parity test prints: `inputs: 131; region findings compared: 6379; strips refused (skipped): 500; disagreeing groups: 0; findings in them: 0`.
- The design's probe, copied and pointed at this checkout, prints `region findings compared: 6379; disagreements: 0`.
- Named cases pass. `tests/strip_digests.rs` passes with `tests/golden/strip-digests.txt` unchanged (no golden changed).

**Changed expectations (AC4).** Only one assertion in an existing test file changed. No change fell outside the three classes.

| File | Test or golden | Old | New | Class |
|---|---|---|---|---|
| `tests/strip_webp.rs` | `a_working_strip_and_strippable_true_agree_for_webp`: `preview(All).counts().removed` over a WebP with `LIST` and `XMP ` | 1 (the `LIST` carrier finding `KeptUnread`) | 2 (the `LIST` is `Removed`, as the strip removes it) | Carrier |
| `fuzz/shared/audit_invariants.rs` | the harness's independent re-derivation of the preview (`h_want`), shared by `tests/fuzz_layout.rs` and `tests/report_render.rs` and the `audit` and `audit_render` fuzz targets; it failed 4 tests until updated: `audit_harness_holds_on_every_seed_and_degenerate_inputs`, `preview_guards_hold_on_every_seed_and_degenerate_inputs` (seed `audit/png-meta-raw-xmp-ztxt`, `gps`, finding 0), `each_preview_guard_goes_red_alone_when_planted` and `every_seed_every_policy_every_option_renders_well_formed_output` (seed `audit-png-two-exif-regions`, finding 10) | PNG/WebP `Carrier` and `RawProfile` findings `kept_unread` under presets that keep `OtherSegment`; PNG `Trailer` `kept_unread` | `removed` by an independent typed carrier rule and a trailer rule from the harness's own framing of the bytes after `IEND` | Carrier, RawProfile, emptied trailer |

Passing unchanged, as the handoff expected to check: `tests/policy_preview.rs`, `tests/audit_png_webp.rs`, `tests/report_formats.rs`, `tests/cli.rs`, `tests/strip_png.rs`, and the `tests/golden/report-png-webp.*` goldens (none of their inputs holds a carrier, a raw profile or an emptied trailer under a previewed policy). `tests/report_render.rs` and `tests/fuzz_layout.rs` changed only through the harness above.

**AC3 grep.** One definition each, all in `src/policy.rs`: `removes_carriers` (`pub(crate)`), `removes_exif_whole` (`pub(crate)`, new), `exif10` (moved from `write/exif.rs`, `pub(crate)`). Callers of `removes_carriers`: `audit/preview.rs` (two), `write/png.rs:107`, `write/webp.rs:79`, `write/verify.rs:274` and `:468`. Callers of `removes_exif_whole`: `audit/preview.rs:162` and `write/exif.rs:820` (`mode`, which the PNG, WebP, JPEG and TIFF planners use). The trailer framing `trailer_chunks` moved next to `frame` in `src/png/mod.rs` (`pub(crate)`, one definition) and is called by the PNG planner, `write/verify.rs:234` and the audit (`audit/mod.rs:704`). `removes_carriers` is no longer re-exported from `write`.

**Trailer mechanism.** `FileAudit` gains a crate-private `png_trailer: Option<PngTrailer>` (`pub(crate) fn png_trailer()`), recorded in `audit_png` from `png::trailer_chunks`, the planner's own scan: `fully_framed` (the scan stopped at the end of the input and the cap did not stop it) and, per framed chunk, its type and the `(RegionKind, Category)` of the region the reader located at its start. The preview applies the planner's per-chunk rules to that record (`eXIf` by `removes_exif_whole`; a located `Carrier` or `RawProfile` by `removes_carriers`; any other located region by its category; an unlocated `tEXt`, `zTXt`, `iTXt`, `iCCP` or `tIME` by the category the planner gives it; anything else stays). The trailer finding is `Removed` when `fully_framed`, the chunk list is non-empty and every chunk is removed. No public item, no I/O, no new dependency.

**CHANGELOG** (`[Unreleased]` / `### Fixed`): "The PNG and WebP policy preview now shows what the strip does to carriers, raw profiles and an emptied trailer (SPEC-046, review finding #1, DEC-020 amendment of 2026-12-03)", with the 1,635 of 6,379 figure over 131 inputs and 22 policies, the `gps-carrier-list-info` / `LIST` case, and the unchanged writer.

**README:** one sentence added to each of the PNG and WebP strip paragraphs. PNG: "The preview shows the carriers and raw profiles as removed under every preset, as the strip removes them, and the bytes after `IEND` as removed whole under `OtherSegment` or when the strip empties them (every byte in a framed chunk that the policy removes); a test strips every seed under 22 policies and compares the two." WebP: "the preview shows every one of these carriers as removed under every preset, as the strip removes them (a test strips every seed under 22 policies and compares the two)."

**Gates (all green).**
- `just lint` (fmt, `rustfmt --check fuzz/shared/*.rs`, clippy 1.90.0), `just lint-fuzz` (clippy 0.1.100), `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`, `just doc`, `just validate` (48 artifacts), `just cost-audit`, `cargo fmt --check`.
- Clippy on latest stable: `rustup run stable cargo clippy --all-targets -- -D warnings` answered with **rustc/cargo 1.100.1 (2026-11-05), clippy 0.1.100**; clean.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`: 1,752 passed, 0 failed, 26 ignored (the pre-existing `#[ignore]`s), no skips.
- 60 s fuzz smokes, all clean: `audit` 165,673 runs; `audit_render` 32,048; `rewrite_png` 233,209; `rewrite_webp` 902,810. `fuzz/Cargo.lock` unmodified; `decisions/INDEX.md` not committed.

### Cost self-report

- **Tokens (total):** null. A delegated subagent is not shown its own token count; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** not measured
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The fuzz harness model `fuzz/shared/audit_invariants.rs` needed updating (an independent preview model that the spec's Outputs did not list); it follows the same three classes. Its `Facts` gains a model-only `trailer` field whose `PartialEq` is always true, because the library's record is crate-private.
  - `trailer_chunks` moved to `src/png/mod.rs` so the audit can call it without depending on the writer module.
  - The parity test counts disagreeing findings (the design's unit) as well as groups.
- **Follow-up work identified:** none. WebP showed no class outside the list.

### Reflection

1. **What was unclear in the spec or handoff that slowed you down?** The spec's Outputs did not mention the fuzz harness's independent preview model, which also encodes rule 2 and failed four tests until it was updated.
2. **Was there a constraint or decision that should have been listed but wasn't?** `fuzz/shared/audit_invariants.rs` belongs under Inputs and Outputs, with the note that its `Facts` cannot see crate-private records.
3. **If you did this task again, what would you do differently?** Run the whole suite right after the red commit to find every consumer of the old preview, instead of after the fix.
