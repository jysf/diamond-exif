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
  id: HANDOFF-199
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-18
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 114527             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 17
  branch: spec/heic-c2pa
  pr: 116
  completed_at: 2026-12-18         # YYYY-MM-DD
  notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 114527, duration_ms 985553 (16.43 min, rounded up to 17); an interim notice (101234) is superseded, and so is the verifier's estimate of 30 minutes."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-18
---

# HANDOFF-199: HEIC C2PA manifest box: locate and name it (SPEC-069) (verify, round 4)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-069 to an independent
`claude-opus-5-5` (verifier) for **verify round 4**. Rounds 1–3 found the code,
tests and gates sound (2318 passed, 0 failed, 0 `SKIP`). Each found one
documentation item about where a nested C2PA `uuid` is counted:
- **P1:** `moov` was missed.
- **P2:** `udta` was missed.
- **P3:** "in a `udta`" was too broad; a top-level `udta` is never entered
  (HANDOFF-198, `a6d480ad`).

The P3 fix in commit `fda93c0a` stops listing placements. Five texts now say
two things:
- a nested C2PA `uuid` is not located by this rule;
- whether it is counted is decided by SPEC-067's outside walk, unchanged, and a
  top-level one is not counted.

The reader test gains a top-level `udta` case. Round 4 checks only that fix.
You make no code changes. You return exactly one verdict.

- **PR #116**, branch `spec/heic-c2pa`. The advance to verify and this handoff
  are on top of `fda93c0a`.

## What to check

