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
  id: HANDOFF-186
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-065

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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: chore/spec-065-heic-mutated-copy-red-proofs
  pr: 110
  completed_at: 2026-12-17         # YYYY-MM-DD
  notes: "Verify round 1 at f12d465a: PUNCH LIST, two S items (oracle_heic.rs dead_code allow instead of lint-silencing assertions; PROBE_MAIN doc). tokens_total null: the orchestrator records it from the task-notification usage." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-186: HEIC mutated-copy red-proofs for the read parity (SPEC-065) (verify, round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-065 to an independent `claude-opus-5-5` (verifier) for **verify round 1**. You did not design or build it. Check every claim against git and disk yourself. You make no code changes, and you return exactly one verdict.

- **PR #110**, branch `chore/spec-065-heic-mutated-copy-red-proofs`, from `origin/main` `1a761362`. Design `c29a6931`; red `a0580421`; green `0fef01b9`; timeline `c2e0236b`; cost record on top.
- Read first: `AGENTS.md`, the spec (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-065-*parity.md`: "Decided at design", the binding "Measured at design" table H1–H10, AC1–AC7, Failing Tests), the build handoff HANDOFF-185 and its handback, and the pattern it copies, `tests/webp_mutation_oracle.rs`.

## The builder's one deviation (rule on it)

`tests/support/oracle_heic.rs` has items unused by the new test crate (`WARNING_FIXTURES`, `WARNINGS_RECORD`, `unwrapped_name`), which clippy `-D warnings` rejects. The builder made `controls_are_green` assert on them to use them. The sibling modules (`oracle_jpeg.rs`, `oracle_png.rs`, `oracle_tiff.rs`, `oracle_webp.rs`) carry a module-level `#![allow(dead_code)]` instead. Judge which is right under AGENTS.md's lint policy and `just lint-no-allow`, and whether the added assertions are meaningful or only there to silence a lint.

## What to check

1. **Each mutant, independently.** For every H-test: the needle and replacement equal the table's; the fixtures and expected selectors (with their `ours`/`theirs` sides) or stale entry equal the table's; the clean fixtures are asserted clean; the control runs first through a shared helper. Run `cargo test --test heic_mutation_oracle -- --nocapture` and check every printed `MUTANT RESULT` line against the table.
2. **The assertions bite.** Beyond the builder's three, weaken at least two other H-tests (drop one expected selector, or replace an exact-list assert with nothing) in a scratch copy and show they fail; revert. Also form one fault the file does NOT test, and say whether any test catches it (informational, not a punch item unless the spec promised it).
3. **The control is not vacuous.** AC1: the probe's HEIC reading equals the in-process reading on the five named fixtures; the control covers every fixture `read_with` accepts. Confirm the probe's HEIC branch is reached (not the TIFF fallback) and that a non-HEIC fixture still goes to its own branch.
4. **No ExifTool needed (AC5).** Run the file with ExifTool off `PATH`: passes, no `SKIP` line.
5. **Nothing else moved (AC7).** `git diff --stat origin/main -- src tests/oracle-fixtures fuzz/Cargo.lock` empty; `injection_marker_does_not_leak_into_src_or_tests_support` passes; the probe change cannot alter the other three mutation files' results (run `just mutation-oracle`).
6. **Gates at the tip:** `just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just mutation-oracle`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`), `just validate`, `just cost-audit`, `gh pr checks 110`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 if you run it: never read its source, never pass `-m`, every call under `alarm 30`.
- Scratch under `/private/tmp/claude-501/spec065-verify1/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Evidence per check and the deviation ruling in this file's `## Handback`.

## Out of Scope

The spec's Non-Goals (new fixtures or records, byte mutations, live variants, writer mutants, count-only faults, reader changes, audit wiring). Making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `verdict`, `basis: agent-result`, `branch`, `pr: 110`, `completed_at`, and `tokens_total: null` with a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch (message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`) and push.
5. Reply with the verdict and the evidence for each check.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-065-heic-mutated-copy-red-proofs` / https://github.com/jysf/diamond-exif/pull/110
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** Yes, AC1–AC7 all hold at `f12d465a`. Two small punch items: the deviation (P1), and a doc line (P2).
- **For `verify`:** ⚠ PUNCH LIST at `f12d465a` (two S items, below)

Evidence, from a clean clone `/private/tmp/claude-501/spec065-verify1/repo` at `f12d465a`, with its own `CARGO_TARGET_DIR`, `RUSTUP_TOOLCHAIN=1.90.0`:

1. **Each mutant, checked one at a time (AC2, AC3, AC4).** Every needle and replacement in `tests/heic_mutation_oracle.rs` (H1 at line 364, H2 394, H3 411, H4 429, H5 461, H6 479, H7 499, H8 516, H9 548, H10 565) matches the "Measured at design" table character for character. Each is wrapped in `marked(...)` and goes through `probe::inject_replace`. Each H-test calls `control_then_mutant` (line 166), which runs `assert_control_clean` on the same fixtures before the mutant. The fixtures, the clean fixtures and the expected sides all match the table. Selector lists are asserted exactly and sorted (`named` == `sorted(want)`), never as a subset. `cargo test --test heic_mutation_oracle -- --nocapture` gave 38 passed, 0 failed, 1 ignored. The number of selectors named per `MUTANT RESULT` line:
   - H1: exif-basic 20, gps-ne-le 3 (Make + GPS pair)
   - H2: exif-in-idat 20, exif-basic 0
   - H3: base-offset-4 20, exif-basic 0
   - H4: split-two-extents 10 (8 ExifIFD + GPS pair, all `ours=None`), exif-basic 0
   - H5: exif-basic 20, xmp-basic 1 (CreatorTool)
   - H6: rmkn-then-exif-item 20 (both sides `Some`, swapped), item-then-rmkn 0
   - H7: uuid-xmp 1 (CreatorTool), xmp-basic 0
   - H8: udta-rmkn 20 (`None`), item-then-rmkn 16 last-wins (both `Some`), rmkn-then-item 4 first-wins (both `Some`)
   - H9: icc-valid 1 (ICC), icc-junk 0 unexplained and 1 stale `heic-icc-profile-not-validated`
   - H10: xmp-basic 1 (CreatorTool), xmp-garbage 0 unexplained and 1 stale `heic-xmp-content-not-parsed`

   All ten match the table. The needle-uniqueness block (lines 637–666) covers all ten needles.
2. **The assertions bite.** I weakened four tests in a scratch copy, none of them the builder's H4/H7/H9:
   - H1: expected gps-ne-le without `IFD0:Make`
   - H2: asserted `heic-exif-basic` reads nothing instead of clean
   - H6: expected 19 of the 20 selectors
   - H10: expected the stale entry to name `heic-icc-profile-not-validated`

   All four FAILED with the left/right diff shown, and I then restored the file. **Fault not tested:** I dropped `SIGM` from `(Ctx::Udta, b"RMKN" | b"SIGM")` in `src/heic/walk.rs` (scratch clone only). The parity replay `tests/heic_oracle.rs` (55 pass), `heic_walk` and `heic_items_oracle` stay green, because no parity fixture carries SIGM. `tests/heic_metadata.rs` catches it (3 failures, e.g. `tiffs_outside_items_are_located_as_exif_blocks_with_a_box_source`). `heic_mutation_oracle` fails only because H8's needle no longer matches, so its needle guard fires; that is not a parity detection. This is informational: the spec promised only the ten faults, and it sends locate-only faults to `heic_metadata.rs`.
3. **The control is not vacuous (AC1).** `controls_are_green` filters `oracle_heic::fixtures()` by `read_with(..).is_ok()`, asserts that all 14 mutant fixtures are in that set, and runs one clean control over all of them. It then checks that the probe's reading equals the in-process `read_with` + `read_heic_all` reading on the five named fixtures (lines 324–335).
   - **The HEIC branch is reached.** `heic_probe` asserts 22 fields per run (line 142), and the TIFF fallback prints 20. At the red commit `a0580421`, re-run in a scratch worktree, `controls_are_green` and all ten H-tests FAILED with `PARSE-ERROR NotTiff { mark: [0, 0] }`, so before the change HEIC fell through to TIFF.
   - **Other formats still reach their own branch.** The JPEG, PNG and RIFF branches come before the `ftyp` branch, and `just mutation-oracle`'s other three files pass unchanged.
4. **No ExifTool needed (AC5).** I ran `env PATH=$HOME/.cargo/bin:/usr/bin:/bin` (where `command -v exiftool` finds nothing) then `cargo test --test heic_mutation_oracle`: 38 passed, 0 `SKIP` lines.
5. **Nothing else moved (AC7).**
   - `git diff --stat 1a761362 -- src tests/oracle-fixtures fuzz/Cargo.lock` is empty. The full diff is `app.just` (+1 file in the recipe), `tests/heic_mutation_oracle.rs` (new), `tests/support/probe.rs` (+16), and specs/handoffs/stage docs.
   - `injection_marker_does_not_leak_into_src_or_tests_support` passes.
   - `just mutation-oracle`: mutation_oracle 71, png 46, webp 47 and heic 38 passed, 0 failed.
6. **Gates at `f12d465a`:**
   - `just lint` 0, `just lint-fuzz` 0 (`fuzz/Cargo.lock` unchanged, `git status` clean), `cargo fmt --check` 0
   - `cargo +stable clippy --all-targets -- -D warnings` 0
   - `just lint-no-allow` 0, `just forbid-unsafe` 0, `just doc` 0, `just mutation-oracle` 0
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (ExifTool 13.55): 2227 passed, 0 failed, 32 ignored, 0 `SKIP`. This equals the builder's 2227.
   - `just validate` 0, `just cost-audit` 0
   - `gh pr checks 110`: every check passes except `rust / test (with pinned ExifTool, oracle REQUIRED)`, which was still pending when I wrote this. The orchestrator should confirm it is green before ship.

**Ruling on the builder's deviation (the lint-silencing assertions): wrong choice. It is punch item P1.**
- **The repo has no rule against this `allow`.** AGENTS.md has no rule against `#[allow(dead_code)]` in test support. `just lint-no-allow` is `cargo clippy --lib` with `-F` on the five panic lints only, so it never sees `tests/`. 40 of the 41 files in `tests/support/` carry a module-level `#![allow(dead_code)]`, and `oracle_heic.rs` is the only one without it. The builder's premise, "the repo forbids allow" (in HANDOFF-185 and in the test comment at lines 301–304), is false.
- **The added assertions only silence the lint.** The three checks are true, but they test nothing SPEC-065 asks for. `tests/heic_oracle.rs` already uses `WARNING_FIXTURES` (line 1348), `WARNINGS_RECORD` (line 419) and `unwrapped_name` (line 278). They tie the AC1 control to unrelated items.
- **The fix works.** In scratch I added the `allow` and deleted lines 301–315. Clippy `--all-targets -D warnings` then passes on both 1.90.0 and stable, and `lint-no-allow` passes.

**Punch list:**
- **P1 (S)** `tests/support/oracle_heic.rs`, line 25 (before `use crate::oracle_png;`): add `#![allow(dead_code)]` with a blank line after it, like the sibling `oracle_*.rs` files. In `tests/heic_mutation_oracle.rs`, delete lines 301–315 (the comment and the `WARNING_FIXTURES` / `WARNINGS_RECORD` / `unwrapped_name` assertions). Re-run clippy `--all-targets -D warnings` (1.90.0 and stable) and the file.
- **P2 (S)** `tests/support/probe.rs`, lines 214–221 (the `PROBE_MAIN` doc): it still says "Anything else is parsed with `exif_core::tiff::Container`". Add the RIFF → `webp::read` and `ftyp` at 4..8 → `heic::metadata::read_with` branches. The module doc (lines 28–30) already lists HEIC, but this paragraph is now wrong for two formats.

### Cost self-report

- **Tokens (total):** null (the orchestrator records it from the task-notification usage)
- **Estimated USD:** null
- **Duration (minutes):** null (the orchestrator records it)
- **Source of the number:** harness report, recorded by the orchestrator

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** I am not the builder and made none. I ruled on the builder's deviation above (P1).
- **Follow-up work identified:**
  - (informational) No parity fixture exercises `SIGM`, `CMT1`, `MVTG` or `udta XMP_`, so a locate fault on them shows only in `heic_metadata.rs`, not in parity. This is by design (SPEC-065 Non-Goals), so it is not a backlog item.
  - (informational) `guidance/toolchain-brief.md` line 24 still describes `just mutation-oracle` as `cargo test --test mutation_oracle` only. This predates SPEC-065 (png/webp were already missing).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The handoff named the deviation and the sibling pattern clearly.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That `lint-no-allow` is `--lib`-only and that `#![allow(dead_code)]` is the accepted pattern in `tests/support/`. The build handoff said "no `#[allow]`" without that scope, which misled the builder.

3. **If you did this task again, what would you do differently?**
   — Run the full suite first in the background, and run the scratch bites and the alternative-fix check while it runs.
