//! SPEC-059, DEC-006 amendment of 2026-12-08: how the audit names a JUMBF box
//! (`c2pa` or `jumbf`), judged against ExifTool.
//!
//! Twenty-three fixtures built in code (the spec's fifteen, then eight split-store
//! shapes added at the SPEC-059 verify rounds), each a JUMBF box of one measured shape
//! in a JPEG, a PNG or a WebP; then thirty-two HEIC fixtures (SPEC-069, DEC-026
//! amendment of 2026-12-18), each a `sips` file with one C2PA `uuid` box of one measured
//! shape added. A hand-typed expectation table ([`FIXTURES`]), ExifTool's
//! first `JUMDType` per fixture ([`Reading`], class [`Class`]), a judge
//! ([`judge`], the checks J1 to J7) and the record format that
//! `examples/oracle_record.rs` writes and `tests/c2pa_oracle.rs` replays.
//!
//! Shared by `tests/c2pa_oracle.rs` and `examples/oracle_record.rs`. ExifTool is
//! run, never read or linked, and never given `-m` (DEC-023).

#![allow(dead_code)]

use crate::oracle_jpeg as j;
use crate::oracle_png as p;
use crate::oracle_webp as w;
use crate::tools;

/// The C2PA manifest-store type UUID, typed again from the C2PA specification
/// (`63327061-0011-0010-8000-00AA00389B71`).
pub const C2PA_UUID: [u8; 16] = [
    0x63, 0x32, 0x70, 0x61, 0x00, 0x11, 0x00, 0x10, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71,
];
/// The C2PA manifest's type UUID (`c2ma`).
pub const C2MA_UUID: [u8; 16] = [
    0x63, 0x32, 0x6D, 0x61, 0x00, 0x11, 0x00, 0x10, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71,
];
/// The C2PA BMFF `uuid` box's user type (`D8FEC3D6-1B0E-483C-9297-5828877EC481`),
/// typed again from the C2PA specification (SPEC-069).
pub const C2PA_BMFF_UUID: [u8; 16] = [
    0xD8, 0xFE, 0xC3, 0xD6, 0x1B, 0x0E, 0x48, 0x3C, 0x92, 0x97, 0x58, 0x28, 0x87, 0x7E, 0xC4, 0x81,
];
/// The `json` content type's UUID (`json` plus the ISO 19566-5 suffix).
pub const JSON_UUID: [u8; 16] = [
    0x6A, 0x73, 0x6F, 0x6E, 0x00, 0x11, 0x00, 0x10, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71,
];

// ── the boxes ───────────────────────────────────────────────────────────────

/// One box: `LBox` (counting its own header), `TBox`, the payload.
pub fn bx(tbox: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut v = u32::try_from(payload.len() + 8)
        .expect("short")
        .to_be_bytes()
        .to_vec();
    v.extend_from_slice(tbox);
    v.extend_from_slice(payload);
    v
}

/// A `jumd`: the 16-byte type, the toggles byte (3: requestable, labelled) and
/// a NUL-terminated label.
pub fn jumd(uuid: &[u8; 16], label: &str) -> Vec<u8> {
    let mut p = uuid.to_vec();
    p.push(3);
    p.extend_from_slice(label.as_bytes());
    p.push(0);
    bx(b"jumd", &p)
}

/// The manifest: a `jumb` of type `c2ma` holding a `json` box.
fn manifest() -> Vec<u8> {
    bx(
        b"jumb",
        &[jumd(&C2MA_UUID, "c2pa.manifest"), bx(b"json", b"{}")].concat(),
    )
}

/// A C2PA store: a `jumb` whose first child is the `jumd` of `uuid` and `label`,
/// then a manifest `jumb`.
fn store_of(uuid: &[u8; 16], label: &str) -> Vec<u8> {
    bx(b"jumb", &[jumd(uuid, label), manifest()].concat())
}

/// The C2PA store of the measured shape: UUID `c2pa`, label `c2pa`.
pub fn store() -> Vec<u8> {
    store_of(&C2PA_UUID, "c2pa")
}

/// A `jumb` with a `json`-type description box, which is not a C2PA store.
pub fn other() -> Vec<u8> {
    store_of(&JSON_UUID, "json")
}

// ── the containers ──────────────────────────────────────────────────────────

/// An APP11 `JP` segment: `En`, `Z`, then `data`.
pub fn app11(en: u16, z: u32, data: &[u8]) -> Vec<u8> {
    let mut p = b"JP".to_vec();
    p.extend_from_slice(&en.to_be_bytes());
    p.extend_from_slice(&z.to_be_bytes());
    p.extend_from_slice(data);
    j::seg(0xEB, &p)
}

/// A box split over two APP11 segments (`En` 1, `Z` 1 and 2). Each repeats the
/// box's `LBox` and `TBox` (JPEG XT) and carries a part of the payload.
fn split(whole: &[u8]) -> Vec<Vec<u8>> {
    let (head, payload) = whole.split_at(8);
    let cut = payload.len() / 2;
    let (a, b) = payload.split_at(cut);
    vec![
        app11(1, 1, &[head, a].concat()),
        app11(1, 2, &[head, b].concat()),
    ]
}

