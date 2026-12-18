# SPEC-065 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-065-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-16 (claude-opus-5-5): split from SPEC-062 at its design (jysf)
- [x] design — 2026-12-17 (claude-opus-5-5): ten library faults of src/heic measured on 1a761362 (Exif payload, idat, iloc base, split join, infe width, file order, top-level XMP uuid, RMKN, ICC prof, XMP content type), each red on exactly the named selectors or stale entry; library faults only, no byte mutations or live runs; count-only faults proven elsewhere; the probe gains a HEIC mode
- [x] build — 2026-12-17 (claude-sonnet-5-5): HANDOFF-185; ten mutants as measured
- [x] verify — HANDOFF-186 (claude-opus-5-5): punch list, 2 S (a lint workaround in place of the sibling `allow`; the probe doc), every AC met at f12d465a
- [x] ship — 2026-12-17 (claude-opus-5-5): both S items fixed in the ship commit; complexity_actual M; 310,143 tokens over 2 metered sessions against an estimate of 450,000
