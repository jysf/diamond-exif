# SPEC-060 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-060-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-08 (jysf + claude-opus-5-5): STAGE-020 frame; the frame probe made a 533-byte sips HEIC and saw Exif, XMP items via iinf/iloc/iref
- [x] design — 2026-12-08 (claude-opus-5-5): measured on 2e8d772 with ExifTool 13.55: the real sips file's tree, 10 code-built iloc/infe/iref field variants and 38 hostile shapes (58 in all, every one exit 0); rules written as proposed DEC-025; two real fixtures committed in tests/fixtures/heic/
- [x] build — HANDOFF-153 (claude-sonnet-5-5): red ff9f5ea5, green 38568848; 45 walk tests + 6 layout tests, 57 heic_boxes seeds, 60 s smoke 214,479 runs clean; PR opened against main (not merged)
- [ ] verify
- [ ] ship
