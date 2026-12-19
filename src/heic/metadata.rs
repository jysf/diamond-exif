//! Exif blocks and located XMP and ICC regions from a HEIC file (SPEC-061,
//! DEC-026).
//!
//! The walk is DEC-025's; this module reads what the walk located. It works in
//! two phases so no slice outlives what it borrows without `unsafe`: the plan
//! decides every item (its issues, and where its bytes are: the input, or a
//! range of the caller's buffer, which split items are joined into), and then
//! the result borrows the input and the buffer.

use core::ops::Range;

use crate::error::Error;
use crate::tiff::{Container, ParseIssue};

use super::{Heic, HeicIssue, ItemInfo, Meta, Outside, MAX_HEIC_ISSUES};

/// Most `Exif` blocks whose TIFF parsed that are read from one HEIC file. Once
/// that many have parsed, a later `Exif` item is not resolved: it gets an
/// [`Error::TooManyExifBlocks`] issue and no [`HeicExifBlock`] (bounded work).
/// A block whose TIFF parse failed is reported but does not count, and neither
/// does an item that is not read.
pub const MAX_HEIC_EXIF_BLOCKS: usize = 16;

/// Where an Exif block came from (SPEC-067, DEC-026).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum HeicSource {
    /// An `Exif` item of a top-level `meta`.
    Item {
        /// Index into [`Heic::metas`].
        meta: usize,
        /// The item ID.
        item_id: u32,
    },
    /// A box outside the items that holds a plain TIFF: Canon's `CMT1` in a
    /// `moov/uuid`, or `RMKN` or `SIGM` in a `udta`.
    Box {
        /// Input offset of the box.
        offset: usize,
        /// The box's type (`CMT1`, `RMKN` or `SIGM`).
        box_type: [u8; 4],
    },
}

/// One Exif block's TIFF data, handed to the tolerant TIFF engine: an `Exif`
/// item, or a plain TIFF in a box outside the items (SPEC-067).
///
/// Every offset inside [`HeicExifBlock::container`] (IFD offsets, issue
/// offsets) is relative to the start of [`HeicExifBlock::tiff`].
#[derive(Debug, Clone)]
pub struct HeicExifBlock<'a> {
    source: HeicSource,
    tiff: &'a [u8],
    tiff_at: Option<usize>,
    joined: bool,
    container: Result<Container<'a>, Error>,
}

impl<'a> HeicExifBlock<'a> {
    /// Where the block came from.
    pub fn source(&self) -> HeicSource {
        self.source
    }

    /// Index into [`Heic::metas`] of the `meta` the item is in, `None` for a
    /// block from a box outside the items.
    pub fn meta(&self) -> Option<usize> {
        match self.source {
            HeicSource::Item { meta, .. } => Some(meta),
            HeicSource::Box { .. } => None,
        }
    }

    /// The item ID, `None` for a block from a box outside the items.
    pub fn item_id(&self) -> Option<u32> {
        match self.source {
            HeicSource::Item { item_id, .. } => Some(item_id),
            HeicSource::Box { .. } => None,
        }
    }

    /// The TIFF data.
    pub fn tiff(&self) -> &'a [u8] {
        self.tiff
    }

    /// Input offset of the first byte of [`HeicExifBlock::tiff`], `None` when
    /// the item was split and joined into the caller's buffer.
    pub fn tiff_at(&self) -> Option<usize> {
        self.tiff_at
    }

    /// Whether the item was split and joined into the caller's buffer.
    pub fn joined(&self) -> bool {
        self.joined
    }

    /// The tolerant TIFF parse, or the fatal TIFF error kept as data.
    pub fn container(&self) -> Result<&Container<'a>, &Error> {
        self.container.as_ref()
    }
}

