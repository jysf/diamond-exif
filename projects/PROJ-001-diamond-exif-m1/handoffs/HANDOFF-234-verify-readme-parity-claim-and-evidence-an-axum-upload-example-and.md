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
  id: HANDOFF-234
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-25
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/readme-examples
  pr: "jysf/diamond-exif#131"
  completed_at: 2026-12-25         # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are null: the verifier has no meter of its own; the orchestrator records both from the agent result"  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-234: README parity claim and evidence, an axum upload example, and the README's CLI help checked (SPEC-083) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-083 to `claude-opus-5-5`
(verifier) for **verify**. You did not build this. Review it cold, and
return exactly one verdict: ✅ APPROVED (at a commit SHA), ⚠ PUNCH LIST, or
❌ REJECTED.

- **Branch:** `spec/readme-examples`, draft PR jysf/diamond-exif#131. The
  build is commits `6931b117`..`215d579e`. `fe90a46f` is the last code
  commit, and CI run 51833953151 ran on it.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-083-readme-parity-claim-and-evidence-an-axum-upload-example-and.md`;
  3. the build handoff and its handback,
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-233-*.md`. Treat
     its claims as claims to check;
  4. `git diff 4b7d15ba..215d579e`.

## What to check

1. **The parity claim is true, sentence by sentence.** This is the spec's
   main risk. For every sentence of `## Parity with ExifTool` and every row
   of its table:
   - open the cited test file, and find the assertion that backs the
     sentence;
   - flag any sentence that claims more than the tests assert: a format,
     a comparison or a count with no assertion behind it;
   - **the counts:** the builder replaced the README's 183 and 364 with 204
     of 289 and 377 of 638, saying no test asserted the old ones. Confirm
     which numbers `tests/inventory_oracle.rs` asserts, and that the 174 is
     asserted too;
   - **the limits:** the README now says a few HEIC fixtures were written
     by macOS `sips` from a generated image. Confirm this from the
     fixtures' provenance (their generator, records or specs). If you
     cannot, it is a punch-list item;
   - the residuals from the old Verification bullet (C2PA kept, XMP GPS
     composite, carriers removed) are all still stated.
2. **The guard (`tests/readme_claims.rs`).**
   - Run it: 12 tests.
   - For each of the 6 red proofs, confirm the mutation happens and the
     test asserts both halves: its own check fails, and the other five
     pass.
   - Read each check for a way to pass vacuously, such as a help block
     that is not found, an empty table, or a `*_live.rs` glob matching
     nothing.
   - Confirm the coverage check really lists every `tests/*_oracle.rs` and
     `tests/*_live.rs`. Compare it with `ls tests/`.
3. **The example (AC1).**
   - Run it on port 0 yourself.
   - `curl` the seed `fuzz/seeds/audit/audit-full-house-jpeg`, and `cmp`
     the response with `strip_corpus --emit <hash> all_pii`.
   - Confirm that a non-image gives 422, and that a body over 32 MiB gives
     413.
   - Read it for `unwrap` on request data.
   - Confirm it builds on `cargo +1.90.0`.
   - Stop your server by its PID.
4. **The smoke (AC2).**
   - Run `just example-smoke` and `just example-smoke-red-proof`.
   - Confirm the length witness reads `bytes_removed` from the run rather
     than assuming 0.
   - Confirm the server is stopped on every exit path, failures included.
   - Confirm every curl and ExifTool call has a time limit.
   - Break the real smoke once yourself, for example by having the server
     return `none`, in a scratch copy, and show that it fails.
5. **Nothing else moved (AC4).**
   - `cargo tree -e normal,build -p exif-core` lists only exif-core.
   - `[dependencies]` is unchanged.
   - `just sys-check`, `just deny` and `just api-check` pass.
   - `fuzz/Cargo.lock` and `docs/USAGE.md` are unchanged.
   - No library or CLI source changed.
6. **CI (AC5).** Read run 51833953151. Confirm that `test`, `test-macos`,
   `test-windows`, `msrv` and `example-smoke` passed, and that the
   `example-smoke` log shows the axum lines. Use `gh run view`, and do not
   poll.
