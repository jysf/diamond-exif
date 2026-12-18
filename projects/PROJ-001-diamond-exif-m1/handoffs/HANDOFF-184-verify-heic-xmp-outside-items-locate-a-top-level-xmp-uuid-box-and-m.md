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
  id: HANDOFF-184
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-067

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
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: chore/spec-067-heic-outside-items
  pr: 109
  completed_at: 2026-12-17         # YYYY-MM-DD
  notes: "tokens_total is null: a subagent cannot see its token count; the orchestrator records it from the task-notification usage. Verdict punch-list (1 S, wording only) at 374442f1."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-184: HEIC metadata outside items: locate XMP and plain TIFFs, count the rest (SPEC-067) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-067 to an independent `claude-opus-5-5` (verifier) for **verify round 2**. You ran neither the build nor round 1. Check every claim against git, disk and live ExifTool 13.55 yourself. You make no code changes, and you return exactly one verdict.

- **PR #109**, branch `chore/spec-067-heic-outside-items`.
- Round 1 (HANDOFF-182) verified `3b676fce` and returned a punch list: (M) `moof/traf/meta` GPS uncounted; (S) `©` atoms outside a `udta` (jysf chose: count them); (S) wording. Read its `## Handback`; its probes are under `/private/tmp/claude-501/spec067-verify1/`.
- The spec's "Changed at verify round 1" section and amended §1/§3 hold the rule changes (commit `516a1350`).
- Fix round 1 (HANDOFF-183): red `a56cb5b1`, green `bfac1c3f`, handback `e0342a37`. Read its handback.
- Also read `AGENTS.md` and the spec in full; round 1 found everything else in order, but the ACs must hold at the tip as a whole.

## What to check

1. **Each punch item is fixed**, live against ExifTool:
   - `traf` is entered inside a `moof` only; the `moof/traf/meta` GPS pair is counted and pinned by exact selector. The builder measured that `moof/trak/meta` is also read by ExifTool: confirm our walk enters `trak` under `moof` and counts it (the spec's table lists `trak` inside the top-level containers), and that `moov/traf` and `meco/traf` are recorded, not entered, and ExifTool reads nothing there.
   - `©` atoms are counted at top level and as direct children of `moov`, `trak`, `mdia`, `minf`, `meco`, `moof`, `traf`, never twice (not under `udta` or `meta` a second time). ExifTool fills none of the 22 selectors on the 7 new shapes.
   - Every wording item in round 1's item 3 is done and accurate, and `heic-xmp-outside-items` is closed in the file's format.
2. **Builder deviations:** `Ctx::Moof`; the `©` rule covering `minf` and `traf`; the two extra seeds and records. Rule on each.
3. **No new gap.** Re-run round 1's sweep (or your own) of container placements under `moof`, `moof/traf`, `moof/trak` and the `©` placements; any place ExifTool reads one of the 22 selectors that we neither locate nor count is a finding. Do not open a new survey beyond the outside walk's containers.
4. **Nothing else moved:** `git diff --name-status origin/main -- tests/oracle-fixtures` only `A`; `git diff --stat 3b676fce -- tests/oracle-fixtures` only the new records; `fuzz/Cargo.lock` unchanged; `just oracle-record` idempotent; the 218 seeds and 8 `sips` files have `unread_boxes() == 0`; `(less, gap)` = (62, 3) recounted from the code.
5. **Mutants:** re-run two of the builder's four and one of your own.
6. **Gates at the tip:** `just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`), a 60 s `heic_boxes` fuzz run, `just validate`, `just cost-audit`, `gh pr checks 109`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`. Run every call under `alarm 30`.
- Scratch under `/private/tmp/claude-501/spec067-verify2/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Evidence per check and a ruling per deviation in this file's `## Handback`.

## Out of Scope

