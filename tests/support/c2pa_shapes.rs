//! SPEC-059, DEC-006 amendment of 2026-12-08: how the audit names a JUMBF box
//! (`c2pa` or `jumbf`), judged against ExifTool.
//!
//! Twenty-three fixtures built in code (the spec's fifteen, then eight split-store
//! shapes added at the SPEC-059 verify rounds), each a JUMBF box of one measured shape
//! in a JPEG, a PNG or a WebP. A hand-typed expectation table ([`FIXTURES`]), ExifTool's
//! first `JUMDType` per fixture ([`Reading`], class [`Class`]), a judge
//! ([`judge`], the checks J1 to J5) and the record format that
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
fn app11(en: u16, z: u32, data: &[u8]) -> Vec<u8> {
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
use Relation::{Agree, Difference};

/// The fixtures, in record order (SPEC-059's table; the last eight are the split
/// shapes of the verify rounds, DEC-006 amendment rules 2 and 4).
pub const FIXTURES: [Row; 23] = [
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
];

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
        _ => panic!("no C2PA fixture named {name}"),
    }
}

/// Every fixture, `(name, bytes)`, in [`FIXTURES`] order.
pub fn fixtures() -> Vec<(&'static str, Vec<u8>)> {
    FIXTURES.iter().map(|r| (r.name, fixture(r.name))).collect()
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
pub const JUMBF_WARNINGS: [&str; 4] = [
    "Truncated JUMD directory",
    "Unrecognized JUMBFDescr box",
    "Invalid JUMBF segment",
    "Invalid JUMBF size or missing JUMBF chunk",
];

/// Warnings of the container reader (recorded when a truncated file was
/// measured, 13.55). Any of them on any fixture means ExifTool did not parse
/// the file as built, so a reading without a `JUMDType` proves nothing. This is
/// a list to extend, not a complete one: add the container warning of any new
/// container, and re-record.
pub const CONTAINER_WARNINGS: [&str; 3] = [
    "JPEG format error",
    "Corrupted PNG image",
    "Error reading RIFF file",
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
///   ([`JUMBF_WARNINGS`]).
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
    }
    let warnings = got.warnings();
    for w in &warnings {
        if CONTAINER_WARNINGS.iter().any(|c| w.contains(c)) {
            bad.push(format!(
                "{name}: J5 container warning: {w:?}, so ExifTool did not read the file as built"
            ));
        }
    }
    if row.exiftool == Class::None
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
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join("\n"))
    }
}
