# SPEC-075 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-075-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-20 (claude-opus-5-5): part 2d of the ExifTool read-succeeded check; jysf split the old 2c into exif-block (SPEC-074) and inventory (this)
- [x] design — 2026-12-20 (claude-opus-5-5): a scratch recorder kept the File:FileTypeExtension and ExifTool:Error lines of 858 -H readings (755 right type, 76 right type with an Error, 27 wrong or no type); a scratch test found 3 byte-identical copies, so 30 failed sections of 942; rule: evidence after ## name from the same run, the type from Input::ext, a 30-row table, one checked loader and the live check
- [x] build — HANDOFF-212 (claude-sonnet-5-5): 1884 evidence lines (`1884 0`); the failed set is the 30 rows; every record load checked and every live run checked; six checks, each shown red alone; full suite 2424 passed, 0 failed, 0 SKIP on `a0be4a9b`
- [x] verify — HANDOFF-213 (claude-opus-5-5), PR #122: approved, with a design-measurement finding; jysf chose "Require no Error"; fixed in 04fb33a0
- [x] verify round 2 — HANDOFF-214 (claude-opus-5-5): punch list (text only), fixed in 26e241a2
- [x] verify round 3 — HANDOFF-215 (claude-opus-5-5): approved
- [x] ship — 2026-12-20 (claude-opus-5-5)
