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
  id: HANDOFF-097
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-01
  status: accepted                 # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 13
  branch: claude/spec-026-verify
  pr: 74
  completed_at: 2026-12-02         # YYYY-MM-DD
  notes: "Round 2 (2026-12-02): APPROVED at d2645b0; tokens_total is null for this round, the orchestrator records the harness figure. All four round-1 items fixed (0x95->0x94 and control-byte corruptions now red; AC6(f) red without the continue; the three only-copy injections red; oecf-sfr-dsd recorded, 610 records); pins re-typed only as the unmasked bytes (UserComment 07 00 / 00 07, GPSAreaInformation 09 09 09); decoder one to one (21 constructed cases, 200,000 random round-trips); records reproduce twice; 1,680 passed, no SKIP; mutation-oracle 152 passed; CI 26 pass, test job still running at last read. Round 1: Verdict against 59d1714 (PR #74). tokens_total is null here: the orchestrator recorded the harness figure: 228,643 tokens, 74 tool calls, 800 s. PUNCH LIST, 4 items: 1 (M) the judge cannot see a value byte ExifTool masks (Binary data N bytes; control bytes printed as .) or that the harness decodes lossily (from_utf8_lossy: 820 lines in 154 of 608 records hold U+FFFD; ExifTool raw output differs, judge and records do not); 2 (L) AC6(f) stops-before-the-judge assertion is vacuous (green with the continue removed); 3 (L) exif_block_judge_is_the_only_copy misses a renamed pin table and does not scan exif_block_records.rs or examples/oracle_record.rs; 4 (L) oecf-sfr-dsd is neither recorded nor named as left out. AC1-AC10 hold; gates green (1,678 passed, no SKIP; mutation-oracle 152 passed); SRATIONAL-sized-4 shared fault caught by the judge; SSHORT-sized-4 passes the judge because ExifTool reads the same values."
  synced_at: 2026-12-01
---

# HANDOFF-097: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-026 to an independent `claude-opus-5-5` verifier for the **verify** cycle. Two runs of `claude-sonnet-5-5` built it from HANDOFF-096: Part A covered AC1 to AC4, AC6 and AC9, and Part B covered AC5, AC7, AC8 and AC10. You did not write this code, these tests or these records. Review them cold.

This spec is test-only: no file under `src/` may change. Its whole value is that the ExifTool comparison of a placed block is recorded, replayable and **shown red**. So your main question is whether each red-proof fails for the reason it claims, and what the judge still cannot see.

**What happened during the build, so you know where to look hardest:**
- **Part A stopped on the 1.5 MB record limit,** at 21.8 MB, raising question `exif-block-records-over-size-limit`. jysf chose to leave `shared-2k-x1000/` out. The architect made that change and re-recorded in `d5e3be7` (608 records, 798,805 bytes).
- **Part A wrote the records module before committing its red tests.** The red commit `3cd9238` fails by compile error.
- **Part B's red commit `ded9c33` was red only for AC8.** AC5 and AC7 passed at once, because they check machinery that already existed.
- **AC8 checks for 0xF20C by comparing the two ExifTool readings per group,** not by searching the judge's message, because the message prints both whole lists.

**Read first:**
- `AGENTS.md`: §12, §15 "During verify", and the oracle paragraphs (SPEC-005, SPEC-008, and the new SPEC-026 one).
- `guidance/toolchain-brief.md` and `guidance/constraints.yaml` (`oracle-must-be-shown-red`).
- The SPEC-026 spec: Context, *Design measurements*, Outputs (the record format, and the recorded set with its revision note), AC1 to AC10, Failing Tests and Non-Goals.
- `HANDOFF-096-*.md`: the build brief and Part B's handback.
- DEC-014's amendment of 2026-11-27, item 2 (the `precedence` pin); DEC-015; DEC-023.
- Question `exif-block-records-over-size-limit`.

