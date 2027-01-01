# SPEC-091 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-091-<cycle>.md`.

## Instructions

- [x] design: 2026-12-31 (claude-opus-5-6)
- [x] build: red `c65de4fc`, green `c41e3ece` and `048d50e5`, docs `5cf8f3bd` (HANDOFF-253); crash-artifact check added by the orchestrator
- [x] verify 1: HANDOFF-254 (claude-opus-5-6), punch list at `1667a3d7`; fixed by the orchestrator
- [x] verify 2: HANDOFF-255 (claude-opus-5-6) approved at `ff5d8c31`
- [x] trial on GitHub: runs 53097594993 (refused), 53097642283 (full), 53180235728 (joined), at `f01d9169`
- [x] ship: 2027-01-01 (claude-opus-5-6)
