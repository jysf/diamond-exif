//! The DEC-008 category table, as code (SPEC-012).
//!
//! DEC-008 is the normative statement; this file is the one place the table
//! lives in code. [`categorize`] is a `match` on `(kind, tag)` with no other
//! source, and the tests below carry the table again as data (typed out by
//! hand, deliberately not derived from [`categorize`]) and compare row by row.

use crate::tiff::IfdKind;

use super::RegionKind;

/// What kind of personal data a finding is (DEC-008).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Category {
    /// Where the picture was taken: every tag of a GPS IFD.
    Gps,
    /// Identifies one physical device: serial numbers, `ImageUniqueID`.
    DeviceId,
    /// Names a person.
    Authorship,
    /// Free text the author typed.
    FreeText,
    /// An embedded thumbnail.
    Thumbnail,
    /// A vendor block: present, not parsed.
    MakerNote,
    /// An XMP packet or extended-XMP part (not decoded).
    Xmp,
    /// An IPTC / Photoshop-resource block (not decoded).
    Iptc,
    /// A JUMBF box (not decoded, not identified as C2PA).
    Jumbf,
    /// When the picture was taken or edited, and timezone offsets.
    Timestamps,
    /// Make, model, lens make and model.
    CameraModel,
    /// What edited or produced the file.
    Software,
    /// An embedded colour profile.
    Icc,
    /// A Multi-Picture Format image stored inside the file (DEC-012): it can
    /// carry its own metadata.
    EmbeddedImage,
    /// Data the library does not understand (DEC-012): an unrecognised APPn
    /// segment or trailing bytes.
    OtherSegment,
    /// A copyright or rights notice the owner attached (DEC-008 amendment,
    /// SPEC-033). Kept by `AllPii`, removed by `All` and `Everything`.
    Rights,
}

/// How much a finding matters (DEC-008). `Low < Medium < High`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// Fingerprints, does not locate or identify.
    Low,
    /// Can name a person or hold anything.
    Medium,
    /// Locates or identifies a device.
    High,
}

impl Category {
    /// Every category, in DEC-008 table order.
    pub const ALL: [Category; 16] = [
        Category::Gps,
        Category::DeviceId,
        Category::Authorship,
        Category::FreeText,
        Category::Thumbnail,
        Category::MakerNote,
        Category::Xmp,
        Category::Iptc,
        Category::Jumbf,
        Category::Timestamps,
        Category::CameraModel,
        Category::Software,
        Category::Icc,
        Category::EmbeddedImage,
        Category::OtherSegment,
        Category::Rights,
    ];

    /// The category's severity (DEC-008).
    pub fn severity(self) -> Severity {
        match self {
            Category::Gps | Category::DeviceId => Severity::High,
            Category::Authorship
            | Category::FreeText
            | Category::Thumbnail
            | Category::MakerNote
            | Category::Xmp
            | Category::Iptc
            | Category::Jumbf
            | Category::EmbeddedImage
            | Category::OtherSegment
            | Category::Rights => Severity::Medium,
            Category::Timestamps | Category::CameraModel | Category::Software | Category::Icc => {
                Severity::Low
            }
        }
    }

    /// Whether the category is a block the library locates but does not decode
    /// (DEC-009, DEC-012): `Thumbnail`, `MakerNote`, `Xmp`, `Iptc`, `Jumbf`,
    /// `Icc`, `EmbeddedImage`, `OtherSegment`.
    pub fn is_block(self) -> bool {
        matches!(
            self,
            Category::Thumbnail
                | Category::MakerNote
                | Category::Xmp
                | Category::Iptc
                | Category::Jumbf
                | Category::Icc
                | Category::EmbeddedImage
                | Category::OtherSegment
        )
    }

    /// A stable lowercase identifier (`snake_case`) for reports.
    pub fn name(self) -> &'static str {
        match self {
            Category::Gps => "gps",
            Category::DeviceId => "device_id",
            Category::Authorship => "authorship",
            Category::FreeText => "free_text",
            Category::Thumbnail => "thumbnail",
            Category::MakerNote => "maker_note",
            Category::Xmp => "xmp",
            Category::Iptc => "iptc",
            Category::Jumbf => "jumbf",
            Category::Timestamps => "timestamps",
            Category::CameraModel => "camera_model",
            Category::Software => "software",
            Category::Icc => "icc",
            Category::EmbeddedImage => "embedded_image",
            Category::OtherSegment => "other_segment",
            Category::Rights => "rights",
        }
    }
}

