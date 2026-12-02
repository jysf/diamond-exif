---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-026
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: L             # stamped at ship: what it ACTUALLY took, same scale.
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
  stage: STAGE-007
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-sonnet-5-5      # HANDOFF-096 (build, parts A and B)
  created_at: 2026-11-28

references:
  decisions: [DEC-005, DEC-014, DEC-015, DEC-023]
  constraints: [oracle-must-be-shown-red, exiftool-never-linked, test-before-implementation, no-new-top-level-deps-without-decision]
  related_specs: [SPEC-025, SPEC-041]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-025, SPEC-041]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-007's <capability>". Optional; null is acceptable.
value_link: "Proves STAGE-007's block with the oracle: a placed block reads back in ExifTool with the source's Exif, GPS and Interop values."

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
  tokens_estimate: 800000           # two builder parts plus a verify and a fix round; no library change, so below SPEC-025 (1.10M) and SPEC-041 (1.62M), but the probe mode and the records are new
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-11-28
      notes: "Main-loop design in the orchestrator session (d1fb0ea8): survey of what SPEC-025 and SPEC-041 already check live, the shared-fault measurement (a staged copy with DOUBLE sized 4) and the judge-gap runs, the spec, HANDOFF-096. Not metered per cycle; it is counted in STAGE-007's orchestration_cost at stage close."
    - cycle: build
      handoff: HANDOFF-096
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 396244
      estimated_usd: null
      duration_minutes: 27
      recorded_at: 2026-12-01
      notes: "Parts A and B, one subagent each (claude-sonnet-5-5). tokens_total and duration are the sums of the harness subagent results, filled by the orchestrator: A 194,717 tokens / 47 tool calls / 592 s; B 201,527 tokens / 64 tool calls / 1,019 s. The orchestrator's own change (d5e3be7, shared-2k-x1000 left out of the records after jysf answered exif-block-records-over-size-limit) is main-loop work, counted in STAGE-007's orchestration cost."
    - cycle: verify
      handoff: HANDOFF-097
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 228643
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2026-12-01
      notes: "Verdict against 59d1714 (PR #74). The orchestrator recorded the harness figure: 228,643 tokens, 74 tool calls, 800 s. PUNCH LIST, 4 items: 1 (M) the judge cannot see a value byte ExifTool masks (Binary data N bytes; control bytes printed as .) or that the harness decodes lossily (from_utf8_lossy: 820 lines in 154 of 608 records hold U+FFFD; ExifTool raw output differs, judge and records do not); 2 (L) AC6(f) stops-before-the-judge assertion is vacuous (green with the continue removed); 3 (L) exif_block_judge_is_the_only_copy misses a renamed pin table and does not scan exif_block_records.rs or examples/oracle_record.rs; 4 (L) oecf-sfr-dsd is neither recorded nor named as left out. AC1-AC10 hold; gates green (1,678 passed, no SKIP; mutation-oracle 152 passed); SRATIONAL-sized-4 shared fault caught by the judge; SSHORT-sized-4 passes the judge because ExifTool reads the same values."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 153094
      estimated_usd: null
      duration_minutes: 23
      recorded_at: 2026-12-02
      notes: "Verify round 1 fix round, one subagent: lossless decode of ExifTool's output and -ec (red 0971d13, green b29a65e; pins re-typed from the unmasked text, precedence split by source order), AC6(f) also edits a placed line, the only-copy check scans the records module and the recorder and catches a renamed pin table, oecf-sfr-dsd recorded (red 06983f0, green a983520). 610 records, 807,727 bytes. Pushed 0971d13..0c5fd65. The orchestrator transcribed the harness subagent result: 153,094 tokens, 48 tool calls, 1,365 s."
    - cycle: verify
      handoff: HANDOFF-097
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 272140
      estimated_usd: null
      duration_minutes: 15
      recorded_at: 2026-12-02
      notes: "Verify round 2, against d2645b0, the round-1 verifier resumed (its earlier context reloaded, which is most of the count): all four items fixed (corruptions now red, AC6(f) red without the continue, only-copy injections red, oecf-sfr-dsd recorded), pin re-typing hides nothing (checked against raw ExifTool and -b), decoder one to one (21 constructed and 200,000 random strings round-trip), no regression, all gates. Verdict approved (bb5723a). The orchestrator transcribed the harness subagent result: 272,140 tokens, 37 tool calls, 909 s."
  totals:
    tokens_total: 1050121
    estimated_usd: 0.00
    session_count: 5
