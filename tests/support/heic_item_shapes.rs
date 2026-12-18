//! Fixtures for HEIC item resolution and metadata regions (SPEC-061, DEC-026):
//! one builder per row of the SPEC-061 measured table, plus the hand-typed
//! expectations that the tests (`tests/heic_metadata.rs`) and the oracle judge
//! (`tests/support/heic_item_judge.rs`) share. Nothing here imports from
//! `src/`: every offset, length and payload is computed by the builders, never
//! by the library.
//!
//! The shape of every file is the design-time probe's: `ftyp` `heic`; a
//! `meta` of `hdlr` `pict`, `pitm` 1, `iinf` v0 over `infe` v2, `iref` `cdsc`
//! to item 1, `iprp` (`ipco` of the `colr`s then an `ispe`, and an `ipma`),
//! `iloc` v1 (offset and length size 4, base offset 0) and an `idat` when used;
//! then `mdat`. Item 1 is a fake `hvc1` of 20 bytes of varied values (never a
//! run of one value: ExifTool reads a trailing run of `0x26` as a LigoGPS
//! trailer). The payloads are:
//!
//! * TIFF: a little-endian TIFF with one IFD0 entry, `Artist`;
//! * XMP: a packet with `dc:creator`;
//! * ICC: a profile of 164 bytes whose `desc` tag is a four-character string.
//!
//! This module reuses the box helpers of `heic_shapes` (SPEC-060). The caller
//! must declare `mod heic_shapes;` at its crate root.

#![allow(dead_code)]

use crate::heic_shapes as h;

// ── The payloads ──────────────────────────────────────────────────────────

/// A TIFF with one IFD0 entry, `Artist` (tag 0x013B, ASCII, by offset).
pub fn tiff(little_endian: bool, artist: &str) -> Vec<u8> {
    let n32 = |v: u32| {
        if little_endian {
            v.to_le_bytes()
        } else {
            v.to_be_bytes()
        }
    };
    let n16 = |v: u16| {
        if little_endian {
            v.to_le_bytes()
        } else {
            v.to_be_bytes()
        }
    };
    let mut t = if little_endian {
        b"II*\0".to_vec()
    } else {
        b"MM\0*".to_vec()
    };
    t.extend_from_slice(&n32(8));
    t.extend_from_slice(&n16(1));
    t.extend_from_slice(&n16(0x013B));
    t.extend_from_slice(&n16(2));
    t.extend_from_slice(&n32(artist.len() as u32 + 1));
    t.extend_from_slice(&n32(26));
    t.extend_from_slice(&n32(0));
    t.extend_from_slice(artist.as_bytes());
    t.push(0);
    t
}

/// The standard TIFF: little-endian, Artist `Tester`.
pub fn tester() -> Vec<u8> {
    tiff(true, "Tester")
}

/// A little-endian TIFF with `Artist` and a GPS IFD whose latitude is 48 deg
/// 51 min 0 s north (48.85): IFD0 of two entries, `Artist` and the GPS
/// pointer, then the artist text, then the GPS IFD (`GPSLatitudeRef` and
/// `GPSLatitude`) and its three rationals.
pub fn tiff_gps(artist: &str) -> Vec<u8> {
    let a: Vec<u8> = [artist.as_bytes(), &[0u8][..]].concat();
    let data_off = 8 + 2 + 12 * 2 + 4;
    let gps_off = data_off + a.len() + (a.len() & 1);
    let rat_off = gps_off + 2 + 12 * 2 + 4;
    let mut t = b"II*\0".to_vec();
    t.extend_from_slice(&8u32.to_le_bytes());
    t.extend_from_slice(&2u16.to_le_bytes());
    // Artist: tag, ASCII, count, offset.
    t.extend_from_slice(&0x013Bu16.to_le_bytes());
    t.extend_from_slice(&2u16.to_le_bytes());
    t.extend_from_slice(&(a.len() as u32).to_le_bytes());
    t.extend_from_slice(&(data_off as u32).to_le_bytes());
    // The GPS pointer: tag, LONG, 1, the IFD's offset.
    t.extend_from_slice(&0x8825u16.to_le_bytes());
    t.extend_from_slice(&4u16.to_le_bytes());
    t.extend_from_slice(&1u32.to_le_bytes());
    t.extend_from_slice(&(gps_off as u32).to_le_bytes());
    t.extend_from_slice(&0u32.to_le_bytes());
    t.extend_from_slice(&a);
    if a.len() & 1 == 1 {
        t.push(0);
    }
    // The GPS IFD: latitude ref `N` (inline), latitude 48/1 51/1 0/1.
    t.extend_from_slice(&2u16.to_le_bytes());
    t.extend_from_slice(&1u16.to_le_bytes());
    t.extend_from_slice(&2u16.to_le_bytes());
    t.extend_from_slice(&2u32.to_le_bytes());
    t.extend_from_slice(b"N\0\0\0");
    t.extend_from_slice(&2u16.to_le_bytes());
    t.extend_from_slice(&5u16.to_le_bytes());
    t.extend_from_slice(&3u32.to_le_bytes());
    t.extend_from_slice(&(rat_off as u32).to_le_bytes());
    t.extend_from_slice(&0u32.to_le_bytes());
    for (n, d) in [(48u32, 1u32), (51, 1), (0, 1)] {
        t.extend_from_slice(&n.to_le_bytes());
        t.extend_from_slice(&d.to_le_bytes());
    }
    t
}

/// An `Exif` item: the 4-byte big-endian offset, `pad`, then `tiff`.
pub fn exif_item(offset: u32, pad: &[u8], tiff: &[u8]) -> Vec<u8> {
    let mut v = offset.to_be_bytes().to_vec();
    v.extend_from_slice(pad);
    v.extend_from_slice(tiff);
    v
}

/// The usual `Exif` item: offset 0, then the TIFF of `artist`.
pub fn exif_for(artist: &str) -> Vec<u8> {
    exif_item(0, &[], &tiff(true, artist))
}

/// An XMP packet with `dc:creator` = `creator` (one `rdf:li`).
pub fn xmp(creator: &str) -> Vec<u8> {
    let mut p = b"<?xpacket begin=\"\xEF\xBB\xBF\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n".to_vec();
    p.extend_from_slice(
        format!(
            "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\
             <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\
             <rdf:Description rdf:about=\"\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\
             <dc:creator><rdf:Seq><rdf:li>{creator}</rdf:li></rdf:Seq></dc:creator>\
             </rdf:Description></rdf:RDF></x:xmpmeta>\n\
             <?xpacket end=\"w\"?>"
        )
        .as_bytes(),
    );
    p
}

/// An ICC profile of 164 bytes whose `desc` tag holds `desc` (four
/// characters), the header of a display profile and one tag.
pub fn icc(desc: &str) -> Vec<u8> {
    let text = [
        &b"desc"[..],
        &[0, 0, 0, 0][..],
        &(desc.len() as u32 + 1).to_be_bytes()[..],
        desc.as_bytes(),
        &[0][..],
    ]
    .concat();
    let size = text.len() as u32;
    let mut padded = text;
    padded.resize(20, 0);
    let at = 128 + 4 + 12;
    let total = at + padded.len();
    let mut p = vec![0u8; 128];
    p[0..4].copy_from_slice(&(total as u32).to_be_bytes());
    p[8..12].copy_from_slice(&[0x02, 0x10, 0x00, 0x00]);
    p[12..16].copy_from_slice(b"mntr");
    p[16..20].copy_from_slice(b"RGB ");
    p[20..24].copy_from_slice(b"XYZ ");
    p[36..40].copy_from_slice(b"acsp");
    p.extend_from_slice(&1u32.to_be_bytes());
    p.extend_from_slice(b"desc");
    p.extend_from_slice(&(at as u32).to_be_bytes());
    p.extend_from_slice(&size.to_be_bytes());
    p.extend_from_slice(&padded);
    p
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data {
        a = (a + u32::from(x)) % 65_521;
        b = (b + a) % 65_521;
    }
    (b << 16) | a
}

/// A raw deflate stream of one stored block.
pub fn deflate_stored(data: &[u8]) -> Vec<u8> {
    let n = data.len() as u16;
    let mut v = vec![0x01];
    v.extend_from_slice(&n.to_le_bytes());
    v.extend_from_slice(&(!n).to_le_bytes());
    v.extend_from_slice(data);
    v
}

/// A zlib stream of one stored block.
pub fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut v = vec![0x78, 0x01];
    v.extend_from_slice(&deflate_stored(data));
    v.extend_from_slice(&adler32(data).to_be_bytes());
    v
}

/// The fake `hvc1` item: 20 varied bytes (never a run of one value).
pub fn hvc1_bytes() -> Vec<u8> {
    (0..20u8)
        .map(|i| i.wrapping_mul(7).wrapping_add(0x31))
        .collect()
}

// ── The file builder ──────────────────────────────────────────────────────

/// Where an extent starts.
#[derive(Clone, Debug)]
pub enum At {
    /// `offset` bytes into the `mdat` payload `index`.
    Payload(usize, u64),
    /// `offset` bytes into the `idat` (construction method 1).
    Idat(u64),
    /// This exact value.
    Raw(u64),
    /// The file's length plus this (may be negative).
    FromEof(i64),
    /// `offset` bytes into the `mdat` payload `index`, less `less` (an extent
    /// offset lowered by the item's base offset; SPEC-064).
    Below(usize, u64, u64),
}

/// One extent: where, and how long.
#[derive(Clone, Debug)]
pub struct Ex {
    pub at: At,
    pub len: u64,
}

pub fn ex(at: At, len: u64) -> Ex {
    Ex { at, len }
}

/// One `iloc` entry.
#[derive(Clone, Debug)]
pub struct Loc {
    pub id: u32,
    pub method: u8,
    pub dref: u16,
    pub exts: Vec<Ex>,
}

/// One `infe` (version 2 unless built by [`Info::legacy`]).
#[derive(Clone, Debug)]
pub struct Info {
    pub id: u32,
    /// The `infe` version: 2, or 0 or 1 (no item type) for [`Info::legacy`].
    pub version: u8,
    pub name: String,
    pub ty: [u8; 4],
    pub prot: u16,
    pub flags: u8,
    pub ctype: Option<String>,
    pub enc: Option<String>,
}

impl Info {
    pub fn new(id: u32, ty: &[u8; 4]) -> Info {
        Info {
            id,
            version: 2,
            name: String::new(),
            ty: *ty,
            prot: 0,
            flags: 0,
            ctype: None,
            enc: None,
        }
    }

    /// A version 0 or 1 `infe`: no item type, an item name, and a content
    /// type when given.
    pub fn legacy(id: u32, version: u8, name: &str, ctype: Option<&str>) -> Info {
        let mut i = Info::new(id, b"\0\0\0\0");
        i.version = version;
        i.name = name.to_string();
        i.ctype = ctype.map(str::to_string);
        i
    }

    pub fn hvc1(id: u32) -> Info {
        Info::new(id, b"hvc1")
    }

    pub fn exif(id: u32) -> Info {
        Info::new(id, b"Exif")
    }

    /// A `mime` item of content type `ctype`.
    pub fn mime(id: u32, ctype: &str) -> Info {
        let mut i = Info::new(id, b"mime");
        i.ctype = Some(ctype.to_string());
        i
    }

    /// A `mime` item of content type `application/rdf+xml`.
    pub fn xmp(id: u32) -> Info {
        Info::mime(id, h::XMP_TYPE)
    }

    pub fn encoding(mut self, enc: &str) -> Info {
        self.enc = Some(enc.to_string());
        self
    }

    pub fn protected(mut self, index: u16) -> Info {
        self.prot = index;
        self
    }

    pub fn hidden(mut self) -> Info {
        self.flags = 1;
        self
    }

    fn boxed(&self) -> Vec<u8> {
        let mut body = vec![self.version, 0, 0, self.flags];
        body.extend_from_slice(&(self.id as u16).to_be_bytes());
        body.extend_from_slice(&self.prot.to_be_bytes());
        if self.version >= 2 {
            body.extend_from_slice(&self.ty);
        }
        body.extend_from_slice(self.name.as_bytes());
        body.push(0);
        if self.version < 2 || &self.ty == b"mime" {
            if let Some(c) = &self.ctype {
                body.extend_from_slice(c.as_bytes());
                body.push(0);
                if let Some(e) = &self.enc {
                    body.extend_from_slice(e.as_bytes());
                    body.push(0);
                }
            }
        }
        h::bx(b"infe", &body)
    }
}

/// One `meta` box's contents.
#[derive(Clone, Debug)]
pub struct MetaSpec {
    pub infos: Vec<Info>,
    /// `cdsc` references `(from, to)`. `None`: one from every item but 1 to 1;
    /// `Some(vec![])`: no `iref` box.
    pub iref: Option<Vec<(u32, u32)>>,
    pub pitm: u32,
    pub colrs: Vec<Vec<u8>>,
    pub ipma: bool,
    pub locs: Vec<Loc>,
    pub idat: Option<Vec<u8>>,
    /// How the `iloc` is written (SPEC-064). The default is the one every
    /// SPEC-061 row has: version 1, sizes 4/4/0/0, base 0.
    pub iloc: IlocCfg,
}

/// The `iloc` a [`MetaSpec`] is written with.
#[derive(Clone, Debug)]
pub struct IlocCfg {
    pub version: u8,
    pub sizes: h::Sizes,
    /// The raw base bytes of an item ID (written as given, whatever their
    /// length); an item not listed has a base of zero bytes.
    pub bases: Vec<(u32, Vec<u8>)>,
    /// The raw index bytes of every extent; `None` is zero bytes.
    pub index: Option<Vec<u8>>,
    /// The low nibble of byte 1 of a version 0 `iloc`, which is reserved.
    pub reserved: u8,
}

impl IlocCfg {
    pub fn standard() -> IlocCfg {
        IlocCfg {
            version: 1,
            sizes: h::Sizes::new(4, 4, 0, 0),
            bases: Vec::new(),
            index: None,
            reserved: 0,
        }
    }

    /// Version `v` with sizes `os`, `ls`, `bs`, `is` (offset, length, base,
    /// index) and nothing else changed.
    pub fn sized(v: u8, os: u8, ls: u8, bs: u8, is: u8) -> IlocCfg {
        IlocCfg {
            version: v,
            sizes: h::Sizes::new(os, ls, bs, is),
            ..IlocCfg::standard()
        }
    }

