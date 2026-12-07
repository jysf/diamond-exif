---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-017                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: diamond-exif

created_at: 2026-12-06
shipped_at: 2026-12-07

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "The trust half of the thesis reaches users: the published crate and binaries stop carrying the defects STAGE-016 fixed on main."
  delivers:
    - "exif-core 0.2.0-alpha.2 on crates.io, with a policy preview that matches strip for PNG and WebP carriers, linear strip bookkeeping, a 2x strip peak and an output_offset that keeps its contract"
    - "exif-audit v0.2.0-alpha.2 binaries whose directory walk cannot be redirected outside the tree by a symlink swap"
  explicitly_does_not:
    - "leave the alpha line: 0.2.0 or later waits for the M1 close and the 24 h fuzz gate (jysf, 2026-12-06)"
    - "change any library or CLI behaviour, or the release workflow"
    - "STAGE-014 block hardening"

# Orchestration cost — the spend that has no spec to attach to (roadmap:
# orchestration + framing cost attribution). Framing a stage, deciding the spec
# breakdown, and cross-spec steering all happen BEFORE/BETWEEN specs, so today
# they are invisible and recorded cost is systematically under-counted.
#
# THE ORCHESTRATOR FILLS THIS — not the human. At stage close, read your own
# session total (`/cost` in Claude Code; the `usage` object via API) and append
# one entry. Stage grain ONLY: do not try to split orchestration across specs —
# that is a division you cannot observe, so any per-spec number is invented.
# Warn-only, never a gate. A null here is honest; a guess is not. (DEC-013 §5)
orchestration_cost:
  sessions:
    - tokens_total: 313130
      estimated_usd: null
      recorded_at: 2026-12-07
      notes: "Measured by the orchestrator from transcript 6543613a (Opus 5.5), every main-loop message from the session start (2026-12-07T07:40Z, the takeover from the STAGE-016 orchestrator) to 2026-12-07T09:00Z (the crates.io check after the publish): 99 de-duplicated messages, each counted once with its largest output, sidechains excluded; input 226 + output 61,445 + cache_creation 251,459, cache reads (22,669,429) excluded, as at STAGE-015 and STAGE-016. Covers the takeover report, the alpha-or-stable answer, this stage's frame, SPEC-048's design and probes, two handoffs and their reconciliation, the ship, the PR #92 date fix and the cut checks, so it is a floor: the close itself after 09:00Z is not in it. The build and verify subagents are in SPEC-048's cost sessions. USD left null: no Opus rate is recorded in the repo."
                                    # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-017: exif-core 0.2.0-alpha.2: release the STAGE-016 fixes

## What This Stage Is

The fixes STAGE-016 put on `main` reach the people who use the published versions: `exif-core 0.2.0-alpha.2` on crates.io and the `exif-audit v0.2.0-alpha.2` binaries, cut from one tag by the process DEC-024 set for alpha.1.

## Why Now

