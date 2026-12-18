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
  id: HANDOFF-190
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: chore/spec-063-heic-audit-wiring
  pr: 111
  completed_at: 2026-12-18         # YYYY-MM-DD
  notes: "tokens_total null: the verifier subagent has no usage counter; the orchestrator records it from the harness report. Approved at 0e8021d9 (the code tip; this handback commit is docs only)."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-190: HEIC audit wiring, sniffed HEIC becomes a read kind with findings (SPEC-063) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-063 to an independent `claude-opus-5-5` (verifier) for **verify round 2**. You did not design, build or verify it before. Check every claim against git and disk yourself. You make no code changes, and you return exactly one verdict.

- **PR #111**, branch `chore/spec-063-heic-audit-wiring`. Round 1 verified `538e71ee` and returned a punch list (HANDOFF-188's `## Handback`). The fix round (HANDOFF-189): P1 red `a2e3dc6c`, green `89a4efc2`; P2 and nits `51659a6d`; handback `c32b588c`; the cost record on top.
- Read first: `AGENTS.md`; the spec (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-063-*findings.md`); HANDOFF-188's handback (the punch list and its evidence); HANDOFF-189 and its handback.
- **P3 (spec AC8/AC9 wording, DEC-020 clause 6) is deliberately not fixed yet**: the architect does it at ship. Do not punch it again; do confirm the three wording changes HANDOFF-188 lists are still the right ones.

## What to check

1. **P1, the `audit_render` model.** `fuzz/shared/render_invariants.rs`, the `"Heic"` arm of `payloads` and the new `heic_payload_at`:
   - No call into `exif_core::audit` (or anything that reaches it) remains on the model side.
   - The carrier payload prefix and the order of region entries are derived independently and match the audit on every HEIC seed; `heic_payload_at` handles 32-bit size, size 0 (to end) and 64-bit `largesize`, clipped, without panicking on a truncated header, and it agrees with how `derive_heic` in `fuzz/shared/audit_invariants.rs` finds a box's length.
   - The builder says the P1 red is a **text check** on the arm (it must name no audit call), because a correct audit gives the same values either way, and that `expected_value` ignores a Region's payload, so no guard reads carrier values, only the entry count and order. Rule on this: does the renderer emit a value for a region item at all (text/JSON/CSV)? If it does not, the region payloads only matter for index alignment, and count/order is the whole guard; if it does, a wrong carrier value would still pass and that is a punch item. Show the evidence: in a scratch copy, make the audit emit a carrier with a payload shifted by one byte, or drop one region item, and run the `audit_render` model (the test harness `tests/fuzz_layout.rs` uses, or a direct call) to see whether it goes red. Revert.
   - The new test `render_model_heic_regions_come_from_the_model_not_the_audit` asserts what its name says; its behavioural parts would fail on a real fault.
   - `just fuzz-smoke audit_render` (60 s) exits 0.
2. **P2.** In `tests/audit_heic_oracle.rs`, each changed reason is true. Run `exiftool -a -G1 -s` on `heic-canon-cmt4-only`, `heic-file-sips-exif-xmp`, `heic-xmp-cut-to-40`, `heic-xmp-garbage` and `heic-moov-trak-udta-rmkn` (dump them from `tests/support/oracle_heic.rs`), and check the cited question id exists in `guidance/questions.yaml`. The builder deviated for `heic-xmp-cut-to-40` and `heic-xmp-garbage` (ExifTool prints `Warning: [minor] Empty XMP` there); confirm that wording.
3. **Nits.** The `tests/report_render.rs` comment matches what is asserted; the `tests/audit_heic.rs` `CMT1`/`CMT2`/`CMT4` comment matches the code.
4. **Nothing else moved.** `git diff --stat 1a53a6d3..HEAD` touches only `fuzz/shared/render_invariants.rs`, `tests/fuzz_layout.rs`, `tests/audit_heic_oracle.rs`, `tests/report_render.rs`, `tests/audit_heic.rs` and the project docs; no `src/`, records, seeds or `fuzz/Cargo.lock`.
5. **Gates at the tip:** `just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just mutation-oracle`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`), `just fuzz-smoke audit`, `just fuzz-smoke audit_render`, `just validate`, `just cost-audit`, `gh pr checks 111`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, every call under `alarm 30`.
- Scratch under `/private/tmp/claude-501/spec063-verify2/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Evidence per check and the P1 ruling in this file's `## Handback`.

## Out of Scope

