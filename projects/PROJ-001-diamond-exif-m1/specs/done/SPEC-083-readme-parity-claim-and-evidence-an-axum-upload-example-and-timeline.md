# SPEC-083 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-083-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-25 (claude-opus-5-5): STAGE-021's README item; jysf chose axum_upload.rs with axum and tokio as dev-dependencies, and a synthetic-only evidence statement
- [x] design — 2026-12-25 (claude-opus-5-5): scratch probe: axum 0.8.9 and tokio 1.55.0 build on 1.90 and pass the licence check (42 packages in the lock, windows-sys dev-only); docs/USAGE.md is the template's; ExifTool cannot witness a truncated JPEG, so the smokes use length and cmp; rule: the example, the extended smoke with 5 red proofs, the README parity and server sections, tests/readme_claims.rs with 6 red proofs
- [x] build — 2026-12-25 (claude-sonnet-5-5): red 6931b117, example 92d9cd76, smoke and README fe90a46f; CI run 51833953151 green; full suite 2510 passed on fe90a46f
- [x] verify — 2026-12-25 (claude-opus-5-5): punch list (HANDOFF-234), fixed in e7163cd8, approved at e7163cd8 (HANDOFF-235)
- [x] ship — 2026-12-25 (claude-opus-5-5)
