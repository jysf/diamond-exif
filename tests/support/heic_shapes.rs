//! Fixtures for the HEIC box walker (SPEC-060, DEC-025): one builder set,
//! shared by `tests/heic_walk.rs`, `tests/fuzz_layout.rs` and the seed
//! generator (`examples/fuzz_seeds.rs`), so the seeds cannot drift from the
//! tests. No import from `src/`: every offset and size here is computed by the
//! builders, never by the library.
//!
//! `minimal()` is `ftyp` + `meta` (`hdlr`, `pitm`, `iinf` with `hvc1`, `Exif`
//! and `mime` items, `iref`, `iprp`, `iloc`) + `mdat` holding the three
//! items' bytes. Each hostile shape of the SPEC-060 measured table is one
//! function below, named as the table row it builds.

#![allow(dead_code)]

/// Length of the stand-in `hvc1` item in `mdat`.
pub const HVC1_LEN: u64 = 16;
/// Length of the stand-in `Exif` item in `mdat`.
pub const EXIF_LEN: u64 = 24;
/// Length of the stand-in XMP item in `mdat`.
pub const XMP_LEN: u64 = 32;
/// The XMP item's content type.
pub const XMP_TYPE: &str = "application/rdf+xml";

// ── Boxes ─────────────────────────────────────────────────────────────────

/// A box: a 4-byte size, the type, the payload. (`box` is a Rust keyword.)
pub fn bx(ty: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    sized(ty, (payload.len() + 8) as u32, payload)
}

/// A box whose size field says `declared`, whatever the payload is.
pub fn sized(ty: &[u8; 4], declared: u32, payload: &[u8]) -> Vec<u8> {
    let mut v = declared.to_be_bytes().to_vec();
    v.extend_from_slice(ty);
    v.extend_from_slice(payload);
    v
}

/// A box with `size` 1 and a 64-bit `largesize` that is exact.
pub fn large(ty: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    large_with(ty, (payload.len() + 16) as u64, payload)
}

/// A box with `size` 1 and a `largesize` that says `declared`.
pub fn large_with(ty: &[u8; 4], declared: u64, payload: &[u8]) -> Vec<u8> {
    let mut v = 1u32.to_be_bytes().to_vec();
    v.extend_from_slice(ty);
    v.extend_from_slice(&declared.to_be_bytes());
    v.extend_from_slice(payload);
    v
}

/// A box with `size` 0: it runs to the end of its parent.
pub fn to_end(ty: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    sized(ty, 0, payload)
}

/// A `uuid` box with a 16-byte user type.
pub fn uuid(usertype: &[u8; 16], payload: &[u8]) -> Vec<u8> {
    let mut body = usertype.to_vec();
    body.extend_from_slice(payload);
    bx(b"uuid", &body)
}

/// A full box: version, 24-bit flags (zero), then the payload.
pub fn full_box(ty: &[u8; 4], version: u8, payload: &[u8]) -> Vec<u8> {
    let mut body = vec![version, 0, 0, 0];
    body.extend_from_slice(payload);
    bx(ty, &body)
}

pub fn ftyp(major: &[u8; 4], minor: u32, brands: &[[u8; 4]]) -> Vec<u8> {
    let mut body = major.to_vec();
    body.extend_from_slice(&minor.to_be_bytes());
    for b in brands {
        body.extend_from_slice(b);
    }
    bx(b"ftyp", &body)
}

/// The default `ftyp`: `heic`, minor 0, compatible `mif1` and `heic`.
pub fn heic_ftyp() -> Vec<u8> {
    ftyp(b"heic", 0, &[*b"mif1", *b"heic"])
}

pub fn hdlr(handler: &[u8; 4]) -> Vec<u8> {
    let mut body = vec![0, 0, 0, 0];
    body.extend_from_slice(handler);
    body.extend_from_slice(&[0; 12]);
    body.push(0);
    full_box(b"hdlr", 0, &body)
}

pub fn pitm(version: u8, id: u32) -> Vec<u8> {
    let body = if version == 0 {
        (id as u16).to_be_bytes().to_vec()
    } else {
        id.to_be_bytes().to_vec()
    };
    full_box(b"pitm", version, &body)
}

/// An `infe` of version `v`. v0 and v1 carry no item type; v2 has a 16-bit
/// ID, v3 a 32-bit one. A `mime` item (v2, v3) carries the content type.
pub fn infe(v: u8, id: u32, ty: &[u8; 4], name: &str, content_type: Option<&str>) -> Vec<u8> {
    let mut body = Vec::new();
    if v >= 3 {
        body.extend_from_slice(&id.to_be_bytes());
    } else {
        body.extend_from_slice(&(id as u16).to_be_bytes());
    }
    body.extend_from_slice(&0u16.to_be_bytes());
    if v >= 2 {
        body.extend_from_slice(ty);
    }
    body.extend_from_slice(name.as_bytes());
    body.push(0);
    if v < 2 || ty == b"mime" {
        body.extend_from_slice(content_type.unwrap_or("").as_bytes());
        body.push(0);
    }
    full_box(b"infe", v, &body)
}

/// An `iinf` of version `v` declaring `declared` entries over `children`.
pub fn iinf(v: u8, declared: u32, children: &[Vec<u8>]) -> Vec<u8> {
    let mut body = if v == 0 {
        (declared as u16).to_be_bytes().to_vec()
    } else {
        declared.to_be_bytes().to_vec()
    };
    for c in children {
        body.extend_from_slice(c);
    }
    full_box(b"iinf", v, &body)
}

/// An `iref` of version `v`: `(type, from, to-ids)` children.
pub fn iref(v: u8, refs: &[(&[u8; 4], u32, &[u32])]) -> Vec<u8> {
    let mut body = Vec::new();
    for (ty, from, to) in refs {
        let mut child = Vec::new();
        if v == 0 {
            child.extend_from_slice(&(*from as u16).to_be_bytes());
        } else {
            child.extend_from_slice(&from.to_be_bytes());
        }
        child.extend_from_slice(&(to.len() as u16).to_be_bytes());
        for t in *to {
            if v == 0 {
                child.extend_from_slice(&(*t as u16).to_be_bytes());
            } else {
                child.extend_from_slice(&t.to_be_bytes());
            }
        }
        body.extend_from_slice(&bx(ty, &child));
    }
    full_box(b"iref", v, &body)
}

/// A `meta` full box of version `v` over `children`.
pub fn meta_v(v: u8, children: &[Vec<u8>]) -> Vec<u8> {
    let mut body = Vec::new();
    for c in children {
        body.extend_from_slice(c);
    }
    full_box(b"meta", v, &body)
}

/// A version-0 `meta` over `children`.
pub fn meta(children: &[Vec<u8>]) -> Vec<u8> {
    meta_v(0, children)
}

/// Boxes laid end to end.
pub fn file(parts: &[Vec<u8>]) -> Vec<u8> {
    parts.concat()
}

