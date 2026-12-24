//! SPEC-041, AC9(b): the cross-order completeness sweep of the `ByteOrder`
//! table against ExifTool's own list of tag ids. It reruns the sweep the design
//! measured (DEC-014's amendment of 2026-11-28, *Design measurements* of the
//! spec) and turns red when a new ExifTool reads one more tag by its own
//! format, or stops reading one the table leaves out.
//!
//! Candidates: every id of ExifTool's `Exif::Main` (from
//! `exiftool -listx -EXIF:All`) placed in the Exif IFD and, separately, in the
//! Interop IFD; every id of `GPS::Main` in the GPS IFD. Each is placed under
//! all 12 declared types. A one-byte type (1, 2, 6, 7) gets 8 payload shapes; a
//! multi-byte type gets one 16-byte payload. For each, a big-endian source is
//! written beside a little-endian copy whose value is swapped element by
//! element per its declared type (a one-byte value is the same bytes), and
//! `exiftool -j -n -b -a -G1 -u` reads both. A pair is *sensitive* when the two
//! readings differ; an undecoded blob (`base64:...`, which `-b` prints for data
//! ExifTool does not decode, ColorMap as SHORT for one) counts as equal when
//! its decoded length is equal, because `-n` without `-b` prints the same
//! `(Binary data N bytes)` for both.
//!
//! The assertions:
//!
//! * The sensitive set S (the `(IFD, tag, type)` triples with one differing
//!   pair), less the rule cases (CFAPattern and the UNICODE places), is a
//!   subset of the table, so a new ExifTool that reads one more tag by its own
//!   format fails here.
//! * The table, less S, is exactly OECF 0x8828, SpatialFrequencyResponse
//!   0xA20C and DeviceSettingDescription 0xA40B under every type in the Exif
//!   and the Interop IFD: ExifTool prints them as undecoded bytes, so it cannot
//!   see a difference. No other entry is left out needlessly.
//! * For the rule cases, the builder's own cross-order output, placed, reads
//!   the same as the source, in both directions.
//!
//! 0x014A is never given to ExifTool: it follows a SubIFD value that is not a
//! real IFD offset as an IFD, and hangs. Tags the block leaves out as
//! `OffsetCarrying` or `MakerNote` are read like any other here (the design did
//! the same). A sensitive triple outside the table is tolerated only when the
//! library's own cross-order plan for it leaves it out for a reason other than
//! `ByteOrder` (read from `omissions()`, never listed by hand) or refuses a
//! source holding it: a triple the library keeps and converts always fails.
//! Every ExifTool run carries an alarm (`perl -e 'alarm N; exec @ARGV'`; macOS
//! has no `timeout`), and no run is given `-m` (DEC-023).
//!
//! Read-succeeded check (SPEC-080): `parse_json` also returns each file's
//! `File:FileTypeExtension` and `ExifTool:Error`, and every file of the sweep
//! (112,896, of which 180 must read DNG: DNGVersion 0xC612 in the Exif and
//! Interop IFD, unless an ASCII value starting with a NUL) and of the rule
//! cases (1,248, all TIF) must read as its expected type with no error. Without
//! it an unread pair compares equal and counts as not sensitive, and an unread
//! placed output passes against an unread source.
//!
//! Live only, never replayed, never red-proofed (that is SPEC-026). Without
//! ExifTool the test prints `SKIP` and passes, unless
//! `DIAMOND_EXIF_REQUIRE_ORACLE=1`.

#[path = "support/exif_block_judge.rs"]
mod exif_block_judge;
#[path = "support/exif_block_place.rs"]
mod exif_block_place;
#[path = "support/exif_block_shapes.rs"]
mod exif_block_shapes;
#[path = "support/exif_block_sweep_tables.rs"]
mod exif_block_sweep_tables;
#[path = "support/sweep.rs"]
mod sweep;
#[path = "support/tools.rs"]
mod tools;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use exif_block_judge::{decode_lossless, json_text, skip_value};
use exif_block_place::place;
use exif_block_shapes::{cfa_cases, elem_size, one_entry_source, unicode_cases, Enc};
use exif_block_sweep_tables::{byte_order_triples, NOT_SEEN_BY_THE_SWEEP};
use exif_core::reader::ByteOrder;
use exif_core::write::{exif_block, BlockOptions, OmitReason};
use sweep::{exiftool_listx, live_gate, Scratch};

/// `(IFD, tag, type)`: IFD 0 is the Exif IFD, 1 the Interop IFD, 2 the GPS IFD.
type Triple = (u8, u16, u16);

/// ExifTool hangs on a 0x014A whose value is not a real IFD offset.
const NEVER_GIVEN: u16 = 0x014A;

/// Pairs per ExifTool run (two files each).
const CHUNK: usize = 500;

fn which_of(ifd: u8) -> &'static str {
    match ifd {
        0 => "exif",
        1 => "interop",
        _ => "gps",
    }
}

fn comment(code: &[u8; 8], text: &[u8]) -> Vec<u8> {
    let mut v = code.to_vec();
    v.extend_from_slice(text);
    v
}

