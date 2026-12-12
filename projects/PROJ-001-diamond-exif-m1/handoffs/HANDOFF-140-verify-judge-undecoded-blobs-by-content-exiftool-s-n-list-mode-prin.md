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
  id: HANDOFF-140
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 115868             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 16
  branch: chore/spec-050-judge-binary-blobs-by-content
  pr: https://github.com/jysf/diamond-exif/pull/97
  completed_at: 2026-12-07         # YYYY-MM-DD
  notes: "tokens_total left null by the verifier: the orchestrator records the harness figure. Verdict APPROVED at 8ec1117: M5, M6, M7 (and M7 split into its three rules) now red; M1, M3, M8 still red; all gates green. tokens_total 115,868 and duration_minutes 16 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 32 tool uses, duration_ms 928,368, 15.5 minutes rounded up; the final notification, which superseded interim ones of 103,670 and 107,776 tokens), replacing the verifier estimate of 30 minutes. estimated_usd null." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-07
---

# HANDOFF-140: Judge undecoded blobs by content (SPEC-050) (verify round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-050 to an independent `claude-opus-5-5` (verifier) for **verify round 2**. You did not build this, and you did not run round 1. Review it cold, and check every claim against git and disk yourself.

- **PR:** #97, branch `chore/spec-050-judge-binary-blobs-by-content`.
- **Round 1** (HANDOFF-138) verified the code at `0197860` as sound. It returned a ⚠ punch list of 3 S test-only items: mutants M5 (match the file by its last path component), M6 (ignore the group in the key match) and M7 (lax base64) passed the whole suite.
- **Fix round 1** (HANDOFF-139) added tests in commit `a95f247`, touching only `tests/exif_block_oracle.rs` (+65 lines). The handback commit `f192259` and the orchestrator's cost commit follow.

You make no code changes: you return one verdict.

## Context the Receiving Agent Needs

### Primary

1. `AGENTS.md` §12 and §15 ("During verify").
2. The spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-050-judge-undecoded-blobs-by-content-exiftool-s-n-list-mode-prin.md`: the `fill_blobs` steps, ACs and Notes.
3. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-138-*.md` `## Handback`: the punch list and the mutant table.
4. `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-139-*.md`: the fix brief and its handback.
5. `tests/support/exif_block_judge.rs` (`fill_blobs` and its helpers), and the `fill_blobs_*` tests in `tests/exif_block_oracle.rs`.

### What to check

1. **Scope of the fix.** `git diff 0197860..HEAD` changes only:
   - `tests/exif_block_oracle.rs` (test additions);
   - `projects/` records.
   It does not change the judge, the records, `src/`, `fuzz/`, `decisions/` or `CHANGELOG.md`.
2. **Each punch item is closed.**
   - Re-form M5, M6 and M7 yourself in a scratch clone of the tip (do not reuse the earlier scratch clones), and confirm that each new or extended test turns red.
   - Check that the test data is what the brief asked for:
     - the Interop key is `InteropIFD:Copy1:` and comes first in the JSON;
     - `/d2` comes first, and the two files hold different bytes;
     - each bad base64 case uses an N that a lax decode would satisfy, so only strictness rejects it.
3. **No regression.** Re-run round 1's caught mutants M1 (pair every line with the last key), M3 (accept any JSON value) and M8 (no named tags), and confirm they are still caught.
4. **Gates at the tip:**
   - `just lint`;
   - `cargo fmt --check`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP` lines);
   - `just validate`;
   - `gh pr checks 97`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Do scratch work under `/private/tmp/claude-501/spec050-verify2/`, in a clean clone with its own `CARGO_TARGET_DIR`. Leave the worktree's `git status` clean apart from your handback edit.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST or ❌ REJECTED. Write the evidence for each check into this file's `## Handback`.

## Out of Scope

- Re-verifying round 1's approved findings beyond item 3 above.
- The cosmetic notes from round 1: the doubled `group:name` in messages, and the bare `e` number token.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `verdict`;
   - `basis: agent-result`;
   - `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section.
3. Set `handoff.status` and `handback.status` → `completed`.
4. Commit on the branch, ending the message with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence.

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-050-judge-binary-blobs-by-content`, PR #97 (not merged, no auto-merge).
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes. All three punch items from HANDOFF-138 are closed, there is no regression, and every gate is green.
- **For `verify`:** ✅ APPROVED at `8ec1117` (code and tests last changed at `a95f247`).

I verified at tip `8ec1117186e14ff06fc89175b6eea22f68931db3`, which is also `origin`'s head for the branch and the PR's `headRefOid`. I used fresh clones of `origin` under `/private/tmp/claude-501/spec050-verify2/`:
- `clone` for the gates, with `CARGO_TARGET_DIR=.../target-clone`;
- `mut` for the mutants, with `.../target-mut`.

I did not reuse any earlier scratch clone. Toolchain: ExifTool 13.55 and `RUSTUP_TOOLCHAIN=1.90.0`. I never passed `-m`.

