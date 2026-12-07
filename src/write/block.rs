//! The relocatable Exif block (SPEC-025, DEC-014, DEC-015).
//!
//! [`exif_block`] reads a TIFF-structured source and plans a block holding the
//! source's Exif IFD, that IFD's Interop IFD and the GPS IFD, rebuilt in the
//! source's byte order or, when [`BlockOptions::with_byte_order`] asks, in the
//! other one (SPEC-041, DEC-014's amendment of 2026-11-28). The plan reports the block's length (which does not
//! depend on where the block will sit), the two IFD positions relative to the
//! block, and every entry it left out. [`ExifBlock::write`] then produces
//! exactly those bytes for a caller-given even base, with final offsets, after
//! reading them back through the crate's own walk (DEC-015).
//!
//! Provenance (DEC-003, class 1): net-new code written from DEC-014 and
//! DEC-015 over this crate's own reader. No ExifTool source is read.

use core::fmt;
use std::borrow::Cow;
use std::collections::BTreeSet;

use crate::audit::{categorize, Category};
use crate::error::Error;
use crate::policy::{StripPolicy, StripSpec};
use crate::reader::ByteOrder;
use crate::tiff::types::{type_size, TYPE_ASCII, TYPE_IFD, TYPE_LONG, TYPE_UNDEFINED};
use crate::tiff::{Container, Entry, Ifd, IfdKind, Link};

use super::exif::{
    EXIFTOOL_BLOB_CARRIER_TAGS, EXIFTOOL_SUBDIRECTORY_TAGS, OFFSET_TAGS, POINTER_TAGS,
};

/// The default budget for a block, and for the scratch image its self-check
/// reads back (DEC-015 clarification): 16 MiB.
pub const DEFAULT_MAX_BLOCK_LEN: u32 = 1 << 24;

/// Options for [`exif_block`].
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockOptions {
    max_len: u32,
    byte_order: Option<ByteOrder>,
    policy: Option<StripPolicy>,
}

impl Default for BlockOptions {
    fn default() -> Self {
        BlockOptions {
            max_len: DEFAULT_MAX_BLOCK_LEN,
            byte_order: None,
            policy: None,
        }
    }
}

impl BlockOptions {
    /// The default options: a budget of [`DEFAULT_MAX_BLOCK_LEN`].
    pub fn new() -> Self {
        BlockOptions::default()
    }

    /// Set the budget in bytes. It bounds the block, and `base + len + 34` for
    /// the self-check's scratch image (DEC-015 clarification).
    #[must_use]
    pub fn with_max_len(mut self, max_len: u32) -> Self {
        self.max_len = max_len;
        self
    }

    /// The budget in bytes.
    pub fn max_len(&self) -> u32 {
        self.max_len
    }

    /// The block's byte order, whatever the source's (DEC-014 amendment of
    /// 2026-11-28, item 1). Unset, the block is in the source's order, byte for
    /// byte what SPEC-025 builds. Set to the other order, every kept entry is
    /// converted by its declared type and the entries whose meaning a
    /// conversion cannot keep are left out as [`OmitReason::ByteOrder`].
    #[must_use]
    pub fn with_byte_order(mut self, order: ByteOrder) -> Self {
        self.byte_order = Some(order);
        self
    }

    /// The byte order asked for, or `None` when the source's is kept.
    pub fn byte_order(&self) -> Option<ByteOrder> {
        self.byte_order
    }

    /// Apply a strip policy (DEC-009) while building (DEC-014 amendment of
    /// 2026-12-02, SPEC-027): every entry the block would keep whose DEC-008
    /// category the policy holds is left out and reported as
    /// [`OmitReason::Policy`]. Unset (the default), or `Custom` of the empty
    /// set, the block is exactly what it is without this call.
    ///
    /// - **The lookup.** The category is [`categorize`](crate::audit::categorize)
    ///   for the entry's IFD: by tag id in the Exif IFD, always `Gps` in the GPS
    ///   IFD, and **IFD0's lookup in the Interop IFD** (the one the TIFF strip
    ///   uses): ExifTool reads a serial number, a date or a UserComment in the
    ///   Interop IFD by its Exif name, so keeping one would export what the policy
    ///   was chosen to remove.
    /// - **GPS goes whole.** Under a set holding `Gps` the GPS IFD is not
    ///   written, whatever it holds, and [`ExifBlock::gps_position`] is `None`.
    ///   Every source GPS entry is still reported. A GPS-only source then gives an
    ///   empty block ([`ExifBlock::is_empty`]), which the caller passes on as no
    ///   block. An Exif or Interop IFD the policy empties is still written, with
    ///   no entries (and 0xA005 kept), as the strip leaves an emptied IFD.
    /// - **A policy reaches only the block.** IFD0 is never in it: Make, Model,
    ///   Artist, Copyright, DateTime, Software and the DNG identity tags are the
    ///   caller's to filter (question `exif-block-ifd0-identity-tags`).
    /// - **Entries with no category are kept** under every preset, `All` and
    ///   `Everything` included (ExposureTime, say): DEC-009 leaves inventory-only
    ///   entries to the writer, and a caller who wants no Exif passes no block.
    ///   This differs from the JPEG strip, which removes the whole Exif segment
    ///   when a policy holds all ten Exif categories.
    /// - **May-hold is not reported.** A block-category entry the policy keeps (XMP
    ///   in the Exif IFD under `Gps`, say) is not reported as possibly holding
    ///   GPS; run [`audit::preview`](crate::audit::preview) on the source for
    ///   that.
    /// - **A policy never changes a refusal.** A would-be-`Policy` entry's value
    ///   is read first, so an unreadable value still refuses
    ///   ([`UnbuildableReason::UnreadableValue`]), and every other refusal is
    ///   the same with or without a policy.
    #[must_use]
    pub fn with_policy(mut self, policy: StripPolicy) -> Self {
        self.policy = Some(policy);
        self
    }

    /// The policy asked for, or `None` (the default).
    pub fn policy(&self) -> Option<StripPolicy> {
        self.policy
    }
}

/// Which IFD of the block an entry belongs to.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockIfd {
    /// The Exif IFD (0x8769 from IFD0).
    Exif,
    /// The Interoperability IFD (0xA005 from the Exif IFD).
    Interop,
    /// The GPS IFD (0x8825 from IFD0).
    Gps,
}

/// Why an entry was left out of the block (DEC-014 amendment, items 2 to 4).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OmitReason {
    /// 0x927C MakerNote, or 0xEA1D OffsetSchema (which only describes one).
    MakerNote,
    /// The entry carries an offset the builder does not rewrite.
    OffsetCarrying,
    /// A field type the walk cannot size.
    UnknownType,
    /// The entry's meaning depends on the byte order and no measured
    /// conversion keeps it (DEC-014 amendment of 2026-11-28, item 3). Only
    /// when the block's order differs from the source's.
    ByteOrder,
    /// The strip policy ([`BlockOptions::with_policy`]) removes the entry's
    /// category. Always the last reason: an entry another reason takes keeps
    /// that reason, so the other omissions are the same with or without a
    /// policy.
    Policy {
        /// The category, by the policy's lookup for the entry's IFD.
        category: Category,
    },
}

/// One entry the block leaves out.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Omission {
    ifd: BlockIfd,
    tag: u16,
    field_type: u16,
    reason: OmitReason,
}

impl Omission {
    /// The IFD the entry was in.
    pub fn ifd(&self) -> BlockIfd {
        self.ifd
    }

