//! The audit model (SPEC-012, DEC-008): a pure function from bytes to a
//! [`FileAudit`].
//!
//! [`audit`] sniffs the container ([`sniff`]), reads a TIFF, a JPEG, a PNG, a
//! WebP or a HEIC with the existing tolerant readers, and returns
//!
//! * an **inventory** ([`FileAudit::items`]): every IFD entry the reader found
//!   (counts and types only, no value bytes) and every located region (JPEG
//!   segments, PNG and WebP chunks, HEIC metadata regions and counted boxes);
//! * **findings** ([`FileAudit::findings`]): the DEC-008 categories, each
//!   pointing at the inventory item it is about;
//! * a **health** summary ([`FileAudit::health`]): was the file readable at
//!   all, and did the readers find problems.
//!
//! # Three things a caller must not conflate
//!
//! "No findings", "clean" and "safe" are different. An unsupported container
//! (GIF, BigTIFF, ...), an empty file and a recognised container
//! whose metadata could not be read all have **no findings**, and none of them
//! is [`Health::clean`]. A caller that wants to say "nothing personal was
//! found" must check [`FileAudit::kind`] and [`FileAudit::health`] as well.
//!
//! # Several Exif blocks
//!
//! Findings come from **every** parsed Exif block of a JPEG, a PNG (`eXIf`), a
//! WebP (`EXIF`) or a HEIC (an `Exif` item, or a plain TIFF in a box outside
//! the items), each tagged with its block index ([`Origin::block`]) and
//! whether it lies after the scan ([`Origin::after_scan`]; for a PNG or WebP,
//! after the image data; always false for a HEIC, whose items have no scan
//! order). Nothing is merged or deduplicated: a privacy report must show every
//! copy (DEC-020).
//!
//! # PNG and WebP are readable and strippable
//!
//! The audit reads both (DEC-020) and [`crate::write::strip`] cuts both
//! (DEC-021, DEC-022). Since SPEC-039 ExifTool's agreement is shown (DEC-023),
//! so [`preview`] follows DEC-009 rule 2 as for a JPEG and
//! [`Preview::strippable`] is true. That flag is
//! [`ContainerKind::strippable`], true for JPEG, TIFF, PNG and WebP. A strip
//! can still refuse a file whose preview shows removals, with a typed reason.
//!
//! # HEIC is readable and read-only
//!
//! The audit reads a HEIC with [`crate::heic::metadata::read_with`] and a
//! scratch buffer local to [`audit`] (DEC-020 amendment of 2026-12-17,
//! SPEC-063). An Exif item split over several extents is joined into that
//! buffer to be parsed; its tags and categories are inventoried but, as the
//! buffer does not outlive the call, **with no value** ([`Item::value`] is
//! `None`). A box the reader counts but does not decode (QuickTime location,
//! make, dates, `meta`, `uuid`, ...) is a [`RegionKind::Carrier`] item whose
//! category comes from its box type ([`heic_box_category`]); it, each unread
//! item and a walker halt count as a failed block, so a HEIC with anything
//! unread is never clean. [`crate::write::strip`] refuses a HEIC (M1 is
//! read-only for it) and [`preview`] keeps every finding.
//!
//! The JUMBF of a top-level C2PA `uuid` box is a region too (SPEC-069, DEC-026
//! amendment of 2026-12-18): [`RegionKind::C2pa`] when it is a C2PA manifest
//! store ([`is_c2pa_store`]), [`RegionKind::Jumbf`] otherwise, as in the other
//! containers. A C2PA box ExifTool does not read (another purpose, or nested)
//! is not located by this rule; one directly under `moov` or in a `udta`
//! stays a counted `carrier` (SPEC-067 counts any `uuid` there), and any other
//! is neither located nor counted.
//!
//! A non-empty PNG raw profile (ImageMagick `Raw profile type exif`, ...) can
//! hold Exif with GPS that this library does not decode, so it counts as a
//! failed block: the file is never clean and its report status is
//! `unreadable` (DEC-020 clause 5).
//!
//! # Bounds
//!
//! At most [`MAX_INVENTORY_ITEMS`] items and as many findings are kept. Work is
//! linear in the entries the readers already produced, and every entry is still
//! classified past the cap: a finding for an item that did not fit is kept
//! (with [`Finding::item`] `None`) until the findings cap, and
//! [`Health::inventory_truncated`] is set. The readers themselves keep every
//! IFD's entries, which is bounded by their own limits, not by this module.
//!
//! Provenance (DEC-003, class 1): net-new code over this crate's own readers
//! and the DEC-008 table. No ExifTool source is read.

mod c2pa;
mod category;
mod preview;
mod sniff;

pub use c2pa::{is_c2pa_store, C2PA_STORE_UUID};
pub use category::{
    categorize, heic_box_category, region_category, text_keyword_category, Category, Severity,
};
pub use preview::{preview, Counts, Disposition, Preview};
pub use sniff::{sniff, Sniffed};

use std::collections::BTreeMap;

use crate::heic::metadata::{self as heic_metadata, HeicRegion, HeicSource};
use crate::heic::{Heic, Outside};
use crate::jpeg::{self, Region};
use crate::png::{self, ChunkClass, PngRegion};
use crate::policy::{png_chunk_rule, ChunkRule, StripSpec};
use crate::tiff::{Container, Entry, Ifd, IfdKind};
use crate::webp::{self, WebpRegion};

/// The most items (and, separately, the most findings) an audit keeps.
/// Exceeding either sets [`Health::inventory_truncated`].
pub const MAX_INVENTORY_ITEMS: usize = 1 << 16;

/// The `LBox` and `TBox` that every APP11 segment of a split JUMBF box repeats.
const JUMBF_REPEATED_HEADER: usize = 8;

/// IFD1 `JPEGInterchangeFormat` (the thumbnail's offset).
const TAG_JPEG_OFFSET: u16 = 0x0201;
/// IFD1 `JPEGInterchangeFormatLength` (the thumbnail's length).
const TAG_JPEG_LENGTH: u16 = 0x0202;
/// `StripOffsets`: an uncompressed IFD1 thumbnail.
const TAG_STRIP_OFFSETS: u16 = 0x0111;
/// TIFF field types `SHORT` and `LONG`.
const TYPE_SHORT: u16 = 3;
const TYPE_LONG: u16 = 4;

/// What container the audit decided the input is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ContainerKind {
    /// Classic TIFF, read with [`Container::parse`].
    Tiff,
    /// JPEG, read with [`jpeg::read`].
    Jpeg,
    /// PNG, read with [`png::read`] (DEC-020).
    Png,
    /// WebP, read with [`webp::read`] (DEC-020).
    Webp,
    /// HEIC (any ISO base media file the walker reads), read with
    /// [`heic_metadata::read_with`] (DEC-020 amendment of 2026-12-17). Audited,
    /// not strippable.
    Heic,
    /// A container this library does not read (the sniffed kind is kept).
    Unsupported(Sniffed),
}

impl ContainerKind {
    /// Whether the writer can strip this container: true for JPEG, TIFF, PNG
    /// and WebP (DEC-020, amendment of 2026-11-24, resting on DEC-023). It is
    /// the single definition the preview, the report summary and the fuzz
    /// harness use; HEIC (read-only in M1), GIF, BigTIFF and an empty or
    /// unknown file are false.
    /// It is per container kind: a strip may still refuse one file, typed.
    pub fn strippable(self) -> bool {
        matches!(
            self,
            ContainerKind::Jpeg | ContainerKind::Tiff | ContainerKind::Png | ContainerKind::Webp
        )
    }
}

/// The kind of a located JPEG region (an item's [`ItemKind::Region`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RegionKind {
    /// An XMP packet.
    Xmp,
    /// One extended-XMP chunk.
    ExtendedXmp,
    /// An IPTC-NAA resource.
    Iptc,
    /// One ICC profile chunk.
    Icc,
    /// A JUMBF box (a JPEG APP11 segment, a PNG `caBX`, a WebP `C2PA` chunk or
    /// the JUMBF of a top-level C2PA `uuid` box in a HEIC, SPEC-069) that is not a C2PA manifest store by the DEC-006 amendment of
    /// 2026-12-08 ([`is_c2pa_store`]).
    Jumbf,
    /// A JUMBF box that is a C2PA manifest store by the rule of the DEC-006
    /// amendment of 2026-12-08 (SPEC-059): a `jumb` superbox whose first child
    /// is a `jumd` box of the C2PA type UUID ([`is_c2pa_store`]). Reported as
    /// `c2pa`. Its category is [`Category::Jumbf`] and every preset treats it
    /// as it treats [`RegionKind::Jumbf`]; no manifest is parsed. A JPEG store
    /// split over several APP11 segments is `C2pa` in every segment of the
    /// store's run (rule 2). A HEIC's C2PA box is located by DEC-026's
    /// amendment of 2026-12-18 and named by the same function.
    C2pa,
    /// A Multi-Picture Format image other than the primary (DEC-012).
    EmbeddedImage,
    /// The uncompressed thumbnail of a JFIF APP0 segment (DEC-012 amendment of
    /// 2026-11-24).
    JfifThumbnail,
    /// A `COM` segment.
    Comment,
    /// An unrecognised APPn segment.
    OtherApp,
    /// Bytes after the `EOI` that no embedded image accounts for, or (PNG) the
    /// bytes after `IEND`.
    Trailer,
    /// A PNG `tEXt`, `zTXt` or `iTXt` chunk that is not XMP and not a raw
    /// profile. Its category depends on its keyword ([`text_keyword_category`]).
    Text,
    /// A PNG ImageMagick `Raw profile type ...` text chunk (may hold Exif,
    /// XMP, ICC or IPTC; not decoded).
    RawProfile,
    /// A PNG `tIME` chunk (a modification time).
    Time,
    /// A PNG chunk whose data ExifTool reads as Exif or XMP/XML tags and this
    /// library does not decode (`zxIf`, `tXMP`, `meTa`, ...; SPEC-037, DEC-020
    /// clarification). Present, not parsed, may hold GPS. For a WebP: a RIFF
    /// chunk ExifTool decodes into tags (`LIST`, `IDIT`, a text `JUNK`, `ID3 `,
    /// `gps0`, ...; SPEC-038).
    Carrier,
    /// A PNG chunk ExifTool prints as an opaque binary tag that is neither
    /// Exif nor XMP nor image structure (`dSIG`, `cpIp`, `gIFx`, ...); for a
    /// WebP, a RIFF structure chunk (`fmt `, `smpl`, `cue `, ...).
    OtherChunk,
}

/// Where an inventory item came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Origin {
    /// The Exif block (index into [`jpeg::JpegMetadata::exif_blocks`]) for an
    /// entry of a JPEG's Exif; `None` for a bare TIFF and for regions.
    pub block: Option<usize>,
    /// The JPEG segment index (a PNG or WebP: the chunk index; a HEIC: the
    /// index into [`crate::heic::Heic::boxes`] of the item's `meta` box, or of
    /// the box itself for a block, region or counted box outside the items) the
    /// block or region came from; `None` for a bare TIFF.
    pub segment: Option<usize>,
    /// Whether that segment lies after the first scan (a PNG or WebP: after the
    /// image data; a HEIC: always false, its items have no scan order).
    pub after_scan: bool,
}

