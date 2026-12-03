# SPEC-044 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-044-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-03 (claude-opus-5-5): STAGE-016 from the external review (baseline 46659be), findings #3 and #5; triage at 2536e9d
- [x] design — 2026-12-03 (claude-opus-5-5): measured at 82245e0 (release, 64k): TIFF out-of-line entries 2,168 ms (×15.4 for 4N), WebP LIST 781 ms (×15.6), WebP XMP 1,578 ms (×15.7), PNG 15.8 ms (×4.4); debug 28 s / 10 s / 21 s; output_offset returns Some for the three patch-error plans. Design: one checked pass and a crate-private OffsetMap in finish, full validation in output_offset, one target-range set in the WebP planner, a blessed no-change digest over the four rewrite corpora; AC1 to AC7; HANDOFF-111
- [x] build — 2026-12-03 (claude-sonnet-5-5): HANDOFF-111, PR #84 (red c01fd22, green 264dfc1); release 64k TIFF 2,152 → 25 ms, WebP LIST 767 → 9.8 ms, WebP XMP 1,290 → 7.6 ms; digests unchanged
- [x] verify — 2026-12-03 (claude-opus-5-5): HANDOFF-112 punch list at 5e3abe8, three L (AC3 release bound 5.25 vs 5 on a 7-run median; CHANGELOG single-run ratios; output_offset slowdown wording); no code defect, digests unchanged, 28/28 CI
- [x] ship — punch items fixed by the orchestrator at jysf's direction (AC3 restated relative to a linear reference; CHANGELOG ratios and output_offset wording); reflection, verify_rounds [punch-list], complexity_actual S, archived (2026-12-03, claude-opus-5-5)
