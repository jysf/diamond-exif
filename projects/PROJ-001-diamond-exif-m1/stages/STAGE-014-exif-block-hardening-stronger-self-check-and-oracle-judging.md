---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-014                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: diamond-exif

created_at: 2026-12-02
shipped_at: 2026-12-07

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "The relocatable Exif block (STAGE-007) gets checks that see more: a self-check that compares each value where the plan placed it, and an ExifTool judge that sees undecoded blobs by content."
  delivers:
    - "A block self-check that a redirected offset cannot pass"
    - "ExifTool parity that compares undecoded UNDEFINED and BYTE values by content, not only by length"
    - "The older sweep tests and the policy live test brought up to the SPEC-026 judge's standard"
  explicitly_does_not:
    - "change the block's format, its API or DEC-014/DEC-015's contract"
    - "hold the exif-core pre-release (it follows STAGE-007, not this stage)"

# Orchestration cost — the spend that has no spec to attach to (roadmap:
# orchestration + framing cost attribution). Framing a stage, deciding the spec
# breakdown, and cross-spec steering all happen BEFORE/BETWEEN specs, so today
# they are invisible and recorded cost is systematically under-counted.
#
# THE ORCHESTRATOR FILLS THIS — not the human. At stage close, read your own
# session total (`/cost` in Claude Code; the `usage` object via API) and append
# one entry. Stage grain ONLY: do not try to split orchestration across specs —
# that is a division you cannot observe, so any per-spec number is invented.
# Warn-only, never a gate. A null here is honest; a guess is not. (DEC-013 §5)
orchestration_cost:
  sessions:
    - tokens_total: 1009432
      estimated_usd: null
      recorded_at: 2026-12-07
      notes: "Measured by the orchestrator from transcript 6543613a (Opus 5.5), every main-loop message from 'Start STAGE-014' (2026-12-07T09:17Z) to 2026-12-08T07:20Z UTC (the stage-close cost check): 298 de-duplicated messages, each counted once with its largest output, sidechains excluded; input 638 + output 241,123 + cache_creation 767,671, cache reads (55,182,549) excluded, as at STAGE-015 to STAGE-017. Covers the frame, five designs with their probes and prototypes (SPEC-053's included a full re-record), ten handoffs and their reconciliation, five ships, a context compaction, and this close up to the measurement, so it is a floor: the close's last edits are not in it. The build, fix and verify subagents are in the specs' cost sessions. USD left null: no Opus rate is recorded in the repo."
                                    # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-014: Exif block hardening: stronger self-check and oracle judging for the relocatable block

## What This Stage Is

Follow-ups to STAGE-007's relocatable Exif block, found by its specs' verifies and moved here at its close so the exif-core pre-release could go ahead. Each one makes an existing check see something it cannot see today; none is a known defect in the builder's output.

## Why Now

Started 2026-12-07 by jysf, after STAGE-017 published STAGE-016's fixes as 0.2.0-alpha.2. STAGE-007 shipped on 2026-12-02 with all four of its framed specs; these four items were left in its backlog. jysf chose at the STAGE-007 close to move them here rather than hold the pre-release. Order and timing against the pre-release and M1e are open.

## Success Criteria

- The block self-check compares each value at the position the plan gave it, and the bit-flip sweep that found 4 passing flips of 28,304 finds none.
- The block judge sees a changed byte inside a value ExifTool prints as `(Binary data N bytes)`, shown red, within the record size budget.
- No test that compares or records ExifTool's output decodes it with `from_utf8_lossy` (SPEC-051 for the block sweeps, SPEC-053 for the rest).

## Scope

### In scope
- The four backlog items below, each its own spec.
- SPEC-053, added at frame (2026-12-07, jysf): lossless decoding in every other oracle reader, which the same rule covers.

### Explicitly out of scope
- New block features, new containers, MakerNote relocation.

## Spec Backlog

