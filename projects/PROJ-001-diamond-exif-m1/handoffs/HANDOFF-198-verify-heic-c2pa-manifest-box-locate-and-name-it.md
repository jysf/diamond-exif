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
  id: HANDOFF-198
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-18
  status: completed                 # pending | accepted | completed | rejected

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
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 40
  branch: spec/heic-c2pa
  pr: 116
  completed_at: 2026-12-18         # YYYY-MM-DD
  notes: "tokens_total is null: the orchestrator records it from the task-notification usage. Verified at d3025ec1; one punch item, P3 (S), documentation plus one test case."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-198: HEIC C2PA manifest box: locate and name it (SPEC-069) (verify, round 3)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-069 to an independent
`claude-opus-5-5` (verifier) for **verify round 3**. Rounds 1 and 2 found the
code, tests and gates sound (2318 passed, 0 failed, 0 `SKIP`). Each returned
one documentation item:
- **P1** (HANDOFF-196): a nested C2PA `uuid` was said to be "neither located
  nor counted", but one under `moov` is counted.
- **P2** (HANDOFF-197, `19dd440b`): the P1 fix said "any other is neither
  located nor counted", but one in a `udta` is counted too. SPEC-067 counts
  every `udta` child (`src/heic/walk.rs`, `(Ctx::Udta, _)`).

Round 3 checks only the P2 fix in commit `5fc0baff`. You make no code changes.
You return exactly one verdict.

- **PR #116**, branch `spec/heic-c2pa`. The advance to verify and this handoff
  are on top of `5fc0baff`.

## What to check

1. Read `git diff 19dd440b 5fc0baff`. Confirm it touches only:
   - the doc text in `CHANGELOG.md`, `README.md`, `src/audit/mod.rs` and
     `src/heic/metadata.rs`;
   - the spec (its bullet and a "Changed at verify round 2" note);
   - the HANDOFF-197 cost fields;
   - one test, `c2pa_uuid_not_top_level_is_not_located` in
     `tests/heic_metadata.rs`.
   No library code, record, seed or fuzz file may change.
2. **The claim, stated exactly.** Every placement of a C2PA `uuid` must now be
   described correctly, against `src/heic/walk.rs`'s outside walk (every
   `Ctx` arm, not only `Moov` and `Udta`). The cases:
   - top level: located, or else nothing;
   - directly under `moov`: counted;
   - in a `udta` at any depth the walk enters: counted;
   - under `trak`, `mdia`, `minf`, `meco`, `moof`, `traf` or the top-level
     `meta`: nothing;
   - in an outside `meta` (`moov/meta`, `udta/meta`): check what the walk does
     with the children of `Ctx::OutMeta`.
   Probe each case with the tip's `exif-audit`, and with ExifTool 13.55 under
   `alarm 30` (it must print no C2PA for any nested one). If any text still
   misstates a case, that is a punch item. Quote the text and the measurement.
3. **The test.** The new `moov/udta` case asserts a count of +1 and one issue,
   and the `meta`, bare-`jumb` and `trak` cases assert neither. Show that the
   `udta` assertion goes red in scratch: make `(Ctx::Udta, _)` skip `uuid`
   boxes, run the test, and restore.
4. Gates at the tip:
   - `cargo fmt --check`, `just lint`, `just doc`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `just validate` and `just cost-audit`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 0 failed and
     0 `SKIP`;
   - `gh pr checks 116`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS
  has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- Put scratch work in a fresh clone under
  `/private/tmp/claude-501/spec069-verify3/`, with its own `CARGO_TARGET_DIR`.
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

- **Branch / PR:** `spec/heic-c2pa`, PR #116, verified at `d3025ec1`.
- **Completed at:** 2026-12-18
- **All acceptance criteria met?** No. The P2 fix is right for every `udta`
  the walk enters. It still claims too much for a `udta` the walk does not
  enter, such as a top-level one (P3 below).
- **For `verify`:** ⚠ PUNCH LIST: one item, P3 (S). It is documentation plus
  one test case.

### Evidence

