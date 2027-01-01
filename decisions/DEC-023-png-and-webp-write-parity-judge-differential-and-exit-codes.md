---
insight:
  id: DEC-023
  type: decision
  confidence: 0.8
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-5
  session_id: null

project:
  id: PROJ-001
repo:
  id: diamond-exif

created_at: 2026-11-24
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - "tests/strip_png_webp_oracle.rs"
  - "tests/strip_png_sweep_live.rs"
  - "tests/support/i3_*.rs"
  - "tests/support/sweep.rs"
  - "tests/oracle-fixtures/exiftool-strip-png/**"
  - "tests/oracle-fixtures/exiftool-strip-webp/**"
  - "tests/strip_write_oracle.rs"
  - "tests/support/write_*.rs"
  - "tests/support/exiftool_write.rs"
  - "tests/oracle-fixtures/exiftool-write/**"
  - "examples/oracle_record.rs"

tags:
  - oracle
  - write-parity
  - png
  - webp
  - exiftool
---

# DEC-023: PNG and WebP write parity (I3): a category judge, a differential against ExifTool's own writer, and the write-mode exit codes

## Decision

PNG and WebP strip output is trusted (I3) through two layers over committed, replayable ExifTool records. **Layer A, the judge:** every fixture under every recorded policy, ExifTool's reading of our output against its reading of the input, by category, in both directions. **Layer B, the differential** (the design document's I3, §8): for the two presets ExifTool can express, ours and ExifTool's own writer are run on the same input and ExifTool's readings of the two outputs must agree, apart from a pinned table of measured differences. ExifTool's write-mode exit status is a signal and is checked, unlike the read side.

1. **Records.** One record file per fixture under `tests/oracle-fixtures/exiftool-strip-png/` and `exiftool-strip-webp/`, written by `just oracle-record` (`examples/oracle_record.rs`), in the format of the JPEG strip records (`# command`, `# exiftool-version`, `# fixture`, then `## <section>` blocks of `-a -u -G1 -s -t -n` lines with the `File`, `System` and `ExifTool` groups dropped). The sections are `## input`, one `## <policy>` per recorded policy that strips, and for Layer B one `## exiftool:<op>` per ExifTool write (`exiftool:all`, `exiftool:gps:all`). A write that ExifTool refused (exit 1, rule 5) is still a section: it holds a single `# refused: <first Error: line, machine paths stripped>` line and no tag lines, so replay sees ExifTool's outcome as well as its answer. Each `## <policy>` section carries the length and a 64-bit FNV-1a digest of the output it was read from (`# output: <len> <fnv1a64-hex>`). Replay recomputes `strip` today and fails if the bytes no longer match the digest, so a record can never vouch for bytes the writer no longer produces. The live tests re-run ExifTool and must reproduce the committed text byte for byte (same version); CI sets `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
2. **Recorded policies.** The five presets, plus `Custom` rows that isolate a category: `xmp`, `icc`, `jumbf`, `rights`, `timestamps`, `free_text`, `other` (`OtherSegment`). A policy whose strip is refused has no section; the refusal is pinned in the record list (fixture, policy, `StripError` variant), and an unpinned refusal or an unpinned success fails.
3. **Layer A, both directions.** A tag is classified into a category by a table typed in `tests/support/i3_judge.rs` from DEC-008, DEC-020 (with its 2026-11-24 amendment) and DEC-022, never read from the library (the WebP list now in `tests/strip_webp_live.rs` moves there and gains the PNG rows: `PNG:Artist`, `PNG:Author` Authorship; `PNG:Copyright` Rights; `PNG:CreationTime`, `PNG:CreateDate`, `PNG:ModDate`, `PNG:TimeStamp`, `PNG:ModifyDate` and `Trailer:ModifyDate` Timestamps; `PNG:Software` Software; `PNG:Make`, `PNG:Model` CameraModel; every other `PNG` text tag FreeText; `PNG:ICC_Profile`, `PNG:ProfileName` Icc; `JUMBF` and `JSON` groups Jumbf). For each policy: every tag of a removed category is gone, and every input tag of a kept category is still printed with the same value. Three exceptions, each tied to the rule that causes it and checked to apply only where that rule fires:
   - (a) **the carrier rule** (DEC-021 clause 4, DEC-022 clause 4): every tag a carrier chunk prints is gone under every preset. That includes the kept-category tags inside it (measured: `ExifIFD:ISO`, `IFD0:Copyright` and `IFD0:Orientation` from a raw-profile Exif under `Gps`; `XMP-xmp:CreatorTool` from a raw-profile XMP);
   - (b) **the whole-block rule:** a policy that holds every category an Exif entry can have (`All`, `Everything`) removes the whole `eXIf`/`EXIF` chunk, so the uncategorised Exif tags (`Orientation`, `ISO`, `XResolution`, ...) go with it;
   - (c) **the stated residuals:** `Composite:GPS*` derived from XMP survives any preset that keeps `Xmp`, and `JUMBF`/`C2PA` contents survive any preset that keeps `Jumbf`. These count as kept, not as removal failures.
   - No other exception exists. A file that prints no removable tag before the strip is not counted toward any "removed" assertion, so a pass can't be vacuous.
