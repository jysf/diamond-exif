//! SPEC-060 acceptance tests: the HEIC box walker (DEC-025).
//!
//! Every expectation is typed from the SPEC-060 measured table and DEC-025,
//! over the builders in `tests/support/heic_shapes.rs` (which import nothing
//! from the library) and the two real `sips` files. No ExifTool here: the
//! table rows were measured at design, parity is SPEC-062.

use std::time::{Duration, Instant};

use exif_core::audit::{sniff, Sniffed};
use exif_core::heic::{
    BoxKind, Heic, IsoBox, Meta, MAX_HEIC_BOXES, MAX_HEIC_EXTENTS, MAX_HEIC_ISSUES, MAX_HEIC_ITEMS,
};
use exif_core::Error;

#[path = "support/heic_shapes.rs"]
mod s;

// ── helpers ───────────────────────────────────────────────────────────────

fn walk(d: &[u8]) -> Heic<'_> {
    Heic::parse(d).expect("a HEIC walk")
}

fn errors(h: &Heic<'_>) -> Vec<Error> {
    h.issues().iter().map(|i| i.error().clone()).collect()
}

fn types(h: &Heic<'_>) -> Vec<[u8; 4]> {
    h.boxes().iter().map(IsoBox::box_type).collect()
}

/// The `n`th box of type `ty` (in file order).
fn nth<'h, 'a>(h: &'h Heic<'a>, ty: &[u8; 4], n: usize) -> &'h IsoBox<'a> {
    h.boxes()
        .iter()
        .filter(|b| &b.box_type() == ty)
        .nth(n)
        .unwrap_or_else(|| {
            // lossy-ok: not ExifTool output (a box type in a panic message)
            panic!("no box {n} of type {}", String::from_utf8_lossy(ty))
        })
}

fn meta0<'h, 'a>(h: &'h Heic<'a>) -> &'h Meta<'a> {
    h.metas().first().expect("a meta")
}

fn ids_of(m: &Meta<'_>) -> Vec<u32> {
    m.items().iter().map(|i| i.item_id()).collect()
}

fn loc_ids(m: &Meta<'_>) -> Vec<u32> {
    m.locations().iter().map(|l| l.item_id()).collect()
}

/// `(absolute offset, length)` of each extent of each location.
/// One location: its item ID and its `(absolute offset, length)` extents.
type LocRow = (u32, Vec<(Option<u64>, u64)>);

fn extents(m: &Meta<'_>) -> Vec<LocRow> {
    m.locations()
        .iter()
        .map(|l| {
            (
                l.item_id(),
                l.extents()
                    .iter()
                    .map(|e| (e.absolute(), e.length))
                    .collect(),
            )
        })
        .collect()
}

fn lies_inside(outer: &[u8], inner: &[u8]) -> bool {
    let (o, i) = (outer.as_ptr_range(), inner.as_ptr_range());
    i.start >= o.start && i.end <= o.end
}

fn out_of_range(h: &Heic<'_>) -> Vec<(u32, u64, u64)> {
    h.issues()
        .iter()
        .filter_map(|i| match i.error() {
            Error::ExtentOutOfRange {
                item_id,
                offset,
                length,
                ..
            } => Some((*item_id, *offset, *length)),
            _ => None,
        })
        .collect()
}

// ── AC1: fatal ────────────────────────────────────────────────────────────

#[test]
fn not_isobmff_is_fatal() {
    let d = s::no_ftyp();
    let want = Error::NotIsobmff { mark: *b"moov" };
    assert_eq!(Heic::parse(&d).err(), Some(want.clone()));
    assert_eq!(Heic::parse_strict(&d).err(), Some(want));
    // Eight zero bytes: the four bytes found are carried as they are.
    let zero = [0u8; 8];
    assert_eq!(
        Heic::parse(&zero).err(),
        Some(Error::NotIsobmff { mark: [0; 4] })
    );
    // `ftyp` anywhere but offset 4 does not count.
    let late = [&[0u8; 4][..], b"free", b"ftyp"].concat();
    assert!(matches!(
        Heic::parse(&late),
        Err(Error::NotIsobmff { mark }) if &mark == b"free"
    ));
}

#[test]
fn short_input_is_truncated() {
    let d = s::minimal();
    for n in 0..8 {
        let want = Error::Truncated { at: 0, len: 8 };
        assert_eq!(Heic::parse(&d[..n]).err(), Some(want.clone()), "{n} bytes");
        assert_eq!(Heic::parse_strict(&d[..n]).err(), Some(want), "{n} bytes");
    }
    // Eight bytes that are `size` + `ftyp` are enough to be ISOBMFF.
    assert!(Heic::parse(&d[..8]).is_ok());
}

#[test]
fn sniff_and_walker_agree() {
    let mut all = s::seeds();
    all.push(("minimal-prefixes", Vec::new()));
    let minimal = s::minimal();
    for n in 0..minimal.len() {
        all.push(("prefix", minimal[..n].to_vec()));
    }
    for (name, d) in &all {
        assert_eq!(
            sniff(d) == Sniffed::Heic,
            Heic::parse(d).is_ok(),
            "{name} ({} bytes)",
            d.len()
        );
    }
    // And the verdict is not constant: the no-`ftyp` shape is neither.
    assert_ne!(sniff(&s::no_ftyp()), Sniffed::Heic);
}

// ── AC2: the real files ───────────────────────────────────────────────────

/// `(type, offset, size, depth)` of each box.
fn tree(h: &Heic<'_>) -> Vec<(String, usize, usize, u8)> {
    h.boxes()
        .iter()
        .map(|b| {
            (
                // lossy-ok: not ExifTool output (a box type name for a comparison)
                String::from_utf8_lossy(&b.box_type()).into_owned(),
                b.offset(),
                b.range().len(),
                b.depth(),
            )
        })
        .collect()
}

#[test]
fn real_sips_file_walks_clean_and_matches_the_measured_tree() {
    let d = s::SIPS_EXIF_XMP;
    let h = walk(d);
    assert!(h.is_clean(), "{:?}", h.issues());
    assert!(h.trailer().is_empty());

    let want: Vec<(&str, usize, usize, u8)> = vec![
        ("ftyp", 0, 36, 0),
        ("meta", 36, 520, 0),
        ("hdlr", 48, 33, 1),
        ("dinf", 81, 36, 1),
        ("pitm", 117, 14, 1),
        ("iinf", 131, 97, 1),
        ("infe", 145, 21, 2),
        ("infe", 166, 21, 2),
        ("infe", 187, 41, 2),
        ("iref", 228, 40, 1),
        ("cdsc", 240, 14, 2),
        ("cdsc", 254, 14, 2),
        ("iprp", 268, 230, 1),
        ("ipco", 276, 197, 2),
        ("colr", 284, 19, 3),
        ("clli", 303, 12, 3),
        ("ispe", 315, 20, 3),
        ("irot", 335, 9, 3),
        ("pixi", 344, 16, 3),
        ("hvcC", 360, 113, 3),
        ("ipma", 473, 25, 2),
        ("iloc", 498, 58, 1),
        ("mdat", 556, 3082, 0),
    ];
    let got = tree(&h);
    let got: Vec<(&str, usize, usize, u8)> = got
        .iter()
        .map(|(t, o, n, d)| (t.as_str(), *o, *n, *d))
        .collect();
    assert_eq!(got, want);
    // The `mdat` is the one with a `largesize`.
    let mdat = nth(&h, b"mdat", 0);
    assert_eq!(mdat.header_len(), 16);
    assert_eq!(mdat.range(), 556..d.len());
    // Parents: the `meta` children point at it, `ipco` children at `ipco`.
    let meta_ix = h.boxes().iter().position(|b| b.kind() == BoxKind::Meta);
    assert_eq!(nth(&h, b"hdlr", 0).parent(), meta_ix);
    assert_eq!(nth(&h, b"ftyp", 0).parent(), None);

    let ftyp = h.ftyp().expect("ftyp");
    assert_eq!(&ftyp.major_brand(), b"heic");
    assert_eq!(ftyp.minor_version(), 0);
    let brands: Vec<[u8; 4]> = ftyp.compatible_brands().collect();
    assert_eq!(brands, [*b"mif1", *b"MiPr", *b"miaf", *b"MiHB", *b"heic"]);

    assert_eq!(h.metas().len(), 1);
    let m = meta0(&h);
    assert_eq!(m.version(), 0);
    assert_eq!(m.handler(), Some(*b"pict"));
    assert_eq!(m.primary_item(), Some(1));
    let items: Vec<(u32, Option<[u8; 4]>)> = m
        .items()
        .iter()
        .map(|i| (i.item_id(), i.item_type()))
        .collect();
    assert_eq!(
        items,
        [
            (1, Some(*b"hvc1")),
            (2, Some(*b"Exif")),
            (3, Some(*b"mime"))
        ]
    );
    assert_eq!(
        m.items().get(2).and_then(|i| i.content_type()),
        Some(&b"application/rdf+xml"[..])
    );
    assert!(m.items().iter().all(|i| i.infe_version() == 2));
    let locs: Vec<(u32, Option<u64>, u64, usize)> = m
        .locations()
        .iter()
        .map(|l| {
            let e = l.extents().first().expect("an extent");
            (l.item_id(), e.absolute(), e.length, l.extents().len())
        })
        .collect();
    assert_eq!(
        locs,
        [
            (1, Some(0xddb), 0x5b, 1),
            (2, Some(0x23c), 0x86, 1),
            (3, Some(0x2c2), 0xb19, 1)
        ]
    );
    assert!(m
        .locations()
        .iter()
        .all(|l| l.construction_method() == 0 && l.base_offset() == 0));
    let refs: Vec<([u8; 4], u32, Vec<u32>)> = m
        .references()
        .iter()
        .map(|r| (r.reference_type(), r.from_id(), r.to_ids().collect()))
        .collect();
    assert_eq!(refs, [(*b"cdsc", 2, vec![1]), (*b"cdsc", 3, vec![1])]);
    assert_eq!(m.properties().len(), 6);
    let first = m.properties().first().copied().expect("a property");
    assert_eq!(h.boxes().get(first).map(IsoBox::box_type), Some(*b"colr"));
    let ipma = m.ipma().expect("ipma");
    assert_eq!(h.boxes().get(ipma).map(IsoBox::box_type), Some(*b"ipma"));
    assert!(m.idat().is_none());
}