**The change:** `git diff origin/main origin/feat/spec-026-exif-block-parity` (PR #74). It touches:
- `tests/support/exif_block_judge.rs` and `tests/support/exif_block_records.rs`;
- `tests/exif_block_oracle.rs`, `tests/exif_block_live.rs` and `tests/exif_block.rs`;
- `tests/support/probe.rs` and `examples/oracle_record.rs`;
- `tests/oracle-fixtures/exiftool-exif-block/`;
- `.github/workflows/ci.yml`, `AGENTS.md` and `CHANGELOG.md`.

**Toolchain:**
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. CI's clippy runs on **latest stable**: check both toolchains.
- macOS has no `timeout`, so use `perl -e 'alarm 8; exec @ARGV' --` (a longer alarm for batches).
- ExifTool 13.55 is installed. Run it, never read its source. **Never pass `-m`.** Never give it a 0x014A probe or `fuzz/seeds/tiff_ifd/two-hop-cycle`.
- **Staged crate copies need separate `CARGO_TARGET_DIR`s.** At design, two copies built into one target dir ran the first copy's binary for both.

**Housekeeping:**
- Work on a branch of your own, `claude/spec-026-verify`, from the feature branch's tip.
- Restore `fuzz/Cargo.lock` after any run that changes it. Never commit `decisions/INDEX.md`, and never `git stash` bare.
- Run anything over about 2 minutes in the background. Leave no background processes behind.
- Keep scratch scripts outside the repo, in `/private/tmp/claude-501/spec026-verify/`.

## Decisions that apply

- **`DEC-014`**, amendment 2026-11-27, item 2: type 0 in entry 0 makes ExifTool drop the IFD silently. That is the `precedence` pin.
- **`DEC-015`:** the placer's contract.
- **`DEC-023`:** no `-m`; FNV-1a digests written out, with no dependency.

## Constraints that apply

- `oracle-must-be-shown-red`: the reason this spec exists.
- `exiftool-never-linked`.
- `test-before-implementation`: the red commits are `c33fe87` (assertion), `3cd9238` (compile) and `ded9c33` (AC8 only).
- `no-new-top-level-deps-without-decision`.
- No change under `src/`.

## What to establish (evidence for each, not opinion)

1. **The judge moved without changing.**
   - Diff the comparison logic in `exif_block_live.rs` at `801ef3b` against `tests/support/exif_block_judge.rs`. The only intended changes are `-u` and the `precedence` pin.
   - Is the pin as narrow as AC2 says? It should be same order only, that shape only, those two lines only.
   - Show that removing it turns the same-order live run red on exactly the 4 `precedence` cases.
   - Confirm `exif_block_judge_is_the_only_copy` would catch a second selector array or pin table.
2. **The records are honest.**
   - Reproduce them: run `cargo run --example oracle_record` twice, and `git status --porcelain -- tests/oracle-fixtures` must be empty.
   - Read a sample of records against the format in the spec. Confirm a record holds no omissions, and that replay recomputes them from the library.
   - Confirm replay checks `# input` and `# output` before it judges, and refuses a section for a block that is now refused, or a missing section for one that now builds.
   - Is the recorded set what the spec says? Count it yourself: all of `all_shapes()` that builds, less `shared-2k-x1000/`, plus the named families.
3. **Every red-proof fails for the reason it claims.**
   - **AC6:** for each of the six, check that the edit reaches the judge (or, for the digest, that it stops before the judge) and that the failure names the shape and section. Could any of them pass vacuously, for example an edit that hits nothing or a control that is never run?
   - **AC7:** confirm each corruption lands where the test says, and that the judge's failure is the corrupted entry, not a side effect.
   - **AC8:** read `run_probe_block` and the staging.
     - Confirm the control and the mutant really are different builds (separate target directories), that the control's file equals the repo library's, and that the mutant's `write` succeeds.
     - Confirm the 0xF20C check compares readings, and would fail if the mutant's readings matched.
     - Re-run AC8 yourself.
4. **What the judge still cannot see.** Its options are `-a -G1 -s -n -H -u -Warning -ExifIFD:All -GPS:All -InteropIFD:All`. Probe its blind spots with your own faults in scratch copies:
   - **Undecoded blobs.** `-n` prints `(Binary data N bytes, use -b option to extract)` for UNDEFINED or BYTE values ExifTool does not decode. Does that mean a corrupted blob of the same length is invisible?
     - Flip a byte inside such a value in a placed file and see whether the judge fails.
     - If it does not, say how much of the recorded set's content sits behind that line, and whether `-b` (as SPEC-041's sweep used) would close it without breaking determinism or the 1.5 MB budget.
   - **A second shared fault, other than DOUBLE.** Try, for example, SRATIONAL or SSHORT sized wrong in `type_size`, or the walk reading one count off. Does the self-check pass while ExifTool and the judge catch it?
   - **An omission fault.** Have the library report an omission for an entry it actually kept. The judge filters omitted entries from the source side only, so does it see that? Then the reverse: an entry dropped without being reported.
