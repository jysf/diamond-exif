# SPEC-042 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-042-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-02 (claude-opus-5-5): STAGE-015 and this release spec; crates.io names free; `cargo package` dry run in a scratch copy (53 files, 275.3 KiB compressed, builds); six decisions for design (DEC-024)
- [x] design — 2026-12-03 (claude-opus-5-5): jysf chose 0.2.0-alpha.1, one tag for both channels, a local publish; DEC-024 proposed (amends DEC-016 item 2); `publish = ["crates-io"]` guarded by the layout test; three rustdoc warnings found (`cargo doc -D warnings` fails) and a `just doc` CI job added to scope; pre-flight filled with `[now]`/`[cut]` timing; AC1 to AC8; HANDOFF-100
- [x] build — 2026-12-03 (claude-sonnet-5-5, HANDOFF-100): Phase 1: version bump, metadata, guard change, CHANGELOG, release notes; CI-gated PR
- [x] build round 2 — 2026-12-03 (claude-sonnet-5-5, HANDOFF-102): the three punch-list fixes: PNG and WebP entries in the 0.2.0-alpha.1 CHANGELOG section; `[Unreleased]` and release headings matched by line, the publish line tied to `[package]`, each with a red-proof
- [x] build round 3 — 2026-12-03 (claude-sonnet-5-5, HANDOFF-104): the four wording fixes in the PNG and WebP CHANGELOG entries (`exif()` is the first block; `png-webp` is a new corpus; the PNG keyword list from the table; the first 16 Exif blocks are inventoried)
- [x] verify — 2026-12-03 round 1 (claude-opus-5-5, HANDOFF-101): punch list at 2c1d2dc: [M] the 0.2.0-alpha.1 changelog section has no entry for the PNG and WebP walk, read, audit and strip (SPEC-028 to 032, 034, 036 to 038; the gap was already in [Unreleased]); [L] the [Unreleased] check matches prose on line 5; [L] the publish line is not tied to [package]; round 2 (claude-opus-5-5, HANDOFF-103): the three fixes hold; punch list at a11345c, 4 [L] wording errors in the new PNG/WebP entries (the library `exif()` is the first block, not the oracle model; the png-webp corpus is not the third; the PNG keyword list; at most 16 Exif blocks are inventoried); round 3 (claude-opus-5-5, orchestrator check of the four wording fixes at cd00fee against `src/webp/metadata.rs:262`, `tests/support/inventory_corpus.rs:40`, `src/audit/category.rs:238` and `tests/audit_png_webp.rs:439`; notes extraction 15 non-blank lines): approved
- [x] ship — 2026-12-03 (claude-opus-5-5): prep-complete, cut-deferred; PR #78 for jysf to merge; complexity_actual M; 728,220 tokens over 5 metered sessions (build 156,786 + 144,814 + 90,773; verify 176,066 + 159,781) against 700,000; worst defect caught at verify (the release section omitted nine shipped specs); signal `specs-ship-without-changelog-entries` opened. Phase 2 (tag and `cargo publish`, DEC-024 item 3) is jysf's, after the merge
- [x] cut — 2026-12-03 (jysf; checks recorded by claude-opus-5-5): tag `v0.2.0-alpha.1` on `8dce1ce`, `release.yml` run 47143940260 green, checksums and `--version` OK, `exif-core 0.2.0-alpha.1` on crates.io, consumer smoke from the index OK; docs.rs queued at record time
