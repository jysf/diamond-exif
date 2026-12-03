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
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high                   # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved
  verify_rounds: [punch-list, punch-list, approved]

project:
  id: PROJ-001
  stage: STAGE-015
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-sonnet-5-5      # HANDOFF-100; (any agent — see docs/porting.md)
  created_at: 2026-12-03

references:
  decisions: [DEC-024, DEC-016, DEC-014, DEC-015]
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
  sessions:
    - cycle: build
      handoff: HANDOFF-100
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 156786
      estimated_usd: null
      duration_minutes: 17
      recorded_at: 2026-12-03
      notes: "One part, one subagent (claude-sonnet-5-5). The orchestrator recorded the harness figure: 156,786 tokens, 58 tool calls, 1,002 s. PR #78 at 2946bff."
    - cycle: verify
      handoff: HANDOFF-101
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 176066
      estimated_usd: null
      duration_minutes: 12
      recorded_at: 2026-12-03
      notes: "Verify subagent; the orchestrator recorded the harness figure: 176,066 tokens, 54 tool calls, 704 s. Punch list at 2c1d2dc: 1 M (changelog section omits the PNG/WebP walk, read, audit and strip specs), 2 L (the [Unreleased] check matches prose; the publish line is not tied to [package])."
    - cycle: build
      handoff: HANDOFF-102
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 144814
      estimated_usd: null
      duration_minutes: 3
      recorded_at: 2026-12-03
      notes: "Punch-list round (verify round 1, HANDOFF-101). The orchestrator recorded the harness figure: 144,814 tokens, 22 tool calls, 183 s. Tip 6f5edfa."
    - cycle: verify
      handoff: HANDOFF-103
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 159781
      estimated_usd: null
      duration_minutes: 15
      recorded_at: 2026-12-03
      notes: "Verify round 2 subagent; the orchestrator recorded the harness figure: 159,781 tokens, 54 tool calls, 892 s. Punch list at a11345c: 4 L, wording in the new PNG/WebP CHANGELOG entries."
    - cycle: build
      handoff: HANDOFF-104
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 90773
      estimated_usd: null
      duration_minutes: 1
      recorded_at: 2026-12-03
      notes: "Punch-list round 2 (verify round 2, HANDOFF-103). The orchestrator recorded the harness figure: 90,773 tokens, 13 tool calls, 64 s. Fix a9df124, tip cd00fee."
  totals:
    tokens_total: 728220
    estimated_usd: 0.00
    session_count: 5
shipped_at: 2026-12-03
---

# SPEC-042: exif-core crates.io pre-release

## Context

monorail-000's Linear DNG export builds its Exif block with this crate, and the irradiance DNG writer places it (STAGE-007, monorail-000/DEC-075). The consumer needs a **real crates.io version it can pin exactly**, not a git dependency (monorail-000/DEC-077 item 2; question `exif-block-crates-io-release`, answered by jysf 2026-11-21): an early pre-release of `exif-core` once STAGE-007 ships and SPEC-025 and SPEC-026 are verified, without waiting for M1f. STAGE-007 shipped on 2026-12-02 with all four specs verified, so this is unblocked.

This is the **library publish** that DEC-016 item 2 deferred to "a deliberate, separate release spec": `Cargo.toml` says `publish = false` and `tests/release_layout.rs` fails unless it does. A crates.io publish can be yanked but never removed, and the name `exif-core` is claimed for good, so this spec needs its own decision record (DEC-024, amending DEC-016 item 2) and jysf's explicit go-ahead at the cut.

STAGE-006's reflection put the library publish "after the 24 h fuzz gate and a real-camera corpus". jysf's 2026-11-21 answer overrides that for a **pre-release**: the version is flagged pre-M1, and the 24 h gate and the corpus stay with the M1f publish.

## Release Scope

