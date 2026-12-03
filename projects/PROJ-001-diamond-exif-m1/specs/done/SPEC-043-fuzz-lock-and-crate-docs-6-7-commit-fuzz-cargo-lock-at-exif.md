---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-043
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: XS                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved, punch-list, approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-016
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-sonnet-5-5      # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2026-12-03

references:
  decisions: []                    # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: []                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-016's <capability>". Optional; null is acceptable.
value_link: "Closes review findings #6 and #7: the committed fuzz lock names the released exif-core and every fuzz clippy gate reads it --locked, so a stale lock fails CI; the crate introduction docs.rs shows says what each container reads, audits and strips."

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 250000            # XS: one-line lock regen, a layout check, a CI flag, a doc paragraph; build plus one verify
  sessions:
    - cycle: build
      handoff: HANDOFF-105
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 126376
      estimated_usd: null
      duration_minutes: 3
      recorded_at: 2026-12-03
      notes: "One part, one subagent (claude-sonnet-5-5). The orchestrator recorded the harness figure: 126,376 tokens, 22 tool calls, 158 s. PR #82 at 109ba30."
    - cycle: verify
      handoff: HANDOFF-106
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 132164
      estimated_usd: null
      duration_minutes: 25
      recorded_at: 2026-12-03
      notes: "Verifier subagent; it cannot read its own token count, so the orchestrator recorded the harness figure (132,164). Verdict APPROVED at 5b6c363 with three non-blocking observations (L) in the Handback."
    - cycle: build
      handoff: HANDOFF-107
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 105225
      estimated_usd: null
      duration_minutes: 15
      recorded_at: 2026-12-03
      notes: "Builder subagent; it cannot see its own token count, so the orchestrator recorded the harness figure (105,225)."
    - cycle: verify
      handoff: HANDOFF-108
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 152850
      estimated_usd: null
      duration_minutes: 35
      recorded_at: 2026-12-03
      notes: "Verifier subagent; it cannot read its own token count, so the orchestrator recorded the harness figure (152,850). Verdict PUNCH LIST at ab92a0a: three items, all L (two wrong forms the --locked text check still accepts, one of them silently; the HANDOFF-107 handback omits evidence its brief asked for). L2, L3, scope, the red commit and every gate are clean."
    - cycle: build
      handoff: HANDOFF-109
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 110685
      estimated_usd: null
      duration_minutes: 25
      recorded_at: 2026-12-03
      notes: "The subagent has no token counter, so the orchestrator recorded the harness figure (110,685). Red bf31079, green a7cbf5c."
    - cycle: verify
      handoff: HANDOFF-110
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 143507
      estimated_usd: null
      duration_minutes: 40
      recorded_at: 2026-12-03
      notes: "Verifier subagent; it cannot read its own token count, so the orchestrator recorded the harness figure (143,507). Verdict APPROVED at 91a8836, with five L residual findings in the text check (R1-R5), none opened by this round, judged not worth another round."
  totals:
    tokens_total: 770807
    estimated_usd: 0.00
    session_count: 6
shipped_at: 2026-12-03
---

# SPEC-043: Fuzz lock and crate docs (#6, #7): commit `fuzz/Cargo.lock` at `exif-core 0.2.0-alpha.1`, and stop restoring the stale one; the crate introduction says the audit reads PNG and WebP; `cargo doc -D warnings` with and without `--lib`

## Context

Review findings #6 and #7 (STAGE-016, PROJ-001; baseline `46659be`). `fuzz/Cargo.lock` still records `exif-core 0.0.0` because `just lint-fuzz` rewrites it and sessions restore the stale copy; the crate introduction (`src/lib.rs:1`) says the audit does not read PNG or WebP, false since SPEC-032. The three rustdoc links the review names were fixed by SPEC-042. Triage evidence: STAGE-016 Design Notes items 6 and 7.

## Goal

`fuzz/Cargo.lock` records `exif-core 0.2.0-alpha.1` and stays committed; the crate docs describe what ships (PNG and WebP read, audit and library strip), and `cargo doc --no-deps` (with and without `--lib`) passes with warnings denied.

## Design measurements (2026-12-03, at `2536e9d`)