/// What an inventory item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    /// One IFD entry. Nothing of its value is kept.
    Tag {
        /// How the IFD was reached.
        ifd: IfdKind,
        /// The IFD's index in its container's [`Container::ifds`].
        ifd_index: usize,
        /// The tag number.
        tag: u16,
        /// The TIFF field type as declared (unvalidated).
        field_type: u16,
        /// The value count as declared (unvalidated).
        count: u32,
    },
    /// A located JPEG region.
    Region {
        /// Which region.
        kind: RegionKind,
        /// The JPEG segment index.
        segment: usize,
        /// The region's data length in bytes.
        len: usize,
    },
}

/// One inventory entry: where it came from, what it is (counts and types), and
/// a borrow of the entry's raw payload.
///
/// The payload ([`Item::value`]) is a slice of the audited input: never copied
/// into the audit and never decoded. The audit itself neither reads nor
/// interprets it; the report renderers print a bounded excerpt of it only when
/// asked (DEC-010). Equality compares it. `Debug` shows only its **length**, so
/// a `{:?}` of an audit never prints personal data into a log.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Item<'a> {
    origin: Origin,
    kind: ItemKind,
    value: Option<&'a [u8]>,
}

impl core::fmt::Debug for Item<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Item")
            .field("origin", &self.origin)
            .field("kind", &self.kind)
            .field("value_len", &self.value.map(<[u8]>::len))
            .finish()
    }
}

impl<'a> Item<'a> {
    fn new(origin: Origin, kind: ItemKind) -> Item<'a> {
        Item {
            origin,
            kind,
            value: None,
        }
    }

    fn with_value(mut self, value: Option<&'a [u8]>) -> Item<'a> {
        self.value = value;
        self
    }

    /// Where the item came from.
    pub fn origin(&self) -> Origin {
        self.origin
    }

    /// What the item is.
    pub fn kind(&self) -> ItemKind {
        self.kind
    }

    /// The raw payload of a tag item, exactly as [`Container::payload`]
    /// returns it (a borrowed slice of the audited input, never decoded).
    /// `None` for a region and for a tag whose payload is unreadable (an
    /// unknown field type, an overflowing size, or a range outside the data).
    pub fn value(&self) -> Option<&'a [u8]> {
        self.value
    }
}

/// Where a thumbnail's bytes are, and whether they look like a JPEG.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbnailRange {
    /// `(offset, length)` inside the TIFF blob of the Exif block (or the bare
    /// TIFF), present only when `0x0201` and `0x0202` are both there, `SHORT`
    /// or `LONG` with count 1, and the range lies inside the blob.
    pub range: Option<(u32, u32)>,
    /// Whether the bytes at `range` start with `FF D8`. `false` when `range`
    /// is `None`.
    pub starts_with_ffd8: bool,
}

/// What an embedded image (a Multi-Picture Format image other than the
/// primary) holds, looked at once (DEC-012 section 3). Informational: it never
/// changes a disposition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmbeddedSummary {
    /// Input offset of the image's first byte.
    pub offset: usize,
    /// The image's length in bytes.
    pub length: usize,
    /// Whether the bytes start with `FF D8` (always true for a located image).
    pub starts_with_ffd8: bool,
    /// The categories of the findings of the ordinary audit of the image's
    /// bytes, run with embedded-image location off (an inner MPF segment is an
    /// `OtherSegment`; nothing recurses).
    pub holds: StripSpec,
}

/// One PII finding: a category, and the inventory item it is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finding<'a> {
    /// The DEC-008 category.
    pub category: Category,
    /// Index into [`FileAudit::items`], or `None` when the item did not fit in
    /// the inventory (then [`Health::inventory_truncated`] is set).
    pub item: Option<usize>,
    /// What the finding is about, always present (equal to `items()[i]` when
    /// `item` is `Some(i)`).
    pub at: Item<'a>,
    /// For a [`Category::Thumbnail`] finding, where the thumbnail is.
    pub thumbnail: Option<ThumbnailRange>,
    /// For a [`Category::EmbeddedImage`] finding, what the image holds.
    pub embedded: Option<EmbeddedSummary>,
}

/// Was the file readable, and did the readers find problems?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Health {
    /// True iff the container was readable with no JPEG-layer issue, no
    /// TIFF-layer issue, no failed block and no truncation. **Not** "no
    /// personal data": see the module docs.
    pub clean: bool,
    /// Container-layer issues for every format (the walker's and the
    /// extraction's): the JPEG, PNG, WebP or HEIC layer. The name is kept for report
    /// schema stability (DEC-010, DEC-020).
    pub jpeg_issues: usize,
    /// TIFF-layer issues summed over every readable TIFF (every Exif block).
    pub exif_issues: usize,
    /// Exif blocks (or the bare TIFF) whose IFD0 or header was unreadable. A
    /// JPEG the walker rejected outright counts as one failed block, and so
    /// does each non-empty PNG raw profile (`Raw profile type ...`), which may
    /// hold Exif this library does not decode (DEC-020 clause 5). For a HEIC it
    /// is also each Exif or XMP item the reader refused, each counted box
    /// outside the items, and one for a walker halt.
    pub failed_blocks: usize,
    /// Whether the inventory or the findings hit [`MAX_INVENTORY_ITEMS`].
    pub inventory_truncated: bool,
}

/// The audit of one file. See the module docs.
#[derive(Debug, Clone)]
pub struct FileAudit<'a> {
    kind: ContainerKind,
    items: Vec<Item<'a>>,
    findings: Vec<Finding<'a>>,
    health: Health,
    max_severity: Option<Severity>,
    /// What the PNG audit framed after `IEND` (SPEC-046); `None` for every
    /// other audit and for a PNG with no bytes after `IEND`.
    png_trailer: Option<PngTrailer>,
}

/// One chunk framed after a PNG's `IEND`: its type, and what decides its
/// removal (SPEC-046).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TrailerChunk {
    pub(crate) ty: [u8; 4],
    /// The planner's own classification of the chunk, from the region the
    /// reader located in it, if any (`None`: the writer has no rule for it).
    pub(crate) rule: Option<ChunkRule>,
}

/// The makeup of the bytes after a PNG's `IEND`, from the framing the planner
/// uses ([`crate::png::trailer_chunks`]). The preview applies the shared
/// removal rules to it to say whether a strip leaves any trailer bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PngTrailer {
    /// The framed chunks hold every byte after `IEND`: no unframed tail, and
    /// the scan cap did not stop the framing.
    pub(crate) fully_framed: bool,
    pub(crate) chunks: Vec<TrailerChunk>,
}

impl<'a> FileAudit<'a> {
    /// What the PNG audit framed after `IEND` (SPEC-046), for the preview.
    pub(crate) fn png_trailer(&self) -> Option<&PngTrailer> {
        self.png_trailer.as_ref()
    }

    /// The container the input was taken for.
    pub fn kind(&self) -> ContainerKind {
        self.kind
    }

    /// The inventory: every IFD entry and region found, at most
    /// [`MAX_INVENTORY_ITEMS`], in container order (a bare TIFF: IFD order,
    /// then entry order; a JPEG: each Exif block in turn, then the regions in
    /// segment order).
    pub fn items(&self) -> &[Item<'a>] {
        &self.items
    }

    /// The findings, in item order, at most [`MAX_INVENTORY_ITEMS`].
    pub fn findings(&self) -> &[Finding<'a>] {
        &self.findings
    }

    /// The health summary.
    pub fn health(&self) -> &Health {
        &self.health
    }

    /// The highest severity over every finding found, including any dropped
    /// by the findings cap. `None` means no findings, which is not the same
    /// as clean (see the module docs).
    pub fn max_severity(&self) -> Option<Severity> {
        self.max_severity
    }

    /// The findings of one category, in item order.
    pub fn findings_in(&self, c: Category) -> impl Iterator<Item = &Finding<'a>> {
        self.findings.iter().filter(move |f| f.category == c)
    }
}

/// Audit `data`. Total: never fails and never panics, whatever the bytes.
pub fn audit(data: &[u8]) -> FileAudit<'_> {
    match sniff(data) {
        Sniffed::Tiff => audit_tiff(data),
        Sniffed::Jpeg => audit_jpeg(data, true),
        Sniffed::Png => audit_png(data),
        Sniffed::Webp => audit_webp(data),
        Sniffed::Heic => audit_heic(data),
        other => FileAudit {
            kind: ContainerKind::Unsupported(other),
            items: Vec::new(),
            findings: Vec::new(),
            // Nothing was read, so it can never be reported clean.
            health: Health {
                clean: false,
                jpeg_issues: 0,
                exif_issues: 0,
                failed_blocks: 0,
                inventory_truncated: false,
            },
            max_severity: None,
            png_trailer: None,
        },
    }
}

/// An audit whose container was recognised but could not be read at all.
fn unreadable(kind: ContainerKind) -> FileAudit<'static> {
    FileAudit {
        kind,
        items: Vec::new(),
        findings: Vec::new(),
        health: Health {
            clean: false,
            jpeg_issues: 0,
            exif_issues: 0,
            failed_blocks: 1,
            inventory_truncated: false,
        },
        max_severity: None,
        png_trailer: None,
    }
}

fn audit_tiff(data: &[u8]) -> FileAudit<'_> {
    let Ok(container) = Container::parse(data) else {
        return unreadable(ContainerKind::Tiff);
    };
    let mut b = Builder::default();
    let origin = Origin {
        block: None,
        segment: None,
        after_scan: false,
    };
    b.add_container(&container, data, origin);
    let exif_issues = container.issues().len();
    b.finish(ContainerKind::Tiff, 0, exif_issues, 0)
}

/// The audit of a JPEG with embedded-image location on (`embedded`: the
/// ordinary audit) or off (the inner audit that computes `holds`).
fn audit_jpeg(data: &[u8], embedded: bool) -> FileAudit<'_> {
    let Ok(meta) = jpeg::read_with(data, embedded) else {
        return unreadable(ContainerKind::Jpeg);
    };
    let segments = meta.jpeg().segments();
    let after_scan = |segment: usize| segments.get(segment).is_some_and(|s| s.after_scan());

    let mut b = Builder::default();
    let mut exif_issues = 0usize;
    let mut failed = 0usize;
    for (index, block) in meta.exif_blocks().iter().enumerate() {
        match block.container() {
            Ok(container) => {
                exif_issues = exif_issues.saturating_add(container.issues().len());
                let origin = Origin {
                    block: Some(index),
                    segment: Some(block.segment()),
                    after_scan: after_scan(block.segment()),
                };
                b.add_container(container, block.tiff(), origin);
            }
            Err(_) => failed = failed.saturating_add(1),
        }
    }
    // Which JUMBF regions belong to a C2PA store: a `Z` = 1 segment and its
    // run of continuations (DEC-006 amendment of 2026-12-08, rule 2).
    let c2pa_regions = c2pa_regions(meta.regions());
    for (index, region) in meta.regions().iter().enumerate() {
        let (kind, segment) = match *region {
            Region::Xmp { segment, .. } => (RegionKind::Xmp, segment),
            Region::ExtendedXmp { segment, .. } => (RegionKind::ExtendedXmp, segment),
            Region::Icc { segment, .. } => (RegionKind::Icc, segment),
            Region::Iptc { segment, .. } => (RegionKind::Iptc, segment),
            Region::Jumbf { segment, .. } => {
                let kind = if c2pa_regions.get(index).copied().unwrap_or(false) {
                    RegionKind::C2pa
                } else {
                    RegionKind::Jumbf
                };
                (kind, segment)
            }
            Region::EmbeddedImage { segment, .. } => (RegionKind::EmbeddedImage, segment),
            Region::JfifThumbnail { segment, .. } => (RegionKind::JfifThumbnail, segment),
            Region::Comment { segment, .. } => (RegionKind::Comment, segment),
            Region::OtherApp { segment, .. } => (RegionKind::OtherApp, segment),
            Region::Trailer { segment, .. } => (RegionKind::Trailer, segment),
        };
        // A trailer lies after the scan (its "segment" is one past the last).
        let trailing = kind == RegionKind::Trailer;
        let origin = Origin {
            block: None,
            segment: Some(segment),
            after_scan: trailing || after_scan(segment),
        };
        let item = Item::new(
            origin,
            ItemKind::Region {
                kind,
                segment,
                len: region.data().len(),
            },
        );
        let summary = match *region {
            Region::EmbeddedImage { offset, data, .. } => Some(embedded_summary(offset, data)),
            _ => None,
        };
        // A JFIF thumbnail has no range in a TIFF blob, but "a thumbnail marker
        // accompanies exactly the Thumbnail category" holds (DEC-012 amendment
        // of 2026-11-24). No other region kind is a Thumbnail.
        let thumb = (kind == RegionKind::JfifThumbnail).then_some(ThumbnailRange {
            range: None,
            starts_with_ffd8: false,
        });
        b.push_with(item, Some(region_category(kind)), thumb, summary);
    }
    b.finish(
        ContainerKind::Jpeg,
        meta.jpeg_issues().len(),
        exif_issues,
        failed,
    )
}

