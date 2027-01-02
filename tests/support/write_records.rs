//! The records, comparator and pinned differences of the JPEG, TIFF and DNG
//! write differential (SPEC-092, DEC-023 amendment of 2027-01-01).
//!
//! Shared by `tests/strip_write_oracle.rs` and `examples/oracle_record.rs`.
//! ExifTool is run, never read or linked.
//!
//! A record is one file per fixture:
//!
//! ```text
//! # command: exiftool -a -u -G1 -s -t -n <file>
//! # writes: exiftool -all= -o <out> <file>; exiftool -gps:all= -o <out> <file>
//! # exiftool-version: 13.55
//! # fixture: <name>
//! ## input
//! <group> TAB <tag> TAB <value>      (ExifTool's reading of the input)
//! ## everything                      (absent when we refuse)
//! # output: <len> <fnv1a64>          (the bytes the reading was made from)
//! <lines>
//! ## gps                             (the same)
//! ## exiftool:all                    (ExifTool's own writer, read back)
//! <lines>                            (or one `# refused: <Error: line>`)
//! ## exiftool:gps:all
//! ```
//!
//! Unlike the PNG and WebP records, the `File` group, warnings and errors are
//! kept (a JPEG comment is `File:Comment`); only the `System` group and
//! ExifTool's version line are dropped. The value of an offset tag is replaced
//! by a length and digest of the bytes it points at, because ExifTool moves a
//! TIFF's data and we edit in place.

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use exif_core::policy::StripPolicy;

use crate::exiftool_write::{exiftool_write, fnv1a64, output_line, WriteResult, WRITE_OPS};
use crate::listing_read::check_listing;
use crate::tools;
use crate::write_shapes::Fixture;

pub const RECORD_DIR: &str = "tests/oracle-fixtures/exiftool-write";

pub const ARGS: [&str; 6] = ["-a", "-u", "-G1", "-s", "-t", "-n"];

/// `(pair, our section, our policy, ExifTool's section)`.
pub const PAIRS: [(&str, &str, StripPolicy, &str); 2] = [
    ("all", "everything", StripPolicy::Everything, "exiftool:all"),
    ("gps", "gps", StripPolicy::Gps, "exiftool:gps:all"),
];

// ── lines and records ───────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Line {
    pub group: String,
    pub tag: String,
    pub value: String,
}

impl Line {
    pub fn new(group: &str, tag: &str, value: &str) -> Line {
        Line {
            group: group.to_string(),
            tag: tag.to_string(),
            value: value.to_string(),
        }
    }

    /// The form the pins are written in.
    pub fn text(&self) -> String {
        format!("{}:{}={}", self.group, self.tag, self.value)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Section {
    pub name: String,
    /// `# output: <len> <fnv1a64>` of one of our sections.
    pub output: Option<(usize, u64)>,
    /// `# refused: <line>` of an ExifTool write that refused.
    pub refused: Option<String>,
    pub lines: Vec<Line>,
}

#[derive(Clone, Debug)]
pub struct Record {
    pub version: String,
    pub fixture: String,
    pub sections: Vec<Section>,
}

impl Record {
    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections.iter().find(|s| s.name == name)
    }

    pub fn section_mut(&mut self, name: &str) -> &mut Section {
        self.sections
            .iter_mut()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("{}: no {name} section", self.fixture))
    }

    pub fn names(&self) -> Vec<&str> {
        self.sections.iter().map(|s| s.name.as_str()).collect()
    }
}

fn parse_line(l: &str) -> Result<Line, String> {
    let mut it = l.splitn(3, '\t');
    match (it.next(), it.next(), it.next()) {
        (Some(g), Some(t), v) => Ok(Line::new(g, t, v.unwrap_or(""))),
        _ => Err(format!("bad listing line: {l:?}")),
    }
}

pub fn parse_record(text: &str) -> Result<Record, String> {
    let mut version = None;
    let mut fixture = None;
    let mut sections: Vec<Section> = Vec::new();
    for l in text.split_terminator('\n') {
        if let Some(v) = l.strip_prefix("# exiftool-version: ") {
            version = Some(v.to_string());
        } else if let Some(v) = l.strip_prefix("# fixture: ") {
            fixture = Some(v.to_string());
        } else if let Some(name) = l.strip_prefix("## ") {
            sections.push(Section {
                name: name.to_string(),
                ..Section::default()
            });
        } else if let Some(o) = l.strip_prefix("# output: ") {
            let (len, digest) = o.split_once(' ').ok_or("bad output line")?;
            sections
                .last_mut()
                .ok_or("output line before any section")?
                .output = Some((
                len.parse::<usize>().map_err(|e| e.to_string())?,
                u64::from_str_radix(digest, 16).map_err(|e| e.to_string())?,
            ));
        } else if let Some(r) = l.strip_prefix("# refused: ") {
            sections
                .last_mut()
                .ok_or("refused line before any section")?
                .refused = Some(r.to_string());
        } else if !l.starts_with('#') {
            sections
                .last_mut()
                .ok_or("line before any section")?
                .lines
                .push(parse_line(l)?);
        }
    }
    Ok(Record {
        version: version.ok_or("no version header")?,
        fixture: fixture.ok_or("no fixture header")?,
        sections,
    })
}

// ── payload lines ───────────────────────────────────────────────────────────

/// Each offset tag with the tag that holds the lengths of what it points at.
pub const PAYLOAD_TAGS: [(&str, &str); 7] = [
    ("StripOffsets", "StripByteCounts"),
    ("TileOffsets", "TileByteCounts"),
    ("ThumbnailOffset", "ThumbnailLength"),
    ("PreviewImageStart", "PreviewImageLength"),
    ("JpgFromRawStart", "JpgFromRawLength"),
    ("OtherImageStart", "OtherImageLength"),
    ("MPImageStart", "MPImageLength"),
];

/// Replace the value of every offset line with what it points at in `file`.
pub fn substitute_payloads(lines: &mut [Line], file: &[u8]) {
    let mut new: Vec<(usize, String)> = Vec::new();
    for (offset_tag, length_tag) in PAYLOAD_TAGS {
        // How many offset lines each group has had so far.
        let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
        for (i, line) in lines.iter().enumerate() {
            if line.tag != offset_tag {
                continue;
            }
            let k = seen.entry(line.group.as_str()).or_insert(0);
            let length = lines
                .iter()
                .filter(|l| l.group == line.group && l.tag == length_tag)
                .nth(*k);
            *k += 1;
            new.push((
                i,
                payload(&line.value, length.map(|l| l.value.as_str()), file),
            ));
        }
    }
    for (i, value) in new {
        lines[i].value = value;
    }
}