/// A located, not decoded, metadata region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum HeicRegion<'a> {
    /// An item of content type `application/rdf+xml` (a `mime` item, or an
    /// `infe` of version 0 or 1): an XMP packet.
    Xmp {
        /// Index into [`Heic::metas`].
        meta: usize,
        /// The item ID.
        item_id: u32,
        /// The packet bytes, as stored (never inflated).
        data: &'a [u8],
        /// The content encoding, when the `infe` names one.
        encoding: Option<&'a [u8]>,
        /// Whether the item was split and joined into the caller's buffer.
        joined: bool,
    },
    /// An XMP packet in a box outside the items (SPEC-067): a top-level `uuid`
    /// with the XMP UUID, `XMP_` in a `udta`, or a `uuid` with the
    /// SphericalVideoXML UUID in a `trak`. Never decoded.
    XmpBox {
        /// Input offset of the box.
        offset: usize,
        /// The box's type (`uuid` or `XMP_`).
        box_type: [u8; 4],
        /// The packet bytes, as stored: the box payload after any UUID.
        data: &'a [u8],
    },
    /// The JUMBF of a C2PA manifest box (SPEC-069, DEC-026 amendment of
    /// 2026-12-18): a `uuid` box at the top level of the file, wherever it is
    /// among the other top-level boxes, whose user type is the C2PA BMFF UUID
    /// `D8FEC3D6-1B0E-483C-9297-5828877EC481`. After the user type come 4
    /// bytes of version and flags (not checked), the purpose up to its NUL,
    /// which must be exactly `manifest` (ExifTool reads no other), and 8 bytes
    /// of offset (not checked); the JUMBF is every byte after that, to the end
    /// of the box, and may be empty. A box of that user type anywhere else, or
    /// with another purpose or a payload that is too short, is not located by
    /// this rule. A top-level one is neither counted nor an issue; a nested one
    /// is counted, or not, by the outside walk of SPEC-067, unchanged (see
    /// [`HeicMetadata::unread_boxes`]). Located, not decoded: nothing inside
    /// the JUMBF is walked.
    Jumbf {
        /// Input offset of the `uuid` box.
        offset: usize,
        /// The JUMBF bytes, as stored.
        data: &'a [u8],
    },
    /// A `colr` property of colour type `prof` or `rICC`: an ICC profile.
    Icc {
        /// Index into [`Heic::metas`].
        meta: usize,
        /// Input offset of the `colr` box.
        offset: usize,
        /// The colour type, `prof` or `rICC`.
        colour_type: [u8; 4],
        /// The profile bytes (the `colr` body after the colour type).
        data: &'a [u8],
    },
}

impl<'a> HeicRegion<'a> {
    /// Index into [`Heic::metas`], `None` for a packet in a box outside the
    /// items.
    pub fn meta(&self) -> Option<usize> {
        match *self {
            HeicRegion::Xmp { meta, .. } | HeicRegion::Icc { meta, .. } => Some(meta),
            HeicRegion::XmpBox { .. } | HeicRegion::Jumbf { .. } => None,
        }
    }

    /// The located bytes.
    pub fn data(&self) -> &'a [u8] {
        match *self {
            HeicRegion::Xmp { data, .. }
            | HeicRegion::XmpBox { data, .. }
            | HeicRegion::Jumbf { data, .. }
            | HeicRegion::Icc { data, .. } => data,
        }
    }
}

/// An issue with its layer named (DEC-006).
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum AnyHeicIssue<'a> {
    /// A HEIC-layer issue (the walk's or the extraction's).
    Heic(&'a HeicIssue),
    /// A TIFF-layer issue of one Exif block; its offsets are relative to the
    /// block's TIFF data.
    Exif {
        /// Index into [`HeicMetadata::exif_blocks`].
        block: usize,
        /// The block's own issue.
        issue: &'a ParseIssue,
    },
}

/// The result of [`read`] and [`read_with`].
#[derive(Debug, Clone)]
pub struct HeicMetadata<'a> {
    heic: Heic<'a>,
    exif_blocks: Vec<HeicExifBlock<'a>>,
    regions: Vec<HeicRegion<'a>>,
    heic_issues: Vec<HeicIssue>,
    unread: usize,
    unread_boxes: usize,
}

