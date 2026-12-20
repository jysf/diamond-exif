//! The inventory model of the ExifTool parity check (SPEC-013, tier A).
//!
//! The audit model (`exif_core::audit::audit`) lists every IFD entry it found
//! and every located region. ExifTool, run as `exiftool -a -u -G1 -H -s <file>`,
//! lists every tag it reads with its specific group (`-G1`), its id in hex
//! (`-H`), duplicates kept (`-a`) and unknown tags kept (`-u`). This file turns
//! both into the same shape, a **multiset of `(group, tag id)`** plus the **set
//! of region kinds**, and diffs them. A difference is either explained by an
//! entry of [`KNOWN_DIVERGENCES`] (an exact, pinned multiset difference with its
//! measured cause) or it is a failure.
//!
//! ExifTool is run, never read, never linked. Every claim about it in this file
//! is a command, a version and measured output (`tests/oracle-fixtures/
//! exiftool-inventory/`). Test support only, std plus `exif_core`: it is
//! `#[path]`-included by `tests/inventory_oracle.rs`, by
//! `tests/mutation_oracle.rs`, by `examples/oracle_record.rs` and, copied next
//! to the generated binary, by the mutated-copy probe crate (SPEC-008), so it
//! must not depend on any other support module.

#![allow(dead_code)]

use exif_core::audit::{ContainerKind, FileAudit, ItemKind, RegionKind as LibRegionKind};
use exif_core::tiff::IfdKind;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// The ExifTool command (the file path is appended).
pub const COMMAND_ARGS: [&str; 5] = ["-a", "-u", "-G1", "-H", "-s"];

/// ExifTool groups that describe the file rather than a tag in it; their lines
/// never reach a record.
pub const FILE_LEVEL_GROUPS: [&str; 4] = ["System", "File", "ExifTool", "Composite"];

/// Groups ExifTool lists that the audit model has no item for (Class G): the
/// JFIF APP0 header and the Photoshop resources that are not IPTC. Dropped, by
/// name; any other group that is not modelled is a [`ParseError`].
pub const UNMODELLED_GROUPS: [&str; 2] = ["JFIF", "Photoshop"];

/// The `JFIF` line ExifTool prints for the thumbnail of a JFIF APP0 segment
/// (measured, ExifTool 13.55: id `0x0009`).
pub const JFIF_THUMBNAIL_NAME: &str = "ThumbnailTIFF";

/// ExifTool groups that exist only on the SPEC-019 real-shape fixtures and that
/// the audit model has no item for: the Apple `AROT` APP10 segment (ExifTool
/// decodes `HDRGainCurveSize` from it; the audit reports the segment as an
/// unrecognised APPn) and the `Canon` MakerNote group (the audit reports the
/// MakerNote as one block and does not parse it, DEC-001). Named, never dropped
/// silently (SPEC-019).
pub const SHAPE_ONLY_GROUPS: [&str; 2] = ["AROT", "Canon"];

/// ExifTool groups of a WebP that describe the file's structure and that the
/// audit model has no item for, dropped by name whatever their ids (SPEC-036):
/// `RIFF` (the VP8X/VP8/VP8L structure lines and the `-u` unknown chunks, ids
/// `0x0000` to `0x000c` and `-`). `Trailer` is not here any more (fix round,
/// H2): see [`TRAILER_GROUP`].
pub const STRUCTURAL_GROUPS: [&str; 1] = ["RIFF"];

/// What ExifTool makes of the bytes after a PNG's `IEND` (measured, ExifTool
/// 13.55): its own lines (a `Warning`, the `ExifByteOrder` of an `eXIf`) and
/// the tags the chunks would give before `IEND`, in this group instead of their
/// own where ExifTool cannot read the contents. An `eXIf` after `IEND` lists its
/// entries in `IFD0` and the like, and a valid XMP lists in `XMP-xmp` (both
/// agree with the audit); an id-less text chunk, an invalid XMP and an `iCCP`
/// that does not inflate print `Trailer:Comment`, `Trailer:TagY`,
/// `Trailer:ProfileName` and `Trailer:ICC_Profile`. The id-less lines are
/// counted in their own bucket ([`Inventory::trailer_text_tags`]).
pub const TRAILER_GROUP: &str = "Trailer";

/// The id-less `Trailer` lines that are ExifTool's own and not a chunk's tag,
/// dropped by exact name.
pub const TRAILER_STRUCTURAL_NAMES: [&str; 2] = ["Warning", "ExifByteOrder"];

/// The id-less `PNG` (or `Trailer`) lines ExifTool prints for a text chunk it
/// could not parse, which the audit reports as a `BadTextChunk` issue and no
/// region: the third bucket ([`Inventory::bad_text_tags`]).
pub const PNG_BAD_TEXT_NAMES: [&str; 3] = ["TextualData", "InternationalText", "CompressedText"];

/// The prefix of the per-chunk structural groups of a PNG (`PNG-pHYs`,
/// `PNG-cICP`), dropped by name like [`STRUCTURAL_GROUPS`]. Measured on the
/// chunk grid of the fix round (HANDOFF-076, one chunk per file): only `pHYs`
/// and `cICP` print in such a group. `cHRM`, `sCAL`, `sTER`, `vpAg`, `acTL`,
/// `fcTL`, `mDCV` and `cLLI` print hex ids in group `PNG` (structural, dropped
/// by the id rule), and the chunks behind [`PNG_DROPPED_NAMES`] print id-less
/// in `PNG`.
pub const PNG_CHUNK_GROUP_PREFIX: &str = "PNG-";

/// The ExifTool group of a PNG's own tags: a line with a hex id is a structural
/// `IHDR` field (dropped), a line with no id (`-`) is a text, `tIME` or similar
/// tag (counted, [`Inventory::text_tags`]).
pub const PNG_GROUP: &str = "PNG";

/// Id-less `[PNG]` lines that are NOT text or `tIME` tags, dropped by exact
/// name (SPEC-036, HANDOFF-074 decision 1 and HANDOFF-076 item 2; measured with
/// ExifTool 13.55, one chunk per file): `iCCP` prints `ProfileName` and
/// `ICC_Profile`, `PLTE` prints `Palette`, an unparseable `eXIf` prints `eXIf`
/// (a `zxIf` chunk prints `zxIf`), XMP in a text chunk or a `tXMP` chunk prints
/// `XMP`; and the chunks that are not text: `gAMA` `Gamma`, `sRGB`
/// `SRGBRendering`, `bKGD` `BackgroundColor`, `tRNS` `Transparency`, `sBIT`
/// `SignificantBits`, `oFFs` `ImageOffset`, `iDOT` (and `IDOT`)
/// `AppleDataOffsets`, `pCAL` `PixelCalibration`, `hIST` `PaletteHistogram`,
/// `sPLT` `SuggestedPalette`, `dSIG` `DigitalSignature`, `cpIp` `OLEInfo`,
/// `gIFg` `GIFGraphicControlExtension`, `gIFx` `GIFApplicationExtension`,
/// `fRAc` `FractalParameters`, `meTa` `MeTa`. Every other id-less `PNG` line is
/// counted into [`Inventory::text_tags`] or, for [`PNG_BAD_TEXT_NAMES`], into
/// [`Inventory::bad_text_tags`].
pub const PNG_DROPPED_NAMES: [&str; 22] = [
    "ProfileName",
    "ICC_Profile",
    "Palette",
    "eXIf",
    "XMP",
    "Gamma",
    "SRGBRendering",
    "BackgroundColor",
    "Transparency",
    "SignificantBits",
    "ImageOffset",
    "AppleDataOffsets",
    "PixelCalibration",
    "PaletteHistogram",
    "SuggestedPalette",
    "DigitalSignature",
    "OLEInfo",
    "GIFGraphicControlExtension",
    "GIFApplicationExtension",
    "FractalParameters",
    "MeTa",
    "zxIf",
];

/// Prefix of the raw-profile tags (`RawProfileTypeFoo`, ...), dropped like
/// [`PNG_DROPPED_NAMES`].
pub const PNG_DROPPED_PREFIX: &str = "RawProfileType";

/// Suffix of the raw-profile tags (`EXIF_Profile`, `XMP_Profile`, ...), dropped
/// like [`PNG_DROPPED_NAMES`].
pub const PNG_DROPPED_SUFFIX: &str = "_Profile";

/// Whether an id-less `[PNG]` line of this name is a text or `tIME` tag (to be
/// counted) rather than one of the dropped profile/palette lines.
pub fn png_dashed_name_is_counted(name: &str) -> bool {
    !(PNG_DROPPED_NAMES.contains(&name)
        || name.starts_with(PNG_DROPPED_PREFIX)
        || name.ends_with(PNG_DROPPED_SUFFIX))
}

/// The index of the first `eXIf` block of a PNG whose TIFF container parsed:
/// the block ExifTool reads (it stops at the first valid one). `None` when no
/// block parses or the bytes are not a readable PNG. The caller computes it
/// from the bytes; the audit's items cannot tell which block parsed.
pub fn png_first_ok_block(bytes: &[u8]) -> Option<usize> {
    let meta = exif_core::png::read(bytes).ok()?;
    meta.exif_blocks()
        .iter()
        .position(|b| b.container().is_ok())
}

/// Region kinds the audit reports that ExifTool has no reliable counterpart
/// for (SPEC-019 class S: audit-only region kinds). On the existing inputs they
/// are excluded from the multiset on our side; an exact list, so adding a kind
/// here is a visible change. `Iptc` is NOT among them: ExifTool lists IPTC.
pub const CLASS_S_KINDS: [LibRegionKind; 3] = [
    LibRegionKind::Comment,
    LibRegionKind::OtherApp,
    LibRegionKind::Trailer,
];

/// ExifTool names the primary image of a Multi-Picture file too: a file with N
/// index entries has N `MPImage<n>` groups (`MPImage1` is the primary), so the
/// number of our `EmbeddedImage` regions is the group count minus this offset
/// (measured on the SPEC-019 fixtures; see `tests/real_shapes.rs`).
pub const MPIMAGE_PRIMARY_OFFSET: usize = 1;

/// Tag ids whose entries are not compared as tags (Class H): the four pointer
/// tags (their child IFDs' entries are compared in their own groups) and the
/// four whose *content* ExifTool decodes into other groups (XMP 0x02BC, IPTC
/// 0x83BB, Photoshop 0x8649, ICC profile 0x8773) and never lists as a tag.
pub const DIRECTORY_VALUED: [u16; 8] = [
    0x8769, 0x8825, 0xA005, 0x014A, 0x02BC, 0x83BB, 0x8649, 0x8773,
];

/// A multiset of `(group, tag id)` with counts.
pub type Multiset = BTreeMap<(String, u16), usize>;

/// The region kinds both sides can name (extended XMP is XMP for ExifTool).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RegionKind {
    Xmp,
    Iptc,
    Icc,
    Jumbf,
    /// SPEC-040: the thumbnail of a JFIF APP0 segment. ExifTool's counterpart
    /// is the one `JFIF` line `ThumbnailTIFF` (id `0x0009`); every other
    /// `JFIF` line stays dropped.
    JfifThumbnail,
}

/// One side's inventory.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Inventory {
    pub tags: Multiset,
    pub regions: BTreeSet<RegionKind>,
    /// A PNG's id-less tags (SPEC-036): ExifTool's `[PNG]` lines printed with
    /// id `-` (text chunks, `tIME`, ...); ours, the audit's `Text` and `Time`
    /// regions. Zero for every other format. Bucket (a) of three: the normal
    /// text and `tIME` lines in group `PNG` (ours: `Text` and `Time` regions
    /// not after `IEND`).
    pub text_tags: usize,
    /// Bucket (b): the id-less lines in group `Trailer` that are a chunk's tag
    /// (ours: `Text` regions after `IEND`).
    pub trailer_text_tags: usize,
    /// Bucket (c): the lines ExifTool prints for a text chunk it could not
    /// parse ([`PNG_BAD_TEXT_NAMES`]; ours: the `BadTextChunk` issues of the
    /// chunks that gave no region, [`bad_text_chunks`]).
    pub bad_text_tags: usize,
}

/// The ExifTool group name of a tag item, from the audit's [`IfdKind`]. `Chain`
/// IFDs are named by their position (`IFD2`, `IFD3`, ...) and `Sub` IFDs
/// `SubIFD*` (ExifTool numbers them `SubIFD`, `SubIFD1`, ...; the numbering is
/// normalised away, and pinned on one fixture by a separate test).
pub fn group_of(kind: IfdKind, chain_position: usize) -> String {
    match kind {
        IfdKind::Ifd0 => "IFD0".to_string(),
        IfdKind::Ifd1 => "IFD1".to_string(),
        IfdKind::Exif => "ExifIFD".to_string(),
        IfdKind::Gps => "GPS".to_string(),
        IfdKind::Interop => "InteropIFD".to_string(),
        IfdKind::Chain => format!("IFD{}", chain_position.saturating_add(2)),
        IfdKind::Sub => "SubIFD*".to_string(),
        other => panic!("an IfdKind the inventory model does not know: {other:?}"),
    }
}

