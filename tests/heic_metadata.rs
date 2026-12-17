//! SPEC-061 acceptance tests: HEIC item resolution, Exif blocks and located
//! XMP and ICC regions (DEC-026).
//!
//! Every expectation is typed from the SPEC-061 measured table and DEC-026,
//! over the builders in `tests/support/heic_item_shapes.rs` (which import
//! nothing from the library) and the two real `sips` files. The ExifTool
//! side of each row is in `tests/heic_items_oracle.rs`.

use std::time::{Duration, Instant};

use exif_core::heic::metadata::{read, read_with, HeicMetadata, HeicRegion, MAX_HEIC_EXIF_BLOCKS};
use exif_core::heic::{Heic, HeicIssue, MAX_HEIC_ISSUES};
use exif_core::Error;

#[path = "support/heic_item_judge.rs"]
mod heic_item_judge;
#[path = "support/heic_item_shapes.rs"]
mod heic_item_shapes;
#[path = "support/heic_shapes.rs"]
mod heic_shapes;
#[path = "support/tools.rs"]
mod tools;

use heic_item_judge::{ours_reading, variant_name};
use heic_item_shapes::*;

// ── helpers ───────────────────────────────────────────────────────────────

/// Whether `inner` lies inside `outer` (by address), and where.
fn inside(outer: &[u8], inner: &[u8]) -> bool {
    let o = outer.as_ptr() as usize;
    let i = inner.as_ptr() as usize;
    i >= o && i + inner.len() <= o + outer.len()
}

fn offset_in(outer: &[u8], inner: &[u8]) -> usize {
    inner.as_ptr() as usize - outer.as_ptr() as usize
}

/// The expected issue offset and error for `x`, checked against `i`.
fn check_issue(row: &Row, x: &Ix, i: &HeicIssue, ctx: &str) {
    let lay = &row.built.layout;
    let at = lay.issue_at(x.meta, x.id);
    let name = variant_name(i.error());
    assert_eq!(
        name,
        x.variant(),
        "{}: {ctx}: issue variant {:?} (at {})",
        row.name,
        i.error(),
        i.offset()
    );
    let (want_err, want_at): (Option<Error>, Option<usize>) = match &x.k {
        K::Extent | K::Name(_) => (None, (!matches!(x.k, K::Name(_))).then_some(at)),
        K::DuplicateInfe => {
            let second = lay.metas[x.meta]
                .infe_at
                .iter()
                .filter(|(id, _)| *id == x.id)
                .nth(1)
                .map(|(_, a)| *a)
                .expect("a second infe");
            (
                Some(Error::DuplicateItem {
                    item_id: x.id,
                    box_type: *b"infe",
                    at: second,
                }),
                Some(second),
            )
        }
        K::ExtraMeta => {
            let at = lay.metas[x.id as usize].at;
            (Some(Error::ExtraMeta { at }), Some(at))
        }
        K::NoExtents => (Some(Error::NoItemExtents { item_id: x.id }), Some(at)),
        K::Protected(p) => (
            Some(Error::ProtectedItem {
                item_id: x.id,
                protection_index: *p,
            }),
            Some(at),
        ),
        K::Unsupported(m, d) => (
            Some(Error::UnsupportedItemLocation {
                item_id: x.id,
                construction_method: *m,
                data_reference_index: *d,
            }),
            Some(at),
        ),
        K::Empty => (Some(Error::EmptyItem { item_id: x.id }), Some(at)),
        K::Fragmented(p) => (
            Some(Error::FragmentedItem {
                item_id: x.id,
                pieces: *p,
            }),
            Some(at),
        ),
        K::TooLarge(n, b) => (
            Some(Error::ItemTooLarge {
                item_id: x.id,
                needed: *n,
                budget: *b,
            }),
            Some(at),
        ),
        K::TooMany => (
            Some(Error::TooManyExifBlocks {
                item_id: x.id,
                cap: MAX_HEIC_EXIF_BLOCKS,
            }),
            Some(at),
        ),
        K::MissingOffset => (Some(Error::MissingExifOffset { item_id: x.id }), Some(at)),
        K::OffsetOut(o, l) => (
            Some(Error::ExifOffsetOutOfRange {
                item_id: x.id,
                offset: *o,
                len: *l,
            }),
            Some(at),
        ),
        K::Extra => (Some(Error::ExtraExif { at }), Some(at)),
    };
    if let Some(e) = want_err {
        assert_eq!(i.error(), &e, "{}: {ctx}: issue fields", row.name);
    }
    if let Some(a) = want_at {
        assert_eq!(i.offset(), a, "{}: {ctx}: issue offset", row.name);
    }
    if matches!(x.k, K::Extent) {
        assert!(
            matches!(i.error(), Error::ExtentOutOfRange { item_id, at, .. }
                if *item_id == x.id && *at == i.offset()),
            "{}: {ctx}: extent issue {:?}",
            row.name,
            i.error()
        );
    }
}