/// Which of `regions` are the segments of a C2PA manifest store (DEC-006
/// amendment of 2026-12-08, rule 2). The result has one entry per region.
///
/// A `Z` = 1 JUMBF segment starts a run: the later segments of the same `En`
/// with `Z` = 2, 3, ... in that order, with no gap, each repeating the first
/// segment's 8-byte `LBox` and `TBox`. The run ends at the first same-`En`
/// segment that breaks this (a gap, a duplicate, no header, or a new `Z` = 1);
/// segments of other `En` values do not end it. The box is the first segment
/// followed by each continuation without its repeated header, judged by rule 1;
/// when it is a store, every segment of the run is named `c2pa`. A `Z` > 1
/// segment that is in no run (including one before its `Z` = 1 segment) is not.
///
/// ExifTool 13.55 joins parts that this run does not, and reads the store in
/// all three cases; we name every segment `jumbf` (DEC-006 rule 4, three
/// recorded split differences): a `Z` = 2 segment before its `Z` = 1 segment
/// (fixture `jpeg-split-out-of-order`), `Z` = 1, 3, 2 (`jpeg-split-z-out-of-order`)
/// and `Z` = 1, 2, 2, 3 (`jpeg-split-duplicate-early`).
///
/// Only the first [`c2pa::PREFIX_LEN`] bytes of a box and its length are
/// needed, so no box is copied: at most that many bytes are held at a time.
/// Time is quadratic in the JUMBF segments (at most `MAX_JPEG_SEGMENTS`).
fn c2pa_regions(regions: &[Region<'_>]) -> Vec<bool> {
    let mut named = vec![false; regions.len()];
    for (start, region) in regions.iter().enumerate() {
        let Region::Jumbf {
            en,
            z: 1,
            data: first,
            ..
        } = *region
        else {
            continue;
        };
        let header = first.get(..JUMBF_REPEATED_HEADER);
        let mut total = first.len();
        let mut prefix: Vec<u8> = first.iter().copied().take(c2pa::PREFIX_LEN).collect();
        let mut run: Vec<usize> = vec![start];
        let mut next_z = 2u32;
        for (at, later) in regions.iter().enumerate().skip(start.saturating_add(1)) {
            let Region::Jumbf {
                en: later_en,
                z,
                data,
                ..
            } = *later
            else {
                continue;
            };
            if later_en != en {
                continue;
            }
            // The first same-`En` segment that is not the next one, or that
            // does not repeat the header, ends the run.
            let Some((repeated, body)) = data.split_at_checked(JUMBF_REPEATED_HEADER) else {
                break;
            };
            if z != next_z || header != Some(repeated) {
                break;
            }
            total = total.saturating_add(body.len());
            let room = c2pa::PREFIX_LEN.saturating_sub(prefix.len());
            prefix.extend(body.iter().copied().take(room));
            run.push(at);
            next_z = next_z.saturating_add(1);
        }
        if c2pa::is_store(&prefix, total) {
            for member in run {
                if let Some(slot) = named.get_mut(member) {
                    *slot = true;
                }
            }
        }
    }
    named
}

/// One located PNG or WebP region, before it becomes an item.
struct ChunkRegion<'a> {
    /// Input offset of the chunk (orders the inventory).
    offset: usize,
    kind: RegionKind,
    /// The chunk index (one past the last chunk for bytes after `IEND`).
    segment: usize,
    len: usize,
    /// `None`: inventoried, no finding (a length-0 region, DEC-020).
    category: Option<Category>,
    after_scan: bool,
    /// The raw payload the item carries (a HEIC counted box); `None` for every
    /// other region.
    value: Option<&'a [u8]>,
}

/// The index of the chunk starting at `offset`, by binary search (chunks are
/// in ascending offset order). `not_found` when it is not a walked chunk (a
/// chunk of the bytes after `IEND`).
fn chunk_index(offsets: &[usize], offset: usize, not_found: usize) -> usize {
    offsets.binary_search(&offset).unwrap_or(not_found)
}

/// Push the regions as items and findings, in input order.
fn push_regions<'a>(b: &mut Builder<'a>, mut regions: Vec<ChunkRegion<'a>>) {
    // Stable: equal offsets keep their discovery order.
    regions.sort_by_key(|r| r.offset);
    for r in regions {
        let origin = Origin {
            block: None,
            segment: Some(r.segment),
            after_scan: r.after_scan,
        };
        let item = Item::new(
            origin,
            ItemKind::Region {
                kind: r.kind,
                segment: r.segment,
                len: r.len,
            },
        )
        .with_value(r.value);
        b.push(item, r.category, None);
    }
}

/// A WebP region's category: none when it is empty (ExifTool shows nothing for
/// it, measured in SPEC-034). A PNG region is never dropped for being empty.
fn nonempty(len: usize, category: Category) -> Option<Category> {
    if len == 0 {
        None
    } else {
        Some(category)
    }
}

/// The audit of a PNG (DEC-020): every `eXIf` block, then the located regions
/// and `tIME` chunks in chunk order, then the bytes after `IEND`.
fn audit_png(data: &[u8]) -> FileAudit<'_> {
    let Ok(meta) = png::read(data) else {
        return unreadable(ContainerKind::Png);
    };
    let chunks = meta.png().chunks();
    let offsets: Vec<usize> = chunks.iter().map(png::Chunk::offset).collect();
    let mut b = Builder::default();
    let mut exif_issues = 0usize;
    let mut failed = 0usize;
    for (index, block) in meta.exif_blocks().iter().enumerate() {
        match block.container() {
            Ok(container) => {
                exif_issues = container.issues().len().saturating_add(exif_issues);
                let origin = Origin {
                    block: Some(index),
                    segment: Some(chunk_index(&offsets, block.offset(), chunks.len())),
                    after_scan: block.after_idat() || block.after_iend(),
                };
                b.add_container(container, block.tiff(), origin);
            }
            Err(_) => failed = failed.saturating_add(1),
        }
    }
    let mut regions = Vec::new();
    for region in meta.regions() {
        // A non-empty raw profile, or a chunk of another type that ExifTool
        // decodes into Exif or XMP tags, can hold GPS that the audit does not
        // see: it counts as a failed block, so the file is never clean and its
        // status is `unreadable` (DEC-020 clause 5, extended in SPEC-037).
        let opaque = matches!(region, PngRegion::RawProfile { .. })
            || matches!(
                region,
                PngRegion::Chunk {
                    class: ChunkClass::ExifCarrier | ChunkClass::XmlCarrier,
                    ..
                }
            );
        if opaque && !region.data().is_empty() {
            failed = failed.saturating_add(1);
        }
        let (kind, category) = match *region {
            PngRegion::Xmp { .. } => (RegionKind::Xmp, Category::Xmp),
            PngRegion::Icc { .. } => (RegionKind::Icc, Category::Icc),
            PngRegion::RawProfile { .. } => (
                RegionKind::RawProfile,
                region_category(RegionKind::RawProfile),
            ),
            PngRegion::Text { keyword, .. } => (RegionKind::Text, text_keyword_category(keyword)),
            PngRegion::Chunk { class, .. } => {
                let kind = match class {
                    ChunkClass::Time => RegionKind::Time,
                    ChunkClass::ExifCarrier | ChunkClass::XmlCarrier => RegionKind::Carrier,
                    ChunkClass::Jumbf if is_c2pa_store(region.data()) => RegionKind::C2pa,
                    ChunkClass::Jumbf => RegionKind::Jumbf,
                    _ => RegionKind::OtherChunk,
                };
                (kind, region_category(kind))
            }
        };
        let len = region.data().len();
        regions.push(ChunkRegion {
            offset: region.offset(),
            kind,
            segment: chunk_index(&offsets, region.offset(), chunks.len()),
            len,
            // A length-0 PNG region still has its finding: ExifTool prints a
            // tag for an empty `iCCP` with a name, an empty iTXt XMP and an
            // empty text value (measured 13.55, SPEC-032 fix round; DEC-020
            // clause 3). Only a WebP region is dropped when empty.
            //
            // `tIME` is located by the reader, in the walk and after `IEND`
            // (SPEC-037: ExifTool 13.55 prints `PNG:ModifyDate` for a `tIME`
            // after `IEND` too), and a `tIME` of ANY length is a time: it
            // prints for every length 0 to 12 (SPEC-032 fix round; DEC-020
            // clause 3).
            category: Some(category),
            after_scan: region.after_idat() || region.after_iend(),
            value: None,
        });
    }
    let trailer = meta.png().trailer();
    let mut png_trailer = None;
    if !trailer.is_empty() {
        png_trailer = Some(png_trailer_facts(data, trailer.len(), meta.regions()));
        regions.push(ChunkRegion {
            offset: data.len().saturating_sub(trailer.len()),
            kind: RegionKind::Trailer,
            segment: chunks.len(),
            len: trailer.len(),
            category: Some(region_category(RegionKind::Trailer)),
            after_scan: true,
            value: None,
        });
    }
    push_regions(&mut b, regions);
    let mut audited = b.finish(
        ContainerKind::Png,
        meta.png_issues().len(),
        exif_issues,
        failed,
    );
    audited.png_trailer = png_trailer;
    audited
}

