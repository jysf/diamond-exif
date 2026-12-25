---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-083
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, approved]  # every verify outcome, oldest first, appended by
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
  decisions: []                    # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-082]          # [SPEC-NNN]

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
value_link: "STAGE-021's README deliverable: the parity claim with runnable evidence, and a server example CI runs and ExifTool checks"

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
  tokens_estimate: 450000
  sessions:
    - cycle: build
      handoff: HANDOFF-233
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 213284
      estimated_usd: null
      duration_minutes: 40
      recorded_at: 2026-12-25
      notes: "From the final task-notification usage: 213284 subagent tokens, 2380042 ms (39.7 min, rounded up to 40)."
    - cycle: verify
      handoff: HANDOFF-234
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 204215
      estimated_usd: null
      duration_minutes: 10
      recorded_at: 2026-12-25
      notes: "From the final task-notification usage: 204215 subagent tokens, 569126 ms (9.5 min, rounded up to 10)."
    - cycle: verify
      handoff: HANDOFF-235
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 100133
      estimated_usd: null
      duration_minutes: 5
      recorded_at: 2026-12-25
      notes: "From the final task-notification usage: 100133 subagent tokens, 275935 ms (4.6 min, rounded up to 5)."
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
    tokens_total: 517632
    estimated_usd: 0.00
    session_count: 4
shipped_at: 2026-12-25
---

# SPEC-083: README parity claim and evidence, an axum upload example, and the README's CLI help checked

## Context

STAGE-021's README item: "the parity claim and its evidence (the oracle tests
that back it), a server-side example (dependency choice at design), USAGE
checked against the CLI". Design §11 and §12 (M1f) name
`examples/axum_upload.rs` and its smoke "with ExifTool verification of the
output". Design §15 shows it run as `-- fixture.jpg out.jpg`.

Today:
- the README states what the oracle checks inside one long "Verification"
  bullet. It has no parity section, cites no test file a reader can run, and
  does not say the corpus is synthetic;
- `examples/` holds `fuzz_seeds.rs`, `oracle_record.rs` and `strip_corpus.rs`.
  None is a server example;
- the README's "Using exif-audit" section carries the CLI's `--help` text
  word for word, but no test compares the two;
- `scripts/example-smoke.sh` (SPEC-082) passes when the stripped output is
  truncated. SPEC-082's verifier measured it: ExifTool prints `jpg` with no
  Error on the first 64 bytes. The lesson
  `oracle-absence-must-prove-the-read-succeeded` is at N=2.

jysf's choices (2026-12-25):
- the example is `examples/axum_upload.rs`, with axum and tokio as
  dev-dependencies only;
- the evidence says the corpus is synthetic and makes no real-camera claim.

## Measured at design (2026-12-25, at `1d28d177`)

- **exif-core has no dependencies of any kind.** `Cargo.lock` holds one
  package. `[dev-dependencies]` does not exist.
- **axum and tokio, in a scratch copy of the repository** with
  `axum = { version = "0.8", default-features = false, features = ["http1", "tokio"] }`
  and `tokio = { version = "1", default-features = false, features = ["rt", "net", "macros"] }`:
  - `Cargo.lock` grows from 1 to 42 packages: axum 0.8.9, tokio 1.55.0,
    hyper 1.13.1, tower 0.5.3 and their dependencies;
  - a stub `axum_upload.rs` with a `/strip` route calling
    `exif_core::sanitize(&body, StripPolicy::AllPii)` builds on
    `cargo +1.90.0` (the MSRV);
  - `cargo deny check licenses` (0.19.9) prints `licenses ok` with today's
    `deny.toml`;
  - `cargo tree -e normal,build -p exif-core` still prints only
    `exif-core`. **But `windows-sys 0.61.2` is in the lock**, a dev-only
    dependency of tokio's on Windows. It is pure Rust bindings, not a C
    build. SPEC-082's `scripts/no-sys-crates.sh` reads only normal and build
    edges, so it still passes. Design §11's literal
    `cargo tree -p exif-core | grep -- -sys` includes dev edges and would
    not pass.
- **`docs/USAGE.md` is the project template's own guide** ("How to use this
  template", the spec workflow). It is not CLI usage, and this spec does not
  touch it. The CLI's usage lives in the README's "Using exif-audit".
