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
  id: HANDOFF-195
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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

# HANDOFF-195: HEIC C2PA manifest box: locate and name it (SPEC-069) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-069 to `claude-sonnet-5-5`
(implementer) for **build**. The spec is designed and measured. The change:
- the HEIC walker locates the JUMBF of a top-level C2PA `uuid` box (purpose
  `manifest`) as a new public `HeicRegion::Jumbf`;
- the audit names it `c2pa` or `jumbf` with the existing `is_c2pa_store`;
- `tests/c2pa_oracle.rs` judges 32 new HEIC fixtures, with two new relations
  (J6, J7);
- both fuzz models learn the rule;
- three seeds are added;
- the DEC-026 and DEC-006 amendments are written.

Build it red, then green.

- **Branch:** `spec/heic-c2pa`, from `origin/main` `0a9ce3bc`. The design
  commit is on it. Open no PR; the architect does.
- **Read first, in order:**
  1. `AGENTS.md`.
  2. The whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-069-heic-c2pa-manifest-box-locate-and-name-it.md`.
     Its "Measured at design" table and "The rule" are binding.
  3. `tests/support/c2pa_shapes.rs` and `tests/c2pa_oracle.rs`.
  4. `src/heic/walk.rs`: the `(Ctx::Top, BoxKind::Uuid)` arm and `locate_xmp`.
  5. `src/heic/metadata.rs`: `Pending`, `position`, and the `Outside` match.
  6. `fuzz/shared/heic_box_invariants.rs`: the outside-walk model.
  7. `fuzz/shared/audit_invariants.rs`: `derive_heic`.
- **Design scratch, for comparing only; do not copy it:**
  - probe files and the probe builders:
    - `/private/tmp/claude-501/stage021d/*.heic`;
    - `/private/tmp/claude-501/s/621862471984/scratchpad/probe.py`, `probe2.py`
      and `probe3.py`;
  - a rough scratch build of the walker, metadata and audit change:
    `/private/tmp/claude-501/s/621862471984/scratchpad/mut069`. It has no
    fixtures or models.
  - the full-suite log of that build:
    `/private/tmp/claude-501/s/621862471984/scratchpad/mut069-test.log`.

## Work order

1. **Red.**
   - Add the Failing Tests in `tests/heic_metadata.rs` and `tests/audit_heic.rs`.
   - Add the HEIC rows and fixtures, the `Unread { control }` and `OursOnly`
     relations, and the J6/J7 checks, with their red tests, in
     `tests/support/c2pa_shapes.rs` and `tests/c2pa_oracle.rs`.
   - Leave the record unchanged for now.
   - Commit this alone as red, and show the failures. The reader tests fail
     because no `Jumbf` region exists. The replay fails on the missing
     `## heic-…` sections.
2. **Library.**
   - `src/heic/walk.rs`: a `C2PA_BMFF_UUID` constant and the payload function
     of rule 2. Use only `get` and checked arithmetic.
   - `src/heic/mod.rs`: `Outside::Jumbf`.
   - `src/heic/metadata.rs`: `HeicRegion::Jumbf`, placed at its own offset in
     file order. Its rustdoc states the rule.
   - `src/audit/mod.rs`: `audit_heic` maps the region. Also update the
     `RegionKind` docs and the module docs.
3. **Record.**
   - Run `just oracle-record` once, with ExifTool 13.55 on PATH and under an
     alarm.
   - `git diff tests/oracle-fixtures/exiftool-c2pa/records.txt` must show only
     the 32 new `## heic-…` sections, matching the spec's table, and no changed
     or deleted line. If anything else differs, stop and report.
   - Then check the other records `oracle-record` rewrites. Any change outside
     the seed additions of step 5 is a stop.
4. **Fuzz models.**
   - `heic_box_invariants`: type the rule again from the spec, not from the
     reader. That means the user-type constant, the purpose and offset checks,
     and the top level only. Compare the new region's `offset`, its bytes and
     its pointer, as the `XmpBox` arm does.
   - `audit_invariants::derive_heic`: map `HeicRegion::Jumbf` with
     `model_is_c2pa`.
   - AC5's mutant: drop the `manifest` comparison from the `heic_boxes` model
     in a scratch copy, show a named test failing, and restore it.
5. **Seeds.**
   - Add `c2pa-manifest`, `c2pa-other` and `c2pa-merkle` to
     `fuzz/seeds/heic_boxes`, byte for byte the fixtures `heic-c2pa`,
     `heic-other` and `heic-purpose-merkle`. Use whatever generator writes that
     directory (`examples/fuzz_seeds.rs`), so regenerating it reproduces them.
   - Their `heic-` copies in `fuzz/seeds/audit` follow from the existing copy.
   - Extend `c2pa_audit_seeds_are_the_spec_059_fixtures`.
   - Update every count and record that pins either directory, by additions
     only. SPEC-068's commit `80b932a0` and HANDOFF-193's handback show the
     kind of pins involved, and that `budget_oracle`'s `check_dir` filters
     some prefixes.
6. **Docs.**
   - `CHANGELOG.md`, under Unreleased, and the README's HEIC bullet.
   - In `decisions/DEC-026-…`, a new
     `## Amendment (2026-12-18, SPEC-069; proposed, accepted on merge): C2PA manifest box`.
     It is the spec's "The rule" clauses 1–5, in prose.
   - In `decisions/DEC-006-…`, one `**HEIC:**` bullet under rule 2 of the
     2026-12-08 amendment, pointing at it.
   - Never commit `decisions/INDEX.md`.
7. **Full suite.**
   - Run `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`. It must
     give 0 failed and 0 `SKIP`.
   - The tests the design's mutation run moved are listed under "Expected to
     move" below. A test outside that list and the seed pins that moves is a
     stop: report it rather than re-pinning it.
8. **Gates, then the handback.** Run the AC7 gates, then
   `just fuzz-smoke heic_boxes` and `just fuzz-smoke audit`, 60 s each.

## Expected to move

**None.** The design ran the scratch change against the whole suite (62
binaries, 2304 passed, 0 failed). Only the seed pins of step 5 may change,
and only by additions. Any other test that moves is a stop.

## Rules you decide where the spec is silent

The spec means to leave no gap. If you still decide a rule it does not state,
measure it against ExifTool before handback; above all, measure any rule that
could make us read less. Examples are a placement, a byte layout, or an edge of
the payload. List each such rule in the handback with its measurement: the
file, the ExifTool lines, and ours. The verify re-runs them.

## Deviations

Scope changes are the architect's. Stop at that point and report it in the
handback, with the evidence, when any of these happens:
- a row of the table cannot be met as measured;
- a record line outside the new sections changes;
- a further test moves.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS
  has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put every
  call under an alarm.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`
  with absolute paths. Put scratch files under
  `/private/tmp/claude-501/spec069-build/`. Never `cd` to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never
  merge or enable auto-merge. Leave no background processes.
- `just test` stops at the first failing binary. Use
  `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` for the full count;
  it takes about 12 minutes.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables

- a red commit;
- green commit(s);
- every gate green;
- the handback filled;
- everything pushed to `spec/heic-c2pa`.

## Out of Scope

The spec's Non-Goals, in short:
- manifest parsing;
- C2PA in items, `idat` or nested `uuid`s;
- the `merkle` and `update` purposes;
- HEIC writing;
- Exif `0xCD41`;
- any change to `is_c2pa_store` or to JPEG, PNG or WebP.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null` and
     `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill the `## Handback` section:
   - the commits and the red failure output;
   - the evidence for each AC: the record diff summary, the J6/J7 red-test
     output and AC5's mutant output;
   - every rule you decided, with its measurement;
   - any further test that moved;
   - the gates and any deviations.
3. Set both statuses to `completed`. Run `just advance-cycle SPEC-069 verify`
   and tick `- [x] build` in the timeline.
4. Commit and push.
5. Reply with that summary.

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