7. **Gates.**
   - `just lint`;
   - `cargo +stable clippy --all-targets --all-features -- -D warnings`,
     and the same with `--target x86_64-pc-windows-msvc`;
   - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`;
   - `just validate`;
   - `cargo test --test readme_claims --test release_layout --test fuzz_layout --test ci_layout`.

   You need not rerun the full suite unless something you find puts the
   builder's run in doubt.
8. **Decision drift:** `just decisions-audit --changed`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0` for tests, with `~/.cargo/bin` first in
  PATH. Stable is 1.101.0, with the Windows target installed. macOS has no
  `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put a
  time limit on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  with absolute paths. Scratch files go in
  `/private/tmp/claude-501/spec083-verify/`. Never `cd` to the main
  repository.
- **Change no code.** You may commit only this handoff's handback.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified.
- Never kill a process you did not start, and leave none running.
- Never merge or mark the PR ready.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Out of Scope

- An Actix or Workers example, a real-camera corpus, `docs/USAGE.md`, and
  the 24 h fuzz gate.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `verdict`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#131"` and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section:
   - the verdict and the commit it applies to;
   - the evidence for each check above;
   - for a punch list, each item with its file, line and the fix it needs;
   - the reflection.
3. Commit the handoff and push the branch. Do not advance the spec's
   cycle; the orchestrator does that.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/readme-examples`, jysf/diamond-exif#131 (draft; not marked ready, not merged)
- **Completed at:** 2026-12-25
- **All acceptance criteria met?** AC1, AC2, AC4 and AC5 yes. AC3 has two gaps, listed below: one count the tests do not assert directly, and one claim sentence that says more than the tests check.
- **For `verify`:** ⚠ PUNCH LIST, at `e78cb702` (the last code commit is `fe90a46f`; nothing under `src/`, `examples/`, `scripts/`, `tests/`, `README.md`, `Cargo.*`, `app.just` or `.github/` changed after it).

#### Punch list

1. **`tests/strip_png_webp_oracle.rs`, lines 671-673. No test asserts the README's "174 oracle fixtures".** `i3_shapes::ORACLE_COUNT` is a constant (`tests/support/i3_shapes.rs:46`). `assert_eq!(core_pairs, i3_records::DESIGN_PAIRS)` compares two constants (174 × 2 against 348), so it holds whatever the fixtures are. The number is true: in a scratch copy, counting the fixtures where `is_core` is true gives 174. The handback's line "174 is asserted (`ORACLE_COUNT`)" is wrong, though. **Fix:** before the `core_pairs` line, add `assert_eq!(fixtures().iter().filter(|f| is_core(&f.name)).count(), i3_shapes::ORACLE_COUNT, "core oracle fixtures");`. The other way out is to drop "174" from the README row (`README.md` line 51).
2. **`README.md` line 32, the claim's second sentence, says more than the tests check.** The claim's first two sentences read: reads, inventory, category findings and strip output "are compared ... for JPEG, TIFF and DNG, PNG, WebP and, for reads and audit only, HEIC". Read naturally, that says JPEG, TIFF and DNG category findings are compared with ExifTool. No test does that. Category presence is compared only for PNG and WebP (`audit_png_webp_oracle.rs`) and for HEIC (`audit_heic_oracle.rs`). For TIFF the only audit comparison is the DEC-008 tag names (`audit_oracle.rs`), and for JPEG it is the `c2pa` naming (`c2pa_oracle.rs`). **Fix:** say which comparison covers which format, for example: "Reads and the tag inventory are compared for JPEG, TIFF, PNG and WebP, and reads also for HEIC; audit category presence for PNG, WebP and HEIC; strip output for JPEG, TIFF and DNG, PNG and WebP. The table names the test for each." Then `cargo test --test readme_claims` must still pass (12).

#### Evidence, check by check

1. **The parity claim, sentence by sentence** (README lines 30-61; every cited file opened):
   - **Claim, sentence 1** ("compared with ExifTool 13.55 ... the committed records were taken with it"): `ci.yml:64` `EXIFTOOL_VERSION: "13.55"`. Every version stamp under `tests/oracle-fixtures/` is 13.55: 1,126 matches, no other value. `budget_oracle.rs` asserts `rec.version == "13.55"`.
   - **Claim, sentence 2:** punch item 2.
   - **Claim, sentence 3** (a pinned difference fails when it goes stale or when a new one appears): checked in the files that have a pin table:
     - `jpeg_oracle`, `png_oracle` and `webp_oracle`: `a_divergence_that_stops_being_one_fails`;
     - `inventory_oracle`: the same, and `a_png_webp_divergence_that_stops_being_one_fails`;
     - `strip_png_webp_oracle`: `unpinned`/`stale` are asserted empty, as is "pinned for no fixture";
     - `audit_oracle`: `recorded_differences_are_exactly_these_rows`;
     - `audit_png_webp_oracle` and `audit_heic_oracle`: lists "exactly the observed differences";
     - `metadata_oracle`: its only TIFF divergence is the not-run `two-hop-cycle`, which is checked so that it "cannot go stale unnoticed" (line 181).
   - **Claim, sentence 4** (ExifTool is a separate process, never linked): the tests spawn it through `tests/support/tools.rs`, and `cargo tree -e normal,build` shows exif-core alone.
   - **The table rows** (20). Each row's wording matches what its file asserts:
     - metadata: TIFF fixtures and `tiff_ifd` seeds, field by field;
     - jpeg: fixtures and `jpeg_segments` seeds;
     - png and webp: the 20 selectors, plus XMP and ICC presence on the fixtures;
     - the three HEIC files: items, the split join, and udta "counted, nothing decoded";
     - audit_oracle: DEC-008 names;
     - audit_png_webp and audit_heic: category presence, and READS_MORE is never clean;
     - c2pa: 55 fixtures, `FIXTURES: [Row; 55]`, which the compiler checks;
     - budget: it asserts `Ignoring 501 SubIFD directories` with `N_SUB = 511`, so 10 are kept;
     - strip, strip_tiff, passthrough, strip_png_webp, the live and sweep files, the three exif_block files and the two exif_block sweeps;
     - the four mutation oracles, run by `just mutation-oracle` (`app.just:156`);
     - real_shapes: synthetic rebuilds, checked against ExifTool.
   - **Counts:**
     - `inventory_oracle.rs:516` asserts 289 and `:530` asserts 204, repeated at `:1879-1880`;
     - `:2039` asserts 638 and `:2040` asserts 377;
     - nothing asserts the old 183 or 364, so replacing them was right;
     - for 174 see punch item 1.
   - **Limits, the HEIC files:** `tests/fixtures/heic/README.md` lines 3, 5 and 14. The files are `sips -s format heic` conversions of a generated 16×16 PNG and of an 1100×64 flat PNG, on macOS 26.6.2, with the metadata then written by ExifTool. Line 3 says "No camera file". No other image file is tracked outside `tests/fixtures/heic/`. The `heic_items_oracle` header's "two real files" means these `sips` files (`real-sips-bare`, `real-sips-exif-xmp`).
   - **Residuals:** all three are still stated in Limits: C2PA `caBX`/`C2PA` kept except under `Everything`, the XMP GPS `Composite:GPS*` under `Gps`/`GpsAndDevice`/`AllPii`, and carriers and every WebP `LIST` removed.
   - **"How the oracle is kept honest":**
     - `oracle-records` job: re-records, then fails on any `git status --porcelain` output under `tests/oracle-fixtures/`;
     - `DIAMOND_EXIF_REQUIRE_ORACLE: "1"` is set in `test` (ci.yml:112) and `test-macos` (:134);
     - `tests/support/read_check.rs` exists.
2. **The guard, `tests/readme_claims.rs`:**
   - 12 passed.
   - `require_only` asserts that the mutant differs from the README, that its own check fails with a `[check]` message containing the needle, and that the other five return no problems. Each red proof runs `assert_control()` first.
   - Shown red for real: in a scratch copy, with `[synthetic]` made to always pass, `red_proof_5` FAILED ("want a [synthetic] problem naming \"synthetic\", got []") and the other 11 passed.
   - Vacuous passes:
     - a help block that is not found, a missing section and an empty table each return a problem;
     - a missing example file reads as `""` and fails;
     - an empty `tests/` glob would pass `every_oracle_file_is_cited_in_the_table` on its own, but `red_proof_3` panics on "no oracle files";
     - one corner case, not a punch item: a `rust` block that holds only a blank line gives `block == ""`, which `contains` accepts.
   - Coverage: `ls tests/` gives 30 `*_oracle.rs` and `*_live.rs` files. The table cites all 30, plus `real_shapes`, and `diff` shows nothing missing.
3. **The example (AC1), run by hand** on `127.0.0.1:0`, port 63325, PID 95607:
   - the seed gives `200`, `content-type: application/octet-stream` and 337 bytes;
   - `cmp` with `strip_corpus <dir> --emit ec3a488f all_pii` shows them identical;
   - ExifTool on the response prints `jpg`;
   - `not an image` gives `422` with "not a JPEG, TIFF, PNG or WebP";
   - 32 MiB + 1 byte gives `413`, and exactly 32 MiB of zeros gives `422`, so the limit is exactly `MAX_BODY`;
   - there is no `unwrap` or `expect` on request data (the one `unwrap_or_else` is the CLI address default);
   - `cargo +1.90.0 build --release --example axum_upload` builds;
   - I stopped the server with `kill 95607` and checked it was gone.
4. **The smoke (AC2):**
   - `just example-smoke` passes. It prints `337 bytes = seed 337 - 0`, the `cmp` witness, `jpg` for the response and `422`.
   - `just example-smoke-red-proof` passes: the control passes, and cases 1-5 each fail naming their own check.
   - `removed` is read with `sed` from the run's `all_pii:` line and rejected if it is not a number.
   - The `trap 'stop_server; rm -rf ...' EXIT` is set before the server starts, and every failure goes through `die` and then `exit`. `stop_server` kills and waits on `server_pid` only. After every run, including the failing ones, `pgrep -fl axum_upload` found nothing.
   - ExifTool calls go through `limited` (30 s), and both `curl` calls have `--max-time 30`. The wait for the `listening` line is bounded at 100 × 0.1 s.
   - Broken once by me: in a scratch copy, with the server returning the unstripped body, the smoke printed "cmp witness: the response is not byte-identical ..." and "FAIL: the server's response", and exited 1.
5. **Nothing else moved (AC4):**
   - `cargo tree -e normal,build -p exif-core` prints only `exif-core`;
   - the Cargo.toml diff only adds `[dev-dependencies]` (axum, tokio), and `[dependencies]` is unchanged;
   - the lock has 42 packages, and `windows-sys 0.61.2` is the only `-sys` name;
   - `just sys-check` is ok (1 crate), `just deny` prints `licenses ok`, and `just api-check` reports that the 1,481-line snapshot matches;
   - `git diff 4b7d15ba..HEAD` shows no change to `src/`, `fuzz/` (`Cargo.lock` included) or `docs/USAGE.md`.
6. **CI (AC5):**
   - run 51833953151, on head `fe90a46f`, is completed and success, with all 33 jobs successful;
   - that includes test (Linux), test (macOS), clippy and test (Windows), MSRV (1.90.0) and the example smoke;
   - the `example-smoke` log shows the length witness, the `cmp` witness, `check (server response): jpg`, `refusal: a non-image gets 422`, `example-smoke: ok`, the five red proofs and `example-smoke --red-proof: ok`.
7. **Gates:**
   - `just lint` exits 0;
   - `cargo +stable clippy --all-targets --all-features -- -D warnings` exits 0, and so does the same with `--target x86_64-pc-windows-msvc`;
   - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` exits 0;
   - `just validate` passes on 84 artifacts;
   - `cargo test --test readme_claims --test release_layout --test fuzz_layout --test ci_layout` passes 12 + 15 + 117 + 43.
   - I did not rerun the full suite. Nothing above casts doubt on the builder's 2,510.