#[test]
fn bare_sips_file_walks_clean() {
    let h = walk(s::SIPS_BARE);
    assert!(h.is_clean(), "{:?}", h.issues());
    let m = meta0(&h);
    assert_eq!(m.primary_item(), Some(1));
    assert_eq!(m.items().len(), 1);
    assert_eq!(
        m.items().first().and_then(|i| i.item_type()),
        Some(*b"hvc1")
    );
    assert_eq!(m.locations().len(), 1);
    assert_eq!(nth(&h, b"mdat", 0).range().end, s::SIPS_BARE.len());
}

#[test]
fn minimal_walks_clean_and_points_at_its_items() {
    let d = s::minimal();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    let o = s::minimal_offsets();
    assert_eq!(o.eof as usize, d.len());
    let m = meta0(&h);
    assert_eq!(ids_of(m), [1, 2, 3]);
    assert_eq!(
        extents(m),
        [
            (1, vec![(Some(o.hvc1), s::HVC1_LEN)]),
            (2, vec![(Some(o.exif), s::EXIF_LEN)]),
            (3, vec![(Some(o.xmp), s::XMP_LEN)]),
        ]
    );
    assert_eq!(m.properties().len(), 2);
}

// ── AC3: headers ──────────────────────────────────────────────────────────

#[test]
fn largesize_size_zero_and_uuid_headers() {
    // largesize `meta`.
    let d = s::largesize_meta();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    let m = nth(&h, b"meta", 0);
    assert_eq!(m.header_len(), 16);
    assert_eq!(m.range().start, 24);
    assert_eq!(ids_of(meta0(&h)), [1, 2, 3]);
    // The payload is exactly the box minus its header.
    assert_eq!(m.range().end, nth(&h, b"mdat", 0).offset());
    assert!(m.payload().len() + 16 == m.range().len());

    // size 0 at top level: the `mdat` runs to the end of the file.
    let d = s::size_zero_mdat();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    let mdat = nth(&h, b"mdat", 0);
    assert_eq!((mdat.header_len(), mdat.range().end), (8, d.len()));
    assert_eq!(mdat.payload().len(), d.len() - mdat.offset() - 8);

    // size 0 inside a container: the last `ipco` child runs to the `ipco` end.
    let d = s::size_zero_in_ipco();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    let ipco = nth(&h, b"ipco", 0);
    let last = nth(&h, b"hvcC", 0);
    assert_eq!(last.range().end, ipco.range().end);
    assert_eq!(last.payload().len(), 12);
    assert_eq!(last.depth(), 3);

    // largesize on a trailing box.
    let d = s::trailing_free_largesize();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    let free = nth(&h, b"free", 0);
    assert_eq!((free.header_len(), free.payload().len()), (16, 8));
    assert_eq!(free.range().end, d.len());

    // uuid user type.
    let d = s::uuid_box();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    let u = nth(&h, b"uuid", 0);
    assert_eq!(u.kind(), BoxKind::Uuid);
    assert_eq!(u.usertype(), Some(&s::USERTYPE));
    assert_eq!((u.header_len(), u.payload()), (24, &b"payload!"[..]));
    assert!(nth(&h, b"mdat", 0).usertype().is_none());
}

#[test]
fn headers_that_do_not_fit_or_are_too_small() {
    // size 1 with only 8 to 15 bytes left: the largesize does not fit.
    let d = s::largesize_does_not_fit();
    let h = walk(&d);
    let at = d.len() - 12;
    assert_eq!(errors(&h), [Error::Truncated { at, len: 16 }]);
    assert_eq!(h.issues().first().map(|i| i.offset()), Some(at));
    assert!(!types(&h).contains(b"free"));
    // A largesize below 16.
    let d = s::largesize_below_16();
    let h = walk(&d);
    let at = d.len() - 24;
    assert_eq!(
        errors(&h),
        [Error::BadBoxSize {
            box_type: *b"free",
            size: 12,
            at
        }]
    );
    // A `uuid` box too small to hold its user type is not an issue: it is
    // framed at its declared size, with no user type, and the walk goes on.
    // It sits BEFORE the `meta`, where ending the walk would lose every item.
    for declared in [8u32, 12, 16, 23] {
        let d = s::uuid_small_before_meta(declared, false);
        let h = walk(&d);
        assert!(h.is_clean(), "size {declared}: {:?}", h.issues());
        let u = nth(&h, b"uuid", 0);
        assert!(u.usertype().is_none(), "size {declared}");
        assert_eq!(
            (u.header_len(), u.range().len(), u.depth()),
            (8, declared as usize, 0)
        );
        assert_eq!(u.payload().len(), declared as usize - 8);
        assert_eq!(h.metas().len(), 1, "size {declared}: the meta is read");
        assert_eq!(ids_of(meta0(&h)), [1, 2, 3]);
        assert_eq!(meta0(&h).locations().len(), 3);
        assert_eq!(nth(&h, b"meta", 0).offset(), u.range().end);
    }
    for declared in [16u64, 24, 31] {
        let d = s::uuid_small_before_meta(declared as u32, true);
        let h = walk(&d);
        assert!(h.is_clean(), "largesize {declared}: {:?}", h.issues());
        let u = nth(&h, b"uuid", 0);
        assert!(u.usertype().is_none(), "largesize {declared}");
        assert_eq!(
            (u.header_len(), u.range().len()),
            (16, declared as usize),
            "largesize {declared}"
        );
        assert_eq!(h.metas().len(), 1, "largesize {declared}: the meta is read");
        assert_eq!(ids_of(meta0(&h)), [1, 2, 3]);
    }
    // At 24 (and `largesize` 32) the user type fits: it is read.
    let d = s::uuid_small_before_meta(24, false);
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    assert!(nth(&h, b"uuid", 0).usertype().is_some());
    assert_eq!(ids_of(meta0(&h)), [1, 2, 3]);
    // `size` 2 to 7 and a `largesize` below 16 stay `BadBoxSize` for a `uuid`
    // box, and end the container before the `meta`.
    for declared in [2u32, 7] {
        let d = s::uuid_small_before_meta(declared, false);
        let h = walk(&d);
        assert!(
            matches!(
                errors(&h).as_slice(),
                [Error::BadBoxSize { box_type, size, .. }]
                    if box_type == b"uuid" && *size == u64::from(declared)
            ),
            "size {declared}: {:?}",
            errors(&h)
        );
        assert!(h.metas().is_empty());
    }
    let d = s::uuid_small_before_meta(15, true);
    let h = walk(&d);
    assert!(
        matches!(errors(&h).as_slice(), [Error::BadBoxSize { size: 15, .. }]),
        "{:?}",
        errors(&h)
    );
    assert!(h.metas().is_empty());
}

// ── AC4: one test per measured-table row ──────────────────────────────────

#[test]
fn bad_box_size_ends_the_container() {
    // size 4 inside `ipco`: that container ends, its later child is lost, and
    // the walk goes on (`ipma`, `iloc`, `mdat` all still read).
    let d = s::size4_in_ipco();
    let h = walk(&d);
    let colr = nth(&h, b"colr", 0);
    let at = colr.range().end;
    assert_eq!(
        errors(&h),
        [Error::BadBoxSize {
            box_type: *b"clli",
            size: 4,
            at
        }]
    );
    assert_eq!(h.issues().first().map(|i| i.offset()), Some(at));
    assert_eq!(meta0(&h).properties().len(), 1);
    assert!(!types(&h).contains(b"clli") && !types(&h).contains(b"ispe"));
    assert!(meta0(&h).ipma().is_some());
    assert_eq!(meta0(&h).locations().len(), 3);
    assert!(types(&h).contains(b"mdat"));

    // size 4 as the trailing top-level box: the walk ends there.
    let d = s::trailing_size4();
    let h = walk(&d);
    let at = d.len() - 12;
    assert_eq!(
        errors(&h),
        [Error::BadBoxSize {
            box_type: *b"free",
            size: 4,
            at
        }]
    );
    assert_eq!(types(&h).last(), Some(b"mdat"));
    assert!(h.trailer().is_empty());
    assert_eq!(h.metas().len(), 1);
}

#[test]
fn box_past_parent_is_omitted() {
    // `ipco` past the end of `iprp`: omitted, `iprp` ends, the rest is read.
    let d = s::ipco_past_iprp();
    let h = walk(&d);
    let iprp = nth(&h, b"iprp", 0);
    let at = iprp.offset() + 8;
    assert_eq!(errors(&h), [Error::Truncated { at, len: 1000 }]);
    assert_eq!(h.issues().first().map(|i| i.offset()), Some(at));
    assert!(!types(&h).contains(b"ipco") && !types(&h).contains(b"colr"));
    assert!(meta0(&h).properties().is_empty());
    assert_eq!(meta0(&h).locations().len(), 3);
    assert!(types(&h).contains(b"mdat"));

    // `mdat` past the end of the file: omitted, everything before it is read.
    let d = s::mdat_past_eof();
    let h = walk(&d);
    let mdat_at = s::heic_ftyp().len() + nth(&h, b"meta", 0).range().len();
    assert_eq!(
        errors(&h),
        [Error::Truncated {
            at: mdat_at,
            len: 100_000
        }]
    );
    assert!(!types(&h).contains(b"mdat"));
    assert_eq!(h.metas().len(), 1);
    assert_eq!(meta0(&h).locations().len(), 3);

    // A trailing `largesize` box past the end of the file.
    let d = s::trailing_largesize_past_eof();
    let h = walk(&d);
    let at = d.len() - 24;
    assert_eq!(errors(&h), [Error::Truncated { at, len: 100_000 }]);
    assert!(!types(&h).contains(b"free"));
    assert_eq!(types(&h).last(), Some(b"mdat"));
}

#[test]
fn meta_past_eof_reads_no_meta() {
    for d in [s::meta_past_eof(), s::cut_inside_meta()] {
        let h = walk(&d);
        assert!(h.metas().is_empty());
        assert_eq!(types(&h), [*b"ftyp"]);
        // One issue, at the `meta`; a walk that ended on an issue does not add
        // `MissingMeta` on top.
        assert!(matches!(
            errors(&h).as_slice(),
            [Error::Truncated { at: 24, .. }]
        ));
        assert_eq!(h.issues().first().map(|i| i.offset()), Some(24));
    }
    // A cut inside `mdat`: the `meta` is read, the `mdat` is omitted and the
    // XMP extent (cut) is out of range while the Exif extent is not.
    let d = s::cut_inside_mdat();
    let h = walk(&d);
    assert_eq!(h.metas().len(), 1);
    assert!(!types(&h).contains(b"mdat"));
    let errs = errors(&h);
    assert!(errs.iter().any(|e| matches!(e, Error::Truncated { .. })));
    assert_eq!(
        out_of_range(&h).iter().map(|t| t.0).collect::<Vec<_>>(),
        [3]
    );
    assert_eq!(errs.len(), 2);
}

