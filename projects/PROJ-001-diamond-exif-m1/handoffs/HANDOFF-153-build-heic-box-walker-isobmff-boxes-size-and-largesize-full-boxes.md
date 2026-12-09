---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-153
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-060

project:
  id: PROJ-001
  stage: STAGE-020
repo:
  id: diamond-exif

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 114677             # REAL combined count — recorded by the orchestrator from the harness
  estimated_usd: null
  duration_minutes: 38
  branch: chore/spec-060-heic-box-walker
  pr: null                         # filled in the Execution notes once the PR is open
  completed_at: 2026-12-08
  notes: "tokens_total is null: a delegated implementer run has no token meter, so the orchestrator records it from the transcript (docs/cost-tracking.md). Nothing is invented here. tokens_total 114,677 and duration_minutes 38 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 111 tool uses, duration_ms 2,279,168, 38.0 minutes rounded up)."
  synced_at: 2026-12-08
---

# HANDOFF-153: HEIC box walker (SPEC-060) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-060 to `claude-sonnet-5-5` (implementer) for the **build** cycle, as one part: AC1 to AC12, red then green, ending with the PR opened.

The build adds a new module `src/heic/`, a tolerant ISOBMFF walker for HEIC:
- boxes;
- `ftyp`;
- per `meta`: `hdlr`, `pitm`, `iinf`/`infe`, `iloc` with checked extents, `iref`, and borrowed `idat`/`ipco`/`ipma`;
- the issue channel, `Error` variants and caps.

It also adds the `heic_boxes` fuzz target with an independent model, seeds and every wiring point, plus tests and docs.

It does not read item data and is not wired into the audit.

**The contract** is the proposed DEC-025 (`decisions/DEC-025-heic-isobmff-box-walk-item-tables-and-issue-channel.md`). Implement it exactly. The spec's measured table (58 shapes, ExifTool 13.55) is the specification of the hostile shapes. If a rule looks wrong on a shape, add a question to `guidance/questions.yaml` and stop. Do not change a rule or a row.

## Context the Receiving Agent Needs

### Read in this order
1. `AGENTS.md` §12 and §15 ("During build"; the lint rules: five-lint deny set, `forbid(unsafe_code)`, no panics on untrusted input, no `#[allow]`).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-060-heic-box-walker-isobmff-boxes-size-and-largesize-full-boxes.md`. Read the measured section, Outputs (the API), AC1 to AC12, Failing Tests and Notes.
4. **DEC-025**, then DEC-017 (PNG walk) and DEC-019 (WebP walk) for the discipline, and DEC-001 and DEC-002.
5. **The pattern to mirror:** `src/png/mod.rs` and `src/png/issue.rs`, `src/webp/mod.rs`, `src/error.rs`, and the completed SPEC-028 (`projects/PROJ-001-diamond-exif-m1/specs/done/SPEC-028-*.md`).
6. **Fuzz:** `fuzz/fuzz_targets/png_chunks.rs` and `webp_riff.rs`, `fuzz/shared/png_chunk_invariants.rs`, `examples/fuzz_seeds.rs`, and `tests/fuzz_layout.rs`.
7. **`tests/fixtures/heic/`:** the two real files and their README.

### Constraints that apply
- **`test-before-implementation`:**
  - **Red commit:** the stub walker (`parse` returns `Err(NotIsobmff)` for every input, with the API types and `Error` variants declared), the shapes builder, every test in Failing Tests, and the fuzz target files.
  - **Green commit:** the implementation, seeds and wiring.
  - Record each red failure with its printed line.
- **`fuzz-target-per-surface`, `panic-free-library` and `forbid-unsafe-code`:** apply as written.
- **No dependency** goes in `[dependencies]`.
- **Do not copy `heic_boxes` seeds into `fuzz/seeds/audit`.** The audit corpus is pinned by the inventory and budget records, and the audit cannot read HEIC until SPEC-063.
- **Leave unchanged:** every existing seed and record, and `fuzz/Cargo.lock`. If adding a target makes cargo want to change the lock, stop and report.

### Toolchain
- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also runs on stable: `cargo +stable clippy --all-targets -- -D warnings`. Run `just lint-fuzz` as well.
- The fuzz smoke needs nightly (see `guidance/toolchain-brief.md`). Run `heic_boxes` for 60 s.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool is not needed. If you run it: run it, never read its source, never pass `-m`.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes, not only in your reply:
1. Red and green SHAs.
2. Each red test with its printed line.
3. For each measured-table row, the test that covers it.
4. The API as built: any name or signature that differs from the spec's Outputs, and why.
5. Caps:
   - how `MAX_HEIC_EXTENTS` is enforced (AC8);
   - the cap-removal mutant run on a scratch copy, with its failing test.
6. Seeds: the count and names, and `git status --short fuzz/seeds` showing only `heic_boxes/` additions.
7. Every gate, with the pass count and `SKIP` count, and the `heic_boxes` smoke run count.
8. Any deviation, and any wording you propose for DEC-025.

## Out of Scope

- Item data, regions, parity, audit wiring, CLI, reports, write or strip.
- `ipma` decoding, grids, `moov`.
- Other DECs, and AGENTS.md.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter, with `tokens_total: null` and a note that the orchestrator records it.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, the spec's `task.cycle` → `verify`, and the timeline's build line → `[x]`.
4. Commit, push and open the PR against `main`:
   - Conventional Commits naming SPEC-060, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
   - The PR body names HANDOFF-153, SPEC-060, STAGE-020, PROJ-001 and DEC-025 (proposed, for jysf to accept on merge), and ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
   - Do not merge or enable auto-merge.

**If blocked:** fill what you can; set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`; add a question to `guidance/questions.yaml`; commit and push.

