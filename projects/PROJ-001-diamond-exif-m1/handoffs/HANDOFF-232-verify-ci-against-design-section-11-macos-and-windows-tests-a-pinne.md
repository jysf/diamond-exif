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
  id: HANDOFF-232
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-25
  status: accepted                 # pending | accepted | completed | rejected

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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result             # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/ci-design-s11
  pr: "jysf/diamond-exif#130"
  completed_at: 2026-12-25         # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are null here: the orchestrator records both from the transcript. Approved at 8fa0bca8 (code identical to fb3f5433)."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-232: CI against design §11: macOS and Windows tests, a pinned stable, a -sys check and an example smoke (SPEC-082) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-082 to `claude-opus-5-5`
(verifier) for **verify**. You did not build this. Review it cold, and
return exactly one verdict: ✅ APPROVED (at a commit SHA), ⚠ PUNCH LIST, or
❌ REJECTED.

- **Branch:** `spec/ci-design-s11`, draft PR jysf/diamond-exif#130. The
  build is commits `8ec2e21a`..`96b15bc4` (the builder's handback). The
  design is `b39555df`, and DEC-028 was accepted in the commit after it.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. `decisions/DEC-028-ci-toolchains-are-pinned.md`, and DEC-016's
     decision 3 (why `release.yml` keeps `@stable`);
  3. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-082-ci-against-design-section-11-macos-and-windows-tests-a-pinne.md`.
     "Measured at design" and "The rule" are binding;
  4. the build handoff and its handback,
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-231-build-ci-against-design-section-11-macos-and-windows-tests-a-pinne.md`.
     Treat its claims as claims to check, not facts;
  5. `git diff b39555df..96b15bc4`.

## What to check

1. **Each rule point (1–8) is met as the spec writes it.** In particular:
   - every `dtolnay/rust-toolchain` use in `ci.yml` is one of DEC-028's
     forms, `RUST_STABLE` is set once, and `release.yml` is untouched;
   - the composite ExifTool action keeps the pinned version and checksum
     and really verifies the checksum on both Linux and macOS. It now
     replaces the existing `test` and `oracle-records` installs too: check
     those jobs still install exactly what they did;
   - `test-windows` enables long paths before checkout, and sets neither
     `REQUIRE` variable.
2. **Unix is unchanged (AC2).** No Unix expected string changed in
   `tests/cli.rs`, `tests/fuzz_layout.rs` or the walk tests. Every `cfg`
   added for the 5 warnings leaves Unix code identical. The change to
   `fuzz/shared/cli_invariants.rs` (shared with a fuzz target by
   `include!`) changes nothing on Unix. No CLI output or library behaviour
   changes on any platform (`just api-check`).
3. **The Windows fixes are honest.** No test is skipped or weakened on
   Windows beyond what the spec allows: only the names Windows forbids are
   left out, and the CLI-argument seeds are checked against their lossy
   outcome, never skipped. Read each changed test for a guard that would
   pass vacuously (an empty set, or a `cfg` that removes the assertion).
4. **The guard and its red proofs (AC3).** Run
   `cargo test --test ci_layout`. For each red proof, confirm that the
   mutation actually happens (the mutated text differs from the control)
   and that only its own check fails it.
5. **The scripts (AC4).** Run `scripts/no-sys-crates.sh`, its
   `--red-proof`, and `scripts/example-smoke.sh`. Break the smoke once
   yourself (for example, check with policy `none`) and confirm it fails.
   Confirm the smoke's control would fail if ExifTool could not read the
   file. Confirm every ExifTool call has a time limit.
6. **CI (AC1).** Read the PR's latest CI run on the last code commit
   (`gh run list --branch spec/ci-design-s11`, `gh run view <id>`). Check
   that `test`, `test-macos` and `test-windows` passed, and that
   `test-macos` printed no SKIP lines and `test-windows` ran the tests,
   not only clippy. Read logs with `gh run view <id> --log` and a filter;
   do not poll.
7. **Gates (AC5).** `just lint`,
   `cargo +stable clippy --all-targets --all-features -- -D warnings` and
   the same with `--target x86_64-pc-windows-msvc`,
   `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`, `just validate`,
   `just api-check`. You need not rerun the 12-minute full suite unless
   something you find puts the builder's run in doubt. If you do, run it in
   the background.
8. **Decision drift:** `just decisions-audit --changed`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0` for tests, with `~/.cargo/bin` first in
  PATH. Stable is 1.101.0 (`cargo +stable`), with the Windows target
  installed. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put
  a time limit on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  with absolute paths. Scratch in `/private/tmp/claude-501/spec082-verify/`.
  Never `cd` to the main repository.
- **Change no code.** You may commit only this handoff's handback. Never
  run a bare `git stash`, never commit `decisions/INDEX.md`, leave
  `fuzz/Cargo.lock` unmodified, never kill a process you did not start,
  never merge or mark the PR ready, and leave no background processes.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Out of Scope

- An ExifTool launcher for Windows, `release.yml`, fuzz-smoke's nightly,
  `axum_upload.rs`, README/USAGE.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `verdict`,
   `basis: agent-result`, `branch`, `pr: "jysf/diamond-exif#130"`,
   `completed_at`; `tokens_total: null` and `duration_minutes: null`, with
   a note that the orchestrator records both.
2. Fill the `## Handback` section: the verdict and the commit it applies
   to; the evidence for each check above; for a punch list, each item with
   its file, line and the fix it needs; the reflection.
3. Commit the handoff and push the branch. Do not advance the spec's
   cycle: the orchestrator does that.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/ci-design-s11`, draft PR jysf/diamond-exif#130 (left as a draft, not merged).
- **Completed at:** 2026-12-25
- **All acceptance criteria met?** yes.
- **For `verify`:** ✅ APPROVED at `8fa0bca8`. Its code and workflow are the same as `fb3f5433`: `git diff --name-only fb3f5433..8fa0bca8` lists only `.md` files.

**Check 1, rule points 1 to 8.**
- **`.gitattributes`:** it is `* -text`, with a comment saying why.
- **Toolchain:** `ci.yml` has 14 `@master` + `toolchain: ${{ env.RUST_STABLE }}` uses. That is the 10 old `@stable` jobs plus `test-macos`, `test-windows`, `sys-crates` and `example-smoke`. Existing `components:` keys are kept. The other forms are unchanged: `@1.90.0` (msrv, doc), `@master` + `nightly-2026-07-11` (api) and `@nightly` (fuzz-smoke). `RUST_STABLE: "1.101.0"` appears once, at `ci.yml:60`, in the top-level `env`. `git diff b39555df..HEAD -- .github/workflows/release.yml` is empty.
- **The composite ExifTool action:** `.github/actions/install-exiftool/action.yml` downloads the same CPAN URL. It takes the version and checksum from the unchanged workflow `env` and runs under `set -euo pipefail`. It checks with `sha256sum -c` where that exists and `shasum -a 256 -c` otherwise, so a mismatch fails. It puts the same directory on `PATH` and asserts `exiftool -ver`. The fb3f5433 logs show `exiftool.tar.gz: OK` and `exiftool -ver: 13.55` on both Linux and macOS.
  - `test` installs exactly what it did before.
  - `oracle-records` installs the same thing and now also runs the version assertion it lacked before. This is stricter and harmless.
- **`test-windows`:** its first step is `git config --system core.longpaths true`, before `actions/checkout`. The log shows that order. It has `defaults.run.shell: bash`, runs clippy `-D warnings` and then `cargo test --all-features --no-fail-fast`, and mentions no `REQUIRE` variable.
- **Docs:** the toolchain brief bullet and the CHANGELOG `### CI` entry are present and accurate.

**Check 2, Unix unchanged (AC2).**
- On Unix, `walked(typed, below)` is `format!("{typed}/{below}")`, because `MAIN_SEPARATOR_STR` is `/` and replacing `/` with `/` changes nothing. `shown` is `naive_safe_text`, which leaves printable ASCII without `\` or `"` unchanged. So every expected label in `tests/cli.rs` is the old string on Unix.
- The hostile names contain no `/`. On Unix `hostile_names()` keeps all 11, and the test asserts that count.
- The `walk.rs` tests build their labels with `Path::join` and `MAIN_SEPARATOR`, which give the same text on Unix.
- `fuzz_layout`:
  - `cli_claim` is the identity on Unix.
  - The hostile-bytes assertion now reads the raw seed split on NUL. That equals `split_args`, so on Unix it is the same fact as the old `h.args` check.
  - `fuzz/shared/cli_invariants.rs`'s `received` is the identity under `cfg(unix)`.
- The five `cfg` fixes add only `#[cfg(unix)]` or `cfg(not(unix))` branches, and the Unix code is the same. No `#[allow]` was added.
- `src/` changes only test modules and a `#[cfg(unix)]` on a constant.
- `just api-check` passes: snapshot unchanged, 1481 lines.
- Locally I ran `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 cargo test --all-features --no-fail-fast --test cli --test fuzz_layout --test ci_layout --bin exif-audit`. Results: 41 + 15 + 36 + 117 passed, 0 failed, 0 SKIP lines.
- I did not rerun the full suite. CI on fb3f5433 reports 2498 passed, 0 failed, 35 ignored on both Linux and macOS, matching the builder's local count (2483 + 15).

**Check 3, the Windows fixes are honest.**
- **Hostile names:** the Windows filter drops names with a control character or one of `< > : " / \ | ? *`. Of the 11 names, that removes 3: newline, double quote and tab. None of the 11 has a trailing dot or space or a reserved device name. The test asserts 11 names on Unix and 8 on Windows, so the filter cannot leave an empty set and pass vacuously. JSON and CSV are still checked for the remaining 8.
- **CLI-argument seeds:** they are never skipped. On Windows the harness feeds the `from_utf8_lossy` text, the same rule `os()` already used. `cli_claim` maps each `\xff` or `\xfe` to `\u{fffd}`, one per invalid byte, which matches the lossy conversion.
- **`walk.rs` restore test:** it canonicalizes both sides, as the spec allows.
- **Unix-only cases:** the non-UTF-8 usage case and the `args.rs` hostile arguments are dropped only off Unix, because such arguments cannot exist there.
- No assertion is removed by a `cfg`.

**Check 4, the guard and its red proofs (AC3).**
- `cargo test --test ci_layout`: 15 passed (6 checks and 9 red proofs).
- I compiled a copy of `tests/ci_layout.rs` in scratch, with a probe that runs all six checks on each of the nine mutants. Every mutant differs from the control, and only its own check fails:
  - 1 and 2: toolchain;
  - 3 and 4: rust-stable;
  - 5: longpaths;
  - 6 and 7: platform;
  - 8: gitattributes;
  - 9: scripts.
- On the unmutated text, all six checks report zero problems.

**Check 5, the scripts (AC4).**
- `just sys-check`: ok, 1 crate in the tree.
- `just sys-check-red-proof`: ok. The clean tree passes, and the canned tree fails, naming `libz-sys v1.1.0`.
- `just example-smoke`: ok. Control `ec3a488f` with `none` gives `jpg|Unknown (a)|a`; the check with `all_pii` gives `jpg`.
- I broke it myself, in scratch copies of the script:
  - `CHECK_POLICY=none` fails with exit 1.
  - With the control's output cut to 64 bytes, ExifTool prints only `jpg`, and the control fails with exit 1. So the control does fail when ExifTool cannot read the file's metadata.
- Every ExifTool call goes through `limited`, which uses `timeout`, `gtimeout` or perl `alarm` with 30 s. The hash comes from `--hashes`, and `cargo build --release --locked --examples` runs.

**Check 6, CI (AC1), run 51755233945 on `fb3f5433`.**
- The run concluded success, with all 33 jobs successful:
  - `test`: 1386 s;
  - `test-macos`: 1614 s;
  - `test-windows`: 1066 s;
  - `sys-crates`: 16 s;
  - `example-smoke`: 33 s;
  - `oracle-records`: 549 s;
  - `msrv`: 548 s.
  The other jobs and the 13 fuzz-smoke legs passed too; the builder's handback lists their times.
- **macOS log:** 0 SKIP lines and 64 result lines: 2498 passed, 0 failed, 35 ignored.
- **Windows log:** clippy ran, then the tests. 64 result lines: 2407 passed, 0 failed, 2 ignored.
- Windows also printed 0 SKIP lines, as does the `msrv` job, which the spec gives as the model. The oracle skip message is stderr that libtest captures for passing tests.
- The two later runs (on `96b15bc4` and `8fa0bca8`, Markdown only) were still in progress when I read them. I did not poll them.

**Check 7, gates (AC5).** Each of these exits 0:
- `RUSTUP_TOOLCHAIN=stable just lint`;
- `cargo +stable clippy --all-targets --all-features -- -D warnings`;
- the same with `--target x86_64-pc-windows-msvc`, which prints 0 warnings;
- `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`;
- `just validate`, with 83 artifacts;
- `just api-check`;
- `just lint-fuzz`, which I ran as an extra check.

**Check 8, decision drift.** `just decisions-audit --changed` found a clean tree and fell back to `origin/main...HEAD`. That base lists every DEC whose scope the branch's files touch.
- **DEC-028:** consistent. Its four allowed forms are enforced, the pin is set once, and `release.yml` is left to DEC-016.
- **DEC-016:** `release.yml` is untouched.
- **DEC-011 (the CLI):** no output change; only tests and `cfg` changed.
- **DEC-004 (the fuzz crate):** `cli_invariants` is unchanged on Unix, and `lint-fuzz` passes.
- **DEC-027:** the snapshot is unchanged.
- The other DECs are listed only because of path globs; this branch touches none of their behaviour.

### Cost self-report

- **Tokens (total):** null. The orchestrator records it from the transcript.
- **Estimated USD:** null
- **Duration (minutes):** null. The orchestrator records it.
- **Source of the number:** none available to this agent.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** I accept the builder's listed deviations. Each is within the spec's intent:
  - a fourth `app.just` recipe, `ci-layout`;
  - `--no-fail-fast` on Windows;
  - the existing `test` and `oracle-records` installs moved to the composite action;
  - `walked(typed, below)`.

  One small mismatch is in the spec, not the build. The spec places a "does not need to be mutable" warning at `walk.rs:530`, but that line was the unused `std::io::Read` import. The Windows clippy run is now clean, so all five warnings are gone.
- **Follow-up work identified (non-blocking):**
  - The example smoke's check half does not prove ExifTool read the whole stripped file. In scratch, I cut the `all_pii` output to 64 bytes. ExifTool then still printed only `jpg`, with no `Error` and exit 0; with `-Warning` it shows `JPEG format error`. So a truncated emit would pass the check. The script does what the spec says; the spec's phrase "proves ExifTool read the file" is too strong. A later spec could add a structural check. One option is comparing the stripped size with the control, or checking `all_pii`'s reported `bytes_removed`. A plain `-Warning` check will not work, because the seed already warns `Bad length ICC_Profile` unstripped.
  - The red proofs each call only their own check, so "only its own check fails" holds today but is not asserted. A shared helper that runs all six checks per mutant would assert it. My scratch probe shows it holds.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Very little. "Skips are loud" on Windows can't be seen in a passing CI log, because libtest captures the stderr of passing tests. The `msrv` job looks the same, so it was not a defect, but it took a moment to confirm.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. One fact would have helped: `gh api .../jobs/<id>/logs` refuses output that has terminal escapes, so use `gh run view <run> --log --job <id>`.

3. **If you did this task again, what would you do differently?**
   — I would write the all-checks-per-mutant probe first. It answers check 4 in one run.