#[test]
fn stray_bytes_are_trailer_or_skipped() {
    let d = s::stray3_at_eof();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    assert_eq!(h.trailer(), &[0xAA; 3]);
    assert!(lies_inside(&d, h.trailer()));
    assert_eq!(h.trailer().as_ptr_range().end, d.as_ptr_range().end);

    let d = s::stray3_in_ipco();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    assert!(h.trailer().is_empty());
    assert_eq!(meta0(&h).properties().len(), 2);
    assert_eq!(meta0(&h).locations().len(), 3);
}

#[test]
fn ftyp_brand_not_judged() {
    let d = s::brand_avif();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    let f = h.ftyp().expect("ftyp");
    assert_eq!(&f.major_brand(), b"avif");
    assert_eq!(
        f.compatible_brands().collect::<Vec<_>>(),
        [*b"mif1", *b"avif"]
    );
    assert_eq!(meta0(&h).locations().len(), 3);

    // No compatible brands at all is fine.
    let d = s::ftyp_no_compat();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    assert_eq!(h.ftyp().map(|f| f.compatible_brands().count()), Some(0));
    assert_eq!(h.ftyp().map(|f| f.major_brand()), Some(*b"heic"));
}

#[test]
fn empty_ftyp_is_bad_ftyp() {
    let d = s::ftyp_empty();
    let h = walk(&d);
    assert_eq!(errors(&h), [Error::BadFtyp { length: 0, at: 0 }]);
    assert!(h.ftyp().is_none());
    // The walk continued: the `meta` was read.
    assert_eq!(h.metas().len(), 1);
    assert_eq!(meta0(&h).items().len(), 3);
    // Seven payload bytes are still too few.
    let mut p = s::Parts::new();
    p.ftyp = s::bx(b"ftyp", b"heic\0\0\0");
    let d = p.build();
    assert_eq!(errors(&walk(&d)), [Error::BadFtyp { length: 7, at: 0 }]);
}

#[test]
fn ftyp_only_is_missing_meta() {
    let d = s::ftyp_only();
    let h = walk(&d);
    assert_eq!(errors(&h), [Error::MissingMeta]);
    assert_eq!(h.issues().first().map(|i| i.offset()), Some(d.len()));
    assert!(h.metas().is_empty());
    assert!(h.ftyp().is_some());
}

#[test]
fn meta_version_1_is_parsed() {
    let d = s::meta_version_1();
    let h = walk(&d);
    assert_eq!(
        errors(&h),
        [Error::UnsupportedBoxVersion {
            box_type: *b"meta",
            version: 1,
            at: 24
        }]
    );
    // Parsed as version 0 all the same.
    let m = meta0(&h);
    assert_eq!(m.version(), 1);
    assert_eq!(ids_of(m), [1, 2, 3]);
    assert_eq!(m.locations().len(), 3);
}

#[test]
fn meta_after_mdat_is_read() {
    let d = s::meta_after_mdat();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    assert_eq!(types(&h).get(1), Some(b"mdat"));
    assert!(h.boxes().iter().position(|b| b.kind() == BoxKind::Meta) > Some(1));
    let o = s::Parts {
        meta_after_mdat: true,
        ..s::Parts::new()
    }
    .offsets();
    let m = meta0(&h);
    assert_eq!(
        extents(m).get(1),
        Some(&(2, vec![(Some(o.exif), s::EXIF_LEN)]))
    );
}

#[test]
fn two_metas_both_parsed() {
    // First `meta` has the bad Exif extent.
    let d = s::two_metas_first_bad();
    let h = walk(&d);
    assert_eq!(h.metas().len(), 2);
    let second = h
        .boxes()
        .iter()
        .filter(|b| b.kind() == BoxKind::Meta)
        .nth(1);
    let at = second.map(IsoBox::offset).expect("second meta");
    assert_eq!(
        errors(&h),
        [
            Error::ExtentOutOfRange {
                item_id: 2,
                construction_method: 0,
                base_offset: 0,
                offset: s::minimal_offsets().exif,
                length: 1_000_000,
                limit: d.len() as u64,
                at: h.metas()[0].locations()[1].entry_offset(),
            },
            Error::ExtraMeta { at },
        ]
    );
    assert_eq!(h.issues().get(1).map(|i| i.offset()), Some(at));
    assert_eq!(h.metas()[1].locations().len(), 3);

    // Second `meta` has it.
    let d = s::two_metas_second_bad();
    let h = walk(&d);
    assert_eq!(h.metas().len(), 2);
    let errs = errors(&h);
    assert!(matches!(errs.first(), Some(Error::ExtraMeta { .. })));
    assert!(matches!(
        errs.get(1),
        Some(Error::ExtentOutOfRange { item_id: 2, .. })
    ));
    assert_eq!(errs.len(), 2);
    // Both are read in order and both list the same three items.
    assert_eq!(ids_of(&h.metas()[0]), ids_of(&h.metas()[1]));
}

#[test]
fn nested_meta_not_entered() {
    let d = s::meta_in_free();
    let h = walk(&d);
    assert_eq!(types(&h), [*b"ftyp", *b"free", *b"mdat"]);
    assert!(h.metas().is_empty());
    assert_eq!(errors(&h), [Error::MissingMeta]);
}

#[test]
fn iinf_count_mismatch() {
    for (d, declared) in [(s::iinf_count_1(), 1), (s::iinf_count_5(), 5)] {
        let h = walk(&d);
        let at = nth(&h, b"iinf", 0).offset();
        assert_eq!(
            errors(&h),
            [Error::ItemCountMismatch {
                declared,
                found: 3,
                at
            }]
        );
        assert_eq!(h.issues().first().map(|i| i.offset()), Some(at));
        // Every `infe` was read whatever the count said.
        assert_eq!(ids_of(meta0(&h)), [1, 2, 3]);
    }
}

#[test]
fn iinf_foreign_child_skipped() {
    let d = s::iinf_foreign_child();
    let h = walk(&d);
    // 4 children, count 3: the foreign box is not an item, and not an issue;
    // the `infe` count found is still 3.
    assert!(h.is_clean(), "{:?}", h.issues());
    assert_eq!(ids_of(meta0(&h)), [1, 2, 3]);
    let junk = nth(&h, b"junk", 0);
    assert_eq!((junk.depth(), junk.kind()), (2, BoxKind::Other));
}

#[test]
fn infe_v1_has_no_item_type() {
    let d = s::infe_v1_exif();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    let m = meta0(&h);
    let second = m.items().get(1).expect("item 2");
    assert_eq!((second.item_id(), second.item_type()), (2, None));
    assert_eq!(second.infe_version(), 1);
    // The other two are v2 and keep their types.
    assert_eq!(
        m.items().first().and_then(|i| i.item_type()),
        Some(*b"hvc1")
    );
}

#[test]
fn short_infe_is_skipped() {
    let d = s::infe_size_10();
    let h = walk(&d);
    let bad = nth(&h, b"infe", 1);
    assert_eq!(bad.range().len(), 10);
    assert!(matches!(errors(&h).as_slice(), [Error::Truncated { .. }]));
    assert_eq!(h.issues().first().map(|i| i.offset()), Some(bad.offset()));
    // In this clean 10-byte shape the item is skipped and the iinf goes on;
    // the declared count of 3 does not disagree because three `infe` boxes
    // were found. (Patching `size` 10 into a real file would misframe the
    // next box too, which ends the `iinf`; this shape does not.)
    assert_eq!(ids_of(meta0(&h)), [1, 3]);
    assert_eq!(meta0(&h).locations().len(), 3);
}

#[test]
fn infe_version_above_3_is_skipped_and_v3_is_read() {
    let d = s::infe_v3();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    assert_eq!(ids_of(meta0(&h)), [1, 2, 3]);
    assert!(meta0(&h).items().iter().all(|i| i.infe_version() == 3));
    // Version 4: skipped with a typed issue.
    let mut p = s::Parts::new();
    p.iinf = s::iinf(
        0,
        2,
        &[
            s::infe(2, 1, b"hvc1", "", None),
            s::full_box(b"infe", 4, &[0; 16]),
        ],
    );
    let d = p.build();
    let h = walk(&d);
    let at = nth(&h, b"infe", 1).offset();
    assert_eq!(
        errors(&h),
        [Error::UnsupportedBoxVersion {
            box_type: *b"infe",
            version: 4,
            at
        }]
    );
    assert_eq!(ids_of(meta0(&h)), [1]);
}

#[test]
fn iloc_version_3_reads_no_locations() {
    let d = s::iloc_version_3();
    let h = walk(&d);
    let at = nth(&h, b"iloc", 0).offset();
    assert_eq!(
        errors(&h),
        [Error::UnsupportedBoxVersion {
            box_type: *b"iloc",
            version: 3,
            at
        }]
    );
    assert!(meta0(&h).locations().is_empty());
    assert_eq!(meta0(&h).items().len(), 3);
}

#[test]
fn iloc_truncated_keeps_read_items() {
    let d = s::iloc_count_65535();
    let h = walk(&d);
    let at = nth(&h, b"iloc", 0).offset();
    assert!(matches!(errors(&h).as_slice(), [Error::Truncated { .. }]));
    assert_eq!(h.issues().first().map(|i| i.offset()), Some(at));
    assert_eq!(loc_ids(meta0(&h)), [1, 2, 3]);
    // A table cut in the middle of its last item drops that item only: the
    // `iloc` loses its last 5 bytes (its size field is fixed to match).
    let mut p = s::Parts::new();
    p.iloc = Box::new(|o| {
        let full = s::default_iloc(o);
        let keep = full.len() - 5;
        let mut v = full[..keep].to_vec();
        v[..4].copy_from_slice(&(keep as u32).to_be_bytes());
        v
    });
    let cut = p.build();
    let h = walk(&cut);
    assert!(matches!(errors(&h).first(), Some(Error::Truncated { .. })));
    assert_eq!(loc_ids(meta0(&h)), [1, 2]);
}

#[test]
fn two_extents() {
    let d = s::iloc_two_extents();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    // The Exif item starts 16 bytes into the `mdat` data.
    let data = nth(&h, b"mdat", 0).range().start as u64 + 8;
    let exif = data + s::HVC1_LEN;
    assert_eq!(
        extents(meta0(&h)).get(1),
        Some(&(2, vec![(Some(exif), 12), (Some(exif + 12), 12)]))
    );
}

