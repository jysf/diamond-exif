# SPEC-045 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-045-<cycle>.md`.

## Instructions

- [x] frame — 2026-12-03 (claude-opus-5-5): STAGE-016 from the external review (baseline 46659be), finding #4; triage at 2536e9d
- [x] design — 2026-12-03 (claude-opus-5-5): measured at 35ca294 with the input built in place: a PNG or WebP strip peaks at 4.04× the input in release (50 MiB: 211.7 MB), 4.05× in debug; a borrowed-comparison prototype in a scratch tree peaks at 2.04× (106.8 MB), so the two `fixed` closures are the whole excess. VP8X mask rule already right; no verify_webp unit tests exist. Design: borrowed comparisons in check (c), a self-spawning /usr/bin/time memory test (≤ 2.5×), six verify_webp guard tests shown red against planted faults; AC1 to AC6; HANDOFF-113
- [x] build — 2026-12-03 (claude-sonnet-5-5): HANDOFF-113, PR #85 (red 2a0b863, green 7c0db97); release 50 MiB peak 211.7 → 106.8 MB (4.04× → 2.04×) for PNG and WebP; debug 4.10× → 2.09×; digests unchanged
- [x] verify — 2026-12-03 (claude-opus-5-5): HANDOFF-114 punch list at bd48a8a (1 M: the PNG length-check mutant survives every test; 1 L: no verify_webp unit test catches an input-side flag mask), relation unchanged over every seed and about 52M VP8X pairs; HANDOFF-115 build (claude-sonnet-5-5, tests e86675d); HANDOFF-116 approved at 085bd7d, 28/28 CI
- [x] ship — reflection, verify_rounds [punch-list, approved], complexity_actual S, archived (2026-12-03, claude-opus-5-5)
