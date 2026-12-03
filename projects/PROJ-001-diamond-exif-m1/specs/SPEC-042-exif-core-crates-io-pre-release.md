---
# A RELEASE SPEC is the spec for cutting a release — tagging, building the
# artifact, publishing it through each channel, and confirming it actually runs
# on a machine that didn't build it. See AGENTS.md "During ship" and
# docs/decisions/DEC-006.
#
# It uses the same task.* schema as a normal spec (so `just validate`,
# `just cost-audit`, and `just status` treat it as first-class), with
# `task.type: release`. The value it adds over a plain spec is the
# ## Release Pre-Flight checklist below: a generic, portable set of
# runtime/operational categories that every release hits, so each project
# stops re-earning the same gotchas one release at a time. This variant
# delegates the cut to an implementer via handoffs/HANDOFF-*.md.

task:
  id: SPEC-042
  type: release                    # epic | story | task | bug | chore | release
  cycle: frame                     # frame | design | build | verify | ship
  blocked: false
  priority: high                   # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: null          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.

project:
  id: PROJ-001
  stage: STAGE-015
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-016, DEC-014, DEC-015]
  constraints: [no-new-top-level-deps-without-decision]
  related_specs: [SPEC-024, SPEC-025, SPEC-041, SPEC-026, SPEC-027]

value_link: null

# Metered cycles (build/verify) require a real tokens_total on a shipped
# release — same rule as any spec. See AGENTS.md §4 and docs/cost-tracking.md.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 700000           # SPEC-024 (binary release, M) took 721,152 against 450,000; a library publish needs no build matrix but a new DEC and a publish path
  sessions: []
  totals:
    tokens_total: 0
    estimated_usd: 0
    session_count: 0
---

# SPEC-042: exif-core crates.io pre-release

## Context

monorail-000's Linear DNG export builds its Exif block with this crate, and the irradiance DNG writer places it (STAGE-007, monorail-000/DEC-075). The consumer needs a **real crates.io version it can pin exactly**, not a git dependency (monorail-000/DEC-077 item 2; question `exif-block-crates-io-release`, answered by jysf 2026-11-21): an early pre-release of `exif-core` once STAGE-007 ships and SPEC-025 and SPEC-026 are verified, without waiting for M1f. STAGE-007 shipped on 2026-12-02 with all four specs verified, so this is unblocked.

This is the **library publish** that DEC-016 item 2 deferred to "a deliberate, separate release spec": `Cargo.toml` says `publish = false` and `tests/release_layout.rs` fails unless it does. A crates.io publish can be yanked but never removed, and the name `exif-core` is claimed for good, so this spec needs its own decision record (DEC-024, amending DEC-016 item 2) and jysf's explicit go-ahead at the cut.

STAGE-006's reflection put the library publish "after the 24 h fuzz gate and a real-camera corpus". jysf's 2026-11-21 answer overrides that for a **pre-release**: the version is flagged pre-M1, and the 24 h gate and the corpus stay with the M1f publish.

## Release Scope

- **Version / tag:** open for design (decision 1 below). `v0.1.0-alpha.1` is taken: it is the `exif-audit` binary release of 2026-11-21 and `Cargo.toml` still says `0.1.0-alpha.1`. `just next-version` defers to a human for semver. Candidates: `0.2.0-alpha.1` (the public API has grown since alpha.1: the Exif block builder, PNG/WebP strip, the `rights` category) or `0.1.0-alpha.2`.
- **What's included:** everything on main since `v0.1.0-alpha.1` (338 commits). For the consumer: the Exif block builder and its byte-order conversion (SPEC-025, SPEC-041), recorded ExifTool parity of a placed block (SPEC-026, test-only), strip-policy presets while building (SPEC-027). Also PNG and WebP strip (STAGE-010), the `rights` category (SPEC-033), the JFIF thumbnail fix (SPEC-040) and PATCH-001.
- **Delivery shapes:** **library** (the crates.io package `exif-core`). The `release.yml` workflow fires on every `v*` tag, so the same tag also cuts an `exif-audit` **binary** GitHub pre-release unless design changes that (decision 2).

### Measured at frame (2026-12-02)

- `exif-core`, `exif_core` and `diamond-exif` are all free on crates.io (API returns 404).
- `cargo package` in a scratch copy with `publish = false` removed (nothing uploaded): 53 files, 1.1 MiB (275.3 KiB compressed); the packaged crate builds in verification. The `include` allow-list keeps `tests/`, `fuzz/`, fixtures and process directories out; cargo warns that each integration test is not packaged, which is expected. The `exif-audit` bin is in the package, so `cargo install exif-core` would install it.
- `[dependencies]` is empty; `rust-version = "1.90"`.

### Decisions for design (DEC-024)

