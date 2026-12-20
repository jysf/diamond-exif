//! The ExifTool records of the placed Exif block, and their replay (SPEC-026).
//!
//! One file per recorded shape in `tests/oracle-fixtures/exiftool-exif-block/`,
//! written by `examples/oracle_record.rs` (`just oracle-record`), judged by
//! `tests/exif_block_oracle.rs` with no ExifTool:
//!
//! ```text
//! # exiftool 13.55
//! # args: -a -G1 -s -n -H -u -ec -Warning -ExifIFD:All -GPS:All -InteropIFD:All
//! # shape: every-type/le
//! ## source
//! # input: <len> <fnv1a64, 16 hex digits>     (or `# not run: <reason>`)
//! # filetype: <FileTypeExtension, `-` if empty>   (SPEC-074; not for `# not run`)
//! # error: <Error, `-` if empty>
//! <ExifTool's lines for the source, the file header line removed>
//! ## placed same 8
//! # output: <len> <fnv1a64>                   (or `# refused: <Display>`)
//! # filetype: <...>                            (after `# output:` only)
//! # error: <...>
//! <lines>
//! ## placed same 1000
//! ## placed other 8
//! ## placed other 1000
//! ```
//!
//! `same` is the block in the source's own byte order, `other` the opposite;
//! the number is the base the test placer put the block at. A record never
//! holds the omissions: replay recomputes them from the library, so the judge
//! compares ExifTool's recorded reading with what the library says it leaves
//! out NOW. Replay also recomputes the bytes each reading was made from and
//! fails on a length or digest that differs, so a record cannot vouch for bytes
//! the library no longer makes (the SPEC-039 lesson).
//!
//! `#[path]`-included after `exif_block_judge.rs`, `exif_block_place.rs`,
//! `exif_block_shapes.rs`, `strip_shapes.rs`, `tiff_shapes.rs` and `tools.rs`.
//! ExifTool is run, never read or linked; never with `-m` (DEC-023).

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;
use std::time::Duration;

use crate::exif_block_judge::{
    judge, omitted_of, parse_lines, read_block_text, source_not_run, Line, NOT_RUN_REASON,
    SELECTORS,
};
use crate::exif_block_place::place;
use crate::exif_block_shapes::{grid, order_shapes, Expect, Shape};
use crate::tools;
use exif_core::reader::ByteOrder;
use exif_core::write::{exif_block, BlockOptions, OmitReason};

/// The record directory, relative to the repository root.
pub const RECORD_DIR: &str = "tests/oracle-fixtures/exiftool-exif-block";

/// The recorder stops, rather than trimming on its own, above this many bytes.
pub const SIZE_LIMIT: u64 = 1_500_000;

/// The two bases every shape is placed at.
pub const BASES: [u32; 2] = [8, 1000];

/// Wall-clock limit of one ExifTool run (one shape's files).
pub const RUN_LIMIT: Duration = Duration::from_secs(60);

/// 64-bit FNV-1a, written out (no dependency, DEC-023 rule 1). The same
/// function as `i3_records::fnv1a64`; that module is not included here.
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn digest_text(bytes: &[u8]) -> String {
    format!("{} {:016x}", bytes.len(), fnv1a64(bytes))
}

// ── The recorded set ───────────────────────────────────────────────────────

/// The SPEC-025 grid, a DNG and a JPEG's Exif blob, each in both byte orders.
pub fn all_shapes() -> Vec<Shape> {
    let mut v = grid();
    for be in [false, true] {
        let tag = if be { "be" } else { "le" };
        v.push(Shape {
            name: format!("dng/{tag}"),
            bytes: crate::tiff_shapes::dng(be).bytes,
            expect: Expect::Block,
        });
        v.push(Shape {
            name: format!("jpeg-exif-blob/{tag}"),
            bytes: crate::strip_shapes::full_tiff(be),
            expect: Expect::Block,
        });
    }
    v
}

/// The families of `order_shapes()` that are recorded: `every-type`,
/// `precedence`, `precedence-9286-type13`, `cfa-*`, `unicode-*` and
/// `oecf-sfr-dsd` (added at verify round 1: it carries OECF, SFR and
/// DeviceSettingDescription, the `ByteOrder` omissions). Only the per-row table
/// shapes (`row-kept-*`, `row-masked-*`) stay live only.
fn recorded_family(name: &str) -> bool {
    name.starts_with("every-type/")
        || name.starts_with("oecf-sfr-dsd/")
        || name.starts_with("precedence/")
        || name.starts_with("precedence-9286-type13/")
        || name.starts_with("cfa-")
        || name.starts_with("unicode-")
}