/// What the ranges of one offset line hold.
fn payload(offsets: &str, lengths: Option<&str>, file: &[u8]) -> String {
    let numbers =
        |v: &str| -> Option<Vec<usize>> { v.split_whitespace().map(|n| n.parse().ok()).collect() };
    let (Some(o), Some(n)) = (numbers(offsets), lengths.and_then(numbers)) else {
        return format!("unpaired {offsets}");
    };
    if o.len() != n.len() || o.is_empty() {
        return format!("unpaired {offsets}");
    }
    o.iter()
        .zip(&n)
        .map(
            |(&at, &len)| match at.checked_add(len).and_then(|end| file.get(at..end)) {
                Some(bytes) => format!("payload {len}:{:016x}", fnv1a64(bytes)),
                None => format!("outside {at}+{len}"),
            },
        )
        .collect::<Vec<_>>()
        .join(" ")
}

// ── making a record ─────────────────────────────────────────────────────────

/// ExifTool's `-t` stdout as the lines a record keeps.
fn kept_lines(stdout: &str) -> Result<Vec<Line>, String> {
    let mut out = Vec::new();
    for l in stdout.lines() {
        let line = parse_line(l)?;
        if line.group == "System" || (line.group == "ExifTool" && line.tag == "ExifToolVersion") {
            continue;
        }
        out.push(Line {
            value: tools::strip_perl_lib_dir(&line.value),
            ..line
        });
    }
    Ok(out)
}

/// ExifTool's reading of the file at `path`, whose bytes are `file`, with the
/// offset values replaced.
fn read_path(path: &Path, file: &[u8]) -> Result<Vec<Line>, String> {
    let args: Vec<String> = ARGS.iter().map(|s| s.to_string()).collect();
    let out = tools::run_tool("exiftool", &args, path).map_err(|e| e.to_string())?;
    // Machine paths never reach a record.
    let stdout = tools::decode_lossless(&out.stdout).replace(&path.display().to_string(), "<file>");
    let mut lines = kept_lines(&stdout)?;
    substitute_payloads(&mut lines, file);
    Ok(lines)
}

pub fn read_bytes(label: &str, ext: &str, bytes: &[u8]) -> Result<Vec<Line>, String> {
    let path = tools::temp_file_with_ext(label, ext, bytes).map_err(|e| e.to_string())?;
    let out = read_path(&path, bytes);
    let _ = std::fs::remove_file(&path);
    out
}

pub fn push_section(out: &mut String, name: &str, header: Option<&str>, lines: &[Line]) {
    out.push_str(&format!("## {name}\n"));
    if let Some(h) = header {
        out.push_str(h);
        out.push('\n');
    }
    for l in lines {
        out.push_str(&format!("{}\t{}\t{}\n", l.group, l.tag, l.value));
    }
}

/// The record text of one fixture.
pub fn record_text(fx: &Fixture, version: &str) -> Result<String, String> {
    let writes: Vec<String> = WRITE_OPS
        .iter()
        .map(|(_, op)| format!("exiftool {op} -o <out> <file>"))
        .collect();
    let mut out = format!(
        "# command: exiftool {} <file>\n# writes: {}\n# exiftool-version: {version}\n\
         # fixture: {}\n",
        ARGS.join(" "),
        writes.join("; "),
        fx.name
    );
    let lines = read_bytes(&format!("{}-input", fx.name), fx.ext, &fx.bytes)?;
    push_section(&mut out, "input", None, &lines);
    for (_, name, policy, _) in PAIRS {
        let Ok(stripped) = exif_core::strip(&fx.bytes, policy) else {
            continue;
        };
        let bytes = stripped.bytes();
        let lines = read_bytes(&format!("{}-{name}", fx.name), fx.ext, bytes)?;
        push_section(&mut out, name, Some(&output_line(bytes)), &lines);
    }
    for (name, op) in WRITE_OPS {
        match exiftool_write(&format!("{}-w", fx.name), fx.ext, op, &fx.bytes) {
            WriteResult::Written(path) => {
                let read = std::fs::read(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|file| read_path(&path, &file));
                let _ = std::fs::remove_file(&path);
                push_section(&mut out, name, None, &read?);
            }
            WriteResult::Refused(line) => {
                push_section(&mut out, name, Some(&format!("# refused: {line}")), &[]);
            }
            WriteResult::ToolError(e) => {
                return Err(format!("{}: exiftool {op}: {e}", fx.name));
            }
        }
    }
    Ok(out)
}

/// Record every fixture, on `threads` worker threads. Returns `(name, text)` in
/// the order of `fixtures`.
pub fn record_all(fixtures: &[Fixture], version: &str, threads: usize) -> Vec<(String, String)> {
    let next = AtomicUsize::new(0);
    let results: std::sync::Mutex<Vec<(usize, String)>> = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                let Some(fx) = fixtures.get(i) else {
                    break;
                };
                let text = record_text(fx, version).unwrap_or_else(|e| panic!("{}: {e}", fx.name));
                results.lock().expect("results").push((i, text));
            });
        }
    });
    let mut done = results.into_inner().expect("results");
    done.sort_by_key(|(i, _)| *i);
    done.into_iter()
        .map(|(i, text)| (fixtures[i].name.clone(), text))
        .collect()
}

// ── the read check ──────────────────────────────────────────────────────────

/// A section that is known not to be a readable file: the strip leaves no
/// JPEG ExifTool can parse.
#[derive(Clone, Copy, Debug)]
pub struct ReadFail {
    pub fixture: &'static str,
    pub section: &'static str,
}

/// What ExifTool says about every `READ_FAILS` section.
pub const READ_FAIL_ERROR: &str = "File format error";

pub const READ_FAILS: &[ReadFail] = &[
    ReadFail {
        fixture: "joracle-jpeg-exif-then-com-at-eof",
        section: "everything",
    },
    ReadFail {
        fixture: "joracle-jpeg-exif-last-segment-at-eof",
        section: "everything",
    },
    ReadFail {
        fixture: "joracle-jpeg-stray-bytes",
        section: "everything",
    },
    ReadFail {
        fixture: "joracle-jpeg-stray-bytes",
        section: "exiftool:all",
    },
];

fn pinned_unread(read_fails: &[ReadFail], fixture: &str, section: &str) -> bool {
    read_fails
        .iter()
        .any(|r| r.fixture == fixture && r.section == section)
}

/// Every section ExifTool wrote lines for was read as the fixture's type, and
/// every pinned failure is still a failure.
pub fn check_reads(fx: &Fixture, rec: &Record, read_fails: &[ReadFail]) -> Vec<String> {
    let want = fx.ext.to_uppercase();
    let mut out = Vec::new();
    for s in &rec.sections {
        if s.refused.is_some() {
            continue;
        }
        let label = format!("{}/{}", fx.name, s.name);
        let read = check_listing(
            &label,
            s.lines
                .iter()
                .map(|l| (l.group.as_str(), l.tag.as_str(), l.value.as_str())),
            &want,
        );
        if pinned_unread(read_fails, &fx.name, &s.name) {
            let says_error = s
                .lines
                .iter()
                .any(|l| l.group == "ExifTool" && l.tag == "Error" && l.value == READ_FAIL_ERROR);
            if !says_error {
                out.push(format!(
                    "{label}: pinned in READ_FAILS but it no longer fails with {READ_FAIL_ERROR:?}"
                ));
            }
        } else if let Err(e) = read {
            out.push(e);
        }
    }
    // A pin on a section that is not there cannot fail as pinned.
    for r in read_fails.iter().filter(|r| r.fixture == fx.name) {
        if rec.section(r.section).is_none_or(|s| s.refused.is_some()) {
            out.push(format!(
                "{}/{}: pinned in READ_FAILS but the record has no reading",
                fx.name, r.section
            ));
        }
    }
    out
}