/// Every block, region and issue of `m` against `exp`.
fn check(row: &Row, exp: &Exp, m: &HeicMetadata<'_>, ctx: &str) {
    let data = row.bytes();
    let name = row.name;
    // Blocks.
    assert_eq!(
        m.exif_blocks().len(),
        exp.blocks.len(),
        "{name}: {ctx}: block count"
    );
    for (b, e) in m.exif_blocks().iter().zip(&exp.blocks) {
        assert_eq!(
            (b.meta(), b.item_id(), b.joined()),
            (e.meta, e.id, e.joined),
            "{name}: {ctx}: block meta, item, joined"
        );
        assert_eq!(b.tiff(), &e.tiff[..], "{name}: {ctx}: block {} tiff", e.id);
        match (b.tiff_at(), e.joined) {
            (Some(at), false) => {
                assert_eq!(
                    data.get(at..at + b.tiff().len()),
                    Some(b.tiff()),
                    "{name}: {ctx}: tiff_at indexes the same bytes"
                );
                assert_eq!(offset_in(data, b.tiff()), at, "{name}: {ctx}: tiff_at");
            }
            (None, true) => {}
            (at, joined) => panic!("{name}: {ctx}: tiff_at {at:?} with joined {joined}"),
        }
        match (&e.t, b.container()) {
            (T::Ok(a), Ok(c)) => {
                let entry = c
                    .ifd0()
                    .and_then(|i| i.entry(exif_core::tiff::tags::ARTIST))
                    .expect("an Artist entry");
                let got = c.ascii(entry).expect("ascii");
                assert_eq!(got.as_bytes(), a.as_bytes(), "{name}: {ctx}: Artist");
            }
            (T::OkAny, Ok(_)) | (T::Err, Err(_)) => {}
            (t, c) => panic!(
                "{name}: {ctx}: block {} wanted {t:?}, got {:?}",
                e.id,
                c.is_ok()
            ),
        }
    }
    // Regions.
    assert_eq!(
        m.regions().len(),
        exp.regions.len(),
        "{name}: {ctx}: region count"
    );
    for (r, e) in m.regions().iter().zip(&exp.regions) {
        match (r, e) {
            (
                HeicRegion::Xmp {
                    meta,
                    item_id,
                    data: d,
                    encoding,
                    joined,
                },
                Rg::Xmp {
                    meta: em,
                    id,
                    data: ed,
                    enc,
                    joined: ej,
                },
            ) => {
                assert_eq!(
                    (*meta, *item_id, *joined),
                    (*em, *id, *ej),
                    "{name}: {ctx}: xmp"
                );
                assert_eq!(*d, &ed[..], "{name}: {ctx}: xmp {id} data");
                assert_eq!(
                    encoding.map(|e| e.to_vec()),
                    enc.map(|e| e.as_bytes().to_vec()),
                    "{name}: {ctx}: xmp {id} encoding"
                );
            }
            (
                HeicRegion::Icc {
                    meta,
                    offset,
                    colour_type,
                    data: d,
                },
                Rg::Icc {
                    meta: em,
                    colr,
                    ty,
                    data: ed,
                },
            ) => {
                assert_eq!(*meta, *em, "{name}: {ctx}: icc meta");
                assert_eq!(
                    *offset, row.built.layout.metas[*em].colr_at[*colr],
                    "{name}: {ctx}: icc box offset"
                );
                assert_eq!(colour_type, ty, "{name}: {ctx}: icc colour type");
                assert_eq!(*d, &ed[..], "{name}: {ctx}: icc body");
                assert!(inside(data, d), "{name}: {ctx}: icc body borrowed");
            }
            (r, e) => panic!("{name}: {ctx}: region {r:?} wanted {e:?}"),
        }
    }
    // The items present but not read (DEC-026), counted outside the issues.
    assert_eq!(m.unread_items(), exp.unread, "{name}: {ctx}: unread_items");
    // Issues: the walker's, then the extraction's, all hand-typed.
    let got: Vec<&HeicIssue> = m.heic_issues().iter().collect();
    assert_eq!(
        got.len(),
        exp.issues.len(),
        "{name}: {ctx}: issues {:?}",
        m.heic_issues()
    );
    for (i, x) in got.into_iter().zip(&exp.issues) {
        check_issue(row, x, i, ctx);
    }
}

/// One row under both entry points.
fn run_row(row: &Row) {
    let data = row.bytes();
    let mut scratch = Vec::new();
    {
        let m = read_with(data, &mut scratch).expect("reads");
        check(row, &row.exp, &m, "read_with");
    }
    let (ours, _) = ours_reading(data);
    assert_eq!(ours, row.ours, "{}: our reading", row.name);
    let m = read(data).expect("reads");
    check(row, row.read_exp(), &m, "read");
}

fn run_group(group: char, ids: &[&str]) {
    let rows: Vec<Row> = rows().into_iter().filter(|r| r.group() == group).collect();
    for id in ids {
        assert!(
            rows.iter().any(|r| r.id == *id),
            "the table row {id} has no shape"
        );
    }
    for r in &rows {
        assert!(
            ids.contains(&r.id),
            "{}: a row {} outside the group",
            r.name,
            r.id
        );
        run_row(r);
    }
}

// ── AC1 ───────────────────────────────────────────────────────────────────

#[test]
fn entry_points_fail_exactly_when_the_walk_does() {
    let mut inputs: Vec<Vec<u8>> = rows().into_iter().map(|r| r.built.bytes).collect();
    inputs.extend([
        Vec::new(),
        b"short".to_vec(),
        b"this is not an ISO base media file at all".to_vec(),
        b"\0\0\0\x18ftyp".to_vec(),
        heic_shapes::no_ftyp(),
        heic_shapes::minimal()[..7].to_vec(),
    ]);
    inputs.extend(heic_shapes::seeds().into_iter().map(|(_, b)| b));
    let mut fatal = 0;
    for d in &inputs {
        let walk = Heic::parse(d);
        let mut scratch = vec![1, 2, 3];
        let with = read_with(d, &mut scratch);
        assert_eq!(read(d).err(), walk.as_ref().err().cloned(), "read");
        assert_eq!(with.as_ref().err(), walk.as_ref().err(), "read_with");
        if walk.is_err() {
            fatal += 1;
            assert!(scratch.is_empty(), "read_with clears the buffer first");
        }
    }
    assert!(fatal >= 5, "the control inputs must include fatal ones");
}

// ── AC2 ───────────────────────────────────────────────────────────────────

