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
  id: HANDOFF-170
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 190778               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 56
  branch: chore/spec-064-heic-iloc-field-sizes
  pr: 107
  completed_at: 2026-12-16         # YYYY-MM-DD
  notes: "Verify round 2 cost from the harness agent result (final task notification): 190,778 subagent tokens, 85 tool uses, 3,303,578 ms (56 min, rounded up). Punch list: P2-a (S), the judge stderr flag untested through record_text. estimated_usd left null." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-16
---

# HANDOFF-170: HEIC iloc field sizes (SPEC-064) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-064 to an independent `claude-opus-5-5` (verifier) for **verify round 2**. You did not design or build this, and you did not run round 1. Review it cold and check every claim against git, disk and live ExifTool yourself.

**History.**
- The design rule decoded an `iloc` base of a nonstandard size: anything but 0, 4 or 8 bytes, from 1 to 15.
- **Verify round 1** (HANDOFF-168, at `89373242`) found **P1**: with a non-zero base at such a size and **absolute** extent offsets, ExifTool 13.55 takes the base as 0 and reads the item. We decoded the base and missed it, and `unread_items()` stayed 0. This held on 99 of 111 files under `/private/tmp/claude-501/spec064-verify/less/`.
- It also found **P2**: the judge tolerated Perl's "Use of uninitialized value" stderr on every row.
- jysf chose on 2026-12-16 to **mirror ExifTool for the base**: its bytes are read, and its value is 0 at any size but 0, 4 or 8. The index decode is unchanged. Difference 11 is withdrawn.
- DEC-025's amendment, DEC-026's amendment ("no new difference") and the spec's "Changed at the verify" section were reworded to match.

**Fix round 1** (HANDOFF-169): red `29b583ee`, green `21b7df1f`, handback `da7babc7`.
- The handback commit also carries a clippy rewrite of `stray_stderr` in the judge.
- Rows FB2–FB4 are now `Agree`, and FB7 and FB8 (absolute extents) are added.
- A `decode_base` model fault is planted.
- The judge's stderr flag (`Row::uninit_stderr`) is set on FO1 only.

You make no code changes; you return one verdict.

- **PR #107**, branch `chore/spec-064-heic-iloc-field-sizes`. The tip is the commit after `da7babc7`, with this handoff.

## Context the Receiving Agent Needs

### Read
1. `AGENTS.md` §12 and §15, and `guidance/toolchain-brief.md`.
2. **The spec,** especially "Changed at the verify (2026-12-16)" and table rows B1–B8: `projects/PROJ-001-diamond-exif-m1/specs/SPEC-064-heic-iloc-field-sizes-read-every-index-size-and-base-offset.md`.
3. **DEC-025:** the `iloc` bullet and the amendment of 2026-12-16 as reworded. **DEC-026:** its amendment of 2026-12-16.
4. **The `## Handback` sections of HANDOFF-168 and HANDOFF-169.**

### What to check
1. **P1 is closed, and the class is closed.**
   - Rerun round 1's 111 absolute-extent files and its 2,736-file grid, or rebuild equivalents with your own builder. Round 1's builders are under `/private/tmp/claude-501/spec064-verify/tools/`. Run live ExifTool 13.55 (`-a -G1 -s -IFD0:Artist -Warning`) and the library on each.
   - **The defect that matters:** any shape where we read less than ExifTool with `unread_items() == 0`. Also report shapes where we read more: there should be none now, so any you find is a finding.
   - Cover `iloc` versions 0–2, base and index sizes 0–15, zero, non-zero and wide bases, absolute and lowered extents, construction method 1 (`idat`), and XMP items as well as Exif.
2. **The base bytes stay aligned.** With a base of 1–15 bytes, the rest of the entry (extent count, index, offset, length) and the next entry read correctly. Try two items with different base sizes, and many entries.
3. **FB2–FB4 now carry `ExifOffsetOutOfRange`**, mapped to ExifTool's "Invalid EXIF header". Confirm this is DEC-026's Exif-payload rule applied to the wrong bytes, not a new rule, and that the records match live ExifTool.
4. **P2.** The tolerance applies only to rows with `uninit_stderr`, and only FO1 has it.
   - The builder reports a gap: a `read_bytes` that passes `true` for every row is caught by no named test. Decide whether that leaves P2 unproven. If so, give a punch item; if not, explain why.
   - Show red, control first: a row without the flag, a mixed real error, and a non-zero exit.