/// Shapes of `all_shapes()` that are never recorded (question
/// `exif-block-records-over-size-limit`, answered 2026-12-01). `shared-2k-x1000`
/// holds 1,000 entries sharing one 2 KiB value, and ExifTool prints each in
/// full, so its record is 10.5 MB per source order. It stays in the live test,
/// which compares its values in full.
pub const NOT_RECORDED: [&str; 1] = ["shared-2k-x1000/"];

/// Every shape of `all_shapes()` that builds, less [`NOT_RECORDED`], plus the
/// recorded families of `order_shapes()`, in both source orders.
pub fn recorded_shapes() -> &'static [Shape] {
    static SET: OnceLock<Vec<Shape>> = OnceLock::new();
    SET.get_or_init(|| {
        let mut v: Vec<Shape> = all_shapes()
            .into_iter()
            .filter(|s| s.expect == Expect::Block)
            .filter(|s| !NOT_RECORDED.iter().any(|p| s.name.starts_with(p)))
            .collect();
        v.extend(
            order_shapes()
                .into_iter()
                .filter(|s| s.expect == Expect::Block && recorded_family(&s.name)),
        );
        let names: BTreeSet<String> = v.iter().map(|s| file_name(&s.name)).collect();
        assert_eq!(names.len(), v.len(), "two shapes share a record file name");
        v
    })
}

/// A shape's record file name: `/` becomes `-` (`every-type/le` is
/// `every-type-le.txt`).
pub fn file_name(shape: &str) -> String {
    format!("{}.txt", shape.replace('/', "-"))
}

// ── What the library makes ─────────────────────────────────────────────────

/// One placed block, or the typed refusal of its order.
pub struct PlannedSection {
    /// `placed same 8`, `placed other 1000`, or `placed other` when refused.
    pub name: String,
    pub same_order: bool,
    /// The placed file, or the refusal's `Display`.
    pub placed: Result<Vec<u8>, String>,
    /// What the library leaves out of this block, as ExifTool names it.
    pub omitted: BTreeSet<(String, String)>,
    /// Facts about the block, for the coverage asserts.
    pub facts: BlockFacts,
}

#[derive(Clone, Debug, Default)]
pub struct BlockFacts {
    pub block_be: bool,
    pub empty: bool,
    pub has_exif: bool,
    pub has_gps: bool,
    pub byte_order_omissions: usize,
}

pub struct Planned {
    pub source_be: bool,
    pub sections: Vec<PlannedSection>,
}

/// Builds `shape` in its own order and in the other, writes and places each at
/// both bases. A shape that does not build in its own order, or a block that
/// does not write, is an error: the recorded set holds shapes that build.
pub fn plan_shape(shape: &Shape) -> Result<Planned, String> {
    let own = exif_block(&shape.bytes, &BlockOptions::new())
        .map_err(|e| format!("{}: expected a block, got {e}", shape.name))?;
    let source_be = own.source_byte_order() == ByteOrder::Big;
    let other_order = match own.byte_order() {
        ByteOrder::Big => ByteOrder::Little,
        _ => ByteOrder::Big,
    };
    let mut sections = Vec::new();
    let other = exif_block(
        &shape.bytes,
        &BlockOptions::new().with_byte_order(other_order),
    );
    for (label, same_order, plan) in [("same", true, Ok(own)), ("other", false, other)] {
        match plan {
            Ok(plan) => {
                let block_be = plan.byte_order() == ByteOrder::Big;
                let facts = BlockFacts {
                    block_be,
                    empty: plan.is_empty(),
                    has_exif: plan.exif_position().is_some(),
                    has_gps: plan.gps_position().is_some(),
                    byte_order_omissions: plan
                        .omissions()
                        .iter()
                        .filter(|o| o.reason() == OmitReason::ByteOrder)
                        .count(),
                };
                let omitted = omitted_of(plan.omissions());
                for base in BASES {
                    let block = plan
                        .write(base)
                        .map_err(|e| format!("{} {label} at {base}: {e}", shape.name))?;
                    let placed = place(
                        block_be,
                        base,
                        &block,
                        plan.exif_position(),
                        plan.gps_position(),
                    );
                    sections.push(PlannedSection {
                        name: format!("placed {label} {base}"),
                        same_order,
                        placed: Ok(placed),
                        omitted: omitted.clone(),
                        facts: facts.clone(),
                    });
                }
            }
            Err(e) if !same_order => sections.push(PlannedSection {
                name: "placed other".to_string(),
                same_order,
                placed: Err(e.to_string()),
                omitted: BTreeSet::new(),
                facts: BlockFacts::default(),
            }),
            Err(e) => return Err(format!("{}: {e}", shape.name)),
        }
    }
    Ok(Planned {
        source_be,
        sections,
    })
}