4. **Layer B, the pairs:** `Everything` ↔ `exiftool -all= -o <out> <in>`, and `Gps` ↔ `exiftool -gps:all= -o <out> <in>`. No `-m` (a `[minor]` error must stay visible). The comparison is between the two outputs' readings, as a multiset of `(group, tag)` plus values for the tags both keep. The measured difference classes (ExifTool 13.55, the 174 `oracle_png` + `oracle_webp` fixtures, 2026-11-24) are pinned per fixture, each with its class:
   - **D1 — ExifTool drops `VP8X`.** After `-all=`, ExifTool removes the `VP8X` chunk itself, so `RIFF:WebP_Flags`, `RIFF:ImageWidth`, `RIFF:ImageHeight`, `Composite:ImageSize` and `Composite:Megapixels` are absent from its output. We keep `VP8X` with its flag bits cleared (DEC-022 clause 7). 72 of the 73 `Everything` differences (the 73rd is D5).
   - **D2 — ExifTool adds `VP8X`.** Writing a WebP that has `EXIF` and no (or a 0-byte) `VP8X`, ExifTool adds a `VP8X`. We never add a chunk. Fixtures: `webp-exif-no-vp8x`, `webp-vp8x-len-0` under `Gps`.
   - **D3 — carriers.** ExifTool keeps a raw-profile text chunk and rewrites the Exif or XMP inside it. We remove the chunk (exception (a)). Fixtures: `png-raw-exif-{text,ztxt,itxt}`, `png-raw-xmp-{text,ztxt,itxt}`, `png-exif-and-raw-exif` under `Gps`.
   - **D4 — duplicate `EXIF` chunks.** ExifTool's writer rewrites every `EXIF` chunk from the one it reads (the last). That changes kept values: `IFD0:Make AlphaCam` becomes `BravoCam`. We keep each chunk byte for byte apart from the entry edit. Fixtures: `webp-exif-two-same-tag`, `-reversed`, `webp-exif-good-then-prefixed`, `webp-exif-make-short-later` under `Gps`.
   - **D5 — a text chunk without a keyword separator.** ExifTool can't delete it and keeps `PNG:TextualData`. We remove it as FreeText. Fixture: `png-text-no-nul` under `Everything`.
   - **Outcome differences, pinned:** ExifTool refuses (exit 1) where we strip: a bad CRC, no `IEND`, truncation, a null chunk, an odd chunk without its pad byte, trailing bytes, a short `VP8X`, a partial header, and the "IFD0 pointer references previous IFD0" `[minor]` error on two `eXIf` chunks. We refuse where ExifTool writes: Exif blocks the walk cannot trust (`Uneditable { BlockNotClean }`: empty, garbage, fatal-then-good, not TIFF, a 17th block). Both refusing is agreement.
   - An unpinned difference fails. So does a pinned difference that no longer occurs: the pin is stale and must be removed.
