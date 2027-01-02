//! The 18 fixtures of the oracle matrix (SPEC-093): six containers by three
//! conditions, all carrying one little-endian Exif block.
//!
//! Shared by `tests/oracle_matrix.rs` and `examples/oracle_record.rs`. Needs the
//! modules `oracle_tiff`, `oracle_jpeg`, `oracle_png`, `oracle_webp`,
//! `heic_item_shapes` (and `heic_shapes`), `c2pa_shapes`, `exif_layout` and
//! `strip_shapes`.

#![allow(dead_code)]

use crate::oracle_jpeg as j;
use crate::oracle_png as p;
use crate::oracle_tiff as t;
use crate::oracle_webp as w;
use crate::{c2pa_shapes, exif_layout, heic_item_shapes as h, strip_shapes};

pub const CONTAINERS: [&str; 6] = ["jpeg", "tiff", "dng", "png", "webp", "heic"];
pub const CONDITIONS: [&str; 3] = ["icc", "c2pa", "thumb"];

/// The image strip of the TIFF and DNG fixtures: 2x2, 8-bit.
pub const STRIP_BYTES: [u8; 4] = [1, 2, 3, 4];

pub struct MatrixFixture {
    /// `<container>-<condition>`, also the record's file name.
    pub name: String,
    pub container: &'static str,
    pub condition: &'static str,
    pub ext: &'static str,
    pub bytes: Vec<u8>,
}

pub fn extension(container: &str) -> &'static str {
    match container {
        "jpeg" => "jpg",
        "tiff" => "tif",
        "dng" => "dng",
        "png" => "png",
        "webp" => "webp",
        "heic" => "heic",
        other => panic!("no container {other}"),
    }
}

/// TIFF and DNG: the Exif block is the file, and holds the image and the
/// condition itself.
pub fn is_tiff_file(container: &str) -> bool {
    container == "tiff" || container == "dng"
}

/// The Exif block. With `page` it is a whole TIFF file: a one-strip image in
/// IFD0, and `icc` and `c2pa` as IFD0 tags.
fn exif_block(condition: &str, page: bool, dng: bool) -> Vec<u8> {
    // ExifTool 13.55 skips the second of `eXIf` and `caBX` when their
    // directories start at the same internal address, so an embedded block of a
    // `c2pa` fixture has its IFD0 at 14, after an empty, unreferenced IFD at 8.
    let shift = usize::from(!page && condition == "c2pa");
    let thumbnail = exif_layout::thumb_jpeg();
    // `tail` is where the block ends: the strip, then the thumbnail.
    let block = |tail: u32| {
        // IFD entries in ascending tag order, as TIFF requires.
        let mut ifd0 = Vec::new();
        if page {
            ifd0.extend([
                t::long(false, t::T_IMAGE_WIDTH, 2),
                t::long(false, t::T_IMAGE_LENGTH, 2),
                t::short(false, 258, 8),
                t::short(false, 259, 1),
                t::short(false, 262, 1),
            ]);
        }
        ifd0.push(t::ascii(t::T_MAKE, b"MxMake\0"));
        ifd0.push(t::ascii(t::T_MODEL, b"MxModel\0"));
        if page {
            ifd0.push(t::long(false, 273, tail));
        }
        ifd0.push(t::short(false, t::T_ORIENTATION, 6));
        if page {
            ifd0.extend([
                t::short(false, 277, 1),
                t::long(false, 278, 2),
                t::long(false, 279, STRIP_BYTES.len() as u32),
            ]);
        }
        ifd0.extend([
            t::ascii(t::T_SOFTWARE, b"MxSoft\0"),
            t::ascii(t::T_DATE_TIME, b"2024:05:06 07:08:09\0"),
            t::ascii(t::T_ARTIST, b"MxArtist\0"),
            t::ascii(t::T_COPYRIGHT, b"MxRights\0"),
            t::ptr(t::T_EXIF_IFD, 1 + shift),
        ]);
        if page && condition == "icc" {
            ifd0.push(t::undef(0x8773, &p::icc_profile()));
        }
        ifd0.push(t::ptr(t::T_GPS_IFD, 2 + shift));
        if dng {
            // DNGVersion 1.4.0.0; its type is set to BYTE below.
            ifd0.push(t::undef(0xC612, &[1, 4, 0, 0]));
        }
        if page && condition == "c2pa" {
            ifd0.push(t::undef(0xCD41, &c2pa_shapes::store()));
        }
        let exif = vec![
            t::short(false, t::T_ISO, 200),
            t::ascii(t::T_DATE_TIME_ORIGINAL, b"2024:05:06 07:08:08\0"),
            t::ascii(0xA431, b"MxSerial\0"),
        ];
        let gps = vec![
            t::ascii(t::T_GPS_LAT_REF, b"N\0"),
            // 10 degrees, 30 minutes, 36 seconds. The terms are large so that
            // no 4 bytes of the value look like anything else in a file.
            t::rational(
                false,
                t::T_GPS_LAT,
                &[
                    (109_905_330, 10_990_533),
                    (310_086_810, 10_336_227),
                    (476_188_164, 13_227_449),
                ],
            ),
        ];
        let first = if condition == "thumb" {
            t::ifd_next(ifd0, 3 + shift)
        } else {
            t::ifd(ifd0)
        };
        let mut ifds = vec![first, t::ifd(exif), t::ifd(gps)];
        if condition == "thumb" {
            let at = tail + if page { STRIP_BYTES.len() as u32 } else { 0 };
            ifds.push(t::ifd(vec![
                t::short(false, 259, 6),
                t::long(false, 0x0201, at),
                t::long(false, 0x0202, thumbnail.len() as u32),
            ]));
        }
        if shift == 1 {
            ifds.insert(0, t::ifd(vec![]));
        }
        let mut bytes = t::assemble(false, &ifds);
        if shift == 1 {
            bytes[4] = 14;
        }
        bytes
    };
    let end = block(0).len() as u32;
    let mut bytes = block(end);
    if page {
        bytes.extend(STRIP_BYTES);
    }
    if condition == "thumb" {
        bytes.extend(&thumbnail);
    }
    if dng {
        // The entry `12 C6 07 00` (tag, UNDEFINED) becomes BYTE.
        let entry = [0x12, 0xC6, 7, 0];
        let at = bytes
            .windows(4)
            .position(|x| x == entry)
            .expect("the DNGVersion entry");
        bytes[at + 2] = 1;
    }
    bytes
}

