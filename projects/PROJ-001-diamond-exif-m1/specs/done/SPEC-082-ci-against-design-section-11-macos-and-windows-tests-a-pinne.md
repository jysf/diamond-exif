---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-082
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: L                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-021
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-028]             # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-081]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-021's <capability>". Optional; null is acceptable.
value_link: "STAGE-021's release gates: CI complete per design §11 (M1f), on three platforms and one pinned stable"

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 650000
  sessions:
    - cycle: build
      handoff: HANDOFF-231
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 265594
      estimated_usd: null
      duration_minutes: 55
      recorded_at: 2026-12-25
      notes: "From the final task-notification usage: 265594 subagent tokens, 3275307 ms (54.6 min, rounded up to 55)."
    - cycle: verify
      handoff: HANDOFF-232
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 152682
      estimated_usd: null
      duration_minutes: 7
      recorded_at: 2026-12-25
      notes: "From the final task-notification usage: 152682 subagent tokens, 394041 ms (6.6 min, rounded up to 7)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-25
      notes: "Main-loop ship; counted in STAGE-021's orchestration cost."
  totals:
    tokens_total: 418276
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-25
---

# SPEC-082: CI against design §11: macOS and Windows tests, a pinned stable, a -sys check and an example smoke

## Context

Design §11 asks for a CI matrix of Linux, macOS and Windows on stable and
MSRV, a `-sys` zero check and an example smoke run. Today:
- `cargo test` runs on Linux only;
- macOS runs only the `exif-audit` release build and CLI smoke;
- nothing runs on Windows;
- there is no `-sys` check and no example smoke;
- `stable` floats. On 2026-12-22 the floating stable moved to 1.101.0, and
  its clippy failed PR #128 on untouched code (fixed in `3df1af4a`).

jysf's choices (2026-12-25):
- macOS runs the full suite with ExifTool required. Windows runs it without
  ExifTool, with loud skips, as the MSRV job does. Linux keeps the oracle.
- Stable is pinned and bumped on purpose: DEC-028, proposed.
- The example smoke covers the examples that exist now. The README/examples
  spec adds `axum_upload.rs` and its smoke.
