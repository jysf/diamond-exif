---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-012                     # stable, zero-padded, continuous across the repo
  status: active                    # proposed | active | shipped | cancelled | on_hold
  priority: low                     # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: diamond-exif

created_at: 2026-11-24
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "Shows the panic-free, ExifTool-verified core working on a visitor's own file, with nothing uploaded, and gives non-Rust users a no-install way to audit and strip."
  delivers:
    - "A demo in jysf/rust-imaging-demos (its diamond-exif/ folder, beside lut-rs): drop a JPEG, TIFF, PNG or WebP, see its metadata inventory grouped by audit category, preview a strip policy, download the stripped file"
    - "A cdylib demo crate over a pinned exif-core, with a check that its strip output equals native exif-core byte for byte"
    - "rust-imaging-demos' Pages build gated on a headless-browser smoke test whose output is checked by ExifTool"
    - "A wasm32 build check in diamond-exif's own CI, so the core stays buildable for the demo"
  explicitly_does_not:
    - "Add any dependency to exif-core or change its API for the browser"
    - "Put a page, JS or a second crate in the diamond-exif repo"
    - "Upload, store or log anything; no backend, no analytics, no cookies"
    - "Offer a strip the audit marks not strippable (HEIC is read-only in M1)"
    - "Ship an npm package (a later decision, if ever)"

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

# STAGE-012: In-browser EXIF viewer and stripper (wasm demo)

## What This Stage Is

A static web page that runs exif-core, compiled to WebAssembly, in the visitor's browser. Drop a photo and the page shows what metadata it carries (the same inventory and categories as `exif-audit`), previews what a strip policy would remove, and hands back a stripped copy. The file never leaves the machine and there is no backend. It is both a demo of the core's claims and a usable no-install tool, and every result points at the matching `exif-audit` command for auditing a whole folder. `exif-audit` itself writes nothing, so this page is the first place a user can get a stripped file without writing Rust; that is part of the DEC's question.

**Where it lives (jysf, 2026-12-13).** The demo is built in [jysf/rust-imaging-demos](https://github.com/jysf/rust-imaging-demos), the repo of browser demos for jysf's pure-Rust imaging libraries, published at <https://jysf.github.io/rust-imaging-demos/>, as a `diamond-exif/` folder following the lut-rs demo's pattern (Design Notes). This repo keeps the specs, handoffs and the DEC, and gains only a wasm32 build check in CI; the crate, the page and the deploy land as PRs in rust-imaging-demos.

## Why Now

Framed into specs on 2026-12-07 at jysf's request; still `priority: low`, behind STAGE-020 (M1e) and STAGE-021 (M1f). SPEC-039 shipped on 2026-11-27, so the page can strip JPEG, TIFF/DNG, PNG and WebP on day one without offering anything the audit marks not strippable. Nothing blocks it technically: `exif-core` has no dependencies and no I/O, and `cargo build --lib --release --target wasm32-unknown-unknown` succeeds unchanged (checked 2026-11-24 and 2026-12-07 with rustup's stable toolchain).

**Scope tension, smaller since the move.** The PROJ-001 brief puts "workspace promotion, `exif-pro` and the site" out of scope as M2, and design §10 says the site has no JS. With the demo in rust-imaging-demos this repo gains no JS and no second crate, so the brief may need only a note rather than an amendment. The first spec is still the DEC that settles it (M1 or M2) along with the questions the move raises. Until that DEC exists, this stage does not start.

## Success Criteria

- A visitor can drop a JPEG, TIFF/DNG, PNG or WebP file and see its audit inventory and findings, with the same categories and severities `exif-audit --json` reports for that file
- The strip download for each format is byte-identical to native `exif_core::strip` for the same file and policy, and ExifTool reading it shows none of what the policy removed
- The browser smoke test runs in rust-imaging-demos' Pages build on every PR (so also on every exif-core pin bump), loads the served page in headless Chrome, strips a fixture per format and checks the downloaded bytes with ExifTool; a red smoke test blocks the deploy
- diamond-exif's CI builds the library for `wasm32-unknown-unknown`, so a change that breaks the demo's build goes red here first
- `cargo tree -p exif-core` is still empty and the core's `include` allow-list is unchanged
- A hostile file produces a typed error on the page, never a dead wasm instance (the workspace profile sets `panic = "abort"`, so a panic would trap the instance)

## Scope

### In scope
- A DEC, in this repo: the home in rust-imaging-demos and how a spec here ships through a PR there (who opens it, what verify reads), M1 or M2 with the brief/design note, the exif-core pin (an exact crates.io version, or a git `rev` as that repo's CLAUDE.md prescribes for lut-rs), the export style (lut-rs's raw `extern "C"` exports, or `wasm-bindgen`) and how `#[unsafe(no_mangle)]` in a demo crate squares with this project's no-unsafe rule, and whether a page that writes stripped files is acceptable while the CLI only reports
- A demo crate `rust-imaging-demos/diamond-exif/` (`cdylib`, a workspace member): `audit`, `strip`, `version`; glue only, no logic
- A round-trip check in rust-imaging-demos that the wasm strip output equals native exif-core's for the same file and policy
- A wasm32 build check in diamond-exif's CI (closes the open item in `guidance/questions.yaml`)
- The page `diamond-exif/index.html`, wired into `build.sh`, with a `file://` guard and a card on the landing page
- A headless-browser smoke test, checked by ExifTool, in rust-imaging-demos' Pages build

