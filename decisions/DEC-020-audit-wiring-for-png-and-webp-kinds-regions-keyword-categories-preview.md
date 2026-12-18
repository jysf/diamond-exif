---
insight:
  id: DEC-020
  type: decision
  confidence: 0.7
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

created_at: 2026-11-22
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - "src/audit/**"
  - "src/report/**"
  - "src/bin/exif-audit/**"
  - "src/write/mod.rs"

tags:
  - audit
  - png
  - webp
  - policy
---

# DEC-020: Audit wiring for PNG and WebP: container kinds, region kinds, text-keyword categories, an honest preview

## Decision

1. **Kinds.** `ContainerKind` gains `Png` and `Webp` (and becomes `#[non_exhaustive]`); `Unsupported(Sniffed)` keeps HEIC, GIF, BigTIFF, empty and unknown. `audit()` dispatches `Sniffed::Png` and `Sniffed::Webp` to readers built on `png::read` and `webp::read`. A parse that returns `Err` is `unreadable(kind)` exactly as for JPEG.
2. **Every Exif block is inventoried, nothing is merged.** Each parsed block of a PNG (`eXIf`) or WebP (`EXIF`) is walked like a JPEG's, tagged with its block index. The audit reports no single value, so ExifTool's per-selector first-or-last rule (SPEC-034, SPEC-035) does not apply to it; a privacy report shows every copy. A WebP block past the library's 16-block cap is not listed; the library's issue for it makes the audit not clean, so the file never reads as safe.
3. **Region kinds** (`RegionKind` is already `#[non_exhaustive]`): existing `Xmp` and `Icc` are reused; new `Text`, `RawProfile`, `Time` (a PNG `tIME` chunk of ANY length: ExifTool 13.55 prints `PNG:ModifyDate` for 0, 6 and 8 bytes too) and the existing `Trailer` (PNG bytes after `IEND`). An item's `segment` is the chunk index for these formats; `Origin::after_scan` means "after the image data" (after the first `IDAT`, or after `IEND`). A length-0 WebP region is inventoried but yields no finding (ExifTool treats it as absent, measured in SPEC-034); a length-0 PNG region (`iCCP` with a name, iTXt XMP, a `Text` with an empty value) DOES yield its finding, because ExifTool prints a tag for each (measured in the SPEC-032 verify). Located is not valid: a located `XMP ` or `ICCP` region may be unreadable to ExifTool, and the reports say "located".
4. **Categories, no new `Category`.** `Xmp`, `Icc` as for JPEG. `RawProfile` and `Trailer` are `OtherSegment` (present, not parsed, may hold Exif). `Time` is `Timestamps`. A `Text` region is categorised by its keyword, taken from the ExifTool names measured in the SPEC-032 design (13.55): `Author` and `Copyright` are `Authorship` (SPEC-033 may re-home `Copyright`; the table is data, one row), `Creation Time` is `Timestamps`, `Software` is `Software`, every other keyword (`Title`, `Description`, `Comment`, `Disclaimer`, `Warning`, `Source`, unknown) is `FreeText`. The keyword match rule (exact, or first-letter-case-insensitive: ExifTool printed `author` as `Author` and `AUTHOR` as its own tag) is measured by the build and pinned.
5. **Raw profiles are unreadable metadata.** A non-empty `RawProfile` region (ImageMagick `Raw profile type ...`) can hold Exif with GPS that ExifTool decodes and we do not (SPEC-032 verify H2). Each one counts as a failed block in `Health` (status `unreadable`, never clean, never `ok`), in addition to its `OtherSegment` finding. Compressed `Xmp` and `Text` regions stay ordinary findings: their category is known from the keyword.
6. **The preview does not lie.** For a PNG or WebP the writer refuses, so `preview()` returns every finding as `Kept`, `Counts::removed` is 0, `Preview::reliable()` is false, and a new `Preview::strippable()` is false; it is true ONLY for JPEG and TIFF, so false for GIF, HEIC, BigTIFF, empty and unknown too. One shared helper on `ContainerKind` is the single definition (the report summary and the fuzz harness use it, not copies). Text, JSON and CSV say so (`strippable` is an additive JSON field). `Disposition` gains no variant.
7. **The writer stays fail-closed.** `write::strip` returns `StripError::Unsupported` carrying the new `ContainerKind::Png` or `Webp`; a test pins it for both, with no byte produced.
8. **`Health` keeps its field names.** `jpeg_issues` counts the container-layer (walk) issues for every format; renaming it would break the report schema (DEC-010). Its documentation says so.

