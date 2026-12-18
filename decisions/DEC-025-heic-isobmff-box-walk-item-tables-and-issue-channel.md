---
insight:
  id: DEC-025
  type: decision
  confidence: 0.75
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
created_at: 2026-12-08
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - "src/heic/**"
  - "src/error.rs"
  - "fuzz/**"
tags:
  - parser
  - heic
  - isobmff
  - error-handling
  - policy
---
# DEC-025: HEIC ISOBMFF box walk, item tables and a per-layer issue channel

**Status: accepted (proposed at the SPEC-060 design, 2026-12-08; accepted by jysf when PR #105 merged, 2026-12-09).**

## Decision

A HEIC parse is fatal (`Err`) only when the input is not ISOBMFF: fewer than 8 bytes (`Truncated`), or bytes 4..8 are not `ftyp` (`NotIsobmff`). This is the same test `audit::sniff` uses for `Sniffed::Heic`. Every other problem is a **`HeicIssue`** on the returned `Heic`, and the walk continues where it safely can.

The walker:
- records top-level boxes;
- descends a fixed set of containers, with no recursion;
- parses `ftyp`, every top-level `meta` and, inside each `meta`, `hdlr`, `pitm`, `iinf`/`infe`, `iloc` and `iref`;
- records `idat`, `iprp`/`ipco` children (including `colr`) and `ipma` as borrowed boxes, without decoding them.

The walker does not read item data. SPEC-061 resolves an item to bytes.

## Context

HEIC is an ISOBMFF file (ISO/IEC 14496-12, with the item model of ISO/IEC 23008-12). Metadata are items: `iinf` names each item and its type (`Exif`, or `mime` with a content type such as `application/rdf+xml`); `iloc` says where its bytes are (extents, by construction method); `iref` links them to the primary image (`cdsc`).

The SPEC-060 design measured ExifTool 13.55 (`-a -G1 -s -n -Warning`) on:
- a `sips` HEIC with Exif (GPS, Artist) and XMP written by ExifTool, 3,638 bytes;
- 10 code-built variants of `infe`, `iloc` and `iref` versions and field sizes;
- 38 hostile variants.

Every file exited 0. The findings that set the policy are below; the spec's measured table holds them all.

## Policy detail

- **Fatal:** fewer than 8 bytes; bytes 4..8 not `ftyp`. ExifTool does not read a file with no `ftyp` as HEIC at all; it scans it as "TIFF-like data after unknown header".
- **Box header:**
  - `size` (u32 BE) and `type`.
  - `size` 1 means a u64 `largesize` follows (the header is 16 bytes).
  - `size` 0 means the box runs to the end of its parent (to end of file at top level).
  - Type `uuid` adds a 16-byte user type to the header.
  - Measured: a `largesize` `meta` and a `size`-0 `mdat` both read normally in ExifTool.
- **Issue, the container's walk ends:**
  - a header that does not fit (`Truncated`; at top level, see "Trailer");
  - a `size` from 2 to 7, or a `largesize` below 16 (`BadBoxSize`; ExifTool: "Invalid atom size");
  - a box that runs past its parent's end (`Truncated`; the box is **omitted**, as DEC-017).

  Measured:
  - `meta` past end of file: ExifTool reads no metadata.
  - `ipco` past the end of `iprp`: the properties are lost, but Exif and XMP are still read.
  - `mdat` past end of file: everything before it is read.

  These are the same outcomes.
- **Trailer:** at top level, 1 to 7 bytes left after the last box are `trailer()`, borrowed, not an issue. Inside a container, 1 to 7 bytes left are skipped, not an issue. ExifTool is silent on both (measured: 3 bytes at end of file, 3 bytes at the end of `ipco`).
- **The containers the walker descends** (a fixed tree, depth at most 4, no recursion):
  - top level;
  - `meta` (full box);
  - inside `meta`: `iinf` (full box, then `infe` children), `iref` (full box, then reference boxes) and `iprp`, then `ipco`.

  Every other box is recorded and not entered: `mdat`, `free`, `skip`, `uuid`, `dinf`, `moov`, and unknown types. ExifTool reads XMP and QuickTime user data from some of these (DEC-026 amendment of 2026-12-17; SPEC-067). A `meta` inside another box is not entered. Measured: ExifTool reads nothing from a `meta` wrapped in `free`.
- **`ftyp`:**
  - Records the major brand, minor version and compatible brands (a borrowed slice).
  - The brand is **not judged**: `avif` and `mif1` walk like `heic`. Whether a brand is read is the audit's call (SPEC-063). ExifTool reads Exif and XMP from an `avif`-branded copy.
  - An `ftyp` shorter than 8 bytes of payload is `BadFtyp`, and the walk continues. Measured: ExifTool reads metadata after an empty `ftyp`.
- **`meta`:**
  - Every top-level `meta` is parsed, in order. The second and later give `ExtraMeta`.
  - Measured: ExifTool reads both of two top-level `meta` boxes (warning "XMP pointer references previous XMP directory"). A privacy audit must not read less than the oracle.
  - A `meta` placed after `mdat` is read (measured).
  - No top-level `meta` at a clean end gives `MissingMeta`.
  - A `meta` version other than 0 gives `UnsupportedBoxVersion`, and the box is still parsed as version 0. Measured: ExifTool reads a version-1 `meta`.
- **`pitm`:** v0 u16 or v1 u32 item ID.
- **`hdlr`:** the handler type (`pict`) is recorded.
- **`iinf` and `infe`:**
  - `iinf` v0 has a u16 entry count; v1 and later have a u32.
  - Every `infe` child is read whatever the count says. A count that differs from the number found gives `ItemCountMismatch`. Measured: ExifTool reads all three items with the count set to 1 and to 5.
  - **`infe` v2/v3:**
    - item ID: u16 for v2, u32 for v3;
    - protection index u16;
    - item type (4 bytes);
    - item name (NUL-terminated, bounded by the box);
    - for `mime`: content type, and an optional content encoding.
  - **`infe` v0/v1:**
    - item ID u16;
    - protection index;
    - name, content type and encoding strings;
    - **no item type**.

    Measured: ExifTool does not read an `Exif` item described by a v1 `infe`.
  - An `infe` above v3 gives `UnsupportedBoxVersion`, and the item is skipped.
  - A child that is not `infe` is skipped, not an issue (measured: ExifTool silent).
  - An `infe` too short for its fields gives `Truncated` at that box, and the item is skipped. Measured: ExifTool then reads no metadata at all ("Invalid atom size"), so we may read more. The SPEC-062 comparator records any difference.
- **`iloc`:**
  - Versions 0, 1 and 2. Anything else gives `UnsupportedBoxVersion`, and no location is read. Measured: "No Extents" in ExifTool for v3.
  - `offset_size`, `length_size` and `base_offset_size` are each 0, 4 or 8. `index_size` (v1/v2 only) is 0, 4 or 8. Any other value gives `BadIlocField`, and no location is read.
  - The item count is u16 (v0/v1) or u32 (v2).
  - **Per item:**
    - item ID: u16, or u32 for v2;
    - construction method: the low 4 bits of a u16, v1/v2 only, otherwise 0;
    - data reference index;
    - base offset;
    - extent count (u16);
    - each extent: (index), offset, length.
  - Running out of bytes mid-table gives `Truncated`, and the items read so far are kept. Measured: a count of 65,535 over three items reads the three silently.
  - Each extent is recorded as `u64` offset and length, with `base + offset` computed by checked arithmetic. Overflow gives `ExtentOutOfRange`.
  - All 10 field-size variants were read correctly by ExifTool: v0/v1/v2, 8-byte offsets and lengths, `index_size` 4, base 4, two extents, Exif in `idat`, `infe` v3, `iref` v1.
- **Extents checked** (records, not resolution):
  - **Construction method 0:** an extent whose `base + offset + length` runs past the end of the input gives `ExtentOutOfRange` (the extent is kept).
  - **Construction method 1:** the extent is checked against that `meta`'s `idat` payload. No `idat` gives `ExtentOutOfRange`.
  - **Method 2 and a nonzero data reference index** are recorded, not checked. SPEC-061 refuses them.
  - Measured, for SPEC-061 to settle:
    - an Exif extent longer than the file: ExifTool still reads the Exif;
    - an extent straddling the end of file: "Invalid EXIF header";
    - an extent of length 0: ExifTool reads no Exif (ISO says "to the end").
- **Duplicates:** an item ID listed twice in one `iloc` (or one `iinf`) gives `DuplicateItem`, and both entries are recorded in order. Measured: ExifTool uses the **later** `iloc` entry. That is SPEC-061's resolution rule to take or record.
- **`iref`:**
  - v0 u16 IDs, v1 u32 IDs.
  - Each child: reference type (`cdsc`, `thmb`, `dimg`, …), from-ID, a u16 count, to-IDs. The to-IDs are a borrowed slice with an iterator.
  - A child too short for its count gives `Truncated`; the rest of `iref` ends.
- **Unknown item IDs** are not the walker's problem: an `iloc` entry with no `infe` is recorded. Measured: ExifTool warns "No Extents" for the item that lost its entry.
- **Resource guards:**
  - `MAX_HEIC_BOXES = 65_536` recorded boxes (all depths);
  - `MAX_HEIC_ITEMS = 65_536` item records (`infe` plus `iloc` entries plus `iref` children, over all `meta`s);
  - `MAX_HEIC_EXTENTS = 65_536` extents;
  - `MAX_HEIC_ISSUES = 1024` ordinary issues.

  Each cap is exceeded once by a terminal halting issue (`TooManyBoxes`, `TooManyItems`, the existing `TooManyIssues`), as DEC-017 does.

  These are design bounds, not measurements. A 48 MP grid HEIC has on the order of 50 to 100 items. Every count is still bounded by the input length divided by the smallest record.
- **Progress:** every loop advances by at least 8 bytes (a box) or by the record size (a table entry), or ends. Work is linear in the input.
- **Zero-copy:** every payload, string and ID list is a subslice of the input (DEC-002). Structural records (`Vec`s of items and extents) are bounded by the caps.

## Alternatives considered

- **Recursive generic box tree** (descend every box that parses as boxes). Rejected: unbounded guessing, and ExifTool does not read a `meta` that is not top level.
- **Fatal on a bad `iloc` version or field size.** Rejected (DEC-001): `iinf` and `iref` are still useful to the audit, and ExifTool still names the items.
- **Read only the first `meta`.** Rejected: ExifTool reads both, and the second can hide personal data.
- **Resolve duplicates in the walker** (later wins). Rejected for the walker: the walker records and SPEC-061 decides against the oracle.
- **A brand allow-list in the walker.** Rejected: the audit decides. The walker reading `avif` costs nothing.

## Consequences

- **Positive:** a fifth container with the same tolerant discipline; every measured hostile shape is test data; memory and counts are bounded by constants.
- **Negative:** a fifth issue list; item records allocate (bounded).
- **Neutral:** `Error` gains variants (additive on a `#[non_exhaustive]` enum): `NotIsobmff`, `BadBoxSize`, `BadFtyp`, `UnsupportedBoxVersion`, `BadIlocField`, `ItemCountMismatch`, `DuplicateItem`, `ExtentOutOfRange`, `ExtraMeta`, `MissingMeta`, `TooManyBoxes` and `TooManyItems`. The spec fixes their fields.

## References

- Related specs: SPEC-060 (this walker), SPEC-061 (regions), SPEC-062 (parity), SPEC-063 (audit)
- Related decisions: DEC-001 (tolerant walk), DEC-002 (borrowed slices), DEC-006, DEC-017 (PNG walk), DEC-019 (WebP walk)
- External: ISO/IEC 14496-12 (ISOBMFF), ISO/IEC 23008-12 (HEIF items); design §6 (HEIC read-only in M1)

## Clarifications from the SPEC-060 build (2026-12-08)

These were decided in the build, where the text above was silent. Each has a test in `tests/heic_walk.rs`, and they are part of this proposed decision.

1. **`MissingMeta` follows only a clean end.** A top-level walk that ended on an issue (`Truncated`, `BadBoxSize`, a header that does not fit) does not also add `MissingMeta`. So a `meta` past end of file is one `Truncated`.
2. **A `size` from 2 to 7 (or a `largesize` below 16) is `BadBoxSize`; a `uuid` box too small for its user type is not.** A `uuid` box whose `size` is 8 to 23, or whose `largesize` is 16 to 31, is framed at its declared size, with no user type, and the walk continues; it is not an issue. Measured at the SPEC-060 verify: ExifTool reads Exif and XMP after such a box placed before `meta`, with no warning. (The build's first wording ended the walk there, which read less than ExifTool.) A `uuid` box with `size` 0 runs to the end of its parent; if fewer than 24 bytes remain it is a header that does not fit (`Truncated`), which can only happen at the end, so nothing after it is lost.
3. **A truncated `iloc` entry is dropped whole.** An `iloc` entry that runs out of bytes is not kept; the entries before it are, and the box gets `Truncated`.
4. **`ItemCountMismatch` is checked only when `iinf` ended cleanly.** "Found" counts every `infe` child seen, skipped ones included.
5. **Single-use boxes inside one `meta`.** The first `hdlr`, `pitm` and `ipma` win, and the **last** `idat` wins; later or earlier ones are recorded as boxes. A second `iloc` adds its locations to the first's. Measured at the SPEC-060 verify: ExifTool reads everything with two `pitm` boxes or a second `hdlr`, and with two or three `idat` boxes it resolves construction-method-1 extents against the last one. (The build's first wording said the first `idat` wins.)
6. **A `meta` with fewer than 4 payload bytes** counts as a top-level `meta`, so there is no `MissingMeta`. It gets `Truncated` and yields no `Meta`.
7. **The extent cap halts with `TooManyItems`,** carrying the extent limit in its field.
8. **When records count toward the caps.** Items count once a record is fully read, so a truncated record is not counted. Extents count as they are read, so a dropped entry's extents still count.
9. **`infe` strings after the name.** When the item type is `mime` and bytes remain, the `infe` gets a content type and an optional encoding. Versions 0 and 1 read the strings after the name the same way. Nothing else about the `infe` v1 extension is read.
10. **A halting issue stops all recording.** After `TooManyBoxes`, `TooManyItems` or `TooManyIssues`, no further box, item, location, extent or reference is recorded, including inside a table loop that is part-way through. (Found at the SPEC-060 verify: the `iloc` entry loop kept recording after `TooManyIssues`.)

## Amendment (2026-12-16, SPEC-064): `iloc` base and index field sizes

**Status: accepted (jysf chose at the SPEC-064 verify, 2026-12-16, to mirror ExifTool for the base; accepted when PR #107 merged, 2026-12-16).** At the design jysf first chose to decode the base; the verify (HANDOFF-168) showed that this reads less than ExifTool on files whose extents are absolute offsets beside a non-zero base, so the rule was changed before merge. It replaces the `iloc` bullet "`offset_size`, `length_size` and `base_offset_size` are each 0, 4 or 8. `index_size` (v1/v2 only) is 0, 4 or 8. Any other value gives `BadIlocField`, and no location is read." for the base and index fields only.

1. **Why.** The SPEC-061 verify found that ExifTool 13.55 reads an item whose `iloc` declares an `index_size` of 2, where the walker refused the whole `iloc`. That left the item with `NoItemExtents`, so `HeicMetadata::unread_items()` stayed 0 while ExifTool read the item. The SPEC-064 design (2026-12-16) measured every size from 0 to 15 for each field:
   - **`index_size`** (versions 1 and 2) and **`base_offset_size`**: ExifTool skips a field of any size from 0 to 15 and reads the item, silently. It uses the field's value only at 4 or 8 bytes. At any other size it takes the value as 0. A non-zero base at such a size is therefore ignored and the item's extents are read as absolute offsets. ExifTool finds the item when the writer wrote absolute offsets (the SPEC-064 verify: 111 files, every nonstandard size) and misses it when the writer lowered them by the base (the design's B2 to B4: nothing, or the wrong bytes, "Invalid EXIF header").
   - **`offset_size` and `length_size`**: only 4 and 8 read. At 0, 1 to 3 and 5 to 15 ExifTool reads nothing ("No Extents for Exif item" for a length size), the same as the walker today.
2. **The rule.**
   - `offset_size` and `length_size` are unchanged: 0, 4 or 8, and any other value gives `BadIlocField` with no location read.
   - `base_offset_size` and `index_size` (versions 1 and 2) may be any value from 0 to 15. The field's bytes are always read, so the entry stays aligned.
   - **The base** is decoded big-endian only at 4 or 8 bytes (and is 0 at size 0), as today. At any other size its value is taken as 0, as ExifTool 13.55 takes it, whatever the bytes hold. When the writer lowered the extents by that base, the item is then looked for in the wrong place, and its resolution can add an issue of its own (`ExifOffsetOutOfRange` on rows B2 to B4), as DEC-026 says for any Exif payload.
   - **The index** is decoded big-endian as ISO 14496-12 defines it (`unsigned int(size*8)`). A field of 9 to 15 bytes whose leading bytes are all zero is the value of its last 8 bytes; one whose leading bytes are not all zero is taken as 0. The index locates nothing for construction methods 0 and 1, so its value never changes what is read.
   - A size other than 0, 4 or 8 gives one non-halting `NonstandardIlocFieldSize { field, size, at }` per field, at the `iloc` box, base before index. The locations are read as usual.
   - Version 0's low nibble of byte 1 stays reserved and ignored.
3. **No recorded difference.** With the base taken as 0 at a nonstandard size, the walker reads exactly what ExifTool reads on every shape measured: the design's 21 rows and 64-file grids, and the verify's 2,736 files over versions 0 to 2 and base and index sizes 0 to 15, plus 111 files whose extents are absolute offsets beside a non-zero base. A file written with its extents relative to a non-zero base of a nonstandard size is read by neither tool (measured: rows B2 to B4, "Invalid EXIF header" or nothing). It is flagged by `NonstandardIlocFieldSize`.
4. **What does not change.** Extent checking, `ExtentOutOfRange` on overflow, the caps, the per-entry bounds (each entry is still at least 6 bytes) and every other `iloc` rule.

## Amendment (2026-12-17, SPEC-067; proposed, accepted on merge): the outside walk

ExifTool reads a HEIC as QuickTime: it finds metadata under `moov`, `meco` and `moof`, and in `keys`/`ilst` inside the HEIC's own `meta` (DEC-026 amendments of 2026-12-17). The walker therefore also descends:
- top-level `moov`, `meco` and `moof`;
- inside them, by a fixed table: `trak`, `mdia`, `minf`, `meco`, `traf` (inside a `moof` only: ExifTool reads a `meta` there and nowhere else), `udta`, and a `meta`, then its `ilst`. A `meta` is plain or full: if the 4 bytes after the header are zero they are a full-box header, otherwise the box is plain;
- inside the top-level HEIC `meta`, its `keys` and `ilst` children are recorded.

Depth stays at most 6, with no generic recursion and the same caps. A table container at depth 6 is counted once as unread and not entered. `uuid`, `free`, `skip`, `mdat` and unknown boxes are still not entered: a located `uuid`'s payload is read in place (DEC-026), not walked. A malformed box in the outside walk is the usual per-box issue.

The earlier sentence "Every other box is recorded and not entered: … `moov` …" is superseded for `moov`, `meco` and `moof`.
