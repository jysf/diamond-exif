//! Deterministic writer for the fuzz seeds (SPEC-006 `tiff_ifd`, SPEC-009
//! `jpeg_segments`).
//!
//! `cargo run --example fuzz_seeds` rewrites `fuzz/seeds/tiff_ifd/` and
//! `fuzz/seeds/jpeg_segments/`. Output is a
//! pure function of this file (no clock, no randomness, no environment), so two
//! runs produce byte-identical seeds. The seeds are hand-built, a few hundred
//! bytes each, and are this repository's own work: the shapes follow TIFF 6.0
//! section 2 (header, IFD, entry layout). std only; examples are not part of
//! the library lint set.

use std::fs;
use std::path::PathBuf;

// The full-house inputs and the report fixtures, shared with
// `tests/report_render.rs` so the seeds cannot drift from the tests.
#[path = "../tests/support/report_inputs.rs"]
mod report_inputs;

// SPEC-019: the synthetic real-world shapes (MPO, split APP13, APP10, COM, a
// trailer, a Canon-style note, a 64 KB Exif) become seeds named `shape-<name>`
// in `jpeg_segments` and `audit`, byte-identical to the fixtures.
#[path = "../tests/support/oracle_tiff.rs"]
mod oracle_tiff;
// SPEC-028: the PNG chunk fixtures become the `png_chunks` seeds.
#[path = "../tests/support/png_shapes.rs"]
mod png_shapes;
// SPEC-030: the WebP RIFF fixtures become the `webp_riff` seeds.
#[path = "../tests/support/real_shapes.rs"]
mod real_shapes;
#[path = "../tests/support/webp_shapes.rs"]
mod webp_shapes;
// SPEC-060: the HEIC box fixtures become the `heic_boxes` seeds.
#[path = "../tests/support/heic_item_shapes.rs"]
mod heic_item_shapes;
#[path = "../tests/support/heic_shapes.rs"]
mod heic_shapes;
// SPEC-069: the C2PA box fixtures become three `heic_boxes` seeds.
#[path = "../tests/support/c2pa_shapes.rs"]
mod c2pa_shapes;
// SPEC-070: and two top-level `udta` fixtures (rows A and V).
#[path = "../tests/support/heic_udta_shapes.rs"]
mod heic_udta_shapes;
#[path = "../tests/support/oracle_jpeg.rs"]
mod oracle_jpeg;
#[path = "../tests/support/oracle_png.rs"]
mod oracle_png;
#[path = "../tests/support/oracle_webp.rs"]
mod oracle_webp;
#[path = "../tests/support/tools.rs"]
mod tools;
// SPEC-038: the measured carrier rows become the `rewrite_webp` shapes.
#[path = "../tests/support/webp_carriers.rs"]
mod webp_carriers;
// SPEC-025: the Exif block shapes become the `exif_block` seeds.
#[path = "../tests/support/exif_block_shapes.rs"]
mod exif_block_shapes;
// SPEC-020: the strip fixtures.
#[path = "../tests/support/strip_shapes.rs"]
mod strip_shapes;
#[path = "../tests/support/tiff_shapes.rs"]
mod tiff_shapes;
// SPEC-021: the Exif entry fixtures and leak inputs.
#[path = "../tests/support/exif_layout.rs"]
mod exif_layout;
#[path = "../tests/support/exif_records.rs"]
mod exif_records;

const BYTE: u16 = 1;
const ASCII: u16 = 2;
const SHORT: u16 = 3;
const LONG: u16 = 4;
const RATIONAL: u16 = 5;
const SBYTE: u16 = 6;
const SSHORT: u16 = 8;
const SLONG: u16 = 9;
const SRATIONAL: u16 = 10;
const FLOAT: u16 = 11;
const DOUBLE: u16 = 12;
const SUB_IFDS: u16 = 330;
const EXIF_IFD: u16 = 0x8769;
const GPS_INFO: u16 = 0x8825;
const INTEROP_IFD: u16 = 0xA005;

/// What goes in an entry's 4-byte value field.
enum Val {
    /// Bytes written verbatim into the field (value stored inline).
    Inline([u8; 4]),
    /// Payload appended after the IFD; the field holds its offset.
    Ext(Vec<u8>),
    /// A literal offset, deliberately not backed by any data.
    Raw(u32),
    /// Offsets of other IFDs (by index). Sets the entry count itself.
    Refs(Vec<usize>),
}

struct Entry {
    tag: u16,
    typ: u16,
    count: u32,
    val: Val,
}

/// Where an IFD's chain pointer leads.
enum Next {
    End,
    Ifd(usize),
    Raw(u32),
}

struct Ifd {
    entries: Vec<Entry>,
    next: Next,
}

struct Writer {
    big: bool,
}

impl Writer {
    fn u16(&self, v: u16) -> [u8; 2] {
        if self.big {
            v.to_be_bytes()
        } else {
            v.to_le_bytes()
        }
    }

    fn u32(&self, v: u32) -> [u8; 4] {
        if self.big {
            v.to_be_bytes()
        } else {
            v.to_le_bytes()
        }
    }

    fn header(&self, ifd0: u32) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(if self.big { b"MM" } else { b"II" });
        out.extend_from_slice(&self.u16(42));
        out.extend_from_slice(&self.u32(ifd0));
        out
    }

    /// Lay the IFDs out one after another right behind the header, each
    /// followed by its external payloads. Sizes do not depend on offsets, so
    /// one pass computes every IFD's position and a second writes the bytes.
    fn build(&self, ifds: &[Ifd]) -> Vec<u8> {
        let mut starts = Vec::new();
        let mut pos: usize = 8;
        for ifd in ifds {
            starts.push(pos);
            pos += 2 + 12 * ifd.entries.len() + 4;
            for e in &ifd.entries {
                match &e.val {
                    Val::Ext(bytes) => pos += bytes.len(),
                    Val::Refs(r) if r.len() > 1 => pos += 4 * r.len(),
                    _ => {}
                }
            }
        }
        let off = |i: usize| u32::try_from(starts[i]).expect("seed fits u32");

        let mut out = self.header(off(0));
        for ifd in ifds {
            let mut table = Vec::new();
            let mut ext = Vec::new();
            let ext_base = out.len() + 2 + 12 * ifd.entries.len() + 4;
            table.extend_from_slice(&self.u16(u16::try_from(ifd.entries.len()).expect("few")));
            for e in &ifd.entries {
                let ext_at = |ext: &Vec<u8>| u32::try_from(ext_base + ext.len()).expect("u32");
                table.extend_from_slice(&self.u16(e.tag));
                table.extend_from_slice(&self.u16(e.typ));
                match &e.val {
                    Val::Inline(b) => {
                        table.extend_from_slice(&self.u32(e.count));
                        table.extend_from_slice(b);
                    }
                    Val::Ext(bytes) => {
                        table.extend_from_slice(&self.u32(e.count));
                        table.extend_from_slice(&self.u32(ext_at(&ext)));
                        ext.extend_from_slice(bytes);
                    }
                    Val::Raw(v) => {
                        table.extend_from_slice(&self.u32(e.count));
                        table.extend_from_slice(&self.u32(*v));
                    }
                    Val::Refs(r) => {
                        let n = u32::try_from(r.len()).expect("few");
                        table.extend_from_slice(&self.u32(n));
                        if let [only] = r.as_slice() {
                            table.extend_from_slice(&self.u32(off(*only)));
                        } else {
                            table.extend_from_slice(&self.u32(ext_at(&ext)));
                            for i in r {
                                ext.extend_from_slice(&self.u32(off(*i)));
                            }
                        }
                    }
                }
            }
            let next = match ifd.next {
                Next::End => 0,
                Next::Ifd(i) => off(i),
                Next::Raw(v) => v,
            };
            table.extend_from_slice(&self.u32(next));
            out.extend_from_slice(&table);
            out.extend_from_slice(&ext);
        }
        out
    }

    fn short_inline(&self, v: u16) -> Val {
        let mut b = [0u8; 4];
        b[..2].copy_from_slice(&self.u16(v));
        Val::Inline(b)
    }

    fn long_inline(&self, v: u32) -> Val {
        Val::Inline(self.u32(v))
    }

    fn rational(&self, num: u32, den: u32) -> Vec<u8> {
        let mut b = self.u32(num).to_vec();
        b.extend_from_slice(&self.u32(den));
        b
    }
}

fn entry(tag: u16, typ: u16, count: u32, val: Val) -> Entry {
    Entry {
        tag,
        typ,
        count,
        val,
    }
}

/// An IFD with a handful of well-formed entries: inline LONG/SHORT, external
/// SHORT array, ASCII, RATIONAL and SRATIONAL payloads.
fn valid(w: &Writer) -> Vec<u8> {
    let mut bps = w.u16(8).to_vec();
    bps.extend_from_slice(&w.u16(8));
    bps.extend_from_slice(&w.u16(8));
    let ifd = Ifd {
        entries: vec![
            entry(256, LONG, 1, w.long_inline(4)),
            entry(257, SHORT, 1, w.short_inline(2)),
            entry(258, SHORT, 3, Val::Ext(bps)),
            entry(270, ASCII, 6, Val::Ext(b"hello\0".to_vec())),
            entry(274, SHORT, 1, w.short_inline(6)),
            entry(282, RATIONAL, 1, Val::Ext(w.rational(72, 1))),
            entry(
                37380,
                SRATIONAL,
                1,
                Val::Ext(w.rational(u32::MAX - 2, 3)), // reads as -3/3 signed
            ),
        ],
        next: Next::End,
    };
    w.build(&[ifd])
}

fn small_ifd(w: &Writer, next: Next, extra: Vec<Entry>) -> Ifd {
    let mut entries = vec![entry(256, LONG, 1, w.long_inline(1))];
    entries.extend(extra);
    Ifd { entries, next }
}

fn subifd(w: &Writer) -> Vec<u8> {
    let ifds = [
        small_ifd(
            w,
            Next::End,
            vec![entry(SUB_IFDS, LONG, 2, Val::Refs(vec![1, 2]))],
        ),
        small_ifd(w, Next::End, vec![]),
        small_ifd(w, Next::End, vec![]),
    ];
    w.build(&ifds)
}

fn chain(w: &Writer) -> Vec<u8> {
    let ifds = [
        small_ifd(w, Next::Ifd(1), vec![]),
        small_ifd(w, Next::Ifd(2), vec![]),
        small_ifd(w, Next::End, vec![]),
    ];
    w.build(&ifds)
}

/// Header only to byte 5: the offset field is cut short.
fn truncated_header(w: &Writer) -> Vec<u8> {
    let mut b = w.header(8);
    b.truncate(5);
    b
}

fn ifd0_offset_zero(w: &Writer) -> Vec<u8> {
    w.header(0)
}

/// A table that declares 0xFFFF entries and carries three bytes of them.
fn entry_count_past_eof(w: &Writer) -> Vec<u8> {
    let mut b = w.header(8);
    b.extend_from_slice(&w.u16(0xFFFF));
    b.extend_from_slice(&[0, 1, 2]);
    b
}

/// Well-formed table whose external offsets all point past the end.
fn payload_past_eof(w: &Writer) -> Vec<u8> {
    let ifd = Ifd {
        entries: vec![
            entry(256, LONG, 1, w.long_inline(4)),
            entry(700, BYTE, 16, Val::Raw(0xFFFF_FF00)),
            entry(701, LONG, 64, Val::Raw(0x0000_0100)),
        ],
        next: Next::End,
    };
    w.build(&[ifd])
}

/// Counts whose `count * size` is enormous or overflows 32 bits. They sit on
/// non-SubIFD tags so the header still parses and the payload readers get
/// hit.
fn count_overflow(w: &Writer) -> Vec<u8> {
    let ifd = Ifd {
        entries: vec![
            entry(700, RATIONAL, u32::MAX, Val::Raw(16)),
            entry(701, LONG, u32::MAX, Val::Raw(16)),
            entry(702, SHORT, 0x8000_0000, Val::Raw(16)),
            entry(703, SRATIONAL, 0x2000_0001, Val::Raw(u32::MAX)),
            entry(704, BYTE, 0, Val::Raw(0)),
            entry(705, 99, 1, Val::Raw(0)),
        ],
        next: Next::End,
    };
    w.build(&[ifd])
}

/// A valid IFD whose chain pointer leads far past the end.
fn next_past_eof(w: &Writer) -> Vec<u8> {
    w.build(&[small_ifd(w, Next::Raw(0xFFFF_0000), vec![])])
}

/// IFD0's chain pointer leads back to itself.
fn self_cycle(w: &Writer) -> Vec<u8> {
    w.build(&[small_ifd(w, Next::Ifd(0), vec![])])
}

/// IFD0 -> SubIFD 1 -> SubIFD 0.
fn two_hop_cycle(w: &Writer) -> Vec<u8> {
    let ifds = [
        small_ifd(
            w,
            Next::End,
            vec![entry(SUB_IFDS, LONG, 1, Val::Refs(vec![1]))],
        ),
        small_ifd(
            w,
            Next::End,
            vec![entry(SUB_IFDS, LONG, 1, Val::Refs(vec![0]))],
        ),
    ];
    w.build(&ifds)
}

/// Twelve IFDs, each the SubIFD of the last: past the depth limit.
fn deep_nesting(w: &Writer) -> Vec<u8> {
    let n = 12;
    let ifds: Vec<Ifd> = (0..n)
        .map(|i| {
            let extra = if i + 1 < n {
                vec![entry(SUB_IFDS, LONG, 1, Val::Refs(vec![i + 1]))]
            } else {
                vec![]
            };
            small_ifd(w, Next::End, extra)
        })
        .collect();
    w.build(&ifds)
}

/// IFD0 is valid; its `SubIFDs` pointer leads far past the end. The tolerant
/// walk keeps IFD0 and reports one issue.
fn corrupt_subifd(w: &Writer) -> Vec<u8> {
    w.build(&[small_ifd(
        w,
        Next::End,
        vec![entry(SUB_IFDS, LONG, 1, Val::Raw(0xFFFF_FF00))],
    )])
}

/// `SubIFDs` carries a non-LONG type (SRATIONAL), so the pointer itself is
/// unreadable; IFD0's chain still leads to a valid IFD1.
fn malformed_subifds_tag(w: &Writer) -> Vec<u8> {
    let ifds = [
        small_ifd(
            w,
            Next::Ifd(1),
            vec![entry(SUB_IFDS, SRATIONAL, 1, Val::Raw(0))],
        ),
        small_ifd(w, Next::End, vec![]),
    ];
    w.build(&ifds)
}

/// Nine IFDs, each the SubIFD of the last: depths 0..=8, exactly at the depth
/// limit, deepest terminal. Clean, unlike `deep-nesting`.
fn depth_limit_exact(w: &Writer) -> Vec<u8> {
    let n = 9;
    let ifds: Vec<Ifd> = (0..n)
        .map(|i| {
            let extra = if i + 1 < n {
                vec![entry(SUB_IFDS, LONG, 1, Val::Refs(vec![i + 1]))]
            } else {
                vec![]
            };
            small_ifd(w, Next::End, extra)
        })
        .collect();
    w.build(&ifds)
}

/// A valid file with all three pointer IFDs: IFD0 -> Exif -> Interop, and
/// IFD0 -> GPS. Clean under the pointer-tag walk.
fn exif_gps_interop(w: &Writer) -> Vec<u8> {
    let ifds = [
        small_ifd(
            w,
            Next::End,
            vec![
                entry(EXIF_IFD, LONG, 1, Val::Refs(vec![1])),
                entry(GPS_INFO, LONG, 1, Val::Refs(vec![3])),
            ],
        ),
        small_ifd(
            w,
            Next::End,
            vec![entry(INTEROP_IFD, LONG, 1, Val::Refs(vec![2]))],
        ),
        small_ifd(w, Next::End, vec![]),
        small_ifd(w, Next::End, vec![]),
    ];
    w.build(&ifds)
}

/// The GPS pointer leads far past the end; IFD0 and the Exif IFD stay
/// readable and the walk records one issue.
fn gps_past_eof_exif_ok(w: &Writer) -> Vec<u8> {
    let ifds = [
        small_ifd(
            w,
            Next::End,
            vec![
                entry(EXIF_IFD, LONG, 1, Val::Refs(vec![1])),
                entry(GPS_INFO, LONG, 1, Val::Raw(0xFFFF_FF00)),
            ],
        ),
        small_ifd(w, Next::End, vec![]),
    ];
    w.build(&ifds)
}

/// The Exif pointer leads back to IFD0: a cycle through a pointer tag.
fn exif_points_at_ifd0(w: &Writer) -> Vec<u8> {
    w.build(&[small_ifd(
        w,
        Next::End,
        vec![entry(EXIF_IFD, LONG, 1, Val::Refs(vec![0]))],
    )])
}

/// A pointer tag with count 2 (must be exactly 1) and one with count 0.
fn pointer_bad_count(w: &Writer) -> Vec<u8> {
    w.build(&[small_ifd(
        w,
        Next::End,
        vec![
            entry(EXIF_IFD, LONG, 2, Val::Raw(0xFFFF_FF00)),
            entry(GPS_INFO, LONG, 0, Val::Raw(0)),
        ],
    )])
}

/// `SubIFDs` declares 100,000 offsets with no payload behind them: rejected by
/// the count cap before any offset is decoded.
fn subifds_count_over_cap(w: &Writer) -> Vec<u8> {
    w.build(&[small_ifd(
        w,
        Next::End,
        vec![entry(SUB_IFDS, LONG, 100_000, Val::Raw(0xFFFF_FF00))],
    )])
}

