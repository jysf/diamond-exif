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
  id: HANDOFF-103
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-042

project:
  id: PROJ-001
  stage: STAGE-015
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
  duration_minutes: 35
  branch: claude/spec-042-verify2
  pr: 78
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Verify round 2 subagent; tokens_total is null because the verifier cannot read its own harness count, and the orchestrator records the harness figure. Punch list at a11345c: 4 L, all CHANGELOG wording in the new PNG/WebP entries (oracle model credited to the reader; 'third' corpus; keyword list; 'every' Exif block past the 16-block cap). Items 2-5 confirmed."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-103: exif-core crates.io pre-release (Phase 1), verify round 2

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-042 to an independent `claude-opus-5-5` verifier for **verify round 2** on PR #78. Round 1 (HANDOFF-101, at `2c1d2dc`) returned a punch list of three items; a `claude-sonnet-5-5` builder fixed them in HANDOFF-102 (commits `a2651e0`, `f5d7265`, `62c1b07`; handback `6f5edfa`). You did not write this change. Review it cold. The rest of Phase 1 was verified in round 1 and is not re-opened unless the round-2 diff touched it.

**You publish nothing.** Never run `cargo publish` without `--dry-run`, never create or push a tag, never log in to crates.io, never handle a token.

**Read first:** HANDOFF-101's `## Handback` (the punch list and its evidence), HANDOFF-102 (the brief and its handback), SPEC-042's Release Notes and AC2/AC6, DEC-024.

**The change:** `git diff 2c1d2dc <tip> -- CHANGELOG.md tests/release_layout.rs`, and confirm with `git diff --stat 2c1d2dc <tip>` that nothing else outside `projects/` changed.

## What to establish (evidence for each, not opinion)

1. **Item 1 [M], the CHANGELOG.** Check each new `### Added` entry (PNG and WebP reading; checked against ExifTool and audited; library strip) against the shipped specs in `projects/PROJ-001-diamond-exif-m1/specs/done/` (SPEC-028 to 032, 034, 036 to 038) and the code in `src/`. Every concrete claim (function names, chunk names, counts, which presets do what, what the CLI does) must be true of the shipped code; flag anything overstated or invented. Check the section's opening sentence and that the `### Changed` SPEC-039 bullet does not contradict the new entries. Run `release.yml`'s exact awk extraction (copy the line from the workflow) with `VERSION=0.2.0-alpha.1` and confirm the whole section and nothing else comes out.
2. **Item 2 [L], `[Unreleased]` by line.** Confirm the check now finds the heading by an exact line, and the red-proof fails on the deleted-heading and moved-heading mutants for the reason it names. Show the new red-proof red against the round-1 `changelog_problems` (in a scratch copy). Try one more mutant: `## [Unreleased]` with trailing text (e.g. `## [Unreleased] - TBD`).
3. **Item 3 [L], `publish` in `[package]`.** Confirm the red-proof fails on the old check and passes on the new. Try mutants: the line in `[package]` but a second `[package]`-looking header like `[package.metadata.x]` placed before it; `[package]` with trailing whitespace or a comment on the header line; `publish` in `[workspace.package]`. Say for each whether the guard reacts and whether it should (rejecting a semantically equal manifest is a note; accepting a wrong one is a finding).
4. **No regressions.** All existing red-proofs still pass (`cargo test --test release_layout`, 33 tests). Gates on 1.90.0: `just lint`, `just lint-no-allow`, `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`; clippy `--all-targets -D warnings` on latest stable. A fresh-clone `cargo package --list --locked` is still the round-1 file list (54 files) and `cargo publish --locked --dry-run` passes. Report PR #78's CI at the tip.
5. **Red commit.** Judge whether `a2651e0` (checks and red-proofs together, red shown against the old checks in the working tree rather than by a separate commit) meets `test-before-implementation` for an L-severity guard fix.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, `~/.cargo/bin` first in PATH; clippy also on latest stable. Scratch under `/private/tmp/claude-501/spec042-verify2/`, own `CARGO_TARGET_DIR`s.
- Never pass `-m` to ExifTool. Restore `fuzz/Cargo.lock` if changed. Never commit `decisions/INDEX.md`. Never `git stash` bare.
- Work on your own branch `claude/spec-042-verify2` from the PR tip; commit only this handoff's handback; push it; switch the worktree back to `feat/spec-042-exif-core-prerelease`. Leave no background processes.

