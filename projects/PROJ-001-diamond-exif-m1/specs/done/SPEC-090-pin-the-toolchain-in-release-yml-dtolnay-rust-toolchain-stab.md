---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-090
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-022
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-6  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-016, DEC-028]                    # [DEC-NNN, DEC-MMM]
  constraints: [oracle-must-be-shown-red]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-024, SPEC-082, SPEC-094]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-022's <capability>". Optional; null is acceptable.
value_link: "the 0.2.0 binaries are built by a known compiler, the one CI tests with"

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
  tokens_estimate: 200000
  sessions:
    - cycle: build
      handoff: HANDOFF-251
      agent: claude-sonnet-5-6
      interface: other
      basis: agent-result
      tokens_total: 140375
      estimated_usd: null
      duration_minutes: 2
      recorded_at: 2026-12-31
      notes: "From the final task-notification usage: 140,375 subagent tokens, 116,831 ms (1.9 min, rounded up to 2). The agent's own estimate was 10 minutes."
    - cycle: verify
      handoff: HANDOFF-252
      agent: claude-opus-5-6
      interface: other
      basis: agent-result
      tokens_total: 137253
      estimated_usd: null
      duration_minutes: 3
      recorded_at: 2026-12-31
      notes: "From the final task-notification usage: 137,253 subagent tokens, 179,234 ms (3.0 min, rounded up to 3)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-6
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-31
      notes: "Main-loop ship; counted in STAGE-022's orchestration cost."
  totals:
    tokens_total: 277628
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-31
---

# SPEC-090: Pin the toolchain in `release.yml`, with a layout test and a DEC-016 amendment

## Context

`release.yml` builds the `exif-audit` binaries with `dtolnay/rust-toolchain@stable`: whatever stable is current when the tag is pushed. CI tests with one exact version, `RUST_STABLE` in `ci.yml` (DEC-028, today `1.101.0`). So a release can be built by a compiler CI has never run. DEC-028 left `release.yml` out because its actions are fixed by DEC-016 decision 3, and said the pin is a DEC-016 amendment. jysf picked this spec on 2026-12-30, to land before the release out of alpha (SPEC-094). STAGE-022, PROJ-001.

## Goal

`release.yml` builds with the same exact Rust version CI's stable jobs use, and a test fails if the release toolchain floats or the two versions differ.

## Inputs

- **Files to read:** `.github/workflows/release.yml` (the one toolchain step, in job `build`); `.github/workflows/ci.yml` lines 53 to 62 (`RUST_STABLE` and its comment); `tests/ci_layout.rs` (`toolchain_problems`, `rust_stable_problems`, `require_named`, the `red_proof_*` tests); `tests/release_layout.rs` (`ALLOWED_ACTIONS` and its use in `workflow_problems`).
- **Decisions:** DEC-016 and DEC-028, each with an amendment of 2026-12-31 written at this design.

## Outputs

- **`.github/workflows/release.yml`**
  - A top-level `env:` block between `permissions:` and `jobs:` with one key, `RUST_STABLE: "1.101.0"`, and a comment: the same value as `ci.yml`, bumped in the same commit, checked by `tests/ci_layout.rs`.
  - The toolchain step becomes `uses: dtolnay/rust-toolchain@master` with `toolchain: ${{ env.RUST_STABLE }}` and the existing `targets: ${{ matrix.target }}`.
  - Nothing else changes: triggers, permissions, guards and the other steps stay byte for byte.
- **`.github/workflows/ci.yml`**: the comment above `RUST_STABLE` also says that `release.yml` holds the same value. Comment only.
- **`tests/release_layout.rs`**: `ALLOWED_ACTIONS` holds `dtolnay/rust-toolchain@master` instead of `@stable`. Still four entries.
- **`tests/ci_layout.rs`**: a `RELEASE` path constant, `release_toolchain_problems(ci, release) -> Vec<String>`, its test and its red proofs (below); the module doc's list gains the rule.
- **`guidance/toolchain-brief.md`**: the "CI toolchains and Windows" item says a bump edits both workflows.
- **`CHANGELOG.md`**: one entry under `[Unreleased]`, `### Changed`.

`release_toolchain_problems` returns these problems, each starting with `[release-toolchain]`:
1. `release.yml` does not have exactly one `dtolnay/rust-toolchain` use, in job `build`.
2. That use is not `@master` with `toolchain: ${{ env.RUST_STABLE }}`.
3. That step does not have `targets: ${{ matrix.target }}`. (Without it the musl and Intel builds lose their target.)
4. `RUST_STABLE` in `release.yml` breaks a rule of `rust_stable_problems`: set once, a quoted `x.y.z`, in the top-level `env`. Call that function; do not copy it. Carry its message after the prefix.
5. The value in `release.yml` is not the value in `ci.yml`. The message names both values.