## Context

STAGE-008 SPEC-028 to SPEC-031, SPEC-034 built and oracle-checked the two readers; `sniff` already names both formats, and the writer already refuses them, but the audit, the CLI read gate and the renderers still treat both as unsupported. Measured in the design (ExifTool 13.55, `-a -G1 -s`): PNG `tEXt` keywords map to `PNG:Title`, `Author`, `Description`, `Copyright`, `CreationTime`, `Software`, `Disclaimer`, `PNGWarning` (keyword `Warning`), `Source`, `Comment`, unknown keywords to their own names; a `tIME` chunk prints `PNG:ModifyDate`; `pHYs` prints `PNG-pHYs` tags (not personal).

## Alternatives considered

- A new `Category::Text` family or per-keyword categories in `Category`: rejected, DEC-008 is amended by SPEC-033 in parallel and the existing categories already express every row.
- A new `Disposition::NotSupported`: rejected; every consumer of the enum would change, and `Kept` plus `strippable()` is the same fact.
- Renaming `Health::jpeg_issues`: rejected for now (schema stability).
- Merging blocks to one value in the audit: rejected (privacy report shows every copy).

## Consequences

- `exif-audit` reads PNG and WebP: findings, exit codes and `--fail-on` apply to them. HEIC, GIF, BigTIFF stay unsupported.
- PNG `tIME` and the standard text keywords become findings, which is more than the readers' `Text` region location.
- Tag-level inventory parity against ExifTool for PNG and WebP is a separate spec (SPEC-036); this one checks category presence against the committed oracle records.

## Validation

`src/audit` unit tests per shape, a keyword table test, the writer refusal test, the CLI exit-code tests, the category-presence replay against the committed PNG and WebP oracle records with a shown-red perturbation, 60 s smoke of `audit` and `audit_render` with the new seeds.

## References

DEC-001, DEC-006, DEC-008, DEC-009, DEC-010, DEC-017, DEC-018, DEC-019; SPEC-032.

## Clarifications from the SPEC-037 design (2026-11-22)

Measured on ExifTool 13.55 (`-a -u -G1 -H -s`, one chunk per file, GPS-bearing content where the chunk can carry Exif or XMP; the full table is in DEC-021). The audit located only `eXIf`, text, `iCCP`, `tIME` and the raw profiles; ExifTool decodes more. The reader (`PngRegion::Chunk`, `ChunkClass`, `chunk_class`) now locates, by type bytes and in the walk and after `IEND`:

1. **`tIME` after `IEND`.** ExifTool prints `Trailer:ModifyDate` for it. The audit used to look for `tIME` only in the walked chunks; the reader now locates it in both, so a `tIME` after `IEND` is a `Time` region, `Timestamps` (clause 3 holds for every position).
2. **Carriers of Exif or XMP the library does not decode** (`RegionKind::Carrier`, `OtherSegment`): `zxIf`, and the lower-case `zxif` and `exif`, which ExifTool reads as Exif (the data is a TIFF, or `\0`, a 4-byte length and a zlib stream); `tXMP` (raw XMP), `meTa` (XML, also UTF-16) and `seAl` (XML), which ExifTool reads into XMP or XML groups. Like a raw profile (clause 5) a non-empty one counts as a failed block, so the file is never `ok` while one is present.
3. **`caBX`** (a JUMBF box, ExifTool group `JUMBF`) is a `Jumbf` region, `Jumbf` category, as in a JPEG: kept by `AllPii` and `All`, removed by `Everything`.
4. **Opaque binary chunks** that are not metadata for any preset (`RegionKind::OtherChunk`, `OtherSegment`): `dSIG`, `cpIp`, `gIFx`, `gIFg`, `gIFt`, `fRAc`. Chunks ExifTool prints that are image structure or rendering data (`pHYs`, `gAMA`, `sRGB`, `cHRM`, `bKGD`, `tRNS`, `sBIT`, `oFFs`, `sCAL`, `sTER`, `vpAg`, `acTL`, `cICP`, `pCAL`, `sPLT`, `hIST`, `iDOT`, `gdAT`) are not located and are never removed.
5. Type bytes are case-sensitive: `txmp` is nothing (measured), with two exceptions: ExifTool matches `zxIf` and `eXIf` in any ASCII case, so every other spelling of them (`exif`, `ZXIF`, `ExIf`, ...) is an `ExifCarrier` (corrected in the SPEC-037 fix round after a re-measure of every metadata type; see DEC-021).
6. `RegionKind` gains `Carrier` and `OtherChunk` (report names `carrier`, `other_chunk`).

