# SPEC-059 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-059-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-08 (jysf + claude-opus-5-5): STAGE-020 frame; jysf chose detection with today's keep rule (corrected the same day: JUMBF is kept by every preset but Everything)
- [x] design — 2026-12-08 (claude-opus-5-5): measured on 7b10c2e with ExifTool 13.55: hand-built C2PA stores read as `(c2pa)` JUMDType in JPEG APP11 (split too), PNG caBX and WebP C2PA; ExifTool exits 255 on an XLBox JUMBF and reports a c2pa type for a non-first or nested jumd (recorded differences); rule written as a proposed DEC-006 amendment; 15 fixtures, 3 not measured
- [x] build — HANDOFF-147 (claude-sonnet-5-5): red 83d431d, green 9c406c5; split stores are judged over the reassembled box; the five audit seeds were not added (question spec-059-audit-seeds-vs-pinned-records)
- [ ] verify
- [ ] ship
