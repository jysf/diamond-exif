//! SPEC-070, DEC-026 amendment of 2026-12-19: a HEIC's top-level `udta`. Each of
//! its children that ExifTool prints is counted (an `UnreadMetadataBox` issue and
//! one in `unread_boxes()`), and nothing in it is entered, decoded or located.
//!
//! Forty fixtures (rows A to AN of the spec's table), each `sips-bare.heic` plus
//! one top-level `udta` of one measured shape (two rows differ: X adds a second
//! `udta` and Y places it before the `meta`; AM and AN are controls with the
//! `udta` under a `moov`). The hand-typed table ([`FIXTURES`]) is what ExifTool
//! 13.55 printed and what we count. ExifTool's `[FLIR]` values are mapped to box
//! types ([`theirs`]); a judge ([`judge`], the checks U1 to U4) compares the two.
//!
//! Shared by `tests/heic_udta_oracle.rs`, `examples/oracle_record.rs` and
//! `examples/fuzz_seeds.rs`. ExifTool is run, never read or linked, and never
//! given `-m` (DEC-023).

#![allow(dead_code)]

use crate::tools;

/// A real `heic`-brand file from `sips`: `ftyp`, `meta`, then an `mdat` that ends
/// the file. The base of every fixture. It has no issue and nothing is counted.
pub const SIPS_BARE: &[u8] = include_bytes!("../fixtures/heic/sips-bare.heic");

/// The XMP `uuid` box's user type (`BE7ACFCB-97A9-42E8-9C71-999491E3AFAC`),
/// typed again from the XMP specification.
const XMP_UUID: [u8; 16] = [
    0xBE, 0x7A, 0xCF, 0xCB, 0x97, 0xA9, 0x42, 0xE8, 0x9C, 0x71, 0x99, 0x94, 0x91, 0xE3, 0xAF, 0xAC,
];
/// The C2PA BMFF `uuid` box's user type (`D8FEC3D6-1B0E-483C-9297-5828877EC481`).
const C2PA_UUID: [u8; 16] = [
    0xD8, 0xFE, 0xC3, 0xD6, 0x1B, 0x0E, 0x48, 0x3C, 0x92, 0x97, 0x58, 0x28, 0x87, 0x7E, 0xC4, 0x81,
];

/// A latitude and longitude as a QuickTime `©xyz` string.
const XYZ: &str = "+40.0000-074.0000/";

/// A one-line XMP packet with a `dc:creator`.
const PACKET: &[u8] = b"<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF \
xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"><rdf:Description \
xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:creator>Probe</dc:creator>\
</rdf:Description></rdf:RDF></x:xmpmeta>";

// ── the boxes ───────────────────────────────────────────────────────────────

/// One box: its size (counting the header), its type, the payload.
pub fn bx(tbox: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut v = u32::try_from(payload.len() + 8)
        .expect("short")
        .to_be_bytes()
        .to_vec();
    v.extend_from_slice(tbox);
    v.extend_from_slice(payload);
    v
}

/// `qt(t, s)`: a box of type `t` whose payload is a 2-byte length, a 2-byte
/// language of 0 and the string `s`.
pub fn qt(tbox: &[u8; 4], s: &str) -> Vec<u8> {
    let mut p = u16::try_from(s.len())
        .expect("short")
        .to_be_bytes()
        .to_vec();
    p.extend_from_slice(&[0, 0]);
    p.extend_from_slice(s.as_bytes());
    bx(tbox, &p)
}

/// A little-endian TIFF with `Make` in IFD0 and a GPS IFD holding a latitude
/// reference and a latitude: the payload of `RMKN`, `SIGM` and `MVTG`.
fn tiff() -> Vec<u8> {
    let make = b"ProbeMk\0";
    let gps_at: u32 = 8 + 2 + 2 * 12 + 4;
    let make_at: u32 = gps_at + 2 + 2 * 12 + 4;
    let lat_at: u32 = make_at + 8;
    let entry = |tag: u16, ty: u16, count: u32, value: u32| -> Vec<u8> {
        let mut e = tag.to_le_bytes().to_vec();
        e.extend_from_slice(&ty.to_le_bytes());
        e.extend_from_slice(&count.to_le_bytes());
        e.extend_from_slice(&value.to_le_bytes());
        e
    };
    let mut t = b"II*\0".to_vec();
    t.extend_from_slice(&8u32.to_le_bytes());
    // IFD0: Make, and the pointer to the GPS IFD.
    t.extend_from_slice(&2u16.to_le_bytes());
    t.extend_from_slice(&entry(0x010F, 2, 8, make_at));
    t.extend_from_slice(&entry(0x8825, 4, 1, gps_at));
    t.extend_from_slice(&[0; 4]);
    // The GPS IFD: the latitude reference `N`, then the latitude.
    t.extend_from_slice(&2u16.to_le_bytes());
    t.extend_from_slice(&1u16.to_le_bytes());
    t.extend_from_slice(&2u16.to_le_bytes());
    t.extend_from_slice(&2u32.to_le_bytes());
    t.extend_from_slice(b"N\0\0\0");
    t.extend_from_slice(&entry(2, 5, 3, lat_at));
    t.extend_from_slice(&[0; 4]);
    t.extend_from_slice(make);
    for v in [40u32, 1, 0, 1, 0, 1] {
        t.extend_from_slice(&v.to_le_bytes());
    }
    t
}

