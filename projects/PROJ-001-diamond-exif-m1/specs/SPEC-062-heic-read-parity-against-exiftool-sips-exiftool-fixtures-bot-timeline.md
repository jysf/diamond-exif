# SPEC-062 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-062-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-11 (claude-opus-5-5): framed at the SPEC-061 ship; split by jysf on 2026-12-16 (mutated-copy red-proofs to SPEC-065, iloc field sizes to SPEC-064 first)
- [x] design — 2026-12-16 (claude-opus-5-5): measured on eb3e309 with ExifTool 13.55 and sips (macOS 26.6.2): six sips + ExifTool fixtures committed (both byte orders, other values, tiled grid, XMP only, Exif removed), all agreeing on the 20 selectors; the several-Exif model is WebP's, by item ID; header shapes H1–H5, ICC C1–C2, XMP X1–X2; 218 seeds: 210 agree, 8 are DEC-026 differences (the 3 reads-less ones counted); T1 pinned for SPEC-066
- [x] build — HANDOFF-173 (claude-sonnet-5-5): 61 fixtures, 218 seeds, 280 records, 30 pinned entries (5 questions), 28-row warning table, perturb red-proof; no reader bug; spec table wrong in 4 places (see handback)
- [x] verify — HANDOFF-174 (claude-opus-5-5): ⚠ PUNCH LIST at 925b4f6 (handback 027ba27); L: XMP in a top-level uuid box and moov/udta/XMP_ read by ExifTool, uncounted (jysf: SPEC-067, before SPEC-063); S: wildcard pin never shown red, difference 7 partial read not pinned, an unrecorded reads-more idat shape; fallback to be shared
- [x] build (fix round 1) — HANDOFF-175 (claude-sonnet-5-5): red 8287cc4, green c3dccb6; XMP outside items pinned as named uncounted exceptions (SPEC-067), the wildcard pin shown red (mutants F and G), difference 7 pinned to its ten, the idat address-collision shape added (it needs a 17-byte first idat), the numeric fallback shared; 65 fixtures, 284 records, 33 entries, 7 question ids, 30 warning rows; no existing record changed
- [x] verify (round 2) — HANDOFF-176 (claude-opus-5-5): ⚠ PUNCH LIST at 7731481 (handback 7106a99); round-1 items closed; L: QuickTime ©xyz GPS and moov/trak/udta/XMP_ read by ExifTool, uncounted (jysf: widen SPEC-067); S: mutant F′, idat wording (layout not version)
- [x] build (fix round 2) — HANDOFF-177 (claude-sonnet-5-5): red ac96ce4b and 4607c54b, green 06d7caf3; QuickTime GPS (2 shapes) and moov/trak/udta/XMP_ pinned as named uncounted exceptions (SPEC-067), mutant F' closed by an ours-None arm, idat wording (layout, not version) plus a v1 23-byte fixture; 69 fixtures, 288 records, 39 entries, 8 question ids, 31 warning rows; no existing record changed
- [x] verify (round 3) — HANDOFF-178 (claude-opus-5-5): ⚠ PUNCH LIST at 8cead98 (handback fb29ca4); fix round 2 correct; L: seven more families outside items (TIFF in moov incl. Canon CMT1, Apple mdta GPS keys incl. in the HEIC's own meta, ©xyz in plain meta, @xyz, loci, spherical uuid XMP), uncounted (jysf: one pin per family then stop; SPEC-067 widened, Canon included); S: questions.yaml wording
- [x] build (fix round 3) — HANDOFF-179 (claude-sonnet-5-5): red 3f3ff92b, green 0795c14e; eight families pinned by exact selector as named uncounted exceptions (SPEC-067), one shape each (Canon CMT1 alone and beside an Exif item, RMKN, keys/ilst in the meta, moov/meta ilst xyz, @xyz, loci, trak uuid XMP); the beside shape and @xyz measured differently from the table (record wins); questions.yaml idat wording fixed, new question heic-quicktime-exif-outside-items; 77 fixtures, 296 records, 103 entries, 9 question ids, (less, gap) (28, 74); no existing record changed
- [ ] ship
