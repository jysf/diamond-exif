---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-017                     # stable, zero-padded, continuous across the repo
  status: active                    # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: diamond-exif

created_at: 2026-12-06
shipped_at: null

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
  sessions: []                      # - tokens_total: N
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

*Filled in when status moves to shipped. Run Prompt 1c (Stage Ship) in
FIRST_SESSION_PROMPTS.md to draft this.*

- **Did we deliver the outcome in "What This Stage Is"?** <yes/no + notes>
- **How many specs did it actually take?** <number vs. plan>
- **How many outlines survived unchanged?** <n of m — only if this stage was
  framed with `just frame-stage`. Counts outlines whose scope held from frame to
  ship. A low number means framing ran ahead of what was knowable; a high one
  means it's paying for itself.>
- **What changed between starting and shipping?** <one sentence>
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - <one-line updates>
- **Signals dispositioned at this close?** (Prompt 1d step 7) Every
  `type: lesson` signal in `/guidance/signals.yaml` owned by this stage close
  was walked — codified (at its bar), left `watch`, or dropped. No silent carry.
  - <note what codified / what's still watch + its N>
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - <one-line items — record below-bar ones as `watch` signals; don't codify yet>
