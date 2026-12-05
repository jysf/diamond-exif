---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-016                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: diamond-exif

created_at: 2026-12-03
shipped_at: 2026-12-04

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
  sessions:
    - tokens_total: 1495139
      estimated_usd: null
      recorded_at: 2026-12-04
      notes: "Measured by the orchestrator from transcript d1fb0ea8 (Opus 5.5), every main-loop message from 2026-12-03T16:02Z (where STAGE-015's measurement stopped) to 2026-12-05T02:27Z (the PR #89 merge check): 484 de-duplicated messages, each counted once with its largest output, sidechains excluded; input 1,096 + output 397,879 + cache_creation 1,096,164, cache reads (116,719,861) excluded, as at STAGE-015. Covers the review intake, this stage's frame, five spec designs, 24 handoffs and their routing, the orchestrator's own fixes (SPEC-044's punch list, SPEC-046 item 4, SPEC-047's go_home), five ships and this close up to the measurement, so it is a floor. The 24 build and verify subagents are in their specs' cost sessions, not here. USD left null: no Opus rate is recorded in the repo."
    - tokens_total: 188978
      estimated_usd: null
      recorded_at: 2026-12-04
      notes: "The read-only Opus triage of review findings 1-5 at 2536e9d (2026-12-03, Design Notes), the one subagent of this stage that belongs to no spec. Figure from the harness's subagent_tokens."
                                    # - tokens_total: N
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
- [x] SPEC-047 (shipped on 2026-12-04) — [M] CLI walk closed against symlink swaps (#2): a directory-relative walk (process working directory) with device/inode checks on every directory change, `O_NOFOLLOW` plus an identity check on walked file opens, deterministic hook tests and a racer regression test; DEC-011 amendment (jysf chose closing over narrowing, 2026-12-04)

**Count:** 5 shipped / 0 active / 0 pending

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

## Review Handback

jysf passed on two prompts from the same ChatGPT review (baseline `46659be`, 2026-12-02):
- **Prompt 1** (2026-12-03) named seven findings.
- **Prompt 2** (2026-12-04) restated the top three issues. Its issue 1 is finding #1, its issue 2 is finding #2, and its issue 3 is findings #3 and #4.

Each finding below says what was already fixed, what changed, how it was verified and what is still open. Every fix is on `main` (`e63de29`), with one spec per finding group and an independent verify of each spec.

**Status of each finding:**

| # | Finding | Prompts | Spec (PR) | Status |
|---|---|---|---|---|
| 1 | Preview against strip for PNG and WebP carriers | 1.1, 2.1 | SPEC-046 (#87, #88) | Fixed |
| 2 | No-follow during directory walks | 1.2, 2.2 | SPEC-047 (#89) | Fixed: race closed, not only narrowed |
| 3 | Quadratic strip bookkeeping | 1.3, 2.3 | SPEC-044 (#84) | Fixed |
| 4 | Verify copies image data | 1.4, 2.3 | SPEC-045 (#85) | Fixed |
| 5 | `output_offset` contract | 1.5 | SPEC-044 (#84) | Fixed |
| 6 | Stale `fuzz/Cargo.lock` | 1.6 | SPEC-043 (#82, #83) | Fixed |
| 7 | Strict rustdoc and stale crate docs | 1.7 | SPEC-042 (links), SPEC-043 (introduction) | Fixed |

**1. Preview against strip (SPEC-046).**
- **Already fixed:** nothing.
  - The triage reproduced the fault at `2536e9d`. The `gps-carrier-list-info` seed previewed `kept_unread` with `reliable: true` under `gps`, and `strip(Gps)` removed it.
  - PNG carriers and raw profiles had the same fault.
- **Changed:**
  - The carrier rules now live in one place, `src/policy.rs`:
    - `removes_carriers` and `removes_exif_whole`;
    - `png_chunk_rule` with `RuleBy::removed_by`.
  - Both planners, `write::verify` and the preview call them. `png::trailer_chunks` is the one framing of a PNG trailer that the audit, the planner and verify all use.
  - DEC-020's 2026-12-03 amendment is accepted and names these functions.
- **Verified:** `tests/preview_strip_parity.rs` compares each preview disposition with what `strip` actually did, for 131 inputs under 22 policies.
  - Before the fix, 1,635 of 6,379 region findings disagreed. Now none do.
  - The test also covers 218 findings from six constructed PNG trailers.
  - A pinned table of 14 rows was checked by hand against DEC-020 and DEC-021.
  - The verifier planted faults in each chunk-rule arm, and every one turned a test red.
  - Strip output is unchanged: the golden digests were not re-blessed.
- **Open:**
  - The constructed trailers include no `iCCP`-only trailer. With one, the comparison itself would catch a fault in the `iCCP` arm; today only the pinned table catches it.
  - The test's doc calls the located `tXMP` and `tIME` chunks "unlocated".
  - Both are cleanups, recorded in `stage-016-cleanups`.

**2. No-follow during directory walks (SPEC-047).**
- **Already fixed:** nothing.
  - The triage reproduced the escape: 1,947 of 2,794 racing runs read outside files.
  - The question `cli-symlink-swap-window` had accepted only the window for a file swap.
- **Changed:**
  - The walker works inside each directory, using the process working directory as its handle. It checks each directory's identity (`dev`, `ino`) when it enters it, when it returns to it and before it lists it.
  - Walked files open by relative name with `O_NOFOLLOW`. The constant is set per target: `0x100` on macOS and the BSDs, `0o400000` on Linux x86 and x86-64, `0o100000` on Linux ARM and AArch64.
  - Each open file is checked against the walk's `symlink_metadata`.
  - A new failure detail is added: `changed during the scan`.
  - Named paths are still followed, as DEC-011 part 3 says.
  - No dependency and no `unsafe` were added.
  - jysf chose to close the race rather than narrow it (2026-12-04). DEC-011's 2026-12-04 amendment is accepted, and the question is answered.
- **Verified:** two independent verifiers ran the racer against the shipped walk: 0 of 3,000 runs read an outside file, for each of the directory, ancestor and file cases. Before, the numbers were 763 and 178 of 3,000, at `1db2414`.
  - Hook tests swap at every check point (AC2 and AC3). The `cfg` test for `O_NOFOLLOW` runs on macOS and on Linux x86-64 in CI.
  - `tests/cli.rs` adds a racer regression test, `a_directory_swapped_for_a_symlink_during_the_scan_never_reads_outside_the_tree`.
  - `--json` and `--csv` output on an unchanged tree is byte-identical to `main`'s.
- **Open:** DEC-011 item 4 names the starting directory's limits:
  - an unsearchable ancestor gives `permission denied`;
  - a path over the length limit gives `i/o error`, and the run exits 3 where `main` exited 0;
  - std has no `fchdir`, so the walker goes back to the starting directory by path, with an identity check.

  Each starting-directory fault is caught by one unit test, and no `tests/cli.rs` test covers the starting directory. This is recorded in `stage-016-cleanups`.

**3 and 5. Strip bookkeeping and `output_offset` (SPEC-044).**
- **Already fixed:** PNG's lookup was already linear (a `HashSet`). Nothing else was.
- **Changed:**
  - `strip` validates a plan once and maps every patch and scrub offset with one sorted removal map.
  - The WebP planner's lookups in `flags_after` and `overlap` use a set, as PNG's do.
  - `output_offset` now returns `None` for every plan `validate` rejects, with a test per `PlanError` variant.
  - Strip does not validate twice.
- **Verified:** CPU time in release builds, from 7-run medians:

  | Input | Before | After |
  |---|---|---|
  | TIFF, 64,000 out-of-line entries | 2,152 ms | 25 ms |
  | WebP, 64,000 LIST chunks | 767 ms | 9.8 ms |
  | WebP, 64,000 XMP chunks | 1,290 ms | 7.6 ms |

  Four times the records now costs about 4.5–5.3× the time, like an untouched linear path. Before, it cost about 15×.
  - A digest over 2,334 seeds under 5 presets is unchanged, so output bytes and every record offset are the same.
- **Open:** a library caller that calls `output_offset` once per offset still does quadratic work, and the CHANGELOG says so. A public batch API (`OffsetMap`) stays a non-goal until a caller needs one.

**4. Verify copies image data (SPEC-045).**
- **Already fixed:** nothing.
- **Changed:**
  - PNG and WebP verify compare borrowed chunk bytes, in order.
  - The VP8X flag mask is applied only to a VP8X whose data has the flags byte.
- **Verified:** peak memory to strip a 50 MiB PNG or WebP fell from 211.7 MB to 106.8 MB (4.04× the input to 2.04×). For 100 MiB, it fell from 421 MB to 211.6 MB.
  - `tests/strip_memory.rs` measures the peak under `/usr/bin/time` and asserts it. Rerun at this close, it gave 2.07× on a 32 MiB input for both PNG and WebP.
  - The verifier ran the old and new comparisons side by side: about 52 million VP8X pairs, every seed under five presets, with no disagreement.
- **Open:**
  - `verify_webp` still compares the RIFF-header word, but the walk rejects a changed word first, so that comparison can never run. Removing it is a cleanup.
  - `mpf_fields` still copies the JPEG MPF embedded images (`verify.rs:807`). JPEG was outside this review.

**6. `fuzz/Cargo.lock` (SPEC-043).**
- **Already fixed:** nothing. The lock still recorded `exif-core 0.0.0` at the baseline.
- **Changed:**
  - The lock records `0.2.0-alpha.1` and is committed.
  - `just lint-fuzz` and CI read it with `--locked`, so a stale lock now fails (exit 101).
  - Sessions no longer restore the stale copy.
- **Verified:** `cargo check --locked --manifest-path fuzz/Cargo.toml --all-targets` passes.
  - A layout test guards the `--locked` flag in CI and in the recipe.
- **Open:** the layout test still accepts five unusual spellings, R1–R5. They are accepted in writing; see `fuzz-locked-text-guard-residuals`.

**7. Rustdoc and crate docs (SPEC-042, SPEC-043).**
- **Already fixed:** SPEC-042 (`c6b5cf4`, after the baseline, released as `0.2.0-alpha.1`) fixed the three links:
  - the ambiguous `write` in `src/lib.rs`;
  - `ContainerKind::strippable` in `src/audit/preview.rs`;
  - the private `csv::HEADER` in `src/report/mod.rs`.

  It also added a `just doc` CI job with warnings denied.
- **Changed:** SPEC-043 rewrote the crate introduction to say, for each container, what is read, audited and stripped. PNG and WebP are audited.
- **Verified:** `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` passes with and without `--lib`.
- **Open:** nothing.

**Gates.**
- On `5867afd`, the last code commit (`e63de29` adds only docs):
  - fmt and Clippy for both Cargo graphs;
  - Clippy on the latest stable (1.100.1);
  - the Rust 1.90 check;
  - `cargo doc` with warnings denied;
  - `cargo deny`;
  - the forbid-unsafe re-check.
- The full suite with ExifTool 13.55 required and the CLI file-system tests required: 1,774 passed, 0 failed, 26 ignored, no skips.
- CI passed 28 of 28 checks.

**The two tests the reviewer's sandbox blocked** were rerun at this close on macOS (Rust 1.90.0, release, `DIAMOND_EXIF_REQUIRE_CLI_FS=1`), and both pass:
- `fifo_is_reported_and_never_opened` binds a Unix socket.
- `non_image_is_not_read_whole` measures with `/usr/bin/time -l`: the peak over two 2 GiB non-images was 1 MB.
- The two `/usr/bin/time` tests in `tests/strip_memory.rs` pass too.

## Stage-Level Reflection

- **Did we deliver the outcome in "What This Stage Is"?** Yes. Every finding still open at the baseline is fixed on `main`, with a regression test shown red first, and every success criterion is met. One criterion was beaten:
  - **#2:** the race is closed, not narrowed. That is 0 of 3,000 runs in every case, against "might still do so rarely in the documented window".
  - **#1:** none of the 6,379 findings now differs between the preview and strip, nor do any of the 218 constructed ones.
  - **#3:** before and after times are measured; 4N costs about 4.5–5.3× N.
  - **#4:** peak memory is 2.04× the input.
  - **#5:** there is a test per `PlanError` variant.
  - **#6 and #7:** the locked check passes, and `cargo doc -D warnings` passes.
  - **Gates:** all pass, and the two sandbox-blocked tests pass here.
- **How many specs did it actually take?** 5 of 5 planned.
  - **Sizes:** XS, S, S, S, M expected; S, S, S, S, L actual. SPEC-043 and SPEC-047 each ran one size up.
  - **Spec cost:** 4,033,709 tokens against 2,200,000 estimated (1.83×).
  - **Verify rounds:** 12 across the 5 specs (3, 1, 2, 2, 4). SPEC-044 needed only one verify: its punch list was three wording items, with nothing wrong in the code.
  - **Orchestration:** 1,684,117 tokens (the main loop is a floor), so the stage cost 5,717,826 in all.
  - Two specs took most of the overrun:
    - SPEC-043 cost 770,807 against 250,000, from open-ended rounds on a text guard.
    - SPEC-047 cost 1,470,568 against 600,000, as verify found the starting directory's cases one at a time.
- **How many outlines survived unchanged?** Not framed with `just frame-stage`; n/a.
- **What changed between starting and shipping?** Finding #2's goal went from narrowing the race to closing it.
  - jysf chose, on 2026-12-04, a walk inside each directory using the process working directory, once the design showed it closes the directory window on macOS without `/proc` or `unsafe`.
  - The first bullet of `explicitly_does_not` and #2's criterion still state the earlier plan, and are kept as written then.
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - Every guard over a classification names its classes and shows an input reaching each one. This is signal `fuzz-guard-needs-seeds-for-every-class`, codified at this close, N=3. Its third occurrence was SPEC-046: no seed held a PNG trailer chunk of the kind a copied rule handled, so the parity test passed over that copy. AGENTS.md §15 "During design" now says so.
  - A design must list the states it introduces: signal `design-must-tabulate-the-state-it-introduces`, new from SPEC-047, on watch at N=1.
- **Signals dispositioned at this close?** All eight stage-close signals were walked, plus the cleanup signal this close adds:
  - **Codified:** `fuzz-guard-needs-seeds-for-every-class`, at N=3, by jysf.
  - **Now N=2, still watch:** `check-then-open-needs-a-safe-open`. Its second occurrence is review #2, the same check-then-open escape, this time through a directory.
  - **Still watch:**
    - `equality-guard-plants-must-vary-in-kind` (N=1);
    - `hand-typed-mirrors-of-a-decision-table-drift` (N=1);
    - `text-guards-over-config-invite-open-ended-mutant-rounds` (N=1; SPEC-044 was a good data point, since its design named the guard set and it needed one verify);
    - `design-must-tabulate-the-state-it-introduces` (N=1).
  - **Dropped:** `fuzz-locked-text-guard-residuals`. jysf accepted R1–R5 in writing: cargo's own `--locked` failure is the real protection. The optional XS fix for R4/R5 is listed in `stage-016-cleanups`.
  - **New:** `stage-016-cleanups` (process-debt), decided at project close. It holds the small follow-ups below.
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - **SPEC-045:** claims of an "equivalent mutant" need a written argument that verify checks. The PNG length-check mutant was reachable. This is not counted toward any signal yet; it is recorded in `equality-guard-plants-must-vary-in-kind`'s notes as a related data point.
  - **SPEC-044:** state a scaling bound as a median over several runs, against a linear path measured in the same runs. This is a one-off and not recorded as a signal.
- **Follow-up work.**
  - No new stage or spec comes out of this review.
  - STAGE-014 (block hardening) is next, as planned.
  - Publishing these fixes as `0.2.0-alpha.2` needs its own release spec, if jysf wants them on crates.io.