5. **Coverage asserts (AC9) are computed, not typed.** Remove one coverage item from the recorded set in a scratch copy, for example the DNG or `gps-only`, and confirm the matching assert fails.
6. **CI.**
   - Confirm the widened `oracle-records` check covers every directory the recorder writes.
   - Confirm the live tests in CI run under `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
   - Read PR #74's checks (`gh pr checks 74`) once they finish, and report any failure.
7. **Red commits.** Judge whether `3cd9238` (compile error) and `ded9c33` (red for AC8 only; AC5 and AC7 green at once) meet `test-before-implementation` for a test-only spec. Then say whether AC5 and AC7 were ever shown red against something: AC7 by its corruptions, AC5 by an edited record.
8. **Docs.** The AGENTS.md paragraph and the CHANGELOG line against what the tests do. Confirm the spec's numbers (976 shapes, 1,952 files, 1,660 with an entry; 608 records, 2,432 sections, 1,844 with an entry; per pair 462, 460, 460, 462) by your own run.
9. **Gates on 1.90.0, and clippy on latest stable too:**
   - `just lint`, `just lint-no-allow`, `just forbid-unsafe`;
   - `just deny`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`, with no skips;
   - `just mutation-oracle`;
   - `just validate`, `just cost-audit`;
   - `cargo fmt --check`.

Output exactly ONE verdict:
- ✅ APPROVED (at commit SHA);
- ⚠ PUNCH LIST: numbered items, each with severity H/M/L, evidence and a suggested fix;
- ❌ REJECTED.

Write it into the `## Handback` section and into `handback.verdict` (approved | punch-list | rejected). Set `handback.agent`, `basis: agent-result`, `branch`, `pr: 74` and `completed_at`. Leave `tokens_total` null with a note; the orchestrator records the harness figure. Commit the handback on your branch and push it.

## Budget

About 150 tool calls or 350k context. If you get near either, report what you established and what you did not, then stop. Do not wait on background work at the end.

## Verify round 2 (2026-12-02)

Round 1 (below, in the Handback) was a punch list of 1 M and 3 L at `59d1714`. jysf accepted all four fixes. One `claude-sonnet-5-5` fix round pushed `0971d13..0c5fd65`:
- **Item 1:** red `0971d13`, green `b29a65e`.
  - `decode_lossless` in the judge: a non-UTF-8 byte becomes `\xNN`, and a backslash becomes `\\`.
  - `-ec` added to the selectors, and the records re-recorded.
  - Two new live red-proofs, `exif_block_judge_is_red_on_{non_utf8_byte, control_byte}`.
  - The pins were re-typed from the unmasked text, with `precedence` split into `/le` and `/be`.
  - The judge's header names the `(Binary data N bytes)` case as still blind (STAGE-007 backlog).
- **Item 2:** `dafb7b0`. AC6(f) also edits a placed line. The red evidence is a throwaway copy with the `continue;` removed.
- **Item 3:** `0c5fd65`. The only-copy check scans the records module and the recorder, and has pin-shaped needles. The red evidence is throwaway injections.
- **Item 4:** red `06983f0`, green `a983520`. `oecf-sfr-dsd` is recorded: 610 records, 807,727 bytes. The orchestrator re-ran replay: 2,440 sections, 1,852 with an entry, per pair 464, 462, 462 and 464.

