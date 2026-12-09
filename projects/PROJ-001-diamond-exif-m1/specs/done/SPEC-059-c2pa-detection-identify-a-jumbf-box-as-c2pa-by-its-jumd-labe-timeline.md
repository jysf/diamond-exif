# SPEC-059 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-059-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-08 (jysf + claude-opus-5-5): STAGE-020 frame; jysf chose detection with today's keep rule (corrected the same day: JUMBF is kept by every preset but Everything)
- [x] design — 2026-12-08 (claude-opus-5-5): measured on 7b10c2e with ExifTool 13.55: hand-built C2PA stores read as `(c2pa)` JUMDType in JPEG APP11 (split too), PNG caBX and WebP C2PA; ExifTool exits 255 on an XLBox JUMBF and reports a c2pa type for a non-first or nested jumd (recorded differences); rule written as a proposed DEC-006 amendment; 15 fixtures, 3 not measured
- [x] build — HANDOFF-147 (claude-sonnet-5-5): red 83d431d, green 9c406c5; split stores are judged over the reassembled box; the five audit seeds were not added (question spec-059-audit-seeds-vs-pinned-records)
- [x] verify — HANDOFF-148 (claude-opus-5-5): ⚠ PUNCH LIST at b3ecb3c, 5 S items (rule 2 vs code on split continuations; M9/M10 survive; three measured split differences unrecorded; judge accepts a container warning on the no-JUMDType fixtures). jysf: code follows the reworded rule 2; seeds go to a follow-up spec
- [x] build (fix round 1) — HANDOFF-149 (claude-sonnet-5-5): red c7822fb8, green 6708a18b; rule 2 in code (in-order run of header-repeating segments), M9/M10 killed, six split fixtures measured (one new difference recorded), J5 warnings judge with red-proofs; 1,990 tests, 0 SKIP
- [x] verify (round 2) — HANDOFF-150 (claude-opus-5-5): ⚠ PUNCH LIST at 7462c9c, 2 S items (O3/O4 run-termination mutants survive; two measured split differences S1/S8 unrecorded); rule 2 kept, differences added to rule 4
- [x] build (fix round 2) — HANDOFF-151 (claude-sonnet-5-5): red 11047176, green 32d36bd3; O3/O4 killed by two new unit cases, S1/S8 recorded as fixtures `jpeg-split-duplicate-early` and `jpeg-split-z-out-of-order` (ExifTool reads both as c2pa), 23 fixtures, three wording nits fixed
- [x] verify (round 3) — HANDOFF-152 (claude-opus-5-5): ✅ APPROVED at 3f91a460; O3/O4 killed, S1/S8 recorded, CI 28/28
- [x] ship — 2026-12-08 (claude-opus-5-5): 1,069,627 tokens over 6 metered sessions against 550,000 estimated; complexity M → L; DEC-006 amendment accepted on merge; follow-up: audit C2PA seeds