    /// The tag number.
    pub fn tag(&self) -> u16 {
        self.tag
    }

    /// The field type the source declared.
    pub fn field_type(&self) -> u16 {
        self.field_type
    }

    /// Why it was left out.
    pub fn reason(&self) -> OmitReason {
        self.reason
    }
}

/// Why the source cannot be built into a block (DEC-014 amendment item 4).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnbuildableReason {
    /// The walk was halted by a budget (`TooManyIfds` or `TooManyEntries`): a
    /// halt can hide an IFD.
    WalkHalted,
    /// An issue was raised following 0x8769 or 0x8825 from IFD0, or 0xA005
    /// from the Exif IFD.
    BrokenPointer {
        /// The pointer tag.
        tag: u16,
    },
    /// IFD0 holds 0x8769 or 0x8825 twice, or the Exif IFD holds 0xA005 twice.
    DuplicatePointer {
        /// The pointer tag.
        tag: u16,
    },
    /// One of the three IFDs holds a tag twice.
    DuplicateTag {
        /// The IFD.
        ifd: BlockIfd,
        /// The tag.
        tag: u16,
    },
    /// A kept entry's value cannot be read from the source.
    UnreadableValue {
        /// The IFD.
        ifd: BlockIfd,
        /// The tag.
        tag: u16,
    },
}

/// The self-check that failed (DEC-015 clarification).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockCheck {
    /// The scratch image did not parse clean.
    Parse,
    /// An IFD is not where the plan says.
    Positions,
    /// An entry differs from the plan's.
    Entries,
    /// The omissions do not account for exactly what the block lacks.
    Omissions,
    /// The block's length, or a value's place, is not the plan's.
    Length,
    /// The block does not match the strip policy.
    Policy,
}

/// Why no block was returned.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockError {
    /// The source did not parse: a bad header, BigTIFF, an unreadable IFD0.
    Source(Error),
    /// The source parses but cannot be built into a block.
    Unbuildable {
        /// Why.
        reason: UnbuildableReason,
    },
    /// The block, or `base + block + 34` for the self-check, exceeds the
    /// budget.
    OverBudget {
        /// The bytes needed.
        needed: u64,
        /// The budget.
        budget: u32,
    },
    /// The base is odd, lies inside the TIFF header, or `base + len` does not
    /// fit a `u32`.
    BadBase {
        /// The base given.
        base: u32,
    },
    /// `write_into` was given a slice of the wrong length.
    BufferLength {
        /// The block's length.
        expected: u32,
        /// The slice's length.
        got: usize,
    },
    /// The bytes failed their own readback: the plan and the check disagree.
    VerifyFailed {
        /// The check that failed.
        check: BlockCheck,
    },
}

impl fmt::Display for BlockIfd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            BlockIfd::Exif => "Exif IFD",
            BlockIfd::Interop => "Interop IFD",
            BlockIfd::Gps => "GPS IFD",
        })
    }
}

impl fmt::Display for OmitReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OmitReason::MakerNote => f.write_str("a MakerNote, which is never moved"),
            OmitReason::OffsetCarrying => {
                f.write_str("it carries an offset the block does not rewrite")
            }
            OmitReason::UnknownType => f.write_str("its field type cannot be sized"),
            OmitReason::ByteOrder => f.write_str("its contents depend on the byte order"),
            OmitReason::Policy { category } => {
                write!(
                    f,
                    "the strip policy removes its category ({})",
                    category.name()
                )
            }
        }
    }
}

impl fmt::Display for Omission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} tag {:#06x} (type {}) left out: {}",
            self.ifd, self.tag, self.field_type, self.reason
        )
    }
}

impl fmt::Display for UnbuildableReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnbuildableReason::WalkHalted => write!(f, "the walk was halted by a budget"),
            UnbuildableReason::BrokenPointer { tag } => {
                write!(f, "the pointer {tag:#06x} could not be followed")
            }
            UnbuildableReason::DuplicatePointer { tag } => {
                write!(f, "the pointer {tag:#06x} appears twice")
            }
            UnbuildableReason::DuplicateTag { ifd, tag } => {
                write!(f, "the {ifd} holds tag {tag:#06x} twice")
            }
            UnbuildableReason::UnreadableValue { ifd, tag } => {
                write!(f, "the value of tag {tag:#06x} in the {ifd} cannot be read")
            }
        }
    }
}

impl fmt::Display for BlockCheck {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            BlockCheck::Parse => "parse",
            BlockCheck::Positions => "positions",
            BlockCheck::Entries => "entries",
            BlockCheck::Omissions => "omissions",
            BlockCheck::Length => "length",
            BlockCheck::Policy => "policy",
        })
    }
}

impl fmt::Display for BlockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BlockError::Source(error) => write!(f, "the source is not readable: {error}"),
            BlockError::Unbuildable { reason } => {
                write!(f, "the source cannot be built into a block: {reason}")
            }
            BlockError::OverBudget { needed, budget } => {
                write!(f, "{needed} bytes are needed, over the budget of {budget}")
            }
            BlockError::BadBase { base } => write!(f, "the base {base} is not usable"),
            BlockError::BufferLength { expected, got } => {
                write!(
                    f,
                    "the output slice holds {got} bytes, the block {expected}"
                )
            }
            BlockError::VerifyFailed { check } => {
                write!(f, "the block failed its own readback ({check})")
            }
        }
    }
}

impl std::error::Error for BlockError {}

// ─────────────────────────────────────────────────────────────────────────────
// The omission table (DEC-014 amendment items 2 to 4)
// ─────────────────────────────────────────────────────────────────────────────

/// The Exif IFD's pointer to the Interop IFD: the one pointer the block keeps,
/// rewritten to the Interop IFD's final offset.
const TAG_INTEROP_POINTER: u16 = 0xA005;
/// IFD0's pointers to the Exif and GPS IFDs.
const TAG_EXIF_POINTER: u16 = 0x8769;
const TAG_GPS_POINTER: u16 = 0x8825;

/// 0x927C MakerNote and 0xEA1D OffsetSchema (which only describes a
/// MakerNote's offsets): never moved (DEC-014 item 4).
const MAKERNOTE_TAGS: [u16; 2] = [0x927C, 0xEA1D];

/// The four offset tags the ExifTool 13.55 writer sweep refused with
/// `No size tag for ...` that [`OFFSET_TAGS`] (the strip's list) does not hold
/// in its offset column: 0x8781 and 0xA010 (offsets into the Exif and Interop
/// IFDs) and 0xBCC0 and 0xBCC2 (DNG-style offsets). DEC-014's amendment of
/// 2026-11-27, item 3. They are kept here, not added to `OFFSET_TAGS`, because
/// that would change what the strip protects (question
/// `strip-offset-tags-incomplete`).
const MEASURED_EXTRA_OFFSET_TAGS: [u16; 4] = [0x8781, 0xA010, 0xBCC0, 0xBCC2];

/// The scratch image's tail past the block: IFD0 with two pointer entries is
/// 2 + 24 + 4 = 30 bytes; 34 is the bound DEC-015's clarification states.
const SCRATCH_TAIL: u64 = 34;

/// The TIFF header the scratch image starts with.
const HEADER_LEN: u32 = 8;

/// A set of declared field types: bit `n` is type `n` (types 1 to 12).
type TypeMask = u16;

