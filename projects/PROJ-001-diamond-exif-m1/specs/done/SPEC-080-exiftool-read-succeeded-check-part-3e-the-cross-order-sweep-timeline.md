# SPEC-080 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-080-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-23 (claude-opus-5-5): part 3e of the ExifTool read-succeeded check (jysf's 3a–3e split), the last part
- [x] design — 2026-12-23 (claude-opus-5-5): a scratch copy logged type and error for all 114,144 files read: no Error; 112,716 + 1,248 TIF, 180 DNG (0xC612 in Exif/Interop, except type 2 values starting with a NUL); rule: readings from parse_json, check_reading with a derived expected type, counts per run
- [x] build — 2026-12-23 (claude-sonnet-5-5): readings from parse_json, check_reading and expected_type, both runs checked and counted (112,896 with 180 DNG; 1,248), red proofs for each check
- [x] verify — HANDOFF-227 (claude-opus-5-5), PR #127: round 1 approved (two observations recorded)
- [x] ship — 2026-12-23 (claude-opus-5-5)
