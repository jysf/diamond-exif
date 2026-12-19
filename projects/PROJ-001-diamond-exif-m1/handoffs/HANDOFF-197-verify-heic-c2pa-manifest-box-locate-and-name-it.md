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
  id: HANDOFF-197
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
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 123489             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 13
  branch: spec/heic-c2pa
  pr: 116
  completed_at: 2026-12-18         # YYYY-MM-DD
  notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 123489, duration_ms 765925 (12.77 min, rounded up to 13); the verifier's estimate of 30 minutes is superseded."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-18
---

# HANDOFF-197: HEIC C2PA manifest box: locate and name it (SPEC-069) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-069 to an independent
`claude-opus-5-5` (verifier) for **verify round 2**. Round 1 (HANDOFF-196,
`06a7f719`) found the code, tests and gates sound at `addfe8b1`. It returned a
punch list with one documentation item, P1 (S). Round 2 checks only that fix,
and that nothing else moved. You make no code changes. You return exactly one
verdict.

- **PR #116**, branch `spec/heic-c2pa`. The fix is commit `bb767771`; the advance
  to verify and this handoff are on top.
- **P1**, from HANDOFF-196's handback: four places said a nested C2PA `uuid` is
  "neither located nor counted", but one directly under `moov` is counted as an
  unread `moov/uuid` (SPEC-067), with an `UnreadMetadataBox` issue and a
  `carrier` finding. The places are `CHANGELOG.md`, `README.md` (the HEIC
  bullet), `src/heic/metadata.rs` (the `HeicRegion::Jumbf` doc) and
  `src/audit/mod.rs` (the module doc). The spec's "Mirror ExifTool's placement"
  bullet, where the wording came from, was also fixed. A "Changed at verify
  round 1" note was added.

## What to check

1. Read `git diff addfe8b1 bb767771`. Confirm:
   - it touches only those five texts, the spec's new note, and the HANDOFF-196
     cost fields;
   - no code, test, record, seed or fuzz file changed.
2. Each fixed sentence must agree with the code and with DEC-026's 2026-12-18
   amendment clause 1:
   - a top-level C2PA `uuid` that is not located is neither counted nor an
     issue;
   - one directly under `moov` is a counted `moov/uuid` with an issue;
   - one anywhere else is neither.
   Check this against `src/heic/walk.rs`, and against fixture F
   (`heic-in-moov`) and U (`heic-in-meta`) in
   `tests/oracle-fixtures/exiftool-c2pa/records.txt` and the reader tests.
3. Search the branch for any other statement of the same claim that still
   overstates it: docs, rustdoc, the DEC texts and the spec.