1. **The version.** `0.2.0-alpha.1` or `0.1.0-alpha.2` (or another). It is a compatibility promise; jysf picks.
2. **One tag, two channels?** A `v*` tag also publishes `exif-audit` binaries through `release.yml`. Either accept that (both channels share the version, DEC-016's tag-equals-version gate already holds) or keep the binary release off this tag.
3. **How the publish runs.** Claude never handles a crates.io token. Options: jysf runs `cargo publish` locally from the tagged commit after a CI dry run; or CI publishes with crates.io Trusted Publishing (GitHub OIDC, no long-lived token), which adds a third-party action against DEC-016 item 3's four-action allow-list and needs a crates.io setting only jysf can make.
4. **What `publish = false` becomes.** Removing it means a stray `cargo publish` can succeed later. Decide how `tests/release_layout.rs` changes (for example: assert the guard is gone only together with a recorded published version, or move the guard into the workflow).
5. **Package metadata and contents.** `documentation`, `keywords`, `categories`, the README crates.io renders, whether the bin ships in the library package, and a docs.rs build check (`cargo doc` with warnings denied).
6. **What "pre-release" promises.** The README and crate description say the API is unstable; `non_exhaustive` on the public enums; what monorail-000 should pin (`=X`).

## Release cut is two-phase

A release session **cannot finish in one pass** — the irreversible tag/publish is
gated by a human/coordinator. Structure it so the reversible work lands first:
- **Phase 1 — reversible prep (CI-gated PR):** CHANGELOG entry, version bump
  (`just next-version`), stage-backlog tick. Fully revertable — land it as a
  normal PR.
- **Phase 2 — irreversible cut (human/coordinator-gated):** create the tag and
  publish to each channel, only after Phase 1 merges. The spec ships
  **"prep-complete, cut-deferred."**

## Release Pre-Flight

**A behavioral checklist — each item asks "does the released thing actually work
on a real host," not "is the shape right."** The categories are generic and
portable (DEC-006); **fill in the tool-specific command for each under your
stack** (the template ships the slot, the instance fills the truth — same
principle as the toolchain brief).

Mark each item's verification **timing**, because most can only be checked *after*
the cut: **`[now]`** = verified this session, evidence attached; **`[cut]`** = can
only be verified at Phase 2 (a clean-host install, a published-channel check,
notarization propagation) → **deferred, verified by whoever runs the cut** — record
it honestly as deferred, don't tick it as done in-session. Mark categories that
don't apply to this release's delivery shape as `N/A` with one word why.

- [ ] **1. Version / tag integrity & build provenance** — exactly one release tag points
      at the release commit; the version baked into the artifact matches the tag;
      no stale or duplicate tag on the same commit. **And the shipped artifact
      reports its own build provenance** (version + commit SHA) that matches the
      release commit — `just build-info` is the stamp; it must be injected into
      the build (DEC-008, `docs/versioning.md`). A user should be able to trace
      exactly what they're running back to source.
      - Command / evidence: <REPLACE — e.g. `git tag --points-at HEAD` and
        `<app> --version` reports the `just build-info` ref>
- [ ] **2. Artifact trust on a clean host** — a freshly-downloaded artifact is
      trusted by a machine that didn't build it (code-signing / notarization /
      OS quarantine — Gatekeeper, SmartScreen). "Does a stranger's machine run
      it without a scary prompt or a block?"
      - Command / evidence: <REPLACE — download the release asset on a second
        machine and run it>
- [ ] **3. Distribution-channel trust** — a *new* user can install cleanly
      through each published channel (package-manager tap/registry trust gates,
      first-install auth). "Install it the way a stranger would, on a machine
      that never saw the source."
      - Command / evidence: <REPLACE — e.g. `brew install …` on a clean host>
- [ ] **4. Data isolation** — a dev / test / CI build can never read or migrate
      **production** data. Confirm the prod data path is unreachable from a
      non-prod binary.
      - Command / evidence: <REPLACE — run the built binary with the dev env and
        assert it cannot resolve the prod DSN>
- [ ] **5. Runtime smoke on a clean host** — the *shipped* artifact runs (not
      just builds) on a fresh install: it starts, answers, and its headline
      capability works end-to-end.
      - Command / evidence: <REPLACE — the one command that proves it works>
- [ ] **6. Rollback / uninstall** — there is a known, tested way to withdraw or
      downgrade the release. Exercise it at least once.
      - Command / evidence: <REPLACE — e.g. `brew uninstall …` / re-tag prior>

If a real release surfaces a category this list doesn't cover, record it in
`guidance/signals.yaml` (`type: process-debt`) so a close can grow the generic
categories (DEC-006 keeps them category-level, not command-level).

## Notes for the Implementer

Filled at design. Known at frame:
- Pre-flight items 2 (clean-host artifact trust) and 4 (data isolation) are likely `N/A` for a library with no I/O; item 5 is a consumer smoke: a scratch crate that depends on `exif-core = "=<version>"` from crates.io, builds a block from a fixture and reads it back. Item 6 is `cargo yank` (and `gh release delete` for the binary channel, if decision 2 keeps it); yank cannot be rehearsed on a real version, so design says what "exercised" means here.
- Never pass `-m` to ExifTool; never commit `decisions/INDEX.md`. Publishing and tag pushes are jysf's, after the Phase 1 PR merges.

## Cut Record

*One line, appended after Phase 2 by whoever runs the cut.* The user-facing
outcome now live, plus the upgrade/clean-install check that confirms the
publish landed — the one line a review or work-log would quote. E.g.
*"v0.4.0→v0.5.0 `brew upgrade` clean; MCP-install now first-class; prod DB
opened, 189 entries intact."* If the release is pure infra with no user-facing
change, say so — a real, greppable outcome, not a blank.

---

## Reflection

*Appended during **ship**. Four questions, short answers.*

1. **What would I do differently next release?**
   — <answer>

2. **Does any template, constraint, or decision need updating?** (e.g. a new
   pre-flight category to add to this template)
   — <answer — if yes but not done this session, record it in
   `/guidance/signals.yaml`. See `docs/signals.md`.>

3. **Is there a follow-up spec I should write now before I forget?**
   — <answer>

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — <one word>
   *(A release-phase `escaped` defect means a pre-flight category above was
   missing or skipped — grow the checklist.)*
