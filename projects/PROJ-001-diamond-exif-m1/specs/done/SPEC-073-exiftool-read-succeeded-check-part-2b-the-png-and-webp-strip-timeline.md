# SPEC-073 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-073-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-19 (claude-opus-5-5): part 2b of the ExifTool read-succeeded check, after jysf split part 2; the I3 recorder drops the File and ExifTool groups, so its records hold no read evidence
- [x] design — 2026-12-19 (claude-opus-5-5): a scratch recorder logged FileTypeExtension and Error for all 3369 I3 readings (1348 PNG, 2017 WebP read-succeeded; 4 hostile WebP inputs not); rule: evidence lines from the same -t run in each read section, a check at every load and direct read, a four-row exemption table keyed by (fixture, section)
- [x] build — HANDOFF-208 (claude-sonnet-5-5)
- [x] verify — HANDOFF-209 (claude-opus-5-5), PR #120: approved
- [x] ship — 2026-12-19 (claude-opus-5-5)
