# SPEC-047 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-047-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-03 (claude-opus-5-5): STAGE-016 from the external review (baseline 46659be), finding #2; triage at 2536e9d
- [x] design — 2026-12-04 (claude-opus-5-5): measured at 1db2414 on macOS, 3,000 racing runs per case: directory swap 763 runs with an outside file, ancestor swap 178, per-file 0 (racer too slow; SPEC-016 measured 18/1,500). A prototype walking by the process working directory with device/inode checks gave 0/0/0 and byte-identical JSON over 5,602 files. jysf chose closing over narrowing. DEC-011 amendment 2026-12-04 (proposed); AC1 to AC8; mutant list of 10; HANDOFF-121
- [ ] build
- [ ] verify
- [ ] ship