#[test]
fn real_sips_file_reads_exif_gps_and_xmp() {
    let d = heic_shapes::SIPS_EXIF_XMP;
    let mut scratch = Vec::new();
    for with_buffer in [true, false] {
        let m = if with_buffer {
            read_with(d, &mut scratch).expect("reads")
        } else {
            read(d).expect("reads")
        };
        assert!(m.is_clean(), "{:?}", m.heic_issues());
        let [b] = m.exif_blocks() else {
            panic!("one block")
        };
        assert!(
            b.tiff_at().is_some() && !b.joined(),
            "borrowed from the input"
        );
        assert!(inside(d, b.tiff()));
        let c = b.container().expect("parsed");
        let artist = c
            .ifd0()
            .and_then(|i| i.entry(exif_core::tiff::tags::ARTIST))
            .and_then(|e| c.ascii(e).ok())
            .expect("Artist");
        assert_eq!(artist.as_bytes(), b"Tester");
        // The GPS latitude is 48 degrees 51 minutes: 48.85.
        let gps = c
            .ifd_of_kind(exif_core::tiff::IfdKind::Gps)
            .expect("a GPS IFD");
        let lat = c
            .urationals(gps.entry(2).expect("latitude"))
            .expect("rationals");
        let v: Vec<f64> = lat
            .iter()
            .map(|r| f64::from(r.num) / f64::from(r.den))
            .collect();
        assert!(
            (v[0] - 48.0).abs() < 1e-9 && (v[1] + v[2] / 60.0 - 51.0).abs() < 1e-9,
            "{v:?}"
        );
        assert!(m.exif().is_some());
        let xmp: Vec<&HeicRegion<'_>> = m.regions().iter().collect();
        let [HeicRegion::Xmp {
            data,
            encoding,
            joined,
            ..
        }] = xmp[..]
        else {
            panic!("exactly one XMP region and no ICC: {:?}", m.regions())
        };
        assert!(data.windows(6).any(|w| w == b"Tester"), "creator");
        assert!(encoding.is_none() && !joined && inside(d, data));
    }
    assert!(scratch.is_empty());
}

#[test]
fn bare_sips_file_reads_nothing() {
    let d = heic_shapes::SIPS_BARE;
    let mut scratch = Vec::new();
    let m = read_with(d, &mut scratch).expect("reads");
    assert!(m.exif_blocks().is_empty() && m.regions().is_empty());
    assert!(m.is_clean() && m.exif().is_none());
    let m = read(d).expect("reads");
    assert!(m.exif_blocks().is_empty() && m.regions().is_empty() && m.is_clean());
}

// ── AC3: every row of the measured table ──────────────────────────────────

#[test]
fn exif_payload_rows_p1_to_p13() {
    run_group(
        'P',
        &[
            "P1", "P2", "P3", "P4", "P5", "P6", "P7", "P8", "P9", "P10", "P11", "P12", "P13",
        ],
    );
}

#[test]
fn item_selection_rows_s1_to_s11() {
    run_group(
        'S',
        &[
            "S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8", "S9", "S10", "S11",
        ],
    );
}

#[test]
fn location_and_join_rows_l1_to_l14() {
    run_group(
        'L',
        &[
            "L1", "L2", "L3", "L4", "L5", "L6", "L7", "L8", "L9", "L10", "L11", "L12", "L13", "L14",
        ],
    );
}

#[test]
fn xmp_rows_x1_to_x8() {
    run_group('X', &["X1", "X2", "X3", "X4", "X5", "X6", "X7", "X8"]);
}

#[test]
fn icc_rows_c1_to_c6() {
    run_group('C', &["C1", "C2", "C3", "C4", "C5", "C6"]);
}

/// The cases DEC-026 is silent on (the build's "decided where the DEC is
/// silent" list), each measured with ExifTool where it can be.
#[test]
fn silent_rows_z1_to_z11() {
    run_group(
        'Z',
        &[
            "Z1", "Z2", "Z3", "Z4", "Z5", "Z6", "Z7", "Z8", "Z9", "Z10", "Z11", "Z12",
        ],
    );
}

/// The shapes the SPEC-061 verify found the build reading less on (PL-1 to
/// PL-3), settled by the fix round: V1 and V2 (XMP in an `infe` of version 0
/// or 1), V3 to V5 (the Exif block cap counts parsed blocks), V6 and V7 (the
/// join budget: Exif is joined first, and what it refuses is flagged), and
/// V8 (round 2: the issue cap hides the flag, so `unread_items()` carries it).
#[test]
fn verify_rows_v1_to_v8() {
    run_group('V', &["V1", "V2", "V3", "V4", "V5", "V6", "V7", "V8"]);
}

/// SPEC-064: the `iloc` base and index sizes ExifTool reads at any size (the
/// ids are the measured table's I1 to L1 behind an `F`: the plain `X1` and `L1`
/// belong to the XMP and location groups).
#[test]
fn iloc_size_rows_fi1_to_fl1() {
    run_group(
        'F',
        &[
            "FI1", "FI2", "FI3", "FI4", "FI5", "FI6", "FB1", "FB2", "FB3", "FB4", "FB5", "FB6",
            "FB7", "FB8", "FX1", "FO1", "FO2", "FL1",
        ],
    );
}

