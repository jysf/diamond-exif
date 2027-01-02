//! The records and judges of the oracle matrix (SPEC-093): every cell of
//! container x operation x condition, measured against ExifTool.
//!
//! Shared by `tests/oracle_matrix.rs` and `examples/oracle_record.rs`.
//! ExifTool is run, never read or linked, and never given `-m` (DEC-023).
//!
//! A record is one file per fixture, in the format of `write_records.rs`:
//! `## input`, then one section per preset we do not refuse (named for the
//! preset, with `# output: <len> <fnv1a64>`), then, outside HEIC, ExifTool's own
//! `## exiftool:all` and `## exiftool:gps:all`.
//!
//! Every list here is typed by hand. None is derived from the library's
//! categories: the library would then judge itself.

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use exif_core::audit::{audit, Category, ItemKind, RegionKind};
use exif_core::tiff::IfdKind;
use exif_core::{StripError, StripPolicy};

use crate::exif_layout::thumb_jpeg;
use crate::exiftool_write::{exiftool_write, fnv1a64, output_line, WriteResult, WRITE_OPS};
use crate::matrix_shapes::{is_tiff_file, MatrixFixture};
use crate::oracle_png as p;
use crate::write_records::{check_digest, push_section, read_path, Line, Record, ARGS};
use crate::{c2pa_shapes, tools};

pub const RECORD_DIR: &str = "tests/oracle-fixtures/exiftool-matrix";

/// The records by fixture name.
pub type Records = BTreeMap<String, Record>;

// ── making a record ─────────────────────────────────────────────────────────

/// The bytes ExifTool's offsets count from. In a PNG, ExifTool 13.55 prints an
/// offset inside `eXIf` from the start of that chunk's TIFF block; in the other
/// containers, from the start of the file.
fn offset_base<'a>(container: &str, file: &'a [u8]) -> &'a [u8] {
    if container != "png" {
        return file;
    }
    let mut at = 8usize;
    while let Some(head) = file.get(at..at + 8) {
        let len = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
        if &head[4..] == b"eXIf" {
            return file.get(at + 8..at + 8 + len).unwrap_or_default();
        }
        at += len + 12;
    }
    // No block, so no offset line either.
    &[]
}

/// ExifTool's reading of `bytes`, offsets replaced by what they point at.
fn read(label: &str, fx: &MatrixFixture, bytes: &[u8]) -> Result<Vec<Line>, String> {
    let path = tools::temp_file_with_ext(label, fx.ext, bytes).map_err(|e| e.to_string())?;
    let out = read_path(&path, offset_base(fx.container, bytes));
    let _ = std::fs::remove_file(&path);
    out
}

