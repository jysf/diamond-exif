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
            (Some(e.meta), Some(e.id), e.joined),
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
    let ids: Vec<u32> = m.exif_blocks().iter().filter_map(|b| b.item_id()).collect();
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
        assert_eq!(m.exif_blocks()[0].item_id(), Some(18));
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
    // allow) over one 786 KB TIFF whose IFD0 table is followed by 3 bytes of
    // the next-IFD pointer (SPEC-066: 0 or 2 bytes are now read, 1 or 3 still
    // fail). Every parse fails, and a parse that reads the 65,535 entries
    // before the cut pointer costs seconds (3 to 5 s measured); a failed
    // parse is O(1).
    let b = pointer_cut_tiff_items(21_800, 3);
    timed("21,800 Exif items over a late-failing TIFF", || {
        let mut scratch = Vec::new();
        let m = read_with(&b.bytes, &mut scratch).expect("reads");
        assert_eq!(m.exif_blocks().len(), 21_800, "failed parses do not count");
        assert!(m.exif_blocks().iter().all(|b| b.container().is_err()));
        assert_eq!(m.unread_items(), 0);
    });
}

#[test]
fn pointerless_tiff_items_are_capped() {
    // SPEC-066: the same 21,800 items over a TIFF whose IFD0 table ends at
    // the end of the data (0 bytes of the pointer) now parse, so the cost
    // bound is the block cap: 16 parsed blocks, the rest refused unread.
    let b = pointer_cut_tiff_items(21_800, 0);
    timed("21,800 Exif items over a pointerless TIFF", || {
        let mut scratch = Vec::new();
        let m = read_with(&b.bytes, &mut scratch).expect("reads");
        let parsed = m
            .exif_blocks()
            .iter()
            .filter(|b| b.container().is_ok())
            .count();
        assert_eq!(parsed, MAX_HEIC_EXIF_BLOCKS);
        assert_eq!(m.exif_blocks().len(), MAX_HEIC_EXIF_BLOCKS);
        assert_eq!(m.unread_items(), 21_800 - MAX_HEIC_EXIF_BLOCKS);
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

// ── SPEC-067: metadata outside the items (DEC-026 amendment of 2026-12-17) ──

use exif_core::heic::metadata::HeicSource;
use heic_shapes as h;

/// Input offset of the `nth` box whose type is `ty` (the size field is 4 bytes
/// before the type). The builders put each type where it is expected, except
/// that the `hvc1` stand-in data holds an `xmpmeta` element: that one is skipped.
fn offset_of(bytes: &[u8], ty: &[u8; 4], nth: usize) -> usize {
    bytes
        .windows(4)
        .enumerate()
        .filter(|(i, w)| *w == ty && !bytes[..*i].ends_with(b"xmp"))
        .nth(nth)
        .map(|(i, _)| i - 4)
        // lossy-ok: not ExifTool output (a box type in a panic message)
        .unwrap_or_else(|| panic!("no box {nth} of type {}", String::from_utf8_lossy(ty)))
}

/// IFD0 `Artist` of each block, `None` where the TIFF did not parse.
fn artists(m: &HeicMetadata<'_>) -> Vec<Option<String>> {
    m.exif_blocks()
        .iter()
        .map(|b| {
            let c = b.container().ok()?;
            let e = c.ifd0()?.entry(exif_core::tiff::tags::ARTIST)?;
            let a = c.ascii(e).ok()?;
            std::str::from_utf8(a.as_bytes()).ok().map(str::to_string)
        })
        .collect()
}

fn names(v: &[&str]) -> Vec<Option<String>> {
    v.iter().map(|s| Some((*s).to_string())).collect()
}

/// `(type, offset)` of every `UnreadMetadataBox` issue, in order.
fn unread_issues(m: &HeicMetadata<'_>) -> Vec<([u8; 4], usize)> {
    m.heic_issues()
        .iter()
        .filter_map(|i| match i.error() {
            Error::UnreadMetadataBox { box_type, offset } => {
                assert_eq!(i.offset(), *offset, "the issue is at the box");
                Some((*box_type, *offset))
            }
            _ => None,
        })
        .collect()
}

/// A file with an `Exif` item (Artist `Item`) and `head` before its `meta` and
/// `tail` after its `mdat`.
fn item_file(head: Vec<Vec<u8>>, tail: Vec<Vec<u8>>) -> Vec<u8> {
    let mut s = Spec::new();
    s.head = head.concat();
    s.tail = tail.concat();
    s.item(Info::exif(2), exif_for("Item"));
    s.build().bytes
}

#[test]
fn xmp_outside_items_is_located_as_an_xmp_box_region() {
    let pkt = h::xmp_packet("OutsideTool");
    let xmp_uuid = h::uuid(&h::XMP_UUID, &pkt);
    let udta_xmp = |kids: Vec<Vec<u8>>| h::container(b"udta", &kids);
    let moov = |kids: Vec<Vec<u8>>| h::container(b"moov", &kids);
    let hdr = h::heic_ftyp();
    // (name, file, type of the located box, which box of that type)
    let cases: Vec<(&str, Vec<u8>, &[u8; 4], usize)> = vec![
        // X1: a top-level `uuid`, after the `meta`, before it, and with none.
        (
            "uuid after meta",
            h::bare(&[], std::slice::from_ref(&xmp_uuid)),
            b"uuid",
            0,
        ),
        (
            "uuid before meta",
            h::bare(std::slice::from_ref(&xmp_uuid), &[]),
            b"uuid",
            0,
        ),
        (
            "uuid and no meta",
            h::file(&[hdr.clone(), xmp_uuid.clone()]),
            b"uuid",
            0,
        ),
        // X2: `XMP_` in a `udta` of the `moov` and of a `trak`.
        (
            "moov/udta/XMP_",
            h::bare(&[], &[moov(vec![udta_xmp(vec![h::bx(b"XMP_", &pkt)])])]),
            b"XMP_",
            0,
        ),
        (
            "moov/trak/udta/XMP_",
            h::bare(
                &[],
                &[moov(vec![h::container(
                    b"trak",
                    &[udta_xmp(vec![h::bx(b"XMP_", &pkt)])],
                )])],
            ),
            b"XMP_",
            0,
        ),
        // X3: the SphericalVideoXML UUID in a `uuid` of a `trak`.
        (
            "moov/trak/uuid spherical",
            h::bare(
                &[],
                &[moov(vec![h::container(
                    b"trak",
                    &[h::uuid(&h::SPHERICAL_UUID, &pkt)],
                )])],
            ),
            b"uuid",
            0,
        ),
    ];
    for (name, bytes, ty, nth) in &cases {
        for with_buffer in [false, true] {
            let mut scratch = Vec::new();
            let m = if with_buffer {
                read_with(bytes, &mut scratch).expect("reads")
            } else {
                read(bytes).expect("reads")
            };
            let [r] = m.regions() else {
                panic!("{name}: one region, got {}", m.regions().len())
            };
            let HeicRegion::XmpBox {
                offset,
                box_type,
                data,
            } = r
            else {
                panic!("{name}: an XmpBox, got {r:?}")
            };
            assert_eq!(*offset, offset_of(bytes, ty, *nth), "{name}: offset");
            assert_eq!(box_type, *ty, "{name}: box type");
            assert_eq!(*data, &pkt[..], "{name}: the packet as stored");
            assert!(inside(bytes, data), "{name}: borrowed from the input");
            assert_eq!((r.meta(), r.data()), (None, &pkt[..]), "{name}");
            assert_eq!(m.unread_boxes(), 0, "{name}");
            assert_eq!(m.unread_items(), 0, "{name}");
            // A file with no `meta` has the one `MissingMeta` issue and no other.
            if !name.contains("no meta") {
                assert!(m.is_clean(), "{name}: {:?}", m.heic_issues());
            }
        }
    }
    // X5: the places neither tool reads give no region.
    let free = |inner: Vec<u8>| h::bx(b"free", &inner);
    let skip = |inner: Vec<u8>| h::bx(b"skip", &inner);
    let none: Vec<(&str, Vec<u8>)> = vec![
        (
            "moov/uuid with the XMP UUID",
            h::bare(&[], &[moov(vec![xmp_uuid.clone()])]),
        ),
        (
            "moov/udta/meta/ilst/XMP_",
            h::bare(
                &[],
                &[moov(vec![udta_xmp(vec![h::meta(&[h::bx(
                    b"ilst",
                    &h::bx(b"XMP_", &pkt),
                )])])])],
            ),
        ),
        (
            "moov/udta/meta/XMP_",
            h::bare(
                &[],
                &[moov(vec![udta_xmp(vec![h::meta(&[h::bx(b"XMP_", &pkt)])])])],
            ),
        ),
        (
            "a top-level udta/XMP_",
            h::bare(&[], &[udta_xmp(vec![h::bx(b"XMP_", &pkt)])]),
        ),
        (
            "free-wrapped moov/udta/XMP_",
            h::bare(
                &[],
                &[free(moov(vec![udta_xmp(vec![h::bx(b"XMP_", &pkt)])]))],
            ),
        ),
        ("skip-wrapped uuid", h::bare(&[], &[skip(xmp_uuid.clone())])),
        ("free-wrapped uuid", h::bare(&[], &[free(xmp_uuid.clone())])),
        (
            "moov/udta/uuid",
            h::bare(&[], &[moov(vec![udta_xmp(vec![xmp_uuid.clone()])])]),
        ),
        (
            "moov/XMP_",
            h::bare(&[], &[moov(vec![h::bx(b"XMP_", &pkt)])]),
        ),
        (
            "moov/trak/uuid with the XMP UUID",
            h::bare(
                &[],
                &[moov(vec![h::container(
                    b"trak",
                    std::slice::from_ref(&xmp_uuid),
                )])],
            ),
        ),
        (
            "a top-level uuid with another UUID",
            h::bare(&[], &[h::uuid(&h::USERTYPE, &pkt)]),
        ),
        (
            "moov/trak/meta/XMP_",
            h::bare(
                &[],
                &[moov(vec![h::container(
                    b"trak",
                    &[h::meta(&[h::bx(b"XMP_", &pkt)])],
                )])],
            ),
        ),
    ];
    for (name, bytes) in &none {
        let m = read(bytes).expect("reads");
        assert!(m.regions().is_empty(), "{name}: {:?}", m.regions());
    }
}

#[test]
fn tiffs_outside_items_are_located_as_exif_blocks_with_a_box_source() {
    let t = h::artist_tiff("Outside");
    let canon = |kids: &[(&[u8; 4], Vec<u8>)]| h::container(b"moov", &[h::canon_uuid(kids)]);
    let udta = |ty: &[u8; 4]| h::container(b"moov", &[h::container(b"udta", &[h::bx(ty, &t)])]);
    // (name, file, type of the box, which box of that type)
    let cases: Vec<(&str, Vec<u8>, &[u8; 4], usize)> = vec![
        // C1: Canon's `CMT1` in `moov/uuid`, before or after the `meta`.
        (
            "CMT1 after meta",
            h::bare(&[], &[canon(&[(b"CMT1", t.clone())])]),
            b"CMT1",
            0,
        ),
        (
            "CMT1 before meta",
            h::bare(&[canon(&[(b"CMT1", t.clone())])], &[]),
            b"CMT1",
            0,
        ),
        // D1c: `CMT1` among `CMT2` and `CMT4`.
        (
            "CMT1 with CMT2 and CMT4",
            h::bare(
                &[],
                &[canon(&[
                    (b"CMT2", h::artist_tiff("Two2")),
                    (b"CMT1", t.clone()),
                    (b"CMT4", h::artist_tiff("Four")),
                ])],
            ),
            b"CMT1",
            0,
        ),
        // R1: `RMKN` and `SIGM` in `moov/udta`.
        ("RMKN", h::bare(&[], &[udta(b"RMKN")]), b"RMKN", 0),
        ("SIGM", h::bare(&[], &[udta(b"SIGM")]), b"SIGM", 0),
        // R2: `RMKN` in `moov/trak/udta`.
        (
            "trak RMKN",
            h::bare(
                &[],
                &[h::container(
                    b"moov",
                    &[h::container(
                        b"trak",
                        &[h::container(b"udta", &[h::bx(b"RMKN", &t)])],
                    )],
                )],
            ),
            b"RMKN",
            0,
        ),
    ];
    for (name, bytes, ty, nth) in &cases {
        for with_buffer in [false, true] {
            let mut scratch = Vec::new();
            let m = if with_buffer {
                read_with(bytes, &mut scratch).expect("reads")
            } else {
                read(bytes).expect("reads")
            };
            let [b] = m.exif_blocks() else {
                panic!("{name}: one block, got {}", m.exif_blocks().len())
            };
            let at = offset_of(bytes, ty, *nth);
            assert_eq!(
                b.source(),
                HeicSource::Box {
                    offset: at,
                    box_type: **ty
                },
                "{name}"
            );
            assert_eq!((b.meta(), b.item_id()), (None, None), "{name}");
            assert_eq!(b.tiff(), &t[..], "{name}: the box payload");
            assert_eq!(b.tiff_at(), Some(at + 8), "{name}");
            assert!(!b.joined() && inside(bytes, b.tiff()), "{name}");
            assert!(b.container().is_ok(), "{name}");
            assert_eq!(artists(&m), names(&["Outside"]), "{name}");
            assert!(m.exif().is_some(), "{name}: the primary Exif");
            assert_eq!(m.unread_items(), 0, "{name}");
        }
    }
    // C2: the same `CMT1` at the top level, and in a `trak`, is not read.
    let top = h::canon_uuid(&[(b"CMT1", t.clone())]);
    let in_trak = h::container(
        b"moov",
        &[h::container(
            b"trak",
            &[h::canon_uuid(&[(b"CMT1", t.clone())])],
        )],
    );
    // R3: `MVTG` has an 8-byte header before its TIFF and is counted.
    let mvtg = h::container(
        b"moov",
        &[h::container(
            b"udta",
            &[h::bx(b"MVTG", &[&[0u8; 8][..], &t].concat())],
        )],
    );
    for (name, bytes) in [
        ("top-level Canon uuid", h::bare(&[], &[top])),
        ("trak Canon uuid", h::bare(&[], &[in_trak])),
        ("MVTG", h::bare(&[], &[mvtg])),
    ] {
        let m = read(&bytes).expect("reads");
        assert!(m.exif_blocks().is_empty(), "{name}");
    }
    // A box that is not a TIFF is still a block, with a fatal container, and
    // does not count toward the cap.
    let junk = h::bare(
        &[],
        &[h::container(
            b"moov",
            &[h::container(b"udta", &[h::bx(b"RMKN", b"not a tiff")])],
        )],
    );
    let m = read(&junk).expect("reads");
    assert_eq!(m.exif_blocks().len(), 1);
    assert!(m.exif_blocks()[0].container().is_err());
    assert!(!m.is_clean());
}

#[test]
fn the_block_cap_counts_item_and_outside_blocks_together() {
    let out = |ty: &[u8; 4], who: &str| h::container(b"udta", &[h::bx(ty, &h::artist_tiff(who))]);
    // 16 items parse, so the outside TIFF is the 17th: refused and counted.
    let mut b = many_exif(16);
    b.bytes
        .extend(h::container(b"moov", &[out(b"RMKN", "Late")]));
    let m = read(&b.bytes).expect("reads");
    assert_eq!(m.exif_blocks().len(), 16);
    assert!(m.exif_blocks().iter().all(|x| x.meta().is_some()));
    assert_eq!(m.unread_items(), 1, "the outside block is refused");
    assert_eq!(m.unread_boxes(), 0, "it is not a counted box");
    let at = offset_of(&b.bytes, b"RMKN", 0);
    let last = m.heic_issues().last().expect("an issue");
    assert_eq!(
        last.error(),
        &Error::TooManyExifBlocks {
            item_id: 0,
            cap: MAX_HEIC_EXIF_BLOCKS
        }
    );
    assert_eq!(last.offset(), at);
    // 15 items and two outside blocks: the first outside block is the 16th
    // parsed one and is read, the second is refused.
    let mut b = many_exif(15);
    b.bytes.extend(h::container(
        b"moov",
        &[h::container(
            b"udta",
            &[
                h::bx(b"RMKN", &h::artist_tiff("First")),
                h::bx(b"SIGM", &h::artist_tiff("Second")),
            ],
        )],
    ));
    let m = read(&b.bytes).expect("reads");
    assert_eq!(m.exif_blocks().len(), 16);
    let [.., read_last] = m.exif_blocks() else {
        panic!("blocks")
    };
    assert_eq!(
        read_last.source(),
        HeicSource::Box {
            offset: offset_of(&b.bytes, b"RMKN", 0),
            box_type: *b"RMKN"
        }
    );
    assert_eq!(m.unread_items(), 1);
    let last = m.heic_issues().last().expect("an issue");
    assert!(matches!(
        last.error(),
        Error::TooManyExifBlocks {
            item_id: 0,
            cap: 16
        }
    ));
    assert_eq!(last.offset(), offset_of(&b.bytes, b"SIGM", 0));
    // The count is kept outside the issue list, as for items.
    assert_eq!(
        read_with(&b.bytes, &mut Vec::new())
            .expect("reads")
            .unread_items(),
        1
    );
}

#[test]
fn exif_blocks_and_regions_are_in_file_order() {
    let rmkn = |who: &str| {
        h::container(
            b"moov",
            &[h::container(
                b"udta",
                &[h::bx(b"RMKN", &h::artist_tiff(who))],
            )],
        )
    };
    let cmt1 =
        |who: &str| h::container(b"moov", &[h::canon_uuid(&[(b"CMT1", h::artist_tiff(who))])]);
    // E1 to E4: the item sits at its `meta`'s offset, so a `moov` before the
    // `meta` comes first and one after it comes last.
    for (name, make) in [("rmkn", rmkn as fn(&str) -> Vec<u8>), ("cmt1", cmt1)] {
        let after = item_file(vec![], vec![make("Outside")]);
        let m = read(&after).expect("reads");
        assert_eq!(
            artists(&m),
            names(&["Item", "Outside"]),
            "{name}: moov after"
        );
        assert_eq!(m.exif_blocks()[0].meta(), Some(0));
        assert!(m.exif_blocks()[1].meta().is_none());
        let before = item_file(vec![make("Outside")], vec![]);
        let m = read(&before).expect("reads");
        assert_eq!(
            artists(&m),
            names(&["Outside", "Item"]),
            "{name}: moov before"
        );
        // `exif()` is the first block in file order.
        let first = m.exif().expect("a primary");
        let c = m.exif_blocks()[0].container().expect("parsed");
        assert!(std::ptr::eq(first, c), "{name}: exif() is the first block");
    }
    // E5 and E6: two outside boxes in one `moov`, in box order.
    let canon = h::canon_uuid(&[(b"CMT1", h::artist_tiff("InCmt1"))]);
    let udta = h::container(b"udta", &[h::bx(b"RMKN", &h::artist_tiff("InRmkn"))]);
    let one = h::bare(
        &[],
        &[h::container(b"moov", &[canon.clone(), udta.clone()])],
    );
    assert_eq!(
        artists(&read(&one).expect("reads")),
        names(&["InCmt1", "InRmkn"])
    );
    let two = h::bare(&[], &[h::container(b"moov", &[udta, canon])]);
    assert_eq!(
        artists(&read(&two).expect("reads")),
        names(&["InRmkn", "InCmt1"])
    );
    // Several `meta` boxes: an item takes its own `meta`'s offset, so an
    // outside box between them sits between their items.
    let mut s = Spec::new();
    s.metas.push(MetaSpec::base());
    s.metas[1].infos.push(Info::exif(2));
    s.metas[1].locs.push(Loc {
        id: 2,
        method: 0,
        dref: 0,
        exts: vec![ex(At::Payload(1, 0), exif_for("Second").len() as u64)],
    });
    s.put(exif_for("Second"));
    s.item(Info::exif(2), exif_for("First"));
    let two_metas = s.build().bytes;
    let m = read(&two_metas).expect("reads");
    assert_eq!(artists(&m), names(&["First", "Second"]));
    // XMP (X4): an item and an outside packet, in file order, and two outside
    // packets (`uuid`, then `udta/XMP_`).
    let pkt = |tool: &str| h::xmp_packet(tool);
    let uuid = |tool: &str| h::uuid(&h::XMP_UUID, &pkt(tool));
    let udta = |tool: &str| {
        h::container(
            b"moov",
            &[h::container(b"udta", &[h::bx(b"XMP_", &pkt(tool))])],
        )
    };
    let tools = |m: &HeicMetadata<'_>| -> Vec<String> {
        m.regions()
            .iter()
            .map(|r| {
                let text = std::str::from_utf8(r.data()).unwrap_or("");
                ["ItemTool", "UuidTool", "UdtaTool"]
                    .iter()
                    .find(|t| text.contains(**t))
                    .map_or("?", |t| *t)
                    .to_string()
            })
            .collect()
    };
    let with_item = |head: Vec<Vec<u8>>, tail: Vec<Vec<u8>>| {
        let mut s = Spec::new();
        s.head = head.concat();
        s.tail = tail.concat();
        let mut x = h::xmp_packet("ItemTool");
        x.push(b' ');
        s.item(Info::xmp(2), x);
        s.build().bytes
    };
    let f = with_item(vec![], vec![uuid("UuidTool")]);
    let m = read(&f).expect("reads");
    assert_eq!(tools(&m), ["ItemTool", "UuidTool"], "uuid after meta");
    let f = with_item(vec![uuid("UuidTool")], vec![]);
    let m = read(&f).expect("reads");
    assert_eq!(tools(&m), ["UuidTool", "ItemTool"], "uuid before meta");
    let f = with_item(vec![], vec![udta("UdtaTool")]);
    let m = read(&f).expect("reads");
    assert_eq!(tools(&m), ["ItemTool", "UdtaTool"], "udta after meta");
    let both = h::bare(&[uuid("UuidTool")], &[udta("UdtaTool")]);
    assert_eq!(
        tools(&read(&both).expect("reads")),
        ["UuidTool", "UdtaTool"]
    );
    let both = h::bare(&[udta("UdtaTool")], &[uuid("UuidTool")]);
    assert_eq!(
        tools(&read(&both).expect("reads")),
        ["UdtaTool", "UuidTool"]
    );
}

/// One counted shape: a name, the file, and the boxes it must count as
/// `(type, which box of that type)`, in file order, one issue each.
type Counted = (&'static str, Vec<u8>, Vec<(&'static [u8; 4], usize)>);

fn moov(kids: &[Vec<u8>]) -> Vec<u8> {
    h::container(b"moov", kids)
}

fn udta(kids: &[Vec<u8>]) -> Vec<u8> {
    h::container(b"udta", kids)
}

fn qt_gps() -> Vec<u8> {
    let mut atom = 18u16.to_be_bytes().to_vec();
    atom.extend_from_slice(&0x15c7u16.to_be_bytes());
    atom.extend_from_slice(b"+37.4175-122.1000/");
    h::bx(b"\xa9xyz", &atom)
}

fn ilst_xyz() -> Vec<u8> {
    h::bx(b"ilst", &qt_gps())
}

fn keys_box() -> Vec<u8> {
    let key = b"com.apple.quicktime.location.ISO6709";
    let mut body = 1u32.to_be_bytes().to_vec();
    body.extend_from_slice(&((key.len() + 8) as u32).to_be_bytes());
    body.extend_from_slice(b"mdta");
    body.extend_from_slice(key);
    h::full_box(b"keys", 0, &body)
}

fn counted_table() -> Vec<Counted> {
    let t = h::artist_tiff("Tiff");
    let cmt = |ty: &'static [u8; 4]| (ty, t.clone());
    let own_meta = |extra: Vec<Vec<u8>>| {
        let mut p = h::Parts::new();
        p.extra = extra;
        p.build()
    };
    let mut rows: Vec<Counted> = vec![
        // D1a, D1b: a Canon `uuid` with no `CMT1` counts for the child that is
        // not `CMT1` and again for the missing `CMT1`.
        (
            "D1a CMT2 only",
            h::bare(&[], &[moov(&[h::canon_uuid(&[cmt(b"CMT2")])])]),
            vec![(b"uuid", 0), (b"uuid", 0)],
        ),
        (
            "D1b CMT4 only",
            h::bare(&[], &[moov(&[h::canon_uuid(&[cmt(b"CMT4")])])]),
            vec![(b"uuid", 0), (b"uuid", 0)],
        ),
        // D1c: `CMT1` is located, the `uuid` counts once for the others.
        (
            "D1c CMT1, CMT2 and CMT4",
            h::bare(
                &[],
                &[moov(&[h::canon_uuid(&[
                    cmt(b"CMT1"),
                    cmt(b"CMT2"),
                    cmt(b"CMT4"),
                ])])],
            ),
            vec![(b"uuid", 0)],
        ),
        (
            "a Canon uuid with no children",
            h::bare(&[], &[moov(&[h::canon_uuid(&[])])]),
            vec![(b"uuid", 0)],
        ),
        // R3
        (
            "R3 MVTG",
            h::bare(
                &[],
                &[moov(&[udta(&[h::bx(
                    b"MVTG",
                    &[&[0u8; 8][..], &t].concat(),
                )])])],
            ),
            vec![(b"MVTG", 0)],
        ),
        // X5: a `uuid` of the `moov` that is not located counts, whatever it holds.
        (
            "X5 moov/uuid with the XMP UUID",
            h::bare(&[], &[moov(&[h::uuid(&h::XMP_UUID, b"packet")])]),
            vec![(b"uuid", 0)],
        ),
        (
            "moov/uuid with another UUID",
            h::bare(&[], &[moov(&[h::uuid(&h::USERTYPE, b"x")])]),
            vec![(b"uuid", 0)],
        ),
        (
            "X5 moov/udta/meta/ilst/XMP_",
            h::bare(
                &[],
                &[moov(&[udta(&[h::meta(&[h::bx(
                    b"ilst",
                    &h::bx(b"XMP_", b"p"),
                )])])])],
            ),
            vec![(b"meta", 1)],
        ),
        // G1
        (
            "G1 moov/udta/©xyz",
            h::bare(&[], &[moov(&[udta(&[qt_gps()])])]),
            vec![(b"\xa9xyz", 0)],
        ),
        (
            "G1 moov/udta/meta/ilst/©xyz",
            h::bare(&[], &[moov(&[udta(&[h::meta(&[ilst_xyz()])])])]),
            vec![(b"meta", 1)],
        ),
        // G2: a `meta` anywhere in the outside walk counts once, whatever it holds.
        (
            "G2 moov/meta (full)",
            h::bare(&[], &[moov(&[h::meta(&[ilst_xyz()])])]),
            vec![(b"meta", 1)],
        ),
        (
            "G2 moov/meta (plain)",
            h::bare(&[], &[moov(&[h::plain_meta(&[keys_box(), ilst_xyz()])])]),
            vec![(b"meta", 1)],
        ),
        (
            "G2 moov/trak/meta",
            h::bare(
                &[],
                &[moov(&[h::container(
                    b"trak",
                    &[h::plain_meta(&[ilst_xyz()])],
                )])],
            ),
            vec![(b"meta", 1)],
        ),
        (
            "G2 moov/meco/meta",
            h::bare(
                &[],
                &[moov(&[h::container(b"meco", &[h::meta(&[ilst_xyz()])])])],
            ),
            vec![(b"meta", 1)],
        ),
        (
            "G2 meco/meta",
            h::bare(&[], &[h::container(b"meco", &[h::meta(&[ilst_xyz()])])]),
            vec![(b"meta", 1)],
        ),
        (
            "G2 moof/meta",
            h::bare(&[], &[h::container(b"moof", &[h::meta(&[ilst_xyz()])])]),
            vec![(b"meta", 1)],
        ),
        // Verify round 1: `traf` is entered inside a `moof`, so its `meta` and
        // `udta` count like those of any other table container.
        (
            "G2 moof/traf/meta (plain)",
            h::bare(
                &[],
                &[h::container(
                    b"moof",
                    &[h::container(
                        b"traf",
                        &[h::plain_meta(&[keys_box(), ilst_xyz()])],
                    )],
                )],
            ),
            vec![(b"meta", 1)],
        ),
        (
            "G2 moof/traf/meta (full)",
            h::bare(
                &[],
                &[h::container(
                    b"moof",
                    &[h::container(b"traf", &[h::meta(&[ilst_xyz()])])],
                )],
            ),
            vec![(b"meta", 1)],
        ),
        (
            "moof/traf/udta/©xyz",
            h::bare(
                &[],
                &[h::container(
                    b"moof",
                    &[h::container(b"traf", &[udta(&[qt_gps()])])],
                )],
            ),
            vec![(b"\xa9xyz", 0)],
        ),
        // Verify round 1: a `©` atom at the top level or directly in a table
        // container other than a `udta` is counted, one issue each.
        (
            "© top-level ©xyz",
            h::bare(&[], &[qt_gps()]),
            vec![(b"\xa9xyz", 0)],
        ),
        (
            "© moov/©xyz",
            h::bare(&[], &[moov(&[qt_gps()])]),
            vec![(b"\xa9xyz", 0)],
        ),
        (
            "© moov/©mak",
            h::bare(&[], &[moov(&[h::bx(b"\xa9mak", b"\0\x04\x15\xc7text")])]),
            vec![(b"\xa9mak", 0)],
        ),
        (
            "© moov/trak/©xyz",
            h::bare(&[], &[moov(&[h::container(b"trak", &[qt_gps()])])]),
            vec![(b"\xa9xyz", 0)],
        ),
        (
            "© moov/trak/mdia/©xyz",
            h::bare(
                &[],
                &[moov(&[h::container(
                    b"trak",
                    &[h::container(b"mdia", &[qt_gps()])],
                )])],
            ),
            vec![(b"\xa9xyz", 0)],
        ),
        (
            "© moov/trak/mdia/minf/©xyz",
            h::bare(
                &[],
                &[moov(&[h::container(
                    b"trak",
                    &[h::container(b"mdia", &[h::container(b"minf", &[qt_gps()])])],
                )])],
            ),
            vec![(b"\xa9xyz", 0)],
        ),
        (
            "© meco/©xyz",
            h::bare(&[], &[h::container(b"meco", &[qt_gps()])]),
            vec![(b"\xa9xyz", 0)],
        ),
        (
            "© moov/meco/©xyz",
            h::bare(&[], &[moov(&[h::container(b"meco", &[qt_gps()])])]),
            vec![(b"\xa9xyz", 0)],
        ),
        (
            "© moof/©xyz",
            h::bare(&[], &[h::container(b"moof", &[qt_gps()])]),
            vec![(b"\xa9xyz", 0)],
        ),
        (
            "© moof/traf/©xyz",
            h::bare(
                &[],
                &[h::container(b"moof", &[h::container(b"traf", &[qt_gps()])])],
            ),
            vec![(b"\xa9xyz", 0)],
        ),
        (
            "© two in one moov",
            h::bare(&[], &[moov(&[qt_gps(), qt_gps()])]),
            vec![(b"\xa9xyz", 0), (b"\xa9xyz", 1)],
        ),
        (
            "G2 two meta boxes",
            h::bare(&[], &[moov(&[h::meta(&[]), udta(&[h::meta(&[])])])]),
            vec![(b"meta", 1), (b"meta", 2)],
        ),
        // G3: an `ilst` in the HEIC's own `meta` counts, a `keys` does not.
        (
            "G3 keys and ilst in the HEIC's meta",
            own_meta(vec![keys_box(), ilst_xyz()]),
            vec![(b"ilst", 0)],
        ),
        (
            "G3 ilst/©xyz alone",
            own_meta(vec![ilst_xyz()]),
            vec![(b"ilst", 0)],
        ),
        (
            "G3 two ilst",
            own_meta(vec![ilst_xyz(), ilst_xyz()]),
            vec![(b"ilst", 0), (b"ilst", 1)],
        ),
        // G4: `@xyz` as raw text and with a length and language header.
        (
            "G4 @xyz raw",
            h::bare(
                &[],
                &[moov(&[udta(&[h::bx(b"@xyz", b"+37.4175-122.1000/")])])],
            ),
            vec![(b"@xyz", 0)],
        ),
        (
            "G4 @xyz with a header",
            h::bare(
                &[],
                &[moov(&[udta(&[h::bx(
                    b"@xyz",
                    &[&[0, 18, 0x15, 0xc7][..], b"+37.4175-122.1000/"].concat(),
                )])])],
            ),
            vec![(b"@xyz", 0)],
        ),
        // G5
        (
            "G5 loci",
            h::bare(
                &[],
                &[moov(&[udta(&[h::full_box(
                    b"loci",
                    0,
                    b"\x15\xc7Somewhere\0",
                )])])],
            ),
            vec![(b"loci", 0)],
        ),
        // T2, T4
        (
            "T2 mvhd with a creation time",
            h::bare(&[], &[moov(&[h::dated(b"mvhd", 0, 5, 0)])]),
            vec![(b"mvhd", 0)],
        ),
        (
            "T2 mvhd with a modification time",
            h::bare(&[], &[moov(&[h::dated(b"mvhd", 0, 0, 5)])]),
            vec![(b"mvhd", 0)],
        ),
        (
            "T2 mvhd version 1",
            h::bare(&[], &[moov(&[h::dated(b"mvhd", 1, 0, 1 << 40)])]),
            vec![(b"mvhd", 0)],
        ),
        (
            "T2 mvhd too short to hold the times",
            h::bare(&[], &[moov(&[h::bx(b"mvhd", &[0, 0, 0, 0])])]),
            vec![(b"mvhd", 0)],
        ),
        (
            "T2 mvhd of an unknown version",
            h::bare(&[], &[moov(&[h::dated(b"mvhd", 2, 0, 0)])]),
            vec![(b"mvhd", 0)],
        ),
        (
            "T2 tkhd and mdhd",
            h::bare(
                &[],
                &[moov(&[h::container(
                    b"trak",
                    &[
                        h::dated(b"tkhd", 0, 7, 7),
                        h::container(b"mdia", &[h::dated(b"mdhd", 1, 7, 7)]),
                    ],
                )])],
            ),
            vec![(b"tkhd", 0), (b"mdhd", 0)],
        ),
        (
            "T4 a top-level IDIT",
            h::bare(&[], &[h::bx(b"IDIT", b"Tue Jan  2 03:04:05 2031")]),
            vec![(b"IDIT", 0)],
        ),
    ];
    // Q1: the user-data strings, one box each.
    let strings: [&[u8; 4]; 12] = [
        b"\xa9mak", b"\xa9mod", b"\xa9day", b"\xa9too", b"\xa9swr", b"auth", b"cprt", b"manu",
        b"modl", b"slno", b"finm", b"fsid",
    ];
    let kids: Vec<Vec<u8>> = strings
        .iter()
        .map(|ty| h::bx(ty, b"\0\x04\x15\xc7text"))
        .collect();
    rows.push((
        "Q1 user-data strings",
        h::bare(&[], &[moov(&[udta(&kids)])]),
        strings.iter().map(|ty| (*ty, 0)).collect(),
    ));
    // A `udta` with a located box and counted ones: only the counted ones.
    rows.push((
        "located and counted beside each other",
        h::bare(
            &[],
            &[moov(&[udta(&[
                h::bx(b"XMP_", b"p"),
                h::bx(b"RMKN", &t),
                h::bx(b"SIGM", &t),
                qt_gps(),
                h::meta(&[]),
            ])])],
        ),
        vec![(b"\xa9xyz", 0), (b"meta", 1)],
    ));
    // Judgement call, not in the table: a table container too deep to enter
    // counts once (here the sixth `meco`, at depth 6), so nothing hides below it.
    let mut deep = h::udta_gps_for_depth();
    for _ in 0..6 {
        deep = h::container(b"meco", &[deep]);
    }
    rows.push((
        "a container too deep to enter",
        h::bare(&[], &[moov(&[deep])]),
        vec![(b"meco", 5)],
    ));
    rows
}

#[test]
fn metadata_boxes_outside_items_are_counted_with_an_issue_each() {
    let rows = counted_table();
    assert!(rows.len() >= 30, "{} rows", rows.len());
    for (name, bytes, want) in &rows {
        for with_buffer in [false, true] {
            let mut scratch = Vec::new();
            let m = if with_buffer {
                read_with(bytes, &mut scratch).expect("reads")
            } else {
                read(bytes).expect("reads")
            };
            let expected: Vec<([u8; 4], usize)> = want
                .iter()
                .map(|(ty, nth)| (**ty, offset_of(bytes, ty, *nth)))
                .collect();
            // Two issues of one `uuid` are at the same offset: sort by offset
            // (the walk is in file order, and so are these).
            assert_eq!(unread_issues(&m), expected, "{name}: the issues");
            assert_eq!(m.unread_boxes(), expected.len(), "{name}: unread_boxes()");
            assert_eq!(m.unread_items(), 0, "{name}: items are not boxes");
            assert!(!m.is_clean(), "{name}: a counted file is not clean");
            assert!(m.heic_issues().len() >= expected.len(), "{name}");
        }
    }
}

#[test]
fn zero_dates_empty_moov_and_unread_places_are_not_counted() {
    let t = h::artist_tiff("Tiff");
    let none: Vec<(&str, Vec<u8>)> = vec![
        // T1: zero creation and modification times, both versions.
        (
            "T1 mvhd v0",
            h::bare(&[], &[moov(&[h::dated(b"mvhd", 0, 0, 0)])]),
        ),
        (
            "T1 mvhd v1",
            h::bare(&[], &[moov(&[h::dated(b"mvhd", 1, 0, 0)])]),
        ),
        (
            "T1 tkhd and mdhd",
            h::bare(
                &[],
                &[moov(&[h::container(
                    b"trak",
                    &[
                        h::dated(b"tkhd", 0, 0, 0),
                        h::container(b"mdia", &[h::dated(b"mdhd", 1, 0, 0)]),
                    ],
                )])],
            ),
        ),
        // T3: an empty `moov`, and an empty `trak`.
        ("T3 empty moov", h::bare(&[], &[moov(&[])])),
        (
            "T3 empty trak",
            h::bare(&[], &[moov(&[h::container(b"trak", &[])])]),
        ),
        // C2: Canon's `CMT1` at the top level and in a `trak`.
        (
            "C2 top-level Canon uuid",
            h::bare(&[], &[h::canon_uuid(&[(b"CMT1", t.clone())])]),
        ),
        (
            "C2 trak Canon uuid",
            h::bare(
                &[],
                &[moov(&[h::container(
                    b"trak",
                    &[h::canon_uuid(&[(b"CMT1", t.clone())])],
                )])],
            ),
        ),
        // Places neither tool reads, and boxes outside the counted kinds.
        (
            "a top-level uuid with another UUID",
            h::bare(&[], &[h::uuid(&h::USERTYPE, b"x")]),
        ),
        // A top-level `udta` is entered and its children counted since SPEC-070:
        // `tests/heic_udta_oracle.rs` (fixture A) covers it.
        (
            "free-wrapped moov",
            h::bare(&[], &[h::bx(b"free", &moov(&[udta(&[qt_gps()])]))]),
        ),
        (
            "skip-wrapped meta",
            h::bare(&[], &[h::bx(b"skip", &h::meta(&[ilst_xyz()]))]),
        ),
        // `traf` is entered inside a `moof` only: ExifTool reads a `meta` below a
        // `traf` of a `moov` or a `meco` as nothing (measured, 13.55).
        (
            "traf in a moov",
            h::bare(
                &[],
                &[moov(&[h::container(
                    b"traf",
                    &[h::plain_meta(&[keys_box(), ilst_xyz()])],
                )])],
            ),
        ),
        (
            "traf in a meco",
            h::bare(
                &[],
                &[h::container(
                    b"meco",
                    &[h::container(
                        b"traf",
                        &[h::plain_meta(&[keys_box(), ilst_xyz()])],
                    )],
                )],
            ),
        ),
        (
            "a trak uuid with another UUID",
            h::bare(
                &[],
                &[moov(&[h::container(
                    b"trak",
                    &[h::uuid(&h::USERTYPE, b"x")],
                )])],
            ),
        ),
        (
            "timed metadata (-ee) boxes in moov",
            h::bare(
                &[],
                &[moov(&[h::bx(b"gps ", b"timed"), h::bx(b"mdat", b"x")])],
            ),
        ),
        (
            "a trak with tracks' other boxes",
            h::bare(
                &[],
                &[moov(&[h::container(
                    b"trak",
                    &[
                        h::bx(b"edts", b"x"),
                        h::container(b"mdia", &[h::bx(b"hdlr", b"x")]),
                    ],
                )])],
            ),
        ),
    ];
    for (name, bytes) in &none {
        let m = read(bytes).expect("reads");
        assert_eq!(m.unread_boxes(), 0, "{name}");
        assert_eq!(unread_issues(&m), vec![], "{name}");
        assert!(m.is_clean(), "{name}: {:?}", m.heic_issues());
    }
    // A located TIFF is not a counted box.
    let located = h::bare(&[], &[moov(&[h::canon_uuid(&[(b"CMT1", t.clone())])])]);
    let m = read(&located).expect("reads");
    assert_eq!((m.exif_blocks().len(), m.unread_boxes()), (1, 0));
}

// ── SPEC-069: the C2PA manifest box ─────────────────────────────────────────
//
// DEC-026 amendment of 2026-12-18. The builders here are typed from the spec's
// rule, over `sips-bare` (a real `heic` file whose last box is its `mdat`); the
// ExifTool side of each shape is in `tests/c2pa_oracle.rs`.

mod c2pa_box {
    /// The C2PA BMFF user type, typed again from the C2PA specification.
    pub const USER_TYPE: [u8; 16] = [
        0xD8, 0xFE, 0xC3, 0xD6, 0x1B, 0x0E, 0x48, 0x3C, 0x92, 0x97, 0x58, 0x28, 0x87, 0x7E, 0xC4,
        0x81,
    ];
    pub const SIPS: &[u8] = include_bytes!("fixtures/heic/sips-bare.heic");
    /// Bytes the reader does not look inside: not a real store, so the test
    /// shows the region is located by the box and not by what it holds.
    pub const JUMBF: &[u8] = b"JUMBF-bytes-not-looked-at-0123456789";

    pub fn bx(ty: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut v = u32::try_from(payload.len() + 8)
            .expect("short")
            .to_be_bytes()
            .to_vec();
        v.extend_from_slice(ty);
        v.extend_from_slice(payload);
        v
    }

    /// The box of the measured shape with `payload` after the user type.
    pub fn uuid(user: &[u8; 16], payload: &[u8]) -> Vec<u8> {
        bx(b"uuid", &[&user[..], payload].concat())
    }

    /// The payload of rule 2: version/flags, `purpose` (with its NUL), the
    /// offset, the JUMBF.
    pub fn payload(vf: &[u8], purpose: &[u8], offset: &[u8], jumbf: &[u8]) -> Vec<u8> {
        [vf, purpose, offset, jumbf].concat()
    }

    /// Bytes of the payload before the JUMBF in the common shape.
    pub const PREFIX: usize = 4 + 9 + 8;

    pub fn a_box() -> Vec<u8> {
        uuid(&USER_TYPE, &payload(&[0; 4], b"manifest\0", &[0; 8], JUMBF))
    }

    pub fn after(extra: &[u8]) -> Vec<u8> {
        [SIPS, extra].concat()
    }

    /// The length of the box at `at` in `SIPS`.
    pub fn len_at(at: usize) -> usize {
        u32::from_be_bytes([SIPS[at], SIPS[at + 1], SIPS[at + 2], SIPS[at + 3]]) as usize
    }
}

/// What the base file reads as: its issue count, counted boxes, Exif blocks and
/// regions. A C2PA box changes none of them but the regions.
fn c2pa_base_shape() -> (usize, usize, usize, usize) {
    let m = read(c2pa_box::SIPS).expect("the base reads");
    (
        m.heic_issues().len(),
        m.unread_boxes(),
        m.exif_blocks().len(),
        m.regions().len(),
    )
}

/// The `Jumbf` regions of a read, `(offset, data)`.
fn jumbf_regions<'a>(m: &HeicMetadata<'a>) -> Vec<(usize, &'a [u8])> {
    m.regions()
        .iter()
        .filter_map(|r| match r {
            HeicRegion::Jumbf { offset, data } => Some((*offset, *data)),
            _ => None,
        })
        .collect()
}