// ── the comparator ──────────────────────────────────────────────────────────

/// What one pair came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Same,
    /// Both sections are pinned read failures: agreement about nothing, never
    /// counted as `Same`.
    BothUnread,
    BothRefuse,
    WeRefuse(String),
    ExiftoolRefuses(String),
    Differ {
        ours: Vec<Line>,
        theirs: Vec<Line>,
    },
}

/// The lines `a` has more often than `b`.
fn minus(a: &[Line], b: &[Line]) -> Vec<Line> {
    let mut left: BTreeMap<&Line, usize> = BTreeMap::new();
    for l in b {
        *left.entry(l).or_insert(0) += 1;
    }
    let mut out: Vec<Line> = a
        .iter()
        .filter(|l| match left.get_mut(l) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            _ => true,
        })
        .cloned()
        .collect();
    out.sort();
    out
}

/// The name of a refusal for `OUTCOMES`: the `StripError` variant with its
/// reason, and no offset (an offset is a property of the fixture).
pub fn refusal_name(e: &exif_core::StripError) -> String {
    let d = format!("{e:?}");
    let name = d.split([' ', '(']).next().unwrap_or("");
    match d.split("reason: ").nth(1) {
        Some(rest) => {
            let reason = rest.split([',', ' ', '}']).next().unwrap_or("");
            format!("{name}({reason})")
        }
        None => name.to_string(),
    }
}

/// Compare one pair of a record. `refusal` names why we refuse today.
pub fn compare(
    fixture: &str,
    rec: &Record,
    pair: &str,
    refusal: &dyn Fn() -> String,
    read_fails: &[ReadFail],
) -> Outcome {
    let (_, ours, _, theirs) = PAIRS
        .into_iter()
        .find(|p| p.0 == pair)
        .unwrap_or_else(|| panic!("no pair {pair}"));
    let t = rec
        .section(theirs)
        .unwrap_or_else(|| panic!("{fixture}: no {theirs} section"));
    match (rec.section(ours), &t.refused) {
        (None, Some(_)) => Outcome::BothRefuse,
        (None, None) => Outcome::WeRefuse(refusal()),
        (Some(_), Some(line)) => Outcome::ExiftoolRefuses(line.clone()),
        (Some(o), None) => {
            if pinned_unread(read_fails, fixture, ours)
                && pinned_unread(read_fails, fixture, theirs)
            {
                return Outcome::BothUnread;
            }
            let (only_o, only_t) = (minus(&o.lines, &t.lines), minus(&t.lines, &o.lines));
            if only_o.is_empty() && only_t.is_empty() {
                Outcome::Same
            } else {
                Outcome::Differ {
                    ours: only_o,
                    theirs: only_t,
                }
            }
        }
    }
}

// ── the classes ─────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    W1,
    W2,
    W3,
    W4,
    W5,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Ours,
    Theirs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Family {
    Jpeg,
    Tiff,
}

pub fn family_of(ext: &str) -> Family {
    if ext == "jpg" {
        Family::Jpeg
    } else {
        Family::Tiff
    }
}

/// The `ExifIFD` tags of no category that W3 allows us to keep in a TIFF. The
/// list is closed: another tag fails until someone decides it is harmless.
const W3_EXIF: [&str; 8] = [
    "ExposureTime",
    "FNumber",
    "ISO",
    "ExposureProgram",
    "ExposureCompensation",
    "FocalLength",
    "ExifImageWidth",
    "ColorSpace",
];
/// What ExifTool computes from those.
const W3_COMPOSITE: [&str; 3] = ["Aperture", "ShutterSpeed", "FocalLength35efl"];

/// The JFIF header tags W1 allows us to keep. Closed: a JFIF thumbnail prints in
/// the same group (`JFIF:ThumbnailTIFF`) and has a category.
const JFIF_HEADER: [&str; 4] = [
    "JFIFVersion",
    "ResolutionUnit",
    "XResolution",
    "YResolution",
];

/// The W1 to W5 conditions of the DEC, and nothing wider.
pub fn class_of(line: &Line, side: Side, pair: &str, family: Family) -> Option<Class> {
    let (group, tag) = (line.group.as_str(), line.tag.as_str());
    let all = pair == "all";
    let jpeg = family == Family::Jpeg;
    let ours = side == Side::Ours;
    if ours && all && jpeg && group == "JFIF" && JFIF_HEADER.contains(&tag) {
        Some(Class::W1)
    } else if !ours && all && !jpeg && image_ifd(group) {
        Some(Class::W2)
    } else if ours && all && !jpeg && on_w3_list(group, tag) {
        Some(Class::W3)
    } else if ours
        && jpeg
        && group == "ExifTool"
        && tag == "Warning"
        && line.value.starts_with("[minor] Skipped unknown")
    {
        Some(Class::W4)
    } else if ours && pair == "gps" && jpeg && group == "File" && tag == "ExifByteOrder" {
        Some(Class::W5)
    } else {
        None
    }
}

/// `IFD<n>`, `SubIFD` or `SubIFD<n>` (ExifTool prints the first without a number).
fn image_ifd(group: &str) -> bool {
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if let Some(n) = group.strip_prefix("SubIFD") {
        digits(n)
    } else {
        group
            .strip_prefix("IFD")
            .is_some_and(|n| !n.is_empty() && digits(n))
    }
}

fn on_w3_list(group: &str, tag: &str) -> bool {
    match group {
        "ExifIFD" => W3_EXIF.contains(&tag),
        "InteropIFD" => tag == "InteropIndex",
        "Composite" => W3_COMPOSITE.contains(&tag),
        _ => false,
    }
}

// ── our output on its own ───────────────────────────────────────────────────

/// What may be left after `Everything`, by group, besides the W1 and W3 lists:
/// what the file is, and how its image is stored. Closed, like those.
const LEFT_FILE: [&str; 8] = [
    "FileType",
    "FileTypeExtension",
    "MIMEType",
    "ImageWidth",
    "ImageHeight",
    "EncodingProcess",
    "BitsPerSample",
    "ColorComponents",
];
const LEFT_ADOBE: [&str; 4] = [
    "DCTEncodeVersion",
    "APP14Flags0",
    "APP14Flags1",
    "ColorTransform",
];
const LEFT_IMAGE_IFD: [&str; 18] = [
    "ImageWidth",
    "ImageHeight",
    "Compression",
    "SamplesPerPixel",
    "Orientation",
    "XResolution",
    "ResolutionUnit",
    "StripOffsets",
    "StripByteCounts",
    "TileWidth",
    "TileLength",
    "TileOffsets",
    "TileByteCounts",
    "DNGVersion",
    "ColorMatrix1",
    "PreviewImage",
    "PreviewImageStart",
    "PreviewImageLength",
];
const LEFT_COMPOSITE: [&str; 2] = ["ImageSize", "Megapixels"];