    /// Whether the walker refuses the whole `iloc` (an `offset_size` or
    /// `length_size` other than 0, 4 or 8): no item is located.
    fn refused(&self) -> bool {
        !matches!(self.sizes.offset, 0 | 4 | 8) || !matches!(self.sizes.length, 0 | 4 | 8)
    }

    fn is_standard(&self) -> bool {
        let s = self.sizes;
        self.version == 1
            && (s.offset, s.length, s.base, s.index) == (4, 4, 0, 0)
            && self.bases.is_empty()
            && self.index.is_none()
            && self.reserved == 0
    }

    /// The bytes of one entry's base.
    fn base_of(&self, id: u32) -> Vec<u8> {
        self.bases
            .iter()
            .find(|(i, _)| *i == id)
            .map_or_else(|| h::wide_n(0, self.sizes.base), |(_, b)| b.clone())
    }

    /// The `iloc` box for `locs`, extents already resolved to `items`.
    fn write(&self, items: &[h::LocItem]) -> Vec<u8> {
        let v = self.version;
        let s = self.sizes;
        let mut body = vec![
            (s.offset << 4) | s.length,
            (s.base << 4) | if v == 0 { self.reserved } else { s.index },
        ];
        if v < 2 {
            body.extend_from_slice(&(items.len() as u16).to_be_bytes());
        } else {
            body.extend_from_slice(&(items.len() as u32).to_be_bytes());
        }
        for it in items {
            if v < 2 {
                body.extend_from_slice(&(it.id as u16).to_be_bytes());
            } else {
                body.extend_from_slice(&it.id.to_be_bytes());
            }
            if v >= 1 {
                body.extend_from_slice(&(u16::from(it.method) & 0x0F).to_be_bytes());
            }
            body.extend_from_slice(&it.dref.to_be_bytes());
            body.extend_from_slice(&self.base_of(it.id));
            body.extend_from_slice(&(it.extents.len() as u16).to_be_bytes());
            for e in &it.extents {
                if v >= 1 {
                    match &self.index {
                        Some(raw) => body.extend_from_slice(raw),
                        None => body.extend_from_slice(&h::wide_n(0, s.index)),
                    }
                }
                body.extend_from_slice(&h::wide_n(e.offset, s.offset));
                body.extend_from_slice(&h::wide_n(e.length, s.length));
            }
        }
        h::full_box(b"iloc", v, &body)
    }

    /// The bytes of one `iloc` entry before its extents, and of each extent.
    fn entry_sizes(&self) -> (usize, usize) {
        let s = self.sizes;
        let id = if self.version < 2 { 2 } else { 4 };
        let method = if self.version >= 1 { 2 } else { 0 };
        let index = if self.version >= 1 {
            self.index.as_ref().map_or(usize::from(s.index), Vec::len)
        } else {
            0
        };
        let base_fixed = id + method + 2 + 2;
        let ext = index + usize::from(s.offset) + usize::from(s.length);
        (base_fixed, ext)
    }
}

impl MetaSpec {
    /// The base: item 1, a fake `hvc1` in payload 0.
    pub fn base() -> MetaSpec {
        MetaSpec {
            infos: vec![Info::hvc1(1)],
            iref: None,
            pitm: 1,
            colrs: Vec::new(),
            ipma: true,
            locs: vec![Loc {
                id: 1,
                method: 0,
                dref: 0,
                exts: vec![ex(At::Payload(0, 0), 20)],
            }],
            idat: None,
            iloc: IlocCfg::standard(),
        }
    }
}

/// A whole file: `head`, the `meta` boxes, then one `mdat` of the payloads, then
/// `tail`.
#[derive(Clone, Debug)]
pub struct Spec {
    /// Boxes between the `ftyp` and the first `meta` (SPEC-067: a `moov`).
    pub head: Vec<u8>,
    pub metas: Vec<MetaSpec>,
    pub payloads: Vec<Vec<u8>>,
    pub tail: Vec<u8>,
}

/// A `colr` box: the colour type, then the body.
pub fn colr(ty: &[u8; 4], body: &[u8]) -> Vec<u8> {
    h::bx(b"colr", &[&ty[..], body].concat())
}

/// An `nclx` `colr` (never an ICC profile).
pub fn nclx() -> Vec<u8> {
    colr(b"nclx", b"\0\x01\0\x0d\0\x06\x80")
}

/// Where the parts of a built file are, for the expected issue offsets.
#[derive(Clone, Debug, Default)]
pub struct MetaLayout {
    /// Input offset of the `meta` box.
    pub at: usize,
    /// `(item ID, input offset of its infe box)`, in `iinf` order.
    pub infe_at: Vec<(u32, usize)>,
    /// `(item ID, input offset of its iloc entry)`, in order.
    pub entry_at: Vec<(u32, usize)>,
    /// Input offset of each `colr` box, in `ipco` order.
    pub colr_at: Vec<usize>,
    /// Input offset of the `idat` payload.
    pub idat_at: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub metas: Vec<MetaLayout>,
    /// Input offset of each `mdat` payload.
    pub payload_at: Vec<usize>,
    pub len: usize,
}

impl Layout {
    /// The offset of the last `iloc` entry of item `id` in `meta`.
    pub fn entry(&self, meta: usize, id: u32) -> Option<usize> {
        self.metas
            .get(meta)?
            .entry_at
            .iter()
            .rev()
            .find(|(i, _)| *i == id)
            .map(|(_, at)| *at)
    }

    /// The offset of the first `infe` box of item `id` in `meta`.
    pub fn infe(&self, meta: usize, id: u32) -> Option<usize> {
        self.metas
            .get(meta)?
            .infe_at
            .iter()
            .find(|(i, _)| *i == id)
            .map(|(_, at)| *at)
    }

    /// Where DEC-026 puts an item's issue: its `iloc` entry, else its `infe`.
    pub fn issue_at(&self, meta: usize, id: u32) -> usize {
        self.entry(meta, id)
            .or_else(|| self.infe(meta, id))
            .unwrap_or(usize::MAX)
    }
}

/// A built file and where its parts are.
#[derive(Clone, Debug)]
pub struct Built {
    pub bytes: Vec<u8>,
    pub layout: Layout,
}

fn meta_box(m: &MetaSpec, resolve: &dyn Fn(&At) -> u64) -> (Vec<u8>, MetaLayout) {
    let infes: Vec<Vec<u8>> = m.infos.iter().map(Info::boxed).collect();
    let iinf = h::iinf(0, infes.len() as u32, &infes);
    let pairs: Vec<(u32, u32)> = match &m.iref {
        Some(v) => v.clone(),
        None => m
            .infos
            .iter()
            .filter(|i| i.id != 1)
            .map(|i| (i.id, 1))
            .collect(),
    };
    let tos: Vec<[u32; 1]> = pairs.iter().map(|(_, to)| [*to]).collect();
    let refs: Vec<(&[u8; 4], u32, &[u32])> = pairs
        .iter()
        .zip(&tos)
        .map(|((from, _), to)| (b"cdsc", *from, &to[..]))
        .collect();
    let iref = if pairs.is_empty() {
        Vec::new()
    } else {
        h::iref(0, &refs)
    };
    let ispe = h::full_box(b"ispe", 0, &[0, 0, 0, 64, 0, 0, 0, 48]);
    let ipco = h::bx(b"ipco", &[m.colrs.concat(), ispe].concat());
    let mut iprp_body = ipco;
    if m.ipma {
        iprp_body.extend_from_slice(&h::full_box(b"ipma", 0, &0u32.to_be_bytes()));
    }
    let iprp = h::bx(b"iprp", &iprp_body);
    let items: Vec<h::LocItem> = m
        .locs
        .iter()
        .map(|l| h::LocItem {
            id: l.id,
            method: l.method,
            dref: l.dref,
            base: 0,
            extents: l
                .exts
                .iter()
                .map(|e| h::ext(resolve(&e.at), e.len))
                .collect(),
        })
        .collect();
    let iloc = if m.iloc.is_standard() {
        h::iloc(1, h::Sizes::new(4, 4, 0, 0), &items)
    } else {
        m.iloc.write(&items)
    };
    let idat = m.idat.as_ref().map(|d| h::bx(b"idat", d));

    let hdlr = h::hdlr(b"pict");
    let pitm = h::pitm(0, m.pitm);
    let mut children = vec![hdlr, pitm, iinf, iref, iprp, iloc];
    if let Some(i) = idat {
        children.push(i);
    }
    // Offsets relative to the start of the `meta` box.
    let mut starts = Vec::new();
    let mut at = 12usize; // box header (8) + version and flags (4)
    for c in &children {
        starts.push(at);
        at += c.len();
    }
    let mut lay = MetaLayout::default();
    let mut p = starts[2] + 8 + 4 + 2; // iinf header, version/flags, v0 count
    for (info, infe) in m.infos.iter().zip(&infes) {
        lay.infe_at.push((info.id, p));
        p += infe.len();
    }
    let mut p = starts[4] + 8 + 8; // iprp header, ipco header
    for c in &m.colrs {
        lay.colr_at.push(p);
        p += c.len();
    }
    // iloc header, version/flags, two size bytes, then the count (2 bytes, 4
    // for version 2).
    let count_len = if m.iloc.version < 2 { 2 } else { 4 };
    let mut p = starts[5] + 8 + 4 + 2 + count_len;
    let (fixed, per_ext) = m.iloc.entry_sizes();
    for l in &m.locs {
        if !m.iloc.refused() {
            lay.entry_at.push((l.id, p));
        }
        // id, method, dref, base, count, then each extent's fields.
        p += fixed + m.iloc.base_of(l.id).len() + per_ext * l.exts.len();
    }
    if m.idat.is_some() {
        lay.idat_at = Some(starts[6] + 8);
    }
    (h::meta(&children), lay)
}

impl Spec {
    /// The base file: item 1, a fake `hvc1`.
    pub fn new() -> Spec {
        Spec {
            head: Vec::new(),
            metas: vec![MetaSpec::base()],
            payloads: vec![hvc1_bytes()],
            tail: Vec::new(),
        }
    }

    /// Add `bytes` as `mdat` payload; returns its index.
    pub fn put(&mut self, bytes: Vec<u8>) -> usize {
        self.payloads.push(bytes);
        self.payloads.len() - 1
    }

    /// The first `meta`.
    pub fn m(&mut self) -> &mut MetaSpec {
        &mut self.metas[0]
    }

    /// Add an item to the first `meta` with `bytes` in a payload of its own,
    /// located by one extent. Returns the payload index.
    pub fn item(&mut self, info: Info, bytes: Vec<u8>) -> usize {
        let id = info.id;
        let len = bytes.len() as u64;
        let ix = self.put(bytes);
        self.metas[0].infos.push(info);
        self.metas[0].locs.push(Loc {
            id,
            method: 0,
            dref: 0,
            exts: vec![ex(At::Payload(ix, 0), len)],
        });
        ix
    }

    /// An item with an `infe` and no `iloc` entry.
    pub fn info_only(&mut self, info: Info) {
        self.metas[0].infos.push(info);
    }

    /// An `iloc` entry for `id` with the given extents (and an `infe`).
    pub fn located(&mut self, info: Info, method: u8, dref: u16, exts: Vec<Ex>) {
        let id = info.id;
        self.metas[0].infos.push(info);
        self.metas[0].locs.push(Loc {
            id,
            method,
            dref,
            exts,
        });
    }

    pub fn build(&self) -> Built {
        let ftyp = h::heic_ftyp();
        let zero = |_: &At| 0u64;
        let sized: usize = self.metas.iter().map(|m| meta_box(m, &zero).0.len()).sum();
        let data_start = ftyp.len() + self.head.len() + sized + 8;
        let mut payload_at = Vec::new();
        let mut p = data_start;
        for pl in &self.payloads {
            payload_at.push(p);
            p += pl.len();
        }
        let len = p + self.tail.len();
        let resolve = |a: &At| -> u64 {
            match a {
                At::Payload(i, o) => payload_at.get(*i).map_or(0, |&b| b as u64 + o),
                At::Idat(o) | At::Raw(o) => *o,
                At::FromEof(d) => (len as i64 + d).max(0) as u64,
                At::Below(i, o, less) => payload_at
                    .get(*i)
                    .map_or(0, |&b| (b as u64 + o).saturating_sub(*less)),
            }
        };
        let mut bytes = ftyp;
        bytes.extend_from_slice(&self.head);
        let mut layout = Layout {
            metas: Vec::new(),
            payload_at: payload_at.clone(),
            len,
        };
        for m in &self.metas {
            let (b, mut lay) = meta_box(m, &resolve);
            let at = bytes.len();
            lay.at = at;
            for x in lay.infe_at.iter_mut() {
                x.1 += at;
            }
            for x in lay.entry_at.iter_mut() {
                x.1 += at;
            }
            for x in lay.colr_at.iter_mut() {
                *x += at;
            }
            lay.idat_at = lay.idat_at.map(|x| x + at);
            layout.metas.push(lay);
            bytes.extend_from_slice(&b);
        }
        bytes.extend_from_slice(&h::bx(b"mdat", &self.payloads.concat()));
        bytes.extend_from_slice(&self.tail);
        Built { bytes, layout }
    }
}

// ── The expectations ──────────────────────────────────────────────────────

/// What a block's TIFF parse is expected to be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum T {
    /// Parsed, IFD0 `Artist` is this.
    Ok(&'static str),
    /// Parsed; there is no Artist or a TIFF issue is expected (read by the
    /// test as "the container is `Ok`").
    OkAny,
    /// The fatal TIFF error, kept as data.
    Err,
}

/// One expected Exif block.
#[derive(Clone, Debug)]
pub struct Bk {
    pub meta: usize,
    pub id: u32,
    pub joined: bool,
    /// The expected TIFF bytes.
    pub tiff: Vec<u8>,
    pub t: T,
}

impl Bk {
    pub fn new(id: u32, t: T, tiff: Vec<u8>) -> Bk {
        Bk {
            meta: 0,
            id,
            joined: false,
            tiff,
            t,
        }
    }

    /// Parsed with Artist `artist`.
    pub fn ok(id: u32, artist: &'static str, tiff: Vec<u8>) -> Bk {
        Bk::new(id, T::Ok(artist), tiff)
    }