/// The box cut into a `Z` = 1 part (`cut` bytes of it) and the rest, which a
/// continuation carries behind a repeat of the box's `LBox` and `TBox`.
fn parts(whole: &[u8], cut: usize) -> (Vec<u8>, Vec<u8>) {
    let (first, rest) = whole.split_at(cut);
    (first.to_vec(), [&whole[..8], rest].concat())
}

/// The box in three `Z` parts, each continuation repeating the header.
fn three_parts(whole: &[u8]) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let head = &whole[..8];
    (
        whole[..20].to_vec(),
        [head, &whole[20..50]].concat(),
        [head, &whole[50..]].concat(),
    )
}

fn jpeg(segs: &[Vec<u8>]) -> Vec<u8> {
    j::clean_for_tests(segs)
}

fn png(data: &[u8]) -> Vec<u8> {
    p::png(&[p::chunk(b"caBX", data)], &[], &[])
}

fn webp(data: &[u8]) -> Vec<u8> {
    w::riff(&[w::vp8x(0), w::vp8(), w::chunk(b"C2PA", data)])
}

/// A real `heic`-brand file from `sips`: `ftyp`, `meta`, then an `mdat` that ends
/// the file (SPEC-069's base for every HEIC fixture).
const SIPS_BARE: &[u8] = include_bytes!("../fixtures/heic/sips-bare.heic");

/// A top-level C2PA `uuid` box: the user type `user`, 4 bytes of version and
/// flags, the purpose bytes, the offset bytes, then `jumbf`.
fn c2pa_uuid_with(
    user: &[u8; 16],
    vf: &[u8],
    purpose: &[u8],
    offset: &[u8],
    jumbf: &[u8],
) -> Vec<u8> {
    bx(b"uuid", &[&user[..], vf, purpose, offset, jumbf].concat())
}

/// The box of the measured shape: version/flags zero, purpose `manifest` and its
/// NUL, offset 0, then `jumbf`.
pub fn c2pa_uuid(jumbf: &[u8]) -> Vec<u8> {
    c2pa_uuid_with(&C2PA_BMFF_UUID, &[0; 4], b"manifest\0", &[0; 8], jumbf)
}

/// As [`c2pa_uuid`], with `purpose` (its NUL included) in place of `manifest\0`.
fn c2pa_uuid_purpose(purpose: &[u8]) -> Vec<u8> {
    c2pa_uuid_with(&C2PA_BMFF_UUID, &[0; 4], purpose, &[0; 8], &store())
}

/// A `uuid` box of the C2PA user type and a raw `payload` after it.
fn c2pa_uuid_raw(payload: &[u8]) -> Vec<u8> {
    bx(b"uuid", &[&C2PA_BMFF_UUID[..], payload].concat())
}

/// `sips-bare` with `extra` appended after its last box.
fn heic_after(extra: &[u8]) -> Vec<u8> {
    [SIPS_BARE, extra].concat()
}

/// The length of a box at `at` in `SIPS_BARE`.
fn sips_box_len(at: usize) -> usize {
    let head = SIPS_BARE.get(at..at + 4).expect("a box header");
    u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize
}

/// `sips-bare` with `extra` between its `ftyp` and its `meta`.
fn heic_before_meta(extra: &[u8]) -> Vec<u8> {
    let ftyp = sips_box_len(0);
    [&SIPS_BARE[..ftyp], extra, &SIPS_BARE[ftyp..]].concat()
}

/// `sips-bare` with `extra` as the last child of its `meta`, whose size grows.
fn heic_in_meta(extra: &[u8]) -> Vec<u8> {
    let ftyp = sips_box_len(0);
    let meta = sips_box_len(ftyp);
    let grown = u32::try_from(meta + extra.len()).expect("short");
    [
        &SIPS_BARE[..ftyp],
        &grown.to_be_bytes()[..],
        &SIPS_BARE[ftyp + 4..ftyp + meta],
        extra,
        &SIPS_BARE[ftyp + meta..],
    ]
    .concat()
}

// ── the expectations ────────────────────────────────────────────────────────

/// ExifTool's first `JUMDType`, as a class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// `(c2pa)-...`
    C2pa,
    /// Any other `JUMDType`.
    Other,
    /// No `JUMDType` line (the box was unreadable; warnings only).
    None,
}

impl Class {
    pub fn name(self) -> &'static str {
        match self {
            Class::C2pa => "c2pa",
            Class::Other => "other",
            Class::None => "none",
        }
    }
}

/// How the audit's name and ExifTool's class relate for a fixture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    /// `ours[0] == c2pa` exactly when ExifTool's class is `c2pa` (J3).
    Agree,
    /// A recorded difference: ours is `jumbf`, ExifTool's class is `c2pa` (J4).
    Difference,
    /// A box ExifTool does not read and we do not locate (SPEC-069): ours names
    /// no `c2pa` or `jumbf` region, ExifTool shows no `JUMDType` and no JUMBF
    /// warning, and `control`'s section of the same record reads as `c2pa`, so
    /// the empty reading means "this shape is not read", not "ExifTool read
    /// nothing from this file" (J6).
    Unread { control: &'static str },
    /// A box we locate and ExifTool does not read: ours starts with `jumbf` and
    /// ExifTool shows no `JUMDType` (J7).
    OursOnly,
}

