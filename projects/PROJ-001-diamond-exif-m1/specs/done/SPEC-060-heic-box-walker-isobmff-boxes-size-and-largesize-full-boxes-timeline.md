# SPEC-060 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-060-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-08 (jysf + claude-opus-5-5): STAGE-020 frame; the frame probe made a 533-byte sips HEIC and saw Exif, XMP items via iinf/iloc/iref
- [x] design — 2026-12-08 (claude-opus-5-5): measured on 2e8d772 with ExifTool 13.55: the real sips file's tree, 10 code-built iloc/infe/iref field variants and 38 hostile shapes (58 in all, every one exit 0); rules written as proposed DEC-025; two real fixtures committed in tests/fixtures/heic/
- [x] build — HANDOFF-153 (claude-sonnet-5-5): red ff9f5ea5, green 38568848; 45 walk tests + 6 layout tests, 57 heic_boxes seeds, 60 s smoke 214,479 runs clean; PR opened against main (not merged)
- [x] verify — HANDOFF-154 (claude-opus-5-5): ⚠ PUNCH LIST at d7782fc, 3 items (M: a too-small uuid box before meta ends the walk, reading less than ExifTool; S: first idat wins where ExifTool uses the last; S: iloc loop records after a halt); DEC-025 clarifications 2 and 5 reworded, 10 added
- [x] build (fix round 1) — HANDOFF-155 (claude-sonnet-5-5): red 4054b699, green 13cc3b1f; 3 punch items and 5 nits done; mutants fail named tests; PR #105 updated (not merged)
- [x] verify (round 2) — HANDOFF-156 (claude-opus-5-5): ⚠ PUNCH LIST at cdc0815, 1 S item (the iref halt check has no test; mutant survives); no code defect; all three round-1 items closed and re-measured against ExifTool
- [x] build (fix round 2) — HANDOFF-157 (claude-sonnet-5-5): test only
- [x] verify (round 3) — HANDOFF-158 (claude-opus-5-5): ✅ APPROVED at dd6e04c; iref halt mutant killed, src unchanged since cdc0815, CI 29/29
- [x] ship — 2026-12-08 (claude-opus-5-5): 875,650 tokens over 6 metered sessions against 650,000 estimated; complexity M → L; DEC-025 (with ten clarifications) accepted on merge
