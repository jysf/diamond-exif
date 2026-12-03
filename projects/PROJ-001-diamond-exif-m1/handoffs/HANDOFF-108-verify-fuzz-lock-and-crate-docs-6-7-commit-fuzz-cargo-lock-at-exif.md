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
  id: HANDOFF-108
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-043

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
  duration_minutes: 35
  branch: claude/spec-043-verify2
  pr: https://github.com/jysf/diamond-exif/pull/83
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Verifier subagent; it cannot read its own token count, so tokens_total is null and the orchestrator records the harness figure. Verdict PUNCH LIST at ab92a0a: three items, all L (two wrong forms the --locked text check still accepts, one of them silently; the HANDOFF-107 handback omits evidence its brief asked for). L2, L3, scope, the red commit and every gate are clean."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-108: SPEC-043 L1 to L3 follow-up, verify

## Delegation Summary

`claude-opus-5-5` (architect) hands the SPEC-043 L1 to L3 follow-up to an independent `claude-opus-5-5` verifier. HANDOFF-106 approved SPEC-043 (PR #82, merged as `d8c6ca1`) but left three low-severity observations. jysf asked for them to be fixed before ship. One run of `claude-sonnet-5-5` fixed them from HANDOFF-107 on `feat/spec-043-l1-l3` (PR #83):
- red `dc681d4`;
- green `afaf06a`;
- handback commits after those.

You did not write this change. Review it cold. The change: `git diff origin/main origin/feat/spec-043-l1-l3`.

**What the builder reported:**
- **L1:** a new shared `fuzz_clippy_locked_problems(ci, just)` with a red-proof over seven mutants. Five were accepted at red and all are rejected at green.
- **L2:** `fuzz_lock_problems` now requires exactly one `exif-core` entry. A duplicate entry appended after the real one was accepted at red and is rejected at green.
- **L3:** one sentence in `src/lib.rs` reworded per container, checked against `src/{jpeg,png,webp}/metadata.rs` and `src/audit/category.rs`.
- 37 `release_layout` tests pass; all gates are green.

**Read first:**
- `AGENTS.md` §15 "During verify".
- `guidance/toolchain-brief.md`.
- SPEC-043 (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-043-*.md`).
- HANDOFF-106's `## Handback`, for L1 to L3 as found.
- HANDOFF-107: the brief and its handback.

## What to establish (evidence for each, not opinion)

1. **L1 really guards.** In scratch copies of the real `ci.yml` and `app.just`, confirm `fuzz_clippy_locked_problems` rejects each of HANDOFF-106's three mutants and an outright drop. Then try faults the builder did not list:
   - `--locked` on a line of the recipe after the invocation ends (no `\` continuation);
   - the invocation split differently across lines;
   - `--locked=true` or `--frozen`;
   - a second fuzz clippy line in CI.

   Say whether each goes red and whether it should. A guard that rejects an equivalent correct form is a note; one that accepts a wrong form is a finding. Check that the comment stripping (`split(" #")`) cannot make the check pass vacuously or fail on the real files. Confirm the green test and the red-proof call the same function.
2. **L2.** Confirm a duplicate entry before or after the real one is rejected, the existing cases still are, and the real `fuzz/Cargo.lock` passes.
3. **L3.** Check every clause of the new sentence against the code: which readers locate XMP, ICC and IPTC per container, and what "in TIFF such blocks are ordinary IFD entries" means for the TIFF reader. Confirm the `src/` diff is doc comments only, and that `just doc` passes on 1.90.0 and stable.
4. **Red commit.** Judge whether `dc681d4` meets `test-before-implementation`: the new tests red at that commit for the stated reasons.
5. **Scope.** `app.just`, `.github/workflows/ci.yml` and `fuzz/Cargo.lock` are unchanged against `origin/main`; nothing outside L1 to L3 changed.
6. **Gates on 1.90.0, and clippy on latest stable too:**
   - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (no skips);
   - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`.

   Report PR #83's CI state at the tip.

## Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, **never pass `-m`**.
- Scratch copies with their own `CARGO_TARGET_DIR`s, under `/private/tmp/claude-501/spec043-verify2/`.

## Housekeeping

- Work on your own branch, `claude/spec-043-verify2`, from the PR tip. Commit only the handback (this file and anything `just handback-sync` needs), push it, and say so. Do not push to the feature branch.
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
- STAGE-016's other specs.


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

- **Branch / PR:** verified PR https://github.com/jysf/diamond-exif/pull/83 (`feat/spec-043-l1-l3`) at `ab92a0a`; this handback is on `claude/spec-043-verify2`.
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** L2 and L3 yes. L1 mostly: the three HANDOFF-106 mutants and an outright drop are rejected, but two wrong forms the brief did not list still pass (punch items 1 and 2).
- **For `verify`:** ⚠ **PUNCH LIST at `ab92a0a`**: three items, all L. Code otherwise sound; the shipped `ci.yml`, `app.just` and lock are correct and every gate is green.

Toolchains: 1.90.0 (`RUSTUP_TOOLCHAIN`, clippy 0.1.90) and stable (clippy 0.1.100). ExifTool 13.55. Scratch: clones of the tip (`ab92a0a`), the red commit (`dc681d4`) and a mutant copy under `/private/tmp/claude-501/spec043-verify2/`, each with its own `CARGO_TARGET_DIR`. The mutant table is a throwaway test appended to `tests/release_layout.rs` in the mutant copy only; it calls `fuzz_clippy_locked_problems` and `fuzz_lock_problems` on 34 mutated copies of the real `ci.yml`, `app.just` and `fuzz/Cargo.lock`.

**1. L1, `fuzz_clippy_locked_problems`.**
- Same function: `fuzz_clippy_and_lint_fuzz_read_the_lock_locked` and `red_proof_fuzz_clippy_locked_check_rejects_mutants` both call `fuzz_clippy_locked_problems(ci, just)`; the red-proof first asserts it is empty on the real files.
- Real files: accepted. The comment stripping cannot fail on them: no recipe line of `lint-fuzz` contains ` #`.
- Rejected (right): HANDOFF-106's three (CI `--locked` after ` -- `; recipe `--locked` only on the `clippy --version` probe; recipe flag removed with `# --locked` trailing), recipe `--locked` after ` -- `, the flag dropped from CI and from the recipe, a whole-line `# --locked` after the invocation, `--locked` (and `echo --locked`) on a recipe line after the invocation ends, ` -- ` moved to its own continuation line with `--locked` after it, a `# note \` comment line in the middle of the continuation (just joins it, so the shell comments out the rest: rejected, right), a second unlocked invocation or CI step placed **before** the locked one, `--locked` only in a CI step `name:`.
- Accepted, correctly: the invocation on one line, `--locked` on its own continuation line, `--locked` on the `PATH=... clippy` line.
- Rejected though correct (notes, not findings): `--frozen` (implies `--locked`) in CI or the recipe; the CI step as a `run: |` block split over lines (only the first line is read); the recipe split as `PATH=... \` then `cargo +stable clippy \` ("no invocation").
- Accepted though wrong:
  - `--locked=true` and `--lockedx` (substring match). Not findings: cargo 1.90.0 and stable both refuse them ("unexpected value 'true' for '--locked'", "unexpected argument '--lockedx'"), so the gate fails loudly.
  - **A comment the check does not see as one** (punch item 1). Recipe: `--manifest-path fuzz/Cargo.toml --all-targets<TAB># --locked` (the ` -- -D warnings` also removed). `split(" #")` misses a tab; the shell does not (checked with a scratch justfile: the command ran with `--all-targets` only). CI: `run: cargo clippy --manifest-path fuzz/Cargo.toml --all-targets # --locked`: `without_comments` drops only whole-line comments, and YAML ends the plain scalar at ` #` (checked with PyYAML: the value is `cargo clippy ... --all-targets`). Both need ` -- -D warnings` gone too, so they are contrived, but each silently drops `--locked`.
  - **A second, unlocked fuzz clippy after the locked one** (punch item 2), in CI (another `run:` line) or in the recipe (a second `PATH=... cargo +stable clippy` invocation). CI takes the first matching line (`find`); the recipe concatenates both invocations and `before_double_dash` reads only up to the first ` -- `. Harmless in effect, since the locked command still runs first and fails on a stale lock, but it is the order dependence L2 just removed from the lock check.
- Red at `dc681d4`: the red-proof fails with `mutants accepted: ["CI: --locked after ` -- `", "recipe: --locked after ` -- `", "recipe: --locked only on the version probe", "recipe: flag removed, trailing comment left", "recipe: flag removed, comment line left"]` (the two drop mutants were rejected already). At `ab92a0a` it passes. Matches the builder's five-of-seven.

**2. L2, `fuzz_lock_problems`.** Rejected: a duplicate `exif-core 0.0.0` before the real entry, after it, and an identical second `0.2.0-alpha.1` entry (all "names exif-core more than one time (2); want exactly one"); the existing mismatch (`0.2.0-alpha.2`), zero (`0.0.0`), missing (`exif-corex`) and version-moved-to-`exif-core-fuzz` cases. The real `fuzz/Cargo.lock` passes (`fuzz_lock_names_the_released_version` green). At `dc681d4` the red-proof fails at line 1007 with `[]`: the appended duplicate was accepted, the stated reason.

**3. L3, `src/lib.rs`.** `git diff origin/main ab92a0a -- src` is five `//!` lines in `src/lib.rs`, nothing else. Clause by clause:
- "located and borrowed ... never decoded": JPEG `Region` (`src/jpeg/metadata.rs:142-175`), `PngRegion` (`src/png/metadata.rs:189-224`, "never decoded or inflated") and `WebpRegion` (`src/webp/metadata.rs:11-13`) hold borrowed `data`. True.
- "the JPEG, PNG and WebP readers locate XMP and ICC": JPEG `Xmp`/`ExtendedXmp`/`Icc`; PNG `Xmp` (iTXt `XML:com.adobe.xmp`) and `Icc` (iCCP); WebP `Xmp` (`XMP `, `XMP\0`) and `Icc` (`ICCP`). True.
- "IPTC is located in JPEG and, as a raw-profile text chunk, in PNG, but not in WebP": JPEG `Region::Iptc` (APP13, DEC-012). PNG has no IPTC variant; `Raw profile type iptc` is a `PngRegion::RawProfile` with `profile = "iptc"`, which the audit files under `OtherSegment` (`src/audit/category.rs:224`), so "located as a raw-profile text chunk" is accurate, not "classified as IPTC". WebP: no IPTC carrier in `WebpRegion` or `chunk_class`. True.
- "in TIFF such blocks are ordinary IFD entries": the TIFF reader has no region list; XMP (0x02BC), IPTC-NAA (0x83BB), Photoshop (0x8649) and ICC (0x8773) are IFD tags the audit categorises by id (`src/audit/category.rs:203-206`). True.
- `just doc` passes on 1.90.0 and stable (`RUSTDOCFLAGS='-D warnings'`; `exif_core` and `exif_audit` documented).

**4. Red commit.** `dc681d4` changes only `tests/release_layout.rs` and meets `test-before-implementation`: the test bodies are identical between `dc681d4` and `afaf06a` (the green diff touches only `fuzz_lock_problems`, `fuzz_clippy_locked_problems`, the new `before_double_dash`, and `src/lib.rs`). At `dc681d4`: 35 passed, 2 failed, both red-proofs, for the reasons in items 1 and 2. The red commit already factored the check into `fuzz_clippy_locked_problems` with the old lax logic, so the red is the guard being lax, not a missing symbol.

**5. Scope.** Against `origin/main` (`d8c6ca1`, the merge base): `src/lib.rs`, `tests/release_layout.rs`, the SPEC-043 front matter (cycle to verify, HANDOFF-107 cost session 105,225, totals 258,540 + 105,225 = 363,765, session count 3: arithmetic checks), and HANDOFF-107/108. `app.just`, `.github/workflows/ci.yml` and `fuzz/Cargo.lock` are unchanged (`git diff --quiet` exit 0). No `DEC-*` needed: no new decision, the change tightens tests.

**6. Gates** (tip clone at `ab92a0a`, 1.90.0), all exit 0:
- `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 47 test runs, 1,723 passed, 0 failed, no `SKIP` line; the only ignored tests are the designed ones (`tools::tests::env_limit_child`, run by its parent, and `largest_output_at_the_caps_is_measured`); `release_layout` 37 passed;
- `just doc`, `just validate` (48 artifacts), `just cost-audit`, `cargo fmt --check` on both graphs;
- stable: `cargo clippy --all-targets -- -D warnings`, fuzz-graph clippy `--locked`, `just doc`.
- `fuzz/Cargo.lock` `shasum` `1992c9d7…` before and after; `git status --porcelain` empty after the run.
- **PR #83 CI at `ab92a0a`:** OPEN, MERGEABLE; 27 of 28 checks SUCCESS, `rust / test (with pinned ExifTool, oracle REQUIRED)` still pending when this was written.

**Punch list** (all L; none affects the committed `ci.yml`, `app.just` or lock, which are correct):
1. **L: a whitespace-led comment the check does not treat as one hides a missing `--locked`.** Evidence: item 1 (recipe tab before `#`; CI trailing ` # --locked` once ` -- -D warnings` is gone). Fix: tokenise instead of substring matching. Split the line or joined invocation on whitespace, stop at the first token that starts with `#`, and require a token equal to `--locked` (optionally `--frozen`) before the first `--` token. That also closes `--locked=true`/`--lockedx` and accepts `--frozen`. Add both mutants to the red-proof.
2. **L: a second, unlocked fuzz clippy after the locked one is accepted** (CI and recipe). Evidence: item 1. Fix: check every CI line that matches, and every `cargo +stable clippy` invocation in the recipe separately (start a new invocation at each `PATH=` line), requiring `--locked` in each. Add both mutants to the red-proof.
3. **L: the HANDOFF-107 handback omits what its brief asked for.** HANDOFF-107 "Expected Deliverables" asks the handback for per-mutant red/green results, the new test count, the `src/` diff, the L3 wording with what it was checked against, and gate results. The `## Handback` has the SHAs and one-line summaries only. HANDOFF-108's summary has these from the builder's report, so they exist somewhere, but the record in the repo is thin. Fix: copy them into HANDOFF-107's handback, or accept as is.

### Cost self-report

- **Tokens (total):** null. A subagent cannot read its own token count; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 35
- **Source of the number:** harness report, recorded by the orchestrator

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. The builder's L3 wording goes beyond the suggested "wherever the container carries them" and names each container; every clause holds (item 3).
- **Follow-up work identified:** punch items 1 and 2 (or accept them as known limits of a text check; the real files are right). No new spec.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The finding/note rule for L1 was clear and decided the verdict.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That just and the shell treat a tab before `#` as a comment and YAML ends a plain scalar at ` #`. Any text guard over shell or YAML lines needs that, and it came up in two rounds.

3. **If you did this task again, what would you do differently?**
   — The same: one scripted mutant table from the start (34 cases in one run), and start the long gate run in the background first.
