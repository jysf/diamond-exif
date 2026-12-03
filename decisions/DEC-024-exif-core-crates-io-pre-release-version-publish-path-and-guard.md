---
insight:
  id: DEC-024
  type: decision
  confidence: 0.8
  audience:
    - developer
    - operator
    - agent

agent:
  id: claude-opus-5-5
  session_id: null

project:
  id: PROJ-001
repo:
  id: diamond-exif

created_at: 2026-12-03
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - "Cargo.toml"
  - "Cargo.lock"
  - "tests/release_layout.rs"
  - "README.md"
  - "CHANGELOG.md"
  - "src/lib.rs"
  - "src/report/mod.rs"
  - "src/audit/preview.rs"
  - ".github/workflows/ci.yml"
  - "app.just"

tags:
  - release
  - versioning
  - distribution
  - supply-chain
---

# DEC-024: exif-core's first crates.io pre-release: 0.2.0-alpha.1, one tag for both channels, a local publish, an explicit registry allow-list

## Decision

`exif-core` is published to crates.io for the first time as `0.2.0-alpha.1`, from the commit the annotated tag `v0.2.0-alpha.1` points at. The same tag cuts the `exif-audit` binary pre-release through the unchanged `release.yml`. jysf runs the publish locally with their own token. `publish = false` becomes `publish = ["crates-io"]`, and `tests/release_layout.rs` guards that line and ties every published version to a changelog section. This amends DEC-016 item 2 ("the library is not published") and nothing else in DEC-016.

## Context

monorail-000's DNG export needs the Exif block builder (STAGE-007) as a published version it can pin exactly, not a git dependency (monorail-000/DEC-077 item 2; question `exif-block-crates-io-release`, answered by jysf 2026-11-21). STAGE-007 shipped on 2026-12-02, which was the condition. DEC-016 made `publish = false` a deliberate guard and said removing it is "a deliberate, separate release spec": SPEC-042 is that spec, and this record keeps its reasons.

A crates.io publish cannot be removed, only yanked, and the name `exif-core` is claimed for good. The writer API is still young. So the version must say plainly that nothing is stable, and the publish must be a human act.

Measured at frame and design (2026-12-02 and 03): `exif-core`, `exif_core` and `diamond-exif` are free on crates.io; `cargo package` in a scratch copy (guard removed, nothing uploaded) packs 53 files, 275.3 KiB compressed, and the packaged crate builds; `cargo doc --no-deps --lib` with `RUSTDOCFLAGS='-D warnings'` fails on three warnings (a private intra-doc link in `src/report/mod.rs`, an unresolved link to `ContainerKind::strippable` in `src/audit/preview.rs`, and an ambiguous `write` link in `src/lib.rs`), so docs.rs would render broken links.

## Decisions

1. **Version `0.2.0-alpha.1`** (jysf, 2026-12-03). The tag `v0.1.0-alpha.1` is the `exif-audit` binary release of 2026-11-21 and cannot be reused. On `0.x` a minor bump says the API grew or changed, and since alpha.1 it has gained the Exif block builder, PNG and WebP strip and the `rights` category. `Cargo.toml` and `Cargo.lock` move to `0.2.0-alpha.1`.
2. **One tag, both channels** (jysf, 2026-12-03). The annotated tag `v0.2.0-alpha.1` on a commit of `main` triggers `release.yml` unchanged: it checks the tag equals the `Cargo.toml` version, builds and smokes the three `exif-audit` targets and creates the GitHub pre-release. The crate is published from the same commit. One version names both artifacts.
3. **jysf publishes locally** (jysf, 2026-12-03). Claude never handles a crates.io token, and no workflow gets one: no new job, secret or action, so DEC-016 item 3's four-action allow-list stands. The cut order puts every reversible check before the irreversible step:
   1. Phase 1 PR merged; `main` green.
   2. In a clean clone of `main` at the release commit: `cargo publish --locked --dry-run` (packages, verifies the build, uploads nothing).
   3. Push the annotated tag; wait for `release.yml` to finish green (the GitHub release is reversible: `gh release delete v0.2.0-alpha.1 --cleanup-tag --yes`).
   4. In a clean clone at the tag: `cargo publish --locked`.
   5. The consumer smoke (SPEC-042 pre-flight item 5) against the published version.

   If step 4 fails, the GitHub release and tag can still be withdrawn and the cut retried; once step 4 succeeds the version exists for good.
