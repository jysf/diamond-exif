---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-051
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: XS                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: XS            # stamped at ship: what it ACTUALLY took, same scale.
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
  to_agent: claude-sonnet-5-5      # HANDOFF-131; (any agent — see docs/porting.md)
  created_at: 2026-12-07

references:
  decisions: [DEC-014]
  constraints: [oracle-must-be-shown-red, exiftool-never-linked, test-before-implementation]
  related_specs: [SPEC-025, SPEC-026, SPEC-041, SPEC-053]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-014's <capability>". Optional; null is acceptable.
value_link: "The block's ExifTool sweeps can no longer compare two different readings as equal (STAGE-014: checks that see more)."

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
  tokens_estimate: 300000            # XS, test-only; SPEC-043 (XS, a text guard) took 770,807 from open-ended rounds, so the text guard here is closed in writing
  sessions:
    - cycle: build
      handoff: HANDOFF-131
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 109262
      estimated_usd: null
      duration_minutes: 10
      recorded_at: 2026-12-07
      notes: "tokens_total left null by the builder: it cannot see its own spend. tokens_total 109,262 and duration_minutes 10 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 29 tool uses, duration_ms 599,224). Red a4e7053, green 40a3671, PR #94 at 8914cf8."
    - cycle: verify
      handoff: HANDOFF-132
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 123950
      estimated_usd: null
      duration_minutes: 11
      recorded_at: 2026-12-07
      notes: "tokens_total null: the verifier cannot see its own spend; the orchestrator records the harness figure. Approved at 0563a8c (code unchanged since 40a3671). tokens_total 123,950 and duration_minutes 11 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 43 tool uses, duration_ms 678,234), replacing the verifier's estimate of 40 minutes."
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
    tokens_total: 233212
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-07
---

# SPEC-051: Lossless decode in the older sweep tests: `exif_block_sweep_live.rs` (SPEC-025) and `exif_block_order_sweep_live.rs` (SPEC-041) still read ExifTool's output with `from_utf8_lossy`, the fault SPEC-026 verify round 1 found in the block judge; move them onto `tests/support/exif_block_judge.rs`'s `decode_lossless`. Noted at SPEC-026 ship

## Context

`tests/exif_block_sweep_live.rs` (SPEC-025) and `tests/exif_block_order_sweep_live.rs` (SPEC-041) read ExifTool's output with `String::from_utf8_lossy`, the fault SPEC-026 verify round 1 found in the block judge and AGENTS.md §15 forbids (signal `oracle-probe-filters-hide-differences`, codified at STAGE-007): two outputs that differ only in a byte that is not UTF-8 decode to the same text, so a comparison of them passes. Noted at SPEC-026 ship; STAGE-014's first spec. jysf kept it narrow on 2026-12-07; every other oracle reader is SPEC-053.

### Measured at design (2026-12-07, scratch clone of `4c1837d`, Rust 1.90.0, ExifTool 13.55, `DIAMOND_EXIF_REQUIRE_ORACLE=1`)

- **No byte is lost today.** With a probe on every decode in the two files, both live sweeps ran (46 s together, all tests green): 118 reads, every one valid UTF-8 (115 JSON listings in the order sweep, the reader pass's 2 listings and the writer pass's stderr in the SPEC-025 sweep). This spec is preventive: a later ExifTool, payload or shape that prints a non-UTF-8 byte must not compare equal by accident.
- **The baseline the build must reproduce.** The SPEC-025 sweep prints `writer pass: 1178 sources; 26 refused (22 with `No size tag`), 2 changed, 1 lost, 1149 unchanged`, `reader pass: 2 sources whose listing changes`, `sweep: 1178 sources; ExifTool offset-carrying 24; 4 further omissions, all MakerNotes or documented extras`.
- **The judge's `decode_lossless` cannot read JSON.** It escapes `\` as `\\` (so `\xNN` is unambiguous). In `exiftool -j` text, `\"` inside a string would become `\\"`, and `skip_value` (`tests/exif_block_order_sweep_live.rs:233`) would end the string at that quote. So the order sweep decodes its JSON strictly: valid UTF-8 or a loud error, never replaced.
- **`tests/support/sweep.rs` is not in scope.** Its `exiftool_listx` is lossy too, but seven test files include it, the PNG and WebP strip sweeps among them, which do not include the judge. It moves to SPEC-053 with the other shared readers.