    /// A fatal TIFF error.
    pub fn err(id: u32, tiff: Vec<u8>) -> Bk {
        Bk::new(id, T::Err, tiff)
    }

    pub fn joined(mut self) -> Bk {
        self.joined = true;
        self
    }

    pub fn meta(mut self, m: usize) -> Bk {
        self.meta = m;
        self
    }
}

/// One expected region.
#[derive(Clone, Debug)]
pub enum Rg {
    Xmp {
        meta: usize,
        id: u32,
        data: Vec<u8>,
        enc: Option<&'static str>,
        joined: bool,
    },
    Icc {
        meta: usize,
        /// Index in the `meta`'s `ipco` of the `colr`.
        colr: usize,
        ty: [u8; 4],
        data: Vec<u8>,
    },
}

impl Rg {
    pub fn xmp(id: u32, data: Vec<u8>) -> Rg {
        Rg::Xmp {
            meta: 0,
            id,
            data,
            enc: None,
            joined: false,
        }
    }

    pub fn enc(mut self, e: &'static str) -> Rg {
        if let Rg::Xmp { enc, .. } = &mut self {
            *enc = Some(e);
        }
        self
    }

    pub fn joined(mut self) -> Rg {
        if let Rg::Xmp { joined, .. } = &mut self {
            *joined = true;
        }
        self
    }

    pub fn icc(colr: usize, ty: &[u8; 4], data: Vec<u8>) -> Rg {
        Rg::Icc {
            meta: 0,
            colr,
            ty: *ty,
            data,
        }
    }

    pub fn meta(mut self, m: usize) -> Rg {
        match &mut self {
            Rg::Xmp { meta, .. } | Rg::Icc { meta, .. } => *meta = m,
        }
        self
    }
}

/// The kind of an expected issue. `Name` matches a walker issue by its
/// variant name alone.
#[derive(Clone, Debug)]
pub enum K {
    /// The walker's `ExtentOutOfRange` for the item.
    Extent,
    /// The walker's `DuplicateItem` (`infe`) for the item, at the second `infe`.
    DuplicateInfe,
    /// The walker's `ExtraMeta`, at the `meta` box (the `id` field is the
    /// index of the `meta`).
    ExtraMeta,
    NoExtents,
    Protected(u16),
    Unsupported(u8, u16),
    Empty,
    Fragmented(usize),
    TooLarge(u64, u64),
    /// `TooManyExifBlocks` for the item (the cap is `MAX_HEIC_EXIF_BLOCKS`).
    TooMany,
    MissingOffset,
    OffsetOut(u32, usize),
    Extra,
    /// A walker issue by its variant name (the offset is not checked).
    Name(&'static str),
}

/// One expected issue: the `meta` it is in, the item, the kind.
#[derive(Clone, Debug)]
pub struct Ix {
    pub meta: usize,
    pub id: u32,
    pub k: K,
}

impl Ix {
    pub fn new(id: u32, k: K) -> Ix {
        Ix { meta: 0, id, k }
    }
    pub fn extent(id: u32) -> Ix {
        Ix::new(id, K::Extent)
    }
    pub fn dup(id: u32) -> Ix {
        Ix::new(id, K::DuplicateInfe)
    }
    pub fn extra_meta(meta: usize) -> Ix {
        Ix::new(meta as u32, K::ExtraMeta)
    }
    pub fn no_extents(id: u32) -> Ix {
        Ix::new(id, K::NoExtents)
    }
    pub fn protected(id: u32, index: u16) -> Ix {
        Ix::new(id, K::Protected(index))
    }
    pub fn unsupported(id: u32, method: u8, dref: u16) -> Ix {
        Ix::new(id, K::Unsupported(method, dref))
    }
    pub fn empty(id: u32) -> Ix {
        Ix::new(id, K::Empty)
    }
    pub fn fragmented(id: u32, pieces: usize) -> Ix {
        Ix::new(id, K::Fragmented(pieces))
    }
    pub fn too_large(id: u32, needed: u64, budget: u64) -> Ix {
        Ix::new(id, K::TooLarge(needed, budget))
    }
    pub fn too_many(id: u32) -> Ix {
        Ix::new(id, K::TooMany)
    }
    pub fn missing(id: u32) -> Ix {
        Ix::new(id, K::MissingOffset)
    }
    pub fn out(id: u32, offset: u32, len: usize) -> Ix {
        Ix::new(id, K::OffsetOut(offset, len))
    }
    pub fn extra(id: u32) -> Ix {
        Ix::new(id, K::Extra)
    }
    pub fn name(name: &'static str) -> Ix {
        Ix::new(0, K::Name(name))
    }
    pub fn meta(mut self, m: usize) -> Ix {
        self.meta = m;
        self
    }

    /// The variant name of the expected issue.
    pub fn variant(&self) -> &'static str {
        match self.k {
            K::Extent => "ExtentOutOfRange",
            K::DuplicateInfe => "DuplicateItem",
            K::ExtraMeta => "ExtraMeta",
            K::NoExtents => "NoItemExtents",
            K::Protected(_) => "ProtectedItem",
            K::Unsupported(..) => "UnsupportedItemLocation",
            K::Empty => "EmptyItem",
            K::Fragmented(_) => "FragmentedItem",
            K::TooLarge(..) => "ItemTooLarge",
            K::TooMany => "TooManyExifBlocks",
            K::MissingOffset => "MissingExifOffset",
            K::OffsetOut(..) => "ExifOffsetOutOfRange",
            K::Extra => "ExtraExif",
            K::Name(n) => n,
        }
    }
}

/// What the library reads, in the judge's terms: the Artist values, the
/// `dc:creator` values and the ICC descriptions it can read from what it
/// located, and how many regions of each kind it located.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ours {
    pub artists: Vec<String>,
    pub creators: Vec<String>,
    pub icc: Vec<String>,
    pub xmp_regions: usize,
    pub icc_regions: usize,
    /// The GPS latitude of the primary Exif, in thousandths of a degree.
    pub gps_milli: Option<i64>,
    /// `HeicMetadata::unread_items()`: the Exif and XMP items present but
    /// refused by the block cap or the join budget (DEC-026).
    pub unread: usize,
}

/// What ExifTool is expected to print, by the three selectors.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Et {
    pub artists: Vec<String>,
    pub creators: Vec<String>,
    pub icc: Vec<String>,
    /// The GPS latitude, in thousandths of a degree.
    pub gps_milli: Option<i64>,
}

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_string()).collect()
}

/// How our reading relates to ExifTool's (SPEC-061 AC4, J3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rel {
    /// Same Artists, creators and descriptions.
    Agree,
    /// A recorded difference (the number is DEC-026's): we read at least what
    /// ExifTool reads and strictly more Artists.
    OursReadsMore(u8),
    /// A recorded difference: we locate the XMP region but do not decode it
    /// (so we read no creator ExifTool reads).
    LocatedNotDecoded(u8),
    /// A recorded difference that reads less, flagged (DEC-026 differences 9
    /// and 10, and only those): we read less than ExifTool, and our issues
    /// carry the difference's named issue (`TooManyExifBlocks` for 9,
    /// `ItemTooLarge` for 10).
    OursReadsLess(u8),
}

/// The expected outcome of one entry point.
#[derive(Clone, Debug, Default)]
pub struct Exp {
    pub blocks: Vec<Bk>,
    pub regions: Vec<Rg>,
    pub issues: Vec<Ix>,
    /// `HeicMetadata::unread_items()`, hand-typed: the items refused by the
    /// block cap, the join budget or (under `read`) as split, whether or not
    /// their issue was recorded.
    pub unread: usize,
}

/// One fixture of the measured table and everything expected of it.
#[derive(Clone, Debug)]
pub struct Row {
    /// The fixture's name (also its record section and its seed name suffix).
    pub name: &'static str,
    /// The measured-table row id (`P1` ... `C6`; `R` for a real file).
    pub id: &'static str,
    pub built: Built,
    /// Under `read_with`.
    pub exp: Exp,
    /// Under `read`, when it differs.
    pub exp_read: Option<Exp>,
    pub ours: Ours,
    pub et: Et,
    pub rel: Rel,
    /// `(substring of an ExifTool warning, our issue variant or "none")`.
    pub warns: Vec<(&'static str, &'static str)>,
    /// Whether the row's file is one of the two real files.
    pub real: bool,
    /// Whether ExifTool's Perl prints "Use of uninitialized value" lines on
    /// stderr for this file (an `iloc` `offset_size` it cannot use, O1). Only
    /// a row that declares it may; every other stderr line fails the judge.
    pub uninit_stderr: bool,
}

impl Row {
    fn new(name: &'static str, id: &'static str, built: Built) -> Row {
        Row {
            name,
            id,
            built,
            exp: Exp::default(),
            exp_read: None,
            ours: Ours::default(),
            et: Et::default(),
            rel: Rel::Agree,
            warns: Vec::new(),
            real: false,
            uninit_stderr: false,
        }
    }

    /// Declare that ExifTool's stderr holds "Use of uninitialized value" lines
    /// for this row (and only those).
    fn uninit_stderr(mut self) -> Row {
        self.uninit_stderr = true;
        self
    }

    pub fn bytes(&self) -> &[u8] {
        &self.built.bytes
    }

    /// The group letter of the row id (`P`, `S`, `L`, `X`, `C` or `R`).
    pub fn group(&self) -> char {
        self.id.chars().next().unwrap_or('?')
    }

    /// The expectation under `read`.
    pub fn read_exp(&self) -> &Exp {
        self.exp_read.as_ref().unwrap_or(&self.exp)
    }

    fn blocks(mut self, b: Vec<Bk>) -> Row {
        self.exp.blocks = b;
        self
    }
    fn regions(mut self, r: Vec<Rg>) -> Row {
        self.exp.regions = r;
        self
    }
    fn issues(mut self, i: Vec<Ix>) -> Row {
        self.exp.issues = i;
        self
    }
    /// Our reading: Artists, creators, ICC descriptions, then the number of
    /// XMP and ICC regions located.
    fn ours(mut self, a: &[&str], c: &[&str], i: &[&str], xmp: usize, icc: usize) -> Row {
        self.ours = Ours {
            artists: strings(a),
            creators: strings(c),
            icc: strings(i),
            xmp_regions: xmp,
            icc_regions: icc,
            gps_milli: None,
            unread: 0,
        };
        self
    }
    /// ExifTool's reading.
    fn et(mut self, a: &[&str], c: &[&str], i: &[&str]) -> Row {
        self.et = Et {
            artists: strings(a),
            creators: strings(c),
            icc: strings(i),
            gps_milli: None,
        };
        self
    }
    /// The GPS latitude each side reads, in thousandths of a degree.
    fn gps(mut self, ours: Option<i64>, et: Option<i64>) -> Row {
        self.ours.gps_milli = ours;
        self.et.gps_milli = et;
        self
    }
    fn warns(mut self, w: &[(&'static str, &'static str)]) -> Row {
        self.warns = w.to_vec();
        self
    }
    fn warns_more(mut self, w: &[(&'static str, &'static str)]) -> Row {
        self.warns.extend_from_slice(w);
        self
    }
    fn rel(mut self, r: Rel) -> Row {
        self.rel = r;
        self
    }
    fn read_exp_is(mut self, e: Exp) -> Row {
        self.exp_read = Some(e);
        self
    }

    /// Our reading and ExifTool's are the same: Artists, creators, ICC.
    fn both(self, a: &[&str], c: &[&str], i: &[&str], xmp: usize, icc: usize) -> Row {
        self.ours(a, c, i, xmp, icc).et(a, c, i)
    }
}

// ── The table ─────────────────────────────────────────────────────────────

const TESTER: &str = "Tester";

/// A file with one `Exif` item 2 holding `payload`.
fn exif_file(payload: Vec<u8>) -> Built {
    let mut s = Spec::new();
    s.item(Info::exif(2), payload);
    s.build()
}

/// A row for an `Exif` item 2 that is read: one block of `tiff`, Artist
/// `Tester`, no issue; ExifTool reads it too.
fn read_row(name: &'static str, id: &'static str, payload: Vec<u8>, tiff: Vec<u8>) -> Row {
    Row::new(name, id, exif_file(payload))
        .blocks(vec![Bk::ok(2, TESTER, tiff)])
        .both(&[TESTER], &[], &[], 0, 0)
}

/// A row for an `Exif` item 2 that gives a block whose TIFF is a fatal error.
fn err_row(name: &'static str, id: &'static str, payload: Vec<u8>, tiff: Vec<u8>) -> Row {
    Row::new(name, id, exif_file(payload))
        .blocks(vec![Bk::err(2, tiff)])
        .both(&[], &[], &[], 0, 0)
}

const GARBAGE: &[u8; 26] = b"garbage!garbage!garbage!ab";