// ── The record ─────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceRec {
    NotRun(String),
    Input {
        len: usize,
        digest: u64,
        /// The `# filetype:` lines, in order. A record holds exactly one; a list
        /// so a missing or a doubled line is something the check can see.
        filetype: Vec<String>,
        /// The `# error:` lines, as `filetype`.
        error: Vec<String>,
        lines: Vec<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionRec {
    pub name: String,
    /// `# output: <len> <fnv1a64>`
    pub output: Option<(usize, u64)>,
    /// `# refused: <Display>`
    pub refused: Option<String>,
    /// The `# filetype:` lines (SPEC-074), as in [`SourceRec::Input`].
    pub filetype: Vec<String>,
    /// The `# error:` lines.
    pub error: Vec<String>,
    pub lines: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub version: String,
    pub args: String,
    pub shape: String,
    pub source: SourceRec,
    pub sections: Vec<SectionRec>,
}

/// The `args:` line every record carries.
pub fn args_line() -> String {
    SELECTORS.join(" ")
}

impl Record {
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "# exiftool {}\n# args: {}\n# shape: {}\n## source\n",
            self.version, self.args, self.shape
        );
        match &self.source {
            SourceRec::NotRun(why) => out.push_str(&format!("# not run: {why}\n")),
            SourceRec::Input {
                len,
                digest,
                filetype,
                error,
                lines,
            } => {
                out.push_str(&format!("# input: {len} {digest:016x}\n"));
                push_evidence(&mut out, filetype, error);
                for l in lines {
                    out.push_str(l);
                    out.push('\n');
                }
            }
        }
        for s in &self.sections {
            out.push_str(&format!("## {}\n", s.name));
            match (&s.output, &s.refused) {
                (Some((len, digest)), _) => {
                    out.push_str(&format!("# output: {len} {digest:016x}\n"));
                }
                (None, Some(why)) => out.push_str(&format!("# refused: {why}\n")),
                (None, None) => {}
            }
            if s.output.is_some() {
                push_evidence(&mut out, &s.filetype, &s.error);
            }
            for l in &s.lines {
                out.push_str(l);
                out.push('\n');
            }
        }
        out
    }
}

/// The `# filetype:` then the `# error:` lines, each as many times as the
/// record holds them (one, unless a red test made it otherwise).
fn push_evidence(out: &mut String, filetype: &[String], error: &[String]) {
    for v in filetype {
        out.push_str(&format!("# filetype: {v}\n"));
    }
    for v in error {
        out.push_str(&format!("# error: {v}\n"));
    }
}

fn parse_digest(rest: &str) -> Result<(usize, u64), String> {
    let (len, hex) = rest
        .split_once(' ')
        .ok_or_else(|| format!("malformed digest line {rest:?}"))?;
    Ok((
        len.parse().map_err(|_| format!("bad length in {rest:?}"))?,
        u64::from_str_radix(hex, 16).map_err(|_| format!("bad digest in {rest:?}"))?,
    ))
}

