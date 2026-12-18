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
  id: HANDOFF-188
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: accepted                 # pending | accepted | completed | rejected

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

# HANDOFF-188: HEIC audit wiring, sniffed HEIC becomes a read kind with findings (SPEC-063) (verify, round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-063 to an independent `claude-opus-5-5` (verifier) for **verify round 1**. You did not design or build it. Check every claim against git and disk yourself. You make no code changes, and you return exactly one verdict.

- **PR #111**, branch `chore/spec-063-heic-audit-wiring`, from `origin/main` `9ca3534c`. Design `e1cdd35b`. Part A red `d9e4e563`, green `c1e5fbbd`. Part B red `2d36650d`, green `5f6ce9db` + `2448ebc7`, fmt `0c69f0aa`, seed pins `845e3955`, handback `49efb2f7`. The cost record is on top.
- Read first: `AGENTS.md`; the spec (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-063-*findings.md`: "Decided at design", the binding "Measured at design" table, AC1–AC11, Failing Tests); the DEC-020 amendment "Amendment (2026-12-17, SPEC-063 ...): HEIC" in `decisions/DEC-020-*.md`; the build handoff HANDOFF-187 and its handback; and the model it copies, `audit_webp` in `src/audit/mod.rs` and `tests/audit_png_webp_oracle.rs`.

## The builder's deviations (rule on each)

1. **AC8 says a HEIC with only an unread box is `issues`; the build reports `unreadable` (exit 3).** The builder argues a counted box is a failed block (AC6, DEC-020 clause 5), and the CLI maps failed blocks to `unreadable` for PNG and WebP carriers too. Check how the CLI status is derived and what a WebP with only a carrier gets. If the build is consistent with the precedent, the spec's AC8 wording is the error (a wording fix I make at ship); otherwise it is a code punch item.
2. **AC1–AC7 tests live in `tests/audit_heic.rs`, not `src/audit`.** Judge whether that is acceptable (fixtures are under `tests/support`). Confirm every test the spec's Failing Tests list names exists somewhere and asserts what its name says, in particular `an_unknown_box_type_is_other_segment` and `a_heic_preview_keeps_everything_and_is_not_strippable`; report any that is missing.
3. **A box inside a `uuid` payload (Canon `CMT1`/`CMT2`/`CMT4`) takes the enclosing `uuid` box index as `Origin.segment`**, and the builder reworded DEC-020 amendment clause 6 for this and for length-0 regions. Check the code and the new wording agree, and that the wording does not change a decision.
4. **`mvhd`/`tkhd`/`mdhd` map to `Timestamps` unconditionally.** The spec's table says "with non-zero times". Find out whether an undated (zero-time) `mvhd`/`tkhd`/`mdhd` ever reaches the audit as an `UnreadMetadataBox` (see `src/heic/walk.rs` and SPEC-067/DEC-026). If the reader only counts dated ones, the unconditional row is correct and the DEC wording "a dated" is accurate; if an undated one is counted, it is mislabelled as `Timestamps` and that is a punch item. Show the evidence (a fixture or a constructed input).
5. **`tests/support/inventory_corpus.rs` skips `heic-` audit seeds** so the pinned inventory and budget records did not move. Judge whether that skip hides anything the inventory oracle should cover (the spec's Non-Goals exclude HEIC tag-level inventory parity), and whether the skip is narrow (prefix only) and documented.
6. **Existing tests changed** (`tests/audit_png_webp.rs`, `tests/strip.rs`, `tests/cli.rs`, `src/audit/mod.rs` unit test, `src/report/render_tests.rs`, `tests/audit_model.rs`, `tests/policy_preview.rs`, `tests/fuzz_layout.rs`, the mutant text in `tests/mutation_oracle.rs`). For each, confirm the change only follows from HEIC becoming a read kind (or the seed count or the new `value: None` field), and that no assertion was weakened.

## What to check

1. **AC1–AC7 against the code.** Read `audit_heic` and the `Builder` changes. In particular:
   - an unsplit block's item values are slices of `data` (pointer range check), a joined block's are all `None`, and the joined and unsplit fixtures give the same tag/category sets;
   - `failed_blocks` equals `unread_items() + unread_boxes() + halt + unparsed blocks` exactly, with no double count (a counted box must not be counted both as a carrier failure and again elsewhere);
   - `HEIC_BOX_CATEGORIES` equals the "Measured at design" table row for row, the default is `OtherSegment`, and `heic-moov-udta-strings` gives its 12 findings with the measured categories;
   - `strip()` refuses HEIC for every policy and the other kinds' strip and preview behaviour is unchanged.
2. **AC9, the oracle test.** Read `tests/audit_heic_oracle.rs`:
   - Every reads-more pin (ExifTool prints GPS/XMP/ICC, the audit has no such finding) is a fixture the audit reports **not clean**. Re-derive the list yourself from the records and the audit rather than trusting the file; an extra or missing pin must fail the test.
   - The builder added a second list, `LOCATES_MORE` (19 inputs where the audit has a finding and ExifTool prints none). Check every entry: is the audit's finding a true location of metadata ExifTool does not print (raw `©xyz` outside a selector, unparsed XMP, unvalidated ICC, Exif shapes we read and ExifTool does not), or a false positive that the list hides? Is this list allowed by AC9 as written ("iff ... except a pinned list where ExifTool reads more")? Rule whether it needs a spec/DEC wording change (S) or is a code problem.
   - The perturbed-record test makes the replay fail naming the fixture. Also weaken one other assertion in a scratch copy (drop one pin, or one `LOCATES_MORE` entry) and show the test goes red; revert.
   - Run the live variant with ExifTool 13.55 and with ExifTool off `PATH` (it must skip loudly, and fail under `DIAMOND_EXIF_REQUIRE_ORACLE=1`).
3. **Spot-check one finding against ExifTool yourself.** For two fixtures of your choice (one counted-box fixture and one joined-Exif fixture), run `exif-audit --json` and `exiftool -a -G1 -s` and compare categories by hand.
4. **AC8 renderers and CLI.** Run `exif-audit` on a HEIC with GPS, on `heic-exif-basic`, on a counted-box-only HEIC and on a GIF; check exit codes and text/JSON/CSV output; README lines say HEIC is read and no longer `unsupported`.
5. **AC10 fuzz.** The `audit` and `audit_render` fuzz models read HEIC independently of the library's code paths (not a call back into the code under test for the oracle side). Seed counts: `fuzz/seeds/audit` 465 (225 `heic-`), `fuzz/seeds/audit_render` 32. Run `just fuzz-smoke audit` and `just fuzz-smoke audit_render` (60 s each).
6. **Gates at the tip:** `just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just mutation-oracle`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`; if `just test` stops at a failing binary, report which one), `just oracle-record` idempotent (`git status` clean after), `just validate`, `just cost-audit`, `gh pr checks 111`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, every call under `alarm 30`.
- Scratch under `/private/tmp/claude-501/spec063-verify1/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Evidence per check and a ruling on each deviation in this file's `## Handback`.

## Out of Scope

The spec's Non-Goals (strip/sanitise HEIC, decoding QuickTime atoms/XMP/ICC, C2PA in HEIC, HEIC tag-level inventory parity, new Category/Disposition/flag, a release, the next-IFD rule). Reader changes in `src/heic/`. Making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `verdict`, `basis: agent-result`, `branch`, `pr: 111`, `completed_at`, and `tokens_total: null` with a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch (message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`) and push.
5. Reply with the verdict and the evidence for each check.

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