/// PL-1: an `infe` of version 0 or 1 is XMP when its content type is exactly
/// `application/rdf+xml`, never Exif, and not XMP with another type.
#[test]
fn infe_versions_0_and_1_are_xmp_by_content_type() {
    for name in ["v1-infe-v1-xmp", "v1-infe-v0-xmp", "v1-infe-v1-xmp-split"] {
        let row = row_of_name(name);
        let mut scratch = Vec::new();
        let m = read_with(row.bytes(), &mut scratch).expect("reads");
        assert_eq!(m.regions().len(), 1, "{name}: one XMP region");
        assert!(m.exif_blocks().is_empty(), "{name}: never Exif");
    }
    for name in ["v2-infe-v1-application-xml", "v2-infe-v0-named-exif"] {
        let row = row_of_name(name);
        let m = read(row.bytes()).expect("reads");
        assert!(
            m.regions().is_empty() && m.exif_blocks().is_empty(),
            "{name}"
        );
        assert!(m.heic_issues().is_empty(), "{name}: {:?}", m.heic_issues());
    }
}

fn row_of_name(name: &str) -> Row {
    rows()
        .into_iter()
        .find(|r| r.name == name)
        .unwrap_or_else(|| panic!("no row {name}"))
}

#[test]
fn the_table_has_every_shape_named_once() {
    let rows = rows();
    let mut names: Vec<&str> = rows.iter().map(|r| r.name).collect();
    let n = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), n, "a fixture name is repeated");
    // 94 shapes of the measured table's 13 + 11 + 14 + 8 + 6 rows, 16 more
    // for the cases DEC-026 is silent on (Z1 to Z12), 13 for the shapes the
    // verify added (V1 to V8), 21 for the iloc field sizes (SPEC-064: FI1 to
    // FL1, FI2 being six), and the two real files.
    assert_eq!(rows.iter().filter(|r| !r.real).count(), 94 + 16 + 13 + 23);
    assert_eq!(rows.iter().filter(|r| r.real).count(), 2);
}

// ── the two entry points, split items ─────────────────────────────────────

#[test]
fn read_refuses_split_items_read_with_joins_them() {
    for (name, id, want) in [
        ("l9-gap", 2u32, std_item()),
        ("l9-reverse", 2, std_item()),
        ("l10", 3, xmp("Tester")),
    ] {
        let row = rows().into_iter().find(|r| r.name == name).expect("row");
        let data = row.bytes();
        // `read`: reported, not read.
        let m = read(data).expect("reads");
        assert!(
            m.exif_blocks().is_empty() && m.regions().is_empty(),
            "{name}"
        );
        assert!(
            m.heic_issues().iter().any(|i| matches!(
                i.error(),
                Error::FragmentedItem { item_id, pieces: 2 } if *item_id == id
            )),
            "{name}: {:?}",
            m.heic_issues()
        );
        // `read_with`: joined into the buffer, which holds the joined bytes.
        let mut scratch = vec![9, 9, 9];
        {
            let m = read_with(data, &mut scratch).expect("reads");
            let joined = m.exif_blocks().iter().filter(|b| b.joined()).count()
                + m.regions()
                    .iter()
                    .filter(|r| matches!(r, HeicRegion::Xmp { joined: true, .. }))
                    .count();
            assert_eq!(joined, 1, "{name}");
            assert!(m.heic_issues().iter().all(|i| !matches!(
                i.error(),
                Error::FragmentedItem { .. } | Error::ItemTooLarge { .. }
            )));
        }
        assert_eq!(
            scratch, want,
            "{name}: the buffer holds exactly the joined bytes"
        );
    }
}

// ── AC6: borrowing ────────────────────────────────────────────────────────

#[test]
fn blocks_and_regions_borrow_the_input_or_scratch() {
    let mut all: Vec<(String, Vec<u8>)> = rows()
        .into_iter()
        .map(|r| (r.name.to_string(), r.built.bytes))
        .collect();
    all.push(("budget-edge".into(), budget_edge().bytes));
    all.push(("two-split".into(), two_split_over(true).bytes));
    for (name, d) in &all {
        let mut scratch = Vec::new();
        // (address, length, must be in the input) of every slice handed out.
        let mut seen: Vec<(usize, usize, bool)> = Vec::new();
        {
            let m = read_with(d, &mut scratch).expect("reads");
            for b in m.exif_blocks() {
                seen.push((b.tiff().as_ptr() as usize, b.tiff().len(), !b.joined()));
                assert_eq!(b.joined(), b.tiff_at().is_none(), "{name}");
            }
            for r in m.regions() {
                match *r {
                    HeicRegion::Xmp {
                        data,
                        encoding,
                        joined,
                        ..
                    } => {
                        seen.push((data.as_ptr() as usize, data.len(), !joined));
                        if let Some(e) = encoding {
                            seen.push((e.as_ptr() as usize, e.len(), true));
                        }
                    }
                    HeicRegion::Icc { data, .. } => {
                        seen.push((data.as_ptr() as usize, data.len(), true));
                    }
                    _ => panic!("a region kind the table does not have"),
                }
            }
        }
        let (in_lo, in_hi) = (d.as_ptr() as usize, d.as_ptr() as usize + d.len());
        let (sc_lo, sc_hi) = (
            scratch.as_ptr() as usize,
            scratch.as_ptr() as usize + scratch.len(),
        );
        for (at, len, in_input) in seen {
            let in_in = at >= in_lo && at + len <= in_hi;
            let in_sc = at >= sc_lo && at + len <= sc_hi;
            if in_input {
                assert!(in_in, "{name}: a slice outside the input");
            } else {
                assert!(in_sc, "{name}: a joined slice outside the buffer");
            }
        }
    }
}

#[test]
fn scratch_stays_empty_without_split_items() {
    for row in rows() {
        let mut scratch = vec![1, 2, 3, 4];
        let _ = read_with(row.bytes(), &mut scratch).expect("reads");
        // The buffer holds what was joined: a split item that was refused
        // (`ItemTooLarge`) joins nothing.
        let joined = row.exp.blocks.iter().any(|b| b.joined)
            || row
                .exp
                .regions
                .iter()
                .any(|r| matches!(r, Rg::Xmp { joined: true, .. }));
        assert_eq!(scratch.is_empty(), !joined, "{}", row.name);
    }
}

