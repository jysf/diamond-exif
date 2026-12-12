---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-050
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-014
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-sonnet-5-5      # HANDOFF-137
  created_at: 2026-12-07

references:
  decisions: [DEC-023]             # [DEC-NNN, DEC-MMM]
  constraints: [test-before-implementation]
  related_specs: [SPEC-026, SPEC-041, SPEC-051]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-051]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-014's <capability>". Optional; null is acceptable.
value_link: "The block judge sees a changed byte inside a value ExifTool prints as (Binary data N bytes) (STAGE-014: a judge that sees every byte)."

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 400000            # S: judge helpers, five call sites, four records; SPEC-049 (XS) took 227,750
  sessions:
    - cycle: build
      handoff: HANDOFF-137
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 224057
      estimated_usd: null
      duration_minutes: 26
      recorded_at: 2026-12-07
      notes: "tokens_total left null by the builder: the orchestrator records the harness figure. tokens_total 224,057 and duration_minutes 26 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 65 tool uses, duration_ms 1,559,729, 25.99 minutes rounded up), replacing the builder estimate of 120 minutes. estimated_usd null."
    - cycle: verify
      handoff: HANDOFF-138
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 178894
      estimated_usd: null
      duration_minutes: 20
      recorded_at: 2026-12-07
      notes: "tokens_total left null by the verifier: the orchestrator records the harness figure. Verdict PUNCH LIST: 3 S items, all tests only; the code itself verified sound. tokens_total 178,894 and duration_minutes 20 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 62 tool uses, duration_ms 1,151,406, 19.2 minutes rounded up), replacing the verifier estimate of 45 minutes. estimated_usd null."
    - cycle: build
      handoff: HANDOFF-139
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 97287
      estimated_usd: null
      duration_minutes: 9
      recorded_at: 2026-12-07
      notes: "tokens_total left null by the builder: the orchestrator records the harness figure. tokens_total 97,287 and duration_minutes 9 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 19 tool uses, duration_ms 522,774, 8.7 minutes rounded up). estimated_usd null."
    - cycle: verify
      handoff: HANDOFF-140
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 115868
      estimated_usd: null
      duration_minutes: 16
      recorded_at: 2026-12-07
      notes: "tokens_total left null by the verifier: the orchestrator records the harness figure. Verdict APPROVED at 8ec1117: M5, M6, M7 (and M7 split into its three rules) now red; M1, M3, M8 still red; all gates green. tokens_total 115,868 and duration_minutes 16 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 32 tool uses, duration_ms 928,368, 15.5 minutes rounded up; the final notification, which superseded interim ones of 103,670 and 107,776 tokens), replacing the verifier estimate of 30 minutes. estimated_usd null."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-07
      notes: "Main-loop, not separately metered (design and ship are counted in STAGE-014's orchestration cost at its close)."
  totals:
    tokens_total: 616106
    estimated_usd: 0.00
    session_count: 5
shipped_at: 2026-12-07
---

# SPEC-050: Judge undecoded blobs by content: ExifTool's `-n` list mode prints an undecoded UNDEFINED or BYTE value only as `(Binary data N bytes)`, so the block judge cannot see a changed byte of the same length (16 lines in the SPEC-026 records: 4 on the `precedence` pin, 12 in `oecf-sfr-dsd`); `-b` sees it but replaces the `-H` listing. Found at SPEC-026 verify round 1

## Context

The block judge (`tests/support/exif_block_judge.rs`, SPEC-025/041/026) compares ExifTool's reading of a placed Exif block with its reading of the source. It reads ExifTool's `-a -G1 -s -n -H -u -ec` list mode. For a value ExifTool does not decode, that mode prints only `(Binary data N bytes, use -b option to extract)`. Two files whose value differs in one byte of the same length print the same line, so the judge passes a placed block that changed the bytes. The judge's own doc lists this as "STILL BLIND".