pub fn parse_record(text: &str) -> Result<Record, String> {
    let mut version = None;
    let mut args = None;
    let mut shape = None;
    let mut source: Option<SourceRec> = None;
    let mut sections: Vec<SectionRec> = Vec::new();
    // Which part the next line belongs to: the header, the source, a section.
    let mut in_source = false;
    for l in text.lines() {
        if let Some(name) = l.strip_prefix("## ") {
            if name == "source" {
                in_source = true;
            } else {
                in_source = false;
                sections.push(SectionRec {
                    name: name.to_string(),
                    output: None,
                    refused: None,
                    filetype: Vec::new(),
                    error: Vec::new(),
                    lines: Vec::new(),
                });
            }
        } else if in_source {
            if let Some(why) = l.strip_prefix("# not run: ") {
                source = Some(SourceRec::NotRun(why.to_string()));
            } else if let Some(d) = l.strip_prefix("# input: ") {
                let (len, digest) = parse_digest(d)?;
                source = Some(SourceRec::Input {
                    len,
                    digest,
                    filetype: Vec::new(),
                    error: Vec::new(),
                    lines: Vec::new(),
                });
            } else if let Some(SourceRec::Input {
                filetype,
                error,
                lines,
                ..
            }) = &mut source
            {
                // The evidence lines come before the generic listing line.
                if let Some(v) = l.strip_prefix("# filetype: ") {
                    filetype.push(v.to_string());
                } else if let Some(v) = l.strip_prefix("# error: ") {
                    error.push(v.to_string());
                } else {
                    lines.push(l.to_string());
                }
            } else {
                return Err(format!("source line {l:?} before `# input:`"));
            }
        } else if let Some(s) = sections.last_mut() {
            if let Some(d) = l.strip_prefix("# output: ") {
                s.output = Some(parse_digest(d)?);
            } else if let Some(why) = l.strip_prefix("# refused: ") {
                s.refused = Some(why.to_string());
            } else if let Some(v) = l.strip_prefix("# filetype: ") {
                s.filetype.push(v.to_string());
            } else if let Some(v) = l.strip_prefix("# error: ") {
                s.error.push(v.to_string());
            } else {
                s.lines.push(l.to_string());
            }
        } else if let Some(v) = l.strip_prefix("# exiftool ") {
            version = Some(v.to_string());
        } else if let Some(a) = l.strip_prefix("# args: ") {
            args = Some(a.to_string());
        } else if let Some(s) = l.strip_prefix("# shape: ") {
            shape = Some(s.to_string());
        } else {
            return Err(format!("unexpected header line {l:?}"));
        }
    }
    Ok(Record {
        version: version.ok_or("no `# exiftool` line")?,
        args: args.ok_or("no `# args:` line")?,
        shape: shape.ok_or("no `# shape:` line")?,
        source: source.ok_or("no `## source` section")?,
        sections,
    })
}

// ── The read-succeeded check (SPEC-074) ────────────────────────────────────

/// A reading ExifTool could not make as the expected type: (shape, section,
/// `FileTypeExtension`, `Error`), as the record holds them. The two sources of
/// `no-ifd0` are TIFF-like data after an unknown 0-byte header, which ExifTool
/// reports as a `File format error` and prints no type for. Their placed files
/// read as `tif`. `exif_block_read_fails_is_exactly_the_failed_readings` requires
/// this to be exactly the readings that are not read-succeeded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadFail {
    pub shape: &'static str,
    pub section: &'static str,
    pub filetype: &'static str,
    pub error: &'static str,
}

pub const EXIF_BLOCK_READ_FAILS: [ReadFail; 2] = [
    ReadFail {
        shape: "no-ifd0/le",
        section: "source",
        filetype: "-",
        error: "File format error",
    },
    ReadFail {
        shape: "no-ifd0/be",
        section: "source",
        filetype: "-",
        error: "File format error",
    },
];

/// The `FileTypeExtension` ExifTool must give a reading: `dng` for the source
/// of a `dng/` shape, `tif` for every other source and every placed section
/// (a placed DNG is a TIFF: measured at SPEC-074 design).
pub fn expected_type(shape: &str, section: &str) -> &'static str {
    if section == "source" && shape.starts_with("dng/") {
        "dng"
    } else {
        "tif"
    }
}

/// One run section's evidence.
pub struct Reading<'a> {
    pub section: String,
    pub expected: &'static str,
    pub filetype: &'a [String],
    pub error: &'a [String],
}

/// Every section ExifTool was run on in `rec`: the source (unless `# not run`)
/// and each placed section with an `# output:`.
pub fn readings(rec: &Record) -> Vec<Reading<'_>> {
    let mut out = Vec::new();
    if let SourceRec::Input {
        filetype, error, ..
    } = &rec.source
    {
        out.push(Reading {
            section: "source".to_string(),
            expected: expected_type(&rec.shape, "source"),
            filetype,
            error,
        });
    }
    for s in rec.sections.iter().filter(|s| s.output.is_some()) {
        out.push(Reading {
            section: s.name.clone(),
            expected: expected_type(&rec.shape, &s.name),
            filetype: &s.filetype,
            error: &s.error,
        });
    }
    out
}

/// Whether ExifTool read the file as `expected` with no error.
pub fn read_succeeded(expected: &str, filetype: &str, error: &str) -> bool {
    filetype == expected && error == "-"
}

