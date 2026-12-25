# SPEC-084 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-084-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-25 (claude-opus-5-5): STAGE-021's 24 h fuzz item; jysf chose GitHub Actions chained chunks (as lut-rs), every target rerun after a library fix, and a dispatch on GitHub; the run and its record split out as SPEC-085
- [x] design — 2026-12-25 (claude-opus-5-5): read lut-rs's fuzz-long (5 x 17,280 s, 24 h 9 m, 330-min timeouts); repo public, so minutes free; 13 targets; rule: fuzz-long.yml calling a reusable fuzz-chunk.yml five times, scripts/fuzz-long.sh chunk/summary with 7 red proofs, ci_layout checks with 8 red proofs, trial-green and trial-crash branches, docs/fuzzing.md
- [ ] build
- [ ] verify
- [ ] ship