- Decoding QuickTime atoms; SPEC-066, SPEC-065, SPEC-063.
- Making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `verdict`, `basis: agent-result`, `branch`, `pr: 109`, `completed_at`, and `tokens_total: null` with a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch (message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`) and push.
5. Reply with the verdict and the evidence for each check.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-067-heic-outside-items`, PR #109 (https://github.com/jysf/diamond-exif/pull/109), verified at `374442f1` (code at `bfac1c3f`).
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** Yes, for behaviour. All three round-1 punch items are fixed, and I found no new reads-less gap. One wording item remains: the spec and DEC-026 under-describe two places where we locate more than ExifTool reads (item 1 below).
- **For `verify`:** ⚠ PUNCH LIST: one S item (wording only, no code change).

Method:
- **Clones:** `/private/tmp/claude-501/spec067-verify2/repo` for tests, gates and records, and `/private/tmp/claude-501/spec067-verify2/mut` for mutants. Each has its own `CARGO_TARGET_DIR`.
- **Tools:** `RUSTUP_TOOLCHAIN=1.90.0`. ExifTool 13.55 always ran under `alarm 30`, never with `-m`.
- **Probes:**
  - `tools/mk.py` and `tools/mk2.py` build 370 probe files into `probes/` and `probes2/`. They import only the box helpers `vb.py`/`s3.py` from round 3.
  - `tools/sweep.py` runs ExifTool's 22 selectors and its `-a -G1 -j` tags beyond a bare-HEIC baseline. It compares them with our located and counted output, read by `dump/`, a small binary linked to the clone.
  - The sweep output is in `sweep.txt`.

#### Punch list

1. **(S) Wording: two places where we read more are not described.** Both are on the safe side, but neither the spec nor DEC-026 says so. There is no reads-less risk and the code needs no change.
   - **a. The SphericalVideoXML `uuid` is located in any `trak`, not just `moov/trak`.** `src/heic/walk.rs:738-741` matches `(Ctx::Trak, b"uuid")`, so the `uuid` is also located in `moof/trak`, `meco/trak`, `moov/meco/trak` and (new with `traf`) `moof/traf/trak`.
     - **Measured:** ExifTool reads CreatorTool only from `moov/trak` (`probes/moov-trak__sp`). It prints nothing for `probes/moof-trak__sp`, `moof-traf-trak__sp`, `probes2/meco-trak__sp` or `moov-meco-trak__sp`. We give one `XmpBox` in each.
     - **Where the docs are wrong:** spec §2 (`SPEC-067-…md:208`) and DEC-026 §1 (`DEC-026-…md:213`) say "inside `moov/trak`".
     - **Fix:** add a bullet to DEC-026 §4 ("Differences", line 228) naming these places as reads-more, and say "in a `trak`" in §2 and §1. Or restrict the match to a `trak` whose parent is `moov`, if the architect prefers code to match the table.
   - **b. `RMKN`/`SIGM` in a deep `udta` is located where ExifTool reads nothing.** DEC-026 §4 (line 227) names only `moov/trak/udta/RMKN`.
     - **Measured:** we also locate an Exif block, and ExifTool prints none of the 22 selectors and no extra tag, for `udta/RMKN` under:
       - `moov/trak/mdia`, `moov/trak/mdia/minf`;
       - top-level `meco`, `moov/meco`;
       - `moof`, `moof/traf`, `moof/trak`, `moof/traf/trak`;
       - `moov/udta/udta`.
     - **Probes:** `probes/{moov-trak-mdia,moov-trak-mdia-minf,meco,moov-meco,moof,moof-traf,moof-trak,moof-traf-trak,moov-udta}__ur`.
     - **Fix:** add these to the line-228 bullet beside `XMP_`. It is the same class round 1 punched for `XMP_`.
   - **c. A smaller handback error:** HANDOFF-183's handback says "`moof/trak/meta` reads it". That is not so. ExifTool 13.55 gives `- -` for the GPS pair on a plain or full keys `meta` in `moof/trak` (`probes/moof-trak__kp`, `__kf`, and round 1's own `mine2/k-moof-trak.heic`). We count it anyway (`unread_boxes() == 1`), so this is over-counting, on the safe side. It appears in no committed doc, so there is nothing to fix.

#### Check 1: each punch item is fixed, live

- **`traf` (M).**
  - **In the code:** `src/heic/walk.rs:708` (`BoxKind::Traf if ctx == Ctx::Moof`), `Ctx::Moof` at `:633`, and `BoxKind::Traf` in `src/heic/mod.rs`.
  - **Live, `moof/traf/meta`:** plain keys (`probes/moof-traf__kp`) and plain `ilst/©xyz` (`__ic`) give ExifTool's pair 37.4175/-122.1. We count 1 for each. A full keys `meta` there (`__kf`): ExifTool nothing, we count 1.
  - **Pins:** exactly two new pins, `heic-moof-traf-meta-keys-location` `Composite:GPSLatitude` and `Composite:GPSLongitude` under `heic-quicktime-gps-outside-items`. HEIC `KNOWN_DIVERGENCES` goes from 66 to 68, recounted with round 1's `cnt.py` on `3b676fce` against the tip. The record holds `37.4175 -122.1`.
  - **`moof/trak`:** it is entered (`Ctx::Moof` → `trak` → `Ctx::Trak`) and its `meta` is counted (1). ExifTool reads nothing there (see item 1c).
  - **`moov/traf` and `meco/traf`:** recorded and not entered. For every payload kind (keys `meta`, `ilst`, `udta/XMP_`/`©xyz`/`RMKN`, XMP and spherical `uuid`, bare `©`), ExifTool prints none of the 22 selectors and no extra tag. We count 0 (`probes/moov-traf__*`, `meco-traf__*`: 20 files). `traf_is_entered_inside_a_moof_and_nowhere_else` pins it.