**Round 2 scope:** check out `origin/feat/spec-026-exif-block-parity` at its tip, on `claude/spec-026-verify` (reset it to that tip). Establish, with evidence:
1. **Each of the four items is fixed as the punch list asked.** Re-run your round 1 probes (your scripts are in `/private/tmp/claude-501/spec026-verify/`): the 0x95→0x94 and control-byte corruptions now red, AC6(f) red without the `continue;`, the three only-copy injections red, and `oecf-sfr-dsd` recorded.
2. **The pin re-typing hides nothing.** Every changed pin line is the same difference as before, now printed unmasked, and no new source-vs-placed difference was pinned. Compare each pin's old and new value against ExifTool's raw output.
3. **The decoder is one to one.** Under `-ec`, ExifTool itself prints `\x07` and `\\`, which the decoder doubles. Can two different ExifTool outputs decode to the same text? Check against a few constructed byte strings.
4. **No regression:**
   - the records reproduce twice with an empty porcelain;
   - live counts: 976 shapes and 1,952 files, 1,660 and 1,656 with an entry;
   - every earlier red-proof still red, every gate green, no change under `src/`;
   - PR #74's CI green at the new tip.

---

## Handback

*Filled in by the receiving agent (independent verifier, `claude-opus-5-5`), 2026-12-01. Every claim below was run in this session; scratch copies and scripts are in `/private/tmp/claude-501/spec026-verify/`. No file under `src/` was changed in the repository; library faults were injected only into scratch copies, each with its own `CARGO_TARGET_DIR`.*

### Execution notes

- **Branch / PR:** `claude/spec-026-verify` (this handback only), verifying PR #74, `feat/spec-026-exif-block-parity` at `59d1714`.
- **Completed at:** 2026-12-01
- **All acceptance criteria met?** Yes, as written: AC1 to AC10 hold on `59d1714`. The punch list is about what the judge still cannot see (item 4 of the brief) and two red-proofs that are weaker than they read.
- **For `verify`:** ⚠ PUNCH LIST against `59d1714`, 4 items (1 M, 3 L).

#### Punch list

1. **(M) The judge cannot see a changed value byte that ExifTool masks or that the harness decodes lossily.** Three corruptions of a placed file (same order, base 8), each with a control run, left the judge green (`Ok(())` for both good and bad files):
   - `precedence/le`, 0xA40B DeviceSettingDescription (UNDEFINED, 4 bytes `00 01 00 02`), first byte flipped: ExifTool prints `(Binary data 4 bytes, use -b option to extract)` for both.
   - `every-type/le`, 0xF202 (ASCII, 7 bytes `01 26 4b 70 95 ba df`), byte 0 `0x01` to `0x02`: ExifTool prints `.` for both control bytes.
   - `every-type/le`, 0xF207 (UNDEFINED, same bytes), byte 4 `0x95` to `0x94`: ExifTool's raw output DIFFERS (cmp), but `listing`, `split_files` and `read_live` decode with `String::from_utf8_lossy`, so both bytes become U+FFFD. This one is the harness's own loss, and the records carry it too.

   Size of the gap in the recorded set: 4 `Binary data` lines, all the `precedence` pin's placed-only line; 820 lines in 154 of 608 records hold U+FFFD; 528 entry values hold a `.` that may be a masked control byte. Both lines the `precedence` pin names (`UserComment : .` and the binary line) are themselves masked. What closes it, measured on the three file pairs: `-ec` makes the control-byte case differ (not the binary-data case); `-b` makes all three differ but, in list mode, replaces the `-H` listing with the raw values run together, so it cannot simply be added to `SELECTORS` without a different record format (for example `-j -b`, base64 for binary). Replay's digests still catch any change in the bytes the library makes, so this is a limit on what the judge establishes, not a regression hole. **Fix:** decode ExifTool's stdout losslessly (escape a non-UTF-8 byte as `\xNN` instead of U+FFFD) in `listing`, `split_files` and `read_live`, and add `-ec`; re-record (the records change, determinism is unaffected). Leave the `(Binary data N bytes)` case to a backlog item (it needs `-b` in a structured format), and say so in the judge's header. If the architect prefers, the whole item can go to the STAGE-007 backlog instead, but the lossy decode should at least be named in the judge's header now.

2. **(L) AC6(f)'s "refused before judging" assertion is vacuous.** `exif_block_comparator_is_red_when_digest_changed` asserts that no `entries differ` message appears for the section, but the section's lines are unedited and would pass the judge anyway. In a scratch copy with the `continue;` after the digest failure in `check_record` removed (so the judge does run), the test still passes (`1 passed`). **Fix:** in the same edit, also change a placed line of that section (so the judge would fail if reached) and keep the assertion.

