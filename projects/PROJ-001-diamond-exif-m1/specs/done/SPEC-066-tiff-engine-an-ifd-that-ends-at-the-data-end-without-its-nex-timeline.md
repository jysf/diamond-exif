# SPEC-066 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-066-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-16 (claude-opus-5-5): from the SPEC-061 verify and SPEC-062 design measurements; jysf chose its own spec after SPEC-063
- [x] design — 2026-12-18 (claude-opus-5-5): measured ExifTool 13.55 on 120 generated shapes (0/2 trailing bytes read, 1/3 rejected, all containers, both orders); jysf chose "Read and flag" (new non-halting NextIfdPointerMissing issue, writer unchanged); nine flipping tests measured by applying the rule in a scratch clone; DEC-001 amendment proposed
- [x] build — 2026-12-18 (claude-sonnet-5-5): red 08df142b, green 5a716092; full suite 0 failed, 0 SKIP; gates and fuzz smokes clean; HANDOFF-191
- [x] verify — 2026-12-18 (claude-opus-5-5): round 1 approved at 7826eeba, no punch items, three ship notes; 2,303 passed, 0 SKIP; HANDOFF-192
- [x] ship — 2026-12-18 (claude-opus-5-5): AC6 wording narrowed, HANDOFF-191 note corrected, reflection written, complexity_actual M; archived