impl Severity {
    /// A stable lowercase name for reports.
    pub fn name(self) -> &'static str {
        match self {
            Severity::Low => "low",
            Severity::Medium => "medium",
            Severity::High => "high",
        }
    }
}

/// The DEC-008 tag table (tag id to category), for the IFD kinds it covers.
///
/// An IFD of kind [`IfdKind::Gps`] is all [`Category::Gps`] whatever the id;
/// an [`IfdKind::Interop`] IFD yields nothing (DEC-008: the table is for
/// "non-GPS, non-Interop IFDs"). `0x0201` is a thumbnail only in an
/// [`IfdKind::Ifd1`]. The IFD1-with-strips rule (`0x0111` when `0x0201` is
/// absent) needs the whole IFD and is applied by [`super::audit`], not here.
/// `None` means inventory only.
pub fn categorize(kind: IfdKind, tag: u16) -> Option<Category> {
    match kind {
        IfdKind::Gps => return Some(Category::Gps),
        IfdKind::Interop => return None,
        IfdKind::Ifd1 if tag == 0x0201 => return Some(Category::Thumbnail),
        _ => {}
    }
    by_id(tag)
}

/// The id-decides rows of the table.
fn by_id(tag: u16) -> Option<Category> {
    match tag {
        // FreeText: ImageDescription, UserComment, XPTitle/XPComment/XPKeywords/
        // XPSubject, ImageTitle.
        0x010E | 0x9286 | 0x9C9B | 0x9C9C | 0x9C9E | 0x9C9F | 0xA436 => Some(Category::FreeText),
        // CameraModel: Make, Model, LensMake, LensModel.
        0x010F | 0x0110 | 0xA433 | 0xA434 => Some(Category::CameraModel),
        // DNG UniqueCameraModel, LocalizedCameraModel (DEC-008 amendment, SPEC-023).
        0xC614 | 0xC615 => Some(Category::CameraModel),
        // DNG OriginalRawFileName: a name a person chose, not a device id.
        0xC68B => Some(Category::FreeText),
        // Software: Software, CameraFirmware, RAWDevelopingSoftware,
        // ImageEditingSoftware, MetadataEditingSoftware.
        0x0131 | 0xA439..=0xA43C => Some(Category::Software),
        // Timestamps: DateTime, DateTimeOriginal, DateTimeDigitized, OffsetTime*,
        // SubSecTime*.
        0x0132 | 0x9003 | 0x9004 | 0x9010 | 0x9011 | 0x9012 | 0x9290 | 0x9291 | 0x9292 => {
            Some(Category::Timestamps)
        }
        // Authorship: Artist, CameraOwnerName, XPAuthor, Photographer, ImageEditor.
        0x013B | 0xA430 | 0x9C9D | 0xA437 | 0xA438 => Some(Category::Authorship),
        // Rights: Copyright (DEC-008 amendment, SPEC-033).
        0x8298 => Some(Category::Rights),
        // MakerNote; DNGPrivateData (Adobe MakN) is a copy of it.
        0x927C | 0xC634 => Some(Category::MakerNote),
        // DeviceId: ImageUniqueID, BodySerialNumber, LensSerialNumber,
        // CameraSerialNumber (DNG).
        0xA420 | 0xA431 | 0xA435 | 0xC62F => Some(Category::DeviceId),
        0x02BC => Some(Category::Xmp),
        // Iptc: IPTC-NAA, Photoshop resources.
        0x83BB | 0x8649 => Some(Category::Iptc),
        0x8773 => Some(Category::Icc),
        _ => None,
    }
}

/// The category of a region the JPEG layer located (DEC-008).
pub fn region_category(kind: RegionKind) -> Category {
    match kind {
        RegionKind::Xmp | RegionKind::ExtendedXmp => Category::Xmp,
        RegionKind::Iptc => Category::Iptc,
        RegionKind::Icc => Category::Icc,
        RegionKind::Jumbf | RegionKind::C2pa => Category::Jumbf,
        RegionKind::EmbeddedImage => Category::EmbeddedImage,
        RegionKind::Comment => Category::FreeText,
        RegionKind::JfifThumbnail => Category::Thumbnail,
        RegionKind::OtherApp | RegionKind::Trailer => Category::OtherSegment,
        // A raw profile and a PNG trailer are present, not parsed, and may hold
        // Exif (DEC-020).
        RegionKind::RawProfile => Category::OtherSegment,
        RegionKind::Time => Category::Timestamps,
        // A chunk whose Exif or XMP the library does not decode, and an opaque
        // binary chunk: present, not parsed (SPEC-037).
        RegionKind::Carrier | RegionKind::OtherChunk => Category::OtherSegment,
        // A text chunk is categorised by its keyword: the audit calls
        // `text_keyword_category`; this is the keyword-less default.
        RegionKind::Text => Category::FreeText,
    }
}

