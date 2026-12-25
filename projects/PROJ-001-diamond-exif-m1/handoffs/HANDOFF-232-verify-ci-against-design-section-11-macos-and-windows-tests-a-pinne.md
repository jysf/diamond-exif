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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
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

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>