## Clarifications from the SPEC-038 design (2026-11-22)

Measured on ExifTool 13.55 (`-a -u -G1 -H -s`, a minimal WebP with one chunk, the chunk before the image data, after it, beyond the declared RIFF size, and with no `VP8X`). The audit located only `EXIF`, `XMP ` (and `XMP\0`) and `ICCP` in a WebP; ExifTool decodes more. The reader (`WebpRegion::Chunk`, `webp::ChunkClass`, `webp::chunk_class`) now locates, by the code bytes and in every position, and the audit reports:

1. **Carriers** (`RegionKind::Carrier`, category `OtherSegment`; every preset removes them, DEC-022 clause 4): every `LIST` chunk of any list type (`INFO`, `INF0`, `adtl`, `exif` and `hdrl` printed tags; the rest is the safe direction); `IDIT`, `afsp`, `bext`, `guan`, `list`, `labl`, `note`, `ltxt`, `olym`; a `JUNK` chunk whose data is printable ASCII (0x20 to 0x7E) followed by zero or more NULs (measured exactly: a control byte, a high byte, a NUL before or inside the text, an empty chunk and an all-zero chunk print nothing, and are not located); `_PMX`, `SEAL`, `aXML`, `iXML`, `JUNQ` (XMP or XML); `ID3 ` and `id3 ` (ID3v2); `gps0`, `SGLT`, `SLLT` (GPS); and a chunk coded exactly `RIFF` (corrected in the SPEC-038 fix round: ExifTool walks into it as a container, whatever its form type, size or depth, and prints what it finds; DEC-022 clarification 9). A non-empty XML carrier (`_PMX`, `SEAL`, `aXML`, `iXML`, `JUNQ`) or `RIFF` chunk counts as a failed block like a PNG `tXMP` (clause 5), so the file is never `ok`.
2. **`C2PA`** is a `Jumbf` region, category `Jumbf`: kept by `AllPii` and `All`, removed by `Everything` (the same stated residual as a PNG `caBX`).
3. **Structure chunks** that print binary tags but are not metadata for any preset (`CSET`, `acid`, `ds64`, `fact`, `fmt `, `inst`, `smpl`, `cue `, `plst`, `gsen`) are `OtherChunk`, category `OtherSegment` (removed by `Everything` only).
4. **Case.** All 16 ASCII-case spellings of every type above were measured: none folds. `ID3 ` and `id3 ` are two codes ExifTool knows; no other spelling of any type decodes. Chunks of any other type print only an `Unknown_<code>` binary dump under `-u` (`PAD `, `strd`, `strn`, `PrmL`, `Cr8r`, a lower-case `exif`, `xmp `, `iccp`, ...) and are not located.
5. **Position.** Every row printed in every position (before and after the image data, beyond the declared RIFF size, with and without a `VP8X`) except after an empty null chunk, where ExifTool stops reading; this library keeps reading, so the audit and the strip see more than ExifTool there, never less. A chunk inside an `ANMF` frame is never decoded by ExifTool and never walked here.
6. A length-0 carrier is located and has no finding (clause 3: a length-0 WebP region yields none); the strip still removes it.
7. **What moved.** Nothing in the committed oracle records or the existing parity tests (no recorded fixture holds one of these chunks); the audit fuzz mirror (`fuzz/shared/audit_invariants.rs`) and the WebP reader's model (`fuzz/shared/webp_riff_invariants.rs`, which panicked on an unknown region variant on purpose) model the new variant from the table above; `tests/webp_carriers.rs` iterates the table (`tests/support/webp_carriers.rs`).

## Amendment (2026-11-22, SPEC-033): the `Copyright` keyword is `Rights`

