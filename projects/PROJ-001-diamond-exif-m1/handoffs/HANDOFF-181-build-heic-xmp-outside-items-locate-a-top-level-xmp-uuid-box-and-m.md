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
  id: HANDOFF-181
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-17
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-067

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

# HANDOFF-181: HEIC metadata outside items (SPEC-067) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-067 to `claude-sonnet-5-5` (implementer) for **build**.

SPEC-062 (merged in PR #108) pinned, as named uncounted exceptions, every place outside HEIC items where ExifTool 13.55 reads metadata that we neither locate nor count. jysf chose the **hybrid** rule for this spec (2026-12-17):
- locate XMP packets and plain TIFFs outside items, as regions and Exif blocks in file order;
- count every other metadata-bearing box as present but unread, with an issue each;
- decode no QuickTime atom.

The rule, the measured table (rows D, C, R, E, X, G, Q, T and S), the API, the ACs and the failing-test names are all in the spec. **The spec is binding.** This handoff only adds how to work.

**Branch:** `chore/spec-067-heic-outside-items`, from `origin/main` at `3a17aa05`. The design commit carries this handoff. Open no PR: the architect opens it.

## Context the Receiving Agent Needs

### Read, in order
1. **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-067-heic-xmp-outside-items-locate-a-top-level-xmp-uuid-box-and-m.md`. Read all of it: "Decided at design", "Measured at design", "The rule" §1–§5, ACs, Failing Tests and Notes.
2. **The DECs:**
   - DEC-025, its walker-containers bullet and its new amendment (the outside walk);
   - DEC-026, its amendments of 2026-12-17 and its new amendment (located or counted).

   Both new amendments are proposed. Do not edit the DECs: propose wording in the handback if needed.
3. **The SPEC-062 apparatus:**
   - `tests/support/oracle.rs` (`compare_heic`, `read_ours_heic`, `read_ours_first_or_last`, `heic_entry_covers`, `HEIC_PINS`, `HEIC_*` texts);
   - `tests/support/oracle_heic.rs` (`shapes()`);
   - `tests/heic_oracle.rs` (`UNCOUNTED`, the reads-less test, the outside-items tests);
   - `examples/oracle_record.rs` (`record_heic`).
4. **The code:**
   - `src/heic/walk.rs` (frames, `dispatch`, `enter_meta`, the caps);
   - `src/heic/mod.rs` (`BoxKind`, `kind_of`);
   - `src/heic/metadata.rs` (`Plan`, `Pending`, `Work`, `finish`, `HeicRegion`, `HeicExifBlock`);
   - `src/error.rs`.

### Probes
- The design's builders are `/private/tmp/claude-501/spec067d/mk.py` (→ `out/d*`) and `mk2.py` (→ `out2/e*`). They import SPEC-062 verify round 3's `/private/tmp/claude-501/spec062-verify3/tools/vb.py` and `s3.py`.
- Round 3's other shapes and their ExifTool outputs are in `/private/tmp/claude-501/spec062-verify3/p1/` to `p6/`.
- Rebuild every shape you need in Rust, in `shapes()` or `tests/support/heic_shapes.rs`. Do not commit the Python.

### Order of work
1. **Red:** the failing tests named in the spec, against today's code, plus the new shapes and their records (`just oracle-record`). Commit red, and record each failure's printed line.
2. **Walker:** the outside walk (AC1).
3. **Located and counted** (AC2, AC3, AC5), and the API (AC8).
4. **File order** (AC4).
5. **Parity** (AC6):
   - the comparator reads blocks in file order and takes CreatorTool from the last region;
   - the invariant counts both counters;
   - remove the SPEC-067 `UNCOUNTED` rows;
   - re-pin every SPEC-062 outside-items fixture as §5 says;
   - update the three outside-items questions in `guidance/questions.yaml`: resolved, or narrowed to the remaining pinned differences.
6. **Fuzz seeds** (AC9). Then the gates.

### Constraints
- `test-before-implementation` and `oracle-must-be-shown-red`: red commits before green, each red failure shown.
- `#![forbid(unsafe_code)]`, no panics on untrusted input, the five-lint deny set, no `#[allow]`, no new dependency, no I/O in the library.
- **No existing ExifTool record may change** (AC7). If one does, stop and report.
- Leave `fuzz/Cargo.lock` unmodified. Existing fuzz seeds unchanged; only add.
- If a shape measures differently from the spec's table, the record wins. Report it under "Decided where the spec is wrong".

### Toolchain
- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`.
- macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put an alarm on every call.
- Prefer perl over BSD `sed` for edits and mutants, and confirm each took.
- Run the full gates after your last edit, in the foreground. Do not hand back while a run is still going.

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes:
1. Red and green SHAs, with each red failure's printed line.
2. **Per AC:** the change with file and line, and the evidence. For AC5, give a table of every counted shape: its expected and actual `unread_boxes()`, and its issues.
3. **Counts before and after:** fixtures, records, HEIC divergence entries, question ids, `UNCOUNTED` rows, and the reads-less `(less, gap)`.
4. **Mutants,** each formed in scratch, confirmed and reverted, with the tests that catch it:
   - the outside walk not entering `udta`;
   - outside blocks appended after item blocks instead of in file order;
   - CreatorTool from the first XMP region instead of the last;
   - `unread_boxes()` left out of the reads-less invariant;
   - a zero-date `mvhd` counted.
5. **Diffs:**
   - `git diff --stat origin/main -- tests/oracle-fixtures` (added files only, no changed record);
   - `just oracle-record` run twice gives no diff;
   - `git diff origin/main -- fuzz/Cargo.lock` is empty.
6. **Gates:**
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`;
   - `just lint-no-allow`, `just forbid-unsafe`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass and `SKIP` counts);
   - the 60 s `heic_boxes` fuzz smoke;
   - `just validate`, `just cost-audit`.

## Out of Scope

The spec's Non-Goals:
- decoding any QuickTime atom;
- `CMT2`/`CMT4` root-kind parsing;
- `-ee` timed metadata;
- XMP decoding;
- the audit wiring (SPEC-063);
- the writer;
- SPEC-065 and SPEC-066.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter: `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it from the harness. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`, and the spec's `task.cycle` → `verify`.
4. Add the timeline line `- [x] build — HANDOFF-181 (claude-sonnet-5-5): …` before `- [ ] verify`.
5. Commit and push. Use Conventional Commits naming SPEC-067, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Do not merge, open a PR, or enable auto-merge.

**If blocked:** set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`; add a question to `guidance/questions.yaml`; commit and push.

### Housekeeping
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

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