/// Our inventory of one audit. Tag items in [`DIRECTORY_VALUED`] are left out
/// (Class H); `Chain` IFDs are numbered by their position among the `Chain`
/// IFDs of the same Exif block.
///
/// A PNG needs [`ours_of`] (the block rule needs the bytes); calling this on a
/// PNG panics rather than guess.
pub fn ours(a: &FileAudit<'_>) -> Inventory {
    assert!(
        a.kind() != ContainerKind::Png,
        "a PNG's inventory needs ours_of(bytes, audit) or ours_png(audit, first_ok_block)"
    );
    ours_png(a, None)
}

/// Our inventory of the audit of `bytes`: [`ours`] for every format, with a
/// PNG's block rule computed from the bytes ([`png_first_ok_block`]).
pub fn ours_of(bytes: &[u8], a: &FileAudit<'_>) -> Inventory {
    if a.kind() == ContainerKind::Png {
        let mut inv = ours_png(a, png_first_ok_block(bytes));
        // The three text buckets (fix round, H2). `ours_png` counted every
        // `Text` and `Time` item into bucket (a); the library's regions say
        // which `Text` ones are after `IEND` (bucket b), and its issues give
        // bucket (c).
        if let Ok(meta) = exif_core::png::read(bytes) {
            let after = meta
                .regions()
                .iter()
                .filter(|r| {
                    // A `tIME` after `IEND` is a `Trailer:ModifyDate` line too
                    // (SPEC-037, measured 13.55).
                    matches!(
                        r,
                        exif_core::png::PngRegion::Text { .. }
                            | exif_core::png::PngRegion::Chunk {
                                class: exif_core::png::ChunkClass::Time,
                                ..
                            }
                    ) && r.after_iend()
                })
                .count();
            inv.text_tags = inv.text_tags.saturating_sub(after);
            inv.trailer_text_tags = after;
            inv.bad_text_tags = bad_text_chunks(&meta);
        }
        inv
    } else {
        ours(a)
    }
}

/// How many `BadTextChunk` issues of a PNG belong to a chunk that gave no
/// region: ExifTool prints one `TextualData`, `InternationalText` or
/// `CompressedText` line for each (bucket c). A `BadTextChunk` on a chunk that
/// DID give a region (an empty keyword, 80 bytes or more) is listed by ExifTool
/// as an ordinary tag, so it is in bucket (a) and not here.
pub fn bad_text_chunks(meta: &exif_core::png::PngMetadata<'_>) -> usize {
    meta.png_issues()
        .iter()
        .filter(|i| matches!(i.error(), exif_core::Error::BadTextChunk { .. }))
        .filter(|i| !meta.regions().iter().any(|r| r.offset() == i.offset()))
        .count()
}

/// [`ours`] with the PNG block rule given: ExifTool lists only the first `eXIf`
/// block that is a valid TIFF (even with `-a`) and stops, so only that block's
/// tag items count (`None`: no block parsed, none counts). WebP and JPEG list
/// every block (duplicates kept) and ignore `first_ok_block` (SPEC-036).
pub fn ours_png(a: &FileAudit<'_>, first_ok_block: Option<usize>) -> Inventory {
    let mut inv = Inventory::default();
    let png = a.kind() == ContainerKind::Png;
    // Per block (`None` for a bare TIFF): the container indices of the chain
    // IFDs seen so far, in order.
    let mut chains: BTreeMap<Option<usize>, Vec<usize>> = BTreeMap::new();
    for item in a.items() {
        match item.kind() {
            ItemKind::Tag {
                ifd,
                ifd_index,
                tag,
                ..
            } => {
                // Numbered before the directory-valued filter, so a chain IFD
                // whose first entries are skipped still takes its position.
                let position = if ifd == IfdKind::Chain {
                    let seen = chains.entry(item.origin().block).or_default();
                    match seen.iter().position(|&i| i == ifd_index) {
                        Some(p) => p,
                        None => {
                            seen.push(ifd_index);
                            seen.len().saturating_sub(1)
                        }
                    }
                } else {
                    0
                };
                if DIRECTORY_VALUED.contains(&tag) {
                    continue;
                }
                if png && item.origin().block != first_ok_block {
                    continue;
                }
                *inv.tags.entry((group_of(ifd, position), tag)).or_insert(0) += 1;
            }
            ItemKind::Region { kind, .. } => {
                // Class S: audit-only kinds (no reliable ExifTool counterpart).
                // `EmbeddedImage` is compared on its own (see
                // `embedded_regions`), not as a region presence.
                if CLASS_S_KINDS.contains(&kind) || kind == LibRegionKind::EmbeddedImage {
                    continue;
                }
                // A PNG text or `tIME` chunk is one id-less `[PNG]` line of
                // ExifTool's; a raw profile is not counted (ExifTool decodes it
                // into other groups or lists it under `[PNG]` with other names).
                match kind {
                    LibRegionKind::Text | LibRegionKind::Time => {
                        inv.text_tags += 1;
                        continue;
                    }
                    LibRegionKind::RawProfile => continue,
                    // SPEC-037: a chunk whose Exif or XMP the audit does not
                    // decode, and an opaque binary chunk, are located only.
                    LibRegionKind::Carrier | LibRegionKind::OtherChunk => continue,
                    _ => {}
                }
                let k = match kind {
                    LibRegionKind::Xmp | LibRegionKind::ExtendedXmp => RegionKind::Xmp,
                    LibRegionKind::Iptc => RegionKind::Iptc,
                    LibRegionKind::Icc => RegionKind::Icc,
                    LibRegionKind::Jumbf | LibRegionKind::C2pa => RegionKind::Jumbf,
                    LibRegionKind::JfifThumbnail => RegionKind::JfifThumbnail,
                    other => panic!("a RegionKind the inventory model does not know: {other:?}"),
                };
                inv.regions.insert(k);
            }
        }
    }
    inv
}

/// How many `EmbeddedImage` regions the audit reported.
pub fn embedded_regions(a: &FileAudit<'_>) -> usize {
    a.items()
        .iter()
        .filter(|i| {
            matches!(
                i.kind(),
                ItemKind::Region {
                    kind: LibRegionKind::EmbeddedImage,
                    ..
                }
            )
        })
        .count()
}

/// How many distinct `MPImage<n>` groups ExifTool listed.
pub fn mpimage_groups(lines: &[Line]) -> usize {
    let mut names: Vec<&str> = lines
        .iter()
        .map(|l| l.group.as_str())
        .filter(|g| g.starts_with("MPImage"))
        .collect();
    names.sort_unstable();
    names.dedup();
    names.len()
}

/// One kept line of ExifTool's listing: the group, the tag id (`None` for a
/// synthetic value, printed `-`) and the tag name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub group: String,
    pub id: Option<u32>,
    pub name: String,
}

/// Why ExifTool's output could not be turned into an inventory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// A line that starts `[` but is not `[Group] id name ...`.
    BadLine(String),
    /// The id column is neither `-` nor `0x<hex>`.
    BadId(String),
    /// A group that is not file-level, not an EXIF-family group, not a region
    /// group and not in [`UNMODELLED_GROUPS`]: a new group on a new input is a
    /// decision, never a silent drop.
    UnknownGroup { group: String, line: String },
    /// A record file that does not have the expected shape.
    BadRecord(String),
    /// The read-succeeded evidence of a listing is unusable (SPEC-075): the
    /// message starts `inventory_read:`.
    Evidence(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::BadLine(l) => write!(f, "unparseable ExifTool line {l:?}"),
            ParseError::BadId(l) => write!(f, "unparseable tag id in ExifTool line {l:?}"),
            ParseError::UnknownGroup { group, line } => write!(
                f,
                "unknown ExifTool group {group:?} (line {line:?}): name it in \
                 UNMODELLED_GROUPS or model it; it is never dropped silently"
            ),
            ParseError::BadRecord(m) => write!(f, "bad inventory record: {m}"),
            ParseError::Evidence(m) => write!(f, "{m}"),
        }
    }
}

/// The kept lines of `exiftool -a -u -G1 -H -s` output: tag lines only, with
/// the file-level groups removed, in ExifTool's own order. A line that does not
/// start with `[` is a continuation of a multi-line value and is skipped.
pub fn parse_stdout(stdout: &str) -> Result<Vec<Line>, ParseError> {
    let mut out = Vec::new();
    for line in stdout.lines() {
        let Some(rest) = line.strip_prefix('[') else {
            continue;
        };
        let Some((group, after)) = rest.split_once(']') else {
            return Err(ParseError::BadLine(line.to_string()));
        };
        if FILE_LEVEL_GROUPS.contains(&group) {
            continue;
        }
        let after = after.trim_start();
        let (id_text, tail) = after
            .split_once(char::is_whitespace)
            .ok_or_else(|| ParseError::BadLine(line.to_string()))?;
        let id = parse_id(id_text).ok_or_else(|| ParseError::BadId(line.to_string()))?;
        let name: String = tail
            .trim_start()
            .chars()
            .take_while(|c| !c.is_whitespace())
            .collect();
        if name.is_empty() {
            return Err(ParseError::BadLine(line.to_string()));
        }
        out.push(Line {
            group: group.to_string(),
            id,
            name,
        });
    }
    Ok(out)
}

/// The id column: `-` (a synthetic value) is `Some(None)`, `0x<hex>` is
/// `Some(Some(id))`, anything else is `None`.
fn parse_id(text: &str) -> Option<Option<u32>> {
    if text == "-" {
        return Some(None);
    }
    let hex = text.strip_prefix("0x")?;
    u32::from_str_radix(hex, 16).ok().map(Some)
}

// ── the read-succeeded evidence (SPEC-075) ──────────────────────────────────

/// What ExifTool says about the file itself, from the same `-H` run as the
/// kept lines: the `[File] FileTypeExtension` value and the `[ExifTool] Error`
/// value, each [`NO_EVIDENCE`] when the listing has no such line. Both are
/// dropped by [`parse_stdout`] (file-level groups), so they are read here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub filetype: String,
    pub error: String,
}

/// The value of an evidence line the listing does not have.
pub const NO_EVIDENCE: &str = "-";

/// The value of the tag `name` in `group`, as the text after the first `: `
/// that follows the tag name, with trailing whitespace dropped. `Ok(None)` when
/// the listing has no such line, an error when it has two.
fn evidence_value(stdout: &str, group: &str, name: &str) -> Result<Option<String>, ParseError> {
    let mut found: Option<String> = None;
    for line in stdout.lines() {
        let Some(rest) = line.strip_prefix('[') else {
            continue;
        };
        let Some((g, after)) = rest.split_once(']') else {
            continue;
        };
        if g != group {
            continue;
        }
        let mut words = after.split_whitespace();
        let (Some(_id), Some(tag)) = (words.next(), words.next()) else {
            continue;
        };
        if tag != name {
            continue;
        }
        // The text after the first `: ` that follows the tag name.
        let Some((_, tail)) = after.split_once(name) else {
            continue;
        };
        let Some((_, value)) = tail.split_once(": ") else {
            continue;
        };
        let value = value.trim_end();
        if value.is_empty() {
            return Err(ParseError::Evidence(format!(
                "inventory_read: an empty [{group}] {name} line: {line:?}"
            )));
        }
        // The duplicate check of a listing (record and live).
        if found.is_some() {
            return Err(ParseError::Evidence(format!(
                "inventory_read: two [{group}] {name} lines in one listing"
            )));
        }
        found = Some(value.to_string());
    }
    Ok(found)
}

/// The evidence of an `exiftool -a -u -G1 -H -s` listing: the
/// `FileTypeExtension` and the `Error` value (`-` for a missing line); two lines
/// of either is an error.
pub fn evidence_of(stdout: &str) -> Result<Evidence, ParseError> {
    let get = |group: &str, name: &str| -> Result<String, ParseError> {
        Ok(evidence_value(stdout, group, name)?.unwrap_or_else(|| NO_EVIDENCE.to_string()))
    };
    Ok(Evidence {
        filetype: get("File", "FileTypeExtension")?,
        error: get("ExifTool", "Error")?,
    })
}

