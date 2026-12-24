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
  id: HANDOFF-230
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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result             # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/public-api-review
  pr: 128
  completed_at: 2026-12-24         # YYYY-MM-DD
  notes: "tokens_total and duration_minutes left null: the orchestrator records both."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-230: Public API stability tiers and a snapshot guard (SPEC-081) (re-verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-081 back to an independent
`claude-opus-5-5` verifier, after HANDOFF-229's punch list. Return exactly one
verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/public-api-review`, PR jysf/diamond-exif#128.
  Do not commit code. Write only this handoff's Handback section and its
  `handback:` front matter, then commit and push that alone.
- **Read first:**
  1. `AGENTS.md`;
  2. the Handback of
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-229-verify-public-api-stability-tiers-and-a-snapshot-guard.md`:
     its one punch-list item and its evidence;
  3. the fix: `git diff d746274f..HEAD -- scripts app.just CHANGELOG.md`.
     It is the commit `fix(spec-081): the tier check sees struct and enum
     generics; red-proof case 10`.

Everything else HANDOFF-229 approved stands. Re-check only what the fix
touches.

## What to check

1. **The item is fixed.** In `scripts/api-snapshot.sh`, the `struct` and
   `enum` lines now pass the types their own generics and where-clause name
   to the tier check. In a scratch worktree, plant both of HANDOFF-229's
   faults one at a time, then regenerate the snapshot and run `--check`.
   Each must fail with `TIER VIOLATION`, naming the item and
   `exif_core::tiff::Ifd`. The faults are:
   - `pub struct VStruct<T: Into<crate::tiff::Ifd>>` in `policy`;
   - `pub enum VEnum<T> where T: Into<tiff::Ifd>` in `policy`.
2. **No false positives, nothing else moves.**
   - `scripts/api-snapshot.sh --check` passes on HEAD.
   - `api/exif-core.txt` and `src/` are unchanged since `d746274f`.
   - A planted stable generic struct bounded only by stable or std types,
     for example `T: Into<crate::policy::StripSpec>` or `T: Clone`, gives no
     violation.
3. **Red-proof case 10 is honest.** `just api-check-red-proof` reports a
   passing control and 10 of 10 cases rejected.
   - Case 10 regenerates the copy's snapshot, so only the tier check can
     catch it, and the `SNAPSHOT DIFFERS` guard now covers it.
   - Revert only the generator's fix, in the scratch worktree, and show
     that case 10 then goes red, alone.
   - The script's header comment, `app.just`'s comment and the CHANGELOG now
     say ten.
4. **Gates on HEAD:** `just api-check`, `just api-check-red-proof`,
   `just lint`, `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`,
   `just validate`, and `shellcheck -x` on both scripts. The full suite is
   not required: no Rust code changed since HANDOFF-229's run, which had 2483
   passed. Confirm with `git diff d746274f..HEAD --stat` that no `.rs` file
   changed.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  `nightly-2026-07-11` is installed.
- The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
  Plant faults only in a scratch worktree under
  `/private/tmp/claude-501/spec081-reverify/` (`git worktree add --detach`),
  and remove it when done. Use absolute paths, and never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `verdict`,
   `basis: agent-result`, `branch`, `pr: 128` and `completed_at`. Set
   `tokens_total` and `duration_minutes` to `null`, with a note that the
   orchestrator records both.
2. Fill the Handback section: the verdict first, then the evidence for each
   check, the cost self-report, drift and the reflection.
3. Commit only this handoff, and push.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** spec/public-api-review, jysf/diamond-exif#128
- **Completed at:** 2026-12-24
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ APPROVED (at bd1c5b34)

**Evidence per check**

1. **The item is fixed.**
   - `scripts/api-snapshot.sh:609` and `:626` copy `R.refs` into `generic_refs` right after the generics and where-clause are rendered. `R.start(path)` at `:602` resets the refs first, so the copy holds only the item's own bound types. `:622` and `:630` pass the copy to `emit`.
   - I planted each fault alone in a scratch worktree, regenerated the snapshot, then ran `--check`:
     - `pub struct VStruct<T: Into<crate::tiff::Ifd>>(pub u8, PhantomData<T>)` in `policy`: `TIER VIOLATION: stable struct exif_core::policy::VStruct names unstable type exif_core::tiff::Ifd`, exit 1. Write mode also exited 1.
     - `pub enum VEnum<T> where T: Into<tiff::Ifd>` in `policy`, with `use crate::tiff;` added so it compiles: `TIER VIOLATION: stable enum exif_core::policy::VEnum names unstable type exif_core::tiff::Ifd`, exit 1.
2. **No false positives, nothing else moves.**
   - `scripts/api-snapshot.sh --check` on HEAD: matches (1481 lines), exit 0.
   - `git diff d746274f..HEAD -- api src` is empty, and `git diff d746274f..HEAD --stat` lists no `.rs` file.
   - I planted `pub struct OkA<T: Into<crate::policy::StripSpec>>` and `pub enum OkB<T> where T: Clone + Into<crate::error::Error>`. Write mode exited 0 and recorded both with their bounds. `--check` exited 0 with no violation.
3. **Red-proof case 10 is honest.**
   - `just api-check-red-proof` on HEAD: control green, 10 of 10 rejected, and case 10 names `exif_core::policy::RedProofGeneric`, `exif_core::tiff::Ifd` and `TIER VIOLATION`.
   - Case 10 regenerates the copy's snapshot and dies if the struct is not recorded. `api-check-red-proof.sh:150` fails the case if `SNAPSHOT DIFFERS` appears, so only the tier check can make it pass.
   - In the scratch worktree I put `scripts/api-snapshot.sh` back to its d746274f version and changed nothing else. The red proof then gave control green, cases 1 to 9 ok, and `FAIL case 10: ... --check PASSED (exit 0)`, "1 of 10 cases did not go red", exit 1. Case 10 failed and no other case did.
   - The script header (`:5`, `:11`, `:13`, case 10 listed at `:26`), the `app.just` comment and the CHANGELOG `### API` entry all say ten. The other uses of "nine" in the CHANGELOG are about other specs.
4. **Gates on HEAD (bd1c5b34), RUSTUP_TOOLCHAIN=1.90.0.**
   - `just api-check`: exit 0.
   - `just api-check-red-proof`: exit 0.
   - `just lint`: exit 0.
   - `cargo fmt --check`: exit 0.
   - `just validate`: exit 0 (82 artifacts).
   - `shellcheck -x` on both scripts: clean.
   - I removed the scratch worktree under `/private/tmp/claude-501/spec081-reverify/`. The working tree was clean before this handback.

### Cost self-report

- **Tokens (total):** null. The orchestrator records it.
- **Estimated USD:** null
- **Duration (minutes):** null. The orchestrator records it.
- **Source of the number:** none available (basis: agent-result)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:** none. The generator has no `trait` or `union` branch to check, because the crate has no public trait or union. If either is ever added, it needs the same care for generic refs.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing much. The `VEnum` fault as written (`tiff::Ifd`) does not compile in `policy` without `use crate::tiff;`. I added the import.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — I would plant the fault with a full `crate::` path from the start.