// ── iloc ──────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug)]
pub struct Sizes {
    pub offset: u8,
    pub length: u8,
    pub base: u8,
    pub index: u8,
}

impl Sizes {
    pub const fn new(offset: u8, length: u8, base: u8, index: u8) -> Sizes {
        Sizes {
            offset,
            length,
            base,
            index,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Ext {
    pub index: u64,
    pub offset: u64,
    pub length: u64,
}

pub fn ext(offset: u64, length: u64) -> Ext {
    Ext {
        index: 0,
        offset,
        length,
    }
}

#[derive(Clone, Debug)]
pub struct LocItem {
    pub id: u32,
    pub method: u8,
    pub dref: u16,
    pub base: u64,
    pub extents: Vec<Ext>,
}

/// A method-0 item with one extent and no base offset.
pub fn loc(id: u32, offset: u64, length: u64) -> LocItem {
    LocItem {
        id,
        method: 0,
        dref: 0,
        base: 0,
        extents: vec![ext(offset, length)],
    }
}

/// `value` as exactly `n` big-endian bytes: the low `n` when it is wider than
/// `n` bytes, leading zeros when `n` is above 8 (up to 15); nothing for
/// `n` = 0.
fn be_n(value: u64, n: u8) -> Vec<u8> {
    let all = value.to_be_bytes();
    let n = usize::from(n).min(15);
    let mut out = vec![0u8; n.saturating_sub(8)];
    out.extend_from_slice(&all[8 - n.min(8)..]);
    out
}

/// The `iloc` of version `v` (0, 1 or 2) with field sizes `s` over `items`,
/// declaring `declared` items (`None`: the real count).
pub fn iloc_declaring(v: u8, s: Sizes, declared: Option<u32>, items: &[LocItem]) -> Vec<u8> {
    let mut body = vec![
        (s.offset << 4) | s.length,
        (s.base << 4) | if v == 0 { 0 } else { s.index },
    ];
    let count = declared.unwrap_or(items.len() as u32);
    if v < 2 {
        body.extend_from_slice(&(count as u16).to_be_bytes());
    } else {
        body.extend_from_slice(&count.to_be_bytes());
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
        body.extend_from_slice(&be_n(it.base, s.base));
        body.extend_from_slice(&(it.extents.len() as u16).to_be_bytes());
        for e in &it.extents {
            if v >= 1 {
                body.extend_from_slice(&be_n(e.index, s.index));
            }
            body.extend_from_slice(&be_n(e.offset, s.offset));
            body.extend_from_slice(&be_n(e.length, s.length));
        }
    }
    full_box(b"iloc", v, &body)
}

/// The `iloc` of version `v` (0, 1 or 2) with field sizes `s` over `items`.
pub fn iloc(v: u8, s: Sizes, items: &[LocItem]) -> Vec<u8> {
    iloc_declaring(v, s, None, items)
}

/// An `iloc` of version `v` with one item (`id`, method 0, data reference 0,
/// one extent) whose base and index are the raw bytes given, so a value too
/// wide for 64 bits can be written. `sizes.base` and `sizes.index` are the
/// declared sizes; the raw bytes are written as given, whatever their
/// length. The version-0 index is not written.
pub fn iloc_wide(
    v: u8,
    sizes: Sizes,
    id: u32,
    base: &[u8],
    index: &[u8],
    offset: u64,
    length: u64,
) -> Vec<u8> {
    let mut body = vec![
        (sizes.offset << 4) | sizes.length,
        (sizes.base << 4) | if v == 0 { 0 } else { sizes.index },
    ];
    if v < 2 {
        body.extend_from_slice(&1u16.to_be_bytes());
        body.extend_from_slice(&(id as u16).to_be_bytes());
    } else {
        body.extend_from_slice(&1u32.to_be_bytes());
        body.extend_from_slice(&id.to_be_bytes());
    }
    if v >= 1 {
        body.extend_from_slice(&0u16.to_be_bytes());
    }
    body.extend_from_slice(&0u16.to_be_bytes());
    body.extend_from_slice(base);
    body.extend_from_slice(&1u16.to_be_bytes());
    if v >= 1 {
        body.extend_from_slice(index);
    }
    body.extend_from_slice(&be_n(offset, sizes.offset));
    body.extend_from_slice(&be_n(length, sizes.length));
    full_box(b"iloc", v, &body)
}

/// `value` as exactly `n` big-endian bytes, for building a base or index.
pub fn wide_n(value: u64, n: u8) -> Vec<u8> {
    be_n(value, n)
}

/// An `iloc` whose two size bytes are `b0` and `b1` exactly, then `rest`.
pub fn iloc_raw(v: u8, b0: u8, b1: u8, rest: &[u8]) -> Vec<u8> {
    let mut body = vec![b0, b1];
    body.extend_from_slice(rest);
    full_box(b"iloc", v, &body)
}

// ── The minimal file ──────────────────────────────────────────────────────

/// Where the three items' bytes are in the file built from a [`Parts`].
#[derive(Clone, Copy, Debug)]
pub struct Offsets {
    pub hvc1: u64,
    pub exif: u64,
    pub xmp: u64,
    /// The length of the built file (before `tail`).
    pub eof: u64,
}

/// Builds an `iloc` box from where the items landed.
pub type IlocFn = Box<dyn Fn(&Offsets) -> Vec<u8>>;

/// The pieces of the minimal file. Each field is public so a shape changes
/// exactly what it needs and nothing else.
pub struct Parts {
    pub ftyp: Vec<u8>,
    pub meta_version: u8,
    pub hdlr: Vec<u8>,
    pub pitm: Vec<u8>,
    pub iinf: Vec<u8>,
    pub iref: Vec<u8>,
    pub iprp: Vec<u8>,
    /// Boxes appended to the `meta` after `iloc` (an `idat`, say).
    pub extra: Vec<Vec<u8>>,
    pub iloc: IlocFn,
    pub meta_after_mdat: bool,
    /// Boxes between the `ftyp` and the `meta` (SPEC-067: a `moov` before it).
    pub pre: Vec<u8>,
    pub wrap_meta_in_free: bool,
    pub meta_large: bool,
    /// A size to declare for the `meta` box instead of the real one.
    pub meta_declared: Option<u32>,
    pub mdat_to_end: bool,
    /// A size to declare for the `mdat` box instead of the real one.
    pub mdat_declared: Option<u32>,
    /// Bytes after the last box.
    pub tail: Vec<u8>,
}

/// The default `iinf`: `hvc1`, `Exif` and `mime` (XMP) items 1 to 3, as v2.
pub fn default_iinf() -> Vec<u8> {
    iinf(
        0,
        3,
        &[
            infe(2, 1, b"hvc1", "", None),
            infe(2, 2, b"Exif", "", None),
            infe(2, 3, b"mime", "", Some(XMP_TYPE)),
        ],
    )
}

/// The default `iprp`: an `ipco` of `colr` and `ispe`, then an empty `ipma`.
pub fn default_iprp() -> Vec<u8> {
    let colr = bx(b"colr", b"nclx\0\x01\0\x0d\0\x06\x80");
    let ispe = full_box(b"ispe", 0, &[0, 0, 0, 64, 0, 0, 0, 48]);
    let ipco = bx(b"ipco", &[colr, ispe].concat());
    let ipma = full_box(b"ipma", 0, &0u32.to_be_bytes());
    bx(b"iprp", &[ipco, ipma].concat())
}

/// The default `iloc` closure: v0, 4-byte offsets and lengths, one extent per
/// item, each pointing at its bytes in `mdat`.
pub fn default_iloc(o: &Offsets) -> Vec<u8> {
    iloc(
        0,
        Sizes::new(4, 4, 0, 0),
        &[
            loc(1, o.hvc1, HVC1_LEN),
            loc(2, o.exif, EXIF_LEN),
            loc(3, o.xmp, XMP_LEN),
        ],
    )
}

impl Parts {
    pub fn new() -> Parts {
        Parts {
            ftyp: heic_ftyp(),
            meta_version: 0,
            hdlr: hdlr(b"pict"),
            pitm: pitm(0, 1),
            iinf: default_iinf(),
            iref: iref(0, &[(b"cdsc", 2, &[1]), (b"cdsc", 3, &[1])]),
            iprp: default_iprp(),
            extra: Vec::new(),
            iloc: Box::new(default_iloc),
            meta_after_mdat: false,
            pre: Vec::new(),
            wrap_meta_in_free: false,
            meta_large: false,
            meta_declared: None,
            mdat_to_end: false,
            mdat_declared: None,
            tail: Vec::new(),
        }
    }

    fn mdat_payload() -> Vec<u8> {
        let mut v = vec![b'H'; HVC1_LEN as usize];
        v.extend_from_slice(
            b"\x00\x00\x00\x00MM\x00*\x00\x00\x00\x08\x00\x00\x00\x00\x00\x00\x00\x00",
        );
        v.resize((HVC1_LEN + EXIF_LEN) as usize, 0);
        let mut xmp = b"<x:xmpmeta></x:xmpmeta>".to_vec();
        xmp.resize(XMP_LEN as usize, b' ');
        v.extend_from_slice(&xmp);
        v
    }

    fn meta_box(&self, o: &Offsets) -> Vec<u8> {
        let mut children = vec![
            self.hdlr.clone(),
            self.pitm.clone(),
            self.iinf.clone(),
            self.iref.clone(),
            self.iprp.clone(),
            (self.iloc)(o),
        ];
        children.extend(self.extra.iter().cloned());
        let body: Vec<u8> = children.concat();
        let mut payload = vec![self.meta_version, 0, 0, 0];
        payload.extend_from_slice(&body);
        let mut m = if self.meta_large {
            large(b"meta", &payload)
        } else {
            bx(b"meta", &payload)
        };
        if let Some(d) = self.meta_declared {
            m[..4].copy_from_slice(&d.to_be_bytes());
        }
        if self.wrap_meta_in_free {
            m = bx(b"free", &m);
        }
        m
    }

    fn mdat_box(&self) -> Vec<u8> {
        let payload = Parts::mdat_payload();
        let mut m = if self.mdat_to_end {
            to_end(b"mdat", &payload)
        } else {
            bx(b"mdat", &payload)
        };
        if let Some(d) = self.mdat_declared {
            m[..4].copy_from_slice(&d.to_be_bytes());
        }
        m
    }

    /// Where the items' bytes land (the `meta` length does not depend on the
    /// offsets, so one pass with zeros measures it).
    pub fn offsets(&self) -> Offsets {
        let zero = Offsets {
            hvc1: 0,
            exif: 0,
            xmp: 0,
            eof: 0,
        };
        let meta_len = self.meta_box(&zero).len() as u64;
        let ftyp_len = (self.ftyp.len() + self.pre.len()) as u64;
        let mdat_len = self.mdat_box().len() as u64;
        let mdat_at = if self.meta_after_mdat {
            ftyp_len
        } else {
            ftyp_len + meta_len
        };
        let data = mdat_at + 8;
        Offsets {
            hvc1: data,
            exif: data + HVC1_LEN,
            xmp: data + HVC1_LEN + EXIF_LEN,
            eof: ftyp_len + meta_len + mdat_len,
        }
    }

    pub fn build(&self) -> Vec<u8> {
        let o = self.offsets();
        let meta = self.meta_box(&o);
        let mdat = self.mdat_box();
        let mut v = self.ftyp.clone();
        v.extend_from_slice(&self.pre);
        if self.meta_after_mdat {
            v.extend_from_slice(&mdat);
            v.extend_from_slice(&meta);
        } else {
            v.extend_from_slice(&meta);
            v.extend_from_slice(&mdat);
        }
        v.extend_from_slice(&self.tail);
        v
    }
}

/// The minimal file: `ftyp`, a `meta` with `hdlr`, `pitm`, `iinf` (`hvc1`,
/// `Exif`, `mime`), `iref`, `iprp` and `iloc`, then `mdat`.
pub fn minimal() -> Vec<u8> {
    Parts::new().build()
}

/// The minimal file's offsets.
pub fn minimal_offsets() -> Offsets {
    Parts::new().offsets()
}

/// A minimal file with `iloc` replaced by `f(offsets)`.
pub fn with_iloc(f: impl Fn(&Offsets) -> Vec<u8> + 'static) -> Vec<u8> {
    let mut p = Parts::new();
    p.iloc = Box::new(f);
    p.build()
}

// ── Real files ────────────────────────────────────────────────────────────

pub const SIPS_BARE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/heic/sips-bare.heic"
));
pub const SIPS_EXIF_XMP: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/heic/sips-exif-xmp.heic"
));