**1. Scope of the fix.**
- `git diff --name-only 0197860..HEAD` lists `tests/exif_block_oracle.rs` and 5 files under `projects/`: the HANDOFF-138, 139 and 140 files, and the spec and its timeline.
- `git diff --quiet 0197860..HEAD -- src fuzz decisions CHANGELOG.md tests/support tests/oracle-fixtures` passes. So the judge, the records, `src/`, `fuzz/`, `decisions/` and the CHANGELOG are untouched.
- `a95f247` is `tests/exif_block_oracle.rs` only, +65/-0.

**2. Each punch item is closed.** I formed the mutants myself on `mut/tests/support/exif_block_judge.rs` and ran `cargo test --test exif_block_oracle fill_blobs`. The baseline gives 9 passed. Each mutant turns exactly 1 of the 9 tests red:

| mutant | red test | what it printed |
|---|---|---|
| M5: the object is found by its last path component | `fill_blobs_matches_each_file_by_its_full_path` (:908) | `left: ["02)", "02)"]  right: ["01)", "02)"]` |
| M6: `key_matches` ignores the group (`split_once(':')`) | `fill_blobs_pairs_each_group_with_its_own_key` (:871 `expect("fill")`) | `ExifIFD:DeviceSettingDescription: 1 line(s) in the listing but 2 key(s) in the JSON` |
| M7: fully lax base64 (strips `=`, streams sextets, drops leftover bits) | `fill_blobs_refuses_a_bad_pairing` | `base64: ... (Binary data 2 bytes: 0102)` (`AQJ=`, the first new case) |
| M7a: only the unused-bits check removed | same | `... 2 bytes: 0102` (`AQJ=`) |
| M7b: only the length check removed (pads with `=`) | same | `... 2 bytes: 0102`. `AQJ=` is still refused under this mutant, so this is `AQI` |
| M7c: only the inner-padding check removed | same | `... 4 bytes: 01010203` (`AQ==AQID`) |

Splitting M7 into its three rules shows that each new base64 case catches its own rule.

The test data matches the brief:
- **Group test:** the list has `[ExifIFD]` at 2 bytes and `[InteropIFD]` at 3 bytes. In the JSON, `"InteropIFD:Copy1:DeviceSettingDescription": "base64:BAUG"` comes first, then `"ExifIFD:DeviceSettingDescription": "base64:AQI="`. The test asserts `0102` and `040506` on their own lines.
- **Path test:** the sections are `/d1/a.tif` and `/d2/a.tif`. The JSON object for `/d2` comes first and holds `Ag==` (02); `/d1` holds `AQ==` (01). The test asserts `["01)", "02)"]`.
- **base64 test:** each bad case uses the N that a lax decode would give, so only strictness can refuse it:
  - `AQJ=` with N=2;
  - `AQI` with N=2;
  - `AQ==AQID` with N=4.

  The M7a, M7b and M7c outputs above confirm these lax lengths (`0102`, `0102`, `01010203`). Each case asserts `Err` containing `base64`, the file and the tag. A control (`AQI=` fills) and a lone-surrogate `"\ud83d"` → `escape` case were also added.

**3. No regression.** Round 1's caught mutants are still caught:
- **M1** (pair every line with the last key): `fill_blobs_pairs_copies_in_order` is red, printing `length 4 is not the line's 3`.
- **M3** (any JSON value taken as raw text): `fill_blobs_refuses_a_bad_pairing` is red at the `[1,2,3]` case, printing `not a string: not in the error: ... length 7 is not the line's 3`.
- **M8** (no `-Group:Name` selectors):
  - `exif_block_policy_live` gives 10 passed and 5 failed, each with `ExifIFD:DNGPrivateData: no key in the JSON (keys of that name: [])`. The failing tests are `placed_policy_block_reads_as_source_less_omissions_in_exiftool`, `policy_category_check_sees_every_tag_category_in_the_source`, `policy_judge_is_red_on_a_malformed_emptied_exif_ifd`, `policy_judge_is_red_on_an_emptied_exif_ifd_without_the_policy_omissions` and `policy_judge_is_red_without_the_policy_omissions`.
  - `read_block_text_makes_the_second_run_only_for_a_blob` is red.

The `mut` judge was restored with `git checkout` after each mutant, and `git status` is clean.

**4. Gates at tip `8ec1117`** (clean clone):
- `just lint`: exit 0.
- `cargo fmt --check`: exit 0.
- `cargo +stable clippy --all-targets -- -D warnings`: exit 0.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, with 1802 passed, 0 failed, 26 ignored and 0 `SKIP` lines. That is round 1's 1800 plus the 2 new tests.
- `just validate`: exit 0. 54 artifacts are valid and 243 parse.
- `gh pr checks 97` at `8ec1117`: 28 of 28 pass.

### Cost self-report

- **Tokens (total):** null. This agent has no count of its own; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 30 (estimate)
- **Source of the number:** harness report (to be recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none
- **Follow-up work identified:**
  - none. Round 1's optional note still stands and is out of scope here: tighten `blob_bytes`'s `is_number`.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The handoff named each check and the data to look for.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Nothing. Splitting M7 into its three rules, run alongside the long gate run, cost little and showed that each base64 case earns its place.
