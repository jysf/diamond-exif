---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-014                     # stable, zero-padded, continuous across the repo
  status: proposed                  # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: diamond-exif

created_at: 2026-12-02
shipped_at: null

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
  sessions: []                      # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-014: Exif block hardening: stronger self-check and oracle judging for the relocatable block

## What This Stage Is

Follow-ups to STAGE-007's relocatable Exif block, found by its specs' verifies and moved here at its close so the exif-core pre-release could go ahead. Each one makes an existing check see something it cannot see today; none is a known defect in the builder's output.

## Why Now

Proposed, not scheduled. STAGE-007 shipped on 2026-12-02 with all four of its framed specs; these four items were left in its backlog. jysf chose at the STAGE-007 close to move them here rather than hold the pre-release. Order and timing against the pre-release and M1e are open.

## Success Criteria

- The block self-check compares each value at the position the plan gave it, and the bit-flip sweep that found 4 passing flips of 28,304 finds none.
- The block judge sees a changed byte inside a value ExifTool prints as `(Binary data N bytes)`, shown red, within the record size budget.
- No live test decodes ExifTool's output with `from_utf8_lossy`.

## Scope

### In scope
- The four backlog items below, each its own spec.

### Explicitly out of scope
- New block features, new containers, MakerNote relocation.

## Spec Backlog

Moved from STAGE-007 at its close (2026-12-02), text unchanged.

- [ ] (not yet written) — [S] Block self-check at planned positions: SPEC-025's readback compares each value where its offset points, not where the plan placed it, so 4 of 28,304 single-bit flips pass (an offset redirected to another entry with an identical value); found at SPEC-041 verify round 2, pre-existing
- [ ] (not yet written) — [S] Judge undecoded blobs by content: ExifTool's `-n` list mode prints an undecoded UNDEFINED or BYTE value only as `(Binary data N bytes)`, so the block judge cannot see a changed byte of the same length (16 lines in the SPEC-026 records: 4 on the `precedence` pin, 12 in `oecf-sfr-dsd`); `-b` sees it but replaces the `-H` listing. Found at SPEC-026 verify round 1
- [ ] (not yet written) — [XS] Lossless decode in the older sweep tests: `exif_block_sweep_live.rs` (SPEC-025) and `exif_block_order_sweep_live.rs` (SPEC-041) still read ExifTool's output with `from_utf8_lossy`, the fault SPEC-026 verify round 1 found in the block judge; move them onto `tests/support/exif_block_judge.rs`'s `decode_lossless`. Noted at SPEC-026 ship
- [ ] (not yet written) — [XS] Live check of a policy-emptied Exif IFD: no live shape has an Exif IFD the policy empties, so only the unit tests, AC1 and the fuzz presence check see that case, not ExifTool; add one to `tests/exif_block_policy_live.rs`, plus a 2-byte `exif_block` fuzz seed (base word, no policy byte). Noted at SPEC-027 verify

**Count:** 0 shipped / 0 active / 4 pending

## Design Notes

Cross-cutting design decisions that span multiple specs within this
stage but aren't weighty enough for their own DEC file. Keep short.

Link to `DEC-*` entries for the weighty decisions. This section is
for glue: shared patterns, naming conventions, small tradeoffs.

## Dependencies

### Depends on
- STAGE-007 (shipped 2026-12-02) — the block builder, its self-check, the shared judge and its records

### Enables
- A stronger guarantee behind the block monorail-000 places through irradiance

## Stage-Level Reflection

*Filled in when status moves to shipped. Run Prompt 1c (Stage Ship) in
FIRST_SESSION_PROMPTS.md to draft this.*

- **Did we deliver the outcome in "What This Stage Is"?** <yes/no + notes>
- **How many specs did it actually take?** <number vs. plan>
- **How many outlines survived unchanged?** <n of m — only if this stage was
  framed with `just frame-stage`. Counts outlines whose scope held from frame to
  ship. A low number means framing ran ahead of what was knowable; a high one
  means it's paying for itself.>
- **What changed between starting and shipping?** <one sentence>
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - <one-line updates>
- **Signals dispositioned at this close?** (Prompt 1d step 7) Every
  `type: lesson` signal in `/guidance/signals.yaml` owned by this stage close
  was walked — codified (at its bar), left `watch`, or dropped. No silent carry.
  - <note what codified / what's still watch + its N>
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - <one-line items — record below-bar ones as `watch` signals; don't codify yet>