/// One row of the table, typed by hand from SPEC-059.
pub struct Row {
    pub name: &'static str,
    /// The file extension ExifTool needs.
    pub ext: &'static str,
    /// The audit's region names, in order.
    pub ours: &'static [&'static str],
    pub exiftool: Class,
    pub relation: Relation,
}

const fn row(
    name: &'static str,
    ext: &'static str,
    ours: &'static [&'static str],
    exiftool: Class,
    relation: Relation,
) -> Row {
    Row {
        name,
        ext,
        ours,
        exiftool,
        relation,
    }
}

use Class::{C2pa, Other};
use Relation::{Agree, Difference, OursOnly, Unread};

/// The fixtures, in record order (SPEC-059's table; the last eight are the split
/// shapes of the verify rounds, DEC-006 amendment rules 2 and 4).
pub const FIXTURES: [Row; 55] = [
    row("jpeg-c2pa", "jpg", &["c2pa"], C2pa, Agree),
    row("jpeg-other", "jpg", &["jumbf"], Other, Agree),
    row("jpeg-uuid-only", "jpg", &["c2pa"], C2pa, Agree),
    row("jpeg-label-only", "jpg", &["jumbf"], Other, Agree),
    row("jpeg-split", "jpg", &["c2pa", "c2pa"], C2pa, Agree),
    row("jpeg-split-other", "jpg", &["jumbf", "jumbf"], Other, Agree),
    row("jpeg-two-stores", "jpg", &["c2pa", "jumbf"], C2pa, Agree),
    row("jpeg-short-jumd", "jpg", &["jumbf"], Class::None, Agree),
    row("jpeg-lbox0", "jpg", &["jumbf"], Class::None, Agree),
    row("jpeg-not-first", "jpg", &["jumbf"], C2pa, Difference),
    row("jpeg-nested", "jpg", &["jumbf"], C2pa, Difference),
    row("png-c2pa", "png", &["c2pa"], C2pa, Agree),
    row("png-other", "png", &["jumbf"], Other, Agree),
    row("webp-c2pa", "webp", &["c2pa"], C2pa, Agree),
    row("webp-other", "webp", &["jumbf"], Other, Agree),
    // A `Z` gap (1, 3): the run ends at the gap, the box is cut short.
    row(
        "jpeg-split-gap",
        "jpg",
        &["jumbf", "jumbf"],
        Class::None,
        Agree,
    ),
    // Two `Z` = 1 boxes of one `En`: the C2PA store, then a split `json` box.
    row(
        "jpeg-two-first-parts",
        "jpg",
        &["c2pa", "jumbf", "jumbf"],
        C2pa,
        Agree,
    ),
    // `Z` = 2 before `Z` = 1: ours does not join them; ExifTool does.
    row(
        "jpeg-split-out-of-order",
        "jpg",
        &["jumbf", "jumbf"],
        C2pa,
        Difference,
    ),
    // A continuation that does not repeat the header.
    row(
        "jpeg-split-no-header",
        "jpg",
        &["jumbf", "jumbf"],
        Class::None,
        Agree,
    ),
    // The same `Z` = 2 twice: the run ends at the duplicate.
    row(
        "jpeg-split-duplicate-z",
        "jpg",
        &["c2pa", "c2pa", "jumbf"],
        C2pa,
        Agree,
    ),
    // A box of another `En` between the parts does not end the run.
    row(
        "jpeg-split-other-en-between",
        "jpg",
        &["c2pa", "jumbf", "c2pa"],
        C2pa,
        Agree,
    ),
    // `Z` 1, 2, 2, 3: the duplicate comes before the box is whole. Ours ends
    // the run at it; ExifTool joins the parts (DEC-006 rule 4).
    row(
        "jpeg-split-duplicate-early",
        "jpg",
        &["jumbf", "jumbf", "jumbf", "jumbf"],
        C2pa,
        Difference,
    ),
    // `Z` 1, 3, 2: ours ends the run at the gap; ExifTool joins the parts.
    row(
        "jpeg-split-z-out-of-order",
        "jpg",
        &["jumbf", "jumbf", "jumbf"],
        C2pa,
        Difference,
    ),
    // ── SPEC-069: HEIC, a C2PA `uuid` box (the table's letter in each comment) ──
    // A: top level, purpose `manifest`, offset 0.
    row("heic-c2pa", "heic", &["c2pa"], C2pa, Agree),
    // B: the `json`-type box.
    row("heic-other", "heic", &["jumbf"], Other, Agree),
    // H: between `ftyp` and `meta`.
    row("heic-before-meta", "heic", &["c2pa"], C2pa, Agree),
    // I: two boxes.
    row("heic-two-boxes", "heic", &["c2pa", "c2pa"], C2pa, Agree),
    // J: version/flags `01 00 00 00`, which are not checked.
    row("heic-version-flags", "heic", &["c2pa"], C2pa, Agree),
    // S: offset 1234, which is not checked.
    row("heic-offset-nonzero", "heic", &["c2pa"], C2pa, Agree),
    // Y: the `uuid` with a 64-bit `largesize`.
    row("heic-largesize", "heic", &["c2pa"], C2pa, Agree),
    // W: two stores in one box: one region.
    row("heic-two-stores", "heic", &["c2pa"], C2pa, Agree),
    // X: the `json`-type box, then the store, in one box: one region.
    row("heic-other-then-store", "heic", &["jumbf"], Other, Agree),
    // AF: the store, then 2 bytes `FF FF`.
    row("heic-trailing-bytes", "heic", &["c2pa"], C2pa, Agree),
    // E: no 8-byte offset. ExifTool skips 8 bytes of the store and reads its `jumd`.
    row("heic-no-offset", "heic", &["jumbf"], C2pa, Difference),
    // AG: the store's `LBox` is 0 (DEC-006 rule 4: not detected).
    row("heic-lbox0", "heic", &["jumbf"], C2pa, Difference),
    // K: the store cut to 30 bytes.
    row("heic-truncated", "heic", &["jumbf"], Class::None, Agree),
    // P: purpose `manifest` with no NUL (the offset's first byte ends it).
    row(
        "heic-purpose-no-nul",
        "heic",
        &["jumbf"],
        Class::None,
        Agree,
    ),
    // T: 4 zero bytes, then the store: we locate more than ExifTool reads.
    row(
        "heic-gap-before-jumb",
        "heic",
        &["jumbf"],
        Class::None,
        OursOnly,
    ),
    // The rows ExifTool does not read and we do not locate; `heic-c2pa` is the
    // control that shows ExifTool reads the same file with the right purpose.
    // C: purpose `merkle`.
    row("heic-purpose-merkle", "heic", &[], Class::None, UNREAD),
    // L: purpose `update`.
    row("heic-purpose-update", "heic", &[], Class::None, UNREAD),
    // D: purpose `foo`.
    row("heic-purpose-foo", "heic", &[], Class::None, UNREAD),
    // Z: purpose `Manifest`.
    row("heic-purpose-case", "heic", &[], Class::None, UNREAD),
    // R: purpose `manifesto`.
    row("heic-purpose-longer", "heic", &[], Class::None, UNREAD),
    // Q: purpose bytes `manifestX` (the offset's first byte ends them).
    row("heic-purpose-suffix", "heic", &[], Class::None, UNREAD),
    // AB: the payload ends right after `manifest` (no NUL).
    row("heic-purpose-at-end", "heic", &[], Class::None, UNREAD),
    // AA: `manifest\0`, then only 4 bytes.
    row("heic-offset-short", "heic", &[], Class::None, UNREAD),
    // AC: `manifest\0`, the 8-byte offset, and no JUMBF: an empty region, which
    // has no finding.
    row("heic-empty-jumbf", "heic", &[], Class::None, UNREAD),
    // AD: a payload of 2 bytes.
    row("heic-version-flags-short", "heic", &[], Class::None, UNREAD),
    // N: a `uuid` holding only the C2PA user type.
    row("heic-uuid-only", "heic", &[], Class::None, UNREAD),
    // M: as A, with the zero UUID.
    row("heic-wrong-uuid", "heic", &[], Class::None, UNREAD),
    // F: as A, inside a `moov`: our audit counts the `moov/uuid` (SPEC-067).
    row("heic-in-moov", "heic", &["carrier"], Class::None, UNREAD),
    // U: as A, the last child of the top-level `meta`.
    row("heic-in-meta", "heic", &[], Class::None, UNREAD),
    // G: the bare store as a top-level box.
    row("heic-bare-jumb", "heic", &[], Class::None, UNREAD),
    // AI: a payload of exactly 4 bytes (version/flags only).
    row("heic-version-flags-only", "heic", &[], Class::None, UNREAD),
    // AH: a `merkle` box, then an A box. A box that is not located does not end
    // the walk.
    row("heic-merkle-then-manifest", "heic", &["c2pa"], C2pa, Agree),
];

