//! A panic-free, zero-copy HEIC (ISOBMFF) box walker (SPEC-060, DEC-025).
//!
//! **Unstable until M2 (DEC-027).** This module is public, but its items carry no
//! stability promise: they may change in any 0.x release. `api/exif-core.txt` lists
//! every one, and CI fails on a change that does not update that file.
//!
//! A HEIC file is an ISO base media file: a run of boxes, each a 4-byte
//! big-endian size, a 4-byte type and a payload. [`Heic::parse`] walks the
//! fixed set of containers that carry the item model (the top level, `meta`,
//! `iinf`, `iref`, `iprp` and `ipco`), and, from SPEC-067, the QuickTime
//! containers where metadata also lives (`moov`, `meco`, `moof` and the `trak`,
//! `mdia`, `minf`, `traf` (in a `moof`), `udta` and `meta` boxes inside them, to
//! depth 6), and a `udta` at the top level, whose children are only counted
//! (SPEC-070). It
//! returns the ordered box list, the
//! `ftyp`, per `meta` its handler, primary item, item infos, item locations
//! (with checked extents) and item references, and a list of per-box
//! [`HeicIssue`]s. Only "not ISOBMFF at all" is an `Err` (DEC-025); everything
//! else is an issue and the walk continues wherever it safely can.
//!
//! The walk does not read item data: Exif, XMP and ICC bytes are located by
//! [`metadata`] (SPEC-061). It does note what the outside walk finds: an XMP
//! packet or a plain TIFF is located, and any other metadata-bearing box is
//! counted as present and not read; no QuickTime atom is decoded (SPEC-067).
//! Nothing here is wired into the audit.
//!
//! Provenance (DEC-003, class 1): net-new code written from ISO/IEC 14496-12
//! (box header, `FullBox`, `ftyp`, `meta`, `hdlr`, `pitm`, `iinf`/`infe`,
//! `iloc`, `iref`) and ISO/IEC 23008-12 (the item model). Nothing is ported.
//!
//! Progress argument: the container loop is one explicit stack of at most
//! seven frames (the item model's five, and SPEC-067's outside walk, at most
//! six boxes deep), with no recursion. Every iteration ends a container or
//! advances its cursor by at least 8 bytes (a whole box); every table loop advances by at least the
//! size of one record, or ends. The only records that can occupy no bytes are
//! `iloc` extents with all field sizes 0, and those are bounded by
//! [`MAX_HEIC_EXTENTS`]. Work is linear in the input. Every offset is computed
//! with checked arithmetic: sizes are attacker-controlled up to `u64::MAX` and
//! are compared with the bytes remaining before anything is added to them.

mod issue;
pub mod metadata;
mod walk;

use core::ops::Range;

pub use issue::HeicIssue;

use crate::error::Error;

/// Most boxes one walk records, at all depths. The box after that halts the
/// walk with a single [`Error::TooManyBoxes`].
pub const MAX_HEIC_BOXES: usize = 65_536;

/// Most item records one walk keeps: `infe` entries, `iloc` entries and
/// `iref` children, over all `meta` boxes. The record after that halts the
/// walk with a single [`Error::TooManyItems`].
pub const MAX_HEIC_ITEMS: usize = 65_536;

/// Most `iloc` extents one walk keeps. Extents have no variant of their own:
/// the extent after that halts the walk with [`Error::TooManyItems`] too.
pub const MAX_HEIC_EXTENTS: usize = 65_536;

/// Most ordinary issues one walk records. The next one is replaced by a single
/// terminal [`Error::TooManyIssues`] and the walk halts, so a walk reports at
/// most `MAX_HEIC_ISSUES + 1`.
pub const MAX_HEIC_ISSUES: usize = 1024;

