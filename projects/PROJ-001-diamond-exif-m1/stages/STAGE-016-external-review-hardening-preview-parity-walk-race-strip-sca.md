---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-016                     # stable, zero-padded, continuous across the repo
  status: active                    # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: diamond-exif

created_at: 2026-12-03
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "The trust half of the thesis: what the audit and preview tell a user matches what the writer does, and the read-only CLI stays inside the tree it was given, now that exif-core is public."
  delivers:
    - "A policy preview whose PNG and WebP carrier dispositions equal what strip does (review #1)"
    - "A CLI directory walk that opens walked files with O_NOFOLLOW and checks files and directories by dev/ino (review #2)"
    - "Linear strip bookkeeping, borrowed verify comparison, and an output_offset that honours its contract (review #3, #4, #5)"
    - "A fuzz lock and crate docs that match the published 0.2.0-alpha.1 (review #6, #7)"
  explicitly_does_not:
    - "close the directory race on Linux via /proc/self/fd (jysf: narrow everywhere)"
    - "publish the fixes to crates.io (a separate release spec)"
    - "STAGE-014 block hardening"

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

# STAGE-016: External review hardening: preview parity, walk race, strip scaling, verify memory, docs

## What This Stage Is

Every finding of an external code review (baseline `46659be`, 2026-12-02) that still applies on `main` gets fixed, so that four things hold:
- the policy preview says what the strip writer will actually do to opaque PNG and WebP carriers;
- the CLI's directory walk cannot be redirected outside the selected tree by a swap of a file, and only within a documented, narrower window by a swap of a directory;
- strip bookkeeping and the WebP planner scale linearly, and PNG and WebP verification no longer copies image data;
- `EditPlan::output_offset` keeps its documented contract, and the fuzz lock and crate docs match the published crate.

## Why Now

`exif-core 0.2.0-alpha.1` is now public (STAGE-015, 2026-12-03), so these defects are in a published version:
- **#1 is user-visible:** the preview tells a user a WebP LIST/INFO is kept, with `reliable: true`, and then the strip removes it.
- **#5 is in the public API.**
- **#2 is new:** the walk race through a directory was never recorded.

jysf chose one stage with a spec per finding group (2026-12-03). STAGE-014 (block hardening) stays queued after it.

## Success Criteria

- **#1:** for every PNG and WebP region kind and every `StripPolicy` preset, the preview disposition equals what `strip` did, checked by a test over the committed seeds. One shared rule decides carriers for the preview, both planners and verify, and DEC-020 says so.
- **#2:**
  - A walked file is opened with `O_NOFOLLOW`, and checked by dev/ino against the walk's `symlink_metadata`.
  - A walked directory is checked by dev/ino before and after listing, and each file's parent is checked.
  - The race repro (a racer swapping a walked directory for a symlink to an outside tree) no longer reports outside files under in-tree labels on macOS. It might still do so rarely in the documented window.
  - DEC-011 names that remaining window.
  - Named paths still follow symlinks, as DEC-011 part 3 says.
  - No dependency and no `unsafe`.
- **#3:**
  - `strip`'s record mapping and the WebP planner are linear: 4N costs at most about 5× N, measured before and after.
  - Output bytes and every record offset are unchanged on the existing corpora.
- **#4:** PNG and WebP verification compares borrowed chunk bytes. Peak strip memory on a 50 MB image drops from about 5× the input, and the WebP VP8X flag-mask semantics are unchanged.
- **#5:** `output_offset` returns `None` for every plan `validate` rejects, with a test per `PlanError` variant, and strip does not validate more than once.
- **#6 and #7:**
  - `fuzz/Cargo.lock` records `exif-core 0.2.0-alpha.1`, and `cargo check --locked --manifest-path fuzz/Cargo.toml --all-targets` passes.
  - The crate introduction says the audit reads PNG and WebP.
  - `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` passes.