// ── The measured table, one function per shape ────────────────────────────
//
// Box sizes.

pub fn largesize_meta() -> Vec<u8> {
    let mut p = Parts::new();
    p.meta_large = true;
    p.build()
}

pub fn size_zero_mdat() -> Vec<u8> {
    let mut p = Parts::new();
    p.mdat_to_end = true;
    p.build()
}

pub fn trailing_free_largesize() -> Vec<u8> {
    let mut p = Parts::new();
    p.tail = large(b"free", &[0; 8]);
    p.build()
}

pub const USERTYPE: [u8; 16] = *b"0123456789abcdef";

pub fn uuid_box() -> Vec<u8> {
    let mut p = Parts::new();
    p.tail = uuid(&USERTYPE, b"payload!");
    p.build()
}

/// A `uuid` box declaring `declared` bytes (a `size`, or a `largesize` when
/// `large`), placed BEFORE the `meta` so that ending the walk there would lose
/// every item. The payload fills the declared size exactly.
pub fn uuid_small_before_meta(declared: u32, large: bool) -> Vec<u8> {
    let mut p = Parts::new();
    let head = if large { 16 } else { 8 };
    let body = vec![0u8; (declared as usize).saturating_sub(head)];
    let uuid_box = if large {
        large_with(b"uuid", u64::from(declared), &body)
    } else {
        sized(b"uuid", declared, &body)
    };
    p.ftyp = [heic_ftyp(), uuid_box].concat();
    p.build()
}