fn exif_rows(v: &mut Vec<Row>) {
    let t = tester();
    v.push(read_row("p1", "P1", exif_item(0, &[], &t), t.clone()));
    v.push(read_row(
        "p2-apple",
        "P2",
        exif_item(6, b"Exif\0\0", &t),
        t.clone(),
    ));
    v.push(read_row("p3", "P3", exif_item(3, b"abc", &t), t.clone()));
    let be = tiff(false, TESTER);
    v.push(read_row("p4-be", "P4", exif_item(0, &[], &be), be.clone()));
    // No offset field: the TIFF starts at byte 0 (II, then MM).
    for (name, tf) in [("p5-ii", t.clone()), ("p5-mm", be.clone())] {
        v.push(
            read_row(name, "P5", tf.clone(), tf)
                .issues(vec![Ix::missing(2)])
                .warns(&[("Missing Exif header", "MissingExifOffset")]),
        );
    }
    // No offset field: `Exif\0\0`, then the TIFF.
    v.push(
        read_row("p6", "P6", [&b"Exif\0\0"[..], &t].concat(), t.clone())
            .issues(vec![Ix::missing(2)])
            .warns(&[("Missing Exif header size", "MissingExifOffset")]),
    );
    // Offset 0, then `Exif\0\0` and the TIFF: the TIFF data starts at the
    // header, which is not a TIFF.
    let after = [&b"Exif\0\0"[..], &t].concat();
    v.push(err_row(
        "p7",
        "P7",
        exif_item(0, &[], &after),
        after.clone(),
    ));
    // Offset 0 or 2, then 26 bytes of garbage.
    v.push(err_row(
        "p8-off0",
        "P8",
        exif_item(0, &[], GARBAGE),
        GARBAGE.to_vec(),
    ));
    v.push(err_row(
        "p8-off2",
        "P8",
        exif_item(2, &[], GARBAGE),
        GARBAGE[2..].to_vec(),
    ));
    // 4 + offset is the item's length: an empty TIFF.
    v.push(err_row("p9", "P9", exif_item(2, b"xy", &[]), Vec::new()));
    // Offset 4: the TIFF data starts inside the TIFF.
    v.push(err_row(
        "p10",
        "P10",
        exif_item(4, &[], &t),
        t[4..].to_vec(),
    ));
    // Items of 4, 5 and 8 bytes: `00000000 II*\0`.
    let full = exif_item(0, &[], b"II*\0");
    for (name, n) in [("p11-4", 4usize), ("p11-5", 5), ("p11-8", 8)] {
        v.push(err_row(
            name,
            "P11",
            full[..n].to_vec(),
            full[4..n].to_vec(),
        ));
    }
    // The TIFF data would start past the item's end.
    let one_past = exif_item(3, b"ab", &[]);
    let len = one_past.len();
    v.push(
        Row::new("p12-one-past", "P12", exif_file(one_past))
            .issues(vec![Ix::out(2, 3, len)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("Invalid EXIF header", "ExifOffsetOutOfRange")]),
    );
    let at500 = exif_item(500, &[], &t);
    let len = at500.len();
    v.push(
        Row::new("p12-500", "P12", exif_file(at500))
            .issues(vec![Ix::out(2, 500, len)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("Invalid EXIF header", "ExifOffsetOutOfRange")]),
    );
    let huge = exif_item(0xFFFF_FFF0, &[], &t);
    let len = huge.len();
    v.push(
        Row::new("p12-huge", "P12", exif_file(huge))
            .issues(vec![Ix::out(2, 0xFFFF_FFF0, len)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("Invalid EXIF header", "ExifOffsetOutOfRange")]),
    );
    // An item of 2 bytes: difference 4, ExifTool warns about XMP.
    v.push(
        Row::new("p13", "P13", exif_file(vec![0, 0]))
            .issues(vec![Ix::out(2, 0, 2)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("Invalid XMP", "none")]),
    );
}

/// A file with two `Exif` items, `(id, artist)` each, in `iinf` order.
fn two_exif(a: (u32, &'static str), b: (u32, &'static str)) -> Built {
    let mut s = Spec::new();
    s.item(Info::exif(a.0), exif_for(a.1));
    s.item(Info::exif(b.0), exif_for(b.1));
    s.build()
}

fn selection_rows(v: &mut Vec<Row>) {
    let t = tester();
    let tf = |a: &str| tiff(true, a);
    // S1: IDs 2 and 4.
    let b = two_exif((2, "First"), (4, "Second"));
    let at4 = b.layout.issue_at(0, 4);
    let _ = at4;
    v.push(
        Row::new("s1", "S1", b)
            .blocks(vec![
                Bk::ok(2, "First", tf("First")),
                Bk::ok(4, "Second", tf("Second")),
            ])
            .issues(vec![Ix::extra(4)])
            .both(&["First", "Second"], &[], &[], 0, 0),
    );
    // S2: IDs 5 then 4 in `iinf`; read in ID order.
    v.push(
        Row::new("s2", "S2", two_exif((5, "First"), (4, "Second")))
            .blocks(vec![
                Bk::ok(4, "Second", tf("Second")),
                Bk::ok(5, "First", tf("First")),
            ])
            .issues(vec![Ix::extra(5)])
            .both(&["Second", "First"], &[], &[], 0, 0)
            .warns(&[("out of order", "none")]),
    );
    // S3: no iref; a cdsc to a non-primary item; the Exif item is the pitm.
    let mut s = Spec::new();
    s.item(Info::exif(2), exif_for(TESTER));
    s.m().iref = Some(Vec::new());
    v.push(
        Row::new("s3-no-iref", "S3", s.build())
            .blocks(vec![Bk::ok(2, TESTER, t.clone())])
            .both(&[TESTER], &[], &[], 0, 0),
    );
    let mut s = Spec::new();
    s.item(Info::exif(2), exif_for(TESTER));
    s.item(Info::hvc1(3), hvc1_bytes());
    s.m().iref = Some(vec![(2, 3)]);
    v.push(
        Row::new("s3-cdsc-non-primary", "S3", s.build())
            .blocks(vec![Bk::ok(2, TESTER, t.clone())])
            .both(&[TESTER], &[], &[], 0, 0),
    );
    let mut s = Spec::new();
    s.item(Info::exif(2), exif_for(TESTER));
    s.m().pitm = 2;
    v.push(
        Row::new("s3-exif-is-primary", "S3", s.build())
            .blocks(vec![Bk::ok(2, TESTER, t.clone())])
            .both(&[TESTER], &[], &[], 0, 0),
    );
    // S4: the hidden flag.
    let mut s = Spec::new();
    s.item(Info::exif(2).hidden(), exif_for(TESTER));
    v.push(
        Row::new("s4", "S4", s.build())
            .blocks(vec![Bk::ok(2, TESTER, t.clone())])
            .both(&[TESTER], &[], &[], 0, 0),
    );
    // S5: protection index 1.
    let mut s = Spec::new();
    s.item(Info::exif(2).protected(1), exif_for(TESTER));
    v.push(
        Row::new("s5-exif", "S5", s.build())
            .issues(vec![Ix::protected(2, 1)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("protected", "ProtectedItem")]),
    );
    let mut s = Spec::new();
    s.item(Info::xmp(3).protected(1), xmp(TESTER));
    v.push(
        Row::new("s5-xmp", "S5", s.build())
            .issues(vec![Ix::protected(3, 1)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("protected", "ProtectedItem")]),
    );
    // S6: an item type `exif` (lower case) is not an Exif item.
    let mut s = Spec::new();
    s.item(Info::new(2, b"exif"), exif_for(TESTER));
    v.push(Row::new("s6", "S6", s.build()).both(&[], &[], &[], 0, 0));
    // S7: no iloc entry; an entry with no extents; an XMP item with no entry.
    let mut s = Spec::new();
    s.info_only(Info::exif(2));
    v.push(
        Row::new("s7-no-entry", "S7", s.build())
            .issues(vec![Ix::no_extents(2)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("No Extents", "NoItemExtents")]),
    );
    let mut s = Spec::new();
    s.located(Info::exif(2), 0, 0, Vec::new());
    v.push(
        Row::new("s7-zero-extents", "S7", s.build())
            .issues(vec![Ix::no_extents(2)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("No Extents", "NoItemExtents")]),
    );
    let mut s = Spec::new();
    s.info_only(Info::xmp(3));
    v.push(
        Row::new("s7-xmp-no-entry", "S7", s.build())
            .issues(vec![Ix::no_extents(3)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("No Extents", "NoItemExtents")]),
    );
    // S8: an iloc entry with no infe.
    let mut s = Spec::new();
    let ix = s.put(exif_for(TESTER));
    s.m().locs.push(Loc {
        id: 2,
        method: 0,
        dref: 0,
        exts: vec![ex(At::Payload(ix, 0), exif_for(TESTER).len() as u64)],
    });
    v.push(Row::new("s8", "S8", s.build()).both(&[], &[], &[], 0, 0));
    // S9: two infe for item 2, Exif and XMP, in both orders; the bytes are XMP.
    for (name, exif_first) in [("s9-exif-first", true), ("s9-mime-first", false)] {
        let mut s = Spec::new();
        let data = xmp(TESTER);
        let len = data.len();
        let (a, b) = if exif_first {
            (Info::exif(2), Info::xmp(2))
        } else {
            (Info::xmp(2), Info::exif(2))
        };
        s.item(a, data.clone());
        s.info_only(b);
        let off = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
        v.push(
            Row::new(name, "S9", s.build())
                .regions(vec![Rg::xmp(2, data)])
                .issues(vec![Ix::dup(2), Ix::out(2, off, len)])
                .both(&[], &[TESTER], &[], 1, 0)
                .warns(&[("out of order", "none")]),
        );
    }
    // S10: the same, and the bytes are TIFF: ExifTool reads them as XMP and
    // finds it empty; we also read them as Exif (difference 1).
    for (name, exif_first) in [("s10-exif-first", true), ("s10-mime-first", false)] {
        let mut s = Spec::new();
        let data = exif_for(TESTER);
        let (a, b) = if exif_first {
            (Info::exif(2), Info::xmp(2))
        } else {
            (Info::xmp(2), Info::exif(2))
        };
        s.item(a, data.clone());
        s.info_only(b);
        v.push(
            Row::new(name, "S10", s.build())
                .blocks(vec![Bk::ok(2, TESTER, t.clone())])
                .regions(vec![Rg::xmp(2, data)])
                .issues(vec![Ix::dup(2)])
                .ours(&[TESTER], &[], &[], 1, 0)
                .et(&[], &[], &[])
                .rel(Rel::OursReadsMore(1))
                .warns(&[("Empty XMP", "none"), ("out of order", "none")]),
        );
    }
    // S11: Exif in a second top-level meta, and in both.
    let mut s = Spec::new();
    s.metas.push(MetaSpec::base());
    let ix = s.put(exif_for("Second"));
    s.metas[1].infos.push(Info::exif(2));
    s.metas[1].locs.push(Loc {
        id: 2,
        method: 0,
        dref: 0,
        exts: vec![ex(At::Payload(ix, 0), exif_for("Second").len() as u64)],
    });
    v.push(
        Row::new("s11-second", "S11", s.build())
            .blocks(vec![Bk::ok(2, "Second", tf("Second")).meta(1)])
            .issues(vec![Ix::extra_meta(1)])
            .both(&["Second"], &[], &[], 0, 0),
    );
    let mut s = Spec::new();
    s.item(Info::exif(2), exif_for("First"));
    s.metas.push(MetaSpec::base());
    let ix = s.put(exif_for("Second"));
    s.metas[1].infos.push(Info::exif(2));
    s.metas[1].locs.push(Loc {
        id: 2,
        method: 0,
        dref: 0,
        exts: vec![ex(At::Payload(ix, 0), exif_for("Second").len() as u64)],
    });
    v.push(
        Row::new("s11-both", "S11", s.build())
            .blocks(vec![
                Bk::ok(2, "First", tf("First")),
                Bk::ok(2, "Second", tf("Second")).meta(1),
            ])
            .issues(vec![Ix::extra_meta(1), Ix::extra(2).meta(1)])
            .both(&["First", "Second"], &[], &[], 0, 0),
    );
}

/// The standard TIFF-bearing `Exif` item: `exif_for("Tester")`.
pub fn std_item() -> Vec<u8> {
    exif_for(TESTER)
}