/// The record text of one fixture.
pub fn record_text(fx: &MatrixFixture, version: &str) -> Result<String, String> {
    let writes: Vec<String> = WRITE_OPS
        .iter()
        .map(|(_, op)| format!("exiftool {op} -o <out> <file>"))
        .collect();
    let writes = if fx.container == "heic" {
        "none (HEIC is read-only)".to_string()
    } else {
        writes.join("; ")
    };
    let mut out = format!(
        "# command: exiftool {} <file>\n# writes: {writes}\n# exiftool-version: {version}\n\
         # fixture: {}\n",
        ARGS.join(" "),
        fx.name
    );
    let lines = read(&format!("{}-input", fx.name), fx, &fx.bytes)?;
    push_section(&mut out, "input", None, &lines);
    for policy in StripPolicy::PRESETS {
        let Ok(stripped) = exif_core::strip(&fx.bytes, policy) else {
            continue;
        };
        let bytes = stripped.bytes();
        let label = format!("{}-{}", fx.name, policy.name());
        let lines = read(&label, fx, bytes)?;
        push_section(&mut out, policy.name(), Some(&output_line(bytes)), &lines);
    }
    if fx.container == "heic" {
        return Ok(out);
    }
    for (name, op) in WRITE_OPS {
        match exiftool_write(&format!("{}-w", fx.name), fx.ext, op, &fx.bytes) {
            WriteResult::Written(path) => {
                let read = std::fs::read(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|file| read(&format!("{}-et", fx.name), fx, &file));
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

/// `(name, text)` of every fixture, in order, one thread each.
pub fn record_all(fixtures: &[MatrixFixture], version: &str) -> Vec<(String, String)> {
    std::thread::scope(|scope| {
        let workers: Vec<_> = fixtures
            .iter()
            .map(|fx| {
                scope.spawn(move || {
                    let text =
                        record_text(fx, version).unwrap_or_else(|e| panic!("{}: {e}", fx.name));
                    (fx.name.clone(), text)
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|w| w.join().expect("record thread"))
            .collect()
    })
}

/// Did ExifTool's version line make it into the header?
pub fn version() -> Result<String, String> {
    tools::exiftool_version().map_err(|e| e.to_string())
}

// ── the cells ───────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Read,
    Strip(StripPolicy),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub container: String,
    pub op: Op,
    pub condition: String,
}

impl Cell {
    pub fn name(&self) -> String {
        let op = match self.op {
            Op::Read => "read",
            Op::Strip(policy) => policy.name(),
        };
        format!("{}/{op}/{}", self.container, self.condition)
    }

    pub fn fixture(&self) -> String {
        format!("{}-{}", self.container, self.condition)
    }
}

/// The product of the containers, the operations (read and each preset) and the
/// conditions.
pub fn cells(containers: &[&str], conditions: &[&str]) -> Vec<Cell> {
    let mut ops = vec![Op::Read];
    ops.extend(StripPolicy::PRESETS.map(Op::Strip));
    let mut out = Vec::new();
    for container in containers {
        for condition in conditions {
            for &op in &ops {
                out.push(Cell {
                    container: container.to_string(),
                    op,
                    condition: condition.to_string(),
                });
            }
        }
    }
    out
}

/// `(container, condition, refusal)`: every preset refuses these. TIFF and DNG
/// with C2PA: tag 0xCD41 is a carrier the walk does not read (DEC-013). HEIC is
/// read-only in M1.
pub const REFUSED: [(&str, &str, &str); 5] = [
    ("tiff", "c2pa", "Uneditable(HiddenPointer)"),
    ("dng", "c2pa", "Uneditable(HiddenPointer)"),
    ("heic", "icc", "Unsupported(Heic)"),
    ("heic", "c2pa", "Unsupported(Heic)"),
    ("heic", "thumb", "Unsupported(Heic)"),
];

pub fn pinned_refusal(container: &str, condition: &str) -> Option<&'static str> {
    REFUSED
        .iter()
        .find(|(c, k, _)| *c == container && *k == condition)
        .map(|(_, _, reason)| *reason)
}

/// The variant and reason of a refusal, without offsets.
pub fn refusal_text(e: &StripError) -> String {
    match e {
        StripError::Uneditable { reason, .. } => format!("Uneditable({reason:?})"),
        StripError::Unsupported { kind } => format!("Unsupported({kind:?})"),
        other => format!("{other:?}"),
    }
}

/// How many cells of each row of SPEC-093's table there are, and the cells
/// with neither a measurement nor a pin.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Coverage {
    pub read: usize,
    pub embedded_strip: usize,
    pub tiff_strip: usize,
    pub tiff_refused: usize,
    pub heic_refused: usize,
    pub faults: Vec<String>,
}

pub fn coverage(cells: &[Cell], records: &Records) -> Coverage {
    let mut c = Coverage::default();
    for cell in cells {
        let name = cell.name();
        let record = records.get(&cell.fixture());
        let read = |section: &str| {
            record
                .and_then(|r| r.section(section))
                .is_some_and(|s| !s.lines.is_empty())
        };
        match cell.op {
            Op::Read => {
                if read("input") {
                    c.read += 1;
                } else {
                    c.faults.push(format!("{name}: no measurement"));
                }
            }
            Op::Strip(policy) => {
                let pin = pinned_refusal(&cell.container, &cell.condition);
                let tiff = is_tiff_file(&cell.container);
                match (read(policy.name()), pin, record) {
                    (true, None, _) if tiff => c.tiff_strip += 1,
                    (true, None, _) => c.embedded_strip += 1,
                    (false, Some(_), Some(_)) if tiff => c.tiff_refused += 1,
                    (false, Some(_), Some(_)) => c.heic_refused += 1,
                    (true, Some(_), _) => c
                        .faults
                        .push(format!("{name}: pinned as refused, but measured")),
                    _ => c.faults.push(format!("{name}: no measurement")),
                }
            }
        }
    }
    c
}

// ── M1: the input holds its cell ────────────────────────────────────────────

/// The eleven tags every fixture holds, as ExifTool prints them.
pub const PROBES: [(&str, &str, &str); 11] = [
    ("GPS", "GPSLatitude", "10.51"),
    ("ExifIFD", "SerialNumber", "MxSerial"),
    ("ExifIFD", "DateTimeOriginal", "2024:05:06 07:08:08"),
    ("ExifIFD", "ISO", "200"),
    ("IFD0", "Make", "MxMake"),
    ("IFD0", "Model", "MxModel"),
    ("IFD0", "Orientation", "6"),
    ("IFD0", "Software", "MxSoft"),
    ("IFD0", "ModifyDate", "2024:05:06 07:08:09"),
    ("IFD0", "Artist", "MxArtist"),
    ("IFD0", "Copyright", "MxRights"),
];

/// The conditions ExifTool's lines show, by any line of the condition's group.
pub fn exiftool_conditions(lines: &[Line]) -> BTreeSet<&'static str> {
    lines
        .iter()
        .filter_map(|l| match l.group.as_str() {
            "ICC-header" | "ICC_Profile" => Some("icc"),
            "JUMBF" => Some("c2pa"),
            "IFD1" => Some("thumb"),
            _ if l.tag == "ThumbnailImage" => Some("thumb"),
            _ => None,
        })
        .collect()
}

pub fn judge_m1(at: &str, condition: &str, input: &[Line]) -> Vec<String> {
    let mut out = Vec::new();
    for (group, tag, value) in PROBES {
        let found: Vec<&str> = input
            .iter()
            .filter(|l| l.group == group && l.tag == tag)
            .map(|l| l.value.as_str())
            .collect();
        if found != [value] {
            out.push(format!(
                "{at}: M1: {group}:{tag} is {found:?}, wanted [{value:?}]"
            ));
        }
    }
    let has = |group: &str, tag: &str, value: Option<&str>| {
        input
            .iter()
            .any(|l| l.group == group && l.tag == tag && value.is_none_or(|v| l.value == v))
    };
    let shown = match condition {
        "icc" => has("ICC_Profile", "ProfileDescription", None),
        "c2pa" => has("JUMBF", "JUMDLabel", Some("c2pa")),
        "thumb" => has("IFD1", "ThumbnailImage", None),
        _ => false,
    };
    if !shown {
        out.push(format!("{at}: M1: the condition {condition} is not shown"));
    }
    for other in exiftool_conditions(input) {
        if other != condition {
            out.push(format!("{at}: M1: a second condition, {other}"));
        }
    }
    for l in input {
        if l.tag == "Warning" || l.tag == "Error" {
            out.push(format!("{at}: M1: {}", l.text()));
        }
    }
    out
}

// ── M2: read parity ─────────────────────────────────────────────────────────

/// `(group, tag)` to the values, in the form ExifTool's `-n` prints them.
pub type Tags = BTreeMap<(String, String), Vec<String>>;

/// What our audit lists of the tags and conditions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ours {
    pub tags: Tags,
    /// `icc`, `c2pa`, `jumbf` (a JUMBF box we do not call C2PA) or `thumb`, with
    /// the bytes.
    pub conditions: BTreeMap<&'static str, Vec<u8>>,
    /// The values of the entries with tag 0xCD41.
    pub tag_cd41: Vec<Vec<u8>>,
}

/// The probe a listed entry is.
fn probe_of(ifd: IfdKind, tag: u16) -> Option<(&'static str, &'static str)> {
    Some(match (ifd, tag) {
        (IfdKind::Gps, 0x0002) => ("GPS", "GPSLatitude"),
        (IfdKind::Exif, 0xA431) => ("ExifIFD", "SerialNumber"),
        (IfdKind::Exif, 0x9003) => ("ExifIFD", "DateTimeOriginal"),
        (IfdKind::Exif, 0x8827) => ("ExifIFD", "ISO"),
        (IfdKind::Ifd0, 0x010F) => ("IFD0", "Make"),
        (IfdKind::Ifd0, 0x0110) => ("IFD0", "Model"),
        (IfdKind::Ifd0, 0x0112) => ("IFD0", "Orientation"),
        (IfdKind::Ifd0, 0x0131) => ("IFD0", "Software"),
        (IfdKind::Ifd0, 0x0132) => ("IFD0", "ModifyDate"),
        (IfdKind::Ifd0, 0x013B) => ("IFD0", "Artist"),
        (IfdKind::Ifd0, 0x8298) => ("IFD0", "Copyright"),
        _ => return None,
    })
}

/// The value of a little-endian entry (every fixture block is little-endian, and
/// a strip keeps the byte order).
fn decode(field_type: u16, bytes: &[u8]) -> String {
    let u32_at = |at: usize| {
        bytes
            .get(at..at + 4)
            .map(|b| u32::from_le_bytes(b.try_into().expect("four bytes")))
    };
    match field_type {
        2 => {
            let text = bytes.strip_suffix(&[0]).unwrap_or(bytes);
            // lossy-ok: not ExifTool output (our reading of the fixture)
            String::from_utf8_lossy(text).into_owned()
        }
        3 if bytes.len() == 2 => u16::from_le_bytes([bytes[0], bytes[1]]).to_string(),
        4 if bytes.len() == 4 => u32_at(0).expect("four bytes").to_string(),
        // Degrees, minutes, seconds, as one number of degrees.
        5 if bytes.len() == 24 => {
            let mut degrees = 0.0;
            for (i, scale) in [1.0, 60.0, 3600.0].into_iter().enumerate() {
                let n = u32_at(8 * i).expect("numerator");
                let d = u32_at(8 * i + 4).expect("denominator");
                degrees += f64::from(n) / f64::from(d) / scale;
            }
            degrees.to_string()
        }
        other => format!("undecoded type {other}, {} bytes", bytes.len()),
    }
}

/// What a reader locates in an embedded container: the ICC bytes, the JUMBF
/// bytes and the TIFF blob of each Exif block.
#[derive(Default)]
struct Located<'a> {
    icc: Vec<u8>,
    jumbf: Vec<u8>,
    blobs: Vec<&'a [u8]>,
}

fn locate<'a>(container: &str, bytes: &'a [u8], scratch: &'a mut Vec<u8>) -> Located<'a> {
    let mut l = Located::default();
    match container {
        "tiff" | "dng" => l.blobs.push(bytes),
        "jpeg" => {
            if let Ok(meta) = exif_core::jpeg::read(bytes) {
                for r in meta.regions() {
                    match r {
                        exif_core::jpeg::Region::Icc { data, .. } => l.icc.extend_from_slice(data),
                        exif_core::jpeg::Region::Jumbf { data, .. } => {
                            l.jumbf.extend_from_slice(data)
                        }
                        _ => {}
                    }
                }
                l.blobs.extend(meta.exif_blocks().iter().map(|b| b.tiff()));
            }
        }
        "png" => {
            if let Ok(meta) = exif_core::png::read(bytes) {
                for r in meta.regions() {
                    match r {
                        exif_core::png::PngRegion::Icc { data, .. } => {
                            l.icc.extend_from_slice(data)
                        }
                        // `caBX` is a chunk located by its type.
                        exif_core::png::PngRegion::Chunk {
                            chunk_type: [b'c', b'a', b'B', b'X'],
                            data,
                            ..
                        } => l.jumbf.extend_from_slice(data),
                        _ => {}
                    }
                }
                l.blobs.extend(meta.exif_blocks().iter().map(|b| b.tiff()));
            }
        }
        "webp" => {
            if let Ok(meta) = exif_core::webp::read(bytes) {
                for r in meta.regions() {
                    match r {
                        exif_core::webp::WebpRegion::Icc { data, .. } => {
                            l.icc.extend_from_slice(data)
                        }
                        exif_core::webp::WebpRegion::Chunk {
                            chunk_type: [b'C', b'2', b'P', b'A'],
                            data,
                            ..
                        } => l.jumbf.extend_from_slice(data),
                        _ => {}
                    }
                }
                l.blobs.extend(meta.exif_blocks().iter().map(|b| b.tiff()));
            }
        }
        "heic" => {
            if let Ok(meta) = exif_core::heic::metadata::read_with(bytes, scratch) {
                for r in meta.regions() {
                    match r {
                        exif_core::heic::metadata::HeicRegion::Icc { data, .. } => {
                            l.icc.extend_from_slice(data)
                        }
                        exif_core::heic::metadata::HeicRegion::Jumbf { data, .. } => {
                            l.jumbf.extend_from_slice(data)
                        }
                        _ => {}
                    }
                }
                l.blobs.extend(meta.exif_blocks().iter().map(|b| b.tiff()));
            }
        }
        other => panic!("no container {other}"),
    }
    l
}

pub fn our_reading(container: &str, bytes: &[u8]) -> Ours {
    let mut scratch = Vec::new();
    let located = locate(container, bytes, &mut scratch);
    let file = audit(bytes);
    let mut ours = Ours::default();
    for item in file.items() {
        let ItemKind::Tag {
            ifd,
            tag,
            field_type,
            ..
        } = item.kind()
        else {
            continue;
        };
        let value = item.value().unwrap_or_default();
        if let Some((group, name)) = probe_of(ifd, tag) {
            ours.tags
                .entry((group.to_string(), name.to_string()))
                .or_default()
                .push(decode(field_type, value));
        }
        if tag == 0xCD41 {
            ours.tag_cd41.push(value.to_vec());
        }
    }
    for f in file.findings() {
        match f.category {
            Category::Icc => {
                // In a TIFF the profile is an entry's value; elsewhere a region.
                let bytes = match f.at.kind() {
                    ItemKind::Tag { .. } => f.at.value().unwrap_or_default().to_vec(),
                    _ => located.icc.clone(),
                };
                ours.conditions.insert("icc", bytes);
            }
            Category::Jumbf => {
                let name = match f.at.kind() {
                    ItemKind::Region {
                        kind: RegionKind::C2pa,
                        ..
                    } => "c2pa",
                    _ => "jumbf",
                };
                ours.conditions.insert(name, located.jumbf.clone());
            }
            Category::Thumbnail => {
                let blob = located.blobs.get(f.at.origin().block.unwrap_or(0));
                let bytes = f
                    .thumbnail
                    .and_then(|t| t.range)
                    .zip(blob)
                    .and_then(|((at, len), blob)| {
                        let at = usize::try_from(at).ok()?;
                        blob.get(at..at + usize::try_from(len).ok()?)
                    })
                    .unwrap_or_default();
                ours.conditions
                    .entry("thumb")
                    .or_insert_with(|| bytes.to_vec());
            }
            _ => {}
        }
    }
    ours
}

/// The probe tags ExifTool printed.
pub fn exiftool_tags(lines: &[Line]) -> Tags {
    let mut out = Tags::new();
    for l in lines {
        if PROBES.iter().any(|(g, t, _)| *g == l.group && *t == l.tag) {
            out.entry((l.group.clone(), l.tag.clone()))
                .or_default()
                .push(l.value.clone());
        }
    }
    out
}

/// What the builder put in for a condition.
pub fn built_bytes(container: &str, condition: &str) -> Vec<u8> {
    match condition {
        // A PNG profile is stored, and located, as its zlib stream: the data of
        // the `iCCP` chunk after the name `icc`, its NUL and the method byte.
        "icc" if container == "png" => {
            let chunk = p::iccp(b"icc", &p::icc_profile());
            chunk[8 + 5..chunk.len() - 4].to_vec()
        }
        "icc" => p::icc_profile(),
        "c2pa" => c2pa_shapes::store(),
        "thumb" => thumb_jpeg(),
        other => panic!("no condition {other}"),
    }
}

/// Our audit against ExifTool's reading of the same bytes.
///
/// The one pinned limit (DEC-006): in a TIFF or DNG, what ExifTool reads as
/// JUMBF we list as tag 0xCD41 and do not call C2PA.
pub fn judge_m2(at: &str, container: &str, ours: &Ours, lines: &[Line]) -> Vec<String> {
    let mut out = Vec::new();
    let theirs = exiftool_tags(lines);
    if ours.tags != theirs {
        out.push(format!(
            "{at}: M2: tags differ: we {:?}, ExifTool {theirs:?}",
            ours.tags
        ));
    }
    let mut want = exiftool_conditions(lines);
    let mut cd41: Vec<Vec<u8>> = Vec::new();
    if is_tiff_file(container) && want.remove("c2pa") {
        cd41.push(c2pa_shapes::store());
    }
    if ours.tag_cd41 != cd41 {
        out.push(format!(
            "{at}: M2: we list {} entries 0xCD41 with {:?} bytes, wanted {}",
            ours.tag_cd41.len(),
            ours.tag_cd41.iter().map(Vec::len).collect::<Vec<_>>(),
            cd41.len()
        ));
    }
    let have: BTreeSet<&str> = ours.conditions.keys().copied().collect();
    if have != want {
        out.push(format!(
            "{at}: M2: conditions differ: we {have:?}, ExifTool {want:?}"
        ));
    }
    // Where ExifTool prints a thumbnail offset, it points at the thumbnail: an
    // offset resolved against the wrong base would compare unrelated bytes.
    let thumbnail = thumb_jpeg();
    let pointed = format!("payload {}:{:016x}", thumbnail.len(), fnv1a64(&thumbnail));
    for l in lines.iter().filter(|l| l.tag == "ThumbnailOffset") {
        if l.value != pointed {
            out.push(format!(
                "{at}: M2: {} is not the thumbnail ({pointed})",
                l.text()
            ));
        }
    }
    for (condition, bytes) in &ours.conditions {
        if want.contains(condition) && *bytes != built_bytes(container, condition) {
            out.push(format!(
                "{at}: M2: our {condition} bytes ({}) are not what the builder put in",
                bytes.len()
            ));
        }
    }
    out
}

// ── M3: the whole reading ───────────────────────────────────────────────────

/// The lines each preset loses, besides those of the presets before it.
/// `Group:*` is every tag of the group.
pub const LOST: [(&str, &[&str]); 5] = [
    ("gps", &["GPS:*", "Composite:GPSLatitude"]),
    ("gps_and_device", &["ExifIFD:SerialNumber"]),
    (
        "all_pii",
        &[
            "ExifIFD:DateTimeOriginal",
            "IFD0:Artist",
            "IFD0:Make",
            "IFD0:Model",
            "IFD0:ModifyDate",
            "IFD1:*",
        ],
    ),
    ("all", &["IFD0:Software", "IFD0:Copyright"]),
    (
        "everything",
        &[
            "ICC-header:*",
            "ICC_Profile:*",
            "JUMBF:*",
            "PNG:ProfileName",
        ],
    ),
];

/// Outside TIFF and DNG the whole Exif block goes from `all` up.
pub const LOST_WITH_THE_BLOCK: [&str; 3] =
    ["IFD0:Orientation", "ExifIFD:ISO", "File:ExifByteOrder"];

/// The list of one preset for one container, cumulative.
pub fn lost_list(container: &str, preset: &str) -> Vec<&'static str> {
    let upto = LOST
        .iter()
        .position(|(name, _)| *name == preset)
        .unwrap_or_else(|| panic!("no preset {preset}"));
    let mut out: Vec<&str> = LOST[..=upto]
        .iter()
        .flat_map(|(_, list)| list.iter().copied())
        .collect();
    if !is_tiff_file(container) && (preset == "all" || preset == "everything") {
        out.extend(LOST_WITH_THE_BLOCK);
    }
    out
}

