# SPEC-074 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-074-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-20 (claude-opus-5-5): part 2c of the ExifTool read-succeeded check; jysf split the old 2c into exif-block (this) and inventory (2d)
- [x] design — 2026-12-20 (claude-opus-5-5): a scratch recorder ran one -T -FileName -FileTypeExtension -Error per shape over 3048 readings (3044 tif, 2 dng sources, 2 no-ifd0 sources File format error); rule: evidence lines after # input:/# output:, an exact type per section, a two-row exemption table, the check in check_record and read_live
- [x] build — HANDOFF-210 (claude-sonnet-5-5)
- [x] verify — HANDOFF-211 (claude-opus-5-5), PR #121: approved
- [x] ship — 2026-12-20 (claude-opus-5-5)