/// The PNG text keywords that are not free text (DEC-020), as data: one row per
/// keyword, in ExifTool's standard spelling. SPEC-033 re-homed `Copyright` to
/// `Rights` by editing its row (DEC-020 amendment).
const TEXT_KEYWORDS: [(&[u8], Category); 10] = [
    (b"Artist", Category::Authorship),
    (b"Author", Category::Authorship),
    (b"Copyright", Category::Rights),
    (b"Creation Time", Category::Timestamps),
    // ExifTool's two lowercase-spelled keywords (`PNG:CreateDate`,
    // `PNG:ModDate`): only the exact spelling names them (see the match rule).
    (b"create-date", Category::Timestamps),
    (b"modify-date", Category::Timestamps),
    (b"Software", Category::Software),
    // DEC-020 amendment (2026-11-24, SPEC-039): ExifTool's `PNG::TextualData`
    // table also has these three, found by the SPEC-039 build's keyword sweep.
    (b"Make", Category::CameraModel),
    (b"Model", Category::CameraModel),
    (b"TimeStamp", Category::Timestamps),
];

/// The category of a PNG text chunk (`tEXt`, `zTXt`, `iTXt`) by its keyword.
///
/// Match rule, MEASURED against ExifTool 13.55 (`-a -G1 -s -n`, SPEC-032 build)
/// for `tEXt`, `zTXt`, `iTXt` and compressed `iTXt`: ExifTool uppercases the
/// keyword's FIRST letter and then compares exactly. `author`, `copyright`,
/// `software` and `creation Time` map to the standard tags (`Author`,
/// `Copyright`, `Software`, `CreationTime`, the last one reformatted by `-d`),
/// while `AUTHOR`, `aUTHOR` (printed `AUTHOR`), `COPYRIGHT`, `SOFTWARE`,
/// `creation time`, `Creation time` and `CREATION TIME` do NOT: they print as
/// their own auto-named tags (`Creation time` prints `CreationTime` but is
/// not reformatted by `-d`). `warning` maps to the standard `PNGWarning`.
/// Every other keyword is [`Category::FreeText`].
///
/// The rule, in full: a keyword names a row when it equals the row's name
/// exactly, or when it equals it after its first letter is uppercased. The
/// second half is why `artist` is `PNG:Artist`; the first is why `create-date`
/// is `PNG:CreateDate` and `modify-date` is `PNG:ModDate` while `Create-date`
/// and `CREATE-DATE` are their own tags (measured 13.55, SPEC-032 fix round,
/// for `tEXt`, `iTXt` and `zTXt`: `Artist`, `artist` standard; `ARTIST`,
/// `aRTIST` own; `create-date`, `modify-date` standard, `Create-date`,
/// `Modify-date`, `Create-Date`, `CREATE-DATE` own).
pub fn text_keyword_category(keyword: &[u8]) -> Category {
    let Some((&first, rest)) = keyword.split_first() else {
        return Category::FreeText;
    };
    let first = first.to_ascii_uppercase();
    for (name, category) in TEXT_KEYWORDS {
        let exact = name == keyword;
        let first_upper = name
            .split_first()
            .is_some_and(|(&nf, nrest)| nf == first && nrest == rest);
        if exact || first_upper {
            return category;
        }
    }
    Category::FreeText
}