// ── AC7: the join budget ──────────────────────────────────────────────────

#[test]
fn join_budget_at_the_edge() {
    // A split item whose join is exactly the input's length is read.
    let b = budget_edge();
    let n = b.bytes.len();
    let mut scratch = Vec::new();
    {
        let m = read_with(&b.bytes, &mut scratch).expect("reads");
        assert!(!m
            .heic_issues()
            .iter()
            .any(|i| matches!(i.error(), Error::ItemTooLarge { .. })));
        // The joined bytes were read as an Exif item (the offset is junk).
        assert!(m
            .heic_issues()
            .iter()
            .any(|i| matches!(i.error(), Error::ExifOffsetOutOfRange { item_id: 2, .. })));
    }
    assert_eq!(scratch.len(), n, "the buffer holds exactly the budget");
    // One byte more is refused, and nothing is joined.
    let b = budget_over();
    let n = b.bytes.len() as u64;
    let mut scratch = Vec::new();
    {
        let m = read_with(&b.bytes, &mut scratch).expect("reads");
        let want = Error::ItemTooLarge {
            item_id: 2,
            needed: n + 1,
            budget: n,
        };
        assert_eq!(
            m.heic_issues()
                .iter()
                .map(|i| i.error().clone())
                .collect::<Vec<_>>(),
            vec![want],
            "an over-budget join is refused, with the amount"
        );
        assert!(m.exif_blocks().is_empty());
    }
    assert!(scratch.is_empty());
    // One extent listed many times: ten whole-payload extents of a 500-byte
    // payload join to 5,000 bytes, over the input's length.
    let b = split_item(500, &[(0, 500); 10]);
    let mut scratch = Vec::new();
    {
        let m = read_with(&b.bytes, &mut scratch).expect("reads");
        assert!(
            m.heic_issues().iter().any(|i| matches!(
                i.error(),
                Error::ItemTooLarge {
                    item_id: 2,
                    needed: 5_000,
                    ..
                }
            )),
            "{:?}",
            m.heic_issues()
        );
    }
    assert!(scratch.is_empty());
    // Two split items that together pass the budget: the first is read, the
    // second refused with what was left.
    let b = two_split_over(false);
    let len = b.bytes.len() as u64;
    let mut scratch = Vec::new();
    {
        let m = read_with(&b.bytes, &mut scratch).expect("reads");
        let errs: Vec<Error> = m.heic_issues().iter().map(|i| i.error().clone()).collect();
        assert!(
            errs.contains(&Error::ItemTooLarge {
                item_id: 3,
                needed: 101,
                budget: 100
            }),
            "{errs:?}"
        );
        assert!(
            !errs
                .iter()
                .any(|e| matches!(e, Error::ItemTooLarge { item_id: 2, .. })),
            "the first is read: {errs:?}"
        );
    }
    assert_eq!(scratch.len() as u64, len - 100, "only the first was joined");
    // The same with exactly what is left: both are read.
    let b = two_split_over(true);
    let len = b.bytes.len();
    let mut scratch = Vec::new();
    {
        let m = read_with(&b.bytes, &mut scratch).expect("reads");
        assert!(!m
            .heic_issues()
            .iter()
            .any(|i| matches!(i.error(), Error::ItemTooLarge { .. })));
    }
    assert_eq!(scratch.len(), len, "the budget is spent to the byte");
    // Under `read` the same files report FragmentedItem and read nothing.
    let m = read(&b.bytes).expect("reads");
    // Item 3 is a second `Exif` item, so it also costs ExtraExif.
    assert_eq!(
        m.heic_issues()
            .iter()
            .filter(|i| matches!(i.error(), Error::FragmentedItem { .. }))
            .count(),
        2
    );
    assert!(m.exif_blocks().is_empty());
}

// ── AC8: caps and halts ───────────────────────────────────────────────────

