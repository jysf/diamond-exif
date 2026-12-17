//! The oracle judge for HEIC metadata regions (SPEC-061, DEC-026), shared by
//! `tests/heic_items_oracle.rs` and `examples/oracle_record.rs`.
//!
//! Every fixture of `heic_item_shapes::rows()` is read by ExifTool
//! (`-a -G1 -s -IFD0:Artist -XMP-dc:Creator -ICC_Profile:ProfileDescription
//! -ICC_Profile2:ProfileDescription -GPSLatitude -Warning`) and by the
//! library (`heic::metadata::read_with`). Four checks, every failure naming
//! the fixture and the check:
//!
//! * J1: our reading (the Artists of the parsed Exif blocks, the `dc:creator`
//!   of each unencoded XMP region, the `desc` of each ICC region, the region
//!   counts) and our issue variants equal the row's hand-typed ones;
//! * J2: ExifTool's reading equals the row's hand-typed one;
//! * J3: the two agree, except on the rows of DEC-026's recorded differences,
//!   which must differ in the stated direction (we read at least as much).
//!   Only differences 9 and 10 may read less, and each must then count the
//!   unread item (`unread_items()` is not 0) and carry its named issue
//!   (`TooManyExifBlocks`, `ItemTooLarge`), unless the issue list is full or
//!   the walk halted;
//! * J4: each ExifTool warning is one the row names, and maps to the DEC-026
//!   issue the row names (or to "none" for the warning-only differences); each
//!   warning the row names is in the record.
//!
//! The record is `tests/oracle-fixtures/exiftool-heic-items/records.txt`.
//! ExifTool is run, never read or linked, and never given `-m` (DEC-023).
//!
//! The caller must declare `mod heic_item_shapes;`, `mod heic_shapes;` and
//! `mod tools;` at its crate root.

#![allow(dead_code)]

use crate::heic_item_shapes::{Ours, Rel, Row};
use crate::tools;

use exif_core::heic::metadata::read_with;
use exif_core::heic::metadata::HeicRegion;
use exif_core::tiff::tags::ARTIST;

// ── our reading ─────────────────────────────────────────────────────────────

/// The first `<rdf:li>` text of an XMP packet, if the bytes hold one.
pub fn xmp_creator(data: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(data).ok()?;
    let from = text.find("<rdf:li>")?.checked_add("<rdf:li>".len())?;
    let rest = text.get(from..)?;
    let to = rest.find("</rdf:li>")?;
    rest.get(..to).map(str::to_string)
}

fn be32(d: &[u8], at: usize) -> Option<usize> {
    let b = d.get(at..at.checked_add(4)?)?;
    Some(u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize)
}

/// The text of the `desc` tag of an ICC profile body, typed again from the
/// ICC specification (a tag table at 128, 12 bytes per tag, `desc` text type).
pub fn icc_description(body: &[u8]) -> Option<String> {
    let count = be32(body, 128)?;
    for i in 0..count.min(64) {
        let at = 132usize.checked_add(i.checked_mul(12)?)?;
        if body.get(at..at + 4)? != b"desc" {
            continue;
        }
        let off = be32(body, at + 4)?;
        let size = be32(body, at + 8)?;
        let tag = body.get(off..off.checked_add(size)?)?;
        if tag.get(..4)? != b"desc" {
            return None;
        }
        let n = be32(tag, 8)?;
        let text = tag.get(12..12usize.checked_add(n)?)?;
        let text = text.strip_suffix(&[0]).unwrap_or(text);
        return std::str::from_utf8(text).ok().map(str::to_string);
    }
    None
}

/// The variant name of an `Error` (its `Debug` text up to the first field).
pub fn variant_name(e: &exif_core::Error) -> String {
    let d = format!("{e:?}");
    d.chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect()
}

/// The library's reading of `bytes` under `read_with`, and its issue variants
/// (the HEIC layer, in order).
pub fn ours_reading(bytes: &[u8]) -> (Ours, Vec<String>) {
    let mut scratch = Vec::new();
    let m = read_with(bytes, &mut scratch).expect("a HEIC file");
    let mut ours = Ours::default();
    for b in m.exif_blocks() {
        if let Ok(c) = b.container() {
            let artist = c
                .ifd0()
                .and_then(|ifd| ifd.entry(ARTIST))
                .and_then(|e| c.ascii(e).ok())
                .and_then(|a| std::str::from_utf8(a.as_bytes()).ok().map(str::to_string));
            if let Some(a) = artist {
                ours.artists.push(a);
            }
        }
    }
    for r in m.regions() {
        match *r {
            HeicRegion::Xmp { data, encoding, .. } => {
                ours.xmp_regions += 1;
                if encoding.is_none() {
                    if let Some(c) = xmp_creator(data) {
                        ours.creators.push(c);
                    }
                }
            }
            HeicRegion::Icc { data, .. } => {
                ours.icc_regions += 1;
                if let Some(d) = icc_description(data) {
                    ours.icc.push(d);
                }
            }
            _ => {}
        }
    }
    ours.gps_milli = m.exif().and_then(|c| {
        let ifd = c.ifd_of_kind(exif_core::tiff::IfdKind::Gps)?;
        let rats = c.urationals(ifd.entry(2)?).ok()?;
        let f = |r: &exif_core::tiff::URational| f64::from(r.num) / f64::from(r.den.max(1));
        let deg = f(rats.first()?) + f(rats.get(1)?) / 60.0 + f(rats.get(2)?) / 3600.0;
        Some((deg * 1000.0).round() as i64)
    });
    ours.unread = m.unread_items();
    let issues = m
        .heic_issues()
        .iter()
        .map(|i| variant_name(i.error()))
        .collect();
    (ours, issues)
}

