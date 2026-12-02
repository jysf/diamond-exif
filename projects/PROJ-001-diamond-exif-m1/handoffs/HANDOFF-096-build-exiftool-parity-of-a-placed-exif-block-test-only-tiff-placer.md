---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-096
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-11-28
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-026

project:
  id: PROJ-001
  stage: STAGE-007
repo:
  id: diamond-exif

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed
  agent: claude-sonnet-5-5
  verdict: null
  basis: agent-result
  tokens_total: 396244
  estimated_usd: null
  duration_minutes: 27
  branch: feat/spec-026-exif-block-parity
  pr: https://github.com/jysf/diamond-exif/pull/74
  completed_at: 2026-12-01
  notes: "Parts A and B, one subagent each (claude-sonnet-5-5). tokens_total and duration are the sums of the harness subagent results, filled by the orchestrator: A 194,717 tokens / 47 tool calls / 592 s; B 201,527 tokens / 64 tool calls / 1,019 s. The orchestrator's own change (d5e3be7, shared-2k-x1000 left out of the records after jysf answered exif-block-records-over-size-limit) is main-loop work, counted in STAGE-007's orchestration cost."
  synced_at: 2026-12-01
---

# HANDOFF-096: ExifTool parity of a placed Exif block: test-only TIFF placer

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-026 to `claude-sonnet-5-5` (implementer) for the **build** cycle. There are **two parts, one agent each**. The prompt that starts you names your part. Run only that part, then stop at its commit.

| Part | Acceptance criteria | Ends with |
|---|---|---|
| A | AC1, AC2, AC3, AC4, AC6, AC9: the shared judge, `-u`, same-order `order_shapes()`, the `precedence` pin, the record format, the recorder, the records, replay, the comparator red-proofs, the coverage asserts, the CI check widened | red live test committed first (`precedence` and `every-type` visible), then green; records committed; `just test` green; pushed |
| B | AC5, AC7, AC8, AC10: live re-record, byte-corruption red-proofs, the probe block mode and the shared-fault red-proof, docs, every gate | every gate in AC10 green; PR opened |

The design is done, and the spec's *Design measurements* are normative.
- **If a number differs:** if the code or ExifTool contradicts them (a number does not reproduce, a new difference appears on clean code, or the mutant does not turn the judge red), add a question to `guidance/questions.yaml`, stop, and report it.
- **No library changes:** do not change `src/` to make a test pass. This spec changes no library code.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §11, §12, §13 and §15 ("During build"), and its oracle paragraphs (SPEC-005, SPEC-008).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-026-*.md`.** This is the source of truth: Context, *Design measurements*, Outputs (the record format and the recorded set), AC1 to AC10, Failing Tests and Notes.
4. `decisions/DEC-014-*.md`, amendment of 2026-11-27, item 2 (type 0 in entry 0 drops the IFD silently: the `precedence` pin). Also read `decisions/DEC-015-*.md` and `decisions/DEC-023-*.md`.
5. `tests/exif_block_live.rs` in full (the judge you move), `tests/support/exif_block_place.rs` and `tests/support/exif_block_shapes.rs` (`grid`, `order_shapes`, the `precedence` and `every-type` shapes).
6. The record patterns: `tests/strip_tiff_oracle.rs`, `tests/support/tiff_records.rs`, `tests/strip_png_webp_oracle.rs` and `tests/support/i3_records.rs` (`fnv1a64`, `# output:`). Also `examples/oracle_record.rs` and the `oracle-records` job in `.github/workflows/ci.yml`.
7. The red-proof apparatus: `tests/support/probe.rs` and `tests/mutation_oracle.rs`.

### Decisions that apply

- `DEC-014` + amendment 2026-11-27 item 2: the `precedence` difference is accepted behaviour, so pin it. Do not "fix" it.
- `DEC-015`: the placer's contract. `exif_block_place.rs` is unchanged.
- `DEC-023`: never `-m`; records use FNV-1a 64 written out (no dependency).
- `DEC-005`: the next-word is never followed, so the existing shapes stay as they are.

### Constraints that apply

- `oracle-must-be-shown-red`: AC6, AC7 and AC8 are this spec's reason to exist. Each red-proof runs its control first.
- `test-before-implementation`: commit each test red before its code, and give the SHAs in the handback.
- `exiftool-never-linked`: ExifTool is run, never read.
- `no-new-top-level-deps-without-decision`: none, dev ones included.
- Loud skips: without ExifTool, a live test prints `SKIP <test> — exiftool not on PATH` (em dash) and passes, unless `DIAMOND_EXIF_REQUIRE_ORACLE=1`.

### Hazards measured at design (do not rediscover them)

- **Use separate target directories for staged copies.** At design, two staged crates built into one `CARGO_TARGET_DIR` gave the second run the first one's binary. The clean run looked like the faulty one until each copy got its own target. `probe.rs` already sets its own target directory per staging; keep a control and a mutant from sharing one.
- **ExifTool hangs or recurses:**
  - on 0x014A whose value is not a real IFD;
  - on SubIFD cycles (`ok-subifd-loop`, `two-hop-cycle`; `SOURCE_NOT_RUN` holds one);
  - on `fuzz/seeds/tiff_ifd/two-hop-cycle`, which reached about 9 GB in 5 s.

  Never give it any of these. Every run has a limit (`tools::run_tool_with_limit`; macOS has no `timeout`, so use `perl -e 'alarm N; exec @ARGV' --` by hand).
