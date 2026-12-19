---
insight:
  id: DEC-006
  type: decision
  confidence: 0.80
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

created_at: 2026-11-05
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - "src/jpeg/**"
  - "src/error.rs"
  - "fuzz/**"

tags:
  - parser
  - jpeg
  - error-handling
  - policy
---

# DEC-006: JPEG segment walk — what is fatal, and a separate issue channel per layer

## Decision

A JPEG parse is fatal (`Err`) only when the input is not a JPEG at all: fewer than two bytes, or the first two bytes are not `FF D8` (SOI). Every other problem is a **`JpegIssue`** recorded on the returned `Jpeg`, and the walk continues wherever it safely can. JPEG-level issues and the TIFF-level `ParseIssue`s of an embedded Exif block stay in **separate channels, never merged into one flat type**; every issue is attributable to the layer that found it. How a caller sees both at once (a combined iterator, a combined `is_clean`) is decided in SPEC-010; the principle fixed here is that layers do not lose their identity.

## Context

DEC-001 made the TIFF walk tolerant per IFD. A JPEG is a marker stream, and uploads contain truncated segments, `0xFF` fill, missing EOI and trailing garbage far more often than clean files. The upload sanitiser and the audit CLI need "the Exif is fine, the file ends oddly" to be expressible, exactly as "IFD0 fine, GPS corrupt" is. Merging JPEG and TIFF problems into one type would hide which layer failed and force the TIFF issue type (which carries an IFD index and a `Link`) to describe things it cannot.

## Policy detail

- **Fatal:** fewer than 2 bytes (`Truncated`) or no SOI (`NotJpeg`).
- **Issue, walk continues:** a run of stray bytes between segments (`StrayBytes`, one issue per run), `FF 00` outside entropy data, a stray SOI, a segment length below 2 (`BadSegmentLength`; as of SPEC-010 the marker **and** its two length bytes, four in all, are skipped, because the length bytes of a bad length are `00 00` or `00 01` and can never start a marker, so reporting them again as stray bytes was noise: one fault, one issue), a missing SOS or EOI at the end of the walk (`MissingSos`, `MissingEoi`).
- **Issue, walk ends:** a segment whose declared length runs past the end of the input (`Truncated`; the segment is **omitted entirely**, never partially recorded, as for IFDs), the segment cap (`TooManySegments`), the issue cap (`TooManyIssues`).
- **Standalone markers** (no length field): `TEM` (01), `RSTn` (D0-D7) and a mid-stream `SOI` carry no segment; outside entropy data they are stray bytes. `EOI` (D9) ends the walk; anything after it is the **trailer**, returned as a borrowed slice, not an issue (real files carry thumbnails and trailers there).
- **Entropy-coded data** after an SOS header runs to the next marker that is not a stuffed `FF 00`, a restart `FF D0-D7` or `FF FF` fill. The walk resumes at that marker, so progressive files (several scans with DHT between) walk as a sequence of segments. The **scan region** is the borrowed slice from the first SOS marker to the end of EOI (or to the end of the input when EOI is missing).
- **Resource guards:** `MAX_JPEG_SEGMENTS = 4096` recorded segments and `MAX_JPEG_ISSUES = 1024` ordinary issues, each exceeded once by a terminal halting issue, so `segments().len() <= 4096` and `issues().len() <= MAX_JPEG_ISSUES + 1` always. Hitting the segment cap halts the walk and suppresses the end-of-walk `MissingSos`/`MissingEoi` issues (the cap is the story). The issue cap can also fire **during** the end-of-walk step: with 1023 ordinary issues recorded, `MissingSos` is the 1024th and is kept, and `MissingEoi` would be the 1025th, so it becomes `TooManyIssues` (found by the SPEC-009 fuzz run; the rule is the same, the earlier wording over-claimed). An issue-cap halt during the walk likewise suppresses the end-of-walk pair (nothing is recorded after a halt). `TooManyIssues`, if present, is always the last issue.
- **No length ever exceeds what the format allows:** a segment length is 16 bits and includes its own two bytes, so a payload is at most 65,533 bytes. Reading therefore has no "oversized APP1" case; the 65,533 cap is a **writer** constraint (`ExifTooLarge`, M1c).
- **Signatures identify, they do not decode.** `Exif\0\0`, the XMP namespace, the extended-XMP namespace, `ICC_PROFILE\0`, `Photoshop 3.0\0`, `JFIF\0` and the `JP` JUMBF header classify a segment's kind; the bytes behind them are not interpreted here.