fn location_rows(v: &mut Vec<Row>) {
    let t = tester();
    let item = std_item();
    let n = item.len() as u64;

    // L1: method 1, Exif and XMP in the idat.
    let mut s = Spec::new();
    s.m().idat = Some(item.clone());
    s.located(Info::exif(2), 1, 0, vec![ex(At::Idat(0), n)]);
    v.push(
        Row::new("l1-exif", "L1", s.build())
            .blocks(vec![Bk::ok(2, TESTER, t.clone())])
            .both(&[TESTER], &[], &[], 0, 0),
    );
    let x = xmp(TESTER);
    let mut s = Spec::new();
    s.m().idat = Some(x.clone());
    s.located(Info::xmp(3), 1, 0, vec![ex(At::Idat(0), x.len() as u64)]);
    v.push(
        Row::new("l1-xmp", "L1", s.build())
            .regions(vec![Rg::xmp(3, x.clone())])
            .both(&[], &[TESTER], &[], 1, 0),
    );
    // L2: method 1, two extents end to end.
    let mut s = Spec::new();
    s.m().idat = Some(item.clone());
    s.located(
        Info::exif(2),
        1,
        0,
        vec![ex(At::Idat(0), 10), ex(At::Idat(10), n - 10)],
    );
    v.push(
        Row::new("l2", "L2", s.build())
            .blocks(vec![Bk::ok(2, TESTER, t.clone())])
            .both(&[TESTER], &[], &[], 0, 0),
    );
    // L3: method 1, the length runs 50 past the idat's end.
    let mut s = Spec::new();
    s.m().idat = Some(item.clone());
    s.located(Info::exif(2), 1, 0, vec![ex(At::Idat(0), n + 50)]);
    v.push(
        Row::new("l3", "L3", s.build())
            .blocks(vec![Bk::ok(2, TESTER, t.clone())])
            .issues(vec![Ix::extent(2)])
            .both(&[TESTER], &[], &[], 0, 0),
    );
    // L4: method 1, the start is past the idat's end.
    let mut s = Spec::new();
    s.m().idat = Some(item.clone());
    s.located(Info::exif(2), 1, 0, vec![ex(At::Idat(n + 10), 10)]);
    v.push(
        Row::new("l4", "L4", s.build())
            .issues(vec![Ix::extent(2), Ix::empty(2)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("Invalid EXIF header", "EmptyItem")]),
    );
    // L5: method 1 and no idat.
    let mut s = Spec::new();
    s.located(Info::exif(2), 1, 0, vec![ex(At::Idat(0), n)]);
    v.push(
        Row::new("l5", "L5", s.build())
            .issues(vec![Ix::extent(2), Ix::empty(2)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("No 'idat'", "EmptyItem")]),
    );
    // L6: construction method 2.
    let mut s = Spec::new();
    let ix = s.put(item.clone());
    s.located(Info::exif(2), 2, 0, vec![ex(At::Payload(ix, 0), n)]);
    v.push(
        Row::new("l6-exif", "L6", s.build())
            .issues(vec![Ix::unsupported(2, 2, 0)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("construction method 2", "UnsupportedItemLocation")]),
    );
    let mut s = Spec::new();
    let ix = s.put(x.clone());
    s.located(
        Info::xmp(3),
        2,
        0,
        vec![ex(At::Payload(ix, 0), x.len() as u64)],
    );
    v.push(
        Row::new("l6-xmp", "L6", s.build())
            .issues(vec![Ix::unsupported(3, 2, 0)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("construction method 2", "UnsupportedItemLocation")]),
    );
    // L7: data reference index 1 (difference 3: ExifTool is silent).
    let mut s = Spec::new();
    let ix = s.put(item.clone());
    s.located(Info::exif(2), 0, 1, vec![ex(At::Payload(ix, 0), n)]);
    v.push(
        Row::new("l7-exif", "L7", s.build())
            .issues(vec![Ix::unsupported(2, 0, 1)])
            .both(&[], &[], &[], 0, 0),
    );
    let mut s = Spec::new();
    let ix = s.put(x.clone());
    s.located(
        Info::xmp(3),
        0,
        1,
        vec![ex(At::Payload(ix, 0), x.len() as u64)],
    );
    v.push(
        Row::new("l7-xmp", "L7", s.build())
            .issues(vec![Ix::unsupported(3, 0, 1)])
            .both(&[], &[], &[], 0, 0),
    );
    // L8: extents end to end in the mdat.
    for (name, cuts) in [
        ("l8-two-10", vec![10u64]),
        ("l8-two-12", vec![12]),
        ("l8-three", vec![10, 22]),
    ] {
        let mut s = Spec::new();
        let ix = s.put(item.clone());
        let mut exts = Vec::new();
        let mut from = 0u64;
        for c in cuts.iter().copied().chain(std::iter::once(n)) {
            exts.push(ex(At::Payload(ix, from), c - from));
            from = c;
        }
        s.located(Info::exif(2), 0, 0, exts);
        v.push(
            Row::new(name, "L8", s.build())
                .blocks(vec![Bk::ok(2, TESTER, t.clone())])
                .both(&[TESTER], &[], &[], 0, 0),
        );
    }
    // L9: two extents with a 12-byte gap, and in reverse file order. Split.
    let a = &item[..10];
    let b = &item[10..];
    let mut s = Spec::new();
    let ix = s.put([a, &[0x5A; 12][..], b].concat());
    s.located(
        Info::exif(2),
        0,
        0,
        vec![
            ex(At::Payload(ix, 0), 10),
            ex(At::Payload(ix, 22), b.len() as u64),
        ],
    );
    let joined = Exp {
        blocks: vec![Bk::ok(2, TESTER, t.clone()).joined()],
        regions: vec![],
        issues: vec![],
        unread: 0,
    };
    let refused = Exp {
        blocks: vec![],
        regions: vec![],
        issues: vec![Ix::fragmented(2, 2)],
        unread: 1,
    };
    v.push(
        Row::new("l9-gap", "L9", s.build())
            .blocks(joined.blocks.clone())
            .both(&[TESTER], &[], &[], 0, 0)
            .read_exp_is(refused.clone()),
    );
    let mut s = Spec::new();
    let ix = s.put([b, a].concat());
    s.located(
        Info::exif(2),
        0,
        0,
        vec![
            ex(At::Payload(ix, b.len() as u64), 10),
            ex(At::Payload(ix, 0), b.len() as u64),
        ],
    );
    v.push(
        Row::new("l9-reverse", "L9", s.build())
            .blocks(joined.blocks.clone())
            .both(&[TESTER], &[], &[], 0, 0)
            .read_exp_is(refused),
    );
    // L10: XMP in two extents with a 6-byte gap.
    let (xa, xb) = x.split_at(30);
    let mut s = Spec::new();
    let ix = s.put([xa, &[0x5A; 6][..], xb].concat());
    s.located(
        Info::xmp(3),
        0,
        0,
        vec![
            ex(At::Payload(ix, 0), 30),
            ex(At::Payload(ix, 36), xb.len() as u64),
        ],
    );
    v.push(
        Row::new("l10", "L10", s.build())
            .regions(vec![Rg::xmp(3, x.clone()).joined()])
            .both(&[], &[TESTER], &[], 1, 0)
            .read_exp_is(Exp {
                blocks: vec![],
                regions: vec![],
                issues: vec![Ix::fragmented(3, 2)],
                unread: 1,
            }),
    );
    // L11: the length runs past the end of the file by 1, 100, 1,000 and
    // 100,000 bytes; the item is last in the file, and then not last (a
    // 50-byte payload follows it). The bytes are cut at the end of the file.
    let filler: Vec<u8> = (0..50u8)
        .map(|i| i.wrapping_mul(3).wrapping_add(0x11))
        .collect();
    for over in [1u64, 100, 1_000, 100_000] {
        for last in [true, false] {
            let name: &'static str = match (over, last) {
                (1, true) => "l11-1-last",
                (1, false) => "l11-1-mid",
                (100, true) => "l11-100-last",
                (100, false) => "l11-100-mid",
                (1_000, true) => "l11-1000-last",
                (1_000, false) => "l11-1000-mid",
                (_, true) => "l11-100000-last",
                (_, false) => "l11-100000-mid",
            };
            let mut s = Spec::new();
            let ix = s.put(item.clone());
            let mut tiff_bytes = t.clone();
            let mut have = n;
            if !last {
                s.put(filler.clone());
                tiff_bytes.extend_from_slice(&filler);
                have += filler.len() as u64;
            }
            s.located(
                Info::exif(2),
                0,
                0,
                vec![ex(At::Payload(ix, 0), have + over)],
            );
            v.push(
                Row::new(name, "L11", s.build())
                    .blocks(vec![Bk::ok(2, TESTER, tiff_bytes)])
                    .issues(vec![Ix::extent(2)])
                    .both(&[TESTER], &[], &[], 0, 0),
            );
        }
    }
    // L12: the start is past the end of the file.
    let mut s = Spec::new();
    s.located(Info::exif(2), 0, 0, vec![ex(At::FromEof(100), 10)]);
    v.push(
        Row::new("l12", "L12", s.build())
            .issues(vec![Ix::extent(2), Ix::empty(2)])
            .both(&[], &[], &[], 0, 0),
    );
    // L13: length 0.
    let mut s = Spec::new();
    let ix = s.put(item.clone());
    s.located(Info::exif(2), 0, 0, vec![ex(At::Payload(ix, 0), 0)]);
    v.push(
        Row::new("l13-exif", "L13", s.build())
            .issues(vec![Ix::empty(2)])
            .both(&[], &[], &[], 0, 0),
    );
    let mut s = Spec::new();
    let ix = s.put(x.clone());
    s.located(Info::xmp(3), 0, 0, vec![ex(At::Payload(ix, 0), 0)]);
    v.push(
        Row::new("l13-xmp", "L13", s.build())
            .issues(vec![Ix::empty(3)])
            .both(&[], &[], &[], 0, 0),
    );
    // L14: the file is cut 20 bytes into the Exif item.
    let mut s = Spec::new();
    let ix = s.item(Info::exif(2), item.clone());
    let full = s.build();
    let cut_at = full.layout.payload_at[ix] + 20;
    let built = Built {
        bytes: full.bytes[..cut_at].to_vec(),
        layout: full.layout.clone(),
    };
    v.push(
        Row::new("l14", "L14", built)
            .blocks(vec![Bk::new(2, T::Err, item[4..20].to_vec())])
            .issues(vec![Ix::extent(2), Ix::name("Truncated")])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("Bad IFD0 directory", "none"), ("Truncated 'mdat'", "none")]),
    );
}

/// A file with one XMP item 3: `info`, holding `data`.
fn xmp_file(info: Info, data: Vec<u8>) -> Built {
    let mut s = Spec::new();
    s.item(info, data);
    s.build()
}

fn xmp_rows(v: &mut Vec<Row>) {
    let x = xmp(TESTER);
    // X1
    v.push(
        Row::new("x1", "X1", xmp_file(Info::xmp(3), x.clone()))
            .regions(vec![Rg::xmp(3, x.clone())])
            .both(&[], &[TESTER], &[], 1, 0),
    );
    // X2: content types ExifTool does not read as XMP.
    for (name, ct) in [
        ("x2-upper", "APPLICATION/RDF+XML"),
        ("x2-charset", "application/rdf+xml; charset=utf-8"),
        ("x2-trailing-space", "application/rdf+xml "),
        ("x2-application-xml", "application/xml"),
        ("x2-text-xml", "text/xml"),
        ("x2-empty", ""),
    ] {
        v.push(
            Row::new(name, "X2", xmp_file(Info::mime(3, ct), x.clone())).both(&[], &[], &[], 0, 0),
        );
    }
    // X3: item type `XMP `; `mime` `application/exif` holding a TIFF.
    v.push(
        Row::new(
            "x3-xmp-type",
            "X3",
            xmp_file(Info::new(3, b"XMP "), x.clone()),
        )
        .both(&[], &[], &[], 0, 0),
    );
    v.push(
        Row::new(
            "x3-mime-exif",
            "X3",
            xmp_file(Info::mime(3, "application/exif"), std_item()),
        )
        .both(&[], &[], &[], 0, 0),
    );
    // X4: two XMP items.
    let mut s = Spec::new();
    s.item(Info::xmp(3), xmp("First"));
    s.item(Info::xmp(4), xmp("Second"));
    v.push(
        Row::new("x4", "X4", s.build())
            .regions(vec![Rg::xmp(3, xmp("First")), Rg::xmp(4, xmp("Second"))])
            .both(&[], &["First", "Second"], &[], 2, 0),
    );
    // X5: `deflate` over a real zlib stream: located, not inflated (difference 2).
    let z = zlib_stored(&x);
    v.push(
        Row::new(
            "x5",
            "X5",
            xmp_file(Info::xmp(3).encoding("deflate"), z.clone()),
        )
        .regions(vec![Rg::xmp(3, z).enc("deflate")])
        .ours(&[], &[], &[], 1, 0)
        .et(&[], &[TESTER], &[])
        .rel(Rel::LocatedNotDecoded(2)),
    );
    // X6: `deflate` over raw deflate, and over plain XMP.
    let raw = deflate_stored(&x);
    v.push(
        Row::new(
            "x6-raw",
            "X6",
            xmp_file(Info::xmp(3).encoding("deflate"), raw.clone()),
        )
        .regions(vec![Rg::xmp(3, raw).enc("deflate")])
        .both(&[], &[], &[], 1, 0)
        .warns(&[("inflating", "none")]),
    );
    v.push(
        Row::new(
            "x6-plain",
            "X6",
            xmp_file(Info::xmp(3).encoding("deflate"), x.clone()),
        )
        .regions(vec![Rg::xmp(3, x.clone()).enc("deflate")])
        .both(&[], &[], &[], 1, 0)
        .warns(&[("inflating", "none")]),
    );
    // X7: `gzip` and an unknown encoding.
    for (name, enc) in [("x7-gzip", "gzip"), ("x7-x", "x")] {
        v.push(
            Row::new(name, "X7", xmp_file(Info::xmp(3).encoding(enc), x.clone()))
                .regions(vec![Rg::xmp(3, x.clone()).enc(enc)])
                .both(&[], &[], &[], 1, 0)
                .warns(&[("Can't currently decode", "none")]),
        );
    }
    // X8: an encoding that is present and empty is none.
    v.push(
        Row::new("x8", "X8", xmp_file(Info::xmp(3).encoding(""), x.clone()))
            .regions(vec![Rg::xmp(3, x.clone())])
            .both(&[], &[TESTER], &[], 1, 0),
    );
}

/// A file whose first `meta` has these `colr` boxes.
fn colr_file(colrs: Vec<Vec<u8>>) -> Built {
    let mut s = Spec::new();
    s.m().colrs = colrs;
    s.build()
}

fn icc_rows(v: &mut Vec<Row>) {
    let a = icc("abcd");
    let b = icc("efgh");
    // C1: `prof` and `rICC`.
    v.push(
        Row::new("c1-prof", "C1", colr_file(vec![colr(b"prof", &a)]))
            .regions(vec![Rg::icc(0, b"prof", a.clone())])
            .both(&[], &[], &["abcd"], 0, 1),
    );
    v.push(
        Row::new("c1-ricc", "C1", colr_file(vec![colr(b"rICC", &a)]))
            .regions(vec![Rg::icc(0, b"rICC", a.clone())])
            .both(&[], &[], &["abcd"], 0, 1),
    );
    // C2: two profiles, in box order.
    v.push(
        Row::new(
            "c2-prof-prof",
            "C2",
            colr_file(vec![colr(b"prof", &a), colr(b"prof", &b)]),
        )
        .regions(vec![
            Rg::icc(0, b"prof", a.clone()),
            Rg::icc(1, b"prof", b.clone()),
        ])
        .both(&[], &[], &["abcd", "efgh"], 0, 2),
    );
    v.push(
        Row::new(
            "c2-ricc-prof",
            "C2",
            colr_file(vec![colr(b"rICC", &a), colr(b"prof", &b)]),
        )
        .regions(vec![
            Rg::icc(0, b"rICC", a.clone()),
            Rg::icc(1, b"prof", b.clone()),
        ])
        .both(&[], &[], &["abcd", "efgh"], 0, 2),
    );
    // C3: an `nclx` before a profile; an `nclx` alone.
    v.push(
        Row::new(
            "c3-nclx-prof",
            "C3",
            colr_file(vec![nclx(), colr(b"prof", &a)]),
        )
        .regions(vec![Rg::icc(1, b"prof", a.clone())])
        .both(&[], &[], &["abcd"], 0, 1),
    );
    v.push(Row::new("c3-nclx-only", "C3", colr_file(vec![nclx()])).both(&[], &[], &[], 0, 0));
    // C4: an empty body; a `colr` of 2 bytes.
    v.push(
        Row::new("c4-empty", "C4", colr_file(vec![colr(b"prof", &[])])).both(&[], &[], &[], 0, 0),
    );
    v.push(
        Row::new("c4-short", "C4", colr_file(vec![h::bx(b"colr", b"pr")])).both(
            &[],
            &[],
            &[],
            0,
            0,
        ),
    );
    // C5: a junk body of 20 bytes; a profile with 12 trailing bytes.
    let junk: Vec<u8> = (0..20u8)
        .map(|i| i.wrapping_mul(13).wrapping_add(0x41))
        .collect();
    v.push(
        Row::new("c5-junk", "C5", colr_file(vec![colr(b"prof", &junk)]))
            .regions(vec![Rg::icc(0, b"prof", junk.clone())])
            .both(&[], &[], &[], 0, 1)
            .warns(&[("Bad length", "none")]),
    );
    let trailing = [a.clone(), (0..12u8).map(|i| 0xA0 + i).collect()].concat();
    v.push(
        Row::new(
            "c5-trailing",
            "C5",
            colr_file(vec![colr(b"prof", &trailing)]),
        )
        .regions(vec![Rg::icc(0, b"prof", trailing.clone())])
        .both(&[], &[], &["abcd"], 0, 1)
        .warns(&[("Bad length", "none")]),
    );
    // C6: a profile in a second `meta` with no `ipma`; and in both.
    let mut s = Spec::new();
    let mut second = MetaSpec::base();
    second.colrs = vec![colr(b"prof", &a)];
    second.ipma = false;
    s.metas.push(second);
    v.push(
        Row::new("c6-second", "C6", s.build())
            .regions(vec![Rg::icc(0, b"prof", a.clone()).meta(1)])
            .issues(vec![Ix::extra_meta(1)])
            .both(&[], &[], &["abcd"], 0, 1),
    );
    let mut s = Spec::new();
    s.m().colrs = vec![colr(b"prof", &b)];
    let mut second = MetaSpec::base();
    second.colrs = vec![colr(b"prof", &a)];
    second.ipma = false;
    s.metas.push(second);
    v.push(
        Row::new("c6-both", "C6", s.build())
            .regions(vec![
                Rg::icc(0, b"prof", b.clone()),
                Rg::icc(0, b"prof", a.clone()).meta(1),
            ])
            .issues(vec![Ix::extra_meta(1)])
            .both(&[], &[], &["efgh", "abcd"], 0, 2),
    );
}

