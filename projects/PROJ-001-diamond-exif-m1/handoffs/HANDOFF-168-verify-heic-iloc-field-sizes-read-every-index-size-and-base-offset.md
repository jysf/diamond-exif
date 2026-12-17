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
  id: HANDOFF-168
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-16
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-064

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
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 182035               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 41
  branch: chore/spec-064-heic-iloc-field-sizes
  pr: 107
  completed_at: 2026-12-16               # YYYY-MM-DD
  notes: "Verify cost from the harness agent result (final task notification): 182,035 subagent tokens, 85 tool uses, 2,455,891 ms (41 min, rounded up). Punch list: P1 (L, design) reads less with a non-zero nonstandard-size base and absolute extents. estimated_usd left null."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-16
---

# HANDOFF-168: HEIC iloc field sizes (SPEC-064) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-064 to an independent `claude-opus-5-5` (verifier). You did not design or build this. Review it cold and check every claim against git, disk and ExifTool yourself.

**The change.** The HEIC walker used to refuse an `iloc` whose `base_offset_size` or `index_size` was anything but 0, 4 or 8. ExifTool 13.55 reads the item at every size from 0 to 15, so we read less, and `unread_items()` did not count it. jysf chose on 2026-12-16 to decode the field and read at least what ExifTool reads:
- The walker now accepts sizes 0 to 15. It decodes the field big-endian. A 9 to 15-byte field with non-zero leading bytes is taken as 0, as ExifTool takes it.
- It records one non-halting `NonstandardIlocFieldSize` per such field, base before index.
- `offset_size` and `length_size` are unchanged.
- The rule is DEC-025's amendment of 2026-12-16. The one reads-more case is DEC-026 difference 11 (a non-zero base at a size other than 4 or 8). Both are proposed and accepted when this spec merges.

- **PR #107**, branch `chore/spec-064-heic-iloc-field-sizes`.
- **Commits:** design `b3a7bdef`, red `3eab59a7`, green `981ff5d8`, handback `ec505429`. The tip is the commit after it, with this handoff.

## Context the Receiving Agent Needs

### Read
1. `AGENTS.md` §12 and §15 ("During verify"), and `guidance/toolchain-brief.md`.
2. **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-064-heic-iloc-field-sizes-read-every-index-size-and-base-offset.md`, including its measured table: rows I1–I6, B1–B6, X1, O1, O2, L1, which the build named FI1…FL1.
3. **DEC-025** (the `iloc` bullet and the amendment at the end), and **DEC-026** (difference 11 and "Issues, halts and bounds").
4. **HANDOFF-167's `## Handback`.**

### What to check
1. **The rule matches the DEC.**
   - Read the diff `b3a7bdef..ec505429` against DEC-025's amendment.
   - Build your own shapes (a separate builder; you may read `/private/tmp/claude-501/spec062/hb.py`, the design-time builder, but write your own) for every `iloc` version 0 to 2 and every base and index size 0 to 15.
   - Run ExifTool 13.55 (`-a -G1 -s -IFD0:Artist -Warning`) and the library on each.
   - **The defect that matters:** any shape where we read less than ExifTool with `unread_items() == 0`.
2. **Wide fields.** For 9 to 15 bytes, zero-led and non-zero-led, for both base and index:
   - Check the decode against DEC-025.
   - Check overflow: a large base plus offset must give `ExtentOutOfRange`, never a panic.
   - Check the per-entry bound still holds. A table of many entries, each with 15-byte base and index fields, must stay bounded in time and memory against input size.
3. **The issue.**
   - One `NonstandardIlocFieldSize` per field, base before index, at the `iloc` box offset.
   - None for version 0's reserved nibble.
   - Behaviour when the issue cap is already full or the walk halted.
   - Its `Display` and the three `Error` index tables.
4. **Difference 11.**
   - B2, B3 and B4 are `OursReadsMore(11)`, and every other new row is `Agree`.
   - The build recorded ExifTool's "Invalid EXIF header" on B2 and B4 where the design-time files were silent, because the 40 bytes before the item differ. Confirm the recorded text against live ExifTool.
   - Confirm that no row relies on a recorded difference it doesn't need.