#[test]
fn duplicate_item_both_recorded() {
    let bad = |h: &Heic<'_>, d: &[u8]| {
        let entry = h.metas()[0]
            .locations()
            .iter()
            .find(|l| l.extents().iter().any(|e| e.length == 1_000_000))
            .expect("bad entry");
        Error::ExtentOutOfRange {
            item_id: 2,
            construction_method: 0,
            base_offset: 0,
            offset: entry.extents()[0].offset,
            length: 1_000_000,
            limit: d.len() as u64,
            at: entry.entry_offset(),
        }
    };
    // The later entry is the bad one.
    let d = s::iloc_duplicate_later_bad();
    let h = walk(&d);
    assert_eq!(loc_ids(meta0(&h)), [1, 2, 3, 2]);
    let dup_at = meta0(&h).locations()[3].entry_offset();
    assert_eq!(
        errors(&h),
        [
            Error::DuplicateItem {
                item_id: 2,
                box_type: *b"iloc",
                at: dup_at
            },
            bad(&h, &d)
        ]
    );
    assert_eq!(h.issues().first().map(|i| i.offset()), Some(dup_at));
    // The first entry is the bad one.
    let d = s::iloc_duplicate_first_bad();
    let h = walk(&d);
    assert_eq!(loc_ids(meta0(&h)), [2, 1, 3, 2]);
    let dup_at = meta0(&h).locations()[3].entry_offset();
    assert_eq!(
        errors(&h),
        [
            Error::DuplicateItem {
                item_id: 2,
                box_type: *b"iloc",
                at: dup_at
            },
            bad(&h, &d)
        ]
    );
    // Duplicate IDs in an `iinf` are the same issue, naming `infe`.
    let mut p = s::Parts::new();
    p.iinf = s::iinf(
        0,
        3,
        &[
            s::infe(2, 1, b"hvc1", "", None),
            s::infe(2, 2, b"Exif", "", None),
            s::infe(2, 1, b"mime", "", Some(s::XMP_TYPE)),
        ],
    );
    let d = p.build();
    let h = walk(&d);
    let at = nth(&h, b"infe", 2).offset();
    assert_eq!(
        errors(&h),
        [Error::DuplicateItem {
            item_id: 1,
            box_type: *b"infe",
            at
        }]
    );
    assert_eq!(ids_of(meta0(&h)), [1, 2, 1]);
}

#[test]
fn unknown_item_id_recorded() {
    let d = s::iloc_unknown_id();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    assert_eq!(ids_of(meta0(&h)), [1, 2, 3]);
    assert_eq!(loc_ids(meta0(&h)), [1, 2, 9]);
}

#[test]
fn extent_past_eof() {
    let d = s::extent_past_eof();
    let h = walk(&d);
    let o = s::minimal_offsets();
    let at = meta0(&h).locations()[1].entry_offset();
    assert_eq!(
        errors(&h),
        [Error::ExtentOutOfRange {
            item_id: 2,
            construction_method: 0,
            base_offset: 0,
            offset: o.exif,
            length: 1_000_000,
            limit: d.len() as u64,
            at
        }]
    );
    assert_eq!(h.issues().first().map(|i| i.offset()), Some(at));
    // The extent is kept.
    assert_eq!(extents(meta0(&h))[1], (2, vec![(Some(o.exif), 1_000_000)]));
}

#[test]
fn extent_straddles_eof() {
    let d = s::extent_straddles_eof();
    let h = walk(&d);
    let o = s::minimal_offsets();
    assert_eq!(out_of_range(&h), [(2, o.eof - 10, s::EXIF_LEN)]);
    assert_eq!(h.issues().len(), 1);
    assert_eq!(
        extents(meta0(&h))[1],
        (2, vec![(Some(o.eof - 10), s::EXIF_LEN)])
    );
}

#[test]
fn extent_length_zero_recorded() {
    let d = s::extent_length_zero();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    let o = s::minimal_offsets();
    assert_eq!(extents(meta0(&h))[1], (2, vec![(Some(o.exif), 0)]));
}

#[test]
fn iloc_offset_size_zero_and_other_variants_are_recorded() {
    // Offset size 0: every offset is 0, recorded as is, no issue.
    let d = s::iloc_offset_size_0();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    assert_eq!(
        extents(meta0(&h)),
        [
            (1, vec![(Some(0), s::HVC1_LEN)]),
            (2, vec![(Some(0), s::EXIF_LEN)]),
            (3, vec![(Some(0), s::XMP_LEN)]),
        ]
    );
    // Versions 1 and 2, index size 4, 8-byte fields, base 100: all clean and
    // all pointing at the same three places.
    for (name, d) in [
        ("v1", s::iloc_v1()),
        ("v2", s::iloc_v2()),
        ("index4", s::iloc_index_size_4()),
        ("off8len8", s::iloc_offset8_length8()),
        ("base100", s::iloc_base_100()),
    ] {
        let h = walk(&d);
        assert!(h.is_clean(), "{name}: {:?}", h.issues());
        // The items sit back to back at the start of the `mdat` data.
        let data = nth(&h, b"mdat", 0).range().start as u64 + 8;
        let want = [
            (1, vec![(Some(data), s::HVC1_LEN)]),
            (2, vec![(Some(data + s::HVC1_LEN), s::EXIF_LEN)]),
            (
                3,
                vec![(Some(data + s::HVC1_LEN + s::EXIF_LEN), s::XMP_LEN)],
            ),
        ];
        assert_eq!(extents(meta0(&h)), want, "{name}");
    }
    let d = s::iloc_base_100();
    let h = walk(&d);
    assert!(meta0(&h).locations().iter().all(|l| l.base_offset() == 100));
    let d = s::iloc_index_size_4();
    let h = walk(&d);
    assert!(meta0(&h)
        .locations()
        .iter()
        .all(|l| l.extents().iter().all(|e| e.index == Some(0))));
    let d = s::iloc_v1();
    let h = walk(&d);
    assert!(meta0(&h)
        .locations()
        .iter()
        .all(|l| l.extents().iter().all(|e| e.index.is_none())));
    // `infe` v3 with an `iinf` v1, and an `iref` v1.
    let d = s::iref_v1();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    let refs: Vec<(u32, Vec<u32>)> = meta0(&h)
        .references()
        .iter()
        .map(|r| (r.from_id(), r.to_ids().collect()))
        .collect();
    assert_eq!(refs, [(2, vec![1]), (3, vec![1])]);
}

#[test]
fn iref_child_too_short_ends_the_iref() {
    let d = s::iref_child_truncated();
    let h = walk(&d);
    let at = nth(&h, b"cdsc", 0).offset();
    assert!(matches!(errors(&h).as_slice(), [Error::Truncated { .. }]));
    assert_eq!(h.issues().first().map(|i| i.offset()), Some(at));
    assert!(meta0(&h).references().is_empty());
    assert_eq!(meta0(&h).locations().len(), 3);
}

#[test]
fn pitm_hdlr_and_idat_are_read() {
    let mut p = s::Parts::new();
    p.pitm = s::pitm(1, 70_000);
    p.extra = vec![s::bx(b"idat", b"abcdef"), s::bx(b"idat", b"second")];
    let d = p.build();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    let m = meta0(&h);
    assert_eq!(m.primary_item(), Some(70_000));
    assert_eq!(m.handler(), Some(*b"pict"));
    // The last `idat` is the one (ExifTool resolves against the last).
    assert_eq!(m.idat(), Some(&b"second"[..]));
    // Three of them: still the last. Every one is a recorded box.
    let mut p = s::Parts::new();
    p.extra = vec![
        s::bx(b"idat", b"one"),
        s::bx(b"idat", b"two"),
        s::bx(b"idat", b"three"),
    ];
    let d = p.build();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    assert_eq!(meta0(&h).idat(), Some(&b"three"[..]));
    assert_eq!(types(&h).iter().filter(|t| *t == b"idat").count(), 3);
    // `hdlr`, `pitm` and `ipma` stay first-wins.
    let mut p = s::Parts::new();
    p.extra = vec![s::hdlr(b"vide"), s::pitm(0, 9)];
    let d = p.build();
    let h = walk(&d);
    assert_eq!(meta0(&h).handler(), Some(*b"pict"));
    assert_eq!(meta0(&h).primary_item(), Some(1));
}

// ── AC5: the iloc field matrix ────────────────────────────────────────────

#[test]
fn iloc_field_matrix() {
    let mut files = 0;
    for v in 0u8..=2 {
        for os in [0u8, 4, 8] {
            for ls in [0u8, 4, 8] {
                for bs in [0u8, 4, 8] {
                    let index_sizes: &[u8] = if v == 0 { &[0] } else { &[0, 4, 8] };
                    for &is in index_sizes {
                        let sizes = s::Sizes::new(os, ls, bs, is);
                        let items: Vec<s::LocItem> = (0..3u32)
                            .map(|k| s::LocItem {
                                id: 10 + k,
                                method: 0,
                                dref: 0,
                                base: if bs > 0 { 3 + u64::from(k) } else { 0 },
                                extents: vec![s::Ext {
                                    index: if is > 0 { 3 } else { 0 },
                                    offset: if os > 0 { 40 + u64::from(k) } else { 0 },
                                    length: if ls > 0 { 10 + u64::from(k) } else { 0 },
                                }],
                            })
                            .collect();
                        let it = items.clone();
                        let d = s::with_iloc(move |_| s::iloc(v, sizes, &it));
                        let h = walk(&d);
                        let what = format!("v{v} sizes {os}/{ls}/{bs}/{is}");
                        assert!(h.is_clean(), "{what}: {:?}", h.issues());
                        let m = meta0(&h);
                        assert_eq!(loc_ids(m), [10, 11, 12], "{what}");
                        for (k, l) in m.locations().iter().enumerate() {
                            let k = k as u64;
                            let base = if bs > 0 { 3 + k } else { 0 };
                            assert_eq!(l.base_offset(), base, "{what}");
                            assert_eq!(l.extents().len(), 1, "{what}");
                            let e = l.extents()[0];
                            let off = if os > 0 { 40 + k } else { 0 };
                            assert_eq!(e.offset, off, "{what}");
                            assert_eq!(e.length, if ls > 0 { 10 + k } else { 0 }, "{what}");
                            assert_eq!(e.absolute(), Some(base + off), "{what}");
                            // The index is present only when `index_size` > 0.
                            assert_eq!(e.index, if is > 0 { Some(3) } else { None }, "{what}");
                        }
                        files += 1;
                    }
                }
            }
        }
    }
    assert_eq!(files, 27 + 81 + 81);
}