3. **(L) `exif_block_judge_is_the_only_copy` misses a renamed pin table and two of the judge's users.** Measured in a scratch copy: adding `const DIFFS: [u8; 0] = [];` or a selector array with `"-ExifIFD:All"` to `exif_block_live.rs` turns it red (good), but `const PRECEDENCE_PIN: [(&str, &str, &str, &str); 1] = [...]` passes, and a selector array plus `const DIFFS` added to `tests/support/exif_block_records.rs` passes, because that file and `examples/oracle_record.rs` are not scanned. **Fix:** scan those two files too (with needles they do not legitimately hold), and add a needle for a pin-shaped table (`&[Pin]`, `Diff {`, or `(&str, &str, &str, &str)`).

4. **(L) `oecf-sfr-dsd/{le,be}` is neither recorded nor named as left out.** Counted: `order_shapes()` has 772 shapes, 364 `row-*`, and the recorded families take 406; the other 2 are `oecf-sfr-dsd/le` and `oecf-sfr-dsd/be`. The spec's recorded set lists the families and says only the row shapes are left out. **Fix:** record it (two records; it carries OECF/SFR/DeviceSettingDescription, the `ByteOrder` omissions) or name its exclusion in the spec, `recorded_family`'s comment and AGENTS.md.

#### Evidence for the nine items