/// The relation of every HEIC row ExifTool does not read.
const UNREAD: Relation = Unread {
    control: "heic-c2pa",
};

/// The row of a fixture name.
pub fn row_of(name: &str) -> Option<&'static Row> {
    FIXTURES.iter().find(|r| r.name == name)
}

/// The fixture's bytes.
pub fn fixture(name: &str) -> Vec<u8> {
    match name {
        "jpeg-c2pa" => jpeg(&[app11(1, 1, &store())]),
        "jpeg-other" => jpeg(&[app11(1, 1, &other())]),
        // The type decides, not the label.
        "jpeg-uuid-only" => jpeg(&[app11(1, 1, &store_of(&C2PA_UUID, "xyz"))]),
        // The label says c2pa, the type is the zero UUID.
        "jpeg-label-only" => jpeg(&[app11(1, 1, &store_of(&[0; 16], "c2pa"))]),
        "jpeg-split" => jpeg(&split(&store())),
        "jpeg-split-other" => jpeg(&split(&other())),
        "jpeg-two-stores" => {
            // `En` 1 is the C2PA store, `En` 2 a `json`-type box.
            jpeg(&[app11(1, 1, &store()), app11(2, 1, &other())])
        }
        // A `jumd` cut to 10 bytes of its UUID.
        "jpeg-short-jumd" => jpeg(&[app11(1, 1, &bx(b"jumb", &bx(b"jumd", &C2PA_UUID[..10])))]),
        // `LBox` 0: "to the end of the data".
        "jpeg-lbox0" => {
            let mut b = store();
            b[..4].copy_from_slice(&0u32.to_be_bytes());
            jpeg(&[app11(1, 1, &b)])
        }
        // The `jumd` follows a `json` child.
        "jpeg-not-first" => jpeg(&[app11(
            1,
            1,
            &bx(
                b"jumb",
                &[bx(b"json", b"{}"), jumd(&C2PA_UUID, "c2pa")].concat(),
            ),
        )]),
        // The store inside another `jumb`, which has no description box.
        "jpeg-nested" => jpeg(&[app11(1, 1, &bx(b"jumb", &store()))]),
        "png-c2pa" => png(&store()),
        "png-other" => png(&other()),
        "webp-c2pa" => webp(&store()),
        "webp-other" => webp(&other()),
        "jpeg-split-gap" => {
            let (a, b) = parts(&store(), 20);
            jpeg(&[app11(1, 1, &a), app11(1, 3, &b)])
        }
        "jpeg-two-first-parts" => {
            // `En` 1: the C2PA store whole, then a split `json` box, so the
            // second `Z` = 1 segment of the `En` comes after a store.
            let (a, b) = parts(&other(), 20);
            jpeg(&[app11(1, 1, &store()), app11(1, 1, &a), app11(1, 2, &b)])
        }
        "jpeg-split-out-of-order" => {
            let (a, b) = parts(&store(), 20);
            jpeg(&[app11(1, 2, &b), app11(1, 1, &a)])
        }
        "jpeg-split-no-header" => {
            let whole = store();
            jpeg(&[app11(1, 1, &whole[..20]), app11(1, 2, &whole[20..])])
        }
        "jpeg-split-duplicate-z" => {
            let (a, b) = parts(&store(), 20);
            jpeg(&[app11(1, 1, &a), app11(1, 2, &b), app11(1, 2, &b)])
        }
        "jpeg-split-other-en-between" => {
            let (a, b) = parts(&store(), 20);
            jpeg(&[app11(1, 1, &a), app11(2, 1, &other()), app11(1, 2, &b)])
        }
        "jpeg-split-duplicate-early" => {
            let (a, b, c) = three_parts(&store());
            jpeg(&[
                app11(1, 1, &a),
                app11(1, 2, &b),
                app11(1, 2, &b),
                app11(1, 3, &c),
            ])
        }
        "jpeg-split-z-out-of-order" => {
            let (a, b, c) = three_parts(&store());
            jpeg(&[app11(1, 1, &a), app11(1, 3, &c), app11(1, 2, &b)])
        }
        // ── SPEC-069: HEIC ──
        "heic-c2pa" => heic_after(&c2pa_uuid(&store())),
        "heic-other" => heic_after(&c2pa_uuid(&other())),
        "heic-before-meta" => heic_before_meta(&c2pa_uuid(&store())),
        "heic-two-boxes" => heic_after(&[c2pa_uuid(&store()), c2pa_uuid(&store())].concat()),
        "heic-version-flags" => heic_after(&c2pa_uuid_with(
            &C2PA_BMFF_UUID,
            &[1, 0, 0, 0],
            b"manifest\0",
            &[0; 8],
            &store(),
        )),
        "heic-offset-nonzero" => heic_after(&c2pa_uuid_with(
            &C2PA_BMFF_UUID,
            &[0; 4],
            b"manifest\0",
            &1234u64.to_be_bytes(),
            &store(),
        )),
        "heic-largesize" => {
            // The 16-byte header (`size` 1, `uuid`, 64-bit `largesize`).
            let payload = [
                &C2PA_BMFF_UUID[..],
                &[0; 4],
                b"manifest\0",
                &[0; 8],
                &store(),
            ]
            .concat();
            let mut b = 1u32.to_be_bytes().to_vec();
            b.extend_from_slice(b"uuid");
            b.extend_from_slice(&((payload.len() + 16) as u64).to_be_bytes());
            b.extend_from_slice(&payload);
            heic_after(&b)
        }
        "heic-two-stores" => heic_after(&c2pa_uuid(&[store(), store()].concat())),
        "heic-other-then-store" => heic_after(&c2pa_uuid(&[other(), store()].concat())),
        "heic-trailing-bytes" => heic_after(&c2pa_uuid(&[store(), vec![0xFF, 0xFF]].concat())),
        "heic-no-offset" => heic_after(&c2pa_uuid_with(
            &C2PA_BMFF_UUID,
            &[0; 4],
            b"manifest\0",
            &[],
            &store(),
        )),
        "heic-lbox0" => {
            let mut b = store();
            b[..4].copy_from_slice(&0u32.to_be_bytes());
            heic_after(&c2pa_uuid(&b))
        }
        "heic-truncated" => heic_after(&c2pa_uuid(&store()[..30])),
        // The purpose has no NUL of its own: the offset's first byte ends it.
        "heic-purpose-no-nul" => heic_after(&c2pa_uuid_purpose(b"manifest")),
        "heic-gap-before-jumb" => heic_after(&c2pa_uuid(&[&[0u8; 4][..], &store()].concat())),
        "heic-purpose-merkle" => heic_after(&c2pa_uuid_purpose(b"merkle\0")),
        "heic-purpose-update" => heic_after(&c2pa_uuid_purpose(b"update\0")),
        "heic-purpose-foo" => heic_after(&c2pa_uuid_purpose(b"foo\0")),
        "heic-purpose-case" => heic_after(&c2pa_uuid_purpose(b"Manifest\0")),
        "heic-purpose-longer" => heic_after(&c2pa_uuid_purpose(b"manifesto\0")),
        "heic-purpose-suffix" => heic_after(&c2pa_uuid_purpose(b"manifestX")),
        "heic-purpose-at-end" => heic_after(&c2pa_uuid_raw(&[&[0u8; 4][..], b"manifest"].concat())),
        "heic-offset-short" => heic_after(&c2pa_uuid_raw(
            &[&[0u8; 4][..], b"manifest\0", &[0; 4]].concat(),
        )),
        "heic-empty-jumbf" => heic_after(&c2pa_uuid(&[])),
        "heic-version-flags-short" => heic_after(&c2pa_uuid_raw(&[0, 0])),
        "heic-uuid-only" => heic_after(&c2pa_uuid_raw(&[])),
        "heic-wrong-uuid" => heic_after(&c2pa_uuid_with(
            &[0; 16],
            &[0; 4],
            b"manifest\0",
            &[0; 8],
            &store(),
        )),
        "heic-in-moov" => heic_after(&bx(b"moov", &c2pa_uuid(&store()))),
        "heic-in-meta" => heic_in_meta(&c2pa_uuid(&store())),
        "heic-bare-jumb" => heic_after(&store()),
        "heic-version-flags-only" => heic_after(&c2pa_uuid_raw(&[0; 4])),
        "heic-merkle-then-manifest" => {
            heic_after(&[c2pa_uuid_purpose(b"merkle\0"), c2pa_uuid(&store())].concat())
        }
        _ => panic!("no C2PA fixture named {name}"),
    }
}

