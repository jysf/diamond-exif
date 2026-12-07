# SPEC-052 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-052-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-07 (jysf + claude-opus-5-5): STAGE-014 framed; order SPEC-051 → 052 → 049 → 050 → 053
- [x] design — 2026-12-07 (claude-opus-5-5): measured in a scratch clone of 83dff13: two emptied shapes (zero entries; 0xA005 only) build len 6 and 24 under the four non-Gps presets, ExifTool prints nothing and no warning (16/16); count +2 warns in 16/16, +1 in 0/16 (residual); live test 64/120 with an entry; seeds 1,302 → 1,331 (+28 policy, +1 two-byte), nothing else changes
- [x] build — 2026-12-07 (claude-sonnet-5-5, HANDOFF-133): red c6bb9d6, green d523391; two shapes (32 emptied files), (iii) 16, (iv) 32, 2-byte seed, 29 seeds, gates and fuzz-smoke clean; the DNG and the JPEG blob are also emptied (24 files), so the counts are over the new shapes (question spec-052-dng-jpeg-blob-already-emptied)
- [x] design amended — 2026-12-07 (claude-opus-5-5): the build found the DNG and the JPEG blob already emptied under AllPii, All and Everything (24 files); re-measured and confirmed; counts become 56/28/56 with the new shapes' 32 asserted apart; fix round to build
- [x] verify — HANDOFF-134 (independent claude-opus-5-5): ✅ approved at c576983 in one round; showed the amended counts red with the new shapes removed (0/32, 12/28, 24/56), re-derived all 120 plans, count +1 silent on all 56 and +2 warns on all 56 — independent claude-opus-5-5
- [x] ship — 2026-12-07 (claude-opus-5-5): reflection; complexity_actual XS; cost 277,784 tokens against 300,000; worst defect caught at build (an unmeasured Context claim)
