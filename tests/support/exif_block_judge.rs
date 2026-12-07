//! The judge of SPEC-025, SPEC-041 and SPEC-026: does ExifTool read a placed
//! Exif block as it reads the source, less what the library says it left out?
//!
//! One copy, shared by the live test (`tests/exif_block_live.rs`), the replay
//! and red-proof tests (`tests/exif_block_oracle.rs`) and the recorder
//! (`examples/oracle_record.rs`, through `tests/support/exif_block_records.rs`).
//! It holds the selector list, the parser of ExifTool's `-H` text, the pins (the
//! differences that are the point of a shape, not a fault) and [`judge`].
//!
//! The judge reads what ExifTool PRINTS (the SPEC-037 lesson), never the
//! library's own self-check. `-u` is in the selectors since SPEC-026: without
//! it ExifTool does not print a tag it has no name for, and `every-type`'s
//! 0xF1xx and 0xF2xx entries never reached the comparison. ExifTool is run,
//! never read or linked.
//!
//! What ExifTool's output is decoded from, and what the judge still cannot see
//! (SPEC-026 verify round 1):
//!
//! - ExifTool's stdout is decoded by [`decode_lossless`], never by
//!   `String::from_utf8_lossy`: two values differing in a byte that is not valid
//!   UTF-8 both became U+FFFD and compared equal. Each such byte is now `\xNN`.
//! - `-ec` is in the selectors: without it ExifTool prints every C0 control
//!   byte of a value as `.`, so `0x01` and `0x02` read alike.
//! - STILL BLIND: a value ExifTool does not decode and prints as
//!   `(Binary data N bytes, use -b option to extract)` shows only its length, so
//!   a changed byte inside it is not seen by this judge. Closing it takes `-b`
//!   in a structured format (`-j -b`, base64), not `-H` list mode: STAGE-007
//!   backlog, "Judge undecoded blobs by content". The records' digests still
//!   catch any change in the bytes the library makes; this is a limit on what
//!   the comparison with ExifTool establishes.
//!
//! `#[path]`-included. It uses `exif_core` only for [`group_of`].

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use exif_core::write::BlockIfd;

/// One printed entry: group, tag id (`0x....`, or `-` for a warning), name,
/// value.
pub type Line = (String, String, String, String);

/// A pinned entry: group, id, name, value.
pub type Pin = (&'static str, &'static str, &'static str, &'static str);

/// The ExifTool selectors every read of a source or a placed file uses: list
/// mode with the hex id (`-H`), unnamed tags too (`-u`), the three block IFDs
/// and the warnings. `-m` is never given (DEC-023).
pub const SELECTORS: [&str; 11] = [
    "-a",
    "-G1",
    "-s",
    "-n",
    "-H",
    "-u",
    "-ec",
    "-Warning",
    "-ExifIFD:All",
    "-GPS:All",
    "-InteropIFD:All",
];

/// ExifTool's output as text, without loss. Valid UTF-8 passes through; each
/// byte of an invalid sequence becomes `\xNN` (two lower-case hex digits); and
/// a literal backslash becomes `\\`, so a `\xNN` in the result is always one of
/// ours and the mapping from bytes to text is one to one. (`-ec` makes ExifTool
/// itself print control characters as `\x01` and a backslash as `\\`; those come
/// out here as `\\x01` and `\\\\`, still distinct from an escaped byte.)
pub fn decode_lossless(bytes: &[u8]) -> String {
    fn push(out: &mut String, text: &str) {
        for c in text.chars() {
            if c == '\\' {
                out.push_str("\\\\");
            } else {
                out.push(c);
            }
        }
    }
    let mut out = String::with_capacity(bytes.len());
    let mut rest = bytes;
    loop {
        match std::str::from_utf8(rest) {
            Ok(text) => {
                push(&mut out, text);
                return out;
            }
            Err(e) => {
                let (good, bad) = rest.split_at(e.valid_up_to());
                push(&mut out, &String::from_utf8_lossy(good));
                // `None`: the input ends inside a sequence; every byte left is bad.
                let n = e.error_len().unwrap_or(bad.len());
                for b in &bad[..n] {
                    out.push_str(&format!("\\x{b:02x}"));
                }
                rest = &bad[n..];
            }
        }
    }
}

/// [`SELECTORS`] as owned strings, for `run_tool_with_limit`.
pub fn selector_args() -> Vec<String> {
    SELECTORS.iter().map(|s| (*s).to_string()).collect()
}

