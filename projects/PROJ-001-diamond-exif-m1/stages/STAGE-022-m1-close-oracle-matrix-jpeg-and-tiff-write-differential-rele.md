---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-022                     # stable, zero-padded, continuous across the repo
  status: active                    # proposed | active | shipped | cancelled | on_hold
  priority: high                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: diamond-exif

created_at: 2026-12-31
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "Closes M1: parity with ExifTool is shown for every read and strip cell of the design's oracle matrix, including against ExifTool's own writer for JPEG and TIFF, and exif-core leaves the alpha line."
  delivers:
    - "A matrix test in which a read or strip cell without a test fails the build"
    - "JPEG, TIFF and DNG strip compared with ExifTool's own writer, every difference pinned with its reason"
    - "exif-core 0.2.0 on crates.io and exif-audit v0.2.0 as a normal GitHub release"
    - "A 24 h fuzz result that a single lost job can no longer cost a full rerun"
  explicitly_does_not:
    - "add set operations (Orientation, XMP write): not in M1 (jysf, 2026-12-31)"
    - "change what the strip removes"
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

# STAGE-022: M1 close: oracle matrix, JPEG and TIFF write differential, release 0.2.0

## What This Stage Is

What is left of M1 (design §12, row M1f). Every read and strip cell of the design's oracle matrix (§8) is named in one test and tied to evidence, so a missing cell fails the build. JPEG, TIFF and DNG get the comparison with ExifTool's own writer that PNG and WebP have had since SPEC-039. Then `exif-core` 0.2.0 and `exif-audit` v0.2.0 are released, out of the alpha line. When this ships, M1 can close (project ship, Prompt 1e).

## Why Now

STAGE-021 left these two items to a later stage (jysf, 2026-12-18). Everything else in M1f is done: the API is guarded (DEC-027), CI covers design §11, the README states the parity claim, and all 13 fuzz targets are clean for 24 h (run 52613892121 at `1a4c753a`).

## Decided at frame

- **The matrix covers read and strip only** (jysf, 2026-12-31). Design §8 also lists `write-orientation` and `write-xmp`, and §12 lists orientation and XMP operations under M1c. The library has no set operations. They are recorded as not in M1.
- **`All` and `Everything` keep removing Orientation with a JPEG's Exif segment**, as `exiftool -all=` does, and the docs say so. This is the answer for 0.2.0 to the question `strip-keeps-orientation`; an opt-in to keep it goes with set operations.
- **The version is 0.2.0** (jysf, 2026-12-31). It ends the `0.2.0-alpha.N` line. DEC-027's tiers stand: the container readers stay unstable until M2.

## Success Criteria

- One test lists every cell: container (JPEG, TIFF/DNG, PNG, WebP, HEIC) × operation (read; strip under each of the five presets, except HEIC, which is read-only) × condition (ICC, C2PA, thumbnail). Each cell names its evidence, or says why the cell cannot exist. A cell with neither fails, and this is shown red.
- For JPEG, TIFF and DNG, our output and ExifTool's for `-all=` and `-gps:all=` are compared over the committed fixtures. Every difference is pinned by class. An unpinned difference and a stale pin both fail, each shown red.
- `fuzz-long` can rerun one target, and the summary can join that rerun to the run it completes without weakening the 86,400 s requirement or mixing library versions.
- Every toolchain in `release.yml` is pinned, and a test enforces it.
- `exif-core` 0.2.0 is on crates.io and `v0.2.0` is a normal (not pre-release) GitHub release, both from one tag on `main`.
- The released library code is the code the 24 h fuzz run tested: `src/` differs from `1a4c753a` in comments only. If a spec here has to change library code, the affected targets are rerun before the release.

## Scope

### In scope
- The matrix test, the JPEG/TIFF/DNG write differential, the `fuzz-long` single-target rerun, the `release.yml` pin (DEC-016 amendment), the 0.2.0 release (a DEC amending DEC-024).