/// A `meta` full box: `hdlr` `mdir`, then an `ilst` holding `©day/data`.
fn meta_ilst() -> Vec<u8> {
    let hdlr = bx(b"hdlr", &[&[0u8; 8][..], b"mdir", &[0; 12], &[0]].concat());
    let data = bx(
        b"data",
        &[&[0u8, 0, 0, 1, 0, 0, 0, 0][..], b"2020-01-02"].concat(),
    );
    let ilst = bx(b"ilst", &bx(b"\xa9day", &data));
    bx(b"meta", &[&[0u8; 4][..], &hdlr, &ilst].concat())
}

// ── the shapes ──────────────────────────────────────────────────────────────

/// One child of a `udta`, and whether the rule counts it.
struct Kid {
    bytes: Vec<u8>,
    counted: bool,
}

fn counted(bytes: Vec<u8>) -> Kid {
    Kid {
        bytes,
        counted: true,
    }
}

fn uncounted(bytes: Vec<u8>) -> Kid {
    Kid {
        bytes,
        counted: false,
    }
}

/// A `udta` box that starts at input offset `start`, holding `kids`, and the
/// input offsets of its counted children.
fn udta_at(start: usize, kids: &[Kid]) -> (Vec<u8>, Vec<usize>) {
    let mut payload = Vec::new();
    let mut offsets = Vec::new();
    for k in kids {
        if k.counted {
            offsets.push(start + 8 + payload.len());
        }
        payload.extend_from_slice(&k.bytes);
    }
    (bx(b"udta", &payload), offsets)
}

/// A fixture's bytes and the input offsets of the children the rule counts.
pub struct Built {
    pub bytes: Vec<u8>,
    pub offsets: Vec<usize>,
}

/// `sips-bare` with one `udta` of `kids` appended after its last box.
fn appended(kids: &[Kid]) -> Built {
    let (udta, offsets) = udta_at(SIPS_BARE.len(), kids);
    Built {
        bytes: [SIPS_BARE, &udta].concat(),
        offsets,
    }
}

/// The length of the box at `at` in `SIPS_BARE`.
fn sips_box_len(at: usize) -> usize {
    let head = SIPS_BARE.get(at..at + 4).expect("a box header");
    u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize
}

/// `sips-bare` with `extra` between its `ftyp` and its `meta`.
fn before_meta(extra: &[u8]) -> Vec<u8> {
    let ftyp = sips_box_len(0);
    [&SIPS_BARE[..ftyp], extra, &SIPS_BARE[ftyp..]].concat()
}

/// A `uuid` box of user type `user` and `rest` after it.
fn uuid_box(user: &[u8; 16], rest: &[u8]) -> Vec<u8> {
    bx(b"uuid", &[&user[..], rest].concat())
}

/// A raw box header with a stated size, the type and no checks.
fn header(size: u32, tbox: &[u8; 4]) -> Vec<u8> {
    [&size.to_be_bytes()[..], tbox].concat()
}