/// The eight payload shapes of a one-byte type (the design's seven, and
/// `UNICODE ` with CJK since verify round 1), as `(name, bytes)`: CFA-like
/// dimensions, OECF-like, UNICODE with Latin UCS-2, UNICODE with CJK UCS-2,
/// the same under the code `UNICODE ` (0x20), bare UTF-16 CJK, DSD-like, and 16
/// counting bytes. The CJK text is U+4E2D U+6587: ExifTool guesses the order of
/// Latin UCS-2, so only CJK shows a wrong order. Under `UNICODE\0` ExifTool
/// stops at the NUL in a type 2 value; only `UNICODE ` shows GPS type 2.
fn one_byte_payloads() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("cfa", vec![0, 2, 0, 2, 0, 1, 1, 2]),
        (
            "oecf",
            vec![0, 2, 0, 2, b'A', 0, b'B', 0, 1, 2, 3, 4, 5, 6, 7, 8],
        ),
        ("unicode-latin", comment(b"UNICODE\0", &[0, b'A', 0, b'B'])),
        (
            "unicode-cjk",
            comment(b"UNICODE\0", &[0x4E, 0x2D, 0x65, 0x87]),
        ),
        (
            "unicode-space-cjk",
            comment(b"UNICODE ", &[0x4E, 0x2D, 0x65, 0x87]),
        ),
        ("utf16-cjk", vec![0x4E, 0x2D, 0x65, 0x87]),
        ("dsd", vec![0, 2, 0, 1, 0, b'X', 0, 0, 0, 1, 0, 2]),
        ("counting", (1..=16).collect()),
    ]
}

/// The two multi-byte payloads (DEC-014's revision of 2026-11-28): the SHORTs
/// `0001 0002 ... 0008`, and the bytes `01` to `10`. The first begins with a
/// NUL, so a text-read tag reads empty both ways; the second has none. A
/// triple is sensitive when either payload reads differently. Each is given as
/// logical bytes; every swap unit is written in the given order.
fn multi_payloads() -> [Vec<u8>; 2] {
    [
        (1..=8u8).flat_map(|n| [0, n]).collect(),
        (1..=16u8).collect(),
    ]
}

fn swapped_value(be: bool, ty: u16, logical: &[u8]) -> Vec<u8> {
    let unit = match ty {
        3 | 8 => 2,
        12 => 8,
        _ => 4,
    };
    let mut out = Vec::new();
    for u in logical.chunks(unit) {
        if be {
            out.extend_from_slice(u);
        } else {
            out.extend(u.iter().rev());
        }
    }
    out
}

/// One swept source pair: the value as the big-endian source holds it and as
/// the little-endian copy holds it.
struct Pair {
    triple: Triple,
    payload: usize,
    count: u32,
    be_value: Vec<u8>,
    le_value: Vec<u8>,
}

fn pairs_of(ifd: u8, tag: u16) -> Vec<Pair> {
    let mut out = Vec::new();
    let shapes = one_byte_payloads();
    for ty in 1..=12u16 {
        if elem_size(ty) == 1 {
            for (p, (_, bytes)) in shapes.iter().enumerate() {
                out.push(Pair {
                    triple: (ifd, tag, ty),
                    payload: p,
                    count: bytes.len() as u32,
                    be_value: bytes.clone(),
                    le_value: bytes.clone(),
                });
            }
        } else {
            let count = (16 / elem_size(ty)) as u32;
            for (p, logical) in multi_payloads().iter().enumerate() {
                out.push(Pair {
                    triple: (ifd, tag, ty),
                    payload: p,
                    count,
                    be_value: swapped_value(true, ty, logical),
                    le_value: swapped_value(false, ty, logical),
                });
            }
        }
    }
    out
}

fn stem(p: &Pair) -> String {
    let (ifd, tag, ty) = p.triple;
    format!("{ifd}_{tag:04x}_{ty}_{}", p.payload)
}

fn source_of(p: &Pair, be: bool) -> Vec<u8> {
    let (ifd, tag, ty) = p.triple;
    let value = if be { &p.be_value } else { &p.le_value };
    one_entry_source(
        be,
        which_of(ifd),
        Enc { be }.ent(tag, ty, p.count, value.clone()),
    )
}

/// The ids of one table of an `exiftool -listx` document, decimal or `0x` hex.
fn table_ids(xml: &str, table: &str) -> BTreeSet<u16> {
    let open = format!("<table name='{table}'");
    let Some(start) = xml.find(&open) else {
        return BTreeSet::new();
    };
    let body = &xml[start..];
    let body = &body[..body.find("</table>").unwrap_or(body.len())];
    let mut out = BTreeSet::new();
    let mut rest = body;
    while let Some(at) = rest.find("<tag id='") {
        rest = &rest[at + "<tag id='".len()..];
        let Some(end) = rest.find('\'') else { break };
        let raw = &rest[..end];
        let n = match raw.strip_prefix("0x") {
            Some(h) => u32::from_str_radix(h, 16).ok(),
            None => raw.parse::<u32>().ok(),
        };
        if let Some(id) = n.and_then(|n| u16::try_from(n).ok()) {
            out.insert(id);
        }
    }
    out
}

// ── reading `exiftool -j` ───────────────────────────────────────────────────