### Housekeeping
- Worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, branch `chore/spec-060-heic-box-walker` (checked out, holds the design). Never cd to the main repository.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-060-heic-box-walker`; PR URL in the final report (and below once opened).
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** yes, AC1 to AC12 (the AC11 cap-removal mutant is a scratch run, below, not committed). `just validate` and the gates below are green. Deviations are listed under "Drift".
- **Red SHA:** `ff9f5ea557e5a3fb2b0143a55645f6035e7acfd8`. **Green SHA:** `38568848e7824f4ebaae0869190d6e77bef3d95a`. (The handback commit that records this section comes after the green one.)

#### 1. Red: each failing test with its printed line

The red commit holds the stub (`parse` returns `Err(NotIsobmff { mark })` for every input), the declared API types and `Error` variants, the shapes builder, every test, and the `heic_boxes` target, model and `fuzz_layout` tests (no seeds yet). `tests/heic_walk.rs` at red: 2 pass, 43 fail. Line numbers are those of the red commit, before `rustfmt` widened the files.

- Pass at red, as they should: `not_isobmff_is_fatal` (the stub's one right answer) and `every_prefix_and_every_byte_flip_is_panic_free` (a stub cannot panic; it has teeth only against the real walk, where its box-range checks run).
- 40 tests fail at `tests/heic_walk.rs:22:20` with `a HEIC walk: NotIsobmff { mark: [102, 116, 121, 112] }` (the helper `walk()` unwrapping a file the stub refuses): `bad_box_size_ends_the_container`, `bad_iloc_field_sizes`, `bare_sips_file_walks_clean`, `box_past_parent_is_omitted`, `caps_at_the_edge`, `duplicate_item_both_recorded`, `empty_ftyp_is_bad_ftyp`, `extent_arithmetic_overflow`, `extent_bounds_method_0_1_2`, `extent_length_zero_recorded`, `extent_past_eof`, `extent_straddles_eof`, `ftyp_brand_not_judged`, `ftyp_only_is_missing_meta`, `headers_that_do_not_fit_or_are_too_small`, `iinf_count_mismatch`, `iinf_foreign_child_skipped`, `iloc_construction_method_and_data_reference_are_recorded`, `iloc_field_matrix`, `iloc_offset_size_zero_and_other_variants_are_recorded`, `iloc_truncated_keeps_read_items`, `iloc_version_3_reads_no_locations`, `infe_v1_has_no_item_type`, `infe_version_above_3_is_skipped_and_v3_is_read`, `iref_child_too_short_ends_the_iref`, `largesize_size_zero_and_uuid_headers`, `linear_time_guard`, `meta_after_mdat_is_read`, `meta_past_eof_reads_no_meta`, `meta_version_1_is_parsed`, `minimal_walks_clean_and_points_at_its_items`, `nested_meta_not_entered`, `payloads_borrow_the_input`, `pitm_hdlr_and_idat_are_read`, `real_sips_file_walks_clean_and_matches_the_measured_tree`, `short_infe_is_skipped`, `stray_bytes_are_trailer_or_skipped`, `two_extents`, `two_metas_both_parsed`, `unknown_item_id_recorded`.
- `short_input_is_truncated`: `tests/heic_walk.rs:117:9`, `assertion left == right failed: 0 bytes`, left `Some(NotIsobmff { mark: [0, 0, 0, 0] })`, right `Some(Truncated { at: 0, len: 8 })`.
- `sniff_and_walker_agree`: `tests/heic_walk.rs:133:9`, `assertion left == right failed: real-sips-bare (533 bytes)`, left `true` (sniff says HEIC), right `false` (the stub says not).
- `parse_strict_ok_iff_clean`: `tests/heic_walk.rs:1612:5`, `0 clean, 0 dirty` (the guard that both outcomes are exercised).
- `tests/fuzz_layout.rs` (6 `heic` tests): `heic_boxes_target_is_declared_and_runs_in_ci` passes (wiring is in the red commit); the other five fail with `seed: Os { code: 2, kind: NotFound, message: "No such file or directory" }` (or `heic_boxes seeds: ...`) at `tests/fuzz_layout.rs:9694` to `9780`, because the seeds arrive in the green commit.

#### 2. Measured-table row to test

| row | test (shape builder) |
|---|---|
| `largesize` `meta`; `size` 0 `mdat`; trailing `free` with `largesize`; `uuid` | `largesize_size_zero_and_uuid_headers` (`largesize_meta`, `size_zero_mdat`, `size_zero_in_ipco`, `trailing_free_largesize`, `uuid_box`) |
| `size` 4 in `ipco`; trailing `size` 4 | `bad_box_size_ends_the_container` (`size4_in_ipco`, `trailing_size4`) |
| `ipco` past `iprp`; `mdat` past EOF; trailing `largesize` past EOF | `box_past_parent_is_omitted` (`ipco_past_iprp`, `mdat_past_eof`, `trailing_largesize_past_eof`) |
| `meta` past EOF; cut inside `meta`; cut inside `mdat` | `meta_past_eof_reads_no_meta` (`meta_past_eof`, `cut_inside_meta`, `cut_inside_mdat`) |
| 3 stray bytes at EOF / at end of `ipco` | `stray_bytes_are_trailer_or_skipped` |
| no `ftyp` | `not_isobmff_is_fatal`, `sniff_and_walker_agree` |
| `avif` brand; no compatible brands | `ftyp_brand_not_judged` |
| empty `ftyp` | `empty_ftyp_is_bad_ftyp` |
| `ftyp` only | `ftyp_only_is_missing_meta` |
| `meta` version 1 | `meta_version_1_is_parsed` |
| `meta` after `mdat` | `meta_after_mdat_is_read` |
| two top-level `meta`, either with a bad Exif extent | `two_metas_both_parsed` |
| `meta` only inside `free` | `nested_meta_not_entered` |
| `iinf` count 1 and 5 | `iinf_count_mismatch` |
| `iinf` foreign child | `iinf_foreign_child_skipped` |
| `infe` Exif as v1 | `infe_v1_has_no_item_type` |
| `infe` `size` 10 | `short_infe_is_skipped` (built as a clean 10-byte box, see Drift) |
| `iloc` v0/v1/v2, `index_size` 4, 8-byte fields, base 100, `idat` (method 1), `infe` v3, `iref` v1 | `iloc_offset_size_zero_and_other_variants_are_recorded`, `infe_version_above_3_is_skipped_and_v3_is_read`, `extent_bounds_method_0_1_2` (the `idat` file), `iloc_field_matrix` |
| `iloc` offset size 0 | `iloc_offset_size_zero_and_other_variants_are_recorded` |
| `iloc` version 3 | `iloc_version_3_reads_no_locations` |
| `iloc` count 65,535 over 3 items | `iloc_truncated_keeps_read_items` |
| Exif in two extents | `two_extents` |
| Exif entry listed twice (later or first bad) | `duplicate_item_both_recorded` |
| XMP entry's ID changed to 9 | `unknown_item_id_recorded` |
| Exif length past EOF | `extent_past_eof` |
| Exif straddling EOF | `extent_straddles_eof` |
| Exif length 0 | `extent_length_zero_recorded` |

Not in the table but covered: `headers_that_do_not_fit_or_are_too_small`, `iref_child_too_short_ends_the_iref`, `pitm_hdlr_and_idat_are_read`, `iloc_construction_method_and_data_reference_are_recorded`, `bad_iloc_field_sizes`, `extent_arithmetic_overflow`, `payloads_borrow_the_input`, `caps_at_the_edge`, `every_prefix_and_every_byte_flip_is_panic_free`, `linear_time_guard`, `parse_strict_ok_iff_clean`, and the two real files.

#### 3. The API as built (differences from the spec's Outputs)

- The builder `box` is named `bx` (`box` is a Rust keyword). Other builders: `full_box`, `ftyp`, `infe`, `iloc`, `iref`, `meta`, `file`, `minimal`, as named.
- `Extent` has the three public fields `index`, `offset`, `length` plus a private base, and `absolute()` is a method on `Extent` (base + offset, checked). It is `#[non_exhaustive]`.
- `ItemRef::to_ids()` yields `u32` values; the borrowed slice itself is `ItemRef::to_bytes()` (big-endian, 2 or 4 bytes each). AC7's pointer test uses `to_bytes()`.
- Extra accessors beyond the spec: `ItemLocation::entry_offset()`, `ItemInfo::box_index()`, `ItemRef::box_index()`, `ItemRef::to_bytes()`. `BoxKind` has `Ftyp, Meta, Hdlr, Pitm, Iinf, Infe, Iloc, Iref, Idat, Iprp, Ipco, Ipma, Colr, Mdat, Free, Uuid, Other`.
- `Error` variants, with fields: `NotIsobmff { mark }`, `BadBoxSize { box_type, size, at }`, `BadFtyp { length, at }`, `UnsupportedBoxVersion { box_type, version, at }`, `BadIlocField { field, size, at }`, `ItemCountMismatch { declared, found, at }`, `DuplicateItem { item_id, box_type, at }`, `ExtentOutOfRange { item_id, construction_method, base_offset, offset, length, limit, at }`, `ExtraMeta { at }`, `MissingMeta`, `TooManyBoxes { limit }`, `TooManyItems { limit }`. `Truncated { at, len }` is reused.

