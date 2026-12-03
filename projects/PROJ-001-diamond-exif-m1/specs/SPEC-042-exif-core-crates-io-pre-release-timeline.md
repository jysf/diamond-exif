# SPEC-042 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-042-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-02 (claude-opus-5-5): STAGE-015 and this release spec; crates.io names free; `cargo package` dry run in a scratch copy (53 files, 275.3 KiB compressed, builds); six decisions for design (DEC-024)
- [ ] design — DEC-024 (version, one tag or two channels, publish path, the `publish = false` guard, metadata, the pre-release promise); pre-flight commands filled; jysf decides the version
- [ ] build — Phase 1: version bump, metadata, guard change, CHANGELOG, release notes; CI-gated PR
- [ ] verify
- [ ] ship — prep-complete; Phase 2 (tag and `cargo publish`) is jysf's, after the Phase 1 PR merges