1. **The judge moved without changing.** Read `tests/exif_block_live.rs` at `801ef3b` against `tests/support/exif_block_judge.rs` and the new `live`: `SOURCE_NOT_RUN`, `DIFFS`, `DNG_SUBIFD_GPS`, `apply_diffs`, `listing` (its parsing now in `parse_line`) and the comparison (kept = source less warnings less omitted, sorted, then new-warning check) are the same logic; the changes are `-u` in `SELECTORS`, the `same_order_only` field with its filter in `apply_diffs`, and the `precedence/` pin. The pin is narrow: prefix `precedence/` (does not match `precedence-9286-type13/`), applied only when `same_order`, `placed_only` exactly UserComment and DeviceSettingDescription, and `apply_diffs` fails if the source's kept list is non-empty. Pin removed in a scratch copy (`shape: "precedence-PIN-REMOVED/"`): the same-order run is red with exactly 4 failures, `precedence/{le,be} placed same {8,1000}: entries differ`, placed list exactly those two lines; the cross-order run stays green. `exif_block_judge_is_the_only_copy`: red on a second `const DIFFS` and on a second selector array in the live test; see punch item 3 for what it misses.
2. **The records are honest.** `cargo run --example oracle_record` twice in the worktree: each printed `wrote 608 exif-block records, 798805 bytes`, and `git status --porcelain -- tests/oracle-fixtures` was empty after each. Sample records read (`sample-le`, `every-type-le`, `neither-le`) match the format; no record holds an omission, and `check_record` recomputes them with `plan_shape`. Replay checks `# input` and `# output` before judging; edited in a scratch copy, a section changed to `# refused: invented` gave `sample/le placed other 8: the library now builds this block, the record has it refused`, and a deleted section gave `neither/le placed other 1000: the library now makes this section, the record has none`. No committed record holds a `# refused` section, so the "library now refuses" branch is never exercised by the data (it is correct by reading). Recorded set counted by a scratch test: `all_shapes()` 236, 204 build, 2 of those `shared-2k-x1000`; plus `every-type` 2, `precedence/` 2, `precedence-9286-type13/` 2, `cfa-` 40, `unicode-` 360: 202 + 406 = 608, equal to `recorded_shapes()` and to the files on disk (see punch item 4 for `oecf-sfr-dsd`).
3. **Every red-proof fails for the reason it claims.** AC6: each case runs a control of the unedited record first (`check_record` must be `Ok`), and the edit lands in the section named (`placed same 8` of `sample/le`; (c) finds its shape from the plans); (a) to (e) reach the judge (digests untouched) and assert `entries differ` / `new warning` with shape and section; (f) stops before the judge, but its assertion of that is vacuous (punch item 2). AC7, run with output: (a) ExposureTime `0.004` reads `0` (the low numerator byte of the first out-of-line RATIONAL); (b) the Exif and Interop entries vanish, GPS stays; (c) the last GPS entry, GPSProcessingMethod, vanishes; each control green. AC8: `build_probe` sets `CARGO_TARGET_DIR` to `<staged dir>/target`, two `TempDir`s, `assert_ne!` on the binaries; control bytes asserted equal to the repo library's, mutant's `run_probe_block` must return `Ok`; 0xF20C compared source vs mutant per group, so it fails if they match. Re-run: `every-type/le` and `/be: control green, mutant red`. With the injection neutralised in a scratch copy (replacement equal to the original line plus the marker), the test goes red at `the mutant made the same file`, so the mutant build is the one used.
4. **What the judge still cannot see.** Blobs and masked bytes: punch item 1. Second shared faults, each in its own scratch copy and target dir, with the live tests, replay and lib tests: SRATIONAL sized 4: `exif_block` and `write` succeed, the same-order judge is red with 20 failures (16 `entries differ` on `sample`, `every-type` and `row-kept-{exif,interop}-0x9204`, both source orders, both bases, plus 4 `new warning`) and the cross run with 20; replay red. SSHORT sized 4: same order builds and writes and the judge PASSES all 976 shapes, because the block over-copies (count x 4 bytes) and ExifTool still reads the first count x 2 bytes, so the printed values are the source's; cross order is refused by the self-check (`every-type/le at 8: the block failed its own readback (entries)`); replay red on the digests; 3 lib tests red. Not a judge gap (the values ExifTool reads are right), but a shared fault only the digests and unit tests see. SHORT count read one low: the self-check refuses it (`failed its own readback (entries)`), so not shared. Omission faults: an omission reported for a kept entry (0x8827) and an entry dropped unreported are both refused by the self-check (`failed its own readback (omissions)`), so neither reaches the judge; at judge level the two cases are AC6(c) and AC6(b), both red.
5. **Coverage asserts are computed.** In a scratch copy, each shape added to `NOT_RECORDED` and its two records moved out: `gps-only` gives `no block with no Exif IFD in the le-source records`; `dng` gives `no DNG source in the le-source records`; `neither` gives `no empty block in the le-source records`.
6. **CI.** The `oracle-records` check is now `git status --porcelain -- tests/oracle-fixtures/`, covering all seven record directories the recorder writes (`exiftool`, `-exif-block`, `-inventory`, `-strip`, `-strip-png`, `-strip-tiff`, `-strip-webp`) and untracked files. The test job sets `DIAMOND_EXIF_REQUIRE_ORACLE: "1"` and runs `cargo test --all-features` with pinned ExifTool 13.55. `gh pr checks 74` (head `59d1714`): 26 checks pass, including `oracle records are reproducible` (3m39s); `rust / test (with pinned ExifTool, oracle REQUIRED)` was still pending when read. No failure.
7. **Red commits.** `c33fe87` is a true assertion red (4 `precedence` failures, matching the design). `3cd9238` is red by compile error only, because `exif_block_records.rs` did not exist; that meets the letter of `test-before-implementation` for a test-only spec but shows no assertion failing, and it also added `exif_block_judge_is_the_only_copy`, which was green from the start. `ded9c33` is red for AC8 only. AC5 and AC7 were never red in the history; both are red-proofs by construction, and I showed each red: AC5 on a record edited in a scratch copy (ISO `200` to `201`: `608 records re-recorded with ExifTool 13.55, 1 differ`, `sample-le.txt: differs from the committed record at line 19`), AC7 by its three corruptions with green controls. `exif_block_judge_is_the_only_copy` shown red by item 1's injections. Acceptable, given these runs.
8. **Docs.** The AGENTS.md paragraph and the CHANGELOG line match what the tests do (608 records, 798,805 bytes, `-u`, six in-memory edits, three corruptions, `--block` probe, the whole-directory CI check). Numbers by my runs: live same order `976 shapes, 1952 placed files compared with ExifTool, 1660 with at least one entry`; replay `608 records, 2432 placed sections, 1844 with at least one entry`, per pair 462, 460, 460, 462.
9. **Gates** (worktree, `RUSTUP_TOOLCHAIN=1.90.0`): `just lint`, `just lint-no-allow`, `just forbid-unsafe`, `just deny` (`licenses ok`), `cargo fmt --check`, `just validate`, `just cost-audit`: all exit 0. `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, 46 test binaries, 1,678 passed, 0 failed, 24 ignored (the usual `env_limit_child` and `largest_output_at_the_caps_is_measured`), no `SKIP` line. `just mutation-oracle`: exit 0, 3 binaries, 152 passed, 0 failed. Clippy on latest stable (rustc 1.100.1), `--all-targets -D warnings`, in a clean copy: clean. `git status` clean afterwards; `fuzz/Cargo.lock` untouched.


### Verify round 2 (2026-12-02)

*Independent verifier, `claude-opus-5-5`. `claude/spec-026-verify` reset to `origin/feat/spec-026-exif-block-parity` at `d2645b0`. Probes ran in scratch copies under `/private/tmp/claude-501/spec026-verify/` (`copyR2`, `copyC2`, `copyS`), each with its own `CARGO_TARGET_DIR`.*

**Verdict: ✅ APPROVED at `d2645b0`.** All four round 1 items are fixed as the punch list asked. Nothing new is pinned, the decoder is one to one, and there is no regression.

1. **Each item is fixed.**
   - **Item 1.** My round 1 probes, re-run unchanged at `d2645b0`:
     - 0xF207 byte `0x95`→`0x94`: now `Err(... entries differ)`. The two readings are `\\x01&Kp\x95\xba\xdf` and `\\x01&Kp\x94\xba\xdf`.
     - 0xF202 byte `0x01`→`0x02`: now red (`\\x01…` against `\\x02…`).
     - The `(Binary data 4 bytes)` blob flip is still green. The judge's header now names this as still blind, with a STAGE-007 backlog item.
     - The new tests `exif_block_judge_is_red_on_{non_utf8_byte, control_byte}` pass, with controls.
     - Records: 0 lines hold U+FFFD (820 before); 820 lines hold a `\xNN` escape. All 610 records carry `-ec` in `# args`. `decode_lossless` is used everywhere ExifTool's output reaches the judge: the live test, `record_shape` and `read_live`.
     - Still-blind lines: 16 `Binary data` lines, the 4 `precedence` ones plus 12 from the new `oecf-sfr-dsd` records (OECF 16 bytes, DeviceSettingDescription 10). These are the documented backlog case.
   - **Item 2.** With the `continue;` after the digest failure removed from `check_record` in a scratch copy, `exif_block_comparator_is_red_when_digest_changed` now fails ("the digest failure must stop the section before the judge"). In round 1 it passed.
   - **Item 3.** `exif_block_judge_is_the_only_copy` is now red on each of the round 1 injections:
     - `const PRECEDENCE_PIN: [(&str, &str, &str, &str); 1]` in the live test → `holds its own (&str, &str, &str, &str)`;
     - a selector array in `exif_block_records.rs` → `holds its own "-ExifIFD:All"`;
     - `const DIFFS` in `exif_block_records.rs` → `holds its own const DIFFS`;
     - a selector array in `examples/oracle_record.rs` → `holds its own "-GPS:All"`.

     A two-column table (`&[(&str, &str)]`) still passes. A text search cannot catch every shape, so I do not count that as an item.
   - **Item 4.** `oecf-sfr-dsd-{le,be}.txt` are committed, giving 610 records and 807,727 bytes (counted with `wc -c`). `recorded_family` names the family.
