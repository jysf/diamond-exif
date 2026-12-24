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
  id: HANDOFF-228
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-23
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-081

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

# HANDOFF-228: Public API stability tiers and a snapshot guard (SPEC-081) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-081 to `claude-sonnet-5-5`
(implementer) for **build**. The library's code does not change, only its
docs. You add:
- `api/exif-core.txt`: a sorted, generated listing of every public item of
  exif-core, with its stability tier (DEC-027);
- `scripts/api-snapshot.sh`: bash with inline `python3 -I` over rustdoc JSON
  from `nightly-2026-07-11`. It writes the listing, or with `--check` diffs
  it, and checks that no stable signature names an unstable type;
- `scripts/api-check-red-proof.sh`: a mutation test in a temporary copy,
  with a control and nine planted changes;
- three `app.just` recipes, an `api` CI job, and the tier docs.

Build it red, then green.

- **Branch:** `spec/public-api-review`, from `origin/main` `45451248` plus
  the SPEC-081 design. Open no PR.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. `decisions/DEC-027-public-api-stability-tiers-and-snapshot-guard.md`,
     which defines the tiers;
  3. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-081-public-api-stability-tiers-and-a-snapshot-guard.md`.
     Its "Measured at design" and "The rule" are binding;
  4. `scripts/lint-red-proof.sh`, the model for the red proof;
  5. `app.just`, and the `fuzz` job in `.github/workflows/ci.yml`.

## Work order

1. **Red.** Write `scripts/api-check-red-proof.sh` and a stub
   `scripts/api-snapshot.sh` that always fails `--check`. Commit them alone
   as red, and show that the control fails.
2. **Green.**
   - Write the generator and the tier check, and the tier docs (the six
     module docs, the two types, and the crate doc's `# Stability`).
   - Generate `api/exif-core.txt`.
   - Add the recipes and the CI job.
   - Commit, then run the red proof until the control passes and all nine
     cases fail, each naming its item.
3. **Report the snapshot** (AC1): its line counts per tier and per kind,
   that re-exported items' methods are listed (`write::ExifBlock`), and that
   `ByteOrder` and `IfdKind` are `stable`.
4. **Full suite and gates** (AC5), on the commit you hand back. Rerun the
   full suite after your last code change.

## Stop and report

Stop and report, rather than working around it, if:
- a type form appears that the renderer cannot handle and the spec does not
  list;
- a stable signature names an unstable type other than `reader::ByteOrder`
  and `tiff::IfdKind`;
- `format_version` is not 60;
- a library code change seems needed. Only docs may change.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0` for tests, with `~/.cargo/bin` first in
  PATH.
  - `nightly-2026-07-11` is installed. Call it explicitly as
    `cargo +nightly-2026-07-11`.
  - macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55 (the full suite needs it): run it, never read its source,
  never pass `-m`, and put an alarm on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec081-build/`. Never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Do not
  edit DEC-027. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you
  did not start. Never merge or enable auto-merge. Leave no background
  processes.
- The full suite takes about 12 minutes, so run it in the background. **The
  last full-suite run must be on the exact commit you hand back.** If you
  commit after it (even the handback), say so and say what that commit
  changes.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

- Renaming, hiding or moving any item.
- Any library code change.
- cargo-semver-checks.
- macOS or Windows CI.
- The CLI's own surface.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: null` and
     `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section below:
   - the commits;
   - AC evidence for AC1–AC5;
   - the red proof's output lines;
   - the gates, naming the commit the full suite ran on;
   - deviations from the spec;
   - the reflection.
3. Run `just advance-cycle SPEC-081 verify`, tick the build line of the
   spec's timeline, commit, and push the branch.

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
