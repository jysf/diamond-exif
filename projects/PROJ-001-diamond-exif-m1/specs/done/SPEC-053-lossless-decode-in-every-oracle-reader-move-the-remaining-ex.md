---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-053
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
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
  to_agent: claude-sonnet-5-5      # HANDOFF-141
  created_at: 2026-12-07

references:
  decisions: [DEC-023]             # [DEC-NNN, DEC-MMM]
  constraints: [test-before-implementation]
  related_specs: [SPEC-026, SPEC-050, SPEC-051]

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
value_link: "No test that compares or records ExifTool output decodes it lossily (STAGE-014 success criterion 3)."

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
  tokens_estimate: 600000            # M: ~34 call sites, a guard, one record; repo M median 571,222
  sessions:
    - cycle: build
      handoff: HANDOFF-141
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 148981
      estimated_usd: null
      duration_minutes: 16
      recorded_at: 2026-12-07
      notes: "tokens_total left null: the orchestrator records the harness figure. See Execution notes for deviations (guard file-count floor 80, not 100). tokens_total 148,981 and duration_minutes 16 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 51 tool uses, duration_ms 901,239, 15.0 minutes rounded up), replacing the builder estimate of 60 minutes. estimated_usd null."
    - cycle: verify
      handoff: HANDOFF-142
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 185097
      estimated_usd: null
      duration_minutes: 20
      recorded_at: 2026-12-07
      notes: "Approved at 5adbc7e (code identical to green 96a586a); guard-shape residuals listed in the Handback. tokens_total 185,097 and duration_minutes 20 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 51 tool uses, duration_ms 1,192,224, 19.9 minutes rounded up), replacing the verifier estimate of 45 minutes. estimated_usd null."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-07
      notes: "Main-loop, not separately metered (design and ship are counted in STAGE-014's orchestration cost at its close). PR #99 was merged before the ship commit, so the ship records land in a follow-up PR."
  totals:
    tokens_total: 334078
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-07
---

# SPEC-053: Lossless decode in every oracle reader: move the remaining ExifTool readers off from_utf8_lossy and re-record what changes

## Context

AGENTS.md §15 requires every comparison against the oracle to decode the oracle's output losslessly: "bytes that are not UTF-8, and control bytes, are escaped, never replaced". SPEC-026 put `decode_lossless` into the block judge (`tests/support/exif_block_judge.rs`), and SPEC-051 moved the block sweeps onto it. Every other reader of ExifTool's output still uses `String::from_utf8_lossy`, which turns each invalid byte into U+FFFD, so two outputs that differ only in such a byte compare equal. One committed record is already lossy: `tests/oracle-fixtures/exiftool-strip/com-over-embedded.txt` holds U+FFFD on 6 lines (`File:Comment` of the `com-over-embedded` shape, whose COM holds raw JPEG marker bytes). jysf chose this separate spec at STAGE-014 frame (2026-12-07).

### Measured at design (`149a862`, ExifTool 13.55, scratch clone, reverted)

**The population.** `grep -rc "from_utf8_lossy(" tests examples` gives 108 occurrences. They fall into three classes:

| class | rule | sites |
|---|---|---|
| **A. ExifTool output that a test compares or records** | decode with `decode_lossless` | 33, listed below |
| **B. A committed record file read back** | strict `std::str::from_utf8` (records are written from `String`, so always UTF-8) | 1: `tests/jpeg_oracle.rs:459` |
| **C. Not ExifTool output, or a diagnostic only** | may stay lossy, each marked `// lossy-ok: <reason>` | the rest. They cover: the test binary re-running itself (`run_self_without_exiftool`, the `tools.rs` timeout child, `strip_memory`'s `/usr/bin/time` child), `ps` output, our CLI (`cli_tree.rs`), `cargo build` stderr in `probe.rs`, chunk and carrier codes and canaries in names and assert messages (`strip*.rs`, `webp_carriers.rs`, `png_oracle.rs:807`, `fuzz_layout.rs`), our own fixture bytes (`i3_shapes.rs:246`), and the render checker's messages. |

**Class A, by file (line numbers at `149a862`):**

| file | lines |
|---|---|
| `tests/support/tools.rs` | 175 (`exiftool_version`), 211 (`run_exiftool_raw`), 230, 231 (`run_exiftool_full`) |
| `tests/support/strip_records.rs` | 112, 113 |
| `tests/support/tiff_records.rs` | 91, 92 |
| `tests/support/i3_records.rs` | 244, 245, 307 |
| `tests/support/sweep.rs` | 155 |
| `tests/support/audit_tags.rs` | 365, 374 |
| `tests/inventory_oracle.rs` | 170, 171 |
| `examples/oracle_record.rs` | 393, 419, 501, 619, 620, 665, 666 |
| `tests/strip_png_sweep_live.rs` | 236 |
| `tests/strip_webp_sweep_live.rs` | 162, 246 |
| `tests/strip_png_live.rs` | 127 |
| `tests/strip_webp_live.rs` | 169, 940 |
| `tests/audit_png_webp_oracle.rs` | 767, 854 |
| `tests/real_shapes.rs` | 92 |
| `tests/strip_png_webp_oracle.rs` | 771 |

**The re-record.** In a scratch clone I moved `decode_lossless` into `tools.rs` and switched the recorder paths of class A to it: `tools.rs`, `strip_records`, `tiff_records`, `i3_records`, `sweep`, `audit_tags`, `inventory_oracle` and `oracle_record`.
- **What it changed:** `just oracle-record` ran in 2 min 38 s and changed exactly one file, `exiftool-strip/com-over-embedded.txt`, on 6 lines. Each line's U+FFFD runs became escapes: `before-����.i…` became `before-\xff\xd8\xff\xe1.i…`.
- **What it left alone:** every other record, the 610 Exif block records included, is byte-identical.
- **Why so little changes:** outside `exiftool-exif-block/`, no committed record holds a backslash, so `decode_lossless`'s `\` → `\\` rule changes nothing either.
- **Tests:** `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` passed on the prototype: 51 binaries, 0 `SKIP` lines.

**Why this matters.** `strip_oracle.rs`'s `strip_records_replay_and_reproduce` compares a live re-record with the committed text. Under the lossy decoder, a changed invalid byte in that COM (for example 0xD8 → 0xD9) reads as the same U+FFFD and passes.

## Goal

Every ExifTool output that a test compares or records is decoded by the one `decode_lossless`, which now lives in `tests/support/tools.rs`. Every committed record file is read strictly. Every remaining `from_utf8_lossy(` in `tests/` and `examples/` is marked with its reason, and a guard enforces the marks. `com-over-embedded.txt` is re-recorded without U+FFFD, and a changed invalid byte in that comment is shown red.

## Inputs

- `AGENTS.md` §15 (the lossless rule) and `tests/support/exif_block_judge.rs` (`decode_lossless` and its doc).
- `tests/exif_block.rs`:
  - `exif_block_judge_is_the_only_copy` (~1582). It asserts that the judge holds `pub fn decode_lossless(` and that no other block file holds `fn decode_lossless(`.
  - `sweep_decode_fault` and the SPEC-051 guard (~1657–1720).
- Every class A site above, and the class B site.
- `tests/strip_oracle.rs` (`strip_records_replay_and_reproduce`, ~270); `tests/support/strip_records.rs` (`run_exiftool`, ~106); `tests/support/strip_shapes.rs` (`com-over-embedded`, ~1040–1095).
- `just oracle-record`.

## Outputs

| what | where | value |
|---|---|---|
| `pub fn decode_lossless(bytes: &[u8]) -> String` | `tests/support/tools.rs` | moved from the judge with its doc. One change: its valid-prefix step decodes with `std::str::from_utf8` (`valid_up_to` makes the prefix valid by construction), so it holds no `from_utf8_lossy(` and needs no mark. |
| re-export | judge | `pub use crate::tools::decode_lossless;` replaces the judge's own copy. Every includer of the judge then needs `tools` at its crate root; `tests/exif_block.rs` gains `#[path = "support/tools.rs"] mod tools;`. |
| `exif_block_judge_is_the_only_copy` | `tests/exif_block.rs` | asserts the judge holds `pub use crate::tools::decode_lossless;`, and no longer holds `pub fn decode_lossless(`. |
| class A sites | listed above | `decode_lossless(&out.stdout)` (or `&out.stderr`), through `tools::` where not in `tools.rs`. Drop `.into_owned()`, since it already returns `String`. Update the docs of `run_exiftool_raw` and `run_exiftool_full`, which say "lossy UTF-8". |
| class B site | `tests/jpeg_oracle.rs:459` | `std::str::from_utf8(&bytes)`, failing with the record's name. |
| class C sites | every other `from_utf8_lossy(` in `tests/` and `examples/` | a `// lossy-ok: <reason>` comment on the same line or the line directly above. The reason is one of `not ExifTool output` or `diagnostic only`, optionally followed by a few words. |
| the guard | new `tests/lossless_decode.rs` | see AC4. |
| record | `tests/oracle-fixtures/exiftool-strip/com-over-embedded.txt` | re-recorded; only its 6 `File Comment` lines change. |
| CHANGELOG | `[Unreleased] → Changed` | one entry (AC7). |

## Acceptance Criteria

- [ ] **AC1. One decoder.**
  - `tests/support/tools.rs` holds the only `fn decode_lossless(` under `tests/` and `examples/`; the guard checks this.
  - The judge re-exports it.
  - `exif_block_judge_is_the_only_copy` and the SPEC-051 guard pass, updated as in Outputs.
  - The unit tests of `decode_lossless` move with it into `tools.rs`'s test module or `tests/lossless_decode.rs`, wherever they now are. They cover valid UTF-8, an invalid byte becoming `\xNN`, a truncated sequence at the end, and `\` becoming `\\`.
- [ ] **AC2. Class A and B.** Every site in the class A table decodes with `decode_lossless`, and the class B site decodes strictly. `grep -n "from_utf8_lossy(" ` on each class A file finds only marked class C lines.
- [ ] **AC3. Re-record.**
  - `just oracle-record` changes exactly `tests/oracle-fixtures/exiftool-strip/com-over-embedded.txt`, on its 6 `File\tComment` lines, and nothing else under `tests/oracle-fixtures/`.
  - The file no longer holds U+FFFD (`grep -c $'\xef\xbf\xbd'` gives 0), and no file under `tests/oracle-fixtures/` holds U+FFFD.
  - `strip_records_replay_and_reproduce` and every other replay test pass.
- [ ] **AC4. The guard.** `tests/lossless_decode.rs` has these tests:
  - **`every_lossy_decode_is_marked`.** At test time it reads every `.rs` file under `tests/` and `examples/` (from `CARGO_MANIFEST_DIR`). It fails, naming file and line, for each line holding `from_utf8_lossy(` that has no `lossy-ok:` on that line or the line directly above, and for each `lossy-ok:` whose reason starts with neither `not ExifTool output` nor `diagnostic only`.
  - **`decode_lossless_has_one_definition`.** Exactly one file defines `fn decode_lossless(`, and it is `tests/support/tools.rs`.
  - **`the_guard_is_red_on_a_planted_lossy_decode`.** It runs the check function on in-memory texts:
    - an unmarked `String::from_utf8_lossy(&x)` is caught, naming the file;
    - a marked one passes;
    - a marker with another reason is caught;
    - a second `fn decode_lossless(` is caught.
  - **`the_guard_sees_every_file`.** The scan finds at least 100 `.rs` files, among them `tests/support/tools.rs` and `examples/oracle_record.rs`. It also finds at least 70 marked lines; the handback states the exact count.
- [ ] **AC5. Live red on a changed invalid byte.** New test `strip_reader_sees_a_changed_non_utf8_byte` in `tests/strip_oracle.rs`, live, honouring `DIAMOND_EXIF_REQUIRE_ORACLE`. It takes the `com-over-embedded` shape's bytes and a copy with one byte of the COM payload changed: the `0xd8` right after `before-\xff` becomes `0xd9`. The test finds `before-` in the bytes and asserts the byte there before changing it. It reads both through `strip_records::run_exiftool`, asserts the `Comment` lines differ, and asserts the original's line holds `\xff\xd8`.
- [ ] **AC6. No change elsewhere.**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` passes, with 0 `SKIP` lines.
  - `just lint`, `cargo +stable clippy --all-targets -- -D warnings` and `cargo fmt --check` are clean.
  - `src/`, `fuzz/` and the DECs are unchanged.
- [ ] **AC7. CHANGELOG.** One `[Unreleased] → Changed` entry. It says:
  - every ExifTool reader in the tests now decodes losslessly;
  - one record (`com-over-embedded.txt`, 6 lines) was re-recorded and no longer holds U+FFFD;
  - remaining lossy decodes are marked, and a guard enforces the marks.
- [ ] **AC8. Red without the fix.** On a scratch copy, not committed, in three variants, the tests named must fail:
  - `strip_records::run_exiftool` reverted to `from_utf8_lossy`: AC5 fails, because the lines compare equal, and the replay fails on `com-over-embedded`.
  - One class A site's `decode_lossless` replaced by an unmarked `from_utf8_lossy`: `every_lossy_decode_is_marked` fails, naming it.
  - A second `fn decode_lossless(` added: `decode_lossless_has_one_definition` fails.

  The builder records each outcome.

## Failing Tests

Written in design. The builder adds them first, sees them red, then implements.

- **`tests/lossless_decode.rs`** (new): `every_lossy_decode_is_marked`, `decode_lossless_has_one_definition`, `the_guard_is_red_on_a_planted_lossy_decode`, `the_guard_sees_every_file` (AC4). At red, `every_lossy_decode_is_marked` fails on the unmarked sites and `decode_lossless_has_one_definition` fails (the definition is in the judge).
- **`tests/strip_oracle.rs`**: `strip_reader_sees_a_changed_non_utf8_byte` (AC5). At red it fails because both readings give the same U+FFFD line.
- **`tests/exif_block.rs`**: `exif_block_judge_is_the_only_copy`, updated (AC1).

## Non-Goals

- `from_utf8_lossy` in `src/` or `fuzz/`: other crates and other rules.
- Changing what any test compares, or any selector, record format or comparison rule. Only the decoding changes.
- Decoding the output of our own processes (CLI, test binary, `ps`, `time`) losslessly: class C.
- AGENTS.md wording: the stage close decides whether the guard is codified there.

## Notes for the Implementer

- `decode_lossless` escapes `\` as `\\`. Outside `exiftool-exif-block/`, no committed record holds a backslash (measured), so the re-record is the one file. If a live comparison now fails on a doubled backslash, stop and report; do not loosen the decoder.
- `tools.rs` is `#![allow(dead_code)]`, so files that include it and do not call `decode_lossless` stay clean.
- `examples/oracle_record.rs` includes `tools` already; use `tools::decode_lossless`.
- The guard reads files at test time, so a new file is covered without a list. Skip `target/`. Read only `tests/` and `examples/`.
- In `tests/exif_block.rs`, the existing guard lines hold `from_utf8_lossy` in strings. Only the planted `String::from_utf8_lossy(&x)` (~1714) has the call shape `from_utf8_lossy(`; mark it `// lossy-ok: diagnostic only (a planted fault)`. Build any planted text in the new guard so its own source does not trip the check, for example with `concat!`.
- The re-record takes about 2 min 40 s. Run it once, at green, and check `git status` straight after.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Count every number the spec states from the same measurement that produced it. The design measured the call sites (108) and the re-record carefully, but the guard's floor ("at least 100 `.rs` files") was a guess; `tests/` and `examples/` hold 87. The builder set the floor at 80 and said so, and the verifier accepted it because the named-file check is what catches a scan of `tests/` alone. This is SPEC-050's lesson in a third form: design must measure every input and population it names, thresholds included.

2. **Does any template, constraint, or decision need updating?**
   — No change made here. "Measure every input and population at design" now has three instances in STAGE-014 (SPEC-052 counts, SPEC-050 live shapes, SPEC-053 file floor); it goes to the stage close's signals walk.

3. **Is there a follow-up spec I should write now before I forget?**
   — Optional, S: harden the guard in `tests/lossless_decode.rs` against shapes the verifier listed as bypasses, none present today: a call split across lines, `.map(String::from_utf8_lossy)`, a mark inside a string literal, `pub(crate) fn decode_lossless(`, `from_utf8().unwrap_or_default()`, and a mark that belongs to another line. Offered at the stage close, not written now.

4. **Where was the worst defect caught?**
   — build

5. **What can a user do now that they couldn't before?**
   — Before, the strip records and every other non-block ExifTool reader in the tests decoded output lossily, so a changed invalid byte (0xD8 → 0xD9 in `com-over-embedded`'s COM) read as the same U+FFFD and the replay passed; now those readers escape such bytes as `\xNN`, the 6 re-recorded lines carry `\xff\xd8\xff\xe1`, and `strip_reader_sees_a_changed_non_utf8_byte` is red on that change, while all 72 remaining lossy decodes are marked and a guard enforces the marks.
