# SPEC-068 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-068-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-08 (claude-opus-5-5): from the SPEC-059 build question `spec-059-audit-seeds-vs-pinned-records`; jysf chose a follow-up spec that adds the seeds and re-pins (Option A)
- [x] design — 2026-12-18 (claude-opus-5-5): four seeds byte for byte the SPEC-059 fixtures; measured in a scratch clone: oracle-record adds 38 lines to two inventory records (no other change), 13 pinned tests move, every parity comparison passes; the optional `Z` 1, 3, 2 fixture already exists and is dropped
- [x] build — 2026-12-18 (claude-sonnet-5-5): HANDOFF-193, PR #113, 13 pins re-pinned, full suite 2304 passed, fuzz-smoke audit clean
- [ ] verify
- [ ] ship