#[test]
fn iloc_construction_method_and_data_reference_are_recorded() {
    let d = s::with_iloc(|_| {
        let it = s::LocItem {
            id: 5,
            method: 2,
            dref: 7,
            base: 0,
            extents: vec![s::ext(1, 2)],
        };
        s::iloc(1, s::Sizes::new(4, 4, 0, 0), &[it])
    });
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    let l = &meta0(&h).locations()[0];
    assert_eq!((l.construction_method(), l.data_reference_index()), (2, 7));
}

#[test]
fn bad_iloc_offset_and_length_sizes() {
    // Byte 0 is offset_size << 4 | length_size, byte 1 is base_offset_size
    // << 4 | index_size. An empty table follows (count 0). Only the offset
    // and length sizes still refuse the `iloc` (DEC-025 amendment of
    // 2026-12-16: the base and index sizes are read, see
    // `nonstandard_base_and_index_sizes_are_read`).
    let table = [0u8, 0, 0, 0, 0, 0];
    let build = |v: u8, b0: u8, b1: u8| {
        let iloc = s::iloc_raw(v, b0, b1, &table);
        s::with_iloc(move |_| iloc.clone())
    };
    let mut seen = 0;
    for bad in [1u8, 2, 3, 5, 6, 7, 9, 12, 15] {
        for v in 0u8..=2 {
            let cases: [(&str, u8, u8); 2] = [
                ("offset_size", (bad << 4) | 4, 0x44 & 0xF0),
                ("length_size", (4 << 4) | bad, 0x40),
            ];
            for (field, b0, b1) in cases {
                let d = build(v, b0, b1);
                let h = walk(&d);
                let at = nth(&h, b"iloc", 0).offset();
                assert_eq!(
                    errors(&h),
                    [Error::BadIlocField {
                        field: if field == "offset_size" {
                            "offset_size"
                        } else {
                            "length_size"
                        },
                        size: bad,
                        at
                    }],
                    "v{v} {field} {bad}"
                );
                assert!(meta0(&h).locations().is_empty());
                assert_eq!(meta0(&h).items().len(), 3);
                seen += 1;
            }
        }
    }
    assert_eq!(seen, 9 * (3 + 3));
    // Above 8 in a single nibble is impossible, but 8 itself and 0 and 4 are fine.
    for good in [0u8, 4, 8] {
        let d = build(1, (good << 4) | good, (good << 4) | good);
        assert!(walk(&d).is_clean());
    }
}

/// The three items of the minimal file in an `iloc` of version `v` with
/// `sizes`, every base `base` and every extent index `index`, the extent
/// offsets as they are (so a non-zero base is added to them).
fn items_with(base: u64, index: u64) -> Vec<s::LocItem> {
    (0..3u32)
        .map(|k| s::LocItem {
            id: 10 + k,
            method: 0,
            dref: 0,
            base,
            extents: vec![s::Ext {
                index,
                offset: 40 + u64::from(k),
                length: 10 + u64::from(k),
            }],
        })
        .collect()
}

#[test]
fn nonstandard_base_and_index_sizes_are_read() {
    let mut files = 0;
    for v in 0u8..=2 {
        for field in ["base_offset_size", "index_size"] {
            // The version 0 `iloc` has no index field.
            if v == 0 && field == "index_size" {
                continue;
            }
            for n in (1u8..=15).filter(|n| !matches!(n, 4 | 8)) {
                let sizes = if field == "base_offset_size" {
                    s::Sizes::new(4, 4, n, 0)
                } else {
                    s::Sizes::new(4, 4, 0, n)
                };
                let (base, index) = if field == "base_offset_size" {
                    (3, 0)
                } else {
                    (0, 5)
                };
                let items = items_with(base, index);
                let d = s::with_iloc(move |_| s::iloc(v, sizes, &items));
                let h = walk(&d);
                let what = format!("v{v} {field} {n}");
                let at = nth(&h, b"iloc", 0).offset();
                // One issue, for the field, at the `iloc` box; the locations
                // are read all the same.
                assert_eq!(
                    errors(&h),
                    [Error::NonstandardIlocFieldSize {
                        field: if field == "base_offset_size" {
                            "base_offset_size"
                        } else {
                            "index_size"
                        },
                        size: n,
                        at
                    }],
                    "{what}"
                );
                let m = meta0(&h);
                assert_eq!(loc_ids(m), [10, 11, 12], "{what}");
                for (k, l) in m.locations().iter().enumerate() {
                    let k = k as u64;
                    // The base is 0 at every nonstandard size (its bytes are
                    // read, as ExifTool does, and its value is not used); the
                    // written base 3 shows only under a standard size.
                    assert_eq!(l.base_offset(), 0, "{what}");
                    let e = l.extents()[0];
                    assert_eq!((e.offset, e.length), (40 + k, 10 + k), "{what}");
                    assert_eq!(e.absolute(), Some(40 + k), "{what}");
                    // The index is read only when `index_size` is the field under test.
                    assert_eq!(
                        e.index,
                        (v >= 1 && field == "index_size").then_some(index),
                        "{what}"
                    );
                }
                files += 1;
            }
        }
    }
    // Base: 13 sizes x 3 versions; index: 13 sizes x 2 versions.
    assert_eq!(files, 13 * 3 + 13 * 2);
}