5. **Write-mode exit codes (answers question `exiftool-write-exit-codes`).** Measured on ExifTool 13.55, 348 write runs plus probes:
   - `0`: the output file was written. Stdout says `1 image files created` (or `copied` when nothing changed). Stderr may carry `Warning:` lines.
   - `1`: an error, and no output file. Stderr's first `Error:` line gives the cause (format error, truncated chunk, a `[minor]` error without `-m`, an output path that already exists, a missing input).
   - `2`: a `-if` condition failed (not used here).
   - In all 348 runs, `rc == 0` held exactly when the output file existed.
   - The harness asserts that equivalence on every run. A run that breaks it fails as `ToolError`, never a skip. Exit 1 records the `Error:` line, which becomes a pinned outcome difference. `-m` is never passed. The output path is always fresh, because an existing one is exit 1.
   - The read side keeps its rule: only stdout is trusted, and the exit status is not checked.
6. **The PNG type sweep and its residual.** The sweep takes its candidates from ExifTool, as the WebP one does: every four-character `-listx` id, every case spelling of the writer's codes, and a pinned list of subdirectory types that `-listx` does not print. That pinned list is the residual: a PNG chunk type ExifTool decodes only through a subdirectory, absent from both `-listx` and the pinned list, is not found. The PNG `TextualData` keyword table is also swept. It is the only place `-listx` names text keywords.

## Context

STAGE-010's success criterion for I3 reads: "the stripped file read by ExifTool prints none of what the policy removed and everything else unchanged, comparator red-proofed, writer mutated-copy red-proofed, every divergence reported". The design document's I3 (§8) is stronger: apply the same op with both tools and compare their readings. No test in the repo has run ExifTool in write mode until now (the JPEG and TIFF strip oracles compare against declared tables), and the porting brief and design §16 both flag the write-mode exit codes as unmeasured. The SPEC-037 and SPEC-038 live tests (`strip_png_live.rs`, `strip_webp_live.rs`) are live-only, cover a subset of fixtures and presets, and were explicitly "the cheap precursor" of this record.

Measured in the SPEC-039 design (ExifTool 13.55, 2026-11-24):

- The differential over the 174 fixtures gave 191 identical pairs and 86 differing pairs (73 `Everything`, 13 `Gps`), every one in classes D1 to D5, plus 41 outcome differences and 30 pairs where both refuse.
- No fixture is refused while its audit is clean, under any preset. Every refusal falls on a file whose preview already says "not reliable".
- The PNG type sweep covered 2,622 `-listx` ids and 880 case spellings of 56 PNG types, in 10 payload shapes, 35,020 files in two ExifTool runs. Every type that printed a tag is known to the writer or is a structure chunk listed in DEC-020 clarification 4 (`PLTE` is added to that list).
- The keyword table has `Make`, `Model` and `TimeStamp`, which the audit filed under `FreeText` (DEC-020 amendment of 2026-11-24).

## Alternatives considered

- **The judge alone, as the JPEG oracle does.** Rejected for these formats. A judge typed from the same DECs as the writer can only find mistakes the DECs don't share. The differential asks ExifTool's writer, an independent implementation, and it is the I3 the design document defined.
- **The differential alone.** Rejected. It covers only the two presets ExifTool can express. Its difference table (D1 to D5) needs a second check that our side of each difference is the right one, and the judge is that check.
- **Live-only records, as SPEC-037 and SPEC-038 did.** Rejected. Replay with an output digest binds each record to the bytes the writer makes today. CI's live re-record catches a change in ExifTool's answer. A writer mutant shows red without ExifTool installed.
- **`-m` on ExifTool writes.** Rejected. It turns the `[minor]` refusals into silent success, and those refusals are part of what is compared.

## Consequences

- **Positive:** the switch-over (`ContainerKind::strippable()` true for PNG and WebP, DEC-020 amendment of 2026-11-24) rests on a record that reproduces, ExifTool agrees with it, and a red-proof shows it can fail.
- **Negative:** about 130 new record files, and the pinned difference table must be maintained when ExifTool's writer changes: a new ExifTool version means a re-record and a review of D1 to D5.
- **Neutral:** `strip_png_live.rs` and `strip_webp_live.rs` stay as written (the outline said extend, not rewrite). Their per-category lists move to `tests/support/i3_judge.rs` and they import it.

