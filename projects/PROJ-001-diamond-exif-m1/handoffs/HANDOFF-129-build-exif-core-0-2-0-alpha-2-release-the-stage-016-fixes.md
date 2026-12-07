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
  id: HANDOFF-129
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-06
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-048

project:
  id: PROJ-001
  stage: STAGE-017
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
  tokens_total: 164870             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 12
  branch: chore/spec-048-release-0-2-0-alpha-2
  pr: https://github.com/jysf/diamond-exif/pull/91
  completed_at: 2026-12-07          # YYYY-MM-DD
  notes: "Phase 1 only: nothing published, tagged or logged in. tokens_total is left null because the delegated run cannot see its own spend; the orchestrator records the harness figure. Red d362c09, green 4241f23. tokens_total 164,870 recorded by the orchestrator from the harness task-notification <usage> subagent_tokens (64 tool uses); duration_minutes 12 is duration_ms 734,013 / 60,000, rounded."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-07
---

# HANDOFF-129: exif-core 0.2.0-alpha.2: release the STAGE-016 fixes (Phase 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-048 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in **one part**: AC1 to AC8, the reversible **Phase 1** of a release, ending with every gate green and the PR opened.

**You do not publish anything.** Never run `cargo publish` without `--dry-run`, never create or push a tag, never log in to crates.io, never read or handle a token. Phase 2 is jysf's, after your PR merges.

The design is done and measured: the spec's "Measured at design" section says exactly which tests go red on the bump and what the consumer smoke prints. If a measurement there does not reproduce, add a question to `guidance/questions.yaml`, stop and report.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §11, §12, §13, §15 ("During build" and "During ship", the changelog rule).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-048-exif-core-0-2-0-alpha-2-release-the-stage-016-fixes.md`**: the source of truth.
4. `decisions/DEC-024-*.md` (items 2 to 7 apply unchanged; you change no DEC).
5. `projects/PROJ-001-diamond-exif-m1/specs/done/SPEC-042-*.md` (the last release: its Reflection item 1 is why AC4 checks every claim).
6. `tests/release_layout.rs` (`VERSION`, `changelog_problems`, `changelog_and_readme_carry_the_release`, `mutated` and the red-proof pattern), `README.md` (the five version sites: lines 7, 8, 31, 36, 59), `CHANGELOG.md` (`[Unreleased]` and the `[0.2.0-alpha.1]` section as the model for the first paragraph), `.github/workflows/release.yml` line 236 (the notes extraction; do not change the file).
7. For AC4's claim check: the shipped specs `specs/done/SPEC-043-*.md` to `SPEC-047-*.md` and the source they name.

### Decisions that apply

- `DEC-024`: one tag for both channels, jysf's local publish order, `publish = ["crates-io"]`, nothing stable, rollback by yank.
- `DEC-011` (amendment of 2026-12-04) and `DEC-020` (amendment of 2026-12-03): what the SPEC-047 and SPEC-046 changelog entries describe; check the entries against them.

### Constraints that apply

- `no-new-top-level-deps-without-decision`: `[dependencies]` and `[dev-dependencies]` stay as they are; the README scan in AC3 is hand-written.
- `oracle-must-be-shown-red` / `test-before-implementation`: the red commit holds the `VERSION` bump and the new `readme_problems` tests, red before the manifests, locks, README and changelog move.
- No change to `src/`, `.github/` or `decisions/`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Also run clippy on the latest stable (1.100.1): `cargo +stable clippy --all-targets -- -D warnings` (with `~/.cargo/bin` first).
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 for the oracle tests: run it, never read it, **never pass `-m`**.
- Scratch work (the clean clone, the consumer crate) goes under `/private/tmp/claude-501/spec048-build/`, each with its own `CARGO_TARGET_DIR`.

### Housekeeping