/// The selectors of the second run, made only when a listing holds an undecoded
/// value (SPEC-050): JSON with `-b`, which gives each value's bytes. `-G1:4`
/// keeps both entries of a repeated tag (`Copy1:`); there is no `-H` and no
/// `-ec` (JSON escapes control bytes itself). `-m` is never given (DEC-023).
pub const BLOB_SELECTORS: [&str; 11] = [
    "-j",
    "-b",
    "-a",
    "-G1:4",
    "-s",
    "-n",
    "-u",
    "-Warning",
    "-ExifIFD:All",
    "-GPS:All",
    "-InteropIFD:All",
];

/// [`BLOB_SELECTORS`] as owned strings.
pub fn blob_selector_args() -> Vec<String> {
    BLOB_SELECTORS.iter().map(|s| (*s).to_string()).collect()
}

/// Whether any line's value is `(Binary data N bytes, use -b option to extract)`.
pub fn has_blob(_text: &str) -> bool {
    false
}

/// STUB (red commit).
pub fn fill_blobs(_list: &str, _json: &str) -> Result<String, String> {
    Err("unimplemented".to_string())
}

/// STUB (red commit): the plain decoded listing.
pub fn read_block_text(
    mut run: impl FnMut(&[String]) -> Result<Vec<u8>, String>,
) -> Result<String, String> {
    Ok(decode_lossless(&run(&selector_args())?))
}

/// Shapes whose SOURCE ExifTool is never run on, with the entries the placed
/// file must print instead (`group`, `id`, `name`, `value`, typed from the
/// shape). `ok-subifd-loop` has IFD0's SubIFD lead to an IFD whose SubIFD leads
/// back to IFD0; ExifTool recurses without bound on a SubIFD cycle (the same
/// hazard as `two-hop-cycle`, see `tests/support/tools.rs`: it did not return
/// in 60 s here), so only the placed files, which hold no cycle, are read.
pub const SOURCE_NOT_RUN: [(&str, &[Pin]); 1] =
    [("ok-subifd-loop/", &[("ExifIFD", "0x8827", "ISO", "1")])];

/// Why a source is not run, for the record.
pub const NOT_RUN_REASON: &str = "a SubIFD cycle, which ExifTool recurses on without bound";

/// The pinned lines of a shape whose source is not run.
pub fn source_not_run(name: &str) -> Option<Vec<Line>> {
    SOURCE_NOT_RUN
        .iter()
        .find(|(prefix, _)| name.starts_with(prefix))
        .map(|(_, lines)| lines.iter().map(line_of).collect())
}

/// Where ExifTool's reading of the SOURCE and of the placed block differ for a
/// reason that is the point of the shape, not a fault: per shape (name prefix),
/// the lines the source prints from IFDs the block does not hold (the builder
/// selects the Exif and GPS IFDs whose parent is IFD0, DEC-014; ExifTool also
/// prints an Exif IFD found through a SubIFD or IFD1, an Interop IFD pointed to
/// from IFD0, a GPS IFD inside a SubIFD), and the lines only the placed file
/// prints (ExifTool drops a whole IFD when its entry 0 has a bad format, an
/// unknown type, so the source prints nothing from it; the block drops only the
/// unknown-type entries and keeps the rest, which are the source's own. An
/// unknown type in any later entry costs ExifTool just that entry, so the
/// `unknown-type-not-first/` shape has no pin: its parity is exact). Each
/// `source_only` line must be present; a line that is not is a failure.
///
/// `same_order_only`: the pin applies to the block in the source's own byte
/// order only. `precedence/` is the case: in the other order the two
/// placed-only entries are `ByteOrder` omissions, so the placed file does not
/// print them and the plain comparison already agrees.
pub struct Diff {
    pub shape: &'static str,
    pub source_only: &'static [Pin],
    pub placed_only: &'static [Pin],
    pub same_order_only: bool,
}