/// Every fixture, `(name, bytes)`, in [`FIXTURES`] order.
pub fn fixtures() -> Vec<(&'static str, Vec<u8>)> {
    FIXTURES.iter().map(|r| (r.name, fixture(r.name))).collect()
}

/// The `fuzz/seeds/heic_boxes` seeds of SPEC-069, `(seed name, fixture name)`:
/// the C2PA box with the `manifest` purpose and a store, with a `json`-type box,
/// and with the `merkle` purpose, which is not located. The writer
/// (`examples/fuzz_seeds.rs`) writes them byte for byte as the fixtures.
pub const HEIC_SEEDS: [(&str, &str); 3] = [
    ("c2pa-manifest", "heic-c2pa"),
    ("c2pa-other", "heic-other"),
    ("c2pa-merkle", "heic-purpose-merkle"),
];

/// The seeds of [`HEIC_SEEDS`] with their bytes.
pub fn heic_seeds() -> Vec<(String, Vec<u8>)> {
    HEIC_SEEDS
        .iter()
        .map(|(seed, fixture_name)| ((*seed).to_string(), fixture(fixture_name)))
        .collect()
}

// ── our names ───────────────────────────────────────────────────────────────

/// The audit's region names for `bytes`, one per finding in inventory order, as
/// the JSON report prints them (`"kind":"region","region":"<name>"`). A
/// JUMBF region always has a finding (category `Jumbf`), so every region is
/// listed once.
pub fn our_names(bytes: &[u8]) -> Vec<String> {
    use exif_core::audit::audit;
    use exif_core::report::{render_json, FileEntry, FileResult, RenderOptions};
    let a = audit(bytes);
    let files = [FileEntry {
        label: b"fixture",
        result: FileResult::Audited(a),
    }];
    let opts = RenderOptions {
        policy: None,
        inventory: false,
        values: false,
    };
    let json = render_json(&files, &opts);
    let marker = "\"kind\":\"region\",\"region\":\"";
    let mut out = Vec::new();
    let mut rest = json.as_str();
    while let Some(at) = rest.find(marker) {
        rest = &rest[at + marker.len()..];
        let end = rest.find('"').unwrap_or(rest.len());
        out.push(rest[..end].to_string());
    }
    out
}

