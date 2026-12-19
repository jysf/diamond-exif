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
  id: HANDOFF-201
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-19
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-070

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

# HANDOFF-201: HEIC top-level udta: count each child ExifTool prints (SPEC-070) (verify, round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-070 to an independent
`claude-opus-5-5` (verifier) for **verify round 1**. You did not design or
build it. Check every claim against git, disk and ExifTool yourself. You make no
code changes. You return exactly one verdict.

- **PR #117**, branch `spec/heic-udta`, from `origin/main` `0ecc8efa`.
- **Commits:**
  - design `f0334f4b`, advance `1beef54e`;
  - red `53b287a3`;
  - library `ebb6d612`, green `44c2dc18`;
  - handback `61ad00b2`;
  - build cost `b2e496ae`;
  - build deviations recorded in the spec, `c510ca41`.

  The verify-handoff commit is on top.
- **Read first:**
  1. `AGENTS.md`.
  2. The whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-070-heic-top-level-udta-count-each-child-exiftool-prints.md`.
     Judge against its "Measured at design", "The rule", the fixture table,
     "The judge", "Changed at build", AC1–AC7 and Failing Tests.
  3. The build handoff HANDOFF-200 and its `## Handback`.
  4. `tests/support/heic_udta_shapes.rs` and `tests/heic_udta_oracle.rs`.

## What to check

1. **The rule in the code.** Read `src/heic/walk.rs` (`Ctx::TopUdta`, the two
   new `dispatch` arms, `pop`) against "The rule", clauses 1–3:
   - every top-level `udta` is entered, wherever it sits;
   - a child is counted unless its type is `uuid` or its payload is empty;
   - nothing is entered, decoded or located inside a child;
   - a `udta` anywhere else is unchanged (SPEC-067's rule);
   - a bad child ends the `udta` but not the top-level walk.

   Confirm that only `get` and checked arithmetic are used.
2. **AC1, the reader.** For all 40 rows:
   - the counted types and their offsets, where the expected offsets come from
     the test's own construction arithmetic and not from the reader;
   - `unread_boxes()`;
   - nothing located;
   - the named issue on Z, AA and AC;
   - the walk going on after the `udta`.
3. **AC2, the oracle and the record.**
   - `git diff 0ecc8efa HEAD --stat -- tests/oracle-fixtures` must be new
     files only.
   - Run `just oracle-record` in a clean clone, and confirm `git status` stays
     empty.
   - Compare each of the 40 sections with the spec's ExifTool column, row by
     row.
   - Write the fixtures out from `heic_udta_shapes` with a throw-away test,
     and run ExifTool yourself on at least A, E, H, K, Q, Z, AA, AC, AE, AI,
     AK, AL and AM.
4. **The judge.**
   - Read U1–U4 against "The judge". Both the replay and the live path must run
     every check, including U3's control check.
   - Run each of the 8 red tests yourself. Each must fail naming its check and
     its fixture.
   - Make one red edit of your own per check, different from the builder's.
     Suggestions:
     - U1: a `[FLIR]` name of another shape;
     - U2: swap the order of V's two lines;
     - U3: a `[XMP-dc]` line on H;
     - U4: a warning moved from AA to AB.
5. **AC4, the audit.** Confirm A, V, S, P, Q, H, K and I give what AC4 says,
   from the test and from `exif-audit --json` on the written-out fixtures.
6. **AC5, the fuzz model.**
   - `fuzz/shared/heic_box_invariants.rs` must type rule 2 from the bytes,
     independently of the reader.
   - Re-run the builder's mutant (drop the empty-payload check), and make two
     of your own:
     - count a `uuid` child;
     - enter a nested `udta`.

     Each must go red.
7. **AC6, the seeds.**
   - Hash `fuzz/seeds/heic_boxes/udta-xyz` and `udta-mak-uuid-too`, and their
     `fuzz/seeds/audit/heic-` copies, against rows A and V.
   - `examples/fuzz_seeds.rs` must regenerate them unchanged.
   - Check that the two new `tests/oracle-fixtures/exiftool/heic-seed-udta-*.txt`
     files are what the existing HEIC seed oracle writes, and that a test reads
     them.
8. **The pins.** Read every changed assertion, in:
   - `tests/fuzz_layout.rs`, `audit_model.rs` and `policy_preview.rs`;
   - `heic_oracle.rs` (the seed count, and
     `seeds_and_sips_files_have_no_unread_boxes`);
   - `audit_heic_oracle.rs` (the new `LOCATES_MORE` pin `heic-seed-udta-xyz`);
   - `heic_metadata.rs` (the removed `"a top-level udta"` case, and the
     reworded SPEC-069 comment).

   Each must follow from the rule or from two added seeds, with nothing else
   removed or loosened. Rule on whether `heic-seed-udta-xyz` belongs in
   `LOCATES_MORE`, given how that list's doc defines it, or in another list.
9. **The builder's decided rules and deviations.**
   - The four rules the builder decided:
     - U1's literal `x`;
     - trimmed trailing spaces;
     - the controls' located block and region;
     - one issue name per row in U4.
   - The two deviations recorded under "Changed at build".

   Rule on each. Confirm that none makes us count less than ExifTool prints.
10. **Docs.**
    - The DEC-026 amendment states clauses 1–5 faithfully, D1–D4 included.
    - The "Measured to agree" clause is added.
    - The rustdoc in `walk.rs` and `metadata.rs`, the CHANGELOG and the README
      are accurate.
    - Check every claim about *where* something is counted or not against the
      code, for each place it names. Placement wording took three verify
      rounds on SPEC-069.
    - `decisions/INDEX.md` and `fuzz/Cargo.lock` are untouched.
11. **Gates at the tip:**
    - `just lint` and `just lint-fuzz` (the lockfile must stay unchanged);
    - `cargo fmt --check` and `cargo +stable clippy --all-targets -- -D warnings`;
    - `just lint-no-allow`, `just forbid-unsafe` and `just doc`;
    - `just mutation-oracle`;
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: report the pass
      count. It must show 0 failed and 0 `SKIP`; the builder reported 2351.
    - `just validate` and `just cost-audit`;
    - `just fuzz-smoke heic_boxes` and `just fuzz-smoke audit`, 60 s each;
    - `gh pr checks 117`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS
  has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and run every
  call under `alarm 30`.
- Put scratch work under `/private/tmp/claude-501/spec070-verify1/`, in a clean
  clone with its own `CARGO_TARGET_DIR`.
- The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
  Never `cd` to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never
  merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict:
- ✅ APPROVED, at a SHA;
- ⚠ PUNCH LIST, with items sized S/M/L, each with its file, line and fix;
- ❌ REJECTED.

Put the evidence for each check, and a ruling on each builder rule and
deviation, in this file's `## Handback`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `verdict`, `basis: agent-result`, `branch`, `pr: 117`
     and `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with the verdict and the evidence.
3. Set both statuses to `completed`. Commit this file only, and push to
   `spec/heic-udta`. Do not advance the cycle; the architect does.
4. Reply with the verdict and a summary.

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