/// A `clli` box in `ipco` whose size field says 4.
pub fn size4_in_ipco() -> Vec<u8> {
    let colr = bx(b"colr", b"nclx\0\x01\0\x0d\0\x06\x80");
    let clli = sized(b"clli", 4, &[0; 4]);
    let ispe = full_box(b"ispe", 0, &[0, 0, 0, 64, 0, 0, 0, 48]);
    let ipco = bx(b"ipco", &[colr, clli, ispe].concat());
    let ipma = full_box(b"ipma", 0, &0u32.to_be_bytes());
    let mut p = Parts::new();
    p.iprp = bx(b"iprp", &[ipco, ipma].concat());
    p.build()
}

/// A last top-level box whose size field says 4.
pub fn trailing_size4() -> Vec<u8> {
    let mut p = Parts::new();
    p.tail = sized(b"free", 4, &[0; 4]);
    p.build()
}

/// An `ipco` that declares more bytes than its `iprp` holds.
pub fn ipco_past_iprp() -> Vec<u8> {
    let colr = bx(b"colr", b"nclx\0\x01\0\x0d\0\x06\x80");
    let ipco = sized(b"ipco", 1000, &colr);
    let mut p = Parts::new();
    p.iprp = bx(b"iprp", &ipco);
    p.build()
}

pub fn mdat_past_eof() -> Vec<u8> {
    let mut p = Parts::new();
    p.mdat_declared = Some(100_000);
    p.build()
}

pub fn trailing_largesize_past_eof() -> Vec<u8> {
    let mut p = Parts::new();
    p.tail = large_with(b"free", 100_000, &[0; 8]);
    p.build()
}

pub fn meta_past_eof() -> Vec<u8> {
    let mut p = Parts::new();
    p.meta_declared = Some(100_000);
    p.build()
}

/// The minimal file cut inside its `meta`.
pub fn cut_inside_meta() -> Vec<u8> {
    let p = Parts::new();
    let mut v = p.build();
    v.truncate(p.ftyp.len() + 60);
    v
}

/// The minimal file cut inside its `mdat`, through the XMP item.
pub fn cut_inside_mdat() -> Vec<u8> {
    let p = Parts::new();
    let o = p.offsets();
    let mut v = p.build();
    v.truncate((o.xmp + 10) as usize);
    v
}

pub fn stray3_at_eof() -> Vec<u8> {
    let mut p = Parts::new();
    p.tail = vec![0xAA; 3];
    p.build()
}

pub fn stray3_in_ipco() -> Vec<u8> {
    let colr = bx(b"colr", b"nclx\0\x01\0\x0d\0\x06\x80");
    let ispe = full_box(b"ispe", 0, &[0, 0, 0, 64, 0, 0, 0, 48]);
    let ipco = bx(b"ipco", &[colr, ispe, vec![0xAA; 3]].concat());
    let ipma = full_box(b"ipma", 0, &0u32.to_be_bytes());
    let mut p = Parts::new();
    p.iprp = bx(b"iprp", &[ipco, ipma].concat());
    p.build()
}

// `ftyp`.

/// No `ftyp` at offset 4: a `moov` box.
pub fn no_ftyp() -> Vec<u8> {
    let mut v = bx(b"moov", &[0; 24]);
    v.extend_from_slice(&minimal()[heic_ftyp().len()..]);
    v
}

pub fn brand_avif() -> Vec<u8> {
    let mut p = Parts::new();
    p.ftyp = ftyp(b"avif", 0, &[*b"mif1", *b"avif"]);
    p.build()
}

pub fn ftyp_no_compat() -> Vec<u8> {
    let mut p = Parts::new();
    p.ftyp = ftyp(b"heic", 0, &[]);
    p.build()
}

pub fn ftyp_empty() -> Vec<u8> {
    let mut p = Parts::new();
    p.ftyp = bx(b"ftyp", &[]);
    p.build()
}

pub fn ftyp_only() -> Vec<u8> {
    heic_ftyp()
}

// `meta`.

pub fn meta_version_1() -> Vec<u8> {
    let mut p = Parts::new();
    p.meta_version = 1;
    p.build()
}

pub fn meta_after_mdat() -> Vec<u8> {
    let mut p = Parts::new();
    p.meta_after_mdat = true;
    p.build()
}

/// Two top-level `meta` boxes: the real one, then a second whose `iloc` is
/// `second`. The Exif extent of the first is bad when `first_bad` is set.
fn two_metas(first_bad: bool) -> Vec<u8> {
    let bad = |o: &Offsets| {
        iloc(
            0,
            Sizes::new(4, 4, 0, 0),
            &[
                loc(1, o.hvc1, HVC1_LEN),
                loc(2, o.exif, 1_000_000),
                loc(3, o.xmp, XMP_LEN),
            ],
        )
    };
    let mut p = Parts::new();
    if first_bad {
        p.iloc = Box::new(bad);
    }
    let o = p.offsets();
    let mut second = Parts::new();
    if !first_bad {
        second.iloc = Box::new(bad);
    }
    // A second meta after `mdat`: its item offsets are the same absolute ones.
    p.tail = second.meta_box(&o);
    p.build()
}

pub fn two_metas_first_bad() -> Vec<u8> {
    two_metas(true)
}

pub fn two_metas_second_bad() -> Vec<u8> {
    two_metas(false)
}

pub fn meta_in_free() -> Vec<u8> {
    let mut p = Parts::new();
    p.wrap_meta_in_free = true;
    p.build()
}

// `iinf` and `infe`.

pub fn iinf_count_1() -> Vec<u8> {
    let mut p = Parts::new();
    p.iinf = iinf(
        0,
        1,
        &[
            infe(2, 1, b"hvc1", "", None),
            infe(2, 2, b"Exif", "", None),
            infe(2, 3, b"mime", "", Some(XMP_TYPE)),
        ],
    );
    p.build()
}

pub fn iinf_count_5() -> Vec<u8> {
    let mut p = Parts::new();
    p.iinf = iinf(
        0,
        5,
        &[
            infe(2, 1, b"hvc1", "", None),
            infe(2, 2, b"Exif", "", None),
            infe(2, 3, b"mime", "", Some(XMP_TYPE)),
        ],
    );
    p.build()
}

pub fn iinf_foreign_child() -> Vec<u8> {
    let mut p = Parts::new();
    p.iinf = iinf(
        0,
        3,
        &[
            infe(2, 1, b"hvc1", "", None),
            bx(b"junk", &[1, 2, 3, 4]),
            infe(2, 2, b"Exif", "", None),
            infe(2, 3, b"mime", "", Some(XMP_TYPE)),
        ],
    );
    p.build()
}

