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
  id: HANDOFF-202
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-19
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-070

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
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 35
  branch: spec/heic-udta
  pr: 117
  completed_at: 2026-12-19         # YYYY-MM-DD
  notes: "Verify round 2 ran as a subagent; its harness reports no token count to the agent, so tokens_total is null and the orchestrator records it from the task notification. Duration is the agent's estimate."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-202: HEIC top-level udta: count each child ExifTool prints (SPEC-070) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-070 to an independent
`claude-opus-5-5` (verifier) for **verify round 2**. You did not design or
build it, and you did not run round 1. Check every claim against git, disk and
ExifTool yourself. You make no code changes. You return exactly one verdict.

Round 1 (HANDOFF-201, at `89b55f17`) found the behaviour right and returned a
punch list of four size-S items. The architect fixed them in one commit,
3696d006. Your job:
- confirm each fix;
- confirm that nothing else changed;
- re-run the gates.

You need not repeat round 1's full fixture and ExifTool sweep. Do check
anything the fix commit could have affected.

- **PR #117**, branch `spec/heic-udta`.
- **Read first:**
  1. `AGENTS.md`.
  2. The spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-070-heic-top-level-udta-count-each-child-exiftool-prints.md`,
     including "Changed at build" and "Changed at verify round 1".
  3. HANDOFF-201's `## Handback`, which has the punch list.
  4. `git show 3696d006`.

## What to check

1. **P1.** Stable clippy is clean:
   `cargo +stable clippy --all-targets -- -D warnings`. Check `type_of_name` in
   `tests/support/heic_udta_shapes.rs`:
   - its behaviour is unchanged;
   - `the_name_of_a_type` still passes;
   - it still returns `None` for a name with neither prefix.
2. **P2.** In `src/heic/walk.rs` and `decisions/DEC-026-…md`, D2 no longer
   lists an empty payload. Check every remaining claim in both against rule 2
   and rows U and AG–AJ. Also check the CHANGELOG, the README and the
   `metadata.rs` rustdoc for the same error.
3. **P3.** The `heic-seed-udta-xyz` pin in `tests/audit_heic_oracle.rs` says
   `FLIR:UserData_xyz`. Run ExifTool on `fuzz/seeds/heic_boxes/udta-xyz` and
   confirm it.
4. **P4.** Read the new `red_u2_difference_closed` in
   `tests/heic_udta_oracle.rs`.
   - Run it.
   - In scratch, disable the "closed" check in `judge`, and confirm the test
     fails.
   - Confirm the test still judges the unedited section `Ok` first.
   - The test adds `#[derive(Clone, Copy)]` to `Row`. Confirm nothing relies on
     `Row` not being `Copy`.
5. **Nothing else.** `git diff 30a030ac HEAD --stat` must show only:
   - the fix commit's files;
   - the spec and handoff bookkeeping (the verify cost, the cycle and the
     "Changed at verify round 1" note);
   - this handoff.
6. **Gates at the tip:**
   - `just lint` and `just lint-fuzz` (the lockfile unchanged);
   - `cargo fmt --check` and stable clippy;
   - `just lint-no-allow`, `just forbid-unsafe` and `just doc`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: report the
     count. It must show 0 failed and 0 `SKIP`; round 1 reported 2351.
   - `just validate` and `just cost-audit`;
   - `just fuzz-smoke heic_boxes`, 60 s;
   - `gh pr checks 117`. If CI is still running, say so; don't wait on it.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS
  has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and run every
  call under `alarm 30`.
- Put scratch work under `/private/tmp/claude-501/spec070-verify2/`, in a clean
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

Put the evidence for each check in this file's `## Handback`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `verdict`, `basis: agent-result`, `branch`, `pr: 117`
     and `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with the verdict and the evidence.
3. Set both statuses to `completed`. Commit this file only, and push to
   `spec/heic-udta`. Do not advance the cycle; the architect does.
4. Reply with the verdict and a summary.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/heic-udta`, PR #117 (https://github.com/jysf/diamond-exif/pull/117), verified at `c94ddd80` (code at `3696d006`; `c94ddd80` adds only spec and handoff bookkeeping).
- **Completed at:** 2026-12-19
- **All acceptance criteria met?** Yes. All four round-1 items are fixed, nothing else changed, and every gate passes at the tip.
- **For `verify`:** ✅ APPROVED at `c94ddd80211197e43ae7cb43ff6e3de550605436`.

**Scratch:** two clean clones of `spec/heic-udta`: `/private/tmp/claude-501/spec070-verify2/repo` for the gates and `scratch` for the mutant. Each had its own `CARGO_TARGET_DIR`, with `RUSTUP_TOOLCHAIN=1.90.0` except for the `+stable` runs. I used ExifTool 13.55 under `alarm 30`, never with `-m`. I changed no code on the branch. I restored the mutant with `git checkout`, and `git status` was empty in both clones afterwards.

### Evidence per check

1. **P1, stable clippy.**
   - `cargo +stable clippy --all-targets -- -D warnings` (cargo 1.100.1) exits 0, and so does the same command with `--all-features`, which is CI's form.
   - `type_of_name` (`tests/support/heic_udta_shapes.rs:653`) only changed shape: `else if let Some(s) = strip_prefix("Unknown_") {…} else { return None }` became `else { let s = strip_prefix("Unknown_")?; … }`. Both forms return `None` early for a name with neither prefix, and the decoding body is byte-for-byte the same.
   - `the_name_of_a_type` passes (full suite), and its `type_of_name("Make") == None` case still covers a name with neither prefix.
   - CI `rust / clippy -D warnings` passes at `c94ddd80`.