- **The README's help block equals `exif-audit --help` today** (read by eye,
  at `1d28d177`). It is the fenced `text` block after
  `./target/release/exif-audit photos/`.
- **Existing README guards:** `tests/release_layout.rs`
  (`changelog_and_readme_carry_the_release`, `readme_problems`) and
  `tests/fuzz_layout.rs` (the "thirteen fuzz targets" bullet). The new
  checks must not break them.
- **The SPEC-082 smoke's seed** `fuzz/seeds/audit/audit-full-house-jpeg`:
  337 bytes, ending `FF D9`, with no SOF, so ExifTool reports no
  `ImageSize`. ExifTool on it prints `jpg`, `Unknown (a)`, `a` and a Warning
  `Bad length ICC_Profile (length 1886547814)`.
  - Its `all_pii` output is also 337 bytes (in-place deletion). The run's
    line reads `all_pii: ok 1  errors {}  bytes_removed 0 ...`.
  - **ExifTool cannot witness completeness here.** The output cut to 64
    bytes gives `jpg` and `JPEG format error` as a Warning, with no Error.
    The output without its last 2 bytes gives exactly the full output's
    reading. A completeness witness has to come from our side: the length.
- **Oracle test files**, by ExifTool references: `heic_oracle.rs`,
  `jpeg_oracle.rs`, `webp_oracle.rs`, `png_oracle.rs`,
  `inventory_oracle.rs`, `mutation_oracle.rs`, `audit_png_webp_oracle.rs`,
  `metadata_oracle.rs`, `audit_heic_oracle.rs`, `strip_oracle.rs`,
  `strip_tiff_oracle.rs`, `strip_png_webp_oracle.rs`,
  `png_mutation_oracle.rs`, `webp_mutation_oracle.rs`, `exif_block_oracle.rs`,
  `audit_oracle.rs`, `c2pa_oracle.rs`, and the live sweeps
  `strip_png_live.rs`, `strip_png_sweep_live.rs`, `strip_webp_live.rs`,
  `strip_webp_sweep_live.rs`, `exif_block_live.rs`,
  `exif_block_sweep_live.rs`, `exif_block_order_sweep_live.rs`. Also
  `real_shapes.rs`. The builder lists them exactly with `ls tests/`.

## The rule

1. **The example: `examples/axum_upload.rs`.**
   - `Cargo.toml` gets `[dev-dependencies]` with exactly the measured axum
     and tokio lines. Nothing goes in `[dependencies]`. `Cargo.lock` is
     committed. `fuzz/Cargo.lock` does not change.
   - The example is a server. A `Router` with one route, `POST /strip`. The
     body is the image. The response is:
     - `200`, `application/octet-stream`, the bytes of
       `exif_core::sanitize(&body, StripPolicy::AllPii)`;
     - `422` with the refusal's `Display` text when the library refuses
       (an unsupported or unreadable file);
     - `413` above an explicit body limit (`DefaultBodyLimit::max`, 32 MiB),
       set so the limit is visible, not axum's hidden default.
   - `cargo run --release --example axum_upload -- [ADDR]` serves on `ADDR`
     (default `127.0.0.1:3000`). Its first stdout line is
     `listening on http://<the bound address>`, so port 0 works.
   - The handler, the router and `main` stay short enough for the README
     (rule 3). The example is a user's starting point: no `unwrap` on
     request data, std plus axum and tokio only, and a module doc saying
     what it is and how to call it with `curl`.
   - **Not design §15's `-- IN OUT` form.** A server called with `curl` is
     what a user deploys, and its smoke runs it that way.