pub const DIFFS: [Diff; 9] = [
    Diff {
        shape: "exif-only-in-sub/",
        source_only: &[("ExifIFD", "0x8827", "ISO", "1")],
        placed_only: &[],
        same_order_only: false,
    },
    Diff {
        shape: "exif-only-under-ifd1/",
        source_only: &[("ExifIFD", "0x8827", "ISO", "1")],
        placed_only: &[],
        same_order_only: false,
    },
    Diff {
        shape: "ifd0-and-ifd1-exif/",
        source_only: &[("ExifIFD", "0x8827", "ISO", "99")],
        placed_only: &[],
        same_order_only: false,
    },
    Diff {
        shape: "a005-in-ifd0/",
        source_only: &[("InteropIFD", "0x0001", "InteropIndex", "R98")],
        placed_only: &[],
        same_order_only: false,
    },
    Diff {
        shape: "subifds-inside-exif/",
        source_only: &[("ExifIFD", "0x8827", "ISO", "2")],
        placed_only: &[],
        same_order_only: false,
    },
    Diff {
        shape: "exif-in-subifd-walked-first/",
        source_only: &[
            ("ExifIFD", "0x9003", "DateTimeOriginal", "SUB-EXIF"),
            ("GPS", "0x0001", "GPSLatitudeRef", "S"),
        ],
        placed_only: &[],
        same_order_only: false,
    },
    Diff {
        shape: "unknown-types/",
        source_only: &[],
        placed_only: &[
            ("ExifIFD", "0x8827", "ISO", "1"),
            ("GPS", "0x0001", "GPSLatitudeRef", "N"),
            ("InteropIFD", "0x0001", "InteropIndex", "R98"),
        ],
        same_order_only: false,
    },
    // SPEC-026 AC2. The Exif IFD's entry 0 is 0x8828 of type 0. ExifTool drops
    // that source IFD silently (no entry, no warning), so the source prints
    // nothing from it; the block leaves the entry out as `UnknownType` and
    // keeps the rest. The placed file therefore prints UserComment (0x9286) and
    // DeviceSettingDescription (0xA40B), and nothing else. Accepted behaviour:
    // DEC-014's amendment of 2026-11-27, item 2 (type 0 in entry 0). In the
    // other byte order those two are `ByteOrder` omissions, hence
    // `same_order_only`. Measured: ExifTool 13.55, 4 placed files (le and be,
    // bases 8 and 1000) in the SPEC-026 design. With `-ec` (verify round 1)
    // UserComment prints as its own two bytes, `\x07\x00` in a little-endian
    // source and `\x00\x07` in a big-endian one (the text holds two backslashes:
    // ExifTool's escape, then the decoder's), so the pin is one per order.
    Diff {
        shape: "precedence/le",
        source_only: &[],
        placed_only: &[
            ("ExifIFD", "0x9286", "UserComment", "\\\\x07\\\\x00"),
            (
                "ExifIFD",
                "0xa40b",
                "DeviceSettingDescription",
                "(Binary data 4 bytes, use -b option to extract)",
            ),
        ],
        same_order_only: true,
    },
    Diff {
        shape: "precedence/be",
        source_only: &[],
        placed_only: &[
            ("ExifIFD", "0x9286", "UserComment", "\\\\x00\\\\x07"),
            (
                "ExifIFD",
                "0xa40b",
                "DeviceSettingDescription",
                "(Binary data 4 bytes, use -b option to extract)",
            ),
        ],
        same_order_only: true,
    },
];

/// The DNG's GPS IFD sits inside the raw SubIFD, so the block does not hold it
/// (AC10 shape 2): ExifTool prints these three lines for the source only.
pub const DNG_SUBIFD_GPS: [Pin; 3] = [
    ("GPS", "0x0001", "GPSLatitudeRef", "N"),
    ("GPS", "0x0002", "GPSLatitude", "52.5041666666667"),
    (
        "GPS",
        "0x001c",
        "GPSAreaInformation",
        "CANARY-SUBIFD-GPS-AREA\\\\t\\\\t\\\\t",
    ),
];

pub fn line_of(p: &Pin) -> Line {
    (
        p.0.to_string(),
        p.1.to_string(),
        p.2.to_string(),
        p.3.to_string(),
    )
}

/// `kept` (the source's lines less the omissions) adjusted by the shape's
/// pinned difference.
fn apply_diffs(name: &str, same_order: bool, mut kept: Vec<Line>) -> Result<Vec<Line>, String> {
    let (source_only, placed_only): (&[Pin], &[Pin]) = if name.starts_with("dng/") {
        (&DNG_SUBIFD_GPS, &[])
    } else if let Some(d) = DIFFS
        .iter()
        .find(|d| name.starts_with(d.shape) && (same_order || !d.same_order_only))
    {
        (d.source_only, d.placed_only)
    } else {
        (&[], &[])
    };
    if !placed_only.is_empty() && !kept.is_empty() {
        return Err(format!("the source prints {kept:?}, expected nothing"));
    }
    for pin in source_only {
        let line = line_of(pin);
        let at = kept
            .iter()
            .position(|l| *l == line)
            .ok_or_else(|| format!("the source does not print the pinned line {line:?}"))?;
        kept.remove(at);
    }
    kept.extend(placed_only.iter().map(line_of));
    Ok(kept)
}