/// The box types a HEIC audit counts but does not decode, and the category each
/// one's ExifTool tag falls under (SPEC-063, DEC-020 amendment of 2026-12-17):
/// one row per type, as data like [`TEXT_KEYWORDS`]. Measured with ExifTool
/// 13.55 (`-a -G1 -s`) over the committed HEIC fixtures: `\xa9xyz`, `@xyz` and
/// `loci` print a GPS position (`UserData:GPSCoordinates`,
/// `LocationInformation`, Composite GPS); `\xa9mak`, `\xa9mod`, `manu` and `modl`
/// the make and model; `slno` a serial number; `\xa9day`, a dated
/// `mvhd`/`tkhd`/`mdhd` and a top-level `IDIT` a date; `\xa9too` and `\xa9swr` the
/// software; `auth` the author; `cprt` the copyright; `finm` and `fsid` a file
/// name and path. A type in no row (`meta`, `ilst`, `keys`, `uuid`, `MVTG`)
/// holds whatever its contents say, so it is [`Category::OtherSegment`].
const HEIC_BOX_CATEGORIES: [([u8; 4], Category); 19] = [
    (*b"\xa9xyz", Category::Gps),
    (*b"@xyz", Category::Gps),
    (*b"loci", Category::Gps),
    (*b"\xa9mak", Category::CameraModel),
    (*b"\xa9mod", Category::CameraModel),
    (*b"manu", Category::CameraModel),
    (*b"modl", Category::CameraModel),
    (*b"slno", Category::DeviceId),
    (*b"\xa9day", Category::Timestamps),
    (*b"mvhd", Category::Timestamps),
    (*b"tkhd", Category::Timestamps),
    (*b"mdhd", Category::Timestamps),
    (*b"IDIT", Category::Timestamps),
    (*b"\xa9too", Category::Software),
    (*b"\xa9swr", Category::Software),
    (*b"auth", Category::Authorship),
    (*b"cprt", Category::Rights),
    (*b"finm", Category::FreeText),
    (*b"fsid", Category::FreeText),
];

