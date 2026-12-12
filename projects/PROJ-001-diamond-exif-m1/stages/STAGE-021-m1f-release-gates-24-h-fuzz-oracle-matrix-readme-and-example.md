---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-021                     # stable, zero-padded, continuous across the repo
  status: proposed                  # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: diamond-exif

created_at: 2026-12-08
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "M1's promise is met and published: a panic-free reader, writer and stripper whose parity with ExifTool is stated in the README and backed by a complete oracle matrix and a clean 24 h fuzz run, released to crates.io outside the alpha line."
  delivers:
    - "A crates.io release of exif-core that leaves the alpha line, published by DEC-024's path"
    - "A README with the container × operation matrix, the parity claim and its evidence, and a server-side upload example"
    - "Every fuzz target 24 h clean, with the procedure written down so it can be repeated"
  explicitly_does_not:
    - "add library features (HEIC write, set operations) unless jysf puts them in M1f's scope at refinement"
    - "start M2 (exif-pro, the site, the workspace)"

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

# STAGE-021: M1f release gates: 24 h fuzz, oracle matrix, README and examples, CI, crates.io publish

## What This Stage Is

Milestone M1f of the design (§12), the M1 close: the release gates and the publish. Every fuzz target runs 24 h clean. The oracle matrix (design §8) is enumerated and every cell has a test. CI covers what design §11 lists. The README states the parity claim with its evidence, and `exif-core` is published to crates.io outside the alpha line. The backlog is sketched at frame (2026-12-08) and refined when STAGE-020 ships, since its HEIC target and oracle rows feed two of these gates.

## Why Now

Framed 2026-12-08 with STAGE-020 (jysf chose two stages, both framed now). It runs after STAGE-020. jysf kept the alpha line until the M1 close and the 24 h fuzz gate (STAGE-017, 2026-12-06), so this stage is where 0.2.0-alpha.2's successor comes from. Items carried here by earlier closes:
- the 24 h fuzz run (never run; STAGE-004, STAGE-008, STAGE-010);
- a JPEG/TIFF write differential against ExifTool (STAGE-010: I3 covers PNG and WebP only);
- "a stable API" and a real-camera corpus (STAGE-015's list for the M1f publish).

**Measured at frame (`8151e01`):**
- 12 fuzz targets, all in the 60 s CI smoke. STAGE-020 adds `heic_boxes`.
- CI has fmt, clippy (both graphs), the oracle-required test and re-record jobs, cargo-deny (both graphs), the fuzz smoke, the `exif-audit` release smoke on Linux and macOS, MSRV 1.90.0, the red-proofs, the panic-free and unsafe re-checks, and docs.
- Against design §11, three things are missing: Windows, a `cargo tree | grep -- -sys` zero check, and an example smoke.
- `tests/metadata_oracle.rs` is the TIFF read-parity oracle (14 tests). No test enumerates the matrix.
- The library has no set operations (orientation, XMP edit), so design §8's write-orientation and write-xmp cells have nothing to test.

## Success Criteria

- Every fuzz target (13 with `heic_boxes`) has a recorded 24 h clean run on the release commit's code, with the procedure in the repo. Any crash found is fixed, with its seed committed, before the release.
- A matrix test enumerates container × operation × condition (with ICC, with C2PA, with thumbnail) and fails on any cell with no test. Every cell M1 claims is green.
- CI runs what design §11 lists, or the stage records why an item is dropped (jysf).
- The README carries the matrix, the parity claim with its evidence, and a server-side example that CI runs.
- `exif-core` is on crates.io at the version jysf chooses, cut from one tag by DEC-024's path.

## Scope

### In scope
- The 24 h fuzz procedure and run, and fixes for what it finds.
- The matrix test, and the JPEG/TIFF write differential carried from STAGE-010.
- CI completion against design §11.
- README, USAGE and examples.
- A public-API review before leaving the alpha line.
- The release spec.

### Explicitly out of scope
- M2 (exif-pro, the site, the workspace promotion, HEIC write).
- New library features, unless refinement adds them (see open questions).

## Spec Backlog

Sketch, ordered; refined at STAGE-020's close.

- [ ] (not yet written) — [M] Public API review before leaving alpha: list the public items, settle names and visibility, document stability (DEC), add a guard that catches an accidental public-API change
- [ ] (not yet written) — [M] CI against design §11: Windows (and macOS) test jobs, the `-sys` zero check, an example smoke; measure each gap first
- [ ] (not yet written) — [L] Oracle matrix: a matrix test over container × operation × condition that fails on a missing cell, plus the JPEG/TIFF write differential against ExifTool. **L: split at design** (the matrix guard, then the differential)
- [ ] (not yet written) — [M] README, USAGE and examples: the matrix, the parity claim and its evidence, a server-side upload example run in CI
- [ ] (not yet written) — [M] 24 h fuzz gate: the procedure (a recipe), the run of every target on the release candidate, the record; crashes become their own fix specs
- [ ] (not yet written) — [S] Release: exif-core and exif-audit leave the alpha line by DEC-024's path

**Count:** 0 shipped / 0 active / 6 pending

## Design Notes

**Open questions for jysf at refinement** (none blocks STAGE-020):
- **Version.** 0.2.0, 0.3.0 or 1.0.0 for the first release outside the alpha line?
- **Set operations.** Design §8's matrix has write-orientation and write-xmp cells, and the library has no set operations. Should M1f add them, or should the matrix mark them as not claimed in M1?
- **The Axum example.** Design §11 names `examples/axum_upload.rs`, which adds `axum` and `tokio` as dev-dependencies, under cargo-deny. Should it be that, or a dependency-free example?
- **Real-camera corpus.** Design §8 commits none. Is a local, uncommitted real-camera run a gate, or a note?
- **Windows.** Is it a required CI job, or is the binary smoke enough?

Ordering: the 24 h run goes last before the release, on code that no longer changes. A crash it finds sends the stage back to a fix spec, then a fresh run.

## Dependencies

### Depends on
- STAGE-020 (M1e) — `heic_boxes` and HEIC read cells
- DEC-024 — the publish path and guard

### Enables
- M2 (exif-pro, the site), on a published, stable `exif-core`
- monorail-000 moving from an exact alpha pin to a normal version requirement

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
