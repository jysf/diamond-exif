//! SPEC-063 / DEC-020 amendment of 2026-12-17: the audit of a HEIC.
//!
//! The fixtures are the hand-built HEIC oracle fixtures
//! (`tests/support/oracle_heic.rs`, written from ISO/IEC 14496-12 and
//! 23008-12, no code shared with `src/`) and a few boxes built here from
//! `tests/support/heic_shapes.rs`. They live in `tests/` rather than beside
//! `src/audit` because the builders do; every call below is the public API.
//!
//! Each test names the shape it guards. The expected categories are typed out
//! again from the "Measured at design" table (ExifTool 13.55), not read from
//! the library.

#![allow(dead_code)]

#[path = "support/heic_shapes.rs"]
mod heic_shapes;
#[path = "support/oracle.rs"]
mod oracle;
#[path = "support/oracle_heic.rs"]
mod oracle_heic;
#[path = "support/oracle_png.rs"]
mod oracle_png;
#[path = "support/oracle_tiff.rs"]
mod oracle_tiff;
#[path = "support/tools.rs"]
mod tools;

use exif_core::audit::{
    audit, preview, Category, ContainerKind, Disposition, FileAudit, Item, ItemKind, RegionKind,
    Sniffed,
};
use exif_core::heic::{Heic, MAX_HEIC_BOXES};
use exif_core::StripPolicy;
use heic_shapes as s;

fn fixture(name: &str) -> Vec<u8> {
    oracle_heic::fixtures()
        .into_iter()
        .find(|(n, _)| n == name)
        .map(|(_, b)| b)
        .unwrap_or_else(|| panic!("no HEIC fixture named {name}"))
}

/// Every tag item as `(ifd, ifd_index, tag, field_type, count)`, in order.
fn tags(a: &FileAudit<'_>) -> Vec<(String, usize, u16, u16, u32)> {
    a.items()
        .iter()
        .filter_map(|i| match i.kind() {
            ItemKind::Tag {
                ifd,
                ifd_index,
                tag,
                field_type,
                count,
            } => Some((format!("{ifd:?}"), ifd_index, tag, field_type, count)),
            _ => None,
        })
        .collect()
}

fn categories(a: &FileAudit<'_>) -> Vec<Category> {
    a.findings().iter().map(|f| f.category).collect()
}

fn count(a: &FileAudit<'_>, c: Category) -> usize {
    a.findings_in(c).count()
}

fn region_kind(i: &Item<'_>) -> Option<RegionKind> {
    match i.kind() {
        ItemKind::Region { kind, .. } => Some(kind),
        _ => None,
    }
}

/// A HEIC of `ftyp` and a `moov`/`udta` holding `children`.
fn with_udta(children: &[Vec<u8>]) -> Vec<u8> {
    s::file(&[
        s::heic_ftyp(),
        s::bx(b"moov", &s::bx(b"udta", &children.concat())),
    ])
}

// ── AC1 ─────────────────────────────────────────────────────────────────────

#[test]
fn audit_of_a_heic_is_the_heic_kind() {
    let a_bytes = fixture("heic-exif-basic");
    let a = audit(&a_bytes);
    assert_eq!(a.kind(), ContainerKind::Heic);
    assert!(!a.kind().strippable());
    // Every other sniffed kind is unchanged.
    let gif = b"GIF89a\x01\0\x01\0\0\0\0;".to_vec();
    assert_eq!(audit(&gif).kind(), ContainerKind::Unsupported(Sniffed::Gif));
    assert_eq!(audit(b"II+\0\0\0\0\0").kind(), {
        ContainerKind::Unsupported(Sniffed::BigTiff)
    });
    assert_eq!(
        audit(b"").kind(),
        ContainerKind::Unsupported(Sniffed::Empty)
    );
    assert_eq!(
        audit(b"RIFF\x04\0\0\0WEBP").kind(),
        ContainerKind::Webp,
        "WebP is still WebP"
    );
    assert_eq!(audit(&[0xFF, 0xD8]).kind(), ContainerKind::Jpeg);
}