## Validation

The comparator red-proofs and the mutated-copy writer red-proofs of SPEC-039 (AC9, AC10). Revisit if a new ExifTool version adds a difference class, or if a writer change needs a new exception in rule 3. Any new exception is a DEC amendment, not a test edit.

## References

- Related specs: SPEC-039; SPEC-020, SPEC-021 (the JPEG strip oracle), SPEC-037, SPEC-038
- Related decisions: DEC-008, DEC-009, DEC-013, DEC-020, DEC-021, DEC-022
- `docs/exif-core-design.md` §8 (I3) and §16; `docs/porting-brief-diamond-exif.md` (the write-side warning)

## Amendment (2026-11-25, SPEC-039 build): value-level differences and class D6

Answers question `i3-differential-value-level-differences`. Rule 4 compares values as well as `(group, tag)` keys, and that stands. The design's counts above were measured on keys only, so they missed 34 pairs whose keys agree and whose values differ (the 174 oracle fixtures, ExifTool 13.55). The design's key-level counts still hold. Each pin in the table now has a level, `keys` or `values`:

1. **Key level** (unchanged): D1 72, D2 2, D3 7, D4 4, D5 1.
2. **Value level:**
   - **D4, 3 pairs:** `webp-exif-blocks-16`, `webp-exif-full-one-two` and `webp-exif-full-two-one` under `Gps`. The mechanism is D4's: ExifTool rewrites every `EXIF` chunk from the last one, so kept values change. The keys agree only because the chunks hold the same tags.
   - **D6, 31 pairs: ExifTool recomputes the `VP8X` flags.** ExifTool sets `WebP_Flags` from the chunks the output contains: 23 pairs under `Gps`, and 8 under `Everything` where it keeps `VP8X`. We follow DEC-022 clause 7. We clear the ICC, Exif or XMP bit only when the strip removes every chunk of that kind, and leave every other bit as the input had it, including a bit that was already wrong (an `EXIF` flag with no `EXIF` chunk, or an `EXIF` chunk with no flag). Example: `webp-exif-flag-unset` under `Gps`, where we write `WebP_Flags=0` and ExifTool writes `8`. Repairing flags the input got wrong is out of scope for a strip, so this class is ours by decision, like D1 to D5.
3. **Identical pairs: 157** (191 − 34). The outcome differences (41) and both-refuse pairs (30) are unchanged.
4. A value-level difference is pinned like a key-level one: it gives (fixture, pair, class, the exact tag lines on each side). It fails when unpinned, and a stale pin fails too. The consequence "review of D1 to D5" now reads "D1 to D6".

The architect's design measurement left the values out. The build's harness found the gap, raised it as a question and did not re-pin anything. That is how the stop-and-report rule is meant to work.

## Amendment (2026-11-26, SPEC-039 build): exception (c) covers its converse

This answers question `i3-judge-exception-c-converse`. Rule 3 (c) excuses `Composite:GPS*` tags derived from XMP when they survive a preset that keeps `Xmp`. It now also covers the opposite direction. When a policy removes `Xmp` and the input's XMP has a GPS property, the `Composite:GPS*` tags ExifTool derives from that packet disappear with it. That is not a "kept tag missing" failure: a derived tag depends on its source, so the residual applies in both directions.

1. **Where it applies:** the tag is in the `Composite` group, its name starts with `GPS`, the input's XMP has a GPS property, and the policy removes `Xmp`. Nowhere else.
2. **Measured:** the two extra fixtures added in Part B, `png-xmp-plain-gps` and `webp-xmp-plain-gps`, under the Custom `xmp` policy give 6 uses (3 tags per fixture: `GPSLatitudeRef`, `GPSLongitudeRef`, `GPSPosition`). Exception (c) is used 24 times in all: 18 in the kept-XMP direction and these 6. None of the design's counts over the 174 oracle fixtures change.
3. **Red-proof:** `comparator_is_red_when_exception_c_is_claimed_without_an_xmp_source`. The same missing `Composite:GPSLatitude` on a fixture whose GPS comes only from Exif stays red.
4. **Stated limit:** the condition does not also require the input to have no Exif GPS. If a file has GPS in both Exif and XMP, a `Composite:GPS*` tag that should have stayed, derived from the kept Exif, would be excused when it goes missing under a policy that removes `Xmp`. No fixture has that shape. The `GPS:` group tags themselves are still checked as kept, so a lost Exif GPS block is caught directly. Revisit if a fixture is added that has GPS in both Exif and XMP.