- **Version / tag:** `0.2.0-alpha.1`, annotated tag `v0.2.0-alpha.1` on the merge commit of the Phase 1 PR (DEC-024 item 1, jysf 2026-12-03). `v0.1.0-alpha.1` is the `exif-audit` binary release of 2026-11-21.
- **What's included:** everything on main since `v0.1.0-alpha.1` (338 commits). For the consumer: the Exif block builder and its byte-order conversion (SPEC-025, SPEC-041), recorded ExifTool parity of a placed block (SPEC-026, test-only), strip-policy presets while building (SPEC-027). Also PNG and WebP strip (STAGE-010), the `rights` category (SPEC-033), the JFIF thumbnail fix (SPEC-040) and PATCH-001.
- **Delivery shapes:** **library** (crates.io `exif-core`, published by jysf from their machine) and **binary** (`exif-audit` GitHub pre-release, cut by the unchanged `release.yml` from the same tag; DEC-024 item 2).

### Measured at frame (2026-12-02)

- `exif-core`, `exif_core` and `diamond-exif` are all free on crates.io (API returns 404).
- `cargo package` in a scratch copy with `publish = false` removed (nothing uploaded): 53 files, 1.1 MiB (275.3 KiB compressed); the packaged crate builds in verification. The `include` allow-list keeps `tests/`, `fuzz/`, fixtures and process directories out; cargo warns that each integration test is not packaged, which is expected. The `exif-audit` bin is in the package, so `cargo install exif-core` would install it.
- `[dependencies]` is empty; `rust-version = "1.90"`.

### Decisions made here (DEC-024 records them)

1. **Version `0.2.0-alpha.1`** (jysf).
2. **One tag, both channels** (jysf): `release.yml` is not changed.
3. **jysf publishes locally** (jysf): `cargo publish --locked --dry-run` from a clean clone before the tag; the tag; `release.yml` green; `cargo publish --locked` from a clean clone at the tag. No token, job, secret or action in CI.
4. **`publish = ["crates-io"]`** replaces `publish = false`; `tests/release_layout.rs` guards it.
5. **Metadata:** `keywords = ["exif", "metadata", "privacy", "tiff", "strip"]`, `categories = ["multimedia::images", "parser-implementations"]`; the bin stays in the package; the three rustdoc warnings are fixed and `just doc` (warnings denied) runs in CI.
6. **Promise:** nothing stable; pin `=0.2.0-alpha.1`; no `non_exhaustive` change.
7. **Rollback:** `gh release delete v0.2.0-alpha.1 --cleanup-tag --yes`; `cargo yank --version 0.2.0-alpha.1 exif-core` (documented, not rehearsed).

## Inputs

- `Cargo.toml`, `Cargo.lock`, `tests/release_layout.rs`, `README.md`, `CHANGELOG.md`.
- The three rustdoc warnings: `src/report/mod.rs:20` (links to the private `csv::HEADER`), `src/audit/preview.rs:116` (unresolved `ContainerKind::strippable`), `src/lib.rs:6` (`write` is both a module and a macro).
- `.github/workflows/ci.yml`, `app.just`.

## Outputs

- `Cargo.toml`: version `0.2.0-alpha.1`, `publish = ["crates-io"]` (its comment rewritten to say why, citing DEC-024), `keywords`, `categories`, the description still ending "(pre-release)"; `Cargo.lock` agrees.
- `tests/release_layout.rs`: `VERSION = "0.2.0-alpha.1"`; the publish check asserts `publish = ["crates-io"]` exactly; README needles updated; red-proofs for the new checks.
- `app.just`: a `doc` recipe (`RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --lib`); `ci.yml`: a `rust / doc -D warnings` job running it on the pinned toolchain.
- Doc-comment fixes in `src/report/mod.rs`, `src/audit/preview.rs`, `src/lib.rs` (no code change).
- `CHANGELOG.md`: the `[Unreleased]` entries move under `## [0.2.0-alpha.1] - <date of the Phase 1 PR>`, with a first line naming this as exif-core's first crates.io release; an empty `## [Unreleased]` above it.
- `README.md`: the status table and "What to expect" say `exif-core` is on crates.io as a pre-release to pin exactly, with `exif-core = "=0.2.0-alpha.1"`; the Install section names `v0.2.0-alpha.1` where it named the binary version; `cargo install exif-core` is mentioned as working but unsupported (the GitHub binaries are the supported channel).
- DEC-024 accepted by jysf before the build; DEC-016's header notes that item 2 is amended by DEC-024.

