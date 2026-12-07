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
  id: SPEC-048
  type: release                    # epic | story | task | bug | chore | release
  cycle: ship                      # frame | design | build | verify | ship
  blocked: false
  priority: high                   # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved
  verify_rounds: [approved]

project:
  id: PROJ-001
  stage: STAGE-017
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-sonnet-5-5      # HANDOFF-129; (any agent — see docs/porting.md)
  created_at: 2026-12-06

references:
  decisions: [DEC-024, DEC-016, DEC-011, DEC-020]
  constraints: [no-new-top-level-deps-without-decision, oracle-must-be-shown-red]
  related_specs: [SPEC-042, SPEC-043, SPEC-044, SPEC-045, SPEC-046, SPEC-047]

value_link: "Puts STAGE-016's fixes in the published crate and binaries (STAGE-017)."

# Metered cycles (build/verify) require a real tokens_total on a shipped
# release — same rule as any spec. See AGENTS.md §4 and docs/cost-tracking.md.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 350000            # SPEC-042 (M, first publish, new DEC) took 728,220; this one has no DEC, no workflow change and a measured bump
  sessions:
    - cycle: build
      handoff: HANDOFF-129
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 164870
      estimated_usd: null
      duration_minutes: 12
      recorded_at: 2026-12-07
      notes: "Phase 1 only: nothing published, tagged or logged in. tokens_total is left null because the delegated run cannot see its own spend; the orchestrator records the harness figure. Red d362c09, green 4241f23. tokens_total 164,870 recorded by the orchestrator from the harness task-notification <usage> subagent_tokens (64 tool uses); duration_minutes 12 is duration_ms 734,013 / 60,000, rounded."
    - cycle: verify
      handoff: HANDOFF-130
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 130023
      estimated_usd: null
      duration_minutes: 9
      recorded_at: 2026-12-07
      notes: "APPROVED at 6247e2e. tokens_total left null: the delegated verifier cannot see its own spend; the orchestrator records the harness figure. tokens_total 130,023 and duration_minutes 9 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 41 tool uses, duration_ms 530,612), replacing the verifier's estimate of 40 minutes."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-07
      notes: "Main-loop, not separately metered (design and ship are counted in STAGE-017's orchestration cost at its close)."
  totals:
    tokens_total: 294893
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-07
---

# SPEC-048: exif-core 0.2.0-alpha.2: release the STAGE-016 fixes

## Context

`exif-core 0.2.0-alpha.1` and the `exif-audit v0.2.0-alpha.1` binaries (SPEC-042, 2026-12-03) still carry the defects of the external review STAGE-016 fixed on `main` (SPEC-043 to SPEC-047, all shipped by 2026-12-04). This spec cuts `0.2.0-alpha.2` from `main` by DEC-024's process, unchanged. jysf chose the version on 2026-12-06: the public API has not changed, but M1 (the 24 h fuzz gate first) is not done, so the alpha line continues; `0.2.0` or later waits for the M1 close.

## Release Scope

- **Version / tag:** `0.2.0-alpha.2`, annotated tag `v0.2.0-alpha.2` on the merge commit of this spec's PR on `main`. crates.io has only `0.2.0-alpha.1` (checked 2026-12-06).
- **What's included:** everything on `main` since `v0.2.0-alpha.1` (109 commits to `a2dc147`). User-visible: SPEC-044 (linear strip bookkeeping; the `output_offset` contract), SPEC-045 (verify compares borrowed bytes; peak about 2x the input), SPEC-046 (preview equals strip for PNG and WebP carriers), SPEC-047 (the directory walk cannot be redirected by a symlink swap; a new failure detail), SPEC-043 (the crate introduction says PNG and WebP are audited). SPEC-043's fuzz lock is not user-visible.
- **Delivery shapes:** **library** (crates.io `exif-core`, published by jysf from their machine) and **binary** (`exif-audit` GitHub pre-release from the same tag through the unchanged `release.yml`), as DEC-024 item 2.

### Decisions

No new DEC. DEC-024 items 2 to 7 apply unchanged, read with `0.2.0-alpha.2`: one tag for both channels; jysf publishes locally in item 3's order; `publish = ["crates-io"]` stays; nothing stable is promised; the rollback commands name the new version. The version itself is jysf's choice above.