5. **The judge change.**
   - `read_file` now tolerates stderr lines that start with "Use of uninitialized value" (row O1).
   - Confirm that nothing else is tolerated: other stderr, a non-zero exit, or a mixed stderr with one such line and one real error must all fail.
   - Show it red.
6. **Mutants.**
   - Re-form M1–M5 from HANDOFF-167 in a scratch clone and confirm the named tests fail.
   - Also try your own: base decoded little-endian, index ignored for version 2, the issue recorded at the entry instead of the box, and the old rule only for index.
   - The model fault is caught by the size seeds, control first.
7. **Nothing else moved.**
   - `git diff --stat origin/main -- tests/oracle-fixtures tests/golden fuzz/seeds` shows additions only: `records.txt` +40 and 27 new seeds.
   - Existing judge rows and `heic_walk.rs` expectations for offset and length sizes are unchanged. The listed changed expectations are justified.
   - `just oracle-record` is idempotent.
   - `fuzz/Cargo.lock` is unchanged.
   - No `#[allow]` was added anywhere.
8. **Gates at the tip.** The build ran the full suite before its last two small edits, so rerun everything:
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`, `just forbid-unsafe`;
   - a 60 s `heic_boxes` smoke;
   - `gh pr checks 107`.

### Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool: run it, never read its source, never pass `-m`. Run every call under `perl -e 'alarm 20; exec @ARGV' --`.
- Scratch work goes under `/private/tmp/claude-501/spec064-verify/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`. Wording-only nits go under a "nits" heading.

## Out of Scope

- HEIC parity on the full selector set (SPEC-062), its mutated-copy red-proofs (SPEC-065), audit wiring (SPEC-063).
- The TIFF engine's missing next-IFD pointer (SPEC-066).
- The `offset_size` and `length_size` rules (measured equal to ExifTool).
- Making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `verdict`, `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch, with the message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence for each check.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-064-heic-iloc-field-sizes`, PR #107. I verified tip `89373242`, and the code at `ec505429` is identical to it.
- **Completed at:** 2026-12-16
- **All acceptance criteria met?** AC1, AC2 and AC4 to AC7 are met as written. AC3 is met for the committed rows. One blocking shape is outside them: the change still reads less than ExifTool with `unread_items() == 0` (item P1 below), which the DEC amendment says cannot happen.
- **For `verify`:** ⚠ PUNCH LIST. One L item needs a design decision from jysf. One S item is optional. There are also nits.

The scratch work is all under `/private/tmp/claude-501/spec064-verify/`. It is a clean clone at `89373242` with its own target dirs. My builder is `tools/mk.py`, written independently: I did not open `hb.py`.

#### Punch list

**P1 (L, design: jysf decides). We read less than ExifTool, with `unread_items() == 0`, when the base is non-zero at a nonstandard size and the extent offsets are absolute.**

This is the mirror of difference 11. Rows B2 to B4 lower the extent offset by the base, so we read and ExifTool does not. The case below writes the extents as ExifTool reads them (as absolute offsets, the base taken as 0), so ExifTool reads and we do not.

- **Measured:** `tools/less.py`, 111 files, with ExifTool 13.55 live (`-a -G1 -s -IFD0:Artist -Warning`, exit 0).
  - The files cover `iloc` versions 0 to 2 and base sizes 1 to 15.
  - The bases are 1 and 40, plus, for sizes 9 to 15, a zero-led base whose low 8 bytes are 2^64−8.
  - The extent offset is the item's absolute offset.
- **Result:** 99 files are LESS with `U=0`. These are every nonstandard size on every version. The 12 files at sizes 4 and 8 agree.
  - Example: `less/abs-v1-b02-b40.heic`. ExifTool prints `[IFD0] Artist : Tester`.
  - Ours on the same file: no block, `unread_items() = 0`, issues `NonstandardIlocFieldSize{base_offset_size,2,at 139}`, `ExtentOutOfRange{base 40, offset 263, limit 300}`, `EmptyItem`.
  - With base 1, our extent lands one byte late and we get `ExifOffsetOutOfRange`.
  - With the huge zero-led base, the sum overflows. We get `ExtentOutOfRange` with no panic, and ExifTool still reads the Artist.
- **Where:**
  - `src/heic/walk.rs:963` (`let base_offset = cur.field(sizes.base)?;`) is where the base is used, with nothing for ExifTool's reading.
  - `decisions/DEC-025-heic-isobmff-box-walk-item-tables-and-issue-channel.md:204` says "We read more; we never read less", which is false.
  - `decisions/DEC-026-heic-item-resolution-metadata-regions-and-split-items.md:198` (difference 11) states only the reads-more half.
- **Not a regression.** Before SPEC-064, these files got `BadIlocField` and read nothing too. But closing this exact gap ("read less, nothing counts it") is SPEC-064's stated goal, and its design measured only lowered extents.
- **Fix, two options for jysf:**
  - **(a) Read both.** When a base field's size is not 0, 4 or 8 and its value is non-zero, also locate the item with base 0, which is ExifTool's reading. Use the decoded base when its extents resolve and parse, otherwise base 0. This reads at least what ExifTool reads in both shapes.
  - **(b) Count it.** Record a new reads-less difference 12, and count the item in `unread_items()` when its decoded-base read yields no block but the base-0 extents are in range.
- **Either way:**
  - Correct DEC-025 amendment item 3 and DEC-026 difference 11.
  - Add judge rows to `size_rows` in `tests/support/heic_item_shapes.rs` (around line 2730): `FB7` (base 2 bytes, value 40, absolute extent) and `FB8` (12-byte zero-led base that overflows, absolute extent). They are `Agree` under (a), or `OursReadsLess(12)` with `unread = 1` under (b).
  - Add a `red_*` test showing the count is required.

**P2 (S, optional). The judge's stderr tolerance applies to every row, not just O1.**

At `tests/support/heic_item_judge.rs:269`, any row's stderr may carry "Use of uninitialized value" lines. That is safe today: nothing is recorded from stderr, and every other check still runs. A tighter fix would pass the row and allow the prefix only on rows that declare it (for example a `Row::perl_noise` flag set on `f-o1-offset-2`). Fine to leave as is if the orchestrator prefers.

#### Evidence per check

1. **The rule matches the DEC.**
   - The diff `b3a7bdef..ec505429` in `src/` matches DEC-025's amendment:
     - The offset and length sizes still refuse the whole `iloc` (`take(2)`).
     - The base, then the index, records `NonstandardIlocFieldSize` at `raw.offset`.
     - `Cur::field` does the wide decode.
     - Version 0's index nibble is forced to 0.
   - Grid (`tools/mk.py`, 2,736 files):
     - It covers versions 0 to 2 × base size 0 to 15 × index size 0 to 15.
     - Variants: base 0; base 40 with the extent lowered; for 9 to 15 bytes, a zero-led base of 40 and a non-zero-led base; index all `0xFF`. Offset and length sizes 0 to 15 are swept too.
     - Live ExifTool and the library ran on every file.
   - Result:
     - Agree: 1,776. Ours more: 960, all of them non-zero fitting bases at a size other than 4 or 8, which is difference 11.
     - **LESS: 0.** `unread_items()` was 0 everywhere.
   - Issues: the exact expected `NonstandardIlocFieldSize`/`BadIlocField` list on all 2,736 files (field, size, `at` = the `iloc` box offset, base before index, nothing for version 0's nibble). There were 0 mismatches.
   - Decoded values: the base and the index were right on all 2,736 files (0 mismatches). The `0xFF` index decodes to 2^(8n)−1 for n ≤ 8, and to 0 for 9 to 15 bytes.
   - The defect that matters does occur, but only in the shape of P1, which this grid did not build.
2. **Wide fields.**
   - The decode follows DEC-025: zero-led 9 to 15 bytes give the last 8, non-zero-led give 0. The grid above and `wide_base_and_index_decode` both show it.
   - Overflow:
     - `ovf-b12`/`ovf-b15` (base 2^64−16 and 2^64−1, offset 32) give `ExtentOutOfRange`, `absolute() = None`, no panic.
     - `ovf-b7` and `far-b12` give `ExtentOutOfRange`.
     - ExifTool reads nothing on all four.
   - Bound: version 2 tables of N entries, each with a 15-byte base and a 15-byte index (46 bytes per entry):

     | N | Input size | Time | Peak RSS |
     |---|---|---|---|
     | 1,000 | 48 KB | 0.00 s | 2.2 MB |
     | 10,000 | 480 KB | 0.00 s | 5.4 MB |
     | 100,000 | 4.8 MB | 0.02 s | 26 MB |
     | 1,000,000 | 48 MB | 0.02 s | 69 MB |

     The item cap halts the walk, and the RSS is dominated by the input itself. One entry with 60,000 extents with 15-byte indexes: 1.4 MB, 0.00 s, 11 MB.
3. **The issue.**
   - Variant, `Display` and index 68 are present in `src/jpeg/metadata.rs`, `src/jpeg/mod.rs` and `src/tiff/mod.rs`. The exhaustive-match tests pass.
   - The `Display` text names the field, the size, "read as N bytes" and ISO's 0, 4 or 8.
   - Issue cap (`tools/cap.py`: N bad `infe` boxes ahead of an `iloc` whose base and index are both 2 bytes):
     - N=1021 and N=1022: both issues are kept and the Artist is read.
     - N=1023: the base issue is the 1,024th. The index issue becomes `TooManyIssues`, which halts the walk, so the `iloc` is not read (`U=0`).
     - N=1024 and above: the walk has already halted before the `iloc`.
   - This is DEC-025 clarification 10, the same as for every other non-halting issue. The list ends in `TooManyIssues`, which the judge treats as full. Before SPEC-064 the same file got `BadIlocField` and was not read either, so this is not a new hole.
4. **Difference 11.**
   - In `size_rows`, only FB2, FB3 and FB4 carry `Rel::OursReadsMore(11)`. Every other new row is the default `Agree`.
   - Live ExifTool on the 21 `item-f-*` seeds (the judge's own bytes) matches the committed `records.txt` sections line for line. FB2, FB3 and FB4 each print `Warning : Invalid EXIF header` and no Artist, so the build's recorded text is right.
   - FB5 and FB6 read the Artist, so they need no difference. My grid had all 960 reads-more files warn "Invalid EXIF header" (my item is preceded by non-zero bytes).
   - O1's only stderr is the two Perl "Use of uninitialized value" lines.
5. **The judge change.** I put a wrapper `fakebin/exiftool` ahead of PATH: it runs the real ExifTool, then plants stderr or an exit code. Then `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test heic_items_oracle heic_items_oracle_live`:

   | Planted | Result |
   |---|---|
   | nothing (control) | pass |
   | "Use of uninitialized value…" | pass |
   | that line plus "Error: planted real error" | FAIL |
   | `Argument "" isn't numeric…` | FAIL |
   | the line indented by two spaces | FAIL |
   | the line plus exit 1 | FAIL ("exited exit status: 1") |
   | bare exit 1 | FAIL |

   Only the exact prefix is tolerated.
