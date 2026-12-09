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
  id: HANDOFF-148
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: pending                  # pending | accepted | completed | rejected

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

# HANDOFF-148: C2PA detection (SPEC-059) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-059 to an independent `claude-opus-5-5` (verifier) for the **verify** cycle. You did not build this. Review it cold, and check every claim against git and disk yourself; do not take the build handback's numbers on trust.

- **PR:** #104, branch `chore/spec-059-c2pa-detection`.
- **Design:** `476114e`.
- **Build commits:** red `83d431d`, green `9c406c5`, handback `aa51f9b`.
- **Orchestrator's commit:** cost, the DEC-006 rule 2 wording for split stores, and this handoff.

The change is the first `src/` change of STAGE-020:
- `is_c2pa_store` (`src/audit/c2pa.rs`);
- `RegionKind::C2pa`, reported as `c2pa`, with category `Jumbf`;
- the audit's naming for JPEG (including split stores), PNG and WebP;
- the fuzz harness models updated;
- an ExifTool oracle test over 15 fixtures with one record;
- docs and a CHANGELOG entry.

The rule is the proposed DEC-006 amendment (2026-12-08, SPEC-059). You make no code changes: you return one verdict.

## Context the Receiving Agent Needs

### Primary

1. `AGENTS.md` §12 and §15 ("During verify", oracle-must-be-shown-red, lossless decode), and the lint rules.
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-059-c2pa-detection-identify-a-jumbf-box-as-c2pa-by-its-jumd-labe.md`**: the measured table, Outputs, the fixture table, AC1 to AC9.
4. `decisions/DEC-006-*.md`, its last amendment.
5. The build handback, `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-147-*.md`, with its deviations:
   1. Split stores need reassembly: `is_split_c2pa_store` in `src/audit/mod.rs`. The orchestrator has since reworded DEC-006 rule 2 to say so.
   2. The five `audit` fuzz seeds were not added, because the seed corpus is pinned by the inventory and budget oracles. This is an open question for jysf, `spec-059-audit-seeds-vs-pinned-records`. Instead, `fuzz/shared/audit_invariants.rs` models `C2pa`, and a test runs the harness over the 15 fixtures.
   3. `a_non_image_reads_as_an_error` has no truncated-WebP half, since with `-Warning` the warning goes to stdout.

### What to check

1. **The detector is the rule, exactly.**
   - Read `is_c2pa_store` against DEC-006 rule 1: `jumb` `TBox`; a 32-bit `LBox` of at least 8 and within the data; the first child is `jumd`, with its own `LBox` in bounds; the full 16-byte UUID.
   - Under the five-lint deny set, is it panic-free on every input?
   - Try inputs of your own in a scratch test: every length 0 to 40 of a valid store, random bytes, and an `LBox` of `u32::MAX`.
2. **Split-store reassembly.**
   - Read `is_split_c2pa_store`. What does it do with:
     - a gap in `Z`;
     - a duplicate `Z`;
     - `Z` > 1 before `Z` = 1;
     - a continuation that does not repeat `LBox`/`TBox`;
     - two stores with different `En`;
     - a later segment of the same `En` after an unrelated segment?
   - Is any of these unbounded in time or memory? Is the reassembly a copy, and is that consistent with the crate's zero-copy, borrowed-slice rule (DEC-002) and its budgets?
   - Measure one split case with ExifTool that the fixtures do not hold, and compare.
3. **Nothing else changes (AC3).**
   - Every `match` on `RegionKind` treats `C2pa` as `Jumbf`: category, severity, may-hold, the preview's counts and dispositions, the writer's removals.
   - Compare `exif-audit --json` on origin/main and at the tip over the 15 fixtures, and over the existing test corpus. The only difference allowed is `"region":"jumbf"` becoming `"region":"c2pa"` where the rule says so.
   - The WebP carrier row change: was that region a real store, and is the change right?
4. **Oracle and records (AC5, AC6).**
   - The judge's J1 to J4 do what the spec says.
   - The success rule holds: exit 0, empty stderr, and the file-type check. Is the dropped truncated-WebP case a real gap here, since a broken file can read as "success with warnings"? Try one.
   - `committed_records_match_live` and the replay hold.
   - In a scratch clone, `just oracle-record` changes nothing.
   - Each AC6 red-proof edits what it says, and its control passes.
5. **Mutants (AC7).** Re-form M1 to M7 in a scratch clone; each must fail a named test. Add at least two of your own: on the split reassembly, and on the region-to-category mapping.
6. **Fuzz (deviation 2).**
   - Does the harness model change catch a wrong `C2pa` handling? Plant one.
   - Run the 60 s smoke of `audit` and `jpeg_segments`.
   - Say whether the unadded seeds leave a real coverage gap. The fuzzer reaches the detector only through mutation of existing seeds. Do any existing `audit` seeds hold a `jumb` box?
7. **Docs and DEC.**
   - The DEC-006 amendment (with the new rule 2 wording) matches the code.
   - The `Region::Jumbf` doc, the README line, and the CHANGELOG are correct.
   - `fuzz/Cargo.lock` is unchanged.
8. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP` lines);
   - `just validate`;
   - `gh pr checks 104`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Clippy also runs on stable 1.100.1.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Do scratch and mutation work under `/private/tmp/claude-501/spec059-verify/`, in a clean clone with its own `CARGO_TARGET_DIR`. In the worktree you may run tests, but leave `git status` clean apart from your handback edit.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST or ❌ REJECTED. A punch list sizes each item S, M or L, names the file and line, and says what would fix it. Write the evidence for each check into this file's `## Handback`.

## Out of Scope

- Making fixes (the orchestrator routes them).
- Deciding the seeds question (jysf's). Give your evidence only.
- Manifest parsing, HEIC, `XLBox`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `verdict`;
   - `basis: agent-result`;
   - `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section.
3. Set `handoff.status` and `handback.status` → `completed`.
4. Commit on the branch, ending the message with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push. Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch; never cd to the main repository.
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