/// The check on one reading: exactly one `# filetype:` and one `# error:` line,
/// and either read-succeeded or exactly its `exempt` row. Every message starts
/// `exif_block_read:` and names the shape and the section.
pub fn check_reading(
    shape: &str,
    section: &str,
    expected: &str,
    filetype: &[String],
    error: &[String],
    exempt: &[ReadFail],
) -> Result<(), String> {
    let who = format!("exif_block_read: {shape} {section}");
    for (label, lines) in [("filetype", filetype), ("error", error)] {
        if lines.is_empty() {
            return Err(format!("{who}: has no `# {label}:` line"));
        }
        if lines.len() > 1 {
            return Err(format!(
                "{who}: has {} `# {label}:` lines, expected one",
                lines.len()
            ));
        }
    }
    let ft = filetype.first().map_or("", String::as_str);
    let err = error.first().map_or("", String::as_str);
    let mut why: Vec<String> = Vec::new();
    if ft != expected {
        why.push(format!("filetype {ft:?} is not {expected:?}"));
    }
    if err != "-" {
        why.push(format!("error {err:?} is not \"-\""));
    }
    if why.is_empty() {
        return Ok(());
    }
    match exempt
        .iter()
        .find(|r| r.shape == shape && r.section == section)
    {
        Some(row) if row.filetype == ft && row.error == err => Ok(()),
        Some(row) => Err(format!(
            "{who}: {}; its EXIF_BLOCK_READ_FAILS row says filetype {:?}, error {:?}",
            why.join("; "),
            row.filetype,
            row.error
        )),
        None => Err(format!("{who}: not read-succeeded: {}", why.join("; "))),
    }
}

/// [`check_reading`] on every run section of `rec`, against
/// [`EXIF_BLOCK_READ_FAILS`].
pub fn check_read_evidence(rec: &Record) -> Vec<String> {
    readings(rec)
        .iter()
        .filter_map(|r| {
            check_reading(
                &rec.shape,
                &r.section,
                r.expected,
                r.filetype,
                r.error,
                &EXIF_BLOCK_READ_FAILS,
            )
            .err()
        })
        .collect()
}

// ── Replay ─────────────────────────────────────────────────────────────────

/// What replay found in one record, for the coverage summary and asserts.
#[derive(Clone, Debug)]
pub struct Checked {
    pub shape: String,
    pub source_be: bool,
    pub sections: Vec<CheckedSection>,
}

#[derive(Clone, Debug)]
pub struct CheckedSection {
    pub name: String,
    pub same_order: bool,
    pub facts: BlockFacts,
    /// The placed file's entries (warnings not counted).
    pub entries: usize,
    /// Whether the placed reading holds an `InteropIFD` entry.
    pub interop_entries: bool,
}

