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
  id: HANDOFF-138
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-050

project:
  id: PROJ-001
  stage: STAGE-014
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
  verdict: punch-list             # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 178894             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 20
  branch: chore/spec-050-judge-binary-blobs-by-content
  pr: https://github.com/jysf/diamond-exif/pull/97
  completed_at: 2026-12-07         # YYYY-MM-DD
  notes: "tokens_total left null by the verifier: the orchestrator records the harness figure. Verdict PUNCH LIST: 3 S items, all tests only; the code itself verified sound. tokens_total 178,894 and duration_minutes 20 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 62 tool uses, duration_ms 1,151,406, 19.2 minutes rounded up), replacing the verifier estimate of 45 minutes. estimated_usd null." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-07
---

# HANDOFF-138: Judge undecoded blobs by content (SPEC-050) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-050 to an independent `claude-opus-5-5` (verifier) for the **verify** cycle. You did not build this. Review it cold, and check every claim against git and disk yourself; do not take the build handback's numbers on trust.

- **PR:** #97, branch `chore/spec-050-judge-binary-blobs-by-content`.
- **Design:** `77bb44d`.
- **Build commits:** red `13ed157`, green `1845df0`. The handback commit `ff85a7e` follows, then the orchestrator's cost commit.

The change is test-harness only. Read ExifTool's output this way: in `-n` list mode it prints an undecoded value as `(Binary data N bytes, use -b option to extract)`. The judge now runs ExifTool a second time on those files (`-j -b`) and writes each such value's bytes into the line as `(Binary data N bytes: <hex>)`. 4 records (16 lines) are re-recorded.

You make no code changes: you return one verdict.

## Context the Receiving Agent Needs

### Primary