/// BYTE, ASCII, SBYTE, UNDEFINED (types 1, 2, 6, 7).
const ONE_BYTE: TypeMask = 0b0000_0000_1100_0110;
/// SHORT, LONG, RATIONAL, SSHORT, SLONG, SRATIONAL, FLOAT, DOUBLE (types 3, 4,
/// 5, 8, 9, 10, 11, 12).
const MULTI_BYTE: TypeMask = 0b0001_1111_0011_1000;
/// Types 1 to 12.
const ALL_TYPES: TypeMask = ONE_BYTE | MULTI_BYTE;

/// Whether declared type `ty` is in `mask`.
fn in_mask(mask: TypeMask, ty: u16) -> bool {
    mask.checked_shr(u32::from(ty))
        .is_some_and(|rest| rest & 1 == 1)
}

/// The `ByteOrder` table for the Exif and Interop IFDs (DEC-014 amendment of
/// 2026-11-28, item 3): each row is a tag and the declared types under which
/// ExifTool 13.55 reads it by a format of its own, so a conversion by declared
/// type changes what it reads. Measured by SPEC-041's cross-order sweep; the
/// three last rows (0x8828, 0xA20C, 0xA40B) come from the Exif specification.
/// Revised 2026-11-28 after the sweep compared every ExifTool group: 0x83BB,
/// 0xA101, 0xCD44 and 0xCD47 are multi-byte rows, 0x87AF adds the one-byte
/// types.
const BYTE_ORDER_EXIF: [(u16, TypeMask); 47] = [
    (0x0303, MULTI_BYTE),
    (0x4747, MULTI_BYTE),
    (0x828E, MULTI_BYTE),
    (0x8298, MULTI_BYTE),
    (0x83BB, MULTI_BYTE),
    // Types 1, 2, 6, 7 and 12.
    (0x87AF, ONE_BYTE | 0b0001_0000_0000_0000),
    (0x8828, ALL_TYPES),
    (0x9009, MULTI_BYTE),
    (0x9101, MULTI_BYTE),
    (0x9201, ONE_BYTE),
    // Types 1, 2, 3, 6, 7, 8, 12.
    (0x9204, 0b0001_0001_1100_1110),
    (0x9286, MULTI_BYTE),
    (0x9C9B, MULTI_BYTE),
    (0x9C9C, MULTI_BYTE),
    (0x9C9D, MULTI_BYTE),
    (0x9C9E, MULTI_BYTE),
    (0x9C9F, MULTI_BYTE),
    (0xA101, MULTI_BYTE),
    (0xA20C, ALL_TYPES),
    // Every type but UNDEFINED: item 4 converts CFAPattern as type 7.
    (0xA302, ALL_TYPES & !0b0000_0000_1000_0000),
    (0xA40B, ALL_TYPES),
    (0xA462, ALL_TYPES),
    (0xBC01, MULTI_BYTE),
    (0xC615, MULTI_BYTE),
    (0xC65D, MULTI_BYTE),
    (0xC68B, MULTI_BYTE),
    (0xC68C, MULTI_BYTE),
    (0xC68F, MULTI_BYTE),
    (0xC691, MULTI_BYTE),
    (0xC6D2, MULTI_BYTE),
    (0xC6D3, MULTI_BYTE),
    (0xC6F3, MULTI_BYTE),
    (0xC6F4, MULTI_BYTE),
    (0xC6F6, MULTI_BYTE),
    (0xC6F8, MULTI_BYTE),
    (0xC6FE, MULTI_BYTE),
    (0xC716, MULTI_BYTE),
    (0xC717, MULTI_BYTE),
    (0xC718, MULTI_BYTE),
    (0xC719, MULTI_BYTE),
    (0xC71C, MULTI_BYTE),
    (0xC71D, MULTI_BYTE),
    (0xC7A7, MULTI_BYTE),
    (0xC7AA, MULTI_BYTE),
    (0xCD44, MULTI_BYTE),
    (0xCD47, MULTI_BYTE),
    (0xCD48, MULTI_BYTE),
];

/// The `ByteOrder` table for the GPS IFD: 0x001D GPSDateStamp under every
/// multi-byte type (revised 2026-11-28; it was types 4, 5, 9 to 12).
const BYTE_ORDER_GPS: [(u16, TypeMask); 1] = [(0x001D, MULTI_BYTE)];

/// Whether `(ifd, tag, ty)` is on the `ByteOrder` table.
fn byte_order_sensitive(ifd: BlockIfd, tag: u16, ty: u16) -> bool {
    let rows: &[(u16, TypeMask)] = match ifd {
        BlockIfd::Gps => &BYTE_ORDER_GPS,
        _ => &BYTE_ORDER_EXIF,
    };
    rows.iter()
        .any(|(row, mask)| *row == tag && in_mask(*mask, ty))
}

/// Whether `tag` carries an offset the builder does not rewrite.
fn is_offset_tag(tag: u16) -> bool {
    OFFSET_TAGS.iter().any(|(offset, _)| *offset == tag)
        || MEASURED_EXTRA_OFFSET_TAGS.contains(&tag)
        || POINTER_TAGS.contains(&tag)
        || EXIFTOOL_SUBDIRECTORY_TAGS.contains(&tag)
        || EXIFTOOL_BLOB_CARRIER_TAGS.contains(&tag)
}

/// Why `entry` of `ifd` is left out, or `None` when it is kept. Order: a type
/// the walk cannot size always wins (its value's length is unknown, so it
/// cannot be moved, DEC-014 amendment item 2); then the MakerNote pair; then
/// the offset carriers; then, only when the orders differ, the `ByteOrder`
/// table.
fn classify(
    ifd: BlockIfd,
    entry: &Entry,
    interop_present: bool,
    cross: bool,
) -> Option<OmitReason> {
    let tag = entry.tag();
    if type_size(entry.field_type()).is_none() {
        return Some(OmitReason::UnknownType);
    }
    if MAKERNOTE_TAGS.contains(&tag) {
        return Some(OmitReason::MakerNote);
    }
    if tag == TAG_INTEROP_POINTER && ifd == BlockIfd::Exif {
        // Kept, and rewritten, when there is an Interop IFD to point at. A
        // pointer that leads nowhere (offset 0) would be a dangling number in
        // the block, so it is left out.
        return if interop_present {
            None
        } else {
            Some(OmitReason::OffsetCarrying)
        };
    }
    if is_offset_tag(tag) || entry.field_type() == TYPE_IFD {
        return Some(OmitReason::OffsetCarrying);
    }
    if cross && byte_order_sensitive(ifd, tag, entry.field_type()) {
        return Some(OmitReason::ByteOrder);
    }
    None
}