/// Every HEIC result other than the located box is the base file's.
fn c2pa_rest_is_the_bases(name: &str, m: &HeicMetadata<'_>) {
    let (issues, unread, exif, regions) = c2pa_base_shape();
    assert_eq!(m.heic_issues().len(), issues, "{name}: issues");
    assert_eq!(m.unread_boxes(), unread, "{name}: unread_boxes");
    assert_eq!(m.exif_blocks().len(), exif, "{name}: Exif blocks");
    let others = m
        .regions()
        .iter()
        .filter(|r| !matches!(r, HeicRegion::Jumbf { .. }))
        .count();
    assert_eq!(others, regions, "{name}: the other regions");
}

#[test]
fn c2pa_box_is_located_at_its_offset() {
    use c2pa_box::*;
    let ftyp = len_at(0);
    // Y's box: `size` 1, `uuid`, a 64-bit `largesize`, then the payload.
    let inner = payload(&[0; 4], b"manifest\0", &[0; 8], JUMBF);
    let mut large = 1u32.to_be_bytes().to_vec();
    large.extend_from_slice(b"uuid");
    large.extend_from_slice(&((16 + 16 + inner.len()) as u64).to_be_bytes());
    large.extend_from_slice(&USER_TYPE);
    large.extend_from_slice(&inner);
    // (name, file, the box's offset, the header's length)
    let cases: Vec<(&str, Vec<u8>, usize, usize)> = vec![
        ("A: after the last box", after(&a_box()), SIPS.len(), 8),
        (
            "H: between ftyp and meta",
            [&SIPS[..ftyp], &a_box()[..], &SIPS[ftyp..]].concat(),
            ftyp,
            8,
        ),
        ("Y: a 64-bit largesize", after(&large), SIPS.len(), 16),
    ];
    for (name, bytes, offset, header) in &cases {
        let m = read(bytes).expect("reads");
        let found = jumbf_regions(&m);
        let [(at, data)] = found[..] else {
            panic!("{name}: one Jumbf region, got {found:?}")
        };
        assert_eq!(at, *offset, "{name}: offset");
        assert_eq!(data, JUMBF, "{name}: the JUMBF bytes");
        // The pointer is the input offset the builder's own arithmetic gives.
        let want = offset + header + 16 + PREFIX;
        assert_eq!(offset_in(bytes, data), want, "{name}: data pointer");
        assert!(inside(bytes, data), "{name}: borrowed from the input");
        let r = &m.regions()[0];
        assert_eq!((r.meta(), r.data()), (None, JUMBF), "{name}");
        // Not counted, no issue, and the base file's other results.
        assert_eq!(m.unread_boxes(), 0, "{name}");
        c2pa_rest_is_the_bases(name, &m);
        assert_eq!(m.regions().len(), 1, "{name}: only the box");
    }
}