## Release Notes

**Headline:** `exif-core` is on crates.io: a pre-release you can pin exactly, with the relocatable Exif block builder.

- **Exif block for another TIFF writer (new):** build a source TIFF, DNG or JPEG Exif blob's Exif, GPS and Interop IFDs as one block at a base you choose, in the source's byte order or converted to the other; MakerNote and unsafe entries are left out and named; the block is read back before you get it; ExifTool reads a placed block the same as its source (recorded and replayed in CI); DEC-009 strip presets apply while building.
- **PNG and WebP strip (library):** whole-chunk removal under every preset, `eXIf`/`EXIF` edited in place, checked against ExifTool's own writer; `exif-audit` previews PNG and WebP as strippable.
- **Copyright is its own category, `rights`,** kept under `AllPii`.
- **Fixed:** a JFIF APP0 thumbnail is reported and stripped; strip writer hardening from an external review.
- `exif-audit` binaries for the same version, as before.

**Breaking / action required:** this is an alpha: any `0.2.0-alpha.N` may change the API. Pin `exif-core = "=0.2.0-alpha.1"`. The `rights` category changes what `AllPii` keeps compared with `v0.1.0-alpha.1`.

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

*At ship (2026-12-03): `[~]` = the `[now]` part verified in build and by two verify rounds (manifest and lock at `0.2.0-alpha.1`; a fresh clone packs 54 files, 275.6 KiB compressed, and `cargo publish --locked --dry-run` passes; a scratch consumer against the unpacked package builds a block from `audit-full-house-tiff`, 48 bytes default and 6 under `AllPii`); the `[cut]` part is jysf's. Item 6's commands were checked against `gh` 2.105.0 and cargo 1.90.0 `--help`, not run.* *At the cut (2026-12-03): every `[cut]` part checked (see Cut Record) except docs.rs, which was still in its build queue when recorded.*

Timing: `[now]` verified in Phase 1 (build or verify) with evidence; `[cut]` only after the tag or the publish, verified by jysf at the cut.

- [x] **1. Version / tag integrity & build provenance** `[now]` for the manifest, `[cut]` for the tag. `Cargo.toml`, `Cargo.lock`, `tests/release_layout.rs` and the changelog heading all say `0.2.0-alpha.1`. At the cut: exactly one tag, annotated, `v0.2.0-alpha.1`, points at the release commit (`git ls-remote --tags origin`); `release.yml`'s check job passes; the published binary prints `exif-audit 0.2.0-alpha.1 (<sha>)`; the crates.io page shows `0.2.0-alpha.1` with the repository link.
- [x] **2. Artifact trust on a clean host** `[cut]`, binary channel only: as SPEC-024 (curl or `gh release download`, then `shasum -a 256 -c`). The crate: `N/A`, its source is compiled by the consumer.
- [x] **3. Distribution-channel trust** `[now]` and `[cut]`. `[now]`: from a clean clone of the Phase 1 branch, `cargo package --list` shows only the AC4 files and `cargo publish --locked --dry-run` passes (packages, verifies, uploads nothing). `[cut]`: in an empty directory with no clone, a fresh crate adds `exif-core = "=0.2.0-alpha.1"` and `cargo build` resolves it from crates.io; docs.rs builds the version.
- [x] **4. Data isolation** `N/A`: the library does no I/O and holds no data; the CLI reads only the paths named (DEC-011).
- [x] **5. Runtime smoke on a clean host** `[now]` and `[cut]`. A scratch consumer crate outside the repo (`/private/tmp/claude-501/spec042-consumer/`) reads a committed TIFF or DNG fixture through `include_bytes!`, builds a block with `exif_block(&src, &BlockOptions::new())`, writes it at base 8 and asserts a non-empty block with an Exif position, then builds one with `BlockOptions::new().with_policy(StripPolicy::AllPii)`. `[now]`: against the **packaged** crate (a `path` dependency on the directory `cargo package` unpacks under `target/package/`), so the smoke tests what crates.io will hold. `[cut]`: the same crate with `exif-core = "=0.2.0-alpha.1"` from crates.io. The binary: the smoke checks `release.yml` runs.
- [x] **6. Rollback / uninstall** `[cut]`. Binary: `gh release delete v0.2.0-alpha.1 --cleanup-tag --yes` (syntax checked against the installed `gh`). Crate: `cargo yank --version 0.2.0-alpha.1 exif-core` withdraws it from new resolution; it cannot be deleted, and a yank cannot be rehearsed without a real version. DEC-024 item 3's order keeps every step before `cargo publish` reversible. Recorded, not exercised.