/// `exiftool -j` output as one map per file: its name (the part of
/// `SourceFile` after the last `/`) and its `Group:Tag` keys with each value's
/// raw JSON text. `System`, `File` and `SourceFile` are dropped: directory
/// times, sizes and the file's own name.
///
/// Each file's `File:FileTypeExtension` and `ExifTool:Error` are taken before
/// the `File:` keys go (SPEC-080), whole-key matches only, never a search in
/// values.
fn parse_json(text: &str) -> (Listing, Readings) {
    let b = text.as_bytes();
    let mut files = BTreeMap::new();
    let mut readings = BTreeMap::new();
    let mut i = 0usize;
    while let Some(c) = b.get(i) {
        if *c != b'{' {
            i += 1;
            continue;
        }
        i += 1;
        let mut obj: BTreeMap<String, String> = BTreeMap::new();
        loop {
            while b
                .get(i)
                .is_some_and(|c| c.is_ascii_whitespace() || *c == b',')
            {
                i += 1;
            }
            if b.get(i) != Some(&b'"') {
                i += 1; // the closing brace
                break;
            }
            let key_end = skip_value(b, i);
            let key = text.get(i + 1..key_end - 1).unwrap_or("").to_string();
            i = key_end;
            while b
                .get(i)
                .is_some_and(|c| c.is_ascii_whitespace() || *c == b':')
            {
                i += 1;
            }
            let end = skip_value(b, i);
            let value = text.get(i..end).unwrap_or("").to_string();
            i = end;
            obj.insert(key, value);
        }
        let name = obj
            .remove("SourceFile")
            .map(|s| {
                let s = s.trim_matches('"').to_string();
                s.rsplit('/').next().unwrap_or("").to_string()
            })
            .unwrap_or_default();
        let raw = |key: &str| obj.get(key).cloned().unwrap_or_else(|| "-".to_string());
        let reading = Reading {
            filetype: raw("File:FileTypeExtension"),
            error: raw("ExifTool:Error"),
        };
        // ExifTool's version and the byte-order marker differ by construction.
        obj.retain(|k, _| {
            !k.starts_with("System:")
                && !k.starts_with("File:")
                && k != "ExifTool:ExifToolVersion"
                && !k.ends_with(":ExifByteOrder")
        });
        readings.insert(name.clone(), reading);
        files.insert(name, obj);
    }
    (files, readings)
}

/// One file's `Group:Tag` keys, each with its value's raw JSON text.
type Tags = BTreeMap<String, String>;
/// Every file of a listing, by name.
type Listing = BTreeMap<String, Tags>;
/// Every file's reading, by name.
type Readings = BTreeMap<String, Reading>;

/// How ExifTool read one file (SPEC-080): the raw JSON text of its
/// `File:FileTypeExtension` and of its `ExifTool:Error`, `-` when absent.
#[derive(Debug, PartialEq, Eq)]
struct Reading {
    filetype: String,
    error: String,
}

/// The JSON text of the types `-j -n` prints, quotes included.
const TIF: &str = "\"TIF\"";
const DNG: &str = "\"DNG\"";

/// `None` when ExifTool read `name` as `expected` (JSON text, with quotes) with
/// no error; otherwise the message, naming the file, its type and its error.
/// An unread pair compares equal on both sides, so without this it would count
/// as "not sensitive", and an unread placed output would pass.
fn check_reading(name: &str, reading: &Reading, expected: &str) -> Option<String> {
    if reading.filetype == expected && reading.error == "-" {
        return None;
    }
    Some(format!(
        "check_read: {name}: read as type {}, expected {expected}, error {}",
        reading.filetype, reading.error
    ))
}

/// The type ExifTool must read `value`, the stored value of one swept file, as.
/// DNGVersion (0xC612) in the Exif or Interop IFD makes ExifTool read a DNG,
/// unless the value is ASCII starting with a NUL: it reads that as an empty
/// string and sees no DNG. At design: 180 of the sweep's 112,896 files read
/// DNG (2 IFDs, 90 files each), and 12 more (type 2, payloads cfa, oecf and
/// dsd, both orders, both IFDs) read TIF. Everything else reads TIF.
fn expected_type((ifd, tag, ty): Triple, value: &[u8]) -> &'static str {
    if tag == 0xC612 && matches!(ifd, 0 | 1) && !(ty == 2 && value.first() == Some(&0)) {
        DNG
    } else {
        TIF
    }
}

/// The decoded length of a `"base64:..."` JSON string, or `None` for any other
/// value.
fn blob_len(raw: &str) -> Option<usize> {
    let body = raw.strip_prefix("\"base64:")?.strip_suffix('"')?;
    let pad = body.bytes().rev().take_while(|c| *c == b'=').count();
    Some((body.len() / 4 * 3).saturating_sub(pad))
}

/// Whether two readings (the keys of one file each) are the same, judged as in
/// the design; the differing keys when they are not.
fn differences(a: &BTreeMap<String, String>, b: &BTreeMap<String, String>) -> Vec<String> {
    let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    keys.into_iter()
        .filter_map(|k| {
            let (x, y) = (a.get(k), b.get(k));
            let same = match (x, y) {
                (Some(x), Some(y)) => {
                    x == y || matches!((blob_len(x), blob_len(y)), (Some(m), Some(n)) if m == n)
                }
                _ => false,
            };
            (!same).then(|| format!("{k}: {x:?} vs {y:?}"))
        })
        .collect()
}

// ── running ExifTool ────────────────────────────────────────────────────────