Clause 4's `Copyright` row moves to `Rights` (DEC-008 amendment, 2026-11-21): a PNG text chunk keyed `Copyright` or `copyright` (the measured first-letter rule, unchanged) is a `Rights` finding, severity Medium as before. `Artist` and `Author` stay `Authorship`. `COPYRIGHT` and other spellings ExifTool prints as their own tag stay `FreeText`. No other row changes and no category is added for PNG or WebP. A WebP has no keyword table: ExifTool's `RIFF:Copyright` comes from a `LIST/INFO` chunk, which is an opaque carrier (DEC-022 clause 4) and is unaffected.

## Amendment (2026-11-24, SPEC-039): PNG and WebP are strippable; three keyword rows

1. **Clause 6 is reversed for PNG and WebP.** `ContainerKind::strippable()` is true for `Jpeg`, `Tiff`, `Png` and `Webp`. It is false for every `Unsupported` kind. It is still the single helper. The preview of a PNG or WebP then follows DEC-009 rule 2 as a JPEG's does: `Removed`, `KeptUnread`, `Kept`. `reliable()` is again "strippable, clean, and not truncated". The "has not been checked against ExifTool yet" wording is deleted from the text renderer. This rests on DEC-023: SPEC-039's records show ExifTool agrees with the writer's output, with every difference pinned.
2. **Per file.** The flip is per container kind, as for JPEG. A strip can still refuse a file whose preview shows removals. Measured on the 174 PNG and WebP fixtures under all five presets: every refusal falls on a file whose audit is not clean, so its preview already says "not reliable". The refusal reasons a clean file can still meet (`Uneditable` ones such as `SharedBytes`, `HiddenPointer`, `EmptiedIfd`) are the same as a JPEG's and are typed at strip time. The README says so in one sentence.
3. **Keyword rows** (clause 4 and the SPEC-033 amendment).
   - ExifTool's `PNG::TextualData` table (`-listx`, 13.55) has `Make` and `Model` (`PNG:Make`, `PNG:Model`). They become `CameraModel`.
   - `TimeStamp` (`PNG:TimeStamp`) becomes `Timestamps`.
   - All three use the measured first-letter rule.
   - Presets don't change: `FreeText`, `CameraModel` and `Timestamps` are all in `AllPii`, `All` and `Everything`, and none is in `Gps` or `GpsAndDevice`. Only a `Custom` spec sees the difference.
   - The rest of that table (`Collection`, `Document`, `Label`, `URL`, `Source`, `Title`, `Description`, `Comment`, `Disclaimer`, `Warning`, `aesthetic_score`, `parameters`) stays `FreeText`.
4. **`PLTE` is structure.** It joins clarification 4's list of chunks that ExifTool prints and that are never located or removed (`PNG:Palette`, measured by the SPEC-039 type sweep).

## Amendment (2026-12-03, SPEC-046): the preview follows the writer's carrier rule

**Status: accepted (jysf, 2026-12-03).** It refines item 1 of the 2026-11-24 amendment for three region kinds. Everything else in this DEC and in DEC-009 rule 2 stands.

1. **The 2026-11-24 amendment was incomplete.** Its item 1 said a PNG or WebP preview "follows DEC-009 rule 2 as a JPEG's does". The writer does not: DEC-021 clause 4 and DEC-022 clause 4 remove opaque carriers under any policy holding a tag category, `Xmp`, `Iptc` or `OtherSegment` (every preset), although their audit category is `OtherSegment`.
   - So the preview showed `KeptUnread` where the strip removed. Measured at `9fc78fc` over the 131 distinct PNG and WebP `rewrite_*` seeds, under the five presets and the 16 single-category `Custom` policies, every strip that did not refuse: 1,635 of 6,379 region findings disagreed.
   - All 1,635 are in three classes: `Carrier`, `RawProfile`, and the PNG bytes after `IEND` when the strip empties them. External review finding #1 (baseline `46659be`) found the WebP case: the seed `gps-carrier-list-info` previews `kept_unread` with `reliable: true` while `strip(Gps)` removes its `LIST`.
   - The error ran toward privacy (more removed than promised), but a preview is a promise.