fn real_rows(v: &mut Vec<Row>) {
    let mut bare = Row::new(
        "real-sips-bare",
        "R",
        Built {
            bytes: h::SIPS_BARE.to_vec(),
            layout: Layout::default(),
        },
    )
    .both(&[], &[], &[], 0, 0);
    bare.real = true;
    v.push(bare);
    let mut both = Row::new(
        "real-sips-exif-xmp",
        "R",
        Built {
            bytes: h::SIPS_EXIF_XMP.to_vec(),
            layout: Layout::default(),
        },
    )
    .both(&[TESTER], &[TESTER], &[], 1, 0);
    both.real = true;
    both.ours.gps_milli = Some(48_850);
    both.et.gps_milli = Some(48_850);
    v.push(both);
}

/// Cases DEC-026 is silent on (the SPEC-061 build's "decided where the DEC is
/// silent" list): each is measured with ExifTool and recorded, so the record
/// decides. Row ids `Z1` and up.
fn silent_rows(v: &mut Vec<Row>) {
    let t = tester();
    let item = std_item();
    let n = item.len() as u64;
    let x = xmp(TESTER);
    // Z1: a protected Exif item with no `iloc` entry (which check comes first).
    let mut s = Spec::new();
    s.info_only(Info::exif(2).protected(1));
    v.push(
        Row::new("z1-protected-no-entry", "Z1", s.build())
            .issues(vec![Ix::protected(2, 1)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("protected", "ProtectedItem")]),
    );
    // Z2: a protected Exif item in construction method 2.
    let mut s = Spec::new();
    let ix = s.put(item.clone());
    s.located(
        Info::exif(2).protected(1),
        2,
        0,
        vec![ex(At::Payload(ix, 0), n)],
    );
    v.push(
        Row::new("z2-protected-method-2", "Z2", s.build())
            .issues(vec![Ix::unsupported(2, 2, 0)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("construction method 2", "UnsupportedItemLocation")]),
    );
    // Z3: two `infe` for item 2, Exif and XMP, one of them protected; the
    // bytes are XMP.
    for (name, first_is_exif, exif_prot, mime_prot) in [
        ("z3-exif-open-mime-protected", true, 0u16, 1u16),
        ("z3-mime-protected-exif-open", false, 0, 1),
        ("z3-mime-open-exif-protected", false, 1, 0),
        ("z3-exif-protected-mime-open", true, 1, 0),
    ] {
        let mut s = Spec::new();
        let (a, b) = if first_is_exif {
            (
                Info::exif(2).protected(exif_prot),
                Info::xmp(2).protected(mime_prot),
            )
        } else {
            (
                Info::xmp(2).protected(mime_prot),
                Info::exif(2).protected(exif_prot),
            )
        };
        s.item(a, x.clone());
        s.info_only(b);
        let off = u32::from_be_bytes([x[0], x[1], x[2], x[3]]);
        // The item's protection is that of its last `infe` (measured).
        let last_prot = if first_is_exif { mime_prot } else { exif_prot };
        let row = Row::new(name, "Z3", s.build());
        v.push(
            if last_prot == 0 {
                row.regions(vec![Rg::xmp(2, x.clone())])
                    .issues(vec![Ix::dup(2), Ix::out(2, off, x.len())])
                    .both(&[], &[TESTER], &[], 1, 0)
            } else {
                row.issues(vec![Ix::dup(2), Ix::protected(2, 1)])
                    .both(&[], &[], &[], 0, 0)
                    .warns(&[("protected", "ProtectedItem")])
            }
            .warns_more(&[("out of order", "none")]),
        );
    }
    // Z4: a zero-length extent between two extents that are end to end.
    let mut s = Spec::new();
    let ix = s.put(item.clone());
    s.located(
        Info::exif(2),
        0,
        0,
        vec![
            ex(At::Payload(ix, 0), 10),
            ex(At::Payload(ix, 3), 0),
            ex(At::Payload(ix, 10), n - 10),
        ],
    );
    v.push(
        Row::new("z4-zero-extent-between", "Z4", s.build())
            .blocks(vec![Bk::ok(2, TESTER, t.clone())])
            .ours(&[TESTER], &[], &[], 0, 0)
            .et(&[], &[], &[])
            .rel(Rel::OursReadsMore(7)),
    );
    // Z5: the first Exif item has no extents; the second is read.
    let mut s = Spec::new();
    s.info_only(Info::exif(2));
    s.item(Info::exif(4), item.clone());
    v.push(
        Row::new("z5-first-exif-no-extents", "Z5", s.build())
            .blocks(vec![Bk::ok(4, TESTER, t.clone())])
            .issues(vec![Ix::no_extents(2), Ix::extra(4)])
            .both(&[TESTER], &[], &[], 0, 0)
            .warns(&[("No Extents", "NoItemExtents")]),
    );
    // Z6: the first extent starts past the end of the file; the second is whole.
    let mut s = Spec::new();
    let ix = s.put(item.clone());
    s.located(
        Info::exif(2),
        0,
        0,
        vec![ex(At::FromEof(100), 10), ex(At::Payload(ix, 0), n)],
    );
    v.push(
        Row::new("z6-first-extent-past-eof", "Z6", s.build())
            .blocks(vec![Bk::ok(2, TESTER, t.clone())])
            .issues(vec![Ix::extent(2)])
            .ours(&[TESTER], &[], &[], 0, 0)
            .et(&[], &[], &[])
            .rel(Rel::OursReadsMore(8)),
    );
    // Z7: the second extent starts past the end of the file.
    let mut s = Spec::new();
    let ix = s.put(item.clone());
    s.located(
        Info::exif(2),
        0,
        0,
        vec![ex(At::Payload(ix, 0), n), ex(At::FromEof(100), 10)],
    );
    v.push(
        Row::new("z7-second-extent-past-eof", "Z7", s.build())
            .blocks(vec![Bk::ok(2, TESTER, t.clone())])
            .issues(vec![Ix::extent(2)])
            .both(&[TESTER], &[], &[], 0, 0),
    );
    // Z8: the first extent has length 0; the second is whole.
    let mut s = Spec::new();
    let ix = s.put(item.clone());
    s.located(
        Info::exif(2),
        0,
        0,
        vec![ex(At::Payload(ix, 0), 0), ex(At::Payload(ix, 0), n)],
    );
    v.push(
        Row::new("z8-first-extent-length-0", "Z8", s.build())
            .blocks(vec![Bk::ok(2, TESTER, t.clone())])
            .ours(&[TESTER], &[], &[], 0, 0)
            .et(&[], &[], &[])
            .rel(Rel::OursReadsMore(7)),
    );
    // Z9: a protected Exif item with a data reference index; construction
    // method 2 and no extents.
    let mut s = Spec::new();
    let ix = s.put(item.clone());
    s.located(
        Info::exif(2).protected(1),
        0,
        1,
        vec![ex(At::Payload(ix, 0), n)],
    );
    v.push(
        Row::new("z9-protected-dref", "Z9", s.build())
            .issues(vec![Ix::protected(2, 1)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("protected", "ProtectedItem")]),
    );
    let mut s = Spec::new();
    s.located(Info::exif(2), 2, 0, Vec::new());
    v.push(
        Row::new("z9-method-2-no-extents", "Z9", s.build())
            .issues(vec![Ix::unsupported(2, 2, 0)])
            .both(&[], &[], &[], 0, 0)
            .warns(&[("construction method 2", "UnsupportedItemLocation")]),
    );
    // Z11: two `iloc` entries for item 2; the last one is the location
    // (DEC-025 clarification 5).
    let mut s = Spec::new();
    let first = exif_for("First");
    let second = exif_for("Second");
    let fa = s.put(first.clone());
    let fb = s.put(second.clone());
    s.located(
        Info::exif(2),
        0,
        0,
        vec![ex(At::Payload(fa, 0), first.len() as u64)],
    );
    s.m().locs.push(Loc {
        id: 2,
        method: 0,
        dref: 0,
        exts: vec![ex(At::Payload(fb, 0), second.len() as u64)],
    });
    v.push(
        Row::new("z11-duplicate-iloc", "Z11", s.build())
            .blocks(vec![Bk::ok(2, "Second", tiff(true, "Second"))])
            .issues(vec![Ix::name("DuplicateItem")])
            .both(&["Second"], &[], &[], 0, 0),
    );
    // Z10: a data reference index and no extents.
    let mut s = Spec::new();
    s.located(Info::exif(2), 0, 1, Vec::new());
    v.push(
        Row::new("z10-dref-no-extents", "Z10", s.build())
            .issues(vec![Ix::unsupported(2, 0, 1)])
            .both(&[], &[], &[], 0, 0),
    );
    // Z12: 16 valid Exif items, then item 18 with two `infe`, Exif and XMP,
    // whose bytes are XMP. The 18th is over the cap, so its Exif is flagged
    // `TooManyExifBlocks` and not tried; its XMP is still read.
    let mut s = Spec::new();
    for id in 2..=17u32 {
        s.item(Info::exif(id), exif_for(&format!("Art{id:02}")));
    }
    s.item(Info::exif(18), x.clone());
    s.info_only(Info::xmp(18));
    let mut exp = exif_run_exp(&[Eb::Valid; 17]);
    exp.issues.insert(0, Ix::dup(18));
    exp.regions = vec![Rg::xmp(18, x.clone())];
    let arts: Vec<String> = (2..=17).map(|id| format!("Art{id:02}")).collect();
    let mut row = Row::new("z12-both-kinds-over-cap", "Z12", s.build())
        .both(&[], &[TESTER], &[], 1, 0)
        .warns(&[("out of order", "none")]);
    row.ours.artists = arts.clone();
    row.ours.unread = 1;
    row.et.artists = arts;
    row.exp = exp;
    v.push(row);
}

/// Leak a name, so a generated Artist is the `&'static str` a block wants.
fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// The GPS latitude of `tiff_gps`, in thousandths of a degree.
const GPS_MILLI: Option<i64> = Some(48_850);

/// One Exif item of a run: what its bytes are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Eb {
    /// A valid TIFF, Artist `Art<id>` (two digits: ExifTool reads a string of
    /// 4 bytes or fewer from the value field, so the text must be longer).
    Valid,
    /// 4 offset bytes of 0 and `garbage!`: the TIFF parse is fatal.
    Junk,
    /// A valid TIFF with GPS, Artist `Hidden`.
    Gps,
    /// No `iloc` entry: `NoItemExtents`.
    Unlocated,
    /// A protected item (index 1) with no `iloc` entry: `ProtectedItem`.
    Protected,
}

/// A file with Exif items 2, 3, ... of the given kinds, each in a payload of
/// its own.
pub fn exif_run(kinds: &[Eb]) -> Built {
    let mut s = Spec::new();
    for (k, kind) in kinds.iter().enumerate() {
        let id = 2 + k as u32;
        match kind {
            Eb::Valid => {
                s.item(Info::exif(id), exif_for(&format!("Art{id:02}")));
            }
            Eb::Junk => {
                s.item(Info::exif(id), exif_item(0, &[], b"garbage!"));
            }
            Eb::Gps => {
                s.item(Info::exif(id), exif_item(0, &[], &tiff_gps("Hidden")));
            }
            Eb::Unlocated => s.info_only(Info::exif(id)),
            Eb::Protected => s.info_only(Info::exif(id).protected(1)),
        }
    }
    s.build()
}

/// The expected blocks and issues of `exif_run(kinds)` under the DEC-026
/// cap, typed by hand from the rules (not from the library): the first 16
/// blocks that parse count; an item after that is flagged `TooManyExifBlocks`
/// and not read; every other item after the first has `ExtraExif`.
pub fn exif_run_exp(kinds: &[Eb]) -> Exp {
    let mut exp = Exp::default();
    let mut parsed = 0usize;
    for (k, kind) in kinds.iter().enumerate() {
        let id = 2 + k as u32;
        if parsed >= 16 {
            exp.issues.push(Ix::too_many(id));
            exp.unread += 1;
            continue;
        }
        if k > 0 {
            exp.issues.push(Ix::extra(id));
        }
        match kind {
            Eb::Valid => {
                exp.blocks.push(Bk::ok(
                    id,
                    leak(format!("Art{id:02}")),
                    tiff(true, &format!("Art{id:02}")),
                ));
                parsed += 1;
            }
            Eb::Junk => exp.blocks.push(Bk::err(id, b"garbage!".to_vec())),
            Eb::Gps => {
                exp.blocks.push(Bk::ok(id, "Hidden", tiff_gps("Hidden")));
                parsed += 1;
            }
            Eb::Unlocated => exp.issues.push(Ix::no_extents(id)),
            Eb::Protected => exp.issues.push(Ix::protected(id, 1)),
        }
    }
    exp
}