impl<'a> HeicMetadata<'a> {
    /// The walk.
    pub fn heic(&self) -> &Heic<'a> {
        &self.heic
    }

    /// One block per `Exif` item read, and per plain TIFF in a box outside the
    /// items (SPEC-067), in file order: an item sits at its `meta`'s offset,
    /// the items of one `meta` by item ID.
    pub fn exif_blocks(&self) -> &[HeicExifBlock<'a>] {
        &self.exif_blocks
    }

    /// The primary Exif: the first block whose TIFF parsed, in file order (an
    /// item or a box outside the items).
    pub fn exif(&self) -> Option<&Container<'a>> {
        self.exif_blocks.iter().find_map(|b| b.container().ok())
    }

    /// The located regions in file order: per `meta`, the XMP items in ID
    /// order, then the ICC profiles in box order, with the XMP packets of the
    /// boxes outside the items (SPEC-067) at their own offsets.
    pub fn regions(&self) -> &[HeicRegion<'a>] {
        &self.regions
    }

    /// How many `Exif` and XMP items were refused, for one of three causes:
    /// the block cap ([`Error::TooManyExifBlocks`]), the join budget
    /// ([`Error::ItemTooLarge`]), or, under [`read`] only, being split
    /// ([`Error::FragmentedItem`]; [`read_with`] joins it). An item counts
    /// once, whatever it is refused for. The count is kept outside the capped
    /// issue list, so it holds when the list is full or the walk halted
    /// (DEC-026).
    pub fn unread_items(&self) -> usize {
        self.unread
    }

    /// How many metadata-bearing boxes outside the items are present but not
    /// read (SPEC-067, DEC-026): `udta` children other than the located ones,
    /// `meta` boxes under `moov`, `meco` and `moof`, `uuid` boxes of `moov`
    /// that are not located, an `ilst` in the HEIC's own `meta`, a dated
    /// `mvhd`, `tkhd` or `mdhd`, a top-level `IDIT`, a `©` atom outside a `udta`,
    /// and (SPEC-070) each child of a `udta` at the top level of the file that is
    /// not a `uuid` and not empty, whatever it is: none is entered, decoded or
    /// located, as ExifTool prints each as one raw value and decodes nothing in
    /// it. Each also gives one
    /// [`Error::UnreadMetadataBox`] issue. No QuickTime atom is decoded. Like
    /// [`HeicMetadata::unread_items`], the count is kept outside the capped
    /// issue list.
    pub fn unread_boxes(&self) -> usize {
        self.unread_boxes
    }

    /// The walker's issues, then the extraction's.
    pub fn heic_issues(&self) -> &[HeicIssue] {
        &self.heic_issues
    }

    /// Every issue with its layer named.
    pub fn issues(&self) -> impl Iterator<Item = AnyHeicIssue<'_>> {
        let heic = self.heic_issues.iter().map(AnyHeicIssue::Heic);
        let exif = self.exif_blocks.iter().enumerate().flat_map(|(block, b)| {
            b.container.iter().flat_map(move |c| {
                c.issues()
                    .iter()
                    .map(move |issue| AnyHeicIssue::Exif { block, issue })
            })
        });
        heic.chain(exif)
    }

    /// Clean only when the HEIC layer has no issue and every Exif block parsed
    /// and is itself clean.
    pub fn is_clean(&self) -> bool {
        self.heic_issues.is_empty()
            && self
                .exif_blocks
                .iter()
                .all(|b| matches!(&b.container, Ok(c) if c.is_clean()))
    }
}

/// Walk `data` and extract its metadata. A split item is reported, not read.
pub fn read(data: &[u8]) -> Result<HeicMetadata<'_>, Error> {
    let heic = Heic::parse(data)?;
    let mut plan = Plan::new(data, &heic, false);
    plan.run(&heic, &mut Vec::new());
    Ok(plan.finish(heic, &[]))
}

/// Like [`read`], but a split item is joined into `scratch` and read. The
/// buffer is cleared first and never holds more than the input's length.
pub fn read_with<'a>(data: &'a [u8], scratch: &'a mut Vec<u8>) -> Result<HeicMetadata<'a>, Error> {
    scratch.clear();
    let heic = Heic::parse(data)?;
    let mut plan = Plan::new(data, &heic, true);
    plan.run(&heic, scratch);
    let joined: &'a [u8] = scratch;
    Ok(plan.finish(heic, joined))
}

/// Where an item's bytes are: a range of the input or of the caller's buffer.
#[derive(Debug, Clone)]
enum Where {
    Input(Range<usize>),
    Scratch(Range<usize>),
}