/// The category a strip policy sees in an entry of `ifd` (DEC-014 amendment of
/// 2026-12-02, item 2): by tag id in the Exif IFD, always `Gps` in the GPS IFD,
/// and in the Interop IFD the tag id's IFD0 category, the lookup the TIFF strip
/// uses to find such entries. The one definition: the plan and the self-check
/// both call it, and `categorize` is the one table (DEC-008, DEC-009).
fn policy_category(ifd: BlockIfd, tag: u16) -> Option<Category> {
    categorize(
        match ifd {
            BlockIfd::Exif => IfdKind::Exif,
            BlockIfd::Gps => IfdKind::Gps,
            _ => IfdKind::Ifd0,
        },
        tag,
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// Conversion into the other byte order (DEC-014 amendment items 2, 4 and 5)
// ─────────────────────────────────────────────────────────────────────────────

/// The bytes a conversion swaps as one unit, by declared type: SHORT and SSHORT
/// 2; LONG, SLONG and FLOAT 4; RATIONAL and SRATIONAL each 4-byte half; DOUBLE
/// 8. Everything else is copied (1).
fn swap_unit(ty: u16) -> usize {
    match ty {
        3 | 8 => 2,
        4 | 5 | 9 | 10 | 11 => 4,
        12 => 8,
        _ => 1,
    }
}

/// CFAPattern (0xA302, UNDEFINED) in the Exif or Interop IFD: its first two
/// 16-bit words are in the file's byte order (item 4).
fn is_cfa_pattern(ifd: BlockIfd, tag: u16, ty: u16) -> bool {
    tag == 0xA302 && ty == TYPE_UNDEFINED && ifd != BlockIfd::Gps
}

/// Where a value may be UNICODE text (item 5): UserComment 0x9286 as a one-byte
/// type in the Exif or Interop IFD; GPSProcessingMethod 0x001B and
/// GPSAreaInformation 0x001C as ASCII or UNDEFINED in the GPS IFD (ExifTool
/// decodes both as text under the code, so a copied ASCII value reads wrong;
/// as BYTE or SBYTE it does not, and those are copied).
fn is_text_place(ifd: BlockIfd, tag: u16, ty: u16) -> bool {
    match ifd {
        BlockIfd::Gps => {
            (tag == 0x001B || tag == 0x001C) && (ty == TYPE_ASCII || ty == TYPE_UNDEFINED)
        }
        _ => tag == 0x9286 && in_mask(ONE_BYTE, ty),
    }
}

/// Whether `bytes` starts with the 8-byte code `UNICODE` followed by 0x00 or
/// 0x20, the two codes ExifTool accepts (item 5).
fn has_unicode_code(bytes: &[u8]) -> bool {
    bytes.get(..7) == Some(b"UNICODE".as_slice()) && matches!(bytes.get(7), Some(0x00 | 0x20))
}

/// The block's payload for an entry of the source, in the other order: swapped
/// by declared type, then the two rules. Borrows when nothing changes.
fn convert<'a>(ifd: BlockIfd, tag: u16, ty: u16, bytes: &'a [u8]) -> Cow<'a, [u8]> {
    let unit = swap_unit(ty);
    let cfa = is_cfa_pattern(ifd, tag, ty) && bytes.len() >= 4;
    let text = is_text_place(ifd, tag, ty) && has_unicode_code(bytes);
    if unit == 1 && !cfa && !text {
        return Cow::Borrowed(bytes);
    }
    let mut out = bytes.to_vec();
    if unit > 1 {
        for chunk in out.chunks_exact_mut(unit) {
            chunk.reverse();
        }
    }
    if cfa {
        if let Some(header) = out.get_mut(..4) {
            for word in header.as_chunks_mut::<2>().0 {
                word.reverse();
            }
        }
    }
    if text {
        if let Some(units) = out.get_mut(8..) {
            for unit in units.as_chunks_mut::<2>().0 {
                unit.reverse();
            }
        }
    }
    #[cfg(test)]
    fault::corrupt_converted(&mut out);
    Cow::Owned(out)
}

// The self-check's value comparison (DEC-014 amendment item 6). It keeps its
// own tables and predicates, none shared with `convert` above, so a wrong
// width or a wrong place in the converter does not also fool the check.

/// The width of one number of a declared type: its element size, a RATIONAL
/// and an SRATIONAL as the two 4-byte halves they are. Never 0.
fn element_width(ty: u16) -> usize {
    match ty {
        5 | 10 => 4,
        _ => type_size(ty)
            .and_then(|n| usize::try_from(n).ok())
            .filter(|n| *n > 0)
            .unwrap_or(1),
    }
}

/// A CFAPattern: UNDEFINED 0xA302 outside the GPS IFD.
fn reads_as_cfa_pattern(ifd: BlockIfd, tag: u16, ty: u16) -> bool {
    matches!(
        (ifd, tag, ty),
        (BlockIfd::Exif | BlockIfd::Interop, 0xA302, 7)
    )
}

/// UNICODE text: a place ExifTool decodes as text and a value that starts with
/// the 8-byte code `UNICODE\0` or `UNICODE `.
fn reads_as_unicode_text(ifd: BlockIfd, tag: u16, ty: u16, bytes: &[u8]) -> bool {
    let place = matches!(
        (ifd, tag, ty),
        (BlockIfd::Exif | BlockIfd::Interop, 0x9286, 1 | 2 | 6 | 7)
            | (BlockIfd::Gps, 0x001B | 0x001C, 2 | 7)
    );
    place
        && matches!(
            bytes.get(..8),
            Some([b'U', b'N', b'I', b'C', b'O', b'D', b'E', 0x00 | 0x20])
        )
}

/// A value's runs: `(bytes, width)`, each run read as numbers of `width` bytes.
/// A CFAPattern's header is two 16-bit words and the rest bytes; UNICODE text
/// is the code's 8 bytes and then 16-bit units; any other value is one run of
/// its type's elements.
fn runs(ifd: BlockIfd, tag: u16, ty: u16, bytes: &[u8]) -> [(&[u8], usize); 2] {
    if reads_as_cfa_pattern(ifd, tag, ty) {
        if let Some((header, rest)) = bytes.split_at_checked(4) {
            return [(header, 2), (rest, 1)];
        }
    }
    if reads_as_unicode_text(ifd, tag, ty, bytes) {
        if let Some((code, text)) = bytes.split_at_checked(8) {
            return [(code, 1), (text, 2)];
        }
    }
    [(bytes, element_width(ty)), (&[], 1)]
}

/// The numbers of `runs`, each whole unit read in `order`, a partial unit at
/// the end of a run byte by byte. Lazy: the value is never copied.
fn numbers<'a>(order: ByteOrder, runs: [(&'a [u8], usize); 2]) -> impl Iterator<Item = u64> + 'a {
    runs.into_iter().flat_map(move |(bytes, width)| {
        let units = bytes.chunks_exact(width.max(1));
        let partial = units.remainder();
        units
            .map(move |unit| match order {
                ByteOrder::Big => unit
                    .iter()
                    .fold(0u64, |n, b| n.wrapping_shl(8) | u64::from(*b)),
                ByteOrder::Little => unit
                    .iter()
                    .rev()
                    .fold(0u64, |n, b| n.wrapping_shl(8) | u64::from(*b)),
            })
            .chain(partial.iter().map(|b| u64::from(*b)))
    })
}

/// Whether the block's value (`block`, read in `block_order`) is the source's
/// value (`source`, read in `source_order`). The two are compared number by
/// number, in step, so the comparison allocates nothing in the value's size:
/// the budget bounds a write's memory, and a 16 MiB value must not need a
/// second copy of it as numbers. It does not call [`convert`].
fn same_value(
    ifd: BlockIfd,
    tag: u16,
    ty: u16,
    block: &[u8],
    block_order: ByteOrder,
    source: &[u8],
    source_order: ByteOrder,
) -> bool {
    numbers(block_order, runs(ifd, tag, ty, block))
        .eq(numbers(source_order, runs(ifd, tag, ty, source)))
}

// ─────────────────────────────────────────────────────────────────────────────
// The plan
// ─────────────────────────────────────────────────────────────────────────────

