//! SPEC-025, AC9(b): the competeness sweep of the Exif block's omission table
//! against ExifTool's own list of tag ids. It reruns the two sweeps the design
//! measured (DEC-014's amendment of 2026-11-27) and turns red when a new
//! ExifTool relocates a tag the block still keeps.
//!
//! Candidates: every id in ExifTool's `Exif::Main` table (573 of them, from
//! `exiftool -listx -EXIF:All`) placed in the Exif IFD and, separately, in the
//! Interop IFD; every id in `GPS::Main` (32) placed in the GPS IFD. Each is a
//! LONG pointing at a mini-IFD 4 KiB away in a little-endian TIFF, so 1,178
//! sources. They are written from this file; ExifTool is run, never read or
//! linked.
//!
//! * Writer pass: `exiftool -Artist=sweep -o out/ in/`, with no `-m` (DEC-023:
//!   a `[minor]` error must stay visible). A source ExifTool refuses with
//!   `No size tag for <IFD>:<Name>`, or one whose value comes back changed,
//!   holds a tag it relocates. A value that comes back unchanged does not.
//!   26 refusals are pinned: 22 `No size tag` (11 ids in each of the Exif and
//!   Interop IFDs) and the four `[minor]` value refusals (0xC612 and 0x927C in
//!   each of those IFDs, about the swept value 4096, not an offset).
//! * Reader pass: the pointed-at bytes zeroed, as a moved value would leave
//!   them; `exiftool -a -G1 -s -n -u` over both directories. A source whose
//!   listing changes holds a tag ExifTool reads through the offset.
//!
//! The assertions: the set ExifTool treats as offset-carrying in each IFD (the
//! union of the two passes) is a subset of what the block omits as
//! `OffsetCarrying` there, and the block omits nothing else beyond the
//! documented extras (`tests/support/exif_block_sweep_tables.rs`). A new
//! ExifTool that adds an offset tag fails this test.
//!
//! **Read check (SPEC-079).** The reader pass checks each of its two runs
//! (`in/` and `zero/`) with `sweep::check_batch_read`: every file reads as `TIF`
//! (`DNG` for the two [`DNG_SOURCES`]) with no `Error`, and the count checked is
//! asserted equal to the number of sources, so an unread source and its unread
//! zeroed copy cannot compare equal as "not offset-carrying".
//!
//! Live only, never replayed, never red-proofed (that is SPEC-026). Without
//! ExifTool the test prints `SKIP` and passes, unless
//! `DIAMOND_EXIF_REQUIRE_ORACLE=1`.

#[path = "support/exif_block_judge.rs"]
mod exif_block_judge;
#[path = "support/exif_block_sweep_tables.rs"]
mod exif_block_sweep_tables;
#[path = "support/sweep.rs"]
mod sweep;
#[path = "support/tools.rs"]
mod tools;

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use exif_block_judge::decode_lossless;
use exif_block_sweep_tables::{
    CONSERVATIVE_EXTRAS, MAKERNOTE, POINTER_EXTRAS, SUBIFD_TAG, WRITER_MINOR_REFUSALS,
    WRITER_NO_SIZE_TAG,
};
use exif_core::write::{exif_block, BlockIfd, BlockOptions, OmitReason};
use sweep::{check_batch_read, exiftool_listx, live_gate, Scratch};

/// Where the mini-IFD sits: 4 KiB into the file.
const TARGET: u32 = 4096;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Kind {
    Exif,
    Interop,
    Gps,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Kind::Exif => "exif",
            Kind::Interop => "interop",
            Kind::Gps => "gps",
        }
    }
    fn block_ifd(self) -> BlockIfd {
        match self {
            Kind::Exif => BlockIfd::Exif,
            Kind::Interop => BlockIfd::Interop,
            Kind::Gps => BlockIfd::Gps,
        }
    }
}

type Key = (Kind, u16);
type Ent = (u16, u16, u32, u32);

fn file_name(k: Key) -> String {
    format!("{}_{:04x}.tif", k.0.label(), k.1)
}