/// Warnings about the JPEG's own structure. Closed too: a segment ExifTool
/// cannot read shows only as a warning ("Malformed APP1 EXIF segment"). ExifTool
/// stops reading at these two, so such an output is also judged by its bytes
/// (`check_bytes`).
const LEFT_WARNINGS: [&str; 2] = ["JPEG format error", "Missing JPEG SOS"];

/// The byte count of a "Skipped unknown N bytes" warning (W4), else `None`.
fn skipped_bytes(line: &Line) -> Option<usize> {
    if line.group != "ExifTool" || line.tag != "Warning" {
        return None;
    }
    let rest = line.value.strip_prefix("[minor] Skipped unknown ")?;
    rest.split(' ').next()?.parse().ok()
}

/// May `Everything` leave this line in our output?
pub fn may_be_left(line: &Line, family: Family) -> bool {
    let (group, tag) = (line.group.as_str(), line.tag.as_str());
    let jpeg = family == Family::Jpeg;
    match group {
        // In a JPEG the byte order is that of an Exif segment, and can be all
        // ExifTool prints of one.
        "File" if tag == "ExifByteOrder" => !jpeg,
        "File" => LEFT_FILE.contains(&tag),
        "ExifTool" => {
            jpeg && tag == "Warning"
                && (LEFT_WARNINGS.contains(&line.value.as_str()) || skipped_bytes(line).is_some())
        }
        "JFIF" => jpeg && JFIF_HEADER.contains(&tag),
        "Adobe" => jpeg && LEFT_ADOBE.contains(&tag),
        "Composite" if LEFT_COMPOSITE.contains(&tag) => true,
        _ if !jpeg && image_ifd(group) => LEFT_IMAGE_IFD.contains(&tag),
        _ => !jpeg && on_w3_list(group, tag),
    }
}

/// A GPS line, or a warning about one ("Invalid EXIF text encoding for
/// GPSAreaInformation").
fn is_gps(line: &Line) -> bool {
    match line.group.as_str() {
        "GPS" => true,
        "Composite" => line.tag.starts_with("GPS"),
        "ExifTool" => line.tag == "Warning" && line.value.contains("GPS"),
        _ => false,
    }
}

/// Our output against the input alone, without ExifTool's writer. It is the only
/// judge of the pairs in which ExifTool refuses or neither output can be read,
/// and it runs on every pair.
///
/// `Everything`: every line is on the closed list and the input prints it too,
/// and no more bytes are skipped as unknown than in the input.
/// `Gps`: the output reads as the input less its GPS lines, and no GPS line is
/// left.
/// Warnings are judged like any line. Errors are left to `check_reads` and
/// `check_bytes`.
fn check_alone(at: &str, pair: &str, family: Family, ours: &[Line], input: &[Line]) -> Vec<String> {
    let real = |lines: &[Line]| -> Vec<Line> {
        lines
            .iter()
            .filter(|l| !(l.group == "ExifTool" && l.tag == "Error"))
            .cloned()
            .collect()
    };
    let (ours, input) = (real(ours), real(input));
    let mut out = Vec::new();
    for l in &ours {
        let left_in = match pair {
            "all" => !may_be_left(l, family),
            _ => is_gps(l),
        };
        if left_in {
            out.push(format!("{at}: left in our output: {}", l.text()));
        }
    }
    // Removing the segments between them joins runs of fill bytes, so under
    // `Everything` the total counts and not each warning.
    let skipped = |lines: &[Line]| lines.iter().filter_map(skipped_bytes).sum::<usize>();
    if skipped(&ours) > skipped(&input) {
        out.push(format!(
            "{at}: our output has {} unknown bytes, the input {}",
            skipped(&ours),
            skipped(&input)
        ));
    }
    for l in minus(&ours, &input) {
        if pair == "all" && skipped_bytes(&l).is_some() {
            continue;
        }
        out.push(format!(
            "{at}: our output has a line the input does not: {}",
            l.text()
        ));
    }
    if pair == "gps" {
        for l in minus(&input, &ours).iter().filter(|l| !is_gps(l)) {
            out.push(format!("{at}: lost from our output: {}", l.text()));
        }
    }
    out
}

/// The bytes `Everything` must leave of the JPEGs ExifTool cannot read to the
/// end, written out by hand: the input less its metadata segments.
fn structural_output(fixture: &str) -> Option<Vec<u8>> {
    const SOI: &[u8] = b"\xff\xd8";
    const EOI: &[u8] = b"\xff\xd9";
    const JFIF: &[u8] = b"\xff\xe0\x00\x10JFIF\x00\x01\x01\x00\x00\x01\x00\x01\x00\x00";
    const SCAN: &[u8] = b"\xff\xda\x00\x08\x01\x01\x00\x00\x3f\x00\x12\x34";
    let dqt = |q: u8| [b"\xff\xdb\x00\x43\x00".as_slice(), &[q; 64]].concat();
    Some(match fixture {
        "jshape-missing-sos" => [SOI, JFIF, &dqt(8)].concat(),
        "joracle-jpeg-truncated-between-app1-and-sos" => [SOI, &dqt(16)].concat(),
        "joracle-jpeg-exif-after-eoi" | "joracle-jpeg-exif-eoi-no-sos" => [SOI, EOI].concat(),
        "joracle-jpeg-exif-last-segment-at-eof" | "joracle-jpeg-exif-then-com-at-eof" => {
            SOI.to_vec()
        }
        "joracle-jpeg-stray-bytes" => [SOI, b"\x01\x02\x03", SCAN, EOI].concat(),
        // A known fault of the library, not the right answer: a JPEG cut inside a
        // segment is returned unchanged, with the start of its Exif. SPEC-092,
        // "Changed at build / verify". The fix must change this line.
        "joracle-jpeg-truncated-mid-app1" => {
            [SOI, b"\xff\xe1\x01\x56Exif\0\0", &MID_APP1_TIFF].concat()
        }
        _ => return None,
    })
}

const MID_APP1_TIFF: [u8; 34] = *b"II*\0\x08\0\0\0\x0b\0\
    \x00\x01\x04\0\x01\0\0\0\xa0\x0f\0\0\
    \x01\x01\x04\0\x01\0\0\0\xb8\x0b\0\0";