1. **Scope of `5fc0baff`.** `git diff 19dd440b 5fc0baff` touches only these
   files:
   - `CHANGELOG.md:13` and `README.md:23`;
   - `src/audit/mod.rs:60-62` and `src/heic/metadata.rs:142-144`, both doc
     comments only;
   - the SPEC-069 spec: its bullet, the "Changed at verify round 2" note, the
     HANDOFF-197 cost session, the totals, `verify_rounds` and `cycle`;
   - HANDOFF-197's cost fields;
   - `tests/heic_metadata.rs`, where only `c2pa_uuid_not_top_level_is_not_located`
     changed (+15 lines).

   `5fc0baff..d3025ec1` adds HANDOFF-198 and sets `cycle: verify`.
   `git diff --stat 19dd440b d3025ec1 -- src fuzz tests/fixtures tests/oracle-fixtures decisions Cargo.toml Cargo.lock`
   shows only the two doc-comment hunks. No library code, record, seed or
   fuzz file changed. The remote branch tip is `d3025ec1`.

2. **Every placement, against `src/heic/walk.rs` and probes.**
   - **How the walk works.** The outside walk enters `moov`, `meco` and
     `moof` from the top level only (`walk.rs:653-661`). At the top level
     there is no arm for `udta`: `(Ctx::Top, _)` acts only on `uuid`, `IDIT`
     and `©` atoms (`walk.rs:662-679`). `outside_child` (`walk.rs:739-748`)
     enters `trak`, `mdia`, `minf`/`meco`, `traf` (only inside a `moof`),
     `udta` and `meta`. It counts the `meta` once (`walk.rs:751-755`), and
     it enters nothing beyond `MAX_OUTSIDE_DEPTH` = 6.
   - **What happens to a `uuid`.** `Ctx::OutMeta` is not in the arm at
     `walk.rs:680`, so a child of an outside `meta` falls to `_ => {}`. A
     `uuid` is counted only in two places: as a non-Canon `(Ctx::Moov, uuid)`
     (`walk.rs:771-774`) and through `(Ctx::Udta, _)` (`walk.rs:782`).
   - **The probes.** Each probe is `tests/fixtures/heic/sips-bare.heic` with
     one more box appended. That box is a C2PA `uuid` with purpose
     `manifest` whose JUMBF is a real store (`jumb` → `jumd` c2pa → `jumb`
     c2ma → `json`, built as in `tests/support/c2pa_shapes.rs`), so ExifTool
     can read the top-level one. I used the tip's release `exif-audit --json`
     and ExifTool 13.55 with `-a -G1 -s -u -JUMBF:JUMDType -Warning` under
     `alarm 30`. The probe files are scratch files outside the repository.

     | placement | audit | ExifTool | text says | agrees |
     |---|---|---|---|---|
     | top level, `manifest` | `ok`, `jumbf`/`c2pa` region | `(c2pa)`, `(c2ma)` JUMDType | located | yes |
     | top level, other purpose | `ok`, nothing | nothing | not located, nothing | yes |
     | `moov/uuid` | `unreadable`, 1 `carrier` (len 116, the `uuid`) | nothing | counted | yes |
     | `moov/udta/uuid` | `unreadable`, 1 `carrier` (the `uuid`) | nothing | counted | yes |
     | `moov/trak/udta/uuid` | `unreadable`, 1 `carrier` | nothing | counted | yes |
     | `meco/udta/uuid`, `moof/udta/uuid` | `unreadable`, 1 `carrier` each | nothing | counted | yes |
     | `moov/trak`, `trak/mdia`, `trak/mdia/minf` | `ok`, nothing | nothing | nothing | yes |
     | `meco`, `moof`, `moof/traf` | `ok`, nothing | nothing | nothing | yes |
     | last child of the top-level `meta` | `ok`, nothing | nothing | nothing | yes |
     | `moov/meta/uuid`, `moov/udta/meta/uuid` | `unreadable`, 1 `carrier` of len 144: the `meta`, not the `uuid` (an empty `moov/meta` gives the same finding) | nothing | `uuid` not counted | yes, for the `uuid` |
     | `moov` + 7 nested `udta` + `uuid` | `unreadable`, 1 `carrier` of len 148: the `udta` too deep to enter, not the `uuid` | nothing | "in a `udta`": counted | in effect (the file is not clean) |
     | **top-level `udta/uuid`** | **`ok`, no finding** | nothing | **"in a `udta`": counted** | **no (P3)** |

     ExifTool printed no C2PA for any nested placement.

