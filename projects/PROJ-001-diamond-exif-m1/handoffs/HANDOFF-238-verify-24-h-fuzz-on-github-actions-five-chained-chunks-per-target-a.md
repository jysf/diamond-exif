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
  id: HANDOFF-238
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-25
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-084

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
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/fuzz-24h
  pr: "jysf/diamond-exif#132"
  completed_at: 2026-12-25               # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are left null: the orchestrator records both from the task notification. Approved with CI 51861551316 and trial run 51861549711 still queued at read time; see the Handback."                     # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-238: 24 h fuzz on GitHub Actions: five chained chunks per target, a stats record, a summary judge (SPEC-084) (re-verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-084 to `claude-opus-5-5`
(verifier) to **re-verify** the fix for HANDOFF-237's punch list. You did
not build or fix this. Return exactly one verdict: ✅ APPROVED (at a commit
SHA), ⚠ PUNCH LIST, or ❌ REJECTED.

- **Branch:** `spec/fuzz-24h`, draft PR jysf/diamond-exif#132.
  - The fix is `aaeeaf2e`. Before it, `425edb3a` was the last code commit,
    and HANDOFF-237 verified it with a punch list.
  - The orchestrator pushed `aaeeaf2e` to the throwaway branch
    `fuzz-long/trial-green-2` (run 51861549711) to check the push path
    after the seconds-expression change. The orchestrator deletes that
    branch.
- **Read first:**
  1. HANDOFF-237's `## Handback

*Filled in by the receiving agent (claude-opus-5-5, verifier).*

### Execution notes

- **Branch / PR:** `spec/fuzz-24h`, draft jysf/diamond-exif#132 (left draft, not merged).
- **Completed at:** 2026-12-25
- **All acceptance criteria met?** Yes, as far as can be shown now. AC4's CI run on the fix
  (51861551316, `aaeeaf2e`) and the push trial (51861549711) were both still `queued` when read
  once at 23:04–23:06 UTC. `Process` is green on `aaeeaf2e` and `0ed0bb06`.
- **For `verify`:** ✅ APPROVED, at `0ed0bb06` (last code commit `aaeeaf2e`). The orchestrator
  should confirm CI 51861551316 (or the CI run on the head) and trial 51861549711 green before
  the PR leaves draft.

### Evidence per check

**1. Each fix does what it says, and can fail**

- `./scripts/gate-audit.sh`: rc=0, 13 scripts scanned, no finding. HANDOFF-237 showed it rc=1 at
  `:337 [unguarded-grep]` before the fix.
- `just fuzz-long-red-proof`: rc=0. The control of 13 clean targets passes, and all 7 cases are red
  with the expected lines.
- Empty list, on a scratch copy in `/private/tmp/claude-501/spec084-reverify/`. The
  `FUZZ_CARGO_TOML` had two `[[bin]]` entries written `name="tiff_ifd"` and `name="audit"`
  (no spaces), and the record dir was empty:
  - the fixed script: `fuzz-long: no [[bin]] names read from fuzz/Cargo.toml`, rc=1;
  - the `425edb3a` script, same inputs: no output, rc=0 (the old vacuous pass, now red);
  - the real `fuzz/Cargo.toml` with the empty dir: `MISSING` lines, rc=1. The guard does not
    fire when names are read.
- The new expression is in 6 places, and all 6 are the same text,
  `${{ github.event_name == 'push' && '60' || inputs.chunk_seconds }}`: the workflow `env`
  (`fuzz-long.yml:29`) and `seconds:` for chunks 1–5 (`:42, :51, :60, :69, :78`). No
  `|| '60'` fallback remains.

**2. The expression on each path**

- GitHub's `&&` and `||` return an operand, not a boolean. `a && b || c` gives `b` when `a` is
  true and `b` is truthy, and `c` otherwise. `'60'` is a non-empty string, so it is truthy, and
  the falsy-`b` trap does not apply.
- **Push:** `true && '60'` gives `'60'`. Chunks get 60, and the summary requires 300.
- **Dispatch with the default:** `false && …` gives `false`, then `false || '17280'` gives
  `'17280'`. The summary step's case passes, and it calls `summary … 5 86400` (checked locally:
  `$((5 * 17280))` = 86400).
