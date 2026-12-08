# SPEC-058 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-058-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-08 (jysf + claude-opus-5-5): STAGE-020 frame; outline promoted by `just frame-stage`
- [x] design — 2026-12-08 (claude-opus-5-5): measured on 6b23b09 with ExifTool 13.55: 4 containers × 5 presets (20 outputs) stripped from ExifTool-written files carrying the repo's hand-built ICC, IPTC and GPS; every cell matches DEC-009 and DEC-021 (ICC byte-identical until Everything; JPEG and TIFF IPTC kept until All; PNG raw-profile IPTC removed by every preset; WebP has no IPTC); a coverage survey found 4 gaps (no ICC byte identity, JPEG GpsAndDevice and TIFF All unrecorded, PNG raw IPTC never read by ExifTool, no IPTC red-proof). Test-only spec
- [x] build — 2026-12-08 HANDOFF-143 (claude-sonnet-5-5): red `1477e58`, green `b9d5711`; all 20 cells match DEC-009/021/022, no library change; 4 records, 9 tests, 7 red-proofs, mutants M1-M4 shown (M4 needs the JPEG self-check off to name a rule)
- [x] verify round 1 — HANDOFF-144 (independent claude-opus-5-5): ⚠ punch list at 9225558, 2 S test-only items (P1: a failed or empty ExifTool run reads as removed; P2: 4 judge sub-checks never shown red); library right in all 20 cells; 1,929 tests
- [x] verify round 2 — HANDOFF-146 (independent claude-opus-5-5): ✅ approved at 78d218f (code at 68faadb); P1 and P2 closed, every judge and library mutant red; 1,935 tests, 0 SKIP
- [x] ship — 2026-12-08 (claude-opus-5-5): reflection; complexity_actual M; cost 700,262 tokens against 350,000 (build 205,042, verify 170,637, fix 188,464, verify 136,119); worst defect caught: verify
- [x] fix round 1 — HANDOFF-145 (claude-sonnet-5-5): 3e5a8c6; P1 and P2 closed
