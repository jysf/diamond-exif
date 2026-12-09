//! C2PA manifest-store detection (SPEC-059, DEC-006 amendment of 2026-12-08).
//!
//! The rule: a JUMBF box is a C2PA manifest store when it is a `jumb`
//! superbox with a 32-bit `LBox` of at least 8 and within its data, whose
//! **first** child is a `jumd` box whose 16-byte type is [`C2PA_STORE_UUID`].
//! The label, the toggles and the other children are not read, and no manifest
//! is parsed or validated. A store whose `jumd` is not the first child, or that
//! sits inside another superbox, is not detected, although ExifTool 13.55 still
//! prints its `JUMDType`: a recorded difference. `LBox` 0 and 1 (to the end of
//! the data, and `XLBox`) are not detected: ExifTool reads the first as invalid
//! and dies on the second, so there is no oracle for either.
//!
//! Provenance (DEC-003, class 1): written from ISO/IEC 19566-5 (box layout)
//! and the C2PA specification (the store's UUID) as the DEC-006 amendment
//! states them, and checked against ExifTool by running it
//! (`tests/c2pa_oracle.rs`). No ExifTool source is read.

/// The type UUID of a C2PA manifest store's description box:
/// `63327061-0011-0010-8000-00AA00389B71` (`c2pa` then the ISO 19566-5 suffix).
pub const C2PA_STORE_UUID: [u8; 16] = [
    0x63, 0x32, 0x70, 0x61, 0x00, 0x11, 0x00, 0x10, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71,
];

/// The size of a box header: `LBox` (4 bytes) and `TBox` (4 bytes).
const BOX_HEADER: usize = 8;

/// The end of the type UUID in a `jumd` box: its header, then 16 bytes.
const JUMD_TYPE_END: usize = BOX_HEADER + C2PA_STORE_UUID.len();

/// How many leading bytes the rule reads: the `jumb` header, the `jumd` header
/// and the 16-byte type.
pub(super) const PREFIX_LEN: usize = BOX_HEADER + JUMD_TYPE_END;

/// Whether `jumbf`, the bytes starting at a `jumb` box header, is a C2PA
/// manifest store by the DEC-006 amendment's rule (the module documentation).
/// Any short or malformed input is `false`; nothing is read past the first
/// child's 16-byte type.
pub fn is_c2pa_store(jumbf: &[u8]) -> bool {
    is_store(jumbf.get(..PREFIX_LEN).unwrap_or(jumbf), jumbf.len())
}

/// The rule over a box whose bytes are `total` long and whose first bytes are
/// `prefix` (at least [`PREFIX_LEN`] of them when `total` has that many). The
/// audit uses it for a JPEG store split over several APP11 segments, where the
/// whole box is never one slice.
pub(super) fn is_store(prefix: &[u8], total: usize) -> bool {
    // The `jumb` header: a 32-bit `LBox` of at least 8 (so 0 and 1 are out) and
    // within the data, then `TBox`.
    let Some((lbox, tbox)) = box_header(prefix) else {
        return false;
    };
    if tbox != *b"jumb" || lbox < BOX_HEADER || lbox > total {
        return false;
    }
    // The children are the bytes after the header, up to `LBox`.
    let Some(children) = prefix.get(BOX_HEADER..) else {
        return false;
    };
    let children_len = lbox.saturating_sub(BOX_HEADER);
    // The first child must be a `jumd` with room for its 16-byte type, and its
    // `LBox` must fit its parent.
    let Some((dbox, dtype)) = box_header(children) else {
        return false;
    };
    if dtype != *b"jumd" || dbox < JUMD_TYPE_END || dbox > children_len {
        return false;
    }
    // Only the 16-byte type is read: not the toggles, the label or any later
    // child.
    children
        .get(BOX_HEADER..JUMD_TYPE_END)
        .is_some_and(|uuid| uuid == C2PA_STORE_UUID)
}

