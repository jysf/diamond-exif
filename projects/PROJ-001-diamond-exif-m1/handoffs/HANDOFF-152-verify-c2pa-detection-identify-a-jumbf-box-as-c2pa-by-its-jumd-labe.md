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
  id: HANDOFF-152
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-059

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
  status: completed                 # completed | blocked | rejected
  agent: claude-opus-5-5                  # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                  # verify handoffs: approved | punch-list | rejected
  basis: agent-result                  # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 130699             # REAL combined count — recorded by the orchestrator from the harness
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 19
  branch: chore/spec-059-c2pa-detection
  pr: 104
  completed_at: 2026-12-08           # YYYY-MM-DD
  notes: "tokens_total left null by the verifier: the orchestrator records the harness figure. Verdict APPROVED at 3f91a460: O3 and O4 killed, S1 and S8 recorded as Difference rows, all gates green, CI 28 of 28. tokens_total 130,699 and duration_minutes 19 recorded by the orchestrator from the final harness task-notification <usage> (subagent_tokens, 41 tool uses, duration_ms 1,091,006, 18.2 minutes rounded up; it includes waiting on the PR checks, which the verifier ran as part of check 5)."                  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-08
---

# HANDOFF-152: C2PA detection (SPEC-059) (verify, round 3)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-059 to an independent `claude-opus-5-5` for round 3 of verify, on PR #104, branch `chore/spec-059-c2pa-detection`. You did not build this and did not verify earlier rounds. Review cold, and check claims against git and disk yourself.

- **Round 2** (HANDOFF-150, at `7462c9c`) returned ⚠ PUNCH LIST with 2 S items:
  1. The run-termination mutants O3 and O4 survived.
  2. Two measured split differences (S1: `Z` 1, 2, 2, 3; S8: `Z` 1, 3, 2) were unrecorded.
- **The orchestrator** recorded both in DEC-006 rule 4 (commit `a6d10ca`). Rule 2 is unchanged, by jysf's choice.
- **Fix round 2** (HANDOFF-151): red `1104717`, green `32d36bd`, handback `4e8bdcf`. It also fixed three wording nits.
- **The change since `a6d10ca`:** 6 files, +72/−11.