Moved from STAGE-007 at its close (2026-12-02), text unchanged.

- [x] SPEC-049 (shipped on 2026-12-07) — [S] Block self-check at planned positions: SPEC-025's readback compares each value where its offset points, not where the plan placed it, so 4 of 28,304 single-bit flips pass (an offset redirected to another entry with an identical value); found at SPEC-041 verify round 2, pre-existing
- [x] SPEC-050 (shipped on 2026-12-07) — [S] Judge undecoded blobs by content: ExifTool's `-n` list mode prints an undecoded UNDEFINED or BYTE value only as `(Binary data N bytes)`, so the block judge cannot see a changed byte of the same length (16 lines in the SPEC-026 records: 4 on the `precedence` pin, 12 in `oecf-sfr-dsd`); `-b` sees it but replaces the `-H` listing. Found at SPEC-026 verify round 1
- [x] SPEC-051 (shipped on 2026-12-07) — [XS] Lossless decode in the older sweep tests: `exif_block_sweep_live.rs` (SPEC-025) and `exif_block_order_sweep_live.rs` (SPEC-041) still read ExifTool's output with `from_utf8_lossy`, the fault SPEC-026 verify round 1 found in the block judge; move them onto `tests/support/exif_block_judge.rs`'s `decode_lossless`. Noted at SPEC-026 ship
- [x] SPEC-052 (shipped on 2026-12-07) — [XS] Live check of a policy-emptied Exif IFD: no live shape has an Exif IFD the policy empties, so only the unit tests, AC1 and the fuzz presence check see that case, not ExifTool; add one to `tests/exif_block_policy_live.rs`, plus a 2-byte `exif_block` fuzz seed (base word, no policy byte). Noted at SPEC-027 verify

- [x] SPEC-053 (shipped on 2026-12-07) — [M] Lossless decode in every oracle reader: the PNG, WebP, JPEG and TIFF oracles, the strip, I3, inventory and audit records and `tests/support/tools.rs` still use `from_utf8_lossy`; `exiftool-strip/com-over-embedded.txt` already holds U+FFFD; re-record what changes. Added at frame, 2026-12-07 (jysf chose a separate spec over widening SPEC-051)

**Count:** 5 shipped / 0 active / 0 pending

## Design Notes

**Order (frame, 2026-12-07):** SPEC-051 → SPEC-052 → SPEC-049 → SPEC-050 → SPEC-053, one at a time.
- SPEC-051 first: XS and test-only, and SPEC-050 and SPEC-053 build on the lossless decoding it puts in the sweeps.
- SPEC-052 next: XS, independent (one live shape and one fuzz seed).
- SPEC-049 is the stage's only `src/` change (the block self-check).
- SPEC-050 changes the judge and the record format, so it follows the specs that read the judge.
- SPEC-053 is the widest (about 20 readers and a re-record), so it goes last, on settled helpers.

**Frame finding:** `grep -rn from_utf8_lossy tests/` lists about 20 oracle readers outside the Exif block sweeps, and `tests/oracle-fixtures/exiftool-strip/com-over-embedded.txt` holds U+FFFD on five lines (`File:Comment`), the only committed record that does. jysf chose SPEC-053 over widening SPEC-051.

## Dependencies

### Depends on
- STAGE-007 (shipped 2026-12-02) — the block builder, its self-check, the shared judge and its records

### Enables
- A stronger guarantee behind the block monorail-000 places through irradiance

## Stage-Level Reflection