/// The Exif IFD carries a non-zero next-word leading to a valid IFD. Leaf
/// kinds never chain, so that IFD must not be followed.
fn leaf_next_word(w: &Writer) -> Vec<u8> {
    let ifds = [
        small_ifd(
            w,
            Next::End,
            vec![entry(EXIF_IFD, LONG, 1, Val::Refs(vec![1]))],
        ),
        small_ifd(w, Next::Ifd(2), vec![]),
        small_ifd(w, Next::End, vec![]),
    ];
    w.build(&ifds)
}

/// SPEC-066: the last IFD ends `trailing` (0 to 3) bytes into its next-IFD
/// word, at the end of the data. Every value is inline, so no payload follows
/// the table and cutting the word cuts the data.
fn cut_next_word(mut bytes: Vec<u8>, trailing: usize) -> Vec<u8> {
    bytes.truncate(bytes.len() - 4 + trailing);
    bytes
}

/// IFD0 (`Make`, `Model` and `Orientation`, inline) and nothing after.
fn ifd0_inline_only(w: &Writer) -> Vec<u8> {
    let ifd = Ifd {
        entries: vec![
            entry(271, ASCII, 4, inline_bytes(b"Abc\0")),
            entry(272, ASCII, 4, inline_bytes(b"Xyz\0")),
            entry(274, SHORT, 1, w.short_inline(6)),
        ],
        next: Next::End,
    };
    w.build(&[ifd])
}

/// IFD0 (`Make`, the Exif pointer) then an Exif IFD (`ExifVersion`,
/// `ExifImageWidth`) that is the last thing in the data.
fn exif_ifd_last(w: &Writer) -> Vec<u8> {
    let ifd0 = Ifd {
        entries: vec![
            entry(271, ASCII, 4, inline_bytes(b"Abc\0")),
            entry(EXIF_IFD, LONG, 1, Val::Refs(vec![1])),
        ],
        next: Next::End,
    };
    let exif = Ifd {
        entries: vec![
            entry(0x9000, 7, 4, inline_bytes(b"0232")),
            entry(0xA002, LONG, 1, w.long_inline(640)),
        ],
        next: Next::End,
    };
    w.build(&[ifd0, exif])
}

/// Up to four bytes stored inline, zero padded.
fn inline_bytes(b: &[u8]) -> Val {
    let mut v = [0u8; 4];
    v[..b.len()].copy_from_slice(b);
    Val::Inline(v)
}

/// ASCII entries in every hostile shape: count 0, unterminated, an embedded
/// NUL with a second string behind it, inline terminated values, and Latin-1
/// bytes that are not UTF-8.
fn ascii_shapes(w: &Writer) -> Vec<u8> {
    w.build(&[Ifd {
        entries: vec![
            entry(270, ASCII, 0, inline_bytes(b"")),
            entry(271, ASCII, 5, Val::Ext(b"Canon".to_vec())),
            entry(272, ASCII, 6, Val::Ext(b"ab\0cd\0".to_vec())),
            entry(305, ASCII, 4, inline_bytes(b"abc\0")),
            entry(306, ASCII, 3, inline_bytes(b"ab\0")),
            entry(315, ASCII, 1, inline_bytes(b"\0")),
            entry(
                33432,
                ASCII,
                8,
                Val::Ext(vec![0x43, 0xE9, 0xFF, 0xC3, 0x28, 0x00, 0x7F, 0x00]),
            ),
            // DateTimeOriginal, and a BYTE entry where ASCII would be
            // expected (the ASCII reader must refuse it).
            entry(
                0x9003,
                ASCII,
                20,
                Val::Ext(b"2024:01:02 03:04:05\0".to_vec()),
            ),
            entry(274, BYTE, 4, inline_bytes(b"abc\0")),
        ],
        next: Next::End,
    }])
}

/// SBYTE/SSHORT/SLONG extremes and FLOAT/DOUBLE specials (NaN with a payload,
/// infinity, subnormal, -0.0), each inline and external.
fn signed_and_float(w: &Writer) -> Vec<u8> {
    let sshort = |vals: &[i16]| -> Vec<u8> { vals.iter().flat_map(|v| w.u16(*v as u16)).collect() };
    let slong = |vals: &[i32]| -> Vec<u8> { vals.iter().flat_map(|v| w.u32(*v as u32)).collect() };
    let float_bits = |vals: &[u32]| -> Vec<u8> { vals.iter().flat_map(|v| w.u32(*v)).collect() };
    let double_bits = |vals: &[u64]| -> Vec<u8> {
        vals.iter()
            .flat_map(|v| {
                let (hi, lo) = ((*v >> 32) as u32, *v as u32);
                if w.big {
                    [w.u32(hi), w.u32(lo)]
                } else {
                    [w.u32(lo), w.u32(hi)]
                }
                .concat()
            })
            .collect()
    };
    w.build(&[Ifd {
        entries: vec![
            entry(1, SBYTE, 3, inline_bytes(&[0xFF, 0x7F, 0x80])),
            entry(2, SBYTE, 6, Val::Ext(vec![0x80, 1, 0xFF, 5, 0xFE, 3])),
            entry(3, SSHORT, 1, inline_bytes(&sshort(&[-32768]))),
            entry(4, SSHORT, 3, Val::Ext(sshort(&[-2, 32767, -32768]))),
            entry(5, SLONG, 1, inline_bytes(&slong(&[i32::MIN]))),
            entry(6, SLONG, 3, Val::Ext(slong(&[i32::MIN, -1, i32::MAX]))),
            entry(7, FLOAT, 1, inline_bytes(&float_bits(&[0x7FC0_1234]))),
            entry(
                8,
                FLOAT,
                5,
                Val::Ext(float_bits(&[
                    0x3FC0_0000,
                    0x8000_0000,
                    0x7F80_0000,
                    0x7FC0_1234,
                    0x0000_0001,
                ])),
            ),
            entry(
                9,
                DOUBLE,
                1,
                Val::Ext(double_bits(&[0x7FF8_0000_DEAD_BEEF])),
            ),
            entry(
                10,
                DOUBLE,
                5,
                Val::Ext(double_bits(&[
                    0x7E37_E43C_8800_759C,
                    0x8000_0000_0000_0000,
                    0xFFF0_0000_0000_0000,
                    0x7FF8_0000_DEAD_BEEF,
                    0x0000_0000_0000_0001,
                ])),
            ),
        ],
        next: Next::End,
    }])
}

/// ASCII counts that run past the end of the file, exceed the value cap, or
/// overflow `count * size`, next to one valid string.
fn ascii_count_past_eof(w: &Writer) -> Vec<u8> {
    w.build(&[Ifd {
        entries: vec![
            entry(271, ASCII, 64, Val::Raw(0xFFFF_FF00)),
            entry(272, ASCII, 1_048_577, Val::Raw(0)),
            entry(305, ASCII, u32::MAX, Val::Raw(0)),
            entry(306, ASCII, 5, Val::Ext(b"ok\0\0\0".to_vec())),
            entry(315, ASCII, 200, Val::Raw(8)),
        ],
        next: Next::End,
    }])
}

// ── JPEG seeds (SPEC-009) ────────────────────────────────────────────────────
// Hand-built from ITU-T T.81 Annex B marker syntax; this repository's own work.

fn jseg(marker: u8, payload: &[u8]) -> Vec<u8> {
    let len = u16::try_from(payload.len() + 2).expect("segment fits 16 bits");
    let mut v = vec![0xFF, marker];
    v.extend_from_slice(&len.to_be_bytes());
    v.extend_from_slice(payload);
    v
}

const JSOI: [u8; 2] = [0xFF, 0xD8];
const JEOI: [u8; 2] = [0xFF, 0xD9];

fn jsos() -> Vec<u8> {
    jseg(0xDA, &[1, 1, 0, 0, 0x3F, 0])
}