#[test]
fn an_unreadable_heic_is_never_clean() {
    // The shortest inputs the sniffer calls HEIC: `ftyp` at offset 4 and
    // nothing else, then the same cut short inside the brand. The walker
    // reports problems as issues, so the audit is a HEIC audit, and never clean.
    for bytes in [
        b"\0\0\0\x08ftyp".to_vec(),
        b"\0\0\0\x18ftypheic".to_vec(),
        b"\xff\xff\xff\xffftypheic\0\0\0\0mif1".to_vec(),
    ] {
        let a = audit(&bytes);
        assert_eq!(a.kind(), ContainerKind::Heic, "{bytes:?}");
        assert!(!a.health().clean, "{bytes:?}");
        assert!(a.findings().is_empty());
    }
}

// ── AC2 ─────────────────────────────────────────────────────────────────────

#[test]
fn every_heic_exif_block_is_inventoried_without_merge() {
    // Two Exif items: two sets of items, block 0 and block 1, no merge.
    let one_bytes = fixture("heic-exif-basic");
    let one = audit(&one_bytes);
    let two_bytes = fixture("heic-two-exif-ab");
    let two = audit(&two_bytes);
    assert_eq!(two.items().len(), one.items().len() * 2);
    assert_eq!(two.findings().len(), one.findings().len() * 2);
    let blocks: Vec<Option<usize>> = two.items().iter().map(|i| i.origin().block).collect();
    assert_eq!(blocks.iter().filter(|b| **b == Some(0)).count(), 24);
    assert_eq!(blocks.iter().filter(|b| **b == Some(1)).count(), 24);
    assert!(two.items().iter().all(|i| !i.origin().after_scan));

    // An item's `segment` is the box index of its `meta`.
    let bytes = fixture("heic-exif-basic");
    let heic = Heic::parse(&bytes).unwrap();
    let meta_box = heic.metas().first().unwrap().box_index();
    for i in one.items() {
        assert_eq!(i.origin().segment, Some(meta_box));
    }

    // A block outside the items (Canon `CMT1`, `RMKN`) is inventoried like an
    // item's, and its `segment` is the box itself.
    // (`CMT1` sits inside a `uuid` payload, which the walker records, not the
    // `CMT1` itself: the segment is the `uuid` box that holds it.)
    for (name, ty) in [
        ("heic-moov-uuid-canon-cmt1", *b"uuid"),
        ("heic-moov-udta-rmkn", *b"RMKN"),
    ] {
        let bytes = fixture(name);
        let a = audit(&bytes);
        assert_eq!(a.items().len(), one.items().len(), "{name}");
        assert_eq!(categories(&a), categories(&one), "{name}");
        let heic = Heic::parse(&bytes).unwrap();
        for i in a.items() {
            assert_eq!(i.origin().block, Some(0), "{name}");
            let at = i.origin().segment.unwrap();
            assert_eq!(heic.boxes().get(at).unwrap().box_type(), ty, "{name}");
        }
    }

    // An item and an outside block together: both read, block 0 then 1.
    let a_bytes = fixture("heic-exif-item-then-moov-rmkn");
    let a = audit(&a_bytes);
    assert_eq!(a.items().len(), 48);
    assert!(a.items().iter().any(|i| i.origin().block == Some(1)));
}

// ── AC3 ─────────────────────────────────────────────────────────────────────

#[test]
fn a_joined_exif_block_has_its_tags_and_no_values() {
    let whole_bytes = fixture("heic-exif-basic");
    let whole = audit(&whole_bytes);
    let split_bytes = fixture("heic-exif-split-two-extents");
    let split = audit(&split_bytes);
    assert_eq!(tags(&split), tags(&whole));
    assert_eq!(categories(&split), categories(&whole));
    // The GPS findings survive the join.
    assert_eq!(count(&split, Category::Gps), 4);
    assert!(split.items().iter().all(|i| i.value().is_none()));
    // The split block is read, not refused: nothing is unread.
    assert!(split.health().clean, "{:?}", split.health());
}