## Expected Deliverables

Exactly ONE verdict in `## Handback`, with evidence per item:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

## Out of Scope

- The publish, the tag, any token. Fixing anything (report only). DEC-024's choices. STAGE-014.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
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

- **Branch / PR:** `claude/spec-042-verify2` (handback only); reviewed PR #78 at `a11345c`.
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** Yes for items 2 to 5. Item 1 (the CHANGELOG) is mostly accurate, but four phrases in the new entries overstate the shipped code (punch items 1 to 4, all L).
- **For `verify`:** ⚠ PUNCH LIST at `a11345c`: four L items, all wording in the new `[0.2.0-alpha.1] / Added` PNG and WebP entries. Nothing blocks the merge. Fix them before the tag, because `release.yml` cuts the GitHub release notes from this section.

### Punch list

1. **[L] "the reader models that" credits the library with the test oracle's model.** Entry 2 says that for several WebP `EXIF` chunks, ExifTool keeps the first block for four selectors and the last for the other 16, "and the reader models that". The library does not do this. `webp::read(..).exif()` is "the first block whose container parsed" (`src/webp/metadata.rs:261`), and `src/` has no per-selector merge (`grep -rn -i "first block\|per.selector" src/`). The audit lists blocks separately, with nothing merged. The model is `oracle::read_ours_webp` in the test support (`tests/webp_oracle.rs:17`; SPEC-034 line 123: "The library's `exif()` is first block is primary"). **Fix:** "and the comparison models that; the library's `exif()` is still the first block".
2. **[L] "A third inventory corpus, `png-webp`" is the seventh.** `tests/support/inventory_corpus.rs:26` `CORPORA: [&str; 5]` and `:40` `NEW_CORPORA = ["real-shapes", "png-webp"]`. `tests/inventory_oracle.rs:1958` calls the others "the five older corpora". The word came from SPEC-036's Goal. **Fix:** "A new inventory corpus, `png-webp`".
3. **[L] The PNG keyword list says "the rest `free_text`", which is false for four keywords.** At SPEC-032's merge (`59f6fb9:src/audit/category.rs:226`), `TEXT_KEYWORDS` also mapped `Artist` to authorship, `Copyright` to authorship (later rights, which Changed covers) and `create-date` and `modify-date` to timestamps. Today it also maps `Make`, `Model` and `TimeStamp`, and Changed covers those. So `Artist`, `create-date` and `modify-date` are neither free text nor named anywhere in the section. **Fix:** "Artist and Author to `authorship`, Creation Time, create-date and modify-date to `timestamps`, Software to `software`, the rest `free_text`".
4. **[L] "every Exif block is inventoried" is capped at 16.** `MAX_PNG_EXIF_BLOCKS` and `MAX_WEBP_EXIF_BLOCKS` are 16. `tests/audit_png_webp.rs:439` (`webp_sixteen_blocks_list_the_last_gps_seventeen_do_not`) pins that a 17th block is NOT listed, and its GPS gives no finding. The file is still not clean. The parenthesis ("a WebP with 17 `EXIF` blocks is not clean") hints at this. But "every" overstates the coverage on a privacy-relevant path: decoy blocks can hide GPS, per SPEC-034's reflection. **Fix:** "the first 16 Exif blocks are inventoried, each with its block and chunk index (nothing merged; more blocks than that make the file not clean, and the 17th is not listed)".

### Evidence per item