/// The fixture `name`: its bytes and the offsets of the children we count.
pub fn build(name: &str) -> Built {
    let mak = || qt(b"\xa9mak", "ProbeMake");
    let tiff = tiff();
    match name {
        "heic-udta-xyz" => appended(&[counted(qt(b"\xa9xyz", XYZ))]),
        "heic-udta-mak" => appended(&[counted(mak())]),
        "heic-udta-day" => appended(&[counted(qt(b"\xa9day", "2020-01-02T03:04:05"))]),
        "heic-udta-too" => appended(&[counted(qt(b"\xa9too", "ProbeSoftware"))]),
        "heic-udta-at-xyz" => appended(&[counted(bx(b"@xyz", XYZ.as_bytes()))]),
        "heic-udta-cprt" => appended(&[counted(bx(
            b"cprt",
            &[&[0u8; 4][..], &[0x15, 0xC7], b"Probe Copyright\0"].concat(),
        ))]),
        "heic-udta-auth" => appended(&[counted(bx(
            b"auth",
            &[&[0u8; 4][..], &[0x15, 0xC7], b"Probe Author\0"].concat(),
        ))]),
        "heic-udta-xmp" => appended(&[counted(bx(b"XMP_", PACKET))]),
        "heic-udta-meta" => appended(&[counted(meta_ilst())]),
        "heic-udta-nested-udta" => appended(&[counted(bx(b"udta", &qt(b"\xa9xyz", XYZ)))]),
        "heic-udta-rmkn" => appended(&[counted(bx(b"RMKN", &tiff))]),
        "heic-udta-sigm" => appended(&[counted(bx(b"SIGM", &tiff))]),
        "heic-udta-mvtg" => appended(&[counted(bx(b"MVTG", &tiff))]),
        "heic-udta-free" => appended(&[counted(bx(b"free", b"hello"))]),
        "heic-udta-one-nul" => appended(&[counted(bx(b"abcd", &[0]))]),
        "heic-udta-uuid-xmp" => appended(&[uncounted(uuid_box(&XMP_UUID, PACKET))]),
        "heic-udta-uuid-c2pa" => appended(&[uncounted(uuid_box(
            &C2PA_UUID,
            &[&[0u8; 4][..], b"manifest\0", &[0; 8], &bx(b"jumb", &[])].concat(),
        ))]),
        "heic-udta-uuid-short" => appended(&[uncounted(bx(b"uuid", b"abcd"))]),
        "heic-udta-empty" => appended(&[]),
        "heic-udta-stray" => appended(&[uncounted(vec![0; 7])]),
        "heic-udta-xyz-empty" => appended(&[uncounted(bx(b"\xa9xyz", &[]))]),
        "heic-udta-mak-uuid-too" => appended(&[
            counted(mak()),
            uncounted(uuid_box(&C2PA_UUID, b"xx")),
            counted(qt(b"\xa9too", "SW")),
        ]),
        "heic-udta-dup-mak" => appended(&[counted(mak()), counted(qt(b"\xa9mak", "Second"))]),
        "heic-udta-two-udtas" => {
            let ftyp = sips_box_len(0);
            let (first, mut offsets) = udta_at(ftyp, &[counted(mak())]);
            let second_at = SIPS_BARE.len() + first.len();
            let (second, more) = udta_at(second_at, &[counted(qt(b"\xa9too", "SW"))]);
            offsets.extend(more);
            Built {
                bytes: [&before_meta(&first)[..], &second].concat(),
                offsets,
            }
        }
        "heic-udta-before-meta" => {
            let (udta, offsets) = udta_at(sips_box_len(0), &[counted(qt(b"\xa9xyz", XYZ))]);
            Built {
                bytes: before_meta(&udta),
                offsets,
            }
        }
        // A child whose size (4) is smaller than its header: the `udta` ends there.
        "heic-udta-bad-size" => appended(&[uncounted(header(4, b"abcd")), uncounted(mak())]),
        // A child that declares 200 bytes and has 4 present, after one that reads.
        "heic-udta-overrun" => appended(&[
            counted(mak()),
            uncounted([&header(200, b"\xa9xyz")[..], b"abcd"].concat()),
        ]),
        "heic-udta-largesize" => appended(&[counted(
            [
                &header(1, b"\xa9mak")[..],
                &(16u64 + 4 + 9).to_be_bytes(),
                &[0, 9, 0, 0],
                b"ProbeMake",
            ]
            .concat(),
        )]),
        // A `udta` that declares 500 bytes and holds one: it runs past the file.
        "heic-udta-past-eof" => {
            let bytes = [SIPS_BARE, &header(500, b"udta"), &mak()].concat();
            Built {
                bytes,
                offsets: Vec::new(),
            }
        }
        "heic-udta-mak-stray" => appended(&[counted(mak()), uncounted(vec![0; 3])]),
        "heic-udta-empty-abcd-then-mak" => appended(&[uncounted(bx(b"abcd", &[])), counted(mak())]),
        "heic-udta-empty-meta" => appended(&[uncounted(bx(b"meta", &[]))]),
        "heic-udta-xyz-zero-string" => appended(&[counted(bx(b"\xa9xyz", &[0; 4]))]),
        "heic-udta-xyz-two-bytes" => appended(&[counted(bx(b"\xa9xyz", b"ab"))]),
        "heic-udta-xyz-no-header" => appended(&[counted(bx(b"\xa9xyz", b"+40.0000-074.0000/"))]),
        "heic-udta-xyz-length-past" => appended(&[counted(bx(
            b"\xa9xyz",
            &[&[0u8, 50, 0, 0][..], b"+40-074/"].concat(),
        ))]),
        // A size-0 child runs to the end of the `udta`.
        "heic-udta-size0-child" => appended(&[
            counted(mak()),
            counted([&header(0, b"\xa9too")[..], b"ProbeSW"].concat()),
        ]),
        // A size-0 top-level `udta` runs to the end of the file.
        "heic-udta-size0" => {
            let at = SIPS_BARE.len();
            Built {
                bytes: [SIPS_BARE, &header(0, b"udta"), &mak()].concat(),
                offsets: vec![at + 8],
            }
        }
        "heic-udta-control-moov-rmkn" => Built {
            bytes: [SIPS_BARE, &bx(b"moov", &bx(b"udta", &bx(b"RMKN", &tiff)))].concat(),
            offsets: Vec::new(),
        },
        "heic-udta-control-moov-xmp" => Built {
            bytes: [SIPS_BARE, &bx(b"moov", &bx(b"udta", &bx(b"XMP_", PACKET)))].concat(),
            offsets: Vec::new(),
        },
        _ => panic!("no udta fixture named {name}"),
    }
}

