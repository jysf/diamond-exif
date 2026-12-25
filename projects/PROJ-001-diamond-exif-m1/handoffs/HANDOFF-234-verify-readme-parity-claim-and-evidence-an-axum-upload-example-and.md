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
  id: HANDOFF-234
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-25
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-083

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

# HANDOFF-234: README parity claim and evidence, an axum upload example, and the README's CLI help checked (SPEC-083) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-083 to `claude-opus-5-5`
(verifier) for **verify**. You did not build this. Review it cold, and
return exactly one verdict: ✅ APPROVED (at a commit SHA), ⚠ PUNCH LIST, or
❌ REJECTED.

- **Branch:** `spec/readme-examples`, draft PR jysf/diamond-exif#131. The
  build is commits `6931b117`..`215d579e`. `fe90a46f` is the last code
  commit, and CI run 51833953151 ran on it.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-083-readme-parity-claim-and-evidence-an-axum-upload-example-and.md`;
  3. the build handoff and its handback,
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-233-*.md`. Treat
     its claims as claims to check;
  4. `git diff 4b7d15ba..215d579e`.

## What to check

1. **The parity claim is true, sentence by sentence.** This is the spec's
   main risk. For every sentence of `## Parity with ExifTool` and every row
   of its table:
   - open the cited test file, and find the assertion that backs the
     sentence;
   - flag any sentence that claims more than the tests assert: a format,
     a comparison or a count with no assertion behind it;
   - **the counts:** the builder replaced the README's 183 and 364 with 204
     of 289 and 377 of 638, saying no test asserted the old ones. Confirm
     which numbers `tests/inventory_oracle.rs` asserts, and that the 174 is
     asserted too;
   - **the limits:** the README now says a few HEIC fixtures were written
     by macOS `sips` from a generated image. Confirm this from the
     fixtures' provenance (their generator, records or specs). If you
     cannot, it is a punch-list item;
   - the residuals from the old Verification bullet (C2PA kept, XMP GPS
     composite, carriers removed) are all still stated.
2. **The guard (`tests/readme_claims.rs`).**
   - Run it: 12 tests.
   - For each of the 6 red proofs, confirm the mutation happens and the
     test asserts both halves: its own check fails, and the other five
     pass.
   - Read each check for a way to pass vacuously, such as a help block
     that is not found, an empty table, or a `*_live.rs` glob matching
     nothing.
   - Confirm the coverage check really lists every `tests/*_oracle.rs` and
     `tests/*_live.rs`. Compare it with `ls tests/`.
3. **The example (AC1).**
   - Run it on port 0 yourself.
   - `curl` the seed `fuzz/seeds/audit/audit-full-house-jpeg`, and `cmp`
     the response with `strip_corpus --emit <hash> all_pii`.
   - Confirm that a non-image gives 422, and that a body over 32 MiB gives
     413.
   - Read it for `unwrap` on request data.
   - Confirm it builds on `cargo +1.90.0`.
   - Stop your server by its PID.
4. **The smoke (AC2).**
   - Run `just example-smoke` and `just example-smoke-red-proof`.
   - Confirm the length witness reads `bytes_removed` from the run rather
     than assuming 0.
   - Confirm the server is stopped on every exit path, failures included.
   - Confirm every curl and ExifTool call has a time limit.
   - Break the real smoke once yourself, for example by having the server
     return `none`, in a scratch copy, and show that it fails.
5. **Nothing else moved (AC4).**
   - `cargo tree -e normal,build -p exif-core` lists only exif-core.
   - `[dependencies]` is unchanged.
   - `just sys-check`, `just deny` and `just api-check` pass.
   - `fuzz/Cargo.lock` and `docs/USAGE.md` are unchanged.
   - No library or CLI source changed.
6. **CI (AC5).** Read run 51833953151. Confirm that `test`, `test-macos`,
   `test-windows`, `msrv` and `example-smoke` passed, and that the
   `example-smoke` log shows the axum lines. Use `gh run view`, and do not
   poll.
7. **Gates.**
   - `just lint`;
   - `cargo +stable clippy --all-targets --all-features -- -D warnings`,
     and the same with `--target x86_64-pc-windows-msvc`;
   - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`;
   - `just validate`;
   - `cargo test --test readme_claims --test release_layout --test fuzz_layout --test ci_layout`.

   You need not rerun the full suite unless something you find puts the
   builder's run in doubt.
8. **Decision drift:** `just decisions-audit --changed`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0` for tests, with `~/.cargo/bin` first in
  PATH. Stable is 1.101.0, with the Windows target installed. macOS has no
  `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put a
  time limit on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  with absolute paths. Scratch files go in
  `/private/tmp/claude-501/spec083-verify/`. Never `cd` to the main
  repository.
- **Change no code.** You may commit only this handoff's handback.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified.
- Never kill a process you did not start, and leave none running.
- Never merge or mark the PR ready.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Out of Scope

- An Actix or Workers example, a real-camera corpus, `docs/USAGE.md`, and
  the 24 h fuzz gate.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `verdict`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#131"` and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section:
   - the verdict and the commit it applies to;
   - the evidence for each check above;
   - for a punch list, each item with its file, line and the fix it needs;
   - the reflection.
3. Commit the handoff and push the branch. Do not advance the spec's
   cycle; the orchestrator does that.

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