// ── ExifTool's reading ──────────────────────────────────────────────────────

/// What ExifTool prints for one file: its lines, decoded by `decode_lossless`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub lines: Vec<String>,
}

impl Reading {
    /// `(group, tag, value)` of each line.
    fn fields(&self) -> Vec<(String, String, String)> {
        self.lines
            .iter()
            .filter_map(|l| {
                let rest = l.strip_prefix('[')?;
                let (group, rest) = rest.split_once(']')?;
                let (tag, value) = rest.split_once(':')?;
                Some((
                    group.trim().to_string(),
                    tag.trim().to_string(),
                    value.trim().to_string(),
                ))
            })
            .collect()
    }

    fn values(&self, group: impl Fn(&str) -> bool, tag: &str) -> Vec<String> {
        self.fields()
            .into_iter()
            .filter(|(g, t, _)| group(g) && t == tag)
            .map(|(_, _, v)| v)
            .collect()
    }

    pub fn artists(&self) -> Vec<String> {
        self.values(|g| g == "IFD0", "Artist")
    }

    pub fn creators(&self) -> Vec<String> {
        self.values(|g| g == "XMP-dc", "Creator")
    }

    /// The `ProfileDescription` of `ICC_Profile`, then `ICC_Profile2`, ...
    /// ExifTool prints the second profile for both selectors that name it
    /// (`-ICC_Profile:` matches every `ICC_Profile` group by its family-0
    /// name), so a `(group, value)` pair is counted once.
    pub fn icc(&self) -> Vec<String> {
        let mut seen: Vec<(String, String)> = Vec::new();
        for (g, t, v) in self.fields() {
            if g.starts_with("ICC_Profile") && t == "ProfileDescription" {
                let key = (g, v);
                if !seen.contains(&key) {
                    seen.push(key);
                }
            }
        }
        seen.into_iter().map(|(_, v)| v).collect()
    }

    /// The first `GPSLatitude` in thousandths of a degree (`48 deg 51' 0.00" N`).
    pub fn gps_milli(&self) -> Option<i64> {
        let v = self
            .values(|g| g == "GPS", "GPSLatitude")
            .into_iter()
            .next()?;
        let (deg, rest) = v.split_once(" deg ")?;
        let (min, rest) = rest.split_once('\'')?;
        let sec = rest.trim().split('"').next()?.trim();
        let d: f64 = deg.trim().parse().ok()?;
        let m: f64 = min.trim().parse().ok()?;
        let s: f64 = sec.parse().ok()?;
        Some(((d + m / 60.0 + s / 3600.0) * 1000.0).round() as i64)
    }

    pub fn warnings(&self) -> Vec<String> {
        self.values(|_| true, "Warning")
    }
}

/// The selectors of the run.
const SELECTORS: [&str; 6] = [
    "-IFD0:Artist",
    "-XMP-dc:Creator",
    "-ICC_Profile:ProfileDescription",
    "-ICC_Profile2:ProfileDescription",
    "-GPSLatitude",
    "-Warning",
];

