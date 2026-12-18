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
  id: HANDOFF-187
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-17
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-063

project:
  id: PROJ-001
  stage: STAGE-020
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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: chore/spec-063-heic-audit-wiring
  pr: 111
  completed_at: 2026-12-17               # YYYY-MM-DD
  notes: "tokens_total is null: the subagent has no usage counter, the orchestrator records it from the harness report. Two deviations: AC8 unread-box-only is unreadable not issues; AC1-AC7 tests live in tests/audit_heic.rs"                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-187: HEIC audit wiring (SPEC-063) (build, part A then part B)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-063 to `claude-sonnet-5-5` (implementer) for the **build** cycle. You share no memory with the architect; this file and the files it names are your whole context.

- **Branch** `chore/spec-063-heic-audit-wiring`, from `origin/main` `9ca3534c`; the design commit is on it. The architect opens the PR.
- Read first, in order:
  1. `AGENTS.md` (conventions; the five-lint deny set and `lint-no-allow` apply to `src/` (`--lib`); test support files may carry `#![allow(dead_code)]` like their siblings);
  2. the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-063-heic-audit-wiring-sniffed-heic-becomes-a-read-kind-findings.md`, all of it. "Decided at design" and the box-type table in "Measured at design" are binding; jysf chose both HEIC rules;
  3. the DEC-020 amendment of 2026-12-17 at the end of `decisions/DEC-020-*.md` (proposed; check it against your code and report any mismatch);
  4. SPEC-032's archived spec (`projects/PROJ-001-diamond-exif-m1/specs/done/SPEC-032-*.md`) and the code it produced: `audit_webp` in `src/audit/mod.rs`, `TEXT_KEYWORDS` in `src/audit/category.rs`, `tests/audit_png_webp_oracle.rs`.

## What to do

Tests first (red), then the code (green), in two parts:

- **Part A:** `src/audit` (kind, `audit_heic`, the value-less mode for joined blocks, the box-type table) and `src/write` (`strip` refusal), with their unit tests from "Failing Tests". Red commit, then green commit. **Stop point:** if your budget is near after Part A, run the gates, fill the handback (say Part B is not done) and hand back.
- **Part B:** report renderers, CLI read gate and exit codes, fuzz seeds for `audit` and `audit_render` (from `fuzz/seeds/heic_boxes`, by the existing seed script) with `tests/fuzz_layout.rs` pins, `tests/audit_heic_oracle.rs` (category presence: replay, perturbation red-proof, live gated, exact reads-more pins), README. Red commit, then green commit.

Rules:
- Do not change an assertion to fit an outcome. A measured result that differs from the spec (for example a box-type row ExifTool names differently, or a fixture the category-presence rule does not fit) is reported as a deviation with the evidence.
- The reads-more pins in `tests/audit_heic_oracle.rs` are computed from the replay and listed exactly; each must be a fixture where the audit is **not clean**. A pin where the audit is clean is a defect to report, not to pin.
- No ExifTool record changes (`just oracle-record` twice leaves no diff). Leave `fuzz/Cargo.lock` unmodified. Do not edit `decisions/INDEX.md`.

## Gates (after the last source edit)

`just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`), `just mutation-oracle`, `just oracle-record` twice (no diff), `just fuzz-smoke audit`, `just fuzz-smoke audit_render`, then `just validate` and `just cost-audit` after the handback edit.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`. BSD `sed -i` needs `''`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, every call under `alarm 30`. The design's fixture dumps are at `/private/tmp/claude-501/spec063d/fx/` (read-only for you).
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository. Scratch under `/private/tmp/claude-501/spec063-build/`.
- Never run a bare `git stash`. Never kill a process you did not start. Never merge, open a PR or enable auto-merge. Leave no background processes.
- Commits end `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables

Red and green commits per part, pushed; the handback filled with SHAs, the printed red failures, evidence per AC, the reads-more pin list with each fixture's `failed_blocks`, the box-type table test output, diff evidence, gates and deviations.

## Out of Scope

The spec's Non-Goals: strip or sanitise HEIC, decoding QuickTime/XMP/ICC, C2PA in HEIC, HEIC inventory parity, new categories or flags, a release, SPEC-066.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `basis: agent-result`, `branch`, `pr` (given by the architect, or null), `completed_at`, and `tokens_total: null` with a note that the orchestrator records it. Do not estimate tokens or duration.
2. Fill the `## Handback

### Execution notes