2. **The pin re-typing hides nothing.**
   - `git diff 59d1714 d2645b0 -- tests/support/exif_block_judge.rs` changes exactly three pin values:
     - `precedence` is split into `/le` and `/be`, with UserComment `.` → `\\x07\\x00` and `\\x00\\x07`. DeviceSettingDescription is unchanged.
     - The DNG's GPSAreaInformation `...` → `\\t\\t\\t`.
   - No other entry in `DIFFS`, `SOURCE_NOT_RUN` or `DNG_SUBIFD_GPS` changed. There are 9 `DIFFS` instead of 8 only because of the split.
   - Checked against ExifTool's raw output:
     - The placed `precedence/le` and `/be` files at bases 8 and 1000 print `.` without `-ec` and `\x07\x00` / `\x00\x07` with it. `-b` gives `0700` and `0007`.
     - The sources hold UserComment as SHORT, count 1, value 7: le entry `8692 0300 01000000 0700…`, be entry `9286 0003 00000001 0007…`. So the split per order is the source's own two bytes, copied in the same order, and it is the same difference as before.
     - The DNG source's GPSAreaInformation bytes (`-b`) end `09 09 09`. ExifTool prints `...` plain and `\t\t\t` with `-ec`.
   - Removing both `precedence` pins still turns the same-order run red on exactly the 4 `precedence/{le,be} placed same {8,1000}` files, and the cross-order run stays green.
