//! Exif blocks and located XMP and ICC regions from a HEIC file (SPEC-061,
//! DEC-026).
//!
//! RED STUB: [`read`] and [`read_with`] return the walk with no blocks, no
//! regions and no extraction issues.

use crate::error::Error;
use crate::tiff::{Container, ParseIssue};

use super::{Heic, HeicIssue};

/// Most `Exif` items read from one HEIC file. Further ones still cost an
/// [`Error::ExtraExif`] issue but get no [`HeicExifBlock`] (bounded work).
pub const MAX_HEIC_EXIF_BLOCKS: usize = 16;

/// One `Exif` item's TIFF data, handed to the tolerant TIFF engine.
///
/// Every offset inside [`HeicExifBlock::container`] (IFD offsets, issue
/// offsets) is relative to the start of [`HeicExifBlock::tiff`].
#[derive(Debug, Clone)]
pub struct HeicExifBlock<'a> {
    meta: usize,
    item_id: u32,
    tiff: &'a [u8],
    tiff_at: Option<usize>,
    joined: bool,
    container: Result<Container<'a>, Error>,
}

impl<'a> HeicExifBlock<'a> {
    /// Index into [`Heic::metas`] of the `meta` the item is in.
    pub fn meta(&self) -> usize {
        self.meta
    }

    /// The item ID.
    pub fn item_id(&self) -> u32 {
        self.item_id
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
    /// A `mime` item of content type `application/rdf+xml`: an XMP packet.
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
    /// Index into [`Heic::metas`].
    pub fn meta(&self) -> usize {
        match *self {
            HeicRegion::Xmp { meta, .. } | HeicRegion::Icc { meta, .. } => meta,
        }
    }

    /// The located bytes.
    pub fn data(&self) -> &'a [u8] {
        match *self {
            HeicRegion::Xmp { data, .. } | HeicRegion::Icc { data, .. } => data,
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
}

impl<'a> HeicMetadata<'a> {
    /// The walk.
    pub fn heic(&self) -> &Heic<'a> {
        &self.heic
    }

    /// One block per `Exif` item read, in `meta` then item-ID order.
    pub fn exif_blocks(&self) -> &[HeicExifBlock<'a>] {
        &self.exif_blocks
    }

    /// The primary Exif: the first block whose TIFF parsed.
    pub fn exif(&self) -> Option<&Container<'a>> {
        self.exif_blocks.iter().find_map(|b| b.container().ok())
    }

    /// The located regions: per `meta`, the XMP items in ID order, then the
    /// ICC profiles in box order.
    pub fn regions(&self) -> &[HeicRegion<'a>] {
        &self.regions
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
    Ok(stub(heic))
}

/// Like [`read`], but a split item is joined into `scratch` and read.
pub fn read_with<'a>(data: &'a [u8], scratch: &'a mut Vec<u8>) -> Result<HeicMetadata<'a>, Error> {
    scratch.clear();
    let heic = Heic::parse(data)?;
    Ok(stub(heic))
}

fn stub(heic: Heic<'_>) -> HeicMetadata<'_> {
    HeicMetadata {
        heic_issues: heic.issues().to_vec(),
        heic,
        exif_blocks: Vec::new(),
        regions: Vec::new(),
    }
}