/// Replays one record without ExifTool:
/// 1. the shape is rebuilt and its length and digest must equal `# input`;
/// 2. the block is built, written and placed in each order at each base, and
///    its length and digest must equal `# output`; a section for a refused
///    block, or none for one that builds, is a failure;
/// 3. the judge runs on the recorded lines with the omissions just computed.
///
/// A section whose digest is wrong is not judged: its lines describe other
/// bytes. Every message names the shape and the section.
pub fn check_record(text: &str) -> Result<Checked, Vec<String>> {
    let rec = parse_record(text).map_err(|e| vec![format!("record: {e}")])?;
    let name = rec.shape.clone();
    let shape = recorded_shapes()
        .iter()
        .find(|s| s.name == name)
        .ok_or_else(|| vec![format!("{name}: not in the recorded set")])?;
    let mut failures: Vec<String> = Vec::new();
    if rec.args != args_line() {
        failures.push(format!(
            "{name}: the record's args are {:?}, the judge's are {:?}",
            rec.args,
            args_line()
        ));
    }

    failures.extend(check_read_evidence(&rec));

    // 1. The source.
    let source_lines: Option<Vec<Line>> = match (&rec.source, source_not_run(&name)) {
        (SourceRec::NotRun(_), Some(_)) => None,
        (SourceRec::NotRun(_), None) => {
            failures.push(format!("{name} source: recorded as not run, but it is run"));
            None
        }
        (SourceRec::Input { .. }, Some(_)) => {
            failures.push(format!(
                "{name} source: recorded as run, but it is never run"
            ));
            None
        }
        (
            SourceRec::Input {
                len, digest, lines, ..
            },
            None,
        ) => {
            if (*len, *digest) != (shape.bytes.len(), fnv1a64(&shape.bytes)) {
                failures.push(format!(
                    "{name} source: the input is now {}, the record says {len} {digest:016x}",
                    digest_text(&shape.bytes)
                ));
            }
            Some(parse_lines(lines))
        }
    };

    // 2. The sections.
    let planned = match plan_shape(shape) {
        Ok(p) => p,
        Err(e) => {
            failures.push(e);
            return Err(failures);
        }
    };
    let mut checked = Vec::new();
    for ps in &planned.sections {
        let Some(rs) = rec.sections.iter().find(|s| s.name == ps.name) else {
            failures.push(format!(
                "{name} {}: the library now makes this section, the record has none",
                ps.name
            ));
            continue;
        };
        match (&ps.placed, rs.output, &rs.refused) {
            (Ok(bytes), Some((len, digest)), _) => {
                if (len, digest) != (bytes.len(), fnv1a64(bytes)) {
                    failures.push(format!(
                        "{name} {}: output digest differs: the library now places {}, the record says {len} {digest:016x}",
                        ps.name,
                        digest_text(bytes)
                    ));
                    continue;
                }
            }
            (Ok(_), None, _) => {
                failures.push(format!(
                    "{name} {}: the library now builds this block, the record has it refused",
                    ps.name
                ));
                continue;
            }
            (Err(_), None, Some(_)) => continue,
            (Err(why), _, _) => {
                failures.push(format!(
                    "{name} {}: the library now refuses this block ({why}), the record has an output",
                    ps.name
                ));
                continue;
            }
        }
        // 3. The judge.
        let placed = parse_lines(&rs.lines);
        if let Err(e) = judge(
            &name,
            &ps.name,
            ps.same_order,
            &ps.omitted,
            source_lines.as_deref(),
            &placed,
        ) {
            failures.extend(e);
        }
        checked.push(CheckedSection {
            name: ps.name.clone(),
            same_order: ps.same_order,
            facts: ps.facts.clone(),
            entries: placed.iter().filter(|l| l.2 != "Warning").count(),
            interop_entries: placed.iter().any(|l| l.0 == "InteropIFD"),
        });
    }
    for rs in &rec.sections {
        if !planned.sections.iter().any(|p| p.name == rs.name) {
            failures.push(format!(
                "{name} {}: the record has a section the library no longer makes",
                rs.name
            ));
        }
    }
    if failures.is_empty() {
        Ok(Checked {
            shape: name,
            source_be: planned.source_be,
            sections: checked,
        })
    } else {
        Err(failures)
    }
}

/// Every record file in `root`'s record directory, as (file name, text).
pub fn load_records(root: &Path) -> Vec<(String, String)> {
    let dir = root.join(RECORD_DIR);
    let mut out: Vec<(String, String)> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("read {}: {e}", dir.display()))
        .map(|e| e.expect("dir entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "txt"))
        .map(|p| {
            let name = p.file_name().expect("name").to_string_lossy().into_owned();
            let text = std::fs::read_to_string(&p).expect("read record");
            (name, text)
        })
        .collect();
    out.sort();
    out
}

// ── Recording ──────────────────────────────────────────────────────────────

/// ExifTool's text split by file (the part after the last `/` of each
/// `======== path` header), each file's lines as printed, the header removed.
/// ExifTool ends a multi-file run with a count line (`    N image files read`),
/// which belongs to no file and is dropped.
pub fn split_files(stdout: &str) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in stdout.lines() {
        if let Some(path) = line.strip_prefix("======== ") {
            let name = path.rsplit('/').next().unwrap_or(path).to_string();
            out.entry(name.clone()).or_default();
            current = Some(name);
            continue;
        }
        let is_count = line.trim_start().split_once(' ').is_some_and(|(n, rest)| {
            n.chars().all(|c| c.is_ascii_digit())
                && !n.is_empty()
                && rest.contains("file")
                && !line.starts_with('[')
        });
        if is_count {
            continue;
        }
        if let Some(name) = &current {
            out.entry(name.clone()).or_default().push(line.to_string());
        }
    }
    out
}