/// The 30 sections that ExifTool did not read as their expected type
/// (`Input::ext()`), keyed `corpus/name`, with the filetype and error it gave
/// (measured, ExifTool 13.55, SPEC-075). A section that is not read-succeeded
/// must match its row exactly; a row whose section reads as the expected type
/// fails the sweep in `tests/inventory_oracle.rs`. Data only, std only.
pub const INVENTORY_READ_FAILS: &[(&str, &str, &str)] = &[
    ("seed-tiff_ifd/ifd0-offset-zero", "-", "File format error"),
    ("seed-audit/tiff-ifd0-offset-zero", "-", "File format error"),
    ("seed-tiff_ifd/truncated-header", "-", "File format error"),
    ("seed-audit/tiff-truncated-header", "-", "File format error"),
    ("seed-jpeg_segments/soi-only", "-", "File format error"),
    ("seed-audit/jpeg-soi-only", "-", "File format error"),
    ("seed-audit/audit-bigtiff-magic", "btf", "-"),
    ("seed-audit/audit-dng-identity-be", "dng", "-"),
    ("seed-audit/audit-dng-identity-le", "dng", "-"),
    ("seed-audit/audit-empty-marker", "-", "File is empty"),
    ("seed-audit/audit-png-magic", "png", "-"),
    ("png-webp/webp-header-11-bytes", "-", "File format error"),
    ("png-webp/webp-header-rifx", "-", "-"),
    ("png-webp/webp-header-wave", "wav", "-"),
    ("png-webp/webp-header-avi", "avi", "-"),
    ("png-webp/png-shape-truncated-signature", "txt", "-"),
    ("png-webp/png-shape-bad-signature", "-", "File format error"),
    ("png-webp/webp-shape-short-11", "-", "File format error"),
    ("png-webp/webp-shape-bad-magic", "-", "File format error"),
    ("png-webp/webp-shape-form-avi", "avi", "-"),
    (
        "png-webp/png_chunks-bad-signature",
        "-",
        "File format error",
    ),
    ("png-webp/png_chunks-truncated-signature", "txt", "-"),
    ("png-webp/webp_riff-bad-magic", "-", "File format error"),
    ("png-webp/webp_riff-form-avi", "avi", "-"),
    ("png-webp/webp_riff-short-11", "-", "File format error"),
    ("png-webp/audit-png-bad-signature", "-", "File format error"),
    ("png-webp/audit-png-truncated-signature", "txt", "-"),
    ("png-webp/audit-webp-bad-magic", "-", "File format error"),
    ("png-webp/audit-webp-form-avi", "avi", "-"),
    ("png-webp/audit-webp-short-11", "-", "File format error"),
];

/// The read-succeeded check of one run reading: `filetype` is the `expected`
/// type, or the reading is the row of [`INVENTORY_READ_FAILS`] for `key`,
/// field for field. A right-typed reading must also have no `Error` (`-`):
/// measured at SPEC-075 verify, no right-typed reading has one, and damage
/// ExifTool finds inside a right-typed file is a `Warning`, not an `Error`
/// (jysf, 2026-12-20). Every message starts `inventory_read:` and names the
/// section.
pub fn check_read(key: &str, expected: &str, ev: &Evidence) -> Result<(), String> {
    let right = ev.filetype == expected;
    let row = INVENTORY_READ_FAILS.iter().find(|r| r.0 == key);
    // The type comparison: a reading that is not the expected type needs a row.
    if !right && row.is_none() {
        return Err(format!(
            "inventory_read: {key}: ExifTool read it as filetype {:?} (error {:?}), not {expected:?}, \
             and the section is not in INVENTORY_READ_FAILS",
            ev.filetype, ev.error
        ));
    }
    // The error check: a right-typed reading has no `Error`.
    if right && ev.error != "-" {
        return Err(format!(
            "inventory_read: {key}: ExifTool read it as {expected:?} but reports error {:?}",
            ev.error
        ));
    }
    // The exemption match: the row, field for field.
    if let (false, Some(row)) = (right, row) {
        if row.1 != ev.filetype || row.2 != ev.error {
            return Err(format!(
                "inventory_read: {key}: its INVENTORY_READ_FAILS row is filetype {:?} error {:?}, \
                 but the reading is filetype {:?} error {:?}",
                row.1, row.2, ev.filetype, ev.error
            ));
        }
    }
    Ok(())
}

/// How a group name of an ExifTool line is treated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupClass {
    /// An EXIF-family group: its lines with an id are tags (`IFD0`, `IFD1`,
    /// `IFD<n>`, `ExifIFD`, `GPS`, `InteropIFD`, `SubIFD`, `SubIFD<n>`).
    Exif,
    /// A region group: the presence of the region is what is compared.
    Region(RegionKind),
    /// Named in [`UNMODELLED_GROUPS`] or [`SHAPE_ONLY_GROUPS`].
    Unmodelled,
    /// A Multi-Picture group (`MPF0`, `MPImage<n>`): compared by
    /// [`mpimage_groups`], never as tags.
    MultiPicture,
    /// A PNG or WebP structural group, dropped by name ([`STRUCTURAL_GROUPS`],
    /// [`PNG_CHUNK_GROUP_PREFIX`]).
    Structural,
    /// The `PNG` group: hex-id lines are structural, id-less lines are counted.
    Png,
    /// The `Trailer` group ([`TRAILER_GROUP`]): its id-less lines are counted
    /// in their own bucket.
    Trailer,
}

/// Classify a group name, or `None` when it is none of the three.
pub fn classify_group(group: &str) -> Option<GroupClass> {
    if UNMODELLED_GROUPS.contains(&group) || SHAPE_ONLY_GROUPS.contains(&group) {
        return Some(GroupClass::Unmodelled);
    }
    if group.starts_with("MPF") || group.starts_with("MPImage") {
        return Some(GroupClass::MultiPicture);
    }
    if group == PNG_GROUP {
        return Some(GroupClass::Png);
    }
    if group == TRAILER_GROUP {
        return Some(GroupClass::Trailer);
    }
    if STRUCTURAL_GROUPS.contains(&group) || group.starts_with(PNG_CHUNK_GROUP_PREFIX) {
        return Some(GroupClass::Structural);
    }
    if group.starts_with("XMP") {
        return Some(GroupClass::Region(RegionKind::Xmp));
    }
    if group.starts_with("IPTC") {
        return Some(GroupClass::Region(RegionKind::Iptc));
    }
    if group.starts_with("ICC") {
        return Some(GroupClass::Region(RegionKind::Icc));
    }
    if group.starts_with("JUMBF") {
        return Some(GroupClass::Region(RegionKind::Jumbf));
    }
    let numbered = |prefix: &str, min: u32| {
        group
            .strip_prefix(prefix)
            .and_then(|n| n.parse::<u32>().ok())
            .is_some_and(|n| n >= min)
    };
    if matches!(
        group,
        "IFD0" | "IFD1" | "ExifIFD" | "GPS" | "InteropIFD" | "SubIFD"
    ) || numbered("IFD", 2)
        || numbered("SubIFD", 1)
    {
        return Some(GroupClass::Exif);
    }
    None
}

/// Their inventory from the kept lines. Region-group lines (of any id) put the
/// region in the set; EXIF-family lines with an id count as tags (`SubIFD<n>`
/// normalised to `SubIFD*`); EXIF-family lines without an id are synthetic and
/// dropped; unmodelled groups are dropped; an unknown group is an error. Ids
/// are kept as `u16` (an EXIF-family id wider than 16 bits is a `BadId`).
pub fn inventory_of(lines: &[Line]) -> Result<Inventory, ParseError> {
    let mut inv = Inventory::default();
    for l in lines {
        let describe = || format!("{} {:?} {}", l.group, l.id, l.name);
        // SPEC-040: the one JFIF line that is a region (the thumbnail). The rest
        // of the JFIF group is the header and stays unmodelled.
        if l.group == "JFIF" && l.name == JFIF_THUMBNAIL_NAME {
            inv.regions.insert(RegionKind::JfifThumbnail);
            continue;
        }
        match classify_group(&l.group) {
            Some(GroupClass::Exif) => {
                let Some(id) = l.id else { continue };
                let id = u16::try_from(id).map_err(|_| ParseError::BadId(describe()))?;
                let group = if l.group.starts_with("SubIFD") {
                    "SubIFD*".to_string()
                } else {
                    l.group.clone()
                };
                *inv.tags.entry((group, id)).or_insert(0) += 1;
            }
            Some(GroupClass::Region(kind)) => {
                inv.regions.insert(kind);
            }
            Some(GroupClass::Png) => {
                // Hex id: an `IHDR` field (structural). No id: counted unless
                // its name is one of the dropped profile/palette names.
                if l.id.is_none() {
                    if PNG_BAD_TEXT_NAMES.contains(&l.name.as_str()) {
                        inv.bad_text_tags += 1;
                    } else if png_dashed_name_is_counted(&l.name) {
                        inv.text_tags += 1;
                    }
                }
            }
            Some(GroupClass::Trailer) => {
                // Its own lines (`Warning`, `ExifByteOrder`) are dropped; the
                // chunk names dropped in `PNG` are dropped here; a bad text
                // chunk goes to its bucket; the rest is a chunk's tag.
                if l.id.is_none() && !TRAILER_STRUCTURAL_NAMES.contains(&l.name.as_str()) {
                    if PNG_BAD_TEXT_NAMES.contains(&l.name.as_str()) {
                        inv.bad_text_tags += 1;
                    } else if png_dashed_name_is_counted(&l.name) {
                        inv.trailer_text_tags += 1;
                    }
                }
            }
            Some(GroupClass::Unmodelled | GroupClass::MultiPicture | GroupClass::Structural) => {}
            None => {
                return Err(ParseError::UnknownGroup {
                    group: l.group.clone(),
                    line: describe(),
                })
            }
        }
    }
    Ok(inv)
}

/// Their inventory from raw `exiftool -a -u -G1 -H -s` output.
pub fn theirs(stdout: &str) -> Result<Inventory, ParseError> {
    inventory_of(&parse_stdout(stdout)?)
}

/// What differs between two inventories.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InventoryDiff {
    pub ours_only: Multiset,
    pub theirs_only: Multiset,
    pub regions_ours_only: BTreeSet<RegionKind>,
    pub regions_theirs_only: BTreeSet<RegionKind>,
    /// How many more id-less PNG tags we count than ExifTool lists (SPEC-036).
    pub text_ours_only: usize,
    /// How many more id-less `[PNG]` lines ExifTool lists than we count.
    pub text_theirs_only: usize,
    /// The same two counts for bucket (b), the id-less `Trailer` lines.
    pub trailer_ours_only: usize,
    pub trailer_theirs_only: usize,
    /// The same two counts for bucket (c), the unparseable text chunks.
    pub bad_ours_only: usize,
    pub bad_theirs_only: usize,
}

impl InventoryDiff {
    pub fn is_empty(&self) -> bool {
        self.ours_only.is_empty()
            && self.theirs_only.is_empty()
            && self.regions_ours_only.is_empty()
            && self.regions_theirs_only.is_empty()
            && self.text_ours_only == 0
            && self.text_theirs_only == 0
            && self.trailer_ours_only == 0
            && self.trailer_theirs_only == 0
            && self.bad_ours_only == 0
            && self.bad_theirs_only == 0
    }
}

fn multiset_minus(a: &Multiset, b: &Multiset) -> Multiset {
    let mut out = Multiset::new();
    for (key, &n) in a {
        let have = b.get(key).copied().unwrap_or(0);
        if n > have {
            out.insert(key.clone(), n - have);
        }
    }
    out
}

/// The multiset difference in both directions and the region set difference,
/// in deterministic (sorted) order.
pub fn diff(ours: &Inventory, theirs: &Inventory) -> InventoryDiff {
    InventoryDiff {
        ours_only: multiset_minus(&ours.tags, &theirs.tags),
        theirs_only: multiset_minus(&theirs.tags, &ours.tags),
        regions_ours_only: ours.regions.difference(&theirs.regions).copied().collect(),
        regions_theirs_only: theirs.regions.difference(&ours.regions).copied().collect(),
        text_ours_only: ours.text_tags.saturating_sub(theirs.text_tags),
        text_theirs_only: theirs.text_tags.saturating_sub(ours.text_tags),
        trailer_ours_only: ours
            .trailer_text_tags
            .saturating_sub(theirs.trailer_text_tags),
        trailer_theirs_only: theirs
            .trailer_text_tags
            .saturating_sub(ours.trailer_text_tags),
        bad_ours_only: ours.bad_text_tags.saturating_sub(theirs.bad_text_tags),
        bad_theirs_only: theirs.bad_text_tags.saturating_sub(ours.bad_text_tags),
    }
}

impl fmt::Display for InventoryDiff {
    /// One line per difference, `(group, id, count)` named, sorted.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            return write!(f, "(no difference)");
        }
        let mut first = true;
        let mut line = |f: &mut fmt::Formatter<'_>, s: String| -> fmt::Result {
            if !first {
                writeln!(f)?;
            }
            first = false;
            write!(f, "{s}")
        };
        for ((g, id), n) in &self.ours_only {
            line(f, format!("ours only:   {g} {id:#06x} x{n}"))?;
        }
        for ((g, id), n) in &self.theirs_only {
            line(f, format!("theirs only: {g} {id:#06x} x{n}"))?;
        }
        for r in &self.regions_ours_only {
            line(f, format!("ours only:   region {r:?}"))?;
        }
        for r in &self.regions_theirs_only {
            line(f, format!("theirs only: region {r:?}"))?;
        }
        if self.text_ours_only > 0 {
            line(
                f,
                format!("ours only:   text tags x{}", self.text_ours_only),
            )?;
        }
        if self.text_theirs_only > 0 {
            line(
                f,
                format!("theirs only: text tags x{}", self.text_theirs_only),
            )?;
        }
        for (n, what) in [
            (self.trailer_ours_only, "ours only:   trailer text tags"),
            (self.trailer_theirs_only, "theirs only: trailer text tags"),
            (self.bad_ours_only, "ours only:   bad text chunks"),
            (self.bad_theirs_only, "theirs only: bad text chunks"),
        ] {
            if n > 0 {
                line(f, format!("{what} x{n}"))?;
            }
        }
        Ok(())
    }
}

