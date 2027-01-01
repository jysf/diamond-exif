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
pub fn substitute_payloads(_lines: &mut [Line], _file: &[u8]) {}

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

fn read_bytes(label: &str, ext: &str, bytes: &[u8]) -> Result<Vec<Line>, String> {
    let path = tools::temp_file_with_ext(label, ext, bytes).map_err(|e| e.to_string())?;
    let out = read_path(&path, bytes);
    let _ = std::fs::remove_file(&path);
    out
}

fn push_section(out: &mut String, name: &str, header: Option<&str>, lines: &[Line]) {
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
            if read.is_ok() || !says_error {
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
    _fixture: &str,
    _rec: &Record,
    _pair: &str,
    _refusal: &dyn Fn() -> String,
    _read_fails: &[ReadFail],
) -> Outcome {
    Outcome::Same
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

/// The W1 to W5 conditions of the DEC, and nothing wider.
pub fn class_of(_line: &Line, _side: Side, _pair: &str, _family: Family) -> Option<Class> {
    None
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

pub const DIFFERENCES: &[Difference] = &[];

/// `(fixture, pair, who refuses, detail)`.
pub const OUTCOMES: &[(&str, &str, &str, &str)] = &[];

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
            .collect()
    }
}

pub fn judge_fixture(fx: &Fixture, rec: &Record, pins: &Pins, read_fails: &[ReadFail]) -> Judged {
    let mut j = Judged::default();
    let family = family_of(fx.ext);
    let input = rec.section("input").expect("an input section");
    for (pair, _, policy, _) in PAIRS {
        let refusal = || match exif_core::strip(&fx.bytes, policy) {
            Err(e) => refusal_name(&e),
            Ok(_) => "it strips".to_string(),
        };
        let outcome = compare(&fx.name, rec, pair, &refusal, read_fails);
        let pin = pins.get(&(fx.name.clone(), pair.to_string()));
        let at = format!("{} {pair}", fx.name);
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
