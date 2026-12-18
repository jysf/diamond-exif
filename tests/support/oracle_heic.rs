//! HEIC fixtures for the ExifTool parity oracle (SPEC-062).
//!
//! Tier A: every byte is written here from ISO/IEC 14496-12 (boxes: a 4-byte
//! big-endian size, a four-character type, the body; full boxes carry a version
//! byte and three flag bytes; `ftyp`, `meta`, `hdlr`, `pitm`, `iinf` with `infe`
//! v2, `iloc` v0/v1/v2, `idat`, `mdat`) and ISO/IEC 23008-12 (the `Exif` item
//! with its 4-byte offset, `mime` items, `iprp` with `ipco` and `ipma`, `colr`
//! with the colour types `prof` and `rICC`). No code is shared with `src/`, with
//! `examples/fuzz_seeds.rs`, with `tests/support/heic_shapes.rs`, with
//! `tests/support/heic_item_shapes.rs` or with the fuzz models: the oracle must
//! not share a bug with the thing it checks. The TIFF blobs come from
//! `oracle_tiff` and the ICC profile and XMP packet bytes from `oracle_png`;
//! both are oracle-layer files, independent of `src/`.
//!
//! The real-encoder files are not built here: [`files`] reads the committed
//! `tests/fixtures/heic/*.heic` (`sips` + ExifTool, see its README), and the bytes
//! are the fixture.
//!
//! [`fixtures`] is a pure function of this file, of `oracle_tiff::fixtures()` and
//! of the committed files; it is the single named list used by the recorder, the
//! live tests and the replay tests. Names are normative (SPEC-062): `heic-<tiff
//! fixture name>` for the wrapped TIFFs, `heic-file-<stem>` for the real files and
//! the `heic-...` shape names below. What ExifTool and `exif-core` read from them
//! is measured, never assumed (`tests/oracle-fixtures/exiftool/heic-*.txt`).

#![allow(dead_code)]

use crate::oracle_png;
use crate::oracle_tiff as t;

/// A box: size, type, body.
fn bx(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut v = ((body.len() + 8) as u32).to_be_bytes().to_vec();
    v.extend_from_slice(kind);
    v.extend_from_slice(body);
    v
}

/// A full box: a version byte and 24 bits of flags before the body.
fn full(kind: &[u8; 4], version: u8, flags: u32, body: &[u8]) -> Vec<u8> {
    let mut b = vec![version];
    b.extend_from_slice(&flags.to_be_bytes()[1..]);
    b.extend_from_slice(body);
    bx(kind, &b)
}

/// Where the bytes of an item are, one extent per entry in a list of these.
#[derive(Clone, Debug)]
pub enum Piece {
    /// The next `n` bytes of the payload, placed in the data box.
    Data(usize),
    /// Every byte of the payload not yet placed.
    Rest,
    /// Every byte not yet placed, with an extent length that claims this many more.
    RestOver(u64),
    /// An extent of length 0 at the current position.
    Zero,
    /// An extent that starts far past the end of the file.
    PastEof(u64),
    /// This many bytes of filler in the data box that no extent covers.
    Gap(usize),
    /// The previous extent again.
    Again,
}

/// One item: its `infe` (twice for a duplicate ID), its bytes and its extents.
#[derive(Clone, Debug)]
pub struct Item {
    id: u32,
    kind: [u8; 4],
    content_type: Option<Vec<u8>>,
    encoding: Option<Vec<u8>>,
    /// A second `infe` with the same ID: item type and content type.
    dup: Option<([u8; 4], Option<Vec<u8>>)>,
    payload: Vec<u8>,
    pieces: Vec<Piece>,
    /// Stored in the `meta`'s `idat` (construction method 1).
    idat: bool,
}

impl Item {
    fn new(id: u32, kind: &[u8; 4], payload: Vec<u8>) -> Item {
        Item {
            id,
            kind: *kind,
            content_type: None,
            encoding: None,
            dup: None,
            payload,
            pieces: vec![Piece::Rest],
            idat: false,
        }
    }

    /// An `Exif` item: the 4-byte offset 0, then the TIFF.
    fn exif(id: u32, tiff: &[u8]) -> Item {
        Item::new(id, b"Exif", exif_payload(tiff))
    }

    /// An XMP item: type `mime`, content type `application/rdf+xml`.
    fn xmp(id: u32, packet: &[u8]) -> Item {
        let mut i = Item::new(id, b"mime", packet.to_vec());
        i.content_type = Some(b"application/rdf+xml".to_vec());
        i
    }

    fn with_pieces(mut self, pieces: &[Piece]) -> Item {
        self.pieces = pieces.to_vec();
        self
    }

    fn in_idat(mut self) -> Item {
        self.idat = true;
        self
    }
}

/// The primary item: an `hvc1` item with 16 bytes of stand-in payload.
fn hvc1() -> Item {
    Item::new(1, b"hvc1", (1..=16u8).collect())
}

/// How the `meta` is laid out.
#[derive(Clone, Debug)]
struct Cfg {
    brand: [u8; 4],
    iloc_version: u8,
    offset_size: usize,
    length_size: usize,
    base_size: usize,
    /// Subtracted from every method-0 offset and stored as the base offset.
    base: u64,
    /// The `colr` bodies: a colour type and the profile, all of one `ipco`.
    colr: Vec<Vec<u8>>,
    /// A first `meta` that holds only the `hvc1` item, before the real one.
    leading_meta: bool,
    /// Boxes between the `ftyp` and the `meta` (SPEC-067: a `moov`, a `uuid`).
    before_meta: Vec<u8>,
    /// Boxes between the `meta` and the `mdat` (a top-level `uuid`, a `moov`).
    after_meta: Vec<u8>,
    /// The length of a decoy `idat` before the one that holds the items (two
    /// `idat` boxes in the `meta`); 0 is none.
    idat_decoy: usize,
    /// Boxes appended inside the `meta`, after `iprp` (a `keys` and an `ilst`).
    meta_extra: Vec<u8>,
}

