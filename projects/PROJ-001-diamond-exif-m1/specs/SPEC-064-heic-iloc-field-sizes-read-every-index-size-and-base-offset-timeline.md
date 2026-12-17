# SPEC-064 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-064-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-16 (jysf + claude-opus-5-5): split from SPEC-062 at its design; jysf chose a small spec before SPEC-062
- [x] design — 2026-12-16 (claude-opus-5-5): measured on b2a9fdd with ExifTool 13.55: every iloc field size 0 to 15 for index, base, offset and length (64 files), plus 21 table rows (I1–I6, B1–B6, X1, O1, O2, L1); ExifTool reads any base or index size and uses the value only at 4 or 8; jysf chose "decode, read at least what ExifTool reads"; DEC-025 amendment and DEC-026 difference 11 proposed; DEC-026 accepted (SPEC-061 merged)
- [x] build — HANDOFF-167 (claude-sonnet-5-5): 2026-12-16, red 3eab59a7, green 981ff5d8; 2118 passed 0 SKIP, fuzz smoke 45,824 runs, 214 seeds, mutants M1 to M5 caught
- [ ] verify
- [ ] ship