The committed records hold 16 such lines in 4 files: `precedence-le.txt` and `precedence-be.txt` (2 each, the `DeviceSettingDescription` pin) and `oecf-sfr-dsd-le.txt` and `oecf-sfr-dsd-be.txt` (6 each: 0x8828 and 0xA40B in the source and two same-order placed files). `grep -c "Binary data"` over `tests/oracle-fixtures/exiftool-exif-block/` gives exactly these.

`-b` prints the bytes, but in list mode it replaces the listing with raw values. In JSON mode it gives each value as a string: `base64:...` for bytes that are not printable text, and the text itself otherwise.

### Measured at design (ExifTool 13.55, scratch files, reverted)

Two little-endian TIFFs, `a.tif` and `b.tif`, with an Exif IFD holding ISO, a 16-byte 0x8828, a 10-byte 0xA40B and a BYTE[6] 0xF1F1. They differ only in the last byte of 0xA40B (`0x13` against `0x63`).

- **The blind spot.** The judge's selectors print the same four lines for both files. 0xA40B is `(Binary data 10 bytes, use -b option to extract)` in each, so the judge cannot tell them apart.
- **`-j -b`.** `exiftool -j -b -a -G1 -s -n -u ...` gives `"ExifIFD:DeviceSettingDescription": "base64:CgsMDQ4PEBESEw=="` for `a.tif`, which decodes to bytes 0x0A–0x13. A value the list prints as numbers (BYTE[6] `1 2 3 4 5 250`, BYTE[40]) stays numbers in JSON, not base64.
- **Printable bytes.** A 10-byte UNDEFINED `HELLOWORLD` lists as `(Binary data 10 bytes, ...)`, but JSON gives the plain string `"HELLOWORLD"`, not `base64:`. A value holding `"`, `\` and `é` comes out as a JSON string with `\"` and `\\` escapes.
- **Duplicates.** Two 0xA40B entries in one IFD give two list lines. JSON with `-G1` keeps only one key. With `-G1:4` it keeps both: `"ExifIFD:Copy1:DeviceSettingDescription"` (the first in the list) then `"ExifIFD:DeviceSettingDescription"` (the second). JSON gives them in the list's order.
- **No other route.** `-args -b` writes the raw bytes with no names, so it cannot be paired with the list.

The order sweep (`tests/exif_block_order_sweep_live.rs`, SPEC-041) already runs `exiftool -j -n -b -a -G1 -u` and has a small JSON scanner (`skip_value`, `parse_json`) and a strict decoder (`json_text`). The crate has no dev-dependencies, so there is no `serde_json` or base64 crate.

## Goal

The block judge compares every value ExifTool prints as `(Binary data N bytes, use -b option to extract)` by its bytes. The listing keeps its form: for such a line only, a second ExifTool run in JSON with `-b` supplies the bytes, and the line's value becomes `(Binary data N bytes: <2N lower-case hex digits>)`. A one-byte change inside such a value turns the judge red, live and in replay. Only the 16 record lines change, so the records stay far inside `SIZE_LIMIT`.

## Inputs

- `tests/support/exif_block_judge.rs`: `SELECTORS`, `selector_args`, `decode_lossless`, `parse_line`, `listing`, `DIFFS` (the `precedence/le` and `precedence/be` pins) and the module doc ("STILL BLIND").
- `tests/exif_block_order_sweep_live.rs`: `skip_value` (~236), `parse_json` (~289), `blob_len` (~346), `json_text` (~413).
- The five call sites that run ExifTool for the judge. Each builds `selector_args()` plus the files, calls `tools::run_tool_with_limit("exiftool", &args, last, limit)` and decodes with `decode_lossless`:
  - `tests/exif_block_live.rs` ~178;
  - `tests/exif_block_oracle.rs` `read_live` ~433;
  - `tests/exif_block_policy_live.rs` ~292 and ~553;
  - `tests/support/exif_block_records.rs` `record_shape` ~622. The recorder removes its files right after the run, so the blob run must come before that.