## Acceptance Criteria

- [x] AC1: `release.yml` installs Rust only as `@master` with `toolchain: ${{ env.RUST_STABLE }}`, and its `RUST_STABLE` equals `ci.yml`'s.
- [x] AC2: `release_toolchain_problems` returns nothing on the real files, and each of the five problems is shown red by a mutated copy, where the named problem is the only one reported.
- [x] AC3: `tests/release_layout.rs` accepts `@master`, rejects `@stable` (a new red proof), and every existing red proof there still passes.
- [x] AC4: the diff of `release.yml` is the `env` block and the toolchain step only.
- [x] AC5: a dry run of `release.yml` on the branch is green for all three targets, creates no release, and its logs show `rustc 1.101.0`. The orchestrator dispatches it; it is not the builder's job. Done 2026-12-31: run 53080990263 at `850352a9`; the three build jobs log `rustc 1.101.0 (4fe83d837 2026-12-22)` and pass their smoke checks, and `create the pre-release` was skipped.

## Failing Tests

Write these first and commit them red. On today's `release.yml` the first and the third fail.

- **`tests/ci_layout.rs`**
  - `release_workflow_uses_the_ci_toolchain`: `release_toolchain_problems(ci, release)` is empty on the real files.
  - Red proofs, each with a control on the real files first, and each asserting that exactly one problem is returned and that it is the expected one:
    - `red_proof_release_1_a_second_toolchain_use`: a second, otherwise correct toolchain step added to job `publish`;
    - `red_proof_release_2_back_to_at_stable`: the step put back to `@stable` with no `toolchain:` line;
    - `red_proof_release_2b_toolchain_stable`: `toolchain: stable`;
    - `red_proof_release_3_targets_dropped`: the `targets:` line removed;
    - `red_proof_release_4_no_patch_version`: the value `"1.101"` in both files, so that only rule 4 can fire;
    - `red_proof_release_5_versions_differ`: `release.yml`'s value changed to `"1.100.1"`.
- **`tests/release_layout.rs`**
  - `release_workflow_triggers_permissions_and_actions_are_as_designed` (exists): fails once `ALLOWED_ACTIONS` names `@master`, until the workflow changes.
  - `red_proof_floating_stable_toolchain_is_rejected`: `mutated("dtolnay/rust-toolchain@master", "dtolnay/rust-toolchain@stable")` reports `not in the allowed set`.

## Non-Goals

- Pinning actions to commit SHAs. `@master` is a branch of the same action, as `@stable` was; both are trusted equally today, in both workflows.
- Pinning `fuzz-smoke`'s nightly (DEC-028's recorded exception).
- Removing `--prerelease` or changing the version: SPEC-094.
- Bumping `RUST_STABLE`.

## Notes for the Implementer

- In proof 4, mutate `ci.yml` too. Otherwise rule 5 also fires, and the proof no longer shows that rule 4 works alone.
- Rules 2 and 3 are judged on the use that rule 1 finds in `build`. With two uses, report rule 1 only.
- Do not dispatch any workflow, push a tag or open a PR.

## Changed at build / verify

- **Build (HANDOFF-251, Sonnet):** `daae08a0` red (nine tests, as designed), `096ae02d` green, `cdd3f8c6` docs. Each of the five rules disabled in turn: only its own red proof failed.
- **Dry run (orchestrator):** run 53080990263 at `850352a9`, green; `rustc 1.101.0` on all three targets; no release created.
- **Verify (HANDOFF-252, Opus): approved at `c887183b`.** It repeated the red and the rule-by-rule check, and tried 19 mutations.
- **Not caught, accepted:** a later `rustup default stable`; `RUSTUP_TOOLCHAIN` in the workflow `env`; the toolchain step placed after the build step; a job-level `RUST_STABLE` written with a quoted key or in flow style. `if: false` on the step is caught only by accident. The first three and `if: false` are outside the five rules; the spellings are a gap in SPEC-082's `rust_stable_problems`, so `ci.yml` has it too. Recorded in the signal `stage-022-cleanups`.
- **Fixed at ship:** DEC-028 now lists `release.yml` in its scope and says a bump touches two files; the header of `scripts/lint-fuzz-red-proof.sh` no longer says CI's stable floats.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Test the goal's sentence, not only the listed rules. "Fails if the release toolchain floats" promised more than the five rules check, and the verifier found four ways around them.

2. **Does any template, constraint, or decision need updating?**
   — DEC-016 and DEC-028 were amended. The toolchain-check gaps are in the signal `stage-022-cleanups` (process-debt).

3. **Is there a follow-up spec I should write now before I forget?**
   — No.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — none
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)*

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — The published `exif-audit` binaries are built by the Rust version CI tested, 1.101.0, where before they used whatever stable was newest when the tag was pushed.
