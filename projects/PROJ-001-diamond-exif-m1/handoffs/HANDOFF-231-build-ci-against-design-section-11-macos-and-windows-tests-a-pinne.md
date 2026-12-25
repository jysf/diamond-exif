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
  id: HANDOFF-231
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-25
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-082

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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/ci-design-s11
  pr: "jysf/diamond-exif#130"
  completed_at: 2026-12-25               # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are null: the orchestrator records both."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-231: CI against design §11: macOS and Windows tests, a pinned stable, a -sys check and an example smoke (SPEC-082) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-082 to `claude-sonnet-5-5`
(implementer) for **build**. CI gains:
- one pinned stable (`RUST_STABLE: "1.101.0"`) for every stable job;
- `test-macos`, with ExifTool required;
- `test-windows`: long paths enabled before checkout, clippy, then the tests
  without ExifTool;
- `sys-crates`, a `-sys` dependency check, and `example-smoke`, an example
  whose output ExifTool checks;
- `.gitattributes` `* -text`;
- `tests/ci_layout.rs`, a guard with 9 red proofs.

The library's behaviour and the CLI's output do not change on any platform.
Windows needs the tests (and five Unix-only items) fixed, and nothing else.

Build it red, then green.

- **Branch:** `spec/ci-design-s11`. It holds the SPEC-082 design, DEC-028
  (accepted by jysf on 2026-12-25; the spec still says "proposed" in places,
  which you may leave) and the cycle advance.
- **Draft PR:** jysf/diamond-exif#130, already open. Every push runs CI,
  including the new macOS and Windows jobs once you add them. **This is
  your only Windows test machine.** Do not open another PR, and do not mark
  this one ready.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. `decisions/DEC-028-ci-toolchains-are-pinned.md`, which names the four
     allowed toolchain forms;
  3. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-082-ci-against-design-section-11-macos-and-windows-tests-a-pinne.md`.
     Its "Measured at design" and "The rule" are binding. The table of the
     15 Windows failures lists every test and its cause;
  4. `.github/workflows/ci.yml`, and `tests/release_layout.rs` for the
     red-proof style;
  5. `guidance/toolchain-brief.md`.

## Work order

1. **Red.** Add `tests/ci_layout.rs` with its main checks and its 9 red
   proofs. Its main checks fail on today's `ci.yml`, and `.gitattributes` is
   absent. Commit it alone as red, and show the failing check names.
2. **Unix-safe groundwork, local.**
   - `.gitattributes` (`* -text`, with a comment). Run `git add --renormalize .`
     and confirm that it stages nothing: the index is already LF.
   - The 5 warnings, made Unix-only with `cfg`. No `#[allow]`. Confirm with
     `cargo +stable clippy --all-targets --all-features --target x86_64-pc-windows-msvc -- -D warnings`.
     That check type-checks Windows code locally, but it runs nothing.
   - The Windows test fixes (spec rule 4): the path helper in `tests/cli.rs`,
     the hostile names, the CLI-argument seeds, and the walk unit tests.
     On macOS, each changed test must still pass, and every Unix expected
     string must be unchanged.
3. **The workflow.** Add the `RUST_STABLE` pin, the four jobs and the shared
   ExifTool install (a composite action, or two copies with a match test:
   pick one and say why). Add the two scripts and four `app.just` recipes,
   and run both scripts locally. Run `cargo test --test ci_layout --test
   release_layout --test fuzz_layout`, since all three read `ci.yml`.
4. **Push, then read CI once.** Push, then wait for the PR's run to finish
   with **one** background
   `gh run watch <run-id> --exit-status` (find the id with
   `gh run list --branch spec/ci-design-s11 --limit 1`). Do not poll in a
   loop. macOS takes about 30 min, Windows about 20.
   - If `test-windows` fails, read its log
     (`gh run view <run-id> --log-failed`), fix, push, and wait again.
     Expect a round or two: the local Windows target type-checks, but only
     CI runs the tests.
5. **Docs.** The toolchain brief bullet and the CHANGELOG `### CI` entry.
6. **Full suite and gates** (AC2, AC5), on the commit you hand back. Rerun
   the full suite after your last code change. AC1 is read from that
   commit's CI run.

## Stop and report

Stop and report, rather than working around it, if:
- a Windows failure appears that the spec's table does not list and that is
  not a test expectation (a real behaviour difference in the library or the
  CLI);
