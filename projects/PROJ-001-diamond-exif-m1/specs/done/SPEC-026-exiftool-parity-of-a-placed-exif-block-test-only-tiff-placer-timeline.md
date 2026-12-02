# SPEC-026 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-026-<cycle>.md`.

## Instructions

- [x] frame — outline in STAGE-007's frame (2026-11-20); depends on SPEC-025 and SPEC-041 at the re-frame (2026-11-27, claude-opus-5-5)
- [x] design — survey of the live judge; ExifTool 13.55 runs on staged copies (shared fault DOUBLE-is-4 passes the self-check and today's judge; caught with `-u` and same-order `order_shapes()`; clean code differs only on `precedence`); full re-record unchanged; CI records-check gap found; spec, HANDOFF-096 (2026-11-28, claude-opus-5-5)
- [x] build — HANDOFF-096 (claude-sonnet-5-5), parts A and B; Part A stopped on the 1.5 MB record limit (question exif-block-records-over-size-limit, jysf: leave shared-2k-x1000 out), orchestrator re-record d5e3be7; PR #74; 396,244 tokens
- [x] verify — HANDOFF-097 (claude-opus-5-5): round 1 punch list at 59d1714 (1 M, 3 L), fix round 1 (claude-sonnet-5-5, 0971d13..0c5fd65), round 2 approved at d2645b0 (2026-12-02)
- [x] ship — reflection, verify_rounds [punch-list, approved], complexity_actual L, STAGE-007 backlog (lossless decode in the older sweep tests; blind-blob count now 16), signal N=4, archived (2026-12-02, claude-opus-5-5)