/// `exiftool -j -n -b -a -G1 -u` over `files` under an `alarm` (seconds), as
/// `perl -e 'alarm N; exec @ARGV' -- exiftool ...`. No `-m`.
fn exiftool_json(files: &[PathBuf], alarm: u64) -> Result<String, String> {
    let Some((last, rest)) = files.split_last() else {
        return Ok(String::new());
    };
    let mut args: Vec<String> = [
        "-e",
        &format!("alarm {alarm}; exec @ARGV"),
        "--",
        "exiftool",
        "-j",
        "-n",
        "-b",
        "-a",
        "-G1",
        "-u",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect();
    args.extend(rest.iter().map(|p| p.display().to_string()));
    let out = tools::run_tool_with_limit("perl", &args, last, Duration::from_secs(alarm + 5))
        .map_err(|e| format!("{e:?}"))?;
    // A run killed by its alarm leaves no complete array.
    let text = json_text(&out.stdout)?;
    if text.trim_end().ends_with(']') {
        Ok(text)
    } else {
        Err(format!(
            "no complete listing (alarm?): {}",
            decode_lossless(&out.stderr)
        ))
    }
}

fn workers() -> usize {
    std::thread::available_parallelism().map_or(2, |n| n.get().min(8))
}

/// Spread `jobs` over a few threads.
fn par<T: Sync, R: Send>(jobs: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let w = workers();
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..w)
            .map(|k| {
                let f = &f;
                scope.spawn(move || jobs.iter().skip(k).step_by(w).map(f).collect::<Vec<_>>())
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("worker"))
            .collect()
    })
}

/// A listing of `paths` (a batch under a long alarm; on a failure, one file
/// at a time under the 8 s alarm, so one hung file is named and does not take
/// the batch with it). Failures are returned as `(file, why)`.
fn read_all(paths: &[PathBuf]) -> (Listing, Readings, Vec<String>) {
    match exiftool_json(paths, 120) {
        Ok(text) => {
            let (listing, readings) = parse_json(&text);
            (listing, readings, Vec::new())
        }
        Err(_) => {
            let mut all = BTreeMap::new();
            let mut readings = BTreeMap::new();
            let mut failed = Vec::new();
            for p in paths {
                match exiftool_json(std::slice::from_ref(p), 8) {
                    Ok(text) => {
                        let (listing, read) = parse_json(&text);
                        all.extend(listing);
                        readings.extend(read);
                    }
                    Err(e) => failed.push(format!("{}: {e}", p.display())),
                }
            }
            (all, readings, failed)
        }
    }
}

// ── the sweep ───────────────────────────────────────────────────────────────

/// The rule cases (DEC-014 amendment items 4 and 5): where the builder
/// converts by a rule rather than leaving the entry out.
fn is_rule_case((ifd, tag, ty): Triple) -> bool {
    match ifd {
        2 => matches!(tag, 0x001B | 0x001C) && matches!(ty, 2 | 7),
        _ => (tag == 0xA302 && ty == 7) || (tag == 0x9286 && matches!(ty, 1 | 2 | 6 | 7)),
    }
}

/// What the library's own cross-order plan does with one `(IFD, tag, type)`:
/// derived from `omissions()`, never listed by hand.
#[derive(Debug, PartialEq, Eq)]
enum Fate {
    /// Left out, for this reason.
    Omitted(OmitReason),
    /// Kept, and converted by type or by a rule.
    Kept,
    /// The builder refuses a source holding it (no block, so no conversion).
    Refused(String),
}

/// A one-entry big-endian source of `triple`, built cross-order as the
/// library builds it.
fn fate_of(triple: Triple) -> Fate {
    let (ifd, tag, ty) = triple;
    let pair = pairs_of(ifd, tag)
        .into_iter()
        .find(|p| p.triple == triple)
        .expect("a pair for every triple");
    let bytes = source_of(&pair, true);
    let options = BlockOptions::new().with_byte_order(ByteOrder::Little);
    match exif_block(&bytes, &options) {
        Err(e) => Fate::Refused(format!("{e}")),
        Ok(plan) => {
            let mine: Vec<OmitReason> = plan
                .omissions()
                .iter()
                .filter(|o| o.tag() == tag && o.field_type() == ty)
                .map(|o| o.reason())
                .collect();
            match mine.as_slice() {
                [] => Fate::Kept,
                [reason] => Fate::Omitted(*reason),
                more => Fate::Refused(format!("{more:?}: more than one omission")),
            }
        }
    }
}

/// Whether a sensitive triple outside the table is explained by the library
/// itself: it never reaches the converter, because the builder leaves it out
/// for a reason other than `ByteOrder` (offset-carrying, MakerNote, unknown
/// type) or refuses a source holding it. A kept-and-converted triple is never
/// tolerated: if ExifTool reads one by its own format, the table lacks it.
fn never_reaches_the_converter(fate: &Fate) -> bool {
    match fate {
        Fate::Omitted(reason) => *reason != OmitReason::ByteOrder,
        Fate::Refused(_) => true,
        Fate::Kept => false,
    }
}