6. **Mutants.** In the scratch clone `mut/`, I ran `cargo test --test heic_walk --test heic_metadata --test heic_items_oracle` and `--test fuzz_layout heic` per mutant. The control was green. The tree was clean after.
   - **M1** (old check on all four nibbles) fails `nonstandard_base_and_index_sizes_are_read`, `base_and_index_both_nonstandard_give_two_issues_in_order`, `wide_base_and_index_decode`, `iloc_size_rows_fi1_to_fl1`, `heic_items_records_replay`, `heic_items_oracle_live`, `heic_model_agrees_with_the_walker_on_every_seed`, `heic_model_old_size_rule_is_caught_by_the_size_seeds`, `heic_item_model_agrees_and_its_faults_are_caught` and `heic_harness_holds_on_every_seed_prefix_and_flip`.
   - **M2** (`be_bytes` on the whole wide field) fails `wide_base_and_index_decode`, `iloc_size_rows_fi1_to_fl1`, replay, live and the model and harness tests.
   - **M3** (a fitting wide value taken as 0) fails `wide_base_and_index_decode`, `nonstandard_base_and_index_sizes_are_read`, `iloc_size_rows_fi1_to_fl1`, replay, live and the model and harness tests.
   - **M4** (one issue for both fields) fails `base_and_index_both_nonstandard_give_two_issues_in_order`, `iloc_size_rows_fi1_to_fl1`, replay and live.
   - **M5** (issue for version 0's nibble) fails `v0_reserved_nibble_is_still_ignored`, `iloc_size_rows_fi1_to_fl1`, replay and live.
   - My own mutants:
     - **M6** (base decoded little-endian) is caught by 13 tests, including `iloc_field_matrix`, `extent_arithmetic_overflow`, `iloc_offset_size_zero_and_other_variants_are_recorded`, the size tests, replay, live and the model tests.
     - **M7** (index ignored for version 2) is caught by `iloc_field_matrix`, the size tests, replay, live and the model tests.
     - **M8** (issue `at` the first entry instead of the box) is caught only by `nonstandard_base_and_index_sizes_are_read` and `base_and_index_both_nonstandard_give_two_issues_in_order`. That is enough, because the judge and the model don't compare `at`.
     - **M9** (old rule for index only) is caught by 10 tests, including the model's old-rule test.
   - The model fault test `heic_model_old_size_rule_is_caught_by_the_size_seeds` asserts the control (`compare_with`) before `compare_refusing`, on 8 size seeds, and checks that 5 clean seeds agree under the plant.
   - `red_j3_difference_11_flipped_to_agree` passes at the tip and is control-then-edit.
7. **Nothing else moved.**
   - `git diff --stat origin/main..89373242 -- tests/oracle-fixtures tests/golden fuzz/seeds` shows 28 files, 40 insertions(+), 0 deletions: `records.txt` +40 and 27 new seeds.
   - `just oracle-record` run twice gave no diff. `cargo run --example fuzz_seeds` gave no diff, so the seeds equal the builders.
   - `fuzz/Cargo.lock`, `Cargo.lock` and both `Cargo.toml` files are unchanged.
   - No `#[allow]` was added (`git diff origin/main..` shows none).
   - The only removed test lines are the listed ones: `bad_iloc_field_sizes` became offset/length-only, the row count went to `+21`, `HEIC_SEEDS` 187→214, the `be_n` cap, and the judge's `Spec::build` iloc line was replaced by the byte-identical `IlocCfg` default, which replay proves.
8. **Gates at the tip** (scratch clone at `89373242`, toolchain 1.90.0):
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 2,118 passed, 0 failed, 30 ignored, 0 `SKIP` lines.
   - `just lint`, `just lint-fuzz` (tree clean after), `cargo +stable clippy --all-targets -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just validate` (63 artifacts): all pass.
   - `just fuzz-smoke heic_boxes`: 59,050 runs in 61 s, no crash, 214 seeds loaded.
   - `gh pr checks 107`: 29/29 pass, including "test (with pinned ExifTool, oracle REQUIRED)", head `89373242`.

#### Nits

- `decisions/DEC-025…md:197` says "A non-zero base of 1, 2 or 12 bytes is therefore ignored and the item's extents are read as absolute offsets, which then find nothing". That holds only for extents written relative to the base. P1's fix should reword it.
- The spec's measured table says B2 and B4 are "nothing, no warning", and the committed rows record "Invalid EXIF header". A one-line note in the spec's table would help (the build explained it in its handback and in the `size_rows` comment).
- `src/error.rs` documents `NonstandardIlocFieldSize.size` as "(1 to 15)". It is never 0, 4 or 8, so "1 to 15, not 4 or 8" would be exact.

### Cost self-report

- **Tokens (total):** null. The orchestrator records it from the harness agent result.
- **Estimated USD:** null
- **Duration (minutes):** not estimated
- **Source of the number:** none available to the verifier

### Drift and new artifacts

- **New decisions emitted:**
  - none. P1 needs a DEC-025/DEC-026 amendment that jysf chooses.
- **Deviations from spec:**
  - none in the build. The spec's design measured only base-lowered extents, which is where P1 comes from.
- **Follow-up work identified:**
  - P1, inside this spec: back to design for the rule choice, then build.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking. The handoff named the reads-less class precisely, which is what led me to build the mirror shape.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — A "reads at least ExifTool" rule needs both readings measured: the file a writer that agrees with us makes, and the one a writer that agrees with ExifTool makes. The design measured only the first.

3. **If you did this task again, what would you do differently?**
   — Build the mirror (absolute-extent) shape first, before the full size grid. It took 111 files to find what 2,736 did not.
