# SPEC-071 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-071-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-19 (claude-opus-5-5): STAGE-021's [S] "ExifTool absence judges" item; a design sweep (subagent, 221,536 tokens) found 15 judges that can pass when ExifTool read nothing; jysf split it into three specs, this is part 1
- [x] design — 2026-12-19 (claude-opus-5-5): measured all 456 seeds and all 804 -T recorder readings with FileTypeExtension and Error (790 read-succeeded, 14 not, all named); rule: evidence lines in each record, a check at every load and live run, an exact exemption table
- [x] build — HANDOFF-203 (claude-sonnet-5-5)
- [x] verify round 1 — HANDOFF-204 (claude-opus-5-5), PR #118: punch list (2), fixed by the architect
- [x] verify round 2 — HANDOFF-205 (claude-opus-5-5): approved
- [x] ship — 2026-12-19 (claude-opus-5-5)