1. **CHANGELOG (item 1).**
   - **Scope.** `git diff --stat 2c1d2dc a11345c -- . ':!projects'` shows only `CHANGELOG.md` (+5/−1 net) and `tests/release_layout.rs`. So `src/` and the workflows are unchanged since round 1.
   - **Entry 1 (reading) holds against `src/`.**
     - `png::read` and `webp::read` exist (`src/png/metadata.rs:405`, `src/webp/metadata.rs:303`).
     - `Err` comes only from a short input or a missing signature/`RIFF…WEBP` (`Png::parse`, `Webp::parse`).
     - These are typed issues: `BadChunkLength`, `BadChunkCrc`, `MissingIhdr`, `MissingIend`, `MissingPad`, and `ChunkFlagMismatch`/`MetadataWithoutVp8x`.
     - The WebP walk runs to the end of the input, and a size mismatch is one `RiffSizeMismatch` (`src/webp/mod.rs:12`, `:439`).
     - The first block is primary, and `MAX_*_EXIF_BLOCKS = 16`. An `Exif\0\0` prefix is skipped with an `ImproperExifHeader` issue.
     - Trailer chunks after `IEND` are scanned. Compressed regions and raw profiles are located, not read.
     - The caps are `MAX_PNG_CHUNKS`/`MAX_WEBP_CHUNKS = 65_536` and `MAX_*_ISSUES = 1024`.
     - `fuzz/fuzz_targets/` holds 12 targets, including `png_chunks` and `webp_riff`. `[dependencies]` is empty.
   - **Entry 2 (parity and audit) holds except punch items 1 to 3.**
     - The 20 selectors plus XMP/ICC presence on ExifTool 13.55 match SPEC-031 and SPEC-034.
     - The first-four/last-16 measurement matches SPEC-034 line 123.
     - The raw profile "never clean" claim holds (`tests/audit_png_webp.rs:145`, `:256`).
     - The `audit` and `audit_render` targets exist.
   - **Entry 3 (library strip) holds.**
     - `strip(data, policy)` dispatches PNG and WebP (`src/write/mod.rs:404`).
     - PNG gets whole-chunk removals plus an edited `eXIf` and its CRC as same-length patches (`src/write/png.rs:3-7`).
     - WebP rewrites the RIFF size and `VP8X` flags (`src/write/webp.rs`). Removal past the declared size is in SPEC-038's test list.
     - Refusals are typed. Output is re-audited, and stripping is idempotent (SPEC-037 AC line 153, SPEC-038 AC line 158).
     - Live ExifTool runs under all five presets (`tests/strip_png_live.rs`, `tests/strip_webp_live.rs`; `StripPolicy::PRESETS` has 5).
     - The `rewrite_png` and `rewrite_webp` targets exist.
     - DEC-021 states the `caBX` residual (clause M2, line 111) and over-removal (line 110). `caBX` is removed only by `Everything`, which is consistent with "by the audit's category".
   - **Opening sentence and `### Changed`.** The sentence ("also reads, audits and (in the library) strips PNG and WebP") is true. The SPEC-039 Changed bullet ("The CLI still never writes a file"; preview now strippable) agrees with entry 3 ("Library only; the CLI previews and never writes") and with entry 2's last sentence. The SPEC-033 bullet's historical "PNG is not strippable in the CLI yet (SPEC-039)" does not contradict them. SPEC-042's Release Notes bullet "PNG and WebP strip (library)" now has its counterpart.
   - **awk.** `sed -n 236p .github/workflows/release.yml` with `VERSION=0.2.0-alpha.1` gives a 26-line `notes.md` (15 non-blank) that is byte-identical (`cmp`) to CHANGELOG lines 12 to 37. Line 38 is `## [0.1.0-alpha.1] - 2026-11-20`. So the whole section comes out and nothing else.
2. **`[Unreleased]` by line (item 2).** The new check is `log.lines().position(|l| l.trim_end() == "## [Unreleased]")`, and the release heading is also found by line (`starts_with("## [0.2.0-alpha.1] - ")`).
   - **Red against round 1.** In a scratch copy (`/private/tmp/claude-501/spec042-verify2/old/`: tree at `a11345c`, `tests/release_layout.rs` from `2c1d2dc`, plus the two new red-proofs verbatim), `red_proof_unreleased_heading_is_matched_by_line_not_prose` FAILS at its "no `## [Unreleased]`" assertion with `p = []`. The old checks return `[]` for both the deleted and the moved mutant (an extra probe printed `OLD moved: []`). Result: 31 passed, 2 failed.
   - **Green at the tip.** The deleted mutant gives `CHANGELOG.md has no `## [Unreleased]` heading line`, and the moved mutant gives `[Unreleased] must sit above the [0.2.0-alpha.1] heading`. These are the reasons the test names, and the test asserts both.
   - **Extra mutants** (`/private/tmp/claude-501/spec042-verify2/new/`, the tip plus `verify2_mutants`):
     - `## [Unreleased] - TBD` is red ("no `## [Unreleased]` heading line"). That is a note, not a finding: Keep a Changelog's heading is bare, and the guard's comment says the heading is exact.
     - `## [Unreleased]   ` (trailing spaces) is green, which is correct.
     - The old check accepted `- TBD` (`OLD tbd: []`).