#[test]
fn exif_block_cap_at_the_edge() {
    assert_eq!(MAX_HEIC_EXIF_BLOCKS, 16);
    let count = |m: &HeicMetadata<'_>, f: fn(&Error) -> bool| {
        m.heic_issues().iter().filter(|i| f(i.error())).count()
    };
    let extras = |m: &HeicMetadata<'_>| count(m, |e| matches!(e, Error::ExtraExif { .. }));
    let too_many =
        |m: &HeicMetadata<'_>| count(m, |e| matches!(e, Error::TooManyExifBlocks { .. }));
    // Item 1 is the hvc1, so `many_exif(16)` has 16 Exif items (IDs 2 to 17).
    let b = many_exif(16);
    let m = read(&b.bytes).expect("reads");
    assert_eq!(m.exif_blocks().len(), 16);
    assert_eq!(extras(&m), 15, "each item after the first");
    assert_eq!(too_many(&m), 0, "16 parsed blocks are the cap, not over it");
    assert_eq!(m.unread_items(), 0);
    // 16 parsed blocks plus one more: the 17th is flagged, with no
    // ExtraExif, and has no block.
    let b = many_exif(17);
    let m = read(&b.bytes).expect("reads");
    assert_eq!(m.exif_blocks().len(), 16);
    assert_eq!(extras(&m), 15, "the 17th has no ExtraExif");
    assert_eq!(m.unread_items(), 1, "the 17th is refused");
    let ids: Vec<u32> = m.exif_blocks().iter().map(|b| b.item_id()).collect();
    assert_eq!(
        ids,
        (2..=17).collect::<Vec<u32>>(),
        "the 17th Exif item has no block"
    );
    let last = m.heic_issues().last().expect("an issue");
    assert_eq!(
        last.error(),
        &Error::TooManyExifBlocks {
            item_id: 18,
            cap: 16
        }
    );
    assert_eq!(last.offset(), b.layout.issue_at(0, 18));
    // The primary is the first block whose TIFF parsed.
    assert!(m.exif().is_some());
    // 16 junk blocks (a fatal TIFF error each) plus one valid item: the junk
    // blocks are reported but do not count, so the valid one is read.
    let mut kinds = vec![Eb::Junk; 16];
    kinds.push(Eb::Valid);
    let b = exif_run(&kinds);
    let m = read(&b.bytes).expect("reads");
    assert_eq!(
        m.exif_blocks().len(),
        17,
        "16 junk blocks and the valid one"
    );
    assert!(m.exif_blocks()[..16].iter().all(|b| b.container().is_err()));
    assert!(m.exif_blocks()[16].container().is_ok());
    assert_eq!(too_many(&m), 0);
    assert_eq!(extras(&m), 16, "every item after the first");
    // 16 parsed blocks, then a junk item: over the cap it is not resolved,
    // so it is flagged and has no (error) block either.
    let mut kinds = vec![Eb::Valid; 16];
    kinds.push(Eb::Junk);
    let m_bytes = exif_run(&kinds);
    let m = read(&m_bytes.bytes).expect("reads");
    assert_eq!(m.exif_blocks().len(), 16);
    assert_eq!(too_many(&m), 1);
    // 15 parsed, a junk, then 2 valid: the junk is the 16th item but not the
    // 16th parsed block, so the first valid after it is the 16th parsed, and
    // the next is flagged.
    let mut kinds = vec![Eb::Valid; 15];
    kinds.extend([Eb::Junk, Eb::Valid, Eb::Valid]);
    let b = exif_run(&kinds);
    let m = read(&b.bytes).expect("reads");
    assert_eq!(m.exif_blocks().len(), 17, "16 parsed and one junk");
    assert_eq!(too_many(&m), 1);
    assert_eq!(
        m.heic_issues().last().map(|i| i.error()),
        Some(&Error::TooManyExifBlocks {
            item_id: 19,
            cap: 16
        })
    );
    // Items that are not read do not count either (V3).
    for first in [Eb::Unlocated, Eb::Protected] {
        let mut kinds = vec![first; 16];
        kinds.push(Eb::Gps);
        let b = exif_run(&kinds);
        let m = read(&b.bytes).expect("reads");
        assert_eq!(m.exif_blocks().len(), 1, "{first:?}: the 17th is read");
        assert_eq!(m.exif_blocks()[0].item_id(), 18);
        assert_eq!(too_many(&m), 0, "{first:?}");
    }
}

#[test]
fn halted_walk_extracts_without_issues() {
    // A walk halted by `TooManyIssues`: item 1's entry has 1,100 extents past
    // the end. Three Exif items would give two `ExtraExif` issues.
    let b = issue_flood(1_100, 3);
    let walk = Heic::parse(&b.bytes).expect("walks");
    assert_eq!(walk.issues().len(), MAX_HEIC_ISSUES + 1);
    for read_it in [0, 1] {
        let mut scratch = Vec::new();
        let m = if read_it == 0 {
            read(&b.bytes).expect("reads")
        } else {
            read_with(&b.bytes, &mut scratch).expect("reads")
        };
        assert_eq!(m.exif_blocks().len(), 3, "blocks are still extracted");
        assert_eq!(
            m.heic_issues(),
            walk.issues(),
            "no extraction issue is recorded after the halt"
        );
        assert!(matches!(
            m.heic_issues().last().map(HeicIssue::error),
            Some(Error::TooManyIssues { .. })
        ));
    }
    // A walk halted by `TooManyItems` (the extent cap): two Exif items are
    // located before a filler entry of 65,535 extents runs the walk into it.
    let mut s = Spec::new();
    s.item(Info::exif(2), exif_for("Tester"));
    s.item(Info::exif(4), exif_for("Tester"));
    s.metas[0].locs.push(Loc {
        id: 9,
        method: 0,
        dref: 0,
        exts: (0..65_535).map(|_| ex(At::Raw(0), 0)).collect(),
    });
    let b = s.build();
    let walk = Heic::parse(&b.bytes).expect("walks");
    assert!(matches!(
        walk.issues().last().map(HeicIssue::error),
        Some(Error::TooManyItems { .. })
    ));
    let m = read(&b.bytes).expect("reads");
    assert_eq!(
        m.exif_blocks().len(),
        2,
        "both items located before the halt"
    );
    assert_eq!(
        m.heic_issues(),
        walk.issues(),
        "and no ExtraExif for item 4"
    );
}

#[test]
fn combined_issue_cap() {
    let kinds = |m: &HeicMetadata<'_>, f: fn(&Error) -> bool| {
        m.heic_issues().iter().filter(|i| f(i.error())).count()
    };
    // Exactly 1,024 walker issues, not halted: the first extraction issue is
    // the 1,025th and becomes the terminal `TooManyIssues`.
    let b = issue_flood(1_024, 3);
    let walk = Heic::parse(&b.bytes).expect("walks");
    assert_eq!(
        walk.issues().len(),
        MAX_HEIC_ISSUES,
        "the walk is not halted"
    );
    let m = read(&b.bytes).expect("reads");
    assert_eq!(m.heic_issues().len(), MAX_HEIC_ISSUES + 1);
    assert!(matches!(
        m.heic_issues().last().map(HeicIssue::error),
        Some(Error::TooManyIssues { limit }) if *limit == MAX_HEIC_ISSUES
    ));
    assert_eq!(kinds(&m, |e| matches!(e, Error::ExtraExif { .. })), 0);
    assert_eq!(m.exif_blocks().len(), 3, "blocks are still extracted");
    // 1,000 walker issues and 39 Exif items after the first: 15 are extras
    // (ExtraExif), then 9 more fit (TooManyExifBlocks: the items after the
    // 16th parsed block), the next is the `TooManyIssues`, and recording stops.
    let b = issue_flood(1_000, 40);
    let m = read(&b.bytes).expect("reads");
    assert_eq!(m.heic_issues().len(), MAX_HEIC_ISSUES + 1);
    assert_eq!(kinds(&m, |e| matches!(e, Error::ExtraExif { .. })), 15);
    assert_eq!(
        kinds(&m, |e| matches!(e, Error::TooManyExifBlocks { .. })),
        9
    );
    assert_eq!(kinds(&m, |e| matches!(e, Error::TooManyIssues { .. })), 1);
    assert_eq!(m.exif_blocks().len(), MAX_HEIC_EXIF_BLOCKS);
    // Under the cap nothing changes: 1,000 + 15 extras.
    let b = issue_flood(1_000, 16);
    let m = read(&b.bytes).expect("reads");
    assert_eq!(m.heic_issues().len(), 1_015);
}