1. `AGENTS.md` §12 and §15 ("During verify").
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-050-judge-undecoded-blobs-by-content-exiftool-s-n-list-mode-prin.md`**: Context, Measured at design, Outputs, the `fill_blobs` steps, AC1 to AC8, Failing Tests and Non-Goals.
4. The build handback: `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-137-*.md`, above all its two deviations.
5. `tests/support/exif_block_judge.rs`, the whole file, not only the diff.
6. The five call sites:
   - `tests/exif_block_live.rs`;
   - `tests/exif_block_oracle.rs` `read_live`;
   - `tests/exif_block_policy_live.rs` (two sites);
   - `tests/support/exif_block_records.rs` `record_shape`.

   Also read `tests/exif_block_order_sweep_live.rs`, which now imports `skip_value` and `json_text`.
7. The new tests in `tests/exif_block_oracle.rs`, and the 4 changed records.

### Branch contents you should expect

- **Code diff against `origin/main`:**
  - `tests/support/exif_block_judge.rs`;
  - the five call-site files and the order sweep;
  - `tests/exif_block_oracle.rs`;
  - `CHANGELOG.md` (one entry).
- **Records:** exactly `tests/oracle-fixtures/exiftool-exif-block/{precedence,oecf-sfr-dsd}-{le,be}.txt`, 16 lines, plus `projects/`.
- Nothing under `src/`, `fuzz/` or `decisions/`. Anything else is a finding.

### What to check

1. **The two build deviations first.** The builder added them beyond the spec; decide whether each is sound or a design change that needs routing back.
   - **(a) A bare JSON number is taken as a one-entry blob's text.** For the `row-masked-*` shapes, 0xA40B or 0x8828 is a BYTE or SHORT of count 1: the list prints `(Binary data 1 bytes …)` and `-j -b` gives an unquoted `1`.
     - Reproduce it with ExifTool.
     - Is "the number's text as the bytes" a faithful reading of the value? Would a changed byte show as a changed line?
     - Does the length check still guard the pairing?
     - Could a SHORT of count 1 (2 bytes) give a number whose text length equals N by chance, or not?
     - Are arrays, objects, `true`/`false` and `null` still `Err`?
   - **(b) Each blob tag is named on the command line.** `-j -b` with `Group:All` drops DNGPrivateData (0xC634, `policy/every-category/le`), so `read_block_text` appends `-Group:Name` for each tag with a blob line.
     - Reproduce the drop with ExifTool.
     - Check that naming a tag cannot add or reorder keys in a way that breaks the in-order pairing, including when a name appears twice (Copy keys) or in two groups.
     - Check how `-Group:Name` is formed for an unknown tag (`Exif_0xNNNN`) and for an InteropIFD or GPS tag.
     - Is `BLOB_SELECTORS` still exactly the spec's 11 entries, with no `-m`?
2. **Red then green.**
   - At `13ed157` the new tests fail for the spec's reasons.
   - At the tip, everything passes.
   - **Show red independently.** In a scratch clone of the tip, make `read_block_text` skip the blob run: AC2 and AC3 must fail live, and so must the records' `reproduce_live`.
   - Try at least three more mutants and record which test catches each. Candidates:
     - pair by `(group, name)` but take the LAST key, not in order;
     - drop the length check;
     - accept any JSON value as text;
     - write the hex in upper case;
     - match the JSON object by the last path component instead of the full path.
3. **`fill_blobs` soundness.** Check each of these:
   - base64 strictness: invalid characters, bad padding, a length that is not a multiple of 4;
   - the JSON unescape (`\uXXXX`, surrogates, lone surrogates);
   - a header path holding characters that `decode_lossless` or JSON would escape;
   - a list value containing ` : `;
   - lines that are not blobs, which must be kept byte for byte;
   - every failure is an `Err`, never a skip or a panic on ExifTool output.
4. **AC2 and AC3, live red.** The flipped offsets are inside the intended values, the control passes, and the messages name the tags.
5. **AC4, records.**
   - `git diff origin/main -- tests/oracle-fixtures/` is the 16 lines, with N unchanged and the hex matching the shapes' bytes. Derive 0xA40B and 0x8828 for `oecf-sfr-dsd` in both orders, and `00010002` for `precedence`, from `tests/support/exif_block_shapes.rs`.
   - Run `just oracle-record` in your scratch clone; it must change nothing.
   - Check the total bytes against `SIZE_LIMIT`.
   - The replay asserts that no `use -b option to extract` remains.
6. **AC5, AC7 and AC8.** Check:
   - the comparator red test;
   - the CHANGELOG entry and module doc;
   - the builder's AC8 account (note its explanation of why AC5 and the replay pass on the green tree with the blob run skipped).
7. **Blob-run counts.** The handback gives `exif_block_live` 26 of 1952, `policy_live` 10 of 68 and `oracle` 8 of 622. These were counted with temporary counters; a spot check is enough.
8. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (0 `SKIP` lines);
   - `just validate`;
   - `just cost-audit`;
   - `git diff --quiet origin/main -- src/ fuzz/ decisions/`;
   - `gh pr checks 97`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Clippy also runs on stable 1.100.1.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Do scratch and mutation work under `/private/tmp/claude-501/spec050-verify/`, in a clean clone with its own `CARGO_TARGET_DIR`.
  - In the worktree you may run tests, but you must leave `git status` clean apart from your handback edit.
  - Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST or ❌ REJECTED. A punch list sizes each item S, M or L, names the file and line, and says what would fix it. Write the evidence for each check into this file's `## Handback`.

## Out of Scope

- Making fixes (the orchestrator routes them).
- The list-mode selectors, `exif_block_sweep_live.rs`, the order sweep's `parse_json` / `blob_len`, and SPEC-053's readers.
- `src/`, fuzz, DECs.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `verdict`;
   - `basis: agent-result`;
   - `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section.
3. Set `handoff.status` and `handback.status` → `completed`.
4. Commit on the branch, ending the message with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence for each check.

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-050-judge-binary-blobs-by-content`, PR #97 (not merged, no auto-merge).
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes, AC1 to AC8 as written. Three pairing and decoding rules that the spec and the module doc state have no test: a mutant breaking each one passes the whole suite. See the punch list.
- **For `verify`:** ⚠ PUNCH LIST. 3 items, each S and each tests only. The code is sound as it stands at `0197860`.

Verified at tip `0197860` (green `1845df0` plus two docs commits). Scratch clone `/private/tmp/claude-501/spec050-verify/clone`, mutants in `.../mut`, each with its own `CARGO_TARGET_DIR`. ExifTool 13.55, `RUSTUP_TOOLCHAIN=1.90.0`, never `-m`.

**Branch contents.** `git diff --name-only origin/main` lists 15 files:
- `CHANGELOG.md`;
- the judge;
- the five call-site files and the order sweep;
- `tests/exif_block_oracle.rs`;
- the 4 records;
- 4 files under `projects/`.