`v0.2.0-alpha.1` (2026-12-03) still carries the review's defects. Two matter to users:
- **The binaries:** a directory swapped for a symlink during a scan can make `exif-audit` read files outside the tree it was given (review #2, fixed by SPEC-047).
- **The crate:** the PNG and WebP preview says a carrier is kept, with `reliable: true`, and then strip removes it (review #1, fixed by SPEC-046).

`[Unreleased]` already records all of it, and the publish path exists, so the cut is cheap. jysf chose `0.2.0-alpha.2` over a stable `0.2.0` on 2026-12-06: the public API has not changed since alpha.1, but the 24 h fuzz gate and the rest of M1 are not done.

## Success Criteria

- `exif-core 0.2.0-alpha.2` is on crates.io, and a fresh crate pinning `=0.2.0-alpha.2` builds and passes the carrier smoke (SPEC-048 pre-flight item 5).
- The GitHub pre-release `v0.2.0-alpha.2` has three archives and `SHA256SUMS`, and `exif-audit --version` prints `0.2.0-alpha.2`.
- The `[0.2.0-alpha.2]` changelog section names every user-visible change since `v0.2.0-alpha.1`, each claim checked against the code.

## Scope

### In scope
- One release spec, SPEC-048: Phase 1 (a reversible PR) and Phase 2 (jysf's tag and publish).

### Explicitly out of scope
- Any change to `src/`, `release.yml` or DEC-024's process.
- A new DEC: DEC-024 items 2 to 7 apply unchanged, read with `0.2.0-alpha.2`.
- STAGE-014, the M1e/M1f work.

## Spec Backlog

- [x] SPEC-048 (shipped on 2026-12-07, prep-complete, cut-deferred: PR #91; 294,893 tokens against 350,000) — [S] exif-core 0.2.0-alpha.2: version bump in both manifests and both locks, the changelog section, README, a README version guard, packaged-crate smoke of the carrier fix; Phase 1 PR, then jysf's cut

**Count:** 1 shipped / 0 active / 0 pending

## Design Notes

- **Version (jysf, 2026-12-06):** `0.2.0-alpha.2`. The `src/` diff from `v0.2.0-alpha.1` to `a2dc147` changes no public item; every change is a behaviour fix. The alpha line ends at the M1 close.
- **Measured at design (2026-12-06, scratch clone of `a2dc147`, Rust 1.90.0):** bumping only `Cargo.toml` and both locks turns 4 of 37 `release_layout` tests red; changing `VERSION` too leaves 3 red (no `[0.2.0-alpha.2]` changelog section). The README check still passed, because its needle is a fixed `=0.2.0-alpha.1`; SPEC-048 replaces it with a check derived from `VERSION`.

## Dependencies

### Depends on
- STAGE-016 (shipped 2026-12-04): the fixes being released.
- STAGE-015 / DEC-024: the publish path, the tag check and the rollback.

### Enables
- STAGE-014 on a tree whose published version has no open review findings.

## Stage-Level Reflection

- **Did we deliver the outcome in "What This Stage Is"?** Yes. `exif-core 0.2.0-alpha.2` is on crates.io and the `v0.2.0-alpha.2` binaries are on the GitHub pre-release, cut from one tag by DEC-024's process. Each success criterion is met:
  - A fresh crate pinned to `=0.2.0-alpha.2` resolves it from crates.io and passes the carrier smoke, which fails on `=0.2.0-alpha.1`.
  - The pre-release has three archives and `SHA256SUMS`; all three pass `shasum -c`, and the binary prints `exif-audit 0.2.0-alpha.2 (d69a5d7)`.
  - The `[0.2.0-alpha.2]` changelog section covers every `src/` commit since `v0.2.0-alpha.1` (SPEC-043 to SPEC-047), each claim checked against the code by build and, independently, by verify.
- **How many specs did it actually take?** 1 of 1 planned (SPEC-048), size S as estimated, one verify round. Spec cost 294,893 tokens against 350,000 estimated (0.84×); orchestration 313,130 (a floor), so the stage cost 608,023 in all, against STAGE-015's 1,304,827 for the first publish.
- **How many outlines survived unchanged?** Not framed with `just frame-stage`; n/a.
- **What changed between starting and shipping?** One step was added at the cut: PR #92 moved the changelog date to the merge day (2026-12-07) before the tag, as the spec's cut note foresaw. Nothing else.
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - None codified. One-off, not a signal: a release guard should derive every expected version string from the version constant. SPEC-042's README needle was the literal `=0.2.0-alpha.1`, so a stale README would have passed this release; SPEC-048 replaced it with `readme_problems`.
- **Signals dispositioned at this close?** All five stage-close lesson signals were walked; none recurred and none reached its bar:
  - `check-then-open-needs-a-safe-open` (N=2), `equality-guard-plants-must-vary-in-kind` (N=1), `hand-typed-mirrors-of-a-decision-table-drift` (N=1): no occurrence; stay watch.
  - `text-guards-over-config-invite-open-ended-mutant-rounds` (N=1) and `design-must-tabulate-the-state-it-introduces` (N=1): applied at SPEC-048's design, and verify approved in one round with no guard findings. Positive data points, not occurrences; stay watch.
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - No. SPEC-048's reflection item 1 (measure the bump in a scratch clone at design, so build is a transcription) restates AGENTS.md §12's measure-before-build rule, which already holds it.
- **Follow-up work.** None from this stage. STAGE-014 (block hardening) is next; then framing M1e/M1f with the 24 h fuzz gate. Telling monorail-000 about `0.2.0-alpha.2` is jysf's call; its exact pin of `=0.2.0-alpha.1` keeps working.