/// What a box is, by its type bytes alone (DEC-025). Contents are not judged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BoxKind {
    /// `ftyp`, the file type.
    Ftyp,
    /// `meta`, the metadata container (a full box).
    Meta,
    /// `hdlr`, the handler.
    Hdlr,
    /// `pitm`, the primary item.
    Pitm,
    /// `iinf`, the item information list.
    Iinf,
    /// `infe`, one item information entry.
    Infe,
    /// `iloc`, the item locations.
    Iloc,
    /// `iref`, the item references.
    Iref,
    /// `idat`, item data inside the `meta`.
    Idat,
    /// `iprp`, the item properties container.
    Iprp,
    /// `ipco`, the property container.
    Ipco,
    /// `ipma`, the property associations.
    Ipma,
    /// `colr`, a colour property.
    Colr,
    /// `mdat`, the media data.
    Mdat,
    /// `free` or `skip`, padding.
    Free,
    /// `uuid`, an extension box with a 16-byte user type.
    Uuid,
    /// `moov`, the QuickTime movie box (SPEC-067: walked for metadata).
    Moov,
    /// `moof`, a movie fragment (SPEC-067).
    Moof,
    /// `meco`, an additional metadata container (SPEC-067).
    Meco,
    /// `trak`, a track (SPEC-067).
    Trak,
    /// `mdia`, a track's media box (SPEC-067).
    Mdia,
    /// `minf`, a track's media information box (SPEC-067).
    Minf,
    /// `traf`, a track fragment inside a `moof` (SPEC-067).
    Traf,
    /// `udta`, QuickTime user data (SPEC-067).
    Udta,
    /// `ilst`, a metadata item list (SPEC-067).
    Ilst,
    /// `keys`, a metadata key table (SPEC-067).
    Keys,
    /// Any other box.
    Other,
}

pub(crate) fn kind_of(ty: [u8; 4]) -> BoxKind {
    match &ty {
        b"ftyp" => BoxKind::Ftyp,
        b"meta" => BoxKind::Meta,
        b"hdlr" => BoxKind::Hdlr,
        b"pitm" => BoxKind::Pitm,
        b"iinf" => BoxKind::Iinf,
        b"infe" => BoxKind::Infe,
        b"iloc" => BoxKind::Iloc,
        b"iref" => BoxKind::Iref,
        b"idat" => BoxKind::Idat,
        b"iprp" => BoxKind::Iprp,
        b"ipco" => BoxKind::Ipco,
        b"ipma" => BoxKind::Ipma,
        b"colr" => BoxKind::Colr,
        b"mdat" => BoxKind::Mdat,
        b"free" | b"skip" => BoxKind::Free,
        b"uuid" => BoxKind::Uuid,
        b"moov" => BoxKind::Moov,
        b"moof" => BoxKind::Moof,
        b"meco" => BoxKind::Meco,
        b"trak" => BoxKind::Trak,
        b"mdia" => BoxKind::Mdia,
        b"minf" => BoxKind::Minf,
        b"traf" => BoxKind::Traf,
        b"udta" => BoxKind::Udta,
        b"ilst" => BoxKind::Ilst,
        b"keys" => BoxKind::Keys,
        _ => BoxKind::Other,
    }
}

/// One box, borrowing the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsoBox<'a> {
    offset: usize,
    box_type: [u8; 4],
    usertype: Option<&'a [u8; 16]>,
    header_len: usize,
    payload: &'a [u8],
    depth: u8,
    parent: Option<usize>,
    kind: BoxKind,
}

impl<'a> IsoBox<'a> {
    /// Input offset of the box's size field (the start of the box).
    pub fn offset(&self) -> usize {
        self.offset
    }

    /// The four type bytes as found.
    pub fn box_type(&self) -> [u8; 4] {
        self.box_type
    }