/// The `Exif` item described by an `infe` of version 1 (no item type).
pub fn infe_v1_exif() -> Vec<u8> {
    let mut p = Parts::new();
    p.iinf = iinf(
        0,
        3,
        &[
            infe(2, 1, b"hvc1", "", None),
            infe(1, 2, b"Exif", "", None),
            infe(2, 3, b"mime", "", Some(XMP_TYPE)),
        ],
    );
    p.build()
}

/// The `Exif` `infe` is a box of 10 bytes: header and 2 payload bytes.
pub fn infe_size_10() -> Vec<u8> {
    let mut p = Parts::new();
    p.iinf = iinf(
        0,
        3,
        &[
            infe(2, 1, b"hvc1", "", None),
            bx(b"infe", &[2, 0]),
            infe(2, 3, b"mime", "", Some(XMP_TYPE)),
        ],
    );
    p.build()
}

pub fn infe_v3() -> Vec<u8> {
    let mut p = Parts::new();
    p.iinf = iinf(
        1,
        3,
        &[
            infe(3, 1, b"hvc1", "", None),
            infe(3, 2, b"Exif", "", None),
            infe(3, 3, b"mime", "", Some(XMP_TYPE)),
        ],
    );
    p.build()
}

pub fn iref_v1() -> Vec<u8> {
    let mut p = Parts::new();
    p.iref = iref(1, &[(b"cdsc", 2, &[1]), (b"cdsc", 3, &[1])]);
    p.build()
}

// `iloc`.

pub fn iloc_v0() -> Vec<u8> {
    minimal()
}

pub fn iloc_v1() -> Vec<u8> {
    with_iloc(|o| {
        iloc(
            1,
            Sizes::new(4, 4, 0, 0),
            &[
                loc(1, o.hvc1, HVC1_LEN),
                loc(2, o.exif, EXIF_LEN),
                loc(3, o.xmp, XMP_LEN),
            ],
        )
    })
}

pub fn iloc_v2() -> Vec<u8> {
    with_iloc(|o| {
        iloc(
            2,
            Sizes::new(4, 4, 0, 0),
            &[
                loc(1, o.hvc1, HVC1_LEN),
                loc(2, o.exif, EXIF_LEN),
                loc(3, o.xmp, XMP_LEN),
            ],
        )
    })
}

pub fn iloc_index_size_4() -> Vec<u8> {
    with_iloc(|o| {
        iloc(
            1,
            Sizes::new(4, 4, 0, 4),
            &[
                loc(1, o.hvc1, HVC1_LEN),
                loc(2, o.exif, EXIF_LEN),
                loc(3, o.xmp, XMP_LEN),
            ],
        )
    })
}

pub fn iloc_offset8_length8() -> Vec<u8> {
    with_iloc(|o| {
        iloc(
            0,
            Sizes::new(8, 8, 0, 0),
            &[
                loc(1, o.hvc1, HVC1_LEN),
                loc(2, o.exif, EXIF_LEN),
                loc(3, o.xmp, XMP_LEN),
            ],
        )
    })
}

/// Base offset 100 with extent offsets reduced to match.
pub fn iloc_base_100() -> Vec<u8> {
    with_iloc(|o| {
        let item = |id, at: u64, len| LocItem {
            id,
            method: 0,
            dref: 0,
            base: 100,
            extents: vec![ext(at.saturating_sub(100), len)],
        };
        iloc(
            0,
            Sizes::new(4, 4, 4, 0),
            &[
                item(1, o.hvc1, HVC1_LEN),
                item(2, o.exif, EXIF_LEN),
                item(3, o.xmp, XMP_LEN),
            ],
        )
    })
}

/// The Exif item inside the `meta`'s own `idat` (construction method 1).
pub fn iloc_exif_in_idat() -> Vec<u8> {
    let mut p = Parts::new();
    p.extra = vec![bx(b"idat", &[0x45; EXIF_LEN as usize])];
    p.iloc = Box::new(|o| {
        let exif = LocItem {
            id: 2,
            method: 1,
            dref: 0,
            base: 0,
            extents: vec![ext(0, EXIF_LEN)],
        };
        iloc(
            1,
            Sizes::new(4, 4, 0, 0),
            &[loc(1, o.hvc1, HVC1_LEN), exif, loc(3, o.xmp, XMP_LEN)],
        )
    });
    p.build()
}

/// The Exif item in two extents.
pub fn iloc_two_extents() -> Vec<u8> {
    with_iloc(iloc_with_exif_two())
}

fn iloc_with_exif_two() -> impl Fn(&Offsets) -> Vec<u8> {
    |o: &Offsets| {
        let exif = LocItem {
            id: 2,
            method: 0,
            dref: 0,
            base: 0,
            extents: vec![ext(o.exif, 12), ext(o.exif + 12, 12)],
        };
        iloc(
            0,
            Sizes::new(4, 4, 0, 0),
            &[loc(1, o.hvc1, HVC1_LEN), exif, loc(3, o.xmp, XMP_LEN)],
        )
    }
}

/// Offset size 0: every extent offset is 0.
pub fn iloc_offset_size_0() -> Vec<u8> {
    with_iloc(|o| {
        iloc(
            0,
            Sizes::new(0, 4, 0, 0),
            &[
                loc(1, o.hvc1, HVC1_LEN),
                loc(2, o.exif, EXIF_LEN),
                loc(3, o.xmp, XMP_LEN),
            ],
        )
    })
}

/// An `iloc` of version 3.
pub fn iloc_version_3() -> Vec<u8> {
    with_iloc(|_| {
        iloc_raw(
            3,
            0x44,
            0x00,
            &[0, 3, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0],
        )
    })
}

/// A count of 65,535 over three items.
pub fn iloc_count_65535() -> Vec<u8> {
    with_iloc(|o| {
        iloc_declaring(
            0,
            Sizes::new(4, 4, 0, 0),
            Some(65_535),
            &[
                loc(1, o.hvc1, HVC1_LEN),
                loc(2, o.exif, EXIF_LEN),
                loc(3, o.xmp, XMP_LEN),
            ],
        )
    })
}

/// Item 2 listed twice; the later entry is the bad one.
pub fn iloc_duplicate_later_bad() -> Vec<u8> {
    with_iloc(|o| {
        iloc(
            0,
            Sizes::new(4, 4, 0, 0),
            &[
                loc(1, o.hvc1, HVC1_LEN),
                loc(2, o.exif, EXIF_LEN),
                loc(3, o.xmp, XMP_LEN),
                loc(2, o.exif, 1_000_000),
            ],
        )
    })
}

/// Item 2 listed twice; the first entry is the bad one.
pub fn iloc_duplicate_first_bad() -> Vec<u8> {
    with_iloc(|o| {
        iloc(
            0,
            Sizes::new(4, 4, 0, 0),
            &[
                loc(2, o.exif, 1_000_000),
                loc(1, o.hvc1, HVC1_LEN),
                loc(3, o.xmp, XMP_LEN),
                loc(2, o.exif, EXIF_LEN),
            ],
        )
    })
}