- **The lock is stale.** `cargo check --locked --manifest-path fuzz/Cargo.toml --all-targets` fails with "the lock file ... needs to be updated but --locked was passed". Without `--locked` the only change is one line: the `exif-core` entry in `fuzz/Cargo.lock` goes from `version = "0.0.0"` to `version = "0.2.0-alpha.1"`. Nothing else resolves differently.
- **Why it stayed stale:**
  - The lock has been committed since `0fb2f88` and was never updated. Every `just lint-fuzz` run rewrites it, and the session rule has been to restore it.
  - `scripts/lint-fuzz-red-proof.sh:135` calls it "gitignored, DEC-011". That is wrong: the file is tracked, no `.gitignore` names it, and no DEC covers it.
  - No gate reads it with `--locked`: CI's fuzz clippy (`ci.yml:97`) and fuzz smoke (`:193`) both resolve freely.
- **Docs:**
  - `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps` (lib and bin) passes on 1.90.0, and so does `just doc` (`--lib`). SPEC-042 fixed the three links the review names.
  - The crate introduction (`src/lib.rs:1-15`) still says "The audit does not read PNG yet" and "the audit does not read WebP yet". Both have been false since SPEC-032. It also never mentions the PNG and WebP library strip (SPEC-037, SPEC-038) or the `rights` category.

## Inputs

- `fuzz/Cargo.lock`, `fuzz/Cargo.toml`, `Cargo.toml`.
- `tests/release_layout.rs`: `read`, `cargo_problems` and the red-proof pattern (`mutated`).
- `src/lib.rs:1-15` (the crate introduction) and the module docs it links: `audit`, `png`, `webp`, `write`, `policy`.
- `CHANGELOG.md` `[0.2.0-alpha.1]`, as the record of what ships.
- `scripts/lint-fuzz-red-proof.sh:128-137`, `app.just` (`doc`, `lint-fuzz`), `.github/workflows/ci.yml` (the `doc` job near line 300, and fuzz clippy near line 97).
- `guidance/toolchain-brief.md`.

## Outputs

- **`fuzz/Cargo.lock`:** `exif-core` is `0.2.0-alpha.1`. That is the only change, regenerated by cargo (`cargo update -p exif-core --manifest-path fuzz/Cargo.toml` or a plain `cargo check`), not hand-edited.
- **`tests/release_layout.rs`:** a new check that the `exif-core` entry in `fuzz/Cargo.lock` names the same version as `Cargo.toml`. It extends `cargo_problems` or adds a sibling `fuzz_lock_problems`, with a red-proof on a mutated copy. A version bump must then update both locks in the same PR.
- **`.github/workflows/ci.yml`:** the fuzz clippy job runs with `--locked`, so a stale fuzz lock fails CI. `just lint-fuzz` passes `--locked` as well.
- **`app.just`:**
  - `doc` drops `--lib`, so the binary's docs are covered too. The command becomes `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps`.
  - The CI `doc` job keeps running `just doc` or its exact command.
- **`src/lib.rs`:** the crate introduction (doc comments only) describes what 0.2.0-alpha.1 ships:
  - the TIFF, JPEG, PNG and WebP readers and walks;
  - the audit and its preview over all four containers;
  - the library strip and sanitize for JPEG, TIFF, PNG and WebP;
  - the Exif block builder;
  - the `policy` presets.

  Every module link must still resolve, and the introduction must claim nothing the code doesn't do.
- **`scripts/lint-fuzz-red-proof.sh`:** the stale comment at `:135` says the lock is committed, and that the red-proof copies no lock and resolves fresh.
- **`guidance/toolchain-brief.md`:** one line saying `fuzz/Cargo.lock` is committed and checked with `--locked`. A version bump updates it in the same PR, and sessions must no longer restore it after `lint-fuzz`.
- **`CHANGELOG.md` `[Unreleased]`:** none needed, because this spec is test, CI and docs only (AGENTS.md "During ship"). Say so in the handback.

## Acceptance Criteria

