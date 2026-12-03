---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-015                     # stable, zero-padded, continuous across the repo
  status: active                    # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: diamond-exif

created_at: 2026-12-02
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "The library half of the thesis reaches its first outside consumer: monorail-000 can depend on exif-core from crates.io and pin it exactly."
  delivers:
    - "exif-core published to crates.io as a pre-release version, with the relocatable Exif block builder (STAGE-007)"
    - "A decision record (DEC-024) for the library publish: version, publish path, what replaces publish = false, what a pre-release promises"
  explicitly_does_not:
    - "the M1f publish (24 h fuzz gate, real-camera corpus, a stable API)"
    - "STAGE-014's hardening of the block's checks"
    - "sign binaries or add a package-manager channel for exif-audit"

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

# STAGE-015: exif-core first crates.io pre-release

## What This Stage Is

One release spec (SPEC-042) that publishes `exif-core` to crates.io for the first time, as a pre-release version monorail-000 can pin exactly. The reversible prep (version, metadata, the change to the `publish = false` guard, changelog, release notes) lands as a CI-gated PR; the irreversible publish runs only on jysf's explicit go-ahead after it merges.

## Why Now

STAGE-007 shipped on 2026-12-02, which was the condition jysf set for this pre-release (monorail-000/DEC-077 item 2; question `exif-block-crates-io-release`, answered 2026-11-21): STAGE-007 shipped, SPEC-025 and SPEC-026 verified. monorail-000's export needs a published version, not a git dependency. STAGE-014's hardening does not change the block's format or API, so it does not hold this release.

## Success Criteria

- `exif-core` at the chosen version is on crates.io, and a scratch crate that pins it exactly builds a block from a fixture and reads it back clean.
- DEC-024 is accepted before the publish, and the `publish = false` guard is replaced, not just deleted.
- Exactly one tag points at the release commit and its version equals `Cargo.toml`'s.
- The rollback path (`cargo yank`, plus `gh release delete` if the tag also cuts binaries) is written down and as much of it rehearsed as can be without a real version.

## Scope

### In scope
- SPEC-042: the release spec, DEC-024, Phase 1 prep and the Phase 2 cut record.

### Explicitly out of scope
- The M1f publish and its gates; STAGE-014; new library features.

## Spec Backlog

- [x] SPEC-042 (shipped on 2026-12-03, prep-complete, cut-deferred: PR #78; 728,220 tokens against 700,000) — [M] exif-core crates.io pre-release: DEC-024, version, publish path, guard, metadata; Phase 1 PR, then jysf's publish

**Count:** 1 shipped / 0 active / 0 pending

## Design Notes

Cross-cutting design decisions that span multiple specs within this
stage but aren't weighty enough for their own DEC file. Keep short.

Link to `DEC-*` entries for the weighty decisions. This section is
for glue: shared patterns, naming conventions, small tradeoffs.

## Dependencies

### Depends on
- STAGE-007 (shipped 2026-12-02) — the block builder the consumer needs
- STAGE-006 (shipped 2026-11-21) — DEC-016 and `release.yml`, the release process this extends
- External: jysf's crates.io account (the publish and any Trusted Publishing setting are jysf's)

### Enables
- monorail-000's PROJ-002 export spec, pinned to this version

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
