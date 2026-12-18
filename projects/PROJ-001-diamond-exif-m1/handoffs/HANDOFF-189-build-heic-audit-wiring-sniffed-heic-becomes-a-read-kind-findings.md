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
  id: HANDOFF-189
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-18
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-063

project:
  id: PROJ-001
  stage: STAGE-020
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
  tokens_total: 161203         # the orchestrator records it (handoff Return Criteria 1)
  estimated_usd: null
  duration_minutes: 21
  branch: chore/spec-063-heic-audit-wiring
  pr: 111
  completed_at: 2026-12-18
  notes: "Orchestrator recorded tokens_total 161,203 and duration 21 min (1,231,580 ms rounded up) from the final task-notification usage. P1 red is a text check on the model arm; heic-xmp-cut-to-40 and heic-xmp-garbage reasons worded from live ExifTool (Empty XMP)."
  synced_at: 2026-12-18
---

# HANDOFF-189: HEIC audit wiring, verify round 1 punch list (SPEC-063) (build, fix round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands the verify round 1 punch list of SPEC-063 to `claude-sonnet-5-5` (implementer). The code is otherwise approved: every gate, 2,292 tests with 0 `SKIP`, the live oracle and both fuzz smokes are green. Fix exactly the items below, red then green, and nothing else.

- **PR #111**, branch `chore/spec-063-heic-audit-wiring`. Work at the tip (the verify handback `1a53a6d3` and the cost record on top).
- Read first: `AGENTS.md`; the verify handoff HANDOFF-188's `## Handback` (the punch list with its evidence); the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-063-*findings.md`.
- The spec and DEC wording item (P3) is the architect's, done at ship. Do not edit the spec body or the DEC.

## P1 (S): the `audit_render` fuzz model must not call the code under test

`fuzz/shared/render_invariants.rs:358-382`, the `"Heic"` arm. The expected region items (and their payloads) come from `exif_core::audit::audit(data).items()` at line 378, which is the audit under test. A wrong carrier payload, or a missing or extra region item, would pass. The PNG and WebP arms (around line 352) build theirs from the independent model, `rederive(data).items`.

Fix: build the HEIC region entries from the model, never from `exif_core::audit`.
- An Xmp or Icc region: `None` (as now).
- A counted box (Carrier): its payload prefix, at most 65 bytes, found from the reader's data the same way `derive_heic` in `fuzz/shared/audit_invariants.rs` (line 958 on) already finds its length: the walked box's `payload()` when the `UnreadMetadataBox` offset matches a walked box, otherwise read from the box header at that offset in `data` (mind the 64-bit `largesize` form and a payload that runs past the end; mirror what `derive_heic` does, do not invent a second rule). If `rederive(data).items` already carries these values in order, using it is the preferred fix; check before writing new code.
- The region items must come out in the same order the audit emits them.
- **Red first:** add a plant test in `tests/fuzz_layout.rs`, next to the existing SPEC-063 red-proofs and in their style, that shows the model catches a carrier value shifted by one byte (and, if cheap, a missing region item). It must fail against the current line 378 code path in the sense the file's other plant tests use (read how they are built before writing it), and pass after the fix. Commit red, then green.
- Then run `just fuzz-smoke audit_render` (60 s, must exit 0) and `just lint-fuzz` (`fuzz/Cargo.lock` must stay unchanged).

## P2 (S): wrong pin reasons in `tests/audit_heic_oracle.rs`

Text only, no logic change:
1. Line 238: the reason cites `question heic-quicktime-boxes-counted-not-read`, which does not exist in `guidance/questions.yaml`. Cite `heic-quicktime-exif-outside-items` (confirm that id exists there first; if the reason fits a different existing id better, use that and say why).
2. Lines 316, 376, 381 (the `heic-file-sips-exif-xmp` reason and the two that copy it): the packet is valid, since ExifTool prints `XMP-dc:Creator` and `XMPToolkit` from it; it only has no `CreatorTool`. Drop "located, not valid" and say that.
3. Line 351 (`heic-moov-trak-udta-rmkn`): ExifTool does print `Composite:GPSPosition`; it lacks only the `GPSLatitude`/`GPSLongitude` selectors the test reads. Say that instead of "no Composite GPS".
Check each new sentence against a real `exiftool -a -G1 -s` run on the fixture (dump it from `tests/support/oracle_heic.rs` fixtures as the earlier work did).

## Two nits (fix, S)
- `tests/report_render.rs:307` comment says the split item's tags have no value, but nothing asserts it. Either assert it (in the JSON render, every item of that file has no value field or a null one, whichever the renderer emits) or reword the comment to what is asserted.
- `tests/audit_heic.rs:289-292` comment says the walker does not record `CMT2`/`CMT4` box by box and places them "at the uuid that holds it". The verifier found the reader counts the `uuid` itself for `CMT2`/`CMT4` (so the item's offset is the `uuid`'s), while `CMT1` finds its enclosing `uuid` by walking up. Reword to match the code.

## Gates before handing back
`just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` (pass count, 0 `SKIP`), `just mutation-oracle`, `just fuzz-smoke audit_render`, `just validate`, `just cost-audit`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, every call under `alarm 30`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` with absolute paths; scratch under `/private/tmp/claude-501/spec063-fix1/`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.
- Commit messages end `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables
Red and green commits for P1; one commit for P2 and the nits; the handback filled; everything pushed.