5. **Mutants.** Re-form the builder's (decode a nonstandard base, the old refusal, tolerance on every row) and add your own:
   - base decoded only for sizes 1–3;
   - base value kept but its bytes skipped by a wrong length;
   - index taken as 0.
6. **Nothing else moved.**
   - `git diff --stat origin/main -- tests/oracle-fixtures tests/golden fuzz/seeds`: additions only.
   - `records.txt` against `ec505429`: only the FB7 and FB8 sections, +4 lines.
   - `just oracle-record` is idempotent.
   - 218 `heic_boxes` seeds, all earlier ones byte-identical.
   - `fuzz/Cargo.lock` unchanged, and no `#[allow]` added.
   - Difference 11 is gone everywhere: code, docs, CHANGELOG and DECs.
7. **Gates at the tip** (the judge changed after the green commit, so run them yourself):
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`, `just forbid-unsafe`;
   - a 60 s `heic_boxes` smoke;
   - `gh pr checks 107`.

### Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool: run it, never read its source, never pass `-m`. Run every call under `perl -e 'alarm 20; exec @ARGV' --`.
- Scratch work goes under `/private/tmp/claude-501/spec064-verify2/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`. Wording-only nits go under a "nits" heading.

## Out of Scope

- The `offset_size` and `length_size` rules.
- SPEC-062, SPEC-063, SPEC-065 and SPEC-066.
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

- **Branch / PR:** `chore/spec-064-heic-iloc-field-sizes`, PR #107. I verified tip `47d51f1c`. It is the PR head, and `gh pr view` says OPEN, MERGEABLE.
- **Completed at:** 2026-12-16
- **All acceptance criteria met?** Yes, AC1 to AC7. P1 is closed, and so is its class: no shape I built reads less, or more, than ExifTool 13.55. One S item remains from P2: one link in the judge's stderr tolerance is not covered by any test (below).
- **For `verify`:** ⚠ PUNCH LIST. There is one S item, and nothing else blocks.

All scratch work is under `/private/tmp/claude-501/spec064-verify2/`:
- `repo/` is a clean clone at `47d51f1c`, and `mut/` is a second clone for the mutants.
- Each uses its own target dir (`target`, `target-mut`, `target-probe`, `target-fuzz`).
- `tools/hb2.py` is my builder, written from ISO 14496-12 and DEC-025 and DEC-026. I did not open the branch's builders or round 1's `mk.py`.
- `probe/` is a small crate that prints, per file, the library's reading: artists, XMP, `unread_items()`, issues and locations.
- Toolchain 1.90.0 throughout, except for the stable clippy run. No ExifTool call passed `-m`.

#### Punch list

**P2-a (S). The row's `uninit_stderr` flag reaches ExifTool's reader through one link that no test covers.**
- **Where:** `tests/support/heic_item_judge.rs:321`, `read_bytes(row.name, row.bytes(), row.uninit_stderr)` in `record_text`. This is the only path from a row to `read_file`, and the replay, live and committed-match tests all use it.
- **Mutant W3b**, which replaces `row.uninit_stderr` with `true` there, survives:
  - all of `heic_walk`, `heic_metadata` and `heic_items_oracle`, with `DIAMOND_EXIF_REQUIRE_ORACLE=1`;
  - `fuzz_layout heic`.
- **Why the existing tests miss it:**
  - `a_row_without_the_flag_fails_on_the_uninitialized_value_line` (`tests/heic_items_oracle.rs:547`) calls `read_file(&path, false)` directly, so it never goes through that link.
  - `stderr_uninitialized_value_is_tolerated_only_when_declared` is a pure test of `stray_stderr`.
  - `only_the_offset_size_row_declares_uninitialized_stderr` checks the flag's value, not whether it is used.
- **It does matter end to end.** With a fake `exiftool` ahead of PATH that plants the "Use of uninitialized value" line on `f-o2-offset-0` only, the live test fails at the tip. Under W3b it would pass. So what P2 claims ("only rows that declare it") is shown for the function but not for the judge.
- **Fix:** in `a_row_without_the_flag_fails_on_the_uninitialized_value_line`, go through `record_text`:
  - Control: `heic_item_judge::record_text(&version, &[row.clone()])` is `Ok`.
  - Then clear the flag on a clone (`r.uninit_stderr = false`; `Row` is `Clone`, and the field is `pub`). `record_text(&version, &[r])` must be `Err` and name "Use of uninitialized value".
  - Keep the two `read_file` calls, or replace them. This kills W3b, and it needs no new fixture.

#### Evidence per check

**1. P1 is closed, and the class is closed.** For each file below I ran live ExifTool 13.55 (`-a -G1 -s -IFD0:Artist -XMP-dc:Creator -Warning`, in batches of 150 files, each call under `alarm 20`; every call exited 0) and the library (`read_with`).
- **Round 1's 111 absolute-extent files** (`spec064-verify/less/`, copied unchanged):
  - The 99 that were LESS now agree, and both tools read Artist.
  - The 12 at base sizes 4 and 8 agree: both read nothing, since the base is used.
  - LESS 0, MORE 0, `unread_items()` 0 on all.
- **Round 1's 2,736-file grid** (`spec064-verify/shapes/`):
  - Agree on all: 1,692 read and 1,044 read nothing. The 960 files that read more at round 1 (the old difference 11) now agree.
  - LESS 0, MORE 0.
  - The only ExifTool stderr was 78 "Use of uninitialized value" lines, from round 1's `offset_size` sweep.
- **My grid (`tools/grid.py`, 5,025 files):**
  - Shapes: `iloc` versions 0 to 2 × base size 0 to 15 × index size 0 to 15 (for version 0: the reserved nibble at 0, 2 and 15) × construction method 0 and 1 (`idat`, versions 1 and 2).
  - Bases: zero; 40+δ with absolute extents; 40+δ with extents lowered by the base; and, at 9 to 15 bytes, a zero-led base of 2^64−8 (overflow), a base with a non-zero lead, and all-`0xFF`.
  - Each file holds an `hvc1`, an Exif and a `mime` XMP item. Each item has its own base value. The Exif item is split into two extents in half the files, and every index is random and non-zero.
  - Exif: agree on all 5,025 (3,886 read, 1,139 nothing). XMP: agree on all (3,886 read, 1,005 nothing, 134 explained below). LESS 0, MORE 0, `unread_items()` 0 on all.
  - By class, every file agreed with ExifTool:

    | Base size | Base and extents | Both tools |
    |---|---|---|
    | nonstandard | any base, absolute extents | read |
    | nonstandard | 40, lowered extents | read nothing |
    | 4 or 8 | 40, lowered extents | read |
    | 4 or 8 | non-zero, absolute extents | read nothing |
  - **The 134 XMP files.** At base size 4 or 8, base 47, absolute extents, the XMP extent starts 47 bytes in and runs past the end of the file. DEC-026 cuts it at the end, and both tools locate the same bytes. ExifTool's XMP parser then recovers `dc:creator` from the packet, which has lost its header. We locate those bytes and do not parse XMP.
    - This is not an `iloc` size effect: these are standard sizes, and SPEC-064 does not change them. It is not a reads-less case.
    - It may interest SPEC-062, which judges the XMP reading.
- **`offset_size` 0 with the base holding the whole location** (`tools/osz0.py`, 75 files, versions 0 to 2, base size 1 to 15, methods 0 and 1): agree on all 75. At sizes 4 and 8 both read. At other sizes both read nothing, because both take the base as 0.

**2. The base bytes stay aligned.** `tools/many.py` built 224 files: versions 0 to 2 × base size 0 to 15 × index size {0, 3, 12} × absolute or lowered extents.
- Each file has 62 `iloc` entries, each with its own random base value and 1 to 3 extents, each extent with a random index. The Exif and XMP items are the last two.
- Every entry's decoded base and every extent's index matched the values the DEC rule gives: 0 mismatches over 224 × 62 entries. The base is 0 at a nonstandard size and big-endian at 4 or 8. An index of 9 to 15 bytes with a non-zero lead is 0.
- ExifTool agreed on Artist and XMP on every file (119 read, 105 nothing; 14 XMP files are the cut-at-end case above).
- One `iloc` holds a single base size for every entry, so "two items with different base sizes" means different base values here.

**3. FB2 to FB4 carry `ExifOffsetOutOfRange`.**
- On the committed seeds `item-f-b2/b3/b4-*`, live ExifTool prints only `Warning : Invalid EXIF header`. The library gives `NonstandardIlocFieldSize`, then `ExifOffsetOutOfRange { item_id: 2, offset: 2621441, len: 37 }`, with no artist and `U=0`.
- 2,621,441 is `0x00280001`: the first four bytes at the wrong place, read as the Exif offset. This is DEC-026 "Exif payload" step 4 ("`4 + o` past `d`'s end: `ExifOffsetOutOfRange`, no block. Measured: Invalid EXIF header") applied to the wrong bytes. It is not a new rule.
- The warn mapping `("Invalid EXIF header", "ExifOffsetOutOfRange")` already existed on `origin/main` (`b2a9fdd3:tests/support/heic_item_shapes.rs:1138/1146/1154`).
- The records match live ExifTool: `committed_records_match_live` and `heic_items_oracle_live` pass in the full run.
- FB7 and FB8 read Artist in both tools, with the one issue. FB1, FB5 and FB6 are unchanged.

**4. P2.**
- `stray_stderr` and `Row::uninit_stderr` are as described, and the flag is set on FO1 only (`only_the_offset_size_row_declares_uninitialized_stderr`).
- I put a fake `exiftool` ahead of PATH that runs the real one, then plants stderr or an exit code, optionally only for one row's temp file. Then I ran `heic_items_oracle_live`:

  | Planted | Result |
  |---|---|
  | nothing (control) | pass |
  | the "Use of uninitialized value" line on FO1 (declared; control) | pass |
  | that line on every file | FAIL at the first row, `p1` (`exited exit status: 0 with stderr "Use of uninitialized value…"`) |
  | that line on `f-o2-offset-0` only | FAIL, names `f-o2-offset-0` |
  | that line on `f-b7-base-2-absolute` only | FAIL, names `f-b7-…` |
  | that line plus "Error: planted real error", on FO1 | FAIL |
  | that line plus exit 1, on FO1 | FAIL (`exited exit status: 1`) |
- **The builder's gap is real.** See P2-a: the behaviour is right today, but no test pins the link from row to reader.

**5. Mutants** (`mut/`, one at a time, `git checkout` between them, tree clean after).
- Commands: `cargo test --no-fail-fast --test heic_walk --test heic_metadata --test heic_items_oracle` and `cargo test --no-fail-fast --test fuzz_layout heic`, with `DIAMOND_EXIF_REQUIRE_ORACLE=1`. The control was green.
- Results:
  - **W1. A nonstandard base decoded** (round 1's rule, `if true`). Caught by 11 tests: `nonstandard_base_and_index_sizes_are_read`, `wide_base_and_index_decode`, `iloc_size_rows_fi1_to_fl1`, `heic_items_records_replay`, `heic_items_oracle_live`, `red_j3_a_decoded_nonstandard_base_misses_b7_and_b8`, and five `fuzz_layout` heic tests (`heic_model_agrees_with_the_walker_on_every_seed`, `heic_model_decoded_base_is_caught_by_the_base_seeds`, `heic_model_old_size_rule_is_caught_by_the_size_seeds`, `heic_item_model_agrees_and_its_faults_are_caught`, `heic_harness_holds_on_every_seed_prefix_and_flip`).
  - **W2. The old refusal** (`return` after a base or index issue). Caught by 12 tests: W1's set plus `base_and_index_both_nonstandard_give_two_issues_in_order`.
  - **W3. Tolerance on every row** (in `stray_stderr`). Caught by `stderr_uninitialized_value_is_tolerated_only_when_declared` and `a_row_without_the_flag_fails_on_the_uninitialized_value_line`.
  - **W3b. `read_bytes` passes `true` for every row.** It survives every test: this is P2-a.
  - **W4. The base decoded only at sizes 1 to 3** (`0..=4 | 8`). Caught by 10 tests: W1's set without `wide_base_and_index_decode`.
  - **W5a. The base value kept at 0, but its bytes skipped one short.** Caught by 12 tests, including `iloc_size_rows_fi1_to_fl1`, replay, live and all five model and harness tests.
  - **W5b. The base bytes skipped by at most 8** (`min(8)`, misaligned only at 9 to 15 bytes). Caught by 11 tests (W1's set).
  - **W6. The index taken as 0.** Caught by `iloc_field_matrix`, `nonstandard_base_and_index_sizes_are_read` and `wide_base_and_index_decode`. The fuzz model tests do not catch it; the index never changes what is read.
  - **W7, mine. No base issue recorded** (`skip(3)`). Caught by 7 tests, including `base_and_index_both_nonstandard_give_two_issues_in_order`, `iloc_size_rows_fi1_to_fl1`, replay and live.
- A first pass without `--no-fail-fast` reached the same caught-or-survived result for every mutant.

**6. Nothing else moved.**
- `git diff --stat origin/main..47d51f1c -- tests/oracle-fixtures tests/golden fuzz/seeds`: 32 files, 44 insertions(+), 0 deletions. These are `records.txt` (+44) and 31 new seeds. `--diff-filter=MDR` lists only `records.txt`, and its numstat shows insertions only.
- `records.txt` from `ec505429` to the tip: +4 lines, the sections `f-b7-base-2-absolute` and `f-b8-base-12-overflow-absolute` only.
- Seeds from `ec505429` to the tip: 4 added, none changed. `fuzz/seeds/heic_boxes` holds 218 files. `cargo run --example fuzz_seeds` left the tree clean, so the seeds equal their builders.
- `just oracle-record`, run twice: no diff after either run.
- `fuzz/Cargo.lock`, `Cargo.lock` and both `Cargo.toml` files are unchanged from `origin/main`. No `#[allow]` was added: the only `+` hits are prose in the handoffs and spec, and `just lint-no-allow` passes.
- Difference 11 is gone from `src/`, `tests/`, `fuzz/`, `examples/`, `CHANGELOG.md` and `docs/`. It survives only in DEC-026's amendment ("There is therefore no difference 11") and in the spec's history notes. The CHANGELOG line says "no new recorded difference".
- DEC-025 amendment item 3 says the walker reads exactly what ExifTool reads on round 1's 2,736 + 111 files. I re-measured that at this tip (check 1), and it holds.