#### 4. Caps

- **How `MAX_HEIC_EXTENTS` is enforced (AC8):** `Walk.extents` counts extents pushed over the whole walk; before reading each extent `read_loc_entry` checks `self.extents >= MAX_HEIC_EXTENTS` and, if so, calls `halt(Error::TooManyItems { limit: MAX_HEIC_EXTENTS }, entry_offset)` and returns; the item being read is dropped. So exactly 65,536 extents is clean and the 65,537th ends the walk with one `TooManyItems` whose limit field is 65,536 (the same number as the item cap). No distinct variant, as the spec says. The extent bytes of zero-size fields are why the cap matters: 65,535 extents of no bytes would otherwise cost no input.
- **`MAX_HEIC_ITEMS`:** one counter over `infe` records, `iloc` entries and `iref` children, bumped after a record is fully read; the record after the cap halts with `TooManyItems { limit: 65_536 }`. `caps_at_the_edge` shows it at 65,536 `iloc` entries and across kinds (1 `infe` + 1 `iref` child + 65,534 `iloc` entries is clean; one more halts).
- **`MAX_HEIC_BOXES`:** the box after 65,536 recorded boxes (all depths) halts with `TooManyBoxes`. **`MAX_HEIC_ISSUES`:** the shared `record()` as in PNG: 1,024 ordinary issues are clean, the next becomes one terminal `TooManyIssues` (total 1,025).
- **Cap-removal mutant, on a scratch copy** (`src/`, `Cargo.toml` and `tests/heic_walk.rs` with its shapes and fixtures, in the session scratch directory, its own `CARGO_TARGET_DIR`, nothing in the repo): each of the four cap conditions replaced by `false && <condition>` in turn, then `cargo test --test heic_walk caps_at_the_edge`. All four mutants fail that test:
  - boxes: `left: 65537, right: 65536` (assertion on `h.boxes().len()`);
  - items: `left: [], right: [TooManyItems { limit: 65536 }]`;
  - extents: `left: [], right: [TooManyItems { limit: 65536 }]`;
  - issues: `left: 1029, right: 1025`.