/// One IFD: count, entries `(tag, type, count, value)`, next-word 0.
fn ifd(ents: &[Ent]) -> Vec<u8> {
    let mut b = (ents.len() as u16).to_le_bytes().to_vec();
    for (t, ty, c, v) in ents {
        b.extend_from_slice(&t.to_le_bytes());
        b.extend_from_slice(&ty.to_le_bytes());
        b.extend_from_slice(&c.to_le_bytes());
        b.extend_from_slice(&v.to_le_bytes());
    }
    b.extend_from_slice(&0u32.to_le_bytes());
    b
}

/// The source for `tag` in the IFD of `kind`: IFD0 holds the pointer (0x8769 or
/// 0x8825), the Exif IFD holds the Interop pointer for the Interop kind, the
/// swept IFD holds `tag` as a LONG, count 1, pointing at the mini-IFD (one
/// `Software` entry) at [`TARGET`].
fn source(key: Key) -> Vec<u8> {
    let (k, tag) = key;
    let probe: Ent = (tag, 4, 1, TARGET);
    let body: Vec<u8> = match k {
        Kind::Gps => [ifd(&[(0x8825, 4, 1, 26)]), ifd(&[probe])].concat(),
        Kind::Exif => [ifd(&[(0x8769, 4, 1, 26)]), ifd(&[probe])].concat(),
        Kind::Interop => [
            ifd(&[(0x8769, 4, 1, 26)]),
            ifd(&[(0xA005, 4, 1, 44)]),
            ifd(&[probe]),
        ]
        .concat(),
    };
    let mut f = b"II*\0".to_vec();
    f.extend_from_slice(&8u32.to_le_bytes());
    f.extend_from_slice(&body);
    f.resize(TARGET as usize, 0);
    let software = u32::from_le_bytes(*b"abc\0");
    f.extend_from_slice(&ifd(&[(0x0131, 2, 4, software)]));
    f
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

// ── reading a TIFF back (little- or big-endian), for the writer pass ────────

fn rd16(b: &[u8], at: usize, be: bool) -> Option<u16> {
    let v: [u8; 2] = b.get(at..at + 2)?.try_into().ok()?;
    Some(if be {
        u16::from_be_bytes(v)
    } else {
        u16::from_le_bytes(v)
    })
}

fn rd32(b: &[u8], at: usize, be: bool) -> Option<u32> {
    let v: [u8; 4] = b.get(at..at + 4)?.try_into().ok()?;
    Some(if be {
        u32::from_be_bytes(v)
    } else {
        u32::from_le_bytes(v)
    })
}

/// Every entry of the IFD at `at`.
fn entries(b: &[u8], at: u32, be: bool) -> Option<Vec<Ent>> {
    let at = at as usize;
    let n = rd16(b, at, be)? as usize;
    (0..n)
        .map(|i| {
            let e = at + 2 + 12 * i;
            Some((
                rd16(b, e, be)?,
                rd16(b, e + 2, be)?,
                rd32(b, e + 4, be)?,
                rd32(b, e + 8, be)?,
            ))
        })
        .collect()
}

fn find(ents: &[Ent], tag: u16) -> Option<Ent> {
    ents.iter().find(|e| e.0 == tag).copied()
}

/// The `(type, count, value)` of `key`'s entry in the output file, or `None`
/// when the entry, or an IFD on the way to it, is gone.
fn field_of(b: &[u8], key: Key) -> Option<(u16, u32, u32)> {
    let be = match b.get(..2)? {
        b"MM" => true,
        b"II" => false,
        _ => return None,
    };
    let ifd0 = entries(b, rd32(b, 4, be)?, be)?;
    let swept = match key.0 {
        Kind::Gps => entries(b, find(&ifd0, 0x8825)?.3, be)?,
        Kind::Exif => entries(b, find(&ifd0, 0x8769)?.3, be)?,
        Kind::Interop => {
            let exif = entries(b, find(&ifd0, 0x8769)?.3, be)?;
            entries(b, find(&exif, 0xA005)?.3, be)?
        }
    };
    find(&swept, key.1).map(|e| (e.1, e.2, e.3))
}

// ── ExifTool listings ───────────────────────────────────────────────────────

/// The lines of an `exiftool -a -G1 -s -n -u <dir>` listing by file name, less
/// the `System` group (directory and file times).
fn listing(stdout: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in stdout.lines() {
        if let Some(path) = line.strip_prefix("======== ") {
            let name = path.rsplit('/').next().unwrap_or(path).to_string();
            out.entry(name.clone()).or_default();
            current = Some(name);
        } else if let (Some(name), true) = (&current, line.starts_with('[')) {
            if !line.starts_with("[System]") {
                out.entry(name.clone())
                    .or_default()
                    .insert(line.trim_end().to_string());
            }
        }
    }
    out
}

/// The reader pass's listing of ExifTool's raw stdout, decoded without loss:
/// a byte that is not UTF-8 stays in the text as `\xNN`, so two outputs that
/// differ only in such a byte do not compare equal.
fn read_listing(stdout: &[u8]) -> BTreeMap<String, BTreeSet<String>> {
    listing(&decode_lossless(stdout))
}

/// The two sources that ExifTool reads as DNG, not TIFF (SPEC-079): they sweep
/// tag 0xC612, `DNGVersion`, so the reading is correct, not a failure.
const DNG_SOURCES: [&str; 2] = ["exif_c612.tif", "interop_c612.tif"];

/// The type ExifTool must read `name` as. The reader pass passes `-n`, so the
/// types are upper case.
fn expected_type(name: &str) -> String {
    if DNG_SOURCES.contains(&name) {
        "DNG"
    } else {
        "TIF"
    }
    .to_string()
}

/// A parsed reader-pass listing and the number of files checked.
type Listed = (BTreeMap<String, BTreeSet<String>>, usize);

/// SPEC-079: the reader pass over `dir` (`-a -G1 -s -n -u`), its listing and
/// the number of files checked: every section must be read as its expected
/// type with no error before the listing is used.
fn try_read_pass(dir: &std::path::Path, limit: Duration) -> Result<Listed, String> {
    let read_args = args(&["-a", "-G1", "-s", "-n", "-u"]);
    let out = tools::run_tool_with_limit("exiftool", &read_args, dir, limit)
        .map_err(|e| format!("exiftool reader pass: {e:?}"))?;
    let text = decode_lossless(&out.stdout);
    let checked = check_batch_read(&dir.display().to_string(), &text, &expected_type)?;
    // The listing comes from `read_listing`, so its lossless decode stays
    // under `read_listing_keeps_a_non_utf8_byte` (SPEC-051).
    Ok((read_listing(&out.stdout), checked))
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

/// What the block builder does with a sweep source: the omission reasons of the
/// swept tag in the swept IFD, or `None` when it refuses the source.
fn block_verdict(bytes: &[u8], key: Key) -> Option<Vec<OmitReason>> {
    let plan = exif_block(bytes, &BlockOptions::new()).ok()?;
    Some(
        plan.omissions()
            .iter()
            .filter(|o| o.ifd() == key.0.block_ifd() && o.tag() == key.1)
            .map(|o| o.reason())
            .collect(),
    )
}

#[test]
fn exiftool_offset_tags_are_all_omitted() {
    let test = "exiftool_offset_tags_are_all_omitted";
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
    let keys: Vec<Key> = exif_ids
        .iter()
        .map(|t| (Kind::Exif, *t))
        .chain(exif_ids.iter().map(|t| (Kind::Interop, *t)))
        .chain(gps_ids.iter().map(|t| (Kind::Gps, *t)))
        .collect();

    // The sources, and the same with the pointed-at bytes zeroed.
    let scratch = Scratch::new("block");
    let (input, zeroed, output) = (
        scratch.0.join("in"),
        scratch.0.join("zero"),
        scratch.0.join("out"),
    );
    for dir in [&input, &zeroed, &output] {
        std::fs::create_dir_all(dir).expect("scratch subdir");
    }
    let mut sources: BTreeMap<Key, Vec<u8>> = BTreeMap::new();
    for key in &keys {
        let bytes = source(*key);
        std::fs::write(input.join(file_name(*key)), &bytes).expect("write source");
        let mut z = bytes.clone();
        z.get_mut(TARGET as usize..)
            .expect("target inside the file")
            .fill(0);
        std::fs::write(zeroed.join(file_name(*key)), &z).expect("write zeroed source");
        sources.insert(*key, bytes);
    }

    // Writer pass.
    let out_arg = format!("{}/", output.display());
    let limit = Duration::from_secs(300);
    let wrote = tools::run_tool_with_limit(
        "exiftool",
        &args(&["-Artist=sweep", "-o", &out_arg]),
        &input,
        limit,
    )
    .unwrap_or_else(|e| panic!("exiftool writer pass: {e:?}"));
    let stderr = decode_lossless(&wrote.stderr);
    // No `-m` (DEC-023: a `[minor]` error must stay visible), so every refusal
    // is kept with its `Error:` line and classified by it: `No size tag` is the
    // offset signal; the `[minor]` refusals are about the swept VALUE (4096) and
    // are pinned exactly in `WRITER_MINOR_REFUSALS`.
    let by_name: BTreeMap<String, Key> = keys.iter().map(|k| (file_name(*k), *k)).collect();
    let mut errors: BTreeMap<Key, Vec<String>> = BTreeMap::new();
    for line in stderr.lines().filter(|l| l.starts_with("Error:")) {
        let (message, file) = line.rsplit_once(" - ").unwrap_or((line, ""));
        let file = file.rsplit('/').next().unwrap_or(file);
        let key = by_name
            .get(file)
            .unwrap_or_else(|| panic!("writer pass: an error for no swept source: {line}"));
        errors
            .entry(*key)
            .or_default()
            .push(message.trim_start_matches("Error: ").to_owned());
    }
    let no_size_tag: BTreeSet<Key> = errors
        .iter()
        .filter(|(_, m)| m.iter().any(|m| m.starts_with("No size tag for")))
        .map(|(k, _)| *k)
        .collect();
    let minor: BTreeMap<Key, Vec<String>> = errors
        .iter()
        .filter(|(k, _)| !no_size_tag.contains(k))
        .map(|(k, m)| (*k, m.clone()))
        .collect();
    let mut refused: BTreeSet<Key> = BTreeSet::new();
    let mut changed: BTreeSet<Key> = BTreeSet::new();
    let mut lost: BTreeSet<Key> = BTreeSet::new();
    let mut unchanged = 0usize;
    for key in &keys {
        let Ok(out) = std::fs::read(output.join(file_name(*key))) else {
            refused.insert(*key);
            continue;
        };
        match field_of(&out, *key) {
            Some((4, 1, v)) if v == TARGET => unchanged += 1,
            Some(_) => {
                changed.insert(*key);
            }
            None => {
                lost.insert(*key);
            }
        }
    }
    println!(
        "writer pass: {} sources; {} refused ({} with `No size tag`), {} changed, {} lost, {} unchanged",
        keys.len(),
        refused.len(),
        no_size_tag.len(),
        changed.len(),
        lost.len(),
        unchanged
    );

    // Reader pass.
    let read = |dir: &std::path::Path| {
        let (listed, checked) = try_read_pass(dir, limit).unwrap_or_else(|e| panic!("{e}"));
        // SPEC-079: every source written to the directory was checked.
        assert_eq!(checked, keys.len(), "{}: files checked", dir.display());
        listed
    };
    let (before, after) = (read(&input), read(&zeroed));
    let mut moved: BTreeSet<Key> = BTreeSet::new();
    let mut moved_lines: BTreeMap<Key, Vec<String>> = BTreeMap::new();
    for key in &keys {
        let name = file_name(*key);
        let a = before
            .get(&name)
            .unwrap_or_else(|| panic!("no listing {name}"));
        let b = after
            .get(&name)
            .unwrap_or_else(|| panic!("no listing {name}"));
        assert!(!a.is_empty(), "{name} printed nothing");
        if a != b {
            moved.insert(*key);
            moved_lines.insert(*key, a.symmetric_difference(b).cloned().collect());
        }
    }
    println!("reader pass: {} sources whose listing changes", moved.len());

    // The measured numbers of the design (ExifTool 13.55).
    let expected_refused: BTreeSet<Key> = [Kind::Exif, Kind::Interop]
        .iter()
        .flat_map(|k| WRITER_NO_SIZE_TAG.iter().map(move |t| (*k, *t)))
        .collect();
    let subifd: BTreeSet<Key> = [(Kind::Exif, SUBIFD_TAG), (Kind::Interop, SUBIFD_TAG)].into();
    let expected_minor: BTreeMap<Key, Vec<String>> = [Kind::Exif, Kind::Interop]
        .iter()
        .flat_map(|k| {
            WRITER_MINOR_REFUSALS
                .iter()
                .map(move |(t, m)| ((*k, *t), vec![(*m).to_owned()]))
        })
        .collect();
    assert_eq!(
        no_size_tag, expected_refused,
        "writer pass: `No size tag` refusals"
    );
    assert_eq!(no_size_tag.len(), 22);
    assert_eq!(
        minor, expected_minor,
        "writer pass: the `[minor]` value refusals"
    );
    let all_refused: BTreeSet<Key> = no_size_tag.iter().chain(minor.keys()).copied().collect();
    assert_eq!(
        refused, all_refused,
        "writer pass: every missing output has its `Error:` line"
    );
    assert_eq!(refused.len(), 26);
    assert_eq!(changed, subifd, "writer pass: changed values");
    assert_eq!(
        lost,
        BTreeSet::from([(Kind::Exif, 0x013B)]),
        "writer pass: the one source that lost its Exif IFD (-Artist moves the tag)"
    );
    assert_eq!(moved, subifd, "reader pass: changed listings");
    for key in &subifd {
        let lines = &moved_lines[key];
        assert!(
            lines
                .iter()
                .any(|l| l.contains("SubIFD") && l.contains("Software")),
            "{key:?}: {lines:?}"
        );
    }

    // The assertion: ExifTool's offset set is inside the block's, and the block
    // omits nothing else beyond the documented extras.
    let exiftool_offset: BTreeSet<Key> = no_size_tag
        .union(&changed)
        .chain(moved.iter())
        .copied()
        .collect();
    let extras: BTreeSet<u16> = CONSERVATIVE_EXTRAS
        .iter()
        .chain(POINTER_EXTRAS.iter())
        .copied()
        .collect();
    let mut failures: Vec<String> = Vec::new();
    let mut omitted_extras = 0usize;
    for (key, bytes) in &sources {
        let verdict = block_verdict(bytes, *key);
        if exiftool_offset.contains(key) {
            if !verdict
                .as_ref()
                .is_some_and(|v| v.contains(&OmitReason::OffsetCarrying))
            {
                failures.push(format!(
                    "{key:?}: ExifTool relocates it, the block keeps it ({verdict:?})"
                ));
            }
        } else {
            match verdict {
                // A refusal is allowed only where the swept tag is a pointer.
                None if !extras.contains(&key.1) => {
                    failures.push(format!("{key:?}: the block refuses this source"));
                }
                Some(v) if !v.is_empty() => {
                    omitted_extras += 1;
                    // A MakerNote is omitted for being one, not for an offset.
                    let maker = v == [OmitReason::MakerNote] && MAKERNOTE.contains(&key.1);
                    if !maker && !extras.contains(&key.1) {
                        failures.push(format!(
                            "{key:?}: ExifTool does not relocate it, and the block omits it ({v:?}) beyond the documented extras"
                        ));
                    }
                }
                _ => {}
            }
        }
    }
    println!(
        "sweep: {} sources; ExifTool offset-carrying {}; {} further omissions, all MakerNotes or documented extras",
        sources.len(),
        exiftool_offset.len(),
        omitted_extras
    );
    assert!(failures.is_empty(), "{failures:#?}");
}

// ── unit tests (no ExifTool) ────────────────────────────────────────────────

/// A one-file `-a -G1 -s -n -u` output whose one value line ends in `byte`.
fn listing_bytes(byte: u8) -> Vec<u8> {
    let mut out =
        b"======== dir/a.tif\n[IFD0]          Artist                          : ab".to_vec();
    out.push(byte);
    out.extend_from_slice(b"cd\n");
    out
}

/// AC3: two outputs that differ only in a byte that is not UTF-8 must not
/// compare equal, which is what a lossy decode (both become U+FFFD) did.
#[test]
fn read_listing_keeps_a_non_utf8_byte() {
    let (ff, fe) = (listing_bytes(0xFF), listing_bytes(0xFE));
    assert_ne!(read_listing(&ff), read_listing(&fe));
    // The control: the same bytes twice give equal listings.
    assert_eq!(read_listing(&ff), read_listing(&ff));
}

// ── SPEC-079: the read check on the reader pass, red and control ───────────

/// `source((Exif, 0x0131))` named as a 0xC612 source reads as `TIF`, not the
/// `DNG` the table expects of that name.
#[test]
fn red_batch_tif_where_dng_is_expected() {
    if !live_gate("red_batch_tif_where_dng_is_expected") {
        return;
    }
    let scratch = Scratch::new("block-red-dng");
    std::fs::write(
        scratch.0.join("exif_c612.tif"),
        source((Kind::Exif, 0x0131)),
    )
    .expect("write");
    let e = try_read_pass(&scratch.0, Duration::from_secs(30)).unwrap_err();
    assert!(e.starts_with("check_read:"), "{e}");
    assert!(
        e.contains("exif_c612.tif") && e.contains("TIF") && e.contains("DNG"),
        "{e}"
    );
}

/// Plain text named like a source has no TIFF reading.
#[test]
fn red_batch_text_named_tif() {
    if !live_gate("red_batch_text_named_tif") {
        return;
    }
    let scratch = Scratch::new("block-red-text");
    std::fs::write(scratch.0.join("exif_0131.tif"), b"plain text, not a TIFF\n").expect("write");
    let e = try_read_pass(&scratch.0, Duration::from_secs(30)).unwrap_err();
    assert!(e.starts_with("check_read:"), "{e}");
    assert!(e.contains("exif_0131.tif"), "{e}");
}

/// The control: real sources pass, the two DNG ones as `DNG`, with the count.
#[test]
fn batch_of_real_sources_is_read_and_counted() {
    if !live_gate("batch_of_real_sources_is_read_and_counted") {
        return;
    }
    let scratch = Scratch::new("block-control");
    for key in [
        (Kind::Exif, 0x0131),
        (Kind::Gps, 0x0001),
        (Kind::Exif, 0xC612),
        (Kind::Interop, 0xC612),
    ] {
        std::fs::write(scratch.0.join(file_name(key)), source(key)).expect("write");
    }
    let (listed, checked) =
        try_read_pass(&scratch.0, Duration::from_secs(30)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(checked, 4);
    assert_eq!(listed.len(), 4);
}

// ── SPEC-079: unit tests of `sweep::check_batch_read` (no ExifTool) ────────
// They live here so they run once, not in all seven binaries that include
// `sweep.rs`.

/// One `========` section of a batch listing.
fn section(name: &str, lines: &[&str]) -> String {
    let mut out = format!("======== dir/{name}\n");
    for l in lines {
        out.push_str(l);
        out.push('\n');
    }
    out
}

const TIF_LINE: &str = "[File]          FileTypeExtension               : TIF";
const DNG_LINE: &str = "[File]          FileTypeExtension               : DNG";
const ERROR_LINE: &str = "[ExifTool]      Error                           : File format error";

fn check(text: &str) -> Result<usize, String> {
    check_batch_read("batch", text, &|_| "TIF".to_string())
}

#[test]
fn batch_read_passes_two_sections_and_counts_them() {
    let text = [section("a.tif", &[TIF_LINE]), section("b.tif", &[TIF_LINE])].concat();
    assert_eq!(check(&text), Ok(2));
}

#[test]
fn batch_read_fails_a_wrong_type_naming_the_file() {
    let text = [section("a.tif", &[TIF_LINE]), section("b.tif", &[DNG_LINE])].concat();
    let e = check(&text).unwrap_err();
    assert!(e.starts_with("check_read:") && e.contains("batch"), "{e}");
    assert!(e.contains("b.tif") && e.contains("DNG"), "{e}");
    assert!(!e.contains("a.tif"), "{e}");
}

#[test]
fn batch_read_fails_a_section_with_no_type_line() {
    let text = [
        section("a.tif", &[TIF_LINE]),
        section(
            "b.tif",
            &["[IFD0]          Artist                          : x"],
        ),
    ]
    .concat();
    let e = check(&text).unwrap_err();
    assert!(e.starts_with("check_read:") && e.contains("b.tif"), "{e}");
    assert!(!e.contains("a.tif"), "{e}");
}

#[test]
fn batch_read_fails_a_section_with_two_type_lines() {
    let text = section("a.tif", &[TIF_LINE, TIF_LINE]);
    let e = check(&text).unwrap_err();
    assert!(e.starts_with("check_read:") && e.contains("a.tif"), "{e}");
}

#[test]
fn batch_read_fails_a_section_with_an_error_line() {
    let text = section("a.tif", &[TIF_LINE, ERROR_LINE]);
    let e = check(&text).unwrap_err();
    assert!(
        e.contains("a.tif") && e.contains("File format error"),
        "{e}"
    );
}

#[test]
fn batch_read_lets_a_warning_line_pass() {
    let warning = "[ExifTool]      Warning                         : Bad IFD";
    assert_eq!(check(&section("a.tif", &[TIF_LINE, warning])), Ok(1));
}

#[test]
fn batch_read_matches_by_group_and_name_not_by_text() {
    // A value that says `Error`, and a tag named `Error` of another group,
    // are neither an `[ExifTool] Error` line.
    let says_error = "[IFD0]          Artist                          : [ExifTool] Error : x";
    let png_error = "[PNG]           Error                           : not an ExifTool error";
    let text = section("a.tif", &[TIF_LINE, says_error, png_error]);
    assert_eq!(check(&text), Ok(1));
    // And a type line in another group, or a value that says it, is not one.
    let other_group = "[IFD0]          FileTypeExtension               : TIF";
    let says_type = "[IFD0]          Comment    : [File] FileTypeExtension : TIF";
    let e = check(&section("a.tif", &[other_group, says_type])).unwrap_err();
    assert!(e.contains("a.tif"), "{e}");
}

#[test]
fn batch_read_names_every_failing_file_in_one_message() {
    let text = [
        section("a.tif", &[DNG_LINE]),
        section("b.tif", &[TIF_LINE]),
        section("c.tif", &[TIF_LINE, ERROR_LINE]),
        section("d.tif", &[]),
    ]
    .concat();
    let e = check(&text).unwrap_err();
    assert!(
        e.contains("a.tif") && e.contains("c.tif") && e.contains("d.tif"),
        "{e}"
    );
    assert!(!e.contains("b.tif"), "{e}");
}

#[test]
fn batch_read_honours_the_per_file_expected_type() {
    let text = [
        section("exif_c612.tif", &[DNG_LINE]),
        section("exif_0131.tif", &[TIF_LINE]),
    ]
    .concat();
    assert_eq!(check_batch_read("batch", &text, &expected_type), Ok(2));
    // The same listing with the types swapped is two failures.
    let swapped = [
        section("exif_c612.tif", &[TIF_LINE]),
        section("exif_0131.tif", &[DNG_LINE]),
    ]
    .concat();
    let e = check_batch_read("batch", &swapped, &expected_type).unwrap_err();
    assert!(
        e.contains("exif_c612.tif") && e.contains("exif_0131.tif"),
        "{e}"
    );
    // A name of both directories' DNG sources.
    assert_eq!(expected_type("interop_c612.tif"), "DNG");
    assert_eq!(expected_type("gps_c612.tif"), "TIF");
}