// ── the pinned divergences ──────────────────────────────────────────────────

/// Which side is right about a pinned difference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Ours (listing the entry is evidence an audit must not hide).
    Ours,
    /// ExifTool's.
    Theirs,
    /// Neither: two documented limits, or not comparable.
    Neither,
}

/// The measured classes of difference (see the SPEC-013 table and the
/// questions each one points to).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// An entry whose value is unreadable (payload or count past the end).
    A,
    /// An IFD reached a second time (ExifTool re-reads the offset).
    B,
    /// The IFD depth limit.
    C,
    /// The caps and the entry budget.
    D,
    /// ExifTool does not return: not comparable, never run live.
    E,
    /// A JPEG shape (segment placement, the 17th Exif block).
    F,
    /// A located region whose payload ExifTool cannot decode: we list the
    /// region, ExifTool lists no group for it (not in the SPEC-013 design
    /// table; measured by the build on stub and minimal seed payloads).
    R,
    /// A PNG or WebP shape (SPEC-036): the audit and ExifTool disagree on how a
    /// chunk is read (text, profile, XMP, ICC, block rules).
    P,
}

/// One pinned divergence: a fixture whose inventory differs from ExifTool's
/// by exactly this and nothing else.
#[derive(Debug, Clone, Copy)]
pub struct Divergence {
    /// The input's canonical key (`<corpus>/<name>`).
    pub fixture: &'static str,
    pub class: Class,
    /// `(group, id, count)` we list and ExifTool does not.
    pub ours_only: &'static [(&'static str, u16, usize)],
    /// `(group, id, count)` ExifTool lists and we do not.
    pub theirs_only: &'static [(&'static str, u16, usize)],
    pub regions_ours_only: &'static [RegionKind],
    pub regions_theirs_only: &'static [RegionKind],
    /// How many more id-less `[PNG]` tags we count than ExifTool lists
    /// (SPEC-036; zero for every entry that is not a PNG).
    pub text_ours_only: usize,
    /// How many more id-less `[PNG]` tags ExifTool lists than we count.
    pub text_theirs_only: usize,
    /// Bucket (b), the id-less `Trailer` lines: ours more, theirs more.
    pub trailer_ours_only: usize,
    pub trailer_theirs_only: usize,
    /// Bucket (c), the unparseable text chunks: ours more, theirs more.
    pub bad_ours_only: usize,
    pub bad_theirs_only: usize,
    pub right_side: Side,
    /// The `guidance/questions.yaml` id that explains it.
    pub question: &'static str,
    /// What ExifTool 13.55 printed for the differing entries, in one line (the
    /// full listing is in the committed record of the input's corpus).
    pub measured: &'static str,
    /// True iff ExifTool lists something we do not (`theirs_only`,
    /// `regions_theirs_only` or `text_theirs_only` is non-empty). The hard invariant: such a file
    /// must not be reported clean.
    pub ours_hides: bool,
}

impl Divergence {
    /// The exact diff this entry pins.
    pub fn pinned(&self) -> InventoryDiff {
        let set = |rows: &[(&str, u16, usize)]| -> Multiset {
            rows.iter()
                .map(|&(g, id, n)| ((g.to_string(), id), n))
                .collect()
        };
        InventoryDiff {
            ours_only: set(self.ours_only),
            theirs_only: set(self.theirs_only),
            regions_ours_only: self.regions_ours_only.iter().copied().collect(),
            regions_theirs_only: self.regions_theirs_only.iter().copied().collect(),
            text_ours_only: self.text_ours_only,
            text_theirs_only: self.text_theirs_only,
            trailer_ours_only: self.trailer_ours_only,
            trailer_theirs_only: self.trailer_theirs_only,
            bad_ours_only: self.bad_ours_only,
            bad_theirs_only: self.bad_theirs_only,
        }
    }

    /// Whether the flags are consistent with the pinned sets.
    pub fn hides_is_consistent(&self) -> bool {
        self.ours_hides
            == (!self.theirs_only.is_empty()
                || !self.regions_theirs_only.is_empty()
                || self.text_theirs_only > 0
                || self.bad_theirs_only > 0)
    }
}

/// Why a comparison against the table failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckError {
    /// A difference with no table entry.
    Unexplained { fixture: String, diff: String },
    /// A table entry whose input no longer differs.
    StoppedDiverging { fixture: String },
    /// A table entry whose input differs, but not by the pinned diff.
    ChangedDiff {
        fixture: String,
        pinned: String,
        actual: String,
    },
    /// `ours_hides` but the audit said the file is clean.
    HidesButClean { fixture: String, diff: String },
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckError::Unexplained { fixture, diff } => {
                write!(
                    f,
                    "{fixture}: UNEXPLAINED difference from ExifTool:\n{diff}"
                )
            }
            CheckError::StoppedDiverging { fixture } => write!(
                f,
                "{fixture}: pinned as a divergence but now agrees with ExifTool; \
                 remove the KNOWN_DIVERGENCES entry (and its question) if this is intended"
            ),
            CheckError::ChangedDiff {
                fixture,
                pinned,
                actual,
            } => write!(
                f,
                "{fixture}: the difference changed.\n-- pinned --\n{pinned}\n-- actual --\n{actual}"
            ),
            CheckError::HidesButClean { fixture, diff } => write!(
                f,
                "{fixture}: ExifTool lists entries we do not, yet the audit says the file is \
                 clean (a silent omission):\n{diff}"
            ),
        }
    }
}

/// Compare one input against the table `known`: no entry means the diff must be
/// empty; an entry means the diff must be exactly the pinned one, and, if it
/// hides anything, `clean` must be false. `clean` is the audit's
/// `Health::clean`.
pub fn check_against(
    known: &[Divergence],
    fixture: &str,
    d: &InventoryDiff,
    clean: bool,
) -> Result<(), CheckError> {
    match known.iter().find(|k| k.fixture == fixture) {
        // Not comparable: ExifTool is never run on it (Class E).
        Some(k) if k.class == Class::E => Ok(()),
        None if d.is_empty() => Ok(()),
        None => Err(CheckError::Unexplained {
            fixture: fixture.to_string(),
            diff: d.to_string(),
        }),
        Some(_) if d.is_empty() => Err(CheckError::StoppedDiverging {
            fixture: fixture.to_string(),
        }),
        Some(k) => {
            let pinned = k.pinned();
            if &pinned != d {
                return Err(CheckError::ChangedDiff {
                    fixture: fixture.to_string(),
                    pinned: pinned.to_string(),
                    actual: d.to_string(),
                });
            }
            if k.ours_hides && clean {
                return Err(CheckError::HidesButClean {
                    fixture: fixture.to_string(),
                    diff: d.to_string(),
                });
            }
            Ok(())
        }
    }
}

// ── the probe's text form (SPEC-013, mutated-copy red-proofs) ───────────────

/// The inventory as the probe crate prints it: `tag<TAB>group<TAB>id<TAB>count`
/// per entry and `region<TAB>Kind` per region, sorted. Round-trips through
/// [`parse_probe_text`].
pub fn probe_text(inv: &Inventory) -> String {
    let mut s = String::new();
    for ((g, id), n) in &inv.tags {
        s.push_str(&format!("tag\t{g}\t{id}\t{n}\n"));
    }
    for r in &inv.regions {
        s.push_str(&format!("region\t{r:?}\n"));
    }
    // Only when non-zero, so the output for every older input is unchanged.
    if inv.text_tags > 0 {
        s.push_str(&format!("text\t{}\n", inv.text_tags));
    }
    if inv.trailer_text_tags > 0 {
        s.push_str(&format!("trailer_text\t{}\n", inv.trailer_text_tags));
    }
    if inv.bad_text_tags > 0 {
        s.push_str(&format!("bad_text\t{}\n", inv.bad_text_tags));
    }
    s
}

/// The inverse of [`probe_text`].
pub fn parse_probe_text(text: &str) -> Result<Inventory, String> {
    let mut inv = Inventory::default();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match f.as_slice() {
            ["tag", g, id, n] => {
                let id = id.parse::<u16>().map_err(|e| format!("{line:?}: {e}"))?;
                let n = n.parse::<usize>().map_err(|e| format!("{line:?}: {e}"))?;
                inv.tags.insert((g.to_string(), id), n);
            }
            ["region", k] => {
                let kind = match *k {
                    "Xmp" => RegionKind::Xmp,
                    "Iptc" => RegionKind::Iptc,
                    "Icc" => RegionKind::Icc,
                    "Jumbf" => RegionKind::Jumbf,
                    "JfifThumbnail" => RegionKind::JfifThumbnail,
                    other => return Err(format!("unknown region kind {other:?}")),
                };
                inv.regions.insert(kind);
            }
            ["text", n] => {
                inv.text_tags = n.parse::<usize>().map_err(|e| format!("{line:?}: {e}"))?;
            }
            ["trailer_text", n] => {
                inv.trailer_text_tags = n.parse::<usize>().map_err(|e| format!("{line:?}: {e}"))?;
            }
            ["bad_text", n] => {
                inv.bad_text_tags = n.parse::<usize>().map_err(|e| format!("{line:?}: {e}"))?;
            }
            _ => return Err(format!("unparseable probe line {line:?}")),
        }
    }
    Ok(inv)
}

// ── records ─────────────────────────────────────────────────────────────────

/// The command line as recorded.
pub fn command_line() -> String {
    format!("exiftool {} <file>", COMMAND_ARGS.join(" "))
}

/// One section of an inventory record: one input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub name: String,
    /// `Some(reason)` when ExifTool was not run on this input.
    pub outcome: Option<String>,
    /// The `# filetype:` lines, as read (exactly one on a run section, none on
    /// a not-run one; the checked loader judges it, so a record with two still
    /// parses).
    pub filetype: Vec<String>,
    /// The `# error:` lines, as read (same rule).
    pub error: Vec<String>,
    pub stderr: Vec<String>,
    pub lines: Vec<Line>,
}

impl Section {
    /// The evidence of a run section: exactly one `# filetype:` and one
    /// `# error:` line. A not-run section has neither and gives `Ok(None)`.
    /// Every message starts `inventory_read:` and names the section.
    pub fn evidence(&self) -> Result<Option<Evidence>, String> {
        let name = &self.name;
        if self.outcome.is_some() {
            // The not-run check.
            if !self.filetype.is_empty() || !self.error.is_empty() {
                return Err(format!(
                    "inventory_read: {name}: a not-run section carries evidence"
                ));
            }
            return Ok(None);
        }
        let one = |what: &str, v: &[String]| -> Result<String, String> {
            match v {
                // The missing-line check.
                [] => Err(format!("inventory_read: {name}: no `# {what}:` line")),
                [x] => Ok(x.clone()),
                // The duplicate check of a record.
                _ => Err(format!(
                    "inventory_read: {name}: {} `# {what}:` lines",
                    v.len()
                )),
            }
        };
        Ok(Some(Evidence {
            filetype: one("filetype", &self.filetype)?,
            error: one("error", &self.error)?,
        }))
    }
}

/// A parsed record file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordFile {
    pub command: String,
    pub version: String,
    pub corpus: String,
    pub sections: Vec<Section>,
}

/// The header of a record file.
pub fn record_header(version: &str, corpus: &str) -> String {
    format!(
        "# command: {}\n# exiftool-version: {version}\n# corpus: {corpus}\n",
        command_line()
    )
}

fn id_text(id: Option<u32>) -> String {
    match id {
        Some(n) => format!("0x{n:04x}"),
        None => "-".to_string(),
    }
}

/// One section: `## name`, an optional `# outcome:` (a not-run section, which
/// has no evidence) or the `# filetype:` and `# error:` lines of a run section
/// (SPEC-075), `# stderr:` lines, then one `group<TAB>id<TAB>name` line per
/// kept line.
pub fn section_text(
    name: &str,
    outcome: Option<&str>,
    evidence: Option<&Evidence>,
    stderr: &[String],
    lines: &[Line],
) -> String {
    let mut s = format!("## {name}\n");
    if let Some(o) = outcome {
        s.push_str(&format!("# outcome: {o}\n"));
    }
    if let Some(e) = evidence {
        s.push_str(&format!(
            "# filetype: {}\n# error: {}\n",
            e.filetype, e.error
        ));
    }
    for e in stderr {
        s.push_str(&format!("# stderr: {e}\n"));
    }
    for l in lines {
        s.push_str(&format!("{}\t{}\t{}\n", l.group, id_text(l.id), l.name));
    }
    s
}