- `tests/exif_block_oracle.rs`: `judge_is_red_on_shape` (~511), `exif_value_offset` (~588), `must_fail` / `section_mut` / `first_entry` (the comparator red tests, ~214–245) and `exif_block_records_replay` (~77).
- `tests/support/exif_block_shapes.rs` ~1368: `oecf-sfr-dsd` (0xA40B is `two_shorts(2, 1, b"X\0\x01\x00\x02\x00")`, 10 bytes) and `precedence` (0xA40B is `[0, 1, 0, 2]` in both orders).
- `just oracle-record` (`cargo run --example oracle_record`) re-records every oracle.

## Outputs

| what | where | value |
|---|---|---|
| `BLOB_SELECTORS: [&str; 11]` | judge | `-j -b -a -G1:4 -s -n -u -Warning -ExifIFD:All -GPS:All -InteropIFD:All`. No `-m` (DEC-023), no `-H`, no `-ec`. |
| `blob_selector_args() -> Vec<String>` | judge | `BLOB_SELECTORS` owned, like `selector_args`. |
| `skip_value`, `json_text` | judge | moved here from the order sweep, unchanged; the order sweep imports them. One copy each. |
| `has_blob(text: &str) -> bool` | judge | whether any line's value is `(Binary data N bytes, use -b option to extract)` (N decimal digits). |
| `fill_blobs(list: &str, json: &str) -> Result<String, String>` | judge | see "fill_blobs" below. |
| `read_block_text(run: impl FnMut(&[String]) -> Result<Vec<u8>, String>) -> Result<String, String>` | judge | `run(&selector_args())`, decoded with `decode_lossless`. If `has_blob`, it calls `run(&blob_selector_args())`, applies `json_text`, then `fill_blobs`. Otherwise it returns the text unchanged, and the second run is not made. |
| the five call sites | above | each passes a closure that appends its files to the given selectors and runs ExifTool under its existing limit, to `read_block_text` in place of its own run and `decode_lossless`. |
| `DIFFS` `precedence/le` and `precedence/be` | judge | the 0xA40B pin value becomes `(Binary data 4 bytes: 00010002)` in both. |
| module doc | judge | the "STILL BLIND" item is replaced by one saying how blobs are read (the second run, the line form, the pairing and its checks). |
| 4 records | `tests/oracle-fixtures/exiftool-exif-block/` | `precedence-{le,be}.txt` and `oecf-sfr-dsd-{le,be}.txt`. Only their 16 `(Binary data` lines change, each to the hex form. No other record and no other line changes; `# args:` is unchanged. |
| CHANGELOG | `[Unreleased] → Changed` (test harness) | one entry (AC7). |

### `fill_blobs(list, json)`

`list` is the decoded `-H` text of one run and `json` is the `-j -b` text of the same files.

1. **Sections.** Split `list` into per-file sections by `======== <path>` headers. Split `json` into per-file objects in order: each object's ordered `(key, raw value)` pairs, with `SourceFile` unquoted. Use `skip_value` for the scan. Unlike `parse_json`, it must keep order and every key.
2. **Pairing.** For each section holding a blob line, find the JSON object whose `SourceFile` equals the header path. For each `(group, name)` that has a blob line, pair the section's lines for that `(group, name)` with the object's keys for it, both in order of appearance. A key matches when it is `group:name` or `group:CopyN:name`. A blob line under no header is an `Err`, as is a section with no matching object.
3. **Bytes.** The paired raw JSON value must be a JSON string. If it is `"base64:..."`, base64-decode it (standard alphabet, `=` padding, strict). Otherwise JSON-unescape it (`\" \\ \/ \b \f \n \r \t \uXXXX`, surrogate pairs; strict) and take its UTF-8 bytes.
4. **Rewrite.** If the bytes' length is the `N` of the line, replace the line's value (after its ` : `) with `(Binary data N bytes: <hex>)`. Every other line is kept byte for byte.
5. **Errors.** Every failure is an `Err` naming the file, the `(group, name)` and the cause. The causes are: unequal counts for a `(group, name)`, a missing key, a value that is not a string, invalid base64 or escape, and a length that is not `N`.