This round is scoped. Confirm round 2's items are closed and nothing regressed. A full re-audit is not needed: round 2's evidence (HANDOFF-150's Handback) covers the rest at `7462c9c`, and `src/` has since changed only in doc comments and tests. Check that claim. You return exactly one verdict and make no code changes.

## Context the Receiving Agent Needs

Read:
1. HANDOFF-150's Handback (the punch list) and HANDOFF-151's Handback (the fix claims).
2. The spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-059-*labe.md`, now with 23 fixture rows.
3. `decisions/DEC-006-*.md`, last amendment, rules 2 and 4.
4. `AGENTS.md` §15, "During verify".

### What to check

1. **The diff is what it claims.** `git diff 7462c9c HEAD -- src/` holds doc comments and test code only. Any non-comment line in non-test code is a finding.
2. **O3 and O4 are killed.**
   - In a scratch clone, apply each mutant: in `c2pa_regions`, a breaking segment is *skipped* rather than *ending* the run, for (O3) a missing header and (O4) a gap. Each must fail a named test.
   - Also check that the new unit cases' bytes would really complete a store if the breaking segment were skipped. Otherwise the case proves nothing.
3. **S1 and S8 are recorded:**
   - the two fixtures, with relation `Difference`, matching the verifier's shapes;
   - ExifTool 13.55 reads each as c2pa (run it yourself);
   - the record changed only by additions since `7462c9c`;
   - `committed_records_match_live` and the replay pass;
   - the J4 check covers them.
4. **Docs.**
   - DEC-006 rule 4 lists the three split differences.
   - The `c2pa_regions` doc and the CHANGELOG ("five recorded differences": count them against the fixture table) are right.
   - The spec table has 23 rows with correct relations.
   - The three nits are fixed.
5. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`;
   - `just oracle-record` in a scratch clone, which must change nothing;
   - `gh pr checks 104`.

   `fuzz/Cargo.lock`, `fuzz/seeds` and `decisions/INDEX.md` are unchanged against `origin/main`.

### Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: run it, never read its source, never pass `-m`.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- Scratch work goes under `/private/tmp/claude-501/spec059-verify3/`, with its own `CARGO_TARGET_DIR`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence in this file's `## Handback`. Wording nits that do not affect correctness go under a "nits" heading, not on the punch list.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `verdict`;
   - `basis: agent-result`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch, with the message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence for each check.

## Handback` section below.** An unfilled handback is an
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

- **Branch / PR:** `chore/spec-059-c2pa-detection`, https://github.com/jysf/diamond-exif/pull/104. Verified at `3f91a460` (merge base with origin/main `7b10c2e`). Round-2 tip `7462c9c`; fix round 2 red `1104717`, green `32d36bd`, handback `4e8bdcf`.
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** yes. Both round-2 items are closed, and nothing regressed.
- **For `verify`:** ✅ **APPROVED at `3f91a460`**. This handback commit changes only this file.

Scratch work: clean clones at `/private/tmp/claude-501/spec059-verify3/tip` (mutants, the fixture dump, gates) and `.../rec` (`just oracle-record`), both at `3f91a460`, with target dirs `.../target` and `.../target-rec`. Toolchain 1.90.0; clippy on stable 0.1.100; ExifTool 13.55, run only, never with `-m`. Logs: `/private/tmp/claude-501/spec059-verify3/logs/`.

#### Check 1: the diff is what it claims

- `git diff 7462c9c HEAD -- src/` touches `src/audit/c2pa.rs` (+11) and `src/audit/mod.rs` (+8/−3).
  - Every `c2pa.rs` line is inside `mod tests`: two new cases, at `:540-545` (`a_gap_in_z_ends_the_run`) and `:579-583` (`a_segment_without_the_header_ends_the_run`).
  - Every `mod.rs` line is a `///` doc comment: `RegionKind::C2pa` (`:143-144`) and `c2pa_regions` (`:576-580`).
  - There is no non-comment line in non-test code.
- The size claim holds: `git diff --shortstat a6d10ca HEAD -- . ':!projects'` gives `6 files changed, 72 insertions(+), 11 deletions(-)`. That counts CHANGELOG, the two `src` files, `tests/c2pa_oracle.rs`, `records.txt` and `c2pa_shapes.rs`, with the project docs excluded.

#### Check 2: O3 and O4 are killed

I applied each mutant with `perl` to `src/audit/mod.rs` in the `tip` clone. Then I ran `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast --lib --test c2pa_oracle` and restored the file with `git checkout`. The control passes: lib 479, c2pa_oracle 31 + 1 ignored.

| mutant | edit | result |
|---|---|---|
| O3: a headerless segment is skipped | `if z != next_z { break; } if header != Some(repeated) { continue; }` | **killed**: `a_segment_without_the_header_ends_the_run` at `src/audit/c2pa.rs:583`, `left: [C2pa, Jumbf, C2pa]` `right: [Jumbf, Jumbf, Jumbf]` |
| O3b: as O3, plus a segment shorter than 8 bytes is skipped (`split_at_checked` → `continue`) | both exits skip | **killed**: the same test and line, with the same values |
| O4: a gap is skipped | `if z > next_z { continue; }` before the break check | **killed**: `a_gap_in_z_ends_the_run` at `src/audit/c2pa.rs:545`, `left: [C2pa, Jumbf, C2pa]` `right: [Jumbf, Jumbf, Jumbf]` |

**The bytes complete a store.**
- Under each mutant, the `left` value names the skipped segment `jumbf` and the other two `c2pa`. So the joined box passed `is_store`, which shows the case discriminates.
- By construction, O4's case is `a` = `whole[..20]`, then `Z` 3 = `c`, then `Z` 2 = header + `whole[20..]`. With `Z` 3 skipped, `a` plus that body is `whole`.
- O3's case is `a`, then `Z` 2 = `whole[50..]` (no header), then `Z` 2 = header + `whole[20..]`. With the headerless segment skipped, the result is again `whole`.

**Evidence only, not a finding.** Round 2 suggested that the S8 fixture would also kill O4 through `c2pa_records_replay`. It does not: under O4 every `c2pa_oracle` test still passes. The fixture's `Z` 2 holds only `whole[20..50]`, so skipping `Z` 3 still leaves the box cut short. O4 is killed by the unit case alone, the same footing as M2 and O2 in round 2.

#### Check 3: S1 and S8 are recorded

- **Fixtures.** `FIXTURES` is now `[Row; 23]`. Its last two rows were checked against `c2pa_shapes.rs` `fixture()`, where `app11(en, z, data)`:
  - `jpeg-split-duplicate-early`: `Z` 1 a, 2 b, 2 b, 3 c. Expect `[jumbf ×4]`, C2pa, `Difference`.
  - `jpeg-split-z-out-of-order`: `Z` 1 a, 3 c, 2 b. Expect `[jumbf ×3]`, C2pa, `Difference`.
  - `three_parts` cuts at 20 and 50 with the header repeated, as round 2's `gen.py` did. These are round 2's S1 and S8 shapes.
- **ExifTool 13.55, run by me.** I dumped the fixtures with a scratch test (deleted, never committed) and ran `exiftool -a -G1 -s -u -JUMBF:JUMDType -Warning` on each. Every run exited 0.
  - `jpeg-split-duplicate-early.jpg`: `(c2pa)-…`, `(c2ma)-…`, `Warning: Duplicate JUMBF sequence number`.
  - `jpeg-split-z-out-of-order.jpg`: `(c2pa)-…`, `(c2ma)-…`, no warning.
  - Both are class c2pa, and both match their `records.txt` sections line for line.
- **The record changed only by additions.** `git diff --numstat 7462c9c HEAD -- tests/oracle-fixtures/` gives `7 0 records.txt`: two new sections, nothing removed.
- **Live and replay.** `committed_records_match_live`, `c2pa_oracle_live` and `c2pa_records_replay` all pass with `DIAMOND_EXIF_REQUIRE_ORACLE=1` (in the full `just test` run below).
- **J4 covers them.** The judge's `Relation::Difference` arm (`c2pa_shapes.rs:627-633`) applies to every row so marked. To check it, a scratch test edited each new section's first `(c2pa)` to `(json)` in memory and called `judge_record`. The control returned `Ok`. Each edit returned `Err` naming `<fixture>: J4 difference: want ours[0] jumbf and class c2pa, have Some("jumbf") and other`.

#### Check 4: docs

- **DEC-006 rule 4** (`decisions/DEC-006-...md:112-113`) lists all three split differences:
  - `Z` 2 before `Z` 1 (the existing bullet);
  - `Z` 1, 3, 2 and `Z` 1, 2, 2, 3 (the new bullet, from `a6d10ca`).
  - It says that rule 2 keeps its wording, by jysf's choice.
- **The `c2pa_regions` doc** (`src/audit/mod.rs:576-580`) names all three shapes and their fixture names. It matches the code: `:616-622` still ends the run on all four breaks.
- **CHANGELOG.** It reads "23 fixtures with five recorded differences". Counting `Difference` rows in `FIXTURES` gives five: `jpeg-not-first`, `jpeg-nested`, `jpeg-split-out-of-order`, `jpeg-split-duplicate-early` and `jpeg-split-z-out-of-order`. The count is correct.
- **The spec table** (`SPEC-059…labe.md:203-223`) covers all 23 fixtures with the same relations as `FIXTURES`. It has 21 lines, because the `png-*` and `webp-*` pairs share a line each, as before. The five **difference** rows are the five above. Line 194 says "23 code-built fixtures (15, then 8 split shapes)".
- **The three nits are fixed:**
  - the CHANGELOG comma splice is now two sentences;
  - `RegionKind::C2pa` reads "every segment of the store's run (rule 2)";
  - `jpeg-split-other`, `png-other` and `webp-other` now say "measured at the SPEC-059 build".

#### Check 5: gates at `3f91a460` (`tip` clone, the same tree as the worktree HEAD)

- `just lint` exit 0.
- `just lint-fuzz` exit 0, with `git status --short` empty after it.
- `cargo fmt --check` exit 0.
- `cargo +stable clippy --all-targets -- -D warnings` exit 0 (clippy 0.1.100).
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, 54 suites, **1,990 passed, 0 failed, 28 ignored, 0 `SKIP` lines**.
  - The count equals round 2's 1,990. The new unit cases are asserts inside existing tests, and the new fixtures are rows that existing tests iterate.
- `just validate` exit 0 (`60 artifact(s) ... valid`).
- `just oracle-record` in the `rec` clone: exit 0, ending `wrote the c2pa record`. `git status --short` was empty after it, so the record reproduces.
- `gh pr checks 104`: 28 of 28 pass, including `test (with pinned ExifTool, oracle REQUIRED)` (16m36s). The head is `3f91a460`, `OPEN`, `MERGEABLE`.
- `git diff 7b10c2e HEAD -- fuzz/Cargo.lock fuzz/seeds decisions/INDEX.md` is empty.

#### Nits (wording, not punch items; none affects correctness)

1. `SPEC-059…labe.md:227`: "`jpeg-two-stores` was not measured either." It is measured now: `records.txt` has its section, with `(c2pa)` first.
2. `SPEC-059…labe.md:251` (AC2): "ExifTool's ordering behaviour there is not measured." It is measured, and it is a recorded difference (`jpeg-split-out-of-order`).
3. The spec's wiring row (`:192`, "every later `Jumbf` region with the same `en` and `z > 1`") predates rule 2's run wording, so "the run" would be exact.

All three were already present at `7462c9c`.

### Cost self-report

- **Tokens (total):** null. The verifier cannot read its own usage; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 45, most of it waiting for `just test` and the CI oracle job.
- **Source of the number:** harness report (to be recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none. All scratch work was in `/private/tmp/claude-501/spec059-verify3/`. The worktree was left clean apart from this file.
- **Follow-up work identified:**
  - the three spec wording nits above;
  - optionally, an oracle fixture that kills O4 through replay (for example `Z` 1 a, 3 c, 2 rest). Today it is pinned by one unit case only.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — "The spec table has 23 rows": it has 21 lines covering 23 fixtures, because two lines are pairs. That was clear once I counted.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.
3. **If you did this task again, what would you do differently?**
   — Start the full `just test` first, and the mutant runs alongside it on a separate target directory. The test run and CI were the long poles.
