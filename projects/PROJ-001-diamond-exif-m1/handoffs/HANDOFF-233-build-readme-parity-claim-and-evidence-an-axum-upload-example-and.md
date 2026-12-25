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
  id: HANDOFF-233
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-25
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-083

project:
  id: PROJ-001
  stage: STAGE-021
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
  status: completed
  agent: claude-sonnet-5-5
  verdict: null
  basis: agent-result
  tokens_total: 213284
  estimated_usd: null
  duration_minutes: 40
  branch: spec/readme-examples
  pr: "jysf/diamond-exif#131"
  completed_at: 2026-12-25
  notes: "From the final task-notification usage: 213284 subagent tokens, 2380042 ms (39.7 min, rounded up to 40)."
  synced_at: 2026-12-25
---

# HANDOFF-233: README parity claim and evidence, an axum upload example, and the README's CLI help checked (SPEC-083) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-083 to `claude-sonnet-5-5`
(implementer) for **build**. You add:
- `examples/axum_upload.rs`: a `POST /strip` server, with axum and tokio as
  **dev-dependencies only**;
- an extended `scripts/example-smoke.sh`:
  - a length witness for the existing strip check;
  - the axum smoke: a `curl` upload, a `cmp` against the library's output,
    ExifTool's check, and a 422 for a non-image;
  - a `--red-proof` mode with 5 cases;
- README sections `## Parity with ExifTool` and `## Server example`, and a
  shorter Verification bullet;
- `tests/readme_claims.rs`: 6 checks and 6 red proofs. Each red proof must
  fail its own check **and pass every other check**.

No library or CLI code changes.

Build it red, then green.

- **Branch:** `spec/readme-examples`, from `origin/main` `1d28d177` plus the
  SPEC-083 design and the cycle advance.
- **Draft PR:** jysf/diamond-exif#131, already open. Every push runs CI on
  Linux, macOS and Windows. Do not open another PR, and do not mark it
  ready.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-083-readme-parity-claim-and-evidence-an-axum-upload-example-and.md`.
     Its "Measured at design" and "The rule" are binding;
  3. `README.md`, and the README checks in `tests/release_layout.rs`
     (`changelog_and_readme_carry_the_release`, `readme_problems`) and in
     `tests/fuzz_layout.rs` (search for `read("README.md")`);
  4. `scripts/example-smoke.sh` and `tests/ci_layout.rs` (the red-proof
     style);
  5. `examples/strip_corpus.rs` (its `--emit` and summary lines), and
     `src/write/mod.rs` for `sanitize` and `StripError`.

## Work order

1. **Red.** Add `tests/readme_claims.rs` with its checks and red proofs, and
   the `--red-proof` mode of the smoke. Checks 2–6 and the axum red-proof
   cases fail today. Commit that alone as red, and show the failing names.
2. **The example.** Add the dev-dependencies, exactly as the spec measured
   them, and `examples/axum_upload.rs`. Show AC1 by hand: serve on port 0,
   `curl` the seed, `cmp` the result, a non-image gives 422, and a body
   over 32 MiB gives 413. Build it with `cargo +1.90.0 build --example axum_upload`.
3. **The smoke.** Add the length witness and the axum smoke, then run
   `just example-smoke` and `just example-smoke-red-proof`.
4. **The README.**
   - Write the parity section from what the tests assert. **Cut any
     sentence of the claim that has no test to cite.**
   - Then write the server section, and shorten the Verification bullet.
   - Keep every needle that `release_layout` and `fuzz_layout` read.
   - Run `cargo test --test readme_claims --test release_layout --test fuzz_layout --test ci_layout`.
5. **Docs.** The CHANGELOG and the toolchain brief.
6. **Push, then read CI once.** After pushing, wait with **one** background
   `gh run watch <run-id> --exit-status`, finding the id with
   `gh run list --branch spec/readme-examples --limit 1`. Do not poll. If a
   job fails, read `gh run view <id> --log-failed`, fix, push and wait
   again.
7. **Full suite and gates** (AC4, AC5), on the commit you hand back. Rerun
   the full suite after your last code change.

## Stop and report

Stop and report, rather than working around it, if:
- the dependencies resolve to a set that fails `cargo +1.90.0` or
  `cargo deny check licenses`, or that puts any crate in
  `cargo tree -e normal,build -p exif-core`;
- a test the parity table would cite does not assert what the claim says;
- a fix seems to need any library or CLI change, `unsafe`, or `#[allow]`
  outside test code;
- a README needle that an existing test reads cannot stay without the README
  saying something false;
- three CI rounds have not made the PR green.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0` for tests, with `~/.cargo/bin` first in
  PATH.
  - Stable is 1.101.0 (`cargo +stable`), and the `x86_64-pc-windows-msvc`
    target is installed for it.
  - `cargo-deny` 0.19.9 is installed.
  - macOS has no `timeout`: the smoke's `limited` helper already falls back
    to perl's `alarm`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put a
  time limit on every call.
- **The smoke's server is your process.** Stop it with a `trap`, by its PID.
  Never kill a process you did not start, and leave none running.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec083-build/`. Never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Do not touch `docs/USAGE.md`. Never merge,
  mark the PR ready, or enable auto-merge.
- The full suite takes about 12 minutes, so run it in the background. **The
  last full-suite run must be on the exact commit you hand back.** If you
  commit after it (even the handback), say so and say what that commit
  changes.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