3. **The test.** The new `moov/udta` case is `cases[4]`. It asserts
   `unread + 1` and `issues + 1`, and the loop over `cases[1..4]` (`meta`,
   bare `jumb`, `trak`) asserts that neither the count nor the issues change.
   - **Red-proof**, in a separate scratch clone with its own target dir: I
     added `(Ctx::Udta, b"uuid") => {}` before `walk.rs:782`. Then
     `cargo test --test heic_metadata c2pa_uuid_not_top_level_is_not_located`
     failed at `tests/heic_metadata.rs:2631` with
     `udta: the uuid is counted`, left 0, right 1.
   - I restored the file with `git checkout`. The test then passed, and the
     clone was left clean.

4. **Gates at `d3025ec1`** (scratch clone, `RUSTUP_TOOLCHAIN=1.90.0`):
   - `cargo fmt --check`, `just lint`, `just doc` and
     `cargo +stable clippy --all-targets -- -D warnings`: all exit 0.
   - `just validate` ✓ (70 artifacts) and `just cost-audit` ✓.
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: exit 0, with
     2318 passed, 0 failed, 34 ignored and 0 `SKIP` lines.
   - `gh pr checks 116`: 27 pass and 2 pending ("MSRV (1.90.0)" and "test
     (with pinned ExifTool, oracle REQUIRED)", both queued at 0 s when
     checked). None failed.

### Punch list

- **P3 (S): "in a `udta`" claims too much. A C2PA `uuid` in a `udta` the
  walk does not enter is not counted.**
  - **The text.** All five texts say: "one directly under `moov` or in a
    `udta` stays counted as an unread box".
  - **The measurement.** A top-level `udta` holding the C2PA `uuid` reads
    `ok` with no finding, and ExifTool prints no C2PA. The walk never enters
    a top-level `udta` (`walk.rs:653-679`), nor a `udta` inside any `meta`.
  - **Where.** `CHANGELOG.md:13`, `README.md:23`, `src/audit/mod.rs:60-62`,
    `src/heic/metadata.rs:142-144`, and the spec's "Mirror ExifTool's
    placement" bullet (spec lines 252-255).
  - **Fix: the wording.** Say "in a `udta` the outside walk enters (under
    `moov`, `meco` or `moof`)", or name the top-level `udta` among the "any
    other" cases.
  - **Fix: the test.** In `c2pa_uuid_not_top_level_is_not_located`, add a
    case `after(&bx(b"udta", &a_box()))` that asserts it is not located, with
    no count and no issue. This pins the boundary the way the `moov/udta`
    case pins the counted side.
  - **While there.** Rewrap `src/heic/metadata.rs:144`. It is 110 columns,
    while the doc comment around it wraps at 80. `fmt` passes; this is
    cosmetic.
  - **Optional.** A clause such as "(one in an outside `meta` is not counted,
    though the `meta` is)" would keep a reader from taking "neither located
    nor counted" to mean the file reads clean.

### Cost self-report

- **Tokens (total):** null. The orchestrator records it from the
  task-notification usage.
- **Estimated USD:** null
- **Duration (minutes):** about 40, my estimate (the suite alone took about
  12).
- **Source of the number:** harness report, recorded by the orchestrator.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none. No code change; only this file is
  committed.
- **Follow-up work identified:** this is outside SPEC-069, a SPEC-067/063
  gap.
  - **What I measured.** A top-level `udta` holding `©xyz`
    (`+40.0000-074.0000/`) after the `mdat` reads `ok` with no finding in
    `exif-audit`. ExifTool 13.55 prints `[FLIR] UserData_xyz :
    +40.0000-074.0000/`, because `-v2` shows it reading the top-level `udta`
    as FLIRData.
  - **What the records say.** HANDOFF-176 recorded "Neither tool reads:
    top-level `udta/©xyz`". That may depend on where the box sits, or on how
    it was built.
  - **Why it matters.** ExifTool prints a raw location that the audit calls
    clean, so it is worth a measured look.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing much. "In a `udta` at any depth the walk enters" was the right
   question. Answering it meant listing the places where the walk does not
   enter a `udta`.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The handoff could have said that only `moov`, `meco` and `moof` start
   the outside walk. That fact decides every "in a X" claim.

3. **If you did this task again, what would you do differently?**
   — I would build the probes with a real C2PA store from the start. Dummy
   JUMBF bytes make ExifTool print nothing even for the top-level box, so
   the "ExifTool prints no C2PA" check needs a positive control.