3. **The decoder is one to one.**
   - Valid UTF-8 passes through, every literal `\` becomes `\\`, and each invalid byte becomes `\xNN`. Read left to right, `\\` is always a backslash and a single `\` is always followed by `xNN`, so the output can be decoded back.
   - Tested in a scratch test with an inverse:
     - 21 constructed byte strings decode to distinct text and round-trip. They include `\x07` literal against byte 0x07, `\\` against `\`, `\x95` literal against byte 0x95, `\` followed by 0x95, valid U+FFFD against `ef bf`, `c3 a9` against `e9`, a truncated 4-byte sequence against a complete one, and `\x07\x00` against `\x00\x07`.
     - 200,000 random strings over `\`, `x`, hex digits, control bytes and high bytes all round-trip.
4. **No regression.**
   - **Records:** `oracle_record` twice, each run printed `wrote 610 exif-block records, 807727 bytes`, and `git status --porcelain -- tests/oracle-fixtures` was empty after both.
   - **Live counts:** same order `976 shapes, 1952 placed files ..., 1660 with at least one entry`, cross order `... 1656 with at least one entry`.
   - **Replay:** `610 records, 2440 placed sections, 1852 with at least one entry`; per pair 464, 462, 462, 464; `610 records re-recorded with ExifTool 13.55, 0 differ`.
   - **Red-proofs:** the SRATIONAL-sized-4 shared fault (scratch copy `copyC2`) is still red in the same-order run (20 failures; 976 shapes, 1,952 files, 1,656 with an entry). AC6, AC7 and AC8 pass in the suite, and the pin and only-copy red-proofs are above.
   - **Gates (1.90.0):** `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` exit 0: 46 binaries, 1,680 passed, 0 failed, 24 ignored, no `SKIP`. `just lint`, `just lint-no-allow`, `just forbid-unsafe` and `cargo fmt --check` exit 0. `just mutation-oracle` exit 0 (152 passed). `just validate`, `just cost-audit` and `just deny` (`licenses ok`) pass. Clippy on stable (rustc 1.100.1, `--all-targets -D warnings`) is clean in a fresh copy.
   - **No change under `src/`:** `git diff origin/main d2645b0 -- src Cargo.toml Cargo.lock` is empty.
   - **CI:** `gh pr checks 74` at head `d2645b0`: 26 pass, including `oracle records are reproducible` (3m26s) and MSRV. `rust / test (with pinned ExifTool, oracle REQUIRED)` was still running when I last read it (in progress since 05:46Z), so it is not yet confirmed green. The same job passed at `59d1714`, and my local run of the same configuration passed. The orchestrator should confirm it before merge.

- **Tokens:** null. The orchestrator records the harness figure for this round.

### Cost self-report

- **Tokens (total):** null. The orchestrator records the harness figure for this subagent.
- **Estimated USD:** null
- **Duration (minutes):** about 60
- **Source of the number:** harness report (filled by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none found in the code. `oecf-sfr-dsd` (punch item 4) is a gap between the spec's two descriptions of the recorded set.
- **Follow-up work identified:**
  - If punch item 1 is deferred: a STAGE-007 backlog item for comparing undecoded values byte for byte (`-b` in a structured format, or a hex dump of the placed value), and for lossless decoding of ExifTool's output across all record harnesses that use `from_utf8_lossy`.
  - SSHORT-sized-4 is a shared fault only the digests and unit tests see; worth a line in the self-check gap backlog item.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The brief's "flip a byte inside a `(Binary data ...)` value" pointed at a case that occurs only on the pinned line; the larger gap was the lossy decode, which the brief did not mention.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. A rule that oracle output is captured losslessly would have caught punch item 1's third case at design.

3. **If you did this task again, what would you do differently?**
   — Start the scratch mutant copies in the background at the outset; they were the slowest part and independent of the reading.