## Alternatives considered

- **Strict (any bad segment is fatal).** Rejected: contradicts DEC-001's use case; a truncated file would lose its Exif.
- **One merged `Issue` type for both layers.** Rejected: hides the layer and bends the TIFF issue shape.
- **Partial segment recording on truncation.** Rejected: IFD-level atomicity is the established rule; a half segment has no trustworthy extent.
- **Cap by input length instead of constants.** Rejected: a 1 MB file of `FF 00` pairs would still yield half a million issues.

## Clarifications from the SPEC-010 design

- **Exif hand-off.** The payload after the 6-byte `Exif\0\0` signature is parsed with `Container::parse`; its tolerant walk and issues are the TIFF layer's, unchanged (container independence: the same blob gives the same IFDs as a bare TIFF). A fatal TIFF error (bad header or IFD0) does not become a JPEG fatal: that Exif block simply has no `Container`, and the error is kept on the block.
- **Several Exif segments.** The first Exif segment is the primary. Each further one costs a JPEG-layer issue `ExtraExif` and at most `MAX_EXIF_BLOCKS = 16` Exif segments are parsed in total (bounded work). ExifTool's behaviour with several is measured in SPEC-011, not assumed.
- **Located, not decoded.** XMP, extended XMP, ICC chunks, IPTC (the Photoshop `8BIM` resource `0x0404`) and JUMBF are reported as borrowed regions with their small headers read (extended-XMP GUID/length/offset, ICC sequence/count, JUMBF `En`/`Z`); contents are never interpreted. C2PA *detection* inside JUMBF is deliberately not claimed here (it needs the box-level content type, a format fact to be measured when the audit stage needs it).
- **Exif signature.** Refined by DEC-007: the Exif test is five bytes (`Exif\0`), measured against ExifTool in the SPEC-011 design; the `Exif\0\0` wording above names the canonical form.
- **Layered view.** The combined view is an iterator of an enum that names the layer (`Jpeg(&JpegIssue)` or `Exif { block, issue: &ParseIssue }`); issues are never converted into one flat type. The metadata object is clean only when the JPEG layer and every parsed Exif block are clean and no Exif block failed fatally.

## Consequences