/// The makeup of the `trailer_len` bytes after `IEND`, from the framing the
/// PNG planner uses ([`png::trailer_chunks`]) and the planner's classification
/// of each framed chunk, by the region the reader located at its offset
/// (SPEC-046).
fn png_trailer_facts(data: &[u8], trailer_len: usize, regions: &[PngRegion<'_>]) -> PngTrailer {
    let start = data.len().saturating_sub(trailer_len);
    let by_offset: BTreeMap<usize, &PngRegion<'_>> =
        regions.iter().map(|r| (r.offset(), r)).collect();
    let (framed, stopped_at, capped) = png::trailer_chunks(data, start);
    PngTrailer {
        fully_framed: stopped_at == data.len() && !capped,
        chunks: framed
            .into_iter()
            .map(|(at, _, ty)| TrailerChunk {
                ty,
                rule: png_chunk_rule(ty, by_offset.get(&at).copied()),
            })
            .collect(),
    }
}

/// The audit of a WebP (DEC-020): every `EXIF` block, then the located `XMP `,
/// `ICCP` and carrier-chunk regions (SPEC-038, DEC-022 clause 4).
fn audit_webp(data: &[u8]) -> FileAudit<'_> {
    let Ok(meta) = webp::read(data) else {
        return unreadable(ContainerKind::Webp);
    };
    let chunks = meta.webp().chunks();
    let offsets: Vec<usize> = chunks.iter().map(webp::Chunk::offset).collect();
    // "After the image data": after the first chunk that carries pixels.
    let first_image = chunks
        .iter()
        .position(|c| {
            matches!(
                c.kind(),
                webp::ChunkKind::Vp8 | webp::ChunkKind::Vp8l | webp::ChunkKind::Anmf
            )
        })
        .unwrap_or(chunks.len());
    let after_scan = |segment: usize| segment > first_image;
    let mut b = Builder::default();
    let mut exif_issues = 0usize;
    let mut failed = 0usize;
    for (index, block) in meta.exif_blocks().iter().enumerate() {
        match block.container() {
            Ok(container) => {
                exif_issues = container.issues().len().saturating_add(exif_issues);
                let segment = chunk_index(&offsets, block.offset(), chunks.len());
                let origin = Origin {
                    block: Some(index),
                    segment: Some(segment),
                    after_scan: after_scan(segment),
                };
                b.add_container(container, block.tiff(), origin);
            }
            Err(_) => failed = failed.saturating_add(1),
        }
    }
    let mut regions = Vec::new();
    for region in meta.regions() {
        let (kind, category) = match *region {
            WebpRegion::Xmp { .. } => (RegionKind::Xmp, Category::Xmp),
            WebpRegion::Icc { .. } => (RegionKind::Icc, Category::Icc),
            WebpRegion::Chunk { class, data, .. } => {
                // A non-empty chunk ExifTool reads as XMP or XML can hold GPS
                // the audit does not see: a failed block, as for a PNG
                // `tXMP` (DEC-020 clause 5, SPEC-038).
                // A non-empty `RIFF` chunk is a nested container ExifTool
                // walks into: everything inside is unread here, so the same.
                if matches!(class, webp::ChunkClass::XmlCarrier | webp::ChunkClass::Riff)
                    && !data.is_empty()
                {
                    failed = failed.saturating_add(1);
                }
                let kind = match class {
                    webp::ChunkClass::Jumbf if is_c2pa_store(data) => RegionKind::C2pa,
                    webp::ChunkClass::Jumbf => RegionKind::Jumbf,
                    webp::ChunkClass::Other => RegionKind::OtherChunk,
                    _ => RegionKind::Carrier,
                };
                (kind, region_category(kind))
            }
        };
        let len = region.data().len();
        let segment = chunk_index(&offsets, region.offset(), chunks.len());
        regions.push(ChunkRegion {
            offset: region.offset(),
            kind,
            segment,
            len,
            category: nonempty(len, category),
            after_scan: after_scan(segment),
            value: None,
        });
    }
    push_regions(&mut b, regions);
    b.finish(
        ContainerKind::Webp,
        meta.webp_issues().len(),
        exif_issues,
        failed,
    )
}

/// The index in [`Heic::boxes`] of the box at input `offset` (boxes are in
/// ascending offset order). A box the walker did not record on its own, such as
/// Canon's `CMT1` inside a `uuid` payload, is placed at the walked box that
/// holds it; one past the last box when there is none.
fn box_index(heic: &Heic<'_>, offset: usize) -> usize {
    let boxes = heic.boxes();
    if let Ok(index) = boxes.binary_search_by_key(&offset, crate::heic::IsoBox::offset) {
        return index;
    }
    // The last box that starts before `offset`, or the nearest of its
    // ancestors that holds it (boxes are in pre-order).
    let mut at = boxes
        .partition_point(|b| b.offset() <= offset)
        .checked_sub(1);
    while let Some(index) = at {
        let Some(b) = boxes.get(index) else { break };
        if b.range().contains(&offset) {
            return index;
        }
        at = b.parent();
    }
    boxes.len()
}

/// The payload of the box at input `offset`, read from its own header (8
/// bytes, or 16 with a `largesize`; a size of 0 runs to the end of the input),
/// clamped to the input. For a counted box the walker did not record on its own
/// (inside a `uuid` payload). `None` when the header does not fit.
fn payload_at(data: &[u8], offset: usize) -> Option<&[u8]> {
    let head = data.get(offset..)?;
    let size = u32::from_be_bytes(head.get(..4)?.try_into().ok()?);
    let (header, declared) = match size {
        0 => (8usize, head.len()),
        1 => {
            let large = u64::from_be_bytes(head.get(8..16)?.try_into().ok()?);
            (16usize, usize::try_from(large).unwrap_or(usize::MAX))
        }
        n => (8usize, usize::try_from(n).unwrap_or(usize::MAX)),
    };
    head.get(header..declared.min(head.len()))
}

/// The audit of a HEIC (DEC-020 amendment of 2026-12-17, SPEC-063): every Exif
/// block (an item or a plain TIFF outside the items), the located XMP and ICC
/// regions, then every box the reader counts but does not decode, as a carrier
/// categorised by its box type.
///
/// The reader joins a split Exif item into a scratch buffer that lives only
/// here, so a joined block is inventoried without values (it cannot be
/// borrowed past this call). A block that sits in the input is parsed again
/// from the input, so its items borrow it as every other format's do.
fn audit_heic(data: &[u8]) -> FileAudit<'_> {
    let mut scratch = Vec::new();
    let Ok(meta) = heic_metadata::read_with(data, &mut scratch) else {
        return unreadable(ContainerKind::Heic);
    };
    let heic = meta.heic();
    let mut b = Builder::default();
    let mut exif_issues = 0usize;
    // Every refused item, every counted box, and one for a halted walk: each is
    // metadata ExifTool may read and this audit did not (DEC-020 clause 5).
    let mut failed = meta.unread_items().saturating_add(meta.unread_boxes());
    if meta.heic_issues().iter().any(|i| {
        matches!(
            i.error(),
            crate::Error::TooManyBoxes { .. } | crate::Error::TooManyItems { .. }
        )
    }) {
        failed = failed.saturating_add(1);
    }
    for (index, block) in meta.exif_blocks().iter().enumerate() {
        let Ok(container) = block.container() else {
            failed = failed.saturating_add(1);
            continue;
        };
        exif_issues = container.issues().len().saturating_add(exif_issues);
        let segment = match block.source() {
            HeicSource::Item { meta, .. } => heic
                .metas()
                .get(meta)
                .map_or(heic.boxes().len(), crate::heic::Meta::box_index),
            HeicSource::Box { offset, .. } => box_index(heic, offset),
        };
        let origin = Origin {
            block: Some(index),
            segment: Some(segment),
            after_scan: false,
        };
        match block.tiff_at() {
            Some(at) => {
                let input = at
                    .checked_add(block.tiff().len())
                    .and_then(|end| data.get(at..end));
                match input.map(|tiff| (tiff, Container::parse(tiff))) {
                    Some((tiff, Ok(again))) => b.add_container(&again, tiff, origin),
                    _ => failed = failed.saturating_add(1),
                }
            }
            None => b.add_container_without_values(container, block.tiff(), origin),
        }
    }
    let mut regions = Vec::new();
    for region in meta.regions() {
        let (kind, category, segment, offset) = match *region {
            HeicRegion::Xmp { meta, .. } => {
                let at = heic.metas().get(meta).map(crate::heic::Meta::box_index);
                let segment = at.unwrap_or(heic.boxes().len());
                let offset = heic
                    .boxes()
                    .get(segment)
                    .map_or(0, crate::heic::IsoBox::offset);
                (RegionKind::Xmp, Category::Xmp, segment, offset)
            }
            HeicRegion::XmpBox { offset, .. } => (
                RegionKind::Xmp,
                Category::Xmp,
                box_index(heic, offset),
                offset,
            ),
            // SPEC-069: named by the same rule as the other containers.
            HeicRegion::Jumbf { offset, data } => (
                if is_c2pa_store(data) {
                    RegionKind::C2pa
                } else {
                    RegionKind::Jumbf
                },
                Category::Jumbf,
                box_index(heic, offset),
                offset,
            ),
            HeicRegion::Icc { offset, .. } => (
                RegionKind::Icc,
                Category::Icc,
                box_index(heic, offset),
                offset,
            ),
        };
        let len = region.data().len();
        regions.push(ChunkRegion {
            offset,
            kind,
            segment,
            len,
            category: nonempty(len, category),
            after_scan: false,
            value: None,
        });
    }
    for outside in heic.outside() {
        let Outside::Unread { box_type, offset } = *outside else {
            continue;
        };
        let segment = box_index(heic, offset);
        // The box payload: the walked box's own, or read from its header.
        let value = match heic.boxes().get(segment) {
            Some(bx) if bx.offset() == offset => {
                let start = bx.offset().checked_add(bx.header_len());
                start.and_then(|start| data.get(start..bx.range().end))
            }
            _ => payload_at(data, offset),
        };
        regions.push(ChunkRegion {
            offset,
            kind: RegionKind::Carrier,
            segment,
            len: value.map_or(0, <[u8]>::len),
            category: Some(heic_box_category(box_type)),
            after_scan: false,
            value,
        });
    }
    push_regions(&mut b, regions);
    b.finish(
        ContainerKind::Heic,
        meta.heic_issues().len(),
        exif_issues,
        failed,
    )
}

/// Accumulates items and findings under the caps.
#[derive(Default)]
struct Builder<'a> {
    items: Vec<Item<'a>>,
    findings: Vec<Finding<'a>>,
    truncated: bool,
    max_severity: Option<Severity>,
}

impl<'a> Builder<'a> {
    /// Add one item and, if it has one, its finding. Always classifies; only
    /// the *storing* is capped.
    fn push(&mut self, item: Item<'a>, category: Option<Category>, thumb: Option<ThumbnailRange>) {
        self.push_with(item, category, thumb, None);
    }

    /// [`Builder::push`] with, for an embedded image, what it holds.
    fn push_with(
        &mut self,
        item: Item<'a>,
        category: Option<Category>,
        thumb: Option<ThumbnailRange>,
        embedded: Option<EmbeddedSummary>,
    ) {
        let index = if self.items.len() < MAX_INVENTORY_ITEMS {
            let index = self.items.len();
            self.items.push(item);
            Some(index)
        } else {
            self.truncated = true;
            None
        };
        let Some(category) = category else {
            return;
        };
        let severity = category.severity();
        if self.max_severity.is_none_or(|m| m < severity) {
            self.max_severity = Some(severity);
        }
        if self.findings.len() < MAX_INVENTORY_ITEMS {
            self.findings.push(Finding {
                category,
                item: index,
                at: item,
                thumbnail: if category == Category::Thumbnail {
                    thumb
                } else {
                    None
                },
                embedded: if category == Category::EmbeddedImage {
                    embedded
                } else {
                    None
                },
            });
        } else {
            self.truncated = true;
        }
    }

    /// Every entry of every IFD of one parsed TIFF, in container order.
    /// `blob` is the byte string the container was parsed from (its offsets
    /// are relative to it).
    fn add_container(&mut self, container: &Container<'a>, blob: &[u8], origin: Origin) {
        self.add_entries(container, blob, origin, |c, entry| c.payload(entry).ok());
    }

    /// [`Builder::add_container`] for a container that borrows a buffer the
    /// audit does not keep (a joined HEIC Exif item): every tag and its
    /// category, no value.
    fn add_container_without_values(
        &mut self,
        container: &Container<'_>,
        blob: &[u8],
        origin: Origin,
    ) {
        self.add_entries(container, blob, origin, |_, _| None);
    }