- **Branch / PR:** chore/spec-063-heic-audit-wiring / PR #111
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** yes, with the deviations below (AC8 status of an unread-box-only HEIC is `unreadable`, not `issues`).
- **Commits:** part A red d9e4e563, part A green c1e5fbbd, part B red 2d36650d, part B green 5f6ce9db (CLI gate), 2448ebc7 (fuzz models, seeds, pins), 0c69f0aa (rustfmt), 845e3955 (seed-count pins, mutant text), then the DEC-020 clause 6 wording and this handback.
- **Red failures:** part A red, 12 failing tests (output `/private/tmp/claude-501/spec063-build/red-a.txt`): lib `heic_box_categories_row_by_row`, `strip_refuses_heic_for_every_policy`; `tests/audit_heic`: `audit_of_a_heic_is_the_heic_kind`, `an_unreadable_heic_is_never_clean`, `every_heic_exif_block_is_inventoried_without_merge` (0 vs 24), `a_joined_exif_block_has_its_tags_and_no_values` (0 vs 4 GPS), `an_unsplit_block_borrows_the_input`, `heic_xmp_and_icc_are_regions`, `a_counted_box_is_a_carrier_under_its_box_type_category`, `the_user_data_strings_give_twelve_findings` (0 vs 12), `anything_unread_makes_a_heic_not_clean`, `a_clean_heic_is_clean`. Part B red: `cli::a_heic_is_audited_and_read_only_and_gif_is_still_unsupported` failed (status `issues`, container heic, 0 vs 1 failed blocks) against the unchanged read gate.
- **Evidence per AC:** AC1 kind and strip refusal: `tests/audit_heic.rs`, `src/write` unit test. AC2 blocks and joined without values: `tests/audit_heic.rs` (24 items, 4 GPS in the split fixture, all values None). AC3 box types: `src/audit/category.rs` 19-row table tests plus `tests/audit_heic.rs` (12 user-data strings give 12 findings). AC4 regions: `heic_xmp_and_icc_are_regions`. AC5 never clean: failed-block tests. AC6/AC7 preview and strip: `tests/audit_heic.rs`, `tests/strip.rs`. AC8 CLI and renderers: `tests/cli.rs`, `tests/report_render.rs` (text, JSON, CSV), README. Oracle: `tests/audit_heic_oracle.rs` (replay, perturbed record red-proof, live gated; ExifTool 13.55 live run passed). Fuzz: `audit` and `audit_render` models extended in `fuzz/shared`, `heic-` copies of all 225 `heic_boxes` seeds in `fuzz/seeds/audit` (465 total), three HEIC `audit_render` seeds (32 total), pins and plants in `tests/fuzz_layout.rs`; `just fuzz-smoke audit` and `audit_render` ran 60 s each clean.
- **Reads-more pins** (ExifTool prints GPS, the audit has no Gps finding; every one is NOT clean, asserted by `the_reads_more_pins_are_exact`; all `gps`): heic-canon-cmt4-only, heic-exif-17-items-gps-last, heic-exif-extent-twice, heic-meta-keys-location-iso6709, heic-moof-traf-meta-keys-location, heic-moov-meta-ilst-xyz, heic-moov-udta-meta-ilst-gps-coordinates, heic-seed-item-v5-17-valid-gps-last, heic-seed-item-v7-exif-extent-twice, heic-seed-item-v8-issue-cap-hides-the-flag. Each has `failed_blocks` of 1 (the 17-items fixtures carry 1 unread item; the meta/ilst and CMT4 ones 1 counted box; `item-v8` the unread count kept outside the capped issue list). A further 19 inputs are in `LOCATES_MORE` (audit has a finding, ExifTool prints none: raw `UserData_xyz` outside any selector, unparsed XMP, unvalidated ICC, and the Exif-reads-more shapes).
- **Box-type table test output:** `heic_box_categories_row_by_row` passes all 19 rows; `an_unknown_box_type_is_other_segment` passes.
- **Diff evidence:** `fuzz/Cargo.lock` unchanged; `just oracle-record` run twice leaves `git status` clean.
- **Gates:** `just lint`, `just lint-fuzz`, `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc` all pass; `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 2292 passed, 0 failed, 34 ignored, 0 SKIP lines; `just mutation-oracle` passes; `just oracle-record` x2 no diff; `just fuzz-smoke audit` and `audit_render` pass.

### Cost self-report

- **Tokens (total):** null: the subagent has no usage counter; the orchestrator records it from the harness report.
- **Estimated USD:** null
- **Duration (minutes):** not measured
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none (DEC-020 amendment of 2026-12-17 clause 6 reworded to match the code).
- **Deviations from spec:**
  - AC8 says a HEIC with only an unread box is `issues`; per AC6 and clause 4 a counted box is a failed block, so the status is `unreadable` (exit 3), as for PNG and WebP. `tests/cli.rs` asserts `unreadable`.
  - The AC1-AC7 tests live in `tests/audit_heic.rs`, not `src/audit/heic_tests.rs`, because the fixtures are under `tests/support`.
  - `unreadable(Heic)` is unreachable for a sniffed HEIC (it is at least 8 bytes).
  - A box inside a `uuid` payload takes the `uuid` box index as segment.
  - The box-type table maps `mvhd`, `tkhd`, `mdhd` to `Timestamps` unconditionally; the DEC text says "a dated" one. Not distinguished by the code; for the verifier to confirm.
  - Existing tests that expected `Unsupported(Heic)` were updated (`tests/audit_png_webp.rs`, `tests/strip.rs`, `src/audit/mod.rs`, `tests/cli.rs`, seed-count pins in `tests/audit_model.rs`, `tests/policy_preview.rs`, `tests/fuzz_layout.rs`); `tests/mutation_oracle.rs` mutant text gained `value: None`.
  - `inventory_corpus.rs` skips `heic-` audit seeds so the pinned inventory records do not move.
- **Follow-up work identified:** none beyond the verify.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — AC8's `issues` for an unread-box-only HEIC contradicted the failed-block rule; and which tests pin seed counts across the repo.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The list of tests that pin the audit seed count (`audit_model`, `policy_preview`, `fuzz_layout`, inventory corpus) and the mutant text in `mutation_oracle`.

3. **If you did this task again, what would you do differently?**
   — Grep for seed-count pins and mutant source text before adding seeds or struct fields, and run `cargo test --no-fail-fast` once early.