pub fn matches(pattern: &str, line: &Line) -> bool {
    let (group, tag) = pattern.split_once(':').expect("Group:Tag");
    line.group == group && (tag == "*" || line.tag == tag)
}

/// The one line a preset may add: a WebP's `VP8X` flags are rewritten under
/// `all` and `everything`, to 32 (ICC) when the profile stays.
pub fn webp_flags(container: &str, condition: &str, preset: &str) -> Option<&'static str> {
    match (container, preset) {
        ("webp", "all") if condition == "icc" => Some("32"),
        ("webp", "all" | "everything") => Some("0"),
        _ => None,
    }
}

/// The lines `a` has more often than `b`.
pub fn minus(a: &[Line], b: &[Line]) -> Vec<Line> {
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

pub fn judge_m3(
    at: &str,
    container: &str,
    condition: &str,
    preset: &str,
    input: &[Line],
    output: &[Line],
) -> Vec<String> {
    let list = lost_list(container, preset);
    let listed = |l: &Line| list.iter().any(|p| matches(p, l));
    let flags = webp_flags(container, condition, preset);
    let want: Vec<Line> = input
        .iter()
        .filter(|l| !listed(l))
        .map(|l| match flags {
            Some(value) if l.group == "RIFF" && l.tag == "WebP_Flags" => {
                Line::new(&l.group, &l.tag, value)
            }
            _ => l.clone(),
        })
        .collect();
    let mut out = Vec::new();
    for l in output.iter().filter(|l| listed(l)) {
        out.push(format!("{at}: M3: left in: {}", l.text()));
    }
    for l in minus(&want, output) {
        out.push(format!("{at}: M3: lost: {}", l.text()));
    }
    for l in minus(output, &want).iter().filter(|l| !listed(l)) {
        out.push(format!("{at}: M3: added: {}", l.text()));
    }
    out
}

/// List entries that take no line from any of `measured`, `(container, preset,
/// input)` of each output: an entry that names no line judges nothing.
pub fn unused_entries(measured: &[(&str, &str, &[Line])]) -> Vec<String> {
    let used: BTreeSet<&str> = measured
        .iter()
        .flat_map(|(container, preset, input)| {
            lost_list(container, preset)
                .into_iter()
                .filter(|p| input.iter().any(|l| matches(p, l)))
        })
        .collect();
    LOST.iter()
        .flat_map(|(_, list)| list.iter())
        .chain(&LOST_WITH_THE_BLOCK)
        .filter(|p| !used.contains(*p))
        .map(|p| format!("M3: the list entry {p} takes no line"))
        .collect()
}

// ── M4: the image bytes ─────────────────────────────────────────────────────

/// The part of a file no strip may change, located here and not by the library:
/// the image bytes, and the tables and headers that decode them. A frame that is
/// not sound (a PNG CRC, a RIFF size, bytes after the last chunk) is an error.
pub fn image_region(container: &str, bytes: &[u8]) -> Result<Vec<u8>, String> {
    let get = |at: usize, len: usize| {
        at.checked_add(len)
            .and_then(|end| bytes.get(at..end))
            .ok_or_else(|| format!("{len} bytes at {at} are outside the file"))
    };
    let le16 = |at| get(at, 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize);
    let le32 = |at| get(at, 4).map(|b| u32::from_le_bytes(b.try_into().expect("four")) as usize);
    let be32 = |at| get(at, 4).map(|b| u32::from_be_bytes(b.try_into().expect("four")) as usize);
    match container {
        // Every segment that is not an APPn or a comment, then all from the SOS
        // marker to the end of the file.
        "jpeg" => {
            let mut at = 2;
            let mut region = Vec::new();
            loop {
                let head = get(at, 4)?;
                if head[0] != 0xFF {
                    return Err(format!("no marker at {at}"));
                }
                if head[1] == 0xDA {
                    region.extend(&bytes[at..]);
                    return Ok(region);
                }
                let marker = head[1];
                let len = 2 + usize::from(u16::from_be_bytes([head[2], head[3]]));
                if !matches!(marker, 0xE0..=0xEF | 0xFE) {
                    region.extend(get(at, len)?);
                }
                at += len;
            }
        }
        // Every chunk that is not one of the metadata carriers, whole.
        "png" => {
            let mut at = 8;
            let mut region = get(0, 8)?.to_vec();
            while at < bytes.len() {
                let len = be32(at)?;
                let chunk = get(at, len + 12)?;
                if be32(at + 8 + len)? as u32 != p::crc32(&chunk[4..8 + len]) {
                    return Err(format!("the CRC of the chunk at {at} is wrong"));
                }
                if !matches!(&chunk[4..8], b"iCCP" | b"eXIf" | b"caBX") {
                    region.extend(chunk);
                }
                at += len + 12;
            }
            Ok(region)
        }
        // The VP8L chunk, whole.
        "webp" => {
            if le32(4)? + 8 != bytes.len() {
                return Err("the RIFF size is not the file's".to_string());
            }
            let mut at = 12;
            let mut region = Vec::new();
            while at < bytes.len() {
                let len = le32(at + 4)?;
                if get(at, 4)? == b"VP8L" {
                    region.extend(get(at, 8 + len)?);
                }
                at += 8 + len + len % 2;
            }
            Ok(region)
        }
        // The one strip IFD0 points at, and the file's length, which a strip
        // keeps because it edits in place.
        "tiff" | "dng" => {
            let ifd0 = le32(4)?;
            let entry = |tag: usize| {
                let count = le16(ifd0)?;
                for i in 0..count {
                    let at = ifd0 + 2 + 12 * i;
                    if le16(at)? == tag {
                        return le32(at + 8);
                    }
                }
                Err(format!("no tag {tag} in IFD0"))
            };
            let mut region = get(entry(273)?, entry(279)?)?.to_vec();
            region.extend((bytes.len() as u64).to_le_bytes());
            Ok(region)
        }
        other => Err(format!("no image region for {other}")),
    }
}

pub fn judge_m4(at: &str, container: &str, input: &[u8], output: &[u8]) -> Vec<String> {
    match (
        image_region(container, input),
        image_region(container, output),
    ) {
        (Ok(a), Ok(b)) if a == b && !a.is_empty() => Vec::new(),
        (Ok(a), Ok(b)) => vec![format!(
            "{at}: M4: the image bytes differ ({} in, {} out)",
            a.len(),
            b.len()
        )],
        (a, b) => vec![format!("{at}: M4: no image region: {a:?} {b:?}")],
    }
}

// ── M7: the removed bytes ───────────────────────────────────────────────────

/// The bytes each removed value has in every fixture, and the first preset that
/// removes it. Typed by hand from the fixtures' Exif block. A reading cannot
/// see a value that nothing points at any more, so these are searched for.
pub const REMOVED_BYTES: [(&str, &str, &[u8]); 10] = [
    (
        "latitude reference",
        "gps",
        b"\x01\0\x02\0\x02\0\0\0N\0\0\0",
    ),
    (
        "latitude",
        "gps",
        b"\xb2\x05\x8d\x06\xc5\xb3\xa7\x00\x9a\x8c\x7b\x12\xe3\xb7\x9d\x00\x04\x0e\x62\x1c\xb9\xd5\xc9\x00",
    ),
    ("serial number", "gps_and_device", b"MxSerial"),
    ("capture time", "all_pii", b"2024:05:06 07:08:08"),
    ("modify time", "all_pii", b"2024:05:06 07:08:09"),
    ("make", "all_pii", b"MxMake"),
    ("model", "all_pii", b"MxModel"),
    ("artist", "all_pii", b"MxArtist"),
    ("software", "all", b"MxSoft"),
    ("copyright", "all", b"MxRights"),
];

/// The condition's own bytes as they lie in the file, and the first preset that
/// removes them. A PNG holds its profile compressed.
pub fn condition_bytes(container: &str, condition: &str) -> (&'static str, Vec<u8>) {
    match condition {
        "icc" if container == "png" => {
            let chunk = p::iccp(b"icc", &p::icc_profile());
            // Without the length, the type and the CRC.
            ("everything", chunk[8..chunk.len() - 4].to_vec())
        }
        "icc" => ("everything", p::icc_profile()),
        // With the APP11 header, which names the box.
        "c2pa" if container == "jpeg" => (
            "everything",
            c2pa_shapes::app11(1, 1, &c2pa_shapes::store()),
        ),
        "c2pa" => ("everything", c2pa_shapes::store()),
        "thumb" => ("all_pii", thumb_jpeg()),
        other => panic!("no condition {other}"),
    }
}

/// The pieces of a removed value, none of which may be left: a strip that
/// zeroes only part of it leaves the rest readable. A tag's value (up to 24
/// bytes) is cut in runs of 4, a thumbnail, profile or manifest in runs of 8. A
/// run of other bytes than text that could be found anywhere (fewer than 4
/// different bytes) says nothing and is skipped; the whole value is always one.
fn pieces(value: &[u8]) -> Vec<&[u8]> {
    let text = value.iter().all(|b| (0x20..0x7F).contains(b));
    let telling = |w: &&[u8]| text || w.iter().collect::<BTreeSet<_>>().len() >= 4;
    let mut out: Vec<&[u8]> = value
        .windows(if value.len() <= 24 { 4 } else { 8 })
        .filter(telling)
        .collect();
    out.push(value);
    out
}

/// M7: a value the preset removes has no piece left in the output, and a value
/// it keeps is still there whole. `"input"` keeps everything.
pub fn judge_m7(
    at: &str,
    container: &str,
    condition: &str,
    preset: &str,
    bytes: &[u8],
) -> Vec<String> {
    let order = |name: &str| LOST.iter().position(|(p, _)| *p == name);
    let (first, own) = condition_bytes(container, condition);
    let values = REMOVED_BYTES
        .iter()
        .map(|(what, first, value)| (*what, *first, value.to_vec()))
        .chain([(condition, first, own)]);
    let mut faults = Vec::new();
    for (what, first, value) in values {
        let removed = order(preset) >= order(first);
        let held = |piece: &[u8]| bytes.windows(piece.len()).any(|w| w == piece);
        if removed && pieces(&value).into_iter().any(held) {
            faults.push(format!("{at}: M7: bytes of the {what} are still there"));
        }
        if !removed && !held(&value) {
            faults.push(format!("{at}: M7: the bytes of the {what} are gone"));
        }
    }
    faults
}

// ── M5: write parity ────────────────────────────────────────────────────────

/// `(our preset, ExifTool's section)`: `-gps:all=` and `-all=`.
pub const PARITY: [(&str, &str); 2] = [("gps", "exiftool:gps:all"), ("everything", "exiftool:all")];

/// One pinned difference and the fixtures that show it.
pub struct Difference {
    pub preset: &'static str,
    pub fixtures: &'static [&'static str],
    pub ours_only: &'static [&'static str],
    pub theirs_only: &'static [&'static str],
}