/// The fixture's bytes.
pub fn fixture(name: &str) -> Vec<u8> {
    build(name).bytes
}

// ── the expectations ────────────────────────────────────────────────────────

/// How ExifTool's values and ours relate for a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    /// The two lists are equal.
    Agree,
    /// A recorded difference (D1 to D4 of the amendment): the lists differ.
    Difference(&'static str),
    /// A `udta` under a `moov`: ExifTool decodes it, and no top-level `udta`
    /// is counted.
    Control,
}

/// A box type list.
pub type Types = &'static [&'static [u8; 4]];

/// One row of the table, typed by hand from SPEC-070.
pub struct Row {
    /// The row's letters in the spec's table.
    pub id: &'static str,
    pub name: &'static str,
    /// The box types ExifTool prints a `[FLIR]` value for, in order.
    pub exiftool: Types,
    /// The box types we count, in order.
    pub ours: Types,
    pub relation: Relation,
    /// The one issue of ours that is not `UnreadMetadataBox`, if any.
    pub issue: Option<&'static str>,
}

const fn row(
    id: &'static str,
    name: &'static str,
    exiftool: Types,
    ours: Types,
    relation: Relation,
) -> Row {
    Row {
        id,
        name,
        exiftool,
        ours,
        relation,
        issue: None,
    }
}

/// `row`, with the issue of ours that is not `UnreadMetadataBox`.
const fn row_issue(
    id: &'static str,
    name: &'static str,
    exiftool: Types,
    ours: Types,
    issue: &'static str,
) -> Row {
    Row {
        id,
        name,
        exiftool,
        ours,
        relation: Relation::Agree,
        issue: Some(issue),
    }
}

use Relation::{Agree, Control, Difference};