## Amendment (2026-11-26, SPEC-039 verify punch list): exception (a) is line-level

This amendment closes HANDOFF-091 punch item 1 (M). As built, exception (a) excused a missing tag by group: every missing Exif-group or XML-group line was excused whenever the file held a carrier. That held even when a plain `eXIf`/`EXIF` or XMP block in the same file printed the same groups. So a writer that also dropped the plain block passed the judge, and the verifier showed it doing so. Rule 3 (a) now reads at line level:

1. **A carrier-only reading is recorded.** For every fixture that holds a carrier, the record gains a `## carriers` section: ExifTool's reading (same flags and dropped groups as every other section) of a file the test builds from the fixture. That file keeps the container skeleton and the carrier chunks, and nothing else that carries metadata. The rule for which chunks are carriers is DEC-021 clause 4 and DEC-022 clause 4, typed in the test and never read from the library. Replay reads this section. Live re-reads it.
2. **What exception (a) excuses.** It excuses a missing line only up to that line's multiplicity in the `## carriers` section, compared on `(group, tag, value)`. A missing line beyond that count, or one the carriers never print, is a failure. This includes a kept tag from a plain block in the same file. The `Composite:GPS*` clause of (a) narrows the same way: it applies only when the `## carriers` section itself prints `Composite:GPS*`.
3. **The positive half is unchanged.** A carrier's tags must be gone. "Carrier tag left in" now compares against the `## carriers` lines whenever a plain block of the same family also exists, instead of being skipped.
4. **Red-proof.** Build a PNG with a plain `eXIf` and a raw-profile Exif carrier. Strip it under `gps`, then delete the plain block's `IFD0` lines from the reading. The judge must fail with "kept tag missing". The same holds for XMP: a plain packet plus a raw-profile XMP carrier.

The design counts over the 174 oracle fixtures do not change. Rule 4's differential is untouched. The judge's exception-use counts may change, and the handback states the new ones.

## Amendment (2026-11-26, SPEC-039 verify round 2): line-level exception (a) requires readings that add up

This closes HANDOFF-091 round-2 punch item 2 (L). The line-level exception (a) assumes that ExifTool's reading of a file is the sum of what its carriers print and what the rest of the file prints. That fails when a raw-profile Exif carrier comes before a plain `eXIf`. ExifTool then reports `IFD0 pointer references previous IFD0 directory` and hides the plain block. The judge would fail a correct strip and pass an over-cut. No fixture has that shape today. This amendment makes the assumption checked instead of silent:

