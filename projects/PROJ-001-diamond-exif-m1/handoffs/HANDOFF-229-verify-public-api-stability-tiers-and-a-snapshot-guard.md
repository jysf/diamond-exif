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
  id: HANDOFF-229
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-24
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

# HANDOFF-229: Public API stability tiers and a snapshot guard (SPEC-081) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-081 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec and DEC-027, not against the builder's account of it. Return exactly one
verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/public-api-review`, PR jysf/diamond-exif#128.
  Do not commit code. Write only this handoff's Handback section and its
  `handback:` front matter, then commit and push that alone.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. `decisions/DEC-027-public-api-stability-tiers-and-snapshot-guard.md`;
  3. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-081-public-api-stability-tiers-and-a-snapshot-guard.md`.
     Its "The rule" and Acceptance Criteria are what you verify;
  4. the diff: `git diff f78597fc..HEAD` (the design commit is `f78597fc`);
  5. the build handback in
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-228-build-public-api-stability-tiers-and-a-snapshot-guard.md`,
     as a claim to check, not as evidence. It lists deviations; judge each.

## What to check

1. **The snapshot is complete and true.** Build rustdoc JSON yourself with
   `cargo +nightly-2026-07-11 rustdoc --lib --locked -- -Z unstable-options
   --output-format json`, into a target directory of your own. Then write
   your own independent lister (do not reuse `api-snapshot.sh`'s Python).
   - Every public item reachable from the crate root appears exactly once,
     at its canonical public path, and nothing private appears. Report any
     item missing on either side.
   - The tiers match DEC-027 item by item. In particular, `ByteOrder` and
     `IfdKind` are `stable`, everything under the six unstable modules is
     `unstable`, and every root re-export has a `use` line.
   - Fields, variants, inherent methods, associated consts and non-synthetic,
     non-blanket trait impls are listed. Check a sample of each against the
     source.
   - The file is sorted, and `scripts/api-snapshot.sh` rewrites it
     byte-for-byte.
2. **Signatures are rendered faithfully.** Pick at least 15 signatures that
   use generics, where-clauses, lifetimes, `impl Trait`, slices or arrays,
   tuples, `Option` or `Result`, `&mut`, or associated consts. Compare each
   with the source. Confirm that an unhandled type form is an error naming
   the item, never a placeholder: feed the renderer a form it lacks, or show
   from the code that every branch is covered or errors.
3. **The check catches what it must.** In a scratch worktree, run the red
   proof and confirm the control passes and all nine cases fail, each naming
   its item. Read each mutation in `api-check-red-proof.sh`: does it plant
   what the spec's list says? Cases 4, 5 and 6 were changed so the copy
   compiles; case 6 uses a type alias. Judge whether each still tests what
   the spec meant. Then plant faults of your own, one at a time, and run
   `--check` against the committed snapshot. Include at least:
   - a signature change that renders identically if the renderer is lossy,
     for example `&[u8]` to `&[u8; 4]`, `&T` to `&mut T`, or a changed
     lifetime or generic bound;
   - a root re-export retargeted to a different item of the same name;
   - a method's visibility narrowed to `pub(crate)`;
   - `#[non_exhaustive]` removed from a stable enum;
   - a new stable item whose signature names an unstable type only inside a
     generic argument (for example `Option<&tiff::Ifd>`). It must fail the
     tier check with the snapshot regenerated.
4. **The tier check's rule.** A stable `use` that targets an unstable item
   is counted as a tier violation, a deviation the builder made. Decide
   whether it is consistent with DEC-027, and whether any current line hits
   it. Confirm that write mode writes the snapshot and then fails on a
   violation, and that `--check` fails on a violation even when the
   snapshot matches.
5. **The format pin.** With the override variable set, a `format_version`
   other than 60 fails, naming both numbers. Confirm that the variable
   cannot change a normal run's result.
6. **Drift from the spec's text.** The spec writes the `use` line as
   `stable use exif_core::StripPolicy = exif_core::policy::StripPolicy`.
   The snapshot uses `: `. Also judge the `#[non_exhaustive]` and
   private-fields flags, and the skipped `StructuralPartialEq` impls. For
   each, say whether the spec text or the code should change. Wording fixes
   go on a punch list only if they matter to a reader of the snapshot.
7. **Docs, recipes and CI.**
   - The six unstable module paragraphs, the two types' stable notes and
     the crate's `# Stability` section say what the spec's point 3 says.
     The "pin one exactly" sentence is kept.
   - `cargo doc --no-deps` adds no warnings.
   - The `app.just` recipes run.
   - The `api` job in `ci.yml`:
     - it runs on `ubuntu-latest`;
     - it pins `nightly-2026-07-11`;
     - it runs `--check` and then the red proof;
     - its comment says what the spec says.
     Read it as YAML, and check that an action it uses at `@master` is
     acceptable next to the other jobs' pins.
   - The CHANGELOG `### API` entry and the toolchain-brief line are
     accurate.
8. **Nothing else moves.** `src/` changes are doc comments only. No item is
   renamed, hidden or moved. `fuzz/Cargo.lock` and `Cargo.lock` are
   untouched.
9. **Gates, your own runs on HEAD.**
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 0 failed and
     0 SKIP lines;
   - `just lint`, `cargo +stable clippy --all-targets -- -D warnings`,
     `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`;
   - `just api-check` and `just api-check-red-proof`.
   - Bash scripts: run `shellcheck` if it is installed, and confirm that
     `set -euo pipefail` or the house equivalent is used.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  `nightly-2026-07-11` is installed; its rustdoc JSON is format_version 60.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
  Plant faults only in a scratch worktree under
  `/private/tmp/claude-501/spec081-verify/` (`git worktree add --detach`),
  and remove it when done. Use absolute paths, and never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- The full suite takes about 12 minutes; run it in the background.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `verdict`,
   `basis: agent-result`, `branch`, `pr: 128` and `completed_at`. Set
   `tokens_total` and `duration_minutes` to `null`, with a note that the
   orchestrator records both.
2. Fill the Handback section below: the verdict first, then the evidence
   for each check above, the cost self-report, drift and the reflection.
3. Commit only this handoff, and push.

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