P3 wording (the architect's, at ship). The spec's Non-Goals. Anything round 1 approved and the fix round did not touch. Making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `verdict`, `basis: agent-result`, `branch`, `pr: 111`, `completed_at`, and `tokens_total: null` with a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch (message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`) and push.
5. Reply with the verdict and the evidence for each check.

---

## Handback

### Execution notes

- **Branch / PR:** `chore/spec-063-heic-audit-wiring` / PR #111. Verified at `0e8021d9` in a clean clone (`/private/tmp/claude-501/spec063-verify2/repo`, own `CARGO_TARGET_DIR`), RUSTUP_TOOLCHAIN=1.90.0, ExifTool 13.55.
- **Completed at:** 2026-12-18
- **All acceptance criteria met?** Yes. P1, P2 and both nits are fixed. P3 (spec AC8/AC9 and DEC-020 clause 6 wording) is still open by design, for the architect at ship.
- **For `verify`:** ✅ **APPROVED at `0e8021d9`**. Three optional nits follow. None blocks.

#### P1 ruling: the `audit_render` model

- **No audit call remains on the model side.** The `"Heic"` arm of `payloads` (`fuzz/shared/render_invariants.rs:384-430`) reads only these:
  - `heic::metadata::read_with`: its Exif blocks, `heic_issues()` and `heic().boxes()`;
  - `heic_payload_at`;
  - `rederive(data).items`, which is the model.
  It calls nothing in `exif_core::audit`.
- **The new test is red against the old arm.** I put the `1a53a6d3` version of `render_invariants.rs` back in the clone and ran `render_model_heic_regions_come_from_the_model_not_the_audit`. It failed with "the HEIC arm of `payloads` calls the audit it is the model of". I then restored the file.
- **`heic_payload_at` (lines 307-326) agrees with `derive_heic`'s length rule** (`fuzz/shared/audit_invariants.rs:1035-1053`) in every case, checked line by line:

  | Size field | `derive_heic` length | `heic_payload_at` slice |
  |---|---|---|
  | 0 | `len-8` | `8..len` |
  | 1 | `min(large,len)-16` | `16..min(large,len)` |
  | n | `min(n,len)-8` | `8..min(n,len)` |

  - All indexing goes through `get`, and the 4- and 8-byte slices are indexed only after `get` has returned them. A truncated header, n < 8, or a `largesize` < 16 gives an empty slice, never a panic.
  - The walked-box case uses `b.payload()`, the same as the model.
- **Order.** The carriers are sorted by offset (a stable sort). They are consumed in the order of the model's `Carrier` items, and `push_located` sorts by offset stably too (`audit_invariants.rs:545`), so the two orders agree.
- **Ruling on what the region payloads guard: the builder is right, and it is not a punch item.**
  - The renderer never emits a value for a region item. `report::excerpt` (`src/report/mod.rs:489-501`) returns `None` for anything that is not an `ItemKind::Tag`, and it is the only reader of `item.value()` in `src/report`. So text, JSON and CSV carry no carrier value.
  - On the model side, `expected_value` (`render_invariants.rs:999-1011`) returns `None` for a `Region` before it reads `payloads`, and `value_matches` then requires a null value.
  - The region tail of `payloads` is therefore never read by any guard. Count and order are the whole guard, and they come from `rederive`.
  - A wrong carrier value cannot reach a report, so the render model cannot see it and does not need to.
- **Probe results.** I added a temporary probe test to the clone and planted two faults in `audit_heic`. All of it is reverted, and the clone is clean.
  - **A1:** the carrier value is the same length but its window is shifted one byte later.
    - Render guards: green on all 225 HEIC seeds (as the ruling predicts).
    - The `audit` fuzz model: green (it checks `len`, not the bytes).
    - The new test's seed comparison: **red** at `outside-copyright-atoms: region entries` (4 seeds differ).
    - `tests/audit_heic.rs:281`: **red**.
  - **A2:** one HEIC region item dropped.
    - Render guards: **red** on 89 of 225 seeds (`json_facts`).
    - The `audit` model: **red** on 89.
    - `render_harness_holds_on_every_seed_and_degenerate_inputs`: **red**.
    - The new test: **red** (region count).
- **The new test asserts what its name says.**
  - Text part: shown red against the old arm.
  - Seed-equality part: shown red by A1 and A2. No seed is skipped by the `CAP` guard (0 of 225 reach `CAP`). 5 seeds have carriers, and there are XMP/ICC regions too.
  - The "shifted / missing is caught" assertions follow from the equality, so the fault-injection evidence is the probe above.
- **`just fuzz-smoke audit_render`:** exit 0, 18,838 runs in 61 s.

#### Evidence per check

1. **P1:** see the ruling above.
2. **P2.** I dumped the 113 fixtures from `oracle_heic::fixtures()` with a throw-away test (reverted) and ran `exiftool -a -G1 -s` on each one under `alarm 30`.
   - `heic-canon-cmt4-only`: `GPS:GPSLatitude/Longitude(+Ref)` and `Composite:GPSLatitude/GPSLongitude/GPSPosition`. The reason is true. `heic-quicktime-exif-outside-items` exists (`guidance/questions.yaml:2187`); it is the Canon `uuid`/`CMT` question. The old id does not appear in the file.
   - `heic-file-sips-exif-xmp`: `XMP-x:XMPToolkit` and `XMP-dc:Creator`, and no `CreatorTool`. "A selector gap and not an invalid packet" is true.
   - `heic-xmp-cut-to-40`: `Warning: [minor] Empty XMP` (plus a truncated `mdat` warning) and no XMP tag. The builder's deviated wording is right.
   - `heic-xmp-garbage`: `Warning: [minor] Empty XMP` and no XMP tag. The wording is right.
   - `heic-moov-trak-udta-rmkn`: `Track1:GPSLatitude/Longitude(+Ref)` and `Composite:GPSPosition`, with no `Composite:GPSLatitude/GPSLongitude`. The reason is true.
   - `heic-xmp-content-not-parsed` exists (`questions.yaml:2030`).
3. **Nits.**
   - `tests/report_render.rs:307-309`: the comment now says the tags are listed and that values are asserted elsewhere. That matches the `camera_model`/`gps` assert, and `a_joined_exif_block_has_its_tags_and_no_values` exists (`tests/audit_heic.rs:181`).
   - `tests/audit_heic.rs:289-294`: mostly accurate. See optional nit N1.
4. **Nothing else moved.** `git diff --stat 1a53a6d3..HEAD` touches these files only:
   - `fuzz/shared/render_invariants.rs`
   - `tests/fuzz_layout.rs`
   - `tests/audit_heic_oracle.rs`
   - `tests/report_render.rs`
   - `tests/audit_heic.rs`
   - HANDOFF-188, HANDOFF-189 and HANDOFF-190, and the SPEC-063 front matter

   There are no changes to `src/`, records, seeds or `fuzz/Cargo.lock` (md5 `0654975d...` before and after every gate).
5. **Gates at `0e8021d9`.**
   - Each exits 0: `just lint`, `just lint-fuzz`, `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just mutation-oracle`, `just validate`, `just cost-audit`.
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, 61 binaries, 2,293 passed, 0 failed, 34 ignored, 0 `SKIP`. That is round 1's 2,292 plus the new test.
   - `just fuzz-smoke audit`: exit 0, 173,636 runs in 61 s.
   - `just fuzz-smoke audit_render`: exit 0, 18,838 runs in 61 s.
   - `gh pr checks 111`: 29/29 pass.
6. **P3 still stands as HANDOFF-188 worded it.**
   - Spec line 182 (AC8) still says "only an unread box is `issues`". It should say `unreadable`.
   - Spec line 183 (AC9) still describes only the reads-more pins. It should add the `LOCATES_MORE` list.
   - DEC-020 line 147 (clause 6) still says "(an XMP item)". It should say "(an Exif or XMP item)".

#### Optional nits (not blocking)

- **N1:** `tests/audit_heic.rs:289-294`.
  - "the reader counts the `uuid` itself for each" misstates the rule. `canon_children` (`src/heic/walk.rs:803`) counts the `uuid` once if it has any non-`CMT1` child, and once more if it has no `CMT1`. That is not once per `CMT2`/`CMT4`.
  - "the reader finds its enclosing `uuid` by walking up" describes the audit's `box_index` (`src/audit/mod.rs:941`), not the reader.
  - The parenthetical about this fixture (one `uuid` counted twice) is correct.
- **N2:** `heic_payload_at` gives `Some([])` where the audit's `payload_at` gives `None` (a truncated header, or a size < header). No guard reads it, and no seed hits it. It only matters if the new test ever meets such a seed.
- **N3 (follow-up, not this spec):** no fuzz model checks a carrier's bytes, only its length (shown by A1). Today the seed-level test and `audit_heic.rs:281` are the only guards on `Item::value()` for a carrier.

### Cost self-report

- **Tokens (total):** null. The verifier subagent has no usage counter, and the orchestrator records it from the harness report.
- **Estimated USD:** null
- **Duration (minutes):** null (not measured; the orchestrator records it)
- **Source of the number:** none available (harness report, via the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none new. P3 wording is still pending at ship.
- **Follow-up work identified:**
  - Possibly a value check for carrier bytes in the `audit` fuzz model (N3).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The handoff named the exact ruling and the probe to run.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That the renderer never shows a region's value (`report::excerpt`). This bounds what the render model can guard, and it belongs in the render-model docs.

3. **If you did this task again, what would you do differently?**
   — Start the full test run and the fuzz smokes in the background at the beginning, and do the probes while they run.
