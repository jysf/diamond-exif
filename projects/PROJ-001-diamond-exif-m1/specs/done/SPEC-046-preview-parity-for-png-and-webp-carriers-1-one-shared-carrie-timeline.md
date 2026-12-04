# SPEC-046 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-046-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-03 (claude-opus-5-5): STAGE-016 from the external review (baseline 46659be), finding #1; triage at 2536e9d
- [x] design — 2026-12-03 (claude-opus-5-5): measured at 9fc78fc over 131 PNG/WebP seeds × 22 policies: 1,635 of 6,379 region findings disagree, in three classes (Carrier, RawProfile, an emptied PNG trailer); a scratch prototype with the carrier rule in the preview leaves only the 18 trailer cases. Design: the carrier rule moves to policy (one definition), the preview applies it and a trailer rule from an audit-recorded framing, a permanent parity test; DEC-020 amendment 2026-12-03 (proposed); AC1 to AC6; HANDOFF-117
- [x] build — 2026-12-03 (claude-sonnet-5-5): HANDOFF-117, PR #87 (red c054c40, green 8d5c9f2); parity 1,635 → 0 of 6,379 over 131 inputs × 22 policies; strip digests unchanged; fuzz audit model updated
- [x] verify — 2026-12-04 (claude-opus-5-5): HANDOFF-118 punch list at c2d36ef (1 M: the preview's trailer rule re-typed the planner's unlocated-chunk arms, unguarded; 5 L), 0 disagreements over 254,686 constructed findings; HANDOFF-119 build (claude-sonnet-5-5, red a6af583, green 788be06: policy::png_chunk_rule shared by planner, audit and preview); HANDOFF-120 approved at a9840cd, 8 plants all red, 28/28 CI
- [x] ship — reflection, verify_rounds [punch-list, approved], complexity_actual S, archived (2026-12-04, claude-opus-5-5)