/// One kept entry. `payload` borrows the source.
#[derive(Debug, Clone)]
struct Kept<'a> {
    tag: u16,
    field_type: u16,
    count: u32,
    /// The value as the source holds it (in the source's order).
    src_payload: &'a [u8],
    /// The value as the block holds it: the source's, borrowed, when the orders
    /// match; converted otherwise (after the budget check).
    payload: Cow<'a, [u8]>,
    /// 0xA005 in the Exif IFD: written as LONG, count 1, holding the Interop
    /// IFD's final offset.
    interop_pointer: bool,
    /// Block-relative offset of an out-of-line value; `None` when inline.
    value_at: Option<u32>,
}

/// One IFD of the block.
#[derive(Debug, Clone)]
struct Table<'a> {
    ifd: BlockIfd,
    /// Block-relative offset of the table.
    at: u32,
    kept: Vec<Kept<'a>>,
    /// `(tag, type)` of every entry the source's IFD held, kept or not: what
    /// the self-check accounts for.
    source: Vec<(u16, u16)>,
}

/// A planned block (DEC-014, DEC-015).
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct ExifBlock<'a> {
    /// The block's order: the target's when one was asked for.
    order: ByteOrder,
    /// The source's order.
    source_order: ByteOrder,
    tables: Vec<Table<'a>>,
    /// Tables the policy left out whole (the GPS IFD under a set holding
    /// `Gps`): never written, kept for the self-check's accounting.
    dropped: Vec<Table<'a>>,
    omissions: Vec<Omission>,
    len: u32,
    exif_position: Option<u32>,
    gps_position: Option<u32>,
    interop_position: Option<u32>,
    max_len: u32,
    /// The policy the plan was made under; the self-check reads it.
    policy: Option<StripPolicy>,
}

fn unbuildable(reason: UnbuildableReason) -> BlockError {
    BlockError::Unbuildable { reason }
}

/// `usize` to `u64`, saturating (a length that does not fit is over any
/// budget).
fn wide(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// Plan the block for `data`, a TIFF-structured source (DEC-014).
///
/// Refuses, with no bytes, when the source does not parse, the walk was halted
/// by a budget, a pointer the block needs cannot be followed or is duplicated,
/// one of the three IFDs holds a tag twice, a kept value cannot be read, or the
/// block exceeds [`BlockOptions::max_len`]. Never allocates a block-sized
/// buffer: the length is computed from the source's entries first.
pub fn exif_block<'a>(data: &'a [u8], options: &BlockOptions) -> Result<ExifBlock<'a>, BlockError> {
    let container = Container::parse(data).map_err(BlockError::Source)?;
    let source_order = container.byte_order();
    let order = options.byte_order().unwrap_or(source_order);
    let cross = order != source_order;
    let ifds = container.ifds();

    // A halt can hide an IFD: refuse (amendment item 4).
    if container.issues().iter().any(|i| {
        matches!(
            i.error(),
            Error::TooManyIfds { .. } | Error::TooManyEntries { .. }
        )
    }) {
        return Err(unbuildable(UnbuildableReason::WalkHalted));
    }

    // Select by parent, never by kind alone: the walk visits SubIFDs before
    // IFD0's Exif pointer, so the first Exif IFD can be a SubIFD's (DEC-005).
    let child = |kind: IfdKind, parent: usize| {
        ifds.iter()
            .position(|i| i.kind() == kind && i.parent() == Some(parent))
    };
    let exif_idx = child(IfdKind::Exif, 0);
    let gps_idx = child(IfdKind::Gps, 0);
    let interop_idx = exif_idx.and_then(|e| child(IfdKind::Interop, e));

    // An issue following a pointer the block needs.
    for issue in container.issues() {
        let Link::Tag(tag) = issue.link() else {
            continue;
        };
        let from_ifd0 =
            issue.from_ifd() == 0 && (tag == TAG_EXIF_POINTER || tag == TAG_GPS_POINTER);
        let from_exif = tag == TAG_INTEROP_POINTER && Some(issue.from_ifd()) == exif_idx;
        if from_ifd0 || from_exif {
            return Err(unbuildable(UnbuildableReason::BrokenPointer { tag }));
        }
    }

    // The walk takes the first of a duplicate pointer, so check for one.
    let twice = |ifd: Option<&Ifd>, tag: u16| {
        ifd.is_some_and(|i| i.entries().iter().filter(|e| e.tag() == tag).count() > 1)
    };
    for (holder, tag) in [
        (ifds.first(), TAG_EXIF_POINTER),
        (ifds.first(), TAG_GPS_POINTER),
        (exif_idx.and_then(|i| ifds.get(i)), TAG_INTEROP_POINTER),
    ] {
        if twice(holder, tag) {
            return Err(unbuildable(UnbuildableReason::DuplicatePointer { tag }));
        }
    }

    let policy = options.policy().map(StripPolicy::spec);
    let mut tables = Vec::new();
    let mut dropped = Vec::new();
    let mut omissions = Vec::new();
    for (which, idx) in [
        (BlockIfd::Exif, exif_idx),
        (BlockIfd::Interop, interop_idx),
        (BlockIfd::Gps, gps_idx),
    ] {
        let Some(ifd) = idx.and_then(|i| ifds.get(i)) else {
            continue;
        };
        let table = plan_table(
            &container,
            which,
            ifd,
            interop_idx.is_some(),
            cross,
            policy,
            &mut omissions,
        )?;
        // The GPS IFD goes whole under a set holding `Gps` (amendment item 3).
        if which == BlockIfd::Gps && policy.is_some_and(|set| set.contains(Category::Gps)) {
            dropped.push(table);
        } else {
            tables.push(table);
        }
    }

    // Layout (amendment item 7), in u64, before anything block-sized exists.
    let mut cursor: u64 = 0;
    let mut table_at = Vec::with_capacity(tables.len());
    for table in &tables {
        table_at.push(cursor);
        let n = wide(table.kept.len());
        cursor = cursor.saturating_add(n.saturating_mul(12).saturating_add(6));
    }
    let mut value_at: Vec<Vec<Option<u64>>> = Vec::with_capacity(tables.len());
    for table in &tables {
        let mut offsets = Vec::with_capacity(table.kept.len());
        for kept in &table.kept {
            let len = if kept.interop_pointer {
                0
            } else {
                wide(kept.payload.len())
            };
            if len > 4 {
                offsets.push(Some(cursor));
                // Each value starts at an even offset and is padded to one.
                cursor = cursor.saturating_add(len).saturating_add(len & 1);
            } else {
                offsets.push(None);
            }
        }
        value_at.push(offsets);
    }
    if cursor > u64::from(options.max_len()) {
        return Err(BlockError::OverBudget {
            needed: cursor,
            budget: options.max_len(),
        });
    }
    let over = |needed: u64| BlockError::OverBudget {
        needed,
        budget: options.max_len(),
    };
    let len = u32::try_from(cursor).map_err(|_| over(cursor))?;
    for ((table, at), offsets) in tables.iter_mut().zip(&table_at).zip(&value_at) {
        table.at = u32::try_from(*at).map_err(|_| over(*at))?;
        for (kept, off) in table.kept.iter_mut().zip(offsets) {
            kept.value_at = match off {
                Some(o) => Some(u32::try_from(*o).map_err(|_| over(*o))?),
                None => None,
            };
        }
    }
    // The budget has passed: convert the payloads (never more than the block).
    if cross {
        for table in &mut tables {
            let which = table.ifd;
            for kept in &mut table.kept {
                if !kept.interop_pointer {
                    kept.payload = convert(which, kept.tag, kept.field_type, kept.src_payload);
                }
            }
        }
    }
    let position = |which: BlockIfd| tables.iter().find(|t| t.ifd == which).map(|t| t.at);
    let exif_position = position(BlockIfd::Exif);
    let gps_position = position(BlockIfd::Gps);
    let interop_position = position(BlockIfd::Interop);

    Ok(ExifBlock {
        order,
        source_order,
        omissions,
        dropped,
        len,
        exif_position,
        gps_position,
        interop_position,
        max_len: options.max_len(),
        policy: options.policy(),
        tables,
    })
}

