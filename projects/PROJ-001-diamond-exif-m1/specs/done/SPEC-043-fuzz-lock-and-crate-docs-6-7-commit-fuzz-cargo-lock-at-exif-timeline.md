# SPEC-043 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-043-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-03 (claude-opus-5-5): STAGE-016 from the external review (baseline 46659be), findings #6 and #7; triage at 2536e9d
- [x] design — 2026-12-03 (claude-opus-5-5): measured: `cargo check --locked` on the fuzz graph fails, and the only lock change is `exif-core` 0.0.0 to 0.2.0-alpha.1; the lock is tracked, not gitignored (stale script comment); no gate reads it locked; full `cargo doc -D warnings` already passes; the crate introduction still says the audit does not read PNG or WebP. Scope: commit the lock, a layout check tying it to Cargo.toml, `--locked` in CI and `lint-fuzz`, `just doc` without `--lib`, the crate introduction; AC1 to AC6; HANDOFF-105
- [x] build — 2026-12-03 (claude-sonnet-5-5): HANDOFF-105, PR #82 (red 42c7bd3, green b591355); fix rounds HANDOFF-107 (L1-L3, PR #83, red dc681d4, green afaf06a) and HANDOFF-109 (punch items 1-2, red bf31079, green a7cbf5c)
- [x] verify — 2026-12-03 (claude-opus-5-5): HANDOFF-106 approved at 5b6c363 with L1-L3 (PR #82 merged d8c6ca1); HANDOFF-108 punch list (3 L) at ab92a0a; HANDOFF-110 approved at 91a8836 with R1-R5 accepted
- [x] ship — reflection, verify_rounds [approved, punch-list, approved], complexity_actual S, signal text-guards-over-config-invite-open-ended-mutant-rounds (watch), archived (2026-12-03, claude-opus-5-5)
