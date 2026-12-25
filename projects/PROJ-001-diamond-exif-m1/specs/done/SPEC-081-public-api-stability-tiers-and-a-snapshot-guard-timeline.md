# SPEC-081 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-081-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-23 (claude-opus-5-5): STAGE-021's public API review; jysf chose two stability tiers and a snapshot guard
- [x] design — 2026-12-23 (claude-opus-5-5): rustdoc JSON (nightly-2026-07-11, format 60) lists 744 public items; two stable-to-unstable crossings (ByteOrder, IfdKind); DEC-027 drafted; jysf accepted it; rule: api/exif-core.txt from scripts/api-snapshot.sh, --check in a CI job, a nine-mutation red proof
- [x] build — 2026-12-23 (claude-sonnet-5-5): red proof first (control failed on a stub), then generator, tier check, docs, CI job; snapshot 1481 lines; control green and 9 of 9 cases red; full suite 2483 passed, 0 failed, 0 SKIP
- [x] verify — 2026-12-24 (claude-opus-5-5): round 1 punch list of one (the tier check ignored struct and enum generics); fixed in 57a547ad with red-proof case 10; round 2 approved
- [x] ship — 2026-12-24 (claude-opus-5-5)