- **Positive:** the same tolerant discipline at both layers; hostile JPEG shapes are testable data; bounded memory and issue counts by constants; progressive files and trailers need no special case.
- **Negative:** callers must consult two issue lists (mitigated by SPEC-010's combined view); coalescing stray runs means the exact count of garbage bytes is in the issue, not one issue each.
- **Neutral:** `Error` gains seven variants (additive on a `#[non_exhaustive]` enum): `NotJpeg`, `StrayBytes`, `BadSegmentLength`, `MissingSos`, `MissingEoi`, `TooManySegments`, `TooManyIssues`.

## Validation

Revisit if the writer needs per-segment provenance on issues, if fuzzing finds a shape where "skip two bytes and rescan" loops without progress, or if ExifTool disagrees on where scan data ends for a class of real files.

## References

- Related specs: SPEC-009, SPEC-010, SPEC-011
- Related decisions: DEC-001 (tolerant walk), DEC-002 (borrowed slices), DEC-005 (pointer policy)
- External: ITU-T T.81 (JPEG) Annex B marker syntax; JFIF; Adobe XMP specification part 3 (JPEG embedding); docs/exif-core-design.md §6

## Amendment (2026-11-09, DEC-012)

The JPEG layer now also locates `EmbeddedImage` (Multi-Picture Format), `Comment`, `OtherApp` and `Trailer` regions, and every APP13 `Photoshop 3.0` segment is an `Iptc` region (replacing the `0x0404`-resource rule). See DEC-012 for the rules and bounds; the segment walk, the issue channel and the layering are unchanged.

## Amendment (2026-12-08, SPEC-059): C2PA detection

**Status: proposed (jysf chose detection with today's keep rule on 2026-12-08; accepted when SPEC-059 merges).** It replaces the clause-level note "No C2PA detection is claimed" for JPEG, and it extends DEC-020 clauses 3 (PNG `caBX`) and 2 (WebP `C2PA`) and DEC-010's region names the same way.

1. **The rule.** A JUMBF box is a C2PA manifest store when it is a `jumb` superbox with a 32-bit `LBox` of at least 8 and within its data, whose **first** child is a `jumd` box whose 16-byte type is the C2PA store UUID `63327061-0011-0010-8000-00AA00389B71`. The label, the toggles and the other children are not read. This follows ISO/IEC 19566-5 (the description box is the first child) and the C2PA specification (the store is identified by its type).
2. **Where it is applied.**
   - **JPEG:** an APP11 `JP` segment with `Z` = 1 whose box is such a store. The store's segments are that segment followed by the later segments with the same `En` and `Z` = 2, 3, … in that order with no gap, each repeating the 8-byte `LBox`/`TBox` of the `Z` = 1 segment. The run ends at the first segment of that `En` that breaks this: a gap, a duplicate `Z`, a segment that does not repeat the header, or another `Z` = 1. Segments of other `En` values in between do not end it.
   - The box is reassembled from the run: the `Z` = 1 data, then each continuation's data after its repeated header. Rule 1 is applied to the reassembled box. (A split store's `Z` = 1 segment holds only the first part, so its `LBox` lies beyond that segment's data; found at the SPEC-059 build.)
   - Every segment of the run is named `c2pa`. Every other segment is `jumbf`. (Chosen by jysf at the SPEC-059 verify, 2026-12-08: the code follows this wording.)
   - **PNG:** a `caBX` chunk whose data starts with such a box.
   - **WebP:** a `C2PA` chunk whose data starts with such a box.
   - **HEIC (SPEC-069, proposed, accepted on merge):** the JUMBF of a top-level C2PA `uuid` box with the purpose `manifest`, located as `HeicRegion::Jumbf` by DEC-026's amendment of 2026-12-18, which has the rule; such a region is named `c2pa` or `jumbf` by this rule 1, as in the other three containers. A box ExifTool does not read (another purpose, or not at the top level) is neither located nor named.
3. **What changes.**
   - The audit names the region `c2pa` (`RegionKind::C2pa`) instead of `jumbf`.
   - Its category stays `Jumbf`. Severity, the may-hold relation, every preset's keep-or-remove decision (kept by all but `Everything`, as design §6 says), the writer and the preview are unchanged.
   - Reports show `"region":"c2pa"`.
4. **What is not claimed.**
   - No manifest is parsed or validated.
   - A JUMBF inside Exif (0xCD41) is not examined.
   - A box with `LBox` 0 or 1 (to-end or `XLBox`) is not detected. ExifTool 13.55 reads `LBox` 0 as invalid and exits 255 on an `XLBox` JUMBF in APP11, so there is no oracle for either.
   - A store whose `jumd` is not the first child, or that sits inside another superbox, is reported as `jumbf`. ExifTool still prints its `JUMDType`. This is a measured, recorded difference.
   - A continuation segment that comes before its `Z` = 1 segment is not joined: both are `jumbf`. ExifTool 13.55 reassembles such a store and reports its C2PA type (measured at the SPEC-059 verify). This is a recorded difference.
   - Continuations whose `Z` values are out of order (`Z` 1, 3, 2), or that repeat a `Z` before the box is complete (`Z` 1, 2, 2, 3), end the run at the first break, so every segment is `jumbf`. ExifTool 13.55 reassembles both and reports the C2PA type (measured at the SPEC-059 verify, round 2). These are recorded differences. Rule 2 keeps its contiguous-run wording (jysf, 2026-12-08).