2. **The smokes: `scripts/example-smoke.sh`** (extended, still one script
   and one CI job, `example-smoke`).
   - **A length witness for the existing strip_corpus check.** The `all_pii`
     output's length must equal the seed's length minus the `bytes_removed`
     of the run's `all_pii` line. Today that is 337 − 0.
   - **The axum smoke:**
     - start `axum_upload 127.0.0.1:0` in the background, read its first
       line for the address, and stop that process (by its PID) on every
       exit path;
     - `curl --fail --silent --show-error --max-time 30 --data-binary @<seed> -o <out> <addr>/strip`;
     - **witness:** `<out>` is byte-identical (`cmp`) to strip_corpus's
       `--emit <hash> all_pii`. That proves the server returned the
       library's whole output;
     - **check:** ExifTool on `<out>` prints exactly `jpg`, as in the
       existing check. The existing control on the `none` output covers this
       seed;
     - **refusal:** POSTing a small non-image body (e.g. `not an image`)
       returns 422. `curl` without `--fail`, reading the status with
       `-w '%{http_code}'`.
   - **`--red-proof`**: runs the script's check functions, not the server,
     on canned inputs in a temporary directory. Each must fail, naming its
     check:
     1. the `all_pii` output cut to 64 bytes fails the length witness;
     2. the `none` output in the check's place fails the ExifTool check;
     3. a response one byte shorter than the library's output fails the
        `cmp` witness;
     4. a response with one byte changed fails the `cmp` witness;
     5. a refusal status of `200` fails the refusal check.
     Its control runs the same functions on the good inputs, and they pass.
   - `app.just` gets `example-smoke-red-proof`. The CI job runs both.
   - Every ExifTool and curl call has a time limit.
3. **The README.**
   - **A new section `## Parity with ExifTool`**, after "What works today":
     - **The claim**, in a few sentences: what is compared against ExifTool
       (reads, inventory, category presence, strip outputs), on which
       formats, with which ExifTool (13.55, pinned in CI), and how a
       difference is treated (pinned with a measured cause, never
       ignored). It claims nothing the tests do not check.
     - **The evidence**: a table. One row per claim. Columns: what is
       checked, the test file(s) (`tests/<name>.rs`), and how to run it
       (`cargo test --test <name>`). Keep the counts the README states today
       (183, 364, 174 inputs), each beside the test that covers it.
     - **How the oracle is kept honest**: committed records, live
       re-reads, mutated-copy red proofs, skips that are loud, the read
       succeeded check (SPEC-071 to SPEC-080). One short paragraph.
     - **Limits, stated:** the corpus is synthetic (committed fixtures and
       fuzz seeds), and no real-camera corpus is committed (design §8). The
       residuals already in the Verification bullet (C2PA kept, XMP GPS
       composite, carriers removed) stay, moved here.
   - **The Verification bullet in "What works today" becomes short** and
     points to the new section. The text `thirteen fuzz targets` and the
     target list that `tests/fuzz_layout.rs` reads must stay somewhere in
     the README.
   - **A new section `## Server example`**: the handler and router from
     `examples/axum_upload.rs`, in a fenced `rust` block, then the
     `cargo run` and `curl` lines, then one sentence on the 422 and 413
     answers. The `rust` block must appear in the example file verbatim
     (rule 4 checks it).
   - **Tidy the header.** The first paragraph names Axum, Actix and
     Cloudflare Workers. Keep Axum (now shown). Say Actix and Workers are
     not shown by an example.
4. **The guard: `tests/readme_claims.rs`**, std only. It asserts:
   1. **CLI help:** the README's fenced `text` block that starts
      `Usage: exif-audit` equals the stdout of `exif-audit --help`, run
      through `env!("CARGO_BIN_EXE_exif-audit")`, exactly, after trimming one
      trailing newline;
   2. **evidence rows:** every `tests/<name>.rs` in the parity section's
      table exists, and every `cargo test --test <name>` names a file that
      exists;
   3. **evidence coverage:** every file `tests/*_oracle.rs` and
      `tests/*_live.rs` is cited in the table at least once. A new oracle
      file then has to be added to the README;
   4. **pin:** the parity section names the ExifTool version that `ci.yml`
      sets in `EXIFTOOL_VERSION`;
   5. **synthetic:** the parity section contains the word `synthetic`;
   6. **example:** the README's `rust` block in `## Server example` occurs
      verbatim in `examples/axum_upload.rs`.

   **Red proofs**, in the same file, in `tests/ci_layout.rs`'s style. Each
   is a mutated copy of the text that must fail its own check, naming it,
   **and must pass every other check** (assert both; the lesson
   `a-red-test-must-trip-only-its-own-check`):
   1. one option's help line in the README changed (`[default: 256M]` to
      `[default: 128M]`);
   2. a table row citing `tests/no_such_oracle.rs`;
   3. one oracle file's row removed;
   4. the version in the parity section changed to `13.54`;
   5. `synthetic` removed;
   6. one line of the README's `rust` block changed.