#[test]
fn cross_order_sweep_matches_byte_order_table() {
    let test = "cross_order_sweep_matches_byte_order_table";
    if !live_gate(test) {
        return;
    }
    let listx = exiftool_listx();
    let exif_ids = table_ids(&listx, "Exif::Main");
    let gps_ids = table_ids(&listx, "GPS::Main");
    assert!(
        exif_ids.len() > 500 && gps_ids.len() > 25,
        "{} Exif ids, {} GPS ids: did -listx change shape?",
        exif_ids.len(),
        gps_ids.len()
    );

    let mut pairs: Vec<Pair> = Vec::new();
    let mut keys = 0usize;
    for (ifd, ids) in [(0u8, &exif_ids), (1, &exif_ids), (2, &gps_ids)] {
        for tag in ids.iter().filter(|t| **t != NEVER_GIVEN) {
            keys += 1;
            pairs.extend(pairs_of(ifd, *tag));
        }
    }

    let scratch = Scratch::new("block-order");
    for p in &pairs {
        for (be, suffix) in [(true, "be"), (false, "le")] {
            std::fs::write(
                scratch.0.join(format!("{}_{suffix}.tif", stem(p))),
                source_of(p, be),
            )
            .expect("write source");
        }
    }

    let chunks: Vec<&[Pair]> = pairs.chunks(CHUNK).collect();
    let results = par(&chunks, |chunk| {
        let paths: Vec<PathBuf> = chunk
            .iter()
            .flat_map(|p| ["be", "le"].map(|s| scratch.0.join(format!("{}_{s}.tif", stem(p)))))
            .collect();
        let (listed, readings, failed) = read_all(&paths);
        let mut sensitive: Vec<(Triple, String)> = Vec::new();
        let mut missing: Vec<String> = Vec::new();
        let (mut checked, mut dng) = (0usize, 0usize);
        for p in chunk.iter() {
            // Each file must be read as its expected type with no error, or an
            // unread pair would compare equal and count as not sensitive.
            for (suffix, value) in [("be", &p.be_value), ("le", &p.le_value)] {
                let name = format!("{}_{suffix}.tif", stem(p));
                let expected = expected_type(p.triple, value);
                checked += 1;
                if expected == DNG {
                    dng += 1;
                }
                match readings.get(&name) {
                    Some(r) => missing.extend(check_reading(&name, r, expected)),
                    None => missing.push(format!("check_read: no reading for {name}")),
                }
            }
            let (be, le) = (
                listed.get(&format!("{}_be.tif", stem(p))),
                listed.get(&format!("{}_le.tif", stem(p))),
            );
            let (Some(be), Some(le)) = (be, le) else {
                missing.push(stem(p));
                continue;
            };
            let d = differences(be, le);
            if !d.is_empty() {
                sensitive.push((p.triple, format!("{} {}", stem(p), d.join("; "))));
            }
        }
        (sensitive, missing, failed, checked, dng)
    });
    let mut differing: Vec<(Triple, String)> = Vec::new();
    let mut problems: Vec<String> = Vec::new();
    let (mut checked, mut dng) = (0usize, 0usize);
    for (s, m, f, c, d) in results {
        differing.extend(s);
        // A listing with no pair, or a failed read check.
        problems.extend(m.into_iter().map(|m| {
            if m.starts_with("check_read:") {
                m
            } else {
                format!("no listing for {m}")
            }
        }));
        problems.extend(f);
        checked += c;
        dng += d;
    }
    assert!(
        problems.is_empty(),
        "{} problems: {problems:#?}",
        problems.len()
    );
    assert_eq!(
        checked,
        pairs.len() * 2,
        "every file of every pair must be read-checked"
    );
    assert_eq!(
        dng, 180,
        "files expected DNG: DNGVersion in the Exif and Interop IFD"
    );
    println!("read check: {checked} files read as their expected type with no error ({dng} DNG)");
    assert_eq!(
        keys * 48,
        pairs.len(),
        "12 types, 8 shapes for each one-byte type and 2 payloads for each other"
    );

    let mut sensitive: BTreeMap<Triple, usize> = BTreeMap::new();
    for (t, _) in &differing {
        *sensitive.entry(*t).or_default() += 1;
    }
    let s: BTreeSet<Triple> = sensitive.keys().copied().collect();
    let per_ifd = |set: &BTreeSet<Triple>, ifd: u8| set.iter().filter(|t| t.0 == ifd).count();
    let table: BTreeSet<Triple> = byte_order_triples().into_iter().collect();

    // S less the rule cases, and less what never reaches the converter, must
    // be inside the table.
    let s_less_rules: BTreeSet<Triple> = s.iter().copied().filter(|t| !is_rule_case(*t)).collect();
    let mut failures: Vec<String> = Vec::new();
    let mut tolerated: Vec<(Triple, Fate)> = Vec::new();
    for t in &s_less_rules {
        if table.contains(t) {
            continue;
        }
        let fate = fate_of(*t);
        if never_reaches_the_converter(&fate) {
            tolerated.push((*t, fate));
        } else {
            let sample: Vec<&String> = differing
                .iter()
                .filter(|(x, _)| x == t)
                .map(|(_, d)| d)
                .take(2)
                .collect();
            failures.push(format!(
                "ExifTool reads {t:?} by its own format, the table lacks it and the \
                 library converts it ({fate:?}): {sample:?}"
            ));
        }
    }
    // The table, less S, is exactly the three ExifTool cannot see.
    let unseen: BTreeSet<Triple> = table.difference(&s).copied().collect();
    let expected_unseen: BTreeSet<Triple> = [0u8, 1]
        .iter()
        .flat_map(|ifd| {
            NOT_SEEN_BY_THE_SWEEP
                .iter()
                .flat_map(move |tag| (1..=12u16).map(move |ty| (*ifd, *tag, ty)))
        })
        .collect();
    if unseen != expected_unseen {
        failures.push(format!(
            "table less sensitive set: extra {:?}, missing {:?}",
            unseen.difference(&expected_unseen).collect::<Vec<_>>(),
            expected_unseen.difference(&unseen).collect::<Vec<_>>()
        ));
    }
    assert_eq!(
        (s.len(), per_ifd(&s, 0), per_ifd(&s, 1), per_ifd(&s, 2)),
        (724, 356, 356, 12),
        "the sensitive set of the revised design"
    );
    println!(
        "sweep: {keys} keys, {} pairs ({} files); {} pairs differ; sensitive set {} triples \
         (Exif {}, Interop {}, GPS {}); less rule cases {} (Exif {}, Interop {}, GPS {}); \
         table {} triples, of which {} not seen by the sweep",
        pairs.len(),
        pairs.len() * 2,
        differing.len(),
        s.len(),
        per_ifd(&s, 0),
        per_ifd(&s, 1),
        per_ifd(&s, 2),
        s_less_rules.len(),
        per_ifd(&s_less_rules, 0),
        per_ifd(&s_less_rules, 1),
        per_ifd(&s_less_rules, 2),
        table.len(),
        unseen.len(),
    );
    println!(
        "sensitive but never converted, by the plan's own omissions or refusal: {tolerated:?}"
    );
    // The rule cases do not depend on the sweep's verdict: run them first, so
    // a red sweep still reports them.
    rule_cases(&scratch.0);
    assert!(
        failures.is_empty(),
        "{} failures: {failures:#?}",
        failures.len()
    );
}

