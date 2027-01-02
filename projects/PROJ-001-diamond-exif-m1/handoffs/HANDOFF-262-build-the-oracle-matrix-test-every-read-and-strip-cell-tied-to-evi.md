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
  id: HANDOFF-262
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2027-01-01
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-093

project:
  id: PROJ-001
  stage: STAGE-022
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

# HANDOFF-262: The oracle matrix, every read and strip cell measured against ExifTool (SPEC-093) (build)

## Delegation Summary

`claude-opus-5-6` (architect) hands SPEC-093 to a Sonnet subagent (implementer) for **build**.

You build one test that lists every cell of container × operation × condition and measures each against ExifTool: 18 fixtures, 18 committed records, and judges with hand-typed expectations. The last spec of this kind needed five reviews, because a judge that looked complete let leftover metadata pass. So every output is judged on its whole reading, and every rule has to be seen to fail. Nothing under `src/` or `fuzz/` changes.

- **Worktree:** `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/musing-wilson-037125`. Use absolute paths; never `cd` to the main repository.
- **Branch:** `spec/oracle-matrix`, already checked out. A draft PR is open. Do not open another, and do not mark it ready.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec, `projects/PROJ-001-diamond-exif-m1/specs/SPEC-093-the-oracle-matrix-test-every-read-and-strip-cell-tied-to-evi.md`. Outputs, Acceptance Criteria and Failing Tests are binding;
  3. `tests/support/write_records.rs` up to the comparator, `tests/support/exiftool_write.rs`, and the first 330 lines of `tests/strip_write_oracle.rs`: the record format, the live gate and the style to follow;
  4. `tests/support/passthrough_shapes.rs` up to `extension`, `store()` and `c2pa_uuid` in `tests/support/c2pa_shapes.rs`, and `exif_file` and `colr_file` in `tests/support/heic_item_shapes.rs`: the builders to reuse;
  5. `guidance/toolchain-brief.md`.

## Work order

1. **Red.** `matrix_shapes.rs`, the types and signatures of `matrix_records.rs` with stub judges, and the whole of `tests/oracle_matrix.rs`, with no records. Record what fails and its message. Commit: `test(spec-093): red: ...`.
2. **Green.** The records code, then `just oracle-record`: only the 18 new files may appear, and `git status --porcelain -- tests/oracle-fixtures/` must show nothing else. Then the judges. Commit: `test(spec-093): ...`.
3. **Compare every count and list with the spec.** If one differs, stop and report it with the cell names. Do not change an expectation to fit.
4. **Docs:** the README row, the CHANGELOG entry, the paragraph in design §8. `cargo test --test readme_claims` checks the first. Commit: `docs(spec-093): ...`.
5. **Show each rule can fail.** Disable, one at a time, each rule of M1 to M6, the digest and the cell check, and widen each hand-typed list by one entry. Record which test goes red. Restore each time; commit none of this. A rule that can be disabled or widened with nothing going red needs a test.
6. **Try to fool it.** In a scratch copy of the worktree under the scratch directory, make the library leave one thing in (the GPS IFD under `gps`, the thumbnail bytes under `all_pii`, the C2PA chunk under `everything`), re-record there, and check that the judges fail on the fresh records and not only on the digest. Report what passed.
7. **Gates.** `cargo fmt --check`; `cargo +stable clippy --all-targets --all-features -- -D warnings`; `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test oracle_matrix --test strip_write_oracle --test passthrough_oracle --test c2pa_oracle --test readme_claims --test crate_policy`; any other test that includes a file you changed; `just validate`; `./scripts/gate-audit.sh`. One cargo command at a time. Do not run the full suite; CI runs it. Say how long `oracle_matrix` takes, live and replay.
8. Stop every process you started. Fill in the handback, commit it as `docs(spec-093): HANDOFF-262 build handback`, and push the branch.

The architect's prototype is in `/private/tmp/claude-501/s/621862471984/scratchpad/matrix/`: `src/main.rs` builds the 18 fixtures, `out/` holds every input and output, `table.txt` and `delta.py` the measurement. Read only. The fixture code may be adapted; the expectations come from the spec, not from its output.

## Environment

- In every shell call that uses cargo: `export RUSTUP_TOOLCHAIN=1.90.0 PATH="$HOME/.cargo/bin:$PATH"`. For the clippy call, `cargo +stable` overrides it.
- The shell is zsh on macOS: no `timeout`, and BSD `grep` has no `-P`. Use `rtk proxy grep` if `grep` output looks shortened.
- ExifTool 13.55 is installed. It is run as a separate process; never read or copy its source.
- Scratch files go under `/private/tmp/claude-501/spec093-build/`.

## Out of Scope

- Anything in the spec's Non-Goals. If you find what looks like a fault in the library, report it; do not fix it.
- Dispatching a workflow, pushing any other branch or a tag, opening or merging a PR.
- `decisions/INDEX.md` and `fuzz/Cargo.lock`: never commit a change to either.
- Bare `git stash`, and stopping any process you did not start.

Commits end with a `Co-Authored-By: Claude <your model> <noreply@anthropic.com>` line that names the model you ran as. For `tokens_total` and `duration_minutes`, leave null and say in `notes` (a quoted string) that the orchestrator fills them from the harness report.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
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