- a fix would change any Unix expected string, or any CLI output;
- a fix seems to need `#[allow]`, `unsafe`, or a new dependency;
- macOS fails, or prints a SKIP line, with both `REQUIRE` variables set;
- three CI rounds have not made `test-windows` green.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0` for tests, with `~/.cargo/bin` first in
  PATH.
  - Stable is 1.101.0 locally (`cargo +stable`), and the
    `x86_64-pc-windows-msvc` target is installed for it.
  - macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --` locally.
    The script's `timeout 30` is for Linux CI. Make the script work on both,
    for example by choosing whichever exists.
- ExifTool 13.55 (the full suite and the example smoke need it): run it,
  never read its source, never pass `-m`, and put a time limit on every
  call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec082-build/`. Never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Do not
  edit DEC-028 or DEC-016. Leave `fuzz/Cargo.lock` unmodified. Never kill a
  process you did not start. Never merge, mark the PR ready, or enable
  auto-merge. Leave no background processes when you hand back.
- The full suite takes about 12 minutes, so run it in the background. **The
  last full-suite run must be on the exact commit you hand back.** If you
  commit after it (even the handback), say so and say what that commit
  changes.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

- An ExifTool launcher for Windows.
- Pinning `fuzz-smoke`'s nightly, or anything in `release.yml`.
- `axum_upload.rs`, README and USAGE.
- Any change to CLI output, library behaviour or the public API
  (`just api-check` must pass unchanged).
- Shortening file names.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#130"` and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section below:
   - the commits;
   - AC evidence for AC1–AC5. For AC1, each job's result and duration from
     the last CI run, and that run's id and commit;
   - the 9 red proofs' check names;
   - the gates, naming the commit the full suite ran on;
   - the ExifTool-install choice and why;
   - deviations from the spec;
   - the reflection.
3. Run `just advance-cycle SPEC-082 verify`, tick the build line of the
   spec's timeline, commit, and push the branch.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/ci-design-s11`, draft PR jysf/diamond-exif#130.
- **Completed at:** 2026-12-25
- **All acceptance criteria met?** yes.
- **Commits (in order):**
  1. `8ec2e21a` red: `tests/ci_layout.rs` alone (15 tests failed: the six checks and the nine red proofs).
  2. `9ea0f9ee` Windows groundwork: `.gitattributes`, the five `cfg` fixes, the test fixes.
  3. `f96d6a7c` workflow: `RUST_STABLE`, `test-macos`, `test-windows`, `sys-crates`, `example-smoke`, the composite action, the two scripts, the `app.just` recipes.
  4. `644d045e` docs: toolchain brief and CHANGELOG `### CI`.
  5. `b50a38ae` Windows round 1 fix: the TIFF too-large label in `non_image_is_not_read_whole`.
  6. `fb3f5433` `test-windows` runs `cargo test --all-features --no-fail-fast`, so one run shows every Windows difference.
  7. the handback commit (this file, the spec timeline and cycle): docs only, so no code and no CI run changed.
- **AC1 (CI run 51755233945, commit `fb3f5433`, all 33 jobs success; conclusion success):**
  `test` 1386 s; `test-macos` 1614 s; `test-windows` (clippy then tests) 1066 s; `sys-crates` 16 s; `example-smoke` 33 s; `oracle-records` 549 s; `msrv` 548 s; `clippy` 23 s; `clippy-fuzz` 31 s; `fmt` 16 s; `doc` 16 s; `api` 27 s; `forbid-unsafe` 17 s; `lint-policy-red-proof` 24 s; `lint-fuzz-red-proof` 21 s; `lint-policy-no-allow` 15 s; `licenses` 20 s; `licenses-fuzz` 23 s; `exif-audit-release` ubuntu 21 s and macos 29 s; the 13 `fuzz-smoke` legs 117 to 139 s each. The first run (`f96d6a7c`) had test-windows red after 1m47s (round 1, one label); I cancelled it and the interim run `b50a38ae` once `fb3f5433` superseded them.
- **AC2:** `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 RUSTUP_TOOLCHAIN=1.90.0 cargo test --no-fail-fast` on macOS, on commit `fb3f5433` (the last code and workflow commit; the handback commit changes only Markdown): exit 0, 64 result lines, **2498 passed, 0 failed, 35 ignored**, 0 SKIP lines (2483 + the 15 new `ci_layout` tests). The `walked`/`shown` helpers in `tests/cli.rs` return exactly `typed/below` on Unix; `git diff` of `tests/cli.rs`, `tests/fuzz_layout.rs` and the walk tests changes no expected Unix string (only how the expected label is built; the Unix `cli_claim` is the claim as written).
- **AC3, the 9 red proofs of `tests/ci_layout.rs`** (each: control passes, the mutation applies, the check fails naming it):
  `red_proof_1_a_stable_use_turned_back_into_at_stable`, `red_proof_2_toolchain_value_changed_to_stable`, `red_proof_3_a_second_rust_stable_line`, `red_proof_4_rust_stable_without_a_patch_version`, `red_proof_5_the_longpaths_step_moved_after_checkout`, `red_proof_6_test_macos_without_require_oracle`, `red_proof_7_test_windows_with_require_oracle`, `red_proof_8_gitattributes_without_the_no_text_line`, `red_proof_9_the_sys_crates_job_removed`. Main checks: `every_toolchain_use_is_an_allowed_pinned_form`, `rust_stable_is_set_once_to_a_full_version`, `tests_run_on_three_platforms_and_only_two_require_exiftool`, `windows_long_paths_are_enabled_before_checkout`, `sys_crates_and_example_smoke_jobs_run_their_scripts`, `gitattributes_converts_no_line_endings`. Red commit: all 15 failed on the old `ci.yml`.