## Out of Scope
Spec and DEC wording (P3, the architect's). Any other change to `src/`, the audit, the reader, records or seeds.

## Return Criteria — how to hand back
1. Fill the `handback:` front matter: `status`, `agent`, `basis: agent-result`, `branch`, `pr: 111`, `completed_at`, and `tokens_total: null` with a note that the orchestrator records it.
2. Fill the `## Handback` section: each item, its commit, the red failure output for P1, the gate results.
3. Set both statuses → `completed`; run `just advance-cycle SPEC-063 verify`.
4. Commit and push.
5. Reply with a summary per item and the gate results.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-063-heic-audit-wiring` / PR #111
- **Completed at:** 2026-12-18
- **All acceptance criteria met?** yes (fix round 1: P1, P2 and both nits)

**P1** (red `a2e3dc6c`, green `89a4efc2`). `payloads` in `fuzz/shared/render_invariants.rs`, `"Heic"` arm, no longer calls `exif_core::audit::audit`. The region entries come from `rederive(data).items` (`Region` items in order). A `Carrier` takes its payload prefix (at most 65 bytes) from the reader's data as `derive_heic` finds its length: the walked box's `payload()` when a box offset equals the `UnreadMetadataBox` offset, else read from the header at that offset (32-bit size, 0 to the end, 1 the 64-bit `largesize`, clipped to the data; new helper `heic_payload_at`). Carriers are sorted by offset (stable, as `push_located` does) and consumed in the order the model lists its `Carrier` items. An `Xmp` or `Icc` region is `None`. `rederive` items carry only a length, so new code was needed for the payload.
Test `render_model_heic_regions_come_from_the_model_not_the_audit` (`tests/fuzz_layout.rs`): the arm's text must name no call into the audit; on every HEIC seed the model's region entries equal the audit's item values (carrier payloads and `None`); a carrier value shifted by one byte, and a missing entry, each differ from the model's.
Red failure (at the red commit, against the old arm):
```
thread 'render_model_heic_regions_come_from_the_model_not_the_audit' panicked at tests/fuzz_layout.rs:10279:5:
the HEIC arm of `payloads` calls the audit it is the model of
```
Limit worth knowing: the red is a text check on the arm. A behavioral red would need a faulty audit (the probe), and an audit that is right gives the same values by either route. The behavioral part guards the model against the audit, green now. Note also that `expected_value` in the render guards ignores a Region's payload, so the carrier values are not yet read by a guard, only the entry count and order are (as for PNG and WebP).

**P2** (`51659a6d`, with the nits). Text only in `tests/audit_heic_oracle.rs`:
1. `heic-canon-cmt4-only` now cites `heic-quicktime-exif-outside-items` (exists, `guidance/questions.yaml:2187`; it is the Canon `uuid` CMT question).
2. `heic-file-sips-exif-xmp`: "located, not valid" dropped; says the packet parses (live `exiftool -a -G1 -s` prints `XMP-dc:Creator`, `XMP-x:XMPToolkit`) and has no `CreatorTool`, a selector gap. Deviation: the two copies (`heic-xmp-cut-to-40`, `heic-xmp-garbage`) are not the same case. ExifTool run live on both prints `Warning: [minor] Empty XMP` and no XMP tag, so "the packet parses and has no CreatorTool" is false for them. Their reason now says that and that the audit locates the non-empty item and never parses it.
3. `heic-moov-trak-udta-rmkn`: says ExifTool prints `Composite:GPSPosition` (and `Track1:GPS*`) but no `Composite:GPSLatitude`/`GPSLongitude` selector (checked live).

**Nits.** `tests/report_render.rs`: reworded to what is asserted, pointing at `a_joined_exif_block_has_its_tags_and_no_values` for the values. `tests/audit_heic.rs`: reworded; the reader counts the `uuid` itself for `CMT2`/`CMT4` (offset and segment are the `uuid`'s; the `cmt2-only` fixture's two items are one `uuid` counted twice), and finds `CMT1`'s enclosing `uuid` by walking up.

### Gates (all at the tip)

- `just lint`, `just lint-fuzz` (`fuzz/Cargo.lock` md5 unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just mutation-oracle` (47 passed), `just validate`, `just cost-audit`: each exit 0.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 2,293 passed, 0 failed, 34 ignored, 0 `SKIP`.
- `just fuzz-smoke audit_render`: exit 0, 22,399 runs in 61 s.

### Cost self-report

- **Tokens (total):** null; the orchestrator records it (handoff Return Criteria 1)
- **Estimated USD:** null
- **Duration (minutes):** not measured
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** the xmp-cut and xmp-garbage pin reasons differ from the sips one (above).
- **Follow-up work identified:** a render guard that compares a Carrier's payload would give P1's carrier values a reader.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Which seed names the fixtures map to: the oracle fixtures are built in `tests/support/oracle_heic.rs`, not in the seed directories, so I dumped them with a throw-away test (not committed).

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That `expected_value` ignores region payloads, which bounds what the P1 red can show.

3. **If you did this task again, what would you do differently?**
   — Read `expected_value` first and say in the handoff what the P1 red could and could not prove.