/// The rule cases: the builder's own cross-order output, placed, reads as the
/// source, in both directions (AC9(b), last bullet).
fn rule_cases(dir: &Path) {
    let dir = dir.join("rules");
    std::fs::create_dir_all(&dir).expect("rules dir");
    // Every place a rule applies, with the shapes that probe it.
    let mut combos: Vec<(u8, u16, u16)> = Vec::new();
    for ifd in [0u8, 1] {
        combos.push((ifd, 0xA302, 7));
        for ty in [1u16, 2, 6, 7] {
            combos.push((ifd, 0x9286, ty));
        }
    }
    for ty in [2u16, 7] {
        combos.push((2, 0x001B, ty));
        combos.push((2, 0x001C, ty));
    }
    let shapes = one_byte_payloads();

    struct Case {
        name: String,
        be: bool,
        triple: Triple,
        value: Vec<u8>,
    }
    let mut cases: Vec<Case> = Vec::new();
    for (ifd, tag, ty) in combos.iter().copied() {
        let mut values: Vec<(String, Vec<u8>)> = shapes
            .iter()
            .map(|(n, v)| ((*n).to_string(), v.clone()))
            .collect();
        if tag == 0xA302 {
            values.extend(cfa_cases().into_iter().map(|(n, v, _)| (n.to_string(), v)));
        } else {
            values.extend(
                unicode_cases()
                    .into_iter()
                    .map(|(n, v, _)| (n.to_string(), v)),
            );
        }
        for (n, value) in values {
            for be in [true, false] {
                cases.push(Case {
                    name: format!("{ifd}_{tag:04x}_{ty}_{n}_{}", if be { "be" } else { "le" }),
                    be,
                    triple: (ifd, tag, ty),
                    value: value.clone(),
                });
            }
        }
    }
    let mut paths: Vec<(PathBuf, PathBuf)> = Vec::new();
    for c in &cases {
        let (ifd, tag, ty) = c.triple;
        let bytes = one_entry_source(
            c.be,
            which_of(ifd),
            Enc { be: c.be }.ent(tag, ty, c.value.len() as u32, c.value.clone()),
        );
        let other = if c.be {
            ByteOrder::Little
        } else {
            ByteOrder::Big
        };
        let plan = exif_block(&bytes, &BlockOptions::new().with_byte_order(other))
            .unwrap_or_else(|e| panic!("{}: {e}", c.name));
        assert!(
            plan.omissions().is_empty(),
            "{}: a rule case is converted, not left out: {:?}",
            c.name,
            plan.omissions()
        );
        let block = plan.write(8).unwrap_or_else(|e| panic!("{}: {e}", c.name));
        let placed = place(!c.be, 8, &block, plan.exif_position(), plan.gps_position());
        let (src, out) = (
            dir.join(format!("{}_src.tif", c.name)),
            dir.join(format!("{}_out.tif", c.name)),
        );
        std::fs::write(&src, &bytes).expect("write source");
        std::fs::write(&out, &placed).expect("write placed");
        paths.push((src, out));
    }
    let chunks: Vec<&[(PathBuf, PathBuf)]> = paths.chunks(CHUNK).collect();
    let results = par(&chunks, |chunk| {
        let files: Vec<PathBuf> = chunk
            .iter()
            .flat_map(|(a, b)| [a.clone(), b.clone()])
            .collect();
        let (listed, readings, failed) = read_all(&files);
        let mut bad: Vec<String> = failed;
        let mut checked = 0usize;
        for (src, out) in chunk.iter() {
            let name = |p: &PathBuf| {
                p.file_name()
                    .map_or(String::new(), |n| n.to_string_lossy().into_owned())
            };
            // Both files must be read as TIF with no error, or an unread placed
            // output would pass against an unread source.
            for p in [src, out] {
                checked += 1;
                match readings.get(&name(p)) {
                    Some(r) => bad.extend(check_reading(&name(p), r, TIF)),
                    None => bad.push(format!("check_read: no reading for {}", name(p))),
                }
            }
            let (Some(a), Some(b)) = (listed.get(&name(src)), listed.get(&name(out))) else {
                bad.push(format!("no listing for {}", name(src)));
                continue;
            };
            // The three block IFDs, exactly; a warning only in the placed file.
            let block_keys = |m: &BTreeMap<String, String>| -> BTreeMap<String, String> {
                m.iter()
                    .filter(|(k, _)| {
                        ["ExifIFD:", "InteropIFD:", "GPS:"]
                            .iter()
                            .any(|g| k.starts_with(g))
                    })
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect()
            };
            let d = differences(&block_keys(a), &block_keys(b));
            if !d.is_empty() {
                bad.push(format!("{}: {}", name(src), d.join("; ")));
            }
            for (k, v) in b.iter().filter(|(k, _)| k.ends_with(":Warning")) {
                if a.get(k) != Some(v) {
                    bad.push(format!("{}: new warning {v}", name(src)));
                }
            }
        }
        (bad, checked)
    });
    let checked: usize = results.iter().map(|(_, c)| c).sum();
    let bad: Vec<String> = results.into_iter().flat_map(|(b, _)| b).collect();
    println!(
        "rule cases: {} places, {} cases ({} pairs: source and placed output); {} differ",
        combos.len(),
        cases.len(),
        cases.len(),
        bad.len()
    );
    assert!(
        bad.is_empty(),
        "{} rule-case differences: {bad:#?}",
        bad.len()
    );
    assert_eq!(
        checked,
        cases.len() * 2,
        "every source and placed output must be read-checked"
    );
    println!("rule cases read check: {checked} files read as TIF with no error");
}

