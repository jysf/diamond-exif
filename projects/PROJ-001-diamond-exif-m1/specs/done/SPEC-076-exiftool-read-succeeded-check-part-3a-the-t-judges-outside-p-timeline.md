# SPEC-076 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-076-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-20 (claude-opus-5-5): part 3a of the ExifTool read-succeeded check; jysf split part 3 into 3a–3e after a survey (subagent, 271,816 tokens)
- [x] design — 2026-12-20 (claude-opus-5-5): the records already carry evidence and are checked globally (heic_oracle.rs:2258), so no re-record; a scratch copy measured the eight mutated-bytes live readings, all read-succeeded (the truncated PNG/WebP cuts included); rule: check_read in every loader, check_live_read on live runs with a record, a new check_direct_live_read on mutated bytes, writer_mutants through the I3 checks
- [x] build — HANDOFF-216 (claude-sonnet-5-5)
- [x] verify — HANDOFF-217 (claude-opus-5-5), PR #123: approved
- [x] ship — 2026-12-20 (claude-opus-5-5)
