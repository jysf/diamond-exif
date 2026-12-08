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
  id: HANDOFF-138
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-050

project:
  id: PROJ-001
  stage: STAGE-014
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

# HANDOFF-138: Judge undecoded blobs by content (SPEC-050) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-050 to an independent `claude-opus-5-5` (verifier) for the **verify** cycle. You did not build this. Review it cold, and check every claim against git and disk yourself; do not take the build handback's numbers on trust.

- **PR:** #97, branch `chore/spec-050-judge-binary-blobs-by-content`.
- **Design:** `77bb44d`.
- **Build commits:** red `13ed157`, green `1845df0`. The handback commit `ff85a7e` follows, then the orchestrator's cost commit.

The change is test-harness only. Read ExifTool's output this way: in `-n` list mode it prints an undecoded value as `(Binary data N bytes, use -b option to extract)`. The judge now runs ExifTool a second time on those files (`-j -b`) and writes each such value's bytes into the line as `(Binary data N bytes: <hex>)`. 4 records (16 lines) are re-recorded.

You make no code changes: you return one verdict.

## Context the Receiving Agent Needs

### Primary

1. `AGENTS.md` §12 and §15 ("During verify").
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-050-judge-undecoded-blobs-by-content-exiftool-s-n-list-mode-prin.md`**: Context, Measured at design, Outputs, the `fill_blobs` steps, AC1 to AC8, Failing Tests and Non-Goals.
4. The build handback: `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-137-*.md`, above all its two deviations.
5. `tests/support/exif_block_judge.rs`, the whole file, not only the diff.
6. The five call sites:
   - `tests/exif_block_live.rs`;
   - `tests/exif_block_oracle.rs` `read_live`;
   - `tests/exif_block_policy_live.rs` (two sites);
   - `tests/support/exif_block_records.rs` `record_shape`.

   Also read `tests/exif_block_order_sweep_live.rs`, which now imports `skip_value` and `json_text`.
7. The new tests in `tests/exif_block_oracle.rs`, and the 4 changed records.

### Branch contents you should expect

- **Code diff against `origin/main`:**
  - `tests/support/exif_block_judge.rs`;
  - the five call-site files and the order sweep;
  - `tests/exif_block_oracle.rs`;
  - `CHANGELOG.md` (one entry).
- **Records:** exactly `tests/oracle-fixtures/exiftool-exif-block/{precedence,oecf-sfr-dsd}-{le,be}.txt`, 16 lines, plus `projects/`.
- Nothing under `src/`, `fuzz/` or `decisions/`. Anything else is a finding.

### What to check

1. **The two build deviations first.** The builder added them beyond the spec; decide whether each is sound or a design change that needs routing back.
   - **(a) A bare JSON number is taken as a one-entry blob's text.** For the `row-masked-*` shapes, 0xA40B or 0x8828 is a BYTE or SHORT of count 1: the list prints `(Binary data 1 bytes …)` and `-j -b` gives an unquoted `1`.
     - Reproduce it with ExifTool.
     - Is "the number's text as the bytes" a faithful reading of the value? Would a changed byte show as a changed line?
     - Does the length check still guard the pairing?
     - Could a SHORT of count 1 (2 bytes) give a number whose text length equals N by chance, or not?
     - Are arrays, objects, `true`/`false` and `null` still `Err`?
   - **(b) Each blob tag is named on the command line.** `-j -b` with `Group:All` drops DNGPrivateData (0xC634, `policy/every-category/le`), so `read_block_text` appends `-Group:Name` for each tag with a blob line.
     - Reproduce the drop with ExifTool.
     - Check that naming a tag cannot add or reorder keys in a way that breaks the in-order pairing, including when a name appears twice (Copy keys) or in two groups.
     - Check how `-Group:Name` is formed for an unknown tag (`Exif_0xNNNN`) and for an InteropIFD or GPS tag.
     - Is `BLOB_SELECTORS` still exactly the spec's 11 entries, with no `-m`?
2. **Red then green.**
   - At `13ed157` the new tests fail for the spec's reasons.
   - At the tip, everything passes.
   - **Show red independently.** In a scratch clone of the tip, make `read_block_text` skip the blob run: AC2 and AC3 must fail live, and so must the records' `reproduce_live`.
   - Try at least three more mutants and record which test catches each. Candidates:
     - pair by `(group, name)` but take the LAST key, not in order;
     - drop the length check;
     - accept any JSON value as text;
     - write the hex in upper case;
     - match the JSON object by the last path component instead of the full path.
3. **`fill_blobs` soundness.** Check each of these:
   - base64 strictness: invalid characters, bad padding, a length that is not a multiple of 4;
   - the JSON unescape (`\uXXXX`, surrogates, lone surrogates);
   - a header path holding characters that `decode_lossless` or JSON would escape;
   - a list value containing ` : `;
   - lines that are not blobs, which must be kept byte for byte;
   - every failure is an `Err`, never a skip or a panic on ExifTool output.
4. **AC2 and AC3, live red.** The flipped offsets are inside the intended values, the control passes, and the messages name the tags.
5. **AC4, records.**
   - `git diff origin/main -- tests/oracle-fixtures/` is the 16 lines, with N unchanged and the hex matching the shapes' bytes. Derive 0xA40B and 0x8828 for `oecf-sfr-dsd` in both orders, and `00010002` for `precedence`, from `tests/support/exif_block_shapes.rs`.
   - Run `just oracle-record` in your scratch clone; it must change nothing.
   - Check the total bytes against `SIZE_LIMIT`.
   - The replay asserts that no `use -b option to extract` remains.
6. **AC5, AC7 and AC8.** Check:
   - the comparator red test;
   - the CHANGELOG entry and module doc;
   - the builder's AC8 account (note its explanation of why AC5 and the replay pass on the green tree with the blob run skipped).
7. **Blob-run counts.** The handback gives `exif_block_live` 26 of 1952, `policy_live` 10 of 68 and `oracle` 8 of 622. These were counted with temporary counters; a spot check is enough.
8. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (0 `SKIP` lines);
   - `just validate`;
   - `just cost-audit`;
   - `git diff --quiet origin/main -- src/ fuzz/ decisions/`;
   - `gh pr checks 97`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Clippy also runs on stable 1.100.1.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Do scratch and mutation work under `/private/tmp/claude-501/spec050-verify/`, in a clean clone with its own `CARGO_TARGET_DIR`.
  - In the worktree you may run tests, but you must leave `git status` clean apart from your handback edit.
  - Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST or ❌ REJECTED. A punch list sizes each item S, M or L, names the file and line, and says what would fix it. Write the evidence for each check into this file's `## Handback`.

## Out of Scope

- Making fixes (the orchestrator routes them).
- The list-mode selectors, `exif_block_sweep_live.rs`, the order sweep's `parse_json` / `blob_len`, and SPEC-053's readers.
- `src/`, fuzz, DECs.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `verdict`;
   - `basis: agent-result`;
   - `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section.
3. Set `handoff.status` and `handback.status` → `completed`.
4. Commit on the branch, ending the message with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence for each check.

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