- **Dispatch with `chunk_seconds` empty or non-numeric:** `false || ''` gives `''`, the last
  operand, not a fallback. Shown locally:
  - `scripts/fuzz-long.sh chunk tiff_ifd 1 "" …` and `… 1 abc …`: the usage line, rc=2, with no
    record and no fuzzing;
  - the summary's case on `''`, `abc` and `' 17280'`: `chunk_seconds must be a number, got: …`,
    rc=1. On `17280` it gives 86400.
- **Which step fails first:** chunk 1's 13 `Fuzz` steps, after the nightly and `cargo-fuzz`
  installs (about 20–35 s into each leg). The three uploads find no files and are ignored. Chunks
  2–5 find no stats record, so they warn and skip, and they are green. The summary's `Judge the
  run` fails on the number check, and `A chunk job failed` fails too. The run is red, never green.

**3. The push path (run 51861549711, read once)**

- push, `fuzz-long/trial-green-2`, head `aaeeaf2e`, created 23:04:14Z.
- `status: queued`, with no conclusion yet, so the 13 `clean, 305 s in 5 chunks` lines cannot be
  checked.
- Judged from the rest: on a push, the expression gives the same `'60'` that the earlier
  `|| '60'` gave when `inputs` was null. The green trial 51856777803 at `425edb3a` showed 13 ×
  `clean, 305 s in 5 chunks` with that value. Nothing else on the push path changed.

**4. Nothing else changed**

- `git diff --name-only 425edb3a..aaeeaf2e`, and also `..HEAD`, lists:
  - `scripts/fuzz-long.sh` (+5 lines: the empty-list guard; 1 line: `|| true`);
  - `.github/workflows/fuzz-long.yml` (the 6 expressions);
  - `docs/fuzzing.md` (the crash-chain sentence, now accurate);
  - process files only: HANDOFF-236 (the two template questions removed), HANDOFF-237, HANDOFF-238,
    the SPEC-084 spec and its timeline.
- `fuzz-chunk.yml`, `ci.yml`, `tests/` and `src/` are untouched.

**5. Gates** (`RUSTUP_TOOLCHAIN=1.90.0`, `~/.cargo/bin` first)

- `cargo test --test ci_layout`: 28 passed. `--test fuzz_layout`: 117 passed.
  `--test release_layout`: 43 passed.
- `shellcheck scripts/fuzz-long.sh`: clean.
- `actionlint` on `fuzz-long.yml`, `fuzz-chunk.yml` and `ci.yml`: clean. Across all workflows,
  `actionlint` reports two shellcheck notes (SC2155, SC2012) in `release.yml:128,218`. Both are
  older than this branch: `release.yml` has no diff against `origin/main`.
- `just validate`: 85 artifacts valid, 378 parse.
- PR runs, read once:
  - Process 51861551123 (`aaeeaf2e`) and 51861688811 (`0ed0bb06`): **success**. HANDOFF-237's red
    Process is fixed.
  - CI 51861551316 (`aaeeaf2e`) and 51861688808 (`0ed0bb06`): **queued**, not yet run. The
    runners appear busy with the trial's legs.

**Non-blocking nits** (no action needed for approval)

- `scripts/fuzz-long.sh:168`: the message names `fuzz/Cargo.toml` literally. With
  `FUZZ_CARGO_TOML` set, it names the wrong file. HANDOFF-237 suggested `${CARGO_TOML}`.
- HANDOFF-237's optional red-proof case for an empty target list was not added. The scratch
  proof above covers it once, by hand.

### Cost self-report

- **Tokens (total):** null. The orchestrator records it from the task notification.
- **Estimated USD:** null
- **Duration (minutes):** null. The orchestrator records it.
- **Source of the number:** harness report (the orchestrator's)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none. The new seconds expression is stricter than the one HANDOFF-237
  accepted, and it is in line with the spec's intent: a dispatch must never be judged against
  less than it asked for.
- **Follow-up work identified:**
  - SPEC-085: before the 24 h dispatch, confirm that CI on the PR head and trial 51861549711 are
    green.
  - The two nits above, if a later spec touches `fuzz-long.sh`.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The checks were concrete, and the handoff said what to do if the trial had not
   finished.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Whether an approval may stand while the required CI is still queued. I approved and named the
   runs that the orchestrator must confirm.

3. **If you did this task again, what would you do differently?**
   — Nothing material. I would read the PR's run list first, which I did.