4. **`publish = ["crates-io"]`, not a deleted line.** An explicit registry allow-list keeps the intent visible in the manifest and rules out any other registry. `tests/release_layout.rs` asserts that exact line where it asserted `publish = false`, keeps asserting that `Cargo.toml` and `Cargo.lock` agree on the version it names, and keeps requiring a non-empty `## [<version>] - ` section in `CHANGELOG.md`. A later publish therefore needs a version bump and a changelog section in a reviewed PR; crates.io itself refuses to publish an existing version twice. A stray `cargo publish` of an unreleased version is still possible for anyone with the token: that is accepted, and the token is jysf's alone.
5. **Package contents and metadata.** The `include` allow-list is unchanged (no tests, fixtures, fuzz or process directories ship). The `exif-audit` bin stays in the package, so `cargo install exif-core` builds it; the GitHub binaries remain the supported channel and the README says so. Added: `keywords = ["exif", "metadata", "privacy", "tiff", "strip"]`, `categories = ["multimedia::images", "parser-implementations"]`; `documentation` is left to crates.io's docs.rs default; `readme` stays the repository README. The three rustdoc warnings are fixed and a CI step (`just doc`: `cargo doc --no-deps --lib` with `RUSTDOCFLAGS='-D warnings'`) keeps them fixed.
6. **What a pre-release promises: nothing stable.** Any `0.2.0-alpha.N` may break the API; consumers pin exactly (`exif-core = "=0.2.0-alpha.1"`; a requirement that names no pre-release never selects one, so a plain `"0.2"` would not find it). The README and the crate description say so. The MSRV stays `rust-version = "1.90"`. No `#[non_exhaustive]` change is part of this release: 7 public library enums are exhaustive today (`ByteOrder`, `Severity`, `Disposition`, `ItemKind`, `FailReason`, `FileResult`, `Format`), and under an exact-pin alpha that is not a compatibility risk; the M1f publish revisits it.
7. **Rollback.** The binary channel: `gh release delete v0.2.0-alpha.1 --cleanup-tag --yes` (as DEC-016). The crate: `cargo yank --version 0.2.0-alpha.1 exif-core`, which stops new lockfiles from selecting it but does not remove it; an existing exact pin keeps resolving. A yank cannot be rehearsed without a real version; SPEC-042 records the command, not a rehearsal.

## Alternatives Considered

- **`0.1.0-alpha.2`.** Rejected (jysf): it reads as the same line as the binary alpha, while the API has grown substantially.
- **A crate-only tag (binaries skipped).** Rejected (jysf): it needs a workflow change, and the GitHub release and crates.io would disagree about the current version.
- **CI publishes with crates.io Trusted Publishing.** Rejected (jysf): it adds `rust-lang/crates-io-auth-action` beyond DEC-016's four actions and a crates.io trust setting, for one manual publish. Revisit if publishing becomes routine.
- **Delete `publish = false` without a replacement.** Rejected: the manifest would no longer say where the crate may go, and the layout test would lose its anchor.
- **Exclude the `exif-audit` bin from the package.** Rejected: it costs nothing to ship (no dependency, the library stays I/O-free), and splitting the bin into its own crate is the M2 workspace's job.

## Consequences

- **Positive:** monorail-000 can pin a real version; the cut stays rehearsable up to the last command; the supply-chain surface of the workflows is unchanged.
- **Negative:** the publish depends on jysf's machine and token; a published version cannot be withdrawn, only yanked; the crates.io page shows the long, CLI-first repository README.
- **Neutral:** `Cargo.toml`, `Cargo.lock` and `tests/release_layout.rs` move to `0.2.0-alpha.1`; `exif-audit --version` reports `0.2.0-alpha.1` from the new binaries.

## Validation

`tests/release_layout.rs` asserts the registry line, the version and the changelog section, with a red-proof for each (a `publish = false` manifest, a missing `publish` line, a version mismatch). `just doc` is green in CI. `cargo publish --locked --dry-run` passes from a clean clone before the tag. After the cut, a scratch crate pinning `=0.2.0-alpha.1` from crates.io builds an Exif block from a fixture and reads it back. Revisit at the M1f publish (stability promise, `non_exhaustive`, the README crates.io renders) or if publishing becomes routine (Trusted Publishing).

## References

- Related specs: SPEC-042 (this release), SPEC-024 (the binary release), SPEC-025, SPEC-041, SPEC-026, SPEC-027 (what the consumer needs)
- Related decisions: DEC-016 (amended: item 2), DEC-014, DEC-015
- External: monorail-000/DEC-077 item 2; question `exif-block-crates-io-release`