/// A split item: `a`, a gap of `gap` junk bytes, `b`, in one payload; the
/// extents list `a` then `b`. Returns the payload index.
fn split_with_gap(s: &mut Spec, a: &[u8], b: &[u8], gap: usize) -> (usize, Vec<Ex>) {
    let ix = s.put([a, &vec![0x47u8; gap][..], b].concat());
    let exts = vec![
        ex(At::Payload(ix, 0), a.len() as u64),
        ex(At::Payload(ix, (a.len() + gap) as u64), b.len() as u64),
    ];
    (ix, exts)
}

/// The V rows (SPEC-061 verify, round 1): the shapes the build read less on.
fn verify_rows(v: &mut Vec<Row>) {
    let x = xmp(TESTER);
    // V1: XMP in an `infe` of version 1 and 0 (content type
    // `application/rdf+xml`, no item type), and version 1 split in reverse
    // file order.
    for (name, ver) in [("v1-infe-v1-xmp", 1u8), ("v1-infe-v0-xmp", 0)] {
        let mut s = Spec::new();
        s.item(Info::legacy(3, ver, "", Some(h::XMP_TYPE)), x.clone());
        v.push(
            Row::new(name, "V1", s.build())
                .regions(vec![Rg::xmp(3, x.clone())])
                .both(&[], &[TESTER], &[], 1, 0),
        );
    }
    let (xa, xb) = x.split_at(200);
    let mut s = Spec::new();
    let ix = s.put([xb, xa].concat());
    s.located(
        Info::legacy(3, 1, "", Some(h::XMP_TYPE)),
        0,
        0,
        vec![
            ex(At::Payload(ix, xb.len() as u64), xa.len() as u64),
            ex(At::Payload(ix, 0), xb.len() as u64),
        ],
    );
    v.push(
        Row::new("v1-infe-v1-xmp-split", "V1", s.build())
            .regions(vec![Rg::xmp(3, x.clone()).joined()])
            .both(&[], &[TESTER], &[], 1, 0)
            .read_exp_is(Exp {
                blocks: vec![],
                regions: vec![],
                issues: vec![Ix::fragmented(3, 2)],
                unread: 1,
            }),
    );
    // V2: version 1 with `application/xml`; version 0 named `Exif` (a
    // version below 2 has no item type, so it is never Exif).
    let mut s = Spec::new();
    s.item(Info::legacy(3, 1, "", Some("application/xml")), x.clone());
    v.push(Row::new("v2-infe-v1-application-xml", "V2", s.build()).both(&[], &[], &[], 0, 0));
    let mut s = Spec::new();
    s.item(Info::legacy(2, 0, "Exif", None), exif_for(TESTER));
    v.push(Row::new("v2-infe-v0-named-exif", "V2", s.build()).both(&[], &[], &[], 0, 0));

    // V3: 16 Exif items that are not read, then a 17th with GPS.
    for (name, first) in [
        ("v3-16-unlocated-then-gps", Eb::Unlocated),
        ("v3-16-protected-then-gps", Eb::Protected),
    ] {
        let mut kinds = vec![first; 16];
        kinds.push(Eb::Gps);
        let exp = exif_run_exp(&kinds);
        let warn = if first == Eb::Unlocated {
            ("No Extents", "NoItemExtents")
        } else {
            ("protected", "ProtectedItem")
        };
        let mut row = Row::new(name, "V3", exif_run(&kinds))
            .both(&["Hidden"], &[], &[], 0, 0)
            .gps(GPS_MILLI, GPS_MILLI)
            .warns(&[warn]);
        row.exp = exp;
        v.push(row);
    }
    // V4: 16 junk Exif items (a fatal TIFF error each), then a 17th with GPS.
    let mut kinds = vec![Eb::Junk; 16];
    kinds.push(Eb::Gps);
    let mut row = Row::new("v4-16-junk-then-gps", "V4", exif_run(&kinds))
        .both(&["Hidden"], &[], &[], 0, 0)
        .gps(GPS_MILLI, GPS_MILLI);
    row.exp = exif_run_exp(&kinds);
    v.push(row);
    // V5: 17 valid Exif items, GPS in the last: 16 blocks and the 17th is
    // flagged (difference 9). ExifTool reads all 17 Artists and the GPS.
    let mut kinds = vec![Eb::Valid; 16];
    kinds.push(Eb::Gps);
    let mut row = Row::new("v5-17-valid-gps-last", "V5", exif_run(&kinds))
        .rel(Rel::OursReadsLess(9))
        .gps(None, GPS_MILLI);
    row.exp = exif_run_exp(&kinds);
    let first16: Vec<String> = (2..=17).map(|id| format!("Art{id:02}")).collect();
    row.ours.artists = first16.clone();
    row.ours.unread = 1;
    row.et.artists = first16.into_iter().chain(["Hidden".to_string()]).collect();
    v.push(row);

    // V6: a split XMP decoy that would use up the budget, item 2, then a
    // split Exif item 3 with GPS. The Exif item is joined first (read); the
    // decoy is refused (difference 10).
    let build_v6 = |decoy_len: u64| {
        let mut s = Spec::new();
        let decoy = xmp("Decoy");
        let (da, db) = decoy.split_at(200);
        let dix = s.put([db, da].concat());
        let mut dext = vec![
            ex(At::Payload(dix, db.len() as u64), da.len() as u64),
            ex(At::Payload(dix, 0), db.len() as u64),
        ];
        dext.push(ex(At::Raw(0), decoy_len - decoy.len() as u64));
        s.located(Info::xmp(2), 0, 0, dext);
        let item = exif_item(0, &[], &tiff_gps("Hidden"));
        let (ia, ib) = item.split_at(item.len() / 2);
        let (_, exts) = split_with_gap(&mut s, ia, ib, 4);
        s.located(Info::exif(3), 0, 0, exts);
        (s, item.len() as u64)
    };
    let len = build_v6(1000).0.build().bytes.len() as u64;
    let (s, item_len) = build_v6(len - 10);
    let built = s.build();
    assert_eq!(
        built.bytes.len() as u64,
        len,
        "the lengths do not move the file"
    );
    let tf = tiff_gps("Hidden");
    let mut row = Row::new("v6-xmp-decoy-then-split-exif", "V6", built)
        .ours(&["Hidden"], &[], &[], 0, 0)
        .et(&["Hidden"], &["Decoy", "Decoy"], &[])
        .rel(Rel::OursReadsLess(10))
        .gps(GPS_MILLI, GPS_MILLI);
    row.ours.unread = 1;
    row.exp = Exp {
        blocks: vec![Bk::ok(3, "Hidden", tf).joined()],
        regions: vec![],
        issues: vec![Ix::too_large(2, len - 10, len - item_len)],
        unread: 1,
    };
    row.exp_read = Some(Exp {
        blocks: vec![],
        regions: vec![],
        issues: vec![Ix::fragmented(2, 3), Ix::fragmented(3, 2)],
        unread: 2,
    });
    v.push(row);

    // V7: one extent listed twice, over half the file: an Exif item with GPS
    // (an Artist of 600 characters), and an XMP item (a creator of 600).
    let long = "H".repeat(600);
    let mut s = Spec::new();
    let item = exif_item(0, &[], &tiff_gps(&long));
    let ix = s.put(item.clone());
    let l = item.len() as u64;
    s.located(
        Info::exif(2),
        0,
        0,
        vec![ex(At::Payload(ix, 0), l), ex(At::Payload(ix, 0), l)],
    );
    let built = s.build();
    let len = built.bytes.len() as u64;
    assert!(2 * l > len, "the item listed twice must pass the budget");
    let mut row = Row::new("v7-exif-extent-twice", "V7", built)
        .ours(&[], &[], &[], 0, 0)
        .et(&[leak(long.clone())], &[], &[])
        .rel(Rel::OursReadsLess(10))
        .gps(None, GPS_MILLI);
    row.ours.unread = 1;
    row.exp.unread = 1;
    row.exp.issues = vec![Ix::too_large(2, 2 * l, len)];
    row.exp_read = Some(Exp {
        blocks: vec![],
        regions: vec![],
        issues: vec![Ix::fragmented(2, 2)],
        unread: 1,
    });
    v.push(row);
    let big = xmp(&long);
    let mut s = Spec::new();
    let ix = s.put(big.clone());
    let l = big.len() as u64;
    s.located(
        Info::xmp(3),
        0,
        0,
        vec![ex(At::Payload(ix, 0), l), ex(At::Payload(ix, 0), l)],
    );
    let built = s.build();
    let len = built.bytes.len() as u64;
    assert!(2 * l > len, "the item listed twice must pass the budget");
    let mut row = Row::new("v7-xmp-extent-twice", "V7", built)
        .ours(&[], &[], &[], 0, 0)
        .et(&[], &[leak(long.clone()), leak(long)], &[])
        .rel(Rel::OursReadsLess(10));
    row.ours.unread = 1;
    row.exp.unread = 1;
    row.exp.issues = vec![Ix::too_large(3, 2 * l, len)];
    row.exp_read = Some(Exp {
        blocks: vec![],
        regions: vec![],
        issues: vec![Ix::fragmented(3, 2)],
        unread: 1,
    });
    v.push(row);

    // V8: 600 Exif items with no `iloc` entry (two issues each, `ExtraExif`
    // and `NoItemExtents`), then 16 valid ones, then one with GPS. The 17th
    // parsed block is refused (difference 9), but the 1,024-issue cap is
    // full long before it: the list ends in `TooManyIssues` and holds no
    // `TooManyExifBlocks`. Only `unread_items()` says the item was not read.
    // ExifTool reads all 16 Artists, `Hidden` and the GPS.
    let mut kinds = vec![Eb::Unlocated; 600];
    kinds.extend([Eb::Valid; 16]);
    kinds.push(Eb::Gps);
    let mut exp = exif_run_exp(&kinds);
    // The cap is MAX_HEIC_ISSUES, typed again: the 1,024th issue is the last
    // kept, and the next one is replaced by one `TooManyIssues`.
    exp.issues.truncate(1_024);
    exp.issues.push(Ix::name("TooManyIssues"));
    assert_eq!(exp.unread, 1, "the GPS item is the only one refused");
    let first16: Vec<String> = (602..=617).map(|id| format!("Art{id:02}")).collect();
    let mut row = Row::new("v8-issue-cap-hides-the-flag", "V8", exif_run(&kinds))
        .rel(Rel::OursReadsLess(9))
        .gps(None, GPS_MILLI)
        .warns(&[("No Extents", "NoItemExtents")]);
    row.exp = exp;
    row.ours.artists = first16.clone();
    row.ours.unread = 1;
    row.et.artists = first16.into_iter().chain(["Hidden".to_string()]).collect();
    v.push(row);
}

// ── iloc field sizes (SPEC-064, DEC-025 amendment) ──

/// A file with one `Exif` item 2 (the usual payload) located through an
/// `iloc` written as `cfg`. The extent starts `below` bytes under the item,
/// for a row whose base offset makes up the difference.
fn size_file(cfg: IlocCfg, below: u64) -> Built {
    let item = std_item();
    let n = item.len() as u64;
    let mut s = Spec::new();
    let ix = s.put(item);
    s.located(Info::exif(2), 0, 0, vec![ex(At::Below(ix, 0, below), n)]);
    s.m().iloc = cfg;
    s.build()
}