    /// The shared walk: `value` decides what an item carries.
    fn add_entries<'c>(
        &mut self,
        container: &Container<'c>,
        blob: &[u8],
        origin: Origin,
        value: impl Fn(&Container<'c>, &Entry) -> Option<&'a [u8]>,
    ) {
        for (ifd_index, ifd) in container.ifds().iter().enumerate() {
            // Per-IFD context, computed once (never per entry: a hostile IFD
            // can hold 65,535 entries, and a per-entry scan would be quadratic).
            let has_jpeg_pointer = ifd.has(TAG_JPEG_OFFSET);
            let thumb = if ifd.kind() == IfdKind::Ifd1 {
                Some(thumbnail_range(container, ifd, blob))
            } else {
                None
            };
            for entry in ifd.entries() {
                let tag = entry.tag();
                let category = match ifd.kind() {
                    // A strips IFD1 is a thumbnail only inside a JPEG's Exif
                    // block; in a bare TIFF it is a page (SPEC-023, DEC-008).
                    IfdKind::Ifd1
                        if tag == TAG_STRIP_OFFSETS
                            && !has_jpeg_pointer
                            && origin.block.is_some() =>
                    {
                        Some(Category::Thumbnail)
                    }
                    kind => categorize(kind, tag),
                };
                let item = Item::new(
                    origin,
                    ItemKind::Tag {
                        ifd: ifd.kind(),
                        ifd_index,
                        tag,
                        field_type: entry.field_type(),
                        count: entry.count(),
                    },
                )
                .with_value(value(container, entry));
                // Only the 0x0201 entry carries a range; a strips thumbnail
                // has none.
                let range = match (category, thumb) {
                    (Some(Category::Thumbnail), Some(t)) if tag == TAG_JPEG_OFFSET => Some(t),
                    (Some(Category::Thumbnail), _) => Some(ThumbnailRange {
                        range: None,
                        starts_with_ffd8: false,
                    }),
                    _ => None,
                };
                self.push(item, category, range);
            }
        }
    }

    fn finish(
        self,
        kind: ContainerKind,
        jpeg_issues: usize,
        exif_issues: usize,
        failed_blocks: usize,
    ) -> FileAudit<'a> {
        let clean = jpeg_issues == 0 && exif_issues == 0 && failed_blocks == 0 && !self.truncated;
        FileAudit {
            kind,
            items: self.items,
            findings: self.findings,
            health: Health {
                clean,
                jpeg_issues,
                exif_issues,
                failed_blocks,
                inventory_truncated: self.truncated,
            },
            max_severity: self.max_severity,
            png_trailer: None,
        }
    }
}

/// What the embedded image at input offset `offset` holds: the categories of
/// the ordinary JPEG audit of its bytes with embedded-image location off
/// (DEC-012 section 3). Run once per image; the images are bounded by
/// [`jpeg::MAX_MPF_IMAGES`].
fn embedded_summary(offset: usize, bytes: &[u8]) -> EmbeddedSummary {
    let inner = audit_jpeg(bytes, false);
    let holds = inner
        .findings()
        .iter()
        .fold(StripSpec::none(), |s, f| s.include(f.category));
    EmbeddedSummary {
        offset,
        length: bytes.len(),
        starts_with_ffd8: bytes.starts_with(&[0xFF, 0xD8]),
        holds,
    }
}