/// The XMP entry's ID is 9: an `iloc` entry with no `infe`.
pub fn iloc_unknown_id() -> Vec<u8> {
    with_iloc(|o| {
        iloc(
            0,
            Sizes::new(4, 4, 0, 0),
            &[
                loc(1, o.hvc1, HVC1_LEN),
                loc(2, o.exif, EXIF_LEN),
                loc(9, o.xmp, XMP_LEN),
            ],
        )
    })
}

// Extents.

/// The Exif length runs far past the end of the file.
pub fn extent_past_eof() -> Vec<u8> {
    with_iloc(iloc_with_exif_len(1_000_000))
}

/// The Exif extent starts inside the file and straddles its end.
pub fn extent_straddles_eof() -> Vec<u8> {
    let o = minimal_offsets();
    with_iloc(move |_| {
        iloc(
            0,
            Sizes::new(4, 4, 0, 0),
            &[
                loc(1, o.hvc1, HVC1_LEN),
                loc(2, o.eof - 10, EXIF_LEN),
                loc(3, o.xmp, XMP_LEN),
            ],
        )
    })
}

pub fn extent_length_zero() -> Vec<u8> {
    with_iloc(iloc_with_exif_len(0))
}

fn iloc_with_exif_len(len: u64) -> impl Fn(&Offsets) -> Vec<u8> {
    move |o: &Offsets| {
        iloc(
            0,
            Sizes::new(4, 4, 0, 0),
            &[
                loc(1, o.hvc1, HVC1_LEN),
                loc(2, o.exif, len),
                loc(3, o.xmp, XMP_LEN),
            ],
        )
    }
}

/// An `iloc` field size that is not 0, 4 or 8, in the `offset_size` nibble.
pub fn iloc_bad_offset_size(n: u8) -> Vec<u8> {
    with_iloc(move |_| iloc_raw(0, (n << 4) | 4, 0x00, &[0, 0, 0, 0, 0, 0, 0, 0]))
}

/// The three items of the minimal file located in an `iloc` of version `v`
/// with `sizes`, every item at `base` and every extent at `index`, the
/// extent offsets lowered by `base` so each item still lands on its bytes.
fn iloc_all_items(v: u8, sizes: Sizes, base: u64, index: u64) -> impl Fn(&Offsets) -> Vec<u8> {
    iloc_all_items_with(v, sizes, base, index, true)
}

/// As [`iloc_all_items`], but with `lowered` false the extent offsets stay
/// absolute whatever the base says (a base ExifTool takes as 0 leaves them
/// right).
fn iloc_all_items_with(
    v: u8,
    sizes: Sizes,
    base: u64,
    index: u64,
    lowered: bool,
) -> impl Fn(&Offsets) -> Vec<u8> {
    move |o: &Offsets| {
        let item = |id, at: u64, len| LocItem {
            id,
            method: 0,
            dref: 0,
            base,
            extents: vec![Ext {
                index,
                offset: if lowered { at.saturating_sub(base) } else { at },
                length: len,
            }],
        };
        iloc(
            v,
            sizes,
            &[
                item(1, o.hvc1, HVC1_LEN),
                item(2, o.exif, EXIF_LEN),
                item(3, o.xmp, XMP_LEN),
            ],
        )
    }
}

/// `index_size` 2 (SPEC-064): not 0, 4 or 8, read as 2 bytes.
pub fn iloc_index_size_2() -> Vec<u8> {
    with_iloc(iloc_all_items(1, Sizes::new(4, 4, 0, 2), 0, 0))
}

/// `index_size` 12 with a non-zero index of 3 in the last byte.
pub fn iloc_index_size_12_wide() -> Vec<u8> {
    with_iloc(iloc_all_items(1, Sizes::new(4, 4, 0, 12), 0, 3))
}

/// An `iloc` of version 2 (32-bit IDs) with `index_size` 2.
pub fn iloc_v2_index_size_2() -> Vec<u8> {
    with_iloc(iloc_all_items(2, Sizes::new(4, 4, 0, 2), 0, 0))
}

/// `base_offset_size` 2, every base 0.
pub fn iloc_base_size_2() -> Vec<u8> {
    with_iloc(iloc_all_items(1, Sizes::new(4, 4, 2, 0), 0, 0))
}

/// `base_offset_size` 2, every base 40, extent offsets lowered by 40.
pub fn iloc_base_size_2_nonzero() -> Vec<u8> {
    with_iloc(iloc_all_items(1, Sizes::new(4, 4, 2, 0), 40, 0))
}

/// `base_offset_size` 2, every base 40, extent offsets absolute (SPEC-064
/// verify, B7): the base is read as 0, so every item still lands on its bytes.
pub fn iloc_base_size_2_absolute() -> Vec<u8> {
    with_iloc(iloc_all_items_with(1, Sizes::new(4, 4, 2, 0), 40, 0, false))
}

/// `base_offset_size` 12 whose base is zero-led and whose low 8 bytes
/// overflow when added to an extent offset, extent offsets absolute (B8): the
/// base is read as 0.
pub fn iloc_base_size_12_overflow_absolute() -> Vec<u8> {
    with_iloc(iloc_all_items_with(
        1,
        Sizes::new(4, 4, 12, 0),
        u64::MAX - 15,
        0,
        false,
    ))
}

/// `base_offset_size` 12 whose base is `01 00 .. 00` (2^88: it does not fit
/// 64 bits, so it reads as 0), the Exif item only, at its absolute offset.
pub fn iloc_base_size_12_overflow() -> Vec<u8> {
    with_iloc(|o| {
        let mut base = vec![0u8; 12];
        base[0] = 1;
        iloc_wide(1, Sizes::new(4, 4, 12, 0), 2, &base, &[], o.exif, EXIF_LEN)
    })
}

/// A base offset and extent offset whose sum overflows 64 bits.
pub fn iloc_overflow() -> Vec<u8> {
    with_iloc(|o| {
        let item = LocItem {
            id: 2,
            method: 0,
            dref: 0,
            base: u64::MAX - 8,
            extents: vec![ext(100, 4)],
        };
        iloc(
            0,
            Sizes::new(4, 4, 8, 0),
            &[
                LocItem {
                    base: 0,
                    ..loc(1, o.hvc1, HVC1_LEN)
                },
                item,
            ],
        )
    })
}

// Other headers.

/// A `size` 1 box with 8 to 15 bytes left: its `largesize` does not fit.
pub fn largesize_does_not_fit() -> Vec<u8> {
    let mut p = Parts::new();
    p.tail = [1u32.to_be_bytes().as_slice(), b"free", &[0, 0, 0, 0]].concat();
    p.build()
}

/// A `largesize` below 16.
pub fn largesize_below_16() -> Vec<u8> {
    let mut p = Parts::new();
    p.tail = large_with(b"free", 12, &[0; 8]);
    p.build()
}

