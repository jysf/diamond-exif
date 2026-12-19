# SPEC-069 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-069-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-18 (claude-opus-5-5): STAGE-021 backlog item 1; the frame probe found a top-level C2PA `uuid` in a HEIC reported clean while ExifTool reads its JUMBF
- [x] design — 2026-12-18 (claude-opus-5-5): 33 shapes measured against ExifTool 13.55 (only a top-level `uuid` of the C2PA BMFF UUID with purpose `manifest` is read; the offset and version/flags are not checked); located as `HeicRegion::Jumbf` and named by `is_c2pa_store`; 32 oracle fixtures, two new judge relations (J6, J7) red-proofed in a Python model; the scratch build moved no existing test (2,304 passed)
- [x] build — HANDOFF-195 (claude-sonnet-5-5): 2026-12-18; red `63c4afbf`, green `430ea1cc`; full suite 62 binaries, 2318 passed, 0 failed; PR #116 (opened by the architect)
- [x] verify — 2026-12-18 (claude-opus-5-5): four rounds (HANDOFF-196 to 199); rounds 1-3 each a size-S punch item on one docs sentence (moov, udta, top-level udta); round 4 approved at 4c1a38b8; 2318 passed, 0 SKIP
- [x] ship — 2026-12-18 (claude-opus-5-5): two round-4 wording notes fixed; reflection; complexity_actual M; 852,016 tokens vs 900,000 estimated; follow-up found (top-level udta/©xyz GPS unreported)