    /// The 16-byte user type of a `uuid` box, borrowed. `None` for any other
    /// box, and for a `uuid` box that declares too few bytes to hold one
    /// (`size` 8 to 23, `largesize` 16 to 31).
    pub fn usertype(&self) -> Option<&'a [u8; 16]> {
        self.usertype
    }

    /// The header's length: 8, 16 with a `largesize`, plus 16 for a `uuid`
    /// box's user type (when it has one).
    pub fn header_len(&self) -> usize {
        self.header_len
    }

    /// The box's payload, after the header, borrowed from the input. For a
    /// full box this still starts with the version and flags.
    pub fn payload(&self) -> &'a [u8] {
        self.payload
    }

    /// The whole box in the input, header included.
    pub fn range(&self) -> Range<usize> {
        let end = self
            .offset
            .saturating_add(self.header_len)
            .saturating_add(self.payload.len());
        self.offset..end
    }

    /// Nesting depth: 0 at the top level, 1 inside `meta`, 2 inside
    /// `iinf`, `iref` or `iprp`, 3 inside `ipco`; under `moov`, `meco` or
    /// `moof` (SPEC-067) 1 inside them, up to 6 (`moov/trak/mdia/minf/udta/meta/
    /// ilst`; a `moof` also holds `traf`).
    pub fn depth(&self) -> u8 {
        self.depth
    }

    /// Index in [`Heic::boxes`] of the enclosing box, `None` at the top level.
    pub fn parent(&self) -> Option<usize> {
        self.parent
    }

    /// What the box is, by type bytes alone.
    pub fn kind(&self) -> BoxKind {
        self.kind
    }
}

/// The `ftyp` box: major brand, minor version and compatible brands. The
/// brand is recorded, never judged (DEC-025).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ftyp<'a> {
    major_brand: [u8; 4],
    minor_version: u32,
    brands: &'a [u8],
}

impl<'a> Ftyp<'a> {
    /// The major brand.
    pub fn major_brand(&self) -> [u8; 4] {
        self.major_brand
    }

    /// The minor version.
    pub fn minor_version(&self) -> u32 {
        self.minor_version
    }

    /// The compatible brands, in order. Bytes after the last whole brand are
    /// ignored.
    pub fn compatible_brands(&self) -> impl Iterator<Item = [u8; 4]> + 'a {
        self.brands.as_chunks::<4>().0.iter().copied()
    }
}

/// One `infe` entry: what an item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemInfo<'a> {
    item_id: u32,
    protection_index: u16,
    item_type: Option<[u8; 4]>,
    name: &'a [u8],
    content_type: Option<&'a [u8]>,
    content_encoding: Option<&'a [u8]>,
    infe_version: u8,
    box_index: usize,
}

impl<'a> ItemInfo<'a> {
    /// The item ID.
    pub fn item_id(&self) -> u32 {
        self.item_id
    }

    /// The item protection index (0 means unprotected).
    pub fn protection_index(&self) -> u16 {
        self.protection_index
    }

    /// The four-character item type (`hvc1`, `Exif`, `mime`, ...). `None` for
    /// an `infe` of version 0 or 1, which carries no item type.
    pub fn item_type(&self) -> Option<[u8; 4]> {
        self.item_type
    }

    /// The item name bytes, without the terminating NUL, borrowed.
    pub fn name(&self) -> &'a [u8] {
        self.name
    }

    /// The content type bytes (such as `application/rdf+xml`), when the entry
    /// has one, borrowed.
    pub fn content_type(&self) -> Option<&'a [u8]> {
        self.content_type
    }

    /// The content encoding bytes, when the entry has one, borrowed.
    pub fn content_encoding(&self) -> Option<&'a [u8]> {
        self.content_encoding
    }

    /// The `infe` box version.
    pub fn infe_version(&self) -> u8 {
        self.infe_version
    }

    /// Index in [`Heic::boxes`] of the `infe` box.
    pub fn box_index(&self) -> usize {
        self.box_index
    }
}

/// One extent of an item in an `iloc`, as recorded: nothing is resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Extent {
    /// The extent index, when the `iloc` has an `index_size` above 0.
    pub index: Option<u64>,
    /// The extent offset, before the item's base offset is added.
    pub offset: u64,
    /// The extent length (0 is recorded as is).
    pub length: u64,
    base: u64,
}