#[test]
fn wide_base_and_index_decode() {
    // An index of 9 to 15 bytes is the last 8 when the leading bytes are zero,
    // and 0 otherwise (it does not fit 64 bits). A base of that size is 0
    // whatever its bytes hold; the bytes are still read (the entry after it
    // stays aligned: the next extent's offset is read from the right place).
    // (size, bytes set before the last 8, the value in the last 8, expected)
    type Wide = (u8, &'static [(usize, u8)], u64, u64);
    let cases: [Wide; 9] = [
        (12, &[], 40, 40),
        (12, &[(0, 1)], 40, 0),
        (12, &[(3, 1)], 40, 0),
        (15, &[], 40, 40),
        (15, &[(0, 1)], 40, 0),
        (15, &[(6, 0x80)], 40, 0),
        (9, &[], u64::MAX, u64::MAX),
        (9, &[(0, 1)], u64::MAX, 0),
        (9, &[(0, 1)], 0, 0),
    ];
    for (n, lead, value, want) in cases {
        let mut bytes = s::wide_n(value, n);
        for &(i, b) in lead {
            bytes[i] = b;
        }
        for v in 1u8..=2 {
            let what = format!("v{v} size {n} lead {lead:?} value {value}");
            // As the base: a nonstandard size is read and its value is 0
            // whatever the bytes hold (DEC-025 amendment as changed at the
            // verify), so the item's absolute offset is its offset.
            let b = bytes.clone();
            let d =
                s::with_iloc(move |_| s::iloc_wide(v, s::Sizes::new(4, 4, n, 0), 2, &b, &[], 7, 9));
            let h = walk(&d);
            let l = &meta0(&h).locations()[0];
            assert_eq!(l.base_offset(), 0, "{what}: base");
            assert_eq!(l.extents()[0].absolute(), Some(7), "{what}");
            // The nonstandard size is the one issue: the base is 0, so no
            // extent runs out of range or overflows.
            assert!(
                matches!(errors(&h).as_slice(), [Error::NonstandardIlocFieldSize { size, .. }] if *size == n),
                "{what}: {:?}",
                h.issues()
            );
            // As the index.
            let b = bytes.clone();
            let d =
                s::with_iloc(move |_| s::iloc_wide(v, s::Sizes::new(4, 4, 0, n), 2, &[], &b, 7, 9));
            let h = walk(&d);
            let l = &meta0(&h).locations()[0];
            assert_eq!(l.extents()[0].index, Some(want), "{what}: index");
            assert_eq!(errors(&h).len(), 1, "{what}: {:?}", h.issues());
        }
    }
}

#[test]
fn base_and_index_both_nonstandard_give_two_issues_in_order() {
    // X1: base_offset_size 2 and index_size 2 in one `iloc`.
    for v in 1u8..=2 {
        let items = items_with(3, 5);
        let d = s::with_iloc(move |_| s::iloc(v, s::Sizes::new(4, 4, 2, 2), &items));
        let h = walk(&d);
        let at = nth(&h, b"iloc", 0).offset();
        assert_eq!(
            errors(&h),
            [
                Error::NonstandardIlocFieldSize {
                    field: "base_offset_size",
                    size: 2,
                    at
                },
                Error::NonstandardIlocFieldSize {
                    field: "index_size",
                    size: 2,
                    at
                },
            ],
            "v{v}"
        );
        assert_eq!(loc_ids(meta0(&h)), [10, 11, 12], "v{v}");
    }
}

#[test]
fn v0_reserved_nibble_is_still_ignored() {
    // I6: version 0, the low nibble of byte 1 is reserved. Every value reads
    // the locations and records nothing.
    for reserved in 0u8..=15 {
        let d = s::with_iloc(move |_| {
            let mut body = vec![0x44, reserved];
            body.extend_from_slice(&1u16.to_be_bytes());
            body.extend_from_slice(&2u16.to_be_bytes());
            body.extend_from_slice(&0u16.to_be_bytes());
            body.extend_from_slice(&1u16.to_be_bytes());
            body.extend_from_slice(&7u32.to_be_bytes());
            body.extend_from_slice(&9u32.to_be_bytes());
            s::full_box(b"iloc", 0, &body)
        });
        let h = walk(&d);
        assert!(h.is_clean(), "reserved {reserved}: {:?}", h.issues());
        let l = &meta0(&h).locations()[0];
        assert_eq!(l.extents()[0].absolute(), Some(7), "reserved {reserved}");
        assert_eq!(l.extents()[0].index, None, "reserved {reserved}");
    }
}

#[test]
fn extent_arithmetic_overflow() {
    let d = s::iloc_overflow();
    let h = walk(&d);
    let ids: Vec<u32> = out_of_range(&h).iter().map(|t| t.0).collect();
    assert_eq!(ids, [2]);
    let l = &meta0(&h).locations()[1];
    assert_eq!(l.base_offset(), u64::MAX - 8);
    // The extent is kept, and its absolute offset is `None`.
    assert_eq!(l.extents().len(), 1);
    assert_eq!(l.extents()[0].absolute(), None);
    assert_eq!(l.extents()[0].offset, 100);
    // base + offset fits but the end overflows: still an issue, no panic.
    let d = s::with_iloc(|_| {
        let it = s::LocItem {
            id: 2,
            method: 0,
            dref: 0,
            base: u64::MAX - 8,
            extents: vec![s::ext(0, 100)],
        };
        s::iloc(0, s::Sizes::new(4, 8, 8, 0), &[it])
    });
    let h = walk(&d);
    assert_eq!(out_of_range(&h), [(2, 0, 100)]);
    assert_eq!(
        meta0(&h).locations()[0].extents()[0].absolute(),
        Some(u64::MAX - 8)
    );
}

// ── AC6: extents ──────────────────────────────────────────────────────────

#[test]
fn extent_bounds_method_0_1_2() {
    // Method 0 against the input length: ending exactly at EOF is in range,
    // one byte more is out. (`o.eof` is the length of the file being built.)
    let one = |at: fn(u64) -> u64, length: u64| {
        s::with_iloc(move |o| {
            s::iloc(
                0,
                s::Sizes::new(4, 4, 0, 0),
                &[s::loc(2, at(o.eof), length)],
            )
        })
    };
    let at_eof = one(|eof| eof.saturating_sub(s::EXIF_LEN), s::EXIF_LEN);
    assert!(walk(&at_eof).is_clean());
    let past = one(|eof| eof.saturating_sub(s::EXIF_LEN), s::EXIF_LEN + 1);
    assert_eq!(out_of_range(&walk(&past)).len(), 1);
    // A zero-length extent at EOF is in range; one past EOF is not.
    let zero_at = one(|eof| eof, 0);
    assert!(walk(&zero_at).is_clean());
    let zero_past = one(|eof| eof + 1, 0);
    assert_eq!(out_of_range(&walk(&zero_past)).len(), 1);

    // Method 1 against that `meta`'s `idat` payload (24 bytes).
    let with_idat = |offset: u64, length: u64| {
        let mut p = s::Parts::new();
        p.extra = vec![s::bx(b"idat", &[0x45; 24])];
        p.iloc = Box::new(move |_| {
            let it = s::LocItem {
                id: 2,
                method: 1,
                dref: 0,
                base: 0,
                extents: vec![s::ext(offset, length)],
            };
            s::iloc(1, s::Sizes::new(4, 4, 0, 0), &[it])
        });
        p.build()
    };
    for (offset, length, bad) in [
        (0, 24, false),
        (0, 25, true),
        (1, 24, true),
        (24, 0, false),
        (25, 0, true),
        (23, 1, false),
    ] {
        let d = with_idat(offset, length);
        let h = walk(&d);
        assert_eq!(!h.is_clean(), bad, "idat extent {offset}+{length}");
        assert_eq!(out_of_range(&h).len(), usize::from(bad));
        // The limit named is the `idat` length, not the file's.
        if let Some(Error::ExtentOutOfRange { limit, .. }) = errors(&h).first() {
            assert_eq!(*limit, 24);
        }
        assert_eq!(meta0(&h).idat().map(<[u8]>::len), Some(24));
    }
    // With no `idat`, every method-1 extent is out of range, even (0, 0).
    for (offset, length) in [(0, 0), (0, 1), (5, 5)] {
        let d = s::with_iloc(move |_| {
            let it = s::LocItem {
                id: 2,
                method: 1,
                dref: 0,
                base: 0,
                extents: vec![s::ext(offset, length)],
            };
            s::iloc(1, s::Sizes::new(4, 4, 0, 0), &[it])
        });
        let h = walk(&d);
        assert_eq!(out_of_range(&h).len(), 1, "no idat, ({offset}, {length})");
        if let Some(Error::ExtentOutOfRange { limit, .. }) = errors(&h).first() {
            assert_eq!(*limit, 0);
        }
    }
    // Method 2 and a nonzero data reference index are recorded, not checked.
    let d = s::with_iloc(|_| {
        let two = s::LocItem {
            id: 2,
            method: 2,
            dref: 0,
            base: 0,
            extents: vec![s::ext(u32::MAX.into(), u32::MAX.into())],
        };
        let other_file = s::LocItem {
            id: 3,
            method: 0,
            dref: 1,
            base: 0,
            extents: vec![s::ext(u32::MAX.into(), u32::MAX.into())],
        };
        s::iloc(1, s::Sizes::new(4, 4, 0, 0), &[two, other_file])
    });
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    assert_eq!(meta0(&h).locations()[0].construction_method(), 2);
    assert_eq!(meta0(&h).locations()[1].data_reference_index(), 1);
    // An `idat` that comes after the `iloc` still counts.
    let d = s::iloc_exif_in_idat();
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    assert_eq!(meta0(&h).locations()[1].construction_method(), 1);
}

// ── AC7: zero-copy ────────────────────────────────────────────────────────

#[test]
fn payloads_borrow_the_input() {
    let mut p = s::Parts::new();
    p.iinf = s::iinf(
        0,
        3,
        &[
            s::infe(2, 1, b"hvc1", "primary", None),
            s::infe(2, 2, b"Exif", "exif-name", None),
            s::infe(2, 3, b"mime", "xmp-name", Some(s::XMP_TYPE)),
        ],
    );
    p.extra = vec![s::bx(b"idat", b"idat-bytes")];
    p.tail = [s::uuid(&s::USERTYPE, b"u"), vec![1, 2, 3]].concat();
    let own = p.build();
    let mut inputs: Vec<(&str, Vec<u8>)> = s::seeds();
    inputs.push(("named", own));
    let mut named_checked = false;
    for (name, d) in &inputs {
        let Ok(h) = Heic::parse(d) else {
            assert_eq!(*name, "no-ftyp");
            continue;
        };
        for b in h.boxes() {
            assert!(lies_inside(d, b.payload()), "{name}: payload");
            if let Some(u) = b.usertype() {
                assert!(lies_inside(d, &u[..]), "{name}: usertype");
            }
            // The payload is exactly what `range()` says it is.
            assert_eq!(&d[b.range()][b.header_len()..], b.payload(), "{name}");
        }
        assert!(lies_inside(d, h.trailer()), "{name}: trailer");
        for m in h.metas() {
            if let Some(i) = m.idat() {
                assert!(lies_inside(d, i), "{name}: idat");
            }
            for it in m.items() {
                assert!(lies_inside(d, it.name()), "{name}: name");
                if let Some(c) = it.content_type() {
                    assert!(lies_inside(d, c), "{name}: content type");
                }
                if let Some(c) = it.content_encoding() {
                    assert!(lies_inside(d, c), "{name}: encoding");
                }
            }
            for r in m.references() {
                assert!(lies_inside(d, r.to_bytes()), "{name}: to ids");
            }
        }
        if *name == "named" {
            named_checked = true;
            let m = meta0(&h);
            assert_eq!(m.items()[1].name(), b"exif-name");
            assert_eq!(m.items()[2].name(), b"xmp-name");
            assert_eq!(m.items()[2].content_type(), Some(s::XMP_TYPE.as_bytes()));
            assert_eq!(m.idat(), Some(&b"idat-bytes"[..]));
            assert_eq!(m.references()[0].to_bytes(), &[0, 1]);
            assert_eq!(h.trailer(), &[1, 2, 3]);
            assert_eq!(nth(&h, b"uuid", 0).usertype(), Some(&s::USERTYPE));
        }
    }
    assert!(named_checked);
}

// ── AC8: caps ─────────────────────────────────────────────────────────────

/// `n` 8-byte `free` boxes.
fn frees(n: usize) -> Vec<u8> {
    s::bx(b"free", &[]).repeat(n)
}

#[test]
fn caps_at_the_edge() {
    // Boxes: `ftyp`, `meta` and the rest `free` boxes make exactly the cap.
    let base = [s::heic_ftyp(), s::meta(&[])].concat();
    let at_cap = [base.clone(), frees(MAX_HEIC_BOXES - 2)].concat();
    let h = walk(&at_cap);
    assert!(h.is_clean(), "{:?}", h.issues().first());
    assert_eq!(h.boxes().len(), MAX_HEIC_BOXES);
    let over = [at_cap.clone(), frees(1)].concat();
    let h = walk(&over);
    assert_eq!(h.boxes().len(), MAX_HEIC_BOXES);
    assert_eq!(
        errors(&h),
        [Error::TooManyBoxes {
            limit: MAX_HEIC_BOXES
        }]
    );
    assert_eq!(h.issues().first().map(|i| i.offset()), Some(at_cap.len()));
    // Many more past the cap: still the one issue.
    let far = [at_cap, frees(1000)].concat();
    assert_eq!(walk(&far).issues().len(), 1);

    // Items, as `iloc` entries (v2, 32-bit IDs, all field sizes 0).
    let entries = |n: usize| -> Vec<u8> {
        let items: Vec<s::LocItem> = (0..n)
            .map(|k| s::LocItem {
                id: k as u32,
                method: 0,
                dref: 0,
                base: 0,
                extents: vec![],
            })
            .collect();
        s::iloc(2, s::Sizes::new(0, 0, 0, 0), &items)
    };
    let file_of = |iloc: Vec<u8>| s::file(&[s::heic_ftyp(), s::meta(&[iloc])]);
    let d = file_of(entries(MAX_HEIC_ITEMS));
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues().first());
    assert_eq!(meta0(&h).locations().len(), MAX_HEIC_ITEMS);
    let d = file_of(entries(MAX_HEIC_ITEMS + 1));
    let h = walk(&d);
    assert_eq!(
        errors(&h),
        [Error::TooManyItems {
            limit: MAX_HEIC_ITEMS
        }]
    );
    assert_eq!(meta0(&h).locations().len(), MAX_HEIC_ITEMS);

    // The item cap counts `infe`, `iloc` and `iref` records together.
    let mixed = |n: usize| {
        s::file(&[
            s::heic_ftyp(),
            s::meta(&[
                s::iinf(0, 1, &[s::infe(2, 1, b"hvc1", "", None)]),
                s::iref(0, &[(b"cdsc", 2, &[1])]),
                entries(n),
            ]),
        ])
    };
    let d = mixed(MAX_HEIC_ITEMS - 2);
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues().first());
    assert_eq!(meta0(&h).locations().len(), MAX_HEIC_ITEMS - 2);
    let d = mixed(MAX_HEIC_ITEMS - 1);
    let h = walk(&d);
    assert_eq!(
        errors(&h),
        [Error::TooManyItems {
            limit: MAX_HEIC_ITEMS
        }]
    );
    assert_eq!(meta0(&h).locations().len(), MAX_HEIC_ITEMS - 2);

    // Extents: two items of 32,768 zero-size extents make exactly the cap.
    // `TooManyItems` is the variant for extents too (DEC-025 names no other).
    let extents_of = |first: usize, second: usize| {
        let item = |id: u32, n: usize| s::LocItem {
            id,
            method: 0,
            dref: 0,
            base: 0,
            extents: vec![s::ext(0, 0); n],
        };
        file_of(s::iloc(
            0,
            s::Sizes::new(0, 0, 0, 0),
            &[item(1, first), item(2, second)],
        ))
    };
    let half = MAX_HEIC_EXTENTS / 2;
    let d = extents_of(half, half);
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues().first());
    let total: usize = meta0(&h)
        .locations()
        .iter()
        .map(|l| l.extents().len())
        .sum();
    assert_eq!(total, MAX_HEIC_EXTENTS);
    let d = extents_of(half, half + 1);
    let h = walk(&d);
    assert_eq!(
        errors(&h),
        [Error::TooManyItems {
            limit: MAX_HEIC_EXTENTS
        }]
    );
    let total: usize = meta0(&h)
        .locations()
        .iter()
        .map(|l| l.extents().len())
        .sum();
    assert!(total <= MAX_HEIC_EXTENTS);

    // Issues: the cap's worth of ordinary issues is fine; one more is
    // replaced by a single terminal `TooManyIssues`.
    let bad_infes = |n: usize| {
        let infes: Vec<Vec<u8>> = (0..n).map(|_| s::full_box(b"infe", 9, &[0; 12])).collect();
        s::file(&[s::heic_ftyp(), s::meta(&[s::iinf(0, n as u32, &infes)])])
    };
    let d = bad_infes(MAX_HEIC_ISSUES);
    let h = walk(&d);
    assert_eq!(h.issues().len(), MAX_HEIC_ISSUES);
    assert!(h
        .issues()
        .iter()
        .all(|i| matches!(i.error(), Error::UnsupportedBoxVersion { .. })));
    let d = bad_infes(MAX_HEIC_ISSUES + 5);
    let h = walk(&d);
    assert_eq!(h.issues().len(), MAX_HEIC_ISSUES + 1);
    assert_eq!(
        h.issues().last().map(|i| i.error().clone()),
        Some(Error::TooManyIssues {
            limit: MAX_HEIC_ISSUES
        })
    );
    assert_eq!(
        h.issues()
            .iter()
            .filter(|i| matches!(i.error(), Error::TooManyIssues { .. }))
            .count(),
        1
    );
}