/// Did ExifTool stop before the end of the file?
fn stopped_early(lines: &[Line]) -> bool {
    lines.iter().any(|l| {
        l.group == "ExifTool"
            && ((l.tag == "Warning" && LEFT_WARNINGS.contains(&l.value.as_str()))
                || (l.tag == "Error" && l.value == READ_FAIL_ERROR))
    })
}

/// Where ExifTool stops early, its reading says nothing about the rest, so the
/// output is compared as bytes (by the length and digest the record holds).
/// `Gps`: none of these files has GPS data, so nothing may change.
fn check_bytes(at: &str, pair: &str, fx: &Fixture, ours: &Section) -> Option<String> {
    if !stopped_early(&ours.lines) {
        return None;
    }
    let want = match pair {
        "all" => match structural_output(&fx.name) {
            Some(bytes) => bytes,
            None => {
                return Some(format!(
                    "{at}: ExifTool stops early in our output and no expected bytes are pinned"
                ))
            }
        },
        _ => fx.bytes.clone(),
    };
    if ours.output == Some((want.len(), fnv1a64(&want))) {
        return None;
    }
    Some(format!(
        "{at}: ExifTool stops early in our output and its bytes are not the expected {}",
        want.len()
    ))
}

// ── the pins ────────────────────────────────────────────────────────────────

/// One difference and the fixtures that show it.
pub struct Difference {
    pub pair: &'static str,
    pub fixtures: &'static [&'static str],
    pub ours_only: &'static [&'static str],
    pub theirs_only: &'static [&'static str],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pin {
    Differ {
        ours: Vec<String>,
        theirs: Vec<String>,
    },
    /// `who` is `we-refuse` or `exiftool-refuses`; `detail` our variant or
    /// ExifTool's `Error:` line.
    Refused { who: String, detail: String },
}

/// The pins, by `(fixture, pair)`.
pub type Pins = BTreeMap<(String, String), Pin>;