#[test]
fn an_unsplit_block_borrows_the_input() {
    let bytes = fixture("heic-exif-basic");
    let a = audit(&bytes);
    let range = bytes.as_ptr_range();
    let mut with_value = 0;
    for i in a.items() {
        if let Some(v) = i.value() {
            with_value += 1;
            assert!(
                range.contains(&v.as_ptr()) && v.as_ptr_range().end <= range.end,
                "a value must be a slice of the input"
            );
        }
    }
    assert!(with_value > 0, "an unsplit block has values");
    // The same for a block outside the items.
    let bytes = fixture("heic-moov-udta-rmkn");
    let a = audit(&bytes);
    let range = bytes.as_ptr_range();
    assert!(a.items().iter().any(|i| i.value().is_some()));
    for v in a.items().iter().filter_map(Item::value) {
        assert!(range.contains(&v.as_ptr()));
    }
}

// ── AC4 ─────────────────────────────────────────────────────────────────────

#[test]
fn heic_xmp_and_icc_are_regions() {
    for (name, kind, category) in [
        ("heic-xmp-basic", RegionKind::Xmp, Category::Xmp),
        ("heic-uuid-xmp", RegionKind::Xmp, Category::Xmp),
        ("heic-moov-udta-xmp", RegionKind::Xmp, Category::Xmp),
        (
            "heic-moov-trak-uuid-spherical-xmp",
            RegionKind::Xmp,
            Category::Xmp,
        ),
        ("heic-icc-valid", RegionKind::Icc, Category::Icc),
    ] {
        let a_bytes = fixture(name);
        let a = audit(&a_bytes);
        assert_eq!(a.items().len(), 1, "{name}");
        assert_eq!(
            a.items().first().and_then(region_kind),
            Some(kind),
            "{name}"
        );
        assert_eq!(categories(&a), [category], "{name}");
        assert!(a.items().first().unwrap().value().is_none(), "{name}");
        assert!(a.health().clean, "{name}");
    }
    // An XMP item and an ICC profile beside Exif, in one file.
    let a_bytes = fixture("heic-exif-xmp-icc");
    let a = audit(&a_bytes);
    assert_eq!(count(&a, Category::Xmp), 1);
    assert_eq!(count(&a, Category::Icc), 1);

    // A length-0 region has an item and no finding.
    let empty_xmp = with_udta(&[s::bx(b"XMP_", &[])]);
    let a = audit(&empty_xmp);
    assert_eq!(a.items().len(), 1);
    assert_eq!(
        a.items().first().and_then(region_kind),
        Some(RegionKind::Xmp)
    );
    assert!(a.findings().is_empty());
}

// ── AC5 ─────────────────────────────────────────────────────────────────────