- **Did we deliver the outcome in "What This Stage Is"?** Yes. Each check that STAGE-007's verifies found blind now sees the case, and each success criterion is met:
  - The block self-check compares each value where the plan placed it (SPEC-049). The bit-flip sweep, widened to 50,944 single-bit flips, finds none that pass; the 16 that used to pass fail as `BlockCheck::Length`. This was the stage's only `src/` change.
  - The block judge reads undecoded UNDEFINED and BYTE values by content (SPEC-050): a second ExifTool run with `-j -b` fills in each `(Binary data N bytes)` line as hex, and a one-byte change in 0xA40B or 0x8828 is red, live and in replay. 16 record lines changed, within the budget.
  - No test that compares or records ExifTool's output decodes it lossily (SPEC-051 for the block sweeps, SPEC-053 for the rest). One `decode_lossless` lives in `tests/support/tools.rs`, record files are read strictly, and the 72 remaining lossy decodes are each marked, with a guard enforcing the marks. The one lossy record, `com-over-embedded.txt`, was re-recorded on 6 lines, and a changed invalid byte in it is red.
  - SPEC-052 added the missing live case, a policy-emptied Exif IFD: 56 emptied IFDs counted and judged, plus a 2-byte fuzz seed.
- **How many specs did it actually take?** 5 of 5: the four moved from STAGE-007, plus SPEC-053, added at frame. All shipped on 2026-12-07.
  - Four approved at the first verify round. SPEC-050 took a punch-list round (three rules with no test).
  - Spec cost was 1,690,122 tokens against 1,850,000 estimated (0.91×): SPEC-049 228,942, SPEC-050 616,106, SPEC-051 233,212, SPEC-052 277,784, SPEC-053 334,078.
  - Orchestration was 1,009,432 tokens (a floor), so the stage cost 2,699,554 in all.
  - Only SPEC-050 overran (1.54×, its fix round); SPEC-053 came in at S against an M estimate.
- **How many outlines survived unchanged?** Not framed with `just frame-stage`; n/a. The backlog's scope held. SPEC-053 was the one addition, chosen at frame (jysf).
- **What changed between starting and shipping?** `decode_lossless` moved from the block judge into `tests/support/tools.rs`, so every oracle reader shares one decoder rather than the block files alone; SPEC-053 found only one committed record (6 lines) that was ever lossy.
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - Codified (jysf, 2026-12-07): AGENTS.md §12 measure-before-build now says to measure every number the spec states and every population it acts on, including inherited ones and guard thresholds, or mark the number as an estimate in the spec and the handoff. Signal `design-must-measure-every-number-it-states`, N=3 (SPEC-052, SPEC-050, SPEC-053), each caught at build.
- **Signals dispositioned at this close?** All five stage-close lesson signals that were on watch were walked, and two were added:
  - `design-must-measure-every-number-it-states`: new at N=3, codified (above).
  - `a-rule-stated-in-prose-needs-its-own-test`: new, watch at N=1 (SPEC-050's punch list).
  - `text-guards-over-config-invite-open-ended-mutant-rounds` (N=1): two positive data points, no occurrence. SPEC-051's and SPEC-053's guards were closed in writing at design, and both verifies approved in one round. Stays watch.
  - `design-must-tabulate-the-state-it-introduces` (N=1): no new process state this stage. SPEC-052's "inherited population" form became the codified signal above. Stays watch.
  - `equality-guard-plants-must-vary-in-kind` (N=1), `check-then-open-needs-a-safe-open` (N=2) and `hand-typed-mirrors-of-a-decision-table-drift` (N=1): no occurrence; they stay watch.
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - Yes, the three "measure what you state" reflections (SPEC-052 item 2, SPEC-050 item 1, SPEC-053 item 1), as the codified signal above. SPEC-051's note that a build handoff should name the numbers its handback must quote was applied from SPEC-052 on and held, so it needs no signal.
- **Follow-up work.**
  - Optional, S: harden `tests/lossless_decode.rs` against the six residual shapes SPEC-053's verifier listed. None is present today: a call split across lines, `.map(String::from_utf8_lossy)`, a mark inside a string, `pub(crate) fn decode_lossless(`, `from_utf8().unwrap_or_default()`, a misattributed mark.
  - Cosmetic: four over-wide doc-comment lines from SPEC-052.
  - Next for the project: framing M1e/M1f with the 24 h fuzz gate.
