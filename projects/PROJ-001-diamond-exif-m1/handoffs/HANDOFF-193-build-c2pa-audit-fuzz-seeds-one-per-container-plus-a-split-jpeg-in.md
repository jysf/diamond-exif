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
  id: HANDOFF-193
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-18
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-068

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
  status: completed                   # completed | blocked | rejected
  agent: claude-sonnet-5-5                    # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                    # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: chore/spec-068-c2pa-audit-seeds
  pr: 113
  completed_at: 2026-12-18               # YYYY-MM-DD
  notes: "tokens_total left null: the orchestrator records it, per the handoff. See Handback for two measured observations (budget_oracle takes 2 names not 4; the inventory replay is set-based)."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-193: C2PA audit fuzz seeds, one per container plus a split JPEG (SPEC-068) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-068 to `claude-sonnet-5-5` (implementer) for **build**. The spec is designed and measured: four seeds, two inventory records re-recorded (additions only), 13 pins updated, one new test. No library change. Build it red then green.

- **Branch** `chore/spec-068-c2pa-audit-seeds` from `origin/main` `ec8715c6`; the design commit is on it. Open no PR (the architect does).
- Read first, in order: `AGENTS.md`; the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-068-c2pa-audit-fuzz-seeds-one-per-container-plus-a-split-jpeg-in.md` (all of it: "Decided at design", the binding "Measured at design" table, AC1–AC6, Failing Tests, Notes); `tests/support/c2pa_shapes.rs` (`fixture`, `our_names`) and `tests/c2pa_oracle.rs`; `tests/support/inventory_corpus.rs` (how `fuzz/seeds/audit` is split into the `seed-audit` and `png-webp` corpora).
- The design's scratch clone `/private/tmp/claude-501/spec068d/repo` holds the measured state (seeds added, records re-recorded, run logs `run1.txt`/`run2.txt` one level up). Use it to compare, not to copy commits from.

## Work order

1. **Red.** Add the new test `c2pa_audit_seeds_are_the_spec_059_fixtures` in `tests/c2pa_oracle.rs` (AC1). Commit it alone as red (it fails: the seed files are missing). Show the failure.
2. **Seeds and records.** Write the four seeds from `c2pa_shapes::fixture(..)` with a throw-away writer you do not commit (`jpeg-c2pa`←`jpeg-c2pa`, `jpeg-c2pa-split`←`jpeg-split`, `png-c2pa`←`png-c2pa`, `webp-c2pa`←`webp-c2pa`). Run `just oracle-record` once (ExifTool 13.55 on PATH, under an alarm). The diff must be additions only in `tests/oracle-fixtures/exiftool-inventory/seed-audit.txt` and `png-webp.txt`; anything else, stop and report.
3. **Green.** Update the 13 pins in the spec's table to the measured values, and any comment or assertion message that enumerates the corpus. Update the `tests/c2pa_oracle.rs` header comment (the shapes are now also `audit` seeds) and add a SPEC-068 line to the notes of question `spec-059-audit-seeds-vs-pinned-records` in `guidance/questions.yaml`.
4. **AC3 red-proof.** In a scratch copy or in memory (not committed), drop one `JUMDLabel` line from the `jpeg-c2pa` section of `seed-audit.txt` and show the inventory replay fails naming `jpeg-c2pa`; do the same for `audit-png-c2pa` in `png-webp.txt`. Report the output.
5. **Full suite** `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 0 failed, 0 `SKIP`. If any test outside the 13 (and the new one) moves, stop and report it rather than re-pinning it.
6. `just fuzz-smoke audit` (60 s), the AC6 gates, then the handback.

## Deviations