shipped_at: 2026-12-02
---

# SPEC-026: ExifTool parity of a placed Exif block: test-only TIFF placer, DNG and TIFF fixtures, both byte orders, Interop and no-GPS cases, red-proofed

> **OUTLINE — `cycle: frame`.** This spec exists so its ID is stable and
> siblings can declare `depends_on: [SPEC-026]`. Capture **scope** (Context /
> Goal / Non-Goals) and **dependencies** only — the *approach* is designed
> just-in-time when this moves to `design`. Do not pre-design it here.

## Context

Third spec of STAGE-007 (PROJ-001). SPEC-025 (PR #71) and SPEC-041 (PR #73) built the block and its byte-order conversion, and each already runs ExifTool live on placed blocks: `tests/exif_block_live.rs` places every shape that builds at bases 8 and 1000, through the test placer `tests/support/exif_block_place.rs`, and compares ExifTool's reading of the placed file with its reading of the source, less the reported omissions. Both of those tests say in their headers that nothing they check is recorded or red-proofed, and that this is SPEC-026's job.

The consumer's acceptance (monorail-000, `docs/upstream/diamond-exif-requests.md`; monorail-000/DEC-075) and this repo's oracle discipline (constraint `oracle-must-be-shown-red`) need three things the live test does not give:

1. **Committed answers.** ExifTool's readings as records under `tests/oracle-fixtures/`, replayed by every `cargo test` without ExifTool and re-recorded byte for byte by CI's `oracle-records` job, so a change in what ExifTool prints shows up as a diff in review.
2. **Red-proofs.** The judge shown failing on edited records, on corrupted placed bytes, and on a library fault.
3. **The fault the self-check cannot see.** The design measured that the current judge misses it (*Design measurements*).

Cross-repo references are context only, never `depends_on` entries.

## Goal

The comparison of ExifTool's reading of a placed block with its reading of the source runs from committed records, needs no ExifTool to replay, has been shown red, and catches a library fault that the block's own readback self-check shares. It covers the four source-and-target byte-order pairs, DNG and TIFF sources, an Interop IFD, no GPS IFD and no Exif IFD.

## Design measurements (ExifTool 13.55, 2026-11-28)

These come from staged copies of the crate at 9006d6c in the scratchpad, with the live tests run under `DIAMOND_EXIF_REQUIRE_ORACLE=1`.

- **What is covered today.**
  - `placed_block_reads_as_source_in_exiftool`, the same-order run, compares `all_shapes()`: the SPEC-025 grid, the DNG and the JPEG Exif blob in both orders, 236 shapes.
  - Only the cross-order run adds `order_shapes()`, SPEC-041's 740 shapes. Those include `every-type`, which holds all 12 declared types, inline and out of line, in all three IFDs.
  - Both runs read with `-a -G1 -s -n -H -Warning -ExifIFD:All -GPS:All -InteropIFD:All`. That has no `-u`, so ExifTool does not print a tag it has no name for, and `every-type`'s 0xF1xx and 0xF2xx entries never reach the comparison.
- **A shared fault passes.** `type_size` in `src/tiff/types.rs` is used by both the walk and the self-check. In the staged copy it was changed so that DOUBLE (12) is sized 4.
  - The block still builds and `write` succeeds: the self-check reads the block with the same wrong size.
  - The same-order live judge, as it stands, passes.
  - The cross-order run fails, but only because SPEC-041's value decoder keeps its own width table, so the self-check refuses `every-type`. Same order has no such second table.
- **The same fault with both gaps closed.** The judge was given `-u` and the same-order run given `order_shapes()` too.
  - On the faulty copy, ExifTool reads `every-type`'s 0xF20C (DOUBLE, count 3) differently in the Exif, GPS and Interop IFDs, at both bases and in both source orders: 4 failures. For example, the source's `4.06383202045933e-303 1.01298026896548e-109 2.7450411792857e+84` reads as `4.06383202045933e-303 8.4296963314484e+232 8.42969283337264e+232` in the placed file.
- **Clean code with both gaps closed.** 976 shapes, 1,952 placed files, 1,660 with an entry.
  - The only difference is `precedence`, in both orders and at both bases: 4 failures. Its entry 0 is 0x8828 of type 0. ExifTool drops the source's Exif IFD silently, while the block leaves the entry out as `UnknownType` and the placed file prints UserComment (0x9286) and DeviceSettingDescription (0xA40B). That is the accepted difference of DEC-014's amendment of 2026-11-27, item 2 (type 0 in entry 0), and it needs a pin like `unknown-types`.
  - With `-u`, the cross-order run passes unchanged on clean code.
- **`-T -n -s3` is not the record format.** `-T` prints named tags only, so it cannot list every entry of an IFD or an unnamed id. The records use the live judge's list mode with `-u` added, as the strip records of SPEC-020, SPEC-022 and SPEC-039 do with their own list-mode options.

## Inputs

- **Decisions.**
  - DEC-014, with its amendments of 2026-11-27 (item 2 is the type-0 pin) and 2026-11-28.
  - DEC-015 (the offset contract the placer follows).
  - DEC-023 (no `-m`, FNV-1a record digests, no new dependency).
  - DEC-005 (the next-word is never followed).
- **Tests to change:**
  - `tests/exif_block_live.rs`: `DIFFS`, `SOURCE_NOT_RUN`, `listing`, `live`.
  - `tests/support/exif_block_place.rs`: the placer, unchanged.
  - `tests/support/exif_block_shapes.rs`: `grid`, `order_shapes`.
- **Record patterns to follow:**
  - `tests/strip_tiff_oracle.rs` with `tests/support/tiff_records.rs`;
  - `tests/strip_png_webp_oracle.rs` with `tests/support/i3_records.rs` (`fnv1a64`, the `# output:` digest line, replay recomputing the bytes);
  - `examples/oracle_record.rs`, `app.just` `oracle-record`, and the `.github/workflows/ci.yml` `oracle-records` job.
- **Red-proof apparatus:**
  - `tests/support/probe.rs` (`stage_probe_crate`, `inject_replace`, the build and run limits);
  - `tests/mutation_oracle.rs` (control first, then the mutant);
  - `tests/support/tools.rs` (`run_tool_with_limit`, `live_gate` and the loud skip).

## Outputs

- **New `tests/support/exif_block_judge.rs`.** The judge, moved out of `tests/exif_block_live.rs` and shared by the live test, the replay test and the recorder:
  - the selector list;
  - `listing` (ExifTool's `-H` text to lines by file);
  - the pins (`DIFFS`, `SOURCE_NOT_RUN`, `DNG_SUBIFD_GPS`, and the new `precedence` pin);
  - `judge(shape, omitted, source, placed) -> Result<(), Vec<String>>`.

  The selector list is the current one plus `-u`. No behaviour changes except `-u` and the new pin.
- **New `tests/support/exif_block_records.rs`.** The record format, its parser, `record_text`, and the set of recorded shapes.
- **New `tests/exif_block_oracle.rs`.** Replay, live re-record, the comparator red-proofs, the byte-corruption red-proof and the library-fault red-proof.
- **New records** in `tests/oracle-fixtures/exiftool-exif-block/`, one file per recorded shape, written by `examples/oracle_record.rs`.
- **Modified:**
  - `tests/exif_block_live.rs`: it uses the shared judge, and the same-order run also compares `order_shapes()`.
  - `tests/support/probe.rs`: a block mode, `run_probe_block(bin, file, base) -> Result<Vec<u8>, String>`, that prints the placed file the staged library makes (same order, at `base`) as hex, or the error.
  - `examples/oracle_record.rs`.
- **Docs:** `AGENTS.md`'s oracle paragraph names the new records, and a line goes under CHANGELOG `[Unreleased]`, in a Tests or Internal subsection (the same place SPEC-035's oracle change went, if that exists; otherwise under Changed). The README does not change. No library code changes.

### Record format

One file per shape, named from the shape name with `/` replaced by `-` (for example `every-type-le.txt`). It is UTF-8 with `\n` line ends:

```
# exiftool 13.55
# args: -a -G1 -s -n -H -u -Warning -ExifIFD:All -GPS:All -InteropIFD:All
# shape: every-type/le
## source
# input: <len> <fnv1a64 hex, 16 digits>
<ExifTool's lines for the source, file header line removed>
## placed same 8
# output: <len> <fnv1a64>
<lines>
## placed same 1000
...
## placed other 8
...
## placed other 1000
...
```

- **Which sections a record holds:**
  - A shape whose source is not run (`SOURCE_NOT_RUN`) has a `## source` section holding only `# not run: <reason>`.
  - A shape that builds in one order but is refused in the other records only the sections that exist, plus a `## placed other` line giving the typed refusal (`# refused: <Display>`).
- **What a record never holds:** the omissions. Replay recomputes them from the library, so the judge always compares ExifTool's recorded reading with what the library says it left out now.
- **Lines:** they are ExifTool's text with the per-file `========` header stripped, in ExifTool's order. Nothing is sorted or normalised in the file; the judge sorts.

### The recorded set

The records hold every shape of `all_shapes()` that builds, plus these families from `order_shapes()`, in both source orders:
- `every-type`;
- `precedence` and `precedence-9286-type13`;
- every `cfa-*` shape;
- every UNICODE-rule shape;
- `oecf-sfr-dsd`.

They leave out `order_shapes()`'s per-row table shapes (`row-kept-*`, `row-masked-*`). The live test and the order sweep cover those.

The builder prints the record count and the directory's size. If it is over 1.5 MB, the builder stops and reports, rather than trimming on its own.

*Revised at build (2026-12-01, question `exif-block-records-over-size-limit`, answered by jysf):* the set as written came to 21.8 MB, because `shared-2k-x1000/` (1,000 entries sharing one 2 KiB value, printed in full by ExifTool) was 10.5 MB per source order. It is left out of the records (`NOT_RECORDED`) and stays in the live test. The recorded set is 608 records, 798,805 bytes.

*Revised at verify round 1 (2026-12-02):* `oecf-sfr-dsd` (OECF, SFR and DeviceSettingDescription, the `ByteOrder` omissions) is a recorded family; the list above had left it out without naming it. The selectors also gain `-ec`, and ExifTool's output is decoded without loss. The recorded set is now 610 records, 807,727 bytes.

## Acceptance Criteria

"Four pairs" means a little-endian source to a little-endian block and to a big-endian block, and a big-endian source to each. Every shape is built in both source orders, and each record holds the same-order and the other-order block, so every record pair covers all four. "Placed" means placed by `tests/support/exif_block_place.rs` at the named base.

- [ ] **AC1. The judge is shared and sees every entry.**
  - `tests/exif_block_live.rs`, the replay test and the recorder all use `tests/support/exif_block_judge.rs`. No second copy of the selectors, the listing parser or the pins exists.
  - The selectors include `-u`.
  - The same-order live run compares `all_shapes()` and `order_shapes()`, and its count assertions rise to match (976 shapes and 1,952 files at the time of design).
- [ ] **AC2. The `precedence` difference is pinned, not tolerated.**
  - The pin names the shape, the mechanism (type 0 in entry 0; DEC-014's 2026-11-27 amendment, item 2) and the exact placed-only lines, UserComment and DeviceSettingDescription.
  - It applies in same order only. In cross order those two are `ByteOrder` omissions and the run already agrees.
  - The live runs are green on clean code with `-u`, and any other difference fails.
- [ ] **AC3. Records exist for the recorded set,** written only by `just oracle-record` (`examples/oracle_record.rs`), in the format above.
  - Running the recorder twice gives identical bytes.
  - CI's `oracle-records` job re-records and fails on any change. Its `git status --porcelain` check names four directories by hand (`exiftool`, `exiftool-inventory`, `exiftool-strip`, `exiftool-strip-tiff`). The recorder also writes `exiftool-strip-png` and `exiftool-strip-webp`, which the check does not name; that was found at this design, and SPEC-039's live reproduce test was their only guard.
  - The check becomes `tests/oracle-fixtures/` as a whole, so it covers the new directory and those two. At design, a full `just oracle-record` at 9006d6c with ExifTool 13.55 changed no file, PNG and WebP included, so widening the check should stay green.
- [ ] **AC4. Replay needs no ExifTool, and it judges every record.** For each record, replay does the following:
  - It rebuilds the shape and fails if the length or digest differs from `# input`.
  - It builds the plan in each order and writes and places it at each base, then fails if the length or digest differs from `# output`, or if a section exists for a block that is now refused, or is missing for one that now builds.
  - It runs the judge on the recorded lines with the omissions it just computed.

  Every record passes, and a printed summary gives the counts: records, placed sections, sections with at least one entry, and per pair.
- [ ] **AC5. Live re-recording reproduces every record byte for byte.**
  - Without ExifTool it prints `SKIP <test> — exiftool not on PATH` and passes, unless `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
  - Every ExifTool run has a wall-clock limit (`tools::run_tool_with_limit`).
  - `-m` is never passed.
  - 0x014A and the two-hop-cycle seed are never given to ExifTool.
- [ ] **AC6. The comparator is red on edited records,** with no ExifTool needed. Each case edits one committed record in memory and must fail with a message naming the shape and section:
  - (a) a placed line's value changed;
  - (b) a placed line removed;
  - (c) a placed line added for an entry the library reports as omitted;
  - (d) a placed `Warning` line the source did not print;
  - (e) a source line removed, which leaves an extra placed line;
  - (f) a `# output` digest changed, which replay must refuse before judging.

  Each case first runs the same record unedited and requires it to pass.
- [ ] **AC7. The judge is red on corrupted placed bytes** (live; it skips loudly without ExifTool). On `sample/le` placed at base 8, each corruption must turn the judge red, after a control run on the uncorrupted file passes:
  - (a) one value byte of a kept out-of-line RATIONAL is flipped;
  - (b) IFD0's 0x8769 pointer is moved by +2;
  - (c) the GPS IFD's entry count is lowered by one.
- [ ] **AC8. The judge catches a fault the self-check shares** (live; it skips loudly without ExifTool).
  - It stages the crate twice with `tests/support/probe.rs`: a control copy, and a mutant with `type_size`'s DOUBLE arm made 4 (`inject_replace`, needle-guarded).
  - For `every-type/le` and `every-type/be`, placed at base 8 in same order:
    - **Control:** the placed file equals the one the repo's library makes, and the judge passes.
    - **Mutant:** `write` succeeds, which is the point (the self-check is blind to it), and the judge fails naming 0xF20C in each of the ExifIFD, GPS and InteropIFD groups.
  - A test comment cites this spec's *Design measurements*.
- [ ] **AC9. Coverage is asserted, not assumed.** The replay test asserts that the recorded set contains, in each source order:
  - (a) a DNG source (`dng/le`, `dng/be`);
  - (b) a TIFF source with an Interop IFD;
  - (c) a block with no GPS IFD;
  - (d) a block with no Exif IFD (`gps-only`);
  - (e) an empty block (`neither`);
  - (f) at least one `ByteOrder` omission in the other-order section;
  - (g) at least one section of each of the four pairs with a non-empty entry list.

  Each check is computed from the records and the plans, not from a typed list of names, apart from the shape names given here.
- [ ] **AC10. Gates.** `just test`, `just lint`, `just mutation-oracle`, `just validate` and the CI-equivalent oracle run (`DIAMOND_EXIF_REQUIRE_ORACLE=1`) all pass on 1.90.0, and clippy is clean on stable. No file under `src/` changes, and no dependency is added.

## Failing Tests

Written to fail before the build, which adds them.

- **`tests/exif_block_live.rs`**
  - `placed_block_reads_as_source_in_exiftool`, extended (AC1, AC2): `-u`, `order_shapes()` in same order, and the `precedence` pin. It is red until the pin exists. That is the first commit of Part A, to show the gap.
- **`tests/exif_block_oracle.rs`**
  - `exif_block_records_replay` (AC4, AC9).
  - `exif_block_records_reproduce_live` (AC5).
  - `exif_block_comparator_is_red_when_{value_changed, line_removed, omitted_line_added, new_warning, source_line_removed, digest_changed}` (AC6).
  - `exif_block_judge_is_red_on_{flipped_value_byte, moved_exif_pointer, short_gps_count}` (AC7).
  - `exif_block_judge_catches_a_fault_the_self_check_shares` (AC8).
- **`tests/fuzz_layout.rs` or `tests/exif_block.rs`**
  - `exif_block_judge_is_the_only_copy` (AC1): source-text check that `exif_block_live.rs` and `exif_block_oracle.rs` hold no selector array or pin table of their own. Use a grep-style check like the existing mirror checks.

## Non-Goals

- **No library change.** A fault found here is reported and stops the build. It is not fixed in this spec. The pre-existing self-check gap from SPEC-041 verify (4 of 28,304 bit flips pass, offsets redirected to identical values) is a STAGE-007 backlog item, not this spec.
- **No recording of the per-row table shapes or the sweeps.** Those stay live only (SPEC-025 and SPEC-041 AC9(b)).
- **No `-T -n -s3` selector records** (see *Design measurements*).
- **No real camera files.** They cannot be committed, and the shapes are synthetic as SPEC-019 established.
- **No presets** (SPEC-027) and no release work.

## Notes for the Implementer

- **Keep the judge's behaviour while moving it.** Part A's first commit is the extended live test, red on `precedence`. The pin then makes it green. A diff of the judge's logic before and after the move should show only `-u` and the pin.
- **The record must not vouch for bytes the library no longer makes.** That is why replay checks digests before judging (the SPEC-039 lesson).
- **The probe block mode is the only new apparatus.** It builds the staged library's block and places it with a copy of `exif_block_place.rs`, copied in the way `oracle.rs` is. The placer imports nothing from `exif_core`, so it can be copied.
- **ExifTool rules:** it is run, never read, and never with `-m`. Each run has an alarm or a limit. Never give it 0x014A or `fuzz/seeds/tiff_ifd/two-hop-cycle`.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Check the judge's decoding of ExifTool's output as a fault surface at design, not only its selectors. The design closed the two filters that hid the shared fault (`-u`, the same-order `order_shapes()`), but the build decoded ExifTool's bytes with `from_utf8_lossy`, so an invalid byte and its corruption both became U+FFFD and compared equal; verify round 1 found it by corrupting placed bytes, which the spec's red-proofs had not tried on non-UTF-8 values. A red-proof list should include "corrupt a byte the oracle prints raw". Also: measure record size at design. The 21.8 MB first recording stopped Part A on the 1.5 MB limit and cost a question to jysf.

2. **Does any template, constraint, or decision need updating?**
   — No decision change. Signal `oracle-probe-filters-hide-differences` gets a fourth data point: the lossy decode at verify round 1 is the same outcome (the judge called two different readings equal) through decoding rather than selection; recorded, and it stays for the STAGE-007 close decision with the bar already met. Signal `hand-typed-mirrors-of-a-decision-table-drift`: no recurrence; `exif_block_judge_is_the_only_copy` now guards the judge's pin table, though a two-column table under a new name still evades it (noted, not fixed).

3. **Is there a follow-up spec I should write now before I forget?**
   — Two items for the STAGE-007 backlog. Already there: judging undecoded blobs by content, now 16 blind `(Binary data N bytes)` lines (4 on `precedence`, 12 on `oecf-sfr-dsd`). New [XS]: the SPEC-025 and SPEC-041 sweep tests (`exif_block_sweep_live.rs`, `exif_block_order_sweep_live.rs`) still decode ExifTool's output with `from_utf8_lossy`; move them onto the shared `decode_lossless`. SPEC-027 (presets) is next and unblocked; the exif-core pre-release now waits only on STAGE-007 shipping.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — verify
   *(Verify round 1 (M): the judge's lossy decode let a corrupted non-UTF-8 byte, and a control byte, pass as equal; the three L items were a vacuous bad-digest red-proof, gaps in the only-copy check, and `oecf-sfr-dsd` unrecorded. All fixed in one round; round 2 approved with nothing new.)*
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)*

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — Before, ExifTool's reading of a placed block was compared only live, unrecorded and never shown red, and a fault shared by the walk and the self-check (DOUBLE sized 4) passed it; now 610 committed records (807,727 bytes, re-recorded byte for byte in CI) replay 2,440 sections in every `cargo test` without ExifTool, over all four byte-order pairs, DNG and TIFF sources, Interop and no-GPS/no-Exif cases, and the judge is shown red on edited records, corrupted bytes and that fault (SRATIONAL sized 4: 20 failures).