- **`©` atoms (S).** Counted exactly once each:
  - at the top level, before or after `meta` (`top__cx`, `top__cm`, `dbl__top-before`);
  - directly in `moov`, `moov/trak`, `moov/trak/mdia`, `moov/trak/mdia/minf`, top-level `meco`, `moov/meco`, `moof`, `moof/traf`, `moof/trak`, `moof/trak/mdia`, `moof/trak/mdia/minf`, `moof/traf/{trak,mdia,minf,meco,udta}` and `moof/meco`: `unread_boxes() == 1`;
  - two in one `moov`: 2.
  - **Never twice:** `moov/udta/©xyz` gives 1 (the `udta` rule) and `moov/meta/ilst/©xyz` gives 1 (the `meta`).
  - **Not counted:** `©` in a non-entered `traf`, `mvex`, `edts`, `moof/moof`, `mfhd`, `tfhd` and `moof/trak/traf`. ExifTool prints nothing extra in any of them.
  - **ExifTool:** it prints `UserData_xyz`/`UserData_mak` (or `Track1:` …) at every place where it reads a `©` atom, and fills none of the 22. The 7 new records are all `-` (checked on disk). `copyright_sign_atoms_outside_a_udta_fill_no_selector_and_are_counted` asserts this with no pin.
- **Wording (S).** Every sub-item of round 1's item 3 is done and accurate:
  - DEC-026 `uuid` scope (line 218);
  - DEC-025 depth-6 line (216) and `traf` (213);
  - DEC-026 §4 `XMP_` bullet (228) and the `traf` bullet;
  - the `read_ours_heic` doc in `tests/support/oracle.rs` (file order);
  - the reads-less test doc at `tests/heic_oracle.rs:1104-1107`, which now names only SPEC-066;
  - `heic-xmp-outside-items` is `status: answered` with `answer` and `answered_at`, the closed form the other 33 answered questions use.

#### Check 2: builder deviations, ruled

1. **`Ctx::Moof`: accepted.** It is the smallest way to make "`traf` (in a `moof`)" literal: `Ctx::Other` is shared by `meco`, `minf` and `traf`, and ExifTool reads nothing in `meco/traf` or `moov/traf` (measured, 20 files). The fuzz model mirrors it independently (`fuzz/shared/heic_box_invariants.rs`, `Ctx::Moof`, `b"traf" if ctx == Ctx::Moof`), with no call into `src/heic`. My mutant M1, which drops `Ctx::Moof` from the dispatch arm, is killed by 11 tests.
2. **The `©` rule covering `minf` and `traf`: accepted.**
   - **Where ExifTool reads:** it prints `Track1:UserData_*` for `moov/trak/mdia/minf/©xyz` and `UserData_xyz` for `moof/traf/©xyz`. Both places read, so the wider set is needed, not just allowed.
   - **Spec text:** spec §3 says "a table container in the outside walk", and `minf` and `traf` are such containers.
   - **Over-counting:** the rule also counts `©` in `moof/trak`, `moof/meco` and deeper under `moof`, where ExifTool prints nothing. That is over-counting on the safe side, consistent with the depth-6 ruling.
   - **Tests:** my mutant M2, which drops the rule for `meco`/`minf`/`traf`, is killed by 3 tests.
3. **The two extra seeds and records: accepted.** AC9 asks for a seed per family, and both are `A`.
   - **On disk:** `fuzz/seeds/heic_boxes` has 225 files, which is 218 plus 7 `outside-*`.
   - **Records:** both seed records were regenerated byte-identical by `just oracle-record`. `fuzz_layout`, `heic_oracle` and the seed count were updated consistently.

#### Check 3: no new gap

- **Sweep:** `sweep.txt` covers 367 files: 31 placements × 12 payloads, plus `©` doubles.
  - **Placements:** under `moof`, `moof/traf`, `moof/trak` and their `trak`/`mdia`/`minf`/`meco`/`udta`/`traf`/`moof`/`mfhd`/`tfhd` children, `moov/traf`, `meco/traf`, and the `moov` placements.
  - **Payloads:** plain and full keys `meta`, `ilst/©xyz` `meta`, `udta/XMP_`, `udta/©xyz`, `udta/RMKN`, bare `©xyz`, `©mak`, `RMKN`, `XMP_`, XMP `uuid`, spherical `uuid`.
- **Result:** no file has ExifTool filling any of the 22 selectors while we locate and count nothing.
- **The only "ExifTool prints more, we see nothing" rows:** `moof/mfhd/*`, where ExifTool prints `QuickTime:MovieFragmentSequence`. That is the sequence number of the fragment header itself, which is structural and not metadata.
- **Reads-more rows:** only those in item 1, plus the `XMP_` places DEC-026 §4 already names.