### The decode sites (the classes this spec covers)

| # | File:line at `4c1837d` | What is read | Feeds | Becomes |
|---|---|---|---|---|
| D1 | `exif_block_sweep_live.rs:366` | reader pass stdout (`-a -G1 -s -n -u`) | the before/after listing comparison | `read_listing(&[u8])` = `listing(&decode_lossless(..))` |
| D2 | `exif_block_sweep_live.rs:304` | writer pass stderr | `Error:` classification by file | `decode_lossless` |
| D3 | `exif_block_order_sweep_live.rs:394` | `-j -n -b -a -G1 -u` stdout | `parse_json`, the cross-order comparison | `json_text(&[u8]) -> Result<String, String>`: `std::str::from_utf8`, or an `Err` naming the byte offset and the bytes around it (`decode_lossless` of a short window) |
| D4 | `exif_block_order_sweep_live.rs:400` | stderr in the "no complete listing" error | an error message only | `decode_lossless` |

## Goal

Every decode of ExifTool's output in the two block sweeps is lossless: the reader listing through the judge's `decode_lossless`, the JSON strictly, and a non-UTF-8 byte is shown to reach the comparison (or stop it) rather than vanish.

## Inputs

- `tests/exif_block_sweep_live.rs`, `tests/exif_block_order_sweep_live.rs`
- `tests/support/exif_block_judge.rs` (`decode_lossless`, `#![allow(dead_code)]`, depends only on `std` and `exif_core::write::BlockIfd`)
- `tests/exif_block.rs` (`exif_block_judge_is_the_only_copy`, the pattern for the text guard)

## Outputs

- The two sweep files include the judge (`#[path = "support/exif_block_judge.rs"] mod exif_block_judge;`) and use `decode_lossless`; D1 to D4 changed as the table says; two new pure functions, `read_listing` and `json_text`.
- Non-live unit tests in each sweep file (run without ExifTool) and one text guard in `tests/exif_block.rs`.
- No change to `src/`, to the judge, to `tests/support/sweep.rs`, to any record, or to what the live sweeps assert.

## Acceptance Criteria

- [ ] **AC1. D1 and D2.** The SPEC-025 sweep's reader pass parses `read_listing(&out.stdout)`, and its writer pass classifies `decode_lossless(&wrote.stderr)`.
- [ ] **AC2. D3 and D4.** `exiftool_json` returns `json_text(&out.stdout)?` (a run whose output is not UTF-8 is an `Err`, like an alarm-killed run, and the test fails naming it); the stderr in its error text goes through `decode_lossless`.
- [ ] **AC3. A non-UTF-8 byte reaches the comparison** (unit tests, no ExifTool):
  - `read_listing` of two outputs for the same file name that differ only in one byte of a value line (`0xFF` in one, `0xFE` in the other) gives two different listings; the same bytes twice give equal listings (the control).
  - `json_text` of a valid JSON array returns it unchanged; with a `0xFF` inside a string it returns an `Err` whose text names the byte's offset.
  - **Shown red:** with D1 or D3 put back to `from_utf8_lossy` (in the red commit, the two functions are stubs that decode lossily), each test fails: the two listings compare equal, and `json_text` returns `Ok`.