/// The thumbnail range of an IFD1: from its first `0x0201` and `0x0202`, both
/// `SHORT`/`LONG` with count 1, with the range inside `blob`.
fn thumbnail_range(container: &Container<'_>, ifd: &Ifd, blob: &[u8]) -> ThumbnailRange {
    let none = ThumbnailRange {
        range: None,
        starts_with_ffd8: false,
    };
    let scalar = |tag: u16| -> Option<u32> {
        let entry = ifd.entry(tag)?;
        if entry.count() != 1 || !matches!(entry.field_type(), TYPE_SHORT | TYPE_LONG) {
            return None;
        }
        container.scalar(ifd, tag).ok().flatten()
    };
    let (Some(offset), Some(length)) = (scalar(TAG_JPEG_OFFSET), scalar(TAG_JPEG_LENGTH)) else {
        return none;
    };
    let Some(start) = usize::try_from(offset).ok() else {
        return none;
    };
    let Some(end) = usize::try_from(length)
        .ok()
        .and_then(|l| start.checked_add(l))
    else {
        return none;
    };
    let Some(bytes) = blob.get(start..end) else {
        return none;
    };
    ThumbnailRange {
        range: Some((offset, length)),
        starts_with_ffd8: bytes.starts_with(&[0xFF, 0xD8]),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    /// `super::audit` over a leaked copy, so a test can audit a temporary
    /// (`audit(&build(..))`). A test-only leak of a few hundred kilobytes.
    fn audit(bytes: &[u8]) -> FileAudit<'static> {
        let leaked: &'static [u8] = Box::leak(bytes.to_vec().into_boxed_slice());
        super::audit(leaked)
    }

    // ── a minimal little-endian TIFF builder, independent of src/tiff's ──────

    enum V {
        /// Up to 4 bytes, stored inline (zero padded).
        In(Vec<u8>),
        /// Appended after the IFD; the field holds its offset.
        Out(Vec<u8>),
        /// The offset of IFD `n` of the file.
        Ifd(usize),
        /// A literal field.
        Raw(u32),
    }

    struct E {
        tag: u16,
        typ: u16,
        count: u32,
        v: V,
    }

    fn ascii(tag: u16, s: &[u8]) -> E {
        let mut b = s.to_vec();
        b.push(0);
        let count = b.len() as u32;
        let v = if b.len() <= 4 { V::In(b) } else { V::Out(b) };
        E {
            tag,
            typ: 2,
            count,
            v,
        }
    }

    fn long(tag: u16, n: u32) -> E {
        E {
            tag,
            typ: 4,
            count: 1,
            v: V::In(n.to_le_bytes().to_vec()),
        }
    }

    fn short(tag: u16, n: u16) -> E {
        E {
            tag,
            typ: 3,
            count: 1,
            v: V::In(n.to_le_bytes().to_vec()),
        }
    }

    fn undefined(tag: u16, bytes: &[u8]) -> E {
        let count = bytes.len() as u32;
        let v = if bytes.len() <= 4 {
            V::In(bytes.to_vec())
        } else {
            V::Out(bytes.to_vec())
        };
        E {
            tag,
            typ: 7,
            count,
            v,
        }
    }

    fn ptr(tag: u16, ifd: usize) -> E {
        E {
            tag,
            typ: 4,
            count: 1,
            v: V::Ifd(ifd),
        }
    }

    fn raw(tag: u16, typ: u16, count: u32, field: u32) -> E {
        E {
            tag,
            typ,
            count,
            v: V::Raw(field),
        }
    }

    /// `(entries, index of the next IFD in the chain)`.
    type Spec = (Vec<E>, Option<usize>);

    /// Header, then every IFD with its out-of-line payloads right behind it.
    /// `tail` is appended last (thumbnail bytes live there).
    fn build(ifds: &[Spec], tail: &[u8]) -> Vec<u8> {
        let mut starts = Vec::new();
        let mut at = 8usize;
        for (entries, _) in ifds {
            starts.push(at);
            at += 2 + 12 * entries.len() + 4;
            for e in entries {
                if let V::Out(b) = &e.v {
                    at += b.len() + (b.len() & 1);
                }
            }
        }
        let mut out = b"II\x2A\x00".to_vec();
        out.extend_from_slice(&(starts.first().copied().unwrap_or(0) as u32).to_le_bytes());
        for (entries, next) in ifds {
            let mut ext: Vec<u8> = Vec::new();
            let base = out.len() + 2 + 12 * entries.len() + 4;
            out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
            for e in entries {
                out.extend_from_slice(&e.tag.to_le_bytes());
                out.extend_from_slice(&e.typ.to_le_bytes());
                out.extend_from_slice(&e.count.to_le_bytes());
                match &e.v {
                    V::In(b) => {
                        let mut f = b.clone();
                        f.resize(4, 0);
                        out.extend_from_slice(&f);
                    }
                    V::Out(b) => {
                        out.extend_from_slice(&((base + ext.len()) as u32).to_le_bytes());
                        ext.extend_from_slice(b);
                        if b.len() & 1 == 1 {
                            ext.push(0);
                        }
                    }
                    V::Ifd(i) => out.extend_from_slice(&(starts[*i] as u32).to_le_bytes()),
                    V::Raw(f) => out.extend_from_slice(&f.to_le_bytes()),
                }
            }
            let next = next.map_or(0, |i| starts[i] as u32);
            out.extend_from_slice(&next.to_le_bytes());
            out.extend_from_slice(&ext);
        }
        out.extend_from_slice(tail);
        out
    }

    fn seg(marker: u8, payload: &[u8]) -> Vec<u8> {
        let mut v = vec![0xFF, marker];
        v.extend_from_slice(&((payload.len() + 2) as u16).to_be_bytes());
        v.extend_from_slice(payload);
        v
    }

    fn exif_seg(tiff: &[u8]) -> Vec<u8> {
        seg(0xE1, &[&b"Exif\0\0"[..], tiff].concat())
    }

    fn sos() -> Vec<u8> {
        seg(0xDA, &[1, 1, 0, 0, 0x3F, 0])
    }

    /// A clean JPEG: SOI, the given segments, SOS, two scan bytes, EOI.
    fn jpeg(parts: &[Vec<u8>]) -> Vec<u8> {
        let mut v = vec![0xFF, 0xD8];
        for p in parts {
            v.extend_from_slice(p);
        }
        v.extend_from_slice(&sos());
        v.extend_from_slice(&[0x12, 0x34, 0xFF, 0xD9]);
        v
    }

    fn tags(a: &FileAudit<'_>) -> Vec<(IfdKind, usize, u16, u16, u32)> {
        a.items()
            .iter()
            .filter_map(|i| match i.kind() {
                ItemKind::Tag {
                    ifd,
                    ifd_index,
                    tag,
                    field_type,
                    count,
                } => Some((ifd, ifd_index, tag, field_type, count)),
                ItemKind::Region { .. } => None,
            })
            .collect()
    }

    fn cats(a: &FileAudit<'_>) -> Vec<Category> {
        a.findings().iter().map(|f| f.category).collect()
    }

    fn tag_of(f: &Finding<'_>) -> (IfdKind, u16) {
        match f.at.kind() {
            ItemKind::Tag { ifd, tag, .. } => (ifd, tag),
            ItemKind::Region { .. } => panic!("a region"),
        }
    }

    // ── unsupported, empty, unreadable ───────────────────────────────────────

    #[test]
    fn audit_of_empty_and_unsupported_input_is_reported_not_clean() {
        let cases: Vec<(Sniffed, Vec<u8>)> = vec![
            (Sniffed::Empty, vec![]),
            (Sniffed::BigTiff, b"II\x2B\x00\x08\x00\x08\x00".to_vec()),
            (Sniffed::BigTiff, b"MM\x00\x2B\x00\x08\x00\x00".to_vec()),
            (Sniffed::Gif, b"GIF89a\x01\x00\x01\x00".to_vec()),
            (Sniffed::Unknown, b"this is not an image".to_vec()),
            (Sniffed::Unknown, vec![0xFF]),
        ];
        for (want, bytes) in cases {
            let a = audit(&bytes);
            assert_eq!(a.kind(), ContainerKind::Unsupported(want), "{bytes:?}");
            assert!(a.items().is_empty());
            assert!(a.findings().is_empty());
            assert_eq!(a.max_severity(), None);
            assert!(!a.health().clean, "unsupported is never clean: {want:?}");
            assert!(!a.health().inventory_truncated);
        }
    }

    #[test]
    fn audit_of_tiff_with_unreadable_ifd0_is_a_failed_block_not_an_empty_audit() {
        // IFD0 offset points past the end.
        let bytes = b"II\x2A\x00\x40\x00\x00\x00".to_vec();
        let a = audit(&bytes);
        assert_eq!(a.kind(), ContainerKind::Tiff);
        assert!(a.items().is_empty() && a.findings().is_empty());
        assert_eq!(a.health().failed_blocks, 1);
        assert!(!a.health().clean);
        // Header cut short: the same, and never Unsupported.
        for bytes in [&b"II\x2A\x00"[..], b"II\x2A\x00\x08\x00"] {
            let a = audit(bytes);
            assert_eq!(a.kind(), ContainerKind::Tiff);
            assert_eq!(a.health().failed_blocks, 1);
            assert!(!a.health().clean);
        }
        // A readable TIFF with IFD0 offset 0 is a clean, empty audit: nothing
        // is wrong with the file, it just holds no IFD.
        let ok = audit(b"II\x2A\x00\x00\x00\x00\x00");
        assert_eq!(ok.kind(), ContainerKind::Tiff);
        assert!(ok.health().clean && ok.items().is_empty());
        assert_eq!(ok.health().failed_blocks, 0);
    }

    // ── tags and categories ─────────────────────────────────────────────────

    #[test]
    fn audit_lists_pointer_tags_in_the_inventory_but_never_as_findings() {
        let bytes = build(
            &[
                (
                    vec![
                        ascii(0x010F, b"Cam"),
                        ptr(0x8769, 1),
                        ptr(0x8825, 2),
                        raw(0x014A, 4, 0, 0),
                    ],
                    None,
                ),
                (vec![ptr(0xA005, 3), short(0x8827, 100)], None),
                (vec![ascii(1, b"N")], None),
                (vec![ascii(1, b"R98")], None),
            ],
            &[],
        );
        let a = audit(&bytes);
        let t = tags(&a);
        for pointer in [0x8769u16, 0x8825, 0xA005, 0x014A] {
            assert!(t.iter().any(|r| r.2 == pointer), "{pointer:#x} is listed");
        }
        // Findings: Make (CameraModel) and the one GPS tag. The Interop tag and
        // the ISO are inventory only.
        assert_eq!(cats(&a), vec![Category::CameraModel, Category::Gps]);
        assert!(a.health().clean, "{:?}", a.health());
        assert_eq!(a.max_severity(), Some(Severity::High));
    }

    #[test]
    fn a_gps_ifd_yields_one_gps_finding_per_tag_and_ifd0_ids_none() {
        // Tags 1, 2, 3 and 0x9999 in the GPS IFD; the same numeric ids in IFD0.
        let bytes = build(
            &[
                (
                    vec![
                        short(1, 0),
                        short(2, 0),
                        short(3, 0),
                        short(0x9999, 0),
                        ptr(0x8825, 1),
                    ],
                    None,
                ),
                (
                    vec![
                        ascii(1, b"N"),
                        ascii(2, b"x"),
                        ascii(3, b"E"),
                        ascii(0x9999, b"x"),
                    ],
                    None,
                ),
            ],
            &[],
        );
        let a = audit(&bytes);
        assert_eq!(a.findings_in(Category::Gps).count(), 4);
        assert_eq!(a.findings().len(), 4);
        for f in a.findings() {
            assert_eq!(tag_of(f).0, IfdKind::Gps);
        }
    }

    #[test]
    fn a_makernote_is_one_finding_and_makes_no_serial_claim() {
        // A MakerNote that looks like it holds a serial number: still exactly
        // one MakerNote finding and no DeviceId.
        let note = b"Canon\0SerialNumber=1234567890\0";
        let bytes = build(
            &[
                (vec![ptr(0x8769, 1)], None),
                (vec![undefined(0x927C, note), short(0x8827, 100)], None),
            ],
            &[],
        );
        let a = audit(&bytes);
        assert_eq!(cats(&a), vec![Category::MakerNote]);
        assert_eq!(a.findings_in(Category::DeviceId).count(), 0);
        assert_eq!(a.max_severity(), Some(Severity::Medium));
    }

    fn thumb_file(offset: u32, length: u32, thumb: &[u8]) -> Vec<u8> {
        // IFD0 chains to IFD1 holding the JPEG pointer and length; `thumb` is
        // the file tail (the declared range is whatever the test says).
        build(
            &[
                (vec![ascii(0x010F, b"Cam")], Some(1)),
                (vec![long(0x0201, offset), long(0x0202, length)], None),
            ],
            thumb,
        )
    }

    fn thumb_of(a: &FileAudit<'_>) -> ThumbnailRange {
        assert_eq!(a.findings_in(Category::Thumbnail).count(), 1);
        a.findings_in(Category::Thumbnail)
            .next()
            .unwrap()
            .thumbnail
            .expect("a thumbnail finding carries a ThumbnailRange")
    }

    #[test]
    fn an_ifd1_thumbnail_is_a_finding_with_a_checked_range() {
        let jpeg_thumb = [0xFF, 0xD8, 0xFF, 0xD9];
        // The tail starts after both IFDs (the offset does not depend on the
        // pointer values, so a probe build finds it).
        let probe = thumb_file(0, 0, &jpeg_thumb);
        let tail_at = (probe.len() - jpeg_thumb.len()) as u32;

        // In the blob, starts with FF D8.
        let a = audit(&thumb_file(tail_at, 4, &jpeg_thumb));
        assert_eq!(
            thumb_of(&a),
            ThumbnailRange {
                range: Some((tail_at, 4)),
                starts_with_ffd8: true
            }
        );
        // The finding is on the 0x0201 entry, not on 0x0202, and indexes it.
        let f = a.findings_in(Category::Thumbnail).next().unwrap();
        assert_eq!(tag_of(f), (IfdKind::Ifd1, 0x0201));
        assert_eq!(f.item.map(|i| a.items()[i]), Some(f.at));

        // In the blob, not a JPEG: flagged.
        let a = audit(&thumb_file(tail_at, 4, b"\x00\x01\x02\x03"));
        assert_eq!(
            thumb_of(&a),
            ThumbnailRange {
                range: Some((tail_at, 4)),
                starts_with_ffd8: false
            }
        );

        // One byte past the end of the blob: no range.
        let past = audit(&thumb_file(tail_at, 5, &jpeg_thumb));
        assert_eq!(
            thumb_of(&past),
            ThumbnailRange {
                range: None,
                starts_with_ffd8: false
            }
        );
        // Offset past the blob; offset + length overflowing; u32::MAX.
        for (o, l) in [
            (0x00FF_FFFFu32, 4u32),
            (tail_at, 0xFFFF_FFFF),
            (u32::MAX, 2),
        ] {
            let a = audit(&thumb_file(o, l, &jpeg_thumb));
            assert_eq!(thumb_of(&a).range, None, "({o:#x}, {l:#x})");
        }
        // A zero length at the very end of the blob is inside, and cannot
        // start with FF D8.
        let end = probe.len() as u32;
        let a = audit(&thumb_file(end, 0, &jpeg_thumb));
        assert_eq!(thumb_of(&a).range, Some((end, 0)));
        assert!(!thumb_of(&a).starts_with_ffd8);
        // One byte of a JPEG is not a JPEG start.
        let a = audit(&thumb_file(tail_at, 1, &jpeg_thumb));
        assert!(!thumb_of(&a).starts_with_ffd8);
    }

    #[test]
    fn an_ifd1_thumbnail_with_unusable_pointer_types_has_no_range() {
        let no_range = ThumbnailRange {
            range: None,
            starts_with_ffd8: false,
        };
        // 0x0201 declared RATIONAL.
        let a = audit(&build(
            &[
                (vec![ascii(0x010F, b"Cam")], Some(1)),
                (vec![raw(0x0201, 5, 1, 0), long(0x0202, 4)], None),
            ],
            &[0xFF, 0xD8, 0xFF, 0xD9],
        ));
        assert_eq!(thumb_of(&a), no_range);
        // 0x0201 without 0x0202.
        let a = audit(&build(
            &[
                (vec![ascii(0x010F, b"Cam")], Some(1)),
                (vec![long(0x0201, 0)], None),
            ],
            &[],
        ));
        assert_eq!(thumb_of(&a), no_range);
        // 0x0201 in IFD0 is not a thumbnail finding at all.
        let a = audit(&build(
            &[(vec![long(0x0201, 8), long(0x0202, 4)], None)],
            &[],
        ));
        assert_eq!(a.findings().len(), 0);
    }

    #[test]
    fn an_ifd1_with_strips_is_a_thumbnail_in_a_jpeg_and_a_page_in_a_bare_tiff() {
        let strips = build(
            &[
                (vec![ascii(0x010F, b"Cam")], Some(1)),
                (vec![long(0x0111, 8), long(0x0117, 4)], None),
            ],
            &[],
        );
        // SPEC-023: only inside a JPEG's Exif block; a bare TIFF's is a page.
        assert_eq!(audit(&strips).findings_in(Category::Thumbnail).count(), 0);
        let wrapped = jpeg(&[exif_seg(&strips)]);
        let a = audit(&wrapped);
        let f: Vec<_> = a.findings_in(Category::Thumbnail).collect();
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].thumbnail.unwrap().range, None);
        assert_eq!(tag_of(f[0]), (IfdKind::Ifd1, 0x0111));
        // With a JPEG pointer present the strips entry adds nothing.
        let both = build(
            &[
                (vec![ascii(0x010F, b"Cam")], Some(1)),
                (
                    vec![long(0x0111, 8), long(0x0201, 8), long(0x0202, 4)],
                    None,
                ),
            ],
            &[],
        );
        let a = audit(&both);
        assert_eq!(a.findings_in(Category::Thumbnail).count(), 1);
        assert_eq!(
            tag_of(a.findings_in(Category::Thumbnail).next().unwrap()).1,
            0x0201
        );
        // Strips in IFD0 are the main image, never a thumbnail.
        let main = build(&[(vec![long(0x0111, 8)], None)], &[]);
        assert_eq!(audit(&main).findings().len(), 0);
    }

    // ── JPEG ────────────────────────────────────────────────────────────────

    #[test]
    fn two_exif_blocks_report_findings_from_both_and_never_deduplicate() {
        let t1 = build(&[(vec![ascii(0x010F, b"One")], None)], &[]);
        let t2 = build(&[(vec![ascii(0x010F, b"Two")], None)], &[]);
        let a = audit(&jpeg(&[exif_seg(&t1), exif_seg(&t2)]));
        assert_eq!(a.kind(), ContainerKind::Jpeg);
        let blocks: Vec<Option<usize>> = a.items().iter().map(|i| i.origin().block).collect();
        assert_eq!(blocks, vec![Some(0), Some(1)]);
        assert_eq!(a.findings_in(Category::CameraModel).count(), 2);
        let segs: Vec<Option<usize>> = a.items().iter().map(|i| i.origin().segment).collect();
        assert_eq!(segs, vec![Some(0), Some(1)]);
        assert!(a.items().iter().all(|i| !i.origin().after_scan));
        // The second Exif segment is an ExtraExif issue: not clean, but both
        // blocks are audited.
        assert!(!a.health().clean);
        assert_eq!(a.health().jpeg_issues, 1);
        assert_eq!(a.health().failed_blocks, 0);
    }

    #[test]
    fn an_exif_block_after_the_scan_is_included_and_flagged() {
        let t = build(&[(vec![ascii(0x010F, b"Late")], None)], &[]);
        let mut v = vec![0xFF, 0xD8];
        v.extend_from_slice(&sos());
        v.extend_from_slice(&[0x12, 0x34]);
        v.extend_from_slice(&exif_seg(&t));
        v.extend_from_slice(&[0xFF, 0xD9]);
        let a = audit(&v);
        assert_eq!(a.items().len(), 1);
        assert!(a.items()[0].origin().after_scan);
        assert_eq!(a.items()[0].origin().block, Some(0));
        assert_eq!(cats(&a), vec![Category::CameraModel]);
        // And one before the scan is not flagged.
        let before = audit(&jpeg(&[exif_seg(&t)]));
        assert!(!before.items()[0].origin().after_scan);
    }

    #[test]
    fn a_fatal_exif_block_counts_as_failed_and_the_audit_is_not_clean() {
        let good = build(&[(vec![ascii(0x010F, b"Good")], None)], &[]);
        let bad = b"II\x2A\x00\xFF\xFF\xFF\x7F".to_vec();
        let a = audit(&jpeg(&[exif_seg(&bad), exif_seg(&good)]));
        assert_eq!(a.health().failed_blocks, 1);
        assert!(!a.health().clean);
        // The good second block is still audited, with block index 1.
        assert_eq!(a.items().len(), 1);
        assert_eq!(a.items()[0].origin().block, Some(1));
        assert_eq!(cats(&a), vec![Category::CameraModel]);
        // Only a bad block: no items, one failed block, not clean.
        let only = audit(&jpeg(&[exif_seg(&bad)]));
        assert!(only.items().is_empty());
        assert_eq!(only.health().failed_blocks, 1);
        assert!(!only.health().clean);
    }

    #[test]
    fn regions_are_items_and_findings_in_segment_order() {
        let xmp = seg(0xE1, b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta/>");
        let mut icc_payload = b"ICC_PROFILE\0".to_vec();
        icc_payload.extend_from_slice(&[1, 1, 9, 9, 9]);
        let icc = seg(0xE2, &icc_payload);
        let mut jumbf_payload = b"JP".to_vec();
        jumbf_payload.extend_from_slice(&[0, 1, 0, 0, 0, 1, 7, 7]);
        let jumbf = seg(0xEB, &jumbf_payload);
        let a = audit(&jpeg(&[xmp, icc, jumbf]));
        assert!(a.health().clean, "{:?}", a.health());
        let kinds: Vec<RegionKind> = a
            .items()
            .iter()
            .filter_map(|i| match i.kind() {
                ItemKind::Region { kind, .. } => Some(kind),
                ItemKind::Tag { .. } => None,
            })
            .collect();
        assert_eq!(
            kinds,
            vec![RegionKind::Xmp, RegionKind::Icc, RegionKind::Jumbf]
        );
        assert_eq!(
            cats(&a),
            vec![Category::Xmp, Category::Icc, Category::Jumbf]
        );
        assert!(a.items().iter().all(|i| i.origin().block.is_none()));
        assert_eq!(a.items()[0].origin().segment, Some(0));
        match a.items()[1].kind() {
            ItemKind::Region { len, segment, .. } => assert_eq!((len, segment), (3, 1)),
            ItemKind::Tag { .. } => panic!("tag"),
        }
        assert_eq!(a.max_severity(), Some(Severity::Medium));
    }

    #[test]
    fn a_clean_jpeg_without_metadata_is_clean_with_no_findings() {
        let a = audit(&jpeg(&[]));
        assert_eq!(a.kind(), ContainerKind::Jpeg);
        assert!(a.health().clean);
        assert!(a.items().is_empty() && a.findings().is_empty());
        assert_eq!(a.max_severity(), None);
        // A truncated JPEG (no SOS, no EOI) is readable but not clean.
        let a = audit(&[0xFF, 0xD8]);
        assert_eq!(a.kind(), ContainerKind::Jpeg);
        assert!(!a.health().clean);
        assert_eq!(a.health().jpeg_issues, 2);
    }

    // ── bounds ───────────────────────────────────────────────────────────────

    /// IFD0 with `n0` SHORT entries with ids that carry no category, chained
    /// to a second IFD holding `second`.
    fn many(n0: usize, second: Vec<E>) -> Vec<u8> {
        let first: Vec<E> = (0..n0)
            .map(|i| short(0xF000 + (i % 0x0FFF) as u16, 0))
            .collect();
        build(&[(first, Some(1)), (second, None)], &[])
    }

    #[test]
    fn inventory_cap_boundary_is_exact_and_findings_survive_truncation() {
        // Exactly at the cap: not truncated. IFD0 holds 65,535 entries, the
        // chained IFD holds the one more that makes 65,536 (and a finding).
        let at_cap = audit(&many(MAX_INVENTORY_ITEMS - 1, vec![ascii(0x010F, b"Cam")]));
        assert_eq!(at_cap.items().len(), MAX_INVENTORY_ITEMS);
        assert!(!at_cap.health().inventory_truncated);
        assert!(at_cap.health().clean, "{:?}", at_cap.health());
        assert_eq!(cats(&at_cap), vec![Category::CameraModel]);
        assert_eq!(at_cap.findings()[0].item, Some(MAX_INVENTORY_ITEMS - 1));

        // One over: the extra entries are not listed, the flag is set, and
        // their findings are kept without an item index.
        let over = audit(&many(
            MAX_INVENTORY_ITEMS - 1,
            vec![
                short(0xF001, 0),
                ascii(0x010F, b"Cam"),
                ascii(0xA431, b"SN"),
            ],
        ));
        assert_eq!(over.items().len(), MAX_INVENTORY_ITEMS);
        assert!(over.health().inventory_truncated);
        assert!(!over.health().clean);
        assert_eq!(cats(&over), vec![Category::CameraModel, Category::DeviceId]);
        assert_eq!(over.findings()[0].item, None, "Make did not fit");
        assert_eq!(over.findings()[1].item, None);
        assert_eq!(over.max_severity(), Some(Severity::High));
        assert_eq!(tag_of(&over.findings()[1]).1, 0xA431);
        // Where a finding has an index, it names its item.
        for f in at_cap.findings() {
            assert_eq!(f.item.map(|i| at_cap.items()[i]), Some(f.at));
        }
    }

    #[test]
    fn the_findings_cap_is_separate_and_sets_the_same_flag() {
        // 65,535 Make entries in IFD0 plus 2 in the chained IFD: 65,537
        // findings; 65,536 are kept and the flag is set.
        let first: Vec<E> = (0..MAX_INVENTORY_ITEMS - 1)
            .map(|_| short(0x010F, 0))
            .collect();
        let bytes = build(
            &[
                (first, Some(1)),
                (vec![short(0x010F, 0), short(0x010F, 0)], None),
            ],
            &[],
        );
        let a = audit(&bytes);
        assert_eq!(a.findings().len(), MAX_INVENTORY_ITEMS);
        assert!(a.health().inventory_truncated);
        assert_eq!(a.items().len(), MAX_INVENTORY_ITEMS);
    }

    #[test]
    fn item_value_is_the_raw_payload_and_none_for_regions_and_unreadable_payloads() {
        let bytes = build(
            &[(
                vec![
                    ascii(0x010F, b"Camera"),       // out of line: "Camera\0"
                    short(0x0112, 0x1234),          // inline, 2 bytes
                    raw(0x9999, 99, 1, 0),          // unknown field type
                    raw(0x9998, 4, 0x4000_0000, 8), // size overflows the data
                    raw(0x9997, 2, 8, 0xFFFF_FF00), // offset outside the data
                    ascii(0x0131, b""),             // one NUL byte, inline
                ],
                None,
            )],
            &[],
        );
        let a = audit(&bytes);
        let values: Vec<Option<&[u8]>> = a.items().iter().map(|i| i.value()).collect();
        assert_eq!(values[0], Some(&b"Camera\0"[..]));
        assert_eq!(values[1], Some(&0x1234u16.to_le_bytes()[..]));
        assert_eq!(values[2], None, "unknown type");
        assert_eq!(values[3], None, "overflowing size");
        assert_eq!(values[4], None, "offset outside the data");
        assert_eq!(values[5], Some(&b"\0"[..]));
        // A finding's item carries the same slice as the inventory's.
        assert_eq!(a.findings()[0].at.value(), Some(&b"Camera\0"[..]));
        // A region has none.
        let xmp = seg(0xE1, b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta/>");
        let j = audit(&jpeg(&[xmp]));
        assert_eq!(j.items().len(), 1);
        assert_eq!(j.items()[0].value(), None);
    }

    #[test]
    fn debug_of_an_item_and_an_audit_never_prints_the_payload() {
        let bytes = build(
            &[(
                vec![
                    ascii(0x010F, b"SECRET-SERIAL-0042"),
                    ascii(0xA431, b"SECRET-SERIAL-0042"),
                ],
                None,
            )],
            &[],
        );
        let a = audit(&bytes);
        assert_eq!(a.items()[0].value(), Some(&b"SECRET-SERIAL-0042\0"[..]));
        for dump in [
            format!("{:?}", a.items()[0]),
            format!("{:#?}", a.items()),
            format!("{:?}", a.findings()),
            format!("{a:?}"),
        ] {
            assert!(!dump.contains("SECRET"), "{dump}");
            // Nor as a byte list: 'S' is 83, 'E' 69.
            assert!(!dump.contains("83, 69, 67"), "{dump}");
        }
        let one = format!("{:?}", a.items()[0]);
        assert!(one.contains("value_len: Some(19)"), "{one}");
        assert!(one.contains("origin") && one.contains("kind"), "{one}");
    }

    #[test]
    fn audit_is_deterministic() {
        let t = build(
            &[
                (
                    vec![ascii(0x010F, b"Cam"), ptr(0x8825, 1), ptr(0x8769, 2)],
                    Some(3),
                ),
                (vec![ascii(1, b"N")], None),
                (vec![ascii(0x9003, b"2024:01:01 00:00:00")], None),
                (vec![long(0x0201, 0), long(0x0202, 0)], None),
            ],
            &[],
        );
        let file = jpeg(&[exif_seg(&t), exif_seg(&t)]);
        let a = audit(&file);
        let b = audit(&file);
        assert_eq!(a.items(), b.items());
        assert_eq!(a.findings(), b.findings());
        assert_eq!(a.health(), b.health());
        assert_eq!(a.kind(), b.kind());
        assert_eq!(a.max_severity(), b.max_severity());
    }

    // ── DEC-012: embedded images, comments, other segments, trailers ─────────

    /// A little-endian MPF APP2 segment listing `entries` as `(size, offset)`.
    fn mpf_seg_le(entries: &[(u32, u32)]) -> Vec<u8> {
        let mut t = b"II*\0".to_vec();
        t.extend_from_slice(&8u32.to_le_bytes());
        t.extend_from_slice(&2u16.to_le_bytes());
        t.extend_from_slice(&0xB001u16.to_le_bytes());
        t.extend_from_slice(&4u16.to_le_bytes());
        t.extend_from_slice(&1u32.to_le_bytes());
        t.extend_from_slice(&(entries.len() as u32).to_le_bytes());
        t.extend_from_slice(&0xB002u16.to_le_bytes());
        t.extend_from_slice(&7u16.to_le_bytes());
        t.extend_from_slice(&((16 * entries.len()) as u32).to_le_bytes());
        t.extend_from_slice(&(8u32 + 2 + 24 + 4).to_le_bytes());
        t.extend_from_slice(&0u32.to_le_bytes());
        for (size, offset) in entries {
            t.extend_from_slice(&0u32.to_le_bytes());
            t.extend_from_slice(&size.to_le_bytes());
            t.extend_from_slice(&offset.to_le_bytes());
            t.extend_from_slice(&[0, 0, 0, 0]);
        }
        seg(0xE2, &[&b"MPF\0"[..], &t].concat())
    }

    /// A primary JPEG (with `pre` segments before its MPF index) followed by
    /// the images back to back, each indexed at its true place.
    fn mpo(pre: &[Vec<u8>], images: &[Vec<u8>]) -> Vec<u8> {
        let with = |entries: &[(u32, u32)]| {
            let mut segs = pre.to_vec();
            segs.push(mpf_seg_le(entries));
            jpeg(&segs)
        };
        let probe = with(&vec![(0, 0); images.len() + 1]);
        let mpf_at = 2 + pre.iter().map(Vec::len).sum::<usize>();
        let header_start = mpf_at + 8;
        let mut entries = vec![(probe.len() as u32, 0u32)];
        let mut at = probe.len();
        for img in images {
            entries.push((img.len() as u32, (at - header_start) as u32));
            at += img.len();
        }
        let mut file = with(&entries);
        for img in images {
            file.extend_from_slice(img);
        }
        file
    }

    fn embedded_findings<'a>(a: &'a FileAudit<'a>) -> Vec<&'a EmbeddedSummary> {
        a.findings_in(Category::EmbeddedImage)
            .map(|f| f.embedded.as_ref().expect("an embedded summary"))
            .collect()
    }

    fn holds_of(e: &EmbeddedSummary) -> Vec<Category> {
        e.holds.categories().collect()
    }

    #[test]
    fn embedded_image_finding_carries_range_ffd8_flag_and_holds() {
        let make = build(&[(vec![ascii(0x010F, b"Inner")], None)], &[]);
        let xmp = seg(0xE1, b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta/>");
        let inner = jpeg(&[exif_seg(&make), xmp]);
        let plain = jpeg(&[]);
        let file = mpo(&[], &[inner.clone(), plain.clone()]);
        let a = audit(&file);
        assert!(a.health().clean, "{:?}", a.health());
        let embedded = embedded_findings(&a);
        assert_eq!(embedded.len(), 2);
        let first_at = file.len() - plain.len() - inner.len();
        assert_eq!(
            (embedded[0].offset, embedded[0].length),
            (first_at, inner.len())
        );
        assert_eq!(
            (embedded[1].offset, embedded[1].length),
            (first_at + inner.len(), plain.len())
        );
        assert!(embedded.iter().all(|e| e.starts_with_ffd8));
        assert_eq!(
            holds_of(embedded[0]),
            vec![Category::Xmp, Category::CameraModel]
        );
        assert!(embedded[1].holds.is_empty());
        // The item is a region of kind EmbeddedImage whose length is the
        // image's; the inner items are not in the outer inventory.
        let kinds: Vec<(RegionKind, usize)> = a
            .items()
            .iter()
            .filter_map(|i| match i.kind() {
                ItemKind::Region { kind, len, .. } => Some((kind, len)),
                ItemKind::Tag { .. } => None,
            })
            .collect();
        assert_eq!(
            kinds,
            vec![
                (RegionKind::EmbeddedImage, inner.len()),
                (RegionKind::EmbeddedImage, plain.len())
            ]
        );
        assert_eq!(a.items().len(), 2);
        assert_eq!(a.max_severity(), Some(Severity::Medium));
        // Only embedded-image findings carry the summary.
        assert!(a
            .findings()
            .iter()
            .all(|f| f.embedded.is_some() == (f.category == Category::EmbeddedImage)));
    }

    #[test]
    fn holds_is_the_inner_audit_with_embedded_location_off() {
        // The inner image has a comment, an APP10 segment, a GPS-bearing Exif
        // and a 5-byte trailer: FreeText, OtherSegment (twice over) and Gps.
        let gps = build(
            &[(vec![ptr(0x8825, 1)], None), (vec![ascii(1, b"N")], None)],
            &[],
        );
        let mut inner = jpeg(&[
            exif_seg(&gps),
            seg(0xFE, b"note"),
            seg(0xEA, b"AROT\0\0"),
            seg(0xE0, b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0"),
        ]);
        inner.extend_from_slice(&[1, 2, 3, 4, 5]);
        let a = audit(&mpo(&[], &[inner]));
        let e = embedded_findings(&a);
        assert_eq!(e.len(), 1);
        // In Category::ALL order.
        assert_eq!(
            holds_of(e[0]),
            vec![Category::Gps, Category::FreeText, Category::OtherSegment]
        );
        // `holds` is exactly the categories the ordinary audit of those bytes
        // finds (it has no embedded image of its own here).
        let own = audit(&{
            let mut v = jpeg(&[
                exif_seg(&gps),
                seg(0xFE, b"note"),
                seg(0xEA, b"AROT\0\0"),
                seg(0xE0, b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0"),
            ]);
            v.extend_from_slice(&[1, 2, 3, 4, 5]);
            v
        });
        let want: Vec<Category> = Category::ALL
            .into_iter()
            .filter(|c| own.findings_in(*c).next().is_some())
            .collect();
        assert_eq!(holds_of(e[0]), want);
    }

    #[test]
    fn an_inner_mpf_does_not_recurse() {
        // The inner image carries its own MPF index (pointing at a GPS image
        // past its end): with location off that segment is an OtherSegment and
        // the GPS image is neither located nor looked into.
        let gps = build(
            &[(vec![ptr(0x8825, 1)], None), (vec![ascii(1, b"N")], None)],
            &[],
        );
        let deep = jpeg(&[exif_seg(&gps)]);
        let inner = mpo(&[], std::slice::from_ref(&deep));
        // The inner file really does hold a GPS image of its own.
        assert_eq!(embedded_findings(&audit(&inner)).len(), 1);
        let outer = mpo(&[], &[inner]);
        let a = audit(&outer);
        let e = embedded_findings(&a);
        assert_eq!(e.len(), 1, "one level only");
        assert_eq!(holds_of(e[0]), vec![Category::OtherSegment]);
        assert!(!e[0].holds.contains(Category::EmbeddedImage));
        assert!(!e[0].holds.contains(Category::Gps));
        assert!(a.findings_in(Category::Gps).next().is_none());
    }

    #[test]
    fn holds_of_an_image_with_no_metadata_is_empty() {
        let a = audit(&mpo(&[], &[jpeg(&[])]));
        let e = embedded_findings(&a);
        assert_eq!(e.len(), 1);
        assert!(e[0].holds.is_empty());
        assert_eq!(holds_of(e[0]), Vec::<Category>::new());
    }

    #[test]
    fn a_comment_is_a_free_text_finding() {
        let a = audit(&jpeg(&[seg(0xFE, b"typed by a person")]));
        assert!(a.health().clean);
        assert_eq!(cats(&a), vec![Category::FreeText]);
        assert_eq!(a.findings()[0].category.severity(), Severity::Medium);
        match a.items()[0].kind() {
            ItemKind::Region { kind, len, segment } => {
                assert_eq!(kind, RegionKind::Comment);
                assert_eq!((len, segment), (17, 0));
            }
            ItemKind::Tag { .. } => panic!("a tag"),
        }
        assert!(a.findings()[0].embedded.is_none());
    }

    /// A JFIF APP0 payload typed by hand: version 1.01, 72 dpi, then the
    /// thumbnail dimensions and data.
    fn jfif_with(x: u8, y: u8, data: &[u8]) -> Vec<u8> {
        let mut p = b"JFIF\0\x01\x01\x01\0\x48\0\x48".to_vec();
        p.push(x);
        p.push(y);
        p.extend_from_slice(data);
        p
    }

    #[test]
    fn a_jfif_thumbnail_is_a_medium_thumbnail_finding_with_no_range() {
        // AC6.
        let a = audit(&jpeg(&[seg(0xE0, &jfif_with(2, 2, &[7u8; 12]))]));
        // `Health::clean` is about parse health, as for a comment region: a
        // finding does not make it false (AC6's "is_clean" read this way).
        assert!(a.health().clean);
        assert_eq!(cats(&a), vec![Category::Thumbnail]);
        let f = &a.findings()[0];
        assert_eq!(f.category.severity(), Severity::Medium);
        assert_eq!(
            f.thumbnail,
            Some(ThumbnailRange {
                range: None,
                starts_with_ffd8: false
            })
        );
        match f.at.kind() {
            ItemKind::Region { kind, len, segment } => {
                assert_eq!(kind, RegionKind::JfifThumbnail);
                assert_eq!((len, segment), (12, 0));
            }
            ItemKind::Tag { .. } => panic!("a tag"),
        }
        // A JFIF segment without a thumbnail is no finding.
        let a = audit(&jpeg(&[seg(0xE0, &jfif_with(0, 0, &[]))]));
        assert!(a.findings().is_empty());
        // "A thumbnail range iff Thumbnail" still holds for every finding.
        let a = audit(&jpeg(&[
            seg(0xE0, &jfif_with(1, 1, &[1, 2, 3])),
            seg(0xFE, b"c"),
        ]));
        assert!(a
            .findings()
            .iter()
            .all(|f| f.thumbnail.is_some() == (f.category == Category::Thumbnail)));
    }

    #[test]
    fn an_mpf_secondary_with_a_jfif_thumbnail_holds_thumbnail() {
        // AC6, the `holds` half.
        let inner = jpeg(&[seg(0xE0, &jfif_with(2, 2, &[7u8; 12]))]);
        let a = audit(&mpo(&[], &[inner]));
        let e = embedded_findings(&a);
        assert_eq!(e.len(), 1);
        assert_eq!(holds_of(e[0]), vec![Category::Thumbnail]);
    }

    #[test]
    fn other_app_and_trailer_are_other_segment_findings_in_container_order() {
        let mut v = jpeg(&[seg(0xEA, b"AROT\0"), seg(0xFE, b"c")]);
        let eoi_end = v.len();
        v.extend_from_slice(&[9u8; 313]);
        let a = audit(&v);
        assert_eq!(
            cats(&a),
            vec![
                Category::OtherSegment,
                Category::FreeText,
                Category::OtherSegment
            ]
        );
        let kinds: Vec<RegionKind> = a
            .items()
            .iter()
            .filter_map(|i| match i.kind() {
                ItemKind::Region { kind, .. } => Some(kind),
                ItemKind::Tag { .. } => None,
            })
            .collect();
        assert_eq!(
            kinds,
            vec![
                RegionKind::OtherApp,
                RegionKind::Comment,
                RegionKind::Trailer
            ]
        );
        // The trailer lies after the scan; its pseudo segment is one past the
        // last real one.
        let last = a.items().last().unwrap();
        assert!(last.origin().after_scan);
        assert_eq!(last.origin().segment, Some(3));
        assert_eq!(
            match last.kind() {
                ItemKind::Region { len, .. } => len,
                ItemKind::Tag { .. } => 0,
            },
            313
        );
        let _ = eoi_end;
    }

    #[test]
    fn a_bare_tiff_has_none_of_the_new_regions() {
        let t = build(&[(vec![ascii(0x010F, b"Cam")], None)], &[]);
        let a = audit(&t);
        assert!(a
            .items()
            .iter()
            .all(|i| matches!(i.kind(), ItemKind::Tag { .. })));
        for c in [Category::EmbeddedImage, Category::OtherSegment] {
            assert!(a.findings_in(c).next().is_none());
        }
    }
}