/// The fixtures, in record order.
pub const FIXTURES: [Row; 40] = [
    row("A", "heic-udta-xyz", &[b"\xa9xyz"], &[b"\xa9xyz"], Agree),
    row("B", "heic-udta-mak", &[b"\xa9mak"], &[b"\xa9mak"], Agree),
    row("C", "heic-udta-day", &[b"\xa9day"], &[b"\xa9day"], Agree),
    row("D", "heic-udta-too", &[b"\xa9too"], &[b"\xa9too"], Agree),
    row("E", "heic-udta-at-xyz", &[b"@xyz"], &[b"@xyz"], Agree),
    row("F", "heic-udta-cprt", &[b"cprt"], &[b"cprt"], Agree),
    row("G", "heic-udta-auth", &[b"auth"], &[b"auth"], Agree),
    row("H", "heic-udta-xmp", &[b"XMP_"], &[b"XMP_"], Agree),
    row("I", "heic-udta-meta", &[b"meta"], &[b"meta"], Agree),
    row("J", "heic-udta-nested-udta", &[b"udta"], &[b"udta"], Agree),
    row("K", "heic-udta-rmkn", &[b"RMKN"], &[b"RMKN"], Agree),
    row("L", "heic-udta-sigm", &[b"SIGM"], &[b"SIGM"], Agree),
    row("M", "heic-udta-mvtg", &[b"MVTG"], &[b"MVTG"], Agree),
    row("N", "heic-udta-free", &[b"free"], &[b"free"], Agree),
    row("O", "heic-udta-one-nul", &[b"abcd"], &[b"abcd"], Agree),
    row("P", "heic-udta-uuid-xmp", &[], &[], Agree),
    row("Q", "heic-udta-uuid-c2pa", &[], &[], Agree),
    row("R", "heic-udta-uuid-short", &[], &[], Agree),
    row("S", "heic-udta-empty", &[], &[], Agree),
    row("T", "heic-udta-stray", &[], &[], Agree),
    row("U", "heic-udta-xyz-empty", &[], &[], Agree),
    row(
        "V",
        "heic-udta-mak-uuid-too",
        &[b"\xa9mak", b"\xa9too"],
        &[b"\xa9mak", b"\xa9too"],
        Agree,
    ),
    row(
        "W",
        "heic-udta-dup-mak",
        &[b"\xa9mak", b"\xa9mak"],
        &[b"\xa9mak", b"\xa9mak"],
        Agree,
    ),
    row(
        "X",
        "heic-udta-two-udtas",
        &[b"\xa9mak", b"\xa9too"],
        &[b"\xa9mak", b"\xa9too"],
        Agree,
    ),
    row(
        "Y",
        "heic-udta-before-meta",
        &[b"\xa9xyz"],
        &[b"\xa9xyz"],
        Agree,
    ),
    row_issue("Z", "heic-udta-bad-size", &[], &[], "BadBoxSize"),
    row_issue(
        "AA",
        "heic-udta-overrun",
        &[b"\xa9mak"],
        &[b"\xa9mak"],
        "Truncated",
    ),
    row(
        "AB",
        "heic-udta-largesize",
        &[b"\xa9mak"],
        &[b"\xa9mak"],
        Agree,
    ),
    row_issue("AC", "heic-udta-past-eof", &[], &[], "Truncated"),
    row(
        "AD",
        "heic-udta-mak-stray",
        &[b"\xa9mak"],
        &[b"\xa9mak"],
        Agree,
    ),
    row(
        "AE",
        "heic-udta-empty-abcd-then-mak",
        &[b"abcd", b"\xa9mak"],
        &[b"\xa9mak"],
        Difference("D1"),
    ),
    row(
        "AF",
        "heic-udta-empty-meta",
        &[b"meta"],
        &[],
        Difference("D1"),
    ),
    row(
        "AG",
        "heic-udta-xyz-zero-string",
        &[],
        &[b"\xa9xyz"],
        Difference("D2"),
    ),
    row(
        "AH",
        "heic-udta-xyz-two-bytes",
        &[],
        &[b"\xa9xyz"],
        Difference("D2"),
    ),
    row(
        "AI",
        "heic-udta-xyz-no-header",
        &[],
        &[b"\xa9xyz"],
        Difference("D2"),
    ),
    row(
        "AJ",
        "heic-udta-xyz-length-past",
        &[],
        &[b"\xa9xyz"],
        Difference("D2"),
    ),
    row(
        "AK",
        "heic-udta-size0-child",
        &[b"\xa9mak"],
        &[b"\xa9mak", b"\xa9too"],
        Difference("D3"),
    ),
    row(
        "AL",
        "heic-udta-size0",
        &[],
        &[b"\xa9mak"],
        Difference("D4"),
    ),
    row("AM", "heic-udta-control-moov-rmkn", &[], &[], Control),
    row("AN", "heic-udta-control-moov-xmp", &[], &[], Control),
];

/// The row named `name`.
pub fn row_of(name: &str) -> Option<&'static Row> {
    FIXTURES.iter().find(|r| r.name == name)
}

/// The `heic_boxes` seeds of SPEC-070, `(seed name, fixture name)`: rows A and V.
/// The writer (`examples/fuzz_seeds.rs`) writes them byte for byte as the fixtures.
pub const HEIC_SEEDS: [(&str, &str); 2] = [
    ("udta-xyz", "heic-udta-xyz"),
    ("udta-mak-uuid-too", "heic-udta-mak-uuid-too"),
];

/// The seeds of [`HEIC_SEEDS`] with their bytes.
pub fn heic_seeds() -> Vec<(String, Vec<u8>)> {
    HEIC_SEEDS
        .iter()
        .map(|(seed, fixture_name)| ((*seed).to_string(), fixture(fixture_name)))
        .collect()
}

// ── ours ────────────────────────────────────────────────────────────────────

/// What the reader says about a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ours {
    /// The `UnreadMetadataBox` issues' box types, in order.
    pub unread: Vec<[u8; 4]>,
    /// Their input offsets, in order.
    pub offsets: Vec<usize>,
    /// The names of the other issues, in order.
    pub other: Vec<String>,
    /// `unread_boxes()`.
    pub unread_boxes: usize,
    /// The located regions and Exif blocks.
    pub regions: usize,
    pub blocks: usize,
}