/// `size` 0 inside a container: the last `ipco` child runs to the `ipco` end.
pub fn size_zero_in_ipco() -> Vec<u8> {
    let colr = bx(b"colr", b"nclx\0\x01\0\x0d\0\x06\x80");
    let last = to_end(b"hvcC", &[9; 12]);
    let ipco = bx(b"ipco", &[colr, last].concat());
    let ipma = full_box(b"ipma", 0, &0u32.to_be_bytes());
    let mut p = Parts::new();
    p.iprp = bx(b"iprp", &[ipco, ipma].concat());
    p.build()
}

/// An `iref` child that declares more IDs than it holds.
pub fn iref_child_truncated() -> Vec<u8> {
    let mut p = Parts::new();
    let mut body = vec![0, 0, 0, 0];
    body.extend_from_slice(&bx(b"cdsc", &[0, 2, 0, 9, 0, 1]));
    p.iref = bx(b"iref", &body);
    p.build()
}

// ── Metadata outside the items (SPEC-067) ────────────────────────────────

/// The UUID of an XMP packet in a top-level `uuid` box
/// (BE7ACFCB-97A9-42E8-9C71-999491E3AFAC).
pub const XMP_UUID: [u8; 16] = [
    0xBE, 0x7A, 0xCF, 0xCB, 0x97, 0xA9, 0x42, 0xE8, 0x9C, 0x71, 0x99, 0x94, 0x91, 0xE3, 0xAF, 0xAC,
];
/// Canon's `CMT1` to `CMT4` container (85C0B687-820F-11E0-8111-F4CE462B6A48).
pub const CANON_UUID: [u8; 16] = [
    0x85, 0xC0, 0xB6, 0x87, 0x82, 0x0F, 0x11, 0xE0, 0x81, 0x11, 0xF4, 0xCE, 0x46, 0x2B, 0x6A, 0x48,
];
/// The SphericalVideoXML UUID (FFCC8263-F855-4A93-8814-587A02521FDD).
pub const SPHERICAL_UUID: [u8; 16] = [
    0xFF, 0xCC, 0x82, 0x63, 0xF8, 0x55, 0x4A, 0x93, 0x88, 0x14, 0x58, 0x7A, 0x02, 0x52, 0x1F, 0xDD,
];

/// A box over `children` laid end to end.
pub fn container(ty: &[u8; 4], children: &[Vec<u8>]) -> Vec<u8> {
    bx(ty, &children.concat())
}

/// A little-endian TIFF whose IFD0 holds one entry, `Artist` (a string of at
/// least 4 bytes with its NUL, stored by offset).
pub fn artist_tiff(artist: &str) -> Vec<u8> {
    let mut t = b"II*\0".to_vec();
    t.extend_from_slice(&8u32.to_le_bytes());
    t.extend_from_slice(&1u16.to_le_bytes());
    t.extend_from_slice(&0x013Bu16.to_le_bytes());
    t.extend_from_slice(&2u16.to_le_bytes());
    t.extend_from_slice(&(artist.len() as u32 + 1).to_le_bytes());
    t.extend_from_slice(&26u32.to_le_bytes());
    t.extend_from_slice(&0u32.to_le_bytes());
    t.extend_from_slice(artist.as_bytes());
    t.push(0);
    t
}

/// An XMP packet with `xmp:CreatorTool` `tool`.
pub fn xmp_packet(tool: &str) -> Vec<u8> {
    format!(
        "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\
         <x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF \
         xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\
         <rdf:Description rdf:about=\"\" xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\">\
         <xmp:CreatorTool>{tool}</xmp:CreatorTool></rdf:Description></rdf:RDF>\
         </x:xmpmeta><?xpacket end=\"w\"?>"
    )
    .into_bytes()
}

/// A Canon `uuid` over `(type, payload)` children.
pub fn canon_uuid(children: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let body: Vec<Vec<u8>> = children.iter().map(|(t, p)| bx(t, p)).collect();
    uuid(&CANON_UUID, &body.concat())
}

/// An `mvhd`-style header box (`mvhd`, `tkhd` or `mdhd`) of `version` with
/// these creation and modification times, then 12 bytes of filler.
pub fn dated(ty: &[u8; 4], version: u8, create: u64, modify: u64) -> Vec<u8> {
    let mut p = vec![version, 0, 0, 0];
    if version == 1 {
        p.extend_from_slice(&create.to_be_bytes());
        p.extend_from_slice(&modify.to_be_bytes());
    } else {
        p.extend_from_slice(&(create as u32).to_be_bytes());
        p.extend_from_slice(&(modify as u32).to_be_bytes());
    }
    p.extend_from_slice(&[0; 12]);
    bx(ty, &p)
}

/// A plain (not full) `meta` box over `children`.
pub fn plain_meta(children: &[Vec<u8>]) -> Vec<u8> {
    bx(b"meta", &children.concat())
}

/// A `udta` holding a `©xyz` box: the leaf of the depth-limit shapes.
pub fn udta_gps_for_depth() -> Vec<u8> {
    container(b"udta", &[bx(b"\xa9xyz", b"gps")])
}

/// A file of `ftyp`, `pre`, a `meta` that holds only an `hvc1` item, `mdat`,
/// then `tail`. `pre` and `tail` are whole boxes (the places a `moov`, a
/// `uuid` or a `udta` goes).
pub fn bare(pre: &[Vec<u8>], tail: &[Vec<u8>]) -> Vec<u8> {
    let mut p = Parts::new();
    p.iinf = iinf(0, 1, &[infe(2, 1, b"hvc1", "", None)]);
    p.iref = Vec::new();
    p.iloc = Box::new(|o| iloc(0, Sizes::new(4, 4, 0, 0), &[loc(1, o.hvc1, HVC1_LEN)]));
    p.pre = pre.concat();
    p.tail = tail.concat();
    p.build()
}

/// SPEC-067 seed: TIFFs in a `moov/udta/RMKN` and in Canon's `CMT1`.
pub fn outside_tiff_file() -> Vec<u8> {
    let udta = container(b"udta", &[bx(b"RMKN", &artist_tiff("InRmkn"))]);
    let canon = canon_uuid(&[(b"CMT1", artist_tiff("InCmt1"))]);
    bare(&[], &[container(b"moov", &[udta, canon])])
}

/// SPEC-067 seed: XMP in a top-level `uuid` and in `moov/udta/XMP_`.
pub fn outside_xmp_file() -> Vec<u8> {
    let top = uuid(&XMP_UUID, &xmp_packet("UuidTool"));
    let udta = container(b"udta", &[bx(b"XMP_", &xmp_packet("UdtaTool"))]);
    bare(&[top], &[container(b"moov", &[udta])])
}

/// SPEC-067 seed: `udta` children that are counted, not read (`©mak`, `©mod`).
pub fn outside_udta_counted_file() -> Vec<u8> {
    let udta = container(
        b"udta",
        &[
            bx(b"\xa9mak", b"\0\x04\x15\xc7Acme"),
            bx(b"\xa9mod", b"\0\x05\x15\xc7Model"),
        ],
    );
    bare(&[], &[container(b"moov", &[udta])])
}