## Acceptance Criteria

- [x] **AC1. Manifest.** `Cargo.toml` says `version = "0.2.0-alpha.1"`, `publish = ["crates-io"]` (no `publish = false` anywhere), the DEC-024 `keywords` and `categories`, and a description ending in "(pre-release)."; `Cargo.lock` agrees; `include` is unchanged; `[dependencies]` is still empty.
- [x] **AC2. The guard moves, it does not vanish.** `tests/release_layout.rs` (`VERSION = "0.2.0-alpha.1"`) fails when the manifest says `publish = false`, has no `publish` line, names any registry other than exactly `crates-io`, or disagrees with the lock on the version, and when the `[0.2.0-alpha.1]` changelog section is missing or empty. Each is shown red on a mutated copy, like the existing red-proofs.
- [x] **AC3. Docs build clean.** `just doc` (`RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --lib`) passes on 1.90.0 and latest stable. The three warnings are fixed by doc-comment edits only (the `src/` diff touches doc comments and nothing else). A CI job `rust / doc -D warnings` runs it. Shown red: on the current tree `just doc` fails, and reintroducing one broken link fails it again.
- [x] **AC4. Packaging.** From a clean clone of the branch, `cargo package --list` lists only files under `src/`, `Cargo.toml`, `README.md`, `LICENSE-MIT`, `LICENSE-APACHE`, and the files cargo generates (`Cargo.toml.orig`, `.cargo_vcs_info.json`, `Cargo.lock` if cargo adds one). `cargo publish --locked --dry-run` passes. Record the file count and compressed size.
- [x] **AC5. Consumer smoke against the packaged crate** (pre-flight item 5 `[now]`): the scratch crate builds on 1.90.0 and its assertions pass.
- [x] **AC6. Changelog and README.** `CHANGELOG.md` has a non-empty `## [0.2.0-alpha.1] - YYYY-MM-DD` section (the current `[Unreleased]` entries plus a first line naming the crates.io release) and an empty `## [Unreleased]` above it; `release.yml`'s notes extraction, run locally on the new changelog, produces that section. README says exif-core is on crates.io as a pre-release, gives `exif-core = "=0.2.0-alpha.1"`, no longer says the library is not published, and keeps the binary Install section accurate for `v0.2.0-alpha.1`.
- [x] **AC7. Decisions.** DEC-024 accepted by jysf before build; DEC-016's header says item 2 is amended by DEC-024; `decisions/INDEX.md` not committed.
- [x] **AC8. Gates.** `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (no skips), `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`; clippy on latest stable; `release.yml` unchanged (`git diff --quiet origin/main -- .github/workflows/release.yml`).

## Failing Tests

Written first, red before the change.

- `tests/release_layout.rs`: `cargo_version_is_the_alpha_and_publish_is_false` becomes `cargo_version_and_registry_are_as_released` with the new rules (red: the manifest still says `0.1.0-alpha.1` and `publish = false`). Red-proofs on mutated copies of the real manifest and lock: `red_proof_publish_false_is_rejected`, `red_proof_missing_publish_line_is_rejected`, `red_proof_other_registry_is_rejected`, `red_proof_version_lock_mismatch_is_rejected`. `changelog_and_readme_carry_the_release` with the new README needles (`=0.2.0-alpha.1`, `crates.io`) and without `not published`.
- `just doc`: red on the current tree (three warnings) before the doc fixes.

## Non-Goals

The publish itself and the tag (jysf, Phase 2); any change to `release.yml`; Trusted Publishing; `non_exhaustive` changes; splitting the bin into its own crate; any library or CLI behaviour change; STAGE-014; the M1f gates; a crates.io-specific README.

## Notes for the Implementer

- **Phase 1 only.** Never run `cargo publish` without `--dry-run`, never push a tag, never log in to crates.io, never handle a token. A dry run needs no token.
- `cargo package` and `cargo publish --dry-run` need `publish` to allow crates.io, so they work only after AC1. Run them from a clean clone of the pushed branch in a scratch directory, so untracked files cannot leak into the list.
- `RUSTUP_TOOLCHAIN=1.90.0` with `~/.cargo/bin` first in PATH; clippy also on latest stable (CI's). Separate `CARGO_TARGET_DIR`s for scratch copies.
- The rustdoc fixes: a link to a private item becomes plain code formatting or a public path; `ContainerKind::strippable` gets its real path (find where it lives); the `write` ambiguity takes a disambiguator (`mod@write`). Doc comments only.
- `release.yml` reads the release notes from the changelog section of the tag's version; run its extraction against the new section locally (AC6).
- Never pass `-m` to ExifTool; never commit `decisions/INDEX.md`; restore `fuzz/Cargo.lock` if a run changes it; never `git stash` bare.
- At the cut (jysf): the order in DEC-024 item 3, then pre-flight items 1, 2, 3, 5 `[cut]`, then one line in `## Cut Record

