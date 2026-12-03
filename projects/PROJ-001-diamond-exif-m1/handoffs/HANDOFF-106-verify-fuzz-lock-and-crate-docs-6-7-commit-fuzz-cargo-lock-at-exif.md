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
  id: HANDOFF-106
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: completed                  # pending | accepted | completed | rejected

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
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 25
  branch: claude/spec-043-verify
  pr: https://github.com/jysf/diamond-exif/pull/82
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Verifier subagent; it cannot read its own token count, so tokens_total is null and the orchestrator records the harness figure. Verdict APPROVED at 5b6c363 with three non-blocking observations (L) in the Handback."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-106: Fuzz lock and crate docs, verify

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-043 to an independent `claude-opus-5-5` verifier. One `claude-sonnet-5-5` run built it from HANDOFF-105: PR #82, with red commit `42c7bd3` and green commit `b591355`. You did not write this change, so review it cold.

The spec addresses findings #6 and #7 of an external review (STAGE-016):
- **#6:** `fuzz/Cargo.lock` recorded `exif-core 0.0.0`.
- **#7:** the crate introduction said the audit does not read PNG or WebP.

**What the builder reported:**
- The lock diff is one line, made with `cargo update -p exif-core`.
- There are three new layout tests. One of them, `fuzz_clippy_and_lint_fuzz_read_the_lock_locked`, is a deviation the builder added.
- CI fuzz clippy and `just lint-fuzz` now pass `--locked`.
- `just doc` and the CI `doc` job dropped `--lib`.
- The crate introduction was rewritten, and the `src/` diff is `//!` lines only.
- The red-proof `red_proof_fuzz_lock_version_mismatch_is_rejected` is green at the red commit by construction.
- The fuzz smoke step (`cargo fuzz run`) was left unlocked.

**Read first:**
- `AGENTS.md` §12 and §15 "During verify".
- `guidance/toolchain-brief.md`.
- SPEC-043: Design measurements, Outputs, AC1 to AC6, Failing Tests and Non-Goals.
- HANDOFF-105: the build brief and its handback.
- STAGE-016 Design Notes, items 6 and 7.