/// Parse a record file written by [`record_header`] and [`section_text`].
pub fn parse_record(text: &str) -> Result<RecordFile, ParseError> {
    let bad = |m: &str| ParseError::BadRecord(m.to_string());
    let mut command = None;
    let mut version = None;
    let mut corpus = None;
    let mut sections: Vec<Section> = Vec::new();
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("## ") {
            sections.push(Section {
                name: name.to_string(),
                outcome: None,
                filetype: Vec::new(),
                error: Vec::new(),
                stderr: Vec::new(),
                lines: Vec::new(),
            });
        } else if let Some(v) = line.strip_prefix("# command: ") {
            command = Some(v.to_string());
        } else if let Some(v) = line.strip_prefix("# exiftool-version: ") {
            version = Some(v.to_string());
        } else if let Some(v) = line.strip_prefix("# corpus: ") {
            corpus = Some(v.to_string());
        } else if let Some(v) = line.strip_prefix("# outcome: ") {
            sections
                .last_mut()
                .ok_or_else(|| bad("an outcome before the first section"))?
                .outcome = Some(v.to_string());
        } else if let Some(v) = line.strip_prefix("# filetype: ") {
            sections
                .last_mut()
                .ok_or_else(|| bad("a filetype line before the first section"))?
                .filetype
                .push(v.to_string());
        } else if let Some(v) = line.strip_prefix("# error: ") {
            sections
                .last_mut()
                .ok_or_else(|| bad("an error line before the first section"))?
                .error
                .push(v.to_string());
        } else if let Some(v) = line.strip_prefix("# stderr: ") {
            sections
                .last_mut()
                .ok_or_else(|| bad("a stderr line before the first section"))?
                .stderr
                .push(v.to_string());
        } else if line.starts_with('#') || line.is_empty() {
            continue;
        } else {
            let mut f = line.split('\t');
            let (Some(group), Some(id), Some(name), None) =
                (f.next(), f.next(), f.next(), f.next())
            else {
                return Err(bad(&format!(
                    "a line that is not group<TAB>id<TAB>name: {line:?}"
                )));
            };
            let id = parse_id(id).ok_or_else(|| ParseError::BadId(line.to_string()))?;
            sections
                .last_mut()
                .ok_or_else(|| bad("a tag line before the first section"))?
                .lines
                .push(Line {
                    group: group.to_string(),
                    id,
                    name: name.to_string(),
                });
        }
    }
    Ok(RecordFile {
        command: command.ok_or_else(|| bad("no command header"))?,
        version: version.ok_or_else(|| bad("no version header"))?,
        corpus: corpus.ok_or_else(|| bad("no corpus header"))?,
        sections,
    })
}

// ── the table, written by hand from the build's own measurement ─────────────

/// The fourteen entries of the IFD0 and Exif IFD of `exif-basic-le` that
/// ExifTool does not list when the Exif segment follows the scan or ends the
/// file (Class F), in sorted order.
const EXIF_BASIC_LE_ENTRIES: &[(&str, u16, usize)] = &[
    ("ExifIFD", 0x829d, 1),
    ("ExifIFD", 0x8827, 1),
    ("ExifIFD", 0x9003, 1),
    ("ExifIFD", 0x9204, 1),
    ("IFD0", 0x0100, 1),
    ("IFD0", 0x0101, 1),
    ("IFD0", 0x010f, 1),
    ("IFD0", 0x0110, 1),
    ("IFD0", 0x0112, 1),
    ("IFD0", 0x011a, 1),
    ("IFD0", 0x0131, 1),
    ("IFD0", 0x0132, 1),
    ("IFD0", 0x013b, 1),
    ("IFD0", 0x8298, 1),
];

const Q_UNREADABLE: &str = "exiftool-omits-entries-with-unreadable-values";
const Q_REVISITED: &str = "exiftool-rereads-a-revisited-ifd";
const Q_LIMITS: &str = "audit-depth-limit-and-ifd-caps-differ-from-exiftool";
const Q_REGIONS: &str = "exiftool-lists-no-group-for-undecodable-regions";
const Q_AFTER_SCAN: &str = "exiftool-ignores-exif-after-scan";
const Q_AT_EOF: &str = "exiftool-drops-exif-when-last-segment-ends-at-eof";
const Q_17TH: &str = "exiftool-reads-17th-exif-block";

/// A region-only divergence (Class R).
const fn region_only(
    fixture: &'static str,
    regions: &'static [RegionKind],
    measured: &'static str,
) -> Divergence {
    Divergence {
        fixture,
        class: Class::R,
        ours_only: &[],
        theirs_only: &[],
        regions_ours_only: regions,
        regions_theirs_only: &[],
        text_ours_only: 0,
        text_theirs_only: 0,
        trailer_ours_only: 0,
        trailer_theirs_only: 0,
        bad_ours_only: 0,
        bad_theirs_only: 0,
        right_side: Side::Ours,
        question: Q_REGIONS,
        ours_hides: false,
        measured,
    }
}

/// An entries-only divergence with the other sets empty.
const fn entries(
    fixture: &'static str,
    class: Class,
    ours_only: &'static [(&'static str, u16, usize)],
    theirs_only: &'static [(&'static str, u16, usize)],
    right_side: Side,
    question: &'static str,
    measured: &'static str,
) -> Divergence {
    Divergence {
        fixture,
        class,
        ours_only,
        theirs_only,
        regions_ours_only: &[],
        regions_theirs_only: &[],
        text_ours_only: 0,
        text_theirs_only: 0,
        trailer_ours_only: 0,
        trailer_theirs_only: 0,
        bad_ours_only: 0,
        bad_theirs_only: 0,
        right_side,
        question,
        // Derived, never typed: ExifTool lists something we do not.
        ours_hides: !theirs_only.is_empty(),
        measured,
    }
}

/// The exact difference of a PNG or WebP input (SPEC-036), every set given;
/// `ours_hides` is derived like the other constructors'.
#[allow(clippy::too_many_arguments)]
const fn shape(
    fixture: &'static str,
    ours_only: &'static [(&'static str, u16, usize)],
    theirs_only: &'static [(&'static str, u16, usize)],
    regions_ours_only: &'static [RegionKind],
    regions_theirs_only: &'static [RegionKind],
    text: (usize, usize),
    right_side: Side,
    question: &'static str,
    measured: &'static str,
) -> Divergence {
    Divergence {
        fixture,
        class: Class::P,
        ours_only,
        theirs_only,
        regions_ours_only,
        regions_theirs_only,
        text_ours_only: text.0,
        text_theirs_only: text.1,
        trailer_ours_only: 0,
        trailer_theirs_only: 0,
        bad_ours_only: 0,
        bad_theirs_only: 0,
        right_side,
        question,
        ours_hides: !theirs_only.is_empty() || !regions_theirs_only.is_empty() || text.1 > 0,
        measured,
    }
}

/// A PNG divergence in the Trailer bucket (b) and the unparseable-chunk bucket
/// (c), and optionally regions only we list; everything else empty. The
/// `hides` flag is derived from the ExifTool-more count of bucket (c) only.
const fn shape_buckets(
    fixture: &'static str,
    regions_ours_only: &'static [RegionKind],
    trailer: (usize, usize),
    bad: (usize, usize),
    right_side: Side,
    question: &'static str,
    measured: &'static str,
) -> Divergence {
    Divergence {
        fixture,
        class: Class::P,
        ours_only: &[],
        theirs_only: &[],
        regions_ours_only,
        regions_theirs_only: &[],
        text_ours_only: 0,
        text_theirs_only: 0,
        trailer_ours_only: trailer.0,
        trailer_theirs_only: trailer.1,
        bad_ours_only: bad.0,
        bad_theirs_only: bad.1,
        right_side,
        question,
        // A `Trailer` line can be the contents of a region we located (an
        // invalid XMP's `TagY`), so bucket (b) alone is not a hidden entry.
        ours_hides: bad.1 > 0,
        measured,
    }
}

