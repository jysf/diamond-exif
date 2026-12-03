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
  id: HANDOFF-105
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-03
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-043

project:
  id: PROJ-001
  stage: STAGE-016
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
  tokens_total: 126376
  estimated_usd: null
  duration_minutes: 3
  branch: feat/spec-043-fuzz-lock-docs
  pr: https://github.com/jysf/diamond-exif/pull/82
  completed_at: 2026-12-03
  notes: "One part, one subagent (claude-sonnet-5-5). The orchestrator recorded the harness figure: 126,376 tokens, 22 tool calls, 158 s. PR #82 at 109ba30."
  synced_at: 2026-12-03
---

# HANDOFF-105: Fuzz lock and crate docs (STAGE-016 review findings #6 and #7)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-043 to `claude-sonnet-5-5` (implementer) for the **build** cycle, in one part: AC1 to AC6, red then green, ending with the PR opened. The design is done; the spec's *Design measurements* are the facts to start from. If one does not reproduce, add a question to `guidance/questions.yaml`, stop and report.

## Context the Receiving Agent Needs

Read in this order:
1. `AGENTS.md` §12, §13, §15 "During build" and "During ship".
2. `guidance/toolchain-brief.md`, `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-043-*.md`**: the source of truth (Context, Goal, Design measurements, Inputs, Outputs, AC1 to AC6, Failing Tests, Non-Goals, Notes).
4. `projects/PROJ-001-diamond-exif-m1/stages/STAGE-016-*.md` Design Notes items 6 and 7 (the external review's findings and the triage evidence).
5. The files in the spec's Inputs.

### Constraints

- `test-before-implementation`: the red commit holds the new layout tests (red on the stale lock) and the `--locked` flag (so `just lint-fuzz` is red); the green commit regenerates the lock and rewrites the crate introduction.
- `no-new-top-level-deps-without-decision`; `#![forbid(unsafe_code)]`; `src/` doc comments only.
- **New rule this spec creates:** `fuzz/Cargo.lock` is committed and kept current. Do **not** restore it after a run; if a run changes anything other than the `exif-core` version line, stop and report.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH; clippy also on latest stable (`just lint-fuzz` already pins `+stable`).
- Never pass `-m` to ExifTool. Never commit `decisions/INDEX.md`. Never `git stash` bare.
- Run anything over about 2 minutes in the background, and wait for it to finish before reporting. Leave no background processes.

### Housekeeping

- Work on `feat/spec-043-fuzz-lock-docs` (already checked out; it holds the frame and this design). Commit, push, and open the PR against `main`. If PR #81 (the stage frame) has not merged, say in the PR body that it includes the frame commits.
- Commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`; the PR body ends with `🤖 Generated with [Claude Code](https://claude.com/claude-code)` and names HANDOFF-105, SPEC-043, STAGE-016, PROJ-001.

## Expected Deliverables

- AC1 to AC6 met, red then green; the PR opened.
- **In the handback:** red and green SHAs; the red output of each new test and of `just lint-fuzz --locked` on the stale lock; the one-line `fuzz/Cargo.lock` diff; the new crate introduction, and for each claim in it the module or CHANGELOG line it rests on; `just doc` on 1.90.0 and stable; `git status` clean after `just lint-fuzz`; why no `[Unreleased]` entry; any deviation.

## Out of Scope

- Any library or CLI behaviour change; other dependency updates; module docs beyond the crate introduction; STAGE-016's other findings.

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

- **Branch / PR:** feat/spec-043-fuzz-lock-docs, https://github.com/jysf/diamond-exif/pull/82
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** yes
- **SHAs:** red 42c7bd3, green b591355.

**Red evidence (at 42c7bd3 on the stale lock `exif-core 0.0.0`):**
- `fuzz_lock_names_the_released_version` FAILED: `["fuzz/Cargo.lock exif-core is not 0.2.0-alpha.1: run `cargo update -p exif-core --manifest-path fuzz/Cargo.toml` and commit it"]`.
- `fuzz_clippy_and_lint_fuzz_read_the_lock_locked` FAILED (before the flag was added): `CI fuzz clippy is not --locked: - run: cargo clippy --manifest-path fuzz/Cargo.toml --all-targets -- -D warnings`.
- `just lint-fuzz` with `--locked` on the stale lock (stable cargo wording): `error: cannot update the lock file .../fuzz/Cargo.lock because --locked was passed to prevent this`, recipe exit 101. (1.90.0 `cargo check --locked` words it "needs to be updated", as the spec measured.)
- `red_proof_fuzz_lock_version_mismatch_is_rejected` is built to pass on any lock: it rewrites the exif-core version line to 9.9.9 and 0.0.0, and renames the entry, and requires the matching message each time (so it is green at the red commit by design; the first test is the one red on the real lock).

**Green evidence (b591355):**
- `fuzz/Cargo.lock` diff: one line, `version = "0.0.0"` to `version = "0.2.0-alpha.1"` for `exif-core` (`cargo update -p exif-core --manifest-path fuzz/Cargo.toml`, "Locking 1 package"). `cargo check --locked --manifest-path fuzz/Cargo.toml --all-targets` passes on 1.90.0.
- `just lint`, `lint-fuzz` (stable clippy, `--locked`, no lock rewrite), `lint-no-allow`, `forbid-unsafe`, `deny`, `deny-fuzz`, `doc`, `validate`, `cost-audit` pass; `cargo fmt --check` on both graphs; `cargo test --test release_layout` 36 passed.
- `just doc` (now without `--lib`) on 1.90.0 and `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps` on latest stable pass; clippy on latest stable passes for both graphs (fuzz with `--locked`).
- `git status` after `just lint-fuzz`: only the intended edits, no restore needed; the lock stayed at the one-line diff.
- The `src/` diff is `//!` lines only (`src/lib.rs`).

**New crate introduction and what each claim rests on:**
- "panic-free, pure-Rust, zero-copy ... reader, privacy auditor and stripper. Pre-release: the API may change between `0.2.0-alpha.N` versions, so pin one exactly." Rests on CHANGELOG `[0.2.0-alpha.1]` opening paragraph (DEC-024).
- Reading: TIFF, JPEG, PNG, WebP read tolerantly, one issue at a time (DEC-001); `jpeg::read`, `png::read` (DEC-017, DEC-018), `webp::read` (DEC-019); Exif through the same TIFF engine; XMP, ICC, IPTC and other regions located and borrowed, never decoded. Rests on CHANGELOG "PNG and WebP reading (SPEC-028..030)" and the JPEG `read` entry (SPEC-010), and on `src/{jpeg,png,webp}/metadata.rs`.
- Auditing: `audit::audit` sniffs the container and builds a read-only audit of any of the four (inventory, findings by category, health): `src/audit/mod.rs` module docs (line 1-14) and CHANGELOG SPEC-032. `audit::preview` shows what each `StripPolicy` would remove: `src/audit/preview.rs:139`, CHANGELOG SPEC-039. `report` renders text, JSON and CSV: `src/report/mod.rs` docs. `exif-audit` never writes a file: CHANGELOG 0.1.0-alpha.1 and SPEC-039 ("The CLI still never writes a file").
- Stripping: `strip` and `sanitize` for JPEG, TIFF, PNG, WebP under a `StripPolicy` (five presets in `policy`, or a custom set): `src/write/mod.rs:404,516`, `src/policy.rs` (`StripPolicy`, `PRESETS`, `Custom`), CHANGELOG SPEC-037 and SPEC-038. They fail closed, typed refusal with no bytes, output checked before return: CHANGELOG SPEC-037/038 and the `verify` step in `src/write/mod.rs`. `write::exif_block`: unchanged wording (DEC-014, DEC-015), CHANGELOG SPEC-025.
- Removed: "The audit does not read PNG yet" and "the audit does not read WebP yet".

**Why no `[Unreleased]` entry:** the spec is test, CI and docs only, with no user-visible behaviour (AGENTS.md "During ship"; spec Outputs and Non-Goals). The `src/` change is doc comments.

### Cost self-report

- **Tokens (total):** null. A subagent cannot read its own token count; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 25
- **Source of the number:** none available to the subagent (harness report, recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The CI `doc` job (`ci.yml`) also dropped `--lib`, so it still mirrors `just doc` (the spec said it keeps running `just doc` or its exact command).
  - `fuzz_clippy_and_lint_fuzz_read_the_lock_locked` is a third layout test, added so the `--locked` flags cannot be dropped silently; it reads CI's fuzz clippy line and the `lint-fuzz` recipe as text.
  - The fuzz smoke step (`ci.yml` near line 193) goes through `cargo fuzz` and was left unchanged; only fuzz clippy is `--locked`, as the spec lists.
  - The red-proof script comment now says the lock is committed and that the proof copies none by design.
- **Follow-up work identified:** none. The release spec for the next version must update both `Cargo.lock` and `fuzz/Cargo.lock` (the new test names the cause).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing slowed the build. The "red on a mutated copy, and on the real pre-fix lock" wording needed a choice: the mutation proof rewrites the version line whatever it is, so it holds on a stale or a current lock.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The stable cargo error text differs from 1.90.0's ("cannot update the lock file" against "needs to be updated"), which the handback quotes both ways.

3. **If you did this task again, what would you do differently?**
   — Nothing material. I would have added the `--locked` flags in the red commit before running the layout test, to capture the CI red output from the same run; here it was captured just before the flag was added.