- On Windows, `exif-audit` keeps reporting native `\` paths, escaped per
  format as now. The tests learn the platform's expected text; the output
  does not change.

## Measured at design (2026-12-25, at `fd86f5b8`)

The measurements came from a throwaway draft PR, jysf/diamond-exif#129, now
closed and deleted. It ran on GitHub's runners with stable 1.101.0.

- **macOS (`macos-latest`), with ExifTool 13.55 installed from the pinned
  tarball and `DIAMOND_EXIF_REQUIRE_ORACLE=1` and
  `DIAMOND_EXIF_REQUIRE_CLI_FS=1` set:**
  - `cargo test --all-features --no-fail-fast` passes. 128 result lines:
    2483 passed, 0 failed, 35 ignored, 0 SKIP lines.
  - It takes 1,731 s (29 min).
- **Windows (`windows-latest`):**
  1. **Checkout fails.** 14 tracked paths under `projects/` are longer than
     about 190 characters (the longest is 282), so the full path passes
     MAX_PATH. `git config --system core.longpaths true` before
     `actions/checkout` fixes it.
  2. **Line endings.** The runner's Git converts to CRLF on checkout
     (`git ls-files --eol` shows `i/lf w/crlf`). With that, 204 tests fail:
     records, workflows and source text are read back with `\r\n`. With
     `core.autocrlf false`, the tree is `w/lf` and 15 fail. The repository
     has no `.gitattributes`.
  3. **Clippy, `-D warnings`, fails on 5 warnings**, all Unix-only code seen
     from Windows:
     - `variable does not need to be mutable`, three times:
       `src/bin/exif-audit/args.rs:748`, `src/bin/exif-audit/walk.rs:530`
       and `tests/cli.rs:616`;
     - `unused import: std::io::Read`, `src/bin/exif-audit/read.rs:136`;
     - `constant O_NONBLOCK is never used`.

     The same five show locally with
     `cargo +stable check --all-targets --all-features --target x86_64-pc-windows-msvc`.
  4. **The 15 test failures, with autocrlf off and no ExifTool, by cause:**

     | Where | Cause |
     |---|---|
     | `tests/cli.rs`: `defaults_match_dec_011`, `output_is_deterministic_and_independent_of_cwd`, `report_equals_the_library_render_in_every_format`, `relative_named_paths_resolve_from_the_starting_directory_after_a_walk`, `non_image_is_not_read_whole`, `the_new_structures_print_in_every_format_and_the_exit_codes_are_unchanged`, `missing_path_is_failed_and_others_still_run`, `depth_limit_is_reported`, `sniff_first_reads_exactly_twelve_bytes` | The expected text has `dir/house.jpg`. Windows prints `dir\\house.jpg` in text, the escaped `\`. |
     | `tests/cli.rs`: `hostile_file_names_give_well_formed_json_and_csv` | `tests/support/cli_tree.rs:48` creates a name Windows forbids (os error 123, `InvalidFilename`). |
     | `tests/fuzz_layout.rs`: `cli_args_seeds_are_committed_and_have_the_shapes_they_claim` (`:5422`), `cli_args_harness_holds_on_every_seed_and_degenerate_inputs` (`:5596`) | Windows arguments are UTF-16, so a seed's invalid UTF-8 bytes arrive as U+FFFD. The message `unknown option: --\u{fffd}\u{fffd}` was expected as `--\xff\xfe`. |
     | `src/bin/exif-audit/walk.rs` unit tests: `order_is_sorted_by_name_and_arguments_keep_their_order` (`:562`), `depth_limit_enters_64_levels_and_reports_the_65th` (`:602`), `the_working_directory_is_restored_after_a_full_and_a_partial_walk` (`:923`) | The expected values join with `/`. The restore test compares a `\\?\C:\Users\runneradmin\...` canonical path with an 8.3 `C:\Users\RUNNER~1\...` one. |

     Every other test passes on Windows: 2377 passed in 63 result lines.
  5. **Time:** the Windows test step takes 17 min. Clippy takes 8 s once the
     test build is warm.
- **`-sys` crates:** the crate has no dependencies.
  `cargo tree -e normal,build -p exif-core --locked` prints only
  `exif-core`, so the count is 0. The check guards future additions.
- **Example smoke:** `examples/strip_corpus.rs` run over a temporary
  directory holding a copy of `fuzz/seeds/audit/audit-full-house-jpeg`:
  - exits 0, and prints `files 1  jpegs 1` and
    `all_pii: ok 1  errors {} ...  audit_clean 1 ...`;
  - `--hashes` prints `ec3a488f`;
  - `--emit ec3a488f none | exiftool -s -G1 -FileTypeExtension -GPS:all -Artist -Error -`
    prints `FileTypeExtension: jpg`, `GPSLatitudeRef: Unknown (a)` and
    `Artist: a`. This is the control: the two values ExifTool must stop
    seeing;
  - `--emit ec3a488f all_pii | ...` prints only `FileTypeExtension: jpg`.
    ExifTool read the file (no `Error`, the right type) and sees neither
    value.
- **Toolchain uses in `ci.yml`:**
  - 10 `dtolnay/rust-toolchain@stable`, in `fmt`, `clippy`, `clippy-fuzz`,
    `test`, `oracle-records`, `exif-audit-release`,
    `lint-policy-red-proof`, `lint-fuzz-red-proof`, `lint-policy-no-allow`
    and `forbid-unsafe`. The two `licenses` jobs install none;
  - `@1.90.0` twice (msrv, doc);
  - `@master` with `nightly-2026-07-11` once (api);
  - `@nightly` once (fuzz-smoke).

  `.github/workflows/release.yml:122` uses `@stable`, and
  `tests/release_layout.rs:22` lists that exact string as an allowed action
  (DEC-016 decision 3).

## The rule

1. **`.gitattributes`**: one line, `* -text`, with a comment saying why. Git
   then converts no file on any platform. Every fixture is byte-exact, and
   most tests read committed text and compare it.
2. **A pinned stable (DEC-028).**
   - `ci.yml`'s top-level `env` gets `RUST_STABLE: "1.101.0"`.
   - Every `dtolnay/rust-toolchain@stable` in `ci.yml` becomes
     `dtolnay/rust-toolchain@master` with `toolchain: ${{ env.RUST_STABLE }}`.
     Existing `with:` keys, such as `components`, are kept.
   - `msrv`, `doc`, `api` and `fuzz-smoke` are unchanged.
   - `release.yml` is unchanged (DEC-016).
3. **Test jobs on three platforms.**
   - The Linux `test` job is unchanged, apart from the toolchain.
   - **New `test-macos`**: `macos-latest`. It installs ExifTool from the same
     pinned tarball and checksum (`shasum -a 256 -c` on macOS), asserts
     `exiftool -ver`, sets `DIAMOND_EXIF_REQUIRE_ORACLE=1` and
     `DIAMOND_EXIF_REQUIRE_CLI_FS=1`, and runs
     `cargo test --all-features`.
   - **New `test-windows`**: `windows-latest`, with
     `defaults.run.shell: bash`.
     - Its first step, before `actions/checkout`, is
       `git config --system core.longpaths true`, with a comment naming the
       measured path length.
     - Then `cargo clippy --all-targets --all-features -- -D warnings`, then
       `cargo test --all-features`.
     - No ExifTool, and neither `REQUIRE` variable is set, so the oracle
       tests skip loudly.
   - **The ExifTool install is not copy-pasted a third time.** Either share
     it as a composite action under `.github/actions/install-exiftool/`, or
     keep the two shell copies with a test that they match. Pick one and
     say why.
4. **The Windows fixes.** All behaviour on Linux and macOS stays
   byte-identical. No expected string for Unix changes.
   - **The 5 warnings:** make the Unix-only items Unix-only, with `cfg`.
     No `#[allow]`.
   - **Path expectations in `tests/cli.rs`:** one helper builds the expected
     walked path from components, joined with `std::path::MAIN_SEPARATOR`
     and escaped as each format escapes `\`. On Unix it returns exactly
     today's strings. Paths the test passes as arguments stay as typed.
   - **Hostile file names:** the names Windows forbids
     (`< > : " / \ | ? *`, control characters, trailing dots or spaces, and
     reserved device names) are created only on Unix. On Windows the test
     still runs with every name Windows allows, and still checks well-formed
     JSON and CSV.
   - **CLI-argument seeds:** on Windows an argument cannot hold invalid UTF-8.
     Each seed's expected outcome on Windows is the outcome for its lossy
     UTF-16 conversion, computed by the same rule the runtime uses. Never
     skip the seed. The Unix expectations are unchanged.
   - **`walk.rs` unit tests:**
     - build expected paths with `Path::join`;
     - compare directories by canonicalizing both sides, or by comparing
       file identity, so that `\\?\` and 8.3 names compare equal;
     - assert the same facts as today.
5. **The `-sys` check: `scripts/no-sys-crates.sh`**, bash plus
   `set -euo pipefail`, like the existing gates.
   - It runs `cargo tree -e normal,build -p exif-core --locked --prefix none`
     and fails if any crate name ends in `-sys`, naming each one.
   - `--red-proof` runs the same matcher on two canned inputs:
     - a clean tree, which must pass;
     - a tree with `libz-sys v1.1.0`, which must fail, naming it.
   - `app.just` gets recipes `sys-check` and `sys-check-red-proof`.
   - A CI job `sys-crates` (ubuntu, pinned stable) runs both.
6. **The example smoke: `scripts/example-smoke.sh`**, bash plus
   `set -euo pipefail`. A CI job `example-smoke` runs it on ubuntu, with the
   pinned ExifTool installed as in point 3. An `app.just` recipe
   `example-smoke` runs it too.
   - It copies `fuzz/seeds/audit/audit-full-house-jpeg` into a temporary
     directory.
   - It runs `cargo run --release --locked --example strip_corpus -- <dir>`,
     requires exit 0, and requires the lines `files 1  jpegs 1` and
     `all_pii: ok 1` (prefix match on the counts named here).
   - It takes the hash from `--hashes`. It does not hard-code it.
   - **Control:** `--emit <hash> none` piped to
     `exiftool -s3 -FileTypeExtension -GPSLatitudeRef -Artist -Error -`
     prints exactly `jpg`, `Unknown (a)`, `a`, in that order, with no
     `Error`.
   - **Check:** `--emit <hash> all_pii` piped the same way prints exactly
     `jpg`. That proves ExifTool read the file and that both values are
     gone.
   - Every ExifTool call has a time limit (`timeout 30` on Linux).
   - It also runs `cargo build --release --locked --examples`, so every
     example builds.
7. **The guard: `tests/ci_layout.rs`**, std only, reading `ci.yml` and
   `.gitattributes` as text. It asserts:
   - every `dtolnay/rust-toolchain` use is one of DEC-028's four forms, and
     each `@master` is followed in its `with:` block by `toolchain:` with an
     allowed value;
   - `RUST_STABLE` is set exactly once, to a full `x.y.z` version;
   - jobs `test`, `test-macos` and `test-windows` exist on `ubuntu-latest`,
     `macos-latest` and `windows-latest`. `test` and `test-macos` set both
     `REQUIRE` variables to `"1"`; `test-windows` sets neither;
   - in `test-windows`, `core.longpaths true` comes before the first
     `actions/checkout`;
   - jobs `sys-crates` and `example-smoke` exist and run their scripts;
   - `.gitattributes` has the line `* -text`.

   **Red proofs**, in the same file, in `tests/release_layout.rs`'s style:
   each is a mutated copy of the text that must fail the check, naming it.
   1. One `@master`/`RUST_STABLE` use turned back into `@stable`.
   2. `toolchain: ${{ env.RUST_STABLE }}` changed to `toolchain: stable`.
   3. A second `RUST_STABLE:` line.
   4. `RUST_STABLE: "1.101"`.
   5. `test-windows`'s longpaths step moved after the checkout.
   6. `test-macos` with `DIAMOND_EXIF_REQUIRE_ORACLE` removed.
   7. `test-windows` with `DIAMOND_EXIF_REQUIRE_ORACLE: "1"` added.
   8. `.gitattributes` without `* -text`.
   9. The `sys-crates` job removed.
8. **Docs.**
   - `guidance/toolchain-brief.md`: one bullet on `RUST_STABLE`, how to bump
     it (DEC-028), the Windows target for local checks
     (`rustup target add x86_64-pc-windows-msvc --toolchain stable`), and
     the long-path and line-ending facts.
   - `CHANGELOG.md`, Unreleased, under `### CI`: the three-platform tests,
     the pin, the `-sys` check and the example smoke.