- [ ] **AC4. A closed text guard.** A test in `tests/exif_block.rs`, `block_sweeps_decode_losslessly`, checks each of the two sweep files: its text contains no `from_utf8_lossy`, contains `mod exif_block_judge;`, and holds no `fn decode_lossless(` of its own. **Its classes are the two files and those three rules;** a red-proof per file runs the check on that file's text with one `String::from_utf8_lossy(&x)` inserted and requires it to fail naming the file. That is the whole guard: it does not try to catch an alias, a re-export or a hand-rolled replacement loop (accepted residuals, named in the test's doc comment; AC3 guards the paths that matter by behaviour).
- [ ] **AC5. The sweeps still say the same.** Both live sweeps pass under `DIAMOND_EXIF_REQUIRE_ORACLE=1` and the SPEC-025 sweep prints the three baseline lines above unchanged; record the order sweep's summary lines before and after, also unchanged.
- [ ] **AC6. Gates.** `just lint`, `just lint-fuzz`, `cargo fmt --check`, clippy on stable 1.100.1 with `--all-targets -D warnings`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (no `SKIP`), `just validate`. `git diff --quiet origin/main -- src/ fuzz/ tests/oracle-fixtures/ tests/support/` holds.

## Failing Tests

Written first, red before the change:
- `exif_block_sweep_live.rs`: `read_listing_keeps_a_non_utf8_byte` (red: the stub decodes lossily, so the two listings are equal).
- `exif_block_order_sweep_live.rs`: `json_text_refuses_a_non_utf8_byte` (red: the stub returns `Ok`) and `json_text_passes_valid_json_unchanged` (green from the start: the control).
- `exif_block.rs`: `block_sweeps_decode_losslessly` (red: both files still hold `from_utf8_lossy`) and its two red-proofs (green from the start, since they plant the fault).

## Non-Goals

- `tests/support/sweep.rs` and every other oracle reader (SPEC-053).
- Changing `decode_lossless`, the judge, or what either sweep asserts.
- A non-UTF-8 payload in the sweeps' shapes: the payload classes (NUL-free, NUL-led, `UNICODE ` prefix, CJK) are unchanged.

## Notes for the Implementer

- The two sweeps run about 46 s together with ExifTool; run them in the background.
- `decode_lossless` is `pub` in a `#[path]` module with `#![allow(dead_code)]`: include it, don't copy it (AC4 and `exif_block_judge_is_the_only_copy`).
- `json_text`'s error window: a few bytes either side of the bad one, through `decode_lossless`, so the message itself is lossless.
- Never pass `-m` to ExifTool; ExifTool is run, never read.

---

## Reflection

1. **What would I do differently next time?**
   — Nothing large. Probing every decode live at design (118 reads, all valid UTF-8) settled that this was preventive and found the one real hazard before the build: `decode_lossless` doubles backslashes, which would have corrupted the order sweep's JSON, so that path decodes strictly. The text guard was closed in writing at design, and verify approved in one round with no mutant requests. Next time the build handoff should say which numbers the handback must quote (red output, red-proof messages, before/after summary lines, gates); HANDOFF-131's handback left them out and the verifier recorded them instead.

2. **Does any template, constraint, or decision need updating?**
   — No DEC changes. The closed-guard pattern (rules and files named, residuals accepted in writing, behaviour tests carrying the real protection) held: it is the counter-measure for the lesson `text-guards-over-config-invite-open-ended-mutant-rounds`, and this is one more spec where it kept verify to one round. Not a new signal.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new one. Both sweeps still read part of ExifTool's output through `tests/support/sweep.rs`'s lossy `exiftool_listx`; that is already SPEC-053's scope.

4. **Where was the worst defect caught?**
   — design

5. **What can a user do now that they couldn't before?**
   — none (test-only). Before: the two Exif-block sweeps decoded ExifTool's output with `from_utf8_lossy`, so two readings differing only in a non-UTF-8 byte compared equal. After: they decode losslessly (or refuse, for JSON), shown red against lossy stubs; the live sweep summaries are byte-identical before and after.
