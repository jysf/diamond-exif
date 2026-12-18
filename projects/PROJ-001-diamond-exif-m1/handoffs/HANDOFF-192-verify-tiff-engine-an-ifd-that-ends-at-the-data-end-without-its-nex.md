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
  id: HANDOFF-192
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-18
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-066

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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-192: TIFF engine, an IFD that ends at the data end without its next-IFD word (SPEC-066) (verify, round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-066 to an independent `claude-opus-5-5` (verifier) for **verify round 1**. You did not design or build it. Check every claim against git and disk yourself. You make no code changes, and you return exactly one verdict.

- **PR #112**, branch `chore/spec-066-tiff-next-ifd-rule`, from `origin/main` `25fe924e`. Design `958d37cf`. Red `08df142b`, green `5a716092`, handback with lint and format fixes `9070a5d5`. The build cost record is on top.
- Read first: `AGENTS.md`; the spec (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-066-*.md`: "Decided at design", the binding "Measured at design" table, AC1–AC9, Failing Tests); the DEC-001 amendment "Amendment (2026-12-18, SPEC-066 ...)" in `decisions/DEC-001-*.md`; the build handoff HANDOFF-191 and its handback.

## The rule under test, in one paragraph

An IFD whose entry table is whole and is followed by exactly 0 or 2 bytes before the end of the data is read with `next() == 0`, plus one non-halting `ParseIssue(Error::NextIfdPointerMissing { at, len }, Link::Next, from_ifd = its index, offset None)`. Its sub-IFD pointers are still followed; the 2 bytes are never followed. 1 or 3 trailing bytes stay `Truncated` (IFD0 fatal, other IFDs omitted with an issue), decided before any entry is decoded. ExifTool 13.55 does exactly this (0/2 read silently, 1/3 "Illegal ... directory size"). The writer refuses such a block through its existing `is_clean` gate, with no writer source change.

## The builder's deviations (rule on each)

1. **Seed names differ from fixture names** (`next-word-missing`, `next-word-two-bytes`, `exif-ifd-next-word-missing`, `next-word-three-bytes`) because seeds and fixtures share one record directory. Confirm the collision is real and the seeds are the same shapes as the fixtures (or say how they differ).
2. **`strip_refuses_a_pointerless_block` covers `Gps` and `GpsAndDevice` only.** The builder says `All` and `Everything` remove a JPEG's whole Exif region without reading it, so they return `Ok`. AC6 says `strip()` of each container's shape refuses "writing no bytes". Rule: is dropping an unreadable Exif region whole under `All`/`Everything` the existing behaviour for every other not-clean block (show a pre-existing test or run one on `25fe924e`), so the AC6 wording is what needs narrowing (S, architect at ship)? Or does the build change behaviour, or leave a policy that writes a pointerless block back out (a code punch item)? Check PNG, WebP and TIFF as well as JPEG, for every policy.
3. **The builder says `strip_refuses_a_pointerless_block` passes in red because "the 3-byte shape is refused today for another reason".** Find out which shape the test uses. AC6 is about the 0-byte (read) shape; if the test only exercises the 3-byte shape it does not guard AC6, and that is a punch item.
4. **Writer-parity counts:** `i3_shapes::ORACLE_COUNT` stays 174, and `ORACLE_LISTS_COUNT` and `NEXT_WORD_SHAPES` were added so the eight new png/webp strip shapes stay out of the "core" counts. Confirm no existing count or assertion was weakened, and that the eight new shapes are pinned as `Uneditable(BlockNotClean)` beside ExifTool's write.
5. **`heic_oracle::uncounted_is_empty` was dropped** (clippy `const_is_empty`). Confirm the `UNCOUNTED` staleness assertion still runs and still fails if a stale entry is added.
6. **The 3-byte fixture is a designed parse failure** (`DESIGNED_PARSE_FAILURES`) and is skipped in some controls (`metadata_oracle`, `mutation_oracle`, `audit_model`). Confirm the skips are by exact name, and that ExifTool's record for it reads nothing (so parity is "both read nothing", not a hidden divergence).
7. **Record counts.** The handback says 36 new ExifTool records; `git diff --name-status 958d37cf HEAD -- tests/oracle-fixtures` shows 32 added files (24 `exiftool/`, 4 `exiftool-strip-png/`, 4 `exiftool-strip-webp/`) and four modified inventory lists (`fixtures.txt`, `png-webp.txt`, `seed-audit.txt`, `seed-tiff_ifd.txt`), which I checked are additions only. Reconcile the count and confirm the spec's five families × four shapes plus `heic-ifd0-next-two-bytes` are all recorded (or say what is missing).

## What to check

1. **AC1–AC4 against the code** (`src/tiff/mod.rs`: `read_ifd`, `NextWord`, `push_ifd`, `table_range`, `next_at`; `src/error.rs`).
   - The check order in `read_ifd` keeps a failure O(1): count, table bounds, entry budget, trailing bytes, then entries.
   - The issue is recorded once per IFD, with the right `at`, `len`, `from_ifd` and `offset: None`, for IFD0 and for a followed IFD.
   - `table_range` ends at the data end and is within the input; `next_at` is `None`; every other IFD's ranges are unchanged.
   - `parse_strict` gives `Err(NextIfdPointerMissing)`.
   - Every new test the spec's Failing Tests names exists and asserts what its name says, including `one_or_three_trailing_bytes_still_fail` (the handback's red list does not name it).
   - Search every consumer of `next_at()` and `table_range()` (writer `src/write/exif.rs` around lines 446, 504, 642, 699, 795, the audit, fuzz models) for a place that now meets `None` or a range shorter than `2 + 12n + 4` and could mis-handle it. The writer should never reach them for this shape because of the `is_clean` gate (around line 884); confirm that.
2. **AC5 parity.** For two families of your choice, revert the engine rule in a scratch copy and show the new parity tests go red naming the fixture; revert. Confirm the three `heic-ifd0-without-next-pointer` `KNOWN_DIVERGENCES` entries and the `TIFF_GAP` lists are gone and the HEIC tests pass on the real reading. Run `just oracle-record` and confirm `git status` is clean.
3. **Spot-check ExifTool yourself.** Build one 2-byte BE IFD0 and one 0-byte ExifIFD shape in JPEG, run `exiftool -a -G1 -s` and `exif-audit --json`, and compare.
4. **AC6 audit and CLI.** Run `exif-audit` on each container's 0-byte IFD0 fixture: status `issues`, `camera_model` finding, exit code as for other `issues` files; the 3-byte one is `unreadable`.
5. **AC7 cost.** Run `failed_tiff_parses_cost_o1` and `pointerless_tiff_items_are_capped`; report timings and that the latter asserts 16 blocks and `unread_items() == 21_784`.
6. **AC8 fuzz.** The `tiff_ifd` model's new invariants derive from the input bytes, not from the code under test. `just fuzz-smoke tiff_ifd` and `just fuzz-smoke exif_block` (60 s each).
7. **Further moved tests** (the handback's list: `fuzz_layout`, `audit_model`, `policy_preview`, `budget_oracle`, `jpeg_oracle`, `png_oracle`, `inventory_oracle`, `mutation_oracle`, `heic_oracle`, `metadata_oracle`, `strip_png_webp_oracle`). For each, confirm the change only follows from the corpus growing or the rule changing, and that no assertion was weakened.
8. **DEC-001 amendment** matches the code (clauses 1–5) and was not edited by the build.
9. **Gates at the tip:** `just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just mutation-oracle`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`; if it stops at a failing binary, report which one), `just oracle-record` idempotent, `just validate`, `just cost-audit`, `gh pr checks 112`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, every call under `alarm 30`.
- Scratch under `/private/tmp/claude-501/spec066-verify1/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Evidence per check and a ruling on each deviation in this file's `## Handback` section. Fill the `handback:` front matter (`status`, `agent`, `verdict`, `basis: agent-result`, `tokens_total: null` with a note that the orchestrator records it, `completed_at`). Commit only this handoff file to the branch, then push.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>