3. **`publish` in `[package]` (item 3).**
   - **Red and green.** On the old `cargo_problems`, `red_proof_publish_line_outside_package_is_rejected` FAILS with `p = []`. At the tip it passes with `Cargo.toml publish line is not in the [package] table (found [] there)`, and no `publish lines` problem.
   - **Mutants against the tip's `cargo_problems`:**
     - `[package.metadata.x]` inserted right after `[package]`, before the `publish` line: red ("not in the [package] table"). Correct, since cargo would read it as metadata.
     - `publish` moved into an appended `[workspace.package]`: red. Correct.
     - `[package]   ` (trailing whitespace): green. Correct.
     - `[package] # the crate` (trailing comment): red ("found [] there"). That rejects a semantically equal manifest, so it is a note (safe direction, consistent with the exact-line policy of DEC-024).
     - `publish` indented inside `[package]`: green. Correct.
     - Nothing wrong is accepted.
4. **No regressions (item 4).**
   - **Tests and gates.** At the tip on 1.90.0, `cargo test --locked --test release_layout` gives 33 passed, 0 failed. `just lint`, `just lint-no-allow`, `just doc`, `just validate` (43 artifacts), `just cost-audit` and `cargo fmt --check` all exit 0. Stable rustc 1.100.1 `cargo clippy --all-targets --locked -- -D warnings` exits 0.
   - **Package list.** A fresh `git clone --branch feat/spec-042-exif-core-prerelease` (HEAD `a11345c`, own `CARGO_TARGET_DIR`) gives `cargo package --list --locked` = 54 files: `.cargo_vcs_info.json`, `Cargo.lock`, `Cargo.toml`, `Cargo.toml.orig`, two LICENSE files, `README.md` and 47 under `src/`. That is the round-1 composition, and `src/` is unchanged.
   - **Dry run.** `cargo publish --locked --dry-run` passes: "Packaged 54 files, 1.1MiB (275.6KiB compressed)", then "aborting upload due to dry run". The other warnings are 44 "ignoring test" lines and 3 "ignoring example" lines (`fuzz_seeds`, `oracle_record`, `strip_corpus`), which were present in round 1 as well.
   - **Housekeeping.** The worktree is clean after the gates: `fuzz/Cargo.lock` is unchanged, and `decisions/INDEX.md` is not tracked or touched.
   - **CI.** PR #78 at `a11345c`: all 28 checks pass (including `rust / test (with pinned ExifTool, oracle REQUIRED)`, `rust / doc -D warnings`, `rust / MSRV (1.90.0)` and the fuzz smokes).
5. **Red commit (item 5).** `a2651e0` touches only `tests/release_layout.rs`: both tightened checks and both red-proofs. The "implementation" here is itself test code, so a separate failing commit would mean committing a red-proof that fails against the guard it proves. I reproduced the red independently (item 2 and item 3 above: 2 failures with `p = []` on the old functions, 33 green on the new ones). Judgement: this meets `test-before-implementation` for an L guard fix. The order (the red-proof shown red first) is demonstrated and reproducible, and the constraint's purpose, a test that fails without the fix, is met.

### Cost self-report

- **Tokens (total):** null. The verifier cannot read its own harness token count; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 35
- **Source of the number:** harness report (recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none. The four wording items come from spec Goals and approximations copied into release notes, not from code.
- **Follow-up work identified:** punch items 1 to 4: one CHANGELOG edit before the tag, with no test change needed.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The handoff named every mutant to try.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Release-note claims that describe test apparatus (oracle models, corpora) should say so. "The reader" and "the oracle" are easy to conflate when the text is copied from a spec Goal.
3. **If you did this task again, what would you do differently?**
   — Check each numeric word ("third", "every", "the rest") against a constant or table in the code first. All four findings were of that kind.