#[test]
fn a_counted_box_is_a_carrier_under_its_box_type_category() {
    let bytes = fixture("heic-moov-udta-loci");
    let a = audit(&bytes);
    assert_eq!(a.items().len(), 1);
    let item = a.items().first().unwrap();
    assert_eq!(region_kind(item), Some(RegionKind::Carrier));
    assert_eq!(categories(&a), [Category::Gps]);
    assert_eq!(a.findings().first().unwrap().item, Some(0));
    // The payload is the value, a slice of the input; the segment is the box.
    let heic = Heic::parse(&bytes).unwrap();
    let at = item.origin().segment.unwrap();
    let bx = heic.boxes().get(at).unwrap();
    assert_eq!(bx.box_type(), *b"loci");
    assert_eq!(item.value(), Some(bx.payload()));
    assert!(!item.value().unwrap().is_empty());
    assert_eq!(item.origin().block, None);
    assert!(!item.origin().after_scan);
    // One failed block per counted box: never clean.
    assert_eq!(a.health().failed_blocks, 1);
    assert!(!a.health().clean);

    // Canon's `CMT2` and `CMT4` sit inside a `uuid` payload, which the reader
    // counts as the `uuid` itself: once if it holds any child other than
    // `CMT1`, and once more if it holds no `CMT1` (`canon_children`). So the
    // item's offset and segment are the `uuid`'s, and this fixture's two items
    // are one `uuid` counted twice, each with its payload, `OtherSegment`
    // (ExifTool reads Exif and GPS from them; the audit does not decode them).
    // A `CMT1` block differs: the audit finds its enclosing `uuid` by walking
    // up the box tree.
    let bytes = fixture("heic-canon-cmt2-only");
    let a = audit(&bytes);
    let heic = Heic::parse(&bytes).unwrap();
    assert_eq!(a.items().len(), 2);
    for i in a.items() {
        assert_eq!(region_kind(i), Some(RegionKind::Carrier));
        assert!(!i.value().unwrap().is_empty());
        let at = i.origin().segment.unwrap();
        assert_eq!(heic.boxes().get(at).unwrap().box_type(), *b"uuid");
    }
    assert_eq!(categories(&a), [Category::OtherSegment; 2]);

    // The measured one-box shapes, each under its box type's category.
    for (name, category) in [
        ("heic-moov-xyz", Category::Gps),
        ("heic-toplevel-xyz", Category::Gps),
        ("heic-moov-trak-mdia-xyz", Category::Gps),
        ("heic-meco-xyz", Category::Gps),
        ("heic-moof-xyz", Category::Gps),
        ("heic-moov-udta-at-xyz", Category::Gps),
        ("heic-moov-mak", Category::CameraModel),
        ("heic-moov-mvhd-dated", Category::Timestamps),
        ("heic-toplevel-idit", Category::Timestamps),
        // ExifTool prints GPS for these; the audit names no category for a
        // `meta`, `ilst`, `keys`, `uuid` or `MVTG`, and the file is not clean.
        ("heic-meta-keys-location-iso6709", Category::OtherSegment),
        ("heic-moov-meta-ilst-xyz", Category::OtherSegment),
        (
            "heic-moov-udta-meta-ilst-gps-coordinates",
            Category::OtherSegment,
        ),
        ("heic-moof-traf-meta-keys-location", Category::OtherSegment),
        ("heic-moov-udta-mvtg", Category::OtherSegment),
    ] {
        let a_bytes = fixture(name);
        let a = audit(&a_bytes);
        assert_eq!(categories(&a), [category], "{name}");
        assert_eq!(a.health().failed_blocks, 1, "{name}");
        assert!(!a.health().clean, "{name}");
    }
}

#[test]
fn the_user_data_strings_give_twelve_findings() {
    let bytes = fixture("heic-moov-udta-strings");
    let a = audit(&bytes);
    let heic = Heic::parse(&bytes).unwrap();
    // The twelve atoms of the fixture and what ExifTool 13.55 prints for each
    // (Make, Model, SerialNumber, ContentCreateDate, Encoder, ...), typed out
    // from the measured table.
    let expected: [(&[u8; 4], Category); 12] = [
        (b"\xa9mak", Category::CameraModel),
        (b"\xa9mod", Category::CameraModel),
        (b"manu", Category::CameraModel),
        (b"modl", Category::CameraModel),
        (b"slno", Category::DeviceId),
        (b"\xa9day", Category::Timestamps),
        (b"\xa9too", Category::Software),
        (b"\xa9swr", Category::Software),
        (b"auth", Category::Authorship),
        (b"cprt", Category::Rights),
        (b"finm", Category::FreeText),
        (b"fsid", Category::FreeText),
    ];
    assert_eq!(a.findings().len(), 12);
    let mut got: Vec<([u8; 4], Category)> = a
        .findings()
        .iter()
        .map(|f| {
            let at = f.at.origin().segment.unwrap();
            (heic.boxes().get(at).unwrap().box_type(), f.category)
        })
        .collect();
    got.sort_by_key(|(t, _)| *t);
    let mut want: Vec<([u8; 4], Category)> = expected.iter().map(|&(t, c)| (*t, c)).collect();
    want.sort_by_key(|(t, _)| *t);
    assert_eq!(got, want);
    assert_eq!(a.health().failed_blocks, 12);
    assert!(a
        .items()
        .iter()
        .all(|i| region_kind(i) == Some(RegionKind::Carrier)));
}

// ── AC6 ─────────────────────────────────────────────────────────────────────

