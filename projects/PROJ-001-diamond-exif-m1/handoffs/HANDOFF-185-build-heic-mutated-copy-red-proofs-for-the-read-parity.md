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
  id: HANDOFF-185
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-17
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-065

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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: chore/spec-065-heic-mutated-copy-red-proofs
  pr: 110
  completed_at: 2026-12-17               # YYYY-MM-DD
  notes: "tokens_total is null: the orchestrator records it from the session transcript. Build made no src/ or record change."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-185: HEIC mutated-copy red-proofs for the read parity (SPEC-065) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-065 to `claude-sonnet-5-5` (implementer) for the **build** cycle. You share no memory with the architect; this file and the files it names are your whole context.

- **Branch** `chore/spec-065-heic-mutated-copy-red-proofs`, from `origin/main` `1a761362`. The design commit is on it; a PR will be open for it (the architect opens it).
- Read first, in order:
  1. `AGENTS.md` (conventions; the five-lint deny set, no `#[allow]`, oracle discipline);
  2. the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-065-heic-mutated-copy-red-proofs-for-the-read-parity.md`, all of it. **"Measured at design" is binding**: the ten needles, replacements, fixtures and outcomes;
  3. `tests/webp_mutation_oracle.rs`, the pattern you copy;
  4. `tests/support/probe.rs` (the probe crate and `PROBE_MAIN`), `tests/heic_oracle.rs` (`ours_fixture`, `theirs_fixture`, `compare`), `tests/support/oracle.rs` (`heic_names`, `read_heic_all`, `compare_heic`, `heic_pin_record`).

## What to do

1. **Red commit:** add `tests/heic_mutation_oracle.rs` with every test the spec's "Failing Tests" lists, and nothing in `tests/support/probe.rs` yet. Run it and keep the printed failures: the controls must fail because the probe has no HEIC mode. Commit the red state alone.
2. **Green commit:** add the probe's HEIC mode (spec "Outputs"), extend `app.just`'s `mutation-oracle` recipe, update docs that list the mutation-oracle files. All eleven tests pass.
3. **Do not change an assertion to fit an outcome.** If a mutant's result differs from the table, stop on that mutant, keep its printed `MUTANT RESULT` line, and report it as a deviation. The design-time logs are at `/private/tmp/claude-501/spec065d/h*.log` (read-only for you).
4. **Prove each assertion bites (at least three):** for three H-tests, change the expected selector list by one entry in a scratch copy and show the test fails; revert.

No `src/` change. No record change. Leave `fuzz/Cargo.lock` unmodified.

## Gates (after the last source edit)

`just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just mutation-oracle`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`), the new file once more with ExifTool off `PATH` (AC5: passes, no `SKIP`), then `just validate` and `just cost-audit` after the handback edit. Report `git diff --stat origin/main -- src tests/oracle-fixtures` (must be empty).

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 is not needed by this file. If you run it, never read its source, never pass `-m`, and run every call under `alarm 30`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository. Scratch under `/private/tmp/claude-501/spec065-build/`.
- Never run a bare `git stash`. Never edit `decisions/INDEX.md`. Never kill a process you did not start. Never merge, open a PR or enable auto-merge. Leave no background processes.
- Commits end `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables

Red and green commits, pushed; the handback filled with SHAs, the printed red failures, each H-test's `MUTANT RESULT` lines against the table, the assertion-bite evidence, diff evidence, gates and deviations.

## Out of Scope

Everything in the spec's Non-Goals: new fixtures or records, byte mutations, live ExifTool variants, writer mutants, count-only faults, any reader change, audit wiring.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `basis: agent-result`, `branch`, `pr` (the PR number the architect gives on the branch, or null), `completed_at`, and `tokens_total: null` with a note that the orchestrator records it. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`. Advance the spec: `just advance-cycle SPEC-065 verify`; mark `- [x] build` in its timeline.
4. Commit and push.
5. Reply with SHAs, red failures, results per mutant, gates and deviations.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** chore/spec-065-heic-mutated-copy-red-proofs / #110
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** yes. Red commit a0580421 (file alone: 11 of the 12 new tests fail, the controls because the probe's TIFF fallback answers `PARSE-ERROR NotTiff` on a HEIC; the marker guard passes). Green commit adds the probe's HEIC mode and the recipe.
- **Mutant results** (all as the design table, printed `MUTANT RESULT` lines): H1 reads nothing on both fixtures (Make and the GPS pair named on gps-ne-le); H2 and H3 read nothing, control fixture clean; H4 exactly the 8 ExifIFD selectors and the GPS pair, all `ours = None`; H5 exif-basic reads nothing, xmp-basic CreatorTool only; H6 all 20 Exif selectors both sides `Some`, the other order clean; H7 CreatorTool only, xmp-basic clean; H8 udta-rmkn reads nothing, item-then-rmkn the 16 last-wins, rmkn-then-item the 4 first-wins; H9 icc-valid ICC only, icc-junk one stale `heic-icc-profile-not-validated`; H10 xmp-basic CreatorTool only, xmp-garbage one stale `heic-xmp-content-not-parsed`.
- **Assertion bite:** scratch edit of one expected entry made H4 (GPS longitude dropped), H7 (ICC added) and H9 (XMP added) fail; reverted.
- **Gates:** lint, lint-fuzz (fuzz/Cargo.lock unchanged), fmt, clippy +stable, lint-no-allow, forbid-unsafe, doc, mutation-oracle (4 files) pass; `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` 2227 passed, 0 failed, 0 SKIP; new file with exiftool off PATH: 38 passed, no SKIP. `git diff --stat origin/main -- src tests/oracle-fixtures fuzz/Cargo.lock` empty.

### Cost self-report

- **Tokens (total):** null (the orchestrator records it)
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - No measured outcome differed. One addition: `controls_are_green` also touches `oracle_heic::WARNING_FIXTURES`, `WARNINGS_RECORD` and `unwrapped_name` (three items unused by this crate; clippy `-D warnings` rejects them and the repo forbids `allow`). Not in the red commit, so clippy fails on that commit alone.
- **Follow-up work identified:** none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing; only the dead-code lint on the shared fixture module.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That oracle_heic.rs has no dead_code allow, unlike oracle_webp.rs.

3. **If you did this task again, what would you do differently?**
   — Run clippy on the red commit before committing it.