2. **One rule, shared.** The carrier rule ("does this policy remove opaque carriers") is one crate-private function, used by the preview, the PNG and WebP planners and both self-checks (today `write::png::removes_carriers`; it moves to `policy`). A `RawProfile` or `Carrier` region finding of a PNG or WebP is `Removed` when the rule holds, and follows rule 2 otherwise: `Custom` policies of `Icc`, `Jumbf`, `EmbeddedImage` or nothing still show it `KeptUnread` or `Kept`, as the strip keeps it.
3. **The PNG bytes after `IEND`.** The trailer finding (`OtherSegment`) is `Removed` in either case:
   - the policy holds `OtherSegment`, the existing rule 2 behaviour: the trailer goes whole;
   - the strip leaves no trailer bytes: the trailer is entirely framed chunks (`png::trailer_chunks`, which the audit, the planner and `write::verify` share; the reader frames with the same primitive) and the policy removes every one of them, by the planner's own per-chunk classification (`policy::png_chunk_rule`, SPEC-046 punch round), except an `eXIf`, which goes by the Exif mode, whole only when the policy holds every Exif category.

   Otherwise it follows rule 2 and is `KeptUnread`, and some of its bytes stay. Measured: 18 of the 6,379 findings, from the seeds `all-after-iend-carriers`, `all-after-iend-exif` and `all-exif-three-places`.
4. **What does not change:**
   - `reliable` (strippable, clean, not truncated);
   - `strippable`;
   - every other region kind and every tag finding;
   - JPEG and TIFF previews;
   - the writer's output and refusals.

   A strip may still refuse a file whose preview shows removals (2026-11-24 amendment, item 2). The preview's counts, its residual severity and the reports' dispositions change for files holding carriers, raw profiles or such a trailer: they now say `removed`.
5. **Validation.** A test strips every `rewrite_png` and `rewrite_webp` seed under the five presets and the 16 single-category policies. Wherever the strip succeeds, it compares the preview's removed count with the findings the output no longer has, per region kind and category: zero disagreements. The measured disagreements are its red.

## Amendment (2026-12-17, SPEC-063; proposed, accepted on merge): HEIC

jysf chose both HEIC-specific rules on 2026-12-17. SPEC-063's "Decided at design" and "Measured at design" have the detail.

1. **Kind.** A sniffed HEIC is `ContainerKind::Heic`, read with `heic::metadata::read_with` and a scratch buffer local to the audit. A HEIC the reader rejects is unreadable, never clean.
2. **Blocks.** Every Exif block, item or outside (`CMT1`, `RMKN`, `SIGM`), is inventoried as a PNG's or WebP's is. A block whose TIFF was joined from a split item is inventoried with every tag and category and **no value** (jysf: "Join, no value"), so a GPS tag in it is still a GPS finding; a block in the input borrows it.
3. **Counted boxes are carriers categorised by box type** (jysf: "By box type"). Each box `unread_boxes()` counts is a `Carrier` item whose category comes from a box-type table: `©xyz`, `@xyz`, `loci` → `Gps`; `©mak`, `©mod`, `manu`, `modl` → `CameraModel`; `slno` → `DeviceId`; `©day`, a dated `mvhd`/`tkhd`/`mdhd`, `IDIT` → `Timestamps`; `©too`, `©swr` → `Software`; `auth` → `Authorship`; `cprt` → `Rights`; `finm`, `fsid` → `FreeText`; any other type (`meta`, `ilst`, `keys`, `uuid`, `MVTG`) → `OtherSegment`. Measured against ExifTool 13.55. This differs from WebP, where a carrier is always `OtherSegment`.
4. **Never clean when anything is unread** (clause 5 applied): each counted box, each unread item and a walker halt add a failed block.
5. **Read-only.** `strip()` refuses a HEIC (`StripError::Unsupported { kind: ContainerKind::Heic }`) for every policy; the preview keeps everything and is not strippable.
6. **Origin.** `segment` is the box index of the item's `meta` (an Exif or XMP item) or of the box that holds the region or block (a `colr` for an ICC profile, an outside box); a block or counted box inside a `uuid` payload (`CMT1`, `CMT2`, `CMT4`) takes the enclosing walked `uuid` box. `after_scan` is always false for HEIC. A length-0 XMP or ICC region is an item with no finding; a length-0 counted box keeps its finding.