/// SPEC-092's classes W2 (ExifTool keeps IFD0, and IFD1) and W3 (we keep
/// `ExifIFD:ISO`) in TIFF and DNG; DEC-023's `VP8X` header with no flags in
/// WebP; and the PNG address collision.
pub const DIFFERENCES: &[Difference] = &[
    Difference {
        preset: "everything",
        fixtures: &["tiff-icc", "dng-icc"],
        ours_only: &["ExifIFD:ISO=200"],
        theirs_only: &[
            "IFD0:Artist=MxArtist",
            "IFD0:Copyright=MxRights",
            "IFD0:Make=MxMake",
            "IFD0:Model=MxModel",
            "IFD0:ModifyDate=2024:05:06 07:08:09",
            "IFD0:Software=MxSoft",
        ],
    },
    Difference {
        preset: "everything",
        fixtures: &["tiff-thumb", "dng-thumb"],
        ours_only: &["ExifIFD:ISO=200"],
        theirs_only: &[
            "IFD0:Artist=MxArtist",
            "IFD0:Copyright=MxRights",
            "IFD0:Make=MxMake",
            "IFD0:Model=MxModel",
            "IFD0:ModifyDate=2024:05:06 07:08:09",
            "IFD0:Software=MxSoft",
            "IFD1:Compression=6",
            "IFD1:ThumbnailImage=(Binary data 25 bytes, use -b option to extract)",
            "IFD1:ThumbnailLength=25",
            "IFD1:ThumbnailOffset=payload 25:0c9851f9d4452ea1",
        ],
    },
    Difference {
        preset: "everything",
        fixtures: &["webp-icc", "webp-c2pa", "webp-thumb"],
        ours_only: &[
            "Composite:ImageSize=1 1",
            "Composite:Megapixels=1e-06",
            "File:FileType=Extended WEBP (lossless)",
            "RIFF:ImageHeight=1",
            "RIFF:ImageWidth=1",
            "RIFF:WebP_Flags=0",
        ],
        theirs_only: &["File:FileType=WEBP (lossless)"],
    },
    Difference {
        preset: "gps",
        fixtures: &["png-c2pa"],
        ours_only: &[
            "JUMBF:JUMDLabel=c2pa",
            "JUMBF:JUMDLabel=c2pa.manifest",
            "JUMBF:JUMDToggles=3",
            "JUMBF:JUMDToggles=3",
            "JUMBF:JUMDType=63326d6100110010800000aa00389b71",
            "JUMBF:JUMDType=6332706100110010800000aa00389b71",
        ],
        theirs_only: &[
            "ExifTool:Warning=JPEG 2000 format error",
            "ExifTool:Warning=JUMBFBox pointer references previous IFD0 directory",
        ],
    },
];

