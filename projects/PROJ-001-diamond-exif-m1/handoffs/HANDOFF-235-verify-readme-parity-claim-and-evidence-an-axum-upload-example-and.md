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
  id: HANDOFF-235
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-25
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/readme-examples
  pr: "jysf/diamond-exif#131"
  completed_at: 2026-12-25         # YYYY-MM-DD
  notes: "The verifier has no meter of its own; the orchestrator records tokens and duration from the agent result. CI run 51839325604 on e7163cd8 was still running at hand-back (28 of 33 jobs green, none failed)."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-235: README parity claim and evidence, an axum upload example, and the README's CLI help checked (SPEC-083) (re-verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-083 to `claude-opus-5-5`
(verifier) to **re-verify** the fix for HANDOFF-234's punch list. You did not
build or fix this. Return exactly one verdict: ✅ APPROVED (at a commit SHA),
⚠ PUNCH LIST, or ❌ REJECTED.

- **Branch:** `spec/readme-examples`, draft PR jysf/diamond-exif#131.
  - The fix is `e7163cd8`.
  - Before it, `fe90a46f` was the last code commit, verified in HANDOFF-234
    with a punch list.
- **Read first:**
  1. HANDOFF-234's `## Handback`, the punch list, in
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-234-*.md`;
  2. `git show e7163cd8`;
  3. the spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-083-readme-parity-claim-and-evidence-an-axum-upload-example-and.md`,
     rule 3 (the README).

## The punch list and the fix

1. **The README's "174" had no assertion.**
   - The fix adds an assertion to
     `ours_and_exiftools_writer_agree_except_the_pinned_differences` in
     `tests/strip_png_webp_oracle.rs`. It counts the fixtures of
     `oracle_png::fixtures()` and `oracle_webp::fixtures()` that are not
     SPEC-066 next-word shapes, and asserts that this equals
     `i3_shapes::ORACLE_COUNT`, labelled `core oracle fixtures`.
   - **The verifier's suggested fix was circular.** It counted through
     `is_core`, whose prefix length, `ORACLE_LISTS_COUNT`, is derived from
     `ORACLE_COUNT`. With the constant set to 175, that version still
     passed.
   - The orchestrator showed the new one red: with `ORACLE_COUNT = 175` it
     fails `core oracle fixtures` (left 174, right 175).
2. **The claim's second sentence overreached.** The README now says which
   comparison covers which format: category presence only for PNG, WebP and
   HEIC; for TIFF, the audit's tag names; for JPEG, its `c2pa` naming.

## What to check

1. **The assertion can fail, and only for the right reason.**
   - In a scratch copy, set `ORACLE_COUNT` to 173 and to 175, and confirm
     that `core oracle fixtures` fails each time.
   - Confirm the counted set is the design's 174: it must not double-count,
     and the suffix filter must drop exactly the 8 next-word fixtures.
   - Confirm the test still passes on the branch with
     `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
2. **The README sentence.** Every format/comparison pair in it must be
   backed by the test its table row cites, and the sentence must claim
   nothing the tests do not check. Also confirm that no other sentence of
   `## Parity with ExifTool` changed.
3. **Nothing else changed.** `git diff fe90a46f..e7163cd8` touches only
   `README.md` and `tests/strip_png_webp_oracle.rs`, apart from process
   files.
4. **Gates:**
   - `cargo test --test readme_claims` passes 12;
   - `just lint`;
   - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check`;
   - `cargo +stable clippy --all-targets --all-features -- -D warnings`;
   - `just validate`.
5. **CI and the full suite.**
   - Read the PR's CI run on `e7163cd8` or later, once, with
     `gh run list --branch spec/readme-examples` and `gh run view`. Do not
     poll. If it is still running, say so and judge from the rest.
   - The orchestrator is running the full suite on `e7163cd8` and will add
     the result.

## Housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: never read its source, never pass `-m`, and put a time
  limit on every call.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`
  with absolute paths. Put scratch copies in
  `/private/tmp/claude-501/spec083-reverify/`, and restore nothing in the
  worktree by hand: mutate only copies.
- **Change no code.** Commit only this handoff's handback, then push.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`.
- Never kill a process you did not start, and leave none running.
- Never merge or mark the PR ready.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `verdict`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#131"` and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section with the verdict, the commit, the
   evidence for each check, and the reflection.
3. Commit and push. Do not advance the spec's cycle.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/readme-examples`, jysf/diamond-exif#131 (draft; not marked ready, not merged)
- **Completed at:** 2026-12-25
- **All acceptance criteria met?** yes. Both HANDOFF-234 punch items are fixed.
- **For `verify`:** ✅ APPROVED at `e7163cd8` (the last code commit). The branch head is `733d7296`, and `git diff e7163cd8 733d7296` touches only the SPEC-083 spec and this handoff.

#### Evidence, check by check