- [ ] **AC1. The lock is current.** `cargo check --locked --manifest-path fuzz/Cargo.toml --all-targets` passes on 1.90.0, and the `fuzz/Cargo.lock` diff is the one `exif-core` version line.
- [ ] **AC2. The lock stays current.** The new layout check fails when `fuzz/Cargo.lock` names a different `exif-core` version from `Cargo.toml`, or has no `exif-core` entry. Each case is shown red on a mutated copy, and also on the real pre-fix lock at the red commit.
- [ ] **AC3. CI reads the fuzz lock locked.** The CI fuzz clippy step and `just lint-fuzz` pass `--locked`. Shown red: with the pre-fix lock, `just lint-fuzz` fails with cargo's "needs to be updated" error.
- [ ] **AC4. Docs.**
  - `just doc` (now without `--lib`) passes on 1.90.0 and latest stable.
  - The crate introduction no longer says the audit does not read PNG or WebP, and names the PNG and WebP strip.
  - The `src/` diff is doc comments only.
- [ ] **AC5. Stale guidance fixed.** Both the red-proof script comment and `guidance/toolchain-brief.md` describe the committed lock.
- [ ] **AC6. Gates.** All of these pass:
  - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
  - `just doc`, `just validate`, `just cost-audit`;
  - `cargo fmt --check` on both graphs;
  - `cargo test --test release_layout`;
  - clippy on latest stable for both graphs.

  `git status` must be clean after `just lint-fuzz`, so no restore is needed. The full oracle suite is not required: no library code changes.

## Failing Tests

Write these first. They must be red at the red commit, before the lock is regenerated.

- **`tests/release_layout.rs`:**
  - `fuzz_lock_names_the_released_version`: asserts that the `exif-core` entry in `fuzz/Cargo.lock` has `version = "<VERSION>"`. Red on the stale lock (`0.0.0`).
  - `red_proof_fuzz_lock_version_mismatch_is_rejected`: on a mutated copy of the real fuzz lock, a different version, and a missing `exif-core` entry, each fail for that reason.
- **`just lint-fuzz` with `--locked`:** red on the stale lock. Record cargo's error in the handback.

## Non-Goals

- Any library or CLI behaviour change.
- Updating other dependencies in either lock.
- A `[Unreleased]` changelog entry. This spec is test, CI and docs only.
- Rewriting module-level docs beyond the crate introduction.
- The other STAGE-016 findings.

## Notes for the Implementer

- Regenerate the lock with cargo, never by hand. Confirm the diff is exactly one line.
- `lint-fuzz` runs `+stable` clippy. `--locked` there must not make stable cargo rewrite the lock format. If it does, stop and report.
- Write the crate introduction from the code and `CHANGELOG.md` `[0.2.0-alpha.1]`, not from memory, and keep it short. docs.rs shows it as the crate's front page.
- Never pass `-m` to ExifTool. Never commit `decisions/INDEX.md`. Never `git stash` bare.

---

## Reflection

1. **What would I do differently next time?**
   — Name the mutant classes a text guard must reject, and the ones it deliberately accepts, in the design. The
   `--locked` check reads CI and recipe text, so its mutant space is open-ended. Verify 1 approved with three L notes;
   fix round 1 closed them, verify 2 found two wider classes, fix round 2 closed those, and verify 3 approved with five
   more (R1-R5) that need a shell parser. cargo's own `--locked` failure on a stale lock was the real protection from
   the first build. The spec cost 770,807 tokens against a 250,000 estimate; the two extra rounds were 512,267.

2. **Does any template, constraint, or decision need updating?**
   — New lesson signal `text-guards-over-config-invite-open-ended-mutant-rounds` (watch, N=1), with a candidate rule
   for the design step. AGENTS.md is not changed now. The toolchain brief already says the fuzz lock is committed and
   read `--locked`.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. R1-R5 (HANDOFF-110) are accepted, not pursued: R1-R3 need a shell parser, and R4/R5 (other spellings of a
   second invocation) could be closed by checking any line naming both clippy and fuzz, if ever wanted. STAGE-016
   continues with SPEC-044.

4. **Where was the worst defect caught?**
   — verify

   *(All findings were L, in the test-only `--locked` guard and one doc sentence that overstated WebP; nothing in
   the library or the gates themselves.)*

5. **What can a user do now that they couldn't before?**
   — Before, `fuzz/Cargo.lock` named `exif-core 0.0.0`, nothing read it locked, and the crate introduction said the
   audit did not read PNG or WebP; now the lock names `0.2.0-alpha.1`, a stale lock fails `just lint-fuzz` and CI
   (exit 101, "--locked was passed"), and the introduction says, per container, what is read, audited and stripped.
