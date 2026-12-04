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
  id: HANDOFF-119
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-04
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-046

project:
  id: PROJ-001
  stage: STAGE-016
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

# HANDOFF-119: SPEC-046 punch-list build, HANDOFF-118 items 1, 3 and 5

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-046 back to `claude-sonnet-5-5` (implementer) for a punch-list build round on `feat/spec-046-preview-carrier-parity` (PR #87). The verify (HANDOFF-118) found no wrong behaviour but returned 1 M and 5 L items; jysf chose a builder round, then a re-verify. This round fixes:
- item 1: one source for the PNG per-chunk rule, plus coverage;
- item 3: the fuzz model's always-true `PartialEq`;
- item 5: the preview docs, which this fix makes right.

Items 2 and 6 need no action. Item 4 (DEC-020's stale path) is already fixed by the orchestrator on the branch.

## Context the Receiving Agent Needs

### Read first

1. `AGENTS.md` §15 ("During build").
2. `guidance/toolchain-brief.md`.
3. SPEC-046 (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-046-*.md`), and `decisions/DEC-020-*.md`, its 2026-12-03 amendment.
4. `HANDOFF-118-*.md`, `## Handback`: punch items 1, 3 and 5 and the verifier's planted faults.
5. The code:
   - `src/write/png.rs`: `classify` (about line 222) and its two callers (about lines 119 and 135);
   - `src/audit/preview.rs`: `trailer_chunk_removed`, `trailer_emptied`, `container_rule`, and the module docs;
   - `src/audit/mod.rs`: `TrailerChunk`, `PngTrailer`, `png_trailer_facts` (about line 698) and its caller (about line 674);
   - `src/policy.rs`: `removes_carriers`, `removes_exif_whole`;
   - `tests/preview_strip_parity.rs`;
   - `fuzz/shared/audit_invariants.rs`: `TrailerF` and its `PartialEq`, `rederive`, `h_want`, `h_trailer_emptied`.

### Item 1. One source for the PNG per-chunk rule

**The problem.** `trailer_chunk_removed` re-types part of the planner's `classify`:
- the `None` arm: an unlocated `tEXt`/`zTXt`/`iTXt` goes by `FreeText`, `iCCP` by `Icc`, a `Time`-class chunk by `Timestamps`, anything else is kept;
- which located kinds are carriers.

The verifier changed the text arm, then the `iCCP` arm, of the preview's copy, and the parity test stayed green: no input has such a chunk after `IEND`.

**The fix.** Split `classify` into a policy-free classification and a two-line policy step, and have the preview use the same classification.
- Add one `pub(crate)` function, for example `png_chunk_rule(ty: [u8; 4], region: Option<&PngRegion<'_>>) -> Option<ChunkRule>`. It returns what the chunk is, never whether a policy removes it. For example:
  - `ChunkRule { by: RuleBy, kind: RemovalKind }`;
  - `RuleBy::Category(Category)` or `RuleBy::Carrier`.
  Every arm of today's `classify` moves into it unchanged, including the `None` arm and its comments. Put it where both `write` and `audit` can reach it (`src/png/mod.rs` or `src/policy.rs`; your call, say why).
- Add one `pub(crate)` policy step next to `removes_carriers`, for example `RuleBy::removed_by(self, spec) -> bool`: `Carrier` gives `removes_carriers(spec)`, and `Category(c)` gives `spec.contains(c)`.
- `classify` becomes those two calls, or its callers use them directly, and returns what it returns today. The planner's output must not change by a byte: `strip_output_and_records_match_the_golden_digests` must pass with `tests/golden/` untouched. **Never re-bless the golden digests.**
- The audit records the classification. `png_trailer_facts` has, or can be given, the PNG reader's regions (`meta.regions()` at the caller). It looks up each framed chunk's `PngRegion` by offset, as the planner does, and stores `png_chunk_rule(ty, region)` in `TrailerChunk`, replacing or alongside `located`. Keep `TrailerChunk`, `PngTrailer` and every new item `pub(crate)` or private: no new public API.
- `trailer_chunk_removed` keeps its `eXIf` arm (`removes_exif_whole`, which the planner's `mode` also calls first). Otherwise it becomes: no rule → kept; a rule → `rule.by.removed_by(spec)`.
- **After the fix, `src/audit/preview.rs` contains no chunk-type literal other than `b"eXIf"`, no `chunk_class` call, and no match on `RegionKind::Carrier | RegionKind::RawProfile` for the trailer.** `container_rule`'s own match on a finding's `RegionKind` for the walk's carriers stays: it decides findings, not trailer chunks. Show the `grep` in the handback.

If the planner's `classify` cannot be expressed this way without changing its output, stop and say why in the handback instead of forcing it.

**Coverage.** Add, in `tests/preview_strip_parity.rs`, constructed PNG inputs compared by the same counting as the seed corpora, under the same 22 policies. Do **not** add files to `fuzz/seeds/rewrite_png`: the golden digests cover that corpus and must not change. At least:
- a trailer of a `tXMP`, then an unlocated `tEXt` (no NUL), then an unlocated `iCCP` (no NUL or method byte), all framed with correct CRCs;
- a trailer of an unlocated `zTXt` alone;
- a trailer of an unlocated `iTXt` alone;
- a trailer of a `tIME` alone.

HANDOFF-118's cases A1b, A1c, A2 and A7 describe them. The test must report the constructed inputs in its summary line or a second line, and assert that they produced findings.

**The guard must show red.** In a scratch copy with its own `CARGO_TARGET_DIR`, plant each of these faults and record that the parity test fails, with the counts:
- (a) in `png_chunk_rule`, the unlocated-text arm returns `None`;
- (b) in `png_chunk_rule`, the unlocated `iCCP` arm returns `None`;
- (c) in the preview, `trailer_chunk_removed` ignores the rule and returns `false` for every non-`eXIf` chunk;
- (d) in the preview, `trailer_emptied` ignores `fully_framed`.

Faults (a) and (b) change the planner too, so the test fails because the preview and strip now disagree on the full input, or because the constructed inputs' findings change. Say which. If either passes, the coverage is not enough: add the input that catches it. A fault outside this list is a note unless it shows wrong output, a wrong record or a panic.

### Item 3. The fuzz model's always-true `PartialEq`

`TrailerF`'s `PartialEq` returns `true`, so `Facts` equality does not compare the trailer.
- Take the trailer out of `Facts` and pass it to `h_want` beside the facts, or wrap `rederive`'s result.
- Delete the always-true impl.
- Keep the harness's own framing and its own unlocated-chunk rule: the fuzz model is meant to be independent of `src/`, so it must not call `png_chunk_rule`.
- Run `just fuzz-smoke` (60 s) after the change.

### Item 5. The preview docs

Make the `preview.rs` module docs and `trailer_chunk_removed`'s doc say what the code now does: the trailer chunk's rule is the planner's own classification. Do not re-list the chunk types in the docs.

### Constraints

- `test-before-implementation`: a red commit, then a green commit.
  - The red commit adds the constructed parity inputs. At red they should pass, because the copied rule is right today. Show red with fault (a) planted in the preview's copy of the text arm in the red commit's tree (scratch copy, not committed). That proves the new inputs reach the arm the verifier found unguarded.
  - The green commit does the refactor.
- Library behaviour is unchanged: the strip output and records (golden digests), the preview's dispositions on every input, and the public API.
- `#![forbid(unsafe_code)]`; no new dependencies; `fuzz/Cargo.lock` unchanged.
- Add a CHANGELOG line only if the existing SPEC-046 entry becomes inaccurate (it should not).

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Run clippy on latest stable as well, with `rustup run stable cargo clippy --all-targets -- -D warnings`. Report its version: 1.100.1, not 1.98.0.
- macOS has no `timeout`: `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read it, never pass `-m`.
- Scratch copies under `/private/tmp/claude-501/spec046-build2/`, each with its own `CARGO_TARGET_DIR`.

### Housekeeping

- Commit on `feat/spec-046-preview-carrier-parity` and push; PR #87 picks it up. Commit messages end with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>". Never merge the PR.
- Leave `fuzz/Cargo.lock` unmodified by your runs, and `git status` clean at the end. Never commit `decisions/INDEX.md`. Never bare `git stash`. Never kill processes you did not start.
- Run anything over about 2 minutes in the background and wait for it before you report. Leave no background processes.

## Expected Deliverables

Write all of this into this file's `## Handback`, not only in your final message:
- the red and green SHAs;
- where `png_chunk_rule` and the policy step live, and why;
- the `src/` diff summary, and the `grep` of `preview.rs` showing no copied chunk-type rule;
- the parity test's summary lines at red and at green;
- faults (a) to (d): red or not, with counts and the reason;
- golden digests untouched: `git diff origin/main --stat -- tests/golden` is empty, and the digest test passes;
- gate results:
  - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just deny`, `just deny-fuzz`;
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 just test` (no skips), with the test count;
  - `just doc`, `just validate`, `just cost-audit`, `cargo fmt --check`;
  - clippy on latest stable, with its version;
  - the 60 s `just fuzz-smoke`;
- any deviation.

## Out of Scope

- Any behaviour change, or any change to the golden digests or the seed corpora.
- Items 2, 4 and 6 of HANDOFF-118.
- SPEC-047 and STAGE-016's other work.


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
