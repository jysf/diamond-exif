# SPEC-064 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-064-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-16 (jysf + claude-opus-5-5): split from SPEC-062 at its design; jysf chose a small spec before SPEC-062
- [x] design — 2026-12-16 (claude-opus-5-5): measured on b2a9fdd with ExifTool 13.55: every iloc field size 0 to 15 for index, base, offset and length (64 files), plus 21 table rows (I1–I6, B1–B6, X1, O1, O2, L1); ExifTool reads any base or index size and uses the value only at 4 or 8; jysf chose "decode, read at least what ExifTool reads"; DEC-025 amendment and DEC-026 difference 11 proposed; DEC-026 accepted (SPEC-061 merged)
- [x] build — HANDOFF-167 (claude-sonnet-5-5): 2026-12-16, red 3eab59a7, green 981ff5d8; 2118 passed 0 SKIP, fuzz smoke 45,824 runs, 214 seeds, mutants M1 to M5 caught
- [x] verify — HANDOFF-168 (claude-opus-5-5): ⚠ PUNCH LIST at 8937324 (handback 78a70f4); P1 (L, design): a non-zero base at a nonstandard size with absolute extents read by ExifTool, missed by the decoded base, uncounted (99 of 111 files); P2 (S): judge stderr tolerance on every row; 2,736-file grid otherwise exact; jysf chose to mirror ExifTool for the base
- [x] build (fix round 1) — HANDOFF-169 (claude-sonnet-5-5): 2026-12-16, red 29b583ee, green 21b7df1f; P1 base of a nonstandard size taken as 0 (FB7, FB8 added, FB2 to FB4 Agree, difference 11 withdrawn), P2 stderr tolerance only on FO1, doc nit
- [x] verify (round 2) — HANDOFF-170 (claude-opus-5-5): ⚠ PUNCH LIST at 47d51f1 (handback b7fe145); P1 closed: 7,947 files, none reads less or more than live ExifTool; P2-a (S): the judge's stderr flag untested through record_text
- [x] build (fix round 2) — HANDOFF-171 (claude-sonnet-5-5): 2026-12-16, red 9cd514d6, green b88aae45; P2-a record_text row flag tested (W3b caught); 2123 passed 0 SKIP
- [x] verify (round 3, narrow) — HANDOFF-172 (claude-opus-5-5): ✅ APPROVED at eaea06c (handback d493460); P2-a closed, W3b caught, 2,123 passed 0 SKIP, 29/29 checks
- [x] ship — 2026-12-16 (claude-opus-5-5): complexity S → L, 1,028,349 tokens over 6 metered sessions; DEC-025 and DEC-026 amendments accepted on merge