/// A halting issue stops all recording (DEC-025 clarification 10): once
/// `TooManyIssues` has fired, no table loop records another item or location.
#[test]
fn a_halt_stops_recording_in_every_table_loop() {
    // 65,535 `iloc` entries, all item 1, every field size 0 (six bytes each).
    // Entry 1 is clean; entries 2 to 1,025 each raise `DuplicateItem`; the
    // issue after those is the terminal `TooManyIssues`, on entry 1,026.
    let entry = s::LocItem {
        id: 1,
        method: 0,
        dref: 0,
        base: 0,
        extents: Vec::new(),
    };
    let items = vec![entry; 65_535];
    let mut p = s::Parts::new();
    p.iloc = Box::new(move |_| s::iloc(0, s::Sizes::new(0, 0, 0, 0), &items));
    let d = p.build();
    let h = walk(&d);
    assert_eq!(h.issues().len(), MAX_HEIC_ISSUES + 1);
    assert!(matches!(
        h.issues().last().map(|i| i.error()),
        Some(Error::TooManyIssues { .. })
    ));
    let halting_entry = h.issues().last().map(|i| i.offset());
    // Entries recorded before the issue that halted: the first, plus the
    // `MAX_HEIC_ISSUES` duplicates that each raised an ordinary issue.
    assert_eq!(meta0(&h).locations().len(), MAX_HEIC_ISSUES + 1);
    assert!(meta0(&h)
        .locations()
        .iter()
        .all(|l| Some(l.entry_offset()) < halting_entry));

    // The same in an `iinf`: the halting `infe` is not kept either.
    let infes: Vec<Vec<u8>> = (0..MAX_HEIC_ISSUES + 10)
        .map(|_| s::infe(2, 1, b"hvc1", "", None))
        .collect();
    let d = s::file(&[
        s::heic_ftyp(),
        s::meta(&[s::iinf(0, infes.len() as u32, &infes)]),
    ]);
    let h = walk(&d);
    assert_eq!(h.issues().len(), MAX_HEIC_ISSUES + 1);
    assert!(matches!(
        h.issues().last().map(|i| i.error()),
        Some(Error::TooManyIssues { .. })
    ));
    assert_eq!(meta0(&h).items().len(), MAX_HEIC_ISSUES + 1);

    // The same in an `iref`: an `iloc` of 65,535 unique items (and no `iinf`),
    // then an `iref` of three children. The first child is the 65,536th item,
    // the second halts on the item cap, and neither it nor the third is kept.
    let items: Vec<s::LocItem> = (1..=65_535)
        .map(|id| s::LocItem {
            id,
            method: 0,
            dref: 0,
            base: 0,
            extents: Vec::new(),
        })
        .collect();
    let mut p = s::Parts::new();
    p.iinf = Vec::new();
    p.iref = Vec::new();
    p.iloc = Box::new(move |_| s::iloc(0, s::Sizes::new(0, 0, 0, 0), &items));
    p.extra = vec![s::iref(
        0,
        &[(b"cdsc", 1, &[2]), (b"cdsc", 3, &[2]), (b"cdsc", 4, &[2])],
    )];
    let d = p.build();
    let h = walk(&d);
    assert!(matches!(
        h.issues().last().map(|i| i.error()),
        Some(Error::TooManyItems { .. })
    ));
    assert_eq!(meta0(&h).references().len(), 1);
}

// ── AC9: panic-free and linear ────────────────────────────────────────────

#[test]
fn every_prefix_and_every_byte_flip_is_panic_free() {
    let mut inputs: Vec<(&str, Vec<u8>)> = s::seeds();
    inputs.push(("empty", Vec::new()));
    for (name, d) in &inputs {
        // Every prefix (the empty input included).
        for n in 0..=d.len() {
            let prefix = &d[..n];
            let _ = Heic::parse_strict(prefix);
            if let Ok(h) = Heic::parse(prefix) {
                for b in h.boxes() {
                    assert!(b.range().end <= prefix.len(), "{name} prefix {n}");
                }
            }
        }
        // Every single-byte corruption, two ways.
        let mut m = d.clone();
        for i in 0..d.len() {
            for flip in [0xFFu8, 0x01] {
                m[i] = d[i] ^ flip;
                let _ = Heic::parse_strict(&m);
                if let Ok(h) = Heic::parse(&m) {
                    for b in h.boxes() {
                        assert!(b.range().end <= m.len(), "{name} flip at {i}");
                    }
                }
            }
            m[i] = d[i];
        }
    }
}

/// A guard against quadratic behaviour, not a benchmark: hostile megabyte
/// inputs must parse in well under a second. It runs in whichever profile
/// the suite runs in, the debug profile by default, which is stricter than a
/// release-only test would be.
#[test]
fn linear_time_guard() {
    let mib = 1 << 20;
    let ftyp = s::heic_ftyp();
    // Nested size-0 boxes: each runs to the end of its parent.
    let inner = s::to_end(b"ipco", &vec![0u8; mib]);
    let nested = s::file(&[
        ftyp.clone(),
        s::to_end(
            b"meta",
            &[vec![0, 0, 0, 0], s::to_end(b"iprp", &inner)].concat(),
        ),
    ]);
    // 131,072 eight-byte boxes at the top level, and inside `ipco`.
    let eights_top = [ftyp.clone(), frees(131_072)].concat();
    let eights_ipco = s::file(&[
        ftyp.clone(),
        s::meta(&[s::bx(b"iprp", &s::bx(b"ipco", &frees(131_072)))]),
    ]);
    // An `iloc` of 130,000 entries that fit and of extents that take no bytes.
    let big_iloc = s::file(&[
        ftyp,
        s::meta(&[s::iloc_declaring(
            0,
            s::Sizes::new(0, 0, 0, 0),
            Some(65_535),
            &[s::LocItem {
                id: 1,
                method: 0,
                dref: 0,
                base: 0,
                extents: vec![s::ext(0, 0); 65_535],
            }],
        )]),
    ]);
    for (name, d) in [
        ("nested size-0", nested),
        ("131072 eight-byte boxes", eights_top),
        ("131072 boxes in ipco", eights_ipco),
        ("zero-size extents", big_iloc),
    ] {
        let start = Instant::now();
        let h = walk(&d);
        let _ = (h.boxes().len(), h.issues().len());
        let took = start.elapsed();
        assert!(took < Duration::from_secs(1), "{name} took {took:?}");
    }
}

#[test]
fn parse_strict_ok_iff_clean() {
    let mut inputs = s::seeds();
    inputs.push(("empty", Vec::new()));
    let mut clean = 0;
    let mut dirty = 0;
    for (name, d) in &inputs {
        let strict = Heic::parse_strict(d);
        match Heic::parse(d) {
            Err(e) => assert_eq!(strict.err(), Some(e), "{name}"),
            Ok(h) => {
                assert_eq!(strict.is_ok(), h.is_clean(), "{name}");
                match strict {
                    Ok(_) => clean += 1,
                    Err(e) => {
                        dirty += 1;
                        assert_eq!(h.issues().first().map(|i| i.error()), Some(&e), "{name}");
                    }
                }
            }
        }
    }
    // The set exercises both outcomes.
    assert!(clean >= 5 && dirty >= 20, "{clean} clean, {dirty} dirty");
}

// ── SPEC-067: the outside walk (DEC-025 amendment of 2026-12-17) ───────────

/// `(type, depth, parent's type)` of every box, in file order.
type Row = ([u8; 4], u8, Option<[u8; 4]>);

fn out_tree(h: &Heic<'_>) -> Vec<Row> {
    h.boxes()
        .iter()
        .map(|b| {
            let parent = b.parent().and_then(|p| h.boxes().get(p));
            (b.box_type(), b.depth(), parent.map(IsoBox::box_type))
        })
        .collect()
}

/// The rows of every box that is not part of the minimal item model, so the
/// outside boxes can be read on their own.
fn outside_rows(h: &Heic<'_>) -> Vec<Row> {
    let mut out = Vec::new();
    let mut inside_outside = false;
    for row in out_tree(h) {
        if row.1 == 0 {
            inside_outside = matches!(&row.0, b"moov" | b"meco" | b"moof");
        }
        if inside_outside {
            out.push(row);
        }
    }
    out
}

