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
  id: HANDOFF-095
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-11-28
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-041

project:
  id: PROJ-001
  stage: STAGE-007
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

# HANDOFF-095: SPEC-041 verify: Exif block byte-order conversion

**FIRST STEP:** `git fetch origin && git checkout -b claude/spec-041-verify origin/feat/spec-041-exif-block-byte-order`.
Its tip is the build (PR #73) plus the architect's commits listed below and the commit that adds this handoff. Work
read-only on the library and the tests. Commit only to this handoff file, on `claude/spec-041-verify`, and push that
branch.

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-041 to an independent `claude-opus-5-5` verifier for the **verify** cycle.
Two runs of `claude-sonnet-5-5` built it from HANDOFF-094: Part A covered AC1 to AC8 and AC10; Part B covered AC9,
AC11 and AC12. You did not write this code, these tests or these decisions. Review them cold.

What happened during the build, so you know where to look hardest:
- Part B's order sweep (AC9(b)) did not reproduce the design's `ByteOrder` table. It stopped and raised question
  `exif-block-order-sweep-payload`. The architect re-ran the design sweep and found the design analysis at fault: it
  compared only six ExifTool groups, and its one multi-byte payload began with NUL. DEC-014's 2026-11-28 table was
  revised (`09c6f1b`, accepted by jysf the same day): 0x83BB, 0xCD44 and 0xCD47 added; 0xA101, GPS 0x001D and 0x87AF
  widened. **The table has now been measured twice, by the architect and by the builder. Measure it a third time,
  your own way, before trusting either.**
- Architect commits on the branch besides docs: `09c6f1b` (the table revision, docs only), `6398eea` (cost only),
  `0c8fbbe` (`as_chunks_mut` for two fixed 2-byte swaps, because latest-stable clippy 1.99's
  `chunks_exact_to_as_chunks` failed CI's clippy and lint red-proof jobs).

**Read first:**
- `AGENTS.md`: §12, and §15 "During verify".
- `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
- The SPEC-041 spec: Context, *Design measurements* (including the "Revised at build" note), the API in Outputs,
  AC1 to AC12, Failing Tests and Notes.
- DEC-014 in full, especially the **amendment of 2026-11-28**, items 1 to 6 and the revision note under item 3: this
  spec's rule book. The 2026-11-27 amendment (omissions, precedence, layout) still applies.
- DEC-015 with its clarification (the scratch image the self-check reads). DEC-023's rule on `-m`.
- `HANDOFF-094-*.md`: the build brief and its handback, with the deviations Part B listed.
- Questions `exif-block-byte-order-sensitive-undefined` and `exif-block-order-sweep-payload`.

**The change:** `git diff origin/main origin/feat/spec-041-exif-block-byte-order` (main is at SPEC-041's design,
PR #72). The library is `src/write/block.rs`. The rest is tests (`src/write/block_tests.rs`, `tests/exif_block.rs`,
`tests/exif_block_live.rs`, `tests/exif_block_order_sweep_live.rs`, `tests/support/exif_block_*.rs`,
`tests/fuzz_layout.rs`), the fuzz target and its invariants, seeds, README and CHANGELOG.

**Toolchain:**
- `export RUSTUP_TOOLCHAIN=1.90.0`; fuzz needs nightly, run as
  `PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz ...` (or `just fuzz-smoke <target>`).
- CI's clippy and lint red-proof run on **latest stable**: check both toolchains.
- macOS has no `timeout`; use `perl -e 'alarm 8; exec @ARGV' --` (a longer alarm for batch runs).
- ExifTool 13.55 is installed. Run it, never read its source. **Never pass `-m`** (DEC-023). **Never give it a
  0x014A probe**: it follows SubIFDs as IFDs and hangs.
- Restore `fuzz/Cargo.lock` after any fuzz or lint-fuzz run. Never commit `decisions/INDEX.md`. Never `git stash`
  bare. Never run a foreground sleep or wait loop; run anything over ~2 minutes in the background. Leave no
  background processes. Keep scratch scripts outside the repo.

## Decisions that apply

- **`DEC-014`** with both amendments and the 2026-11-28 revision: the target order, conversion by declared type, the
  `ByteOrder` table and precedence, the CFAPattern and UNICODE rules, the value-level self-check.
- **`DEC-015`** and its clarification: size query, write at an even base, self-check on the exact bytes.
- **`DEC-013` part 7:** read your own output back. **`DEC-023`:** no `-m`.

## Constraints that apply

`panic-free-library`, `forbid-unsafe-code`, `no-io-in-library`, `no-new-top-level-deps-without-decision`,
`fuzz-target-per-surface`, `test-before-implementation` (red commits `624ec8a`, `d45a30d`, `5df25b5`),
`exiftool-never-linked`.

## What to establish (evidence for each, not opinion)

1. **Conversion is right, by your own derivation.** Write your own small predictor (not
   `tests/support/exif_block_model.rs`). Build at least six sources by hand, covering every declared type, the
   CFAPattern shapes and the UNICODE codes, in both directions. Predict each converted block byte for byte and
   compare with `write(base)` at two bases. Confirm that with the option unset, or set to the source's own order, the
   output is byte for byte SPEC-025's (AC2), including on SPEC-025's grid.
2. **The `ByteOrder` table, measured a third time.**
   - Your own generator from `exiftool -listx`: every Exif id in the Exif and Interop IFDs, every GPS id in GPS, all
     12 types. Compare **all** of ExifTool's output except file-system fields, with an allow-list nowhere.
   - Vary payload **content** as well as type: at least a NUL-led, a NUL-free, a printable and a high-bit payload
     for the multi-byte types. Is the sensitive set payload-stable? Does any payload find a triple outside the
     table, or show a table row that is never sensitive (other than 0x8828, 0xA20C and 0xA40B)?
   - Judge the length-only rule for undecoded `base64:` blobs. Part B noted a printable payload turns some of them
     (ColorMap, ThumbnailData, GeoTiff params) into text that then differs. Is "equal by length" hiding a real
     conversion error, or is it right because ExifTool does not interpret those bytes?
   - Explain the pair count: Part B's sweep finds 1,500 differing pairs, the architect's re-run 1,516, with the same
     722 triples. Find the 16 and say whether either analysis is wrong.
   - AC9(b) says tags left out as `OffsetCarrying` or `MakerNote` are excluded from the sweep; Part B kept them in
     (only 0x014A is dropped). Judge that deviation.
3. **The rules (amendment items 4 and 5).** Probe CFAPattern and UNICODE edges the build did not: counts 0 to 5,
   a code followed by an odd byte count, `UNICODE` in a non-text tag, the rule tags under types outside the rule,
   GPS 0x1B/0x1C as type 2. Confirm ExifTool reads each converted output as it reads the source, or that the
   builder leaves it out.
4. **Precedence and same-order silence.** `UnknownType`, then `MakerNote`, then `OffsetCarrying`, then
   `ByteOrder`; no `ByteOrder` omission ever in the source's own order. Build sources that test each boundary.
5. **The self-check cannot pass vacuously in cross order.** Confirm `decode_value` shares no code with `convert`.
   In a scratch copy, break the converter (no swap for one type, swap RATIONAL as 8 bytes, skip the CFAPattern
   header, swap the UNICODE code bytes) and confirm `check_block` returns `VerifyFailed` for each, not just the
   tests. Flip bytes in a cross-order scratch image as HANDOFF-093 did.
6. **Tests are independent and not vacuous.**
   - Confirm the model, the shapes, the sweep tables and `fuzz/shared/exif_block_invariants.rs` import nothing from
     `src/write/block.rs`, and that `byte_order_mirrors_agree` really compares all four copies of the table.
   - Mutate the library in a scratch copy (drop a table row, widen one, convert DOUBLE per 4, forget the second
     IFD, report the wrong `byte_order()`) and confirm the suite goes red for each.
   - Red commits: Part A's and the fuzz red fail by compile error, not assertion. Judge whether that meets
     `test-before-implementation`.
7. **Live tests (AC9(a)) are honest.** Check that no SPEC-025 pin hides a conversion difference, and that the judge
   (`-a -G1 -s -n -H`) can see what the conversion changes. Part B notes it cannot see a missing 0x9201 row, because
   count-1 fixtures read the same in both orders. Is anything else invisible to it, and does the sweep cover it?
8. **Panic-freedom, allocation and fuzz.** Read `src/write/block.rs` for unchecked arithmetic, indexing and any
   allocation before the budget check (Part A converts after the budget check). Run 60 s smokes of `exif_block`,
   `tiff_ifd` and `rewrite_tiff`. Confirm the seed-count pins (exif_block 1,197) and the CI matrix.
9. **Docs.** The README cross-order example **must compile**: build it in a scratch crate against this branch
   (Part B did not; AC12 asks for it). The CHANGELOG entry and the doc comments against the evidence. DEC-014 against
   the code. Run `just decisions-audit --changed`.
10. **Gates on 1.90.0, and clippy on latest stable too:**
    - `just lint`, `just lint-no-allow`, `just lint-fuzz`, `just forbid-unsafe`;
    - `just deny`, `just deny-fuzz`;
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`, with no skips;
    - `just mutation-oracle`;
    - `just validate`, `just cost-audit`;
    - `cargo fmt --check` for both crates.
    Also read PR #73's CI (`gh pr checks 73`) once it has finished, and report any failure.

Output exactly ONE verdict:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Write it into the `## Handback` section and into `handback.verdict` (approved | punch-list | rejected). Set
`handback.agent`, `basis: agent-result`, `branch`, `pr: 73`, `completed_at`. Leave `tokens_total` null with a note;
the orchestrator records the harness figure.

## Budget

About 150 tool calls or 350k context. If you get near either, report what you established and what you did not,
then stop. Do not wait on background work at the end.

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