## Decided at design (2026-12-25)

- **macOS runs the full suite with ExifTool required; Windows without**
  (jysf). The Windows Perl wrapper needed to launch ExifTool is not built.
- **Stable is pinned at 1.101.0, bumped on purpose** (jysf; DEC-028,
  proposed).
- **The example smoke covers `strip_corpus`, the example whose output can be
  checked with ExifTool.** `cargo build --examples` covers the rest.
  `axum_upload.rs` comes with the README/examples spec (jysf).
- **Windows paths stay native** (jysf). This is today's behaviour, so only
  the tests change.
- **`* -text` rather than `text=auto eol=lf`.** No file in this repository
  wants conversion, and most of its fixtures are binary or byte-exact text.
- **Long paths are handled in CI, not by renaming.** The long names are
  process records, not crate sources, and renaming them would break links.
- **A draft PR is opened at design**, so each build push runs the Windows and
  macOS jobs. The builder cannot run Windows locally.

## Goal

`cargo test` runs and passes on Linux, macOS (with the oracle) and Windows
(without), all on one pinned stable. CI also fails on any `-sys`
dependency, and on a broken example or an example whose output still holds
what it should have stripped. Each new check is shown red.

## Non-Goals

- An ExifTool launcher for Windows.
- Pinning `fuzz-smoke`'s nightly, or `release.yml`'s stable (DEC-016; see
  DEC-028's Consequences).
- `axum_upload.rs` and README/USAGE (the next STAGE-021 spec).
- Changing any CLI output or behaviour.
- The `exif-audit-release` matrix on Windows.
- Shortening the long process-record file names.

## Inputs

- `.github/workflows/ci.yml` and `tests/release_layout.rs` (the red-proof
  style).
- `tests/cli.rs`, `tests/support/cli_tree.rs`,
  `tests/fuzz_layout.rs:5400–5600`, and `src/bin/exif-audit/{walk,read,args}.rs`.
- `examples/strip_corpus.rs` and `fuzz/seeds/audit/audit-full-house-jpeg`.
- DEC-028 and DEC-016.

## Outputs

- `.gitattributes`.
- `ci.yml`: `RUST_STABLE`, and the jobs `test-macos`, `test-windows`,
  `sys-crates` and `example-smoke`.
- `scripts/no-sys-crates.sh` and `scripts/example-smoke.sh`, and four
  `app.just` recipes.
- `tests/ci_layout.rs`.
- The Windows fixes in `src/bin/exif-audit/` and `tests/`.
- The toolchain brief and the CHANGELOG.

## Acceptance Criteria

- [x] **AC1, three platforms green.** On the PR's last CI run:
  - `test`, `test-macos` and `test-windows` pass, as does `test-windows`'s
    clippy;
  - every other job passes.

  Report each job's result and its duration.
- [x] **AC2, Unix unchanged.**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` on macOS
    locally: 0 failed, 0 SKIP lines, and the passed count is 2483 plus the
    new tests (report it).
  - `git diff` shows no Unix expected string changed in `tests/cli.rs`,
    `tests/fuzz_layout.rs` or the walk tests. Show the helper returning the
    old strings.
- [x] **AC3, the guard and its red proofs.** `cargo test --test ci_layout`
  passes. Each of its 9 red proofs fails, naming its check. Report the nine.
- [x] **AC4, the scripts.**
  - `just sys-check` and `just sys-check-red-proof` pass, and the canned
    `-sys` tree fails, naming `libz-sys`.
  - `just example-smoke` passes locally, showing the control's three values
    and the check's one.
  - With the control or the check broken on purpose (the `all_pii` emit
    replaced by `none`, once), the smoke fails.
- [x] **AC5, gates.**
  - `just lint`;
  - `cargo +stable clippy --all-targets --all-features -- -D warnings`;
  - the same for `--target x86_64-pc-windows-msvc`;
  - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`;
  - `just validate`;
  - `just api-check`, since no public item may change.

## Failing Tests

Commit these first, red:
- `tests/ci_layout.rs`, with its red proofs. Its main checks fail on today's
  `ci.yml`.
- `.gitattributes` is absent.

Then build until green, using the PR's CI as the Windows check.

## Notes for the Implementer

- **macOS is the oracle's second platform.** The test job takes about
  29 minutes there, so start it early.
- **For Windows, check locally first** with
  `cargo +stable clippy --all-targets --all-features --target x86_64-pc-windows-msvc`.
  The target is installed for stable on the reference host. Then push, and
  read the PR's `test-windows` run once it finishes. Do not poll in a loop.
- **The existing `tests/fuzz_layout.rs` and `tests/release_layout.rs`
  assertions read `ci.yml` text.** Run them after editing the workflow.
- **Commit and push only on `spec/ci-design-s11`.**

## Changed at build / verify

- **Build (HANDOFF-231, Sonnet):** done in one pass plus one Windows CI
  round (`b50a38ae`: the TIFF too-large label in
  `non_image_is_not_read_whole` also needed the platform separator).
  - The ExifTool install is one composite action,
    `.github/actions/install-exiftool`, used by `test`, `oracle-records`,
    `test-macos` and `example-smoke`.
  - `test-windows` runs `--no-fail-fast`. A fourth recipe, `ci-layout`, was
    added.
  - The CLI-argument seed fix is in `fuzz/shared/cli_invariants.rs` (lossy
    text on non-Unix), shared with the fuzz target; `lint-fuzz` passes.
  - Run 51755233945 on `fb3f5433`: all 33 jobs green. `test` 1386 s,
    `test-macos` 1614 s (2498 passed, 0 SKIP), `test-windows` 1066 s
    (2407 passed). Local macOS full suite on `fb3f5433`: 2498 passed,
    0 failed, 0 SKIP.
- **Verify (HANDOFF-232, Opus): approved at `8fa0bca8`** (code identical to
  `fb3f5433`). It probed every red proof against all six checks (each
  mutant trips only its own) and broke the smoke two ways. Follow-ups, not
  blocking:
  - the smoke's check passes on a truncated stripped file: ExifTool reports
    `jpg`, no Error, exit 0 on the first 64 bytes. "Proves ExifTool read the
    file" in rule 6 is too strong;
  - the red proofs call only their own check, so "only its own check fails"
    is true today but not enforced;
  - the design put a "does not need to be mutable" warning at
    `walk.rs:530`; that line held an unused import. All five warnings are
    fixed.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Probe what the oracle reports on a truncated output before claiming a check proves a full read. The two-value control showed ExifTool saw the metadata, not that it read the whole file.

2. **Does any template, constraint, or decision need updating?**
   — Yes: `oracle-absence-must-prove-the-read-succeeded` goes to N=2 (a type and no Error do not prove the whole file was read). DEC-028 was accepted as designed.

3. **Is there a follow-up spec I should write now before I forget?**
   — Not now. The smoke's truncation gap and fuzz-smoke's nightly go to the STAGE-021 close follow-ups; `axum_upload.rs` is the next spec.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — verify
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)*

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — Before, `cargo test` ran on Linux only, on a floating stable; now it runs and passes on Linux, macOS (2498 passed with ExifTool required) and Windows (2407 passed), on stable pinned at 1.101.0, with a `-sys` check and an ExifTool-checked example smoke.