8. **Decision drift:** `just decisions-audit --changed` gives advisories only: DEC-001, DEC-004, DEC-007, DEC-016 and DEC-024 (falling back to `origin/main...HEAD`), and DEC-028. I re-read DEC-028: no new toolchain form, and `ci_layout` passes. No DEC is needed. Dev-dependencies change no released artefact.

### Cost self-report

- **Tokens (total):** null. The verifier has no meter of its own; the orchestrator records it from the agent result.
- **Estimated USD:** null
- **Duration (minutes):** null. The orchestrator records it.
- **Source of the number:** harness report (the orchestrator's agent result)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none beyond those in HANDOFF-233. Its 204/289 and 377/638 counts are confirmed, and so is its six-file extension of the table, which check 3 requires. Its "174 is asserted" is not: see punch item 1.
- **Follow-up work identified:**
  - the stale "249 inputs, 180 distinct" in the `tests/inventory_oracle.rs` header (line 7) and at line 1746, which HANDOFF-233 also noted;
  - optionally, make `[example]` reject an empty `rust` block.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Only "the 174 is asserted". `ORACLE_COUNT` looks like an assertion and is not one, so I had to measure it with a scratch probe.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — A rule for counts in the README: a count must equal a computed value in an `assert_eq!`. Comparing two constants does not count.

3. **If you did this task again, what would you do differently?**
   — I would first map each format to the comparisons that cover it, straight from the test files, and then read the claim against that map. The overclaim in sentence 2 is in how the sentences combine, not in any one row.