#[test]
fn c2pa_boxes_in_file_order_with_xmp() {
    use c2pa_box::*;
    let pkt = h::xmp_packet("OrderTool");
    let xmp = h::uuid(&h::XMP_UUID, &pkt);
    let first = a_box();
    let second = uuid(
        &USER_TYPE,
        &payload(&[0; 4], b"manifest\0", &[0; 8], b"second-jumbf"),
    );
    let bytes = after(&[xmp.clone(), first.clone(), second].concat());
    let m = read(&bytes).expect("reads");
    let at_xmp = SIPS.len();
    let at_first = at_xmp + xmp.len();
    let at_second = at_first + first.len();
    let [x, a, b] = m.regions() else {
        panic!("three regions, got {:?}", m.regions())
    };
    assert!(
        matches!(x, HeicRegion::XmpBox { offset, .. } if *offset == at_xmp),
        "{x:?}"
    );
    assert!(
        matches!(a, HeicRegion::Jumbf { offset, data } if *offset == at_first && *data == JUMBF),
        "{a:?}"
    );
    assert!(
        matches!(b, HeicRegion::Jumbf { offset, data } if *offset == at_second && *data == b"second-jumbf"),
        "{b:?}"
    );
    assert_eq!(m.unread_boxes(), 0);
}

#[test]
fn c2pa_payload_rule_each_check() {
    use c2pa_box::*;
    let vf = [0u8; 4];
    let zero8 = [0u8; 8];
    let ok = |purpose: &[u8]| payload(&vf, purpose, &zero8, JUMBF);
    // (name, the payload after the user type, the JUMBF located: `None` is
    // "not located")
    let with_trailing = [JUMBF, &[0xFF, 0xFF][..]].concat();
    // (name, the payload after the user type, the JUMBF located)
    type Case<'a> = (&'a str, Vec<u8>, Option<&'a [u8]>);
    let cases: Vec<Case> = vec![
        // AD: version/flags short. AI: exactly 4 bytes, so no NUL.
        ("AD: 2 bytes", vec![0, 0], None),
        ("AD: empty", vec![], None),
        ("AI: version/flags only", vec![0; 4], None),
        // AB: no NUL after the purpose.
        (
            "AB: purpose to the end",
            [&vf[..], b"manifest"].concat(),
            None,
        ),
        // C, L, D, Z, R: the purpose is not exactly `manifest`.
        ("C: merkle", ok(b"merkle\0"), None),
        ("L: update", ok(b"update\0"), None),
        ("D: foo", ok(b"foo\0"), None),
        ("Z: Manifest", ok(b"Manifest\0"), None),
        ("R: manifesto", ok(b"manifesto\0"), None),
        ("empty purpose", ok(b"\0"), None),
        // Q: the offset's first byte ends `manifestX`.
        ("Q: manifestX", ok(b"manifestX"), None),
        // AA: a short offset. AC: exactly 8 offset bytes and an empty JUMBF.
        (
            "AA: 4 offset bytes",
            [&vf[..], b"manifest\0", &[0; 4]].concat(),
            None,
        ),
        (
            "AA: 7 offset bytes",
            [&vf[..], b"manifest\0", &[0; 7]].concat(),
            None,
        ),
        (
            "AC: 8 offset bytes, empty JUMBF",
            [&vf[..], b"manifest\0", &zero8[..]].concat(),
            Some(&[][..]),
        ),
        // S: a non-zero offset. J: non-zero version/flags.
        (
            "S: offset 1234",
            payload(&vf, b"manifest\0", &1234u64.to_be_bytes(), JUMBF),
            Some(JUMBF),
        ),
        (
            "J: version/flags 01 00 00 00",
            payload(&[1, 0, 0, 0], b"manifest\0", &zero8, JUMBF),
            Some(JUMBF),
        ),
        (
            "J: version/flags FF FF FF FF",
            payload(&[0xFF; 4], b"manifest\0", &zero8, JUMBF),
            Some(JUMBF),
        ),
        // P: `manifest` has no NUL of its own, the offset's first byte is it,
        // so the JUMBF starts one byte into what the builder wrote after it.
        (
            "P: no purpose NUL",
            [&vf[..], b"manifest", &zero8[..], JUMBF].concat(),
            Some(&JUMBF[1..]),
        ),
        // The JUMBF is every byte to the end, whatever they are.
        (
            "trailing bytes are kept",
            [ok(b"manifest\0"), vec![0xFF, 0xFF]].concat(),
            Some(&with_trailing[..]),
        ),
    ];
    for (name, body, want) in &cases {
        let bytes = after(&uuid(&USER_TYPE, body));
        let m = read(&bytes).expect("reads");
        let found = jumbf_regions(&m);
        match want {
            None => assert_eq!(found, vec![], "{name}: not located"),
            Some(jumbf) => {
                let [(at, data)] = found[..] else {
                    panic!("{name}: one region, got {found:?}")
                };
                assert_eq!(at, SIPS.len(), "{name}: offset");
                assert_eq!(data, *jumbf, "{name}: data");
                assert!(inside(&bytes, data), "{name}: borrowed from the input");
            }
        }
        assert_eq!(m.unread_boxes(), 0, "{name}");
        c2pa_rest_is_the_bases(name, &m);
    }
    // A user type that is not the C2PA one: never located.
    for user in [[0u8; 16], h::XMP_UUID] {
        let bytes = after(&uuid(&user, &ok(b"manifest\0")));
        let m = read(&bytes).expect("reads");
        assert_eq!(jumbf_regions(&m), vec![], "user type {user:?}");
    }
}