// ── ExifTool's reading ──────────────────────────────────────────────────────

/// The selectors of the run.
const SELECTORS: [&str; 2] = ["-JUMBF:JUMDType", "-Warning"];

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

impl Reading {
    /// The value of the first `JUMDType` line, if any.
    pub fn first_jumd_type(&self) -> Option<&str> {
        self.lines.iter().find_map(|l| {
            let (left, value) = l.split_once(':')?;
            let tag = left.split_whitespace().last()?;
            (tag == "JUMDType").then(|| value.trim())
        })
    }

    /// The values of the `Warning` lines.
    pub fn warnings(&self) -> Vec<&str> {
        self.lines
            .iter()
            .filter_map(|l| {
                let (left, value) = l.split_once(':')?;
                (left.split_whitespace().last()? == "Warning").then(|| value.trim())
            })
            .collect()
    }

    /// The class of the first `JUMDType`.
    pub fn class(&self) -> Class {
        match self.first_jumd_type() {
            None => Class::None,
            Some(v) if v.starts_with("(c2pa)") => Class::C2pa,
            Some(_) => Class::Other,
        }
    }
}

/// Run ExifTool on the file at `path`. Success is the SPEC-058 rule: the run
/// exits 0 with empty stderr, and a second run, `-s3 -FileTypeExtension`, names
/// the file's own extension (a `.jpg` ExifTool reads as another type is an
/// error, not an empty reading). Warnings are printed on stdout, as `-Warning`
/// is a requested tag, and are recorded, not judged. Any failure is an `Err`.
pub fn read_file(path: &std::path::Path) -> Result<Reading, String> {
    let out1 = tools::run_tool("exiftool", &run_args(), path).map_err(|e| e.to_string())?;
    let out2 = tools::run_tool(
        "exiftool",
        &["-s3".to_string(), "-FileTypeExtension".to_string()],
        path,
    )
    .map_err(|e| e.to_string())?;
    let want_type = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_string();
    let got_type = tools::decode_lossless(&out2.stdout);
    if got_type.trim() != want_type {
        return Err(format!(
            "{}: exiftool reads the file as extension {:?}, not {want_type:?}",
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
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect(),
    })
}

/// Write `bytes` to a temp file of `ext`, read it, remove it.
fn read_bytes(name: &str, ext: &str, bytes: &[u8]) -> Result<Reading, String> {
    let path = tools::temp_file_with_ext(name, ext, bytes)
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
        let reading = read_bytes(row.name, row.ext, &fixture(row.name))?;
        s.push_str(&format!("## {}\n", row.name));
        for l in &reading.lines {
            s.push_str(l);
            s.push('\n');
        }
    }
    Ok(s)
}