impl Cfg {
    fn new() -> Cfg {
        Cfg {
            brand: *b"heic",
            iloc_version: 1,
            offset_size: 4,
            length_size: 4,
            base_size: 0,
            base: 0,
            colr: Vec::new(),
            leading_meta: false,
            before_meta: Vec::new(),
            after_meta: Vec::new(),
            idat_decoy: 0,
            meta_extra: Vec::new(),
        }
    }
}

fn be(value: u64, size: usize) -> Vec<u8> {
    let all = value.to_be_bytes();
    all.get(8usize.saturating_sub(size)..)
        .unwrap_or_default()
        .to_vec()
}

/// An `infe` of version 2: ID, protection 0, type, an empty name, then for a
/// `mime` item its content type and, if any, its content encoding.
fn infe(id: u32, kind: &[u8; 4], content_type: Option<&[u8]>, encoding: Option<&[u8]>) -> Vec<u8> {
    let mut b = (id as u16).to_be_bytes().to_vec();
    b.extend_from_slice(&[0, 0]);
    b.extend_from_slice(kind);
    b.push(0);
    if kind == b"mime" {
        b.extend_from_slice(content_type.unwrap_or_default());
        b.push(0);
        if let Some(e) = encoding {
            b.extend_from_slice(e);
            b.push(0);
        }
    }
    full(b"infe", 2, 0, &b)
}

/// The extents of one item, relative to the start of its data box, and the bytes
/// it adds to that box.
struct Placed {
    extents: Vec<(u64, u64)>,
}

fn place(item: &Item, data: &mut Vec<u8>) -> Placed {
    let mut at = 0usize;
    let mut extents: Vec<(u64, u64)> = Vec::new();
    for p in &item.pieces {
        match p {
            Piece::Data(n) => {
                let end = (at + n).min(item.payload.len());
                extents.push((data.len() as u64, (end - at) as u64));
                data.extend_from_slice(&item.payload[at..end]);
                at = end;
            }
            Piece::Rest | Piece::RestOver(_) => {
                let over = if let Piece::RestOver(o) = p { *o } else { 0 };
                let n = item.payload.len() - at;
                extents.push((data.len() as u64, n as u64 + over));
                data.extend_from_slice(&item.payload[at..]);
                at = item.payload.len();
            }
            Piece::Zero => extents.push((data.len() as u64, 0)),
            Piece::PastEof(len) => extents.push((1_000_000, *len)),
            Piece::Gap(n) => data.extend(std::iter::repeat_n(0xEE, *n)),
            Piece::Again => {
                let last = *extents.last().expect("an extent to repeat");
                extents.push(last);
            }
        }
    }
    Placed { extents }
}

/// A HEIC file: `ftyp`, `meta` (`hdlr`, `pitm` 1, `iinf`, `iloc`, `idat` when an
/// item is stored there, `iprp` when there is a `colr`), any boxes of
/// `cfg.after_meta`, and `mdat`.
fn build(cfg: &Cfg, items: &[Item]) -> Vec<u8> {
    let ftyp = bx(
        b"ftyp",
        &[&cfg.brand[..], &[0, 0, 0, 0], b"mif1", &cfg.brand[..]].concat(),
    );
    let mut mdat: Vec<u8> = Vec::new();
    let mut idat: Vec<u8> = Vec::new();
    let placed: Vec<Placed> = items
        .iter()
        .map(|i| place(i, if i.idat { &mut idat } else { &mut mdat }))
        .collect();

    let hdlr = full(
        b"hdlr",
        0,
        0,
        &[&[0u8; 4][..], b"pict", &[0u8; 13]].concat(),
    );
    let pitm = full(b"pitm", 0, 0, &1u16.to_be_bytes());
    let mut entries: Vec<Vec<u8>> = Vec::new();
    for i in items {
        entries.push(infe(
            i.id,
            &i.kind,
            i.content_type.as_deref(),
            i.encoding.as_deref(),
        ));
        if let Some((kind, ct)) = &i.dup {
            entries.push(infe(i.id, kind, ct.as_deref(), None));
        }
    }
    let mut iinf_body = (entries.len() as u16).to_be_bytes().to_vec();
    for e in &entries {
        iinf_body.extend_from_slice(e);
    }
    let iinf = full(b"iinf", 0, 0, &iinf_body);

    let iloc = |mdat_start: u64| -> Vec<u8> {
        let v = cfg.iloc_version;
        let mut b = vec![
            ((cfg.offset_size << 4) | cfg.length_size) as u8,
            (cfg.base_size << 4) as u8,
        ];
        if v == 2 {
            b.extend_from_slice(&(items.len() as u32).to_be_bytes());
        } else {
            b.extend_from_slice(&(items.len() as u16).to_be_bytes());
        }
        for (i, p) in items.iter().zip(&placed) {
            if v == 2 {
                b.extend_from_slice(&i.id.to_be_bytes());
            } else {
                b.extend_from_slice(&(i.id as u16).to_be_bytes());
            }
            if v >= 1 {
                b.extend_from_slice(&u16::from(i.idat).to_be_bytes());
            }
            b.extend_from_slice(&[0, 0]);
            let base = if i.idat { 0 } else { cfg.base };
            b.extend_from_slice(&be(base, cfg.base_size));
            b.extend_from_slice(&(p.extents.len() as u16).to_be_bytes());
            for (off, len) in &p.extents {
                let start = if i.idat { *off } else { off + mdat_start };
                let abs = start.saturating_sub(base);
                b.extend_from_slice(&be(abs, cfg.offset_size));
                b.extend_from_slice(&be(*len, cfg.length_size));
            }
        }
        full(b"iloc", v, 0, &b)
    };
    let iprp = if cfg.colr.is_empty() {
        Vec::new()
    } else {
        let ipco: Vec<u8> = cfg.colr.iter().flat_map(|c| bx(b"colr", c)).collect();
        // One association entry: item 1, every property, each marked essential.
        let mut ipma = 1u32.to_be_bytes().to_vec();
        ipma.extend_from_slice(&1u16.to_be_bytes());
        ipma.push(cfg.colr.len() as u8);
        ipma.extend((1..=cfg.colr.len() as u8).map(|n| 0x80 | n));
        bx(
            b"iprp",
            &[bx(b"ipco", &ipco), full(b"ipma", 0, 0, &ipma)].concat(),
        )
    };
    let idat_box = if idat.is_empty() {
        Vec::new()
    } else if cfg.idat_decoy > 0 {
        [bx(b"idat", &vec![0xEE; cfg.idat_decoy]), bx(b"idat", &idat)].concat()
    } else {
        bx(b"idat", &idat)
    };
    let meta = |mdat_start: u64| {
        full(
            b"meta",
            0,
            0,
            &[
                &hdlr[..],
                &pitm,
                &iinf,
                &iloc(mdat_start),
                &idat_box,
                &iprp,
                &cfg.meta_extra,
            ]
            .concat(),
        )
    };
    // The field widths are fixed, so the `meta` has the same length whatever the
    // offsets are: size it with a dummy start, then write the real one.
    let leading = if cfg.leading_meta {
        let one = infe(1, b"hvc1", None, None);
        let mut iinf_body = 1u16.to_be_bytes().to_vec();
        iinf_body.extend_from_slice(&one);
        full(
            b"meta",
            0,
            0,
            &[&hdlr[..], &pitm, &full(b"iinf", 0, 0, &iinf_body)].concat(),
        )
    } else {
        Vec::new()
    };
    let start = (ftyp.len()
        + cfg.before_meta.len()
        + leading.len()
        + meta(0).len()
        + cfg.after_meta.len()
        + 8) as u64;
    let meta = meta(start);
    [
        ftyp,
        cfg.before_meta.clone(),
        leading,
        meta,
        cfg.after_meta.clone(),
        bx(b"mdat", &mdat),
    ]
    .concat()
}

