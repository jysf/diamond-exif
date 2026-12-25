# SPEC-082 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-082-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-25 (claude-opus-5-5): STAGE-021's CI item; jysf chose macOS with the oracle and Windows without, a pinned stable, a smoke of the existing examples, and native Windows paths
- [x] design — 2026-12-25 (claude-opus-5-5): probe PR #129 measured macOS (2483 passed, 29 min) and Windows (long paths, CRLF, 5 warnings, 15 failures by cause); DEC-028 drafted; rule: .gitattributes, RUST_STABLE, test-macos and test-windows, sys-crates and example-smoke scripts, tests/ci_layout.rs with 9 red proofs
- [x] build
- [x] verify — 2026-12-25 (claude-opus-5-5): approved at 8fa0bca8
- [x] ship — 2026-12-25 (claude-opus-5-5)
