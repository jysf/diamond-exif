# SPEC-067 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-067-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-17 (claude-opus-5-5): framed at the SPEC-062 verify round 1; widened at rounds 2 and 3 (jysf: every place outside items, Canon included, before SPEC-063)
- [x] design — 2026-12-17 (claude-opus-5-5): jysf chose the hybrid rule (locate XMP and plain TIFFs outside items, count the rest, decode no QuickTime atom); measured with ExifTool 13.55 on 3a17aa0: Canon CMT2/CMT4 are root-ExifIFD/GPS TIFFs; item and outside Exif blocks merge per selector in file order (an item at its meta's offset); the later XMP in file order wins; mvhd counts only with non-zero times; seeds and sips files have no moov; DEC-025 and DEC-026 amendments proposed
- [x] build — HANDOFF-181 (claude-sonnet-5-5): red 669c54c4, green e667d9d1; walker enters moov/meco/moof to depth 6, XMP and plain TIFFs located in file order, the rest counted by unread_boxes() with one UnreadMetadataBox issue each; no QuickTime atom decoded
- [x] verify — HANDOFF-182 (claude-opus-5-5): punch list (moof/traf GPS, © atoms outside udta, wording); fix HANDOFF-183 (claude-sonnet-5-5) red a56cb5b1, green bfac1c3f; HANDOFF-184 (claude-opus-5-5): punch list, 1 S wording, no reads-less gap in 367 probes
- [x] ship — 2026-12-17 (claude-opus-5-5): round-2 wording fixed in the ship commit (DEC-026 reads-more bullets, spec §2); complexity_actual L; 1,037,717 tokens over 4 metered sessions against an estimate of 1,100,000