fn exif_payload(tiff: &[u8]) -> Vec<u8> {
    [&[0u8; 4][..], tiff].concat()
}

/// A tiny TIFF whose IFD0 holds the given ASCII `(tag, text)` entries.
fn tiff_of(entries: &[(u16, &str)]) -> Vec<u8> {
    let ents: Vec<t::Ent> = entries
        .iter()
        .map(|(tag, text)| t::ascii(*tag, &[text.as_bytes(), b"\0"].concat()))
        .collect();
    t::assemble(false, &[t::ifd(ents)])
}

/// A decoy block: Make `AlphaCam` and Model `OnlyInA`.
fn tiff_decoy() -> Vec<u8> {
    tiff_of(&[(t::T_MAKE, "AlphaCam"), (t::T_MODEL, "OnlyInA")])
}

/// A block that carries only GPS: IFD0 holds just the GPS pointer.
fn tiff_gps_only() -> Vec<u8> {
    t::assemble(
        false,
        &[
            t::ifd(vec![t::ptr(t::T_GPS_IFD, 1)]),
            t::ifd(vec![
                t::ascii(t::T_GPS_LAT_REF, b"N\0"),
                t::rational(false, t::T_GPS_LAT, &[(37, 1), (25, 1), (3075, 100)]),
                t::ascii(t::T_GPS_LON_REF, b"E\0"),
                t::rational(false, t::T_GPS_LON, &[(122, 1), (5, 1), (4890, 100)]),
            ]),
        ],
    )
}

/// T1: an IFD0 of three inline entries whose table ends where the data ends, with
/// no 4-byte next-IFD pointer after it.
fn tiff_without_next_pointer() -> Vec<u8> {
    let mut v = b"II*\0".to_vec();
    v.extend_from_slice(&8u32.to_le_bytes());
    v.extend_from_slice(&3u16.to_le_bytes());
    // Make, ASCII, 4 bytes inline.
    v.extend_from_slice(&271u16.to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&4u32.to_le_bytes());
    v.extend_from_slice(b"Dia\0");
    // Model, ASCII, 4 bytes inline.
    v.extend_from_slice(&272u16.to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&4u32.to_le_bytes());
    v.extend_from_slice(b"M1\0\0");
    // Orientation, SHORT 6.
    v.extend_from_slice(&274u16.to_le_bytes());
    v.extend_from_slice(&3u16.to_le_bytes());
    v.extend_from_slice(&1u32.to_le_bytes());
    v.extend_from_slice(&[6, 0, 0, 0]);
    v
}

/// The UUID of an XMP packet in a top-level `uuid` box (the XMP specification,
/// part 3: BE7ACFCB-97A9-42E8-9C71-999491E3AFAC).
const XMP_UUID: [u8; 16] = [
    0xBE, 0x7A, 0xCF, 0xCB, 0x97, 0xA9, 0x42, 0xE8, 0x9C, 0x71, 0x99, 0x94, 0x91, 0xE3, 0xAF, 0xAC,
];

/// The UUID of Canon's `CMT1` to `CMT4` container (ExifTool's QuickTime table):
/// 85C0B687-820F-11E0-8111-F4CE462B6A48.
const CANON_UUID: [u8; 16] = [
    0x85, 0xC0, 0xB6, 0x87, 0x82, 0x0F, 0x11, 0xE0, 0x81, 0x11, 0xF4, 0xCE, 0x46, 0x2B, 0x6A, 0x48,
];

/// The UUID of the SphericalVideoXML packet in a `uuid` box:
/// FFCC8263-F855-4A93-8814-587A02521FDD.
const SPHERICAL_UUID: [u8; 16] = [
    0xFF, 0xCC, 0x82, 0x63, 0xF8, 0x55, 0x4A, 0x93, 0x88, 0x14, 0x58, 0x7A, 0x02, 0x52, 0x1F, 0xDD,
];

fn packet() -> Vec<u8> {
    oracle_png::xmp_packet()
}

fn profile() -> Vec<u8> {
    oracle_png::icc_profile()
}

/// A `colr` body: the colour type, then the profile.
fn colr(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    [&kind[..], data].concat()
}

/// A file with one `Exif` item (ID 2) holding `payload`, after the `hvc1`.
fn one_exif(payload: Vec<u8>) -> Vec<u8> {
    build(&Cfg::new(), &[hvc1(), Item::new(2, b"Exif", payload)])
}

/// A file with just an ICC profile (`colr`, type `prof`) and nothing else.
fn with_colr(colrs: Vec<Vec<u8>>) -> Vec<u8> {
    let mut cfg = Cfg::new();
    cfg.colr = colrs;
    build(&cfg, &[hvc1()])
}