### Measured at design (2026-12-06, a scratch clone of `a2dc147`, Rust 1.90.0)

- **The bump surface.** `version = "0.2.0-alpha.1"` appears in `Cargo.toml`, `Cargo.lock`, `fuzz/Cargo.lock`, `tests/release_layout.rs` (`VERSION`, and a fixed README needle at line 591), five places in `README.md` (lines 7, 8, 31, 36, 59) and the `[0.2.0-alpha.1]` changelog section, which stays. `src/` names no version (`exif-audit --version` reads `CARGO_PKG_VERSION`).
- **The guards go red on the bump.** `cargo update -p exif-core --offline`, and the same with `--manifest-path fuzz/Cargo.toml`, each change one line. With `Cargo.toml` and both locks bumped, 4 of 37 `release_layout` tests fail; with `VERSION` bumped too, 3 fail, all on the missing `[0.2.0-alpha.2]` changelog heading.
- **A gap:** `changelog_and_readme_carry_the_release` still passed with all five README sites at `0.2.0-alpha.1`, because its needle is the literal `=0.2.0-alpha.1`. AC3 closes it.
- **Packaging.** `cargo package --allow-dirty --no-verify` in the bumped clone produced `exif-core-0.2.0-alpha.2.crate`.
- **The smoke shows the fix through the package.** The consumer in pre-flight item 5, run on `gps-carrier-list-info` without its first (policy) byte: against `exif-core = "=0.2.0-alpha.1"` from crates.io it prints `kept_unread=1 reliable=true list_in_input=true list_after_strip=false` and fails its assertion; against the unpacked alpha.2 package it prints `kept_unread=0 ...` and passes.

## Release Notes

**Headline:** the fixes from an external review of `0.2.0-alpha.1`: the policy preview matches the strip, the CLI's directory walk stays inside the tree, and strip scales linearly with half the memory.

- **`exif-audit`:** a directory or file swapped for a symlink during a scan can no longer make it read outside the tree it was given; such an entry is reported `failed` (the new detail `changed during the scan`, or `symlink not followed` / `not a regular file` as before), and the run exits 3.
- **Preview:** for PNG and WebP, the preview now says `removed` for carriers, raw profiles and an emptied trailer that the strip removes (before, it said `kept_unread`, sometimes with `reliable: true`).
- **Strip:** bookkeeping is linear in the number of records; PNG and WebP verification no longer copies image data (peak about 2x the input, from about 4x).
- **`EditPlan::output_offset`** returns `None` for every plan `validate` rejects, as documented.

