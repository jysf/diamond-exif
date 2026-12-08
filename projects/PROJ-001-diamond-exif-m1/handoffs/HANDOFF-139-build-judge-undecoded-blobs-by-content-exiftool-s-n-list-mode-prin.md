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
  id: HANDOFF-139
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-07
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-050

project:
  id: PROJ-001
  stage: STAGE-014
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
  status: completed                     # completed | blocked | rejected
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 97287              # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 9
  branch: chore/spec-050-judge-binary-blobs-by-content
  pr: https://github.com/jysf/diamond-exif/pull/97
  completed_at: 2026-12-07               # YYYY-MM-DD
  notes: "tokens_total left null by the builder: the orchestrator records the harness figure. tokens_total 97,287 and duration_minutes 9 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 19 tool uses, duration_ms 522,774, 8.7 minutes rounded up). estimated_usd null."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-07
---

# HANDOFF-139: Judge undecoded blobs by content (SPEC-050) — fix round 1

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-050's punch-list fix to `claude-sonnet-5-5` (implementer). The fix is three test-only items from verify round 1 (HANDOFF-138). The verifier judged the code at `0197860` sound and both build deviations correct. Three rules stated in the spec and the judge's module doc have no test, so a mutant that breaks each one passes the whole suite. This round adds those tests. **No change to `tests/support/exif_block_judge.rs` logic, records, `src/`, `fuzz/` or DECs**; if a new test fails against the current code, stop and report rather than changing the code.

- **PR:** #97, branch `chore/spec-050-judge-binary-blobs-by-content` (checked out in the worktree, pushed; the tip holds the verify handback and this handoff).

## Context the Receiving Agent Needs

### Primary

1. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-138-verify-*.md`: the `## Handback` section, above all the punch list and the mutant table (M5, M6, M7).
2. The spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-050-judge-undecoded-blobs-by-content-exiftool-s-n-list-mode-prin.md`: "fill_blobs" steps 1–5 and Notes for the Implementer.
3. `tests/support/exif_block_judge.rs`: `fill_blobs` and its helpers (the key match, the path match, the base64 decoder).
4. `tests/exif_block_oracle.rs`: the `fill_blobs_*` unit tests (~700–830), above all `fill_blobs_refuses_a_bad_pairing` (~810).

### The three items (all in `tests/exif_block_oracle.rs`, no ExifTool needed)

1. **Group in the key match (mutant M6: ignore the group).** New test `fill_blobs_pairs_each_group_with_its_own_key`. One file whose list holds `[ExifIFD] 0xa40b DeviceSettingDescription : (Binary data 2 bytes, use -b option to extract)` and `[InteropIFD] 0xa40b DeviceSettingDescription : (Binary data 3 bytes, use -b option to extract)`. Its JSON holds `"ExifIFD:DeviceSettingDescription": "base64:..."` (2 bytes) and `"InteropIFD:Copy1:DeviceSettingDescription": "base64:..."` (3 different bytes). These are the key forms ExifTool really prints (the verifier measured a lone Interop entry as `InteropIFD:Copy1:`). Assert each line gets its own group's hex. Also put the Interop key first in the JSON object, so that a group-blind in-order pairing fails.
2. **File matched by full path (mutant M5: match by last path component).** New test `fill_blobs_matches_each_file_by_its_full_path`. Two sections, `======== /d1/a.tif` and `======== /d2/a.tif`, each with a 1-byte blob line. JSON objects with `"SourceFile": "/d2/a.tif"` first and then `/d1/a.tif`, holding different bytes. Assert each section gets its own bytes.
3. **Strict base64 (mutant M7: lax base64).** Extend `fill_blobs_refuses_a_bad_pairing` with three `Err` cases, each against a list line whose N matches the would-be lax decode, so only strictness can reject it:
   - `base64:AQJ=` (unused bits not zero);
   - `base64:AQI` (length not a multiple of 4);
   - `base64:AQ==AQID` (padding before the last group).
   Add a lone-surrogate escape case `"\ud83d"` as a fourth.

### Show each test catches its mutant

On a scratch copy, not committed, apply each mutant to `tests/support/exif_block_judge.rs` and run the new tests:
- M6: the key match ignores the group;
- M5: the JSON object is found by the last path component;
- M7: base64 accepts non-zero unused bits, a missing pad and inner padding.

Each mutant must turn its test red. The verifier's scratch clones are in `/private/tmp/claude-501/spec050-verify/mut` if you want to see how it formed them; reading them is optional. Do your own scratch work under `/private/tmp/claude-501/spec050-fix1/`.

### Toolchain and gates

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`.
- Run `just lint`, `cargo fmt --check` and `cargo +stable clippy --all-targets -- -D warnings`.
- Run `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`, and give the pass count and the `SKIP` count.
- Run `just validate`.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool: never pass `-m`, never read its source.

## Expected Deliverables

Written into this file's `## Handback` → Execution notes:
1. the commit SHA;
2. the new tests and the extended one;
3. each mutant (M5, M6, M7), with the test that went red and the line it printed;
4. the gates;
5. any deviation.

## Out of Scope

- Any change to judge logic, records, call sites, CHANGELOG, `src/`, fuzz or DECs.
- The verifier's cosmetic notes: the doubled `group:name` in messages, and the bare `e` number token.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter. Leave `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, and the spec's `task.cycle` → `verify`.
4. In the spec's timeline, add a line `- [x] fix round 1 — HANDOFF-139 (claude-sonnet-5-5): <sha>; M5, M6, M7 caught`.
5. Commit with a Conventional Commit naming SPEC-050, ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`, and push. Do not merge or enable auto-merge.

### Housekeeping

- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`; never cd to the main repository.
- Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** chore/spec-050-judge-binary-blobs-by-content, PR #97
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes
- **Commit:** a95f247 (tests only, `tests/exif_block_oracle.rs`)
- **New tests:** `fill_blobs_pairs_each_group_with_its_own_key` (Interop key first in the JSON); `fill_blobs_matches_each_file_by_its_full_path` (`/d2/a.tif` object first).
- **Extended:** `fill_blobs_refuses_a_bad_pairing` gets a lone-surrogate `"\ud83d"` case (`escape`), `base64:AQJ=`, `base64:AQI`, `base64:AQ==AQID` (each against an N the lax decode would match; `base64`), and a control that `base64:AQI=` fills.
- **Mutants (scratch copy under /private/tmp/claude-501/spec050-fix1/mut, not committed):**
  - M6 (key match ignores the group): `fill_blobs_pairs_each_group_with_its_own_key` red (panic at its `expect("fill")`); other 8 pass.
  - M5 (object found by last path component): `fill_blobs_matches_each_file_by_its_full_path` red (assert_eq on the hex); other 8 pass.
  - M7 (lax base64): `fill_blobs_refuses_a_bad_pairing` red (an `expect_err` on the lax cases); other 8 pass.
- **Gates:** `just lint` ok; `cargo fmt --check` ok; `cargo +stable clippy --all-targets -- -D warnings` ok; `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 1802 passed, 0 failed, 0 SKIP; `just validate` ok.
- **Deviations:** none.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null (the orchestrator records the harness figure)
- **Estimated USD:** null
- **Duration (minutes):** about 25
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none
- **Follow-up work identified:**
  - none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing; the three items were exact.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run the long test gate in the background from the start.