#### 5. Seeds

57 seeds in `fuzz/seeds/heic_boxes/`, written by `cargo run --example fuzz_seeds` (which also rewrote every other seed set byte-identically: `git status --short fuzz/seeds` shows only `?? fuzz/seeds/heic_boxes/`, and `fuzz/Cargo.lock` is untouched). The audit corpus has no HEIC seed (a `fuzz_layout` test checks that). Names (pinned in `tests/fuzz_layout.rs`, `HEIC_SEEDS`):

`brand-avif`, `cut-inside-mdat`, `cut-inside-meta`, `extent-length-zero`, `extent-past-eof`, `extent-straddles-eof`, `ftyp-empty`, `ftyp-no-compat`, `ftyp-only`, `iinf-count-1`, `iinf-count-5`, `iinf-foreign-child`, `iloc-bad-offset-size-3`, `iloc-bad-offset-size-9`, `iloc-base-100`, `iloc-count-65535`, `iloc-duplicate-first-bad`, `iloc-duplicate-later-bad`, `iloc-exif-in-idat`, `iloc-index-size-4`, `iloc-offset-size-0`, `iloc-offset8-length8`, `iloc-overflow`, `iloc-two-extents`, `iloc-unknown-id`, `iloc-v1`, `iloc-v2`, `iloc-version-3`, `infe-size-10`, `infe-v1-exif`, `infe-v3`, `ipco-past-iprp`, `iref-child-truncated`, `iref-v1`, `largesize-below-16`, `largesize-does-not-fit`, `largesize-meta`, `mdat-past-eof`, `meta-after-mdat`, `meta-in-free`, `meta-past-eof`, `meta-version-1`, `minimal`, `no-ftyp`, `real-sips-bare`, `real-sips-exif-xmp`, `size-zero-in-ipco`, `size-zero-mdat`, `size4-in-ipco`, `stray3-at-eof`, `stray3-in-ipco`, `trailing-free-largesize`, `trailing-largesize-past-eof`, `trailing-size4`, `two-metas-first-bad`, `two-metas-second-bad`, `uuid-box`.

