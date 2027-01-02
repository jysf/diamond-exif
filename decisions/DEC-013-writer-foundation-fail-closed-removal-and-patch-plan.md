---
insight:
  id: DEC-013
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

created_at: 2026-11-10
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - "src/write/**"
  - "src/jpeg/**"
  - "tests/strip*.rs"
  - "src/write/exif*.rs"
  - "fuzz/fuzz_targets/rewrite_jpeg.rs"

tags:
  - writer
  - strip
  - jpeg
  - mpf
  - fail-closed
  - invariants
---

# DEC-013: The writer — a fail-closed plan of removals and same-length patches, checked against the audit before any byte is returned

## Decision

`strip` is a **pure function from input bytes and a policy to new bytes or a typed refusal**. It never returns a file that still contains a finding whose category the policy removes, and it never returns a file in which anything but the policy's targets changed. The foundation has seven parts; SPEC-020 implements them for JPEG, SPEC-021 and SPEC-022 reuse them.

**1. An edit plan has two operations only.** `Remove(range)` deletes bytes; `Patch(offset, bytes)` overwrites bytes **in place at the same length**. There is no insert, no grow, no move. The output is the input with the removal ranges deleted and the patches applied; its length is the input length minus the removed bytes, so `output.len() <= input.len()` always. A plan is valid only if its ranges lie inside the input, are sorted and disjoint after merging, and no patch lies inside a removal. Applying a plan is pure, deterministic and uses checked arithmetic. (Net-new insertion, such as writing a minimal Exif block that keeps Orientation, is a later decision: it needs a growth rule and is not a strip.)

**2. Fail closed.** If the library cannot do exactly what the policy says, `strip` returns `Err` and **no bytes**. It never returns a best-effort file with a list of what was left. The refusals are a closed, typed set: the container is not supported by this writer; the structure is not trustworthy enough to cut (a walk halted by a cap, a segment whose length is wrong); the policy needs entry-level editing the writer does not have yet (part 4); a removal would cut bytes that must be kept (part 6); a Multi-Picture index would be left wrong (part 5); the self-check failed (part 7). A caller that ignores the result cannot leak by accident. What the library *chooses not to remove* by policy design (a block that `KeptUnread` says it did not open) is not a refusal: the preview already says so.

**3. The unit of removal is the segment (JPEG).** A JPEG region is removed by deleting its whole segment (marker, length and payload), an embedded image or a trailer by deleting its byte range. The category of each region is the audit's own (DEC-012 section 4); the writer reads the same regions the audit reports, so there is one definition of "what is in the file". Segments that carry no category stay: `JFIF\0`, `Adobe\0`, quantisation and Huffman tables, frame headers, restart intervals, and the scan from `SOS` through `EOI`. Fill bytes and any bytes between segments are never removed.

**4. The Exif segment is all or nothing in this stage.** Every Exif APP1 segment holds, besides uncategorised structural tags, entries of nine categories: `Gps`, `DeviceId`, `Authorship`, `FreeText`, `Timestamps`, `CameraModel`, `Thumbnail`, `MakerNote`, `Software` (call the set EXIF9). Removing a segment whole is the only edit this stage can make there, so:

- If the policy contains **all of EXIF9** (`All`, `Everything`, and any custom set containing them), **every** Exif segment is removed, including the tags that have no category (Orientation, exposure, colour space, pixel dimensions). This is what `exiftool -all=` does for the EXIF group. **Consequence, accepted and documented:** the output no longer carries an Orientation tag, so a viewer that relied on it will show the stored pixel order. A strip that keeps Orientation edits inside the segment (SPEC-021) or writes a new one (later); this stage does not.
- If the policy contains **none of EXIF9**, Exif segments are untouched.
- If it contains **some but not all** of EXIF9 (`Gps`, `GpsAndDevice`, `AllPii`, most custom sets) and the file has an Exif block that either has a finding in one of the policy's EXIF9 categories or could not be read, `strip` returns `NeedsEntryEdit` naming those categories. A file whose Exif blocks are readable and have no finding in the policy's EXIF9 categories is returned unchanged for those categories (there is nothing to remove, and the audit confirms it). `Comment` (COM) findings are `FreeText` too; a policy with `FreeText` and not all of EXIF9 still removes COM segments but also needs the entry edit if an Exif block holds `FreeText`.

**5. Multi-Picture is a unit.** An MPF index segment and the images it lists are removed together or kept together:

- If `EmbeddedImage` is in the policy, every located embedded image **and** the MPF index segment are removed. (An index without images, or images without an index, is a corrupt file.)
- If it is not, the images and the index stay, and the index is **patched** so it still points where it did. Offsets in the index are relative to the MPF header start; sizes are sizes. Let `removed(a, b)` be the number of removed bytes in the input range `[a, b)`. Each kept secondary image's offset field becomes `offset - removed(mpf_header_start, image_start)`; the primary's (entry 0) size field becomes `size - removed(0, primary_end)` where `primary_end` is one past the primary's `EOI`; sizes of secondaries are unchanged because an embedded image is never cut (part 6). Patches are same-length overwrites of the existing `u32` fields in the file's own byte order. Entries that were not located as regions (malformed, outside the input) are left as they are.
- If the file has an `MPF\0` segment that the audit did not index (it is an `OtherApp` region plus an issue, or a second MPF segment) **and** the plan removes bytes that lie between that segment and the end of the file, `strip` returns `MpfNotIndexed`: the offsets cannot be kept right, so nothing is cut. If nothing is removed after it, nothing needs fixing.

**6. No byte is both removed and kept.** The plan's removal ranges must not intersect the scan region, a kept segment, a kept embedded image or a kept trailer piece. Overlaps between *removed* ranges are merged. An embedded image can legitimately overlap a segment of the primary in a hostile file (DEC-012: an `FF D8` inside a `COM` payload); removing the COM would cut a kept image, so the answer is `Overlap`, with the offset.

**7. The writer checks its own output against the audit, always.** Before returning, `strip` audits the output and returns `VerifyFailed` (never the bytes) unless all hold: (a) the output's audit has no finding in a category the policy contains; (b) for every category the policy does not contain, the multiset of findings by (category, region or tag location kind) equals the input's (kept `Trailer` regions are compared by their total byte count, because removing the embedded images between two trailer pieces joins them into one region); (c) the output's scan region (`SOS` through `EOI`) equals the input's byte for byte; (d) the output is itself a walkable JPEG with no new issue kinds; (e) `strip(output, policy)` finds nothing to do (idempotence, checked as "the plan is empty"). Costing one more linear pass, this makes the audit the oracle in the library, not only in tests; an implementation bug turns into a typed error that tests and fuzz see, not into a leak.

**8. Pixel integrity (I1) is defined as follows:** the bytes of the scan region and of every kept segment are unchanged and in the same order; the only bytes that differ from the input are the removed ranges (absent) and the listed patches (MPF fields). A test recomputes the expected output independently from the listed removals and patches and compares it byte for byte.

**9. The result is data, not a file operation.** `strip` returns `Stripped { bytes, removals, patches }` (owned): each removal records its category, region kind, offset and length in the **input**; each patch its offset and length in the **output**. `sanitize` returns only the bytes. The library does no I/O and never overwrites; a binary (later) decides what to do with the bytes.

**10. Which inputs are accepted.** JPEG only in SPEC-020 (a TIFF, PNG, WebP or HEIC gets `Unsupported`, naming the container; SPEC-022 adds TIFF). A JPEG is refused as `Unstrippable` when its walk was halted by a cap, when any segment has a bad length, or when the segment cap or issue cap was reached. `MissingSos` and `MissingEoi` are not refusals (a truncated JPEG still has removable segments); bytes the walk skipped between segments are kept byte for byte and are not named by the audit (question `writer-stray-bytes`).

## Context

SPIKE-001 showed on real files what a strip must account for, and DEC-012 made the audit name it. What was open was the contract of the writer. Two properties matter more than any feature: it must never *silently* leave something the preview called removed, and it must never touch pixels. A fail-closed plan of removals and same-length patches has a small enough surface to prove both: no offset arithmetic except one named place (the MPF fields), no growth, no relocation. The audit-as-oracle check in the library (part 7) is what turns the stage's strongest test idea into a runtime guarantee.

The Exif rule (part 4) is the least pleasant honest consequence: a segment-level writer can remove "all of Exif" or none, so the narrow presets wait for SPEC-021 instead of being faked by removing too much (which would break "does exactly what the preview says").

## Alternatives considered

- **Best-effort strip with a report of what was not removed.** Rejected: it fails open for any caller that does not read the report; the product's promise is that the bytes are gone.
- **Remove the whole Exif segment for `Gps` too** (over-removal). Rejected: it contradicts the preview ("`Kept`" for Authorship and the rest) and DEC-009's presets; users who want everything use `All`.
- **Keep Orientation when stripping the whole Exif segment** by writing a minimal Exif block. Rejected for this spec: it is an insertion (growth), so it needs its own rule and tests; SPEC-021's in-place deletion keeps Orientation naturally. Recorded as question `strip-keeps-orientation`.
- **Rewrite the MPF index from scratch** after removals. Rejected: patching the existing `u32` fields keeps the segment byte-identical in length and shape, so it cannot grow or reorder anything.
- **Refuse any file that has an MPF index and a removal after it.** Rejected: iPhone and Nikon files are common, and the patch is a two-field arithmetic rule that is easy to test against ExifTool.
- **Skip the self-check for speed.** Rejected: one linear pass is cheap, and the check is what catches a plan bug as a typed error instead of a leak.
- **Make `strip` mutate in place** (`&mut [u8]` or a file). Rejected: no I/O in the library, and a failed strip must leave the input untouched by construction.

