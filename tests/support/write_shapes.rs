//! The 139 JPEG, TIFF and DNG fixtures of the write differential (SPEC-092),
//! gathered from the builders the other tests already use. The order and the
//! names are stable: the committed records are keyed by name.
//!
//! Test support only; needs `strip_shapes`, `oracle_jpeg`, `exif_records`,
//! `passthrough_shapes`, `tiff_shapes`, `oracle_tiff` and their own modules.

#![allow(dead_code)]

use crate::{
    exif_records, oracle_jpeg, oracle_tiff, passthrough_shapes, strip_shapes, tiff_shapes,
};

pub struct Fixture {
    pub name: String,
    pub ext: &'static str,
    pub bytes: Vec<u8>,
}

fn fx(name: String, ext: &'static str, bytes: Vec<u8>) -> Fixture {
    Fixture { name, ext, bytes }
}

/// `dng` for the shapes `tiff_records` reads as DNG, else `tif`.
fn tiff_shape_ext(name: &str) -> &'static str {
    let dng = ["dng-", "dngidentity-", "stripped-"]
        .iter()
        .any(|p| name.starts_with(p));
    if dng {
        "dng"
    } else {
        "tif"
    }
}

/// The one passthrough fixture of `container`.
fn passthrough(container: &str) -> Fixture {
    let (_, bytes) = passthrough_shapes::fixtures()
        .into_iter()
        .find(|(n, _)| *n == container)
        .expect("a passthrough fixture of that container");
    fx(
        format!("{}pass-{container}", &container[..1]),
        passthrough_shapes::extension(container),
        bytes,
    )
}

pub fn fixtures() -> Vec<Fixture> {
    let mut v = Vec::new();
    for s in strip_shapes::all() {
        v.push(fx(format!("jshape-{}", s.name), "jpg", s.bytes));
    }
    for (name, bytes) in oracle_jpeg::fixtures() {
        v.push(fx(format!("joracle-{name}"), "jpg", bytes));
    }
    for (name, layouts) in exif_records::exif_fixtures() {
        let jpg = exif_records::jpeg_of(&layouts, false);
        v.push(fx(format!("jexif-{name}"), "jpg", jpg.bytes));
    }
    v.push(passthrough("jpeg"));
    for s in tiff_shapes::all() {
        let ext = tiff_shape_ext(&s.name);
        v.push(fx(format!("tshape-{}", s.name), ext, s.bytes));
    }
    for (name, bytes) in oracle_tiff::fixtures() {
        v.push(fx(format!("toracle-{name}"), "tif", bytes));
    }
    for (name, layouts) in exif_records::exif_fixtures() {
        let blob = layouts.into_iter().next().expect("a blob").bytes;
        v.push(fx(format!("texif-{name}"), "tif", blob));
    }
    v.push(passthrough("tiff"));
    for be in [false, true] {
        for s in [tiff_shapes::page_and_jpeg(be), tiff_shapes::jumbf(be)] {
            v.push(fx(format!("textra-{}", s.name), "tif", s.bytes));
        }
    }
    v
}
