# SPEC-041 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-041-<cycle>.md`.

## Instructions

- [x] frame — split out of SPEC-025 at STAGE-007's re-frame (2026-11-27, claude-opus-5-5)
- [x] design — real-source byte-order survey (3 of 26 raw files big-endian), ExifTool 13.55 cross-order sweep (42,336 pairs; rerun after the session ended mid-sweep), CFAPattern and UNICODE probes and rule check (144 pairs), DEC-014 amendment of 2026-11-28 (proposed), question `exif-block-byte-order-sensitive-undefined` answered, spec, HANDOFF-094 (2026-11-28, claude-opus-5-5)
- [x] build — HANDOFF-094 (claude-sonnet-5-5), parts A and B; jysf accepted the DEC-014 amendment 2026-11-28; Part B stopped on the sweep (question exif-block-order-sweep-payload), table revised in 09c6f1b, resumed; PR #73; 784,620 tokens
- [x] verify — HANDOFF-095 (claude-opus-5-5): round 1 punch list at 60c74ae (3 M, 3 L; item 1 revised DEC-014 item 5, accepted by jysf), fix round 1 (claude-sonnet-5-5, b11730b..6d952c9), round 2 approved at 49fe3c8 (2026-11-28)
- [x] ship — reflection, verify_rounds [punch-list, approved], complexity_actual L, STAGE-007 backlog (self-check at planned positions), archived (2026-11-28, claude-opus-5-5)
