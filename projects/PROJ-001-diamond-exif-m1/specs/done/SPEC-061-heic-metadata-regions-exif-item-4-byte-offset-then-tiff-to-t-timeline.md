# SPEC-061 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-061-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-08 (jysf + claude-opus-5-5): STAGE-020 frame; outline promoted with the stage
- [x] design — 2026-12-09 (claude-opus-5-5): measured on 7babced with ExifTool 13.55: 97 code-built HEIC files (Exif payload forms, item selection, extents and joins, XMP content types and encodings, ICC colr), every one exit 0; rules written as proposed DEC-026; jysf chose to join split items into a caller buffer (read_with); DEC-025 accepted (PR #105 merged); M → L
- [x] build — HANDOFF-159 (claude-sonnet-5-5): 2026-12-09, red 1013a66a, green 22df64ec; 2,100 tests pass, 0 SKIP; 114 new heic_boxes seeds; 60 s smoke 61,299 runs clean; choices where DEC-026 was silent measured as Z1 to Z11 (15 shapes); two new differences (7, 8) that read more; PR #106 opened (not merged)
- [x] verify — HANDOFF-160 (claude-opus-5-5): ⚠ PUNCH LIST at d5a5959, 3 M items, all reading less than ExifTool (PL-1: XMP in infe v0/v1; PL-2: the Exif cap counted items, so 16 junk items hid a 17th with GPS; PL-3: an XMP decoy used up the join budget); gates all green; jysf chose cap-on-parsed-blocks with a flag, and Exif-first joining with a flag; DEC-026 reworded
- [x] build (fix round 1) — HANDOFF-161 (claude-sonnet-5-5): 2026-12-09, red 4e33d1ff, green 1ef6e038; PL-1 (XMP from infe v0/v1), PL-2 (cap counts parsed blocks; TooManyExifBlocks), PL-3 (Exif joined first); 2,105 tests pass, 0 SKIP; 13 new heic_boxes seeds (185); 60 s smoke 50,935 runs clean
- [x] verify (round 2) — HANDOFF-162 (claude-opus-5-5): ⚠ PUNCH LIST at 86188ec (code 8b68986); round-1 items closed; PV2-1 (M): failed TIFF parses unbounded after the cap change (32,700 junk items, 5 s); PV2-2 (M): a full issue list swallowed the reads-less flag; PV2-3 (S): quadratic item resolution; jysf chose an unread-items count outside the issue list; DEC-026 reworded
- [x] build (fix round 2) — HANDOFF-163 (claude-sonnet-5-5): 2026-12-10, red 6cc19c16, green c2d3179e; PV2-1 (read_ifd reads the next-IFD pointer first; a failed parse is O(1)), PV2-2 (`unread_items()` outside the issue list; V8), PV2-3 (items and locations indexed by ID once); 2,110 tests pass, 0 SKIP; 1 new heic_boxes seed (186); 60 s smoke 44,597 runs clean
- [x] verify (round 3) — HANDOFF-164 (claude-opus-5-5): ⚠ PUNCH LIST at bbc06d3 (handback 9c4c8c5); round-2 items closed; read_ifd change byte-identical over 928,276 TIFF/Exif inputs; PV3-1 (S): under read, a full issue list hides a split item while unread_items() is 0 (read_with unaffected)
- [x] build (fix round 3) — HANDOFF-165 (claude-sonnet-5-5): 2026-12-11, red a4a05bbe, green 8838de92; PV3-1 (a split item refused under `read` counts in `unread_items()`, recorded or not); 2,111 tests pass, 0 SKIP; 1 new heic_boxes seed (187); 60 s smoke 40,043 runs clean
- [x] verify (round 4) — HANDOFF-166 (claude-opus-5-5): ✅ APPROVED at 74893f4 (code 8838de9); PV3-1 mutant killed, class closed on both entry points, 2,111 tests, CI 27 pass and 2 queued
- [x] ship — 2026-12-11 (claude-opus-5-5): 1,712,548 tokens over 8 metered sessions (build, four verify rounds, three fix rounds) against 1,000,000 estimated; complexity L → XL; DEC-026 accepted on merge