impl Where {
    /// The same bytes without their first `skip`.
    fn skip(&self, skip: usize) -> Where {
        let cut = |r: &Range<usize>| r.start.saturating_add(skip).min(r.end)..r.end;
        match self {
            Where::Input(r) => Where::Input(cut(r)),
            Where::Scratch(r) => Where::Scratch(cut(r)),
        }
    }

    fn bytes<'a>(&self, data: &'a [u8], scratch: &'a [u8]) -> &'a [u8] {
        match self {
            Where::Input(r) => data.get(r.clone()).unwrap_or(&[]),
            Where::Scratch(r) => scratch.get(r.clone()).unwrap_or(&[]),
        }
    }
}

/// One decided region, before it borrows the buffer.
enum Pending<'a> {
    Exif {
        meta: usize,
        item_id: u32,
        at: Where,
    },
    Xmp {
        meta: usize,
        item_id: u32,
        at: Where,
        encoding: Option<&'a [u8]>,
    },
    Icc(HeicRegion<'a>),
    /// A TIFF in a box outside the items (SPEC-067).
    BoxExif {
        offset: usize,
        box_type: [u8; 4],
        data_at: usize,
        data: &'a [u8],
    },
    /// An XMP packet in a box outside the items (SPEC-067).
    BoxXmp {
        offset: usize,
        box_type: [u8; 4],
        data: &'a [u8],
    },
    /// The JUMBF of a top-level C2PA box (SPEC-069).
    BoxJumbf {
        offset: usize,
        data: &'a [u8],
    },
}

impl Pending<'_> {
    /// The input offset that places it in file order: an item and a profile sit
    /// at their `meta`'s offset, an outside box at its own.
    fn position(&self, heic: &Heic<'_>) -> usize {
        let of_meta = |meta: usize| {
            heic.metas()
                .get(meta)
                .and_then(|m| heic.boxes().get(m.box_index()))
                .map_or(0, |b| b.offset())
        };
        match self {
            Pending::Exif { meta, .. } | Pending::Xmp { meta, .. } => of_meta(*meta),
            Pending::Icc(r) => r.meta().map_or(0, of_meta),
            Pending::BoxExif { offset, .. }
            | Pending::BoxXmp { offset, .. }
            | Pending::BoxJumbf { offset, .. } => *offset,
        }
    }
}

/// One item, decided in two passes and reported in order.
struct Work<'h, 'a> {
    meta: usize,
    id: u32,
    infos: Vec<&'h ItemInfo<'a>>,
    loc: Option<&'h super::ItemLocation>,
    at: usize,
    is_exif: bool,
    /// The `infe` that makes it XMP, when one does.
    xmp: Option<&'h ItemInfo<'a>>,
    /// What happened to it, in order, as `(error, offset)`.
    issues: Vec<(Error, usize)>,
    /// Present but refused by the block cap or the join budget.
    unread: bool,
    /// Where its joined bytes are, once resolved.
    joined: Option<Where>,
    /// Where its TIFF data is, when it is read as Exif.
    exif: Option<Where>,
}

/// The reporting order: each `meta`'s items by ID, then its ICC profiles.
enum Slot<'h, 'a> {
    Item(Box<Work<'h, 'a>>),
    Icc(usize),
}

struct Plan<'a> {
    data: &'a [u8],
    can_join: bool,
    issues: Vec<HeicIssue>,
    /// The walk halted, or the issue cap was reached: record no issue.
    halted: bool,
    pending: Vec<Pending<'a>>,
    /// `Exif` items seen, across every `meta`.
    exif_seen: usize,
    /// Exif blocks whose TIFF parsed.
    parsed: usize,
    /// Items refused by the block cap or the join budget.
    unread: usize,
    /// Metadata boxes outside the items that are present and not read.
    unread_boxes: usize,
}

/// The first four bytes of a TIFF header, either order.
fn is_tiff_header(d: &[u8]) -> bool {
    d.starts_with(b"II*\0") || d.starts_with(b"MM\0*")
}