- An Actix or Workers example.
- A real-camera corpus.
- `docs/USAGE.md`.
- Any library or CLI change.
- The 24 h fuzz gate.
- `scripts/no-sys-crates.sh`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#131"` and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section below:
   - the commits;
   - AC evidence for AC1–AC5, including the last CI run's id, its commit,
     and each test job's result and duration;
   - the smoke's 5 red proofs and the guard's 6, with the check each one
     trips;
   - the parity table's rows;
   - the gates, naming the commit the full suite ran on;
   - deviations from the spec;
   - the reflection.
3. Run `just advance-cycle SPEC-083 verify`, tick the build line of the
   spec's timeline, commit, and push the branch.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** spec/readme-examples, jysf/diamond-exif#131 (draft, not marked ready)
- **Completed at:** 2026-12-25
- **All acceptance criteria met?** yes
- **Commits:** `6931b117` red (tests/readme_claims.rs, smoke `--red-proof`); `92d9cd76` example and dev-dependencies; `fe90a46f` smoke, README, CI, CHANGELOG, toolchain brief. The handback commit after these changes only this handoff and the spec's cycle and timeline.
- **AC1:** by hand, port 0: seed upload 200 `application/octet-stream`, `cmp` identical to `strip_corpus --emit ec3a488f all_pii`; `not an image` gives 422 (`not a JPEG, TIFF, PNG or WebP`); 32 MiB + 1 byte gives 413; `cargo +1.90.0 build --example axum_upload` builds. Lock: 42 packages.
- **AC2:** `just example-smoke` prints the length witness (337 = 337 - 0), `cmp` witness, `jpg`, and `refusal: a non-image gets 422`. `just example-smoke-red-proof` passes: control passes; 1 length witness (output cut to 64 bytes), 2 exiftool check (the `none` output), 3 cmp witness (one byte shorter), 4 cmp witness (one byte flipped), 5 refusal check (status 200). CI run 51833953151 on `fe90a46f` is green: example-smoke 41 s; test (Linux) 29m09s; test (macOS) 27m13s; clippy and test (Windows) 14m32s; MSRV (1.90.0) 13m34s. The Process run 51833953221 also succeeded.
- **AC3:** `cargo test --test readme_claims`: 12 passed. Each red proof fails its own check and passes the other five (`require_only` asserts both): 1 `[help]` (`[default: 256M]` to `128M`), 2 `[rows]` (row citing `tests/no_such_oracle.rs`), 3 `[coverage]` (every row citing the first oracle file, `audit_heic_oracle`, removed), 4 `[pin]` (`ExifTool 13.55` to `13.54`), 5 `[synthetic]` (word replaced), 6 `[example]` (`// edited` on the `use exif_core::{sanitize, ...}` line of the rust block).
- **Evidence table rows (19):** metadata_oracle; jpeg_oracle; png_oracle + webp_oracle; heic_oracle + heic_items_oracle + heic_udta_oracle; inventory_oracle (204 distinct JPEG and TIFF of 289 inputs, 377 distinct PNG and WebP of 638); audit_oracle; audit_png_webp_oracle; audit_heic_oracle; c2pa_oracle; budget_oracle; strip_oracle; strip_tiff_oracle; passthrough_oracle; strip_png_webp_oracle (174 fixtures); strip_png_live + strip_webp_live; strip_png_sweep_live + strip_webp_sweep_live; exif_block_oracle + exif_block_live + exif_block_policy_live; exif_block_sweep_live + exif_block_order_sweep_live; the four mutation oracles (`just mutation-oracle`); real_shapes.
- **AC4:** `cargo tree -e normal,build -p exif-core` prints only `exif-core`; `just sys-check`, `just deny` (`licenses ok`), `just api-check` pass; `fuzz/Cargo.lock` unchanged; release_layout, fuzz_layout, ci_layout pass.
- **AC5:** full suite `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` (1.90.0, macOS) on commit `fe90a46f`: 2510 passed (2498 + 12 new), 0 failed, 0 SKIP lines, 35 ignored. `just lint`, `cargo +stable clippy --all-targets --all-features -- -D warnings` (also `--target x86_64-pc-windows-msvc`) and `cargo +1.90.0 fmt --check` clean. `just validate` passes (84 artifacts).

### Cost self-report

- **Tokens (total):** null; the orchestrator records it
- **Estimated USD:** null
- **Duration (minutes):** null; the orchestrator records it
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - The README's old counts (183 distinct JPEG and TIFF inputs, 364 distinct PNG and WebP) are asserted by no test; `tests/inventory_oracle.rs` asserts 204 distinct of 289 (`distinct_inputs_are_counted_once_across_seed_directories`) and 377 distinct of 638 (`png_webp_corpus_counts_are_pinned`). The README states those. 174 is asserted (`ORACLE_COUNT`).
  - The table has more rows than the spec's file list: `budget_oracle`, `heic_items_oracle`, `heic_udta_oracle`, `heic_mutation_oracle`, `passthrough_oracle`, `exif_block_policy_live` also match `*_oracle.rs` and `*_live.rs`, so check 3 requires them.
  - `cited_test_runs` in the guard reads every `--test NAME`, so a `cargo test --test a --test b` cell names both.
  - The limits paragraph says a few HEIC files were written by macOS `sips` from a generated image (tests/fixtures/heic/README.md); still no camera file.
  - `tests/ci_layout.rs` now also requires `./scripts/example-smoke.sh --red-proof` in the job (the job runs it).
- **Follow-up work identified:** the stale counts in test comments (`inventory_oracle.rs` header says 180 distinct).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   The spec said to keep the counts 183 and 364, which no test asserts.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   That check 3 would pull in every `*_oracle.rs` and `*_live.rs` file, more than the spec's list.

3. **If you did this task again, what would you do differently?**
   Run `cargo fmt` before the first clippy and README block copy, so the example is formatted once.