- **AC4:** `./scripts/no-sys-crates.sh`: ok, 1 crate in the tree. `--red-proof`: the clean tree passes, `libz-sys v1.1.0` fails and is named. `./scripts/example-smoke.sh`: control (`ec3a488f`, none) `jpg|Unknown (a)|a`; check (all_pii) `jpg`. Broken on purpose, each failed with exit 1: `CHECK_POLICY=none` ("check (none): want exactly jpg, got: jpg / Unknown (a) / a") and the control's third value changed to `b` ("control: want jpg / Unknown (a) / a"). The `just` recipes `sys-check`, `sys-check-red-proof`, `example-smoke` call the scripts (I ran the scripts directly).
- **AC5:** `RUSTUP_TOOLCHAIN=stable just lint` ok; `cargo +stable clippy --all-targets --all-features -- -D warnings` ok; the same with `--target x86_64-pc-windows-msvc` ok; `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` ok; `just validate` ok; `just api-check` ok (snapshot unchanged, 1481 lines); `just lint-fuzz` ok; `just gate-audit` ok; `shellcheck` clean on both scripts.
- **ExifTool install choice:** one composite action, `.github/actions/install-exiftool/action.yml` (inputs `version` and `sha256`, fed from the workflow `env`), used by `test`, `test-macos`, `oracle-records` and `example-smoke`. Four uses would otherwise need four copies and a match test; the action is one copy, and it picks `sha256sum` or `shasum -a 256`, so macOS and Linux share it.
- **Deviations from the spec:**
  - A fourth `app.just` recipe, `ci-layout` (`cargo test --test ci_layout`): the handoff says four recipes and the spec names three.
  - `test-windows` runs `cargo test --all-features --no-fail-fast` (the spec says `cargo test --all-features`): a failed test binary otherwise hides the later ones.
  - The CLI-argument seed fix is in `fuzz/shared/cli_invariants.rs` (its `build` takes the lossy text on non-Unix, the same rule its `os` already used) plus `cli_claim` in `tests/fuzz_layout.rs`; the shared file is `include!`d by the fuzz target, but on Unix nothing changed (`just lint-fuzz` passes).
  - The two existing ExifTool install blocks in `ci.yml` (`test`, `oracle-records`) were replaced by the composite action, not only the new ones.
  - The `walked` helper takes `(typed, below)` (not only components) so a path whose argument has `/` keeps it, as the walk does; `shown` is `naive_safe_text` (backslash doubled in text and JSON).
  - The Windows `non_image_is_not_read_whole` test still skips the peak-memory part (no `/usr/bin/time`), as before; all else in it runs.
- **Follow-up work identified:** a Windows launcher for ExifTool (out of scope); `release.yml` still floats `@stable` (DEC-016 amendment); `fuzz-smoke`'s nightly is unpinned (DEC-028 consequence).
- **Nothing stopped on:** one Windows round (a missed label), no unexpected behaviour difference, no `#[allow]`, no `unsafe`, no new dependency; macOS had 0 failures and 0 SKIP lines. No background process is left running.

### Cost self-report

- **Tokens (total):** null: the orchestrator records it (not measured here).
- **Estimated USD:** null
- **Duration (minutes):** null (the orchestrator records it; the work spanned about 2.5 hours of wall time, mostly waiting on CI).
- **Source of the number:** none available to this agent.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** see above.
- **Follow-up work identified:** see above.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking. The handoff says four recipes where the spec names three, and `gh run view --log-failed` has no logs until the whole run ends (about 30 min on macOS); the job log API gave the Windows log earlier.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That `safe_text` doubles a backslash in JSON labels too, so a JSON expectation needs the escaped form, not only the text one.

3. **If you did this task again, what would you do differently?**
   — Add `--no-fail-fast` to the Windows test step in the first push, and grep `tests/cli.rs` for every `/`-joined expected label before the first push (one was missed).
