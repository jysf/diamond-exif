# SPEC-050 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-050-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-07 (jysf + claude-opus-5-5): STAGE-014 framed; order SPEC-051 → 052 → 049 → 050 → 053
- [x] design — 2026-12-07 (claude-opus-5-5): measured with ExifTool 13.55 on e539e0f: two files differing in one byte of a 10-byte 0xA40B list identically; `-j -b` gives `base64:` (or plain text for printable bytes), `-G1:4` keeps duplicates apart as `CopyN` in list order; design: a second `-j -b` run only when a listing holds a blob, its bytes written into the line as hex; 4 records, 16 lines change
- [x] build — HANDOFF-137 (claude-sonnet-5-5): red 13ed157, green 1845df0; two cases the design did not measure (one-entry numbers, DNGPrivateData under `Group:All`) handled in the judge, see the handoff's Deviations
- [x] verify round 1 — HANDOFF-138 (independent claude-opus-5-5): ⚠ punch list at 0197860, 3 S test-only items (mutants M5 path, M6 group, M7 base64 survive); code and both build deviations sound; 1,800 tests, 28/28 CI
- [x] fix round 1 — HANDOFF-139 (claude-sonnet-5-5): a95f247; M5, M6, M7 caught
- [x] verify round 2 — HANDOFF-140 (independent claude-opus-5-5): ✅ approved at 8ec1117 (code at a95f247); M5, M6, M7 re-formed and red, M1, M3, M8 still red; 1,802 tests, 28/28 CI
- [x] ship — 2026-12-07 (claude-opus-5-5): reflection; complexity_actual S; cost 616,106 tokens against 400,000 (build 224,057, verify 178,894, fix 97,287, verify 115,868); worst defect caught: verify