4. Gates at the tip:
   - `cargo fmt --check` and `just doc`;
   - `just lint`;
   - `just validate` and `just cost-audit`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`, which must
     give 0 failed and 0 `SKIP`; round 1 had 2318 passed;
   - `gh pr checks 116`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS
  has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- Put scratch work in a fresh clone under
  `/private/tmp/claude-501/spec069-verify2/`, with its own `CARGO_TARGET_DIR`.
  Never `cd` to the main repository. The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
- ExifTool 13.55, if you run it: never pass `-m`, and run it under `alarm 30`.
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
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: 116` and
     `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with the verdict and the evidence.
3. Set both statuses to `completed`. Commit this file only, and push to
   `spec/heic-c2pa`. Do not advance the cycle.
4. Reply with the verdict and a summary.

---

## Handback

### Execution notes

- **Branch / PR:** `spec/heic-c2pa`, PR #116, verified at `ba49105f`.
- **Completed at:** 2026-12-18
- **All acceptance criteria met?** No. P1 is fixed for the `moov` case, but
  the new sentences claim more than the code does (P2 below).
- **For `verify`:** ⚠ PUNCH LIST: one item, P2 (S), documentation only.

### Evidence

1. **Scope of `bb767771`.** `git diff 06a7f719 bb767771` touches only
   `CHANGELOG.md`, `README.md`, `src/audit/mod.rs` (module doc),
   `src/heic/metadata.rs` (the `HeicRegion::Jumbf` doc only), the SPEC-069
   spec and HANDOFF-196. The spec changes are the "Mirror ExifTool's
   placement" bullet, the new "Changed at verify round 1" note and the
   cycle bookkeeping: `cycle`, `verify_verdict: punch-list`,
   `verify_rounds: [punch-list]`, the HANDOFF-196 cost session and the
   totals. HANDOFF-196's changes are its cost fields and `synced_at`.
   `bb767771..ba49105f` adds HANDOFF-197 and sets `cycle: verify`. No code,
   test, record, seed or fuzz file changed between `addfe8b1` and the tip.
   (`git diff addfe8b1 bb767771` also contains the round-1 handback of
   `06a7f719`.)
2. **Fixed sentences against the code.**
   - The top-level case agrees. `src/heic/walk.rs:662-676` (`Ctx::Top`,
     `BoxKind::Uuid`) pushes a `Jumbf` only when `c2pa_jumbf` returns
     `Some`. Otherwise nothing is pushed: no count and no issue.
   - The `moov` case agrees. `walk.rs:771-774` sends a non-Canon
     `(Ctx::Moov, uuid)` to `unread`. Fixture F (`heic-in-moov`) has an
     empty ExifTool record in `tests/oracle-fixtures/exiftool-c2pa/records.txt`
     and the audit row `&["carrier"]` (`tests/support/c2pa_shapes.rs:430`).
     `tests/heic_metadata.rs:2617-2622` asserts `unread_boxes` +1 and one
     more issue.
   - The `meta` case agrees. Fixture U (`heic-in-meta`) has an empty record
     and no findings (`c2pa_shapes.rs:432`).
   - The trak, meco and moof cases agree. `(Ctx::Trak, uuid)` with a
     non-spherical type does nothing, and `Ctx::Other` and `Ctx::Moof`
     `uuid`s fall to `_ => {}`.
   - **"Any other is neither located nor counted" is false for a `uuid`
     directly in a `udta`.** `walk.rs:782` has
     `(Ctx::Udta, _) => self.unread(...)`, which counts every `udta` child.
     DEC-026's SPEC-067 amendment, clause 2, says the same: "`udta`
     children" are counted. I probed it with `sips-bare.heic` and one
     `uuid` of shape A, using the tip's debug `exif-audit` build. The
     probe files were scratch files outside the repository.

     | shape | audit result |
     |---|---|
     | `moov/udta/uuid` | `unreadable` (exit 3), one `other_segment` `carrier` (len 57, the `uuid`) |
     | `moov/trak/udta/uuid` | the same |
     | `moov/uuid` | the same, as expected |
     | `moov/trak/uuid` | `ok`, as documented |
     | `meco/uuid` | `ok`, as documented |
     | base file | `ok` |

     ExifTool 13.55 (`alarm 30`, no `-m`) printed no JUMBF or C2PA tag for
     the `moov`, `moov/udta` and `moov/trak/udta` shapes. So the code is on
     the safe side. Only the documentation overstates.
   - DEC-026's amendment clause 1 is accurate as written. It says "not
     located by this rule; a `moov/uuid` stays counted". It does not claim
     that every other `uuid` is uncounted, and neither does the spec's rule 1
     (spec line 195). The `metadata.rs` doc names only the top-level and
     `moov` cases, which is accurate but incomplete.
   - The handoff's own check 2 ("one anywhere else is neither") repeats the
     overstatement.
3. **Other statements of the claim.** `git grep` found it only in the four
   texts under P2, plus the spec's "Changed at verify round 1" note (which
   says "All five now say so"). DEC-026 line 218 (SPEC-067: `uuid` under
   `trak`/`mdia`/`minf`/`meco`/`moof`/`traf` neither located nor counted)
   is correct, because it names containers and leaves out `udta`. The spec's
   Non-Goal at line 270 ("any nested `uuid`", meaning ExifTool reads none)
   is correct. Nothing else overstates the claim.
4. **Gates at `ba49105f`** (fresh clone, own `CARGO_TARGET_DIR`, toolchain
   1.90.0):
   - `cargo fmt --check`: OK.
   - `just doc`: OK.
   - `just lint`: OK, exit 0.
   - `just validate`: ✓, 70 artifacts.
   - `just cost-audit`: ✓.
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 2318
     passed, 0 failed, 34 ignored, 0 `SKIP`, exit 0. This is the same count
     as round 1.
   - `gh pr checks 116` at `ba49105f`: every finished check passed. The
     fuzz smokes and "oracle records are reproducible" were still pending
     when I last looked, and "test (oracle REQUIRED)" was still pending at
     hand-back. None had failed.

### Punch list

- **P2 (S), documentation only.** "Any other is neither located nor counted"
  is wrong for a C2PA `uuid` directly in a `udta`: it is counted
  (`walk.rs:782`; DEC-026 SPEC-067 amendment clause 2). Say "one directly
  under `moov` or in a `udta` stays counted as an unread `uuid` (SPEC-067);
  any other is neither located nor counted", or say it in the files'
  current style. The places to change:
  - `CHANGELOG.md:13`: "one directly under `moov` stays counted as an
    unread `moov/uuid` (SPEC-067), and any other is neither located nor
    counted".
  - `README.md:23` (HEIC bullet): "one directly under `moov` stays counted
    as an unread `moov/uuid`, any other is neither located nor counted".
  - `src/audit/mod.rs:59-62`: "one directly under `moov` stays a counted
    `moov/uuid` `carrier` (SPEC-067), and any other is neither located nor
    counted".
  - `projects/PROJ-001-diamond-exif-m1/specs/SPEC-069-heic-c2pa-manifest-box-locate-and-name-it.md:242-244`,
    the "Mirror ExifTool's placement" bullet. Also bring the "Changed at
    verify round 1" note (lines 253-257) in line.
  - Optional: `src/heic/metadata.rs:141-145` could name the `udta` case
    beside `moov`. It is accurate now, but incomplete.
  - Optional test: add a `("in a udta", after(&bx(b"moov", &bx(b"udta",
    &a_box()))))` case to `c2pa_uuid_not_top_level_is_not_located`
    (`tests/heic_metadata.rs:2592`), asserting it is not located and is
    counted. Also assert that U, G and trak add nothing to
    `unread_boxes()`, so the sentence is pinned by a test.
  - No code change is needed.

### Cost self-report

- **Tokens (total):** null. This sub-agent has no token count; the
  orchestrator records it from the task notification.
- **Estimated USD:** null
- **Duration (minutes):** about 30 (estimate). Most of it was the 12-minute
  suite.
- **Source of the number:** harness report (recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in code. The documentation overstates
  (P2).
- **Follow-up work identified:** none beyond P2.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Check 2 stated the rule it wanted confirmed ("one anywhere else is
   neither"). That rule was itself the overstatement, so the claim had to
   be checked against `walk.rs`, not against the handoff.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-026's SPEC-067 amendment clause 2 ("`udta` children" are counted)
   bears directly on where a nested C2PA `uuid` is counted. It was not
   cited next to the `moov/uuid` rule.

3. **If you did this task again, what would you do differently?**
   — Enumerate every `(Ctx, uuid)` arm in `outside_child` first, and probe
   each container with the CLI. That finds a "neither ... any other"
   claim's exceptions directly.