/// SPEC-074: ExifTool's own account of each of `paths`, from one run of
/// `exiftool -T -FileName -FileTypeExtension -Error <paths>` (no `-n`, no
/// `-s3`, never `-m`): file name to (`FileTypeExtension`, `Error`), each `-`
/// when ExifTool prints nothing for it. `-T` prints one row per file and no
/// header, so the rows are matched to files by the `FileName` column, never by
/// position; the exit status is not used. A row that is not three fields, or a
/// name that comes twice, is an error. The caller checks each file has a row.
pub fn evidence_run(paths: &[PathBuf]) -> Result<BTreeMap<String, (String, String)>, String> {
    let (last, rest) = paths.split_last().ok_or("evidence run: no files")?;
    let mut args: Vec<String> = ["-T", "-FileName", "-FileTypeExtension", "-Error"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    args.extend(rest.iter().map(|p| p.display().to_string()));
    let out = tools::run_tool_with_limit("exiftool", &args, last, RUN_LIMIT)
        .map_err(|e| format!("evidence run: {e:?}"))?;
    let text = tools::decode_lossless(&out.stdout);
    let mut rows = BTreeMap::new();
    for line in text.lines() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let fields: Vec<&str> = line.split('\t').collect();
        let [name, filetype, error] = fields.as_slice() else {
            return Err(format!(
                "evidence run: expected 3 tab-separated fields (FileName, FileTypeExtension, Error), got {line:?}"
            ));
        };
        let row = (filetype.to_string(), error.to_string());
        if rows.insert(name.to_string(), row).is_some() {
            return Err(format!("evidence run: two rows for {name}"));
        }
    }
    Ok(rows)
}

/// What [`check_live_batch`] found in one batch that passed.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct BatchCheck {
    /// Files checked: every file of the batch, so a caller can require it to be
    /// the number it wrote (a call that is skipped checks none).
    pub checked: usize,
    /// The sections that passed only through an `EXIF_BLOCK_READ_FAILS` row.
    pub by_row: Vec<String>,
}

/// The section of a live batch's file: `source` for `<n>_src.tif`, else the
/// suffix after `<n>_` with `.tif` removed (`b8`, `same_minimal`).
pub fn live_section(file_name: &str) -> String {
    let stem = file_name.strip_suffix(".tif").unwrap_or(file_name);
    let rest = stem.split_once('_').map_or(stem, |(_, r)| r);
    if rest == "src" {
        "source".to_string()
    } else {
        rest.to_string()
    }
}

/// SPEC-077: [`check_reading`] against [`EXIF_BLOCK_READ_FAILS`] on every file
/// of a batch, given ExifTool's account of them (`evidence`, from
/// [`evidence_run`]). A file with no row fails. Every failure is collected, each
/// starting `exif_block_read:`.
pub fn check_batch_evidence(
    shape: &str,
    files: &[PathBuf],
    evidence: &BTreeMap<String, (String, String)>,
) -> Result<BatchCheck, String> {
    let mut out = BatchCheck::default();
    let mut failures: Vec<String> = Vec::new();
    for path in files {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let section = live_section(&name);
        out.checked += 1;
        let Some((filetype, error)) = evidence.get(&name) else {
            failures.push(format!(
                "exif_block_read: {shape} {section}: the evidence run has no row for {name}"
            ));
            continue;
        };
        let expected = expected_type(shape, &section);
        match check_reading(
            shape,
            &section,
            expected,
            std::slice::from_ref(filetype),
            std::slice::from_ref(error),
            &EXIF_BLOCK_READ_FAILS,
        ) {
            Ok(()) => {
                if !read_succeeded(expected, filetype, error) {
                    out.by_row.push(format!("{shape} {section}"));
                }
            }
            Err(e) => failures.push(e),
        }
    }
    if failures.is_empty() {
        Ok(out)
    } else {
        Err(failures.join("\n"))
    }
}

/// SPEC-077: one evidence run over a live batch's files (before they are
/// removed), then [`check_batch_evidence`]. `shape` is the shape's name; each
/// file's section comes from its name ([`live_section`]).
pub fn check_live_batch(shape: &str, files: &[PathBuf]) -> Result<BatchCheck, String> {
    let evidence = evidence_run(files).map_err(|e| format!("exif_block_read: {shape}: {e}"))?;
    check_batch_evidence(shape, files, &evidence)
}

