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
  id: HANDOFF-245
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-27
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-087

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

# HANDOFF-245: Rewrite JPEG harness checks only the formats it models (SPEC-087) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-087 to an independent
`claude-opus-5-5` (verifier) for **verify**. You did not write this code.
Judge it against the spec, not against the builder's report. Return
exactly one verdict:
- ✅ **approved**;
- ⚠ **punch list**: numbered, each with file:line and what would make it
  pass;
- ❌ **rejected**: the design is wrong, and why.

- **Branch:** `spec/harness-webp-skip`, draft PR jysf/diamond-exif#135.
  The hand-back commit is `cd05a78c`; the build's code is `7c017066`
  (red), `70126ed5` (green) and `72fd53d4` (docs). Later commits on the
  branch are handback and cost records only.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-087-rewrite-jpeg-harness-checks-only-the-formats-it-models.md`.
     "The rule" and the ACs are what you check;
  3. the build handback, the `## Handback` section of
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-244-build-rewrite-jpeg-harness-checks-only-the-formats-it-models.md`.
     Treat it as claims to check, not as evidence;
  4. `git diff d447b154..cd05a78c`.

## What to check

1. **`src/` is unchanged** from `d447b154`.
2. **The red is real.** Check out `7c017066` in a scratch worktree under
   `/private/tmp/claude-501/spec087-verify/` (never this worktree's
   branch) and run `cargo test --test fuzz_layout`. The replay and the
   equality test fail as the handback says, and nothing else fails.
   Confirm that at `7c017066` `models()` computes exactly `d447b154`'s
   skip rule (false for `Tiff` and `Png` only), so the red commit did
   not change behaviour.
3. **The equality test can fail (AC2).** Make your own mutations, run
   `fuzz_layout`, and revert each one. At least these:
   - M1: `models` true for `Tiff`;
   - M2: `models` true for `Webp` (the old bug);
   - M3: `models` false for `Gif`;
   - M4: `models` false for `BigTiff`;
   - M5: `models` false for `Empty` or `Unknown`;
   - M6: in the test, drop one variant's sample (the nine-variant
     coverage check must catch it);
   - M7: in `check_input`, drop the early return (the replay must go
     red).
   Each must go red. If one stays green, say what the test does not
   cover.
4. **The test is sound.** Each sample's `sniff` is checked to be its
   intended variant; the policies cover what `decode` can produce; the
   library side is read from `exif_core::write::strip`, not from a copy.
   The harness (`fuzz/shared/*.rs`) does not call `strip`'s dispatch or
   `ContainerKind::strippable` to decide what it models; only
   `tests/fuzz_layout.rs` compares.
5. **`models` is an allow-list:** any sniff not named is false. The
   builder used `matches!` instead of a `match` with a wildcard (a clippy
   lint); check the behaviour is the same, and that the comment names
   SPEC-022, SPEC-037 and SPEC-038.
6. **The regression file** is byte for byte the artifact: its SHA-1 is
   `105c67ba7ef13e7e4b8fd12b6a9394be80e79884`, 403 bytes.
7. **Docs.** `docs/fuzzing.md` states the third run's facts correctly:
   run 52185955403, dispatched 2026-12-27 at `d447b154`, `rewrite_jpeg`
   crashed in chunk 1 after 1 h 19 min on a WebP input its skip list did
   not name. The placeholder is kept and now says "after SPEC-087
   merges". The CHANGELOG line exists.
8. **AC3:** `cargo +nightly-2026-07-11 fuzz run rewrite_jpeg <the regression file>`
   exits 0. You need not repeat the 60 s smokes.
9. **CI:** read the runs on the branch tip once with
   `gh run list --commit <sha>`. List every run and its conclusion. Do
   not poll.

You need not rerun the full suite; `fuzz_layout`, clippy and `cargo fmt --check`
are enough.

## Housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"` in every
  shell call. Clippy:
  `cargo +stable clippy --all-targets --all-features -- -D warnings`.
- macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
  Use absolute paths, and never `cd` to the main repository. Do
  mutations in the worktree and revert them with `git checkout -- <file>`,
  or do them in a scratch worktree. When you finish, `git status --short`
  in the worktree must be empty apart from your handback edit, and any
  scratch worktree must be removed with `git worktree remove`.
- If you fuzz, never put a `fuzz/seeds/` directory first.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
- Never merge, mark the PR ready, enable auto-merge, or dispatch or
  cancel any workflow.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`,
   `basis: agent-result`, `branch`, `pr: "jysf/diamond-exif#135"` and
   `completed_at`. Leave `tokens_total: null` and `duration_minutes: null`,
   with a note that the orchestrator records both.
2. Fill the `## Handback` section: the verdict on its own line; then the
   evidence for each of the nine checks, including each mutation and its
   result; then a punch list if there is one.
3. Commit the handoff alone, and push `spec/harness-webp-skip`. Do not
   run `advance-cycle`: the orchestrator records the verdict.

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