/// Every input whose inventory differs from ExifTool's 13.55, with the exact
/// difference, measured by the SPEC-013 build (`exiftool -a -u -G1 -H -s`; the
/// listings are in `tests/oracle-fixtures/exiftool-inventory/`). Rows are keyed
/// by the canonical `<corpus>/<name>` of the first input with the bytes.
pub const KNOWN_DIVERGENCES: &[Divergence] = &[
    // Class A: an entry whose value is unreadable (payload or count runs past
    // the end). ExifTool lists nothing for it; we list it (an entry is evidence
    // even when its value cannot be read).
    entries(
        "seed-tiff_ifd/ascii-count-past-eof",
        Class::A,
        &[
            ("IFD0", 0x010f, 1),
            ("IFD0", 0x0110, 1),
            ("IFD0", 0x0131, 1),
            ("IFD0", 0x0132, 1),
            ("IFD0", 0x013b, 1),
        ],
        &[],
        Side::Ours,
        Q_UNREADABLE,
        "ExifTool lists no IFD0 tag (five ASCII entries whose count runs past the end)",
    ),
    entries(
        "seed-tiff_ifd/count-overflow",
        Class::A,
        &[
            ("IFD0", 0x02bd, 1),
            ("IFD0", 0x02be, 1),
            ("IFD0", 0x02bf, 1),
            ("IFD0", 0x02c1, 1),
        ],
        &[],
        Side::Ours,
        Q_UNREADABLE,
        "ExifTool lists no IFD0 tag (entries 0x02bc to 0x02c1 with a count that overflows)",
    ),
    entries(
        "seed-tiff_ifd/count-overflow-be",
        Class::A,
        &[
            ("IFD0", 0x02bd, 1),
            ("IFD0", 0x02be, 1),
            ("IFD0", 0x02bf, 1),
            ("IFD0", 0x02c1, 1),
        ],
        &[],
        Side::Ours,
        Q_UNREADABLE,
        "ExifTool lists no IFD0 tag (big-endian twin of count-overflow)",
    ),
    entries(
        "seed-tiff_ifd/payload-past-eof",
        Class::A,
        &[("IFD0", 0x02bd, 1)],
        &[],
        Side::Ours,
        Q_UNREADABLE,
        "ExifTool lists no IFD0 tag (an out-of-line payload that starts past the end)",
    ),
    entries(
        "seed-tiff_ifd/payload-past-eof-be",
        Class::A,
        &[("IFD0", 0x02bd, 1)],
        &[],
        Side::Ours,
        Q_UNREADABLE,
        "ExifTool lists no IFD0 tag (big-endian twin of payload-past-eof)",
    ),
    // Class B: an IFD reached a second time. ExifTool re-reads the offset under
    // the second group; we visit an offset once (DEC-005). The second reading
    // is the same bytes (nothing new to strip), and the file is not clean
    // (CyclicIfd).
    entries(
        "seed-tiff_ifd/exif-points-at-ifd0",
        Class::B,
        &[],
        &[("ExifIFD", 0x0100, 1)],
        Side::Ours,
        Q_REVISITED,
        "ExifTool lists IFD0 0x0100 again as ExifIFD 0x0100 (the Exif pointer names IFD0)",
    ),
    entries(
        "seed-tiff_ifd/self-cycle",
        Class::B,
        &[],
        &[("IFD1", 0x0100, 1)],
        Side::Ours,
        Q_REVISITED,
        "ExifTool lists IFD0 0x0100 again as IFD1 0x0100 (IFD0's next-IFD word names IFD0)",
    ),
    // Class C: the depth limit. ExifTool lists three more nested SubIFD
    // entries than our eight levels reach; the file is not clean
    // (IfdDepthExceeded).
    entries(
        "seed-tiff_ifd/deep-nesting",
        Class::C,
        &[],
        &[("SubIFD*", 0x0100, 3)],
        Side::Neither,
        Q_LIMITS,
        "ExifTool lists 11 SubIFD 0x0100 entries, we list 8 (the depth limit)",
    ),
    // Class D: caps and budget. ExifTool keeps only the first 10 SubIFDs of an
    // array; we keep the entries within the len/12 budget. Two documented
    // limits; neither is the answer.
    entries(
        "seed-tiff_ifd/entry-budget-exact",
        Class::D,
        &[("SubIFD*", 0x0002, 1), ("SubIFD*", 0xffff, 3)],
        &[],
        Side::Neither,
        Q_LIMITS,
        "ExifTool lists none of the overlapping SubIFD entries that we list (entry budget)",
    ),
    entries(
        "seed-tiff_ifd/entry-budget-over",
        Class::D,
        &[("SubIFD*", 0x0003, 1), ("SubIFD*", 0xffff, 2)],
        &[],
        Side::Neither,
        Q_LIMITS,
        "ExifTool lists none of the overlapping SubIFD entries that we list (entry budget)",
    ),
    entries(
        "seed-tiff_ifd/overlapping-subifds",
        Class::D,
        &[("SubIFD*", 0x00ff, 255)],
        &[],
        Side::Neither,
        Q_LIMITS,
        "ExifTool lists no SubIFD entry (it keeps the first 10 of the SubIFDs array)",
    ),
    entries(
        "seed-audit/audit-many-overlapping-ifds",
        Class::D,
        &[("SubIFD*", 0x02ff, 767)],
        &[],
        Side::Neither,
        Q_LIMITS,
        "ExifTool lists no SubIFD entry (it keeps the first 10 of the SubIFDs array)",
    ),
    // Class E: not comparable. ExifTool does not return (about 9 GB in 5 s);
    // never run, recorded as "not run".
    entries(
        "seed-tiff_ifd/two-hop-cycle",
        Class::E,
        &[],
        &[],
        Side::Neither,
        "exiftool-two-hop-cycle-does-not-return",
        "not run: ExifTool does not return (Deep recursion on ProcessDirectory)",
    ),
    // Class F: JPEG shapes (SPEC-011 names).
    entries(
        "fixtures/jpeg-exif-after-scan",
        Class::F,
        EXIF_BASIC_LE_ENTRIES,
        &[],
        Side::Ours,
        Q_AFTER_SCAN,
        "ExifTool lists no EXIF tag (the APP1 follows the first SOS)",
    ),
    entries(
        "fixtures/jpeg-exif-last-segment-at-eof",
        Class::F,
        EXIF_BASIC_LE_ENTRIES,
        &[],
        Side::Ours,
        Q_AT_EOF,
        "ExifTool lists no EXIF tag (the APP1 is the last segment and the file ends there)",
    ),
    entries(
        "fixtures/jpeg-exif-before-and-after-scan",
        Class::F,
        &[("IFD0", 0x010f, 1)],
        &[],
        Side::Ours,
        Q_AFTER_SCAN,
        "ExifTool lists IFD0 0x010f once (the block before the scan); we list it twice",
    ),
    entries(
        "fixtures/jpeg-seventeen-exif-last-differs",
        Class::F,
        &[],
        &[("IFD0", 0x010f, 1)],
        Side::Neither,
        Q_17TH,
        "ExifTool lists IFD0 0x010f seventeen times, we list sixteen (the block cap)",
    ),
    entries(
        "seed-jpeg_segments/exif-after-scan",
        Class::F,
        &[
            ("ExifIFD", 0x9003, 1),
            ("GPS", 0x0001, 1),
            ("IFD0", 0x010f, 1),
        ],
        &[],
        Side::Ours,
        Q_AFTER_SCAN,
        "ExifTool lists no EXIF tag (the APP1 follows the first SOS)",
    ),
    entries(
        "seed-jpeg_segments/seventeen-exif",
        Class::F,
        &[],
        &[
            ("ExifIFD", 0x9003, 1),
            ("GPS", 0x0001, 1),
            ("IFD0", 0x010f, 1),
        ],
        Side::Neither,
        Q_17TH,
        "ExifTool lists seventeen copies of each tag, we list sixteen (the block cap)",
    ),
    // Class R: a located region whose payload ExifTool cannot decode.
    region_only(
        "fixtures/jpeg-icc-stub",
        &[RegionKind::Icc],
        "ExifTool lists nothing for a header-only ICC profile (zero tags)",
    ),
    region_only(
        "fixtures/jpeg-jumbf-stub",
        &[RegionKind::Jumbf],
        "ExifTool lists nothing for a bare jumb box",
    ),
    region_only(
        "seed-jpeg_segments/exif-and-xmp",
        &[RegionKind::Xmp],
        "ExifTool lists no XMP group for the minimal XMP payload",
    ),
    region_only(
        "seed-jpeg_segments/extended-xmp-pair",
        &[RegionKind::Xmp],
        "ExifTool lists no XMP group for the minimal XMP and extended-XMP payloads",
    ),
    region_only(
        "seed-jpeg_segments/extended-xmp-short",
        &[RegionKind::Xmp],
        "ExifTool lists no XMP group for the short extended-XMP chunk",
    ),
    region_only(
        "seed-audit/audit-full-house-jpeg",
        &[RegionKind::Icc, RegionKind::Jumbf],
        "ExifTool lists no ICC or JUMBF group for the stub payloads of the full-house JPEG",
    ),
    region_only(
        "seed-jpeg_segments/icc-chunks-mismatch",
        &[RegionKind::Icc],
        "ExifTool lists no ICC group for the mismatched ICC chunks",
    ),
    region_only(
        "seed-jpeg_segments/icc-chunks-ok",
        &[RegionKind::Icc],
        "ExifTool lists no ICC group for the minimal ICC chunks",
    ),
    // SPEC-019 / DEC-012 section 1: every `Photoshop 3.0` APP13 segment is an
    // `Iptc` region, whether or not a 0x0404 resource parses inside it. This
    // seed's APP13 segment holds no IPTC dataset, so ExifTool prints no IPTC
    // group: Iptc joins the pin (it was matched before DEC-012).
    region_only(
        "seed-jpeg_segments/icc-iptc-jumbf",
        &[RegionKind::Icc, RegionKind::Iptc, RegionKind::Jumbf],
        "ExifTool lists no ICC or JUMBF group for the minimal payloads, and (DEC-012: every Photoshop segment is a region) no IPTC group for the APP13 segment that holds no IPTC dataset",
    ),
    // SPEC-019 / DEC-012 section 1: a Photoshop segment without a 0x0404
    // resource is now an `Iptc` region (it was none before); ExifTool prints no
    // IPTC group for it. New pin, a consequence of the DEC, not a bug.
    region_only(
        "fixtures/jpeg-iptc-without-0404",
        &[RegionKind::Iptc],
        "DEC-012: every Photoshop 3.0 APP13 segment is an Iptc region; this one holds only non-IPTC resources and ExifTool prints no IPTC group",
    ),
    region_only(
        "seed-jpeg_segments/icc-seq-zero",
        &[RegionKind::Icc],
        "ExifTool lists no ICC group for the sequence-zero ICC chunk",
    ),
    region_only(
        "seed-jpeg_segments/iptc-8bim",
        &[RegionKind::Iptc],
        "ExifTool lists only Photoshop 0x0408 (its 0x0404 resource holds no IPTC dataset, so ExifTool prints no IPTC group)",
    ),
    region_only(
        "seed-jpeg_segments/iptc-truncated-resource",
        &[RegionKind::Iptc],
        "ExifTool lists no IPTC group for the truncated resource",
    ),
    region_only(
        "seed-jpeg_segments/jumbf-header",
        &[RegionKind::Jumbf],
        "ExifTool lists no JUMBF group for the header-only JUMBF segment",
    ),
    region_only(
        "seed-jpeg_segments/xmp-and-extended-xmp",
        &[RegionKind::Xmp],
        "ExifTool lists no XMP group for the minimal XMP payloads",
    ),
    // SPEC-036: the png-webp corpus. Every row is a measured difference of the
    // audit from ExifTool 13.55 on a PNG or a WebP (Class P); the listings are in
    // `tests/oracle-fixtures/exiftool-inventory/png-webp.txt`.
    shape(
        "png-webp/png-xmp-itxt-flag-2",
        &[],
        &[],
        &[RegionKind::Xmp],
        &[],
        (0, 0),
        Side::Neither,
        "png-xmp-flag-2-located-not-read",
        "ExifTool prints [PNG] XMP (Error inflating) and no XMP group; the audit locates an Xmp region",
    ),
    shape(
        "png-webp/png-iccp-bad-header",
        &[],
        &[],
        &[RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "png-iccp-located-no-exiftool-group",
        "ExifTool prints ProfileName and ICC_Profile in group PNG (Error inflating iCCP, or Bad length ICC_Profile) and no ICC group; the audit locates an Icc region",
    ),
    shape(
        "png-webp/png-raw-exif-text",
        &[],
        &[("ExifIFD", 0x829d, 1), ("ExifIFD", 0x8827, 1), ("ExifIFD", 0x9003, 1), ("ExifIFD", 0x9204, 1), ("IFD0", 0x0100, 1), ("IFD0", 0x0101, 1), ("IFD0", 0x010f, 1), ("IFD0", 0x0110, 1), ("IFD0", 0x0112, 1), ("IFD0", 0x011a, 1), ("IFD0", 0x0131, 1), ("IFD0", 0x0132, 1), ("IFD0", 0x013b, 1), ("IFD0", 0x8298, 1)],
        &[],
        &[],
        (0, 0),
        Side::Theirs,
        "png-raw-profile-not-decoded",
        "ExifTool decodes the raw EXIF profile into IFD0, ExifIFD and GPS entries; the audit lists a RawProfile region only",
    ),
    shape(
        "png-webp/png-raw-exif-ztxt",
        &[],
        &[("ExifIFD", 0x829d, 1), ("ExifIFD", 0x8827, 1), ("ExifIFD", 0x9003, 1), ("ExifIFD", 0x9204, 1), ("IFD0", 0x0100, 1), ("IFD0", 0x0101, 1), ("IFD0", 0x010f, 1), ("IFD0", 0x0110, 1), ("IFD0", 0x0112, 1), ("IFD0", 0x011a, 1), ("IFD0", 0x0131, 1), ("IFD0", 0x0132, 1), ("IFD0", 0x013b, 1), ("IFD0", 0x8298, 1)],
        &[],
        &[],
        (0, 0),
        Side::Theirs,
        "png-raw-profile-not-decoded",
        "ExifTool decodes the raw EXIF profile into IFD0, ExifIFD and GPS entries; the audit lists a RawProfile region only",
    ),
    shape(
        "png-webp/png-raw-exif-itxt",
        &[],
        &[("ExifIFD", 0x829d, 1), ("ExifIFD", 0x8827, 1), ("ExifIFD", 0x9003, 1), ("ExifIFD", 0x9204, 1), ("IFD0", 0x0100, 1), ("IFD0", 0x0101, 1), ("IFD0", 0x010f, 1), ("IFD0", 0x0110, 1), ("IFD0", 0x0112, 1), ("IFD0", 0x011a, 1), ("IFD0", 0x0131, 1), ("IFD0", 0x0132, 1), ("IFD0", 0x013b, 1), ("IFD0", 0x8298, 1)],
        &[],
        &[],
        (0, 0),
        Side::Theirs,
        "png-raw-profile-not-decoded",
        "ExifTool decodes the raw EXIF profile into IFD0, ExifIFD and GPS entries; the audit lists a RawProfile region only",
    ),
    shape(
        "png-webp/png-raw-xmp-text",
        &[],
        &[],
        &[],
        &[RegionKind::Xmp],
        (0, 0),
        Side::Theirs,
        "png-raw-profile-not-decoded",
        "ExifTool decodes the raw XMP profile into an XMP group; the audit lists a RawProfile region only",
    ),
    shape(
        "png-webp/png-raw-xmp-ztxt",
        &[],
        &[],
        &[],
        &[RegionKind::Xmp],
        (0, 0),
        Side::Theirs,
        "png-raw-profile-not-decoded",
        "ExifTool decodes the raw XMP profile into an XMP group; the audit lists a RawProfile region only",
    ),
    shape(
        "png-webp/png-raw-xmp-itxt",
        &[],
        &[],
        &[],
        &[RegionKind::Xmp],
        (0, 0),
        Side::Theirs,
        "png-raw-profile-not-decoded",
        "ExifTool decodes the raw XMP profile into an XMP group; the audit lists a RawProfile region only",
    ),
    shape(
        "png-webp/png-exif-and-raw-exif",
        &[],
        &[("IFD0", 0x010f, 1)],
        &[],
        &[],
        (0, 0),
        Side::Theirs,
        "png-raw-profile-not-decoded",
        "ExifTool decodes the raw EXIF profile as well as the eXIf block and lists IFD0 Make once more; the audit lists a RawProfile region only",
    ),
    shape(
        "png-webp/webp-xmp-empty",
        &[],
        &[],
        &[RegionKind::Xmp],
        &[],
        (0, 0),
        Side::Neither,
        "webp-xmp-content-not-parsed",
        "ExifTool lists no XMP group for the XMP chunk (empty, garbage or an unparsable packet); the audit locates an Xmp region",
    ),
    shape(
        "png-webp/webp-xmp-nul-id-empty",
        &[],
        &[],
        &[RegionKind::Xmp],
        &[],
        (0, 0),
        Side::Neither,
        "webp-xmp-content-not-parsed",
        "ExifTool lists no XMP group for the XMP chunk (empty, garbage or an unparsable packet); the audit locates an Xmp region",
    ),
    shape(
        "png-webp/webp-xmp-nul-id-1-bytes",
        &[],
        &[],
        &[RegionKind::Xmp],
        &[],
        (0, 0),
        Side::Neither,
        "webp-xmp-content-not-parsed",
        "ExifTool lists no XMP group for the XMP chunk (empty, garbage or an unparsable packet); the audit locates an Xmp region",
    ),
    shape(
        "png-webp/webp-xmp-nul-id-2-bytes",
        &[],
        &[],
        &[RegionKind::Xmp],
        &[],
        (0, 0),
        Side::Neither,
        "webp-xmp-content-not-parsed",
        "ExifTool lists no XMP group for the XMP chunk (empty, garbage or an unparsable packet); the audit locates an Xmp region",
    ),
    shape(
        "png-webp/webp-xmp-nul-id-3-bytes",
        &[],
        &[],
        &[RegionKind::Xmp],
        &[],
        (0, 0),
        Side::Neither,
        "webp-xmp-content-not-parsed",
        "ExifTool lists no XMP group for the XMP chunk (empty, garbage or an unparsable packet); the audit locates an Xmp region",
    ),
    shape(
        "png-webp/webp-xmp-nul-id-4-bytes",
        &[],
        &[],
        &[RegionKind::Xmp],
        &[],
        (0, 0),
        Side::Neither,
        "webp-xmp-content-not-parsed",
        "ExifTool lists no XMP group for the XMP chunk (empty, garbage or an unparsable packet); the audit locates an Xmp region",
    ),
    shape(
        "png-webp/webp-xmp-nul-id-5-bytes",
        &[],
        &[],
        &[RegionKind::Xmp],
        &[],
        (0, 0),
        Side::Neither,
        "webp-xmp-content-not-parsed",
        "ExifTool lists no XMP group for the XMP chunk (empty, garbage or an unparsable packet); the audit locates an Xmp region",
    ),
    shape(
        "png-webp/webp-xmp-nul-id-6-bytes",
        &[],
        &[],
        &[RegionKind::Xmp],
        &[],
        (0, 0),
        Side::Neither,
        "webp-xmp-content-not-parsed",
        "ExifTool lists no XMP group for the XMP chunk (empty, garbage or an unparsable packet); the audit locates an Xmp region",
    ),
    shape(
        "png-webp/webp-xmp-nul-id-7-bytes",
        &[],
        &[],
        &[RegionKind::Xmp],
        &[],
        (0, 0),
        Side::Neither,
        "webp-xmp-content-not-parsed",
        "ExifTool lists no XMP group for the XMP chunk (empty, garbage or an unparsable packet); the audit locates an Xmp region",
    ),
    shape(
        "png-webp/webp-xmp-garbage",
        &[],
        &[],
        &[RegionKind::Xmp],
        &[],
        (0, 0),
        Side::Neither,
        "webp-xmp-content-not-parsed",
        "ExifTool lists no XMP group for the XMP chunk (empty, garbage or an unparsable packet); the audit locates an Xmp region",
    ),
    shape(
        "png-webp/webp-icc-garbage",
        &[],
        &[],
        &[RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "webp-iccp-profile-not-validated",
        "ExifTool lists no ICC group for the ICCP chunk (Bad length ICC_Profile or no profile data); the audit locates an Icc region",
    ),
    shape(
        "png-webp/webp-icc-stub-132",
        &[],
        &[],
        &[RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "webp-iccp-profile-not-validated",
        "ExifTool lists no ICC group for the ICCP chunk (Bad length ICC_Profile or no profile data); the audit locates an Icc region",
    ),
    shape(
        "png-webp/webp-icc-empty",
        &[],
        &[],
        &[RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "webp-iccp-profile-not-validated",
        "ExifTool lists no ICC group for the ICCP chunk (Bad length ICC_Profile or no profile data); the audit locates an Icc region",
    ),
    shape(
        "png-webp/webp-icc-header-only",
        &[],
        &[],
        &[RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "webp-iccp-profile-not-validated",
        "ExifTool lists no ICC group for the ICCP chunk (Bad length ICC_Profile or no profile data); the audit locates an Icc region",
    ),
    shape(
        "png-webp/webp-icc-zero-tags",
        &[],
        &[],
        &[RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "webp-iccp-profile-not-validated",
        "ExifTool lists no ICC group for the ICCP chunk (Bad length ICC_Profile or no profile data); the audit locates an Icc region",
    ),
    shape(
        "png-webp/webp-exif-16-then-gps",
        &[],
        &[("GPS", 0x0001, 1), ("GPS", 0x0002, 1), ("GPS", 0x0003, 1), ("GPS", 0x0004, 1)],
        &[],
        &[],
        (0, 0),
        Side::Neither,
        "webp-exif-block-cap",
        "ExifTool lists the GPS entries of the seventeenth EXIF block; the audit lists sixteen blocks",
    ),
    shape(
        "png-webp/webp-null-chunk-before-exif",
        &[("IFD0", 0x010f, 1), ("IFD0", 0x0110, 1)],
        &[],
        &[],
        &[],
        (0, 0),
        Side::Ours,
        "webp-null-chunk-not-a-stop",
        "ExifTool stops at the NULL chunk and lists no IFD0 entry; the audit walks past it and lists Make and Model",
    ),
    shape(
        "png-webp/webp-header-rifx",
        &[],
        &[("IFD0", 0x010f, 1)],
        &[],
        &[],
        (0, 0),
        Side::Theirs,
        "webp-riff-other-forms-read-by-exiftool",
        "ExifTool reads the EXIF chunk of this RIFF form (RIFX, WAVE or AVI) and lists IFD0 Make; the audit does not take it for a WebP",
    ),
    shape(
        "png-webp/webp-header-wave",
        &[],
        &[("IFD0", 0x010f, 1)],
        &[],
        &[],
        (0, 0),
        Side::Theirs,
        "webp-riff-other-forms-read-by-exiftool",
        "ExifTool reads the EXIF chunk of this RIFF form (RIFX, WAVE or AVI) and lists IFD0 Make; the audit does not take it for a WebP",
    ),
    shape(
        "png-webp/webp-header-avi",
        &[],
        &[("IFD0", 0x010f, 1)],
        &[],
        &[],
        (0, 0),
        Side::Theirs,
        "webp-riff-other-forms-read-by-exiftool",
        "ExifTool reads the EXIF chunk of this RIFF form (RIFX, WAVE or AVI) and lists IFD0 Make; the audit does not take it for a WebP",
    ),
    shape(
        "png-webp/png-shape-iccp-and-plte",
        &[],
        &[],
        &[RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "png-iccp-located-no-exiftool-group",
        "ExifTool prints ProfileName and ICC_Profile in group PNG (Error inflating iCCP, or Bad length ICC_Profile) and no ICC group; the audit locates an Icc region",
    ),
    shape_buckets(
        "png-webp/png-shape-bad-crc-texts-1100",
        &[],
        (0, 0),
        (0, 1100),
        Side::Theirs,
        "png-bad-text-chunk-not-listed",
        "ExifTool prints a TextualData, InternationalText or CompressedText tag for every text chunk it cannot parse, and keeps going past a chunk with a bad CRC; the audit walk halts at the first bad CRC (DEC-017), so it sees none of these chunks and issues no BadTextChunk for them",
    ),
    shape(
        "png-webp/png-shape-meta-iccp",
        &[],
        &[],
        &[RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "png-iccp-located-no-exiftool-group",
        "ExifTool prints ProfileName and ICC_Profile in group PNG (Error inflating iCCP, or Bad length ICC_Profile) and no ICC group; the audit locates an Icc region",
    ),
    shape(
        "png-webp/png-shape-meta-iccp-empty-name",
        &[],
        &[],
        &[RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "png-iccp-located-no-exiftool-group",
        "ExifTool prints ProfileName and ICC_Profile in group PNG (Error inflating iCCP, or Bad length ICC_Profile) and no ICC group; the audit locates an Icc region",
    ),
    shape_buckets(
        "png-webp/png-shape-meta-trailer-chunks",
        &[RegionKind::Xmp, RegionKind::Icc],
        (0, 1),
        (0, 0),
        Side::Neither,
        "png-after-iend-in-trailer",
        "after IEND the contents are not valid (an XMP whose body is <y/>, an iCCP that does not inflate), so ExifTool prints them as Trailer:TagY, Trailer:ProfileName and Trailer:ICC_Profile (no XMP or ICC group) beside the Trailer:Comment; the audit lists the Xmp and Icc regions it located (DEC-020) and the Text, so ExifTool has one more id-less Trailer line (the TagY) than the audit has Text regions after IEND",
    ),
    shape_buckets(
        "png-webp/png-shape-meta-halted-after-text",
        &[],
        (0, 0),
        (0, 1),
        Side::Theirs,
        "png-bad-text-chunk-not-listed",
        "ExifTool prints a TextualData tag for the text chunk after the chunk that halts the audit walk; the audit walk has halted by then (DEC-017), so it sees no such chunk and issues no BadTextChunk for it",
    ),
    shape(
        "png-webp/png-shape-meta-ztxt-xmp",
        &[],
        &[],
        &[RegionKind::Xmp],
        &[],
        (0, 0),
        Side::Neither,
        "png-xmp-content-not-parsed",
        "ExifTool prints no XMP group for the XML:com.adobe.xmp chunk (empty, invalid, an empty xmpmeta or a zTXt that does not inflate) and, where an iCCP is present, only ProfileName and ICC_Profile in group PNG; the audit locates an Xmp region (and the Icc region where there is an iCCP)",
    ),
    shape(
        "png-webp/png-extra-kw-xmp-plus-badtext",
        &[],
        &[],
        &[],
        &[],
        (1, 0),
        Side::Neither,
        "png-text-keyword-collides-with-chunk-tag-name",
        "a text chunk whose keyword is XMP prints [PNG] XMP, the name the by-name classification drops, beside a text chunk with no separator that both sides count in bucket (c): the collision shows on its own now, it no longer cancels against the TextualData",
    ),
    shape(
        "png-webp/png-extra-kw-xmp",
        &[],
        &[],
        &[],
        &[],
        (1, 0),
        Side::Neither,
        "png-text-keyword-collides-with-chunk-tag-name",
        "a text chunk whose keyword is XMP prints [PNG] XMP, the same name the by-name classification drops (a chunk tag or a raw profile), so the harness does not count ExifTool's line while the audit lists a Text region",
    ),
    shape(
        "png-webp/png-extra-kw-palette",
        &[],
        &[],
        &[],
        &[],
        (1, 0),
        Side::Neither,
        "png-text-keyword-collides-with-chunk-tag-name",
        "a text chunk whose keyword is Palette prints [PNG] Palette, the same name the by-name classification drops (a chunk tag or a raw profile), so the harness does not count ExifTool's line while the audit lists a Text region",
    ),
    shape(
        "png-webp/png-extra-kw-profilename",
        &[],
        &[],
        &[],
        &[],
        (1, 0),
        Side::Neither,
        "png-text-keyword-collides-with-chunk-tag-name",
        "a text chunk whose keyword is ProfileName prints [PNG] ProfileName, the same name the by-name classification drops (a chunk tag or a raw profile), so the harness does not count ExifTool's line while the audit lists a Text region",
    ),
    shape(
        "png-webp/png-extra-kw-icc-profile",
        &[],
        &[],
        &[],
        &[],
        (1, 0),
        Side::Neither,
        "png-text-keyword-collides-with-chunk-tag-name",
        "a text chunk whose keyword is ICC_Profile prints [PNG] ICC_Profile, the same name the by-name classification drops (a chunk tag or a raw profile), so the harness does not count ExifTool's line while the audit lists a Text region",
    ),
    shape(
        "png-webp/png-extra-kw-my-profile",
        &[],
        &[],
        &[],
        &[],
        (1, 0),
        Side::Neither,
        "png-text-keyword-collides-with-chunk-tag-name",
        "a text chunk whose keyword is My_Profile prints [PNG] My_Profile, the same name the by-name classification drops (a chunk tag or a raw profile), so the harness does not count ExifTool's line while the audit lists a Text region",
    ),
    shape(
        "png-webp/png-extra-kw-exif-profile",
        &[],
        &[],
        &[],
        &[],
        (1, 0),
        Side::Neither,
        "png-text-keyword-collides-with-chunk-tag-name",
        "a text chunk whose keyword is EXIF_Profile prints [PNG] EXIF_Profile, the same name the by-name classification drops (a chunk tag or a raw profile), so the harness does not count ExifTool's line while the audit lists a Text region",
    ),
    shape(
        "png-webp/png-extra-kw-rawprofiletypex",
        &[],
        &[],
        &[],
        &[],
        (1, 0),
        Side::Neither,
        "png-text-keyword-collides-with-chunk-tag-name",
        "a text chunk whose keyword is RawProfileTypeX prints [PNG] RawProfileTypeX, the same name the by-name classification drops (a chunk tag or a raw profile), so the harness does not count ExifTool's line while the audit lists a Text region",
    ),
    shape(
        "png-webp/png-extra-kw-raw-mixed-case",
        &[],
        &[],
        &[],
        &[],
        (1, 0),
        Side::Neither,
        "png-text-keyword-collides-with-chunk-tag-name",
        "a text chunk whose keyword is Raw Profile Type exif prints [PNG] RawProfileTypeExif, the same name the by-name classification drops (a chunk tag or a raw profile), so the harness does not count ExifTool's line while the audit lists a Text region",
    ),
    shape(
        "png-webp/png-extra-kw-gamma",
        &[],
        &[],
        &[],
        &[],
        (1, 0),
        Side::Neither,
        "png-text-keyword-collides-with-chunk-tag-name",
        "a text chunk whose keyword is Gamma prints [PNG] Gamma, the same name the by-name classification drops (a chunk tag or a raw profile), so the harness does not count ExifTool's line while the audit lists a Text region",
    ),
    shape(
        "png-webp/png-extra-raw-exif-gps-text",
        &[],
        &[("ExifIFD", 0x829d, 1), ("ExifIFD", 0x8827, 1), ("ExifIFD", 0x9003, 1), ("ExifIFD", 0x9204, 1), ("GPS", 0x0001, 1), ("GPS", 0x0002, 1), ("GPS", 0x0003, 1), ("GPS", 0x0004, 1), ("IFD0", 0x0100, 1), ("IFD0", 0x0101, 1), ("IFD0", 0x010f, 1), ("IFD0", 0x0110, 1), ("IFD0", 0x0112, 1), ("IFD0", 0x011a, 1), ("IFD0", 0x0131, 1), ("IFD0", 0x0132, 1), ("IFD0", 0x013b, 1), ("IFD0", 0x8298, 1)],
        &[],
        &[],
        (0, 0),
        Side::Theirs,
        "png-raw-profile-not-decoded",
        "ExifTool decodes the whole raw EXIF profile, GPS entries included, into IFD0, ExifIFD and GPS; the audit lists a RawProfile region only",
    ),
    shape(
        "png-webp/png-extra-raw-lower-exif-gps-text",
        &[],
        &[("ExifIFD", 0x829d, 1), ("ExifIFD", 0x8827, 1), ("ExifIFD", 0x9003, 1), ("ExifIFD", 0x9204, 1), ("GPS", 0x0001, 1), ("GPS", 0x0002, 1), ("GPS", 0x0003, 1), ("GPS", 0x0004, 1), ("IFD0", 0x0100, 1), ("IFD0", 0x0101, 1), ("IFD0", 0x010f, 1), ("IFD0", 0x0110, 1), ("IFD0", 0x0112, 1), ("IFD0", 0x011a, 1), ("IFD0", 0x0131, 1), ("IFD0", 0x0132, 1), ("IFD0", 0x013b, 1), ("IFD0", 0x8298, 1)],
        &[],
        &[],
        (0, 0),
        Side::Theirs,
        "png-raw-profile-not-decoded",
        "ExifTool decodes the whole raw EXIF profile, GPS entries included, into IFD0, ExifIFD and GPS; the audit lists a RawProfile region only",
    ),
    shape(
        "png-webp/png-extra-raw-lower-exif-gps-ztxt",
        &[],
        &[("ExifIFD", 0x829d, 1), ("ExifIFD", 0x8827, 1), ("ExifIFD", 0x9003, 1), ("ExifIFD", 0x9204, 1), ("GPS", 0x0001, 1), ("GPS", 0x0002, 1), ("GPS", 0x0003, 1), ("GPS", 0x0004, 1), ("IFD0", 0x0100, 1), ("IFD0", 0x0101, 1), ("IFD0", 0x010f, 1), ("IFD0", 0x0110, 1), ("IFD0", 0x0112, 1), ("IFD0", 0x011a, 1), ("IFD0", 0x0131, 1), ("IFD0", 0x0132, 1), ("IFD0", 0x013b, 1), ("IFD0", 0x8298, 1)],
        &[],
        &[],
        (0, 0),
        Side::Theirs,
        "png-raw-profile-not-decoded",
        "ExifTool decodes the whole raw EXIF profile, GPS entries included, into IFD0, ExifIFD and GPS; the audit lists a RawProfile region only",
    ),
    shape(
        "png-webp/png-extra-raw-lower-exif-gps-itxt",
        &[],
        &[("ExifIFD", 0x829d, 1), ("ExifIFD", 0x8827, 1), ("ExifIFD", 0x9003, 1), ("ExifIFD", 0x9204, 1), ("GPS", 0x0001, 1), ("GPS", 0x0002, 1), ("GPS", 0x0003, 1), ("GPS", 0x0004, 1), ("IFD0", 0x0100, 1), ("IFD0", 0x0101, 1), ("IFD0", 0x010f, 1), ("IFD0", 0x0110, 1), ("IFD0", 0x0112, 1), ("IFD0", 0x011a, 1), ("IFD0", 0x0131, 1), ("IFD0", 0x0132, 1), ("IFD0", 0x013b, 1), ("IFD0", 0x8298, 1)],
        &[],
        &[],
        (0, 0),
        Side::Theirs,
        "png-raw-profile-not-decoded",
        "ExifTool decodes the whole raw EXIF profile, GPS entries included, into IFD0, ExifIFD and GPS; the audit lists a RawProfile region only",
    ),
    shape(
        "png-webp/png-extra-raw-lower-app1-gps-text",
        &[],
        &[("ExifIFD", 0x829d, 1), ("ExifIFD", 0x8827, 1), ("ExifIFD", 0x9003, 1), ("ExifIFD", 0x9204, 1), ("GPS", 0x0001, 1), ("GPS", 0x0002, 1), ("GPS", 0x0003, 1), ("GPS", 0x0004, 1), ("IFD0", 0x0100, 1), ("IFD0", 0x0101, 1), ("IFD0", 0x010f, 1), ("IFD0", 0x0110, 1), ("IFD0", 0x0112, 1), ("IFD0", 0x011a, 1), ("IFD0", 0x0131, 1), ("IFD0", 0x0132, 1), ("IFD0", 0x013b, 1), ("IFD0", 0x8298, 1)],
        &[],
        &[],
        (0, 0),
        Side::Theirs,
        "png-raw-profile-not-decoded",
        "ExifTool decodes the whole raw EXIF profile, GPS entries included, into IFD0, ExifIFD and GPS; the audit lists a RawProfile region only",
    ),
    shape(
        "png-webp/png-extra-raw-exif-gps-ztxt",
        &[],
        &[("ExifIFD", 0x829d, 1), ("ExifIFD", 0x8827, 1), ("ExifIFD", 0x9003, 1), ("ExifIFD", 0x9204, 1), ("GPS", 0x0001, 1), ("GPS", 0x0002, 1), ("GPS", 0x0003, 1), ("GPS", 0x0004, 1), ("IFD0", 0x0100, 1), ("IFD0", 0x0101, 1), ("IFD0", 0x010f, 1), ("IFD0", 0x0110, 1), ("IFD0", 0x0112, 1), ("IFD0", 0x011a, 1), ("IFD0", 0x0131, 1), ("IFD0", 0x0132, 1), ("IFD0", 0x013b, 1), ("IFD0", 0x8298, 1)],
        &[],
        &[],
        (0, 0),
        Side::Theirs,
        "png-raw-profile-not-decoded",
        "ExifTool decodes the whole raw EXIF profile, GPS entries included, into IFD0, ExifIFD and GPS; the audit lists a RawProfile region only",
    ),
    shape(
        "png-webp/png-extra-raw-exif-gps-itxt",
        &[],
        &[("ExifIFD", 0x829d, 1), ("ExifIFD", 0x8827, 1), ("ExifIFD", 0x9003, 1), ("ExifIFD", 0x9204, 1), ("GPS", 0x0001, 1), ("GPS", 0x0002, 1), ("GPS", 0x0003, 1), ("GPS", 0x0004, 1), ("IFD0", 0x0100, 1), ("IFD0", 0x0101, 1), ("IFD0", 0x010f, 1), ("IFD0", 0x0110, 1), ("IFD0", 0x0112, 1), ("IFD0", 0x011a, 1), ("IFD0", 0x0131, 1), ("IFD0", 0x0132, 1), ("IFD0", 0x013b, 1), ("IFD0", 0x8298, 1)],
        &[],
        &[],
        (0, 0),
        Side::Theirs,
        "png-raw-profile-not-decoded",
        "ExifTool decodes the whole raw EXIF profile, GPS entries included, into IFD0, ExifIFD and GPS; the audit lists a RawProfile region only",
    ),
    shape(
        "png-webp/png-shape-meta-itxt-flag-2",
        &[],
        &[],
        &[RegionKind::Xmp],
        &[],
        (0, 0),
        Side::Neither,
        "png-xmp-flag-2-located-not-read",
        "ExifTool prints [PNG] XMP (Error inflating) and no XMP group; the audit locates an Xmp region",
    ),
    shape(
        "png-webp/png-shape-meta-iccp-name-80",
        &[],
        &[],
        &[RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "png-iccp-located-no-exiftool-group",
        "ExifTool prints ProfileName and ICC_Profile in group PNG (Error inflating iCCP, or Bad length ICC_Profile) and no ICC group; the audit locates an Icc region",
    ),
    shape(
        "png-webp/webp-shape-meta-xmp",
        &[],
        &[],
        &[RegionKind::Xmp],
        &[],
        (0, 0),
        Side::Neither,
        "webp-xmp-content-not-parsed",
        "ExifTool lists no XMP group for the XMP chunk (empty, garbage or an unparsable packet); the audit locates an Xmp region",
    ),
    shape(
        "png-webp/webp-shape-meta-iccp",
        &[],
        &[],
        &[RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "webp-iccp-profile-not-validated",
        "ExifTool lists no ICC group for the ICCP chunk (Bad length ICC_Profile or no profile data); the audit locates an Icc region",
    ),
    shape(
        "png-webp/webp-shape-meta-all-three",
        &[],
        &[],
        &[RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "webp-iccp-profile-not-validated",
        "ExifTool lists no ICC group for the ICCP chunk (Bad length ICC_Profile or no profile data); the audit locates an Icc region",
    ),
    shape(
        "png-webp/webp-shape-meta-flags-all-wrong",
        &[],
        &[],
        &[RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "webp-iccp-profile-not-validated",
        "ExifTool lists no ICC group for the ICCP chunk (Bad length ICC_Profile or no profile data); the audit locates an Icc region",
    ),
    shape(
        "png-webp/audit-audit-png-empty-regions",
        &[],
        &[],
        &[RegionKind::Xmp, RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "png-xmp-content-not-parsed",
        "ExifTool prints no XMP group for the XML:com.adobe.xmp chunk (empty, invalid, an empty xmpmeta or a zTXt that does not inflate) and, where an iCCP is present, only ProfileName and ICC_Profile in group PNG; the audit locates an Xmp region (and the Icc region where there is an iCCP)",
    ),
    shape(
        "png-webp/audit-audit-png-two-exif-regions",
        &[],
        &[],
        &[RegionKind::Xmp, RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "png-xmp-content-not-parsed",
        "ExifTool prints no XMP group for the XML:com.adobe.xmp chunk (empty, invalid, an empty xmpmeta or a zTXt that does not inflate) and, where an iCCP is present, only ProfileName and ICC_Profile in group PNG; the audit locates an Xmp region (and the Icc region where there is an iCCP)",
    ),
    shape(
        "png-webp/audit-audit-webp-empty-regions",
        &[],
        &[],
        &[RegionKind::Xmp, RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "webp-xmp-content-not-parsed",
        "ExifTool lists no XMP and no ICC group for the regions; the audit locates both",
    ),
    shape(
        "png-webp/audit-audit-webp-exif-xmp-icc",
        &[],
        &[],
        &[RegionKind::Xmp, RegionKind::Icc],
        &[],
        (0, 0),
        Side::Neither,
        "webp-xmp-content-not-parsed",
        "ExifTool lists no XMP and no ICC group for the regions; the audit locates both",
    ),
];

// ── SPEC-019: the Multi-Picture relation ─────────────────────────────────────

/// The relation on a well-formed Multi-Picture file: ExifTool lists one
/// `MPImage<n>` group per index entry, the primary (`MPImage1`) included, so
/// the number of groups is the number of our `EmbeddedImage` regions plus
/// `offset` ([`MPIMAGE_PRIMARY_OFFSET`]). `Err` names the disagreement.
pub fn check_embedded_relation(ours: usize, groups: usize, offset: usize) -> Result<(), String> {
    let want = ours.saturating_add(offset);
    if groups == want {
        Ok(())
    } else if groups < want {
        Err(format!(
            "an embedded image we list that ExifTool does not: {ours} regions, {groups} MPImage groups (want {want})"
        ))
    } else {
        Err(format!(
            "an MPImage group we do not list: {ours} regions, {groups} MPImage groups (want {want})"
        ))
    }
}