impl Extent {
    /// The item's base offset plus this extent's offset, `None` when the sum
    /// overflows 64 bits.
    pub fn absolute(&self) -> Option<u64> {
        self.base.checked_add(self.offset)
    }
}

/// One `iloc` entry: where an item's bytes are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemLocation {
    item_id: u32,
    construction_method: u8,
    data_reference_index: u16,
    base_offset: u64,
    extents: Vec<Extent>,
    entry_offset: usize,
}

impl ItemLocation {
    /// The item ID.
    pub fn item_id(&self) -> u32 {
        self.item_id
    }

    /// The construction method: 0 file offset, 1 `idat` offset, 2 item offset
    /// (always 0 for an `iloc` of version 0).
    pub fn construction_method(&self) -> u8 {
        self.construction_method
    }

    /// The data reference index (0 means this file).
    pub fn data_reference_index(&self) -> u16 {
        self.data_reference_index
    }

    /// The base offset added to every extent offset.
    pub fn base_offset(&self) -> u64 {
        self.base_offset
    }

    /// The extents, in order.
    pub fn extents(&self) -> &[Extent] {
        &self.extents
    }

    /// Input offset of this entry inside the `iloc` box.
    pub fn entry_offset(&self) -> usize {
        self.entry_offset
    }
}

/// One `iref` child: a typed reference from one item to others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemRef<'a> {
    reference_type: [u8; 4],
    from_id: u32,
    to: &'a [u8],
    id_size: usize,
    box_index: usize,
}

impl<'a> ItemRef<'a> {
    /// The reference type (`cdsc`, `thmb`, `dimg`, ...).
    pub fn reference_type(&self) -> [u8; 4] {
        self.reference_type
    }

    /// The item the reference starts from.
    pub fn from_id(&self) -> u32 {
        self.from_id
    }

    /// The target item IDs, in order.
    pub fn to_ids(&self) -> impl Iterator<Item = u32> + 'a {
        let size = self.id_size.max(1);
        self.to.chunks_exact(size).map(|c| {
            c.iter()
                .fold(0u32, |acc, &b| acc.rotate_left(8) | u32::from(b))
        })
    }

    /// The target IDs as stored (big-endian, 2 or 4 bytes each), borrowed.
    pub fn to_bytes(&self) -> &'a [u8] {
        self.to
    }

    /// Index in [`Heic::boxes`] of the reference box.
    pub fn box_index(&self) -> usize {
        self.box_index
    }
}

/// One top-level `meta` box and the item tables read from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meta<'a> {
    version: u8,
    box_index: usize,
    handler: Option<[u8; 4]>,
    primary_item: Option<u32>,
    items: Vec<ItemInfo<'a>>,
    locations: Vec<ItemLocation>,
    references: Vec<ItemRef<'a>>,
    idat: Option<&'a [u8]>,
    properties: Vec<usize>,
    ipma: Option<usize>,
}

impl<'a> Meta<'a> {
    /// The `meta` box's version, as declared. A version other than 0 is an
    /// issue, and the box is parsed as if it were 0.
    pub fn version(&self) -> u8 {
        self.version
    }

    /// Index in [`Heic::boxes`] of the `meta` box.
    pub fn box_index(&self) -> usize {
        self.box_index
    }

    /// The handler type from `hdlr` (`pict` for an image).
    pub fn handler(&self) -> Option<[u8; 4]> {
        self.handler
    }

    /// The primary item ID from `pitm`.
    pub fn primary_item(&self) -> Option<u32> {
        self.primary_item
    }

    /// The `infe` entries, in order.
    pub fn items(&self) -> &[ItemInfo<'a>] {
        &self.items
    }

    /// The `iloc` entries, in order. Duplicate IDs are all kept.
    pub fn locations(&self) -> &[ItemLocation] {
        &self.locations
    }