Scope changes are the architect's. If a pin cannot be updated as measured, a record line changes or disappears, or a further test moves, stop at that point and report it in the handback with the evidence.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, every call under an alarm.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` with absolute paths; scratch under `/private/tmp/claude-501/spec068-build/`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.
- `just test` stops at the first failing binary; use `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` for the full count.
- Commit messages end `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables
A red commit, green commit(s), all gates green, the handback filled, everything pushed to `chore/spec-068-c2pa-audit-seeds`.

## Out of Scope
The spec's Non-Goals: library or fuzz-model changes, seeds for other targets, new C2PA oracle fixtures, HEIC/TIFF C2PA, corpus filter changes.

## Return Criteria — how to hand back
1. Fill the `handback:` front matter: `status`, `agent`, `basis: agent-result`, `branch`, `pr: null`, `completed_at`, and `tokens_total: null` with a note that the orchestrator records it.
2. Fill the `## Handback` section: commits, the red failure output, evidence per AC (with the record diff summary and the red-proof output), any further test that moved, gates, deviations.
3. Set both statuses → `completed`; run `just advance-cycle SPEC-068 verify` and tick `- [x] build` in the timeline.
4. Commit and push.
5. Reply with that summary.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-068-c2pa-audit-seeds`, PR #113 (opened by the architect)
- **Completed at:** 2026-12-18
- **All acceptance criteria met?** yes (AC3 with an observation, below)
- **Commits:** `7ccb4dd2` red test; `80b932a0` seeds and re-recorded records; `ca49487e` re-pins, header comment, question note.
- **Red:** `c2pa_audit_seeds_are_the_spec_059_fixtures` failed with `seed .../fuzz/seeds/audit/jpeg-c2pa is missing: No such file or directory (os error 2)`.
- **AC1:** the four seeds (123, 143, 177, 152 bytes) written from `c2pa_shapes::fixture(..)` by a throw-away test (not committed); the new test passes (bytes equal, region names `c2pa` / `c2pa c2pa` for the split).
- **AC2:** `just oracle-record` changed only `seed-audit.txt` (+14) and `png-webp.txt` (+24); 0 deletions; sections `jpeg-c2pa`, `jpeg-c2pa-split`, `audit-png-c2pa`, `audit-webp-c2pa`.
- **AC3:** with the records re-recorded, replay and live pass with no new divergence entry. Red-proof: dropping ONE `JUMDLabel` line (each section holds two identical triples) leaves the replay green (it compares sets). Dropping both `JUMDLabel` lines fails the live tests: `live_inventory_parity_on_the_seed_corpora`: "seed-audit/jpeg-c2pa: the live listing differs from the committed record" and `png_webp_live_parity`: "png-webp/audit-png-c2pa: the live listing differs from the committed record". The replay tests stayed green in both runs.
- **AC4:** run1 (seeds + records, before re-pin): exactly 13 failed, the 13 named tests. After re-pinning: 2304 passed, 0 failed, 0 `SKIP` (`DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`). No test outside the 13 moved.
- **AC5:** `just fuzz-smoke audit` 60 s: 140565 runs, exit 0; `fuzz/Cargo.lock` unchanged.
- **AC6:** `just lint`, `lint-fuzz`, `cargo fmt --check`, stable clippy `--all-targets -D warnings`, `lint-no-allow`, `forbid-unsafe`, `doc`, `mutation-oracle`, `validate`, `cost-audit` all exit 0.
- **Further pins inside the 13 tests (same tests, not new ones):** `inventory_oracle::distinct_inputs_are_counted_once...` also pins per-corpus counts `[71,41,36,45,94]` -> `96`, distinct 202 -> 204, audit-only canonical shapes 13 -> 15; `class_s...` also `distinct_inputs().len()` 202 -> 204; `mutation_oracle::inventory_probe_control_run...` also `keys.len()` 201 -> 203.
- **Difference from the table:** `budget_oracle::existing_records_and_seeds_are_byte_identical` adds 2 names (`jpeg-c2pa`, `jpeg-c2pa-split`), not 4, because `check_dir` filters `png-*`/`webp-*` out of the on-disk list (the `fuzz_layout` list takes all 4).

### Cost self-report

- **Tokens (total):** null; the orchestrator records it
- **Estimated USD:** null
- **Duration (minutes):** about 75 (full suite takes ~12 min per run)
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** the budget_oracle name count and the replay-versus-live red-proof, above.
- **Follow-up work identified:** the inventory replay does not notice one dropped duplicate line; only the live byte comparison does.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The AC3 red-proof wording expects the replay to fail; it is set-based and the live test is what catches it. The table did not list the extra per-corpus pins inside the 13 tests.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That `check_dir` in budget_oracle filters `png-`/`webp-` names.

3. **If you did this task again, what would you do differently?**
   — Run the suite once in the background while re-pinning, and diff the failure list against the table straight away.