/// `heic::metadata::read_with` over `bytes`.
pub fn ours(bytes: &[u8]) -> Ours {
    use exif_core::heic::metadata::read_with;
    use exif_core::Error;
    let mut scratch = Vec::new();
    let m = read_with(bytes, &mut scratch).expect("a HEIC reads");
    let mut out = Ours {
        unread: Vec::new(),
        offsets: Vec::new(),
        other: Vec::new(),
        unread_boxes: m.unread_boxes(),
        regions: m.regions().len(),
        blocks: m.exif_blocks().len(),
    };
    for i in m.heic_issues() {
        match i.error() {
            Error::UnreadMetadataBox { box_type, offset } => {
                out.unread.push(*box_type);
                out.offsets.push(*offset);
            }
            e => {
                let dbg = format!("{e:?}");
                let name = dbg.split([' ', '{', '(']).next().unwrap_or_default();
                out.other.push(name.to_string());
            }
        }
    }
    out
}

// ── ExifTool's reading ──────────────────────────────────────────────────────

/// The selectors of the run.
const SELECTORS: [&str; 6] = [
    "-FLIR:all",
    "-EXIF:all",
    "-XMP:all",
    "-Composite:GPSLatitude",
    "-Composite:GPSLongitude",
    "-Warning",
];

fn run_args() -> Vec<String> {
    let mut args: Vec<String> = ["-a", "-G1", "-s", "-u"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    args.extend(SELECTORS.iter().map(|s| (*s).to_string()));
    args
}

/// The command line, for a record header (`<file>` stands for the path).
pub fn command_line() -> String {
    format!("exiftool {} <file>", run_args().join(" "))
}

/// What ExifTool prints for one file: its lines, decoded by `decode_lossless`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub lines: Vec<String>,
}

/// One printed line: `[Group]  Name : value`.
struct Line<'a> {
    group: &'a str,
    name: &'a str,
}

fn split_line(l: &str) -> Option<Line<'_>> {
    let rest = l.strip_prefix('[')?;
    let (group, rest) = rest.split_once(']')?;
    let (left, _) = rest.split_once(':')?;
    let name = left.split_whitespace().next()?;
    Some(Line { group, name })
}

impl Reading {
    /// The names of the `[FLIR]` lines, in order.
    pub fn flir_names(&self) -> Vec<&str> {
        self.lines
            .iter()
            .filter_map(|l| split_line(l))
            .filter(|l| l.group == "FLIR")
            .map(|l| l.name)
            .collect()
    }

    /// The values of the `Warning` lines.
    pub fn warnings(&self) -> Vec<&str> {
        self.lines
            .iter()
            .filter(|l| split_line(l).is_some_and(|p| p.name == "Warning"))
            .filter_map(|l| l.split_once(':').map(|(_, v)| v.trim()))
            .collect()
    }
}

/// U1: the box type a `[FLIR]` tag name stands for, or `None`. `UserData_abc` is
/// the bytes `A9 'a' 'b' 'c'`; `Unknown_<name>` is the name, each `x` followed by
/// two hex digits decoded to that byte, any other `x` itself (`x40xyz` is `@xyz`).
/// Exactly 4 bytes.
pub fn type_of_name(name: &str) -> Option<[u8; 4]> {
    let bytes: Vec<u8> = if let Some(s) = name.strip_prefix("UserData_") {
        let mut v = vec![0xA9];
        v.extend_from_slice(s.as_bytes());
        v
    } else if let Some(s) = name.strip_prefix("Unknown_") {
        let b = s.as_bytes();
        let mut v = Vec::new();
        let mut i = 0;
        while i < b.len() {
            // An `x` followed by two hex digits is that byte; any other `x`
            // (`x40xyz` is `@xyz`: the second `x` is followed by `yz`) is itself.
            let hex = (b[i] == b'x')
                .then(|| s.get(i + 1..i + 3))
                .flatten()
                .filter(|h| h.bytes().all(|c| c.is_ascii_hexdigit()));
            match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                Some(byte) => {
                    v.push(byte);
                    i += 3;
                }
                _ => {
                    v.push(b[i]);
                    i += 1;
                }
            }
        }
        v
    } else {
        return None;
    };
    <[u8; 4]>::try_from(bytes).ok()
}

/// ExifTool's `[FLIR]` values as box types, in order. `Err` is the first line
/// that maps to none (U1).
pub fn theirs(got: &Reading) -> Result<Vec<[u8; 4]>, String> {
    got.flir_names()
        .into_iter()
        .map(|n| type_of_name(n).ok_or_else(|| format!("the [FLIR] name {n:?}")))
        .collect()
}