/// A size row whose item is read: block, Artist `Tester`, ExifTool too, and
/// the named walker issues in order.
fn size_read_row(
    name: &'static str,
    id: &'static str,
    cfg: IlocCfg,
    below: u64,
    issues: &[&'static str],
) -> Row {
    Row::new(name, id, size_file(cfg, below))
        .blocks(vec![Bk::ok(2, TESTER, tester())])
        .issues(issues.iter().map(|n| Ix::name(n)).collect())
        .both(&[TESTER], &[], &[], 0, 0)
}

const NONSTANDARD: &str = "NonstandardIlocFieldSize";

/// Rows `FI1` to `FL1`: every size ExifTool 13.55 reads through (the measured
/// table of SPEC-064, where they are `I1` to `L1`; the group letter `F` keeps
/// them from `X1` and `L1` of the XMP and location groups).
fn size_rows(v: &mut Vec<Row>) {
    // I1: index_size 2, index 0.
    v.push(size_read_row(
        "f-i1-index-2",
        "FI1",
        IlocCfg::sized(1, 4, 4, 0, 2),
        0,
        &[NONSTANDARD],
    ));
    // I2: index_size 1, 3, 5, 7, 9 and 15, index 0.
    for (name, n) in [
        ("f-i2-index-1", 1u8),
        ("f-i2-index-3", 3),
        ("f-i2-index-5", 5),
        ("f-i2-index-7", 7),
        ("f-i2-index-9", 9),
        ("f-i2-index-15", 15),
    ] {
        v.push(size_read_row(
            name,
            "FI2",
            IlocCfg::sized(1, 4, 4, 0, n),
            0,
            &[NONSTANDARD],
        ));
    }
    // I3: index_size 2, index 0xFFFF.
    let mut cfg = IlocCfg::sized(1, 4, 4, 0, 2);
    cfg.index = Some(vec![0xFF, 0xFF]);
    v.push(size_read_row(
        "f-i3-index-2-ffff",
        "FI3",
        cfg,
        0,
        &[NONSTANDARD],
    ));
    // I4: index_size 12, index 2^88 (it does not fit 64 bits).
    let mut cfg = IlocCfg::sized(1, 4, 4, 0, 12);
    let mut wide = vec![0u8; 12];
    wide[0] = 1;
    cfg.index = Some(wide);
    v.push(size_read_row(
        "f-i4-index-12-wide",
        "FI4",
        cfg,
        0,
        &[NONSTANDARD],
    ));
    // I5: version 2 (32-bit IDs), index_size 2.
    v.push(size_read_row(
        "f-i5-v2-index-2",
        "FI5",
        IlocCfg::sized(2, 4, 4, 0, 2),
        0,
        &[NONSTANDARD],
    ));
    // I6: version 0, the low nibble of byte 1 is 2 (reserved, ignored): no
    // issue, as before.
    let mut cfg = IlocCfg::sized(0, 4, 4, 0, 0);
    cfg.reserved = 2;
    v.push(size_read_row("f-i6-v0-reserved-nibble", "FI6", cfg, 0, &[]));

    // B1: base_offset_size 2, base 0.
    v.push(size_read_row(
        "f-b1-base-2",
        "FB1",
        IlocCfg::sized(1, 4, 4, 2, 0),
        0,
        &[NONSTANDARD],
    ));
    // B2 to B4: a base offset of 40 in a field ExifTool skips and takes as 0,
    // the extent offset 40 lower. ExifTool reads the wrong place and so do we
    // (the base is 0 for us too, DEC-025 amendment as changed at the verify):
    // neither reads an Artist. ExifTool says "Invalid EXIF header"; we record
    // the nonstandard size and then `ExifOffsetOutOfRange`, the Exif offset
    // field of those wrong bytes being past the item.
    for (name, id, size) in [
        ("f-b2-base-2-nonzero", "FB2", 2u8),
        ("f-b3-base-1-nonzero", "FB3", 1),
        ("f-b4-base-12-fits", "FB4", 12),
    ] {
        let mut cfg = IlocCfg::sized(1, 4, 4, size, 0);
        cfg.bases = vec![(2, h::wide_n(40, size))];
        v.push(
            Row::new(name, id, size_file(cfg, 40))
                .issues(vec![
                    Ix::name(NONSTANDARD),
                    Ix::name("ExifOffsetOutOfRange"),
                ])
                .both(&[], &[], &[], 0, 0)
                .warns(&[("Invalid EXIF header", "ExifOffsetOutOfRange")]),
        );
    }
    // B5: base_offset_size 12, base 2^88 (does not fit): read as 0, with an
    // absolute extent offset. ExifTool reads the Artist too.
    let mut cfg = IlocCfg::sized(1, 4, 4, 12, 0);
    let mut over = vec![0u8; 12];
    over[0] = 1;
    cfg.bases = vec![(2, over)];
    v.push(size_read_row(
        "f-b5-base-12-overflow",
        "FB5",
        cfg,
        0,
        &[NONSTANDARD],
    ));
    // B6: base_offset_size 4, base 40, extent offset 40 lower: unchanged.
    let mut cfg = IlocCfg::sized(1, 4, 4, 4, 0);
    cfg.bases = vec![(2, h::wide_n(40, 4))];
    v.push(size_read_row("f-b6-base-4-nonzero", "FB6", cfg, 40, &[]));
    // B7: base_offset_size 2, base 40, an absolute extent offset. ExifTool
    // takes the base as 0 and reads the Artist; so do we.
    let mut cfg = IlocCfg::sized(1, 4, 4, 2, 0);
    cfg.bases = vec![(2, h::wide_n(40, 2))];
    v.push(size_read_row(
        "f-b7-base-2-absolute",
        "FB7",
        cfg,
        0,
        &[NONSTANDARD],
    ));
    // B8: base_offset_size 12, a zero-led base whose low 8 bytes overflow when
    // added to the extent offset, the offset absolute. Both read the Artist
    // (a decoded base would put the extent out of range).
    let mut cfg = IlocCfg::sized(1, 4, 4, 12, 0);
    cfg.bases = vec![(2, h::wide_n(u64::MAX - 15, 12))];
    v.push(size_read_row(
        "f-b8-base-12-overflow-absolute",
        "FB8",
        cfg,
        0,
        &[NONSTANDARD],
    ));

    // X1: base_offset_size 2 and index_size 2: two issues, base first.
    v.push(size_read_row(
        "f-x1-base-2-index-2",
        "FX1",
        IlocCfg::sized(1, 4, 4, 2, 2),
        0,
        &[NONSTANDARD, NONSTANDARD],
    ));

    // O1, O2, L1: offset_size and length_size are unchanged. A size of 2
    // refuses the whole `iloc` (ExifTool reads nothing, and for a length size
    // says "No Extents"); an offset size of 0 reads every extent at offset 0.
    v.push(
        Row::new(
            "f-o1-offset-2",
            "FO1",
            size_file(IlocCfg::sized(1, 2, 4, 0, 0), 0),
        )
        .issues(vec![Ix::name("BadIlocField"), Ix::no_extents(2)])
        .both(&[], &[], &[], 0, 0)
        .uninit_stderr(),
    );
    // The extent is `[0, n)`: the start of the file, which is not an Exif
    // item. Its offset field reads the `ftyp` size, 24, and the TIFF data
    // would start at byte 28 of the item: `heic` of the `ftyp`.
    let o2 = size_file(IlocCfg::sized(1, 0, 4, 0, 0), 0);
    let n = std_item().len();
    let tiff = o2.bytes.get(4 + 24..n).unwrap_or_default().to_vec();
    v.push(
        Row::new("f-o2-offset-0", "FO2", o2)
            .blocks(vec![Bk::err(2, tiff)])
            .both(&[], &[], &[], 0, 0),
    );
    v.push(
        Row::new(
            "f-l1-length-2",
            "FL1",
            size_file(IlocCfg::sized(1, 4, 2, 0, 0), 0),
        )
        .issues(vec![Ix::name("BadIlocField"), Ix::no_extents(2)])
        .both(&[], &[], &[], 0, 0)
        .warns(&[("No Extents", "NoItemExtents")]),
    );
}

/// Every fixture of the measured table, in table order, then the cases the
/// DEC is silent on, then the two real files, then SPEC-064's size rows.
pub fn rows() -> Vec<Row> {
    let mut v = Vec::new();
    exif_rows(&mut v);
    selection_rows(&mut v);
    location_rows(&mut v);
    xmp_rows(&mut v);
    icc_rows(&mut v);
    silent_rows(&mut v);
    verify_rows(&mut v);
    real_rows(&mut v);
    // SPEC-064: appended last, so every earlier record section keeps its place.
    size_rows(&mut v);
    v
}

// ── Shapes for the budget, caps and guards (not table rows) ──────────────

/// A file of one `Exif` item 2 whose extents, `(offset into a payload of
/// `size` bytes, length)`, are listed in order.
pub fn split_item(size: usize, exts: &[(u64, u64)]) -> Built {
    let mut s = Spec::new();
    let payload: Vec<u8> = (0..size)
        .map(|i| (i as u8).wrapping_mul(5).wrapping_add(1))
        .collect();
    let ix = s.put(payload);
    s.located(
        Info::exif(2),
        0,
        0,
        exts.iter()
            .map(|&(o, l)| ex(At::Payload(ix, o), l))
            .collect(),
    );
    s.build()
}

/// A file with `items` split `Exif` items (IDs 2 and up), item `k` joining
/// `joins[k]` bytes from two extents of one payload of `size` bytes (the
/// second extent starts at 0, so the pair is never end to end).
pub fn split_items(size: usize, joins: &[u64]) -> Built {
    let mut s = Spec::new();
    let payload: Vec<u8> = (0..size)
        .map(|i| (i as u8).wrapping_mul(5).wrapping_add(1))
        .collect();
    let ix = s.put(payload);
    for (k, &j) in joins.iter().enumerate() {
        let half = j / 2;
        s.located(
            Info::exif(2 + k as u32),
            0,
            0,
            vec![
                ex(At::Payload(ix, 0), j - half),
                ex(At::Payload(ix, 0), half),
            ],
        );
    }
    s.build()
}

/// A file with `count` `Exif` items (IDs 2 and up), each a P1 item.
pub fn many_exif(count: u32) -> Built {
    let mut s = Spec::new();
    for k in 0..count {
        s.item(Info::exif(2 + k), exif_for(TESTER));
    }
    s.build()
}

/// A split item of `n` one-byte extents read in reverse order from a
/// payload of `n` bytes (never end to end).
pub fn one_byte_extents(n: u64) -> Built {
    let exts: Vec<(u64, u64)> = (0..n).rev().map(|o| (o, 1)).collect();
    split_item(n as usize, &exts)
}

/// 16 `Exif` items, each split in `pieces` one-byte pieces read in reverse
/// from a payload of its own, and no `iloc` entry for item 1 (so the extent
/// total is exactly `16 * pieces`).
pub fn split_exif_items(items: u32, pieces: u64) -> Built {
    let mut s = Spec::new();
    s.m().locs.clear();
    for k in 0..items {
        let payload: Vec<u8> = (0..pieces)
            .map(|i| (i as u8).wrapping_add(k as u8))
            .collect();
        let ix = s.put(payload);
        let exts: Vec<Ex> = (0..pieces)
            .rev()
            .map(|o| ex(At::Payload(ix, o), 1))
            .collect();
        s.located(Info::exif(2 + k), 0, 0, exts);
    }
    s.build()
}

/// `items` `Exif` items (IDs 2 and up) whose one extent is the same payload
/// (at most about 21,800 fit the walker's 65,536 item records: each is an
/// `infe`, an `iloc` entry and an extent): the 4-byte Exif offset (0), then a TIFF whose IFD0 has 65,535 entries and
/// only `trailing` (0 to 3) bytes of the next-IFD pointer, so the table ends
/// at or just before the end of the data. With 1 or 3 bytes the TIFF parse
/// fails, and a parse that reads every entry first does the work of 65,535
/// entries per item (SPEC-061 verify round 2, PV2-1). With 0 or 2 it parses
/// (SPEC-066) and the block cap bounds the work instead.
pub fn pointer_cut_tiff_items(items: u32, trailing: usize) -> Built {
    const ENTRIES: u16 = 65_535;
    let mut tiff = b"II*\0".to_vec();
    tiff.extend_from_slice(&8u32.to_le_bytes());
    tiff.extend_from_slice(&ENTRIES.to_le_bytes());
    for _ in 0..ENTRIES {
        // Artist, ASCII, count 4 (inline), value 0.
        tiff.extend_from_slice(&0x013Bu16.to_le_bytes());
        tiff.extend_from_slice(&2u16.to_le_bytes());
        tiff.extend_from_slice(&4u32.to_le_bytes());
        tiff.extend_from_slice(&0u32.to_le_bytes());
    }
    tiff.extend(core::iter::repeat(0u8).take(trailing));
    let payload = exif_item(0, &[], &tiff);
    let len = payload.len() as u64;
    let mut s = Spec::new();
    let ix = s.put(payload);
    for k in 0..items {
        s.located(Info::exif(2 + k), 0, 0, vec![ex(At::Payload(ix, 0), len)]);
    }
    s.build()
}

/// `items` `Exif` items (IDs 2 and up) with an `infe` and no `iloc` entry:
/// each is an item record of the walker's 65,536, so 65,520 are the most a
/// walk keeps, and the extraction resolves every one of them (SPEC-061
/// verify round 2, PV2-3: resolving an item must not search every item and
/// every location).
pub fn unlocated_exif_items(items: u32) -> Built {
    let mut s = Spec::new();
    for k in 0..items {
        s.info_only(Info::exif(2 + k));
    }
    s.build()
}

/// `n` `iloc` extents of item 1 that lie past the end of the file, then an
/// `Exif` item 2 and a second `Exif` item 4 that must still be read after
/// the issue cap. `n` out-of-range extents give `n` walker issues.
pub fn issue_flood(n: u64, exif_items: u32) -> Built {
    let mut s = Spec::new();
    for k in 0..exif_items {
        s.item(Info::exif(2 + k), exif_for(TESTER));
    }
    // Item 1's entry is rewritten with many extents past the end.
    s.metas[0].locs[0].exts = (0..n).map(|_| ex(At::FromEof(1_000), 4)).collect();
    s.build()
}

/// PV3-1: 1,100 `Exif` items with no `iloc` entry (two issues each, so the
/// 1,024-issue cap is full long before the end), then a `Exif` item with GPS
/// whose two extents leave a gap (never end to end). `read_with` joins it and
/// reads the GPS. `read` refuses it as split, but the list holds only
/// `TooManyIssues`, so `FragmentedItem` is never recorded: only
/// `unread_items()` says it was not read (DEC-026, difference 6).
pub fn issue_cap_split() -> Built {
    let mut s = Spec::new();
    for k in 0..1_100u32 {
        s.info_only(Info::exif(2 + k));
    }
    let item = exif_item(0, &[], &tiff_gps("Hidden"));
    let half = item.len() / 2;
    let (_, exts) = split_with_gap(&mut s, &item[..half], &item[half..], 7);
    s.located(Info::exif(1_102), 0, 0, exts);
    s.build()
}

/// The length of the file `split_items(size, ...)` makes for `count` items:
/// the same for any joins, as the `iloc` does not depend on the values.
pub fn split_items_len(size: usize, count: usize) -> u64 {
    split_items(size, &vec![2; count]).bytes.len() as u64
}

/// One split `Exif` item joining `total` bytes from two extents of one
/// payload of 1,200 bytes.
fn two_extents(total: u64) -> Built {
    split_items(1_200, &[total])
}

/// A split item whose join is exactly the input's length: it fits the budget
/// to the byte, and is read.
pub fn budget_edge() -> Built {
    two_extents(split_items_len(1_200, 1))
}

/// A split item whose join is one byte over the input's length: refused.
pub fn budget_over() -> Built {
    two_extents(split_items_len(1_200, 1) + 1)
}

/// Two split items that together pass the budget. The first joins all but 100
/// bytes of the input, so it is read; the second joins 101 (over: refused) or,
/// with `edge`, 100 (exactly what is left: read).
pub fn two_split_over(edge: bool) -> Built {
    let len = split_items_len(2_000, 2);
    split_items(2_000, &[len - 100, if edge { 100 } else { 101 }])
}

/// The names and bytes of every row (not the real files) as
/// `fuzz/seeds/heic_boxes` seeds (`item-<name>`), then the shapes for the
/// budget and the caps.
pub fn seeds() -> Vec<(String, Vec<u8>)> {
    let mut out: Vec<(String, Vec<u8>)> = rows()
        .into_iter()
        .filter(|r| !r.real)
        .map(|r| (format!("item-{}", r.name), r.built.bytes))
        .collect();
    out.push(("item-budget-edge".into(), budget_edge().bytes));
    out.push(("item-budget-over".into(), budget_over().bytes));
    out.push(("item-cap-16".into(), many_exif(16).bytes));
    out.push(("item-cap-17".into(), many_exif(17).bytes));
    out.push(("item-two-split-over".into(), two_split_over(false).bytes));
    out.push(("item-v9-issue-cap-split".into(), issue_cap_split().bytes));
    out
}