*Filled after Phase 2.* **Cut 2026-12-03 by jysf, in DEC-024 item 3's order; checks recorded by claude-opus-5-5.**
- **Tag:** the annotated tag `v0.2.0-alpha.1` (tag object `1097edb`) points at `8dce1ce`, the merge of PR #78 on `main`. It is the only `v0.2*` tag on origin.
- **Binaries:** `release.yml` run 47143940260 succeeded: the tag check, three builds with smoke, and the checksums and release jobs.
- **GitHub pre-release:** https://github.com/jysf/diamond-exif/releases/tag/v0.2.0-alpha.1 has three archives and `SHA256SUMS`.
  - A `gh release download` passes `shasum -a 256 -c` for all three.
  - `exif-audit --version` prints `exif-audit 0.2.0-alpha.1 (8dce1ce)`.
- **crates.io:** `exif-core 0.2.0-alpha.1` was published at 2026-12-03T15:56Z, with checksum `c9da96c0…` and the repository link. It is not yanked.
- **Consumer smoke:** a fresh crate (`cargo add exif-core@=0.2.0-alpha.1`, rustc 1.90.0, no path dependency) resolves the crate from the crates.io index. It builds a block from `audit-full-house-tiff` and prints `default len=48 AllPii len=6 OK`.
- **docs.rs:** queued at record time.

**User outcome:** before, a Rust project needed a git dependency to use the Exif block builder. Now monorail-000, and anyone else, can pin `exif-core = "=0.2.0-alpha.1"` from crates.io, and the `exif-audit` binaries for the same version are on the GitHub release.
---

## Reflection

*Appended during **ship**. Four questions, short answers.*

1. **What would I do differently next release?**
   — Read the whole changelog section against what shipped since the last release, at design. The `[Unreleased]` entries were taken as the release's contents, and nine specs (PNG and WebP read, audit and strip) had never written one; verify round 1 found it, and the builder's first draft of the missing entries then carried four wording errors that verify round 2 found. Release notes written from specs need the same claim-by-claim check as code, and that check belongs in the build brief.

2. **Does any template, constraint, or decision need updating?** (e.g. a new
   pre-flight category to add to this template)
   — DEC-024 added (amends DEC-016 item 2). Yes, process: feature specs ship without a CHANGELOG entry (nine did between the two releases), so the release spec inherits the gap. Recorded as the signal `specs-ship-without-changelog-entries` in `guidance/signals.yaml`. The release pre-flight could also gain "changelog section matches the shipped specs since the last tag".

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. At the cut: DEC-024 item 3's order, then pre-flight items 1, 2, 3, 5 `[cut]`, a line in `## Cut Record`, and monorail-000 told the version. If the PR merges after 2026-12-03, the changelog date changes first. STAGE-014 (block hardening) is already queued.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — verify
