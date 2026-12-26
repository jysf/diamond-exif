# SPEC-084 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-084-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-25 (claude-opus-5-5): STAGE-021's 24 h fuzz item; jysf chose GitHub Actions chained chunks (as lut-rs), every target rerun after a library fix, and a dispatch on GitHub; the run and its record split out as SPEC-085
- [x] design — 2026-12-25 (claude-opus-5-5): read lut-rs's fuzz-long (5 x 17,280 s, 24 h 9 m, 330-min timeouts); repo public, so minutes free; 13 targets; rule: fuzz-long.yml calling a reusable fuzz-chunk.yml five times, scripts/fuzz-long.sh chunk/summary with 7 red proofs, ci_layout checks with 8 red proofs, trial-green and trial-crash branches, docs/fuzzing.md
- [x] build — 2026-12-25 (claude-sonnet-5-5): red a8061ce6, build 425edb3a; fuzz-long.yml + fuzz-chunk.yml, scripts/fuzz-long.sh (7 red proofs), ci_layout (8 red proofs); trial-green run 51856777803 (13 clean) and trial-crash run 51858587823 (tiff_ifd CRASH) shown, branches deleted; PR CI 51856727579 green; suite 2523 passed
- [x] verify — 2026-12-25 (claude-opus-5-5): punch list (HANDOFF-237), fixed in aaeeaf2e, approved at 0ed0bb06 (HANDOFF-238)
- [x] ship — 2026-12-25 (claude-opus-5-5)