/// A parsed record: `(fixture name, reading)` in file order. The `#` header
/// lines are skipped.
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
        .join("tests/oracle-fixtures/exiftool-c2pa/records.txt")
}

// ── the warnings ────────────────────────────────────────────────────────────

/// Warnings that say ExifTool read the JUMBF box and found it unreadable
/// (recorded, 13.55): the strings of the shapes whose class is `none`. A
/// fixture of that class must show at least one of them, so the empty class
/// means "ExifTool parsed the box and gave up", not "ExifTool never got there".
pub const JUMBF_WARNINGS: [&str; 5] = [
    "Truncated JUMD directory",
    "Unrecognized JUMBFDescr box",
    "Invalid JUMBF segment",
    "Invalid JUMBF size or missing JUMBF chunk",
    // A HEIC `uuid` box whose JUMBF is cut (SPEC-069, 13.55).
    "Truncated JPEG 2000 box",
];

/// Warnings of the container reader (recorded when a truncated file was
/// measured, 13.55). Any of them on any fixture means ExifTool did not parse
/// the file as built, so a reading without a `JUMDType` proves nothing. This is
/// a list to extend, not a complete one: add the container warning of any new
/// container, and re-record.
pub const CONTAINER_WARNINGS: [&str; 4] = [
    "JPEG format error",
    "Corrupted PNG image",
    "Error reading RIFF file",
    // The HEIC reader's: `Truncated 'meta' data (missing 226 bytes)` (SPEC-069,
    // 13.55, a file cut at 200 bytes).
    "Truncated '",
];

// ── the judge ───────────────────────────────────────────────────────────────