#[test]
fn unread_items_count_outside_the_issue_list() {
    // The count is the items refused by the block cap, the join budget, or
    // (under `read`) as split (DEC-026), whether or not their issue was
    // recorded.
    let unread = |bytes: &[u8]| {
        let mut scratch = Vec::new();
        let with = read_with(bytes, &mut scratch)
            .expect("reads")
            .unread_items();
        (with, read(bytes).expect("reads").unread_items())
    };
    // Nothing refused: 0, and for 16 parsed blocks, the cap itself.
    assert_eq!(unread(&many_exif(1).bytes), (0, 0));
    assert_eq!(unread(&many_exif(16).bytes), (0, 0));
    // Each item over the cap counts once.
    assert_eq!(unread(&many_exif(17).bytes), (1, 1));
    assert_eq!(unread(&many_exif(20).bytes), (4, 4));
    // Under the issue cap: 40 Exif items after 1,000 walker issues record
    // only 9 `TooManyExifBlocks` and a `TooManyIssues`, but 24 items were
    // refused (items 17 to 40 of the 40).
    let b = issue_flood(1_000, 40);
    let m = read(&b.bytes).expect("reads");
    let recorded = m
        .heic_issues()
        .iter()
        .filter(|i| matches!(i.error(), Error::TooManyExifBlocks { .. }))
        .count();
    assert_eq!(recorded, 9);
    assert_eq!(m.unread_items(), 24, "the count ignores the issue cap");
    // After a halted walk nothing is recorded, and the count is still kept.
    let b = issue_flood(1_100, 20);
    let m = read(&b.bytes).expect("reads");
    assert!(m
        .heic_issues()
        .iter()
        .all(|i| !matches!(i.error(), Error::TooManyExifBlocks { .. })));
    assert_eq!(m.unread_items(), 4, "a halted walk still counts");
    // The join budget: the second split item is one byte over (refused,
    // counted); at the edge it is read. Under `read` nothing is joined, so
    // every split item is refused as split (`FragmentedItem`) and counted:
    // the budget refuses none, the split rule refuses all.
    assert_eq!(unread(&two_split_over(false).bytes), (1, 2));
    assert_eq!(unread(&two_split_over(true).bytes), (0, 2));
    assert_eq!(unread(&budget_over().bytes), (1, 1));
    assert_eq!(unread(&budget_edge().bytes), (0, 1));
    // PV3-1: a split item refused under `read` counts when the issue list is
    // full and `FragmentedItem` is never recorded. 1,100 unlocated Exif items
    // fill the list; then a split GPS item. `read_with` joins it and reads
    // the GPS; `read` refuses it.
    let b = issue_cap_split();
    let mut scratch = Vec::new();
    let with = read_with(&b.bytes, &mut scratch).expect("reads");
    assert_eq!(
        with.exif_blocks().len(),
        1,
        "read_with reads the split item"
    );
    assert_eq!(with.unread_items(), 0);
    let plain = read(&b.bytes).expect("reads");
    assert!(plain.exif_blocks().is_empty(), "read refuses it");
    assert!(plain
        .heic_issues()
        .iter()
        .any(|i| matches!(i.error(), Error::TooManyIssues { .. })));
    assert!(plain
        .heic_issues()
        .iter()
        .all(|i| !matches!(i.error(), Error::FragmentedItem { .. })));
    assert_eq!(plain.unread_items(), 1, "refused, though never recorded");
    // An item refused for both kinds counts once: item 18 is Exif (over the
    // cap) and XMP (its one extent listed twice, over the budget).
    let x = xmp(&"H".repeat(3_000));
    let mut s = Spec::new();
    for id in 2..=17u32 {
        s.item(Info::exif(id), exif_for(&format!("Art{id:02}")));
    }
    let ix = s.put(x.clone());
    let l = x.len() as u64;
    s.located(
        Info::exif(18),
        0,
        0,
        vec![ex(At::Payload(ix, 0), l), ex(At::Payload(ix, 0), l)],
    );
    s.info_only(Info::xmp(18));
    let b = s.build();
    assert!(
        2 * l > b.bytes.len() as u64,
        "the join must pass the budget"
    );
    let mut scratch = Vec::new();
    let m = read_with(&b.bytes, &mut scratch).expect("reads");
    assert!(m
        .heic_issues()
        .iter()
        .any(|i| matches!(i.error(), Error::TooManyExifBlocks { item_id: 18, .. })));
    assert!(m
        .heic_issues()
        .iter()
        .any(|i| matches!(i.error(), Error::ItemTooLarge { item_id: 18, .. })));
    assert_eq!(m.unread_items(), 1, "one item, refused twice, counts once");
    // Under `read` the same item is refused over the cap and as split, and
    // still counts once.
    let m = read(&b.bytes).expect("reads");
    assert!(m
        .heic_issues()
        .iter()
        .any(|i| matches!(i.error(), Error::FragmentedItem { item_id: 18, .. })));
    assert_eq!(m.unread_items(), 1, "refused as split and over the cap");
    // An item over the cap whose XMP is still read counts once (Z12).
    let z12 = row_of_name("z12-both-kinds-over-cap");
    assert_eq!(unread(z12.bytes()), (1, 1));
}