5. **Docs.**
   - `CHANGELOG.md`, Unreleased: `### Added` for the example and the README
     sections, `### CI` for the extended smoke and its red proof.
   - `guidance/toolchain-brief.md`: one bullet. The crate now has
     dev-dependencies (axum, tokio). `cargo test` builds the examples, so
     the MSRV and the three test jobs build them. `windows-sys` is in the
     lock as a dev-only crate, and the `-sys` check reads only normal and
     build edges.

## Decided at design (2026-12-25)

- **axum and tokio as dev-dependencies** (jysf). The library stays
  dependency-free. The licence check passes unchanged.
- **The README states a synthetic corpus only** (jysf).
- **A server, not §15's `IN OUT` form.** The smoke runs it as a user
  would, with `curl`.
- **CLI usage stays in the README, checked against `--help`.**
  `docs/USAGE.md` is the template's guide, not the CLI's.
- **The completeness witness is ours, not ExifTool's.** ExifTool reads a
  truncated JPEG as `jpg` with no Error, so the smokes use length and
  `cmp`.
- **No DEC.** Dev-dependencies change no released artefact. Design §11
  already names the example.

## Goal

A reader of the README can see exactly what "verified against ExifTool"
means, run each test that backs it, and copy a server handler that CI has
run with a real upload and checked with ExifTool. The README's CLI help, its
evidence and its example cannot drift from the code without a test failing.

## Non-Goals

