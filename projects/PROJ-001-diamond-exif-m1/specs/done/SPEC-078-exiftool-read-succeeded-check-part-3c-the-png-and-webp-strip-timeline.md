# SPEC-078 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-078-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-20 (claude-opus-5-5): part 3c of the ExifTool read-succeeded check (jysf's 3a–3e split)
- [x] design — 2026-12-20 (claude-opus-5-5): a scratch copy logged the FileTypeExtension and Error lines of every run() in both files: 2732 readings (488 png, 2244 webp), all read-succeeded; probes: text gives txt and no Error, a bad PNG signature gives no type line and File format error, a PNG named .webp gives png; rule: read_check::check_listing_read on the listing each run already makes, through a new try_listing in each file
- [x] build — 2026-12-20 (claude-sonnet-5-5): HANDOFF-220; red e955904d, green 2018d1ee, suite on 0cc819b4
- [x] verify — HANDOFF-221 (claude-opus-5-5), PR #125: round 1 punch list (1 text item, fixed in 5b3d836e); round 2 HANDOFF-222 approved
- [x] ship — 2026-12-21 (claude-opus-5-5)