// Generated from the records with ExifTool 13.55 (SPEC-092 build), then checked
// against the classes. A difference that is not here fails, and so does one
// here that no longer occurs.
pub const DIFFERENCES: &[Difference] = &[
    Difference {
        pair: "all",
        fixtures: &[
            "jshape-kitchen-sink",
            "jshape-no-exif",
            "jshape-exif-orientation-only",
            "jshape-exif-without-gps",
            "jshape-two-exif-blocks",
            "jshape-unreadable-exif",
            "jshape-gps-count-overflow",
            "jshape-comment-only",
            "jshape-mpo-late-xmp-le",
            "jshape-mpo-late-xmp-be",
            "jshape-mpo-trailer-gaps",
            "jshape-mpo-plain",
            "jshape-unindexed-mpf",
            "jshape-unindexed-mpf-last",
            "jshape-second-mpf",
            "jshape-mpf-malformed-entry",
            "jshape-mpf-entry-not-jpeg",
            "jshape-second-mpf-unlocated-entry",
            "jshape-com-over-embedded",
            "jshape-jfif-two-segments",
            "joracle-jpeg-jfif-then-exif",
            "joracle-jpeg-exif-then-jfif",
            "jexif-full-le",
            "jexif-full-be",
            "jexif-first-entry-target",
            "jexif-last-entry-target",
            "jexif-every-entry-target",
            "jexif-no-gps-no-thumb",
            "jexif-subifd",
            "jexif-chain-ifd2",
            "jexif-xmp-tag-inside",
            "jexif-makernote-canon-style",
            "jexif-at-the-ceiling",
            "jexif-two-blocks",
        ],
        ours_only: &[
            "JFIF:JFIFVersion=1 1",
            "JFIF:ResolutionUnit=0",
            "JFIF:XResolution=1",
            "JFIF:YResolution=1",
        ],
        theirs_only: &[],
    },
    Difference {
        pair: "all",
        fixtures: &["jshape-fill-bytes"],
        ours_only: &[
            "ExifTool:Warning=[minor] Skipped unknown 6 bytes after JPEG APP0 segment",
            "JFIF:JFIFVersion=1 1",
            "JFIF:ResolutionUnit=0",
            "JFIF:XResolution=1",
            "JFIF:YResolution=1",
        ],
        theirs_only: &[],
    },
    Difference {
        pair: "gps",
        fixtures: &["jshape-fill-bytes"],
        ours_only: &[
            "ExifTool:Warning=[minor] Skipped unknown 1 bytes after JPEG APP1 segment",
            "ExifTool:Warning=[minor] Skipped unknown 2 bytes after JPEG COM segment",
            "ExifTool:Warning=[minor] Skipped unknown 3 bytes after JPEG APP0 segment",
        ],
        theirs_only: &[],
    },
    Difference {
        pair: "all",
        fixtures: &["jshape-jfif-no-thumbnail"],
        ours_only: &[
            "JFIF:JFIFVersion=1 1",
            "JFIF:ResolutionUnit=1",
            "JFIF:XResolution=72",
            "JFIF:YResolution=72",
        ],
        theirs_only: &[],
    },
    Difference {
        pair: "gps",
        fixtures: &["joracle-jpeg-gps-split-across-two-blocks"],
        ours_only: &["File:ExifByteOrder=II", "File:ExifByteOrder=II"],
        theirs_only: &[],
    },
    Difference {
        pair: "gps",
        fixtures: &["jpass-jpeg"],
        ours_only: &["File:ExifByteOrder=II"],
        theirs_only: &[],
    },
    Difference {
        pair: "all",
        fixtures: &["tshape-stripped-le", "tshape-stripped-be"],
        ours_only: &[],
        theirs_only: &[
            "IFD0:Artist=CANARY-TIFF-ARTIST",
            "IFD0:ImageDescription=CANARY-TIFF-DESCRIPTION",
            "IFD0:Make=CANARY-TIFF-MAKE",
            "IFD0:Model=CANARY-TIFF-MODEL",
            "IFD0:ModifyDate=2031:02:03 04:05:06",
            "IFD0:Software=CANARY-TIFF-SOFTWARE",
        ],
    },
    Difference {
        pair: "all",
        fixtures: &["tshape-tiled-le", "tshape-tiled-be"],
        ours_only: &[],
        theirs_only: &["IFD0:Make=CANARY-TIFF-MAKE"],
    },
    Difference {
        pair: "all",
        fixtures: &["tshape-multipage-le", "tshape-multipage-be"],
        ours_only: &[],
        theirs_only: &[
            "IFD0:Make=CANARY-TIFF-MAKE",
            "IFD1:Software=CANARY-PAGE1-SOFTWARE",
            "IFD2:Artist=CANARY-TIFF-ARTIST",
        ],
    },
    Difference {
        pair: "all",
        fixtures: &["tshape-thumb-le", "tshape-thumb-be"],
        ours_only: &[],
        theirs_only: &[
            "IFD0:Make=CANARY-TIFF-MAKE",
            "IFD1:Compression=6",
            "IFD1:ThumbnailImage=(Binary data 25 bytes, use -b option to extract)",
            "IFD1:ThumbnailLength=25",
            "IFD1:ThumbnailOffset=payload 25:52fe61e27f1c1aff",
        ],
    },
    Difference {
        pair: "all",
        fixtures: &["tshape-dng-le", "tshape-dng-be"],
        ours_only: &[],
        theirs_only: &[
            "IFD0:CameraSerialNumber=CANARY-DNG-SERIAL",
            "IFD0:Make=CANARY-TIFF-MAKE",
            "SubIFD:Artist=CANARY-SUBIFD-ARTIST",
        ],
    },
    Difference {
        pair: "all",
        fixtures: &["tshape-dngidentity-le", "tshape-dngidentity-be"],
        ours_only: &[],
        theirs_only: &[
            "IFD0:DNGPrivateData=(Binary data 28 bytes, use -b option to extract)",
            "IFD0:LocalizedCameraModel=CANARY-DNG-LOCALIZED-CAMERA",
            "IFD0:Make=CANARY-TIFF-MAKE",
            "IFD0:OriginalRawFileName=CANARY-DNG-ORIGINAL-RAW-NAME",
            "IFD0:UniqueCameraModel=CANARY-DNG-UNIQUE-CAMERA",
            "SubIFD:DNGPrivateData=(Binary data 31 bytes, use -b option to extract)",
            "SubIFD:UniqueCameraModel=CANARY-SUBIFD-UNIQUE-CAMERA",
        ],
    },
    Difference {
        pair: "all",
        fixtures: &["tshape-tiledpage-le", "tshape-tiledpage-be"],
        ours_only: &[],
        theirs_only: &[
            "IFD0:Make=CANARY-TIFF-MAKE",
            "IFD1:Software=CANARY-PAGE1-SOFTWARE",
        ],
    },
    Difference {
        pair: "all",
        fixtures: &["tshape-pageidentity-le", "tshape-pageidentity-be"],
        ours_only: &[],
        theirs_only: &[
            "IFD0:Make=CANARY-TIFF-MAKE",
            "IFD1:Artist=CANARY-TIFF-ARTIST",
            "IFD1:Model=CANARY-TIFF-MODEL",
            "IFD1:ModifyDate=2031:02:03 04:05:06",
        ],
    },
    Difference {
        pair: "all",
        fixtures: &[
            "toracle-exif-basic-le",
            "toracle-exif-basic-be",
            "toracle-exif-gps-full-le",
        ],
        ours_only: &[
            "Composite:Aperture=2.8",
            "ExifIFD:ExposureCompensation=-0.3333333333",
            "ExifIFD:FNumber=2.8",
            "ExifIFD:ISO=400",
        ],
        theirs_only: &[
            "IFD0:Artist=A. Photographer",
            "IFD0:Copyright=(c) nobody",
            "IFD0:Make=DiamondCam",
            "IFD0:Model=Model One",
            "IFD0:ModifyDate=2024:05:06 07:08:09",
            "IFD0:Software=oracle-fixtures 1.0",
        ],
    },
    Difference {
        pair: "all",
        fixtures: &[
            "toracle-exif-gps-ne-le",
            "toracle-exif-gps-nw-le",
            "toracle-exif-gps-se-be",
            "toracle-exif-gps-sw-be",
        ],
        ours_only: &[],
        theirs_only: &["IFD0:Make=GpsCam"],
    },
    Difference {
        pair: "all",
        fixtures: &["toracle-ascii-edges"],
        ours_only: &[],
        theirs_only: &["IFD0:Artist=", "IFD0:Make=NoTerminator", "IFD0:Model=ab"],
    },
    Difference {
        pair: "all",
        fixtures: &["toracle-signed-float-le", "toracle-signed-float-be"],
        ours_only: &[
            "Composite:FocalLength35efl=4.5",
            "Composite:ShutterSpeed=0.125",
            "ExifIFD:ExifImageWidth=-5",
            "ExifIFD:ExposureProgram=-2",
            "ExifIFD:ExposureTime=0.125",
            "ExifIFD:FocalLength=4.5",
        ],
        theirs_only: &["IFD0:Make=SignedFloat"],
    },
    Difference {
        pair: "all",
        fixtures: &[
            "texif-full-le",
            "texif-full-be",
            "texif-makernote-canon-style",
            "texif-at-the-ceiling",
        ],
        ours_only: &[
            "Composite:ShutterSpeed=0.004",
            "ExifIFD:ColorSpace=1",
            "ExifIFD:ExposureTime=0.004",
            "InteropIFD:InteropIndex=R98",
        ],
        theirs_only: &[
            "IFD0:Artist=CANARY-ARTIST-0004",
            "IFD0:CameraSerialNumber=CANARY-CAMSERIAL-0018",
            "IFD0:Copyright=CANARY-COPYRIGHT-0005",
            "IFD0:ImageDescription=CANARY-DESCRIPTION-0006",
            "IFD0:Make=CANARY-MAKE-0001",
            "IFD0:Model=CANARY-MODEL-0002",
            "IFD0:ModifyDate=2031:02:03 04:05:06",
            "IFD0:Software=CANARY-SOFTWARE-0003",
            "IFD1:Compression=6",
            "IFD1:ThumbnailImage=(Binary data 25 bytes, use -b option to extract)",
            "IFD1:ThumbnailLength=25",
            "IFD1:ThumbnailOffset=payload 25:0c9851f9d4452ea1",
            "IFD1:XResolution=300",
        ],
    },
    Difference {
        pair: "all",
        fixtures: &[
            "texif-first-entry-target",
            "texif-no-gps-no-thumb",
            "texif-xmp-tag-inside",
            "texif-two-blocks",
        ],
        ours_only: &[],
        theirs_only: &["IFD0:Make=CANARY-MAKE-0001"],
    },
    Difference {
        pair: "all",
        fixtures: &["texif-last-entry-target"],
        ours_only: &[],
        theirs_only: &["IFD0:Artist=CANARY-ARTIST-0004"],
    },
    Difference {
        pair: "all",
        fixtures: &["texif-every-entry-target"],
        ours_only: &[],
        theirs_only: &[
            "IFD0:Artist=CANARY-ARTIST-0004",
            "IFD0:Make=CANARY-MAKE-0001",
            "IFD0:Model=CANARY-MODEL-0002",
        ],
    },
    Difference {
        pair: "all",
        fixtures: &["texif-subifd"],
        ours_only: &[],
        theirs_only: &[
            "IFD0:Make=CANARY-MAKE-0001",
            "SubIFD:Artist=CANARY-SUBARTIST-0014",
        ],
    },
];

