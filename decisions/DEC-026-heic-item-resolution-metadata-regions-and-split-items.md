---
insight:
  id: DEC-026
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
created_at: 2026-12-09
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - "src/heic/**"
  - "src/error.rs"
  - "src/tiff/mod.rs"
  - "fuzz/**"
tags:
  - parser
  - heic
  - isobmff
  - metadata
  - policy
---
# DEC-026: HEIC item resolution, metadata regions and split items

**Status: accepted (proposed at the SPEC-061 design, 2026-12-09; accepted when PR #106 merged).** jysf chose the split-item rule (a caller buffer) at design on 2026-12-09.

## Decision

`heic::metadata` turns DEC-025's walk into metadata:
- **Exif blocks:** each `Exif` item's TIFF data, handed to the unchanged tolerant TIFF engine;
- **XMP regions:** each `mime` item with content type `application/rdf+xml`, located, never decoded;
- **ICC regions:** each `colr` property of colour type `prof` or `rICC`, located, never decoded.

An item's bytes are its extents **joined in the order listed**. One piece, or pieces that sit end to end in the same source, are one borrowed slice. Pieces that do not (a gap, or out of order) make a **split item**. `read_with(data, &mut scratch)` copies a split item's pieces into the caller's buffer and reads it, so the library reads what ExifTool reads. `read(data)` reports a split item as an issue and does not read it.

The rules follow ExifTool 13.55 as measured at the SPEC-061 design. Where we differ, the difference is listed below. Each one reads at least as much as ExifTool, except difference 6 under `read` and two that are bounded by design (differences 9 and 10). Every item those three leave unread counts in `unread_items()`, so an audit never calls such a file clean.

## Context

DEC-025 (accepted when PR #105 merged, 2026-12-09) walks the boxes and item tables but reads no item data. It left four questions to this spec: which duplicate wins, zero-length extents, which `idat`, and refusing construction method 2. The SPEC-061 design measured 97 code-built files with ExifTool 13.55 (`-a -G1 -s -Artist -XMP-dc:Creator -ICC_Profile:ProfileDescription -Warning`, macOS). Every one exited 0. The spec's measured table holds every row.

## Policy detail

### Which items are read

- **Metas:** every top-level `meta` the walker parsed, in file order. Measured: ExifTool reads Exif in a second `meta`, and in a second `meta` alone.
- **Order within a `meta`:** ascending item ID. Measured: ExifTool processes items in ID order whatever the `iinf` order (it warns "Item info entries are out of order"; we do not).
- **An item is Exif** when an `infe` for its ID has item type `Exif` (exact bytes; `exif` is not).
- **An item is XMP** when an `infe` for its ID has content type exactly `application/rdf+xml` and either item type `mime` (versions 2 and 3) or version 0 or 1, which have no item type. Measured at the SPEC-061 verify: ExifTool reads XMP from a version 0 or 1 `infe` with that content type, and not with `application/xml`. Byte-exact: no case folding, no parameters, no trimming. Measured: ExifTool reads none of `APPLICATION/RDF+XML`, `application/rdf+xml; charset=utf-8`, a trailing space, `application/xml`, `text/xml`, an empty type, or item type `XMP `.
- **Duplicate `infe` IDs:** the item is read as **every kind any of its entries names**. Measured: ExifTool reads such an item as XMP whenever either entry is `mime` `application/rdf+xml`, and never as Exif. We also try it as Exif (difference 1).
- **The location** is the **last** `iloc` entry with that ID, across every `iloc` in the `meta` (DEC-025 clarification 5). Measured at SPEC-060: ExifTool uses the later entry.
- **`iref`, `pitm` and the `infe` hidden flag** do not matter. Measured: Exif is read with no `cdsc`, with `cdsc` to a non-primary item, when the Exif item is itself the primary, and when hidden.

### When an item is not read

Each gives an issue, at the item's `iloc` entry offset (or its `infe` offset when it has no entry), and no block or region:
- **No location**, or a location with no extents: `NoItemExtents`. Measured: "No Extents for Exif item".
- **Protection index not 0:** `ProtectedItem`. Measured: "Can't currently decode protected Exif metadata".
- **Construction method other than 0 or 1, or a data reference index not 0:** `UnsupportedItemLocation`. Measured: method 2 warns "Can't currently extract Exif with construction method 2"; a data reference index of 1 reads nothing, silently (difference 3).
- **No bytes after the join** (every extent starts past its source's end, has length 0, or method 1 has no `idat`): `EmptyItem`. Measured: ExifTool reads nothing; silently for length 0 and a method-0 start past the end, "Invalid EXIF header" for a method-1 start past the `idat`, "No 'idat' for Exif object…" with no `idat`. The walker has already given `ExtentOutOfRange` for each out-of-range extent.
- **Split, under `read`:** `FragmentedItem`.
- **Split, under `read_with`, over budget:** `ItemTooLarge`.
- **An item the walk never located** (an `iloc` entry with no `infe`) is not read, and gives no issue. Measured: ExifTool reads nothing, silently.

### Joining extents

- **Source:** method 0 is the whole input. Method 1 is the `meta`'s last `idat` payload (DEC-025 clarification 5).
- **Each extent** contributes `source[start .. min(start + length, len)]`, where `start` is DEC-025's checked `base + offset`:
  - a start at or past the source's end contributes nothing;
  - a length that runs past the end is **cut at the end**, measured for method 0 (+1, +100, +1,000, +100,000, with the item last in the file and not last) and method 1;
  - **length 0 contributes nothing.** ISO 14496-12 says length 0 means "to the end of the source". ExifTool reads nothing, and so do we (no difference: neither reads).
- **The join** is the contributing pieces in the order listed. Measured: ExifTool reads Exif and XMP split in two or three extents, end to end, with a 12-byte gap, and in reverse file order.
- **Borrowed or split:** when every contributing piece starts where the one before it ended, in the same source, the join is the one borrowed slice from the first start to the last end. Otherwise the item is split.
- **`read_with`** clears the caller's buffer, appends every split item's pieces, and then borrows the buffer for the result's lifetime. Every block and region borrows the input or that buffer, and nothing else.
- **Budget:** the buffer never holds more than the input's length. Split items are joined in two passes: every item that is Exif first (in the order above), then the XMP-only items, so an XMP decoy cannot use up the budget before an Exif item. A split item that would pass the budget gets `ItemTooLarge` and is not read (difference 10). jysf chose this at the SPEC-061 verify (2026-12-09). A hostile `iloc` can list one large extent 65,536 times. Real files are not split at all.

### Exif payload

An Exif item's bytes `d`, tested in this order:
1. **`d` starts `Exif\0\0`:** the TIFF data is `d[6..]`, with a `MissingExifOffset` issue. Measured: read, "Missing Exif header size".
2. **`d` starts with a TIFF header** (`II*\0` or `MM\0*`): the TIFF data is `d`, with `MissingExifOffset`. Measured: read, "Missing Exif header".
3. **`d` is shorter than 4 bytes:** `ExifOffsetOutOfRange`, no block. Measured: nothing read (ExifTool warns "Invalid XMP" for 2 bytes; difference 4).
4. **Otherwise** the first 4 bytes are a big-endian offset `o`:
   - if `4 + o` is past `d`'s end (computed without overflow), `ExifOffsetOutOfRange`, no block. Measured: "Invalid EXIF header", including `o` = 0xFFFFFFF0.
   - otherwise the TIFF data is `d[4 + o ..]`, possibly empty. Measured: read with `o` = 0, with `o` = 6 before `Exif\0\0` (the Apple form) and with `o` = 3 before 3 junk bytes. A TIFF parse that fails is kept as the block's fatal TIFF error (DEC-006), as WebP does. Measured: ExifTool reads nothing, silently, for `o` = 0 before `Exif\0\0`, for garbage, for an empty TIFF, and for a bare 8-byte header.

### Several Exif items

Every Exif item is read, in the order above, until `MAX_HEIC_EXIF_BLOCKS` (16) blocks have **parsed**. A block whose TIFF parse failed, and an item that is not read, do not count. Each item after the first gets `ExtraExif` (the WebP rule; ExifTool warns nothing, difference 5). An item after the cap is reached is not resolved and gets `TooManyExifBlocks` instead, so the audit can tell metadata present but unread from metadata read (difference 9). An item that is also XMP keeps its XMP region when its Exif is over the cap; only the Exif is flagged (measured at fix round 1, fixture Z12: ExifTool agrees). jysf chose this at the SPEC-061 verify (2026-12-09). Measured: ExifTool reads GPS from a 17th Exif item after 16 unreadable, junk or valid ones. The primary Exif is the first block whose TIFF parse succeeded (the PNG and WebP rule).

Measured: ExifTool reads every Exif item and every XMP item (`-a`). With one tag in two blocks, its default output shows the **later** block's value (IDs 2 then 4 shows 4; IDs 5 then 4 shows 5; two `meta`s shows the second). SPEC-062's comparator must account for this.

### XMP

An XMP item is a region with its joined bytes and its content encoding. An empty encoding string is none. A non-empty encoding is **located, never decoded**, the DEC-018 rule for PNG.

Measured: ExifTool inflates `deflate` (a zlib stream), warns "Error inflating XMP metadata" on a bad stream, and warns "Can't currently decode gzip encoded…" for other encodings. We locate all three without decoding (difference 2).

### ICC

Every `colr` box among a `meta`'s `ipco` children, in box order, whose payload is at least 4 bytes, has colour type `prof` or `rICC`, and has a non-empty body after the type is a region: its body, borrowed. `ipma` association does not matter. `nclx`, an empty body, and a `colr` under 4 bytes are no region and no issue.

Measured:
- `prof` and `rICC` are both read.
- With two profiles, both are read (`ICC_Profile`, `ICC_Profile2`), and the default output shows the later.
- A profile in a second `meta`, with no `ipma`, is read.
- `nclx`, empty and short are silent.
- A junk or over-long body is read with "Bad length ICC_Profile". We locate it and validate nothing.

### Issues, halts and bounds

- **Issues** are `HeicIssue`s, after the walker's, through one `record` function.
- **After a halting walk** (DEC-025 clarification 10), blocks and regions are still extracted, and no extraction issue is recorded. This is the WebP and PNG rule.
- **The combined list honours `MAX_HEIC_ISSUES`:** the issue that would pass it is replaced by one `TooManyIssues`, and recording stops.
- **Bounds:** parsed blocks are capped at 16. Blocks whose TIFF parse fails are not capped, so a failed parse must cost O(1): the TIFF engine reads an IFD's next-IFD pointer before its entries, so a table that does not fit fails before any entry is read (reworded at the SPEC-061 verify round 2, which measured 32,700 junk items over one 786 KB TIFF taking 5 s). Each `meta`'s items and locations are indexed by ID once, so resolution is O(items + locations), not quadratic. Regions are bounded by the walker's item and box caps. The buffer is bounded by the input length. Work is linear in the input, the items and the extents.
- **Unread items, outside the issue list:** `HeicMetadata::unread_items()` counts the Exif and XMP items that were present but refused by the block cap (`TooManyExifBlocks`) or the budget (`ItemTooLarge`), or, under `read`, not read because it is split (`FragmentedItem`). The count is kept whether or not the issue could be recorded: the issue list can be full, or the walk halted. Differences 9 and 10 are therefore always visible. jysf chose this at the SPEC-061 verify round 2 (2026-12-10), after 600 unlocated Exif items filled the issue list ahead of a GPS item's flag. Split items under `read` were added at verify round 3 (jysf, 2026-12-11), after 1,100 unlocated Exif items hid a split GPS item's `FragmentedItem`.

### Recorded differences from ExifTool 13.55

Differences 1 to 8 read at least as much as ExifTool, or differ only in a warning, except difference 6 under `read`, which reads less and always counts in `unread_items()`. Differences 9 and 10 read less, are bounded by design, and always count in `unread_items()`, with their issue when the list has room. SPEC-063 must treat a non-zero `unread_items()` as metadata present but unread.

1. A duplicate `infe` ID with an `Exif` and a `mime` `application/rdf+xml` entry is read as both. ExifTool treats it as XMP only: when the bytes are Exif it reads nothing, and warns "Item info entries are out of order" and "[minor] Empty XMP". We read every Exif selector, and locate an XMP region ExifTool cannot parse (reworded at the SPEC-062 verify, 2026-12-17).
2. An XMP item with a content encoding is located, not inflated. ExifTool inflates `deflate`. The audit (SPEC-063) can flag the region as encoded.
3. A data reference index other than 0 gives `UnsupportedItemLocation`. ExifTool is silent. Neither reads.
4. A 2-byte Exif item gives `ExifOffsetOutOfRange`. ExifTool warns "Invalid XMP". Neither reads.
5. A second Exif item gives `ExtraExif`. ExifTool is silent and reads both, as we do.
6. `read` (no buffer) does not read a split item; `read_with` does. Under `read` the item gets `FragmentedItem` and counts in `unread_items()`. The parity and audit paths use `read_with`.
7. A length-0 extent is skipped and the extents after it are read. ExifTool stops at the first length-0 extent and reads only the extents before it, wherever the empty extent points. When it is first, ExifTool reads nothing. When it sits between two extents, the TIFF is cut there: ExifTool reads the tags whose data lies before the cut, with the same values as ours, and warns "Bad ExifIFD directory" or "Bad GPSInfo SubDirectory start". We read a superset. A length-0 extent last changes nothing on either side (build clarification 6; reworded at the SPEC-062 verify, 2026-12-17).
8. A first extent starting past the end is skipped and the rest read; ExifTool reads nothing (build clarification 6).
9. **Reads less, flagged.** A valid Exif item after 16 parsed blocks is not read; it gets `TooManyExifBlocks`. ExifTool reads it. Sixteen bare 8-byte TIFF headers count as parsed blocks, so a 192-byte decoy is enough to push a later GPS item over the cap. It is flagged and counted.
10. **Reads less, flagged.** A split item whose join would pass the budget is not read; it gets `ItemTooLarge`. ExifTool reads it: an extent listed twice over more than half the file; an XMP item whose bytes exceed what is left; a split junk Exif item that uses up the budget before a split Exif item. The two passes protect Exif only from XMP decoys.

## Alternatives considered

- **Borrow only, and flag split items.** Rejected by jysf at design: a split Exif item is a hostile shape that hides GPS from an audit that reads less than ExifTool.
- **Allocate the join inside the result** (an owned `Vec` per item). Rejected: a `Container<'a>` cannot borrow from the struct that owns its bytes. The caller's buffer keeps every slice on one lifetime without `unsafe`.
- **Length 0 means "to the end"** (ISO 14496-12). Rejected: ExifTool reads nothing, and reading the rest of the file as Exif or XMP would invent data.
- **Read only the primary item's metadata** (`cdsc` to `pitm`). Rejected: ExifTool ignores `iref`, and an unlinked Exif item can still hold GPS.
- **Case-insensitive or parameter-tolerant XMP content types.** Rejected: ExifTool matches the exact bytes. We would read more, but SPEC-062's parity would show a difference with no privacy gain. Such an item is still an item the audit can list.

## Consequences

- **Positive:** HEIC metadata reads by the same rules as ExifTool on every measured shape, and split items cannot hide data from `read_with`.
- **Negative:** a second entry point (`read_with`) and a caller-owned buffer. `HeicExifBlock::tiff_at` is `None` for joined bytes.
- **Neutral:** `Error` gains `NoItemExtents`, `ProtectedItem`, `UnsupportedItemLocation`, `EmptyItem`, `FragmentedItem`, `ItemTooLarge`, `MissingExifOffset`, `ExifOffsetOutOfRange` and `TooManyExifBlocks`. `ExtraExif` is reused. These are additive on a `#[non_exhaustive]` enum. The spec fixes their fields. The TIFF engine's `read_ifd` reads the next-IFD pointer before the entries; no entry error is reachable while entries are read, so both success and failure are unchanged for every input. Verify round 3 compared the old and new `read_ifd` over 928,276 TIFF and Exif inputs, and the results were byte-identical.

## References

- Related specs: SPEC-060 (walker), SPEC-061 (this), SPEC-062 (parity), SPEC-063 (audit)
- Related decisions: DEC-002 (borrowed slices), DEC-006 (fatal TIFF errors as data), DEC-018 (PNG regions, nothing inflated), DEC-019 (WebP regions), DEC-025 (HEIC walk)
- External: ISO/IEC 14496-12 §8.11.3 (`iloc`), ISO/IEC 23008-12 (HEIF `Exif` item, `colr`)

## Clarifications from the SPEC-061 build (2026-12-09)

The build decided these where the text above was silent. Each was measured where a shape exists (fixtures Z1 to Z11 in the oracle record), and each has a test. They are part of this proposed decision, for the verify to check.

1. **Check order for an item that is not read:**
   1. construction method above 1;
   2. protection index;
   3. data reference index;
   4. no location or no extents.

   ExifTool's warnings agree on every pair measured (Z1, Z2, Z9, Z10).
2. **Protection with several `infe` for one ID** is the last `infe`'s index (four Z3 shapes).
3. **`ExtraExif`** is counted over every `Exif` item after the first, across every `meta`, including an item that is not read. It is recorded before that item's own issues. After 16 blocks have parsed, an item is not resolved and gets `TooManyExifBlocks` (reworded at the SPEC-061 verify: the build counted items, not parsed blocks, so 16 unreadable items hid a 17th with GPS).
4. **A content encoding with several qualifying `infe`** is the last one's. **An item that is both Exif and XMP** gets one location issue, and both kinds share the joined bytes. **An item with no `iloc` entry** takes its issue offset from its first `infe` box.
5. **Two `iloc` entries for one ID** give the walker's `DuplicateItem`, and the last wins (Z11; ExifTool reads the later).
6. **Extents ExifTool refuses where we read the rest** (recorded differences 7 and 8; each reads more):
   - **Difference 7:** ExifTool reads only the extents before the first length-0 extent. In Z8 the empty extent is first, so it reads nothing. In Z4 the extent before the empty one holds 10 bytes, not a TIFF, so it reads nothing there either; with a whole IFD0 before the cut (SPEC-062's `heic-exif-zero-extent-between`) it reads IFD0. We skip the empty extent and read the rest, so in Z4 the item stays one borrowed slice (reworded at the SPEC-062 verify).
   - **Difference 8:** ExifTool reads nothing when the first extent starts past the end (Z6). We read the later extents.
   - **Not a difference:** a later extent past the end is skipped, and ExifTool still reads the rest (Z7).
7. **`infe` versions 0 and 1** are never Exif (no item type), but are XMP when their content type is exactly `application/rdf+xml` (reworded at the SPEC-061 verify: the build said never XMP, which read less than ExifTool).
8. **`tiff_at` for a method-1 item** is the `idat` payload's input offset plus the start.
9. **Halts and budget:**
   - A walk halted by `TooManyIssues`, `TooManyBoxes` or `TooManyItems` stops every extraction issue.
   - The extraction's own `TooManyIssues` stops recording only, and extraction continues.
   - The budget is the input length minus what the buffer already holds. `ItemTooLarge` reports the bytes needed and the bytes left. `FragmentedItem.pieces` counts the non-empty contributing pieces.
10. **`unread_items()` counting** (fix round 2, HANDOFF-163):
    - It counts per item, once. An Exif item over the cap whose XMP is still read (Z12) counts once, as does an item refused for both kinds.
    - Under `read`, no join is attempted. A split item gets `FragmentedItem` and counts once, whether or not the issue was recorded (verify round 3, jysf 2026-12-11). The block cap still counts.
    - A halted walk still counts, because the extraction runs.
    - The judge treats the issue list as full when it ends in `TooManyIssues` or holds `TooManyBoxes` or `TooManyItems`. Then the named issue may be missing, but the count may not.

## Amendment (2026-12-16, SPEC-064): no new difference

**Status: accepted (proposed at the SPEC-064 verify, 2026-12-16; accepted when PR #107 merged, 2026-12-16).** The SPEC-064 design proposed a difference 11 here, for a non-zero `iloc` base of a size other than 4 or 8, which we would have decoded and ExifTool 13.55 takes as 0. The SPEC-064 verify showed that decoding reads less than ExifTool when the extents are absolute offsets beside such a base, and jysf chose (2026-12-16) to take the base as 0 as ExifTool does (DEC-025, amendment of 2026-12-16). There is therefore no difference 11, and the list stays at ten.

## Amendment (2026-12-17, SPEC-062): one more reads-more shape, and XMP outside items

**Status: proposed (accepted when SPEC-062 merges).** The SPEC-062 verify (HANDOFF-174) re-measured differences 1 and 7; their wording above is corrected. It also measured two things this DEC did not cover:

- **Not numbered, we read more:** with construction method 1 and the Exif item in the second of two `idat` boxes, ExifTool can warn "ExifIFD pointer references previous EXIF directory" and drop the 8 ExifIFD selectors, keeping IFD0 and GPS. We read all 20. It depends on where the ExifIFD lands in the file, not on the `iloc` version. With `tiff_full(1)`, version 2 warns only at a 17-byte first `idat` (lengths 1–64 swept), and version 1 only at 23. The 6-byte gap is how much longer version 2's `iloc` is. `heic-exif-iloc-v1-idat-two-boxes` (version 1, 17 bytes) is a layout control (corrected at the SPEC-062 verify round 2). It looks like an address collision inside ExifTool. It is pinned in SPEC-062 (`heic-exif-iloc-v2-idat-two-boxes`, question `heic-exiftool-idat-address-collision`).
- **XMP outside items, ExifTool reads more, uncounted today:** ExifTool reads XMP (CreatorTool, and GPS in `XMP-exif`) from a top-level `uuid` box with the XMP UUID `BE7ACFCB-97A9-42E8-9C71-999491E3AFAC` (before or after `meta`, or with no `meta`), from `moov/udta/XMP_`, and from `moov/trak/udta/XMP_` (added at the SPEC-062 verify round 2). The walker does not enter `uuid` or `moov` (DEC-025), so we locate nothing and `unread_items()` stays 0. jysf chose on 2026-12-17 to locate them in a spec of their own (SPEC-067), which must ship before SPEC-063 wires HEIC into the audit. SPEC-062 pins the shapes as named exceptions that the new spec removes. Measured to agree, as neither tool reads them: `moov/uuid`, `moov/udta/meta/XMP_`, a top-level `udta/XMP_` (for the XMP tags the compared selectors hold: ExifTool prints that packet as a raw `FLIR` value, which SPEC-070 counts), a `meta`/`xml ` box, `moov/trak/uuid` (with the XMP UUID), `moov/trak/meta/XMP_`, the `mdia` and `minf` `udta` boxes, `moov/udta/uuid`, `moov/XMP_`, a `uuid` with another UUID, and a `uuid` inside `free` or `meta`.
- **QuickTime metadata outside items, ExifTool reads more, uncounted today (SPEC-062 verify round 2):** ExifTool reads `moov/udta/©xyz` and `moov/udta/meta/ilst/©xyz` as `UserData:GPSCoordinates`, and fills `Composite:GPSLatitude` and `GPSLongitude`. It does so with them before or after `meta`, or with no `meta`, and gives no warning. We locate nothing, and `unread_items()` stays 0. jysf chose on 2026-12-17 to widen SPEC-067 to every place under `moov` (and `uuid`) where ExifTool reads XMP or GPS, still before SPEC-063. SPEC-062 pins the shapes as named exceptions.
- **More families outside items (SPEC-062 verify rounds 3 and 4):** ExifTool reads all 20 Exif selectors from a TIFF under `moov`. The places are Canon's `moov/uuid` `85C0B687-…` `CMT1`, `moov/udta/RMKN`, `SIGM`, `MVTG` and `moov/trak/udta/RMKN`. Beside a real Exif item, ExifTool takes the outside value for 16 selectors and keeps the item's for the four where the first block wins (ImageWidth, ImageHeight, Orientation, XResolution). ExifTool also reads GPS from Apple `mdta` `location.ISO6709` keys, which can sit in plain `moov/meta`, `udta/meta`, `trak/meta`, `meco/meta`, `moof/meta`, and in the HEIC's own top-level `meta` as `keys` + `ilst`. It reads GPS from ItemList `©xyz` in those `meta` boxes and from 3GPP `loci`. A `moov/udta/@xyz` atom, as built with a length and language header, gives only the raw string as `Composite:GPSLatitude` and no longitude. It reads XMP from `moov/trak/uuid` with the SphericalVideoXML UUID. We count nothing in any of these. `moov/trak/uuid` agrees only with the XMP UUID. jysf chose on 2026-12-17 that SPEC-067 covers all of them, Canon's included. SPEC-062 pins one per family.


## Amendment (2026-12-17, SPEC-067; proposed, accepted on merge): metadata outside items, located or counted

jysf chose the hybrid rule on 2026-12-17. SPEC-067's "The rule" has the full tables and the measurements behind them.

1. **Located:**
   - XMP in a top-level `uuid` with the XMP UUID, in `XMP_` in a `udta`, and in a `uuid` with the SphericalVideoXML UUID in any `trak` the walk enters, as `HeicRegion::XmpBox`;
   - a plain TIFF in Canon's `moov/uuid` `CMT1` and in `RMKN` or `SIGM` in a `udta`, as Exif blocks with `HeicSource::Box`.
2. **Counted** as present but unread: every other metadata-bearing box in the outside walk. That means:
   - `udta` children;
   - `meta`s;
   - a `uuid` that is a direct child of `moov` and is not located (Canon's `CMT2`–`CMT4` included, being TIFFs whose root IFD is not IFD0). A `uuid` under `trak`, `mdia`, `minf`, `meco`, `moof` or `traf` is neither located nor counted, except the spherical one: ExifTool reads none of them (measured at verify round 1);
   - an `ilst` in the HEIC's own `meta`;
   - an `mvhd`, `tkhd` or `mdhd` with non-zero times;
   - a top-level `IDIT`;
   - a `©`-prefixed atom (`©xyz`, `©mak`) at the top level or directly in a table container other than a `udta`. ExifTool prints these as raw `UserData` values and fills none of the 22 compared selectors (verify round 1; jysf chose to count them).

   Each adds 1 to `unread_boxes()` and gives one non-halting `UnreadMetadataBox { box_type, offset }`. No QuickTime atom is decoded.
3. **Order.** Exif blocks and regions are reported in file order. An item takes its `meta` box's offset; an outside box takes its own. This is ExifTool's order (measured: E1–E6, X4). Its per-selector first/last merge then applies across item and outside blocks alike.
4. **Differences.**
   - We read more GPS from `moov/trak/udta/RMKN`, where ExifTool gives no Composite GPS.
   - We locate `XMP_` in a `udta` below `mdia`, `minf`, `meco`, `moof`, `udta/udta` or `udta/trak/udta`, where ExifTool reads nothing. It is the safe side for an audit: a packet we report that ExifTool does not.
   - We locate the SphericalVideoXML `uuid` in a `trak` under `moof`, `meco`, `moov/meco` or `moof/traf`, where ExifTool reads it only from `moov/trak` (verify round 2).
   - We locate `RMKN` or `SIGM` in a `udta` under `moov/trak/mdia`, `moov/trak/mdia/minf`, `meco`, `moov/meco`, `moof`, `moof/traf`, `moof/trak`, `moof/traf/trak` or `moov/udta/udta`, where ExifTool reads nothing (verify round 2). Like the `XMP_` case, these are on the safe side.
   - Where ExifTool reads Canon `CMT2`/`CMT4`, we read `CMT1`'s values and count the rest.
   - A `meta` with `keys` `location.ISO6709` inside `moof/traf` gives ExifTool a GPS pair (and one inside `moov/traf` or `meco/traf` gives nothing); we count every `meta` the walk enters, a `traf` of a `moof` included (verify round 1).

   The pairs are pinned in SPEC-062's records. The earlier "uncounted today" bullets of the 2026-12-17 amendment are resolved by this one.

## Amendment (2026-12-18, SPEC-069; proposed, accepted on merge): C2PA manifest box

jysf chose "mirror ExifTool" for format behaviour earlier in M1, and SPEC-069 locates the one C2PA box ExifTool 13.55 reads in a HEIC. SPEC-069's "Measured at design" table has the measurements behind each clause (shapes A to AI, 13.55).

1. **Where.** Only a `uuid` box at the top level of the file, wherever it is among the other top-level boxes, whose user type is the C2PA BMFF UUID `D8FEC3D6-1B0E-483C-9297-5828877EC481`. That UUID is the walker's own constant, not `C2PA_STORE_UUID`, which types a `jumd` inside the JUMBF. A `uuid` of that type anywhere else (under `moov`, `meta`, `trak` or any other box) is not located by this rule; a `moov/uuid` stays counted as the SPEC-067 amendment says.
2. **The payload.** Let `p` be the box payload after the 16-byte user type.
   - Skip 4 bytes of version and flags, which are not checked. If `p` has fewer than 4 bytes, or exactly 4 (so there is no NUL), the box is not located.
   - The purpose is the bytes up to the first NUL after them. If there is no NUL, the box is not located.
   - If the purpose is not exactly the 8 bytes `manifest`, the box is not located. ExifTool prints nothing for `merkle`, `update`, any other word, `Manifest`, `manifesto` or `manifestX`.
   - Skip the NUL and 8 offset bytes, whose value is not checked. If fewer than 8 bytes follow the NUL, the box is not located.
   - The JUMBF is every byte after that, to the end of the payload, and may be empty.
3. **Located, not decoded.** Each located box becomes one `HeicRegion::Jumbf { offset, data }`: `offset` is the `uuid` box's input offset and `data` is the JUMBF, borrowed from the input. Regions are reported in file order with the other regions and Exif blocks, at the `uuid`'s own offset (clause 3 of the SPEC-067 amendment). A located box is not counted in `unread_boxes()` and adds no issue; a box that is not located is neither counted nor an issue, and does not end the walk. No JUMBF box inside it is walked.
4. **Named.** The audit names the region `c2pa` (`RegionKind::C2pa`) when `is_c2pa_store(data)` holds and `jumbf` (`RegionKind::Jumbf`) otherwise, by DEC-006's amendment of 2026-12-08. Its category is `Jumbf`, or none when `data` is empty. Severity, the presets, the preview and the may-hold relation are unchanged: a HEIC is read-only and `strip` still refuses it. The segment is the index of the `uuid` box. The report schema stays at version 2, with no new region value.
5. **Recorded differences** (added to clause 4 of the SPEC-067 amendment):
   - A box with no 8-byte offset field: ExifTool skips 8 bytes of the store and reads its `jumd`, so it prints the C2PA type; ours is `jumbf`.
   - A store whose `LBox` is 0: ExifTool reads to the end; ours is `jumbf`, as DEC-006 rule 4 says for every container.
   - Bytes before the store's first box (for example 4 zero bytes): we locate the region and name it `jumbf`, where ExifTool reads nothing. This is the safe side for an audit.

Not covered: parsing or validating a manifest; C2PA in an `Exif` or `mime` item, in `idat` or in a nested `uuid` (ExifTool reads none of them); the `merkle` and `update` purposes, which hold hashes and update manifests; a JUMBF in an Exif `0xCD41` tag (DEC-006 rule 4).

## Amendment (2026-12-19, SPEC-070; proposed, accepted on merge): top-level udta

jysf chose "count, mirroring ExifTool" on 2026-12-18 over reusing the `moov/udta` rule, which would locate `XMP_` and `RMKN`/`SIGM` and enter nested boxes where ExifTool decodes nothing. SPEC-070's "Measured at design" has the measurements behind each clause (40 fixtures, ExifTool 13.55). ExifTool reads a top-level `udta` through its FLIR table: each child prints as at most one raw value in group `FLIR`, and nothing inside a child is decoded.

1. **Where.** A `udta` box at the top level of the file, wherever it is among the other top-level boxes. Every top-level `udta` is entered, two of them and one before the `meta` included. A `udta` anywhere else stays under the SPEC-067 amendment, unchanged.
2. **Counted, never entered or located.** Each direct child of a top-level `udta` is counted unless its type is `uuid` (ExifTool prints nothing for one, whatever its user type, the XMP and C2PA UUIDs included) or its payload is empty. Each counted child adds 1 to `unread_boxes()` and gives one non-halting `UnreadMetadataBox { box_type, offset }` with the child's own type and input offset, the SPEC-067 form. No child is entered, decoded or located: not `XMP_`, `RMKN`, `SIGM`, `MVTG`, and not a nested `meta` or `udta`, which counts once with nothing inside it counted.
3. **The walk.** The children are framed by the walker's existing rules and recorded in the box list, as any container's children. A child that runs past the `udta` gives `Truncated`, and one too small for its header gives `BadBoxSize`; in both cases the `udta` ends there and the top-level walk goes on after it. One to seven bytes after the last child are skipped silently. A top-level `udta` that runs past the end of the file gives the top-level `Truncated`, as any top-level box does. A size-0 child runs to the end of the `udta`, and a size-0 top-level `udta` to the end of the file (the walker's size-0 rule).
4. **Audit.** Each counted child is one finding under SPEC-063's mapping: the category of its box type (`©xyz` is `gps`, `©mak` `camera_model`; `XMP_`, `RMKN` and `meta` are `other_segment`, not `xmp`, because ExifTool prints the packet as a raw value and decodes no XMP tag). Each adds one failed block, so the file is not clean and reads `unreadable`. Nothing in `src/audit` changes.
5. **Recorded differences** (added to clause 4 of the SPEC-067 amendment):
   - D1, an empty child that is not a `©` atom: ExifTool prints an empty value and we count nothing, since an empty payload holds no metadata.
   - D2, a `©` atom whose payload is not a well-formed QuickTime string (empty, two bytes, a zero length, raw text with no header, or a length past the payload): ExifTool prints nothing and we count it. This is the safe side for an audit: such an atom may hold a raw location ExifTool does not show.
   - D3, a size-0 child: ExifTool prints nothing for it and we count it when the bytes to the end of the `udta` are not empty. Safe side.
   - D4, a size-0 top-level `udta`: ExifTool prints nothing and we count its children. Safe side.

   So nothing ExifTool prints from a top-level `udta` is left uncounted, except an empty value (D1).

Not covered: decoding any QuickTime atom; a `udta` inside a top-level box the walk does not enter (`free`, `skip`, `mdat`); any change to `udta` under `moov`, `trak`, `mdia`, `meco` or `moof`.
