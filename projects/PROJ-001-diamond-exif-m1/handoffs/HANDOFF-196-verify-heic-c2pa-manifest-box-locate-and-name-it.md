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
  id: HANDOFF-196
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-18
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-069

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

# HANDOFF-196: HEIC C2PA manifest box: locate and name it (SPEC-069) (verify, round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-069 to an independent
`claude-opus-5-5` (verifier) for **verify round 1**. You did not design or
build it. Check every claim against git, disk and ExifTool yourself. You make no
code changes. You return exactly one verdict.

- **PR #116**, branch `spec/heic-c2pa`, from `origin/main` `0a9ce3bc`.
- **Commits:**
  - design `cb79e06f`, advance `75fafc71`;
  - red `63c4afbf`;
  - green `430ea1cc`;
  - handback `e32999d6`;
  - build cost `ae9e0a96`. The verify-handoff commit is on top.
- **Read first:**
  1. `AGENTS.md`.
  2. The whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-069-heic-c2pa-manifest-box-locate-and-name-it.md`.
     Its "Measured at design" table, "The rule", AC1–AC7 and Failing Tests
     are what you judge against.
  3. The build handoff HANDOFF-195 and its `## Handback`.
  4. `tests/support/c2pa_shapes.rs` and `tests/c2pa_oracle.rs`.

## What to check

1. **The rule in the code.** Read `src/heic/walk.rs` (`C2PA_BMFF_UUID`,
   `c2pa_jumbf`, the top-level `uuid` arm) against "The rule" clauses 1–3,
   check by check:
   - top level only;
   - fewer than 4 bytes of version/flags;
   - the first NUL;
   - exactly `manifest`;
   - 8 offset bytes;
   - the rest, possibly empty.
   Confirm that only `get` and checked arithmetic are used, that a box not
   located adds no issue and no count, and that it does not end the walk.
2. **AC1, the reader tests.** Read the new tests in `tests/heic_metadata.rs`.
   - The expected offsets and `data` pointers must come from the test's own
     construction arithmetic, not from the reader.
   - Every check of rule 2 has a case.
   - Each case asserts that the base file's issues, `unread_boxes()` and Exif
     blocks are unchanged.
3. **AC2, the oracle and the record.**
   - `git diff 0a9ce3bc HEAD -- tests/oracle-fixtures/exiftool-c2pa/records.txt`
     must be additions only: the 32 `## heic-…` sections, after the 23
     unchanged ones.
   - Run `just oracle-record` in a clean clone and confirm `git status` stays
     empty.
   - Compare the 32 rows' `ours`, class and relation with the spec's table and
     AC2's relation lists, row by row.
   - Run ExifTool yourself on at least A, E, T, P, AG, F and AH, written out
     from `c2pa_shapes::fixture(..)` by a throw-away test.
4. **The judge's new code.**
   - J6 lives partly in a new `judge_control(row, sections)`. Confirm that both
     the replay and the live test call it, so neither path can skip the
     control.
   - The builder skips J5's "class none needs a JUMBF warning" for `Unread` and
     `OursOnly` rows. Confirm that J5's **container-warning** check still
     applies to those rows: run `red_j5_the_heic_container_warning` on an
     `Unread` row too, in scratch.
   - Run every J6/J7 red test yourself. Each must fail naming its check.
5. **AC5, the fuzz models.**
   - `fuzz/shared/heic_box_invariants.rs` must compute the rule from the bytes
     without calling the reader (`c2pa_jumbf_start`). Check that it is typed
     independently: a different implementation, not a copy of `c2pa_jumbf`.
   - `audit_invariants::derive_heic` maps `Jumbf` with `model_is_c2pa`.
   - Re-run the builder's mutant (drop the `manifest` check from the model) in
     scratch, and make a second mutant of your own that drops the top-level
     restriction. Both must go red.
6. **AC6, the seeds.**
   - The three `heic_boxes` seeds and their `audit/heic-c2pa-*` copies are
     byte-identical to `heic-c2pa`, `heic-other` and `heic-purpose-merkle`.
     Hash them.
   - `examples/fuzz_seeds.rs` regenerates them unchanged.
   - Rule on the builder's deviation: `fuzz_layout`'s
     `heic_boxes_seeds_are_the_builders_byte_for_byte` checks only a count for
     the three new seeds, and relies on `c2pa_oracle` for the bytes. Is every
     seed still pinned byte for byte somewhere?
   - Confirm that the three new files
     `tests/oracle-fixtures/exiftool/heic-seed-c2pa-*.txt` are what the
     existing HEIC seed oracle writes for every `heic_boxes` seed, and that a
     test reads them.
7. **The pins.** Read every changed assertion in `tests/fuzz_layout.rs`,
   `audit_model.rs`, `policy_preview.rs` and `heic_oracle.rs`. Each must follow
   from three added seeds, with nothing removed or loosened.
8. **The builder's five decided rules.** Re-run each against ExifTool 13.55 (its
   files are in `/private/tmp/claude-501/spec069-build/m/`, or rebuild them):
   - an empty purpose;
   - version/flags `FF`×4;
   - offset `FF`×8;
   - under `moov/trak`;
   - an empty purpose and then a good box.
   Confirm ours agrees with each, and that none makes us read less than
   ExifTool.
9. **Docs.**
   - The DEC-026 amendment states clauses 1–5 of the spec's rule faithfully,
     including the three recorded differences (E, AG, T).
   - The DEC-006 bullet points to it.
   - The CHANGELOG and README entries are accurate.
   - `decisions/INDEX.md` and `fuzz/Cargo.lock` are untouched.
10. **Gates at the tip:**
    - `just lint` and `just lint-fuzz` (the lockfile must stay unchanged);
    - `cargo fmt --check` and `cargo +stable clippy --all-targets -- -D warnings`;
    - `just lint-no-allow`, `just forbid-unsafe` and `just doc`;
    - `just mutation-oracle`;
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: report the
      pass count; it must show 0 failed and 0 `SKIP`. The builder reported 2318.
    - `just validate` and `just cost-audit`;
    - `just fuzz-smoke heic_boxes` and `just fuzz-smoke audit`, 60 s each;
    - `gh pr checks 116`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS
  has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and run every
  call under `alarm 30`.
- Put scratch work under `/private/tmp/claude-501/spec069-verify1/`, in a clean
  clone with its own `CARGO_TARGET_DIR`.
- The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
  Never `cd` to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never
  merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict:
- ✅ APPROVED, at a SHA;
- ⚠ PUNCH LIST, with items sized S/M/L, each with its file, line and fix;
- ❌ REJECTED.

Put the evidence for each check, and a ruling on each builder deviation, in
this file's `## Handback`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: 116` and
     `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with the verdict and the evidence.
3. Set both statuses to `completed`. Commit this file only, and push to
   `spec/heic-c2pa`. Do not advance the cycle; the architect does.
4. Reply with the verdict and a summary.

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