### Explicitly out of scope
- Any change to `exif-core`'s API, dependencies or `include` list for the browser's sake
- Upload, storage, analytics, cookies, telemetry
- HEIC strip; `set` operations
- An npm package; a Web Worker (add one only if a measurement shows the main thread stalls)
- The rest of the design §10 site (pricing, compliance pages)
- Moving irradiance-demo or crustyimg's demo into rust-imaging-demos, and the combined demo: those repos' own decisions

## Spec Backlog

Ordered list of specs composing this stage. Framed with `just frame-stage STAGE-012` on 2026-12-07; all four outlines re-scoped on 2026-12-13 when jysf moved the demo to rust-imaging-demos (titles changed, IDs and order kept).

Format: `- [status] SPEC-ID (cycle) — one-line summary`

- [ ] SPEC-054 (frame) — [S] DEC: the demo's home in rust-imaging-demos and how a spec here ships through a PR there, M1 or M2, the exif-core pin, the export style (raw `extern "C"` as lut-rs does, or `wasm-bindgen`) against the no-unsafe rule, a write surface ahead of the CLI
- [ ] SPEC-055 (frame) — [M] Demo crate `rust-imaging-demos/diamond-exif/`: `audit`, `strip`, `version` over a pinned exif-core; `.wasm` size under the workspace profile, with and without `wasm-opt`; a round-trip check that strip output equals native; a wasm32 build check in diamond-exif's CI
- [ ] SPEC-056 (frame) — [M] The page `diamond-exif/index.html` and its landing card: drop, inventory by category, policy preview, download, the `exif-audit` command shown per result, the `file://` guard, wired into `build.sh`
- [ ] SPEC-057 (frame) — [M] Smoke test in rust-imaging-demos' Pages build: headless Chrome strips a fixture per format through the page, ExifTool checks the downloads; red blocks the deploy

**Count:** 0 shipped / 4 active / 0 pending

## Design Notes

**Order (frame, 2026-12-07):** SPEC-054 → SPEC-055 → SPEC-056 → SPEC-057, a strict chain (each `depends_on` the one before), one at a time. SPEC-054 is a DEC only; nothing else starts until it lands, and if it moves the stage to M2 the other three move with it.

**Frame findings (2026-12-07):**
- exif-core 0.2.0-alpha.2 is on crates.io (DEC-024), so the pin can be an exact published version rather than a path or a git `rev`.
- `cargo build --lib --release --target wasm32-unknown-unknown` through rustup's stable toolchain still succeeds unchanged (2.3 s).
- A combined demo with crustyimg and irradiance (open a RAW, edit, then audit and strip before publishing) was raised by jysf the same day. It is not in this stage; rust-imaging-demos is its likely home.

**The pattern to follow: rust-imaging-demos' lut-rs demo** (read at commit `f4c65b1`, 2026-12-13):
- One Cargo workspace for every demo (`resolver = "3"`), release profile `opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"`; `rust-toolchain.toml` pins `stable` with the wasm32 target.
- Each demo is a folder with a `cdylib` crate and one `index.html`; `build.sh` builds the workspace for wasm32, copies each page and `.wasm` into `_site/<demo>/`, and runs `wasm-opt -O3` when binaryen is installed. `build.sh` puts `~/.cargo/bin` first on `PATH` (Homebrew's `cargo` has no wasm32 `std`).
- No `wasm-bindgen` and no JS glue: plain `extern "C"` exports with `#[unsafe(no_mangle)]`, state in a `thread_local!` `RefCell` (no `static mut`, no `unsafe` block), results passed as JSON in module memory; the page re-reads every pointer after memory grows.
- Libraries are pinned (lut-rs by git `rev`; that repo's CLAUDE.md forbids path or branch pins); `_site/` and `.wasm` are never committed.
- `pages.yml` runs `build.sh` on every PR and push, and deploys `_site/` only from `main`. It has no tests or smoke test yet; SPEC-055 and SPEC-057 add the first.

**Still applicable from crustyimg's wasm demo** (its DEC-064, DEC-066, `demo/`):
- The page must be served: ES modules and `instantiateStreaming` both fail on `file://`, so the page detects that and says so instead of hanging.
- The smoke test checks output with a decoder other than the engine (here, ExifTool), so a page that renders but cannot instantiate its wasm, or strips wrongly, goes red.
- crustyimg needed a Worker and a size fight because of its codecs; this build has neither problem, so measure before borrowing either fix. Its `wasm-pack` and `wasm-bindgen-test-runner` lessons apply only if SPEC-054 picks `wasm-bindgen`.

## Dependencies

### Depends on
- SPEC-039 (STAGE-010, shipped 2026-11-27): PNG and WebP strip verified against ExifTool and switched on in the audit, so the page strips all four formats
- The DEC above (first spec of this stage)
- jysf/rust-imaging-demos (created 2026-12-13 with the lut-rs demo): the demo's home

### Enables
- The design §10 site, if and when it is built: this page is its live demo
- A combined demo with crustyimg and irradiance, in its own repo (not framed)

## Stage-Level Reflection

*Filled in when status moves to shipped. Run Prompt 1c (Stage Ship) in
FIRST_SESSION_PROMPTS.md to draft this.*