`git diff --quiet origin/main -- src/ fuzz/ decisions/` passes. Nothing unexpected is in the diff.

**1(a). Deviation: a bare number as a one-entry blob's text. Sound.** Reproduced with scratch TIFFs (`exiftool` run only):
- ExifTool's `N` is the length of the number's printed text, not the byte count:
  - SHORT 1: `(Binary data 1 bytes` and `-j -b` gives `1`;
  - SHORT 300: `3 bytes`, `300`;
  - SSHORT -5: `2 bytes`, `-5`;
  - LONG 4294967295: `10 bytes`;
  - RATIONAL 1/3: `12 bytes`, `0.3333333333`;
  - FLOAT max: `20 bytes`, `3.40282346638529e+38`;
  - DOUBLE 1.0: `1 bytes`, `1`.
- A SHORT of count 2 lists `(Binary data 3 bytes` and its JSON is the string `"1 2"`, which takes the ordinary string path.
- So `N` is never the 2-byte width of a SHORT, and a match "by chance" cannot arise: the length check compares the text with ExifTool's own text length, and it still guards the pairing (mutant M2 below).
- The text is what ExifTool prints for the value, so a changed value changes the text, and so the hex (`1`→`31`, `2`→`32`).
- Array, object, `true`, `false` and `null` each give `Err` `not a string or a number` (scratch probe).
- `is_number` also accepts some non-JSON tokens, such as a bare `e`. ExifTool never emits these, and the length check still applies; this is a note, not an item.

**1(b). Deviation: each blob tag named on the command line. Sound.**
- The drop reproduces. A scratch TIFF with `DNGPrivateData` (0xC634) in the Exif IFD lists it as `(Binary data 2 bytes`. `-j -b ... -ExifIFD:All` gives no key for it. Adding `-ExifIFD:DNGPrivateData` gives `"ExifIFD:Copy1:DNGPrivateData": "AB"` and the plain key.
- Naming a tag adds no keys, including for repeated tags. With two 0xA40B and two 0xC634, naming both gives exactly 2 keys each, `Copy1:` first in file order. With three 0xA40B the order is `Copy1`, `Copy2`, plain, which is the list order. Naming the tags before `All` reorders keys across names but never within one name, and the pairing is per name.
- Two groups: a 0xA40B in ExifIFD and one in InteropIFD give the keys `ExifIFD:DeviceSettingDescription` and `InteropIFD:Copy1:DeviceSettingDescription`. `key_matches` takes `group:` strictly, so each group pairs with its own key.
- Selector form:
  - `-InteropIFD:DeviceSettingDescription` works, including a bare number under `Copy1`;
  - `-GPS:GPS_0xf1f3` works;
  - `-ExifIFD:Exif_0xf1f1` works.
- Unknown tags (`Exif_0xNNNN`, `GPS_0xNNNN`, at 3 to 400 bytes) list as escaped text, never as a blob, so that form does not arise in practice.
- `BLOB_SELECTORS` is exactly the spec's 11 entries, with no `-m`, `-H` or `-ec`. A named selector is always `-{group}:{name}`, built from a list line, so it cannot be `-m`.
- Mutant M8 (drop the named selectors) is caught: 5 tests in `exif_block_policy_live` fail with `ExifIFD:DNGPrivateData: no key in the JSON`, and so does `read_block_text_makes_the_second_run_only_for_a_blob`.
- Note on ordering: `judge` sorts lines before it compares them. So even a swap of two same-length copies of one name could not change a verdict.

**2. Red then green.**
- **At `13ed157`:** `exif_block_oracle` gives 28 passed, 10 failed, for the spec's reasons:
  - the 6 AC1 tests (`unimplemented` / `has_blob`);
  - AC2 and AC3 `the judge passed the corrupted file`;
  - AC5 `the line holds no hex: ... use -b option to extract)`;
  - the replay `records that still hold use -b option to extract: [4 records]`.
- **At the tip:** everything passes (gates below).
- **Mutants**, on the tip's judge, `exif_block_oracle` unless named:

| mutant | outcome | caught by |
|---|---|---|
| M0 `read_block_text` skips the blob run (AC8) | red | `..._red_on_changed_blob_byte` and `..._red_on_changed_oecf_byte` (`the judge passed the corrupted file`); `exif_block_records_reproduce_live` (`oecf-sfr-dsd-le.txt: differs ... at line 6`, `precedence-le.txt ... line 9`, ...); `read_block_text_makes_the_second_run_only_for_a_blob` |
| M1 pair every line with the LAST key | red | `fill_blobs_pairs_copies_in_order` |
| M2 drop the length check | red | `fill_blobs_reads_a_number_as_its_text`, `fill_blobs_refuses_a_bad_pairing` |
| M3 any JSON value taken as text | red | `fill_blobs_refuses_a_bad_pairing` (the `[1,2,3]` case) |
| M4 upper-case hex | red | `fill_blobs_writes_base64_...`, `..._text_...`, `..._pairs_copies_in_order`. Replay and reproduce do not catch it: the recorded hex holds no `a`–`f`. |
| M5 match the object by the last path component | **survives** (oracle 40/40) | none |
| M6 `key_matches` ignores the group (`any:name`) | **survives** (oracle 40/40, `exif_block_live` 12/12) | none |
| M7 base64 accepts non-zero unused bits | **survives** (oracle 40/40) | none |
| M8 no `-Group:Name` selectors | red | `exif_block_policy_live` ×5 and the read_block_text unit test |

**3. `fill_blobs` soundness.** Checked directly with a scratch test that calls `fill_blobs` (not committed). All results are as the spec requires.
- **base64:** each of these is an `Err`:
  - non-zero unused bits (`AQJ=`, `AR==`);
  - 3 characters (`AQI`, `===`);
  - `=` in the middle (`AQ=D`);
  - padding before the last group;
  - `A===`;
  - URL alphabet `-`;
  - a space.

  `AQID`, `AQI=` and `AQ==` decode.
- **JSON unescape:**
  - `éé` gives `c3a9c3a9`;
  - the surrogate pair `😀` gives `f09f9880`;
  - a lone high surrogate, a lone low surrogate, a high surrogate followed by junk, a short `\u12` and `\q` each give an `Err`;
  - `\/` gives `2f`.
- **Header path:** a path holding `"` and `é` pairs (JSON `\"` and `é`). A path holding `\` is a loud `Err`, `no JSON object has this SourceFile`, because `decode_lossless` doubles it. The spec's Notes accept this, as the scratch paths have none.
- **A value containing ` : `:** a non-blob `UserComment : a : b\\x00\r`, a non-entry line and the blob line all come out byte for byte, with only the blob rewritten.
- **Errors:** every failure is an `Err` naming the file and `group:name`. Nothing panics: the one `get_mut` is guarded, and `truncate` takes a suffix that `parse_line` returned.
- **Cosmetic, not an item:** the message repeats `group:name` once (`fail()` prefix plus the key).

**4. AC2 and AC3, live red.**
- AC2 flips `+9`, the last byte of the 10-byte 0xA40B (two SHORTs, then `X\0 01 00 02 00`).
- AC3 flips `+4` of 0x8828, and asserts that the byte is `'A'` first.
- The control `good.tif` must pass (`assert_eq!(run("good.tif"), Ok(()))`).
- Each test asserts `entries differ` together with its own tag name, and both pass at the tip.
- Under M0 both fail with `the judge passed the corrupted file`.

**5. AC4, records.**
- `git diff origin/main --stat -- tests/oracle-fixtures/` shows the 4 named files, 16 insertions and 16 deletions. `N` is unchanged on every line.
- The hex values come from `tests/support/exif_block_shapes.rs`:
  - 0x8828 = `two_shorts(2,2,"A\0B\0"+01..08)` gives `02000200410042000102030405060708` (le) and `00020002410042000102030405060708` (be), ×3 each;
  - 0xA40B = `two_shorts(2,1,"X\0"+01 00 02 00)` gives `02000100580001000200` (le) and `00020001580001000200` (be), ×3 each;
  - `precedence` 0xA40B `[0,1,0,2]` gives `00010002`, ×4.
  - All 16 match.
- `just oracle-record` in the scratch clone wrote 610 exif-block records (807,687 bytes) and changed nothing (`git status` clean). 807,687 is under `SIZE_LIMIT` 1,500,000.
- No exif-block record holds `use -b option to extract`, and the replay asserts it. Other oracle dirs (`exiftool-strip-webp`) still hold the phrase, and they are out of scope.

**6. AC5, AC7 and AC8.**
- **AC5:** red at `13ed157` (`the line holds no hex`). It passes at the tip.
- **AC7:**
  - The CHANGELOG has one `[Unreleased] → Changed` entry naming the second run, the hex form, `Err`-never-skip and the 16 lines in 4 records.
  - The module doc no longer says `STILL BLIND`, and it documents the second run, the named tags and the pairing.
  - `read_block_text`'s doc line (568) exceeds the usual wrap width, but fmt passes. Not an item.
- **AC8:** the builder's account is accurate, and I reproduced it. On the green tree with the blob run skipped, AC2, AC3, `reproduce_live` and the read_block_text unit test fail. AC5 and the replay pass, because they read the committed hex records; they were red at `13ed157`.

**7. Blob-run counts.** Temporary `eprintln!` counters on the tip, reverted, match the handback exactly:

| test file | `read_block_text` calls | blob runs |
|---|---|---|
| `exif_block_live` | 1952 | 26 |
| `exif_block_policy_live` | 68 | 10 |
| `exif_block_oracle` | 622 | 8 |

**8. Gates at tip `0197860`** (scratch clone):
- `just lint` exit 0.
- `just lint-fuzz` exit 0, and `git status` clean after.
- `cargo fmt --check` exit 0.
- `cargo +stable clippy --all-targets -- -D warnings` (cargo 1.100.1) exit 0.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` exit 0: 1800 passed, 0 failed, 26 ignored, 0 `SKIP` lines.
- `just validate`: 54 artifacts valid, 241 parse.
- `just cost-audit` passes.
- `git diff --quiet origin/main -- src/ fuzz/ decisions/` passes.
- `just decisions-audit --changed origin/main` is advisory only: DEC-001, 003 and 007 are path matches on the test files, and DEC-024 on the CHANGELOG. None is affected by a test-harness change. DEC-023 (no `-m`) holds.
- `gh pr checks 97` (at `0197860`): 28 of 28 pass, including `test (with pinned ExifTool, oracle REQUIRED)` and `oracle records are reproducible`.