#[test]
fn anything_unread_makes_a_heic_not_clean() {
    // A counted box.
    let a_bytes = fixture("heic-moov-xyz");
    let a = audit(&a_bytes);
    assert!(!a.health().clean);
    assert_eq!(a.health().failed_blocks, 1);

    // A 17th Exif item (the cap is 16): its GPS is unread, so the file is
    // not clean and a preview is not reliable.
    let a_bytes = fixture("heic-exif-17-items-gps-last");
    let a = audit(&a_bytes);
    assert_eq!(a.health().failed_blocks, 1);
    assert!(!a.health().clean);
    assert_eq!(count(&a, Category::Gps), 0, "the 17th item is not read");
    for policy in StripPolicy::PRESETS {
        assert!(!preview(&a, policy).reliable(), "{}", policy.name());
    }

    // An Exif block whose TIFF did not parse.
    let a_bytes = fixture("heic-exif-prefix-plus-junk");
    let a = audit(&a_bytes);
    assert_eq!(a.health().failed_blocks, 1);
    assert!(!a.health().clean);
    assert!(a.findings().is_empty());

    // A walker halt (`TooManyBoxes`): one failed block.
    let frees = s::bx(b"free", &[]).repeat(MAX_HEIC_BOXES);
    let halted = s::file(&[s::heic_ftyp(), s::meta(&[]), frees]);
    let a = audit(&halted);
    assert_eq!(a.kind(), ContainerKind::Heic);
    assert_eq!(a.health().failed_blocks, 1);
    assert!(!a.health().clean);

    // Several counted boxes: one each, plus the unread item.
    let a_bytes = fixture("heic-canon-cmt2-only");
    let a = audit(&a_bytes);
    assert_eq!(a.health().failed_blocks, 2);
}

#[test]
fn a_clean_heic_is_clean() {
    let a_bytes = fixture("heic-exif-basic");
    let a = audit(&a_bytes);
    assert!(a.health().clean);
    assert_eq!(a.health().failed_blocks, 0);
    assert_eq!(a.health().jpeg_issues, 0);
    assert_eq!(a.health().exif_issues, 0);
    assert!(!a.health().inventory_truncated);
    // Nothing to find is clean too: findings and cleanness are different.
    let a_bytes = fixture("heic-moov-empty");
    let a = audit(&a_bytes);
    assert!(a.health().clean);
    assert!(a.findings().is_empty());
}

// ── AC7 ─────────────────────────────────────────────────────────────────────

#[test]
fn a_heic_preview_keeps_everything_and_is_not_strippable() {
    for name in [
        "heic-exif-basic",
        "heic-moov-udta-strings",
        "heic-exif-xmp-icc",
        "heic-exif-split-two-extents",
    ] {
        let a_bytes = fixture(name);
        let a = audit(&a_bytes);
        for policy in StripPolicy::PRESETS {
            let p = preview(&a, policy);
            assert!(!p.strippable(), "{name}");
            assert!(!p.reliable(), "{name}");
            assert_eq!(p.counts().removed, 0, "{name}");
            assert_eq!(p.dispositions().len(), a.findings().len(), "{name}");
            assert!(
                p.dispositions().iter().all(|d| *d == Disposition::Kept),
                "{name}: {policy:?}"
            );
        }
    }
}

// ── SPEC-069: the C2PA manifest box ─────────────────────────────────────────

/// The `jumb`, `jumd` and `uuid` boxes of SPEC-069's fixtures, typed again from
/// `tests/support/c2pa_shapes.rs` so this file builds on nothing in it.
mod c2pa {
    pub const SIPS: &[u8] = include_bytes!("fixtures/heic/sips-bare.heic");
    const C2PA: [u8; 16] = [
        0x63, 0x32, 0x70, 0x61, 0x00, 0x11, 0x00, 0x10, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B,
        0x71,
    ];
    const C2MA: [u8; 16] = [
        0x63, 0x32, 0x6D, 0x61, 0x00, 0x11, 0x00, 0x10, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B,
        0x71,
    ];
    const JSON: [u8; 16] = [
        0x6A, 0x73, 0x6F, 0x6E, 0x00, 0x11, 0x00, 0x10, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B,
        0x71,
    ];
    pub const BMFF: [u8; 16] = [
        0xD8, 0xFE, 0xC3, 0xD6, 0x1B, 0x0E, 0x48, 0x3C, 0x92, 0x97, 0x58, 0x28, 0x87, 0x7E, 0xC4,
        0x81,
    ];