/// The shape for difference 10: one `Exif` item whose only extent is listed twice,
/// so its join needs more bytes than the file has. The TIFF is padded (a TIFF
/// reader ignores trailing bytes) until twice the item is longer than the file.
fn exif_extent_twice() -> Vec<u8> {
    let mut tiff = t::tiff_full(1);
    loop {
        let item = Item::exif(2, &tiff).with_pieces(&[Piece::Rest, Piece::Again]);
        let file = build(&Cfg::new(), &[hvc1(), item]);
        if 2 * (tiff.len() + 4) > file.len() {
            return file;
        }
        tiff.extend_from_slice(&[0u8; 32]);
    }
}

/// Every shape, as `(name without the heic- prefix, bytes)`, from one table.
pub fn shapes() -> Vec<(String, Vec<u8>)> {
    let x = t::tiff_full(1);
    let y = t::tiff_full(2);
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    let mut add = |name: &str, bytes: Vec<u8>| out.push((name.to_string(), bytes));
    let exif_file = |items: Vec<Item>| {
        let mut all = vec![hvc1()];
        all.extend(items);
        build(&Cfg::new(), &all)
    };

    // The Exif item header (H1 to H5).
    add("exif-basic", exif_file(vec![Item::exif(2, &x)]));
    add(
        "exif-camera-prefix",
        one_exif([&6u32.to_be_bytes()[..], b"Exif\0\0", &x].concat()),
    );
    add(
        "exif-offset-4",
        one_exif([&4u32.to_be_bytes()[..], &[0u8; 4], &x].concat()),
    );
    add(
        "exif-prefix-plus-junk",
        one_exif([&6u32.to_be_bytes()[..], b"Exif\0\0", &[0u8; 4], &x].concat()),
    );
    add(
        "exif-offset-past-item",
        one_exif([&4000u32.to_be_bytes()[..], &x].concat()),
    );
    add("exif-no-offset", one_exif(x.clone()));

    // Several Exif items (M1 to M3).
    add(
        "two-exif-ab",
        exif_file(vec![Item::exif(2, &x), Item::exif(3, &y)]),
    );
    add(
        "two-exif-ba",
        exif_file(vec![Item::exif(2, &y), Item::exif(3, &x)]),
    );
    // Listed with ID 3 first: ID order puts B (ID 2) first and A last.
    add(
        "two-exif-ids-out-of-order",
        exif_file(vec![Item::exif(3, &x), Item::exif(2, &y)]),
    );

    // Where the item is.
    let cut = (x.len() + 4) / 2;
    add(
        "exif-split-two-extents",
        exif_file(vec![Item::exif(2, &x).with_pieces(&[
            Piece::Data(cut),
            Piece::Gap(3),
            Piece::Rest,
        ])]),
    );
    add("exif-in-idat", exif_file(vec![Item::exif(2, &x).in_idat()]));
    add(
        "xmp-in-idat",
        exif_file(vec![Item::xmp(2, &packet()).in_idat()]),
    );
    for (name, version) in [("exif-iloc-v0", 0u8), ("exif-iloc-v2", 2)] {
        let mut cfg = Cfg::new();
        cfg.iloc_version = version;
        add(name, build(&cfg, &[hvc1(), Item::exif(2, &x)]));
    }
    let mut cfg = Cfg::new();
    cfg.iloc_version = 1;
    cfg.base_size = 4;
    cfg.base = 4;
    add(
        "exif-base-offset-4",
        build(&cfg, &[hvc1(), Item::exif(2, &x)]),
    );

    // XMP.
    add("xmp-basic", exif_file(vec![Item::xmp(2, &packet())]));
    let mut deflated = Item::xmp(2, &oracle_png::zlib_stored(&packet()));
    deflated.encoding = Some(b"deflate".to_vec());
    add("xmp-deflate", exif_file(vec![deflated]));
    add(
        "xmp-past-eof",
        exif_file(vec![
            Item::xmp(2, &packet()).with_pieces(&[Piece::RestOver(200)])
        ]),
    );
    let whole = exif_file(vec![Item::xmp(2, &packet())]);
    // The packet is the last thing in the file: cut so 40 bytes of it remain.
    let keep = whole.len() - packet().len() + 40;
    add("xmp-cut-to-40", whole[..keep].to_vec());
    add(
        "xmp-garbage",
        exif_file(vec![Item::xmp(2, b"not xml at all, just bytes")]),
    );

    // ICC (C1, C2).
    let p = profile();
    add("icc-valid", with_colr(vec![colr(b"prof", &p)]));
    add("icc-rICC", with_colr(vec![colr(b"rICC", &p)]));
    add(
        "icc-two-profiles",
        with_colr(vec![colr(b"prof", &p), colr(b"prof", &p)]),
    );
    add("icc-junk", with_colr(vec![colr(b"prof", &[1u8; 200])]));
    add("icc-stub-132", with_colr(vec![colr(b"prof", &[0u8; 132])]));
    add("icc-header-only", with_colr(vec![colr(b"prof", &p[..128])]));

    // Together, and an empty item.
    let mut cfg = Cfg::new();
    cfg.colr = vec![colr(b"prof", &p)];
    add(
        "exif-xmp-icc",
        build(&cfg, &[hvc1(), Item::exif(2, &x), Item::xmp(3, &packet())]),
    );
    add(
        "exif-empty-item",
        exif_file(vec![Item::exif(2, &x).with_pieces(&[Piece::Zero])]),
    );

    // The recorded differences of DEC-026, each with all 20 selectors set.
    // Difference 1: one ID with two `infe`, an `Exif` and an XMP `mime`.
    for (name, exif_first) in [
        ("dup-infe-exif-then-mime", true),
        ("dup-infe-mime-then-exif", false),
    ] {
        let mut item = Item::exif(2, &x);
        let mime = (*b"mime", Some(b"application/rdf+xml".to_vec()));
        if exif_first {
            item.dup = Some(mime);
        } else {
            item.kind = *b"mime";
            item.content_type = Some(b"application/rdf+xml".to_vec());
            item.dup = Some((*b"Exif", None));
        }
        add(name, exif_file(vec![item]));
    }
    // Difference 7: an empty extent first, and between two end-to-end extents.
    add(
        "exif-zero-extent-first",
        exif_file(vec![
            Item::exif(2, &x).with_pieces(&[Piece::Zero, Piece::Rest])
        ]),
    );
    add(
        "exif-zero-extent-between",
        exif_file(vec![Item::exif(2, &x).with_pieces(&[
            Piece::Data(cut),
            Piece::Zero,
            Piece::Rest,
        ])]),
    );
    // Difference 8: the first extent starts past the end of the file.
    add(
        "exif-first-extent-past-eof",
        exif_file(vec![
            Item::exif(2, &x).with_pieces(&[Piece::PastEof(16), Piece::Rest])
        ]),
    );
    // Difference 9: sixteen blocks that parse, then a 17th that only has GPS.
    let mut many: Vec<Item> = (0..16).map(|i| Item::exif(2 + i, &tiff_decoy())).collect();
    many.push(Item::exif(18, &tiff_gps_only()));
    add("exif-17-items-gps-last", exif_file(many));
    // Difference 10: an extent listed twice over more than half the file.
    add("exif-extent-twice", exif_extent_twice());

    // SPEC-066's shape (T1).
    add(
        "ifd0-without-next-pointer",
        one_exif(exif_payload(&tiff_without_next_pointer())),
    );

    // The Exif item is in the second `meta` of the file.
    let mut cfg = Cfg::new();
    cfg.leading_meta = true;
    add(
        "exif-in-second-meta",
        build(&cfg, &[hvc1(), Item::exif(2, &x)]),
    );
    // Empty regions: an XMP item and a `colr` profile with no bytes.
    add(
        "xmp-empty-item",
        exif_file(vec![Item::xmp(2, &[]).with_pieces(&[Piece::Zero])]),
    );
    add("icc-empty", with_colr(vec![colr(b"prof", &[])]));

    // The warning table's other rows: a cut `meta`, and a brand that is not `heic`.
    let basic = exif_file(vec![Item::exif(2, &x)]);
    let meta_at = basic.windows(4).position(|w| w == b"meta").unwrap_or(0);
    add("meta-truncated", basic[..meta_at + 60].to_vec());
    let mut cfg = Cfg::new();
    cfg.brand = *b"avif";
    add("brand-avif", build(&cfg, &[hvc1(), Item::exif(2, &x)]));

    // XMP outside the items (SPEC-067 locates these; SPEC-062 pins that we do not):
    // a top-level `uuid` box with the XMP UUID, `moov`/`udta`/`XMP_` and
    // `moov`/`trak`/`udta`/`XMP_`, each after the `meta` and each holding the packet
    // with `xmp:CreatorTool`.
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(b"uuid", &[&XMP_UUID[..], &packet()].concat());
    add("uuid-xmp", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(b"moov", &bx(b"udta", &bx(b"XMP_", &packet())));
    add("moov-udta-xmp", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(b"moov", &bx(b"trak", &bx(b"udta", &bx(b"XMP_", &packet()))));
    add("moov-trak-udta-xmp", build(&cfg, &[hvc1()]));

    // QuickTime GPS outside the items (SPEC-067 locates these; SPEC-062 pins that
    // we do not): `moov`/`udta`/`©xyz`, and the same atom inside
    // `moov`/`udta`/`meta`/`ilst`. ExifTool 13.55 reads both as
    // `UserData:GPSCoordinates` and fills `Composite:GPSLatitude` and
    // `GPSLongitude`. The ISO 6709 string is the one the verifier measured.
    let iso6709: &[u8] = b"+37.4175-122.1000/";
    let mut atom = (iso6709.len() as u16).to_be_bytes().to_vec();
    atom.extend_from_slice(&0x15c7u16.to_be_bytes());
    atom.extend_from_slice(iso6709);
    let xyz = bx(b"\xa9xyz", &atom);
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(b"moov", &bx(b"udta", &xyz));
    add("moov-udta-gps-coordinates", build(&cfg, &[hvc1()]));
    // The `ilst` form: a `data` box (type 1 UTF-8, locale 0) under the atom, in a
    // `meta` with an `mdir` handler.
    let mut data = 1u32.to_be_bytes().to_vec();
    data.extend_from_slice(&0u32.to_be_bytes());
    data.extend_from_slice(iso6709);
    let mut mdir = vec![0u8; 4];
    mdir.extend_from_slice(b"mdir");
    mdir.extend_from_slice(&[0u8; 13]);
    let ilst_meta = full(
        b"meta",
        0,
        0,
        &[
            full(b"hdlr", 0, 0, &mdir),
            bx(b"ilst", &bx(b"\xa9xyz", &bx(b"data", &data))),
        ]
        .concat(),
    );
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(b"moov", &bx(b"udta", &ilst_meta));
    add(
        "moov-udta-meta-ilst-gps-coordinates",
        build(&cfg, &[hvc1()]),
    );

    // Two `idat` boxes, the items in the second. `iloc` v2 (ExifTool warns and
    // prints no ExifIFD selector, we read all 20) and its v1 control (they agree).
    // The decoy is 17 bytes because ExifTool's warning depends on the layout: a
    // sweep of the decoy length (5 to 39) on `tiff_full(1)`, whose ExifIFD is at
    // TIFF offset 230, warned only at 17, and a sweep of the ExifIFD pointer at a
    // decoy of 5 only at 218 (and 8, IFD0 itself, and 376); 17 + 213 = 230.
    // Version 1 warns too, at a 23-byte first `idat` (the 6-byte gap is how much
    // longer version 2's `iloc` is): the trigger is the layout, not the version.
    for (name, version, decoy) in [
        ("exif-iloc-v2-idat-two-boxes", 2u8, 17),
        ("exif-iloc-v1-idat-two-boxes", 1, 17),
        ("exif-iloc-v1-idat-two-boxes-23", 1, 23),
    ] {
        let mut cfg = Cfg::new();
        cfg.iloc_version = version;
        cfg.idat_decoy = decoy;
        add(name, build(&cfg, &[hvc1(), Item::exif(2, &x).in_idat()]));
    }

    // The families of places outside the items that ExifTool 13.55 reads in a file
    // it calls HEIC (verify round 3, HANDOFF-178): one pinned shape per family,
    // SPEC-067 reads them all. Each is a valid HEIC (an `hvc1` item) plus the one
    // extra box, so the 20 selectors, the GPS pair or `CreatorTool` can only come
    // from that box.
    let canon_cmt1 = |tiff: &[u8]| bx(b"uuid", &[&CANON_UUID[..], &bx(b"CMT1", tiff)].concat());
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(b"moov", &canon_cmt1(&x));
    add("moov-uuid-canon-cmt1", build(&cfg, &[hvc1()]));
    // The same, beside a real Exif item whose values all differ.
    add(
        "moov-uuid-canon-cmt1-beside-exif-item",
        build(&cfg, &[hvc1(), Item::exif(2, &y)]),
    );
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(b"moov", &bx(b"udta", &bx(b"RMKN", &x)));
    add("moov-udta-rmkn", build(&cfg, &[hvc1()]));

    // QuickTime GPS: the ISO 6709 string in a `keys`/`ilst` pair inside the
    // HEIC's own `meta`, in a plain `moov/meta` with `ilst/©xyz`, in `moov/udta/@xyz`
    // and as a 3GPP `loci` box.
    let key = b"com.apple.quicktime.location.ISO6709";
    let mut keys_body = 1u32.to_be_bytes().to_vec();
    keys_body.extend_from_slice(&((key.len() + 8) as u32).to_be_bytes());
    keys_body.extend_from_slice(b"mdta");
    keys_body.extend_from_slice(key);
    let keys = full(b"keys", 0, 0, &keys_body);
    let ilst = bx(b"ilst", &bx(&1u32.to_be_bytes(), &bx(b"data", &data)));
    let mut cfg = Cfg::new();
    cfg.meta_extra = [keys, ilst].concat();
    add("meta-keys-location-iso6709", build(&cfg, &[hvc1()]));
    let mut plain_meta_body = full(
        b"hdlr",
        0,
        0,
        &[&[0u8; 4][..], b"mdir", b"appl", &[0u8; 9]].concat(),
    );
    plain_meta_body.extend_from_slice(&bx(b"ilst", &bx(b"\xa9xyz", &bx(b"data", &data))));
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(b"moov", &bx(b"meta", &plain_meta_body));
    add("moov-meta-ilst-xyz", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(b"moov", &bx(b"udta", &bx(b"@xyz", &atom)));
    add("moov-udta-at-xyz", build(&cfg, &[hvc1()]));
    // `loci`: language, name, role, longitude, latitude, altitude (16.16 fixed),
    // body and notes.
    let mut loci = 0x15c7u16.to_be_bytes().to_vec();
    loci.extend_from_slice(b"Somewhere\0\0");
    for v in [-122.1f64, 37.4175, 0.0] {
        loci.extend_from_slice(&((v * 65536.0) as i32).to_be_bytes());
    }
    loci.extend_from_slice(b"Earth\0note\0");
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(b"moov", &bx(b"udta", &full(b"loci", 0, 0, &loci)));
    add("moov-udta-loci", build(&cfg, &[hvc1()]));

    // XMP in a `uuid` of a `trak` (the SphericalVideoXML UUID).
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(
        b"moov",
        &bx(
            b"trak",
            &bx(b"uuid", &[&SPHERICAL_UUID[..], &packet()].concat()),
        ),
    );
    add("moov-trak-uuid-spherical-xmp", build(&cfg, &[hvc1()]));

    // SPEC-067: metadata outside the items, every shape of the design's measured
    // table (ExifTool 13.55). Each is a valid HEIC (an `hvc1` item, plus an Exif
    // or XMP item where the shape needs one) with the boxes named.
    let alt_packet = |tool: &str| {
        let p = packet();
        let at = p
            .windows(11)
            .position(|w| w == b"DiamondTool")
            .expect("the packet names its tool");
        [&p[..at], tool.as_bytes(), &p[at + 11..]].concat()
    };
    let canon_of = |kids: &[(&[u8; 4], Vec<u8>)]| {
        let body: Vec<Vec<u8>> = kids.iter().map(|(ty, p)| bx(ty, p)).collect();
        bx(b"uuid", &[&CANON_UUID[..], &body.concat()].concat())
    };
    let exif_root = t::assemble(
        false,
        &[t::ifd(vec![
            t::rational(false, t::T_F_NUMBER, &[(28, 10)]),
            t::short(false, t::T_ISO, 400),
            t::ascii(t::T_DATE_TIME_ORIGINAL, b"2031:01:02 03:04:05\0"),
        ])],
    );
    let gps_root = t::assemble(
        false,
        &[t::ifd(vec![
            t::ascii(t::T_GPS_LAT_REF, b"N\0"),
            t::rational(false, t::T_GPS_LAT, &[(11, 1), (22, 1), (33, 1)]),
            t::ascii(t::T_GPS_LON_REF, b"W\0"),
            t::rational(false, t::T_GPS_LON, &[(44, 1), (55, 1), (0, 1)]),
        ])],
    );
    let moov_of = |kids: &[Vec<u8>]| bx(b"moov", &kids.concat());
    let udta_of = |kids: &[Vec<u8>]| bx(b"udta", &kids.concat());
    // D1: Canon `CMT2` (a TIFF whose root IFD holds ExifIFD tags), `CMT4` (GPS
    // tags), and all three with a full `CMT1`.
    let mut cfg = Cfg::new();
    cfg.after_meta = moov_of(&[canon_of(&[(b"CMT2", exif_root.clone())])]);
    add("canon-cmt2-only", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = moov_of(&[canon_of(&[(b"CMT4", gps_root.clone())])]);
    add("canon-cmt4-only", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = moov_of(&[canon_of(&[
        (b"CMT1", x.clone()),
        (b"CMT2", exif_root.clone()),
        (b"CMT4", gps_root.clone()),
    ])]);
    add("canon-cmt1-cmt2-cmt4", build(&cfg, &[hvc1()]));
    // E1 to E4: an Exif item (all 20 values `tiff_full(2)`) and an outside TIFF
    // (`tiff_full(1)`), the outside `moov` after the `meta` and before it.
    let item = || Item::exif(2, &y);
    let cmt1_moov = moov_of(&[canon_of(&[(b"CMT1", x.clone())])]);
    let rmkn_moov = moov_of(&[udta_of(&[bx(b"RMKN", &x)])]);
    for (name, moov, before) in [
        ("exif-item-then-moov-cmt1", &cmt1_moov, false),
        ("moov-cmt1-then-exif-item", &cmt1_moov, true),
        ("exif-item-then-moov-rmkn", &rmkn_moov, false),
        ("moov-rmkn-then-exif-item", &rmkn_moov, true),
    ] {
        let mut cfg = Cfg::new();
        if before {
            cfg.before_meta = moov.clone();
        } else {
            cfg.after_meta = moov.clone();
        }
        add(name, build(&cfg, &[hvc1(), item()]));
    }
    // E5 and E6: `CMT1` (`tiff_full(1)`) and `RMKN` (`tiff_full(2)`) in one `moov`.
    let cmt1_box = canon_of(&[(b"CMT1", x.clone())]);
    let rmkn_box = udta_of(&[bx(b"RMKN", &y)]);
    let mut cfg = Cfg::new();
    cfg.after_meta = moov_of(&[cmt1_box.clone(), rmkn_box.clone()]);
    add("moov-cmt1-then-rmkn", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = moov_of(&[rmkn_box, cmt1_box]);
    add("moov-rmkn-then-cmt1", build(&cfg, &[hvc1()]));
    // R2: `RMKN` in a `trak`'s `udta`. R3: `MVTG`, an 8-byte header and a TIFF.
    let mut cfg = Cfg::new();
    cfg.after_meta = moov_of(&[bx(b"trak", &udta_of(&[bx(b"RMKN", &x)]))]);
    add("moov-trak-udta-rmkn", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = moov_of(&[udta_of(&[bx(b"MVTG", &[&[0u8; 8][..], &x].concat())])]);
    add("moov-udta-mvtg", build(&cfg, &[hvc1()]));
    // C2: Canon's `CMT1` at the top level, and in a `trak`.
    let mut cfg = Cfg::new();
    cfg.after_meta = canon_of(&[(b"CMT1", x.clone())]);
    add("toplevel-uuid-canon-cmt1", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = moov_of(&[bx(b"trak", &canon_of(&[(b"CMT1", x.clone())]))]);
    add("moov-trak-uuid-canon-cmt1", build(&cfg, &[hvc1()]));
    // X4: an XMP item (`DiamondTool`) and an outside packet (another tool).
    let xmp_uuid = |tool: &str| bx(b"uuid", &[&XMP_UUID[..], &alt_packet(tool)].concat());
    let xmp_udta = |tool: &str| moov_of(&[udta_of(&[bx(b"XMP_", &alt_packet(tool))])]);
    let xmp_item = || Item::xmp(2, &packet());
    let mut cfg = Cfg::new();
    cfg.after_meta = xmp_uuid("UuidTool");
    add("xmp-item-then-uuid-xmp", build(&cfg, &[hvc1(), xmp_item()]));
    let mut cfg = Cfg::new();
    cfg.before_meta = xmp_uuid("UuidTool");
    add("uuid-xmp-then-xmp-item", build(&cfg, &[hvc1(), xmp_item()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = xmp_udta("UdtaTool");
    add(
        "xmp-item-then-moov-udta-xmp",
        build(&cfg, &[hvc1(), xmp_item()]),
    );
    let mut cfg = Cfg::new();
    cfg.before_meta = xmp_uuid("UuidTool");
    cfg.after_meta = xmp_udta("UdtaTool");
    add("uuid-xmp-and-moov-udta-xmp", build(&cfg, &[hvc1()]));
    // X5: places ExifTool does not read XMP from.
    let mut cfg = Cfg::new();
    cfg.after_meta = moov_of(&[xmp_uuid("MoovUuid")]);
    add("moov-uuid-xmp-uuid", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    let ilst_xmp = full(b"meta", 0, 0, &bx(b"ilst", &bx(b"XMP_", &packet())));
    cfg.after_meta = moov_of(&[udta_of(&[ilst_xmp])]);
    add("moov-udta-meta-ilst-xmp", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(b"free", &xmp_udta("FreeTool"));
    add("free-wrapped-moov-udta-xmp", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(b"skip", &xmp_uuid("SkipTool"));
    add("skip-wrapped-uuid-xmp", build(&cfg, &[hvc1()]));
    // T1 to T4: dates in `mvhd` (zero and non-zero), an empty `moov`, an empty
    // `trak`, and a top-level `IDIT`.
    let mvhd = |t: u32| {
        let mut p = vec![0u8; 4];
        for v in [t, t, 600, 0] {
            p.extend_from_slice(&v.to_be_bytes());
        }
        p.extend_from_slice(&[0u8; 80]);
        bx(b"mvhd", &p)
    };
    for (name, moov) in [
        ("moov-mvhd-zero", moov_of(&[mvhd(0)])),
        ("moov-mvhd-dated", moov_of(&[mvhd(3_700_000_000)])),
        ("moov-empty", moov_of(&[])),
        ("moov-trak-empty", moov_of(&[bx(b"trak", &[])])),
        ("toplevel-idit", bx(b"IDIT", b"Tue Jan  2 03:04:05 2031")),
    ] {
        let mut cfg = Cfg::new();
        cfg.after_meta = moov;
        add(name, build(&cfg, &[hvc1()]));
    }
    // Q1: QuickTime user-data strings (Make, Model, dates, tool, copyright,
    // serial numbers): none of the 22 compared selectors.
    let qt = |ty: &[u8; 4], text: &str| {
        let mut a = (text.len() as u16).to_be_bytes().to_vec();
        a.extend_from_slice(&0x15c7u16.to_be_bytes());
        a.extend_from_slice(text.as_bytes());
        bx(ty, &a)
    };
    let mut kids = vec![
        qt(b"\xa9mak", "AcmeMake"),
        qt(b"\xa9mod", "AcmeModel"),
        qt(b"\xa9day", "2031-01-02T03:04:05+0000"),
        qt(b"\xa9too", "AcmeTool"),
        qt(b"\xa9swr", "AcmeSoft"),
    ];
    kids.push(full(
        b"auth",
        0,
        0,
        &[&0x15c7u16.to_be_bytes()[..], b"Author\0"].concat(),
    ));
    kids.push(full(
        b"cprt",
        0,
        0,
        &[&0x15c7u16.to_be_bytes()[..], b"(c) Acme\0"].concat(),
    ));
    for ty in [b"manu", b"modl", b"slno", b"finm", b"fsid"] {
        kids.push(bx(ty, b"SN12345"));
    }
    let mut cfg = Cfg::new();
    cfg.after_meta = moov_of(&[udta_of(&kids)]);
    add("moov-udta-strings", build(&cfg, &[hvc1()]));
    // G4: `@xyz` as raw text (the header form is `moov-udta-at-xyz`).
    let mut cfg = Cfg::new();
    cfg.after_meta = moov_of(&[udta_of(&[bx(b"@xyz", iso6709)])]);
    add("moov-udta-at-xyz-raw", build(&cfg, &[hvc1()]));
    // Verify round 1 (HANDOFF-182): a plain `meta` with `keys` `location.ISO6709` and
    // an `ilst` inside `moof/traf` (ExifTool fills the Composite GPS pair), and the
    // `©` atoms placed outside any `udta` (ExifTool prints them as raw `UserData`
    // values and fills none of the 22 selectors).
    let traf_meta = bx(
        b"meta",
        &[
            full(
                b"hdlr",
                0,
                0,
                &[&[0u8; 4][..], b"mdta", &[0u8; 13]].concat(),
            ),
            full(b"keys", 0, 0, &keys_body),
            bx(b"ilst", &bx(&1u32.to_be_bytes(), &bx(b"data", &data))),
        ]
        .concat(),
    );
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(b"moof", &bx(b"traf", &traf_meta));
    add("moof-traf-meta-keys-location", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = xyz.clone();
    add("toplevel-xyz", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = moov_of(std::slice::from_ref(&xyz));
    add("moov-xyz", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = moov_of(&[bx(b"trak", &xyz)]);
    add("moov-trak-xyz", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = moov_of(&[bx(b"trak", &bx(b"mdia", &xyz))]);
    add("moov-trak-mdia-xyz", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(b"meco", &xyz);
    add("meco-xyz", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = bx(b"moof", &xyz);
    add("moof-xyz", build(&cfg, &[hvc1()]));
    let mut cfg = Cfg::new();
    cfg.after_meta = moov_of(&[qt(b"\xa9mak", "AcmeMake")]);
    add("moov-mak", build(&cfg, &[hvc1()]));
    out
}

/// Every TIFF fixture, wrapped as one `Exif` item (offset 0) of a minimal HEIC,
/// named `heic-<tiff-name>`.
pub fn wrapped() -> Vec<(String, Vec<u8>)> {
    t::fixtures()
        .into_iter()
        .map(|(name, tiff)| {
            (
                format!("heic-{name}"),
                build(&Cfg::new(), &[hvc1(), Item::exif(2, &tiff)]),
            )
        })
        .collect()
}

/// The committed real-encoder files, `heic-file-<stem>`, sorted by name. The
/// bytes are read from disk unchanged.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/heic");
    let mut out: Vec<(String, Vec<u8>)> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("read {}: {e}", dir.display()))
        .filter_map(|e| {
            let path = e.ok()?.path();
            if path.extension()? != "heic" {
                return None;
            }
            let stem = path.file_stem()?.to_string_lossy().into_owned();
            let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            Some((format!("heic-file-{stem}"), bytes))
        })
        .collect();
    out.sort();
    out
}

/// The single named list: the wrapped TIFF fixtures, then the shapes, then the
/// real files. Order and names are stable; the committed records are keyed by name.
pub fn fixtures() -> Vec<(String, Vec<u8>)> {
    let mut out = wrapped();
    out.extend(shapes().into_iter().map(|(n, b)| (format!("heic-{n}"), b)));
    out.extend(files());
    out
}

/// The fixtures whose ExifTool warnings are recorded in `heic-warnings.txt` (a
/// second ExifTool run per fixture: `-a -G1 -s -n -Warning -Error`), in the order
/// of the warning table in `tests/heic_oracle.rs`, which pins this list.
pub const WARNING_FIXTURES: &[&str] = &[
    "heic-exif-offset-past-item",
    "heic-exif-no-offset",
    "heic-exif-camera-prefix",
    "heic-exif-offset-4",
    "heic-exif-prefix-plus-junk",
    "heic-two-exif-ab",
    "heic-two-exif-ids-out-of-order",
    "heic-file-sips-exif-removed",
    "heic-icc-junk",
    "heic-icc-stub-132",
    "heic-icc-header-only",
    "heic-xmp-past-eof",
    "heic-xmp-cut-to-40",
    "heic-xmp-garbage",
    "heic-meta-truncated",
    "heic-brand-avif",
    "heic-exif-basic",
    "heic-xmp-basic",
    "heic-icc-valid",
    "heic-xmp-deflate",
    "heic-exif-empty-item",
    "heic-dup-infe-exif-then-mime",
    "heic-exif-zero-extent-first",
    "heic-exif-zero-extent-between",
    "heic-exif-first-extent-past-eof",
    "heic-exif-17-items-gps-last",
    "heic-exif-extent-twice",
    "heic-ifd0-without-next-pointer",
    "heic-exif-iloc-v2-idat-two-boxes",
    "heic-exif-iloc-v1-idat-two-boxes",
    "heic-exif-iloc-v1-idat-two-boxes-23",
];

/// The record of those warnings: this file name, in the record directory.
pub const WARNINGS_RECORD: &str = "heic-warnings.txt";

/// The name of the TIFF fixture a wrapped fixture was built from.
pub fn unwrapped_name(heic_name: &str) -> Option<&str> {
    heic_name.strip_prefix("heic-")
}