/// The checks of one fixture (SPEC-059 AC5), every failure naming the fixture
/// and the check:
///
/// * J1: `ours` equals the row's `ours`;
/// * J2: the class of ExifTool's first `JUMDType` equals the row's;
/// * J3: for an "agree" row, `ours[0] == c2pa` exactly when the class is `c2pa`;
/// * J4: for a "difference" row, ours is `jumbf` and the class is `c2pa`;
/// * J5: no warning is a container warning ([`CONTAINER_WARNINGS`]), and a row
///   whose class is `none` shows at least one JUMBF warning
///   ([`JUMBF_WARNINGS`]), unless it is an `Unread` or `OursOnly` row, which
///   ExifTool does not read at all (SPEC-069);
/// * J6: for an "unread" row, ours names no `c2pa` or `jumbf` region, and
///   ExifTool shows no `JUMDType` and no JUMBF warning. Its third part, that
///   the control row reads as `c2pa` in the same record, is [`judge_control`];
/// * J7: for an "ours only" row, `ours[0]` is `jumbf` and ExifTool shows no
///   `JUMDType`.
///
/// Other warnings are recorded, not judged.
pub fn judge(row: &Row, ours: &[String], got: &Reading) -> Result<(), String> {
    let mut bad: Vec<String> = Vec::new();
    let name = row.name;
    if ours != row.ours {
        bad.push(format!(
            "{name}: J1 our names: ours {ours:?}, want {:?}",
            row.ours
        ));
    }
    let class = got.class();
    if class != row.exiftool {
        bad.push(format!(
            "{name}: J2 ExifTool class: first JUMDType {:?} is {}, want {}",
            got.first_jumd_type(),
            class.name(),
            row.exiftool.name()
        ));
    }
    let first = ours.first().map(String::as_str);
    match row.relation {
        Relation::Agree => {
            if (first == Some("c2pa")) != (class == Class::C2pa) {
                bad.push(format!(
                    "{name}: J3 agree: ours[0] is {first:?} but ExifTool's class is {}",
                    class.name()
                ));
            }
        }
        Relation::Difference => {
            if !(first == Some("jumbf") && class == Class::C2pa) {
                bad.push(format!(
                    "{name}: J4 difference: want ours[0] jumbf and class c2pa, have {first:?} and {}",
                    class.name()
                ));
            }
        }
        Relation::Unread { .. } => {
            if let Some(n) = ours.iter().find(|n| *n == "c2pa" || *n == "jumbf") {
                bad.push(format!(
                    "{name}: J6 unread: ours names a {n:?} region where ExifTool reads none"
                ));
            }
            if let Some(t) = got.first_jumd_type() {
                bad.push(format!(
                    "{name}: J6 unread: ExifTool shows a JUMDType, {t:?}"
                ));
            }
            if let Some(w) = got
                .warnings()
                .into_iter()
                .find(|w| JUMBF_WARNINGS.iter().any(|j| w.contains(j)))
            {
                bad.push(format!(
                    "{name}: J6 unread: ExifTool shows a JUMBF warning, {w:?}, so it read the box"
                ));
            }
        }
        Relation::OursOnly => {
            if first != Some("jumbf") {
                bad.push(format!(
                    "{name}: J7 ours only: want ours[0] jumbf, have {first:?}"
                ));
            }
            if let Some(t) = got.first_jumd_type() {
                bad.push(format!(
                    "{name}: J7 ours only: ExifTool shows a JUMDType, {t:?}"
                ));
            }
        }
    }
    let warnings = got.warnings();
    for w in &warnings {
        if CONTAINER_WARNINGS.iter().any(|c| w.contains(c)) {
            bad.push(format!(
                "{name}: J5 container warning: {w:?}, so ExifTool did not read the file as built"
            ));
        }
    }
    let not_read = matches!(row.relation, Relation::Unread { .. } | Relation::OursOnly);
    if row.exiftool == Class::None
        && !not_read
        && !warnings
            .iter()
            .any(|w| JUMBF_WARNINGS.iter().any(|j| w.contains(j)))
    {
        bad.push(format!(
            "{name}: J5 no JUMBF warning: class none needs one of {JUMBF_WARNINGS:?}, have {warnings:?}"
        ));
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join("\n"))
    }
}

/// J6's third part: the control row of an `Unread` row reads as `c2pa` in the
/// same record. Without it, an empty reading could mean ExifTool read nothing
/// from the file at all. `Ok` for a row of another relation.
pub fn judge_control(row: &Row, sections: &Sections) -> Result<(), String> {
    let Relation::Unread { control } = row.relation else {
        return Ok(());
    };
    let class = sections
        .iter()
        .find(|(n, _)| n == control)
        .map(|(_, r)| r.class());
    if class == Some(Class::C2pa) {
        Ok(())
    } else {
        Err(format!(
            "{}: J6 control: section {control} has class {:?}, want c2pa",
            row.name,
            class.map(Class::name)
        ))
    }
}

/// Judge a whole record: every fixture has a section, with our names computed
/// from the fixture's bytes. All failures, one per line.
pub fn judge_record(text: &str) -> Result<(), String> {
    let sections = parse_record(text)?;
    let names: Vec<&str> = sections.iter().map(|(n, _)| n.as_str()).collect();
    let want: Vec<&str> = FIXTURES.iter().map(|r| r.name).collect();
    if names != want {
        return Err(format!("record sections {names:?}, want {want:?}"));
    }
    let mut bad: Vec<String> = Vec::new();
    for (row, (_, got)) in FIXTURES.iter().zip(&sections) {
        let ours = our_names(&fixture(row.name));
        if let Err(e) = judge(row, &ours, got) {
            bad.push(e);
        }
        if let Err(e) = judge_control(row, &sections) {
            bad.push(e);
        }
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join("\n"))
    }
}