#[test]
fn a_split_item_under_read_counts_as_unread() {
    // PV3-1, the plain case (the issue list is not full): `read` records
    // `FragmentedItem` and counts the item; `read_with` joins and reads it.
    let b = split_items(1_200, &[400]);
    let m = read(&b.bytes).expect("reads");
    assert!(m
        .heic_issues()
        .iter()
        .any(|i| matches!(i.error(), Error::FragmentedItem { item_id: 2, .. })));
    assert_eq!(m.unread_items(), 1);
    // Two split items count twice, each once.
    let b = split_items(1_200, &[400, 400]);
    assert_eq!(read(&b.bytes).expect("reads").unread_items(), 2);
    let mut scratch = Vec::new();
    let m = read_with(&b.bytes, &mut scratch).expect("reads");
    assert_eq!(m.unread_items(), 0);
}

// ── AC9: panic-free and linear ────────────────────────────────────────────

#[test]
fn every_prefix_and_every_byte_flip_is_panic_free() {
    let mut files: Vec<(String, Vec<u8>)> = rows()
        .into_iter()
        .map(|r| (r.name.to_string(), r.built.bytes))
        .collect();
    files.push(("two-split".into(), two_split_over(false).bytes));
    for (name, d) in &files {
        let mut scratch = Vec::new();
        for i in 0..=d.len() {
            let _ = read(&d[..i]);
            let _ = read_with(&d[..i], &mut scratch);
        }
        let mut m = d.clone();
        for i in 0..d.len() {
            for v in [d[i] ^ 0xFF, 0x00, 0xFF] {
                m[i] = v;
                let _ = read(&m);
                let _ = read_with(&m, &mut scratch);
            }
            m[i] = d[i];
        }
        assert_eq!(&m, d, "{name}");
    }
}

/// Run `f` and require it under one second (ten in a debug build).
fn timed(what: &str, f: impl FnOnce()) {
    timed_within(what, Duration::from_secs(1), f);
}

/// Run `f` and require it under `release_limit` (ten seconds in a debug
/// build, which is far slower).
fn timed_within(what: &str, release_limit: Duration, f: impl FnOnce()) {
    let started = Instant::now();
    f();
    let took = started.elapsed();
    let limit = if cfg!(debug_assertions) {
        Duration::from_secs(10)
    } else {
        release_limit
    };
    assert!(took < limit, "{what} took {took:?}");
}

#[test]
fn linear_time_guard() {
    // One split item of 65,535 one-byte extents (the most one `iloc` entry
    // can list: its extent count is 16 bits), read in reverse.
    let b = one_byte_extents(65_535);
    timed("65,535 one-byte extents", || {
        let mut scratch = Vec::new();
        {
            let m = read_with(&b.bytes, &mut scratch).expect("reads");
            assert!(
                !m.heic_issues()
                    .iter()
                    .any(|i| matches!(i.error(), Error::ItemTooLarge { .. })),
                "the join fits the budget"
            );
        }
        assert_eq!(scratch.len(), 65_535, "the item was joined");
        let _ = read(&b.bytes).expect("reads");
    });
    // 16 Exif items, each split in 4,096 pieces: 65,536 extents in all, the
    // walker's cap exactly.
    let b = split_exif_items(16, 4_096);
    timed("16 items x 4,096 pieces", || {
        let mut scratch = Vec::new();
        let m = read_with(&b.bytes, &mut scratch).expect("reads");
        assert!(m
            .heic_issues()
            .iter()
            .all(|i| !matches!(i.error(), Error::TooManyItems { .. })));
        assert_eq!(scratch.len(), 16 * 4_096, "every item was joined");
    });
}

#[test]
fn failed_tiff_parses_cost_o1() {
    // PV2-1: 21,800 Exif items (about the most the walker's item records
    // allow) over one 786 KB TIFF whose IFD0 table ends exactly at the end
    // of the data. Every parse fails, and a parse that
    // reads the 65,535 entries before the missing next-IFD pointer costs
    // seconds (3 to 5 s measured); a failed parse is O(1).
    let b = late_failing_tiff_items(21_800);
    timed("21,800 Exif items over a late-failing TIFF", || {
        let mut scratch = Vec::new();
        let m = read_with(&b.bytes, &mut scratch).expect("reads");
        assert_eq!(m.exif_blocks().len(), 21_800, "failed parses do not count");
        assert!(m.exif_blocks().iter().all(|b| b.container().is_err()));
        assert_eq!(m.unread_items(), 0);
    });
}

#[test]
fn item_resolution_is_linear() {
    // PV2-3: 65,520 items (the most a walk keeps) are indexed
    // by ID once per `meta`, not searched once per ID (0.8 to 2.3 s measured).
    let b = unlocated_exif_items(65_520);
    timed_within(
        "65,520 Exif items resolved",
        Duration::from_millis(500),
        || {
            let m = read(&b.bytes).expect("reads");
            assert_eq!(m.heic().metas()[0].items().len(), 65_521, "every item kept");
            assert!(m.exif_blocks().is_empty(), "no item has an extent");
            assert_eq!(m.heic_issues().len(), 1, "one halt: {:?}", m.heic_issues());
        },
    );
}