- Commit on `chore/spec-048-release-0-2-0-alpha-2` (it holds the frame and design commit), push, and open the PR against `main`.
- `fuzz/Cargo.lock` changes only by the one `exif-core` line `cargo update` makes; leave it alone after that. Never commit `decisions/INDEX.md`. Never `git stash` bare.
- Commit messages end `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`; the PR body ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
- Run anything over about 2 minutes in the background and wait for it before you report. Leave no background processes. Never kill a process you did not start.

## Expected Deliverables

- AC1 to AC8 met, red then green.
- **The PR** against `main`; its description names HANDOFF-129, SPEC-048, STAGE-017, PROJ-001, DEC-024, and says plainly that nothing was published or tagged.
- **In the handback:**
  - the red and green SHAs, and the red test list (compare with the spec's Failing Tests);
  - the six `readme_problems` red-proof messages;
  - for AC4, a table: each changelog entry, what you checked it against (spec section, file:line), and any wording you changed and why;
  - the `release.yml` line-236 extraction output (line count, first and last lines);
  - the AC6 package list (file count, compressed size) and the dry-run result from a clean clone;
  - the AC7 smoke outputs, green against the package and red against `=0.2.0-alpha.1`;
  - each pre-flight item verified `[now]`, with evidence, and which stay `[cut]`;
  - every gate's result, and any deviation.

## Out of Scope

- The publish, the tag, any crates.io login or token (Phase 2, jysf).
- Any change to `src/`, `.github/`, DECs, or any test other than `tests/release_layout.rs`.
- Guards for other README spellings than AC3's: a stable `0.2.0`, a version in prose. They are accepted residuals; do not add more text checks.
- STAGE-014; telling monorail-000.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block above AND the `## Handback` section below.** Leave `tokens_total` null: the delegated run cannot see its own spend, so the orchestrator records the harness figure. Say so in `notes`.

**On success:**
1. Fill the `handback:` front-matter, with `tokens_total: null` and a note.
2. Fill the `## Handback` section. The reflection is part of it.
3. Set `handoff.status` → `completed`, `handback.status` → `completed`, and the spec's `task.cycle` → `verify`; mark the build line `[x]` in the spec's timeline.
4. Commit, push, open the PR.

**If you cannot complete the task:** fill `## Handback` with what was done and what blocked you, set `handoff.status` → `rejected` and `handback.status` → `blocked`, set the spec's `task.blocked: true`, add a question to `guidance/questions.yaml`, commit and push what you have.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-048-release-0-2-0-alpha-2`, https://github.com/jysf/diamond-exif/pull/91 (against `main`; not merged, no auto-merge).
- **Completed at:** 2026-12-07 (the changelog heading keeps the handoff's `2026-12-06`; jysf changes it at the cut if the merge is on a later day, per the spec).
- **All acceptance criteria met?** yes, AC1 to AC8.
- **Red / green:** red `d362c09` (VERSION bump and the six `readme_problems` tests: 13 of 43 `release_layout` tests fail). Green `4241f23`.
- **Red list (13):** the 7 the spec names (`cargo_version_and_registry_are_as_released`, `fuzz_lock_names_the_released_version`, `red_proof_cargo_version_change_is_rejected`, `red_proof_version_lock_mismatch_is_rejected`, `changelog_and_readme_carry_the_release`, `red_proof_changelog_section_must_exist_and_be_non_empty`, `red_proof_unreleased_heading_is_matched_by_line_not_prose`) plus the 6 new README red-proofs (`red_proof_readme_status_table_crate_pin_is_checked`, `..._status_table_binary_tag_is_checked`, `..._install_prose_version_is_checked`, `..._install_version_line_is_checked`, `..._what_to_expect_pin_is_checked`, `red_proof_readme_missing_install_version_line_is_rejected`). The README ones are red because the README is still at alpha.1 (their first assertion is that the real README is clean); green: 43 of 43.
- **`readme_problems` red-proof messages** (green state, one site set back to alpha.1 each):
  - sites 1 to 5 (status-table pin, status-table tag, Install prose, Install `VERSION=`, What-to-expect pin): `README.md names the stale version `0.2.0-alpha.1`, not 0.2.0-alpha.2`. Site 4 also gives (b) `README.md has no `VERSION=0.2.0-alpha.2` (the Install script)`. A single stale pin leaves the other pin, so (a) stays silent and (c) carries it; (a) fires only if both pins are gone.
  - deleted `VERSION=` line: `README.md has no `VERSION=0.2.0-alpha.2` (the Install script)`.
  - the scanner is `prerelease_versions` (hand-written, no dependency): tokens of `[A-Za-z0-9.-]`, trailing dots dropped, leading `v` dropped, then `digits.digits.digits-letters.digits`.
- **AC4 claim check** (each entry against its spec's shipped record and the source on the branch; no wording changed in the five carried entries):

| Entry | Checked against | Result |
|---|---|---|
| SPEC-047 Fixed (walk) | `specs/done/SPEC-047-*.md` lines 166-181 (763 and 2,374; 178 and 643; `1db2414`; 0 of 3,000 in three cases; 5,602 files byte-identical); DEC-011 amendment 2026-12-04 items 1-4 (`decisions/DEC-011-exif-audit-cli-contract.md` lines 100-135: `O_NONBLOCK`/`O_NOFOLLOW`, device and inode identity, return by `..`, `permission denied` exception, the two exit-3 setups with `permission denied` and `i/o error`); `src/bin/exif-audit/read.rs:26-33,188,198`, `walk.rs:315,383` | all figures and behaviours match; unchanged |
| SPEC-047 Changed (`changed during the scan`) | `read.rs:33` (`CHANGED`), `read.rs:36-46` and test at `read.rs:340-352` (nine texts); `walk.rs:383-389` (symlink gives `symlink not followed`), `walk.rs:866` (FIFO gives `not a regular file`); DEC-011 items 3 and 5 (reason `unreadable`, exit 3) | match; unchanged |
| SPEC-046 Fixed (preview) | `specs/done/SPEC-046-*.md` lines 132-145 (131 inputs, 22 policies = 5 presets + 16 single + empty Custom, 1,635 of 6,379, `gps-carrier-list-info` `reliable: true` under `Gps`) and AC text (`strip_digests` unchanged); `tests/preview_strip_parity.rs:31-48` (22 policies); carrier examples `src/audit/mod.rs:152-154`, `src/png/metadata.rs:172` (`tXMP`), `:142-162` (`zxIf`), `src/write/mod.rs:86-88` (`LIST`, `IDIT`, `ID3 `) | match; unchanged |
| SPEC-044 Fixed (`output_offset`) | `specs/done/SPEC-044-*.md` line 144 (`patch(100,..)` on 10 bytes gave `Some(0)`); `src/write/plan.rs:304-310` (`checked(input_len)` then the map) | match; unchanged |
| SPEC-045 Changed (borrowed compare) | `specs/done/SPEC-045-*.md` lines 140-144 (all eight peak figures and ratios 4.04, 2.04, 4.02, 2.02); `src/write/verify.rs:408-425,577-584` (flag byte only for a `VP8X` of 4 data bytes or more) | match; unchanged |
| SPEC-044 Changed (linear bookkeeping) | `specs/done/SPEC-044-*.md` lines 116-120 and 319-322 (2,152 to 25 ms, 767 to 9.8, 1,290 to 7.6; about 15 times to 4.5-5.3 times; 7-run medians); `handoffs/HANDOFF-112-*.md` line 85 (`output_offset` 64,000 calls 1,062 ms to 10,372 ms, about 10 times) | match; unchanged |
| SPEC-043 Fixed (new entry) | `specs/done/SPEC-043-*.md` lines 143, 196, 261-262 (finding #7, introduction no longer says PNG or WebP are not audited); `src/lib.rs:1-33` (four containers read, audited and stripped; IPTC located in JPEG and PNG raw-profile text, not WebP); the old text at `v0.2.0-alpha.1:src/lib.rs` ("the audit does not read PNG yet ... WebP yet") | written from those; documentation only |
| First paragraph | AC4 wording; DEC-024 (pin exactly, any alpha may change the API); signatures: no public API change (`git diff v0.2.0-alpha.1 -- src/lib.rs` is doc text only; `output_offset` and the new failure text are behaviour, not signatures) | matches AC4 |

- **`release.yml` line 236** (`sed -n 236p`, `VERSION=0.2.0-alpha.2`): the awk extraction gives 16 lines (the first paragraph and the `### Fixed` and `### Changed` blocks); first line empty, then `This release carries the fixes from an external review of ...`; last line the SPEC-044 `Strip bookkeeping is linear ...` entry. The section is non-empty and stops before `## [0.2.0-alpha.1]`.
- **AC6 packaging** (clean clone of the pushed branch at `4241f23`, own `CARGO_TARGET_DIR`): `cargo package --list --locked` is 54 files: `src/` (47), `Cargo.toml`, `Cargo.toml.orig`, `Cargo.lock`, `README.md`, `LICENSE-APACHE`, `LICENSE-MIT`, `.cargo_vcs_info.json`. `cargo publish --locked --dry-run`: `Packaged 54 files, 1.2MiB (293.6KiB compressed)`, verify build passed, `aborting upload due to dry run` (the `.crate` is 300,598 bytes). The only warnings are cargo's `ignoring test ... not included in the published package`.
- **AC7 smoke** (`gps-carrier-list-info` less its first byte):
  - unpacked package (`path` dep on `target/package/exif-core-0.2.0-alpha.2`, 1.90.0): `kept_unread=0 reliable=true list_after_strip=false`, exit 0.
  - `exif-core = "=0.2.0-alpha.1"` from crates.io: `kept_unread=1 reliable=true list_after_strip=false`, then the panic `preview says a block is kept that strip removes (left: 1, right: 0)`, exit 101.
  - scratch dirs under `/private/tmp/claude-501/spec048-build/` (`smoke-pkg`, `smoke-old`).
- **Pre-flight:** item 1 `[now]` verified (`Cargo.toml`, both locks, `VERSION` and the changelog heading say `0.2.0-alpha.2`; `release_layout` 43 of 43). Item 3 `[now]` verified (list and dry run above). Item 5 `[now]` verified (smoke above). `[cut]` and left to jysf: item 1's tag, `release.yml` check, binary version string and crates.io; items 2 and 6; items 3 and 5's crates.io and docs.rs halves. Item 4 `N/A`.
- **Gates** (toolchain 1.90.0 unless noted): `just lint`, `lint-fuzz`, `lint-no-allow`, `forbid-unsafe`, `deny`, `deny-fuzz`, `doc` all exit 0; `cargo fmt --check` clean; `cargo +stable clippy --all-targets -- -D warnings` on 1.100.1 clean; `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test`: exit 0, 1,780 passed, 0 failed, 26 ignored (the repo's ignored tests), no `SKIP` lines; `just validate` and `just cost-audit` pass; `git diff --quiet origin/main -- .github/ src/ decisions/` holds; `fuzz/Cargo.lock` left clean after `lint-fuzz`.

### Cost self-report

- **Tokens (total):** null. The delegated run cannot see its own spend; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 120, most of it the live-oracle `just test` run.
- **Source of the number:** none available to this agent

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - None in substance. The changelog date stays `2026-12-06` as the handoff states, although the PR is opened on 2026-12-07; jysf adjusts it at the cut as the spec says.
  - `cargo update` was run with `--offline` (as measured at design); it changed exactly the one `exif-core` line in each lock.
- **Follow-up work identified:** none.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking. The "date of the PR" against the heading date given explicitly was a small ambiguity once the day rolled over mid-run.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The `readme_problems` site contexts needed to be unique in the README; the red-proof helper asserts that, so a README edit that duplicates a site fails loudly.

3. **If you did this task again, what would you do differently?**
   — Start the long live-oracle `just test` run first, in the background, before the packaging and smoke steps, and run those while it compiles (they use a separate target dir).