1. **A third reading.** For every fixture that holds a carrier, the record also gains a `## no-carriers` section. It is ExifTool's reading of a file the test builds from the fixture with the carrier chunks removed and everything else kept. The carrier typing is the same as for `## carriers`. Replay reads the section and the live run re-reads it.
2. **The additivity check.** On the lines in the groups exception (a) can excuse (the Exif and XMP/XML families and `Composite:GPS*`), the multiset of `## input` lines must equal the multiset of `## carriers` lines plus the multiset of `## no-carriers` lines. The comparison is on `(group, tag, value)`. Skeleton and structure lines are not compared.
3. **What a failure means.** A fixture that fails the check is one where the readings interfere. The judge cannot excuse lines on it. The fixture-set test fails and names the fixture. Such a fixture needs its own rule, which means another amendment. Neither the check nor the judge may be loosened to make it pass.
4. **Red-proof.** A carrier-before-plain-block PNG built in the test (the verifier's `b1` shape) must fail the check. Both corpus fixtures that pair a plain block with a carrier must pass it.

This adds to the line-level amendment above and changes none of its rules.

## Amendment (2026-11-26, SPEC-039 verify round 3): the additivity check compares every line exception (a) can excuse

This closes HANDOFF-091 round-3 punch item 1 (L). Item 2 of the previous amendment listed the compared groups as "the Exif and XMP/XML families and `Composite:GPS*`". That list was narrower than what exception (a) can excuse. Exception (a) excuses any judged line that the `## carriers` reading prints, and the judge's categorised groups include `ID3v2_3`, maker-note groups such as `Olympus`, the PNG text tags, `ICC*` and `JUMBF`/`JSON`. On the committed records, 3 excusable lines were never compared: `ID3v2_3:Artist` twice and `Olympus:Model` once.

1. **The compared set is the set the judge uses the `## carriers` reading for: `judged` lines.** I read this from `tests/support/i3_judge.rs`, not from memory. The judge uses the carriers reading in exactly two places, and both filter it by `judged` (as `carrier_judged`):
   - exception (a)'s excuse;
   - the by-line "carrier tag left in" check, which runs when a plain block of the same family exists. It compares `judged` carrier lines in the Exif or XMP/XML family.

   The other left-in checks (no plain block of the family, and the WebP row tags) scan the output only and do not use the carriers reading. `XML*` and `SEAL*` lines are not `judged`, so they are never excused and never compared line by line *(too broad; see the amendment of 2026-11-27: this holds for those that are not `judged`)*. They are caught only by the output-only scan. The additivity check therefore compares `judged` lines, which already excludes Warning and Error. `Composite:GPS*` is `judged` through `category_of`. *(Correction history: on the same day and before push, this item was worded wrongly twice. First it called `judged` plus the XMP/XML family "exactly the set exception (a) can excuse". Then it claimed the by-line check covers `judged` plus the XML family. The round-3 fix implementer stopped both times before changing any code, and showed from the code that both claims were false.)*
2. **One predicate, shared.** The excuse, the by-line check and the additivity check all take their line set from one named predicate, `judged`. They cannot drift apart. Dropping the `xml_group` lines from the additivity comparison removes a check that nothing in the judge depended on.
3. **Measured beforehand.** The round-3 verifier ran the wider set on the 36 carrier fixtures and all of them still add up. No record changes.

## Amendment (2026-11-26, SPEC-039 verify round 4): XML and SEAL carrier lines are checked as left in beside a plain block

This closes HANDOFF-091 round-4 punch item 1 (L). It also corrects a sentence in the previous amendment. That amendment said `XML*` and `SEAL*` lines "are caught only by the output-only scan". That is true only when the file has no plain XMP/XML block. With a plain packet present, the output-only scan does not run. The by-line check covered only `judged` lines, and `XML*`/`SEAL*` lines are not `judged`. So a SEAL or XML carrier line left in the output beside a plain packet was caught by nothing. The verifier showed this live: a PNG with a plain `iTXt` XMP packet and a `seAl` chunk, with `SEAL:AB=Zed` put back into the output, judged clean. Nothing leaks today. The library's output prints no SEAL line, and no fixture has the shape.

1. **Two named predicates, the second defined from the first:**
   - **The excuse predicate is `judged`, unchanged.** Exception (a) excuses only `judged` lines, so `XML*`/`SEAL*` lines are still never excused *(too broad; see the amendment of 2026-11-27: those that are not `judged`)*.
   - **The carrier-check predicate is the excuse predicate plus the XMP/XML family** (`judged(l) || xml_group(&l.group)`, without Warning and Error lines). Two places use it:
     - the by-line "carrier tag left in" check when a plain block of the same family exists;
     - the additivity check.

   Every carrier line the by-line check counts is therefore also compared for additivity. Every line the excuse uses is in both.
2. **Red-proof.** The verifier's shape must judge red, with "carrier tag left in SEAL:AB=Zed", in both chunk orders: a PNG with a plain XMP packet plus a `seAl` carrier, and `SEAL:AB=Zed` put back into the output. Its control is the real output, which passes.
3. **Measured beforehand (round 3).** All 36 carrier fixtures add up on the wider set. No corpus fixture holds a plain packet beside an XML/SEAL carrier, so no count and no record changes.

## Amendment (2026-11-27, SPEC-039 verify round 5): which XML and SEAL lines are never excused

This closes HANDOFF-091 round-5 punch item 1 (L). It changes wording only; the judge is unchanged.

The two amendments of 2026-11-26 say `XML*` and `SEAL*` lines are not `judged` and are never excused. That is too broad. `category_of` falls through to its tag-name match for every group it does not name (GPS, Composite, `XMP*`, `ICC*`, JUMBF/JSON, PNG, RIFF), so a standard tag name printed under an `XML` or `SEAL` group has a category: `SEAL:Copyright` is Rights, and `SEAL:Make` and `XML:Make` are CameraModel. Those lines are `judged`, and exception (a) excuses them like any other `judged` line. The verifier showed it live: a PNG with a plain `iTXt` XMP packet and a `seAl` chunk `<seal seal="1" copyright="Joe"/>`, both chunk orders, judges clean under `gps` and `other` with one carrier excuse, `SEAL:Copyright=Joe`.

1. **The rule, restated.** An `XML*` or `SEAL*` line that is not `judged` is never excused. It is still checked as left in (beside a plain block, through the carrier-check predicate) and compared for additivity. One that has a category through the tag match is `judged`, and is excused and checked like any `judged` line.
2. **Why `judged` is not narrowed.** The excused line is a real carrier line. Every guard still catches it when it is put back: "carrier tag left in SEAL:Copyright=Joe" under `gps`, and "removed tag left in" under `all` and `rights`. Narrowing `judged` to exclude these groups would drop `SEAL:Copyright` from the removed-category check under `all`.
3. **Scope of the by-line check.** The round-4 amendment says the by-line check runs "when a plain block of the same family exists". The code runs it when either family (Exif or XMP/XML) has a carrier beside a plain block of that family. Where that is wider, it only overlaps the output-only scan.
4. **Nothing moves.** No corpus `## carriers` section prints a `judged` XML or SEAL line, so no count and no record changes.

## Amendment (2027-01-01, SPEC-092 design): the differential covers JPEG, TIFF and DNG

Rules 1, 4 and 5 now also apply to JPEG, TIFF and DNG, over 139 fixtures (90 JPEG, 49 TIFF and DNG) and the same two pairs. Layer A for these formats stays what it was: `tests/strip_oracle.rs` and `tests/strip_tiff_oracle.rs`. Two things are read differently than for PNG and WebP:

1. **The `File` group and warnings are compared.** A JPEG comment is printed as `File:Comment`, so dropping the group, as rule 1 does, would hide a comment left behind. Only the `System` group and ExifTool's version line are dropped.
2. **An offset is compared by the bytes it points at.** ExifTool rewrites a TIFF and moves its data; we edit in place. The record holds a length and digest of each strip, tile, preview, thumbnail and MPF image instead of its offset.

**The classes** (ExifTool 13.55, 278 pairs, 76 that differ). A differing line must meet one of these conditions, and the exact lines are pinned per fixture:

- **W1, we keep the JFIF header** (36 JPEG pairs under `Everything`). Lines only we have, and only `JFIF:` `JFIFVersion`, `ResolutionUnit`, `XResolution`, `YResolution`. ExifTool deletes the segment. We follow DEC-013 rule 3: a JFIF segment without a thumbnail has no category and stays. It holds a version and a pixel density.
- **W2, ExifTool leaves a TIFF's image IFDs** (37 TIFF pairs under `Everything`, all that both tools write). Lines only ExifTool has, group `IFD<n>`, `SubIFD` or `SubIFD<n>` (ExifTool prints the first SubIFD without a number). Its `-all=` keeps those directories because they describe the image, so `Make`, `Artist`, `CameraSerialNumber` and an IFD1 thumbnail survive there. We delete every entry that has a category (DEC-013 D), and a thumbnail IFD whole.
- **W3, we keep Exif entries of no category in a TIFF** (9 of the same 37 pairs). Lines only we have, and only these: `ExifIFD:` `ExposureTime`, `FNumber`, `ISO`, `ExposureProgram`, `ExposureCompensation`, `FocalLength`, `ExifImageWidth`, `ColorSpace`; `InteropIFD:InteropIndex`; and `Composite:` `Aperture`, `ShutterSpeed`, `FocalLength35efl`, which ExifTool computes from them. DEC-013 B.1 says an uncategorised entry stays. The list is closed: another tag here fails until someone decides that it is harmless.
- **W4, we keep fill bytes between JPEG segments** (1 fixture, both pairs). Lines only we have: `ExifTool:Warning` starting `[minor] Skipped unknown`. DEC-013 rule 3: bytes between segments are never removed.
- **W5, we keep an emptied Exif block** (2 JPEG pairs under `Gps`). Lines only we have: `File:ExifByteOrder`. When GPS was all a block held, ExifTool drops the segment; we leave it with no entries and its old values zeroed (DEC-013 B.2, B.3).

**W1, W3, W4 and W5 are what our output keeps and ExifTool's does not.** None holds a category the preset removes. A user who wants `Everything` to mean "every Exif entry" in a TIFF does not get that, and the README's strip section already says the deletion is by entry.

**Outcomes:** 23 pairs only ExifTool refuses (damaged JPEGs, a damaged Photoshop block, maker notes it cannot parse, and a TIFF it cannot empty), 31 only we refuse (blocks the walk cannot trust, Exif after the scan, overlaps, a hidden pointer, caps), 11 both. In one pair (`joracle-jpeg-stray-bytes`, `Everything`) neither output is readable, because nothing but metadata was in the file. It is counted apart and never as agreement.

**Our output is also judged on its own, in every pair.** Where ExifTool refuses to write, or neither output can be read, there is nothing to compare with, and a leftover tag would pass. So ExifTool's reading of our output is compared with its reading of the input:

- **`Gps`:** the output reads as the input less its `GPS` and `Composite:GPS*` lines. Nothing else is lost and nothing is added. A warning that names GPS counts as a GPS line. This holds for all 114 `Gps` outputs.
- **`Everything`:** every line left is on a closed list (what the file is, the JFIF header, the Adobe colour transform, how the image is stored, and the W3 list), and the input prints it too. `File:ExifByteOrder` is allowed only in a TIFF: in a JPEG it can be all ExifTool prints of an Exif segment.
- **Warnings are judged like tags,** because a segment ExifTool cannot read shows only as a warning. `Everything` may leave `JPEG format error`, `Missing JPEG SOS` and skipped fill bytes (W4), and no more skipped bytes in total than the input has.
- **Where ExifTool stops reading early, the output is judged by its bytes.** Behind `JPEG format error`, `Missing JPEG SOS` or `File format error` anything could follow unseen. The 8 `Everything` outputs with one of these must equal bytes written out by hand, and the 7 `Gps` outputs must equal their input, which has no GPS data. One of the 8, `joracle-jpeg-truncated-mid-app1`, pins a known fault and not the right answer: the library returns a JPEG cut inside a segment unchanged.

**What the differential cannot see,** and what covers it:

| Not seen | Covered by |
|---|---|
| Bytes ExifTool does not print: the JPEG scan, its tables, bytes after EOI, a deleted value that was not zeroed, and a segment before the scan so damaged that ExifTool prints neither a tag nor a warning for it (an extended XMP, JUMBF or MPF segment can be) | `tests/strip.rs` for JPEG and `tests/strip_tiff.rs` for TIFF and DNG, which check output bytes, on their own fixtures and not on all of these |
| A value ExifTool prints only as a size (`DNGPrivateData`, `HDRGainCurve`), changed at the same length | the writer's self-check (g), which compares kept entry values (DEC-013 B.5) |
| Metadata inside an embedded MPF image that the preset keeps | nothing: DEC-013 C, and the preview says `KeptUnread` |
| Metadata inside a preview JPEG of a TIFF or DNG (`PreviewImage` in a SubIFD or a later IFD). Both tools keep the preview as image data, even under `Everything` and `-all=` | nothing: open question `preview-outside-ifd1-not-thumbnail` |
| A fault both tools share, or one the input's reading already hides | nothing here: a JPEG cut inside a segment is such a case, because ExifTool prints none of the cut segment |