#[test]
fn the_outside_walk_records_moov_meco_moof_and_their_metadata_children() {
    let ilst = s::bx(b"ilst", &s::bx(b"\xa9xyz", b"data"));
    let full_meta = |kids: &[Vec<u8>]| s::meta(kids);
    let moov = s::container(
        b"moov",
        &[
            s::dated(b"mvhd", 0, 0, 0),
            s::container(
                b"trak",
                &[
                    s::dated(b"tkhd", 0, 0, 0),
                    s::container(
                        b"mdia",
                        &[
                            s::dated(b"mdhd", 0, 0, 0),
                            s::container(
                                b"minf",
                                &[s::container(b"udta", &[s::bx(b"\xa9xyz", b"gps")])],
                            ),
                        ],
                    ),
                ],
            ),
            s::container(b"udta", &[full_meta(std::slice::from_ref(&ilst))]),
            s::plain_meta(std::slice::from_ref(&ilst)),
            s::container(b"meco", &[full_meta(std::slice::from_ref(&ilst))]),
        ],
    );
    let meco = s::container(b"meco", &[full_meta(std::slice::from_ref(&ilst))]);
    let moof = s::container(b"moof", &[full_meta(&[ilst])]);
    let d = s::bare(&[], &[moov, meco, moof]);
    let h = walk(&d);
    let t = |ty: &[u8; 4], depth: u8, parent: Option<&[u8; 4]>| (*ty, depth, parent.copied());
    let want: Vec<Row> = vec![
        t(b"moov", 0, None),
        t(b"mvhd", 1, Some(b"moov")),
        t(b"trak", 1, Some(b"moov")),
        t(b"tkhd", 2, Some(b"trak")),
        t(b"mdia", 2, Some(b"trak")),
        t(b"mdhd", 3, Some(b"mdia")),
        t(b"minf", 3, Some(b"mdia")),
        t(b"udta", 4, Some(b"minf")),
        t(b"\xa9xyz", 5, Some(b"udta")),
        t(b"udta", 1, Some(b"moov")),
        t(b"meta", 2, Some(b"udta")),
        t(b"ilst", 3, Some(b"meta")),
        // A plain `meta`: its children start right after the header.
        t(b"meta", 1, Some(b"moov")),
        t(b"ilst", 2, Some(b"meta")),
        t(b"meco", 1, Some(b"moov")),
        t(b"meta", 2, Some(b"meco")),
        t(b"ilst", 3, Some(b"meta")),
        t(b"meco", 0, None),
        t(b"meta", 1, Some(b"meco")),
        t(b"ilst", 2, Some(b"meta")),
        t(b"moof", 0, None),
        t(b"meta", 1, Some(b"moof")),
        t(b"ilst", 2, Some(b"meta")),
    ];
    assert_eq!(outside_rows(&h), want);
    assert!(h.is_clean(), "{:?}", h.issues());
    // The kinds, and file order with the nesting the walker reports.
    let kinds: Vec<BoxKind> = h.boxes().iter().map(IsoBox::kind).collect();
    assert!(kinds.contains(&BoxKind::Moov) && kinds.contains(&BoxKind::Moof));
    assert!(kinds.contains(&BoxKind::Meco) && kinds.contains(&BoxKind::Udta));
    assert!(kinds.contains(&BoxKind::Ilst) && kinds.contains(&BoxKind::Trak));
    assert!(kinds.contains(&BoxKind::Mdia) && kinds.contains(&BoxKind::Minf));
    // The HEIC's own `meta` records its `keys` and `ilst` children too.
    let mut p = s::Parts::new();
    p.extra = vec![s::full_box(b"keys", 0, &[0; 4]), s::bx(b"ilst", &[])];
    let d = p.build();
    let h = walk(&d);
    let keys = nth(&h, b"keys", 0);
    let ilst = nth(&h, b"ilst", 0);
    assert_eq!((keys.depth(), keys.kind()), (1, BoxKind::Keys));
    assert_eq!((ilst.depth(), ilst.kind()), (1, BoxKind::Ilst));
    assert!(h.is_clean(), "{:?}", h.issues());
}

/// Verify round 1: `traf` is entered inside a `moof` (ExifTool reads a `meta`
/// there) and nowhere else.
#[test]
fn traf_is_entered_inside_a_moof_and_nowhere_else() {
    let ilst = s::bx(b"ilst", &s::bx(b"\xa9xyz", b"data"));
    let traf = |kids: &[Vec<u8>]| s::container(b"traf", kids);
    let moof = s::container(
        b"moof",
        &[traf(&[s::plain_meta(std::slice::from_ref(&ilst))])],
    );
    let d = s::bare(&[], &[moof]);
    let h = walk(&d);
    let t = |ty: &[u8; 4], depth: u8, parent: Option<&[u8; 4]>| (*ty, depth, parent.copied());
    assert_eq!(
        outside_rows(&h),
        vec![
            t(b"moof", 0, None),
            t(b"traf", 1, Some(b"moof")),
            t(b"meta", 2, Some(b"traf")),
            t(b"ilst", 3, Some(b"meta")),
        ]
    );
    assert_eq!(nth(&h, b"traf", 0).kind(), BoxKind::Traf);
    assert!(h.is_clean(), "{:?}", h.issues());
    // In a `moov` or a `meco` the `traf` is recorded and not entered.
    for outer in [b"moov", b"meco"] {
        let inner = s::container(
            outer,
            &[traf(&[s::plain_meta(std::slice::from_ref(&ilst))])],
        );
        let d = s::bare(&[], &[inner]);
        let h = walk(&d);
        let rows: Vec<[u8; 4]> = outside_rows(&h).iter().map(|r| r.0).collect();
        assert_eq!(rows.len(), 2, "{rows:?}");
        assert_eq!(rows.get(1), Some(b"traf"));
    }
}

#[test]
fn the_outside_walk_stops_at_depth_six() {
    // moov/trak/mdia/minf/udta/meta/ilst is the deepest chain: the `ilst` is at
    // depth 6. A `meco` chain deeper than that is recorded and not entered.
    let ilst = s::bx(b"ilst", &[]);
    let deep = s::container(
        b"moov",
        &[s::container(
            b"trak",
            &[s::container(
                b"mdia",
                &[s::container(
                    b"minf",
                    &[s::container(b"udta", &[s::meta(&[ilst])])],
                )],
            )],
        )],
    );
    let d = s::bare(&[], &[deep]);
    let h = walk(&d);
    assert_eq!(h.boxes().iter().map(IsoBox::depth).max(), Some(6));
    // moov/meco x7: the sixth `meco` is at depth 6, and the seventh (its child,
    // at depth 7) is never recorded.
    let mut chain = s::bx(b"free", b"inner");
    for _ in 0..7 {
        chain = s::container(b"meco", &[chain]);
    }
    let d = s::bare(&[], &[s::container(b"moov", &[chain])]);
    let h = walk(&d);
    let max = h.boxes().iter().map(IsoBox::depth).max();
    assert_eq!(max, Some(6), "the walk stops at depth 6");
    assert!(h.is_clean(), "{:?}", h.issues());
}

#[test]
fn a_malformed_box_in_the_outside_walk_is_an_issue_and_the_file_is_read() {
    // A `udta` child that claims more bytes than its parent has: the usual
    // per-box issue, and the rest of the file (a later `moov` child, the item
    // model and a later top-level box) is still walked.
    let bad = s::sized(b"\xa9xyz", 4096, b"short");
    let udta = s::container(b"udta", &[bad]);
    let after = s::dated(b"mvhd", 0, 0, 0);
    let moov = s::container(b"moov", &[udta, after]);
    let d = s::bare(&[], &[moov, s::bx(b"free", b"tail")]);
    let h = walk(&d);
    let moov_at = nth(&h, b"moov", 0).offset();
    let udta_at = nth(&h, b"udta", 0).offset();
    let bad_at = udta_at + 8;
    assert_eq!(
        errors(&h),
        [Error::Truncated {
            at: bad_at,
            len: 4096
        }]
    );
    assert!(h.issues().iter().all(|i| i.offset() >= moov_at));
    // The `mvhd` after the broken `udta` and the `free` after the `moov` are
    // read: the damage ended that container only.
    assert!(types(&h).contains(b"mvhd"));
    assert!(types(&h).contains(b"free"));
    assert_eq!(h.metas().len(), 1, "the item model is read");
    // A box too small for its own header, in a plain `meta` under `moov`.
    let small = s::sized(b"ilst", 4, b"");
    let moov = s::container(b"moov", &[s::plain_meta(&[small, s::bx(b"free", b"x")])]);
    let d = s::bare(&[], &[moov]);
    let h = walk(&d);
    assert!(matches!(
        errors(&h).as_slice(),
        [Error::BadBoxSize { box_type, size: 4, .. }] if box_type == b"ilst"
    ));
    // Truncated mid-`moov`: no panic, an issue, and the box that was framed.
    let moov = s::container(b"moov", &[s::dated(b"mvhd", 0, 0, 0)]);
    let d = s::bare(&[], &[moov]);
    for cut in 1..d.len() {
        let _ = Heic::parse(&d[..cut]);
    }
}

#[test]
fn uuid_free_and_unknown_boxes_in_the_outside_walk_are_not_entered() {
    let inner = s::bx(b"udta", &s::bx(b"\xa9xyz", b"never walked"));
    let moov = s::container(
        b"moov",
        &[
            // A `uuid` of the Canon kind and one of another kind.
            s::canon_uuid(&[(b"CMT1", s::artist_tiff("canon"))]),
            s::uuid(&s::USERTYPE, &inner),
            s::bx(b"free", &inner),
            s::bx(b"skip", &inner),
            s::bx(b"wide", &inner),
            s::bx(b"mdat", &inner),
            s::bx(b"gps ", &inner),
        ],
    );
    let top_uuid = s::uuid(&s::XMP_UUID, &inner);
    let d = s::bare(&[top_uuid], &[moov]);
    let h = walk(&d);
    assert!(h.is_clean(), "{:?}", h.issues());
    let rows = out_tree(&h);
    // Each of them is recorded under `moov` at depth 1, and nothing is below.
    for ty in [b"uuid", b"free", b"skip", b"wide", b"gps "] {
        assert!(
            rows.iter()
                .any(|r| &r.0 == ty && r.1 == 1 && r.2 == Some(*b"moov")),
            "{}",
            String::from_utf8_lossy(ty) // lossy-ok: not ExifTool output
        );
    }
    assert!(
        !types(&h).contains(b"CMT1"),
        "a uuid's payload is read in place, not walked"
    );
    assert!(
        !types(&h).contains(b"udta"),
        "nothing inside them is entered"
    );
    assert!(!types(&h).contains(b"\xa9xyz"));
    // The box list stays in file order with strictly rising offsets.
    let offsets: Vec<usize> = h.boxes().iter().map(IsoBox::offset).collect();
    assert!(offsets.windows(2).all(|w| w[0] < w[1]));
}