/// One line of `-a -G1 -s -n -H` output, `[Group] 0xID Name : value`, or
/// `None` for any other line.
pub fn parse_line(line: &str) -> Option<Line> {
    let rest = line.strip_prefix('[')?;
    let (group, rest) = rest.split_once(']')?;
    let (left, value) = rest.split_once(" : ")?;
    let mut words = left.split_whitespace();
    let (id, tag) = (words.next()?, words.next()?);
    Some((
        group.to_string(),
        id.to_string(),
        tag.to_string(),
        value.to_string(),
    ))
}

/// The parsed entries of already-split lines.
pub fn parse_lines(lines: &[String]) -> Vec<Line> {
    lines.iter().filter_map(|l| parse_line(l)).collect()
}

/// ExifTool's `-H` text by file name (the part after the last `/` of each
/// `======== path` header).
pub fn listing(stdout: &str) -> BTreeMap<String, Vec<Line>> {
    let mut out: BTreeMap<String, Vec<Line>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in stdout.lines() {
        if let Some(path) = line.strip_prefix("======== ") {
            let name = path.rsplit('/').next().unwrap_or(path).to_string();
            out.entry(name.clone()).or_default();
            current = Some(name);
            continue;
        }
        let (Some(name), Some(entry)) = (&current, parse_line(line)) else {
            continue;
        };
        out.entry(name.clone()).or_default().push(entry);
    }
    out
}

/// The group name ExifTool gives a block IFD.
pub fn group_of(i: BlockIfd) -> &'static str {
    match i {
        BlockIfd::Exif => "ExifIFD",
        BlockIfd::Interop => "InteropIFD",
        BlockIfd::Gps => "GPS",
        _ => "?",
    }
}

/// The entries a plan leaves out, as ExifTool names them: (group, id).
pub fn omitted_of(omissions: &[exif_core::write::Omission]) -> BTreeSet<(String, String)> {
    omissions
        .iter()
        .map(|o| (group_of(o.ifd()).to_string(), format!("0x{:04x}", o.tag())))
        .collect()
}

fn sorted(mut v: Vec<Line>) -> Vec<Line> {
    v.sort();
    v
}

/// The verdict on one placed file.
///
/// - `shape`: the shape's name; `section`: which placed file (`placed same 8`),
///   both for the messages.
/// - `same_order`: the block is in the source's own byte order.
/// - `omitted`: what the library says it left out of this block.
/// - `source`: ExifTool's entries for the source, or `None` for a shape in
///   [`SOURCE_NOT_RUN`] (the pinned lines stand in for it).
/// - `placed`: ExifTool's entries for the placed file.
///
/// Passes when the placed file's entries (warnings aside) are the source's less
/// the omissions, adjusted by the shape's pin, and the placed file prints no
/// warning the source did not print. Every failure message starts with
/// `"{shape} {section}: "`.
pub fn judge(
    shape: &str,
    section: &str,
    same_order: bool,
    omitted: &BTreeSet<(String, String)>,
    source: Option<&[Line]>,
    placed: &[Line],
) -> Result<(), Vec<String>> {
    let at = format!("{shape} {section}");
    let is_warning = |l: &Line| l.2 == "Warning";
    let pinned = source_not_run(shape);
    let (want, source_warnings): (Vec<Line>, BTreeSet<String>) = match (pinned, source) {
        (Some(lines), None) => (sorted(lines), BTreeSet::new()),
        (Some(_), Some(_)) => {
            return Err(vec![format!(
                "{at}: the source of this shape is never run, but a reading of it was given"
            )])
        }
        (None, None) => return Err(vec![format!("{at}: no reading of the source was given")]),
        (None, Some(source)) => {
            let kept: Vec<Line> = source
                .iter()
                .filter(|l| !is_warning(l))
                .filter(|l| !omitted.contains(&(l.0.clone(), l.1.clone())))
                .cloned()
                .collect();
            let warnings = source
                .iter()
                .filter(|l| is_warning(l))
                .map(|l| l.3.clone())
                .collect();
            match apply_diffs(shape, same_order, kept) {
                Ok(v) => (sorted(v), warnings),
                Err(e) => return Err(vec![format!("{at}: {e}")]),
            }
        }
    };
    let mut failures = Vec::new();
    let got = sorted(placed.iter().filter(|l| !is_warning(l)).cloned().collect());
    if got != want {
        failures.push(format!(
            "{at}: entries differ\n  source less omissions {want:?}\n  placed {got:?}"
        ));
    }
    for w in placed.iter().filter(|l| is_warning(l)) {
        if !source_warnings.contains(&w.3) {
            failures.push(format!("{at}: new warning {:?}", w.3));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures)
    }
}