#### Check 4: nothing else moved

- **Records:** `git diff --name-status origin/main -- tests/oracle-fixtures` gives 43 lines, all `A`. `git diff --stat 3b676fce -- tests/oracle-fixtures` lists only the 10 new records (8 fixtures, 2 seeds), all additions.
- **Fuzz lockfile:** `fuzz/Cargo.lock` has no diff against `origin/main`, and `cmp` before and after `lint-fuzz` and `fuzz-smoke` shows no change.
- **`decisions/INDEX.md`:** untouched.
- **Records reproduce:** `just oracle-record` run twice gives `git status` empty after each run. The 338 HEIC records are 113 fixtures and 225 seeds.
- **Seeds and `sips` files:** my `dump` on the 218 original seeds and 8 `sips` files gives `boxes=0` for all 225 that parse. `no-ftyp` is `NotIsobmff`, as on `main`.
- **`(less, gap)` = (62, 3), recounted from `tests/heic_oracle.rs:1110-1175`:**
  - 28 from items;
  - 13 GPS: `udta/©xyz` 2, `udta/meta/ilst` 2, own `keys`/`ilst` 2, `moov/meta` 2, `moof/traf/meta` 2, `loci` 2, `@xyz` latitude 1;
  - 21 from the new shapes: CMT2 3, CMT4 2, CMT1+2+4 4, MVTG 10, raw `@xyz` 2;
  - total 62. The gap is SPEC-066's 3. The one new `KNOWN_DIVERGENCES` pair accounts for the move from 60 to 62.

#### Check 5: Mutants

Each mutant was applied with perl in `mut/`, confirmed by `git diff`, tested with `heic_oracle`, `heic_walk`, `heic_metadata` and `fuzz_layout` (oracle required), then reverted. The tree was clean after each.

| Mutant | Source | Result |
|---|---|---|
| A: `traf` not entered | builder | killed, 9 failed: `traf_is_entered…`, `metadata_boxes…`, `quicktime_gps…`, `every_divergence…`, `outside_items_shapes…`, `seeds_and_sips…`, 3 fuzz-model tests |
| B: top-level `©` not counted | builder | killed, 5 failed: `copyright_sign_atoms…`, `metadata_boxes…`, `outside_items_shapes…`, 2 fuzz-model tests |
| M1: `moof` children not dispatched (`Ctx::Moof` dropped from the dispatch arm) | mine | killed, 11 failed: adds `the_outside_walk_records…` and `copyright_sign_atoms…` to A's set |
| M2: `©` rule limited to `moov`/`trak`/`mdia`/`moof` | mine | killed, 3 failed: `metadata_boxes…`, `copyright_sign_atoms…`, `outside_items_shapes…` |

Logs: `/private/tmp/claude-501/spec067-verify2/mut-*.log`.

#### Check 6: gates at the tip (`374442f1`)

| Gate | Result |
|---|---|
| `just lint` | 0 |
| `just lint-fuzz` | 0; `fuzz/Cargo.lock` unchanged |
| `cargo fmt --check` | 0 |
| `cargo +stable clippy --all-targets -- -D warnings` | 0 |
| `just lint-no-allow` | 0 |
| `just forbid-unsafe` | 0 |
| `just doc` | 0 |
| `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` | 2189 passed, 0 failed, 31 ignored, 0 `SKIP` |
| `just fuzz-smoke heic_boxes` | 81,526 runs in 61 s, exit 0, no crash |
| `just validate` | ✓ 68 artifacts |
| `just cost-audit` | ✓ |
| `gh pr checks 109` | 29/29 pass, head `374442f1` |

### Cost self-report

- **Tokens (total):** null. A subagent cannot see its token count; the orchestrator records it from the task-notification usage.
- **Estimated USD:** null
- **Duration (minutes):** null (the orchestrator records it)
- **Source of the number:** none available to the agent (harness report, to be transcribed by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - None by the verifier.
  - The code locates the spherical `uuid` in any `trak`, while spec §2 says `moov/trak` (item 1a).
- **Follow-up work identified:**
  - Item 1 (S, wording) for this spec.
  - Round 1's note still stands: the reads-less invariant is per file, not per selector. It is a candidate for SPEC-063.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff repeated the builder's claim that ExifTool reads `moof/trak/meta`, which I could not reproduce. Handing on measured claims with their probe paths would make them quicker to check.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-026 §4's reads-more list has no rule for completeness. A rule such as "every located place outside `moov`/`moov/udta`/`moov/trak` must be measured and listed" would have caught item 1 at design.

3. **If you did this task again, what would you do differently?**
   — I would build the sweep with "we locate, ExifTool reads nothing" as a first-class column from the start, not grep for it afterwards. Reads-more drift is cheap to find that way.