fn run_args() -> Vec<String> {
    let mut args: Vec<String> = ["-a", "-G1", "-s"]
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

/// Run ExifTool on the file at `path`. Success is the SPEC-058 rule: the run
/// exits 0 with empty stderr, and a second run, `-s3 -FileTypeExtension`, names
/// `heic`. Warnings are on stdout (`-Warning` is a requested tag). Every spawn
/// is killed after the `tools` time limit. Any failure is an `Err`.
///
/// `uninit_stderr` is the row's own declaration (`Row::uninit_stderr`): only
/// then are Perl's "Use of uninitialized value" stderr lines tolerated.
pub fn read_file(path: &std::path::Path, uninit_stderr: bool) -> Result<Reading, String> {
    let out1 = tools::run_tool("exiftool", &run_args(), path).map_err(|e| e.to_string())?;
    let out2 = tools::run_tool(
        "exiftool",
        &["-s3".to_string(), "-FileTypeExtension".to_string()],
        path,
    )
    .map_err(|e| e.to_string())?;
    let got_type = tools::decode_lossless(&out2.stdout);
    if got_type.trim() != "heic" {
        return Err(format!(
            "{}: exiftool reads the file as extension {:?}, not \"heic\"",
            path.display(),
            got_type.trim()
        ));
    }
    for (run, out) in [(1, &out1), (2, &out2)] {
        let stray = stray_stderr(&tools::decode_lossless(&out.stderr), uninit_stderr);
        if !out.status.success() || stray {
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

/// Whether `stderr` holds a line that fails the run. ExifTool's Perl prints
/// "Use of uninitialized value" lines for an `iloc` with an `offset_size` it
/// cannot use (SPEC-064 row O1); they are not ExifTool warnings (those are on
/// stdout, `-Warning`) and nothing is recorded from them. A row that declares
/// them (`tolerate_uninit`) may have them; on any other row they fail, and any
/// other stderr text fails on every row.
pub fn stray_stderr(stderr: &str, tolerate_uninit: bool) -> bool {
    stderr.lines().any(|l| {
        if l.trim().is_empty() {
            return false;
        }
        let tolerated = tolerate_uninit && l.starts_with("Use of uninitialized value");
        !tolerated
    })
}

/// Write `bytes` to a temp `.heic`, read it, remove it.
fn read_bytes(name: &str, bytes: &[u8], uninit_stderr: bool) -> Result<Reading, String> {
    let path = tools::temp_file_with_ext(name, "heic", bytes)
        .map_err(|e| format!("{name}: temp file: {e}"))?;
    let reading = read_file(&path, uninit_stderr);
    let _ = std::fs::remove_file(&path);
    reading.map_err(|e| format!("{name}: {e}"))
}

// ── the record ──────────────────────────────────────────────────────────────

/// The committed record: a header, then one `## <fixture>` section per fixture
/// holding ExifTool's lines. Needs ExifTool and nothing else.
pub fn record_text(version: &str, rows: &[Row]) -> Result<String, String> {
    let mut s = format!(
        "# command: {}\n# exiftool-version: {version}\n",
        command_line()
    );
    for row in rows {
        let reading = read_bytes(row.name, row.bytes(), row.uninit_stderr)?;
        s.push_str(&format!("## {}\n", row.name));
        for l in &reading.lines {
            s.push_str(l);
            s.push('\n');
        }
    }
    Ok(s)
}

/// A parsed record: `(fixture name, reading)` in file order.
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
        .join("tests/oracle-fixtures/exiftool-heic-items/records.txt")
}

// ── the judge ───────────────────────────────────────────────────────────────

fn is_prefix_of_all(small: &[String], big: &[String]) -> bool {
    small.iter().all(|s| big.contains(s))
}

/// The checks of one fixture. `ours` and `issues` are the library's reading
/// and issue variants; `got` is ExifTool's reading from the record.
pub fn judge(row: &Row, ours: &Ours, issues: &[String], got: &Reading) -> Result<(), String> {
    let mut bad: Vec<String> = Vec::new();
    let name = row.name;

    // J1: our reading and our issues.
    if ours != &row.ours {
        bad.push(format!(
            "{name}: J1 our reading: ours {ours:?}, want {:?}",
            row.ours
        ));
    }
    let want_issues: Vec<&str> = row.exp.issues.iter().map(|i| i.variant()).collect();
    if issues != want_issues {
        bad.push(format!(
            "{name}: J1 our issues: ours {issues:?}, want {want_issues:?}"
        ));
    }

    // J2: ExifTool's reading.
    let et = (got.artists(), got.creators(), got.icc());
    let want = (
        row.et.artists.clone(),
        row.et.creators.clone(),
        row.et.icc.clone(),
    );
    if et != want {
        bad.push(format!(
            "{name}: J2 ExifTool reading: (artists, creators, icc) {et:?}, want {want:?}"
        ));
    }
    if got.gps_milli() != row.et.gps_milli {
        bad.push(format!(
            "{name}: J2 ExifTool GPSLatitude: {:?} (thousandths of a degree), want {:?}",
            got.gps_milli(),
            row.et.gps_milli
        ));
    }

    // J3: agreement, or the recorded difference in its direction. It judges
    // the two readings themselves (ours from the library, ExifTool's from the
    // record), not the row's typed copies.
    let (e_art, e_cre, e_icc) = et;
    let same_icc = ours.icc == e_icc;
    match row.rel {
        Rel::Agree => {
            if ours.artists != e_art
                || ours.creators != e_cre
                || !same_icc
                || ours.gps_milli != got.gps_milli()
            {
                bad.push(format!(
                    "{name}: J3 agree: ours {ours:?} but ExifTool read artists {e_art:?}, creators {e_cre:?}, icc {e_icc:?}, gps {:?}",
                    got.gps_milli()
                ));
            }
        }
        Rel::OursReadsMore(n) => {
            let more = is_prefix_of_all(&e_art, &ours.artists) && ours.artists.len() > e_art.len();
            if !(more && ours.creators == e_cre && same_icc) {
                bad.push(format!(
                    "{name}: J3 difference {n}: want ours to read more Artists than ExifTool {e_art:?} and the rest equal, have ours {ours:?}, creators {e_cre:?}, icc {e_icc:?}"
                ));
            }
        }
        Rel::OursReadsLess(n) => {
            // Only differences 9 and 10 read less, each flagged by its issue.
            let named = match n {
                9 => Some("TooManyExifBlocks"),
                10 => Some("ItemTooLarge"),
                _ => None,
            };
            let subset = is_prefix_of_all(&ours.artists, &e_art)
                && is_prefix_of_all(&ours.creators, &e_cre)
                && same_icc
                && (ours.gps_milli == got.gps_milli() || ours.gps_milli.is_none());
            let less = ours.artists.len() < e_art.len()
                || ours.creators.len() < e_cre.len()
                || ours.gps_milli != got.gps_milli();
            match named {
                None => bad.push(format!(
                    "{name}: J3 difference {n}: only differences 9 and 10 may read less than ExifTool"
                )),
                Some(issue) => {
                    if !(subset && less) {
                        bad.push(format!(
                            "{name}: J3 difference {n}: want ours to read less than ExifTool (artists {e_art:?}, creators {e_cre:?}, gps {:?}) and nothing ExifTool does not, have ours {ours:?}",
                            got.gps_milli()
                        ));
                    }
                    // The count is required always: the issue list can be full or
                    // the walk halted, and then the named issue may be missing.
                    if ours.unread == 0 {
                        bad.push(format!(
                            "{name}: J3 difference {n}: ours reads less but unread_items() is 0"
                        ));
                    }
                    // The named issue is required as well, unless the list is
                    // full (it ends in `TooManyIssues`) or the walk halted.
                    let full = issues.last().is_some_and(|i| i == "TooManyIssues")
                        || issues
                            .iter()
                            .any(|i| i == "TooManyBoxes" || i == "TooManyItems");
                    if !full && !issues.iter().any(|i| i == issue) {
                        bad.push(format!(
                            "{name}: J3 difference {n}: ours reads less but its issues {issues:?} lack {issue}"
                        ));
                    }
                }
            }
        }
        Rel::LocatedNotDecoded(n) => {
            let located = ours.xmp_regions >= e_cre.len() && !e_cre.is_empty();
            if !(located && ours.creators != e_cre && ours.artists == e_art && same_icc) {
                bad.push(format!(
                    "{name}: J3 difference {n}: want ours to locate the XMP region without reading the creator ExifTool reads {e_cre:?}, have ours {ours:?}"
                ));
            }
        }
    }

    // J4: warnings.
    let warnings = got.warnings();
    for w in &warnings {
        match row.warns.iter().find(|(pat, _)| w.contains(pat)) {
            None => bad.push(format!(
                "{name}: J4 unmapped warning {w:?} (the row names {:?})",
                row.warns
            )),
            Some((_, issue)) => {
                if *issue != "none" && !issues.iter().any(|i| i == issue) {
                    bad.push(format!(
                        "{name}: J4 warning {w:?} maps to {issue}, which our issues {issues:?} lack"
                    ));
                }
            }
        }
    }
    for (pat, _) in &row.warns {
        if !warnings.iter().any(|w| w.contains(pat)) {
            bad.push(format!(
                "{name}: J4 the row names the warning {pat:?}, which the record lacks ({warnings:?})"
            ));
        }
    }

    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join("\n"))
    }
}

/// Judge a whole record: every fixture has a section; our reading is computed
/// from the fixture's bytes. All failures, one per line.
pub fn judge_record(text: &str, rows: &[Row]) -> Result<(), String> {
    let sections = parse_record(text)?;
    let names: Vec<&str> = sections.iter().map(|(n, _)| n.as_str()).collect();
    let want: Vec<&str> = rows.iter().map(|r| r.name).collect();
    if names != want {
        return Err(format!("record sections {names:?}, want {want:?}"));
    }
    let mut bad: Vec<String> = Vec::new();
    for (row, (_, got)) in rows.iter().zip(&sections) {
        let (ours, issues) = ours_reading(row.bytes());
        if let Err(e) = judge(row, &ours, &issues, got) {
            bad.push(e);
        }
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join("\n"))
    }
}
