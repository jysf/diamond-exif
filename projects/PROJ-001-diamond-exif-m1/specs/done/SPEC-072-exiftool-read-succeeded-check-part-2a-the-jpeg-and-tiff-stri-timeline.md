# SPEC-072 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-072-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-19 (claude-opus-5-5): part 2 of the ExifTool read-succeeded check; a survey (subagent, 228,830 tokens, 290,074 ms) found three record formats among the strip-side judges; jysf split part 2 into 2a, 2b and 2c, this is 2a
- [x] design — 2026-12-19 (claude-opus-5-5): measured -t output on unreadable files (TXT type, or an ExifTool Error line on stdout) and every section of the 55 JPEG and TIFF strip records (562 sections, all read as the expected type); rule: one pure listing check on every section, exact type per shape, no exemptions, no re-record
- [x] build — HANDOFF-206 (claude-sonnet-5-5)
- [x] verify — HANDOFF-207 (claude-opus-5-5), PR #119: approved
- [x] ship — 2026-12-19 (claude-opus-5-5)
