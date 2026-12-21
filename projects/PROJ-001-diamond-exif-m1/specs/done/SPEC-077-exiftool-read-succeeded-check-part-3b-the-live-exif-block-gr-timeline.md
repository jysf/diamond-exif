# SPEC-077 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-077-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-20 (claude-opus-5-5): part 3b of the ExifTool read-succeeded check (jysf's 3a–3e split)
- [x] design — 2026-12-20 (claude-opus-5-5): a scratch copy ran one -T -FileName -FileTypeExtension -Error per batch beside every read_block_text run: 6568 readings, all the expected type with no error except the two no-ifd0 sources per grid run, exactly SPEC-074's table; rule: a shared batch helper with evidence_run and check_reading at all three call sites, the table used exactly
- [x] build — HANDOFF-218 (claude-sonnet-5-5)
- [x] verify — HANDOFF-219 (claude-opus-5-5), PR #124: approved in one round
- [x] ship — 2026-12-20 (claude-opus-5-5)