All mutations were made in the scratch copy `/private/tmp/claude-501/spec083-reverify/src-copy` (an rsync of the worktree; `diff -r` against the worktree was empty before the runs), with its own `CARGO_TARGET_DIR`. The worktree was not edited except for this handback.

1. **The assertion can fail, and only for the right reason.**
   - `ORACLE_COUNT = 173`: `ours_and_exiftools_writer_agree_except_the_pinned_differences` panics at `tests/strip_png_webp_oracle.rs:683`, `core oracle fixtures`, left 174, right 173.
   - `ORACLE_COUNT = 175`: the same line and message, left 174, right 175.
   - The counted set, from a probe test in the scratch copy:
     - the two lists hold 182 names, all distinct, so nothing is double-counted;
     - the suffix filter drops exactly 8, the `png-` and `webp-` forms of the four `NEXT_WORD_SHAPES`;
     - 174 remain, the design's count. `is_core` also gives 174, and `fixtures()[..ORACLE_LISTS_COUNT]` is the two lists in the same order.
   - The count reads `oracle_png::fixtures()` and `oracle_webp::fixtures()` directly and does not go through `ORACLE_LISTS_COUNT`, so it is not circular.
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1` (ExifTool 13.55 installed): the test passes, and both the committed and the live `differential:` lines print. The whole `strip_png_webp_oracle` file passes 56, with 1 ignored and 0 failed.
2. **The README sentence.** `git diff --word-diff fe90a46f e7163cd8 -- README.md` changes only sentence 2 of the claim and adds "The table names the test for each." Sentence 1, the pin sentence and the "never linked" sentence are byte-identical, and nothing else in `## Parity with ExifTool` changed. Each pair is backed by its table row:
   - **reads:** JPEG `jpeg_oracle`; TIFF `metadata_oracle`; PNG and WebP `png_oracle` and `webp_oracle`; HEIC the three `heic_*` oracles;
   - **tag inventory:** JPEG, TIFF, PNG and WebP, all in `inventory_oracle`. HEIC is not claimed, which is right: line 1243 keeps `heic-` out of the JPEG/TIFF set;
   - **audit category presence:** PNG and WebP `audit_png_webp_oracle`; HEIC `audit_heic_oracle`;
   - **TIFF audit tag names:** `audit_oracle`, whose header says it builds one-entry TIFFs per DEC-008 id;
   - **JPEG `c2pa` naming:** `c2pa_oracle`. Its header covers JPEG, PNG, WebP and HEIC, so the sentence claims less than the test checks, not more;
   - **strip output:** JPEG `strip_oracle`; TIFF and DNG `strip_tiff_oracle`; PNG and WebP `strip_png_webp_oracle` and the live files.

   The sentence no longer implies that category findings are compared for JPEG, TIFF or DNG.
3. **Nothing else changed.** `git diff --name-only fe90a46f HEAD` lists `README.md`, `tests/strip_png_webp_oracle.rs`, and process files only (HANDOFF-233/234/235, the SPEC-083 spec and its timeline).
4. **Gates:**
   - `cargo test --test readme_claims` passes 12;
   - `just lint` exits 0;
   - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` exits 0;
   - `cargo +stable clippy --all-targets --all-features -- -D warnings` exits 0;
   - `just validate` passes on 84 artifacts (374 parse).

   The cargo gates ran in the scratch copy, so they did not contend with the orchestrator's target dir.
5. **CI and the full suite.**
   - CI run 51839325604, on `e7163cd8`, was read once and is still in progress. 28 of 33 jobs had passed and none had failed, including fmt, clippy, cargo-deny, doc, the API snapshot, all fuzz smokes and the example smoke. Still running: test (Linux), test (macOS), Windows clippy and test, MSRV, and the oracle-records reproducibility job.
   - Run 51839386760, on `733d7296`, was also in progress. The Process runs on both commits are green.
   - I did not run the full suite; the orchestrator is running it.

### Cost self-report

- **Tokens (total):** null. The verifier has no meter of its own; the orchestrator records it from the agent result.
- **Estimated USD:** null
- **Duration (minutes):** null. The orchestrator records it.
- **Source of the number:** harness report (the orchestrator's agent result)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:** none new. HANDOFF-234's two follow-ups still stand: the stale "249 inputs, 180 distinct" in `tests/inventory_oracle.rs`, and the empty-`rust`-block corner case of `[example]`.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The checks were concrete, and the handoff already noted that the earlier fix was circular, which pointed at what to probe.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The handoff could say which commands may run in a scratch copy, since the full suite was running in the worktree at the same time. I ran every cargo gate in the copy with its own target dir.

3. **If you did this task again, what would you do differently?**
   — I would also mutate the fixture lists themselves, by adding one fixture, not only the constant. The probe's 182/8/174 breakdown covers the same ground, so I did not.