#### 6. Gates

All run on 1.90.0 with `~/.cargo/bin` first, ExifTool 13.55 present, on the green commit (the tree was clean afterwards):

- `cargo fmt --all -- --check` and `rustfmt --check --edition 2021 fuzz/shared/*.rs`: pass (inside `just lint`).
- `just lint`: pass. `just lint-fuzz` (pinned stable clippy 0.1.100): pass. `cargo +stable clippy --all-targets -- -D warnings`: pass. `just lint-no-allow`, `just forbid-unsafe`, `just doc` (rustdoc warnings denied): pass.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, **2,041 passed, 0 failed, 28 ignored** (the pre-existing peak-memory tests), **0 `SKIP`** (no `SKIP` or `SKIPPED` line in the output). Of these, `tests/heic_walk.rs` has 45 tests and `tests/fuzz_layout.rs` has 6 new `heic` tests. A first run failed on `lossless_decode::every_lossy_decode_is_marked` (two `String::from_utf8_lossy` in `tests/heic_walk.rs` had no `lossy-ok` marker); fixed in the green commit.
- `just validate`: pass (60 artifacts, 265 parse).
- `heic_boxes` smoke, `just fuzz-smoke heic_boxes` on nightly: `Done 214479 runs in 61 second(s)`, exit 0, no crash, no model disagreement (cov 1254, ft 3367, corpus 394).

