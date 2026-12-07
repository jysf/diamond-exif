# SPEC-052 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-052-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-07 (jysf + claude-opus-5-5): STAGE-014 framed; order SPEC-051 → 052 → 049 → 050 → 053
- [x] design — 2026-12-07 (claude-opus-5-5): measured in a scratch clone of 83dff13: two emptied shapes (zero entries; 0xA005 only) build len 6 and 24 under the four non-Gps presets, ExifTool prints nothing and no warning (16/16); count +2 warns in 16/16, +1 in 0/16 (residual); live test 64/120 with an entry; seeds 1,302 → 1,331 (+28 policy, +1 two-byte), nothing else changes
- [ ] build — Sonnet, from the build handoff
- [ ] verify — independent claude-opus-5-5
- [ ] ship
