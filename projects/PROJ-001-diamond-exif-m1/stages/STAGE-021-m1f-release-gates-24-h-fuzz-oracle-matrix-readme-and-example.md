---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-021                     # stable, zero-padded, continuous across the repo
  status: active                    # proposed | active | shipped | cancelled | on_hold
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
  advances: "M1's read and strip surface is ready to leave the alpha line: the public API reviewed and guarded, CI on every platform design section 11 names, the README stating the parity claim with its evidence and a runnable example, every fuzz target 24 h clean, and STAGE-020's two gaps closed."
  delivers:
    - "exif-audit names a C2PA manifest in a HEIC instead of calling the file clean"
    - "Every ExifTool judge that reads an empty reading as 'removed' first proves the reading succeeded"
    - "A reviewed, documented and guarded public API for exif-core"
    - "CI that tests on Linux, macOS and Windows, checks for -sys crates and runs the README's example"
    - "A README and USAGE with the parity claim, its evidence and a server-side example"
    - "Every fuzz target 24 h clean, with the procedure written down so it can be repeated"
  explicitly_does_not:
    - "the oracle matrix test or the JPEG/TIFF write differential (jysf, 2026-12-18: out of this stage)"
    - "the release that leaves the alpha line (jysf, 2026-12-18: out of this stage)"
    - "add library features (HEIC write, set operations)"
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

# STAGE-021: M1f release gates: API review, CI, README and examples, 24 h fuzz, and STAGE-020's two gaps

## What This Stage Is

The part of milestone M1f (design §12) that jysf scoped on 2026-12-18. The public API is reviewed and guarded. CI covers what design §11 lists. The README states the parity claim with its evidence. Every fuzz target runs 24 h clean. Two gaps from the STAGE-020 close are fixed first: HEIC C2PA, and ExifTool judges that read absence as removal. The oracle matrix and the release out of alpha are not in this stage. They need a later stage, so M1 does not close here. (The file name keeps the slug from the 2026-12-08 sketch.)

## Why Now

Sketched 2026-12-08 with STAGE-020 and scoped by jysf at its close (2026-12-18). From the sketch's six outlines, jysf kept four: the API review, CI, README and the 24 h fuzz gate. jysf added two items from the STAGE-020 close and left out the oracle matrix and the release.