- **Gates:**
  - fmt and Clippy for both Cargo graphs;
  - the Rust 1.90 check;
  - the full test suite with ExifTool 13.55 required.
  - The two CLI tests that the reviewer's sandbox blocked (Unix socket bind, `/usr/bin/time -l`) run here and pass.

## Scope

### In scope
- The five spec groups below, each with an independent verify.
- Amendments to DEC-020 (#1) and DEC-011 (#2), and the open question `cli-symlink-swap-window`.
- A regression test per finding, shown red before the fix where practical.

### Explicitly out of scope
- **Closing the directory race on Linux with `/proc/self/fd`.** jysf chose to narrow it on every platform instead.
- **A crates.io release of these fixes.** That needs its own release spec: `0.2.0-alpha.2`, if wanted.
- STAGE-014's block hardening.
- Any other refactor the review did not name.

## Spec Backlog

Ordered list of specs composing this stage. Format: `- [status] SPEC-ID (cycle) — one-line summary`

- [x] SPEC-043 (shipped on 2026-12-03) — [XS] Fuzz lock and crate docs (#6, #7): commit `fuzz/Cargo.lock` at `exif-core 0.2.0-alpha.1`, and stop restoring the stale one; the crate introduction says the audit reads PNG and WebP; `cargo doc -D warnings` with and without `--lib`
- [x] SPEC-044 (shipped on 2026-12-03) — [S] Strip offset map and the output_offset contract (#3, #5): validate once and map every patch and scrub offset with one sorted removal map; `output_offset` returns `None` for any invalid plan; the WebP planner's target lookups use a set as PNG does; before-and-after scaling measured
- [x] SPEC-045 (shipped on 2026-12-03) — [S] Borrowed chunk comparison in PNG and WebP verify (#4): no owned copies of fixed chunks; the VP8X flag mask is applied only to a VP8X whose data has the flags byte; peak memory measured
- [x] SPEC-046 (shipped on 2026-12-04) — [S] Preview parity for PNG and WebP carriers (#1): one shared carrier rule for the preview, both planners and verify; DEC-020 amendment; a preview-vs-strip test over every region kind and preset
- [ ] SPEC-047 (design, 2026-12-04: designed; DEC-011 amendment proposed; HANDOFF-121) — [M] CLI walk closed against symlink swaps (#2): a directory-relative walk (process working directory) with device/inode checks on every directory change, `O_NOFOLLOW` plus an identity check on walked file opens, deterministic hook tests and a racer regression test; DEC-011 amendment (jysf chose closing over narrowing, 2026-12-04)

**Count:** 4 shipped / 1 active / 0 pending

## Design Notes

**Triage evidence (2026-12-03, independent Opus read-only triage at `2536e9d`; scratch probes in `/private/tmp/claude-501/review-triage/`):**

1. **Preview vs strip (M).**
   - The seed `fuzz/seeds/rewrite_webp/gps-carrier-list-info`, without its first byte, previews under `--policy gps` as `kept_unread` with `reliable: true` and `health.clean: true`. `strip(Gps)` removes the LIST.
   - Over every PNG and WebP seed and all five presets, `Carrier/OtherSegment` and `RawProfile/OtherSegment` preview as `kept_unread` under `gps`, `gps_and_device`, `all_pii` and `all`, but the strip removed every one: WebP 70 of 70 per preset, PNG carriers 20–21, raw profiles 11. Every other region kind matched.
   - **Where the rules live:**
     - The preview uses the DEC-009 rule 2 category lookup (`src/audit/preview.rs:127`).
     - The writer and verify use `removes_carriers(spec)` (`src/write/png.rs:61`), at `png.rs:140`, `webp.rs:79`, `verify.rs:266` and `verify.rs:444`.
   - **The decisions disagree:**
     - DEC-020 (WebP clause 1), DEC-021 clause 4 and DEC-022 clause 4 remove carriers under every preset.
     - The DEC-020 amendment of 2026-11-24 says the preview follows rule 2.
   - **PNG previews are flagged unreliable:** a PNG carrier counts as a failed block, so PNG previews say `reliable: false`. WebP's do not.
   - **The error runs in the safe direction for privacy:** more is removed than promised.
2. **Walk race (L).**
   - `src/bin/exif-audit/walk.rs:102` calls `symlink_metadata`, then path-based `fs::read_dir` (`:70`) and path-based open (`read.rs:133`).
   - **Repro:** swap `root/sub` between a directory and a symlink to an outside tree of the same file names. 1,947 of 2,794 runs reported outside files under in-tree labels.
   - **What is already recorded:**
     - DEC-011 amendment item 3 accepts only the file-swap window.
     - The question `cli-symlink-swap-window` records 18 of 1,500 file races.
     - The directory and ancestor case is unrecorded.
   - **Constants:** `O_NOFOLLOW` needs no libc, because the binary already types `O_NONBLOCK` per target through `OpenOptionsExt::custom_flags`. The values are per target and must be checked against the platform headers: Linux generic `0o400000`, arm and aarch64 `0o100000`, macOS `0x100`.
   - **Directories:** std has no fd-based directory listing, so on macOS the directory race can only be narrowed.
3. **Quadratic bookkeeping (L).**
   - `finish()` (`src/write/mod.rs:458`) calls `output_offset` once per patch and per scrub, and each call re-merges every removal (`plan.rs:247`).
   - **TIFF**, N out-of-line Artist entries under `AllPii`, release build: 16k takes 136 ms, 64k takes 2,093 ms (×15.4).
   - **WebP**, `overlap` (`webp.rs:380`) and `flags_after` (`:337`) scan every target per chunk. N LIST chunks under `Gps`: 16k takes 50 ms, 64k takes 768 ms (×15.3).
   - PNG is already linear (a `HashSet`, `png.rs:460`).
   - Caps bound the worst case to about 2 s: `MAX_INVENTORY_ITEMS` and `MAX_WEBP_CHUNKS` are both 65,536.
   - PATCH-001's linear test (`exif_tests.rs:1657`) times only the plan, with inline values, so it never reached this loop.
4. **Verify memory (L–M).**
   - The `fixed` closures (`src/write/verify.rs:314`, PNG; `:487`, WebP) `to_vec()` every kept chunk, image data included, on both sides.
   - With a 50 MB IDAT or VP8L, peak footprint was 263 MB, against 158 MB for the input plus one clone.
   - Only library callers see this; the CLI never strips.
5. **`output_offset` contract (L).**
   - On a 10-byte input, `patch(100, [1,2,3,4])` makes `validate` return `OutsideInput`, but `output_offset(10, 0)` returns `Some(0)`.
   - Overlapping patches and a patch inside a removal behave the same way. Only an inverted removal returns `None`.
   - No in-crate caller reaches this, because `finish()` runs `apply()` first. The defect is public-API only.
6. **#6 applies:** `fuzz/Cargo.lock` still says `exif-core 0.0.0`. `just lint-fuzz` rewrites it, and sessions have been restoring the stale copy.
7. **#7 partly applies:**
   - The three rustdoc links were fixed in SPEC-042, so `just doc -D warnings` already passes with `--lib`.
   - The crate introduction (`src/lib.rs:1`) still says the audit does not read PNG or WebP.

Triage subagent cost: 188,978 tokens. It is counted in this stage's orchestration cost at close.

**Order:**
- The XS docs spec goes first, so the fuzz lock stops being restored by hand.
- #3 and #5 come before #1 and #4, because they touch `plan.rs` and `mod.rs`, which the others only read.
- #2 is independent: it touches only the binary.

## Dependencies

### Depends on
- STAGE-015: `0.2.0-alpha.1`, the version the fuzz lock and docs must match.
- DEC-009, DEC-011, DEC-020 to DEC-023: the decisions #1 and #2 amend.

### Enables
- A clean `0.2.0-alpha.2`, if jysf wants the fixes on crates.io.
- STAGE-014 (block hardening) then proceeds on a tree with no open review findings.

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