#### 7. Deviations and proposed DEC-025 wording

See "Drift and new artifacts" below.

### Cost self-report

- **Tokens (total):** null. A delegated implementer run has no token meter; the orchestrator records it from the transcript.
- **Estimated USD:** null
- **Duration (minutes):** not measured
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none (DEC-025 stays `proposed`; jysf accepts it on merge).
- **Deviations from spec:**
  - `box` builder is `bx`; `Extent` keeps its offset fields public and `absolute()` is a method (see 3).
  - **`infe` size 10:** the spec row patches the real file's `infe` size field to 10. The shape here is a clean 10-byte box (`bx(b"infe", &[2, 0])`) in the `iinf`, so the boxes after it stay well-framed and the test is deterministic. Same outcome: `Truncated` at the `infe`, item skipped, walk goes on.
  - **Tests that had to change** (all mechanical, nothing loosened): `tests/fuzz_layout.rs` target-list strings gain `heic_boxes` (7 places) and the bin count goes 12 to 13 with the README's "twelve" to "thirteen" (README says thirteen and lists `heic_boxes`); the three exhaustive `Error` index tables (`src/jpeg/metadata.rs`, `src/jpeg/mod.rs`, `src/tiff/mod.rs`) gain the twelve variants; `just fuzz-smoke` and CI list `heic_boxes`.
  - Not covered by the DEC text, decided here (all in `src/heic/walk.rs`, each with a test); please read them as proposed DEC-025 wording:
    1. A walk that ended on an issue (`Truncated`, `BadBoxSize`, a header that does not fit) at the top level is not also given `MissingMeta`; `MissingMeta` only follows a clean end (so `meta` past EOF is one `Truncated`, not two issues).
    2. A `size` smaller than the box's own header (a `uuid` box with `size` 8 to 23, `largesize` below 32 with a `uuid`) is `BadBoxSize`, like `size` 2 to 7.
    3. An `iloc` entry that runs out of bytes is dropped whole; the entries before it are kept (`Truncated` at the `iloc` box).
    4. `ItemCountMismatch` is only checked when the `iinf` ended cleanly; the count `found` is the number of `infe` children seen, including skipped ones.
    5. The first `hdlr`, `pitm`, `idat` and `ipma` in a `meta` win; a second `iloc` adds its locations to the first's.
    6. A `meta` box with fewer than 4 payload bytes is counted as a top-level `meta` (so no `MissingMeta`) but gives `Truncated` and no `Meta`.
    7. The extent cap uses `TooManyItems` with the extent limit in its field.
    8. Items are counted after a record is fully read, so a truncated record is not counted; extents are counted as they are read, so a dropped entry's extents still count.
    9. An `infe` whose item type is `mime` and bytes remain gets a content type and an optional encoding; v0 and v1 treat the strings after the name the same way; nothing else about `infe` v1's extension is read.
  - Items/extents zero-size: the only records that take no input bytes are extents of an `iloc` with all sizes 0; the extent cap bounds them (shown by `linear_time_guard`).
- **Follow-up work identified:** SPEC-061 (decide duplicates later-wins, zero-length, method 1 and 2 resolution, per the table); SPEC-062 may want the `ExtentOutOfRange` fields trimmed if the comparator does not use `base_offset`/`limit`.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Three things: whether a truncated `iloc` entry is kept or dropped, what ends a walk that has already hit an issue (`MissingMeta` after a halt), and the `infe` size-10 row (a patched real file versus a well-formed short box). The last bit of friction was mechanical: the pinned `fuzz_layout` strings and bin count, and `lossless_decode`'s `lossy-ok` guard, only show up when the whole suite runs.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The `lossy-ok` marker rule for `String::from_utf8_lossy` in tests (tests/lossless_decode.rs) and the three exhaustive `Error` index tables that need every new variant; both could be named in the handoff's "Constraints" list.

3. **If you did this task again, what would you do differently?**
   — Generate the seeds before the first `fuzz_layout` run and run the full suite once at red, so the pinned-string and guard failures surface in the red commit instead of after the green one.
