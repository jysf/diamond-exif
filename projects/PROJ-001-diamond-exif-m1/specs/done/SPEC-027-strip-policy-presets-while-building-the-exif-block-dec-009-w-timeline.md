# SPEC-027 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-027-<cycle>.md`.

## Instructions

- [x] frame — outline in STAGE-007's frame (2026-11-20); re-framed 2026-11-27 (depends on SPEC-025 only, deferrable)
- [x] design — ExifTool 13.55 on hand-built shapes: category tags in the Interop IFD print by their Exif names (so the block removes them, unlike the strip, which refuses); the eight tag categories print under ExifIFD, the four block categories do not; DEC-014 amendment (2026-12-02) proposed; spec, HANDOFF-098; independent design review (188,004 tokens: 1 blocking, 8 should-fix, all applied; jysf: a policy never changes a refusal, and the JPEG All/Everything difference is accepted); sized L, 1.1M estimate (was S) (2026-12-02, claude-opus-5-5)
- [x] build — HANDOFF-098 (claude-sonnet-5-5), one part; DEC-014 amendment accepted by jysf 2026-12-02; red 09da901, green 17823c8; PR #75; 341,463 tokens
- [x] verify — 2026-12-02: ✅ APPROVED at ac849cf (HANDOFF-099, claude-opus-5-5; no punch list; 7 planted faults all red); 204,072 tokens
- [x] ship — 2026-12-02: complexity_actual L; archived; 733,539 tokens over 4 metered sessions (estimate 1.1M)