**7. Gates at `47d51f1c`.**
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 2,122 passed, 0 failed, 30 ignored, 0 `SKIP` lines, exit 0.
- `just lint`, `just lint-fuzz` (tree clean after), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` on stable (rustc 1.100.1), `just forbid-unsafe` and `just lint-no-allow`: all exit 0.
- `just validate`: 63 artifacts valid, exit 0. One advisory: SPEC-064's cost `basis='harness'` is outside the documented set. See the nits.
- `just fuzz-smoke heic_boxes`: 218 seeds loaded, `Done 61862 runs in 61 second(s)`, no crash.
- `gh pr checks 107`: 29 of 29 pass at head `47d51f1c`, including "test (with pinned ExifTool, oracle REQUIRED)" and "oracle records are reproducible".

#### Nits

- `just validate` warns that SPEC-064's cost session has `basis='harness'`, which is outside the documented set (`transcript`, `agent-result`, `slash-cost`, `api-usage`, `estimate`). It is advisory. `agent-result` is likely the intended value.
- The spec's "Outputs" and "Failing Tests" sections still name `Rel::OursReadsMore(11)` on B2 to B4 and `red_j3_difference_11_flipped_to_agree`. "Changed at the verify" overrides them, and says so. A strikethrough or a "(superseded)" tag would save the next reader a cross-reference.

### Cost self-report

- **Tokens (total):** null. The orchestrator records it from the harness agent result.
- **Estimated USD:** null
- **Duration (minutes):** null (not estimated)
- **Source of the number:** none available to the verifier

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in the build.
- **Follow-up work identified:**
  - P2-a, inside this spec (S).
  - For SPEC-062's notes: an XMP extent cut at the end of the file is located the same by both tools, and ExifTool's XMP parser recovers tags from a packet that has lost its header (134 of my files, at standard sizes). This is not an `iloc` issue.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking. "Two items with different base sizes" cannot occur, because one `iloc` has one `base_offset_size`. I read it as different base values per item.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — For a judge change, the test should drive the same path the judge uses (`record_text`), not the helper underneath it. Otherwise a mutant in the wiring survives, as W3b does.

3. **If you did this task again, what would you do differently?**
   — Run the mutants with `--no-fail-fast` from the start. With fail-fast, cargo stops at the first failing test binary, so the first pass under-reported which tests catch each mutant.