/// SPEC-067 seed: a `keys` and an `ilst` inside the HEIC's own `meta`.
pub fn outside_keys_ilst_file() -> Vec<u8> {
    let key = b"com.apple.quicktime.make";
    let mut keys = 1u32.to_be_bytes().to_vec();
    keys.extend_from_slice(&((key.len() + 8) as u32).to_be_bytes());
    keys.extend_from_slice(b"mdta");
    keys.extend_from_slice(key);
    let mut data = 1u32.to_be_bytes().to_vec();
    data.extend_from_slice(&0u32.to_be_bytes());
    data.extend_from_slice(b"Acme");
    let ilst = bx(b"ilst", &bx(&1u32.to_be_bytes(), &bx(b"data", &data)));
    let mut p = Parts::new();
    p.extra = vec![full_box(b"keys", 0, &keys), ilst];
    p.build()
}

/// SPEC-067 seed: a `moov` with a dated `mvhd` and a dated `trak/tkhd`.
pub fn outside_dated_mvhd_file() -> Vec<u8> {
    let trak = container(b"trak", &[dated(b"tkhd", 1, 3_700_000_000, 0)]);
    bare(
        &[],
        &[container(
            b"moov",
            &[dated(b"mvhd", 0, 3_700_000_000, 3_700_000_000), trak],
        )],
    )
}

/// SPEC-067 seed (verify round 1): a plain `meta` with an `ilst` inside
/// `moof/traf`, which ExifTool reads for GPS.
pub fn outside_moof_traf_meta_file() -> Vec<u8> {
    let ilst = bx(b"ilst", &bx(b"\xa9xyz", b"data"));
    let traf = container(b"traf", &[plain_meta(&[ilst])]);
    bare(&[], &[container(b"moof", &[traf])])
}

/// SPEC-067 seed (verify round 1): `©` atoms at the top level and directly in
/// a `moov` and a `trak`, outside any `udta`.
pub fn outside_copyright_atoms_file() -> Vec<u8> {
    let atom = || bx(b"\xa9xyz", b"\0\x04\x15\xc7Acme");
    bare(
        &[],
        &[
            atom(),
            container(b"moov", &[atom(), container(b"trak", &[atom()])]),
        ],
    )
}

/// Every shape with its seed name: the real files, `minimal` and one entry
/// per row of the SPEC-060 measured table (plus the header edge cases).
pub fn seeds() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("real-sips-bare", SIPS_BARE.to_vec()),
        ("real-sips-exif-xmp", SIPS_EXIF_XMP.to_vec()),
        ("minimal", minimal()),
        ("largesize-meta", largesize_meta()),
        ("size-zero-mdat", size_zero_mdat()),
        ("trailing-free-largesize", trailing_free_largesize()),
        ("uuid-box", uuid_box()),
        (
            "uuid-size-16-before-meta",
            uuid_small_before_meta(16, false),
        ),
        ("size4-in-ipco", size4_in_ipco()),
        ("trailing-size4", trailing_size4()),
        ("ipco-past-iprp", ipco_past_iprp()),
        ("mdat-past-eof", mdat_past_eof()),
        ("trailing-largesize-past-eof", trailing_largesize_past_eof()),
        ("meta-past-eof", meta_past_eof()),
        ("cut-inside-meta", cut_inside_meta()),
        ("cut-inside-mdat", cut_inside_mdat()),
        ("stray3-at-eof", stray3_at_eof()),
        ("stray3-in-ipco", stray3_in_ipco()),
        ("no-ftyp", no_ftyp()),
        ("brand-avif", brand_avif()),
        ("ftyp-no-compat", ftyp_no_compat()),
        ("ftyp-empty", ftyp_empty()),
        ("ftyp-only", ftyp_only()),
        ("meta-version-1", meta_version_1()),
        ("meta-after-mdat", meta_after_mdat()),
        ("two-metas-first-bad", two_metas_first_bad()),
        ("two-metas-second-bad", two_metas_second_bad()),
        ("meta-in-free", meta_in_free()),
        ("iinf-count-1", iinf_count_1()),
        ("iinf-count-5", iinf_count_5()),
        ("iinf-foreign-child", iinf_foreign_child()),
        ("infe-v1-exif", infe_v1_exif()),
        ("infe-size-10", infe_size_10()),
        ("infe-v3", infe_v3()),
        ("iref-v1", iref_v1()),
        ("iloc-v1", iloc_v1()),
        ("iloc-v2", iloc_v2()),
        ("iloc-index-size-4", iloc_index_size_4()),
        ("iloc-offset8-length8", iloc_offset8_length8()),
        ("iloc-base-100", iloc_base_100()),
        ("iloc-exif-in-idat", iloc_exif_in_idat()),
        ("iloc-two-extents", iloc_two_extents()),
        ("iloc-offset-size-0", iloc_offset_size_0()),
        ("iloc-version-3", iloc_version_3()),
        ("iloc-count-65535", iloc_count_65535()),
        ("iloc-duplicate-later-bad", iloc_duplicate_later_bad()),
        ("iloc-duplicate-first-bad", iloc_duplicate_first_bad()),
        ("iloc-unknown-id", iloc_unknown_id()),
        ("extent-past-eof", extent_past_eof()),
        ("extent-straddles-eof", extent_straddles_eof()),
        ("extent-length-zero", extent_length_zero()),
        ("iloc-bad-offset-size-3", iloc_bad_offset_size(3)),
        ("iloc-bad-offset-size-9", iloc_bad_offset_size(9)),
        ("iloc-index-size-2", iloc_index_size_2()),
        ("iloc-index-size-12-wide", iloc_index_size_12_wide()),
        ("iloc-v2-index-size-2", iloc_v2_index_size_2()),
        ("iloc-base-size-2", iloc_base_size_2()),
        ("iloc-base-size-2-nonzero", iloc_base_size_2_nonzero()),
        ("iloc-base-size-12-overflow", iloc_base_size_12_overflow()),
        ("iloc-base-size-2-absolute", iloc_base_size_2_absolute()),
        (
            "iloc-base-size-12-overflow-absolute",
            iloc_base_size_12_overflow_absolute(),
        ),
        ("iloc-overflow", iloc_overflow()),
        ("largesize-does-not-fit", largesize_does_not_fit()),
        ("largesize-below-16", largesize_below_16()),
        ("size-zero-in-ipco", size_zero_in_ipco()),
        ("iref-child-truncated", iref_child_truncated()),
        // SPEC-067: metadata outside the items.
        ("outside-tiff", outside_tiff_file()),
        ("outside-xmp", outside_xmp_file()),
        ("outside-udta-counted", outside_udta_counted_file()),
        ("outside-keys-ilst", outside_keys_ilst_file()),
        ("outside-dated-mvhd", outside_dated_mvhd_file()),
        ("outside-moof-traf-meta", outside_moof_traf_meta_file()),
        ("outside-copyright-atoms", outside_copyright_atoms_file()),
    ]
}