fn jcat(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

/// A valid TIFF for the SPEC-010 seeds: Make "DiamondCam", an Exif IFD with
/// DateTimeOriginal and a GPS IFD with GPSLatitudeRef.
fn make_and_gps(w: &Writer) -> Vec<u8> {
    let ifds = [
        Ifd {
            entries: vec![
                entry(271, ASCII, 11, Val::Ext(b"DiamondCam\0".to_vec())),
                entry(EXIF_IFD, LONG, 1, Val::Refs(vec![1])),
                entry(GPS_INFO, LONG, 1, Val::Refs(vec![2])),
            ],
            next: Next::End,
        },
        Ifd {
            entries: vec![entry(
                36867,
                ASCII,
                20,
                Val::Ext(b"2024:01:02 03:04:05\0".to_vec()),
            )],
            next: Next::End,
        },
        Ifd {
            entries: vec![entry(1, ASCII, 2, inline_bytes(b"N\0"))],
            next: Next::End,
        },
    ];
    w.build(&ifds)
}

/// One Photoshop image resource block, padded by the format's own rules.
fn jres(id: u16, name: &[u8], data: &[u8]) -> Vec<u8> {
    let mut v = b"8BIM".to_vec();
    v.extend_from_slice(&id.to_be_bytes());
    v.push(u8::try_from(name.len()).expect("short name"));
    v.extend_from_slice(name);
    if (1 + name.len()) % 2 == 1 {
        v.push(0);
    }
    v.extend_from_slice(&u32::try_from(data.len()).expect("short").to_be_bytes());
    v.extend_from_slice(data);
    if data.len() % 2 == 1 {
        v.push(0);
    }
    v
}

fn japp(marker: u8, sig: &[u8], rest: &[u8]) -> Vec<u8> {
    jseg(marker, &[sig, rest].concat())
}

/// An APP0 JFIF payload, typed from the JFIF layout: version 1.01, units 1,
/// density 72x72, the thumbnail dimensions, then `data`.
fn jfif(x: u8, y: u8, data: &[u8]) -> Vec<u8> {
    let mut v = b"JFIF\0\x01\x01\x01\0\x48\0\x48".to_vec();
    v.push(x);
    v.push(y);
    v.extend_from_slice(data);
    v
}

fn jpeg_seeds() -> Vec<(&'static str, Vec<u8>)> {
    let mut app0 = b"JFIF\0".to_vec();
    app0.extend_from_slice(&[1, 1, 0, 0, 1, 0, 1, 0, 0]);
    let exif = jseg(0xE1, b"Exif\0\0II*\0\x08\0\0\0");
    let xmp = jseg(0xE1, b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta/>");
    let ext = |tag: &[u8]| {
        let mut p = b"http://ns.adobe.com/xmp/extension/\0".to_vec();
        p.extend_from_slice(tag);
        jseg(0xE1, &p)
    };
    let com = jseg(0xFE, b"hi");
    let tiff_ok = make_and_gps(&Writer { big: false });
    let exif_seg = |tiff: &[u8]| japp(0xE1, b"Exif\0\0", tiff);
    // One extended-XMP chunk: a 32-byte GUID, the full length, this chunk's
    // offset, then the data.
    let ext_chunk = |offset: u32, data: &[u8]| {
        let mut rest = b"0123456789ABCDEF0123456789ABCDEF".to_vec();
        rest.extend_from_slice(&16u32.to_be_bytes());
        rest.extend_from_slice(&offset.to_be_bytes());
        rest.extend_from_slice(data);
        ext(&rest)
    };
    let mut seventeen_exif = JSOI.to_vec();
    for _ in 0..17 {
        seventeen_exif.extend_from_slice(&exif_seg(&tiff_ok));
    }
    seventeen_exif.extend_from_slice(&jsos());
    seventeen_exif.extend_from_slice(&JEOI);
    let scan: &[u8] = &[0x12, 0xFF, 0x00, 0x34, 0xFF, 0xD0, 0x56];

    let minimal = jcat(&[
        &JSOI,
        &jseg(0xE0, &app0),
        &jseg(0xDB, &[0, 1, 2, 3]),
        &jseg(0xC0, &[8, 0, 1, 0, 1, 1, 1, 0x11, 0]),
        &jseg(0xC4, &[0, 1, 2, 3]),
        &jsos(),
        scan,
        &JEOI,
    ]);

    let mut many_segments = JSOI.to_vec();
    for _ in 0..4100 {
        many_segments.extend_from_slice(&jseg(0xFE, b""));
    }
    many_segments.extend_from_slice(&jsos());
    many_segments.extend_from_slice(&JEOI);

    let mut many_ff00 = JSOI.to_vec();
    for _ in 0..1100 {
        many_ff00.extend_from_slice(&[0xFF, 0x00]);
    }

    let mut ffff = JSOI.to_vec();
    ffff.extend_from_slice(&[0xFF, 0xE1, 0xFF, 0xFF]);
    ffff.extend_from_slice(&vec![0x5A; 65_533]);
    ffff.extend_from_slice(&jsos());
    ffff.extend_from_slice(&JEOI);

    vec![
        ("minimal", minimal),
        ("soi-only", JSOI.to_vec()),
        (
            "fill-bytes",
            jcat(&[
                &JSOI,
                &[0xFF, 0xFF, 0xFF],
                &jseg(0xE0, &app0),
                &jsos(),
                &JEOI,
            ]),
        ),
        (
            "app1-len-0",
            jcat(&[&JSOI, &[0xFF, 0xE1, 0, 0], &com, &jsos(), &JEOI]),
        ),
        (
            "app1-len-1",
            jcat(&[&JSOI, &[0xFF, 0xE1, 0, 1], &com, &jsos(), &JEOI]),
        ),
        (
            "app1-len-2",
            jcat(&[&JSOI, &jseg(0xE1, b""), &jsos(), &JEOI]),
        ),
        ("app1-len-ffff", ffff),
        (
            "app1-past-eof",
            jcat(&[&JSOI, &[0xFF, 0xE1, 0x01, 0x00], &[0; 10]]),
        ),
        (
            "exif-and-xmp",
            jcat(&[&JSOI, &exif, &xmp, &jsos(), scan, &JEOI]),
        ),
        (
            "extended-xmp-pair",
            jcat(&[
                &JSOI,
                &xmp,
                &ext(b"guid-a"),
                &ext(b"guid-b"),
                &jsos(),
                &JEOI,
            ]),
        ),
        (
            "stray-bytes",
            jcat(&[&JSOI, &com, &[1, 2, 3], &com, &[9; 5], &jsos(), &JEOI]),
        ),
        (
            "ff00-stray",
            jcat(&[
                &JSOI,
                &[0xFF, 0x00],
                &[0xFF, 0xD8],
                &[0xFF, 0xD3],
                &[0xFF, 0x01],
                &com,
                &jsos(),
                &JEOI,
            ]),
        ),
        ("no-sos", jcat(&[&JSOI, &jseg(0xE0, &app0), &com, &JEOI])),
        ("sos-no-eoi", jcat(&[&JSOI, &jsos(), scan])),
        (
            "progressive-two-scans",
            jcat(&[
                &JSOI,
                &jseg(0xC2, &[8, 0, 1, 0, 1, 1, 1, 0x11, 0]),
                &jsos(),
                scan,
                &jseg(0xC4, &[0, 1, 2]),
                &jsos(),
                &[0xFF, 0xFF, 0xD3, 7],
                &JEOI,
            ]),
        ),
        (
            "trailer-after-eoi",
            jcat(&[&JSOI, &jsos(), scan, &JEOI, b"TRAILER", &JEOI, &com]),
        ),
        (
            "app-after-scan",
            jcat(&[&JSOI, &jsos(), scan, &exif, &JEOI]),
        ),
        ("many-segments", many_segments),
        ("many-ff00", many_ff00),
        (
            "icc-iptc-jumbf",
            jcat(&[
                &JSOI,
                &jseg(0xE2, b"ICC_PROFILE\0\x01\x01profile"),
                &jseg(0xED, b"Photoshop 3.0\08BIM"),
                &jseg(0xEB, b"JP\0\0jumb"),
                &jsos(),
                &JEOI,
            ]),
        ),
        (
            "signatures-under-wrong-marker",
            jcat(&[
                &JSOI,
                &jseg(0xE2, b"Exif\0\0II"),
                &jseg(0xE1, b"ICC_PROFILE\0\x01\x01"),
                &jseg(0xEC, b"Photoshop 3.0\08BIM"),
                &jseg(0xEA, b"JP\0\0jumb"),
                &jseg(0xEB, b"XX\0\0nojp"),
                &jseg(0xE1, b"JFIF\0xx"),
                &jseg(0xE2, b"http://ns.adobe.com/xap/1.0/\0<x/>"),
                &jseg(0xE0, b"Exif\0\0II"),
                &jseg(0xED, b"Photoshop 2.5\0"),
                &jsos(),
                &JEOI,
            ]),
        ),
        // ── SPEC-040: the JFIF APP0 thumbnail (DEC-012 amendment of
        // 2026-11-24). The payload is `JFIF\0`, version 1.01, units 1, density
        // 72x72, `Xthumbnail`, `Ythumbnail`, then the data.
        (
            "jfif-thumbnail",
            jcat(&[
                &JSOI,
                &jseg(0xE0, &jfif(2, 2, &[0x55; 12])),
                &jsos(),
                scan,
                &JEOI,
            ]),
        ),
        (
            "jfif-thumbnail-short",
            jcat(&[
                &JSOI,
                &jseg(0xE0, &jfif(4, 4, &[0x55; 12])),
                &jsos(),
                scan,
                &JEOI,
            ]),
        ),
        (
            "jfif-thumbnail-declared-no-data",
            jcat(&[&JSOI, &jseg(0xE0, &jfif(2, 2, &[])), &jsos(), scan, &JEOI]),
        ),
        (
            "jfif-thumbnail-extra-bytes",
            jcat(&[
                &JSOI,
                &jseg(0xE0, &jfif(2, 2, b"123456789012extra")),
                &jsos(),
                scan,
                &JEOI,
            ]),
        ),
        (
            "jfif-zero-size-with-text",
            jcat(&[
                &JSOI,
                &jseg(0xE0, &jfif(0, 0, b"hidden text")),
                &jsos(),
                scan,
                &JEOI,
            ]),
        ),
        (
            "jfif-header-cut-short",
            jcat(&[
                &JSOI,
                &jseg(0xE0, b"JFIF\0\x01\x01\x01\0\x48\0\x48\x02"),
                &jsos(),
                scan,
                &JEOI,
            ]),
        ),
        (
            "jfif-two-segments",
            jcat(&[
                &JSOI,
                &jseg(0xE0, &jfif(0, 0, &[])),
                &jseg(0xE0, &jfif(1, 1, &[1, 2, 3])),
                &jsos(),
                scan,
                &JEOI,
            ]),
        ),
        (
            "jfif-after-exif-version-2",
            jcat(&[
                &JSOI,
                &exif_seg(&tiff_ok),
                &jseg(0xE0, &{
                    let mut p = jfif(1, 2, &[9; 6]);
                    p[5] = 2;
                    p[6] = 0;
                    p
                }),
                &jsos(),
                scan,
                &JEOI,
            ]),
        ),
        // ── SPEC-010: Exif hand-off and located regions ─────────────────────
        (
            "exif-in-jpeg",
            jcat(&[&JSOI, &exif_seg(&tiff_ok), &jsos(), scan, &JEOI]),
        ),
        (
            "two-exif",
            jcat(&[
                &JSOI,
                &exif_seg(&tiff_ok),
                &exif_seg(&valid(&Writer { big: true })),
                &jsos(),
                &JEOI,
            ]),
        ),
        (
            "exif-bad-tiff",
            jcat(&[&JSOI, &exif_seg(b"junkjunk"), &jsos(), &JEOI]),
        ),
        (
            "exif-after-scan",
            jcat(&[&JSOI, &jsos(), scan, &exif_seg(&tiff_ok), &JEOI]),
        ),
        (
            "xmp-and-extended-xmp",
            jcat(&[
                &JSOI,
                &xmp,
                &ext_chunk(5, b"first"),
                &ext_chunk(10, b"second"),
                &jsos(),
                &JEOI,
            ]),
        ),
        (
            "extended-xmp-short",
            jcat(&[&JSOI, &ext(&[7u8; 39]), &ext(&[7u8; 40]), &jsos(), &JEOI]),
        ),
        (
            "icc-chunks-ok",
            jcat(&[
                &JSOI,
                &japp(0xE2, b"ICC_PROFILE\0", b"\x01\x02first"),
                &japp(0xE2, b"ICC_PROFILE\0", b"\x02\x02second"),
                &jsos(),
                &JEOI,
            ]),
        ),
        (
            "icc-chunks-mismatch",
            jcat(&[
                &JSOI,
                &japp(0xE2, b"ICC_PROFILE\0", b"\x01\x03first"),
                &japp(0xE2, b"ICC_PROFILE\0", b"\x01\x02again"),
                &japp(0xE2, b"ICC_PROFILE\0", b"\x00"),
                &jsos(),
                &JEOI,
            ]),
        ),
        (
            "iptc-8bim",
            jcat(&[
                &JSOI,
                &japp(
                    0xED,
                    b"Photoshop 3.0\0",
                    &[
                        jres(0x0408, b"ab", &[9, 9, 9]),
                        jres(0x0404, b"", &[1, 2, 3, 4, 5]),
                    ]
                    .concat(),
                ),
                &jsos(),
                &JEOI,
            ]),
        ),
        (
            "iptc-truncated-resource",
            jcat(&[
                &JSOI,
                &japp(
                    0xED,
                    b"Photoshop 3.0\0",
                    &[
                        jres(0x0404, b"", &[1, 2]),
                        b"8BIM\x04\x04\0\0\0\0\x01\0abc".to_vec(),
                    ]
                    .concat(),
                ),
                &jsos(),
                &JEOI,
            ]),
        ),
        (
            "jumbf-header",
            jcat(&[
                &JSOI,
                &japp(0xEB, b"JP", b"\0\x07\x01\x02\x03\x04jumb"),
                &jsos(),
                &JEOI,
            ]),
        ),
        (
            "jumbf-short",
            jcat(&[
                &JSOI,
                &japp(0xEB, b"JP", b"\0\x07\x01\x02\x03"),
                &jsos(),
                &JEOI,
            ]),
        ),
        ("seventeen-exif", seventeen_exif),
        // ── SPEC-011 ────────────────────────────────────────────────────────
        // DEC-007: `Exif\0` and a NON-zero sixth byte, then a valid TIFF. An
        // Exif block (ExifTool 13.55 reads it too).
        (
            "exif-sixth-byte-nonzero",
            jcat(&[
                &JSOI,
                &japp(0xE1, b"Exif\0\x01", &tiff_ok),
                &jsos(),
                scan,
                &JEOI,
            ]),
        ),
        // DEC-007: an APP1 payload of exactly the five signature bytes is not
        // Exif (it has no sixth byte, so no TIFF data position).
        (
            "exif-five-byte-payload",
            jcat(&[&JSOI, &jseg(0xE1, b"Exif\0"), &jsos(), &JEOI]),
        ),
        // SPEC-010 verify I1: a single ICC chunk whose sequence number is 0
        // (sequence numbers are 1-based): one IccChunkMismatch.
        (
            "icc-seq-zero",
            jcat(&[
                &JSOI,
                &japp(0xE2, b"ICC_PROFILE\0", b"\x00\x01only"),
                &jsos(),
                &JEOI,
            ]),
        ),
    ]
}

// ── audit seeds (SPEC-012) ───────────────────────────────────────────────────

/// A TIFF with Make, an Exif IFD, a GPS IFD and an IFD1 thumbnail: the thumbnail
/// pointer and length are real (`FF D8 FF D9` at the end of the blob).
fn tiff_gps_and_thumbnail(w: &Writer) -> Vec<u8> {
    let thumb = [0xFF, 0xD8, 0xFF, 0xD9];
    let ifds = |thumb_at: u32| {
        vec![
            Ifd {
                entries: vec![
                    entry(271, ASCII, 11, Val::Ext(b"DiamondCam\0".to_vec())),
                    entry(EXIF_IFD, LONG, 1, Val::Refs(vec![1])),
                    entry(GPS_INFO, LONG, 1, Val::Refs(vec![2])),
                ],
                next: Next::Ifd(3),
            },
            Ifd {
                entries: vec![entry(
                    36867,
                    ASCII,
                    20,
                    Val::Ext(b"2024:01:02 03:04:05\0".to_vec()),
                )],
                next: Next::End,
            },
            Ifd {
                entries: vec![
                    entry(1, ASCII, 2, inline_bytes(b"N\0")),
                    entry(3, ASCII, 2, inline_bytes(b"E\0")),
                ],
                next: Next::End,
            },
            Ifd {
                entries: vec![
                    entry(0x0201, LONG, 1, Val::Raw(thumb_at)),
                    entry(0x0202, LONG, 1, w.long_inline(4)),
                ],
                next: Next::End,
            },
        ]
    };
    // IFD1 is last and has no external payload, so the thumbnail goes right
    // after the built bytes, and the length does not depend on the pointer.
    let len = u32::try_from(w.build(&ifds(0)).len()).expect("small");
    let mut out = w.build(&ifds(len));
    out.extend_from_slice(&thumb);
    out
}

/// A TIFF whose IFD1 is an uncompressed thumbnail: strip offsets and byte counts
/// and no JPEG pointer (DEC-008: a `Thumbnail` finding on the `0x0111` entry).
fn tiff_ifd1_strips(w: &Writer) -> Vec<u8> {
    w.build(&[
        Ifd {
            entries: vec![entry(271, ASCII, 11, Val::Ext(b"DiamondCam\0".to_vec()))],
            next: Next::Ifd(1),
        },
        Ifd {
            entries: vec![
                entry(0x0111, LONG, 1, w.long_inline(8)),
                entry(0x0117, LONG, 1, w.long_inline(4)),
            ],
            next: Next::End,
        },
    ])
}

/// A classic TIFF whose IFD0 names `n` overlapping SubIFDs two bytes apart, each
/// declaring 767 entries over the same repeating bytes: the memory-amplification
/// shape of `tests/audit_oracle.rs` at 1/85 of the entries per IFD (about
/// 10.8 KB instead of 790 KB), small enough to survive the fuzzer.
fn many_overlapping_ifds(n: usize) -> Vec<u8> {
    const COUNT: usize = 0x02FF;
    let array_at = 8 + 2 + 12 + 4;
    let base = array_at + 4 * n;
    let base = base + base % 2;
    let mut out = b"II\x2A\x00\x08\x00\x00\x00".to_vec();
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&SUB_IFDS.to_le_bytes());
    out.extend_from_slice(&LONG.to_le_bytes());
    out.extend_from_slice(&u32::try_from(n).expect("few").to_le_bytes());
    out.extend_from_slice(&u32::try_from(array_at).expect("small").to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for k in 0..n {
        out.extend_from_slice(&u32::try_from(base + 2 * k).expect("small").to_le_bytes());
    }
    out.resize(base, 0);
    // The repeating two bytes `FF 02` put the entry count 0x02FF at every even
    // offset of the region.
    let region = 2 * (n - 1) + 2 + 12 * COUNT + 4;
    for i in 0..region {
        out.push(if i % 2 == 0 { 0xFF } else { 0x02 });
    }
    // Zero the next-IFD words so no IFD chains on.
    let next_words = base + 2 + 12 * COUNT;
    for b in out.iter_mut().skip(next_words) {
        *b = 0;
    }
    out
}

/// SPEC-017: IFD0 (one `SubIFDs` entry) naming two sub-IFDs two bytes apart,
/// each declaring `c` entries over the same `0xFF` bytes. The file is
/// `42 + 12 c` bytes, so the entry budget (`len / 12`) is `c + 3` and the walk
/// wants `1 + 2 c`: `c = 2` lands exactly on it (clean), `c = 3` is one over.
fn budget_pair(c: u16) -> Vec<u8> {
    let (array_at, base) = (26usize, 34usize);
    let mut out = b"II\x2A\x00\x08\x00\x00\x00".to_vec();
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&SUB_IFDS.to_le_bytes());
    out.extend_from_slice(&LONG.to_le_bytes());
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&u32::try_from(array_at).expect("small").to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for k in 0..2usize {
        out.extend_from_slice(&u32::try_from(base + 2 * k).expect("small").to_le_bytes());
    }
    out.resize(base + 2 + 2 + 12 * usize::from(c) + 4, 0xFF);
    // Zero both next-words (the tail after the first table's entries).
    let next_words = base + 2 + 12 * usize::from(c);
    for b in out.iter_mut().skip(next_words) {
        *b = 0;
    }
    for k in 0..2usize {
        let at = base + 2 * k;
        out[at..at + 2].copy_from_slice(&c.to_le_bytes());
    }
    out
}

/// SPEC-017: a reduced hostile shape that crosses the entry budget. IFD0 names
/// `n` sub-IFDs two bytes apart, each declaring 255 entries over the same
/// repeating bytes: about 3.3 KB for `n = 40`, budget 276, so IFD0 (1) and the
/// first sub-IFD (255) fit and the second is omitted with `TooManyEntries`.
fn overlapping_subifds(n: usize) -> Vec<u8> {
    const COUNT: usize = 0x00FF;
    let array_at = 8 + 2 + 12 + 4;
    let base = array_at + 4 * n;
    let base = base + base % 2;
    let mut out = b"II\x2A\x00\x08\x00\x00\x00".to_vec();
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&SUB_IFDS.to_le_bytes());
    out.extend_from_slice(&LONG.to_le_bytes());
    out.extend_from_slice(&u32::try_from(n).expect("few").to_le_bytes());
    out.extend_from_slice(&u32::try_from(array_at).expect("small").to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for k in 0..n {
        out.extend_from_slice(&u32::try_from(base + 2 * k).expect("small").to_le_bytes());
    }
    out.resize(base, 0);
    // The repeating two bytes `FF 00` put the entry count 0x00FF at every even
    // offset of the region.
    let region = 2 * (n - 1) + 2 + 12 * COUNT + 4;
    for i in 0..region {
        out.push(if i % 2 == 0 { 0xFF } else { 0x00 });
    }
    // Zero the next-IFD words so no IFD chains on.
    let next_words = base + 2 + 12 * COUNT;
    for b in out.iter_mut().skip(next_words) {
        *b = 0;
    }
    out
}

/// The `audit` target's seeds: every TIFF and JPEG seed of the other two
/// targets (copied under a `tiff-` / `jpeg-` prefix) and the SPEC-012 shapes.
fn audit_seeds(
    tiff: &[(&str, Vec<u8>)],
    jpeg: &[(&'static str, Vec<u8>)],
    png: &[(&'static str, Vec<u8>)],
    webp: &[(&'static str, Vec<u8>)],
    heic: &[(String, Vec<u8>)],
) -> Vec<(String, Vec<u8>)> {
    let le = Writer { big: false };
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    for (n, b) in tiff {
        out.push((format!("tiff-{n}"), b.clone()));
    }
    for (n, b) in jpeg {
        out.push((format!("jpeg-{n}"), b.clone()));
    }
    // SPEC-032: every PNG chunk and WebP RIFF seed is also an audit input.
    for (n, b) in png {
        out.push((format!("png-{n}"), b.clone()));
    }
    for (n, b) in webp {
        out.push((format!("webp-{n}"), b.clone()));
    }
    // SPEC-063: every `heic_boxes` seed is also an audit input.
    for (n, b) in heic {
        out.push((format!("heic-{n}"), b.clone()));
    }
    let exif = |tiff: &[u8]| japp(0xE1, b"Exif\0\0", tiff);
    let gps_thumb = tiff_gps_and_thumbnail(&le);
    let scan: &[u8] = &[0x12, 0x34];
    let new: Vec<(&str, Vec<u8>)> = vec![
        (
            "audit-png-magic",
            [
                &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A][..],
                b"\0\0\0\rIHDR",
            ]
            .concat(),
        ),
        (
            "audit-bigtiff-magic",
            b"II\x2B\x00\x08\x00\x00\x00\x10\0\0\0\0\0\0\0".to_vec(),
        ),
        // Zero bytes: libFuzzer accepts an empty seed file.
        ("audit-empty-marker", Vec::new()),
        (
            "audit-exif-gps-and-thumbnail",
            jcat(&[&JSOI, &exif(&gps_thumb), &jsos(), scan, &JEOI]),
        ),
        (
            "audit-two-blocks-same-tag",
            jcat(&[
                &JSOI,
                &exif(&make_and_gps(&le)),
                &exif(&make_and_gps(&Writer { big: true })),
                &jsos(),
                scan,
                &JEOI,
            ]),
        ),
        ("audit-ifd1-strips", tiff_ifd1_strips(&le)),
        // SPEC-023 (verify L2): the four DNG identity tags (IFD0 and a SubIFD)
        // and a page IFD1, so the fuzz model's new rows and the container-aware
        // IFD1 rule are run by a seed.
        (
            "audit-dng-identity-le",
            tiff_shapes::dng_identity(false).bytes,
        ),
        (
            "audit-dng-identity-be",
            tiff_shapes::dng_identity(true).bytes,
        ),
        (
            "audit-page-identity-le",
            tiff_shapes::page_identity(false).bytes,
        ),
        ("audit-many-overlapping-ifds", many_overlapping_ifds(255)),
        // SPEC-015 (carried SPEC-014 F1): the two inputs that carry every
        // category, so the preview's may-hold relation is in the corpus.
        ("audit-full-house-tiff", report_inputs::full_house_tiff()),
        ("audit-full-house-jpeg", report_inputs::full_house_jpeg()),
        // SPEC-032: PNG and WebP shapes that reach every region kind, the
        // keyword rule, the empty-region rule and the trailer.
        ("audit-png-text-time-trailer", png_text_time_trailer()),
        ("audit-png-two-exif-regions", png_two_exif_regions(&le)),
        ("audit-png-empty-regions", png_empty_regions()),
        ("audit-webp-exif-xmp-icc", webp_exif_xmp_icc(&le)),
        ("audit-webp-empty-regions", webp_empty_regions()),
        // SPEC-033: a Copyright and nothing else, so the `Rights` category is
        // alone in an audit seed.
        ("audit-copyright-only-le", copyright_only(&le)),
    ];
    out.extend(new.into_iter().map(|(n, b)| (n.to_string(), b)));
    out
}

/// The PNG of the render seeds: GPS Exif and the text, time and trailer of
/// [`png_text_time_trailer`].
fn png_text_time_trailer_with_gps() -> Vec<u8> {
    let mut all = vec![
        png_shapes::ihdr(),
        png_shapes::exif_chunk(&tiff_gps_and_thumbnail(&Writer { big: false })),
        png_shapes::text(b"Author", b"someone"),
        png_shapes::text(b"XML:com.adobe.xmp", b"<x:xmpmeta/>"),
        png_shapes::chunk(b"tIME", &[0x07, 0xE8, 1, 2, 3, 4, 5]),
        png_shapes::idat(),
        png_shapes::iend(),
    ];
    all.push(b"TRAILER BYTES".to_vec());
    png_shapes::png(&all)
}

/// A PNG around `parts`: IHDR first, then the parts, an IDAT and the IEND.
fn png_around(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut all = vec![png_shapes::ihdr()];
    all.extend_from_slice(parts);
    all.push(png_shapes::idat());
    all.push(png_shapes::iend());
    png_shapes::png(&all)
}

/// Text keywords on both sides of the match rule (SPEC-032), a `tIME` chunk,
/// a text chunk after the image data, and bytes after `IEND`.
fn png_text_time_trailer() -> Vec<u8> {
    let mut all = vec![
        png_shapes::ihdr(),
        png_shapes::text(b"Author", b"someone"),
        png_shapes::text(b"author", b"someone"),
        png_shapes::text(b"AUTHOR", b"someone"),
        png_shapes::text(b"Copyright", b"c"),
        png_shapes::text(b"Creation Time", b"2024:01:01"),
        png_shapes::text(b"Software", b"tool"),
        png_shapes::text(b"Title", b"a title"),
        png_shapes::chunk(b"tIME", &[0x07, 0xE8, 1, 2, 3, 4, 5]),
        png_shapes::chunk(b"tIME", &[0x07, 0xE8, 1]),
        png_shapes::idat(),
        png_shapes::text(b"Comment", b"after the image data"),
        png_shapes::iend(),
    ];
    all.push(b"TRAILER BYTES".to_vec());
    png_shapes::png(&all)
}

/// Two `eXIf` blocks (GPS in the second), XMP, ICC and a raw profile.
fn png_two_exif_regions(w: &Writer) -> Vec<u8> {
    png_around(&[
        png_shapes::exif_chunk(&make_and_gps(w)),
        png_shapes::exif_chunk(&tiff_gps_and_thumbnail(w)),
        png_shapes::text(b"XML:com.adobe.xmp", b"<x:xmpmeta/>"),
        png_shapes::iccp(b"sRGB", 0, b"zz"),
        png_shapes::raw_profile("exif", b"4578"),
    ])
}

/// Regions of length 0: an item and a finding each (a PNG region keeps its
/// finding when empty, measured against ExifTool).
fn png_empty_regions() -> Vec<u8> {
    png_around(&[
        png_shapes::text(b"Author", b""),
        png_shapes::text(b"XML:com.adobe.xmp", b""),
        png_shapes::iccp(b"sRGB", 0, b""),
        png_shapes::text(b"Title", b"kept"),
    ])
}

/// A WebP with Exif (a GPS entry and a thumbnail), XMP and ICC after the image.
fn webp_exif_xmp_icc(w: &Writer) -> Vec<u8> {
    webp_shapes::riff(&[
        webp_shapes::vp8x(
            webp_shapes::FLAG_ICC | webp_shapes::FLAG_EXIF | webp_shapes::FLAG_XMP,
            1,
            1,
        ),
        webp_shapes::vp8l(),
        webp_shapes::exif_chunk(&tiff_gps_and_thumbnail(w)),
        webp_shapes::chunk(b"XMP ", b"<x:xmpmeta/>"),
        webp_shapes::chunk(b"ICCP", b"icc profile"),
    ])
}

/// Empty `XMP ` and `ICCP` chunks: items, no findings.
fn webp_empty_regions() -> Vec<u8> {
    webp_shapes::riff(&[
        webp_shapes::vp8x(webp_shapes::FLAG_ICC | webp_shapes::FLAG_XMP, 1, 1),
        webp_shapes::chunk(b"XMP ", b""),
        webp_shapes::vp8l(),
        webp_shapes::chunk(b"ICCP", b""),
    ])
}

/// One `audit_render` input: the options byte, the label length, the label,
/// then the file (see `fuzz/shared/render_invariants.rs`, `build`).
fn render_seed(opts: u8, label: &[u8], file: &[u8]) -> Vec<u8> {
    let mut v = vec![opts, u8::try_from(label.len()).expect("label fits a byte")];
    v.extend_from_slice(label);
    v.extend_from_slice(file);
    v
}

/// The `audit_render` target's seeds (SPEC-015).
fn render_seeds(heic: &[(String, Vec<u8>)]) -> Vec<(String, Vec<u8>)> {
    // Option bits: low 3 = policy (1 gps, 2 gps_and_device, 3 all_pii, 4 all,
    // 5 everything, 6 custom), 8 inventory, 16 values, 32/64 failure reason.
    const INV: u8 = 8;
    const VAL: u8 = 16;
    let house = report_inputs::full_house_jpeg();
    let house_tiff = report_inputs::full_house_tiff();
    // A PNG with GPS in `eXIf`, standard keywords, XMP, a `tIME` chunk and
    // bytes after `IEND` (SPEC-032, DEC-020): the audited-but-not-strippable
    // case of every renderer. The seed names are historical ("png-signature").
    let png = png_text_time_trailer_with_gps();
    let gif = [b'G', b'I', b'F', b'8', b'9', b'a', 0, 0, 0, 0];
    let webp = webp_exif_xmp_icc(&Writer { big: false });
    let long_ascii = {
        let payload: Vec<u8> = (0..300u32).map(|i| b'a' + (i % 26) as u8).collect();
        report_inputs::tiff_with_payloads(&[(0x010F, 2, &payload)])
    };
    let mut label255 = Vec::new();
    for i in 0..255u32 {
        label255.push(match i % 5 {
            0 => b'=',
            1 => b',',
            2 => b'"',
            3 => 0xC3,
            _ => (0x20 + i % 90) as u8,
        });
    }
    let secret = report_inputs::secret_tiff();
    // A Make whose value holds a semicolon (a spreadsheet in a semicolon
    // locale splits on it).
    let semi = report_inputs::tiff_with_payloads(&[(0x010F, 2, b"x;=1+cmd\0")]);
    // SPEC-063: a HEIC with GPS and tags (read from the input), one whose Exif
    // item is split (no values), one with QuickTime user data (counted boxes).
    let heic_seed = |name: &str| -> Vec<u8> {
        heic.iter()
            .find(|(n, _)| n == name)
            .map(|(_, b)| b.clone())
            .unwrap_or_else(|| panic!("no heic_boxes seed {name}"))
    };
    let seeds: Vec<(&str, Vec<u8>)> = vec![
        (
            "heic-real-all-pii-inventory-values",
            render_seed(
                3 | INV | VAL,
                b"photos/real.heic",
                &heic_seed("real-sips-exif-xmp"),
            ),
        ),
        (
            "heic-split-exif-everything-inventory-values",
            render_seed(
                5 | INV | VAL,
                b"split.heic",
                &heic_seed("item-v9-issue-cap-split"),
            ),
        ),
        (
            "heic-outside-udta-gps-inventory",
            render_seed(1 | INV | 32, b"qt.heic", &heic_seed("outside-udta-counted")),
        ),
        (
            "full-house-jpeg-all-pii-inventory-values",
            render_seed(3 | INV | VAL, b"photos/full-house.jpg", &house),
        ),
        (
            "full-house-tiff-gps-values",
            render_seed(1 | VAL, b"photos/full-house.tif", &house_tiff),
        ),
        (
            "full-house-jpeg-everything-inventory",
            render_seed(5 | INV | 32, b"a.jpg", &house),
        ),
        (
            "full-house-jpeg-custom-policy",
            render_seed(6 | VAL | 64, &[0x5A], &house),
        ),
        (
            "full-house-jpeg-no-policy",
            render_seed(0, b"plain.jpg", &house),
        ),
        (
            "label-control-characters",
            render_seed(2 | VAL, b"a\x01\x1b[31mred\x07\x00b\x7f", &secret),
        ),
        (
            "label-quotes-comma",
            render_seed(4 | INV, b"a,\"b\",c", &house_tiff),
        ),
        ("label-cr-lf", render_seed(INV, b"x\r\ny\rz\nw", &house)),
        (
            "label-invalid-utf8",
            render_seed(3 | VAL, b"\xFF\xFE\xC3(\xE2\x82", &secret),
        ),
        (
            "label-invisible-characters",
            render_seed(
                3 | VAL,
                "a\u{200B}\u{FEFF}\u{AD}\u{E0041}b".as_bytes(),
                &secret,
            ),
        ),
        (
            "label-right-to-left-override",
            render_seed(VAL, "\u{202E}gpj.exe\u{2028}\u{85}".as_bytes(), &house_tiff),
        ),
        (
            "label-formula-equals",
            render_seed(3 | VAL, b"=cmd|' /C calc'!A0", &secret),
        ),
        (
            "label-formula-at",
            render_seed(INV | VAL, b"@SUM(1)", &secret),
        ),
        (
            "label-255-bytes",
            render_seed(5 | INV | VAL, &label255, &house),
        ),
        (
            "label-semicolon-formula",
            render_seed(3 | VAL, b"a;=1+cmd|' /C calc'!A0", &semi),
        ),
        ("label-empty-png", render_seed(3, b"", &png)),
        // An unsupported file next to the PNG cases (the GIF stands in for any
        // container the library does not read).
        ("gif-all-pii-values", render_seed(3 | VAL, b"s.gif", &gif)),
        (
            "ascii-payload-300-bytes",
            render_seed(3 | INV | VAL, b"long.tif", &long_ascii),
        ),
        ("png-signature-values", render_seed(5 | VAL, b"s.png", &png)),
        (
            "png-all-pii-inventory-values",
            render_seed(3 | INV | VAL, b"p.png", &png),
        ),
        (
            "webp-gps-inventory-values",
            render_seed(1 | INV | VAL, b"w.webp", &webp),
        ),
        ("empty-file", render_seed(1 | INV | VAL, b"empty", b"")),
        // SPEC-019: the Multi-Picture file and the split Photoshop file under
        // several option bytes (policies, inventory, values, failure bits).
        (
            "shape-mpo-all-pii-inventory-values",
            render_seed(
                3 | INV | VAL,
                b"photos/nikon.mpo",
                &real_shapes::mpo_two(false),
            ),
        ),
        (
            "shape-mpo-gps-values",
            render_seed(1 | VAL, b"n.mpo", &real_shapes::mpo_two(true)),
        ),
        (
            "shape-mpo-everything-inventory",
            render_seed(5 | INV, b"e.mpo", &real_shapes::mpo_two(false)),
        ),
        (
            "shape-mpo-custom-failure",
            render_seed(6 | INV | 32, &[0x41], &real_shapes::mpo_two(false)),
        ),
        (
            "shape-split-app13-all-inventory-values",
            render_seed(4 | INV | VAL, b"split.jpg", &real_shapes::split_app13()),
        ),
        (
            "shape-split-app13-gps",
            render_seed(2, b"s.jpg", &real_shapes::split_app13()),
        ),
        (
            "shape-trailer-no-policy-inventory",
            render_seed(INV, b"leica.jpg", &real_shapes::trailer_313()),
        ),
    ];
    seeds
        .into_iter()
        .map(|(n, b)| (format!("render-{n}"), b))
        .collect()
}

/// One `cli_args` input: the arguments joined with NUL (see
/// `fuzz/shared/cli_invariants.rs`, `split_args`). Zero bytes are not loaded
/// by libFuzzer, so "no arguments" is not a seed; a lone NUL is two empty
/// arguments.
fn cli_seed(args: &[&[u8]]) -> Vec<u8> {
    args.join(&0u8)
}

/// The `cli_args` target's seeds (SPEC-016): the DEC-011 grammar.
fn cli_seeds() -> Vec<(String, Vec<u8>)> {
    let long = {
        let mut v = b"--".to_vec();
        v.extend(std::iter::repeat_n(b'a', 400));
        v
    };
    let all: Vec<(&str, Vec<u8>)> = vec![
        ("cli-defaults", cli_seed(&[b"dir"])),
        ("cli-two-paths", cli_seed(&[b"a", b"b"])),
        (
            "cli-every-option",
            cli_seed(&[
                b"--format",
                b"json",
                b"--policy",
                b"gps",
                b"--fail-on",
                b"low",
                b"--strict",
                b"--values",
                b"--inventory",
                b"--max-size",
                b"512K",
                b"a",
                b"b",
            ]),
        ),
        (
            "cli-equals-forms",
            cli_seed(&[
                b"--format=csv",
                b"--policy=none",
                b"--fail-on=none",
                b"--max-size=1G",
                b"p",
            ]),
        ),
        (
            "cli-json-shorthand",
            cli_seed(&[b"--json", b"--policy=all-pii", b"p"]),
        ),
        (
            "cli-csv-shorthand",
            cli_seed(&[b"p", b"--csv", b"--fail-on", b"medium"]),
        ),
        (
            "cli-double-dash",
            cli_seed(&[b"--strict", b"--", b"--json", b"-", b"-h", b"--"]),
        ),
        (
            "cli-repeat-option",
            cli_seed(&[b"--policy", b"gps", b"--policy", b"all", b"p"]),
        ),
        (
            "cli-repeat-flag",
            cli_seed(&[b"--strict", b"p", b"--strict"]),
        ),
        (
            "cli-json-csv-conflict",
            cli_seed(&[b"--json", b"--csv", b"p"]),
        ),
        (
            "cli-format-json-conflict",
            cli_seed(&[b"--format", b"text", b"--json", b"p"]),
        ),
        ("cli-size-zero", cli_seed(&[b"--max-size", b"0", b"p"])),
        (
            "cli-size-overflow",
            cli_seed(&[b"--max-size", b"18446744073709551616", b"p"]),
        ),
        (
            "cli-size-lowercase-suffix",
            cli_seed(&[b"--max-size", b"1k", b"p"]),
        ),
        (
            "cli-size-largest-fit",
            cli_seed(&[b"--max-size", b"17179869183G", b"p"]),
        ),
        ("cli-lone-dash", cli_seed(&[b"-"])),
        (
            "cli-help-after-invalid",
            cli_seed(&[b"--bogus", b"--format", b"xml", b"--help"]),
        ),
        ("cli-version", cli_seed(&[b"-V", b"p"])),
        ("cli-help-and-version", cli_seed(&[b"--version", b"-h"])),
        (
            "cli-help-after-dash-dash",
            cli_seed(&[b"--", b"--help", b"-V"]),
        ),
        ("cli-no-path", cli_seed(&[b"--strict", b"--values"])),
        ("cli-missing-value", cli_seed(&[b"p", b"--format"])),
        ("cli-flag-with-value", cli_seed(&[b"--strict=1", b"p"])),
        (
            "cli-value-looks-like-option",
            cli_seed(&[b"--policy", b"--json", b"p"]),
        ),
        ("cli-unknown-option", cli_seed(&[b"-x", b"p"])),
        (
            "cli-hostile-bytes",
            cli_seed(&[b"--\xFF\xFE", b"\x1B[31m", b"--format=\xE2\x82", b"\xFF"]),
        ),
        (
            "cli-non-utf8-value",
            cli_seed(&[b"--format", b"\xFF", b"p"]),
        ),
        ("cli-two-empty-arguments", cli_seed(&[b"", b""])),
        ("cli-empty-path-and-option", cli_seed(&[b"", b"--strict"])),
        ("cli-long-unknown-option", cli_seed(&[&long, b"p"])),
    ];
    all.into_iter().map(|(n, b)| (n.to_string(), b)).collect()
}

/// The libFuzzer crash input of CI run for `rewrite_tiff` (policy byte 5, then
/// `FF D8` and a TIFF header: JPEG path, `Unstrippable { BadSegmentLength, 366 }`).
const SOI_TIFF_CRASH: [u8; 812] = [
    0x05, 0xFF, 0xD8, 0x49, 0x49, 0x2A, 0x2E, 0x00, 0x08, 0x00, 0x00, 0x15, 0x1C, 0x23, 0x2A, 0x31,
    0x38, 0x3F, 0x46, 0x4D, 0x54, 0x5B, 0x69, 0x62, 0x7E, 0x77, 0x70, 0x85, 0xCE, 0x00, 0x8C, 0x93,
    0x9A, 0xA1, 0xA8, 0xAF, 0xB6, 0xBD, 0xC4, 0xCB, 0xD2, 0xD9, 0xE0, 0xE7, 0xEE, 0xF5, 0x02, 0x09,
    0x10, 0x17, 0x1E, 0x25, 0x2C, 0x33, 0x3A, 0x41, 0x48, 0x4F, 0x56, 0x5D, 0x64, 0x6B, 0x72, 0x79,
    0x80, 0x87, 0x8E, 0x95, 0x9C, 0xA3, 0xAA, 0xB1, 0xB8, 0xBF, 0xC6, 0xCD, 0xD4, 0xDB, 0xE2, 0xE9,
    0xF0, 0xF7, 0x04, 0x0B, 0x12, 0x19, 0x20, 0x27, 0x2E, 0x35, 0x3C, 0x43, 0x4A, 0x51, 0x58, 0x5F,
    0x66, 0x6D, 0x74, 0x7B, 0x82, 0x89, 0x90, 0x97, 0x9E, 0xA5, 0xAC, 0xB3, 0xBA, 0xC1, 0xC8, 0xCF,
    0xD6, 0xDD, 0xE4, 0xEB, 0xF2, 0xF9, 0x06, 0x0D, 0x14, 0x1B, 0x22, 0x29, 0x30, 0x37, 0x3E, 0x45,
    0x4C, 0x53, 0x5A, 0x76, 0x6F, 0x92, 0x7D, 0x84, 0x68, 0x8B, 0x61, 0x99, 0xA0, 0xA7, 0xAE, 0xB5,
    0xBC, 0xC3, 0xCA, 0xD1, 0xD8, 0xDF, 0xE6, 0xED, 0xF4, 0x01, 0x08, 0x0F, 0x16, 0x1D, 0x24, 0x2B,
    0x32, 0x39, 0x40, 0x47, 0x4E, 0x55, 0x5C, 0x63, 0x6A, 0x71, 0x78, 0x7F, 0x86, 0x8D, 0x94, 0x9B,
    0xA0, 0xA7, 0xAE, 0xB5, 0xBC, 0xC3, 0xCA, 0xD1, 0xDA, 0xE1, 0xE8, 0xEF, 0xF6, 0x03, 0x0A, 0x11,
    0x18, 0x1F, 0x26, 0x03, 0x00, 0x01, 0x00, 0x02, 0x00, 0x02, 0x00, 0x00, 0x00, 0x4E, 0x00, 0x00,
    0x00, 0x02, 0x00, 0x05, 0x00, 0x03, 0x00, 0x00, 0x00, 0xB0, 0x01, 0x00, 0x00, 0x1C, 0x00, 0x07,
    0x00, 0x17, 0x00, 0x00, 0x00, 0xC8, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x34, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x1E, 0x00, 0x00,
    0x00, 0x01, 0x00, 0x00, 0x00, 0x0F, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
    0x00, 0x01, 0x00, 0x00, 0x01, 0x17, 0x00, 0x04, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0xC8,
    0x00, 0x00, 0x00, 0x3E, 0x00, 0x04, 0x01, 0x11, 0x00, 0x04, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00,
    0x02, 0xB0, 0x01, 0x12, 0x00, 0x03, 0x00, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x01, 0x17,
    0x00, 0x04, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x02, 0xB8, 0x01, 0x31, 0x00, 0x02, 0x00, 0x00,
    0x00, 0x16, 0x00, 0x00, 0x02, 0xC0, 0x00, 0x00, 0x00, 0x74, 0x00, 0x04, 0x01, 0x11, 0x00, 0x04,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x02, 0xD6, 0x01, 0x12, 0x00, 0x03, 0x00, 0xFF, 0xFF, 0xFF,
    0x07, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x01, 0x17, 0xAC, 0xB3, 0xBA, 0xC1, 0xC8, 0xCF,
    0xD6, 0xDD, 0xE4, 0xEB, 0xF2, 0xF9, 0x06, 0x0D, 0x14, 0x1B, 0x22, 0x29, 0x30, 0x37, 0x3E, 0x45,
    0x4C, 0x53, 0x5A, 0x61, 0x68, 0x6F, 0x76, 0x7D, 0x84, 0x8B, 0x92, 0x99, 0xA0, 0xA7, 0xAE, 0xB5,
    0xBC, 0xC3, 0xCA, 0xD1, 0xD8, 0xDF, 0xE6, 0xED, 0xF4, 0x01, 0x08, 0x0F, 0x16, 0x1D, 0x24, 0x2B,
    0x32, 0x39, 0x40, 0x47, 0x4E, 0x55, 0x5C, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8,
    0xD8, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8, 0xD8,
    0xC9, 0xD0, 0xD7, 0xDE, 0xE5, 0xEC, 0xF3, 0xFA, 0x07, 0x0E, 0x15, 0x1C, 0x23, 0x2A, 0x30, 0x07,
    0x0E, 0x15, 0x1C, 0x23, 0x2A, 0x31, 0x37, 0x3F, 0x46, 0x4D, 0x54, 0x5B, 0x62, 0x69, 0x70, 0x77,
    0x7E, 0x85, 0x8C, 0x93, 0x9A, 0x00, 0x00, 0x00, 0x00, 0xA1, 0xA8, 0xAF, 0xB6, 0xBD, 0xC4, 0xCB,
    0xD2, 0xD9, 0xE0, 0xE7, 0xEE, 0xF5, 0x02, 0x09, 0x10, 0x25, 0x1E, 0x33, 0x17, 0x2C, 0x3A, 0x41,
    0x48, 0x4F, 0x56, 0x5D, 0x64, 0x6B, 0x72, 0x79, 0x80, 0x87, 0x8E, 0x95, 0x9C, 0xA3, 0xAA, 0xB1,
    0xB8, 0xBF, 0xC6, 0x00, 0x3B, 0x01, 0x02, 0x00, 0x15, 0x00, 0x00, 0x00, 0x5C, 0x02, 0x00, 0x00,
    0x42, 0x01, 0x03, 0x00, 0x01, 0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00, 0x43, 0x01, 0x14, 0x1B,
    0x22, 0x29, 0x30, 0x37, 0x3E, 0x45, 0x4C, 0x53, 0x5A, 0x61, 0x68, 0x6F, 0x76, 0x7D, 0x84, 0x8B,
    0x92, 0x99, 0xA0, 0xA7, 0xAE, 0xB5, 0xBC, 0xC3, 0xCA, 0xD1, 0xD8, 0xDF, 0xE6, 0xED, 0xF4, 0x01,
    0x08, 0x0F, 0x16, 0x1D, 0x24, 0x2B, 0x32, 0x00, 0x00, 0x01, 0x84, 0x00, 0x00, 0x02, 0x1A, 0x00,
    0x00, 0x00, 0x96, 0x00, 0x00, 0x00, 0x96, 0x43, 0x41, 0x4E, 0x41, 0x52, 0x59, 0x2D, 0x50, 0x41,
    0x47, 0x45, 0x31, 0x2D, 0x53, 0x4F, 0x46, 0x54, 0x57, 0x41, 0x52, 0x45, 0x00, 0x08, 0x0F, 0x16,
    0x1D, 0x24, 0x2B, 0x32, 0x39, 0x40, 0x47, 0x4E, 0x55, 0x5C, 0x63, 0x78, 0x7F, 0x86, 0x8D, 0x94,
    0x9B, 0xA2, 0xA9, 0xB0, 0xB7, 0xBE, 0xC5, 0xCC, 0xD3, 0xDA, 0xE1, 0xE8, 0xEF, 0xF6, 0x03, 0x0A,
    0x11, 0x18, 0x1F, 0x26, 0x2D, 0x34, 0x3B, 0x42, 0x49, 0x50, 0x57, 0x5E, 0x65, 0x6C, 0x73, 0x7A,
    0x81, 0x88, 0x8F, 0x96, 0x9D, 0xA4, 0xAB, 0xB2, 0xB9, 0xC0, 0xC7, 0xCE, 0xD5, 0xDC, 0xE3, 0xEA,
    0xF1, 0xF8, 0x05, 0x0C, 0x13, 0x1A, 0x21, 0x28, 0x2F, 0x36, 0x3D, 0x44, 0x4B, 0x52, 0x59, 0x60,
    0x67, 0x6E, 0x75, 0x7C, 0x83, 0x8A, 0x91, 0x98, 0x9F, 0xA6, 0xAD, 0xB4, 0xBB, 0xC2, 0xC9, 0x43,
    0x41, 0x4E, 0x41, 0x52, 0x59, 0x2D, 0x54, 0x49, 0x46, 0x46, 0x2D, 0x43, 0x41, 0x4E, 0x41, 0x52,
    0x59, 0x2D, 0x54, 0x49, 0x46, 0x46, 0x2D, 0x47, 0x50, 0x53, 0x2D, 0x41, 0x52, 0x45, 0x41, 0x09,
    0x09, 0x09, 0x00, 0xFF, 0x88, 0x43, 0x41, 0x4E, 0x41, 0x52, 0x59, 0x2D, 0x54, 0x49, 0x46, 0x46,
    0x2D, 0x54, 0x48, 0xAB, 0x4D, 0x42, 0x4E, 0x41, 0x49, 0x4C, 0xFF, 0xD9,
];

/// SPEC-022: the seeds of `rewrite_tiff` (same policy byte as `rewrite_jpeg`):
/// every TIFF shape and hostile input under the presets, the empty set and a
/// custom mask (Software+Timestamps, Thumbnail+Gps).
fn rewrite_tiff_seeds() -> Vec<(String, Vec<u8>)> {
    let mut inputs: Vec<(String, Vec<u8>)> = tiff_shapes::all()
        .into_iter()
        .map(|s| (s.name, s.bytes))
        .collect();
    // SPEC-023: IFD1 with both the JPEG pair and strips (refused), not in all().
    for be in [false, true] {
        let s = tiff_shapes::page_and_jpeg(be);
        inputs.push((s.name, s.bytes));
    }
    inputs.extend(
        tiff_shapes::hostile()
            .into_iter()
            .map(|(n, b)| (n.to_string(), b)),
    );
    let heads: [(&str, Vec<u8>); 7] = [
        ("gps", vec![0]),
        ("all-pii", vec![2]),
        ("everything", vec![4]),
        ("all", vec![7]),
        ("none", vec![5]),
        ("mask-sw-ts", vec![6, 0x00, 0x0A]),
        ("mask-thumb-gps", vec![6, 0x11, 0x00]),
    ];
    let mut out = Vec::new();
    for (name, bytes) in &inputs {
        for (label, head) in &heads {
            let mut v = head.clone();
            v.extend_from_slice(bytes);
            out.push((format!("tiff-{name}-{label}"), v));
        }
    }
    // A TIFF behind a JPEG SOI sniffs as JPEG, so `strip` takes the JPEG path
    // and may refuse with a JPEG error (the CI crash on 812 bytes, policy 5,
    // `FF D8` then a TIFF header); the harness must only require "no panic".
    for (name, bytes) in &inputs {
        for (label, head) in [("none", 5u8), ("all", 7u8)] {
            let mut v = vec![head, 0xFF, 0xD8];
            v.extend_from_slice(bytes);
            out.push((format!("soi-then-tiff-{name}-{label}"), v));
        }
    }
    out.push((
        "crash-soi-then-tiff-bad-segment-length".to_string(),
        SOI_TIFF_CRASH.to_vec(),
    ));
    // PATCH-001: many offset entries sharing one value array (refused, not
    // expanded), plain and with shifted windows, under Everything and All.
    for (name, bytes) in [
        ("shared-offset-array", shared_offset_array_tiff(false)),
        (
            "shared-offset-array-shifted",
            shared_offset_array_tiff(true),
        ),
    ] {
        for (label, head) in [("everything", 4u8), ("all", 7u8)] {
            let mut v = vec![head];
            v.extend_from_slice(&bytes);
            out.push((format!("patch001-{name}-{label}"), v));
        }
    }
    out
}

/// PATCH-001: a little-endian TIFF with 64 StripOffsets and 64 StripByteCounts
/// entries of 1,500 values each, all naming one array (or, `shifted`, windows
/// of it one value apart), and an Artist entry. About 14 KB, far past the
/// expansion budget (half the blob).
fn shared_offset_array_tiff(shifted: bool) -> Vec<u8> {
    const ENTRIES: usize = 64;
    const COUNT: usize = 1_500;
    let table_len = 2 + 12 * (2 * ENTRIES + 1) + 4;
    let offsets_at = 8 + table_len;
    let values = COUNT + if shifted { ENTRIES } else { 0 };
    let lengths_at = offsets_at + 4 * values;
    let artist_at = lengths_at + 4 * values;
    let mut b = b"II*\0".to_vec();
    b.extend_from_slice(&8u32.to_le_bytes());
    b.extend_from_slice(&u16::try_from(2 * ENTRIES + 1).expect("small").to_le_bytes());
    let entry = |b: &mut Vec<u8>, tag: u16, ty: u16, count: usize, at: usize| {
        b.extend_from_slice(&tag.to_le_bytes());
        b.extend_from_slice(&ty.to_le_bytes());
        b.extend_from_slice(&u32::try_from(count).expect("small").to_le_bytes());
        b.extend_from_slice(&u32::try_from(at).expect("small").to_le_bytes());
    };
    for (tag, base) in [(0x0111u16, offsets_at), (0x0117, lengths_at)] {
        for k in 0..ENTRIES {
            entry(
                &mut b,
                tag,
                4,
                COUNT,
                base + if shifted { 4 * k } else { 0 },
            );
        }
    }
    entry(&mut b, 0x013B, 2, 7, artist_at);
    b.extend_from_slice(&0u32.to_le_bytes());
    // Offsets name 4 bytes of the header; every length is 4.
    for _ in 0..values {
        b.extend_from_slice(&0u32.to_le_bytes());
    }
    for _ in 0..values {
        b.extend_from_slice(&4u32.to_le_bytes());
    }
    b.extend_from_slice(b"ARTIST\0");
    b
}

/// PATCH-001: a primary with a COM before its index and `secondaries` more
/// images, so the index holds `secondaries + 1` entries.
fn mpo_with_entries(secondaries: usize) -> Vec<u8> {
    strip_shapes::mpo_shape(
        "mpo-n",
        false,
        vec![(strip_shapes::K::Com, real_shapes::seg(0xFE, b"TEN-BYTES!"))],
        vec![],
        (0..secondaries)
            .map(|_| (Vec::new(), real_shapes::nikon_extra()))
            .collect(),
        Vec::new(),
        strip_shapes::ExifFacts::default(),
    )
    .bytes
}

/// The CI crash input (policy byte, then a JPEG; see its use in `rewrite_seeds`).
const IFD1_NO_THUMB_CRASH: [u8; 215] = [
    0x06, 0x10, 0x00, 0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46, 0x49, 0x46, 0x00, 0x01, 0x01,
    0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0xFF, 0xE1, 0x00, 0xAD, 0x45, 0x78, 0x69, 0x66, 0x00,
    0x00, 0x49, 0x49, 0x2A, 0x00, 0x08, 0x00, 0x00, 0x00, 0x02, 0x00, 0x0F, 0x01, 0x02, 0x00, 0x11,
    0x00, 0x00, 0x00, 0x26, 0x00, 0x00, 0x00, 0x12, 0x01, 0x03, 0x00, 0x01, 0x00, 0x00, 0x00, 0x06,
    0x00, 0x00, 0x00, 0x38, 0x00, 0x00, 0x00, 0x43, 0x41, 0x4E, 0x41, 0x52, 0x59, 0x2D, 0x4D, 0x41,
    0x4B, 0x45, 0x2D, 0x30, 0x30, 0x30, 0x31, 0x00, 0x00, 0x02, 0x00, 0x03, 0x02, 0x04, 0x00, 0x01,
    0x00, 0x00, 0x00, 0x8C, 0x00, 0x00, 0x00, 0x02, 0x02, 0x04, 0x00, 0x01, 0x00, 0x00, 0x00, 0x19,
    0x00, 0x00, 0x00, 0x56, 0x00, 0x00, 0x00, 0x02, 0x00, 0x3B, 0x01, 0x02, 0x00, 0x18, 0x00, 0x00,
    0x00, 0x74, 0x00, 0x00, 0x00, 0x12, 0x01, 0x03, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x43, 0x41, 0x4E, 0x41, 0x52, 0x59, 0x2D, 0x43, 0x48, 0x41, 0x49,
    0x4E, 0x41, 0x52, 0x54, 0x49, 0x53, 0x54, 0x2D, 0x30, 0x30, 0x31, 0x35, 0x00, 0xFF, 0xD8, 0x43,
    0x41, 0x4E, 0x41, 0x52, 0x59, 0x2D, 0x54, 0x48, 0x55, 0x4D, 0x42, 0x4E, 0x41, 0x49, 0x4C, 0x2D,
    0x30, 0x30, 0x31, 0x32, 0xFF, 0xD9, 0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x00, 0x3F, 0x00,
    0x12, 0x34, 0x56, 0x78, 0x9A, 0xFF, 0xD9,
];

/// SPEC-020: the seeds of `rewrite_jpeg`. Byte 0 selects the policy (4
/// `Everything`, 7 `All`, 6 a custom set from the 16-bit little-endian mask in
/// bytes 1 and 2, bit i meaning `Category::ALL[i]`). Every SPEC-019 shape and
/// every strip fixture appears under `All`, `Everything` and one custom mask
/// (rotated through `MASKS`); a few presets and the empty set come on top.
fn rewrite_seeds() -> Vec<(String, Vec<u8>)> {
    // Xmp+Icc, EmbeddedImage, OtherSegment, Iptc+FreeText, Jumbf+Xmp+Icc,
    // EmbeddedImage+OtherSegment+FreeText.
    const MASKS: [u16; 6] = [0x1040, 0x2000, 0x4000, 0x0088, 0x1140, 0x6008];
    let mut inputs: Vec<(String, Vec<u8>)> = real_shapes::fixtures()
        .into_iter()
        .map(|(n, b)| (format!("shape-{n}"), b))
        .collect();
    inputs.extend(
        strip_shapes::all()
            .into_iter()
            .map(|s| (format!("strip-{}", s.name), s.bytes)),
    );
    let mut out = Vec::new();
    for (i, (name, bytes)) in inputs.iter().enumerate() {
        let mask = MASKS[i % MASKS.len()];
        let mut with = |label: String, head: Vec<u8>| {
            let mut v = head;
            v.extend_from_slice(bytes);
            out.push((format!("{label}-{name}"), v));
        };
        with("all".to_string(), vec![7]);
        // The All preset by its own byte (3), the same inputs.
        with("allpreset".to_string(), vec![3]);
        with("everything".to_string(), vec![4]);
        let m = mask.to_le_bytes();
        with(format!("mask{mask:04x}"), vec![6, m[0], m[1]]);
    }
    // PATCH-001: an index of 17 entries (past the cap, refused when anything is
    // removed) and one of 16 (at the cap, strips), under All, Everything and
    // the FreeText mask.
    for (name, n) in [("mpf17", 16usize), ("mpf16", 15)] {
        let bytes = mpo_with_entries(n);
        for (label, head) in [
            ("all", vec![7u8]),
            ("everything", vec![4]),
            ("freetext", vec![6, 0x88, 0x00]),
        ] {
            let mut v = head;
            v.extend_from_slice(&bytes);
            out.push((format!("patch001-{label}-{name}"), v));
        }
    }
    let sink = strip_shapes::kitchen_sink().bytes;
    for (label, head) in [
        ("gps", vec![0u8]),
        ("gps_and_device", vec![1]),
        ("all_pii", vec![2]),
        ("none", vec![5]),
    ] {
        let mut v = head;
        v.extend_from_slice(&sink);
        out.push((format!("{label}-strip-kitchen-sink"), v));
    }
    // The narrow presets (Gps 0, GpsAndDevice 1) on more classes: the
    // Multi-Picture, two-Exif, Exif-without-GPS, comment-over-image and
    // unindexed-MPF shapes, and the GPS count overflow.
    for class in [
        "mpo-plain",
        "two-exif-blocks",
        "exif-without-gps",
        "com-over-embedded",
        "unindexed-mpf",
        "gps-count-overflow",
    ] {
        let bytes = &inputs
            .iter()
            .find(|(n, _)| *n == format!("strip-{class}"))
            .expect("a strip fixture")
            .1;
        for (label, head) in [("gps", 0u8), ("gps_and_device", 1)] {
            let mut v = vec![head];
            v.extend_from_slice(bytes);
            out.push((format!("{label}-strip-{class}"), v));
        }
    }
    // SPEC-040: the JFIF thumbnail shapes of `jpeg_seeds` under the presets
    // that remove Thumbnail (AllPii 2, All 3, Everything 4), the one that keeps
    // it (Gps 0), and a Custom [Thumbnail] mask (0x0010).
    for (name, bytes) in jpeg_seeds()
        .into_iter()
        .filter(|(n, _)| n.starts_with("jfif-"))
    {
        for (label, head) in [
            ("gps", vec![0u8]),
            ("all_pii", vec![2]),
            ("all", vec![3]),
            ("everything", vec![4]),
            ("thumbnail", vec![6, 0x10, 0x00]),
        ] {
            let mut v = head;
            v.extend_from_slice(&bytes);
            out.push((format!("spec040-{label}-{name}"), v));
        }
    }
    // SPEC-095, under `Everything`: a JPEG cut inside its Exif segment (refused
    // `ChunkPastEnd`), and fill bytes that a removed comment joins to stray
    // bytes, which then read as a segment past the end (refused by check (e)).
    {
        let le = Writer { big: false };
        let exif = japp(0xE1, b"Exif\0\0", &tiff_pii(&le));
        let mut v = vec![4u8];
        v.extend_from_slice(&JSOI);
        v.extend_from_slice(&exif[..exif.len() / 2]);
        out.push(("everything-spec095-cut-inside-exif".to_string(), v));

        let mut v = vec![4u8];
        v.extend_from_slice(&[0xFF, 0xD8, 0xFF, 0xFF]);
        v.extend_from_slice(&real_shapes::seg(0xFE, b"SECRET"));
        v.extend_from_slice(&[0x41, 0x10, 0x00, 0xFF]);
        out.push(("everything-spec095-joined-past-end".to_string(), v));
    }
    // Degenerate: a policy byte alone, and a mask cut short.
    // SPEC-023 CI finding: a JPEG whose IFD1 holds only 0x0202/0x0203 (no 0x0201,
    // no strips) is no thumbnail by the audit, so `Custom [Thumbnail]` is a
    // no-op, not a refusal.
    out.push((
        "crash-ifd1-without-thumbnail-pointer".to_string(),
        IFD1_NO_THUMB_CRASH.to_vec(),
    ));
    out.push(("policy-byte-only".to_string(), vec![7]));
    out.push(("mask-cut-short".to_string(), vec![6, 0x40]));
    // SPEC-033: Artist and Copyright in IFD0 under `AllPii` (policy byte 2):
    // the Artist entry goes, the Copyright entry stays.
    {
        let le = Writer { big: false };
        let mut v = vec![2u8];
        v.extend(jcat(&[
            &JSOI,
            &japp(0xE1, b"Exif\0\0", &tiff_pii(&le)),
            &jsos(),
            &[0x12, 0x34],
            &JEOI,
        ]));
        out.push(("all-pii-artist-and-copyright".to_string(), v));
    }
    // SPEC-021: the Exif entry editor. Every fixture and leak input under the
    // three narrow presets and five custom masks; the leaks under `All` too.
    out.extend(exif_records::entry_seeds());
    out
}

/// SPEC-037: the PNG shapes of `rewrite_png`, one per DEC-021 rule: each
/// category of text, `iCCP`, `tIME`, `caBX`, `eXIf` (whole, edit, unparseable,
/// three places), raw profiles in the three text chunks, the carriers, the
/// opaque chunks, a trailer (chunks, bytes, a located chunk that makes the
/// whole-trailer removal an overlap), chunks after `IDAT` and after `IEND`,
/// empty chunks, a kept bad CRC, halted walks, a missing `IEND`, structure.
fn rewrite_png_shapes() -> Vec<(&'static str, Vec<u8>)> {
    let w = Writer { big: false };
    let gps = tiff_gps_and_thumbnail(&w);
    let c = |ty: &[u8; 4], d: &[u8]| png_shapes::chunk(ty, d);
    let tk = |kw: &[u8]| png_shapes::text(kw, b"canary");
    let xmp: &[u8] = b"<x:xmpmeta/>";
    let phys = [0u8, 0, 0xB, 0x13, 0, 0, 0xB, 0x13, 1];
    let time = [7u8, 228, 1, 2, 3, 4, 5];
    // IHDR, `pre`, IDAT, `post`, IEND, `trail`, `tail`.
    let shaped = |pre: &[Vec<u8>], post: &[Vec<u8>], trail: &[Vec<u8>], tail: &[u8]| {
        let mut all = vec![png_shapes::ihdr()];
        all.extend_from_slice(pre);
        all.push(png_shapes::idat());
        all.extend_from_slice(post);
        all.push(png_shapes::iend());
        all.extend_from_slice(trail);
        let mut v = png_shapes::png(&all);
        v.extend_from_slice(tail);
        v
    };
    let around = |parts: &[Vec<u8>]| shaped(parts, &[], &[], b"");
    let kitchen: Vec<Vec<u8>> = vec![
        tk(b"Author"),
        tk(b"Copyright"),
        tk(b"Creation Time"),
        tk(b"Software"),
        tk(b"Title"),
        png_shapes::ztxt(b"Comment", b"\x78\x01canary"),
        png_shapes::itxt(b"Description", 0, b"", b"", b"canary"),
        png_shapes::itxt(b"XML:com.adobe.xmp", 0, b"", b"", xmp),
        png_shapes::iccp(b"canary", 0, b"\x78\x01xx"),
        c(b"tIME", &time),
        c(b"caBX", b"\0\0\0\x08jumb"),
        png_shapes::exif_chunk(&gps),
        png_shapes::raw_profile("exif", b"\n4\n68\n"),
        c(b"zxIf", b"canary payload"),
        c(b"tXMP", xmp),
        c(b"dSIG", b"canary"),
        c(b"pHYs", &phys),
    ];
    let mut kitchen_trailer = kitchen.clone();
    kitchen_trailer.push(png_shapes::exif_chunk(&gps));
    let mut v: Vec<(&'static str, Vec<u8>)> = vec![
        ("minimal", around(&[])),
        (
            "text-authorship",
            around(&[tk(b"Author"), tk(b"Copyright"), tk(b"artist")]),
        ),
        (
            "text-timestamps",
            around(&[tk(b"Creation Time"), tk(b"create-date")]),
        ),
        ("text-software", around(&[tk(b"Software"), tk(b"software")])),
        (
            "text-freetext",
            around(&[tk(b"Title"), tk(b"AUTHOR"), tk(b"Comment")]),
        ),
        (
            "text-compressed",
            around(&[
                png_shapes::ztxt(b"Comment", b"\x78\x01canary"),
                png_shapes::itxt(b"Description", 1, b"", b"", b"\x78\x01c"),
            ]),
        ),
        (
            "xmp-itxt",
            around(&[png_shapes::itxt(b"XML:com.adobe.xmp", 0, b"", b"", xmp)]),
        ),
        (
            "xmp-text",
            around(&[png_shapes::text(b"XML:com.adobe.xmp", xmp)]),
        ),
        (
            "xmp-tagged-is-text",
            around(&[png_shapes::itxt(b"XML:com.adobe.xmp", 0, b"en", b"", xmp)]),
        ),
        (
            "text-unlocated",
            around(&[c(b"tEXt", b"nonul"), c(b"zTXt", b"kw\0")]),
        ),
        (
            "iccp",
            around(&[png_shapes::iccp(b"canary", 0, b"\x78\x01xx")]),
        ),
        (
            "iccp-empty-and-unlocated",
            around(&[png_shapes::iccp(b"n", 0, b""), c(b"iCCP", b"nonul")]),
        ),
        (
            "time",
            around(&[c(b"tIME", &time), c(b"tIME", &[]), c(b"tIME", &[1; 12])]),
        ),
        ("jumbf", around(&[c(b"caBX", b"\0\0\0\x08jumb")])),
        ("exif-gps", around(&[png_shapes::exif_chunk(&gps)])),
        (
            "exif-make",
            around(&[png_shapes::exif_chunk(&png_shapes::exif_with_make())]),
        ),
        (
            "exif-unparseable",
            around(&[png_shapes::exif_chunk(b"not a tiff at all")]),
        ),
        (
            "exif-three-places",
            shaped(
                &[png_shapes::exif_chunk(&gps)],
                &[png_shapes::exif_chunk(&gps)],
                &[png_shapes::exif_chunk(&gps)],
                b"",
            ),
        ),
        (
            "exif-and-text",
            around(&[png_shapes::exif_chunk(&gps), tk(b"Author"), tk(b"Title")]),
        ),
        (
            "raw-profile-text",
            around(&[png_shapes::raw_profile("exif", b"\n4\n68\n")]),
        ),
        (
            "raw-profile-ztxt-itxt",
            around(&[
                png_shapes::ztxt(b"Raw profile type xmp", b"\x78\x01x"),
                png_shapes::itxt(b"Raw profile type iptc", 0, b"", b"", b"\n4\n"),
                png_shapes::text(b"raw profile type exif", b"x"),
            ]),
        ),
        // The 60 s smoke's second finding: an `Icc`-category entry inside an
        // `eXIf` chunk goes with the chunk under `All`, which keeps `Icc`.
        (
            "exif-icc-entry",
            around(&[png_shapes::exif_chunk(&{
                let mut d = b"MM\x00\x2A\x00\x00\x00\x08".to_vec();
                d.extend_from_slice(&[0, 2, 0x01, 0x0F, 0, 2, 0, 0, 0, 4]);
                d.extend_from_slice(b"abc\0");
                d.extend_from_slice(&[0x87, 0x73, 0, 4, 0, 0, 0, 1, 0, 0, 0, 0x3D]);
                d.extend_from_slice(&[0, 0, 0, 0]);
                d
            })]),
        ),
        // The 60 s smoke's first finding: a `zTXt` whose body is empty (a
        // method byte and nothing after) is still located, so it is a raw profile.
        (
            "raw-profile-ztxt-method-only",
            around(&[c(b"zTXt", b"Raw profile type e exif\0x")]),
        ),
        (
            "raw-wrong-case-is-text",
            around(&[png_shapes::text(b"Raw Profile Type exif", b"x")]),
        ),
        (
            "carrier-zxif",
            around(&[
                c(b"zxIf", b"canary payload"),
                c(b"zxif", b"x"),
                c(b"exif", b"y"),
            ]),
        ),
        ("carrier-txmp", around(&[c(b"tXMP", xmp)])),
        (
            "carrier-meta-seal",
            around(&[c(b"meTa", xmp), c(b"seAl", xmp)]),
        ),
        // ExifTool matches `zxIf` and `eXIf` in any case and no other type:
        // `txmp` is nothing, `EXIF` and `Zxif` are carriers (SPEC-037 H1).
        (
            "carrier-case-folding",
            around(&[
                c(b"txmp", xmp),
                c(b"EXIF", b"canary"),
                c(b"Zxif", b"canary"),
                c(b"eXiF", b"canary"),
            ]),
        ),
        (
            "other-dsig",
            around(&[c(b"dSIG", b"canary"), c(b"cpIp", b"c"), c(b"fRAc", b"f")]),
        ),
        (
            "other-gifx",
            around(&[c(b"gIFx", b"g"), c(b"gIFg", b"g"), c(b"gIFt", b"t")]),
        ),
        (
            "structure",
            around(&[
                c(b"pHYs", &phys),
                c(b"gAMA", &[0, 1, 0xB1, 0x8F]),
                c(b"abCd", b"unknown"),
            ]),
        ),
        (
            "after-idat",
            shaped(&[], &[tk(b"Author"), c(b"tIME", &time)], &[], b""),
        ),
        (
            "after-iend",
            shaped(
                &[],
                &[],
                &[tk(b"Author"), c(b"tIME", &time), c(b"dSIG", b"d")],
                b"",
            ),
        ),
        (
            "after-iend-structure",
            shaped(&[], &[], &[c(b"abCd", b"unknown")], b""),
        ),
        (
            "after-iend-exif",
            shaped(&[], &[], &[png_shapes::exif_chunk(&gps)], b""),
        ),
        (
            "after-iend-icc-xmp",
            shaped(
                &[],
                &[],
                &[
                    png_shapes::iccp(b"n", 0, b"xx"),
                    png_shapes::text(b"XML:com.adobe.xmp", xmp),
                ],
                b"",
            ),
        ),
        (
            "after-iend-carriers",
            shaped(
                &[],
                &[],
                &[c(b"zxIf", b"z"), png_shapes::raw_profile("exif", b"x")],
                b"",
            ),
        ),
        ("trailer-bytes", shaped(&[], &[], &[], b"trailing bytes")),
        (
            "trailer-chunk-and-bytes",
            shaped(&[], &[], &[tk(b"Title")], b"junk"),
        ),
        ("kitchen-sink", around(&kitchen)),
        (
            "kitchen-sink-trailer",
            shaped(&[], &[], &kitchen_trailer, b"tail"),
        ),
        (
            "kitchen-sink-everywhere",
            shaped(&kitchen, &kitchen, &kitchen_trailer, b"\0\0\0"),
        ),
    ];
    // Empty chunks of every kind the writer has a rule for.
    let empties = vec![
        c(b"tEXt", &[]),
        c(b"zTXt", &[]),
        c(b"iTXt", &[]),
        c(b"iCCP", &[]),
        c(b"tIME", &[]),
        c(b"eXIf", &[]),
        c(b"caBX", &[]),
        c(b"zxIf", &[]),
    ];
    v.push(("empty-chunks", around(&empties)));
    // A kept chunk with a wrong CRC stays wrong; an edited `eXIf` gets a right one.
    v.push((
        "bad-crc-kept",
        around(&[
            png_shapes::chunk_with_crc(b"tEXt", b"Title\0keep", 0xDEAD_BEEF),
            png_shapes::chunk_with_crc(b"tEXt", b"Author\0gone", 0xDEAD_BEEF),
            png_shapes::chunk_with_crc(b"pHYs", &phys, 1),
        ]),
    ));
    v.push((
        "bad-crc-exif-edit",
        around(&[png_shapes::chunk_with_crc(b"eXIf", &gps, 0xDEAD_BEEF)]),
    ));
    // Walks the writer refuses, or does not: a chunk past the end (after IDAT
    // and early), a bad length word, a missing IEND, a stub of
    // eleven bytes.
    let mut past = png_shapes::png(&[png_shapes::ihdr(), tk(b"Author"), png_shapes::idat()]);
    past.extend_from_slice(&[0, 0, 3, 0xE8, b't', b'E', b'X', b't', 1, 2]);
    v.push(("walk-chunk-past-end", past));
    let mut past_mid = png_shapes::png(&[png_shapes::ihdr(), tk(b"Author")]);
    past_mid.extend_from_slice(&[0, 0, 3, 0xE8, b'I', b'D', b'A', b'T', 1, 2]);
    v.push(("walk-halted-mid", past_mid));
    v.push((
        "walk-bad-length",
        png_shapes::png(&[
            png_shapes::ihdr(),
            tk(b"Author"),
            png_shapes::raw_chunk(0x8000_0000, b"abCd", b"", 0),
        ]),
    ));
    v.push((
        "walk-no-iend",
        png_shapes::png(&[png_shapes::ihdr(), tk(b"Author"), png_shapes::idat()]),
    ));
    let mut stub = around(&[]);
    stub.extend_from_slice(&[0; 11]);
    v.push(("walk-stub-11-bytes", stub));
    v.push(("signature-only", png_shapes::png(&[])));
    v
}

/// SPEC-037: the seeds of `rewrite_png`. Byte 0 selects the policy (see
/// `fuzz/shared/rewrite_png_invariants.rs`): 4 `Everything`, 3 `All`, 0 `Gps`,
/// 1 `GpsAndDevice`, 2 `AllPii`, 8 `Custom(OtherSegment)`, 9 `Custom(Icc)`,
/// 11 `Custom(Gps)` for every shape; three shapes also under the seven other
/// policy bytes and a mask.
fn rewrite_png_seeds() -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let policies: [(&str, u8); 8] = [
        ("everything", 4),
        ("gps-and-device", 1),
        ("all-pii", 2),
        ("all", 3),
        ("gps", 0),
        ("other-segment", 8),
        ("icc", 9),
        ("gps-only", 11),
    ];
    let shapes = rewrite_png_shapes();
    for (name, bytes) in &shapes {
        for (label, head) in policies {
            let mut v = vec![head];
            v.extend_from_slice(bytes);
            out.push((format!("{label}-{name}"), v));
        }
    }
    let rest: [(&str, u8); 7] = [
        ("none", 5),
        ("xmp", 10),
        ("jumbf", 12),
        ("freetext", 13),
        ("timestamps", 14),
        ("software", 15),
        ("default", 16),
    ];
    for sink in ["kitchen-sink", "kitchen-sink-trailer", "exif-three-places"] {
        let bytes = &shapes.iter().find(|(n, _)| *n == sink).expect("a shape").1;
        for (label, head) in rest {
            let mut v = vec![head];
            v.extend_from_slice(bytes);
            out.push((format!("{label}-{sink}"), v));
        }
        // A mask: bits 2, 3 and 14 of `Category::ALL`.
        let mut v = vec![6, 0x0C, 0x40];
        v.extend_from_slice(bytes);
        out.push((format!("mask-{sink}"), v));
    }
    // SPEC-033: an `eXIf` holding Artist and Copyright plus a `tEXt` keyed
    // `Copyright` under `AllPii` (policy byte 2): both Copyrights stay.
    {
        let mut v = vec![2u8];
        v.extend(png_around(&[
            png_shapes::exif_chunk(&tiff_pii(&Writer { big: false })),
            png_shapes::text(b"Copyright", b"CANARY-RIGHTS"),
            png_shapes::text(b"Author", b"CANARY-AUTHOR"),
        ]));
        out.push(("all-pii-exif-artist-copyright-text".to_string(), v));
    }
    // Degenerate: a policy byte alone, a mask cut short.
    out.push(("policy-byte-only".to_string(), vec![7]));
    out.push(("mask-cut-short".to_string(), vec![6, 0x40]));
    out
}

/// SPEC-038: a TIFF with the tag families the presets name: Make, Artist and
/// Copyright in IFD0, a body serial and a camera owner in the Exif IFD, a GPS
/// latitude reference.
fn tiff_pii(w: &Writer) -> Vec<u8> {
    let ifds = vec![
        Ifd {
            entries: vec![
                entry(271, ASCII, 11, Val::Ext(b"DiamondCam\0".to_vec())),
                entry(315, ASCII, 9, Val::Ext(b"Jane Doe\0".to_vec())),
                entry(33432, ASCII, 10, Val::Ext(b"Acme 2024\0".to_vec())),
                entry(EXIF_IFD, LONG, 1, Val::Refs(vec![1])),
                entry(GPS_INFO, LONG, 1, Val::Refs(vec![2])),
            ],
            next: Next::End,
        },
        Ifd {
            entries: vec![
                entry(42032, ASCII, 9, Val::Ext(b"Jane Doe\0".to_vec())),
                entry(42033, ASCII, 9, Val::Ext(b"SN123456\0".to_vec())),
            ],
            next: Next::End,
        },
        Ifd {
            entries: vec![entry(1, ASCII, 2, inline_bytes(b"N\0"))],
            next: Next::End,
        },
    ];
    w.build(&ifds)
}

/// SPEC-033: a TIFF whose IFD0 holds only Copyright (0x8298).
fn copyright_only(w: &Writer) -> Vec<u8> {
    let ifd = Ifd {
        entries: vec![entry(
            33432,
            ASCII,
            14,
            Val::Ext(b"CANARY-RIGHTS\0".to_vec()),
        )],
        next: Next::End,
    };
    w.build(&[ifd])
}

/// Whether `code` is a measured row or a type with a rule of its own.
fn webp_code_has_a_rule(code: &[u8; 4]) -> bool {
    webp_carriers::ROWS.iter().any(|r| &r.code == code)
        || matches!(
            code,
            b"EXIF"
                | b"ICCP"
                | b"XMP "
                | b"JUNK"
                | b"VP8X"
                | b"VP8 "
                | b"VP8L"
                | b"ALPH"
                | b"ANIM"
                | b"ANMF"
        )
}

/// SPEC-038: the WebP shapes of `rewrite_webp`, one per DEC-022 rule: `EXIF`
/// (all, none and a partial edit; with and without the `Exif\0\0` prefix; empty,
/// unparseable, three places, 16 and 17 chunks), `XMP `, `XMP\0`, `ICCP`, every
/// measured carrier class (LIST, IDIT, text JUNK, the XML and audio and ID3 and
/// GPS carriers), `C2PA`, the opaque chunks, chunks that are not metadata and
/// the wrong-case spellings, empty chunks, chunks before and after the image
/// data, beyond the declared size and after a null chunk, the RIFF size too
/// small, too large, zero and ending inside a removed chunk, the `VP8X` flags
/// set, unset, mixed and for an animation, a missing pad, trailing bytes and
/// halted walks.
fn rewrite_webp_shapes() -> Vec<(&'static str, Vec<u8>)> {
    use webp_shapes::{
        chunk, chunk_unpadded, exif_chunk, raw_chunk, riff, riff_with_size, vp8l, vp8x,
        with_exif_prefix, FLAG_ALPHA, FLAG_ANIM, FLAG_EXIF, FLAG_ICC, FLAG_XMP,
    };
    let w = Writer { big: false };
    let gps = tiff_gps_and_thumbnail(&w);
    let pii = tiff_pii(&w);
    let make = webp_shapes::exif_with_make();
    let all = FLAG_ICC | FLAG_EXIF | FLAG_XMP;
    let xmp = chunk(b"XMP ", b"<x:xmpmeta/>");
    let icc = chunk(b"ICCP", b"icc profile");
    let row = |code: &[u8; 4]| -> Vec<u8> {
        let r = webp_carriers::ROWS
            .iter()
            .find(|r| &r.code == code)
            .expect("a measured row");
        webp_carriers::row_chunk(code, r.payload)
    };
    let junk_text = chunk(b"JUNK", b"Jane Doe Springfield");
    let junk_zero = chunk(b"JUNK", &[0u8; 8]);
    let list_adtl = chunk(
        b"LIST",
        &webp_carriers::payload(webp_carriers::Payload::ListAdtl),
    );
    // `parts` with `extra` appended after the declared RIFF size.
    let beyond = |parts: &[Vec<u8>], extra: &[Vec<u8>]| {
        let mut v = riff(parts);
        for e in extra {
            v.extend_from_slice(e);
        }
        v
    };
    // A `VP8X` with `flags`, then `parts`.
    let with = |flags: u8, parts: &[Vec<u8>]| {
        let mut all_parts = vec![vp8x(flags, 8, 8)];
        all_parts.extend_from_slice(parts);
        riff(&all_parts)
    };
    let sink_parts = |tiff: &[u8]| -> Vec<Vec<u8>> {
        vec![
            vp8x(all | FLAG_ALPHA, 8, 8),
            icc.clone(),
            vp8l(),
            exif_chunk(tiff),
            xmp.clone(),
            row(b"LIST"),
            row(b"IDIT"),
            junk_text.clone(),
            row(b"C2PA"),
            row(b"CSET"),
            chunk(b"PAD ", b"pad"),
        ]
    };
    let every_row: Vec<Vec<u8>> = webp_carriers::ROWS
        .iter()
        .map(|r| webp_carriers::row_chunk(&r.code, r.payload))
        .collect();
    let seventeen: Vec<Vec<u8>> = std::iter::once(vp8x(FLAG_EXIF, 1, 1))
        .chain((0..17).map(|_| exif_chunk(&make)))
        .collect();
    let sixteen: Vec<Vec<u8>> = std::iter::once(vp8x(FLAG_EXIF, 1, 1))
        .chain((0..16).map(|_| exif_chunk(&make)))
        .collect();
    let past_end = {
        let mut d = riff(&[vp8x(FLAG_EXIF, 1, 1), exif_chunk(&gps)]);
        d.extend_from_slice(&raw_chunk(b"XMP ", 1000, b"abc"));
        d
    };
    let tail = |n: usize| {
        let mut d = riff(&[vp8x(FLAG_EXIF, 1, 1), exif_chunk(&gps), row(b"LIST")]);
        d.extend_from_slice(&vec![b'A'; n]);
        d
    };
    let many_xmp_nul: Vec<Vec<u8>> = std::iter::once(vp8x(FLAG_XMP, 1, 1))
        .chain((0..1100).map(|_| chunk(b"XMP\0", b"")))
        .collect();
    // Every case spelling of a code with a rule, other than its own and other
    // than a measured row, is kept.
    let spelled: Vec<Vec<u8>> = ["LIST", "IDIT", "C2PA", "CSET", "ICCP", "EXIF", "XMP "]
        .iter()
        .flat_map(|c| {
            let code: [u8; 4] = c.as_bytes().try_into().expect("four bytes");
            webp_carriers::spellings(code)
                .into_iter()
                .filter(move |s| *s != code && !webp_code_has_a_rule(s))
                .map(|s| chunk(&s, b"Jane Doe"))
                .collect::<Vec<_>>()
        })
        .collect();
    vec![
        // EXIF.
        ("exif-gps", with(FLAG_EXIF, &[vp8l(), exif_chunk(&gps)])),
        (
            "exif-gps-prefix",
            with(FLAG_EXIF, &[vp8l(), exif_chunk(&with_exif_prefix(&gps))]),
        ),
        ("exif-make", with(FLAG_EXIF, &[vp8l(), exif_chunk(&make)])),
        (
            "exif-make-prefix",
            with(FLAG_EXIF, &[vp8l(), exif_chunk(&with_exif_prefix(&make))]),
        ),
        ("exif-pii", with(FLAG_EXIF, &[vp8l(), exif_chunk(&pii)])),
        (
            "exif-no-entries",
            with(FLAG_EXIF, &[vp8l(), exif_chunk(&webp_shapes::tiff_empty())]),
        ),
        (
            "exif-unparseable",
            with(FLAG_EXIF, &[vp8l(), exif_chunk(b"not a tiff")]),
        ),
        (
            "exif-empty-chunk",
            with(FLAG_EXIF, &[vp8l(), exif_chunk(&[])]),
        ),
        (
            "exif-three-places",
            beyond(
                &[
                    vp8x(FLAG_EXIF, 8, 8),
                    exif_chunk(&gps),
                    vp8l(),
                    exif_chunk(&make),
                ],
                &[exif_chunk(&gps)],
            ),
        ),
        ("exif-sixteen", riff(&sixteen)),
        ("exif-seventeen", riff(&seventeen)),
        // XMP and ICC.
        ("xmp", with(FLAG_XMP, &[vp8l(), xmp.clone()])),
        (
            "xmp-nul-id",
            with(FLAG_XMP, &[vp8l(), chunk(b"XMP\0", b"<x/>")]),
        ),
        (
            "xmp-two",
            with(
                FLAG_XMP,
                &[chunk(b"XMP ", b"<a/>"), vp8l(), chunk(b"XMP ", b"<b/>")],
            ),
        ),
        ("xmp-empty", with(FLAG_XMP, &[vp8l(), chunk(b"XMP ", b"")])),
        ("iccp", with(FLAG_ICC, &[icc.clone(), vp8l()])),
        ("iccp-empty", with(FLAG_ICC, &[chunk(b"ICCP", b""), vp8l()])),
        (
            "all-three",
            with(all, &[icc.clone(), vp8l(), exif_chunk(&gps), xmp.clone()]),
        ),
        // The carriers, by class.
        ("carrier-list-info", with(0, &[row(b"LIST"), vp8l()])),
        ("carrier-list-adtl", with(0, &[vp8l(), list_adtl])),
        ("carrier-idit", with(0, &[vp8l(), row(b"IDIT")])),
        // A chunk coded `RIFF` is walked into by ExifTool (SPEC-038 fix
        // round): nested, a whole second file appended, three levels deep, and
        // a size that lies (too short, so the walker's next chunk starts
        // inside it).
        ("carrier-riff-nested", with(0, &[row(b"RIFF"), vp8l()])),
        (
            "carrier-riff-appended",
            beyond(&[vp8x(0, 8, 8), vp8l()], &[riff(&[row(b"LIST")])]),
        ),
        (
            "carrier-riff-depth-three",
            with(0, &[vp8l(), chunk(b"RIFF", &webp_carriers::riff_nested(3))]),
        ),
        (
            "carrier-riff-short-size",
            with(
                0,
                &[
                    raw_chunk(b"RIFF", 6, &webp_carriers::riff_nested(1)),
                    vp8l(),
                ],
            ),
        ),
        ("carrier-junk-text", with(0, &[vp8l(), junk_text.clone()])),
        (
            "carrier-junk-not-text",
            with(0, &[vp8l(), junk_zero, chunk(b"JUNK", b"")]),
        ),
        ("carrier-junq", with(0, &[vp8l(), row(b"JUNQ")])),
        (
            "carrier-xml",
            with(
                0,
                &[
                    vp8l(),
                    row(b"SEAL"),
                    row(b"_PMX"),
                    row(b"aXML"),
                    row(b"iXML"),
                ],
            ),
        ),
        (
            "carrier-audio",
            with(
                0,
                &[
                    vp8l(),
                    row(b"afsp"),
                    row(b"bext"),
                    row(b"guan"),
                    row(b"list"),
                    row(b"labl"),
                    row(b"note"),
                    row(b"ltxt"),
                    row(b"olym"),
                ],
            ),
        ),
        (
            "carrier-id3",
            with(0, &[vp8l(), row(b"ID3 "), row(b"id3 ")]),
        ),
        (
            "carrier-gps",
            with(0, &[vp8l(), row(b"gps0"), row(b"SGLT"), row(b"SLLT")]),
        ),
        ("c2pa", with(0, &[vp8l(), row(b"C2PA")])),
        (
            "other-chunks",
            with(
                0,
                &[
                    vp8l(),
                    row(b"CSET"),
                    row(b"acid"),
                    row(b"ds64"),
                    row(b"fact"),
                    row(b"fmt "),
                    row(b"inst"),
                    row(b"smpl"),
                    row(b"cue "),
                    row(b"plst"),
                    row(b"gsen"),
                ],
            ),
        ),
        (
            "not-metadata",
            with(
                0,
                &[
                    vp8l(),
                    chunk(b"PAD ", b"pad"),
                    chunk(b"strd", b"strd"),
                    chunk(b"IART", b"Jane Doe\0"),
                    chunk(b"ICMT", b"comment\0"),
                    chunk(b"junk", b"Jane Doe"),
                    chunk(b"axml", b"<x/>"),
                ],
            ),
        ),
        (
            "wrong-case-kept",
            with(
                0,
                &[
                    vp8l(),
                    chunk(b"exif", &gps),
                    chunk(b"Exif", &gps),
                    chunk(b"xmp ", b"<x/>"),
                    chunk(b"iccp", b"icc"),
                    chunk(b"idit", b"Jane"),
                    chunk(b"Idit", b"Jane"),
                    chunk(b"c2pa", b"x"),
                    chunk(b"Cset", &[0u8; 8]),
                ],
            ),
        ),
        (
            "case-spellings-kept",
            riff(&[vec![vp8l()], spelled].concat()),
        ),
        // Positions.
        (
            "carrier-before-image",
            with(0, &[row(b"LIST"), row(b"IDIT"), vp8l()]),
        ),
        (
            "carrier-beyond-declared",
            beyond(&[vp8x(0, 8, 8), vp8l()], &[row(b"LIST"), row(b"C2PA")]),
        ),
        (
            "carrier-after-null-chunk",
            with(
                0,
                &[
                    vp8l(),
                    raw_chunk(b"\0\0\0\0", 0, b""),
                    row(b"LIST"),
                    chunk(b"XMP ", b"<x/>"),
                ],
            ),
        ),
        (
            "empty-chunks",
            with(
                all,
                &[
                    chunk(b"ICCP", b""),
                    vp8l(),
                    chunk(b"EXIF", b""),
                    chunk(b"XMP ", b""),
                    chunk(b"LIST", b""),
                    chunk(b"IDIT", b""),
                    chunk(b"C2PA", b""),
                    chunk(b"CSET", b""),
                ],
            ),
        ),
        // The RIFF size.
        (
            "size-too-small",
            riff_with_size(
                4,
                &[
                    vp8x(FLAG_EXIF, 8, 8),
                    vp8l(),
                    exif_chunk(&gps),
                    row(b"LIST"),
                ],
            ),
        ),
        (
            "size-too-large",
            riff_with_size(
                0xFFFF_FFF0,
                &[
                    vp8x(FLAG_EXIF, 8, 8),
                    vp8l(),
                    exif_chunk(&gps),
                    row(b"LIST"),
                ],
            ),
        ),
        (
            "size-zero",
            riff_with_size(0, &[vp8x(FLAG_XMP, 8, 8), xmp.clone(), vp8l()]),
        ),
        // The declared range ends 10 bytes into the `LIST` chunk (offset 44).
        (
            "size-ends-inside-removed-chunk",
            riff_with_size(
                46,
                &[vp8x(FLAG_XMP, 8, 8), vp8l(), row(b"LIST"), xmp.clone()],
            ),
        ),
        (
            "size-odd",
            riff_with_size(7, &[vp8x(FLAG_XMP, 8, 8), xmp.clone(), vp8l()]),
        ),
        // The VP8X flags.
        (
            "flags-unset-with-chunks",
            with(0, &[icc.clone(), vp8l(), exif_chunk(&gps), xmp.clone()]),
        ),
        (
            "flags-set-no-chunks",
            with(all | FLAG_ALPHA, &[vp8l(), row(b"LIST")]),
        ),
        (
            "flags-mixed",
            with(
                all | FLAG_ALPHA,
                &[icc.clone(), vp8l(), exif_chunk(&make), xmp.clone()],
            ),
        ),
        (
            "flags-only-xmp-set",
            with(
                FLAG_XMP,
                &[icc.clone(), vp8l(), exif_chunk(&make), xmp.clone()],
            ),
        ),
        (
            "animated",
            riff(&[
                vp8x(FLAG_ANIM | FLAG_EXIF | FLAG_XMP | FLAG_ALPHA, 4, 4),
                chunk(b"ANIM", &[0, 0, 0, 0, 0, 0]),
                chunk(
                    b"ANMF",
                    &[exif_chunk(&gps), xmp.clone(), row(b"LIST")].concat(),
                ),
                chunk(b"ANMF", &[0u8; 16]),
                exif_chunk(&gps),
                xmp.clone(),
            ]),
        ),
        (
            "vp8x-nine-bytes",
            riff(&[
                chunk(b"VP8X", &[FLAG_EXIF, 0, 0, 0, 0, 0, 0, 0, 0]),
                exif_chunk(&make),
                xmp.clone(),
            ]),
        ),
        (
            "vp8x-after-carrier",
            riff(&[
                row(b"LIST"),
                vp8x(all, 8, 8),
                icc.clone(),
                exif_chunk(&make),
                xmp.clone(),
            ]),
        ),
        (
            "vp8x-twice",
            riff(&[
                vp8x(0, 8, 8),
                vp8x(all, 8, 8),
                icc.clone(),
                exif_chunk(&make),
                xmp.clone(),
            ]),
        ),
        // SPEC-038 fix round: ExifTool prints the flags of every `VP8X` with 4
        // data bytes or more, wherever it lies; the strip clears them all.
        (
            "vp8x-several-flagged",
            riff(&[
                vp8x(all, 8, 8),
                chunk(b"VP8X", &[all, 0, 0, 0, 0, 0, 0, 0]),
                chunk(b"VP8X", &[all, 0, 0, 0]),
                chunk(b"VP8X", &[all, 0, 0]),
                icc.clone(),
                vp8l(),
                exif_chunk(&make),
                xmp.clone(),
                vp8x(all, 8, 8),
            ]),
        ),
        (
            "no-vp8x-with-metadata",
            riff(&[
                vp8l(),
                exif_chunk(&gps),
                xmp.clone(),
                icc.clone(),
                row(b"LIST"),
            ]),
        ),
        // The pad byte and the tail.
        (
            "pad-missing-last",
            riff(&[vp8x(0, 8, 8), vp8l(), chunk_unpadded(b"IDIT", b"abc")]),
        ),
        (
            "pad-missing-middle",
            riff(&[vp8x(0, 8, 8), chunk_unpadded(b"IDIT", b"abc"), vp8l()]),
        ),
        ("trailing-bytes-1", tail(1)),
        ("trailing-bytes-7", tail(7)),
        // Halted walks.
        ("walk-chunk-past-end", past_end),
        ("walk-tail-8-garbage", tail(8)),
        (
            "walk-length-ffffffff",
            beyond(
                &[vp8x(FLAG_EXIF, 8, 8), exif_chunk(&gps)],
                &[raw_chunk(b"LIST", 0xFFFF_FFFF, b"")],
            ),
        ),
        (
            "walk-halted-mid",
            beyond(
                &[vp8x(FLAG_EXIF, 8, 8), exif_chunk(&gps), row(b"LIST")],
                &[raw_chunk(b"C2PA", 100, b"short")],
            ),
        ),
        ("walk-too-many-issues", riff(&many_xmp_nul)),
        ("walk-stub", riff(&[])),
        ("walk-stub-11-bytes", webp_shapes::header(4)[..11].to_vec()),
        // The whole.
        ("every-row", riff(&every_row)),
        ("kitchen-sink", riff(&sink_parts(&gps))),
        ("kitchen-sink-pii", riff(&sink_parts(&pii))),
        (
            "kitchen-sink-everywhere",
            beyond(
                &sink_parts(&gps),
                &[
                    exif_chunk(&pii),
                    xmp.clone(),
                    icc.clone(),
                    row(b"LIST"),
                    row(b"C2PA"),
                    row(b"CSET"),
                ],
            ),
        ),
    ]
}

/// SPEC-038: the seeds of `rewrite_webp`. Byte 0 selects the policy (see
/// `fuzz/shared/rewrite_webp_invariants.rs`): 4 `Everything`, 3 `All`, 0 `Gps`,
/// 1 `GpsAndDevice`, 2 `AllPii`, 8 `Custom(OtherSegment)`, 9 `Custom(Icc)`,
/// 11 `Custom(Gps)` for every shape; three shapes also under the seven other
/// policy bytes and a mask.
fn rewrite_webp_seeds() -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let policies: [(&str, u8); 8] = [
        ("everything", 4),
        ("gps-and-device", 1),
        ("all-pii", 2),
        ("all", 3),
        ("gps", 0),
        ("other-segment", 8),
        ("icc", 9),
        ("gps-only", 11),
    ];
    let shapes = rewrite_webp_shapes();
    for (name, bytes) in &shapes {
        for (label, head) in policies {
            let mut v = vec![head];
            v.extend_from_slice(bytes);
            out.push((format!("{label}-{name}"), v));
        }
    }
    let rest: [(&str, u8); 7] = [
        ("none", 5),
        ("xmp", 10),
        ("jumbf", 12),
        ("freetext", 13),
        ("timestamps", 14),
        ("software", 15),
        ("default", 16),
    ];
    for sink in [
        "kitchen-sink",
        "kitchen-sink-pii",
        "kitchen-sink-everywhere",
    ] {
        let bytes = &shapes.iter().find(|(n, _)| *n == sink).expect("a shape").1;
        for (label, head) in rest {
            let mut v = vec![head];
            v.extend_from_slice(bytes);
            out.push((format!("{label}-{sink}"), v));
        }
        // A mask: bits 2, 3 and 14 of `Category::ALL`.
        let mut v = vec![6, 0x0C, 0x40];
        v.extend_from_slice(bytes);
        out.push((format!("mask-{sink}"), v));
    }
    // Degenerate: a policy byte alone, a mask cut short.
    out.push(("policy-byte-only".to_string(), vec![7]));
    out.push(("mask-cut-short".to_string(), vec![6, 0x40]));
    out
}

/// SPEC-025: the seeds of `exif_block`. Bytes 0 and 1 are the base (`u16`,
/// little-endian), byte 2 the strip policy (SPEC-027: 0 none, 1 to 5 the
/// presets, 6 everything but `Gps`, 7 the empty set), the rest is the source (see
/// `fuzz/shared/exif_block_invariants.rs`). Every shape of the AC10 grid, the
/// DNG and a JPEG's Exif TIFF blob (both byte orders, the refusals too) at bases
/// 8 and 1000; the design sample at a base inside the header (0), an odd base
/// made even (7 reads as 6) and the largest (65534); an empty input, a
/// one-byte one and a two-byte one (the base word alone).
fn exif_block_seeds() -> Vec<(String, Vec<u8>)> {
    let mut shapes = exif_block_shapes::grid();
    for be in [false, true] {
        let tag = if be { "be" } else { "le" };
        shapes.push(exif_block_shapes::Shape {
            name: format!("dng/{tag}"),
            bytes: tiff_shapes::dng(be).bytes,
            expect: exif_block_shapes::Expect::Block,
        });
        shapes.push(exif_block_shapes::Shape {
            name: format!("jpeg-exif-blob/{tag}"),
            bytes: strip_shapes::full_tiff(be),
            expect: exif_block_shapes::Expect::Block,
        });
    }
    // The policy byte is 0 (no policy) for every seed older than SPEC-027.
    let with_policy = |base: u16, policy: u8, src: &[u8]| {
        let mut v = base.to_le_bytes().to_vec();
        v.push(policy);
        v.extend_from_slice(src);
        v
    };
    let with_base = |base: u16, src: &[u8]| with_policy(base, 0, src);
    let order_shapes_again = exif_block_shapes::order_shapes();
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    for s in &shapes {
        for base in [8u16, 1000] {
            out.push((
                format!("{}-b{base}", s.name.replace('/', "-")),
                with_base(base, &s.bytes),
            ));
        }
    }
    let sample = shapes
        .iter()
        .find(|s| s.name == "sample/le")
        .expect("the design sample");
    for base in [0u16, 7, 65534] {
        out.push((
            format!("sample-le-edge-b{base}"),
            with_base(base, &sample.bytes),
        ));
    }
    out.push(("short-empty".to_string(), Vec::new()));
    out.push(("short-one-byte".to_string(), vec![8]));
    // SPEC-052: the first length still too short for the header, the base word
    // with no policy byte.
    out.push(("short-base-word-only".to_string(), vec![8, 0]));

    // SPEC-041: bit 0 of the base word asks for the other byte order. Every
    // cross-order shape (both source orders) at base 8, and a few at base 1000.
    for s in exif_block_shapes::order_shapes() {
        out.push((
            format!("order-{}-b9", s.name.replace('/', "-")),
            with_base(9, &s.bytes),
        ));
    }
    for name in [
        "sample/le",
        "sample/be",
        "every-type/le",
        "every-type/be",
        "cfa-exif-2x2/le",
        "cfa-exif-2x2/be",
    ] {
        let shape = shapes
            .iter()
            .chain(order_shapes_again.iter())
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("no shape {name}"));
        out.push((
            format!("cross-{}-b1001", name.replace('/', "-")),
            with_base(1001, &shape.bytes),
        ));
    }
    for tag in ["le", "be"] {
        let shape = shapes
            .iter()
            .find(|s| s.name == format!("sample/{tag}"))
            .expect("the design sample");
        out.push((format!("sample-{tag}-b9-cross"), with_base(9, &shape.bytes)));
    }

    // SPEC-027: a strip policy. The policy shapes (every category in the three
    // IFDs; an Interop IFD a policy empties) under each of the seven policy
    // bytes 1 to 7 at base 8; a few grid shapes (the design sample, a GPS-only
    // source, an Exif IFD with an empty GPS IFD, the unreadable GPS value that
    // must still refuse) under `Gps`, `AllPii` and `Everything`; and the
    // every-category shape in the other byte order under `AllPii`.
    let policy_shapes = exif_block_shapes::policy_shapes();
    for s in &policy_shapes {
        for policy in 1u8..=7 {
            out.push((
                format!("policy-{}-p{policy}-b8", s.name.replace('/', "-")),
                with_policy(8, policy, &s.bytes),
            ));
        }
    }
    for name in [
        "sample/le",
        "sample/be",
        "gps-only/le",
        "empty-exif-and-gps/le",
        "refuse-unreadable-gps-value/le",
    ] {
        let shape = shapes
            .iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("no shape {name}"));
        for policy in [1u8, 3, 5] {
            out.push((
                format!("policy-{}-p{policy}-b8", name.replace('/', "-")),
                with_policy(8, policy, &shape.bytes),
            ));
        }
    }
    for s in policy_shapes
        .iter()
        .filter(|s| s.name.starts_with("policy/every-category"))
    {
        out.push((
            format!("policy-{}-p3-b9-cross", s.name.replace('/', "-")),
            with_policy(9, 3, &s.bytes),
        ));
    }
    out
}

fn main() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/tiff_ifd");
    fs::create_dir_all(&dir).expect("create seeds dir");

    let le = Writer { big: false };
    let be = Writer { big: true };
    let seeds: Vec<(&str, Vec<u8>)> = vec![
        ("valid-le", valid(&le)),
        ("valid-be", valid(&be)),
        ("subifd", subifd(&le)),
        ("subifd-be", subifd(&be)),
        ("chain", chain(&le)),
        ("chain-be", chain(&be)),
        ("truncated-header", truncated_header(&le)),
        ("ifd0-offset-zero", ifd0_offset_zero(&le)),
        ("entry-count-past-eof", entry_count_past_eof(&le)),
        ("payload-past-eof", payload_past_eof(&le)),
        ("payload-past-eof-be", payload_past_eof(&be)),
        ("count-overflow", count_overflow(&le)),
        ("count-overflow-be", count_overflow(&be)),
        ("next-past-eof", next_past_eof(&le)),
        ("self-cycle", self_cycle(&le)),
        ("two-hop-cycle", two_hop_cycle(&le)),
        ("deep-nesting", deep_nesting(&le)),
        ("corrupt-subifd", corrupt_subifd(&le)),
        ("malformed-subifds-tag", malformed_subifds_tag(&le)),
        ("depth-limit-exact", depth_limit_exact(&le)),
        ("exif-gps-interop", exif_gps_interop(&le)),
        ("gps-past-eof-exif-ok", gps_past_eof_exif_ok(&le)),
        ("exif-points-at-ifd0", exif_points_at_ifd0(&le)),
        ("pointer-bad-count", pointer_bad_count(&le)),
        ("subifds-count-over-cap", subifds_count_over_cap(&le)),
        ("leaf-next-word", leaf_next_word(&le)),
        ("ascii-shapes", ascii_shapes(&le)),
        ("signed-and-float", signed_and_float(&le)),
        ("ascii-count-past-eof", ascii_count_past_eof(&le)),
        ("entry-budget-exact", budget_pair(2)),
        ("entry-budget-over", budget_pair(3)),
        ("overlapping-subifds", overlapping_subifds(40)),
        // SPEC-066: the IFD's table ends at the data end (0 and 2 bytes are
        // read and flagged, 3 fail like before).
        ("next-word-missing", cut_next_word(ifd0_inline_only(&le), 0)),
        (
            "next-word-two-bytes",
            cut_next_word(ifd0_inline_only(&be), 2),
        ),
        (
            "exif-ifd-next-word-missing",
            cut_next_word(exif_ifd_last(&le), 0),
        ),
        (
            "next-word-three-bytes",
            cut_next_word(ifd0_inline_only(&le), 3),
        ),
    ];
    for (name, bytes) in &seeds {
        fs::write(dir.join(name), bytes).expect("write seed");
    }
    println!("wrote {} seeds to {}", seeds.len(), dir.display());

    let jdir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/jpeg_segments");
    fs::create_dir_all(&jdir).expect("create seeds dir");
    let jseeds = jpeg_seeds();
    for (name, bytes) in &jseeds {
        fs::write(jdir.join(name), bytes).expect("write seed");
    }
    println!("wrote {} seeds to {}", jseeds.len(), jdir.display());

    // SPEC-028: the PNG chunk walker seeds, the same builders as the tests.
    let pdir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/png_chunks");
    fs::create_dir_all(&pdir).expect("create seeds dir");
    let pseeds = png_shapes::seeds();
    for (name, bytes) in &pseeds {
        fs::write(pdir.join(name), bytes).expect("write seed");
    }
    println!("wrote {} seeds to {}", pseeds.len(), pdir.display());

    // SPEC-030: the WebP RIFF walker seeds, the same builders as the tests.
    let wpdir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/webp_riff");
    fs::create_dir_all(&wpdir).expect("create seeds dir");
    let wpseeds = webp_shapes::seeds();
    for (name, bytes) in &wpseeds {
        fs::write(wpdir.join(name), bytes).expect("write seed");
    }
    println!("wrote {} seeds to {}", wpseeds.len(), wpdir.display());

    // SPEC-060: the HEIC box walker seeds, the same builders as the tests. From
    // SPEC-063 they are also copied into the `audit` corpus (under `heic-`);
    // the inventory and budget records skip those names.
    let hdir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/heic_boxes");
    fs::create_dir_all(&hdir).expect("create seeds dir");
    // SPEC-061: the item and metadata shapes join them (`item-*`).
    let mut hseeds: Vec<(String, Vec<u8>)> = heic_shapes::seeds()
        .into_iter()
        .map(|(n, b)| (n.to_string(), b))
        .collect();
    hseeds.extend(heic_item_shapes::seeds());
    // SPEC-069: after the item seeds, so no other seed's name or place moves.
    hseeds.extend(c2pa_shapes::heic_seeds());
    // SPEC-070: after SPEC-069's, for the same reason.
    hseeds.extend(heic_udta_shapes::heic_seeds());
    for (name, bytes) in &hseeds {
        fs::write(hdir.join(name), bytes).expect("write seed");
    }
    println!("wrote {} seeds to {}", hseeds.len(), hdir.display());

    let adir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/audit");
    fs::create_dir_all(&adir).expect("create seeds dir");
    let aseeds = audit_seeds(&seeds, &jseeds, &pseeds, &wpseeds, &hseeds);
    for (name, bytes) in &aseeds {
        fs::write(adir.join(name), bytes).expect("write seed");
    }
    println!("wrote {} seeds to {}", aseeds.len(), adir.display());

    let rdir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/audit_render");
    fs::create_dir_all(&rdir).expect("create seeds dir");
    let rseeds = render_seeds(&hseeds);
    for (name, bytes) in &rseeds {
        fs::write(rdir.join(name), bytes).expect("write seed");
    }
    println!("wrote {} seeds to {}", rseeds.len(), rdir.display());

    // SPEC-019: the shape seeds, one file each, in both JPEG-reading targets.
    for target in ["jpeg_segments", "audit"] {
        let sdir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("fuzz/seeds")
            .join(target);
        for (name, bytes) in real_shapes::fixtures() {
            fs::write(sdir.join(format!("shape-{name}")), bytes).expect("write seed");
        }
    }
    println!(
        "wrote {} shape seeds to jpeg_segments and audit",
        real_shapes::fixtures().len()
    );

    // SPEC-020: the `rewrite_jpeg` seeds, a policy byte then a JPEG.
    let wdir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/rewrite_jpeg");
    fs::create_dir_all(&wdir).expect("create seeds dir");
    let wseeds = rewrite_seeds();
    for (name, bytes) in &wseeds {
        fs::write(wdir.join(name), bytes).expect("write seed");
    }
    println!("wrote {} seeds to {}", wseeds.len(), wdir.display());

    let tdir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/rewrite_tiff");
    fs::create_dir_all(&tdir).expect("create seeds dir");
    let tseeds = rewrite_tiff_seeds();
    for (name, bytes) in &tseeds {
        fs::write(tdir.join(name), bytes).expect("write seed");
    }
    println!("wrote {} seeds to {}", tseeds.len(), tdir.display());

    let ndir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/rewrite_png");
    fs::create_dir_all(&ndir).expect("create seeds dir");
    let nseeds = rewrite_png_seeds();
    for (name, bytes) in &nseeds {
        fs::write(ndir.join(name), bytes).expect("write seed");
    }
    println!("wrote {} seeds to {}", nseeds.len(), ndir.display());

    let mdir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/rewrite_webp");
    fs::create_dir_all(&mdir).expect("create seeds dir");
    let mseeds = rewrite_webp_seeds();
    for (name, bytes) in &mseeds {
        fs::write(mdir.join(name), bytes).expect("write seed");
    }
    println!("wrote {} seeds to {}", mseeds.len(), mdir.display());

    let bdir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/exif_block");
    fs::create_dir_all(&bdir).expect("create seeds dir");
    let bseeds = exif_block_seeds();
    for (name, bytes) in &bseeds {
        fs::write(bdir.join(name), bytes).expect("write seed");
    }
    println!("wrote {} seeds to {}", bseeds.len(), bdir.display());

    let cdir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/cli_args");
    fs::create_dir_all(&cdir).expect("create seeds dir");
    let cseeds = cli_seeds();
    for (name, bytes) in &cseeds {
        fs::write(cdir.join(name), bytes).expect("write seed");
    }
    println!("wrote {} seeds to {}", cseeds.len(), cdir.display());
}