### Punch list (each S, tests only, in `tests/exif_block_oracle.rs`)

1. **S: `key_matches`'s group is untested (M6 survives).**
   - In `fill_blobs_pairs_copies_in_order` (~782), or in a new test, give one file a blob of `DeviceSettingDescription` in both `[ExifIFD]` and `[InteropIFD]`, of different lengths.
   - Use the JSON keys ExifTool really prints: `ExifIFD:DeviceSettingDescription` and `InteropIFD:Copy1:DeviceSettingDescription`, as measured above.
   - Assert that each line gets its own group's bytes. With the mutant this becomes a count mismatch `Err`.
2. **S: object matching by full path is untested (M5 survives; the spec's Notes require the full path).**
   - Add a case with two headers `/d1/a.tif` and `/d2/a.tif` and objects with different 1-byte values.
   - Assert that `01` goes to `/d1` and `02` to `/d2`. The real code passes this (probed); the mutant pairs both with `/d1`.
3. **S: strict base64 beyond a bad character is untested (M7 survives).**
   - Extend `fill_blobs_refuses_a_bad_pairing` (~810) with `"base64:AQJ="` (non-zero unused bits), `"base64:AQI"` (length not a multiple of 4) and `"base64:AQ==AQID"` (padding before the last group).
   - Each must be an `Err` containing `base64`.
   - It may also take a lone surrogate `"\ud83d"` as an `escape` case. That case passes today but has no test.

No item needs a design change. Both deviations are sound, measured and covered by mutation.

### Cost self-report

- **Tokens (total):** null. This agent has no count of its own; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 45 (estimate)
- **Source of the number:** harness report (to be recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none by the verifier. I agree with the builder's two deviations (1(a) and 1(b) above); neither needs routing back as a design change.
- **Follow-up work identified:**
  - the 3 S test items above. Optional: tighten `blob_bytes`'s `is_number` to the JSON number grammar.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The handoff's mutant list pointed at the gaps directly.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. One thing would have helped: AC1(d) could have listed each rule the spec names (the group in the key, the full path, base64 strictness) as an `Err` case, not only the bad-character case.

3. **If you did this task again, what would you do differently?**
   — Start the 10-minute full test run first, and do the mutants and the ExifTool probes in a second clone while it runs. That is what I did, and it was the right order.