## Acceptance Criteria

- [ ] **AC1. Unit behaviour of `fill_blobs`** (no ExifTool). With hand-written list and JSON texts:
  - (a) A base64 blob is rewritten to the hex form.
  - (b) A plain-text blob (`HELLOWORLD`) and an escaped one (`\"q\\é`, 5 bytes in UTF-8) are rewritten from their UTF-8 bytes.
  - (c) Two lines of one `(group, name)` pair with `Copy1:` then the plain key, in order.
  - (d) Each of these is an `Err`: a length mismatch, a missing key, a count mismatch, invalid base64, and a blob line under no header.
  - (e) A listing with no blob line has `has_blob == false`, and `fill_blobs` returns it byte for byte.
- [ ] **AC2. Live red on a changed blob byte.** `exif_block_judge_is_red_on_changed_blob_byte`: `judge_is_red_on_shape` on `oecf-sfr-dsd/le` flips the last byte of 0xA40B's out-of-line value (`exif_value_offset(b, 0xA40B) + 9`, xor `0x01`). The control passes. The corrupted file fails with an "entries differ" message naming `DeviceSettingDescription`.
- [ ] **AC3. Live red on a second blob in the same file.** As AC2, on 0x8828 (16 bytes: `02 00 02 00`, then `A\0B\0`, then 0x01–0x08; its JSON is `base64:`), flipping the byte at offset 4 of its out-of-line value (`'A'` xor `0x02`). Red, naming `Opto-ElectricConvFactor`. Together with AC2 this shows each of two blob lines in one file is paired with its own bytes.
- [ ] **AC4. Records.** `just oracle-record` re-records. `git diff --stat` touches exactly the 4 records named in Outputs, with 16 lines changed, each from `(Binary data N bytes, use -b option to extract)` to `(Binary data N bytes: <hex>)` with N unchanged. No committed record under `exiftool-exif-block/` still holds `use -b option to extract`; `exif_block_records_replay` asserts this. The records' total bytes stay under `SIZE_LIMIT`, and the handback states the new total. `exif_block_records_replay` and `exif_block_records_reproduce_live` pass.
- [ ] **AC5. Comparator red in replay.** `exif_block_comparator_is_red_when_blob_byte_changed` uses `must_fail`. In `oecf-sfr-dsd-le.txt`'s `placed same 8` section, change one hex digit of the 0xA40B line. `check_record` is red.
- [ ] **AC6. No change elsewhere.** All tests in the five call-site files, `exif_block_order_sweep_live` (now importing `skip_value` and `json_text`) and the whole `cargo test` suite pass under `DIAMOND_EXIF_REQUIRE_ORACLE=1`, with no `SKIP` line. Clippy (1.90.0 and stable) and fmt are clean. Fuzz smoke is not affected (no `src/` or fuzz change).
- [ ] **AC7. CHANGELOG and doc.** One `[Unreleased]` entry: the ExifTool block judge now compares undecoded values by their bytes, through a second `-j -b` run, with 16 record lines re-recorded. The judge's module doc no longer says "STILL BLIND" for blobs.
- [ ] **AC8. Red without the fix.** With `read_block_text` changed to skip the blob run (return the plain decoded text):
  - AC2 and AC3 fail, because the judge passes the corrupted file;
  - AC5 fails, because the old records have no hex to change;
  - the replay fails, because `use -b option to extract` is present.

  The builder runs this and records each outcome in the handback.

## Failing Tests

Written in design. The builder adds them first, sees them red, then implements.