/// Plan one IFD of the block: refuse a duplicate tag or an unreadable kept
/// value, classify every entry, keep the rest in ascending tag order.
fn plan_table<'a>(
    container: &Container<'a>,
    which: BlockIfd,
    ifd: &Ifd,
    interop_present: bool,
    cross: bool,
    policy: Option<StripSpec>,
    omissions: &mut Vec<Omission>,
) -> Result<Table<'a>, BlockError> {
    let mut tags: Vec<u16> = ifd.entries().iter().map(Entry::tag).collect();
    tags.sort_unstable();
    for pair in tags.windows(2) {
        if let [a, b] = pair {
            if a == b {
                return Err(unbuildable(UnbuildableReason::DuplicateTag {
                    ifd: which,
                    tag: *a,
                }));
            }
        }
    }

    let mut sorted: Vec<&Entry> = ifd.entries().iter().collect();
    sorted.sort_by_key(|e| e.tag());
    let mut kept = Vec::with_capacity(sorted.len());
    let mut source = Vec::with_capacity(sorted.len());
    for entry in sorted {
        source.push((entry.tag(), entry.field_type()));
        if let Some(reason) = classify(which, entry, interop_present, cross) {
            omissions.push(Omission {
                ifd: which,
                tag: entry.tag(),
                field_type: entry.field_type(),
                reason,
            });
            continue;
        }
        if entry.tag() == TAG_INTEROP_POINTER && which == BlockIfd::Exif {
            kept.push(Kept {
                tag: entry.tag(),
                field_type: TYPE_LONG,
                count: 1,
                src_payload: &[],
                payload: Cow::Borrowed(&[]),
                interop_pointer: true,
                value_at: None,
            });
            continue;
        }
        // Read first, whatever the policy: a policy never changes whether a
        // source builds (amendment of 2026-12-02, item 4).
        let payload = container.payload(entry).map_err(|_| {
            unbuildable(UnbuildableReason::UnreadableValue {
                ifd: which,
                tag: entry.tag(),
            })
        })?;
        // `Policy` is the last reason: only an entry the four others keep.
        if let Some(category) = policy_category(which, entry.tag())
            .filter(|category| policy.is_some_and(|set| set.contains(*category)))
        {
            omissions.push(Omission {
                ifd: which,
                tag: entry.tag(),
                field_type: entry.field_type(),
                reason: OmitReason::Policy { category },
            });
            continue;
        }
        kept.push(Kept {
            tag: entry.tag(),
            field_type: entry.field_type(),
            count: entry.count(),
            src_payload: payload,
            payload: Cow::Borrowed(payload),
            interop_pointer: false,
            value_at: None,
        });
    }
    Ok(Table {
        ifd: which,
        at: 0,
        kept,
        source,
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// Writing
// ─────────────────────────────────────────────────────────────────────────────

fn enc16(order: ByteOrder, v: u16) -> [u8; 2] {
    match order {
        ByteOrder::Little => v.to_le_bytes(),
        ByteOrder::Big => v.to_be_bytes(),
    }
}

fn enc32(order: ByteOrder, v: u32) -> [u8; 4] {
    match order {
        ByteOrder::Little => v.to_le_bytes(),
        ByteOrder::Big => v.to_be_bytes(),
    }
}

/// Copy `bytes` to `out[at..]`; `None` if it does not fit.
fn put(out: &mut [u8], at: usize, bytes: &[u8]) -> Option<()> {
    let end = at.checked_add(bytes.len())?;
    out.get_mut(at..end)?.copy_from_slice(bytes);
    Some(())
}

impl<'a> ExifBlock<'a> {
    /// The block's length in bytes: even, independent of the base, 0 when
    /// nothing is left to write (the source has neither IFD, or a policy left
    /// out the only one it had).
    pub fn len(&self) -> u32 {
        self.len
    }

    /// Whether the block is empty: nothing is left to write.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Block-relative position of the Exif IFD, even; `None` when the source
    /// has none.
    pub fn exif_position(&self) -> Option<u32> {
        self.exif_position
    }

    /// Block-relative position of the GPS IFD, even; `None` when the source
    /// has none, or the policy holds `Gps` (the IFD is then not written).
    pub fn gps_position(&self) -> Option<u32> {
        self.gps_position
    }

    /// The block's byte order: the one [`BlockOptions::with_byte_order`] asked
    /// for, else the source's (DEC-014 amendment of 2026-11-28, item 1).
    pub fn byte_order(&self) -> ByteOrder {
        self.order
    }

    /// The source's byte order, whatever the block's.
    pub fn source_byte_order(&self) -> ByteOrder {
        self.source_order
    }

    /// Every entry left out, in Exif, Interop, GPS order and ascending tag
    /// order.
    pub fn omissions(&self) -> &[Omission] {
        &self.omissions
    }

    /// The block's bytes for `base`: the table and value bytes with every
    /// offset final for a block starting `base` bytes from the TIFF header.
    ///
    /// `base` must be even, at least 8 for a non-empty block, with
    /// `base + len` in a `u32`; `base + len + 34` (the self-check's scratch
    /// image) must fit the budget. An empty block returns no bytes for any even
    /// base. The returned bytes were parsed back and compared with the source
    /// (DEC-015 clarification) before being returned.
    pub fn write(&self, base: u32) -> Result<Vec<u8>, BlockError> {
        self.check_base(base)?;
        if self.is_empty() {
            return Ok(Vec::new());
        }
        self.check_budget(base)?;
        // The budget was checked first: this is the first block-sized buffer.
        let mut out = vec![0u8; usize::try_from(self.len).unwrap_or(0)];
        self.fill_and_verify(base, &mut out)?;
        Ok(out)
    }

    /// Like [`ExifBlock::write`], into `out`, which must be exactly
    /// [`ExifBlock::len`] bytes. Every byte of `out` is overwritten.
    pub fn write_into(&self, base: u32, out: &mut [u8]) -> Result<(), BlockError> {
        self.check_base(base)?;
        if usize::try_from(self.len).ok() != Some(out.len()) {
            return Err(BlockError::BufferLength {
                expected: self.len,
                got: out.len(),
            });
        }
        if self.is_empty() {
            return Ok(());
        }
        self.check_budget(base)?;
        self.fill_and_verify(base, out)
    }

    /// DEC-015 item 2: even, and `base + len` in a `u32`. A non-empty block also
    /// cannot start inside the 8-byte TIFF header.
    fn check_base(&self, base: u32) -> Result<(), BlockError> {
        if base & 1 == 1 {
            return Err(BlockError::BadBase { base });
        }
        if self.is_empty() {
            return Ok(());
        }
        let end = u64::from(base).saturating_add(u64::from(self.len));
        if base < HEADER_LEN || end > u64::from(u32::MAX) {
            return Err(BlockError::BadBase { base });
        }
        Ok(())
    }

    /// DEC-015 clarification: the self-check's scratch image,
    /// `base + len + 34` bytes, counts against the budget.
    fn check_budget(&self, base: u32) -> Result<(), BlockError> {
        let needed = u64::from(base)
            .saturating_add(u64::from(self.len))
            .saturating_add(SCRATCH_TAIL);
        if needed > u64::from(self.max_len) {
            return Err(BlockError::OverBudget {
                needed,
                budget: self.max_len,
            });
        }
        Ok(())
    }

    fn fill_and_verify(&self, base: u32, out: &mut [u8]) -> Result<(), BlockError> {
        self.encode(base, out).ok_or(BlockError::VerifyFailed {
            check: BlockCheck::Length,
        })?;
        #[cfg(test)]
        fault::apply(out);
        check_block(self, base, out).map_err(|check| BlockError::VerifyFailed { check })
    }

    /// Write every table and value into `out` (exactly `len` bytes) for `base`.
    /// `None` only if the plan's own layout does not fit `out`.
    fn encode(&self, base: u32, out: &mut [u8]) -> Option<()> {
        out.fill(0);
        let order = self.order;
        for table in &self.tables {
            let at = usize::try_from(table.at).ok()?;
            put(
                out,
                at,
                &enc16(order, u16::try_from(table.kept.len()).ok()?),
            )?;
            let mut entry_at = at.checked_add(2)?;
            for kept in &table.kept {
                put(out, entry_at, &enc16(order, kept.tag))?;
                put(
                    out,
                    entry_at.checked_add(2)?,
                    &enc16(order, kept.field_type),
                )?;
                put(out, entry_at.checked_add(4)?, &enc32(order, kept.count))?;
                let field_at = entry_at.checked_add(8)?;
                if kept.interop_pointer {
                    let target = base.checked_add(self.interop_position?)?;
                    put(out, field_at, &enc32(order, target))?;
                } else if let Some(value_at) = kept.value_at {
                    put(out, usize::try_from(value_at).ok()?, &kept.payload)?;
                    put(out, field_at, &enc32(order, base.checked_add(value_at)?))?;
                } else {
                    // Inline: the payload, then zeros (`out` was zeroed).
                    put(out, field_at, &kept.payload)?;
                }
                entry_at = entry_at.checked_add(12)?;
            }
            // The table's next-word stays 0 (amendment item 7).
        }
        Some(())
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// The self-check (DEC-013 part 7, DEC-015 clarification)
// ─────────────────────────────────────────────────────────────────────────────

/// Index of the IFD of `kind` whose parent is `parent`.
fn child_of(c: &Container<'_>, kind: IfdKind, parent: usize) -> Option<usize> {
    c.ifds()
        .iter()
        .position(|i| i.kind() == kind && i.parent() == Some(parent))
}

/// The self-check: build the scratch image (an 8-byte header, zeros up to
/// `base`, `block`, then an IFD0 holding 0x8769 and 0x8825 as the placing
/// writer writes them), parse it with [`Container::parse`] and compare it with
/// `plan`. Separate from the writer so a test can feed it a corrupted block.
fn check_block(plan: &ExifBlock<'_>, base: u32, block: &[u8]) -> Result<(), BlockCheck> {
    if usize::try_from(plan.len).ok() != Some(block.len()) {
        return Err(BlockCheck::Length);
    }
    let order = plan.order;
    let cross = order != plan.source_order;
    let base_at = usize::try_from(base).map_err(|_| BlockCheck::Length)?;
    let ifd0_at = base_at.checked_add(block.len()).ok_or(BlockCheck::Length)?;
    let ifd0_word = u32::try_from(ifd0_at).map_err(|_| BlockCheck::Length)?;

    let mut pointers: Vec<(u16, u32)> = Vec::with_capacity(2);
    for (tag, position) in [
        (TAG_EXIF_POINTER, plan.exif_position),
        (TAG_GPS_POINTER, plan.gps_position),
    ] {
        if let Some(position) = position {
            let target = base.checked_add(position).ok_or(BlockCheck::Length)?;
            pointers.push((tag, target));
        }
    }

    let mut image = Vec::with_capacity(ifd0_at.saturating_add(34));
    image.extend_from_slice(match order {
        ByteOrder::Little => b"II\x2A\0",
        ByteOrder::Big => b"MM\0\x2A",
    });
    image.extend_from_slice(&enc32(order, ifd0_word));
    image.resize(base_at, 0);
    image.extend_from_slice(block);
    image.extend_from_slice(&enc16(
        order,
        u16::try_from(pointers.len()).map_err(|_| BlockCheck::Length)?,
    ));
    for (tag, target) in &pointers {
        image.extend_from_slice(&enc16(order, *tag));
        image.extend_from_slice(&enc16(order, TYPE_LONG));
        image.extend_from_slice(&enc32(order, 1));
        image.extend_from_slice(&enc32(order, *target));
    }
    image.extend_from_slice(&enc32(order, 0));

    // Parse: clean, and exactly IFD0 plus the block's IFDs.
    let parsed = Container::parse(&image).map_err(|_| BlockCheck::Parse)?;
    if !parsed.is_clean() {
        return Err(BlockCheck::Parse);
    }
    if parsed.ifds().len() != plan.tables.len().saturating_add(1) {
        return Err(BlockCheck::Positions);
    }

    // Positions: each planned IFD is found, by parent, at its planned offset.
    let exif_idx = child_of(&parsed, IfdKind::Exif, 0);
    let index_of = |which: BlockIfd| match which {
        BlockIfd::Exif => exif_idx,
        BlockIfd::Interop => exif_idx.and_then(|e| child_of(&parsed, IfdKind::Interop, e)),
        BlockIfd::Gps => child_of(&parsed, IfdKind::Gps, 0),
    };
    let mut found = Vec::with_capacity(plan.tables.len());
    for table in &plan.tables {
        let idx = index_of(table.ifd).ok_or(BlockCheck::Positions)?;
        let ifd = parsed.ifds().get(idx).ok_or(BlockCheck::Positions)?;
        let want = base.checked_add(table.at).ok_or(BlockCheck::Positions)?;
        if ifd.offset() != want {
            return Err(BlockCheck::Positions);
        }
        found.push(ifd);
    }

    // Entries: same tag, type, count and payload bytes, next-word 0.
    for (table, ifd) in plan.tables.iter().zip(&found) {
        if ifd.next() != 0 || ifd.entries().len() != table.kept.len() {
            return Err(BlockCheck::Entries);
        }
        for (kept, entry) in table.kept.iter().zip(ifd.entries()) {
            if entry.tag() != kept.tag
                || entry.field_type() != kept.field_type
                || entry.count() != kept.count
            {
                return Err(BlockCheck::Entries);
            }
            let got = parsed.payload(entry).map_err(|_| BlockCheck::Entries)?;
            if kept.interop_pointer {
                let target = base
                    .checked_add(plan.interop_position.ok_or(BlockCheck::Entries)?)
                    .ok_or(BlockCheck::Entries)?;
                if got != enc32(order, target) {
                    return Err(BlockCheck::Entries);
                }
            } else {
                if got != kept.payload.as_ref() {
                    return Err(BlockCheck::Entries);
                }
                // In the other order the bytes differ from the source's by
                // design: compare the values, each decoded in its own order
                // by a decoder that does not call the converter (item 6).
                if cross
                    && !same_value(
                        table.ifd,
                        kept.tag,
                        kept.field_type,
                        got,
                        order,
                        kept.src_payload,
                        plan.source_order,
                    )
                {
                    return Err(BlockCheck::Entries);
                }
            }
        }
        // Slack: the bytes no entry's value covers must be zero. A mismatch is
        // reported as `Entries`, the entry's own bytes being wrong.
        for (i, kept) in table.kept.iter().enumerate() {
            let len = kept.payload.len();
            let range: Option<(usize, usize)> = match kept.value_at {
                // Out of line: the pad byte after an odd-length value.
                Some(value_at) if len % 2 == 1 => {
                    let at = usize::try_from(value_at)
                        .ok()
                        .and_then(|v| v.checked_add(base_at))
                        .and_then(|v| v.checked_add(len))
                        .ok_or(BlockCheck::Entries)?;
                    Some((at, at.saturating_add(1)))
                }
                Some(_) => None,
                // Inline: the value field's bytes past the payload.
                None if !kept.interop_pointer && len < 4 => {
                    let field = usize::try_from(ifd.offset())
                        .ok()
                        .and_then(|o| o.checked_add(i.checked_mul(12)?))
                        .and_then(|o| o.checked_add(10))
                        .ok_or(BlockCheck::Entries)?;
                    Some((field.saturating_add(len), field.saturating_add(4)))
                }
                None => None,
            };
            if let Some((start, end)) = range {
                let bytes = image.get(start..end).ok_or(BlockCheck::Entries)?;
                if bytes.iter().any(|b| *b != 0) {
                    return Err(BlockCheck::Entries);
                }
            }
        }
    }

    // Omissions: what the source held is exactly what the block holds plus
    // what was reported, with nothing in both.
    let mut accounted = 0usize;
    for (table, ifd) in plan.tables.iter().zip(&found) {
        let in_block: BTreeSet<u16> = ifd.entries().iter().map(Entry::tag).collect();
        let omitted: Vec<&Omission> = plan
            .omissions
            .iter()
            .filter(|o| o.ifd == table.ifd)
            .collect();
        accounted = accounted.saturating_add(omitted.len());
        let reported: BTreeSet<u16> = omitted.iter().map(|o| o.tag).collect();
        let source: BTreeSet<u16> = table.source.iter().map(|(tag, _)| *tag).collect();
        let union: BTreeSet<u16> = in_block.union(&reported).copied().collect();
        if in_block.intersection(&reported).next().is_some()
            || reported.len() != omitted.len()
            || union != source
            || omitted
                .iter()
                .any(|o| !table.source.contains(&(o.tag, o.field_type)))
        {
            return Err(BlockCheck::Omissions);
        }
    }
    // A table the policy left out whole has no IFD in the block: every entry
    // its source held is reported, once, and none is in the block.
    for table in &plan.dropped {
        let omitted: Vec<&Omission> = plan
            .omissions
            .iter()
            .filter(|o| o.ifd == table.ifd)
            .collect();
        accounted = accounted.saturating_add(omitted.len());
        let reported: BTreeSet<u16> = omitted.iter().map(|o| o.tag).collect();
        let source: BTreeSet<u16> = table.source.iter().map(|(tag, _)| *tag).collect();
        if !table.kept.is_empty()
            || reported.len() != omitted.len()
            || reported != source
            || omitted
                .iter()
                .any(|o| !table.source.contains(&(o.tag, o.field_type)))
        {
            return Err(BlockCheck::Omissions);
        }
    }
    if accounted != plan.omissions.len() {
        return Err(BlockCheck::Omissions);
    }

    // Length: every out-of-line value is at the place the plan gave it (so inside the block).
    // Comparing the whole range, not only its bounds, catches an offset redirected
    // to another entry's byte-identical value, which the entries loop cannot see.
    for (table, ifd) in plan.tables.iter().zip(&found) {
        for (kept, entry) in table.kept.iter().zip(ifd.entries()) {
            let planned = match kept.value_at {
                Some(value_at) => {
                    let start = base_at
                        .checked_add(usize::try_from(value_at).map_err(|_| BlockCheck::Length)?)
                        .ok_or(BlockCheck::Length)?;
                    let end = start
                        .checked_add(kept.payload.len())
                        .ok_or(BlockCheck::Length)?;
                    Some(start..end)
                }
                None => None,
            };
            if parsed.payload_range(entry) != planned {
                return Err(BlockCheck::Length);
            }
        }
    }

    check_policy(plan, &parsed, &found)
}

/// The policy half of the self-check (DEC-014 amendment of 2026-12-02, item 5),
/// read off the block's own bytes, not the plan's tables: no entry left in an
/// IFD of the readback has a category in the set; every `Policy` omission's
/// category is in the set and is the lookup's for its tag; and no GPS IFD was
/// written under a set holding `Gps`. Nothing to check with no policy.
fn check_policy(
    plan: &ExifBlock<'_>,
    parsed: &Container<'_>,
    found: &[&Ifd],
) -> Result<(), BlockCheck> {
    let Some(policy) = plan.policy else {
        return Ok(());
    };
    let set = policy.spec();
    // (a) a kept entry of a removed category.
    for (table, ifd) in plan.tables.iter().zip(found) {
        for entry in ifd.entries() {
            if policy_category(table.ifd, entry.tag()).is_some_and(|c| set.contains(c)) {
                return Err(BlockCheck::Policy);
            }
        }
    }
    // (b) a `Policy` omission outside the set, or not its tag's category.
    for omission in &plan.omissions {
        if let OmitReason::Policy { category } = omission.reason {
            if !set.contains(category) {
                return Err(BlockCheck::Policy);
            }
            if policy_category(omission.ifd, omission.tag) != Some(category) {
                return Err(BlockCheck::Policy);
            }
        }
    }
    // (c) a GPS IFD under `Gps`.
    if set.contains(Category::Gps) && child_of(parsed, IfdKind::Gps, 0).is_some() {
        return Err(BlockCheck::Policy);
    }
    Ok(())
}

/// The test-only fault hook (SPEC-025 AC6): flips one byte of a block after its
/// layout and before its self-check, to prove the check is wired into `write`.
#[cfg(test)]
mod fault {
    use std::cell::Cell;

    std::thread_local! {
        /// Index of the byte to flip in `write` and `write_into` while set.
        pub(super) static FLIP: Cell<Option<usize>> = const { Cell::new(None) };
    }

    pub(super) fn apply(out: &mut [u8]) {
        if let Some(i) = FLIP.with(Cell::get) {
            if let Some(b) = out.get_mut(i) {
                *b ^= 1;
            }
        }
    }

    std::thread_local! {
        /// Index of the byte to flip in every payload `convert` returns owned
        /// while set (verify round 1 item 3). The plan then holds the wrong
        /// value, and the block written from it holds the same: the byte
        /// comparison of the self-check agrees, so only the value comparison
        /// can tell.
        pub(super) static FLIP_CONVERTED: Cell<Option<usize>> = const { Cell::new(None) };
    }

    pub(super) fn corrupt_converted(out: &mut [u8]) {
        if let Some(i) = FLIP_CONVERTED.with(Cell::get) {
            if let Some(b) = out.get_mut(i) {
                *b ^= 1;
            }
        }
    }
}

#[cfg(test)]
#[path = "block_tests.rs"]
mod tests;