/// The pairs only we refuse.
pub const WE_REFUSE: [(&str, &str); 4] = [
    ("tiff-c2pa", "gps"),
    ("tiff-c2pa", "everything"),
    ("dng-c2pa", "gps"),
    ("dng-c2pa", "everything"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Parity {
    Same,
    Differ,
    WeRefuse,
}

/// The strings of `a` that `b` does not have as often.
fn missing(a: &[String], b: &[&str]) -> Vec<String> {
    let mut left = b.to_vec();
    a.iter()
        .filter(|x| match left.iter().position(|y| *y == x.as_str()) {
            Some(i) => {
                left.swap_remove(i);
                false
            }
            None => true,
        })
        .cloned()
        .collect()
}

/// One pair of one record. `None` with a fault when ExifTool's side is missing.
pub fn judge_m5(fixture: &str, preset: &str, record: &Record) -> (Option<Parity>, Vec<String>) {
    let at = format!("{fixture} {preset}");
    let (_, section) = PARITY
        .into_iter()
        .find(|(p, _)| *p == preset)
        .unwrap_or_else(|| panic!("no pair for {preset}"));
    let Some(theirs) = record.section(section).filter(|s| s.refused.is_none()) else {
        return (
            None,
            vec![format!("{at}: M5: ExifTool's {section} wrote no reading")],
        );
    };
    let pin = DIFFERENCES
        .iter()
        .find(|d| d.preset == preset && d.fixtures.contains(&fixture));
    let we_refuse = WE_REFUSE.contains(&(fixture, preset));
    let mut out = Vec::new();
    let Some(ours) = record.section(preset) else {
        if !we_refuse {
            out.push(format!("{at}: M5: unpinned refusal: only we refuse"));
        }
        if pin.is_some() {
            out.push(format!("{at}: M5: stale pin: we refuse now"));
        }
        return (Some(Parity::WeRefuse), out);
    };
    if we_refuse {
        out.push(format!("{at}: M5: stale pin: we no longer refuse"));
    }
    let only =
        |a: &[Line], b: &[Line]| -> Vec<String> { minus(a, b).iter().map(Line::text).collect() };
    let have_ours = only(&ours.lines, &theirs.lines);
    let have_theirs = only(&theirs.lines, &ours.lines);
    let (pin_ours, pin_theirs) = pin.map_or((&[][..], &[][..]), |d| (d.ours_only, d.theirs_only));
    for (who, have, pinned) in [
        ("only we have", &have_ours, pin_ours),
        ("only ExifTool has", &have_theirs, pin_theirs),
    ] {
        for l in missing(have, pinned) {
            out.push(format!("{at}: M5: unpinned difference, {who}: {l}"));
        }
        let pinned: Vec<String> = pinned.iter().map(|s| s.to_string()).collect();
        let have: Vec<&str> = have.iter().map(String::as_str).collect();
        for l in missing(&pinned, &have) {
            out.push(format!("{at}: M5: stale pin, no longer {who}: {l}"));
        }
    }
    let parity = if have_ours.is_empty() && have_theirs.is_empty() {
        Parity::Same
    } else {
        Parity::Differ
    };
    (Some(parity), out)
}

/// Pins on a pair that is never compared: nothing would ever look at them.
pub fn stale_pins(compared: &BTreeSet<(&str, &str)>) -> Vec<String> {
    let mut out = Vec::new();
    for d in DIFFERENCES {
        for f in d.fixtures {
            if !compared.contains(&(*f, d.preset)) {
                out.push(format!("M5: stale pin: no pair {f} {}", d.preset));
            }
        }
    }
    for pair in WE_REFUSE {
        if !compared.contains(&pair) {
            out.push(format!("M5: stale pin: no pair {pair:?}"));
        }
    }
    out
}

// ── M6: the refusals ────────────────────────────────────────────────────────

/// A strip cell against its pin. `result` is what today's strip came to:
/// `Err` with [`refusal_text`].
pub fn judge_m6(
    at: &str,
    container: &str,
    condition: &str,
    result: &Result<(), String>,
) -> Vec<String> {
    match (pinned_refusal(container, condition), result) {
        (None, Ok(())) => Vec::new(),
        (Some(want), Err(got)) if want == got => Vec::new(),
        (Some(want), Err(got)) => vec![format!("{at}: M6: refused with {got}, pinned {want}")],
        (Some(want), Ok(())) => vec![format!("{at}: M6: pinned {want}, but it strips")],
        (None, Err(got)) => vec![format!("{at}: M6: refused with {got}, not pinned")],
    }
}

// ── the digest ──────────────────────────────────────────────────────────────

/// A record has the sections of its fixture, and each of ours was read from
/// today's output bytes.
pub fn judge_replay(fx: &MatrixFixture, record: &Record) -> Vec<String> {
    let mut out = Vec::new();
    let mut want = vec!["input"];
    for policy in StripPolicy::PRESETS {
        let Ok(stripped) = exif_core::strip(&fx.bytes, policy) else {
            continue;
        };
        want.push(policy.name());
        if let Some(section) = record.section(policy.name()) {
            if let Err(e) = check_digest(&fx.name, section, stripped.bytes()) {
                out.push(e);
            }
        }
    }
    if fx.container != "heic" {
        want.extend(WRITE_OPS.iter().map(|(name, _)| *name));
    }
    if record.names() != want {
        out.push(format!(
            "{}: the record has sections {:?}, wanted {want:?}",
            fx.name,
            record.names()
        ));
    }
    if record.fixture != fx.name {
        out.push(format!("{}: the record names {}", fx.name, record.fixture));
    }
    out
}
