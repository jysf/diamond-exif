# SPEC-080 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-080-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-23 (claude-opus-5-5): part 3e of the ExifTool read-succeeded check (jysf's 3a–3e split), the last part
- [x] design — 2026-12-23 (claude-opus-5-5): a scratch copy logged type and error for all 114,144 files read: no Error; 112,716 + 1,248 TIF, 180 DNG (0xC612 in Exif/Interop, except type 2 values starting with a NUL); rule: readings from parse_json, check_reading with a derived expected type, counts per run
- [ ] build
- [ ] verify
- [ ] ship