    /// The `iref` children, in order.
    pub fn references(&self) -> &[ItemRef<'a>] {
        &self.references
    }

    /// The payload of the last `idat` box in this `meta`, borrowed (ExifTool
    /// resolves construction-method-1 extents against the last one).
    pub fn idat(&self) -> Option<&'a [u8]> {
        self.idat
    }

    /// Indices in [`Heic::boxes`] of the `ipco` children, in order.
    pub fn properties(&self) -> &[usize] {
        &self.properties
    }

    /// Index in [`Heic::boxes`] of the first `ipma` box.
    pub fn ipma(&self) -> Option<usize> {
        self.ipma
    }
}

/// A walked HEIC file: the boxes, the issues found, and the trailer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heic<'a> {
    boxes: Vec<IsoBox<'a>>,
    ftyp: Option<Ftyp<'a>>,
    metas: Vec<Meta<'a>>,
    trailer: &'a [u8],
    issues: Vec<HeicIssue>,
    outside: Vec<Outside<'a>>,
}

/// What the outside walk found (SPEC-067), in file order: XMP packets, plain
/// TIFFs and C2PA JUMBF boxes located as bytes, and metadata boxes that are present and not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Outside<'a> {
    /// An XMP packet: a `uuid` payload after its user type, or an `XMP_` box.
    Xmp {
        offset: usize,
        box_type: [u8; 4],
        data: &'a [u8],
    },
    /// A TIFF: the payload of `CMT1`, `RMKN` or `SIGM`, which starts at input
    /// offset `data_at`.
    Tiff {
        offset: usize,
        box_type: [u8; 4],
        data_at: usize,
        data: &'a [u8],
    },
    /// The JUMBF of a top-level C2PA `uuid` box (SPEC-069): `data` is every
    /// byte after the purpose and the offset, and may be empty.
    Jumbf { offset: usize, data: &'a [u8] },
    /// A box that holds metadata ExifTool reads and we do not decode.
    Unread { box_type: [u8; 4], offset: usize },
}

impl<'a> Heic<'a> {
    /// What the outside walk located or counted, in file order.
    pub(crate) fn outside(&self) -> &[Outside<'a>] {
        &self.outside
    }

    /// Walk `data`. `Err` only when it is not ISOBMFF at all (fewer than eight
    /// bytes, or no `ftyp` at offset 4); every other problem is a
    /// [`HeicIssue`] (DEC-025).
    pub fn parse(data: &'a [u8]) -> Result<Heic<'a>, Error> {
        walk::parse(data)
    }

    /// Like [`Heic::parse`], but the first issue becomes the `Err` (by value).
    pub fn parse_strict(data: &'a [u8]) -> Result<Heic<'a>, Error> {
        let heic = Heic::parse(data)?;
        match heic.issues.first() {
            Some(first) => Err(first.error().clone()),
            None => Ok(heic),
        }
    }

    /// Every recorded box at all depths, in file order, at most
    /// [`MAX_HEIC_BOXES`].
    pub fn boxes(&self) -> &[IsoBox<'a>] {
        &self.boxes
    }

    /// The `ftyp` box, when the walk found a well-formed one.
    pub fn ftyp(&self) -> Option<Ftyp<'a>> {
        self.ftyp
    }

    /// Every top-level `meta`, in file order.
    pub fn metas(&self) -> &[Meta<'a>] {
        &self.metas
    }

    /// One to seven stray bytes after the last top-level box, borrowed (not an
    /// issue, DEC-025); empty otherwise.
    pub fn trailer(&self) -> &'a [u8] {
        self.trailer
    }

    /// The recoverable problems found, in the order found.
    pub fn issues(&self) -> &[HeicIssue] {
        &self.issues
    }

    /// Whether the walk found no issue.
    pub fn is_clean(&self) -> bool {
        self.issues.is_empty()
    }
}