- **Without `-u`, ExifTool hides unnamed tags.** Every `every-type` entry is 0xF1xx or 0xF2xx, so the fault in AC8 shows only with `-u`.
- **The measured numbers to reproduce** (same order, all 976 shapes, `-u`):
  - 1,952 placed files compared, 1,660 with an entry.
  - On clean code: 4 failures, all `precedence` (le and be, b8 and b1000), placed-only UserComment 0x9286 and DeviceSettingDescription 0xA40B.
  - On the DOUBLE-is-4 mutant: those 4 plus `every-type` le and be at both bases, on 0xF20C in ExifIFD, GPS and InteropIFD.
  - Cross order with `-u` passes on clean code.
- **A full `just oracle-record` at 9006d6c changed no committed record.** If yours changes any existing record, that is drift: stop and report it.
- **CI's records check names four directories by hand** and misses `exiftool-strip-png` and `exiftool-strip-webp` (AC3). Widen it to `tests/oracle-fixtures/`.

### Prior related work

- **SPEC-025 (PR #71) and SPEC-041 (PR #73):** the block, its self-check, the live tests, the sweeps.
  - Their verify rounds found design probes that varied too little, and judges that filtered the oracle's output.
  - Signal `oracle-probe-filters-hide-differences` is about exactly that. This spec's missing `-u` is its third instance.
- **SPEC-039:** replay that recomputes bytes and checks digests; comparators red-proofed against records edited in memory.
- **SPEC-008:** staged mutant crates, control first.

## Expected Deliverables

- Code, tests and records implementing SPEC-026's AC1 to AC10 (your part's share).
- **Branch and PR:**
  - Part A commits on `feat/spec-026-exif-block-parity` and pushes.
  - Part B continues on the same branch and opens the PR against `main`.
  - The PR description names HANDOFF-096, SPEC-026, STAGE-007 and PROJ-001, and any question ids you added.
- **In the handback:**
  - the red-then-green SHAs;
  - the record count and directory size;
  - every number the live tests reproduced;
  - the per-pair section counts from AC4;
  - the AC8 control and mutant results;
  - any deviation.

## Out of Scope

- Any change under `src/`. A library fault found here is reported, not fixed.
- The per-row table shapes and the sweeps as records, and `-T -n -s3` selector records.
- The SPEC-025 self-check gap at planned positions (a STAGE-007 backlog item).
- Policy presets (SPEC-027) and release work.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block above AND the `## Handback` section below.** Leave `tokens_total` null: the delegated run cannot see its own spend, so the orchestrator records the harness figure. Say so in `notes`.

**On success:**
1. Fill the `handback:` front-matter, with `tokens_total: null` and a note.
2. Fill the `## Handback` section. The reflection is part of it.
3. Set `handoff.status` → `completed` and `handback.status` → `completed`. This is Part B's job; Part A sets neither and reports in its final message instead.
4. Part B opens the PR.

**If you cannot complete the task:**
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected` and `handback.status` → `blocked`.
3. Set the spec's `task.blocked: true`, and add a question to `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `feat/spec-026-exif-block-parity`; PR against `main` (URL in the final report and the PR itself).
- **Completed at:** 2026-12-01
- **All acceptance criteria met?** yes for Part B (AC5, AC7, AC8, AC10); Part A's are reported by Part A.
- **Red then green (Part B):** red `ded9c33` (AC8 fails on a `run_probe_block` stub; AC5 and AC7 are verifications of existing machinery and pass at once), green `8ec210e`, docs and handback after it.
- **AC5:** `exif_block_records_reproduce_live` re-recorded 608 records with ExifTool 13.55: 0 differ (records 798,805 bytes, 2,496 KB on disk).
- **AC7** (`sample/le`, base 8, control first, each red): flipped low byte of the first out-of-line RATIONAL (ExposureTime 0.004 read as 0); IFD0's 0x8769 moved by +2 (Exif and Interop entries vanish, only GPS read); GPS entry count lowered by one (GPSProcessingMethod missing).
- **AC8:** `every-type/le` and `/be` at base 8: control file equals the repo library's, judge passes; mutant (DOUBLE sized 4) `write` succeeds, judge fails, and 0xF20C differs in the ExifIFD, GPS and InteropIFD groups.
- **Live runs:** `exif_block_live` same order 976 shapes, 1,952 files, 1,660 with an entry; cross order 1,656. Full `cargo test` with `DIAMOND_EXIF_REQUIRE_ORACLE=1`: 1,678 passed, 0 failed, no SKIP.
- **Gates (1.90.0):** `just test`, `just lint`, `just mutation-oracle` (67+42+43), `just validate` green; `cargo +stable clippy --all-targets -- -D warnings` (rustc 1.100.1) clean. No change under `src/`, no dependency.

### Cost self-report

- **Tokens (total):** null. The delegated run cannot see its own spend; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** not measured
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - The red commit stubs `run_probe_block` (returns an error) so AC8 fails at run time instead of at compile time.
  - AC8's "naming 0xF20C" is checked by comparing the two ExifTool readings per group, because the judge's message prints both whole lists and would contain 0xF20C either way.
  - The `probe.rs` unit tests now also run inside the `exif_block_oracle` binary (it includes `probe.rs`).
- **Follow-up work identified:** none new.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the design. Long gates are slow to wait on from a delegated run; the harness moves a foreground command to the background after 180 s.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The judge's failure message prints the whole source and placed lists, so "fails naming X" cannot be checked by searching the message; the spec could say to compare the readings.

3. **If you did this task again, what would you do differently?**
   — Write the AC8 test and the probe mode together and commit the red with a compiling stub from the start, as done here, and run the full REQUIRE_ORACLE suite once in the foreground rather than polling.