/// A box's `LBox` (as a length) and `TBox`, from its first 8 bytes.
fn box_header(bytes: &[u8]) -> Option<(usize, [u8; 4])> {
    let &[l0, l1, l2, l3, t0, t1, t2, t3] = bytes.get(..BOX_HEADER)? else {
        return None;
    };
    let lbox = usize::try_from(u32::from_be_bytes([l0, l1, l2, l3])).ok()?;
    Some((lbox, [t0, t1, t2, t3]))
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

    /// One box: `LBox` (counting its own header), `TBox`, the payload.
    fn bx(tbox: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut v = u32::try_from(payload.len() + BOX_HEADER)
            .expect("short")
            .to_be_bytes()
            .to_vec();
        v.extend_from_slice(tbox);
        v.extend_from_slice(payload);
        v
    }

    /// A `jumd`: the 16-byte type, the toggles byte and a NUL-terminated label.
    fn jumd(uuid: &[u8; 16], label: &[u8]) -> Vec<u8> {
        let mut p = uuid.to_vec();
        p.push(3);
        p.extend_from_slice(label);
        p.push(0);
        bx(b"jumd", &p)
    }

    const JSON_UUID: [u8; 16] = *b"json\x00\x11\x00\x10\x80\x00\x00\xAA\x00\x38\x9B\x71";

    /// The measured store: a `jumb` whose first child is the C2PA `jumd`,
    /// then a manifest `jumb` holding a `json` box.
    fn store() -> Vec<u8> {
        let manifest = bx(
            b"jumb",
            &[jumd(&JSON_UUID, b"c2pa.claim"), bx(b"json", b"{}")].concat(),
        );
        bx(
            b"jumb",
            &[jumd(&C2PA_STORE_UUID, b"c2pa"), manifest].concat(),
        )
    }

    #[test]
    fn the_store_is_detected() {
        assert!(is_c2pa_store(&store()));
    }

    #[test]
    fn the_type_decides_not_the_label() {
        let b = bx(b"jumb", &jumd(&C2PA_STORE_UUID, b"xyz"));
        assert!(is_c2pa_store(&b));
    }

    #[test]
    fn a_label_alone_is_not_a_store() {
        let b = bx(b"jumb", &jumd(&[0; 16], b"c2pa"));
        assert!(!is_c2pa_store(&b));
        let b = bx(b"jumb", &jumd(&JSON_UUID, b"c2pa"));
        assert!(!is_c2pa_store(&b));
    }

    #[test]
    fn a_uuid_differing_anywhere_is_not_a_store() {
        for i in 0..16 {
            let mut u = C2PA_STORE_UUID;
            u[i] ^= 1;
            assert!(
                !is_c2pa_store(&bx(b"jumb", &jumd(&u, b"c2pa"))),
                "byte {i} differs"
            );
        }
    }

    #[test]
    fn the_description_box_must_be_the_first_child() {
        let b = bx(
            b"jumb",
            &[bx(b"json", b"{}"), jumd(&C2PA_STORE_UUID, b"c2pa")].concat(),
        );
        assert!(!is_c2pa_store(&b));
        let b = bx(
            b"jumb",
            &[jumd(&JSON_UUID, b"x"), jumd(&C2PA_STORE_UUID, b"c2pa")].concat(),
        );
        assert!(!is_c2pa_store(&b));
    }

    #[test]
    fn a_store_inside_another_superbox_is_not_detected() {
        let b = bx(b"jumb", &[jumd(&JSON_UUID, b"outer"), store()].concat());
        assert!(!is_c2pa_store(&b));
        let b = bx(b"jumb", &store());
        assert!(!is_c2pa_store(&b));
    }

    #[test]
    fn a_short_description_box_is_not_a_store() {
        // A `jumd` holding only 10 bytes of the UUID.
        let b = bx(b"jumb", &bx(b"jumd", &C2PA_STORE_UUID[..10]));
        assert!(!is_c2pa_store(&b));
        // The header and 15 of the 16 bytes.
        let b = bx(b"jumb", &bx(b"jumd", &C2PA_STORE_UUID[..15]));
        assert!(!is_c2pa_store(&b));
        // Exactly the UUID, nothing after, is long enough.
        let b = bx(b"jumb", &bx(b"jumd", &C2PA_STORE_UUID));
        assert!(is_c2pa_store(&b));
    }

    #[test]
    fn the_outer_length_must_be_a_real_length() {
        let good = store();
        // LBox 0 (to the end of the data) and 1 (XLBox) are not detected.
        for lbox in [0u32, 1] {
            let mut b = good.clone();
            b[..4].copy_from_slice(&lbox.to_be_bytes());
            assert!(!is_c2pa_store(&b), "LBox {lbox}");
        }
        // Below the header size.
        for lbox in [2u32, 7] {
            let mut b = good.clone();
            b[..4].copy_from_slice(&lbox.to_be_bytes());
            assert!(!is_c2pa_store(&b), "LBox {lbox}");
        }
        // Beyond the data, by one byte.
        let mut b = good.clone();
        let beyond = u32::try_from(b.len() + 1).expect("short");
        b[..4].copy_from_slice(&beyond.to_be_bytes());
        assert!(!is_c2pa_store(&b));
        // Exactly the data, and the data followed by trailing bytes, are fine.
        assert!(is_c2pa_store(&good));
        let mut b = good;
        b.extend_from_slice(&[0, 0, 0]);
        assert!(is_c2pa_store(&b));
    }

    #[test]
    fn the_description_box_length_must_fit_its_parent() {
        let mut b = store();
        // The `jumd` LBox is at offset 8; make it run past the parent.
        let beyond = u32::try_from(b.len()).expect("short");
        b[8..12].copy_from_slice(&beyond.to_be_bytes());
        assert!(!is_c2pa_store(&b));
        // A `jumd` LBox below its own header and UUID.
        let mut b = store();
        b[8..12].copy_from_slice(&23u32.to_be_bytes());
        assert!(!is_c2pa_store(&b));
        let mut b = store();
        b[8..12].copy_from_slice(&0u32.to_be_bytes());
        assert!(!is_c2pa_store(&b));
    }

    #[test]
    fn the_outer_type_must_be_jumb() {
        for tbox in [b"json", b"jumd", b"free", b"JUMB", b"\0\0\0\0"] {
            let mut b = store();
            b[4..8].copy_from_slice(tbox);
            assert!(!is_c2pa_store(&b), "TBox {tbox:?}");
        }
        // The first child must be a `jumd`.
        let mut b = store();
        b[12..16].copy_from_slice(b"json");
        assert!(!is_c2pa_store(&b));
    }

    #[test]
    fn short_and_empty_input_is_not_a_store() {
        assert!(!is_c2pa_store(&[]));
        let b = store();
        for n in 0..b.len() {
            assert!(!is_c2pa_store(&b[..n]), "first {n} bytes");
        }
    }
    // ── wiring: the names the audit gives (AC2) ──────────────────────────────

    use crate::audit::{audit, Category, ItemKind, RegionKind, Severity};

    /// One JPEG segment: `FF marker length payload`.
    fn seg(marker: u8, payload: &[u8]) -> Vec<u8> {
        let mut v = vec![0xFF, marker];
        v.extend_from_slice(
            &u16::try_from(payload.len() + 2)
                .expect("short")
                .to_be_bytes(),
        );
        v.extend_from_slice(payload);
        v
    }

    /// An APP11 `JP` segment with instance `en`, sequence `z` and `data`.
    fn app11(en: u16, z: u32, data: &[u8]) -> Vec<u8> {
        let mut p = b"JP".to_vec();
        p.extend_from_slice(&en.to_be_bytes());
        p.extend_from_slice(&z.to_be_bytes());
        p.extend_from_slice(data);
        seg(0xEB, &p)
    }

    fn jpeg(parts: &[Vec<u8>]) -> Vec<u8> {
        let mut v = vec![0xFF, 0xD8];
        for p in parts {
            v.extend_from_slice(p);
        }
        v.extend_from_slice(&seg(0xDA, &[1, 1, 0, 0, 0x3F, 0]));
        v.extend_from_slice(&[0x12, 0x34, 0xFF, 0xD9]);
        v
    }

    fn crc32(bytes: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for &b in bytes {
            crc ^= u32::from(b);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    fn png_chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut crc_input = kind.to_vec();
        crc_input.extend_from_slice(data);
        let mut v = u32::try_from(data.len())
            .expect("short")
            .to_be_bytes()
            .to_vec();
        v.extend_from_slice(&crc_input);
        v.extend_from_slice(&crc32(&crc_input).to_be_bytes());
        v
    }

    /// A PNG with one `caBX` chunk of `data` between `IHDR` and `IDAT`.
    fn png(data: &[u8]) -> Vec<u8> {
        let mut v = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        v.extend_from_slice(&png_chunk(
            b"IHDR",
            &[0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0],
        ));
        v.extend_from_slice(&png_chunk(b"caBX", data));
        v.extend_from_slice(&png_chunk(b"IDAT", &[0x78, 0x01, 0, 0, 0]));
        v.extend_from_slice(&png_chunk(b"IEND", &[]));
        v
    }

    fn riff_chunk(code: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut v = code.to_vec();
        v.extend_from_slice(&u32::try_from(data.len()).expect("short").to_le_bytes());
        v.extend_from_slice(data);
        if data.len() % 2 == 1 {
            v.push(0);
        }
        v
    }

    /// A WebP with a `VP8X`, a `VP8 ` and one `C2PA` chunk of `data`.
    fn webp(data: &[u8]) -> Vec<u8> {
        let body = [
            riff_chunk(b"VP8X", &[0; 10]),
            riff_chunk(b"VP8 ", &[0; 10]),
            riff_chunk(b"C2PA", data),
        ]
        .concat();
        let mut v = b"RIFF".to_vec();
        v.extend_from_slice(&u32::try_from(body.len() + 4).expect("short").to_le_bytes());
        v.extend_from_slice(b"WEBP");
        v.extend_from_slice(&body);
        v
    }

    /// The region kinds of an audit, in inventory order.
    fn region_kinds(bytes: &[u8]) -> Vec<RegionKind> {
        audit(bytes)
            .items()
            .iter()
            .filter_map(|i| match i.kind() {
                ItemKind::Region { kind, .. } => Some(kind),
                ItemKind::Tag { .. } => None,
            })
            .collect()
    }

    fn other() -> Vec<u8> {
        bx(b"jumb", &jumd(&JSON_UUID, b"c2pa"))
    }

    #[test]
    fn each_container_names_a_store_c2pa_and_another_box_jumbf() {
        use RegionKind::{C2pa, Jumbf};
        assert_eq!(region_kinds(&jpeg(&[app11(1, 1, &store())])), [C2pa]);
        assert_eq!(region_kinds(&jpeg(&[app11(1, 1, &other())])), [Jumbf]);
        assert_eq!(region_kinds(&png(&store())), [C2pa]);
        assert_eq!(region_kinds(&png(&other())), [Jumbf]);
        assert_eq!(region_kinds(&webp(&store())), [C2pa]);
        assert_eq!(region_kinds(&webp(&other())), [Jumbf]);
    }

    #[test]
    fn a_split_store_names_both_segments() {
        use RegionKind::C2pa;
        let whole = store();
        let (first, rest) = whole.split_at(20);
        // Each continuation repeats `LBox` and `TBox` (JPEG XT).
        let second = [&whole[..8], rest].concat();
        let file = jpeg(&[app11(1, 1, first), app11(1, 2, &second)]);
        assert_eq!(region_kinds(&file), [C2pa, C2pa]);
        // The first part alone is a box cut short, so it is not detected.
        let other_first = bx(b"jumb", &jumd(&JSON_UUID, b"x"));
        let (a, b) = other_first.split_at(20);
        let file = jpeg(&[
            app11(1, 1, a),
            app11(1, 2, &[&other_first[..8], b].concat()),
        ]);
        assert_eq!(region_kinds(&file), [RegionKind::Jumbf, RegionKind::Jumbf]);
    }

    #[test]
    fn a_continuation_follows_only_a_c2pa_first_part_with_its_own_en() {
        use RegionKind::{C2pa, Jumbf};
        // `En` 2 has no C2PA `Z` = 1 segment.
        let file = jpeg(&[
            app11(1, 1, &store()),
            app11(2, 2, b"tail"),
            app11(1, 2, b"tail"),
        ]);
        // The `En` 1 `Z` = 2 segment does not repeat the header, so the run
        // ends at the store (DEC-006 amendment, rule 2): it is `jumbf`.
        assert_eq!(region_kinds(&file), [C2pa, Jumbf, Jumbf]);
        // A `Z` = 1 other box, then its continuation.
        let file = jpeg(&[app11(1, 1, &other()), app11(1, 2, b"tail")]);
        assert_eq!(region_kinds(&file), [Jumbf, Jumbf]);
        // Two stores in two instances: the C2PA one first.
        let file = jpeg(&[app11(1, 1, &store()), app11(2, 1, &other())]);
        assert_eq!(region_kinds(&file), [C2pa, Jumbf]);
    }

    /// A `Z` = 2 segment that comes before its `Z` = 1 segment is `Jumbf`.
    /// ExifTool 13.55 joins them and reads the store (DEC-006 rule 4, a recorded
    /// difference; fixture `jpeg-split-out-of-order`).
    #[test]
    fn a_continuation_before_its_first_part_is_jumbf() {
        use RegionKind::{C2pa, Jumbf};
        let file = jpeg(&[app11(1, 2, b"tail"), app11(1, 1, &store())]);
        assert_eq!(region_kinds(&file), [Jumbf, C2pa]);
    }

    #[test]
    fn a_c2pa_region_keeps_the_jumbf_category_and_severity() {
        for file in [
            jpeg(&[app11(1, 1, &store())]),
            png(&store()),
            webp(&store()),
        ] {
            let a = audit(&file);
            let cats: Vec<Category> = a.findings().iter().map(|f| f.category).collect();
            assert_eq!(cats, [Category::Jumbf]);
            assert_eq!(a.max_severity(), Some(Severity::Medium));
            assert!(a.health().clean, "{:?}", a.health());
        }
    }

    #[test]
    fn a_split_store_needs_every_part_to_repeat_the_header() {
        use RegionKind::{C2pa, Jumbf};
        let whole = store();
        let (first, rest) = whole.split_at(20);
        // The second part is missing: the box is longer than its data.
        assert_eq!(region_kinds(&jpeg(&[app11(1, 1, first)])), [Jumbf]);
        // The second part does not repeat `LBox` and `TBox`: it adds nothing.
        let file = jpeg(&[app11(1, 1, first), app11(1, 2, rest)]);
        assert_eq!(region_kinds(&file), [Jumbf, Jumbf]);
        // A second part of another instance adds nothing either.
        let second = [&whole[..8], rest].concat();
        let file = jpeg(&[app11(1, 1, first), app11(2, 2, &second)]);
        assert_eq!(region_kinds(&file), [Jumbf, Jumbf]);
        // The right part, in the right instance, completes it.
        let file = jpeg(&[app11(1, 1, first), app11(1, 2, &second)]);
        assert_eq!(region_kinds(&file), [C2pa, C2pa]);
        // A second part with 8 other bytes where the header should be: it is
        // not a continuation, even though its length would complete the box
        // (kills the mutant that drops the header check).
        let junk = [&[0xAA; 8][..], rest].concat();
        let file = jpeg(&[app11(1, 1, first), app11(1, 2, &junk)]);
        assert_eq!(region_kinds(&file), [Jumbf, Jumbf]);
    }

    /// The repeated header is not part of the box: a box whose `LBox` is 1 to
    /// 8 bytes beyond the data it has is cut short (kills the mutant that
    /// counts the repeated header into the length).
    #[test]
    fn a_split_store_is_judged_on_the_data_without_the_repeated_headers() {
        use RegionKind::{C2pa, Jumbf};
        let mut whole = store();
        let (first, rest) = whole.split_at(20);
        let (first, rest) = (first.to_vec(), rest.to_vec());
        let right = u32::from_be_bytes([whole[0], whole[1], whole[2], whole[3]]);
        for beyond in [1u32, 4, 8] {
            let long = (right + beyond).to_be_bytes();
            whole[..4].copy_from_slice(&long);
            let (mut a, mut b) = (first.clone(), [&whole[..8], &rest[..]].concat());
            a[..4].copy_from_slice(&long);
            b[..4].copy_from_slice(&long);
            let file = jpeg(&[app11(1, 1, &a), app11(1, 2, &b)]);
            assert_eq!(region_kinds(&file), [Jumbf, Jumbf], "{beyond} beyond");
        }
        // The control: the right `LBox`.
        let (a, b) = (first, [&store()[..8], &rest[..]].concat());
        let file = jpeg(&[app11(1, 1, &a), app11(1, 2, &b)]);
        assert_eq!(region_kinds(&file), [C2pa, C2pa]);
    }

    /// The three parts of a store, each continuation repeating the header:
    /// `(whole, [Z = 1 data, Z = 2 data, Z = 3 data])`.
    fn three_parts() -> (Vec<u8>, [Vec<u8>; 3]) {
        let whole = store();
        let head = whole[..8].to_vec();
        let parts = [
            whole[..20].to_vec(),
            [&head[..], &whole[20..50]].concat(),
            [&head[..], &whole[50..]].concat(),
        ];
        (whole, parts)
    }

    // The five ways a run of segments ends or does not (DEC-006 amendment,
    // rule 2). Each test has a control in which the run is whole.

    #[test]
    fn a_run_is_c2pa_when_every_part_follows_in_order() {
        use RegionKind::C2pa;
        let (_, [a, b, c]) = three_parts();
        let file = jpeg(&[app11(1, 1, &a), app11(1, 2, &b), app11(1, 3, &c)]);
        assert_eq!(region_kinds(&file), [C2pa, C2pa, C2pa]);
    }

    #[test]
    fn a_gap_in_z_ends_the_run() {
        use RegionKind::{C2pa, Jumbf};
        let (whole, [a, b, c]) = three_parts();
        // Z = 1 and 3: the box is cut short.
        let file = jpeg(&[app11(1, 1, &a), app11(1, 3, &b)]);
        assert_eq!(region_kinds(&file), [Jumbf, Jumbf]);
        // Z = 1, 2 and 4: the box is whole at Z = 2, and the Z = 4 segment is
        // not part of the run.
        let rest = [&whole[..8], &whole[20..]].concat();
        let file = jpeg(&[app11(1, 1, &a), app11(1, 2, &rest), app11(1, 4, &c)]);
        assert_eq!(region_kinds(&file), [C2pa, C2pa, Jumbf]);
        // Z = 1, 2 and 4 with the box cut short at Z = 2: nothing is named.
        let file = jpeg(&[app11(1, 1, &a), app11(1, 2, &b), app11(1, 4, &c)]);
        assert_eq!(region_kinds(&file), [Jumbf, Jumbf, Jumbf]);
        // Z = 1, 3 and 2: the run ends at the gap, so the whole Z = 2 segment
        // after it does not complete the box. (Skipping the Z = 3 segment
        // instead of ending the run would name all three `c2pa`.)
        let rest = [&whole[..8], &whole[20..]].concat();
        let file = jpeg(&[app11(1, 1, &a), app11(1, 3, &c), app11(1, 2, &rest)]);
        assert_eq!(region_kinds(&file), [Jumbf, Jumbf, Jumbf]);
    }

    #[test]
    fn a_duplicate_z_ends_the_run() {
        use RegionKind::{C2pa, Jumbf};
        let (whole, [a, b, c]) = three_parts();
        let rest = [&whole[..8], &whole[20..]].concat();
        // The box is whole at the first Z = 2; the second is not in the run.
        let file = jpeg(&[app11(1, 1, &a), app11(1, 2, &rest), app11(1, 2, &rest)]);
        assert_eq!(region_kinds(&file), [C2pa, C2pa, Jumbf]);
        // A duplicate before the box is whole: the run ends, the box is cut
        // short, and the Z = 3 segment does not rescue it.
        let file = jpeg(&[
            app11(1, 1, &a),
            app11(1, 2, &b),
            app11(1, 2, &b),
            app11(1, 3, &c),
        ]);
        assert_eq!(region_kinds(&file), [Jumbf, Jumbf, Jumbf, Jumbf]);
    }

    #[test]
    fn a_segment_without_the_header_ends_the_run() {
        use RegionKind::{C2pa, Jumbf};
        let (whole, [a, b, c]) = three_parts();
        let bare = whole[50..].to_vec();
        // The Z = 3 segment lacks the header, so the box stays cut short.
        let file = jpeg(&[app11(1, 1, &a), app11(1, 2, &b), app11(1, 3, &bare)]);
        assert_eq!(region_kinds(&file), [Jumbf, Jumbf, Jumbf]);
        // The box is whole at Z = 2; the bare Z = 3 segment is not in the run.
        let rest = [&whole[..8], &whole[20..]].concat();
        let file = jpeg(&[app11(1, 1, &a), app11(1, 2, &rest), app11(1, 3, &bare)]);
        assert_eq!(region_kinds(&file), [C2pa, C2pa, Jumbf]);
        // A Z = 2 segment without the header, then a whole Z = 2 segment: the
        // run ends at the first, so the second does not complete the box.
        // (Skipping the headerless segment would name all three `c2pa`.)
        let file = jpeg(&[app11(1, 1, &a), app11(1, 2, &bare), app11(1, 2, &rest)]);
        assert_eq!(region_kinds(&file), [Jumbf, Jumbf, Jumbf]);
        // The control: the same Z = 3 segment with its header.
        let file = jpeg(&[app11(1, 1, &a), app11(1, 2, &b), app11(1, 3, &c)]);
        assert_eq!(region_kinds(&file), [C2pa, C2pa, C2pa]);
    }

    #[test]
    fn a_new_z_1_of_the_same_en_ends_the_run() {
        use RegionKind::{C2pa, Jumbf};
        let (whole, [a, _, _]) = three_parts();
        let rest = [&whole[..8], &whole[20..]].concat();
        // A second box starts before the first is whole: the first is cut
        // short, and its continuation belongs to nobody who is C2PA.
        let file = jpeg(&[app11(1, 1, &a), app11(1, 1, &other()), app11(1, 2, &rest)]);
        assert_eq!(region_kinds(&file), [Jumbf, Jumbf, Jumbf]);
        // A whole store, then another box with its own continuation: the
        // continuation of the second box is not C2PA.
        let tail = [&other()[..8], b"tail"].concat();
        let file = jpeg(&[
            app11(1, 1, &a),
            app11(1, 2, &rest),
            app11(1, 1, &other()),
            app11(1, 2, &tail),
        ]);
        assert_eq!(region_kinds(&file), [C2pa, C2pa, Jumbf, Jumbf]);
        // A whole store, then a second whole store of the same `En`.
        let file = jpeg(&[app11(1, 1, &store()), app11(1, 1, &store())]);
        assert_eq!(region_kinds(&file), [C2pa, C2pa]);
    }

    #[test]
    fn a_segment_of_another_en_does_not_end_the_run() {
        use RegionKind::{C2pa, Jumbf};
        let (_, [a, b, c]) = three_parts();
        let file = jpeg(&[
            app11(1, 1, &a),
            app11(2, 1, &other()),
            app11(1, 2, &b),
            app11(2, 2, b"tail"),
            app11(1, 3, &c),
        ]);
        assert_eq!(region_kinds(&file), [C2pa, Jumbf, C2pa, Jumbf, C2pa]);
    }
}
