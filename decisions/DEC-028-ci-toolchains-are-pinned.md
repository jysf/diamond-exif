---
insight:
  id: DEC-028
  type: decision
  confidence: 0.75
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
created_at: 2026-12-25
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - ".github/workflows/ci.yml"
  - ".github/workflows/release.yml"
  - "tests/ci_layout.rs"
  - "guidance/toolchain-brief.md"
tags:
  - ci
  - toolchain
---

# DEC-028: CI's Rust toolchains are pinned, and stable is bumped on purpose

## Decision

Every Rust toolchain that `.github/workflows/ci.yml` installs is a pinned
version. In particular, "stable" means one exact release, set once in the
workflow's `env` as `RUST_STABLE`. A new stable is adopted in its own commit,
which bumps `RUST_STABLE` and fixes whatever the new compiler and clippy
report. It is never adopted implicitly by a CI run.

`tests/ci_layout.rs` enforces this: every `dtolnay/rust-toolchain` use in
`ci.yml` is one of the allowed pinned forms.

## Context

Until SPEC-082 the clippy, test and most gate jobs used
`dtolnay/rust-toolchain@stable`, which installs whatever stable is current.
On 2026-12-22 stable moved from 1.100.1 to 1.101.0, and the new clippy's
`items_after_test_module` lint failed PR #128 on code that PR had not touched
(`tests/support/oracle.rs`, fixed in `3df1af4a`).

This repository already pins every other moving part of its gates:
- MSRV `1.90.0`;
- the API snapshot's `nightly-2026-07-11`;
- ExifTool 13.55, by version and checksum.

Design §11 says "stable + MSRV". This DEC keeps both, and makes "stable" an
exact, recorded version.

## The allowed forms

| Use | Where | Why |
|---|---|---|
| `dtolnay/rust-toolchain@master` with `toolchain: ${{ env.RUST_STABLE }}` | every job that means "stable" | one bump point for the whole workflow |
| `dtolnay/rust-toolchain@1.90.0` | `msrv`, `doc` | the MSRV floor (`rust-version = "1.90"` in `Cargo.toml`) |
| `dtolnay/rust-toolchain@master` with `toolchain: nightly-2026-07-11` | `api` | rustdoc JSON format 60 (DEC-027) |
| `dtolnay/rust-toolchain@nightly` | `fuzz-smoke` only | recorded exception, see below |

`RUST_STABLE` is a full `x.y.z` version.

## Amendment 2026-12-31 (SPEC-090; accepted when it merges): `release.yml` follows the same pin

`release.yml` uses the first form in the table above, with its own `RUST_STABLE` in its top-level `env`. Workflows cannot share an `env`, so the value is written twice, and `tests/ci_layout.rs` fails if the two differ. A bump edits both files in one commit. This replaces two consequences below: that `release.yml` keeps `@stable`, and that a bump is a one-line change (it is now one line in each file).

## Alternatives Considered

- **Keep floating stable.** New lints show up early, but they fail whichever
  PR is open, which is unrelated work. Rejected by jysf on 2026-12-25.
- **A `rust-toolchain.toml`.** It would also pin local builds. The
  toolchain brief records why the repository has none: Homebrew's
  `cargo-clippy` shadows rustup's, so a pin file is misleading on the
  reference host. Rejected.
- **A per-job `@1.101.0` ref.** It pins, but a bump would have to edit many
  lines and could miss one. Rejected in favour of one `env` value.

## Consequences

- A new stable release no longer breaks unrelated PRs.
- Someone must bump it. The bump is a one-line change plus any lint fixes. It
  is a chore commit, or part of a spec that needs the new compiler.
- `fuzz-smoke` keeps floating `nightly`. `cargo fuzz` needs nightly
  sanitizer flags, and pinning a nightly for it is a separate decision. If a
  nightly breaks the fuzz smoke, that is the signal to pin it.
- `.github/workflows/release.yml` keeps `@stable` for now. Its actions are
  fixed by DEC-016 decision 3 and checked by `tests/release_layout.rs`, so
  pinning it is a DEC-016 amendment, left to the release spec that next
  touches it.

## Validation

- `tests/ci_layout.rs` passes on HEAD.
- Its red proofs, each a mutated copy of `ci.yml`, fail. The mutations:
  - an `@stable` use;
  - a `toolchain:` other than the allowed ones;
  - a second `RUST_STABLE`;
  - an `RUST_STABLE` that is not `x.y.z`.

## References

- SPEC-082 (the CI-per-§11 spec that introduces the pin).
- DEC-016 (the release workflow's allowed actions).
- DEC-027 (the API snapshot's pinned nightly).
- `guidance/toolchain-brief.md` (the host toolchain and its trap).