impl<'a> Plan<'a> {
    fn new(data: &'a [u8], heic: &Heic<'a>, can_join: bool) -> Plan<'a> {
        let halted = heic.issues().iter().any(|i| {
            matches!(
                i.error(),
                Error::TooManyIssues { .. }
                    | Error::TooManyBoxes { .. }
                    | Error::TooManyItems { .. }
            )
        });
        Plan {
            data,
            can_join,
            issues: heic.issues().to_vec(),
            halted,
            pending: Vec::new(),
            exif_seen: 0,
            parsed: 0,
            unread: 0,
            unread_boxes: 0,
        }
    }

    /// The one place an extraction issue is recorded: nothing after a halt,
    /// and the issue that would pass [`MAX_HEIC_ISSUES`] becomes one
    /// `TooManyIssues`.
    fn record(&mut self, error: Error, offset: usize) {
        if self.halted {
            return;
        }
        if self.issues.len() >= MAX_HEIC_ISSUES {
            self.issues.push(HeicIssue::new(
                Error::TooManyIssues {
                    limit: MAX_HEIC_ISSUES,
                },
                offset,
            ));
            self.halted = true;
            return;
        }
        self.issues.push(HeicIssue::new(error, offset));
    }

    /// Decide every item. The joins run in two passes (DEC-026 "Budget"):
    /// every item that is Exif first, in the reporting order, then the
    /// XMP-only items, so an XMP decoy cannot use up the budget before an Exif
    /// item. The issues are kept per item and recorded in the reporting order.
    fn run(&mut self, heic: &Heic<'a>, scratch: &mut Vec<u8>) {
        let mut slots: Vec<Slot<'_, 'a>> = Vec::new();
        for (index, meta) in heic.metas().iter().enumerate() {
            // Index the `meta`'s items and locations by ID once, so resolving
            // every item is linear in the items and locations, not quadratic.
            let items = meta.items();
            let mut by_id: Vec<(u32, usize)> = items
                .iter()
                .enumerate()
                .map(|(i, info)| (info.item_id(), i))
                .collect();
            // Sorted by (ID, position): each ID's `infe` boxes stay in file order.
            by_id.sort_unstable();
            // The last `iloc` entry of an ID wins: the greatest position.
            let mut locs: Vec<(u32, usize)> = meta
                .locations()
                .iter()
                .enumerate()
                .map(|(i, l)| (l.item_id(), i))
                .collect();
            locs.sort_unstable();
            let mut from = 0;
            while let Some(&(id, _)) = by_id.get(from) {
                let run = by_id
                    .get(from..)
                    .map_or(0, |r| r.partition_point(|&(i, _)| i == id));
                let infos: Vec<&ItemInfo<'a>> = by_id
                    .get(from..from.saturating_add(run))
                    .unwrap_or(&[])
                    .iter()
                    .filter_map(|&(_, i)| items.get(i))
                    .collect();
                let after = locs.partition_point(|&(l, _)| l <= id);
                let loc = after
                    .checked_sub(1)
                    .and_then(|p| locs.get(p))
                    .filter(|&&(l, _)| l == id)
                    .and_then(|&(_, i)| meta.locations().get(i));
                slots.push(Slot::Item(Box::new(Self::work(
                    heic, index, id, infos, loc,
                ))));
                from = from.saturating_add(run.max(1));
            }
            slots.push(Slot::Icc(index));
        }
        for exif_pass in [true, false] {
            for slot in slots.iter_mut() {
                let Slot::Item(w) = slot else { continue };
                if w.is_exif == exif_pass && (w.is_exif || w.xmp.is_some()) {
                    self.item(heic, &mut *w, scratch);
                }
            }
        }
        for slot in slots {
            match slot {
                Slot::Item(w) => {
                    let w = *w;
                    self.unread = self.unread.saturating_add(usize::from(w.unread));
                    for (e, at) in w.issues {
                        self.record(e, at);
                    }
                    if let (Some(info), Some(at)) = (w.xmp, w.joined.clone()) {
                        self.pending.push(Pending::Xmp {
                            meta: w.meta,
                            item_id: w.id,
                            at,
                            encoding: info.content_encoding().filter(|e| !e.is_empty()),
                        });
                    }
                    if let Some(at) = w.exif {
                        self.pending.push(Pending::Exif {
                            meta: w.meta,
                            item_id: w.id,
                            at,
                        });
                    }
                }
                Slot::Icc(index) => {
                    if let Some(meta) = heic.metas().get(index) {
                        self.icc(heic, index, meta);
                    }
                }
            }
        }
        self.outside(heic);
    }

    /// The boxes outside the items, in file order, after every item (so the
    /// block cap is spent on items first, then on these in order).
    fn outside(&mut self, heic: &Heic<'a>) {
        for o in heic.outside() {
            match *o {
                Outside::Tiff {
                    offset,
                    box_type,
                    data_at,
                    data,
                } => {
                    if self.parsed < MAX_HEIC_EXIF_BLOCKS {
                        if Container::parse(data).is_ok() {
                            self.parsed = self.parsed.saturating_add(1);
                        }
                        self.pending.push(Pending::BoxExif {
                            offset,
                            box_type,
                            data_at,
                            data,
                        });
                    } else {
                        // Refused by the cap, as an item is; there is no item ID.
                        self.unread = self.unread.saturating_add(1);
                        self.record(
                            Error::TooManyExifBlocks {
                                item_id: 0,
                                cap: MAX_HEIC_EXIF_BLOCKS,
                            },
                            offset,
                        );
                    }
                }
                Outside::Xmp {
                    offset,
                    box_type,
                    data,
                } => self.pending.push(Pending::BoxXmp {
                    offset,
                    box_type,
                    data,
                }),
                Outside::Jumbf { offset, data } => {
                    self.pending.push(Pending::BoxJumbf { offset, data });
                }
                Outside::Unread { box_type, offset } => {
                    // Counted whether or not the issue is recorded.
                    self.unread_boxes = self.unread_boxes.saturating_add(1);
                    self.record(Error::UnreadMetadataBox { box_type, offset }, offset);
                }
            }
        }
    }

    fn work<'h>(
        heic: &'h Heic<'a>,
        index: usize,
        id: u32,
        infos: Vec<&'h ItemInfo<'a>>,
        loc: Option<&'h super::ItemLocation>,
    ) -> Work<'h, 'a> {
        let is_exif = infos.iter().any(|i| i.item_type() == Some(*b"Exif"));
        // XMP: the content type exactly, and an item type `mime` or an `infe`
        // of version 0 or 1 (which has no item type).
        let xmp = infos
            .iter()
            .rev()
            .find(|i| {
                (i.item_type() == Some(*b"mime") || i.infe_version() < 2)
                    && i.content_type() == Some(&b"application/rdf+xml"[..])
            })
            .copied();
        let at = loc
            .map(|l| l.entry_offset())
            .or_else(|| {
                infos
                    .first()
                    .and_then(|i| heic.boxes().get(i.box_index()))
                    .map(|b| b.offset())
            })
            .unwrap_or(0);
        Work {
            meta: index,
            id,
            infos,
            loc,
            at,
            is_exif,
            xmp,
            issues: Vec::new(),
            unread: false,
            joined: None,
            exif: None,
        }
    }

    /// Every `colr` among the `ipco` children with a profile.
    fn icc(&mut self, heic: &Heic<'a>, index: usize, meta: &Meta<'a>) {
        for &bi in meta.properties() {
            let Some(b) = heic.boxes().get(bi) else {
                continue;
            };
            if b.box_type() != *b"colr" {
                continue;
            }
            let payload = b.payload();
            let colour_type = match payload.get(..4) {
                Some([a, b, c, d]) => [*a, *b, *c, *d],
                _ => continue,
            };
            if colour_type != *b"prof" && colour_type != *b"rICC" {
                continue;
            }
            let body = payload.get(4..).unwrap_or(&[]);
            if body.is_empty() {
                continue;
            }
            self.pending.push(Pending::Icc(HeicRegion::Icc {
                meta: index,
                offset: b.offset(),
                colour_type,
                data: body,
            }));
        }
    }

    fn item(&mut self, heic: &Heic<'a>, w: &mut Work<'_, 'a>, scratch: &mut Vec<u8>) {
        let id = w.id;
        let at = w.at;
        // Every Exif item after the first costs ExtraExif, or, once 16 blocks
        // have parsed, TooManyExifBlocks (the item is not resolved).
        let mut want_exif = false;
        if w.is_exif {
            want_exif = self.parsed < MAX_HEIC_EXIF_BLOCKS;
            // Refused by the cap: counted whether or not the issue below is
            // recorded (the issue list can be full, or the walk halted).
            w.unread = !want_exif;
            if self.exif_seen > 0 {
                let error = if want_exif {
                    Error::ExtraExif { at }
                } else {
                    Error::TooManyExifBlocks {
                        item_id: id,
                        cap: MAX_HEIC_EXIF_BLOCKS,
                    }
                };
                w.issues.push((error, at));
            }
            self.exif_seen = self.exif_seen.saturating_add(1);
        }
        if !want_exif && w.xmp.is_none() {
            return;
        }
        let Some(joined) = self.join(w, heic, scratch) else {
            return;
        };
        let bytes_len = match &joined {
            Where::Input(r) | Where::Scratch(r) => r.len(),
        };
        w.joined = Some(joined.clone());
        if !want_exif {
            return;
        }
        let bytes = joined.bytes(self.data, scratch);
        let skip = if bytes.starts_with(b"Exif\0\0") {
            w.issues
                .push((Error::MissingExifOffset { item_id: id }, at));
            Some(6)
        } else if is_tiff_header(bytes) {
            w.issues
                .push((Error::MissingExifOffset { item_id: id }, at));
            Some(0)
        } else {
            let offset = match bytes.get(..4) {
                Some([a, b, c, d]) => Some(u32::from_be_bytes([*a, *b, *c, *d])),
                _ => None,
            };
            let target = offset.and_then(|o| usize::try_from(o).ok()?.checked_add(4));
            match (offset, target) {
                (Some(_), Some(t)) if t <= bytes_len => Some(t),
                _ => {
                    w.issues.push((
                        Error::ExifOffsetOutOfRange {
                            item_id: id,
                            offset: offset.unwrap_or(0),
                            len: bytes_len,
                        },
                        at,
                    ));
                    None
                }
            }
        };
        if let Some(skip) = skip {
            let tiff = joined.skip(skip);
            // Only a block whose TIFF parsed counts toward the cap.
            if Container::parse(tiff.bytes(self.data, scratch)).is_ok() {
                self.parsed = self.parsed.saturating_add(1);
            }
            w.exif = Some(tiff);
        }
    }

    /// Where an item's joined bytes are, or `None` after noting why not (in
    /// the item's issues).
    fn join(
        &mut self,
        w: &mut Work<'_, 'a>,
        heic: &Heic<'a>,
        scratch: &mut Vec<u8>,
    ) -> Option<Where> {
        let (id, at, loc) = (w.id, w.at, w.loc);
        let meta = heic.metas().get(w.meta)?;
        let infos = &w.infos;
        if let Some(l) = loc {
            if l.construction_method() > 1 {
                w.issues.push((
                    Error::UnsupportedItemLocation {
                        item_id: id,
                        construction_method: l.construction_method(),
                        data_reference_index: l.data_reference_index(),
                    },
                    at,
                ));
                return None;
            }
        }
        let protection = infos.last().map_or(0, |i| i.protection_index());
        if protection != 0 {
            w.issues.push((
                Error::ProtectedItem {
                    item_id: id,
                    protection_index: protection,
                },
                at,
            ));
            return None;
        }
        if let Some(l) = loc {
            if l.data_reference_index() != 0 {
                w.issues.push((
                    Error::UnsupportedItemLocation {
                        item_id: id,
                        construction_method: l.construction_method(),
                        data_reference_index: l.data_reference_index(),
                    },
                    at,
                ));
                return None;
            }
        }
        let Some(l) = loc.filter(|l| !l.extents().is_empty()) else {
            w.issues.push((Error::NoItemExtents { item_id: id }, at));
            return None;
        };

        // The source: the whole input, or the `meta`'s `idat` payload.
        let (src, src_at): (&[u8], Option<usize>) = if l.construction_method() == 0 {
            (self.data, Some(0))
        } else {
            let idat = meta.idat().unwrap_or(&[]);
            let at_in = heic
                .boxes()
                .iter()
                .find(|b| b.box_type() == *b"idat" && core::ptr::eq(b.payload(), idat))
                .map(|b| b.offset().saturating_add(b.header_len()));
            (idat, at_in)
        };
        let mut pieces: Vec<Range<usize>> = Vec::new();
        for e in l.extents() {
            let Some(start) = e.absolute().and_then(|s| usize::try_from(s).ok()) else {
                continue;
            };
            if start >= src.len() {
                continue;
            }
            let len = usize::try_from(e.length).unwrap_or(usize::MAX);
            let end = start.saturating_add(len).min(src.len());
            if end > start {
                pieces.push(start..end);
            }
        }
        let (Some(first), Some(last)) = (pieces.first(), pieces.last()) else {
            w.issues.push((Error::EmptyItem { item_id: id }, at));
            return None;
        };
        let end_to_end = pieces
            .iter()
            .zip(pieces.iter().skip(1))
            .all(|(a, b)| a.end == b.start);
        if end_to_end {
            let base = src_at.unwrap_or(0);
            return Some(Where::Input(
                base.saturating_add(first.start)..base.saturating_add(last.end),
            ));
        }
        if !self.can_join {
            // Refused under `read`: counted whether or not the issue below
            // is recorded (DEC-026). The flag is one per item, so an item
            // the block cap also refused still counts once.
            w.unread = true;
            w.issues.push((
                Error::FragmentedItem {
                    item_id: id,
                    pieces: pieces.len(),
                },
                at,
            ));
            return None;
        }
        let needed: u64 = pieces
            .iter()
            .fold(0u64, |n, p| n.saturating_add(p.len() as u64));
        let budget = (self.data.len() as u64).saturating_sub(scratch.len() as u64);
        if needed > budget {
            w.unread = true;
            w.issues.push((
                Error::ItemTooLarge {
                    item_id: id,
                    needed,
                    budget,
                },
                at,
            ));
            return None;
        }
        let start = scratch.len();
        for p in &pieces {
            scratch.extend_from_slice(src.get(p.clone()).unwrap_or(&[]));
        }
        Some(Where::Scratch(start..scratch.len()))
    }

    fn finish(self, heic: Heic<'a>, scratch: &'a [u8]) -> HeicMetadata<'a> {
        let mut exif_blocks = Vec::new();
        let mut regions = Vec::new();
        // File order: stable, so what shares a `meta` keeps its reporting order.
        let mut pending: Vec<(usize, Pending<'a>)> = self
            .pending
            .into_iter()
            .map(|p| (p.position(&heic), p))
            .collect();
        pending.sort_by_key(|(at, _)| *at);
        for (_, p) in pending {
            match p {
                Pending::Exif { meta, item_id, at } => {
                    let tiff = at.bytes(self.data, scratch);
                    let (tiff_at, joined) = match &at {
                        Where::Input(r) => (Some(r.start), false),
                        Where::Scratch(_) => (None, true),
                    };
                    exif_blocks.push(HeicExifBlock {
                        source: HeicSource::Item { meta, item_id },
                        tiff,
                        tiff_at,
                        joined,
                        container: Container::parse(tiff),
                    });
                }
                Pending::Xmp {
                    meta,
                    item_id,
                    at,
                    encoding,
                } => regions.push(HeicRegion::Xmp {
                    meta,
                    item_id,
                    data: at.bytes(self.data, scratch),
                    encoding,
                    joined: matches!(at, Where::Scratch(_)),
                }),
                Pending::Icc(r) => regions.push(r),
                Pending::BoxExif {
                    offset,
                    box_type,
                    data_at,
                    data,
                } => exif_blocks.push(HeicExifBlock {
                    source: HeicSource::Box { offset, box_type },
                    tiff: data,
                    tiff_at: Some(data_at),
                    joined: false,
                    container: Container::parse(data),
                }),
                Pending::BoxXmp {
                    offset,
                    box_type,
                    data,
                } => regions.push(HeicRegion::XmpBox {
                    offset,
                    box_type,
                    data,
                }),
                Pending::BoxJumbf { offset, data } => {
                    regions.push(HeicRegion::Jumbf { offset, data });
                }
            }
        }
        HeicMetadata {
            heic,
            exif_blocks,
            regions,
            heic_issues: self.issues,
            unread: self.unread,
            unread_boxes: self.unread_boxes,
        }
    }
}
