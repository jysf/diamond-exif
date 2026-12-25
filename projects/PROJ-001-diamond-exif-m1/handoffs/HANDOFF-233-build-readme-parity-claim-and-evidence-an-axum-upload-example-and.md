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