/// Run ExifTool on the file at `path`. Success: the run exits 0 with empty
/// stderr, and a second run, `-s3 -FileTypeExtension`, names `heic` (a file
/// ExifTool reads as another type is an error, not an empty reading). Warnings
/// are on stdout, as `-Warning` is a requested tag. Any failure is an `Err`.
pub fn read_file(path: &std::path::Path) -> Result<Reading, String> {
    let out1 = tools::run_tool("exiftool", &run_args(), path).map_err(|e| e.to_string())?;
    let out2 = tools::run_tool(
        "exiftool",
        &["-s3".to_string(), "-FileTypeExtension".to_string()],
        path,
    )
    .map_err(|e| e.to_string())?;
    let got_type = tools::decode_lossless(&out2.stdout);
    if got_type.trim() != "heic" {
        return Err(format!(
            "{}: exiftool reads the file as extension {:?}, not \"heic\"",
            path.display(),
            got_type.trim()
        ));
    }
    for (run, out) in [(1, &out1), (2, &out2)] {
        if !out.status.success() || !out.stderr.is_empty() {
            return Err(format!(
                "{}: exiftool run {run} exited {} with stderr {:?}",
                path.display(),
                out.status,
                tools::decode_lossless(&out.stderr)
            ));
        }
    }
    let text = tools::decode_lossless(&out1.stdout);
    Ok(Reading {
        lines: text
            .lines()
            // An empty value prints as `Name :` plus a space; the record keeps no
            // trailing whitespace.
            .map(str::trim_end)
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect(),
    })
}

/// Write `bytes` to a temp file, read it, remove it.
fn read_bytes(name: &str, bytes: &[u8]) -> Result<Reading, String> {
    let path = tools::temp_file_with_ext(name, "heic", bytes)
        .map_err(|e| format!("{name}: temp file: {e}"))?;
    let reading = read_file(&path);
    let _ = std::fs::remove_file(&path);
    reading.map_err(|e| format!("{name}: {e}"))
}

// ── the record ──────────────────────────────────────────────────────────────

/// The committed record: a header, then one `## <fixture>` section per fixture
/// holding ExifTool's lines. Needs ExifTool and nothing else.
pub fn record_text(version: &str) -> Result<String, String> {
    let mut s = format!(
        "# command: {}\n# exiftool-version: {version}\n",
        command_line()
    );
    for row in &FIXTURES {
        let reading = read_bytes(row.name, &fixture(row.name))?;
        s.push_str(&format!("## {}\n", row.name));
        for l in &reading.lines {
            s.push_str(l);
            s.push('\n');
        }
    }
    Ok(s)
}

/// A parsed record: `(fixture name, reading)` in file order.
pub type Sections = Vec<(String, Reading)>;

pub fn parse_record(text: &str) -> Result<Sections, String> {
    let mut out: Sections = Vec::new();
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("## ") {
            out.push((name.to_string(), Reading { lines: Vec::new() }));
        } else if line.starts_with('#') || line.is_empty() {
            continue;
        } else {
            let (_, reading) = out
                .last_mut()
                .ok_or_else(|| format!("a reading line before any section: {line:?}"))?;
            reading.lines.push(line.to_string());
        }
    }
    Ok(out)
}

/// The path of the committed record.
pub fn record_path() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/oracle-fixtures/exiftool-heic-udta/records.txt")
}

// ── the judge ───────────────────────────────────────────────────────────────

fn show(types: &[[u8; 4]]) -> String {
    let names: Vec<String> = types
        .iter()
        // Each byte as the Latin-1 character it is: 0xA9 shows as `\u{A9}`.
        .map(|t| t.iter().map(|&b| char::from(b)).collect::<String>())
        .collect();
    format!("{names:?}")
}

fn show_row(types: Types) -> String {
    let owned: Vec<[u8; 4]> = types.iter().map(|t| **t).collect();
    show(&owned)
}

/// The groups a decoded tag is printed in: a control must show one.
fn is_decoded_group(group: &str) -> bool {
    matches!(group, "IFD0" | "GPS" | "Composite") || group.starts_with("XMP-")
}