### Explicitly out of scope
- Set operations and an option to keep Orientation (above).
- A Windows binary. It first needs the directory-swap gap on Windows settled (STAGE-021 follow-ups).
- Code signing, notarization, Linux arm64 and crates.io Trusted Publishing (DEC-016 item 9, DEC-024).
- The items in the `stage-021-cleanups` signal, unless a spec edits the file an item names.

## Spec Backlog

- [x] SPEC-090 (shipped on 2026-12-31) [S] — Pin the toolchain in `release.yml` (`dtolnay/rust-toolchain@stable` today), with a layout test and a DEC-016 amendment
- [x] SPEC-091 (shipped on 2027-01-01) [M] — `fuzz-long` single-target rerun: an input naming one target, and a summary that joins it to an earlier run's records for the same library code
- [x] SPEC-092 (shipped on 2027-01-01) [M] — JPEG, TIFF and DNG write differential against `exiftool -all=` and `-gps:all=`: records, comparator, pinned difference classes, red proofs
- [x] SPEC-093 (shipped on 2027-01-01) [M] — The oracle matrix test: every read and strip cell tied to evidence or to a stated reason; fixtures for the cells found empty
- [x] SPEC-095 (shipped on 2027-01-02) [M] — Refuse a JPEG cut off inside a segment (added on 2027-01-01, jysf: "Fix it before 0.2.0"); needs a full 24 h fuzz run before SPEC-094
- [ ] SPEC-094 (frame) [M] — Release 0.2.0: version, changelog, README and crate docs out of alpha, `release.yml` making a normal release, then the cut (jysf publishes)

**Count:** 5 shipped / 1 active / 0 pending

The first two are independent of the rest. The differential comes before the matrix, because the matrix cites it. The release is last. None looks like an L; the matrix is the least certain, since its empty cells have not been counted.

## Design Notes

- **Reuse DEC-023.** SPEC-039's records, exit-code rules and pinned-difference method apply to JPEG and TIFF as they are; ExifTool exits 0 exactly when it wrote a file in all 218 runs below.
- **Measured at frame** (2026-12-31, ExifTool 13.55, a scratch crate over the committed builders `strip_shapes`, `oracle_jpeg`, `tiff_shapes` and `oracle_tiff`): 109 fixtures, 2 operations, 218 pairs.

  | Outcome | JPEG (77 fixtures) | TIFF and DNG (32) | Total |
  |---|---|---|---|
  | Same reading | 90 | 10 | 100 |
  | Different reading | 25 | 40 | 65 |
  | Only ExifTool refuses | 16 | 2 | 18 |
  | Only we refuse | 14 | 10 | 24 |
  | Both refuse | 9 | 2 | 11 |

  The differences seen fall in four classes:
  1. We keep the JFIF header under `Everything`; ExifTool removes it (24 pairs, all the JPEG `-all=` differences).
  2. ExifTool's `-all=` leaves a TIFF's image IFDs in place (IFD0, later pages, SubIFDs), so `Make`, `Artist` and the like survive there; we remove them.
  3. Under `Everything` in a TIFF we keep the ExifIFD entries that have no privacy category (`ISO`, `FNumber`, `ExposureTime`); ExifTool removes that IFD.
  4. ExifTool rewrites the TIFF, so its strip, tile and thumbnail offsets move (also the one JPEG `-gps:all=` difference). The comparator must compare the bytes an offset points at, not the offset.
- **None of this is a finding against the library yet.** Class 3 is the one to check against DEC-013 at design.
- **The release edits more than the version.** `release.yml` passes `--prerelease`, and `tests/release_layout.rs` requires it. That test also cannot see a stale stable version in the README (a residual SPEC-048 accepted). `src/lib.rs` still says the audit reports a HEIC as unsupported, which stopped being true in STAGE-020.
- **The release is jysf's to cut.** The tag push and `cargo publish` follow DEC-024's order. Claude never handles the token.

## Dependencies

### Depends on
- STAGE-021 — the API guard, CI, README evidence and the 24 h fuzz run
- STAGE-010 — DEC-023's write-parity method
- External: jysf's crates.io token and the decision to push the tag

### Enables
- Closing PROJ-001 (M1), then M2
- monorail-000 can move from the exact alpha pin to `0.2`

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