**Breaking / action required:** none in the API. It is still an alpha: pin `exif-core = "=0.2.0-alpha.2"`. `exif-audit` output on an unchanged tree is the same, except the cases the `[Unreleased]` SPEC-047 entry lists (a directory without search permission is one `failed` entry; the starting directory's limits in DEC-011 item 4).

## Release cut is two-phase

- **Phase 1 — reversible prep (this spec's PR):** the version bump, the changelog section, the README, the README guard, the stage and timeline bookkeeping.
- **Phase 2 — irreversible cut (jysf):** after the PR merges, DEC-024 item 3's order: `cargo publish --locked --dry-run` from a clean clone of `main`; the annotated tag; `release.yml` green; `cargo publish --locked`. The spec ships **prep-complete, cut-deferred**.

## Release Pre-Flight

*At ship (2026-12-07): `[~]` = the `[now]` part verified in build and independently in verify (manifest and both locks at `0.2.0-alpha.2`; a clean clone packs 54 files, 293.6 KiB compressed, and `cargo publish --locked --dry-run` passes; the smoke passes on the unpacked package and fails on `=0.2.0-alpha.1` from crates.io); the `[cut]` part is jysf's.* *At the cut (2026-12-07): every `[cut]` part checked; see the Cut Record.*

Timing: `[now]` verified in Phase 1 (build or verify) with evidence; `[cut]` only after the tag or the publish, by jysf.

- [x] **1. Version / tag integrity & build provenance** `[now]` for the manifest, `[cut]` for the tag. `Cargo.toml`, `Cargo.lock`, `fuzz/Cargo.lock`, `tests/release_layout.rs` and the changelog heading say `0.2.0-alpha.2`. At the cut: one annotated tag `v0.2.0-alpha.2` on the release commit (`git ls-remote --tags origin`); `release.yml`'s check job passes; the binary prints `exif-audit 0.2.0-alpha.2 (<sha>)`; crates.io shows `0.2.0-alpha.2`.
- [x] **2. Artifact trust on a clean host** `[cut]`, binary only: `gh release download v0.2.0-alpha.2 ...` then `shasum -a 256 -c` (the README's Install steps). The crate: `N/A`, compiled by the consumer.
- [x] **3. Distribution-channel trust** `[now]` and `[cut]`. `[now]`: from a clean clone of the pushed branch, `cargo package --list` shows only `src/`, `Cargo.toml`, `README.md`, the two licences and cargo's generated files; `cargo publish --locked --dry-run` passes. `[cut]`: a fresh crate with `exif-core = "=0.2.0-alpha.2"` resolves it from crates.io and builds; docs.rs builds the version.
- [x] **4. Data isolation** `N/A`: the library does no I/O; the CLI reads only the paths named (DEC-011).
- [x] **5. Runtime smoke on a clean host** `[now]` and `[cut]`. A scratch consumer outside the repo, with `gps-carrier-list-info.webp` = `fuzz/seeds/rewrite_webp/gps-carrier-list-info` without its first byte (`tail -c +2`) copied beside it, runs:
  ```rust
  use exif_core::audit::{audit, preview, Disposition};
  use exif_core::{strip, StripPolicy};
  fn main() {
      let data = include_bytes!("../gps-carrier-list-info.webp");
      let p = preview(&audit(data), StripPolicy::Gps);
      let kept_unread = p.dispositions().iter().filter(|d| matches!(d, Disposition::KeptUnread)).count();
      let out = strip(data, StripPolicy::Gps).expect("strip");
      let list_left = out.bytes().windows(4).any(|w| w == b"LIST");
      println!("kept_unread={kept_unread} reliable={} list_after_strip={list_left}", p.reliable());
      assert_eq!(kept_unread, 0, "preview says a block is kept that strip removes");
      assert!(!list_left);
  }
  ```
  `[now]`: against the **unpacked package** (`target/package/exif-core-0.2.0-alpha.2`, a `path` dependency), and shown red against `exif-core = "=0.2.0-alpha.1"` from crates.io. `[cut]`: the same crate with `exif-core = "=0.2.0-alpha.2"` from crates.io. The binaries: `release.yml`'s smoke runs, and `tests/cli.rs`'s racer test runs in CI on the release commit.
- [x] **6. Rollback / uninstall** `[cut]`. Binary: `gh release delete v0.2.0-alpha.2 --cleanup-tag --yes`. Crate: `cargo yank --version 0.2.0-alpha.2 exif-core` (no rehearsal possible; DEC-024 item 7). Consumers pinned to `=0.2.0-alpha.1` are unaffected either way.

## Acceptance Criteria

- [x] **AC1. Manifests and locks.** `Cargo.toml` says `version = "0.2.0-alpha.2"`; nothing else in it changes. `Cargo.lock` and `fuzz/Cargo.lock` each change exactly one line, the `exif-core` version, made by `cargo update -p exif-core` (with `--manifest-path fuzz/Cargo.toml` for the second). `cargo check --locked --manifest-path fuzz/Cargo.toml --all-targets` passes.
- [x] **AC2. The test constant.** `tests/release_layout.rs` says `VERSION = "0.2.0-alpha.2"`; every existing test and red-proof passes unchanged in substance.
- [x] **AC3. A README guard derived from `VERSION`.** `changelog_and_readme_carry_the_release` drops the literal `"=0.2.0-alpha.1"` needle and calls a new `readme_problems(readme: &str) -> Vec<String>` that reports:
  - (a) no `exif-core = "={VERSION}"`;
  - (b) no `VERSION={VERSION}` (the Install script);
  - (c) any pre-release version string other than `VERSION`: a run of `digits.digits.digits-letters.digits` (scanned by hand, no new dependency). `0.2.0-alpha.N` has no digit after the dot and is not one.

  **Its classes are the five README sites** (status table crate pin, line 7; status table binary tag, line 8; Install prose version, line 31; Install `VERSION=`, line 36; What-to-expect pin, line 59). One red-proof per site, on the real README with that one site set back to `0.2.0-alpha.1`, each failing with a message naming the stale string; plus one with the Install `VERSION=` line deleted (b). That is the whole guard set: it does not try to catch a stable `0.2.0` or other spellings (accepted residuals, named in the test's doc comment).
- [x] **AC4. Changelog.** `## [Unreleased]` becomes empty and sits above a new `## [0.2.0-alpha.2] - YYYY-MM-DD` (the PR's date) holding every current `[Unreleased]` entry, unchanged unless a claim is wrong, plus:
  - a first paragraph: the fixes from an external review of `0.2.0-alpha.1`; no public API change; pin it exactly (`exif-core = "=0.2.0-alpha.2"`), as any `0.2.0-alpha.N` may change the API (DEC-024); the `exif-audit` binaries for the same version are on the GitHub release;
  - under `### Fixed`, an entry for SPEC-043: the crate-level documentation said the audit did not read PNG or WebP; it now says, per container, what is read, audited and stripped (review finding #7).

  **Every claim checked against the code** (SPEC-042's lesson): each entry names a spec, and every number, function, failure text and exit code in it is checked against that spec's shipped record and the source on `main`; the handback lists each entry with what it was checked against. `release.yml`'s own extraction (copy line 236 with `sed -n 236p`, `VERSION=0.2.0-alpha.2`) yields the section.
- [x] **AC5. README.** The five sites say `0.2.0-alpha.2` (crate pin, binary tag, Install version, `VERSION=`, What-to-expect pin); nothing else changes.
- [x] **AC6. Packaging (pre-flight 3 `[now]`).** From a clean clone of the pushed branch: `cargo package --list` as in pre-flight 3, and `cargo publish --locked --dry-run` passes. Record the file count and compressed size.
- [x] **AC7. Consumer smoke (pre-flight 5 `[now]`).** Green against the unpacked package on 1.90.0, and red against `=0.2.0-alpha.1` from crates.io; record both outputs.
- [x] **AC8. Gates.** `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`, `just doc`, `cargo fmt --check`, clippy on the latest stable (1.100.1), `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips), `just validate`, `just cost-audit`. `git diff --quiet origin/main -- .github/ src/ decisions/` holds (no workflow, source or decision change).

## Failing Tests

Written first, red before the change (measured at design):
- `tests/release_layout.rs` with only `VERSION` bumped: `cargo_version_and_registry_are_as_released`, `fuzz_lock_names_the_released_version`, `red_proof_cargo_version_change_is_rejected`, `red_proof_version_lock_mismatch_is_rejected` (manifest and locks still alpha.1), and `changelog_and_readme_carry_the_release`, `red_proof_changelog_section_must_exist_and_be_non_empty`, `red_proof_unreleased_heading_is_matched_by_line_not_prose` (no `[0.2.0-alpha.2]` section).
- `readme_problems`: the five per-site red-proofs and the deleted-`VERSION=` one, and `changelog_and_readme_carry_the_release` red on the current README (five stale sites) before AC5.
- The consumer smoke, red against `=0.2.0-alpha.1`.

## Non-Goals

The tag and the publish (jysf, Phase 2); any change to `src/`, `.github/`, DEC-024 or any DEC; a stable version; STAGE-014; telling monorail-000 (jysf's call at the cut; its exact pin of `=0.2.0-alpha.1` keeps working).

## Notes for the Implementer

- **Phase 1 only.** Never run `cargo publish` without `--dry-run`, never push a tag, never log in to crates.io, never handle a token.
- `fuzz/Cargo.lock` changes by exactly the one `exif-core` line here, through `cargo update`; after that, leave it alone (do not restore it after `lint-fuzz`; a clean run leaves it clean).
- Run `cargo package` and the dry run from a clean clone of the pushed branch, in a scratch directory, with its own `CARGO_TARGET_DIR`.
- `RUSTUP_TOOLCHAIN=1.90.0` with `~/.cargo/bin` first in PATH; clippy also on stable 1.100.1.
- Never pass `-m` to ExifTool; never commit `decisions/INDEX.md`; never `git stash` bare.
- At the cut (jysf): DEC-024 item 3's order, then pre-flight 1, 2, 3, 5 and 6 `[cut]`, then the Cut Record. If the PR merges on a later day than its changelog date, the date changes first.

## Cut Record

**Cut 2026-12-07 by jysf, in DEC-024 item 3's order; checks recorded by claude-opus-5-5.**
- **Changelog date:** PR #91 merged on 2026-12-07 (`6f93d72`), so PR #92 moved the `[0.2.0-alpha.2]` heading from 2026-12-06 to 2026-12-07 before the tag (`d69a5d7`).
- **Tag:** the annotated tag `v0.2.0-alpha.2` (tag object `27c991d`) points at `d69a5d7`, the merge of PR #92 and `main`'s tip. It is the only `v0.2.0-alpha.2` tag on origin.
- **Binaries:** `release.yml` run 47784841224 succeeded: the tag check, three builds with smoke, and the checksums and release jobs (finished 2026-12-07T08:56Z).
- **GitHub pre-release:** https://github.com/jysf/diamond-exif/releases/tag/v0.2.0-alpha.2 is marked pre-release, with three archives and `SHA256SUMS`.
  - A `gh release download` passes `shasum -a 256 -c` for all three.
  - The `aarch64-apple-darwin` binary prints `exif-audit 0.2.0-alpha.2 (d69a5d7)`.
- **crates.io:** `exif-core 0.2.0-alpha.2` was published at 2026-12-07T08:58:53Z, after the release run, with checksum `fd1dc8d0…` and the repository link. Not yanked; `0.2.0-alpha.1` is unchanged.
- **Consumer smoke:** a fresh crate with `exif-core = "=0.2.0-alpha.2"` (rustc 1.90.0, no path dependency) resolves it from the crates.io index and prints `kept_unread=0 reliable=true list_after_strip=false` on `gps-carrier-list-info`; the same crate on `=0.2.0-alpha.1` printed `kept_unread=1` and failed at design, build and verify.
- **docs.rs:** built (`doc_status: true`); https://docs.rs/exif-core/0.2.0-alpha.2/exif_core/ answers 200.
- **Rollback:** recorded, not exercised: `gh release delete v0.2.0-alpha.2 --cleanup-tag --yes` (flags checked against gh 2.106.0) and `cargo yank --version 0.2.0-alpha.2 exif-core` (checked against cargo 1.90.0 `--help`).

**User outcome:** before, the published `exif-audit` could be made to read files outside the tree it was given by a directory swapped for a symlink mid-scan, and the published crate's preview told a user a PNG or WebP carrier was kept when strip removed it. Now `exif-core = "=0.2.0-alpha.2"` and the `v0.2.0-alpha.2` binaries carry every STAGE-016 fix; consumers pinned to `=0.2.0-alpha.1`, monorail-000 among them, are unaffected until they move.

---

## Reflection

1. **What would I do differently next release?**
   — Nothing large. Measuring the bump in a scratch clone at design (which tests go red, what the smoke prints on each version) made the build a transcription, and the verify approved in one round. The one gap found was in the previous release's guard: a README needle written as a literal version could not see a stale README. Any guard over a released artefact should derive its expectation from the version constant.

2. **Does any template, constraint, or decision need updating?**
   — No DEC changes. The release-spec template could say: a release guard derives every expected version string from one constant, never a literal. One occurrence; not recorded as a signal. The verifier's optional note (no proof catches README rule (a) alone, since rule (c) also catches both pins) is left as is: AC3 accepted it.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. At the cut: change the changelog date if the merge is not on 2026-12-06 (it already is not: PR #91 opened 2026-12-07), then DEC-024 item 3's order, pre-flight 1, 2, 3, 5 and 6 `[cut]`, the Cut Record, and the STAGE-017 close. STAGE-014 is next.

4. **Where was the worst defect caught?**
   — design