/// Runs ExifTool once over a shape's files (source, unless it is never run,
/// then each placed file) and builds its record. `dir` is a scratch directory
/// private to the caller; the files are removed after the run.
pub fn record_shape(
    shape: &Shape,
    index: usize,
    dir: &Path,
    version: &str,
) -> Result<Record, String> {
    let planned = plan_shape(shape)?;
    let never_run = source_not_run(&shape.name).is_some();
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    if !never_run {
        files.push((format!("{index:04}_src.tif"), shape.bytes.clone()));
    }
    for (i, ps) in planned.sections.iter().enumerate() {
        if let Ok(bytes) = &ps.placed {
            files.push((format!("{index:04}_s{i}.tif"), bytes.clone()));
        }
    }
    for (name, bytes) in &files {
        std::fs::write(dir.join(name), bytes).map_err(|e| format!("write {name}: {e}"))?;
    }
    let paths: Vec<_> = files.iter().map(|(n, _)| dir.join(n)).collect();
    let (last, rest) = paths.split_last().ok_or("no files")?;
    // ExifTool prints no `========` header for a single file, so there must be
    // at least two; the source and one placed file, or two placed files.
    if rest.is_empty() {
        return Err(format!("{}: only one file to read", shape.name));
    }
    // The judge's selectors, then a second `-j -b` run when the listing holds an
    // undecoded value (SPEC-050). Both runs read the files, so they are removed
    // only after `read_block_text` returns.
    let text = read_block_text(|selectors| {
        let mut args = selectors.to_vec();
        args.extend(rest.iter().map(|p| p.display().to_string()));
        tools::run_tool_with_limit("exiftool", &args, last, RUN_LIMIT)
            .map(|o| o.stdout)
            .map_err(|e| format!("{e:?}"))
    });
    // The evidence run reads the same files, in the same directory, before they
    // are removed.
    let evidence = evidence_run(&paths);
    for (name, _) in &files {
        let _ = std::fs::remove_file(dir.join(name));
    }
    let stdout = text.map_err(|e| format!("{}: {e}", shape.name))?;
    let evidence = evidence.map_err(|e| format!("{}: {e}", shape.name))?;
    let evidence_of = |name: &str| -> Result<(Vec<String>, Vec<String>), String> {
        let (filetype, error) = evidence
            .get(name)
            .ok_or_else(|| format!("{}: the evidence run has no row for {name}", shape.name))?;
        Ok((vec![filetype.clone()], vec![error.clone()]))
    };
    let mut by_file = split_files(&stdout);
    let mut take = |name: &str| -> Result<Vec<String>, String> {
        by_file
            .remove(name)
            .ok_or_else(|| format!("{}: ExifTool printed nothing for {name}", shape.name))
    };

    let source = if never_run {
        SourceRec::NotRun(NOT_RUN_REASON.to_string())
    } else {
        let src = format!("{index:04}_src.tif");
        let (filetype, error) = evidence_of(&src)?;
        SourceRec::Input {
            len: shape.bytes.len(),
            digest: fnv1a64(&shape.bytes),
            filetype,
            error,
            lines: take(&src)?,
        }
    };
    let mut sections = Vec::new();
    for (i, ps) in planned.sections.iter().enumerate() {
        sections.push(match &ps.placed {
            Ok(bytes) => {
                let file = format!("{index:04}_s{i}.tif");
                let (filetype, error) = evidence_of(&file)?;
                SectionRec {
                    name: ps.name.clone(),
                    output: Some((bytes.len(), fnv1a64(bytes))),
                    refused: None,
                    filetype,
                    error,
                    lines: take(&file)?,
                }
            }
            Err(why) => SectionRec {
                name: ps.name.clone(),
                output: None,
                refused: Some(why.clone()),
                filetype: Vec::new(),
                error: Vec::new(),
                lines: Vec::new(),
            },
        });
    }
    Ok(Record {
        version: version.to_string(),
        args: args_line(),
        shape: shape.name.clone(),
        source,
        sections,
    })
}

/// Records every shape of the recorded set, `threads` at a time, in the set's
/// order: (file name, text). The scratch directories are under the system
/// temp directory and removed afterwards.
pub fn record_all(version: &str, threads: usize) -> Result<Vec<(String, String)>, String> {
    let shapes = recorded_shapes();
    let next = AtomicUsize::new(0);
    let results: std::sync::Mutex<Vec<(usize, Result<Record, String>)>> =
        std::sync::Mutex::new(Vec::new());
    let root =
        std::env::temp_dir().join(format!("diamond-exif-block-record-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    std::thread::scope(|scope| {
        for t in 0..threads.max(1) {
            let (next, results, root) = (&next, &results, &root);
            scope.spawn(move || {
                let dir = root.join(format!("t{t}"));
                std::fs::create_dir_all(&dir).expect("scratch dir");
                loop {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    let Some(shape) = shapes.get(i) else {
                        break;
                    };
                    let r = record_shape(shape, i, &dir, version);
                    results.lock().expect("results").push((i, r));
                }
            });
        }
    });
    let _ = std::fs::remove_dir_all(&root);
    let mut done = results.into_inner().expect("results");
    done.sort_by_key(|(i, _)| *i);
    let mut out = Vec::new();
    for (i, r) in done {
        let rec = r?;
        out.push((file_name(&shapes[i].name), rec.to_text()));
    }
    Ok(out)
}