**Measured at frame (2026-12-18, `f96ed73d`, ExifTool 13.55):**
- **HEIC C2PA is a reads-less gap, not only a naming gap.**
  - The probe added a top-level C2PA `uuid` box (UUID `d8fec3d6-1b0e-483c-9297-5828877ec481`, purpose `manifest`, then the `png-c2pa` seed's JUMBF) to the 429-byte `heic-brand-avif` seed.
  - `exif-audit --json` reports the file `ok` and `clean`, with `jumbf: 0` and the same findings as without the box.
  - ExifTool prints `[JUMBF] JUMDLabel: c2pa` and `c2pa.manifest`.
  - SPEC-067's rule that nothing ExifTool reads goes uncounted does not hold here.
  - `src/heic` has no C2PA or JUMBF case. The probe used an AVIF-brand seed; a `heic`-brand file is to be measured at design.
- **ExifTool helpers.**
  - `tests/support/tools.rs` ignores ExifTool's exit status, and says so in its header. Hostile seeds exit 1 and their stdout is still used, so ignoring it is deliberate.
  - 16 test and example files call `run_exiftool`, `run_exiftool_raw` or `run_exiftool_full`.
  - SPEC-058 fixed its own judge with a file-type check. Which of the others read absence as "removed" is to be measured at design.
- **Public API.**
  - `src/lib.rs` has 11 public modules and 7 re-exports.
  - Outside `src/bin`, a text count gives 330 `pub fn`, 59 `pub struct`, 45 `pub enum`, 66 `pub const`, 22 `pub use`, 15 `pub mod` and 1 `pub type`. This is an upper bound: it includes items in private modules and methods.
  - No test guards the public API.
- **CI against design §11.**
  - `cargo test --all-features` runs on `ubuntu-latest` only (two jobs).
  - macOS runs only the `exif-audit` release smoke, and nothing runs on Windows. `release.yml` builds no Windows binary either.
  - `cargo tree -e normal,build` lists 0 `-sys` crates (the library has no dependencies), but no job checks this.
  - `examples/` holds three developer tools (`fuzz_seeds`, `oracle_record`, `strip_corpus`) and no user example, so there is nothing to smoke-test yet.
  - On non-Unix targets the CLI's walk has no file identity (`walk.rs` `identity()` returns `None`), and opens get no `O_NONBLOCK`. So SPEC-047's protection against a directory being swapped mid-walk does not hold on Windows.
- **README.** 221 lines: install, using `exif-audit`, the Exif block for another TIFF writer, build and test, process, layout and licence. It has no parity claim or evidence section and no library example. `docs/USAGE.md` exists.
- **Fuzz.** There are 13 targets (`heic_boxes` included), all in the 60 s smoke. No recipe and no record exists for a 24 h run.

## Success Criteria

- A HEIC carrying a C2PA manifest is reported as C2PA (`jumbf`, labelled `c2pa`), never clean. This is checked against ExifTool and shown red. Which presets keep it does not change.
- Every ExifTool judge that reads an empty or missing reading as "removed" first proves that ExifTool read the file. Each such judge is listed at design and shown red on an unreadable output.
- The public API is listed, named and documented as DEC-recorded stability. A test fails on an accidental change to it.
- CI runs `cargo test` on Linux, macOS and Windows, checks that `cargo tree` lists no `-sys` crates, and runs the README's example. Anything jysf drops is recorded with the reason.
- The README carries the parity claim with its evidence and a server-side example that CI runs. USAGE matches the CLI.
- Every fuzz target has a recorded 24 h clean run on the stage's final code, with the procedure in the repo. Any crash found is fixed, with its seed committed.

## Scope

### In scope
- HEIC C2PA: locate or count a C2PA `uuid` box, and wherever else ExifTool reads JUMBF in a HEIC (measured at design). Name it C2PA under DEC-006.
- A top-level `udta` in a HEIC: what ExifTool reads there and we do not (jysf added it on 2026-12-18, after SPEC-069's verify round 3 found a raw location in `udta/©xyz` reported `ok` with no finding).
- The ExifTool read-succeeded check for absence-reading judges.
- A public API review, a stability DEC and an API guard.
- CI completion against design §11.
- README, USAGE and a user-facing example.
- The 24 h fuzz procedure and run, and fixes for what it finds.

### Explicitly out of scope
- The oracle matrix test and the JPEG/TIFF write differential (jysf, 2026-12-18).
- The release out of alpha and the version choice (jysf, 2026-12-18).
- M2: exif-pro, the site, the workspace promotion and HEIC write.
- New library features, such as set operations.

## Spec Backlog

Order: the two STAGE-020 gaps first, then the API (which README and examples document), CI (which runs the example), README, and the 24 h run last, on code that no longer changes.

- [x] SPEC-069 (shipped) — [M] HEIC C2PA: a top-level C2PA `uuid` box (measured: we report the file clean, ExifTool reads its JUMBF) and any other place ExifTool reads JUMBF in a HEIC, located or counted, named `c2pa` by the DEC-006 label rule; fixtures, records, red-proof; a DEC-025/026 amendment
- [x] SPEC-070 (shipped) — [M] HEIC top-level `udta`: ExifTool 13.55 prints a `udta/©xyz` location there (as `[FLIR] UserData_xyz`) while `exif-audit` reports the file `ok` with no finding, because SPEC-067's outside walk starts only at `moov`, `meco` and `moof`; measure every child ExifTool reads in a top-level `udta` (and why it says FLIR), then locate or count them under DEC-026, with oracle fixtures and red-proofs. Added by jysf on 2026-12-18; next after SPEC-069
- [x] SPEC-071 (shipped) — [M] ExifTool read-succeeded check, part 1 of 3: every `-T` record of the five families (802) carries `# filetype:` and `# error:` (ExifTool's `FileTypeExtension` and `Error`); `read_check::check_read` and `check_live_read` require every replay and live reading in `jpeg_oracle`, `png_oracle`, `webp_oracle`, `heic_oracle` and `metadata_oracle` to be the family's type with no error, or exactly one of 14 pinned `READ_FAILS` rows, so `(None, None)` agrees only on a file ExifTool read. jysf split the [S] item into three on 2026-12-19
- [x] SPEC-072 (shipped) — [S] ExifTool read-succeeded check, part 2a: the JPEG and TIFF/DNG strip judges (`strip_oracle`, `strip_tiff_oracle`); their `-t` records already carry `File:FileTypeExtension` and any `ExifTool:Error` line in every section (measured 2026-12-19: 418 JPEG and 144 TIFF sections, all read-succeeded), so a check on every replay and live section, no re-record
- [x] SPEC-073 (shipped) — [M] ExifTool read-succeeded check, part 2b: the PNG/WebP i3 judge and its differential (`strip_png_webp_oracle`, `i3_records`, `i3_judge`); the recorder drops the `File` and `ExifTool` groups (`i3_records.rs:145`), so every section needs evidence kept or added and a re-record; measure the empty readings of `webp-header-12-bytes`, `webp-header-20-exif-size-0`, `png-no-ihdr` and `webp-simple-vp8-exif`
- [x] SPEC-074 (shipped) — [S] ExifTool read-succeeded check, part 2c: the exif-block judge (610 records; its selectors ask for no type and stderr is discarded, so one extra `-T -FileName -FileTypeExtension -Error` run per shape); measured 2026-12-20: 3046 of 3048 readings read as expected, the two `no-ifd0` sources give `File format error`
- [x] SPEC-075 (shipped) — [M] ExifTool read-succeeded check, part 2d: `inventory_oracle` (`FILE_LEVEL_GROUPS` drops `[File]` and `[ExifTool]`, `inventory.rs:32`); evidence from the same `-H` run. jysf chose on 2026-12-20: read-succeeded means the expected type; 27 wrong-type or no-type readings become exemptions. Verify round 1 found the design's "Error on a right-typed file" readings were `[ExifTool] Warning` values (none has an `Error`); jysf then chose to require no `Error`, and not to record `Warning` lines for now ("Not now", 2026-12-20) Built 2026-12-20 (HANDOFF-212): the seven records gained 1884 evidence lines (`1884 0`), the failed set is the 30 rows field for field, every record load goes through `inventory_corpus::checked_record`, and each check has a red test shown red with only its own check disabled.
- jysf split part 2c into 2c (exif-block) and 2d (inventory) on 2026-12-20
- jysf split part 2 into 2a, 2b and 2c on 2026-12-19, after a survey (subagent, 228,830 tokens) found three record formats
- [x] SPEC-076 (shipped) — [M] ExifTool read-succeeded check, part 3a: the `-T` judges outside part 1 (`audit_heic_oracle`, `audit_png_webp_oracle` presence, `budget_oracle`, `mutation_oracle`'s TIFF and JPEG `theirs`, `png_`/`webp_`/`heic_mutation_oracle`): `read_check::check_read` on every record load (the records already carry evidence and `heic_oracle.rs:2258` checks them globally; no re-record), an evidence check on every live `-T` run (`run_exiftool`, `run_exiftool_full`), including the mutated-bytes runs whose `all(Option::is_none)` asserts pass on an unread file (`png_mutation_oracle.rs:647`, `webp_mutation_oracle.rs:739`, `:744`; the truncated cuts measured at design); and `tests/support/writer_mutants.rs` (record through `check_record_read`, live `read_bytes` evidence through `check_direct_read`, `:130`)
- [x] SPEC-077 (shipped) — [S] ExifTool read-succeeded check, part 3b: the live exif-block grid and policy tests (`exif_block_live`, `exif_block_policy_live`, `read_block_text` with no evidence): SPEC-074's `evidence_run`, `check_reading`, `expected_type` and `EXIF_BLOCK_READ_FAILS` on every reading; the grid includes the unread `no-ifd0` sources; whether `-Warning`-style selectors print `Error` measured at design
- [x] SPEC-078 (shipped) — [S] ExifTool read-succeeded check, part 3c: the PNG/WebP strip live tests (`strip_png_live`, `strip_webp_live`, `-a -u -G1 -H -s`, whose `parse` drops values): keep `File:FileTypeExtension` and `ExifTool:Error` per reading and check them; an unread output today counts as clean; the type's letter case without `-n` and the inputs that legitimately error measured at design
- [x] SPEC-079 (shipped) — [M] ExifTool read-succeeded check, part 3d: the batch sweeps (`strip_png_sweep_live`, `strip_webp_sweep_live` through `sweep::parse_listing`, and `exif_block_sweep_live`'s reader pass): per-file evidence in the batch listings (about 38,000 files), so an unread file no longer counts as "decodes nothing" or "not offset-carrying"; exemptions measured at scale
- [x] SPEC-080 (shipped) — [S] ExifTool read-succeeded check, part 3e: `exif_block_order_sweep_live` (`-j -n -b -a -G1 -u`, about 113,000 files; `parse_json` drops `File:*`): keep the type and error per file so an unread be/le pair is not counted "not sensitive"
- jysf split part 3 into 3a–3e on 2026-12-20, after a survey (subagent, 271,816 tokens) of its 15 files in six reading groups. Out of part 3, because an unread file cannot pass them: `audit_oracle` (all 41 names must print), the PNG keyword and raw-profile tests in `audit_png_webp_oracle`, the `strip_webp_live` flags test, the keyword sweep and the nested-RIFF test. `budget_oracle` is guarded by its exact Warning line but is checked in 3a anyway
- [x] SPEC-081 (shipped) — [M] Public API review: list the reachable public items, settle names and visibility, a stability DEC, and a guard test that fails on an accidental public-API change (std only; tooling measured at design)
- [x] SPEC-082 (shipped) — [L] CI against design §11: `cargo test` on macOS and Windows (the walk's non-Unix path measured first), a `-sys` zero check, an example smoke; MSRV and stable as today
- [x] SPEC-083 (shipped) — [M] README, USAGE and examples: the parity claim and its evidence (the oracle tests that back it), a server-side example (dependency choice at design), USAGE checked against the CLI
- [x] SPEC-084 (shipped) — [M] 24 h fuzz gate, the workflow: GitHub Actions, five chained 17,280 s chunks per target (as lut-rs), a stats record per chunk and a summary judge, shown red; trial branches prove the wiring (jysf, 2026-12-25: GitHub, every target reruns after a library fix)
- [x] SPEC-085 (shipped) — [S] Fuzz harness MPF models catch up with the library: the first 24 h run (51912806225) crashed `rewrite_jpeg` and `jpeg_segments` on two stale harness models, not library defects (jysf, 2026-12-26: one spec for both)
- [x] SPEC-086 (shipped on 2026-12-27) — [S] Rewrite harness tag table catches up with the DNG identity tags: the rerun (52020029585) crashed `rewrite_jpeg` on `ncat` lacking SPEC-023's four ids; a test now keeps every typed copy equal to the library's (jysf, 2026-12-27: fix now, while the run finishes)
- [x] SPEC-087 (shipped on 2026-12-27) — [S] Rewrite JPEG harness checks only the formats it models: the third run (52185955403) crashed `rewrite_jpeg` on a WebP input its deny list did not skip since SPEC-038; it becomes an allow-list, tested against the library's strip dispatch (jysf, 2026-12-27: start the fix spec)
- [x] SPEC-088 (shipped on 2026-12-28) — [S] Rewrite JPEG harness ignores empty kept ranges: the fourth run (52256786038) crashed `rewrite_jpeg` in chunk 3 on an IFD1 thumbnail of length 0, an empty kept range the harness counted as overlapping a scrub; it drops empty kept ranges, as the library's `merge_ranges` does (jysf, 2026-12-28: start the fix spec)
- [x] SPEC-089 (shipped on 2026-12-30) — [S] 24 h fuzz gate, the run: record 52613892121, the first run with all 13 targets clean for 86,400 s, in `docs/fuzzing.md`, with the fifth run (52445438359, no crash, one lost `cli_args` job) and a policy for a lost job

**Count:** 21 shipped / 0 active / 0 pending

## Design Notes

**Open questions, answered at each spec's design:**
- **Windows** (CI spec). Should it be a required job? The non-Unix walk has no identity checks, so SPEC-047's protection against a swap mid-walk does not hold there. Three choices:
  - document it as a known limit;
  - add a Windows identity check (std gives none without `unsafe` or a dependency);
  - test the library only on Windows, not the CLI.
- **The example** (README spec). Design §11 names `examples/axum_upload.rs`, which adds `axum` and `tokio` as dev-dependencies under cargo-deny. The alternative is a dependency-free example, such as a `std::net` upload handler.
- **Real-camera corpus.** Design §8 commits none. Should a local, uncommitted run be a note in the README's evidence?

**Settled by this scope** (jysf, 2026-12-18): the version question and the set-operations question go with the release and the matrix to a later stage.

Ordering: the 24 h run comes last, on code that no longer changes. If it finds a crash, the stage goes back to a fix spec, then a fresh run.

## Dependencies

### Depends on
- STAGE-020 (M1e): `heic_boxes`, the HEIC reader and its outside-items walk (DEC-025, DEC-026), and the C2PA rule (DEC-006)

### Enables
- A later stage with the oracle matrix and the release out of alpha (DEC-024's path), which closes M1
- M2 (exif-pro, the site), after that release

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