**The change:** `git diff origin/main origin/feat/spec-043-fuzz-lock-docs` (PR #82).

## What to establish (evidence for each, not opinion)

1. **AC1, the lock.**
   - In a fresh clone of the PR tip under `/private/tmp/claude-501/spec043-verify/`, run `cargo check --locked --manifest-path fuzz/Cargo.toml --all-targets` on 1.90.0 and on stable.
   - Confirm the lock diff against `origin/main` is exactly one line.
   - Confirm that a `cargo +stable clippy --locked` on the fuzz graph leaves the lock byte-identical.
2. **AC2, the guard.**
   - Read the new tests. Confirm that the green test and the red-proof call the same check function on the real files.
   - Try mutants on scratch copies:
     - a second `exif-core` package entry in the lock;
     - the version line moved under a different `[[package]]`;
     - `Cargo.toml` bumped while the fuzz lock is not.
   - For each, say whether the guard goes red, and whether it should.
   - Judge the red-proof that is green at red. Is the real-lock test enough to show red?
3. **AC3, `--locked`.**
   - Confirm that the stale lock makes `just lint-fuzz` fail. Put the old lock in a scratch clone to test this.
   - Check whether the `--locked` test can pass vacuously: for example, if it only greps for `--locked` anywhere in `ci.yml`.
   - Judge the builder's choice to leave the fuzz smoke step unlocked: does `cargo fuzz run` read `fuzz/Cargo.lock`, and could a stale lock break CI there?
4. **AC4, docs.**
   - Run `just doc` on 1.90.0 and stable.
   - Confirm that every intra-doc link in the new introduction resolves to the intended item. Open the generated `target/doc/exif_core/index.html`.
   - Check every claim in the introduction against the code, and flag anything overstated. In particular:
     - "every output is checked before it is returned": `strip` and `sanitize` for all four containers;
     - "XMP, ICC, IPTC and the other regions are located": IPTC in PNG and WebP;
     - "five presets in `policy`";
     - `jpeg::read`.
   - Confirm the `src/` diff is doc comments only.
5. **AC5.** Confirm that the script comment and the toolchain-brief line are accurate.
6. **AC6, gates on 1.90.0.** Run each of these:
   - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`;
   - `just deny`, `just deny-fuzz`, `just doc`;
   - `just validate`, `just cost-audit`;
   - `cargo fmt --check` on both graphs;
   - `cargo test --test release_layout`.

   Also run clippy on stable for both graphs, and confirm `git status` is clean afterwards. Report PR #82's CI at the tip.
7. **Red commit.** Judge whether `42c7bd3` meets `test-before-implementation`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Give scratch copies their own `CARGO_TARGET_DIR`s.
- `fuzz/Cargo.lock` is now committed. Do not restore it. If a run changes it, that is a finding.
- Never pass `-m` to ExifTool. Never commit `decisions/INDEX.md`. Never `git stash` bare.
- Work on your own branch, `claude/spec-043-verify`, from the PR tip. Commit only this handoff's handback, push it, then switch the worktree back to `feat/spec-043-fuzz-lock-docs`.
- Leave no background processes.

## Expected Deliverables

Write exactly ONE verdict in `## Handback`, with evidence for each item:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

## Out of Scope

- Fixing anything: report only.
- The other STAGE-016 findings.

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

- **Branch / PR:** verified PR https://github.com/jysf/diamond-exif/pull/82 (`feat/spec-043-fuzz-lock-docs`) at `5b6c363`; this handback is on `claude/spec-043-verify`.
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ **APPROVED at `5b6c363`** (code unchanged since green `b591355`). The three observations under "Follow-up work" are non-blocking (L): none is a defect against AC1 to AC6.

Toolchains: 1.90.0 (`RUSTUP_TOOLCHAIN`), stable = cargo 1.100.1, nightly for `cargo fuzz` (cargo-fuzz 0.13.2). Scratch: a fresh clone of the PR tip at `/private/tmp/claude-501/spec043-verify/tip`, a clone at `42c7bd3` (`red`), mutants in a copy (`mut`), each with its own `CARGO_TARGET_DIR`. No ExifTool run was needed (no library code changed).

**1. AC1, the lock.** Met.
- `git diff origin/main -- fuzz/Cargo.lock`: exactly one line, `exif-core` `version = "0.0.0"` to `"0.2.0-alpha.1"`; lockfile `version = 4` unchanged.
- In the fresh clone, `cargo check --locked --manifest-path fuzz/Cargo.toml --all-targets` passes on 1.90.0 and on stable.
- `cargo +stable clippy --manifest-path fuzz/Cargo.toml --locked --all-targets -- -D warnings` passes; `shasum fuzz/Cargo.lock` is `1992c9d7…` before and after, and `git status` is clean.

**2. AC2, the guard.** Met.
- `fuzz_lock_names_the_released_version` and `red_proof_fuzz_lock_version_mismatch_is_rejected` both call `fuzz_lock_problems` on `read("fuzz/Cargo.lock")` (the red-proof on mutated copies of it). The check splits on `[[package]]`, takes the first section with `name = "exif-core"\n`, and requires `version = "<VERSION>"` in it.
- Mutants on scratch copies (`cargo test --test release_layout`):
  - second `exif-core` entry `0.0.0` inserted **before** the real one: the guard goes red (right).
  - second entry `0.0.0` appended **after** the real one: the guard stays **green** (first match wins); only the red-proof fails, incidentally. `cargo check --locked` rejects that lock ("needs to be updated"), so CI still catches it. Should it be red? Ideally yes, but it is outside AC2's two cases; observation 2.
  - version line moved from `exif-core` to `exif-core-fuzz`: red with the "is not 0.2.0-alpha.1" message (right).
  - `Cargo.toml` bumped to `0.2.0-alpha.2` alone: the fuzz guard stays green because it compares with the `VERSION` const, but `cargo_version_and_registry_are_as_released` and two red-proofs go red. With `Cargo.toml`, `VERSION` and `Cargo.lock` all bumped and the fuzz lock not (the real release case), `fuzz_lock_names_the_released_version` goes red and names the `cargo update` command. The chain holds: right.
- Red at the red commit: at `42c7bd3`, `fuzz_lock_names_the_released_version` fails on the real stale lock (`["fuzz/Cargo.lock exif-core is not 0.2.0-alpha.1: ..."]`, 35 passed, 1 failed). The red-proof is green there by construction (it rewrites whatever version is present). That is enough: the real-lock test is the red on the pre-fix lock, and the red-proof shows each failure mode on a mutated copy. The "missing entry" case cannot exist on the real pre-fix lock, so a mutated copy is the only place to show it.

**3. AC3, `--locked`.** Met.
- `ci.yml:97` fuzz clippy and `app.just` `lint-fuzz` pass `--locked`, before `--`, so cargo reads it.
- Shown red: `just lint-fuzz` at `42c7bd3` (stale lock) exits 101 with "cannot update the lock file .../fuzz/Cargo.lock because --locked was passed to prevent this" (stable wording); the same with `origin/main`'s lock copied into a tip clone. 1.90.0 `cargo check --locked` gives "needs to be updated but --locked was passed".
- Vacuity of `fuzz_clippy_and_lint_fuzz_read_the_lock_locked`: it is not a whole-file grep. It strips YAML comments and checks the one CI line containing `clippy --manifest-path fuzz/Cargo.toml`, and the `lint-fuzz` recipe body. Dropping the flag from either goes red. It still passes on three contrived mutants: `--locked` moved after `--` on the CI line (to clippy-driver, so cargo would not see it), `--locked` moved to the `printf` `clippy --version` probe line in the recipe, and the flag removed with a `# --locked` comment added inside the recipe. Observation 1.
- Fuzz smoke left unlocked: right call. cargo-fuzz 0.13.2 has no `--locked` option (`cargo fuzz run --help` and `build --help` list none). `cargo fuzz` does read `fuzz/Cargo.lock`, unlocked: in a copy with `origin/main`'s stale lock, `cargo +nightly fuzz build tiff_ifd` succeeded and rewrote the lock to `0.2.0-alpha.1` (no other change). So a stale lock cannot break the smoke step; it is repaired silently there, and the locked clippy job is what fails.

**4. AC4, docs.** Met.
- `just doc` passes on 1.90.0 and stable; it now documents `exif_core` and `exif_audit` (both in `target/doc`).
- Every intro link in the generated `exif_core/index.html` resolves to the intended item: `tiff`, `jpeg`, `jpeg::read`, `png`, `png::read`, `webp`, `webp::read`, `audit::audit`, `audit::preview`, `StripPolicy` (`policy::StripPolicy`), `report`, `strip` and `sanitize` (`write::strip`, `write::sanitize`), `write`, `policy`, `write::exif_block`.
- Claims against the code:
  - "every output is checked before it is returned": `write::finish` (`src/write/mod.rs`) runs `verify::verify`, `verify_tiff`, `verify_png` or `verify_webp` for all four formats, on every plan (an empty one included), and `sanitize` is `strip(..).map(into_bytes)`. True.
  - "five presets in `policy`": `StripPolicy::PRESETS: [StripPolicy; 5]` (Gps, GpsAndDevice, AllPii, All, Everything), plus `Custom(StripSpec)`. True.
  - `jpeg::read`: exists and links. True.
  - "XMP, ICC, IPTC and the other regions are located": IPTC is located in JPEG (`Region::Iptc`) and in PNG only as a `RawProfile` text chunk named `iptc`; WebP has no IPTC carrier and no IPTC region kind. The sentence describes the readers together and is not false, but read as "in every container" it would overstate WebP. Observation 3.
  - "the `exif-audit` binary ... never writes a file": the bin's only `OpenOptions` is read-only (`read.rs:134`); `fs::write` appears only in its tests. True.
  - "audit of any of the four": `strip` and the audit also sniff other containers and refuse them as `Unsupported` (DEC-020); the sentence is accurate for what is read.
- `src/` diff: `src/lib.rs` only, 43 changed lines, all `//!`.

**5. AC5.** Met. The script comment (`scripts/lint-fuzz-red-proof.sh:134-136`) is accurate: the script copies `Cargo.toml`, `src/`, the fuzz manifest, targets, `shared/` and any toolchain pin, and no lock. `fuzz/Cargo.lock` is tracked and not ignored (`git check-ignore` exit 1). The toolchain-brief line is accurate; its "checks its exif-core entry against `Cargo.toml`" holds through the `VERSION` const, which `cargo_problems` ties to `Cargo.toml`.

**6. AC6, gates** (worktree at `5b6c363`, 1.90.0): `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`, `just doc`, `just validate` (48 artifacts), `just cost-audit`, `cargo fmt --check` on both graphs, `cargo test --test release_layout` (36 passed), and stable clippy for the library (`--all-targets -D warnings`) and the fuzz graph (`--locked`): all exit 0. `git status --porcelain` after the run: empty, so `fuzz/Cargo.lock` was not rewritten and no restore was needed.
- PR #82 CI at `5b6c363`: 28 checks, all SUCCESS; state OPEN, MERGEABLE.

**7. Red commit.** `42c7bd3` meets `test-before-implementation`: it adds the three tests and the two `--locked` flags, with the stale lock still in place. At it, `fuzz_lock_names_the_released_version` fails on the real lock and `just lint-fuzz` fails with cargo's lock error, so both the layout guard and the `--locked` gate are red before the fix in `b591355`. The third test (`--locked` text check) is green at `42c7bd3` because the flags landed in the same commit; its red is reproducible by dropping either flag (mutants above), which is what a red-proof for that check needs.

### Cost self-report

- **Tokens (total):** null. A subagent cannot read its own token count; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 25
- **Source of the number:** harness report, recorded by the orchestrator

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. The builder's deviations (third layout test, CI `doc` job also dropping `--lib`, fuzz smoke left unlocked) are each sound: see items 3 and 4.
- **Follow-up work identified** (all L, non-blocking; can ride a later spec):
  1. **L: the `--locked` text test can pass vacuously.** Evidence: item 3 (flag after `--` in CI; flag on the `printf` probe line or in a `#` comment in the recipe). Fix: in CI, assert `--locked` appears in the part of the line before ` -- `; in `app.just`, check only the non-comment lines of the `cargo +stable clippy` invocation (the lines from `cargo +stable clippy \` to the first line without a trailing `\`), again before ` -- `.
  2. **L: a duplicate `exif-core` entry after the real one passes the guard.** Evidence: item 2 (first match wins; `--locked` still rejects it). Fix: in `fuzz_lock_problems`, collect every section with `name = "exif-core"\n` and require exactly one, naming the count otherwise; add that case to the red-proof.
  3. **L: crate intro and IPTC.** "XMP, ICC, IPTC and the other regions are located" could be read as IPTC in every container; WebP has no IPTC carrier, PNG has it only as a raw-profile text chunk. Fix (optional): "located wherever the container carries them".

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. AC2's "also on the real pre-fix lock at the red commit" can only apply to the version-mismatch case; the missing-entry case exists only on a mutated copy.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That cargo-fuzz 0.13.2 has no `--locked` and silently repairs a stale lock; it settles the smoke-step question and would help the next release spec.

3. **If you did this task again, what would you do differently?**
   — Run the mutants as one scripted table from the start; doing them one by one cost a few round trips.