/// The category of a box a HEIC audit counts but does not decode, by its type
/// (SPEC-063): the table above, [`Category::OtherSegment`] for any other type.
pub fn heic_box_category(box_type: [u8; 4]) -> Category {
    HEIC_BOX_CATEGORIES
        .iter()
        .find(|(ty, _)| *ty == box_type)
        .map_or(Category::OtherSegment, |&(_, category)| category)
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

    /// DEC-008's tag table, typed out again as data: `(id, tag name, category)`.
    /// Not generated from `categorize`: a wrong row in the code fails here.
    fn dec_008_table() -> Vec<(u16, &'static str, Category)> {
        use Category::*;
        vec![
            (0x010E, "ImageDescription", FreeText),
            (0x010F, "Make", CameraModel),
            (0x0110, "Model", CameraModel),
            (0x0131, "Software", Software),
            (0x0132, "DateTime", Timestamps),
            (0x013B, "Artist", Authorship),
            (0x8298, "Copyright", Rights),
            (0x9003, "DateTimeOriginal", Timestamps),
            (0x9004, "DateTimeDigitized", Timestamps),
            (0x9010, "OffsetTime", Timestamps),
            (0x9011, "OffsetTimeOriginal", Timestamps),
            (0x9012, "OffsetTimeDigitized", Timestamps),
            (0x9290, "SubSecTime", Timestamps),
            (0x9291, "SubSecTimeOriginal", Timestamps),
            (0x9292, "SubSecTimeDigitized", Timestamps),
            (0x9286, "UserComment", FreeText),
            (0x927C, "MakerNote", MakerNote),
            (0xA420, "ImageUniqueID", DeviceId),
            (0xA430, "CameraOwnerName", Authorship),
            (0xA431, "BodySerialNumber", DeviceId),
            (0xA435, "LensSerialNumber", DeviceId),
            (0xA433, "LensMake", CameraModel),
            (0xA434, "LensModel", CameraModel),
            (0xC62F, "CameraSerialNumber", DeviceId),
            (0xC614, "UniqueCameraModel", CameraModel),
            (0xC615, "LocalizedCameraModel", CameraModel),
            (0xC68B, "OriginalRawFileName", FreeText),
            (0xC634, "DNGPrivateData", MakerNote),
            (0x9C9B, "XPTitle", FreeText),
            (0x9C9C, "XPComment", FreeText),
            (0x9C9E, "XPKeywords", FreeText),
            (0x9C9F, "XPSubject", FreeText),
            (0x9C9D, "XPAuthor", Authorship),
            (0xA436, "ImageTitle", FreeText),
            (0xA437, "Photographer", Authorship),
            (0xA438, "ImageEditor", Authorship),
            (0xA439, "CameraFirmware", Software),
            (0xA43A, "RAWDevelopingSoftware", Software),
            (0xA43B, "ImageEditingSoftware", Software),
            (0xA43C, "MetadataEditingSoftware", Software),
            (0x02BC, "XMP", Xmp),
            (0x83BB, "IPTC-NAA", Iptc),
            (0x8649, "Photoshop", Iptc),
            (0x8773, "InterColorProfile", Icc),
        ]
    }

    const NON_GPS_KINDS: [IfdKind; 5] = [
        IfdKind::Ifd0,
        IfdKind::Ifd1,
        IfdKind::Chain,
        IfdKind::Sub,
        IfdKind::Exif,
    ];

    #[test]
    fn dng_identity_tags_categorize() {
        for kind in [IfdKind::Ifd0, IfdKind::Sub, IfdKind::Exif] {
            assert_eq!(categorize(kind, 0xC614), Some(Category::CameraModel));
            assert_eq!(categorize(kind, 0xC615), Some(Category::CameraModel));
            assert_eq!(categorize(kind, 0xC68B), Some(Category::FreeText));
            assert_eq!(categorize(kind, 0xC634), Some(Category::MakerNote));
        }
    }

    #[test]
    fn categorize_matches_the_dec_008_table_row_for_row() {
        let table = dec_008_table();
        assert_eq!(table.len(), 44, "44 ids in the DEC-008 tag table");
        for (id, name, want) in &table {
            // The id decides: the same category in every IFD kind the table covers.
            for kind in NON_GPS_KINDS {
                assert_eq!(
                    categorize(kind, *id),
                    Some(*want),
                    "{name} (0x{id:04X}) in {kind:?}"
                );
            }
            // Interop is outside the table (DEC-008: "non-GPS, non-Interop IFDs").
            assert_eq!(categorize(IfdKind::Interop, *id), None, "{name} in Interop");
            // A GPS IFD is Gps whatever the id.
            assert_eq!(categorize(IfdKind::Gps, *id), Some(Category::Gps));
        }
        // 0x0201 is a thumbnail only in an Ifd1.
        assert_eq!(categorize(IfdKind::Ifd1, 0x0201), Some(Category::Thumbnail));
        for kind in [
            IfdKind::Ifd0,
            IfdKind::Chain,
            IfdKind::Sub,
            IfdKind::Exif,
            IfdKind::Interop,
        ] {
            assert_eq!(categorize(kind, 0x0201), None, "0x0201 in {kind:?}");
        }
        // The strips rule needs the whole IFD: the per-tag function never says it.
        assert_eq!(categorize(IfdKind::Ifd1, 0x0111), None);
    }

    #[test]
    fn categorize_assigns_nothing_outside_the_table() {
        let ids: Vec<u16> = dec_008_table().iter().map(|r| r.0).collect();
        for kind in NON_GPS_KINDS.iter().copied().chain([IfdKind::Interop]) {
            for tag in 0..=u16::MAX {
                let in_table = ids.contains(&tag) && kind != IfdKind::Interop;
                let thumb = kind == IfdKind::Ifd1 && tag == 0x0201;
                assert_eq!(
                    categorize(kind, tag).is_some(),
                    in_table || thumb,
                    "{kind:?} 0x{tag:04X}"
                );
            }
        }
        // The pointer tags are structure, never findings.
        for tag in [0x8769, 0x8825, 0xA005, 0x014A] {
            for kind in NON_GPS_KINDS {
                assert_eq!(categorize(kind, tag), None, "pointer 0x{tag:04X}");
            }
        }
    }

    #[test]
    fn every_gps_ifd_tag_is_a_gps_finding_whatever_its_id() {
        for tag in 0..=u16::MAX {
            assert_eq!(categorize(IfdKind::Gps, tag), Some(Category::Gps), "{tag}");
        }
    }

    #[test]
    fn the_same_ids_outside_a_gps_ifd_are_not_gps() {
        // GPS tag numbers 0..=31 are ordinary ids elsewhere: none is Gps.
        for kind in NON_GPS_KINDS.iter().copied().chain([IfdKind::Interop]) {
            for tag in 0..=u16::MAX {
                assert_ne!(categorize(kind, tag), Some(Category::Gps), "{kind:?} {tag}");
            }
        }
    }

    #[test]
    fn category_severity_matches_dec_008() {
        use Category::*;
        use Severity::*;
        let want = [
            (Gps, High),
            (DeviceId, High),
            (Authorship, Medium),
            (FreeText, Medium),
            (Thumbnail, Medium),
            (MakerNote, Medium),
            (Xmp, Medium),
            (Iptc, Medium),
            (Jumbf, Medium),
            (Timestamps, Low),
            (CameraModel, Low),
            (Software, Low),
            (Icc, Low),
            (EmbeddedImage, Medium),
            (OtherSegment, Medium),
            (Rights, Medium),
        ];
        assert_eq!(want.len(), Category::ALL.len());
        for (c, s) in want {
            assert_eq!(c.severity(), s, "{c:?}");
            assert!(Category::ALL.contains(&c));
        }
        // Names are distinct and non-empty.
        let mut names: Vec<&str> = Category::ALL.iter().map(|c| c.name()).collect();
        assert!(names.iter().all(|n| !n.is_empty()));
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Category::ALL.len());
    }

    #[test]
    fn is_block_is_exactly_the_eight_block_categories() {
        use Category::*;
        let blocks = [
            Thumbnail,
            MakerNote,
            Xmp,
            Iptc,
            Jumbf,
            Icc,
            EmbeddedImage,
            OtherSegment,
        ];
        let tags = [
            Gps,
            DeviceId,
            Authorship,
            FreeText,
            Timestamps,
            CameraModel,
            Software,
            Rights,
        ];
        assert_eq!(blocks.len() + tags.len(), Category::ALL.len());
        for c in blocks {
            assert!(c.is_block(), "{c:?}");
        }
        for c in tags {
            assert!(!c.is_block(), "{c:?}");
        }
        for c in Category::ALL {
            assert!(
                blocks.contains(&c) != tags.contains(&c),
                "{c:?} in one list"
            );
        }
    }

    #[test]
    fn copyright_is_rights_and_artist_stays_authorship() {
        for kind in [IfdKind::Ifd0, IfdKind::Sub, IfdKind::Exif] {
            assert_eq!(categorize(kind, 0x8298), Some(Category::Rights), "{kind:?}");
            for id in [0x013B, 0xA430, 0x9C9D, 0xA437, 0xA438] {
                assert_eq!(
                    categorize(kind, id),
                    Some(Category::Authorship),
                    "0x{id:04X} in {kind:?}"
                );
            }
        }
        assert_eq!(Category::Rights.severity(), Severity::Medium);
        assert_eq!(Category::Rights.name(), "rights");
        assert!(!Category::Rights.is_block());
        assert_eq!(Category::ALL.len(), 16);
        assert_eq!(Category::ALL.last(), Some(&Category::Rights));
    }

    #[test]
    fn severity_orders_low_medium_high() {
        assert!(Severity::Low < Severity::Medium);
        assert!(Severity::Medium < Severity::High);
        assert!(Severity::Low < Severity::High);
        assert_eq!(Severity::Low.max(Severity::High), Severity::High);
        assert_eq!(Severity::Low.name(), "low");
        assert_eq!(Severity::Medium.name(), "medium");
        assert_eq!(Severity::High.name(), "high");
    }

    #[test]
    fn the_exif_3_ids_a436_to_a43c_are_as_amended_in_dec_008() {
        let want = [
            (0xA436, Some(Category::FreeText)),
            (0xA437, Some(Category::Authorship)),
            (0xA438, Some(Category::Authorship)),
            (0xA439, Some(Category::Software)),
            (0xA43A, Some(Category::Software)),
            (0xA43B, Some(Category::Software)),
            (0xA43C, Some(Category::Software)),
            (0xA43D, None),
        ];
        for (id, cat) in want {
            for kind in NON_GPS_KINDS {
                assert_eq!(categorize(kind, id), cat, "0x{id:04X} in {kind:?}");
            }
        }
    }

    #[test]
    fn region_kinds_map_to_the_dec_008_categories() {
        assert_eq!(region_category(RegionKind::Xmp), Category::Xmp);
        assert_eq!(region_category(RegionKind::ExtendedXmp), Category::Xmp);
        assert_eq!(region_category(RegionKind::Iptc), Category::Iptc);
        assert_eq!(region_category(RegionKind::Icc), Category::Icc);
        assert_eq!(region_category(RegionKind::Jumbf), Category::Jumbf);
        assert_eq!(region_category(RegionKind::C2pa), Category::Jumbf);
    }

    #[test]
    fn new_region_kinds_map_to_the_dec_012_categories() {
        // DEC-012 section 4: EmbeddedImage to EmbeddedImage, Comment to
        // FreeText, OtherApp and Trailer to OtherSegment.
        assert_eq!(
            region_category(RegionKind::EmbeddedImage),
            Category::EmbeddedImage
        );
        assert_eq!(region_category(RegionKind::Comment), Category::FreeText);
        assert_eq!(
            region_category(RegionKind::OtherApp),
            Category::OtherSegment
        );
        assert_eq!(region_category(RegionKind::Trailer), Category::OtherSegment);
        // DEC-012 amendment of 2026-11-24: a JFIF thumbnail is a Thumbnail.
        assert_eq!(
            region_category(RegionKind::JfifThumbnail),
            Category::Thumbnail
        );
    }

    #[test]
    fn category_all_has_fifteen_entries_and_the_two_new_names_are_pinned() {
        use Category::*;
        // The whole order, typed by hand: the newest entries come last.
        let order = [
            Gps,
            DeviceId,
            Authorship,
            FreeText,
            Thumbnail,
            MakerNote,
            Xmp,
            Iptc,
            Jumbf,
            Timestamps,
            CameraModel,
            Software,
            Icc,
            EmbeddedImage,
            OtherSegment,
            Rights,
        ];
        assert_eq!(Category::ALL.len(), 16);
        assert_eq!(Category::ALL, order);
        assert_eq!(EmbeddedImage.name(), "embedded_image");
        assert_eq!(OtherSegment.name(), "other_segment");
        assert_eq!(Rights.name(), "rights");
    }

    #[test]
    fn new_categories_are_medium_and_blocks() {
        for c in [Category::EmbeddedImage, Category::OtherSegment] {
            assert_eq!(c.severity(), Severity::Medium, "{c:?}");
            assert!(c.is_block(), "{c:?}");
        }
    }

    #[test]
    fn png_region_kinds_map_to_the_dec_020_categories() {
        assert_eq!(
            region_category(RegionKind::RawProfile),
            Category::OtherSegment
        );
        assert_eq!(region_category(RegionKind::Time), Category::Timestamps);
        assert_eq!(region_category(RegionKind::Trailer), Category::OtherSegment);
        assert_eq!(region_category(RegionKind::Text), Category::FreeText);
    }

    /// The keyword table typed out again as data, one row per keyword, with
    /// what ExifTool 13.55 was MEASURED to do (SPEC-032 build): `(keyword, the
    /// category)`. The match rule is the first letter case-insensitive and the
    /// rest exact.
    #[test]
    fn text_keywords_match_the_measured_rule_row_by_row() {
        use Category::*;
        let rows: [(&[u8], Category); 43] = [
            // Standard spellings.
            (b"Author", Authorship),
            (b"Copyright", Rights),
            (b"Creation Time", Timestamps),
            (b"Software", Software),
            // L1 rows (measured 13.55, tEXt, iTXt and zTXt): `PNG:Artist`,
            // `PNG:CreateDate`, `PNG:ModDate`. The two date keywords are
            // spelled lower case in ExifTool's table, so only that exact
            // spelling names them; `Artist` follows the first-letter rule.
            (b"Artist", Authorship),
            (b"artist", Authorship),
            (b"ARTIST", FreeText),
            (b"aRTIST", FreeText),
            (b"create-date", Timestamps),
            (b"Create-date", FreeText),
            (b"CREATE-DATE", FreeText),
            (b"Create-Date", FreeText),
            (b"modify-date", Timestamps),
            (b"Modify-date", FreeText),
            (b"MODIFY-DATE", FreeText),
            (b"Modify-Date", FreeText),
            (b"Title", FreeText),
            (b"Description", FreeText),
            (b"Comment", FreeText),
            (b"Disclaimer", FreeText),
            (b"Warning", FreeText),
            (b"Source", FreeText),
            // First letter lower case: ExifTool maps these to the standard
            // tags (`author` printed `Author`, `warning` printed `PNGWarning`,
            // `creation Time` was reformatted by `-d`).
            (b"author", Authorship),
            (b"copyright", Rights),
            (b"software", Software),
            (b"creation Time", Timestamps),
            (b"title", FreeText),
            // Any other letter changed: its own tag, not the standard one
            // (`AUTHOR`, `aUTHOR` printed `AUTHOR`; `creation time` and
            // `Creation time` were NOT reformatted by `-d`).
            (b"AUTHOR", FreeText),
            (b"aUTHOR", FreeText),
            (b"COPYRIGHT", FreeText),
            (b"coPYRIGHT", FreeText),
            (b"SOFTWARE", FreeText),
            (b"sOFTWARE", FreeText),
            (b"creation time", FreeText),
            (b"Creation time", FreeText),
            (b"Creation TIME", FreeText),
            (b"CREATION TIME", FreeText),
            // Not the keyword exactly.
            (b"Creation  Time", FreeText),
            (b"CreationTime", FreeText),
            (b"Authors", FreeText),
            (b"", FreeText),
            (b"Unknown Keyword", FreeText),
            (b"\xC3\xA9", FreeText),
        ];
        for (keyword, want) in rows {
            assert_eq!(
                text_keyword_category(keyword),
                want,
                "{}",
                String::from_utf8_lossy(keyword)
            );
        }
    }

    /// DEC-020 amendment (2026-11-24, SPEC-039): ExifTool's `PNG::TextualData`
    /// table has `Make`, `Model` and `TimeStamp`. Typed by hand. The three
    /// all-caps spellings are their own tags (the first-letter rule, measured
    /// live in the SPEC-039 build: `MAKE`, `MODEL` and `TIMESTAMP` print under
    /// their own names), and so are the other table rows that stay free text.
    #[test]
    fn make_model_and_timestamp_keywords_have_their_categories() {
        use Category::*;
        let rows: [(&[u8], Category); 16] = [
            (b"Make", CameraModel),
            (b"make", CameraModel),
            (b"Model", CameraModel),
            (b"model", CameraModel),
            (b"TimeStamp", Timestamps),
            (b"timeStamp", Timestamps),
            (b"MAKE", FreeText),
            (b"MODEL", FreeText),
            (b"TIMESTAMP", FreeText),
            (b"Collection", FreeText),
            (b"Document", FreeText),
            (b"Label", FreeText),
            (b"URL", FreeText),
            (b"Source", FreeText),
            (b"aesthetic_score", FreeText),
            (b"parameters", FreeText),
        ];
        for (keyword, want) in rows {
            assert_eq!(
                text_keyword_category(keyword),
                want,
                "{}",
                String::from_utf8_lossy(keyword)
            );
        }
    }
    /// SPEC-063: the box-type table, typed out again row by row from the
    /// "Measured at design" table (ExifTool 13.55): a wrong row in the code
    /// fails here, naming the box type.
    #[test]
    fn heic_box_categories_row_by_row() {
        use Category::*;
        let rows: [(&[u8; 4], Category); 19] = [
            (b"\xa9xyz", Gps),
            (b"@xyz", Gps),
            (b"loci", Gps),
            (b"\xa9mak", CameraModel),
            (b"\xa9mod", CameraModel),
            (b"manu", CameraModel),
            (b"modl", CameraModel),
            (b"slno", DeviceId),
            (b"\xa9day", Timestamps),
            (b"mvhd", Timestamps),
            (b"tkhd", Timestamps),
            (b"mdhd", Timestamps),
            (b"IDIT", Timestamps),
            (b"\xa9too", Software),
            (b"\xa9swr", Software),
            (b"auth", Authorship),
            (b"cprt", Rights),
            (b"finm", FreeText),
            (b"fsid", FreeText),
        ];
        for (ty, want) in rows {
            assert_eq!(
                heic_box_category(*ty),
                want,
                "{}",
                String::from_utf8_lossy(ty)
            );
        }
    }

    /// SPEC-063: a type in no row is `OtherSegment` (the `meta`, `ilst`,
    /// `keys`, `uuid` and `MVTG` rows of the measured table, and anything
    /// else), and the match is exact: a case change or a neighbour is no row.
    #[test]
    fn an_unknown_box_type_is_other_segment() {
        for ty in [
            *b"meta",
            *b"ilst",
            *b"keys",
            *b"uuid",
            *b"MVTG",
            *b"zzzz",
            *b"\0\0\0\0",
            *b"LOCI",
            *b"\xa9XYZ",
            *b"xyz ",
            *b"@mak",
            *b"idit",
            *b"MVHD",
            *b"\xa9xy\0",
        ] {
            assert_eq!(
                heic_box_category(ty),
                Category::OtherSegment,
                "{}",
                String::from_utf8_lossy(&ty)
            );
        }
    }
}