- An Actix or Workers example.
- A real-camera corpus.
- Editing `docs/USAGE.md` (the template's).
- Any library or CLI change.
- The 24 h fuzz gate (the next spec).
- Changing `scripts/no-sys-crates.sh` (it is right to read normal and build
  edges only).

## Inputs

- `README.md`, `tests/release_layout.rs` and `tests/fuzz_layout.rs`, the
  README checks that exist.
- `examples/strip_corpus.rs`, `scripts/example-smoke.sh` and
  `tests/ci_layout.rs`, the red-proof style.
- `src/write/mod.rs` (`sanitize`, `StripError`), `Cargo.toml` and
  `deny.toml`.
- `.github/workflows/ci.yml`: `EXIFTOOL_VERSION` and the `example-smoke`
  job.

## Outputs

- `examples/axum_upload.rs`, `[dev-dependencies]` in `Cargo.toml`, and
  `Cargo.lock`.
- `scripts/example-smoke.sh`, extended, with `--red-proof`, and the
  `example-smoke-red-proof` recipe.
- `README.md`: `## Parity with ExifTool`, `## Server example`, and a
  shorter Verification bullet.
- `tests/readme_claims.rs`.
- CHANGELOG and the toolchain brief.

## Acceptance Criteria

- [x] **AC1, the example.**
  - `cargo run --release --example axum_upload -- 127.0.0.1:0` serves.
  - A `curl` upload of the seed returns the library's `all_pii` bytes
    (`cmp`).
  - A non-image returns 422.
  - A body over 32 MiB returns 413. Show it once by hand; it is not in the
    smoke.
  - It builds on `cargo +1.90.0`.
- [x] **AC2, the smokes.**
  - `just example-smoke` passes, printing the length witness, the `cmp`
    witness, ExifTool's `jpg`, and the 422.
  - `just example-smoke-red-proof` passes: the control passes, and the five
    cases each fail naming their check.
  - The `example-smoke` CI job passes on the PR.
- [x] **AC3, the README and its guard.**
  - `cargo test --test readme_claims` passes.
  - Each of the six red proofs fails its own check and passes the others.
    Report them.
  - Report the evidence table's rows.
- [x] **AC4, nothing else moved.**
  - `cargo tree -e normal,build -p exif-core` prints only `exif-core`.
  - `just sys-check`, `just deny` (`licenses ok`) and `just api-check` pass
    unchanged.
  - `fuzz/Cargo.lock` is unchanged.
  - `release_layout`, `fuzz_layout` and `ci_layout` pass.
- [x] **AC5, gates.**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` on macOS: 0
    failed, 0 SKIP lines, 2498 passed plus the new tests (report it).
  - `just lint`, and `cargo +stable clippy --all-targets --all-features -- -D warnings`
    (also with `--target x86_64-pc-windows-msvc`).
  - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`.
  - The PR's CI is green on the last code commit, `test-windows` and
    `msrv` included (both now build axum).

## Failing Tests

Commit these first, red:
- `tests/readme_claims.rs` with its red proofs. Checks 2–6 fail on today's
  README, which has no parity section or server example.
- `scripts/example-smoke.sh --red-proof`, with the axum cases failing, since
  no server exists yet.

## Notes for the Implementer

- Write the parity claim from what the tests assert, not from the old
  bullet's wording alone. Where a sentence of the claim has no test to cite,
  cut the sentence.
- `cargo test` builds every example, so a compile error in `axum_upload.rs`
  fails every test job.
- The server process in the smoke is yours. Stop it with a `trap`, by PID,
  and leave no process behind.
- Commit and push only on the branch the handoff names.

## Changed at build / verify

- **Build (HANDOFF-233, Sonnet):** CI green on the first push (run
  51833953151 on `fe90a46f`). Deviations, all accepted:
  - **The inventory counts changed.** No test asserted the old 183 and 364;
    `tests/inventory_oracle.rs` asserts 204 distinct of 289 inputs (JPEG and
    TIFF) and 377 of 638 (PNG and WebP), so the README states those.
  - **The table has 20 rows.** The coverage check pulled in six oracle files
    the design did not list (`budget_oracle`, `heic_items_oracle`,
    `heic_udta_oracle`, `heic_mutation_oracle`, `passthrough_oracle`,
    `exif_block_policy_live`).
  - `tests/ci_layout.rs` now requires the smoke's `--red-proof` in the
    `example-smoke` job.
  - The limits paragraph says a few HEIC fixtures were made by macOS `sips`
    from generated images (confirmed from `tests/fixtures/heic/README.md`).
- **Verify (HANDOFF-234, Opus): punch list.**
  1. No test asserted the README's "174": `ORACLE_COUNT * 2 == DESIGN_PAIRS`
     compares two constants.
  2. The claim's second sentence implied category findings are compared for
     JPEG, TIFF and DNG.
- **Fix (`e7163cd8`, orchestrator):**
  1. The count now comes from the two oracle lists, minus the 8 SPEC-066
     next-word fixtures. **The verifier's suggested fix was circular**
     (`is_core`'s prefix derives from the constant, and it passed with
     175). Shown red at 175: `core oracle fixtures`, left 174, right 175.
  2. The sentence names which comparison covers which format.
- **Re-verify (HANDOFF-235, Opus): approved at `e7163cd8`.** Red at 173 and
  175; the counted set is 182 distinct names minus exactly 8.
- **Full suite on `e7163cd8`** (orchestrator, macOS,
  `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1`): 65
  binaries, 2510 passed, 0 failed, 35 ignored, 0 SKIP lines.
- **Follow-ups, not blocking:**
  - the stale "249 inputs, 180 distinct" comment in
    `tests/inventory_oracle.rs` (lines 7 and 1746);
  - `[example]` accepts a `rust` block holding only a blank line.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — At design, for every number the README states, name the assertion that holds it and show it red by changing the data, not the constant.

2. **Does any template, constraint, or decision need updating?**
   — Yes: a new lesson, `a-count-check-must-count-the-things`, at N=1 (a count asserted through a constant, or through a helper derived from that constant, holds whatever the data is). No template or DEC change.

3. **Is there a follow-up spec I should write now before I forget?**
   — Not now. The two small follow-ups go to the STAGE-021 close list; the 24 h fuzz gate is the next and last spec.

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
   — Before, the README said "verified against ExifTool" inside one long bullet, with counts no test asserted and no server example; now it states the claim per format with a 20-row evidence table of runnable tests (every number asserted), says the corpus is synthetic, and ships an axum upload example that CI runs and checks with `cmp` and ExifTool.