1. Read `git diff a6d480ad fda93c0a`. Confirm it touches only:
   - the doc text in `CHANGELOG.md`, `README.md`, `src/audit/mod.rs` and
     `src/heic/metadata.rs` (doc comments only);
   - the spec (the "Mirror ExifTool's placement" bullet and a "Changed at
     verify round 3" note);
   - the HANDOFF-198 cost fields;
   - the test `c2pa_uuid_not_top_level_is_not_located` in
     `tests/heic_metadata.rs`.
   No library code, record, seed or fuzz file may change.
2. **Every sentence of the five texts must be true.** Each text now claims
   three things:
   - a top-level C2PA `uuid` with the right purpose and payload is located;
   - any other one, top-level or nested, is not located;
   - a top-level one that is not located is neither counted nor an issue.
   Check every sentence against `src/heic/walk.rs` and against the probes in
   `/private/tmp/claude-501/spec069-verify3/`. A statement that defers to
   SPEC-067's walk is true by construction, as long as the code did not change.
   Report any sentence that is false or ambiguous.
3. **The test.** The top-level `udta` case asserts that the box is not located
   and adds no count and no issue. Show this assertion would go red in scratch:
   make the outside walk enter a top-level `udta`, run the test, and restore.
4. **Gates at the tip:**
   - `cargo fmt --check`, `just lint`, `just doc`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `just validate` and `just cost-audit`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 0 failed and
     0 `SKIP`;
   - `gh pr checks 116`.

## Out of scope

Round 3 found a top-level `udta/©xyz` that ExifTool 13.55 reads (as
`[FLIR] UserData_xyz`) and our audit reports `ok` with no finding. The
architect has reproduced it. It is a separate follow-up, not part of this spec;
do not judge it here.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS
  has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- Put scratch work in a fresh clone under
  `/private/tmp/claude-501/spec069-verify4/`, with its own `CARGO_TARGET_DIR`.
  Never `cd` to the main repository. The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
- ExifTool 13.55: never pass `-m`, and run every call under `alarm 30`.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never
  merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict:
- ✅ APPROVED, at a SHA;
- ⚠ PUNCH LIST, with items sized S/M/L, each with its file, line and fix;
- ❌ REJECTED.

Put the evidence in this file's `## Handback`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: 116` and
     `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with the verdict and the evidence.
3. Set both statuses to `completed`. Commit this file only, and push to
   `spec/heic-c2pa`. Do not advance the cycle.
4. Reply with the verdict and a summary.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/heic-c2pa`, PR #116, verified at `4c1a38b8`.
- **Completed at:** 2026-12-18
- **All acceptance criteria met?** Yes.
- **For `verify`:** ✅ APPROVED at `4c1a38b8834cea7098c21a23abe17841e3d28285`.

### Evidence

1. **Scope of `fda93c0a`.** `git diff a6d480ad fda93c0a` touches only:
   - `CHANGELOG.md:13` and `README.md:23`;
   - `src/audit/mod.rs:59-61` and `src/heic/metadata.rs:141-145`, doc
     comments only;
   - the SPEC-069 spec: the "Mirror ExifTool's placement" bullet, the new
     "Changed at verify round 3" note, and the expected cycle bookkeeping
     (`cycle`, a third `punch-list` in `verify_rounds`, the HANDOFF-198 cost
     session and totals);
   - HANDOFF-198's cost fields;
   - `tests/heic_metadata.rs`: only `c2pa_uuid_not_top_level_is_not_located`
     (one new case, `cases[5]`; the no-count loop now covers `cases[1..4]`
     and `cases[5..]`).

   `git diff --stat a6d480ad 4c1a38b8 -- src fuzz tests records` shows only
   the two doc-comment files and the one test file. `fda93c0a..4c1a38b8`
   adds this handoff and sets `cycle: verify`. No library code, record, seed
   or fuzz file changed. The remote tip and PR head are `4c1a38b8`.

2. **Every sentence of the five texts, against `src/heic/walk.rs`.**
   - A top-level C2PA `uuid` with purpose `manifest` and a long enough
     payload is located: `(Ctx::Top, BoxKind::Uuid)` (`walk.rs:662-676`)
     pushes `Outside::Jumbf` only when `c2pa_jumbf` (`walk.rs:49-57`) returns
     `Some`. True.
   - Any other C2PA `uuid` is not located: no other arm checks
     `C2PA_BMFF_UUID`. True.
   - A top-level one that is not located is neither counted nor an issue:
     that arm pushes nothing else and records no issue. True.
   - A nested one is counted, or not, by SPEC-067's outside walk, unchanged:
     the walker code did not change, so this is true by construction. The
     outside walk starts only at a top-level `moov`, `meco` or `moof`
     (`walk.rs:653-661`). There is no `(Ctx::Top, udta)` arm, so a top-level
     `udta` is never entered.
   - The spec bullet's "(F under `moov` is counted)": a non-Canon
     `(Ctx::Moov, b"uuid")` calls `unread` (`walk.rs:771-774`). True.
   - Re-checked with the tip's release `exif-audit --json` and ExifTool
     13.55 (`-a -G1 -s -u -JUMBF:JUMDType`, `alarm 30`, no `-m`) on the
     round-3 probes in `/private/tmp/claude-501/spec069-verify3/probes/`:
     - top-level `manifest`: `ok` with a `jumbf` finding; ExifTool prints
       `(c2pa)` and `(c2ma)`;
     - top-level, other purpose: `ok`; nothing on either side;
     - `moov`, `moov/udta`, `meco/udta` and the 7-deep `udta`: `unreadable`
       with one `other_segment` carrier; ExifTool prints nothing;
     - **top-level `udta/uuid`: `ok`, no finding; ExifTool prints nothing.**

     All of these agree with the texts.
   - No sentence is false. One wording note, not blocking:
     - README's "whether a nested one is counted is SPEC-067's outside walk,
       unchanged, any other is neither located nor counted" lacks a verb
       ("is decided by") and leaves "any other" to mean "a top-level one".
       Every box is either nested or top-level, so the meaning is still
       determinate, and the CHANGELOG states it outright.
     - `src/audit/mod.rs:59`'s "(another purpose, or nested)" omits "a
       payload too short". That parenthetical predates this round and is
       not wrong.

3. **The test, red-proof.** In a separate scratch clone
   (`/private/tmp/claude-501/spec069-verify4/mut`, own target dir) I added
   `(Ctx::Top, BoxKind::Udta) => { self.enter_outside(Ctx::Udta, index, raw,
   child_depth, stack); }` to `dispatch`. Then
   `cargo test --test heic_metadata c2pa_uuid_not_top_level_is_not_located`
   failed at `tests/heic_metadata.rs:2638`: "in a top-level udta: not
   counted", left 1, right 0. I restored the file with `git checkout`. The
   test then passed, and the clone was left clean.

4. **Gates at `4c1a38b8`** (fresh clones, `RUSTUP_TOOLCHAIN=1.90.0`):
   - `cargo fmt --check`, `just lint`, `just doc` and
     `cargo +stable clippy --all-targets -- -D warnings`: all exit 0.
   - `just validate` ✓ (70 artifacts) and `just cost-audit` ✓.
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: exit 0;
     2318 passed, 0 failed, 34 ignored over 62 test binaries; 0 `SKIP`.
   - `gh pr checks 116`: 29 pass, 0 fail, 0 pending.

### Cost self-report

- **Tokens (total):** null; the orchestrator records it from the
  task-notification usage.
- **Estimated USD:** null
- **Duration (minutes):** about 30, mostly the suite and CI.
- **Source of the number:** harness report, recorded by the orchestrator.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none.
- **Follow-up work identified:**
  - None new. The round-3 top-level `udta/©xyz` follow-up stays out of
    scope.
  - Optional polish: the README wording note in Evidence 2.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The handoff named the exact red-proof to make.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Nothing material. Starting the 12-minute suite first and doing the rest
   in a second clone kept the wait short.