## Consequences

- **Positive:** a failed strip is visible; a returned file is audited; the pixel and kept-segment bytes are provably untouched; the plan type is shared by SPEC-021 and SPEC-022.
- **Negative:** in this stage `Gps`, `GpsAndDevice` and `AllPii` work only for files with no Exif finding in their categories (otherwise `NeedsEntryEdit`), `All` and `Everything` drop Orientation, and a hostile file whose embedded image overlaps a removed segment is refused instead of stripped.
- **Neutral:** `Stripped`, `StripError` and the edit plan are `#[non_exhaustive]`; the library gains a `write` module and one new JPEG-layer accessor (the MPF index with field positions).

## Validation

Revisit when SPEC-021 can edit inside the Exif segment (the all-or-nothing rule then narrows), when a real file shows a refusal that a safe edit could have avoided, when a user needs Orientation preserved under `All`, or when a container other than JPEG needs an operation beyond removal and same-length patch.

## References

- Related specs: SPEC-020 (implements for JPEG), SPEC-021, SPEC-022, SPEC-019 (the regions)
- Related decisions: DEC-006 (regions), DEC-008 (categories), DEC-009 (presets, dispositions), DEC-012 (what the audit names)
- Evidence: SPIKE-001 (Multi-Picture offsets, relocation hazard); questions `writer-in-place-delete-and-scrub`, `strip-keeps-orientation`, `writer-stray-bytes`

## Amendment (2026-11-10, from the SPEC-020 verify; SPEC-021 design)

SPEC-020 shipped with part 4 as written. Its build and verify showed three things the contract must now say, and SPEC-021 adds the one editing operation part 4 deferred. No edit kind is added: an entry deletion is a **same-length patch** (part 1 stands), so `output.len() <= input.len()` and "no insert, grow or move" still hold.

**A. Ratified as built (SPEC-020 deviations 4 and 5; closes four `dec-013-*` questions).**