2. **P2, D2 no longer lists an empty payload.**
   - `src/heic/walk.rs:734` lists "(too short, raw text, a length past the payload)". These are AH, AI and AJ.
   - The DEC-026 amendment, clause 5 D2, lists "(two bytes, a zero length, raw text with no header, or a length past the payload)". These are AH, AG, AI and AJ, the same four rows the spec's table and `heic_udta_shapes.rs:469-495` mark `Difference("D2")`.
   - Row U (`©xyz` of size 8) is `[] / []`, an Agree row. Rule 2 (`!raw.payload.is_empty()` in `count_top_udta_child`) never counts it. Both texts now agree with that.
   - The other clauses, D1, D3 and D4, still match rows AE/AF, AK and AL.
   - The CHANGELOG, README, `metadata.rs`, `mod.rs` and `error.rs` additions since `0ecc8efa` never say an empty `©` atom is counted. Each says that an empty child is not counted.
   - The `walk.rs` list leaves out AG ("a zero length"). It reads as examples, not a full list, and it is not wrong. Not a finding.
3. **P3, the pin text.** `exiftool -a -G1 -s -u fuzz/seeds/heic_boxes/udta-xyz` prints `[FLIR] UserData_xyz : +40.0000-074.0000/`. It prints no QuickTime `UserData_xyz`, and `-G0:1` gives the same `[FLIR]`. The pin at `tests/audit_heic_oracle.rs:372` now says `FLIR:UserData_xyz` and keeps the rest of its text. The other `LOCATES_MORE` pins still say `QuickTime:`, which is right: they are `moov` or outside-`udta` cases that this spec did not touch.
4. **P4, `red_u2_difference_closed`** (`tests/heic_udta_oracle.rs:247-284`).
   - **Control first.** The test first asserts `judge(row, &ours, unedited section) == Ok(())`.
   - **The test row.** It then judges `Row { exiftool: row.ours, ..*row }`, which is AE with both sides `[©mak]`, against the record with the `Unknown_abcd` line removed.
   - **Assertions.** It requires a line starting `heic-udta-empty-abcd-then-mak: U2 difference D1 closed`, and no `moved` text.
   - **Run.** It passes and prints only `… U2 difference D1 closed: both sides are ["©mak"] …`.
   - **Mutant.** In the scratch clone I changed `judge` to `if false && their_types == *ours_types` at the closed check. The test then FAILS: "the judge accepted a closed difference: ()" (`heic_udta_oracle.rs:273`). Restored afterwards.
   - **`#[derive(Clone, Copy)]` on `Row`.** Every field is `&'static` or `Relation`, which is already `Copy`. No code moves a `Row` in a way that depends on it not being `Copy`. The suite, `just lint`, stable clippy (no `clone_on_copy`) and the three including binaries (`heic_udta_oracle`, `fuzz_seeds`, `oracle_record`) all build clean.
5. **Nothing else changed.** `git diff 30a030ac HEAD --name-only` lists 8 files:
   - the fix commit's 6 files (DEC-026, the spec, `walk.rs`, `audit_heic_oracle.rs`, `heic_udta_oracle.rs`, `heic_udta_shapes.rs`);
   - HANDOFF-201, whose front matter changed only in `tokens_total`, `duration_minutes`, `notes` and `synced_at`;
   - this handoff (new).

   The spec's other changes are the cycle (verify → build → verify), `verify_verdict`, `verify_rounds`, the HANDOFF-201 cost session and totals, and the "Changed at verify round 1" note. `decisions/INDEX.md` and `fuzz/Cargo.lock` are untouched.
6. **Gates at `c94ddd80`.**
   - **Exit 0:** `just lint`, `just lint-fuzz` (stable clippy 0.1.100, `--locked`, lockfile unchanged), `cargo fmt --check`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just validate` (71 artifacts), `just cost-audit`.
   - **Stable clippy:** exits 0 (check 1).
   - **`DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`:** exit 0, 63 result blocks, **2351 passed, 0 failed, 35 ignored, 0 `SKIP`**. This matches round 1's 2351.
   - **`just fuzz-smoke heic_boxes`:** 73,885 runs in 61 s, exit 0.
   - **`gh pr checks 117`:** 28 pass and 1 still running, `rust / test (with pinned ExifTool, oracle REQUIRED)`. `rust / clippy -D warnings` passes; it was red in round 1. I did not wait for the pending job.

### Cost self-report

- **Tokens (total):** null. This verify ran as a subagent, and its harness gives the agent no token count. The orchestrator records it from the task notification.
- **Estimated USD:** null
- **Duration (minutes):** about 35 (the agent's estimate)
- **Source of the number:** none available to the agent (harness report, via the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none.
- **Follow-up work identified:**
  - Optional, not blocking: `src/heic/walk.rs:734`'s D2 example list could add "a zero length" (AG) to match DEC-026.
  - Bookkeeping, for the orchestrator: HANDOFF-201's front matter now says 18 minutes, while its body's Cost self-report still says "about 60 (the agent's estimate)".

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The handoff named each check and its file.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The stable-clippy gate that round 1 asked for was listed, and it passes.

3. **If you did this task again, what would you do differently?**
   — Nothing material. I started the 12-minute suite first and ran the cheap checks and the mutant beside it, which worked well.
