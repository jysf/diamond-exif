# SPEC-070 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-070-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-18 (claude-opus-5-5): STAGE-021 backlog item 2, added by jysf after SPEC-069's verify round 3 found a top-level `udta/©xyz` location reported `ok`
- [x] design — 2026-12-18 to 2026-12-19 (claude-opus-5-5): probed a top-level `udta` with ExifTool 13.55, first by child type, then its edge cases and controls (it prints each top-level `udta` child as one raw `[FLIR]` value: a `©` atom only when it is a well-formed QuickTime string, any other type even when empty, a `uuid` never; nothing is decoded); jysf chose "count, mirror ExifTool"; 40 fixtures with a new judge (U1–U4), both columns checked against ExifTool and a scratch build; the scratch build moved one test (2317 passed, 1 failed)
- [x] build — HANDOFF-200 (claude-sonnet-5-5): 2026-12-19; red 53b287a3, library ebb6d612, green 44c2dc18; 2351 passed, 0 failed, 0 SKIP; PR #117 (opened by the architect)
- [x] verify — 2026-12-19 (claude-opus-5-5): round 1 (HANDOFF-201) punch list of four S items (stable clippy, a D2 case list, a pin's group name, a red test that did not isolate its check), fixed in `3696d006`; round 2 (HANDOFF-202) approved at `c94ddd80`; 2351 passed, 0 SKIP
- [x] ship — 2026-12-19 (claude-opus-5-5): two round-2 notes fixed; reflection; three signals updated or added; complexity_actual M; 640,679 tokens vs 750,000 estimated