- **`tests/exif_block_oracle.rs`**
  - `fill_blobs_writes_base64_blob_bytes_as_hex`, `fill_blobs_writes_text_blob_bytes_as_hex`, `fill_blobs_pairs_copies_in_order`, `fill_blobs_refuses_a_bad_pairing` (each `Err` case of AC1(d)), `fill_blobs_leaves_a_listing_without_blobs_unchanged`: AC1.
  - `exif_block_judge_is_red_on_changed_blob_byte`: AC2.
  - `exif_block_judge_is_red_on_changed_oecf_byte`: AC3.
  - `exif_block_comparator_is_red_when_blob_byte_changed`: AC5.
  - `exif_block_records_replay`: add the assertion that no record holds `use -b option to extract` (AC4).

## Non-Goals

- Changing the list-mode selectors or the `# args:` line: every record but these four stays as it is.
- The SPEC-025 sweep (`exif_block_sweep_live.rs`) and its own `listing`. It is not the block judge, and it compares listings of zeroed pointed-at bytes, not placed blocks.
- The order sweep's equal-length rule for blobs (`blob_len`). That is its design (the table of tags ExifTool prints as undecoded bytes), not the judge. Only `skip_value` and `json_text` move.
- `from_utf8_lossy` in the other oracle readers (SPEC-053).
- Any `src/`, fuzz or DEC change.

## Notes for the Implementer

- `decode_lossless` doubles every `\` in the list text. A header path has none (the scratch dirs are plain), and the placeholder holds none. The JSON is read with `json_text` (strict UTF-8), never `decode_lossless`. The order sweep's `json_text` doc explains why.
- Match the JSON object by the full header path, as passed on the command line. `listing` itself keys by the last path component; that does not change.
- JSON lists a file's keys in the list's order (measured with duplicates). The pairing relies on that, and the length check guards it: a misordered pair of different lengths fails loudly.
- Only `(group, name)`s that hold a blob line are paired. Other keys (`SourceFile`, numbers, warnings) are ignored.
- `-G1:4` changes only the JSON keys. The list run keeps `-G1`.
- Base64 and JSON unescape are small and test-local. Write them in the judge with the five-lint style the tests use. No new dependency.
- Expected cost: the blob run happens only for a run whose listing holds a blob line (two shapes of the recorded set, and whatever live-only shapes have one). Any shape that newly needs it shows in the live test as a hex line; a pairing failure is loud, never a skip.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Measure the population of call sites, not only the two shapes the records name. The design measured ExifTool's JSON on hand-made files and the 16 record lines, but the builder found two cases the design had not run: a one-entry blob that JSON gives as a bare number (8 `row-masked-*` live shapes) and DNGPrivateData, which `-j -b` drops under `Group:All` (`policy/every-category/le`). Both failed loudly and were fixed in build, and the verifier confirmed both. A design run of `read_block_text` over every live shape would have found them first. This is SPEC-052's lesson again (measure what you inherit), applied to inputs rather than counts.

2. **Does any template, constraint, or decision need updating?**
   — No change made. The punch list (3 test-only items, mutants M5 path, M6 group, M7 base64) shows a spec that states a rule in prose ("match by the full path", "strict base64") should name a test for each rule; the design's Failing Tests listed AC-level tests but not one per stated rule. Recorded for the stage close's signals walk.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. SPEC-053 (lossless decode in every other oracle reader) is next in the stage. The SPEC-025 sweep's own `listing` and the order sweep's equal-length blob rule were non-goals and stay as designed.

4. **Where was the worst defect caught?**
   — verify

5. **What can a user do now that they couldn't before?**
   — Before, the ExifTool block judge passed a placed block whose undecoded value (DeviceSettingDescription, OECF and the like) had a changed byte of the same length, since ExifTool listed it only as `(Binary data N bytes)`; now the judge compares those values byte for byte, and a one-byte change in 0xA40B or 0x8828 of a placed file is red, live and in replay (16 record lines now carry the bytes as hex).