pub fn build(container: &str, condition: &str) -> Vec<u8> {
    let icc = p::icc_profile();
    let exif = exif_block(condition, is_tiff_file(container), container == "dng");
    match container {
        "tiff" | "dng" => exif,
        "jpeg" => {
            let mut segments = vec![j::exif_app1(&exif)];
            if condition == "icc" {
                let payload = [&b"ICC_PROFILE\0"[..], &[1, 1], &icc].concat();
                segments.push(j::seg(0xE2, &payload));
            }
            if condition == "c2pa" {
                segments.push(c2pa_shapes::app11(1, 1, &c2pa_shapes::store()));
            }
            // The tables and the frame header a strip must keep.
            segments.extend([
                strip_shapes::dqt(),
                strip_shapes::sof0(),
                strip_shapes::dht(),
            ]);
            j::clean_for_tests(&segments)
        }
        "png" => {
            let mut chunks = Vec::new();
            if condition == "icc" {
                chunks.push(p::iccp(b"icc", &icc));
            }
            chunks.push(p::exif_chunk(&exif));
            if condition == "c2pa" {
                chunks.push(p::chunk(b"caBX", &c2pa_shapes::store()));
            }
            p::png(&chunks, &[], &[])
        }
        "webp" => {
            let flags = 0x08 | if condition == "icc" { 0x20 } else { 0 };
            let mut chunks = vec![w::vp8x(flags)];
            if condition == "icc" {
                chunks.push(w::chunk(b"ICCP", &icc));
            }
            chunks.push(w::vp8l());
            chunks.push(w::chunk(b"EXIF", &exif));
            if condition == "c2pa" {
                chunks.push(w::chunk(b"C2PA", &c2pa_shapes::store()));
            }
            w::riff(&chunks)
        }
        "heic" => {
            let mut spec = h::Spec::new();
            spec.item(h::Info::exif(2), h::exif_item(0, &[], &exif));
            if condition == "icc" {
                spec.m().colrs = vec![h::colr(b"prof", &icc)];
            }
            let mut bytes = spec.build().bytes;
            if condition == "c2pa" {
                bytes.extend(c2pa_shapes::c2pa_uuid(&c2pa_shapes::store()));
            }
            bytes
        }
        other => panic!("no container {other}"),
    }
}

/// The 18 fixtures, containers then conditions.
pub fn fixtures() -> Vec<MatrixFixture> {
    let mut out = Vec::new();
    for container in CONTAINERS {
        for condition in CONDITIONS {
            out.push(MatrixFixture {
                name: format!("{container}-{condition}"),
                container,
                condition,
                ext: extension(container),
                bytes: build(container, condition),
            });
        }
    }
    out
}
