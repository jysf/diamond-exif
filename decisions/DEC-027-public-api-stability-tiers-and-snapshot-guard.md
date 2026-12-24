---
insight:
  id: DEC-027
  type: decision
  confidence: 0.70
  audience:
    - developer
    - agent
agent:
  id: claude-opus-5-5
  session_id: null
project:
  id: PROJ-001
repo:
  id: diamond-exif
created_at: 2026-12-23
supersedes: null
superseded_by: null
status: proposed
deciders: [jysf, claude]
affected_scope:
  - "src/lib.rs"
  - "src/**/mod.rs"
  - "src/reader.rs"
  - "api/**"
  - "scripts/api-*.sh"
  - ".github/workflows/ci.yml"
tags:
  - api
  - stability
  - ci
---

# DEC-027: exif-core's public API has two stability tiers, and a committed snapshot guards all of it

## Decision

exif-core's public API is split into a **stable** tier and an **unstable**
tier, by module. A committed snapshot of every public item, in both tiers, is
diffed in CI, so no public-API change is accidental.

## Context

STAGE-021 makes the public API reviewed, documented and guarded before M1
leaves the alpha line. Measured on 2026-12-23 (SPEC-081 design), at
`45451248`, from rustdoc JSON (nightly-2026-07-11, format version 60):

- 744 reachable public items, counting modules, re-exports, items, methods,
  variants and fields:

  | Where | Items |
  |---|---|
  | crate root re-exports | 6 |
  | `audit`, `error`, `policy`, `report`, `write` | about 344 |
  | `heic`, `jpeg`, `png`, `tiff`, `webp`, `reader` | about 392 |

- The integration tests use 10 of the 11 public modules directly, so making
  the walkers private would mean rewriting most of `tests/`.
- Only two types from the second group appear in the first group's
  signatures:
  - `reader::ByteOrder`, in `write`'s `BlockOptions::with_byte_order`,
    `byte_order` and `source_byte_order`;
  - `tiff::IfdKind`, in `write`'s `ifd` and in `audit::categorize`.
- cargo-semver-checks 0.51 skips every check on a pre-release version unless
  a release type is forced. Even then it reports breakage, not additions.

jysf chose the two tiers and the snapshot guard on 2026-12-23.

## The tiers

- **Stable:**
  - the crate-root re-exports (`Error`, `Result`, `StripPolicy`,
    `StripSpec`, `sanitize`, `strip`, `StripError`, `Stripped`);
  - every public item of `audit`, `error`, `policy`, `report` and `write`;
  - `reader::ByteOrder` and `tiff::IfdKind`, because stable signatures name
    them.
- **Unstable:** every other public item of `heic`, `jpeg`, `png`, `tiff`,
  `webp` and `reader`, including the container readers (`jpeg::read`,
  `png::read`, `webp::read`) and the TIFF engine. These modules stay public
  for the tests, the CLI and callers who accept churn. Each module's doc
  says it is unstable until M2.
- **A stable signature never names an unstable type.** The guard checks
  this. A new crossing means either the type becomes stable here, by
  amending this DEC, or the signature changes.

## What "stable" promises while the version is 0.x

- **A change to a stable item is deliberate.** It lands with the snapshot
  updated in the same change, and with a CHANGELOG entry under `### API`
  naming it.
- **A removal or an incompatible change to a stable item bumps the minor
  version** at the next release (0.2 → 0.3). An addition does not.
- **Unstable items carry no version promise.** Their snapshot lines still
  change only on purpose: the guard covers both tiers.

## Alternatives Considered

- **Everything stable.** All 744 items promised, after an item-by-item
  review of names and visibility. Rejected: the walkers' shapes are expected
  to change for M2's HEIC writing, and a promise there would block that.
- **Narrow, behind a feature.** Move the walkers behind an `unstable`
  feature that the tests enable through a self dev-dependency. Rejected for
  now: more churn than the release needs, and two build shapes to test.
- **cargo-semver-checks as the guard.** Rejected as the only guard: it is
  skipped on pre-release versions unless forced, and it misses an accidental
  addition. It can be added beside the snapshot later.
- **Both a snapshot and semver-checks.** Not chosen: two jobs to keep, for
  little gain while the version is 0.x.

## Consequences

- **Positive:**
  - Every public-API change shows as a reviewed diff of `api/exif-core.txt`.
  - Callers know which part of the crate they can build on.
- **Negative:**
  - The container readers are not promised, though the crate doc presents
    them as the way to read.
  - CI needs a pinned nightly for rustdoc JSON, whose format changes between
    nightlies. A pin bump re-measures the format.
- **Neutral:**
  - No item changes visibility or name in SPEC-081.
  - The discriminant change cargo-semver-checks found since
    `v0.2.0-alpha.2` is allowed, because that version is an alpha.

## Validation

- The guard fails on a planted addition, removal and signature change in each
  tier, and on a stable signature that names an unstable type (SPEC-081's red
  proofs).
- Revisit at M2, when HEIC writing lands. Promote a walker to stable, or
  amend this DEC, if callers depend on it.

## References

- Related specs: SPEC-081.
- Related decisions: DEC-001 (tolerant walk), DEC-025 (HEIC walk).
- STAGE-021's Success Criteria: "The public API is listed, named and
  documented as DEC-recorded stability. A test fails on an accidental change
  to it."