/// The checks of one fixture, every failure naming the fixture and the check:
///
/// * U1: every `[FLIR]` name maps to a box type of 4 bytes;
/// * U2: for an `Agree` row, ExifTool's types, ours and the row's are equal; for
///   a `Difference` row, ExifTool's types equal the row's, ours equal the row's,
///   and the two differ;
/// * U3: nothing is decoded. For every row but a control, every line is a
///   `[FLIR]` line or a `Warning`; a control has no `[FLIR]` line and a line in
///   `[IFD0]`, `[GPS]`, `[Composite]` or `[XMP-*]`, so the command is not blind;
/// * U4: ExifTool has a `Warning` line if and only if ours has an issue that is
///   not `UnreadMetadataBox`, and that issue is the one the row names.
pub fn judge(row: &Row, ours: &Ours, got: &Reading) -> Result<(), String> {
    let mut bad: Vec<String> = Vec::new();
    let name = row.name;
    // U1
    let their_types = match theirs(got) {
        Ok(t) => t,
        Err(e) => {
            bad.push(format!("{name}: U1 names: cannot map {e}"));
            Vec::new()
        }
    };
    // U2
    let ours_types = &ours.unread;
    let want_theirs: Vec<[u8; 4]> = row.exiftool.iter().map(|t| **t).collect();
    let want_ours: Vec<[u8; 4]> = row.ours.iter().map(|t| **t).collect();
    if got.flir_names().iter().all(|n| type_of_name(n).is_some()) {
        if their_types != want_theirs {
            bad.push(format!(
                "{name}: U2 {} the ExifTool side moved: ExifTool prints {}, the row has {}",
                relation_name(row),
                show(&their_types),
                show_row(row.exiftool)
            ));
        }
        if *ours_types != want_ours {
            bad.push(format!(
                "{name}: U2 {} the ours side moved: ours {}, the row has {}",
                relation_name(row),
                show(ours_types),
                show_row(row.ours)
            ));
        }
        match row.relation {
            Relation::Agree | Relation::Control => {
                if their_types != *ours_types {
                    bad.push(format!(
                        "{name}: U2 {} the two sides disagree: ExifTool {}, ours {}",
                        relation_name(row),
                        show(&their_types),
                        show(ours_types)
                    ));
                }
            }
            Relation::Difference(d) => {
                if their_types == *ours_types {
                    bad.push(format!(
                        "{name}: U2 difference {d} closed: both sides are {}, a Difference row must still differ",
                        show(&their_types)
                    ));
                }
            }
        }
    }
    // U3
    let control = row.relation == Relation::Control;
    for l in &got.lines {
        let parsed = split_line(l);
        if control {
            if parsed.as_ref().is_some_and(|p| p.group == "FLIR") {
                bad.push(format!("{name}: U3 control: a [FLIR] line, {l:?}"));
            }
        } else {
            let allowed = parsed.as_ref().is_some_and(|p| {
                p.group == "FLIR" || (p.group == "ExifTool" && p.name == "Warning")
            });
            if !allowed {
                bad.push(format!(
                    "{name}: U3 decoded: a line that is neither [FLIR] nor a Warning, {l:?}"
                ));
            }
        }
    }
    if control
        && !got
            .lines
            .iter()
            .filter_map(|l| split_line(l))
            .any(|p| is_decoded_group(p.group))
    {
        bad.push(format!(
            "{name}: U3 blind control: no line in [IFD0], [GPS], [Composite] or [XMP-*], so the command shows no decoded tag"
        ));
    }
    // U4
    let warnings = got.warnings();
    if warnings.is_empty() != ours.other.is_empty() {
        bad.push(format!(
            "{name}: U4 warning: ExifTool's warnings {warnings:?} but ours has other issues {:?}",
            ours.other
        ));
    }
    let want_other: Vec<String> = row.issue.iter().map(|s| (*s).to_string()).collect();
    if ours.other != want_other {
        bad.push(format!(
            "{name}: U4 issue: ours has {:?}, the row names {want_other:?}",
            ours.other
        ));
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join("\n"))
    }
}

fn relation_name(row: &Row) -> String {
    match row.relation {
        Relation::Agree => "agree:".to_string(),
        Relation::Difference(d) => format!("difference {d}:"),
        Relation::Control => "control:".to_string(),
    }
}

/// Judge a whole record: every fixture has a section, with ours computed from
/// the fixture's bytes. All failures, one per line.
pub fn judge_record(text: &str) -> Result<(), String> {
    let sections = parse_record(text)?;
    let names: Vec<&str> = sections.iter().map(|(n, _)| n.as_str()).collect();
    let want: Vec<&str> = FIXTURES.iter().map(|r| r.name).collect();
    if names != want {
        return Err(format!("record sections {names:?}, want {want:?}"));
    }
    let mut bad: Vec<String> = Vec::new();
    for (row, (_, got)) in FIXTURES.iter().zip(&sections) {
        if let Err(e) = judge(row, &ours(&fixture(row.name)), got) {
            bad.push(e);
        }
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join("\n"))
    }
}
