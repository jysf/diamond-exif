# SPEC-047 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-047-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-03 (claude-opus-5-5): STAGE-016 from the external review (baseline 46659be), finding #2; triage at 2536e9d
- [x] design — 2026-12-04 (claude-opus-5-5): measured at 1db2414 on macOS, 3,000 racing runs per case: directory swap 763 runs with an outside file, ancestor swap 178, per-file 0 (racer too slow; SPEC-016 measured 18/1,500). A prototype walking by the process working directory with device/inode checks gave 0/0/0 and byte-identical JSON over 5,602 files. jysf chose closing over narrowing. DEC-011 amendment 2026-12-04 (proposed); AC1 to AC8; mutant list of 10; HANDOFF-121
- [x] build — 2026-12-04: HANDOFF-121 (claude-sonnet-5-5; red d96c3f2, green 6c28096); punch-list rounds HANDOFF-123 (red 65800a7, green a89f098), HANDOFF-125 (red 700be75, green 9f1d775), HANDOFF-127 (red ad3caec, green c4d17de); orchestrator fix for HANDOFF-128 item 1 (red 04fd70a, green 5867afd), jysf's choice
- [x] verify — 2026-12-04: four rounds, all punch-list. HANDOFF-122 (1 M, 3 L: return by full path over the path limit, permission exception undocumented, unknown starting directory, AC3a assumed O_NOFOLLOW); HANDOFF-124 (2 L: starting directory gone mid-run, unsearchable); HANDOFF-126 (2 L: starting directory swapped after a walk, fixed; re-entry by path recorded as a DEC-011 limit); HANDOFF-128 (1 L, scoped: swap before any walk), fixed by the orchestrator, not re-verified; CI 28/28 at 5867afd
- [x] ship — 2026-12-04 (claude-opus-5-5): reflection; complexity_actual L; cost 1,470,568 tokens against 600,000; lesson design-must-tabulate-the-state-it-introduces