    pub fn bx(ty: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut v = u32::try_from(payload.len() + 8)
            .expect("short")
            .to_be_bytes()
            .to_vec();
        v.extend_from_slice(ty);
        v.extend_from_slice(payload);
        v
    }

    fn jumd(uuid: &[u8; 16], label: &str) -> Vec<u8> {
        let mut p = uuid.to_vec();
        p.push(3);
        p.extend_from_slice(label.as_bytes());
        p.push(0);
        bx(b"jumd", &p)
    }

    fn manifest() -> Vec<u8> {
        bx(
            b"jumb",
            &[jumd(&C2MA, "c2pa.manifest"), bx(b"json", b"{}")].concat(),
        )
    }

    fn store_of(uuid: &[u8; 16], label: &str) -> Vec<u8> {
        bx(b"jumb", &[jumd(uuid, label), manifest()].concat())
    }

    /// A C2PA manifest store.
    pub fn store() -> Vec<u8> {
        store_of(&C2PA, "c2pa")
    }

    /// A `jumb` with a `json`-type description box.
    pub fn other() -> Vec<u8> {
        store_of(&JSON, "json")
    }

    /// A top-level box of the measured shape holding `jumbf`.
    pub fn uuid(jumbf: &[u8]) -> Vec<u8> {
        let payload = [&BMFF[..], &[0; 4], b"manifest\0", &[0; 8], jumbf].concat();
        bx(b"uuid", &payload)
    }

    pub fn after(extra: &[u8]) -> Vec<u8> {
        [SIPS, extra].concat()
    }
}

#[test]
fn c2pa_box_is_one_jumbf_finding_and_the_file_stays_clean() {
    use c2pa::*;
    // A: one finding, region `c2pa`, at the `uuid`'s own segment.
    let a_bytes = after(&uuid(&store()));
    let a = audit(&a_bytes);
    assert_eq!(a.kind(), ContainerKind::Heic);
    assert_eq!(categories(&a), vec![Category::Jumbf]);
    let [f] = a.findings() else {
        panic!("one finding, got {:?}", a.findings())
    };
    assert_eq!(region_kind(&f.at), Some(RegionKind::C2pa));
    let heic = Heic::parse(&a_bytes).expect("parse");
    let at = heic
        .boxes()
        .iter()
        .position(|b| b.offset() == SIPS.len())
        .expect("the uuid box is walked");
    assert_eq!(f.at.origin().segment, Some(at), "the uuid's segment");
    // The file stays clean: nothing was unread.
    let h = a.health();
    assert!(h.clean, "{h:?}");
    assert_eq!(h.failed_blocks, 0, "{h:?}");

    // B: the `json`-type box is region `jumbf`.
    let b_bytes = after(&uuid(&other()));
    let b = audit(&b_bytes);
    let [f] = b.findings() else {
        panic!("one finding, got {:?}", b.findings())
    };
    assert_eq!(region_kind(&f.at), Some(RegionKind::Jumbf));
    assert_eq!(f.category, Category::Jumbf);
    assert!(b.health().clean);

    // AC: an empty JUMBF is an empty region, which has no finding.
    let c_bytes = after(&uuid(&[]));
    let c = audit(&c_bytes);
    assert!(c.findings().is_empty(), "{:?}", c.findings());
    assert!(c.health().clean);

    // F: in a `moov` nothing is located; the SPEC-067 carrier stands.
    let f_bytes = after(&bx(b"moov", &uuid(&store())));
    let f = audit(&f_bytes);
    let kinds: Vec<_> = f.findings().iter().map(|i| region_kind(&i.at)).collect();
    assert_eq!(kinds, vec![Some(RegionKind::Carrier)]);
    assert!(!f.health().clean);
    assert_eq!(f.health().failed_blocks, 1, "the counted moov/uuid");
}