1. **Refusal order is part of the contract:** `Unstrippable`, then `Uneditable` (below; it replaces `NeedsEntryEdit`), then `MpfNotIndexed` (an index's own unlocated entries first, then any other `MPF\0` segment), then `Overlap`, then `VerifyFailed`. The self-check order is Preview, MpfFields, Kept, Scan, Walk, Idempotent.
2. **`MpfNotIndexed` (part 5) has four more cases, all refusals:** (a) a removed unindexed `MPF\0` segment is exempt; (b) "a removal after it" means any removed byte past its end; (c) when the index is removed, a kept `MPF\0` segment behind it is refused (a reader would take it for the index); (d) an index entry that is no located image and points inside the input, with a removal between the index header and the byte it points at (inclusive), is refused at the index segment. In-segment edits never move an offset, so none of this changes with SPEC-021.
3. **A removable segment after the first scan stays `Overlap`** (the walk puts it inside the scan region; part 6). Rare, fail closed, no change.
4. **`VerifyFailed { MpfFields }` stays the answer to a primary-size field smaller than the bytes removed from the primary;** a dedicated variant is decided with `writer-stray-bytes`, not here.

**B. Part 4 for partial policies is replaced by entry editing (SPEC-021).** "Partial" means `S ∩ EXIF9` is non-empty and `EXIF9 ⊄ S`, **or** `S` holds `Xmp`, `Iptc` or `Icc` and the Exif blocks carry those tags (DEC-008 files tags 0x02BC, 0x83BB, 0x8649 and 0x8773 under them even inside Exif). `All` and `Everything` are unchanged: every Exif segment is removed whole, Orientation included (`strip-keeps-orientation` stays open; with entry editing it becomes a policy refinement, not new machinery). For a partial policy:

1. **What is deleted:** exactly the Exif IFD entries the audit reports as findings whose category is in `S` (the audit is the one definition), plus two derived removals: a **GPS IFD** when `Gps ∈ S` (its pointer entry is deleted from the parent IFD and the whole IFD table and its values are scrubbed) and an **IFD1 thumbnail** when `Thumbnail ∈ S` (IFD0's next-IFD word becomes 0, IFD1's table, values and the thumbnail bytes are scrubbed). A `MakerNote` entry is an ordinary entry whose value is scrubbed whole. Nothing else is touched: Orientation, exposure, colour space and every other uncategorised entry stay.
2. **Deleting entries from an IFD** rewrites that IFD's table region (count word, entries, next-IFD word) in place as one patch: the count drops by *k*, the surviving entries move up in order, the next-IFD word follows them, and the freed 12*k* bytes are zero. No out-of-line value offset changes, so nothing is relocated. Byte order is the block's own.
3. **Scrub:** every out-of-line value of a deleted entry, and every table or data range of a removed child IFD, is overwritten with zero bytes (a patch), so the bytes are gone from the file, not just unreferenced.
4. **Fail closed, `Uneditable { reason, offset }`** (replaces `NeedsEntryEdit`; no bytes): an Exif block that is not clean (any walk issue, a failed block, more than 16 Exif segments, a truncated inventory); a scrub range that touches a byte that must stay (a kept entry's value, a kept IFD table, the TIFF header, the Interop IFD, a kept thumbnail); a `Thumbnail` finding whose bytes the audit could not locate (strip-form thumbnails); an IFD1 whose next-IFD word is not 0 when the thumbnail is removed (splicing the chain would change the kinds the audit assigns to later IFDs); a child IFD pointer that is not found in its parent's table. A block with a walk issue is refused for **every** partial policy, not only when a finding is visible (this closes the SPEC-020 verify Medium: a GPS IFD with a lying entry count returned `Ok` with the coordinates left in).
5. **Self-check additions (part 7):** (g) the output's inventory of tag items equals the input's with exactly the deleted and removed-child items taken out, in order, each with the same type, count and value bytes (so a shift bug cannot corrupt a kept entry, and it does not depend on the audit's categories); (h) every scrub range reads all-zero in the output. Check 7(b)'s exemption for Exif-resident findings of kept categories applies only when the whole Exif segment was removed.
6. **Records:** `Stripped` gains per-entry records (block, IFD kind and index, tag, type, count, input offset) and scrub ranges; patches carry a kind (`MpfField`, `IfdTable`, `Scrub`).

**C. Honest limit, stated once:** a `MakerNote` or a thumbnail that stays under a policy that does not name it may still hold what the policy removes; the preview says `KeptUnread`, and the writer does not open it (DEC-009).

**D. Bare TIFF and DNG (SPEC-022; no new decision, an extension of B).** A classic TIFF (a DNG is one) is stripped **in place**: same length, nothing moves, image data byte-identical. BigTIFF stays `Unsupported`.

1. **One planner, two callers.** `plan_block` runs on the whole file as the blob (offset 0); a bare TIFF has no "whole" mode, every policy that names a category an Exif entry can have goes entry by entry (B.1 to B.3), and a policy with none leaves the file as is. The audit selects what goes (`Origin.block == None`).
2. **Never-touch set.** The ranges that kept entries name through StripOffsets/StripByteCounts, TileOffsets/TileByteCounts, FreeOffsets, JPEGInterchangeFormat(+Length) and the JPEG tables, in every IFD of the walk (chain pages and SubIFDs included), are protected: a scrub or table rewrite that touches one is `Uneditable { SharedBytes }`. Offset and byte-count entries are structural: no category names them, so no policy deletes them. An offsets entry whose array cannot be read is `Uneditable { PayloadUnreadable }` even when nothing is edited (found by the first `rewrite_tiff` run).
3. **IFD1 page versus thumbnail.** The audit calls an IFD1 with strips and no 0x0201 a `Thumbnail`. In a TIFF that may be page 2. The writer never cuts a page held in strips or tiles: a policy that removes `Thumbnail` over a file whose IFD1 is not a single JPEG pair (0x0201/0x0202, no strips) is `Uneditable { ThumbnailNotLocated }` (B.4). That includes a tiled IFD1 page, which the audit does not even call a `Thumbnail` (the refusal is fail-closed and wider than the audit). An IFD1 page stored as old-style JPEG (Compression 6, a 0x0201/0x0202 pair, no strips) is indistinguishable from a thumbnail and is zeroed as one, so the three presets that include `Thumbnail` refuse a multi-page TIFF, and a policy without `Thumbnail` strips it normally. A JPEG thumbnail IFD1 (0x0201/0x0202 pair, no strips, last in the chain) goes as in B.1.
4. **Self-check, TIFF form (part 7).** (a), (b), (g), (h) and (e) as for JPEG; (c) becomes: same length, same header (bytes 0..8 equal, checked directly), and every strip, tile and JPEG-data range computed over the OUTPUT's walk is byte-identical to the input; (d): the output walks with no new kind of issue. Check order for TIFF: Preview, Kept, Scan, Walk, Entries, Scrubbed, Idempotent.
5. **Limit, stated.** Real-world TIFFs with a walk issue are refused whole (B.4). Raw-data carriers the walk does not know (a vendor tag that holds an offset in a type the table does not list) are not in the never-touch set unless the walk reads them as above; the ExifTool oracle and the fuzz target are the evidence, not a proof. A policy that removes anything meets the hidden-pointer and blob-carrier guard on a TIFF even when none of its categories can occur in an Exif entry (`Custom(Jumbf)` over a 0xCD41 entry is `HiddenPointer`, like `Everything`); the JPEG path is unchanged. DNG identity tags 0xC614, 0xC615, 0xC68B and 0xC634 (DNGPrivateData) have no DEC-008 category, so every preset keeps them (question `dng-identity-tags-have-no-category`). In a bare TIFF an IFD1 with strips is a page, not a thumbnail, yet the audit calls it `Thumbnail`, so AllPii, All and Everything refuse multi-page TIFFs (question `tiff-ifd1-strips-is-a-page`).


## Amendment (2026-11-19, SPEC-023): D.3 narrowed to JPEG

The writer follows the audit: `thumbnail` is selected only when the audit has a `Thumbnail` finding in an IFD1 of that block. In a bare TIFF an IFD1 with strips or tiles is a page (DEC-008 amendment): it is kept whole, its entries go by their own categories, its strip and tile data stay protected, and the self-check expects it kept. The D.3 refusal (`ThumbnailNotLocated`, strips form) is reachable only from a JPEG Exif IFD1. An IFD1 holding both the JPEG pair and strips is still refused in every container. A JPEG thumbnail IFD1 (pair, no strips) is removed whole as before. The three presets that include `Thumbnail` now strip multi-page and tiled-page TIFFs.

## Amendment (2026-11-21, SPEC-033): EXIF9 becomes EXIF10

Part 4's set of categories an Exif segment can hold gains `Rights` (DEC-008 amendment of the same date): `Gps`, `DeviceId`, `Authorship`, `Rights`, `FreeText`, `Timestamps`, `CameraModel`, `Thumbnail`, `MakerNote`, `Software`. It is now called EXIF10, in code and here. Part 4 and amendment B are otherwise unchanged, read with EXIF10 for EXIF9.
- `All` and `Everything` contain all of EXIF10, so they still remove every Exif segment whole.
- `AllPii` is partial, as before. Copyright is now a kept entry: it is not deleted and its value bytes are not zeroed.
- A `Custom` set that held all of the old nine and not `Rights` was whole before and is partial now. It keeps the Copyright entry instead of dropping the segment.
- Kept and deleted entries that share out-of-line bytes are refused as `SharedBytes`, as for any kept/deleted pair. Artist and Copyright pointing at the same bytes under `AllPii` is such a pair; it used to be two deletions and is now a refusal. Fail-closed, and only reachable from a hand-built file.

## Amendment (2026-11-24, SPEC-040): a JFIF segment with a thumbnail is removed under `Thumbnail`

Rule 3's list of segments that carry no category and stay now reads "`JFIF\0` **without a thumbnail**". A JFIF APP0 segment with a `JfifThumbnail` region (DEC-012 amendment of the same date) carries the `Thumbnail` category. A policy that removes `Thumbnail` deletes that whole segment (`RemovalKind::Jfif`), as `exiftool -JFIF:all=` does. The unit of removal is still the segment, and nothing else in this DEC changes.

## Amendment (2027-01-01, SPEC-095): a segment past the end of the input is a refusal

Part 2 says a walk that cannot be trusted is not cut, and part 10 lists the JPEG cases. Part 10 accepted a truncated JPEG, because it "still has removable segments". That is true of the segments before the cut and false of the one it falls in. The walk leaves that segment out (DEC-006), so the audit does not name it, and `strip` returned it inside an `Ok`.

- **Part 10 gains a case.** A JPEG whose walk ended at a segment that runs past the end of the input is `Unstrippable { ChunkPastEnd }` under every policy, at that segment's offset. This is the rule PNG and WebP already have (DEC-021, DEC-022), and ExifTool refuses to write such a file too.
- **Still accepted:** `MissingSos` and `MissingEoi`, a file cut inside its scan data or between two segments, and one that ends in a marker with no length (at most 3 unread bytes).
- **Rejected: cutting the file at the segment.** It would return a shorter file than the policy asks for, and part 1 allows only the policy's own targets to change.