/// The tolerance comes from the library's own plan, not from a list: tags the
/// builder keeps and converts are never tolerated, however the sweep reads them.
/// Runs without ExifTool.
#[test]
fn tolerance_is_derived_from_the_plans_omissions() {
    // Kept and converted as LONG: a sensitive reading of one of these must fail.
    for tag in [0x0117u16, 0x0121, 0x0145, 0x0202, 0xBCC1, 0xBCC3] {
        let fate = fate_of((0, tag, 4));
        assert_eq!(fate, Fate::Kept, "{tag:#06x}");
        assert!(!never_reaches_the_converter(&fate));
    }
    // Left out before any ByteOrder check.
    assert_eq!(
        fate_of((0, 0x927C, 7)),
        Fate::Omitted(OmitReason::MakerNote)
    );
    assert_eq!(
        fate_of((1, 0x0111, 4)),
        Fate::Omitted(OmitReason::OffsetCarrying)
    );
    assert!(never_reaches_the_converter(&fate_of((0, 0x927C, 7))));
    // A table row is left out as ByteOrder, which is not an excuse.
    let fate = fate_of((0, 0x8828, 7));
    assert_eq!(fate, Fate::Omitted(OmitReason::ByteOrder));
    assert!(!never_reaches_the_converter(&fate));
}

/// AC3: JSON that is valid UTF-8 comes back unchanged (the control).
#[test]
fn json_text_passes_valid_json_unchanged() {
    let json = "[{\"SourceFile\": \"a.tif\", \"IFD0:Artist\": \"caf\u{e9} \\\"x\\\"\"}]\n";
    assert_eq!(json_text(json.as_bytes()), Ok(json.to_string()));
}

/// AC3: a byte that is not UTF-8 is an error naming its offset, not a U+FFFD
/// that two different readings would share.
#[test]
fn json_text_refuses_a_non_utf8_byte() {
    let mut bytes = b"[{\"a\": \"ab".to_vec();
    let offset = bytes.len();
    bytes.push(0xFF);
    bytes.extend_from_slice(b"cd\"}]\n");
    let err = json_text(&bytes).expect_err("a non-UTF-8 byte must be refused");
    assert!(
        err.contains(&format!("offset {offset}")),
        "the error does not name offset {offset}: {err}"
    );
}

// ── the read-succeeded check (SPEC-080) ─────────────────────────────────────

/// Read `paths` through `read_all` and check each against `expected(name)`.
/// The count of files checked, or every failure.
fn try_read(paths: &[PathBuf], expected: &dyn Fn(&str) -> &'static str) -> Result<usize, String> {
    let (_, readings, failed) = read_all(paths);
    let mut problems = failed;
    for p in paths {
        let name = p
            .file_name()
            .map_or(String::new(), |n| n.to_string_lossy().into_owned());
        match readings.get(&name) {
            Some(r) => problems.extend(check_reading(&name, r, expected(&name))),
            None => problems.push(format!("check_read: no reading for {name}")),
        }
    }
    if problems.is_empty() {
        Ok(paths.len())
    } else {
        Err(problems.join("; "))
    }
}

fn reading_of(json: &str, name: &str) -> Reading {
    let (_, mut readings) = parse_json(json);
    readings.remove(name).expect("a reading for the file")
}

#[test]
fn read_check_passes_two_tif_files() {
    let json = r#"[{"SourceFile": "/d/a.tif", "File:FileTypeExtension": "TIF", "IFD0:Artist": "x"},
{"SourceFile": "/d/b.tif", "File:FileTypeExtension": "TIF"}]"#;
    let (_, readings) = parse_json(json);
    assert_eq!(readings.len(), 2);
    for (name, r) in &readings {
        assert_eq!(check_reading(name, r, TIF), None, "{name}");
    }
}

#[test]
fn read_check_fails_a_wrong_type() {
    let r = reading_of(
        r#"[{"SourceFile": "/d/a.tif", "File:FileTypeExtension": "TXT"}]"#,
        "a.tif",
    );
    let m = check_reading("a.tif", &r, TIF).expect("TXT is not TIF");
    assert!(m.starts_with("check_read:"), "{m}");
    assert!(m.contains("a.tif") && m.contains("\"TXT\""), "{m}");
}

