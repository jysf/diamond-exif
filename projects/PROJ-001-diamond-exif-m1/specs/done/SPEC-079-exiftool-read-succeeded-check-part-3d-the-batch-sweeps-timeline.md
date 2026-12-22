# SPEC-079 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-079-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-21 (claude-opus-5-5): part 3d of the ExifTool read-succeeded check (jysf's 3a–3e split)
- [x] design — 2026-12-21 (claude-opus-5-5): a scratch copy saved the raw output of the six batch runs: 75,156 sections, each one type line and no Error; png and webp everywhere, the reader pass TIF except exif_c612 and interop_c612 (DNGVersion) as DNG in both directories; rule: sweep::check_batch_read with a per-file expected type, a count per batch, try_* functions for the red tests
- [x] build — 2026-12-21 HANDOFF-223 (claude-sonnet-5-5): red 952d763f (stub), green 3e51400c; check_batch_read on six batch runs, counts 14,566 x2 / 67 / 21,601 / 1,178 x2; red proofs for every check and count; printed lines unchanged
- [x] verify — HANDOFF-224 (claude-opus-5-5), PR #126: round 1 punch list (1 item: the reader pass bypassed read_listing; fixed in b7535e9d); round 2 HANDOFF-225 approved
- [x] ship — 2026-12-22 (claude-opus-5-5)