#[test]
fn c2pa_uuid_not_top_level_is_not_located() {
    use c2pa_box::*;
    let ftyp = len_at(0);
    let meta = len_at(ftyp);
    let grown = u32::try_from(meta + a_box().len()).expect("short");
    // F: in a `moov`. U: the last child of the top-level `meta`. G: the bare
    // JUMBF as a top-level box.
    let in_meta = [
        &SIPS[..ftyp],
        &grown.to_be_bytes()[..],
        &SIPS[ftyp + 4..ftyp + meta],
        &a_box()[..],
        &SIPS[ftyp + meta..],
    ]
    .concat();
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("F: in a moov", after(&bx(b"moov", &a_box()))),
        ("U: in the top-level meta", in_meta),
        ("G: the bare JUMBF", after(&bx(b"jumb", JUMBF))),
        ("in a trak", after(&bx(b"moov", &bx(b"trak", &a_box())))),
        (
            "in a moov/udta",
            after(&bx(b"moov", &bx(b"udta", &a_box()))),
        ),
        ("in a top-level udta", after(&bx(b"udta", &a_box()))),
    ];
    for (name, bytes) in &cases {
        let m = read(bytes).expect("reads");
        assert_eq!(jumbf_regions(&m), vec![], "{name}: not located");
    }
    // F still counts its `moov/uuid` (SPEC-067): one box, one issue, and
    // nothing else changed against the base file.
    let m = read(&cases[0].1).expect("reads");
    let (issues, unread, _, _) = c2pa_base_shape();
    assert_eq!(m.unread_boxes(), unread + 1, "F: the moov/uuid is counted");
    assert_eq!(m.heic_issues().len(), issues + 1, "F: its issue");
    // A `udta` child the outside walk enters is counted too, whatever it is
    // (SPEC-067), so one in a `moov/udta` is as well (verify round 2). U, G,
    // the `trak` case and a top-level `udta` add neither a count nor an issue.
    let m = read(&cases[4].1).expect("reads");
    assert_eq!(m.unread_boxes(), unread + 1, "udta: the uuid is counted");
    assert_eq!(m.heic_issues().len(), issues + 1, "udta: its issue");
    // The outside walk enters a top-level `udta` since SPEC-070, but it counts
    // no `uuid` child there (ExifTool prints nothing for one; row Q of
    // `tests/heic_udta_oracle.rs`), so a C2PA `uuid` there adds nothing either.
    for (name, bytes) in cases[1..4].iter().chain(&cases[5..]) {
        let m = read(bytes).expect("reads");
        assert_eq!(m.unread_boxes(), unread, "{name}: not counted");
        assert_eq!(m.heic_issues().len(), issues, "{name}: no issue");
    }
}

#[test]
fn a_not_located_c2pa_box_does_not_stop_the_walk() {
    use c2pa_box::*;
    // AH: a `merkle` box, then a `manifest` box. The first is not located and
    // does not end the walk over the top-level boxes.
    let merkle = uuid(
        &USER_TYPE,
        &payload(&[0; 4], b"merkle\0", &[0; 8], b"merkle-jumbf"),
    );
    let bytes = after(&[merkle.clone(), a_box()].concat());
    let m = read(&bytes).expect("reads");
    let found = jumbf_regions(&m);
    assert_eq!(found, vec![(SIPS.len() + merkle.len(), JUMBF)]);
    assert_eq!(
        offset_in(&bytes, found[0].1),
        SIPS.len() + merkle.len() + 8 + 16 + PREFIX
    );
    c2pa_rest_is_the_bases("AH", &m);
}