#[test]
fn read_check_fails_a_missing_type() {
    let r = reading_of(r#"[{"SourceFile": "/d/a.tif"}]"#, "a.tif");
    assert_eq!(r.filetype, "-");
    let m = check_reading("a.tif", &r, TIF).expect("no type is not TIF");
    assert!(m.starts_with("check_read:") && m.contains("a.tif"), "{m}");
}

#[test]
fn read_check_fails_an_error() {
    let r = reading_of(
        r#"[{"SourceFile": "/d/a.tif", "File:FileTypeExtension": "TIF", "ExifTool:Error": "File format error"}]"#,
        "a.tif",
    );
    let m = check_reading("a.tif", &r, TIF).expect("an error fails");
    assert!(m.starts_with("check_read:"), "{m}");
    assert!(
        m.contains("a.tif") && m.contains("File format error"),
        "{m}"
    );
}

#[test]
fn read_check_passes_a_warning() {
    let r = reading_of(
        r#"[{"SourceFile": "/d/a.tif", "File:FileTypeExtension": "TIF", "ExifTool:Warning": "Bad IFD"}]"#,
        "a.tif",
    );
    assert_eq!(check_reading("a.tif", &r, TIF), None);
}

#[test]
fn read_check_matches_whole_keys_not_values() {
    // A value containing Error, and a tag of another group named Error.
    let r = reading_of(
        r#"[{"SourceFile": "/d/a.tif", "File:FileTypeExtension": "TIF", "IFD0:Artist": "ExifTool:Error", "IFD0:Error": "x"}]"#,
        "a.tif",
    );
    assert_eq!(r.error, "-");
    assert_eq!(check_reading("a.tif", &r, TIF), None);
}

#[test]
fn read_check_leaves_the_tag_map_unchanged() {
    let json = r#"[{"SourceFile": "/d/a.tif", "System:FileSize": "1", "File:FileTypeExtension": "TIF", "ExifTool:Error": "e", "IFD0:Artist": "x"}]"#;
    let (files, _) = parse_json(json);
    let keys: Vec<&String> = files["a.tif"].keys().collect();
    assert_eq!(keys, ["ExifTool:Error", "IFD0:Artist"]);
}

#[test]
fn read_check_expected_type_follows_dngversion() {
    assert_eq!(expected_type((0, 0xC612, 1), &[1, 4, 0, 0]), DNG);
    assert_eq!(expected_type((1, 0xC612, 2), b"1.4\0"), DNG);
    // ASCII starting with a NUL: ExifTool sees no DNG.
    assert_eq!(expected_type((0, 0xC612, 2), &[0, 2, 0, 2]), TIF);
    assert_eq!(expected_type((2, 0x001B, 7), &[0, 1]), TIF);
    assert_eq!(expected_type((0, 0x0131, 2), b"abc\0"), TIF);
}

/// A source with one 0x0131 ASCII entry, or one 0xC612 BYTE entry.
fn tiny_source(tag: u16) -> Vec<u8> {
    let (ty, value) = if tag == 0xC612 {
        (1u16, vec![1u8, 4, 0, 0])
    } else {
        (2, b"abc\0".to_vec())
    };
    one_entry_source(
        true,
        "exif",
        Enc { be: true }.ent(tag, ty, value.len() as u32, value),
    )
}

#[test]
fn red_read_plain_text_fails() {
    let test = "red_read_plain_text_fails";
    if !live_gate(test) {
        return;
    }
    let scratch = Scratch::new("read-text");
    let p = scratch.0.join("t.tif");
    std::fs::write(&p, b"just some plain text, not a TIFF\n").expect("write");
    let e = try_read(&[p], &|_| TIF).expect_err("text is not a TIFF");
    assert!(e.contains("\"TXT\""), "{e}");
}

#[test]
fn red_read_empty_file_fails() {
    let test = "red_read_empty_file_fails";
    if !live_gate(test) {
        return;
    }
    let scratch = Scratch::new("read-empty");
    let p = scratch.0.join("e.tif");
    std::fs::write(&p, b"").expect("write");
    let e = try_read(&[p], &|_| TIF).expect_err("an empty file is not read");
    assert!(e.contains("File is empty"), "{e}");
}

#[test]
fn red_read_wrong_expected_type_fails() {
    let test = "red_read_wrong_expected_type_fails";
    if !live_gate(test) {
        return;
    }
    let scratch = Scratch::new("read-wrong");
    let p = scratch.0.join("0_0131_2_0_be.tif");
    std::fs::write(&p, tiny_source(0x0131)).expect("write");
    let e = try_read(&[p], &|_| DNG).expect_err("a TIF read is not a DNG");
    assert!(e.contains("\"TIF\""), "{e}");
}

#[test]
fn read_check_control_reads_a_tif_and_a_dng() {
    let test = "read_check_control_reads_a_tif_and_a_dng";
    if !live_gate(test) {
        return;
    }
    let scratch = Scratch::new("read-control");
    let (a, b) = (scratch.0.join("a_0131.tif"), scratch.0.join("b_c612.tif"));
    std::fs::write(&a, tiny_source(0x0131)).expect("write");
    std::fs::write(&b, tiny_source(0xC612)).expect("write");
    let expected = |n: &str| if n.starts_with("b_") { DNG } else { TIF };
    assert_eq!(try_read(&[a, b], &expected), Ok(2));
}
