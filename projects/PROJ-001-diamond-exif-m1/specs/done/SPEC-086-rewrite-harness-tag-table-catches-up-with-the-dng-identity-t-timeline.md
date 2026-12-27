# SPEC-086 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-086-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-27 (claude-opus-5-5): rerun 52020029585 crashed rewrite_jpeg in chunk 2 (04:22 UTC); reproduced locally; the library blanks UniqueCameraModel 0xC614 (CameraModel, SPEC-023), the rewrite harness's ncat lacks it; jysf: fix now while the run finishes
- [x] design — 2026-12-27 (claude-opus-5-5): ncat lacks 0xC614, 0xC615, 0xC68B, 0xC634; audit_invariants::by_id has them; rule: four rows, a table-equality test over every id, the crash input in fuzz/regressions/, rewrite_crash_input() by name; src/ unchanged
- [x] build — 2026-12-27 (claude-sonnet-5-5): red 507ac682, green 042cf263; four ids in ncat, equality test over every id, crash input committed; suite 2528 passed 0 failed
- [x] verify — 2026-12-27 (claude-opus-5-5): approved at 1166d0ef (HANDOFF-243); 12 of 14 mutations red, the 2 green are the 0x0111 rule the test leaves out
- [x] ship — 2026-12-27 (claude-opus-5-5)