/// `(fixture, pair, who refuses, detail)`.
pub const OUTCOMES: &[(&str, &str, &str, &str)] = &[
    (
        "jshape-gps-count-overflow",
        "gps",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    ("jshape-overlapping-images", "all", "we-refuse", "Overlap"),
    (
        "jshape-halted-walk",
        "all",
        "we-refuse",
        "Unstrippable(TooManySegments)",
    ),
    (
        "jshape-halted-walk",
        "gps",
        "we-refuse",
        "Unstrippable(TooManySegments)",
    ),
    (
        "jshape-missing-eoi",
        "all",
        "exiftool-refuses",
        "Error: JPEG EOI marker not found - <file>",
    ),
    (
        "jshape-missing-sos",
        "all",
        "exiftool-refuses",
        "Error: Corrupted JPEG image - <file>",
    ),
    (
        "jshape-missing-sos",
        "gps",
        "exiftool-refuses",
        "Error: Corrupted JPEG image - <file>",
    ),
    (
        "joracle-jpeg-ifd0-next-missing",
        "gps",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    (
        "joracle-jpeg-ifd0-next-two-bytes",
        "gps",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    (
        "joracle-jpeg-exif-ifd-next-missing",
        "gps",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    (
        "joracle-jpeg-ifd0-next-three-bytes",
        "gps",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    (
        "joracle-jpeg-seventeen-exif-last-differs",
        "gps",
        "we-refuse",
        "Uneditable(TooManyExifSegments)",
    ),
    (
        "joracle-jpeg-exif-good-then-fatal",
        "gps",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    (
        "joracle-jpeg-exif-before-and-after-scan",
        "all",
        "we-refuse",
        "Overlap",
    ),
    (
        "joracle-jpeg-exif-before-and-after-scan",
        "gps",
        "we-refuse",
        "Uneditable(AfterScan)",
    ),
    (
        "joracle-jpeg-exif-after-scan",
        "all",
        "we-refuse",
        "Overlap",
    ),
    (
        "joracle-jpeg-exif-after-scan",
        "gps",
        "we-refuse",
        "Uneditable(AfterScan)",
    ),
    (
        "joracle-jpeg-exif-after-eoi",
        "all",
        "exiftool-refuses",
        "Error: Corrupted JPEG image - <file>",
    ),
    (
        "joracle-jpeg-exif-after-eoi",
        "gps",
        "exiftool-refuses",
        "Error: Corrupted JPEG image - <file>",
    ),
    (
        "joracle-jpeg-exif-last-segment-at-eof",
        "all",
        "exiftool-refuses",
        "Error: Corrupted JPEG image - <file>",
    ),
    (
        "joracle-jpeg-exif-last-segment-at-eof",
        "gps",
        "exiftool-refuses",
        "Error: Corrupted JPEG image - <file>",
    ),
    (
        "joracle-jpeg-exif-then-com-at-eof",
        "all",
        "exiftool-refuses",
        "Error: Corrupted JPEG image - <file>",
    ),
    (
        "joracle-jpeg-exif-then-com-at-eof",
        "gps",
        "exiftool-refuses",
        "Error: Corrupted JPEG image - <file>",
    ),
    (
        "joracle-jpeg-exif-eoi-no-sos",
        "all",
        "exiftool-refuses",
        "Error: Corrupted JPEG image - <file>",
    ),
    (
        "joracle-jpeg-exif-eoi-no-sos",
        "gps",
        "exiftool-refuses",
        "Error: Corrupted JPEG image - <file>",
    ),
    (
        "joracle-jpeg-truncated-between-app1-and-sos",
        "all",
        "exiftool-refuses",
        "Error: Corrupted JPEG image - <file>",
    ),
    (
        "joracle-jpeg-truncated-between-app1-and-sos",
        "gps",
        "exiftool-refuses",
        "Error: Corrupted JPEG image - <file>",
    ),
    (
        "joracle-jpeg-truncated-mid-scan",
        "all",
        "exiftool-refuses",
        "Error: JPEG EOI marker not found - <file>",
    ),
    (
        "joracle-jpeg-truncated-mid-app1",
        "all",
        "exiftool-refuses",
        "Error: Corrupted JPEG image - <file>",
    ),
    (
        "joracle-jpeg-truncated-mid-app1",
        "gps",
        "exiftool-refuses",
        "Error: Corrupted JPEG image - <file>",
    ),
    (
        "tshape-stripped-le",
        "gps",
        "exiftool-refuses",
        "Error: Bad Photoshop IRB resource - <file>",
    ),
    (
        "tshape-stripped-be",
        "gps",
        "exiftool-refuses",
        "Error: Bad Photoshop IRB resource - <file>",
    ),
    (
        "toracle-gps-corrupt-exif-ok",
        "all",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    (
        "toracle-gps-corrupt-exif-ok",
        "gps",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    (
        "toracle-ifd0-next-missing",
        "all",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    (
        "toracle-ifd0-next-missing",
        "gps",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    (
        "toracle-ifd0-next-two-bytes",
        "all",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    (
        "toracle-ifd0-next-two-bytes",
        "gps",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    (
        "toracle-exif-ifd-next-missing",
        "all",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    (
        "toracle-exif-ifd-next-missing",
        "gps",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    (
        "toracle-ifd0-next-three-bytes",
        "all",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    (
        "toracle-ifd0-next-three-bytes",
        "gps",
        "we-refuse",
        "Uneditable(BlockNotClean)",
    ),
    (
        "texif-full-le",
        "gps",
        "exiftool-refuses",
        "Error: [minor] Maker notes could not be parsed - <file>",
    ),
    (
        "texif-full-be",
        "gps",
        "exiftool-refuses",
        "Error: [minor] Maker notes could not be parsed - <file>",
    ),
    (
        "texif-chain-ifd2",
        "all",
        "we-refuse",
        "Uneditable(ChainAfterThumbnail)",
    ),
    (
        "texif-makernote-canon-style",
        "gps",
        "exiftool-refuses",
        "Error: [minor] Maker notes could not be parsed - <file>",
    ),
    (
        "texif-at-the-ceiling",
        "gps",
        "exiftool-refuses",
        "Error: [minor] Maker notes could not be parsed - <file>",
    ),
    (
        "tpass-tiff",
        "all",
        "exiftool-refuses",
        "Error: Can't delete all meta information from TIFF file - <file>",
    ),
    (
        "textra-pagejpeg-le",
        "all",
        "we-refuse",
        "Uneditable(ThumbnailNotLocated)",
    ),
    (
        "textra-jumbf-le",
        "all",
        "we-refuse",
        "Uneditable(HiddenPointer)",
    ),
    (
        "textra-jumbf-le",
        "gps",
        "we-refuse",
        "Uneditable(HiddenPointer)",
    ),
    (
        "textra-pagejpeg-be",
        "all",
        "we-refuse",
        "Uneditable(ThumbnailNotLocated)",
    ),
    (
        "textra-jumbf-be",
        "all",
        "we-refuse",
        "Uneditable(HiddenPointer)",
    ),
    (
        "textra-jumbf-be",
        "gps",
        "we-refuse",
        "Uneditable(HiddenPointer)",
    ),
];

pub fn pins() -> Pins {
    let mut m = Pins::new();
    let mut put = |key: (String, String), pin: Pin| {
        assert!(
            m.insert(key.clone(), pin).is_none(),
            "{key:?}: pinned twice"
        );
    };
    for d in DIFFERENCES {
        for f in d.fixtures {
            put(
                (f.to_string(), d.pair.to_string()),
                Pin::Differ {
                    ours: d.ours_only.iter().map(|s| s.to_string()).collect(),
                    theirs: d.theirs_only.iter().map(|s| s.to_string()).collect(),
                },
            );
        }
    }
    for (f, pair, who, detail) in OUTCOMES {
        put(
            (f.to_string(), pair.to_string()),
            Pin::Refused {
                who: who.to_string(),
                detail: detail.to_string(),
            },
        );
    }
    m
}

/// The pins that name no pair of `fixtures`: stale, and nothing would ever
/// look at them.
pub fn pins_for_no_pair(pins: &Pins, fixtures: &[Fixture]) -> Vec<(String, String)> {
    pins.keys()
        .filter(|(fixture, pair)| {
            !fixtures.iter().any(|f| &f.name == fixture) || !PAIRS.iter().any(|p| p.0 == pair)
        })
        .cloned()
        .collect()
}

// ── judging a record ────────────────────────────────────────────────────────

/// The strings of `a` that `b` does not have as often.
fn missing(a: &[String], b: &[String]) -> Vec<String> {
    let mut left = b.to_vec();
    a.iter()
        .filter(|x| match left.iter().position(|y| y == *x) {
            Some(i) => {
                left.swap_remove(i);
                false
            }
            None => true,
        })
        .cloned()
        .collect()
}

/// Every fault of one fixture's record, and what its pairs came to.
#[derive(Debug, Default)]
pub struct Judged {
    /// A difference (or refusal) that is not pinned.
    pub unpinned: Vec<String>,
    /// A pin that no longer occurs.
    pub stale: Vec<String>,
    /// A differing line that meets no class.
    pub unclassed: Vec<String>,
    /// A line only one side has that the input did not print (outside W4).
    pub invented: Vec<String>,
    /// What `check_alone` and `check_bytes` say about our output.
    pub alone: Vec<String>,
    /// `(pair, outcome, classes of its differing lines)`.
    pub results: Vec<(&'static str, Outcome, BTreeSet<Class>)>,
}

impl Judged {
    pub fn faults(&self) -> Vec<&String> {
        self.unpinned
            .iter()
            .chain(&self.stale)
            .chain(&self.unclassed)
            .chain(&self.invented)
            .chain(&self.alone)
            .collect()
    }
}

pub fn judge_fixture(fx: &Fixture, rec: &Record, pins: &Pins, read_fails: &[ReadFail]) -> Judged {
    let mut j = Judged::default();
    let family = family_of(fx.ext);
    let input = rec.section("input").expect("an input section");
    for (pair, ours, policy, _) in PAIRS {
        let refusal = || match exif_core::strip(&fx.bytes, policy) {
            Err(e) => refusal_name(&e),
            Ok(_) => "it strips".to_string(),
        };
        let outcome = compare(&fx.name, rec, pair, &refusal, read_fails);
        let pin = pins.get(&(fx.name.clone(), pair.to_string()));
        let at = format!("{} {pair}", fx.name);
        if let Some(o) = rec.section(ours) {
            j.alone
                .extend(check_alone(&at, pair, family, &o.lines, &input.lines));
            j.alone.extend(check_bytes(&at, pair, fx, o));
        }
        let mut classes = BTreeSet::new();
        match (&outcome, pin) {
            (Outcome::Differ { ours, theirs }, _) => {
                let (pin_ours, pin_theirs) = match pin {
                    Some(Pin::Differ { ours, theirs }) => (ours.clone(), theirs.clone()),
                    Some(p) => {
                        j.stale.push(format!("{at}: stale pin {p:?}"));
                        (Vec::new(), Vec::new())
                    }
                    None => (Vec::new(), Vec::new()),
                };
                for (side, who, lines, pinned) in [
                    (Side::Ours, "only we have", ours, &pin_ours),
                    (Side::Theirs, "only ExifTool has", theirs, &pin_theirs),
                ] {
                    let have: Vec<String> = lines.iter().map(Line::text).collect();
                    for l in missing(&have, pinned) {
                        j.unpinned
                            .push(format!("{at}: unpinned difference, {who}: {l}"));
                    }
                    for l in missing(pinned, &have) {
                        j.stale
                            .push(format!("{at}: stale pin, no longer {who}: {l}"));
                    }
                    for l in lines {
                        let class = class_of(l, side, pair, family);
                        match class {
                            Some(c) => {
                                classes.insert(c);
                            }
                            None => j
                                .unclassed
                                .push(format!("{at}: no class for a line {who}: {}", l.text())),
                        }
                    }
                    // Neither tool is credited with a line it made up (AC5).
                    // A W4 warning is about bytes only we keep, so the input
                    // prints it about different ones.
                    let checked: Vec<Line> = lines
                        .iter()
                        .filter(|l| class_of(l, side, pair, family) != Some(Class::W4))
                        .cloned()
                        .collect();
                    for l in minus(&checked, &input.lines) {
                        j.invented.push(format!(
                            "{at}: {who} a line the input does not print: {}",
                            l.text()
                        ));
                    }
                }
            }
            (Outcome::WeRefuse(v), pin) => {
                check_refusal(&mut j, &at, "we-refuse", v, pin);
            }
            (Outcome::ExiftoolRefuses(line), pin) => {
                check_refusal(&mut j, &at, "exiftool-refuses", line, pin);
            }
            (_, Some(p)) => {
                j.stale.push(format!(
                    "{at}: stale pin {p:?} (the pair now gives {outcome:?})"
                ));
            }
            (_, None) => {}
        }
        j.results.push((pair, outcome, classes));
    }
    j
}

fn check_refusal(j: &mut Judged, at: &str, who: &str, detail: &str, pin: Option<&Pin>) {
    let want = Pin::Refused {
        who: who.to_string(),
        detail: detail.to_string(),
    };
    if pin == Some(&want) {
        return;
    }
    j.unpinned
        .push(format!("{at}: unpinned outcome, {who}: {detail}"));
    if let Some(p) = pin {
        j.stale.push(format!("{at}: stale pin {p:?}"));
    }
}

/// The digest of one of our sections against today's output bytes.
pub fn check_digest(fixture: &str, section: &Section, bytes: &[u8]) -> Result<(), String> {
    let (len, digest) = section.output.ok_or_else(|| {
        format!(
            "{fixture} under {}: the record has no output line",
            section.name
        )
    })?;
    if bytes.len() != len || fnv1a64(bytes) != digest {
        return Err(format!(
            "{fixture} under {}: the writer's output is {} bytes, digest {:016x}; the record read \
             {len} bytes, digest {digest:016x}",
            section.name,
            bytes.len(),
            fnv1a64(bytes)
        ));
    }
    Ok(())
}
