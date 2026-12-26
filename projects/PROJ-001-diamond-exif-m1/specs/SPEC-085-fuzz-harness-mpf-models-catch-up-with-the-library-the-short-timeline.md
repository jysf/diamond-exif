# SPEC-085 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-085-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-26 (claude-opus-5-5): the first 24 h run (51912806225) crashed rewrite_jpeg (chunk 1) and jpeg_segments (chunk 2); both reproduced locally and traced to stale harness models; jysf chose one spec for both
- [x] design — 2026-12-26 (claude-opus-5-5): jpeg_segments: MPF next word 0 bytes short, read since SPEC-066, harness wants 4; rewrite_jpeg: scrub (873,102) inside kept image 835..981, library refuses at verify.rs:825 mpf_fields, harness has no excuse; rule: two harness fixes, fuzz/regressions/ replayed in fuzz_layout, src/ unchanged
- [ ] build
- [ ] verify
- [ ] ship
