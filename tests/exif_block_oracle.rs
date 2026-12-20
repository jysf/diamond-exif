//! SPEC-026: ExifTool's reading of a placed Exif block, recorded, replayed and
//! red-proofed.
//!
//! The records are `tests/oracle-fixtures/exiftool-exif-block/<shape>.txt`
//! (format and recorded set in `tests/support/exif_block_records.rs`), written
//! by `just oracle-record`. Replay needs no ExifTool: it rebuilds each shape,
//! the blocks and the placed files, checks their lengths and digests against
//! the record, then runs the shared judge (`tests/support/exif_block_judge.rs`)
//! on the recorded lines with the omissions the library reports now.
//!
//! The comparator is shown red on records edited in memory (AC6), each case
//! after a control run of the same record unedited. The judge itself is the
//! live test's (`tests/exif_block_live.rs`); this file holds no selector list
//! and no pin table of its own (`exif_block_judge_is_the_only_copy`, in
//! `tests/exif_block.rs`).

#[path = "support/exif_block_judge.rs"]
mod exif_block_judge;
#[path = "support/exif_block_place.rs"]
mod exif_block_place;
#[path = "support/exif_block_records.rs"]
mod exif_block_records;
#[path = "support/exif_block_shapes.rs"]
mod exif_block_shapes;
#[path = "support/oracle_tiff.rs"]
mod oracle_tiff;
#[path = "support/probe.rs"]
mod probe;
#[path = "support/real_shapes.rs"]
mod real_shapes;
#[path = "support/strip_shapes.rs"]
mod strip_shapes;
#[path = "support/sweep.rs"]
mod sweep;
#[path = "support/tiff_shapes.rs"]
mod tiff_shapes;
#[path = "support/tools.rs"]
mod tools;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use exif_block_judge::{judge, listing, parse_lines, read_block_text, Line};
use exif_block_records::{
    check_record, file_name, load_records, parse_record, plan_shape, read_succeeded, readings,
    record_all, recorded_shapes, Checked, Record, SourceRec, EXIF_BLOCK_READ_FAILS,
};
use sweep::{live_gate, Scratch};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The committed record text of a shape.
fn committed(shape: &str) -> String {
    let want = file_name(shape);
    load_records(root())
        .into_iter()
        .find(|(name, _)| *name == want)
        .unwrap_or_else(|| panic!("no committed record {want}"))
        .1
}

fn pair(source_be: bool, block_be: bool) -> &'static str {
    match (source_be, block_be) {
        (false, false) => "le source, le block",
        (false, true) => "le source, be block",
        (true, false) => "be source, le block",
        (true, true) => "be source, be block",
    }
}

// ── AC4 and AC9: replay and coverage ───────────────────────────────────────

#[test]
fn exif_block_records_replay() {
    let records = load_records(root());
    let have: BTreeSet<String> = records.iter().map(|(n, _)| n.clone()).collect();
    let want: BTreeSet<String> = recorded_shapes()
        .iter()
        .map(|s| file_name(&s.name))
        .collect();
    assert_eq!(
        have.difference(&want).collect::<Vec<_>>(),
        Vec::<&String>::new(),
        "records of shapes that are not in the recorded set"
    );
    assert_eq!(
        want.difference(&have).collect::<Vec<_>>(),
        Vec::<&String>::new(),
        "shapes in the recorded set with no record (run `just oracle-record`)"
    );

    // SPEC-050 AC4: an undecoded value is recorded by its bytes, never as the
    // length-only line a changed byte hides behind.
    let blind: Vec<&String> = records
        .iter()
        .filter(|(_, text)| text.contains("use -b option to extract"))
        .map(|(name, _)| name)
        .collect();
    assert!(
        blind.is_empty(),
        "records that still hold `use -b option to extract`: {blind:?}"
    );

    let mut failures: Vec<String> = Vec::new();
    let mut checked: Vec<Checked> = Vec::new();
    for (file, text) in &records {
        match check_record(text) {
            Ok(c) => {
                if file_name(&c.shape) != *file {
                    failures.push(format!("{file}: holds the record of {}", c.shape));
                }
                let again = parse_record(text).map(|r| r.to_text());
                if again.as_deref() != Ok(text.as_str()) {
                    failures.push(format!("{file}: does not round-trip through the parser"));
                }
                checked.push(c);
            }
            Err(e) => failures.extend(e),
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures:\n{failures:#?}",
        failures.len()
    );

    // The summary: records, placed sections, sections with an entry, per pair.
    let sections: Vec<_> = checked
        .iter()
        .flat_map(|c| c.sections.iter().map(move |s| (c.source_be, s)))
        .collect();
    let with_entry = sections.iter().filter(|(_, s)| s.entries > 0).count();
    println!(
        "{} records, {} placed sections, {} with at least one entry",
        checked.len(),
        sections.len(),
        with_entry
    );
    let mut pair_with_entry = [0usize; 4];
    for (sb, bb) in [(false, false), (false, true), (true, false), (true, true)] {
        let in_pair: Vec<_> = sections
            .iter()
            .filter(|(source_be, s)| *source_be == sb && s.facts.block_be == bb)
            .collect();
        let n = in_pair.iter().filter(|(_, s)| s.entries > 0).count();
        pair_with_entry[usize::from(sb) * 2 + usize::from(bb)] = n;
        println!(
            "  {}: {} sections, {n} with an entry",
            pair(sb, bb),
            in_pair.len()
        );
    }

    // AC9: coverage, computed from the records and the plans.
    let by_order = |source_be: bool| checked.iter().filter(move |c| c.source_be == source_be);
    for source_be in [false, true] {
        let tag = if source_be { "be" } else { "le" };
        let says = |what: &str| format!("no {what} in the {tag}-source records");
        // (a) a DNG source.
        assert!(
            by_order(source_be).any(|c| c.shape == format!("dng/{tag}")),
            "{}",
            says("DNG source")
        );
        // (b) a TIFF source with an Interop IFD: a placed reading that holds an
        // InteropIFD entry, from a shape that is neither the DNG nor the JPEG blob.
        assert!(
            by_order(source_be)
                .filter(|c| !c.shape.starts_with("dng/") && !c.shape.starts_with("jpeg-"))
                .any(|c| c.sections.iter().any(|s| s.interop_entries)),
            "{}",
            says("TIFF source with an Interop IFD")
        );
        let blocks = || {
            by_order(source_be).flat_map(|c| c.sections.iter().map(move |s| (c.shape.as_str(), s)))
        };
        // (c) a block with an Exif IFD and no GPS IFD.
        assert!(
            blocks().any(|(_, s)| s.facts.has_exif && !s.facts.has_gps),
            "{}",
            says("block with no GPS IFD")
        );
        // (d) a block with a GPS IFD and no Exif IFD (`gps-only`).
        assert!(
            blocks().any(|(n, s)| n == format!("gps-only/{tag}")
                && s.facts.has_gps
                && !s.facts.has_exif),
            "{}",
            says("block with no Exif IFD")
        );
        // (e) an empty block (`neither`).
        assert!(
            blocks().any(|(n, s)| n == format!("neither/{tag}") && s.facts.empty),
            "{}",
            says("empty block")
        );
        // (f) a ByteOrder omission in an other-order section.
        assert!(
            blocks().any(|(_, s)| !s.same_order && s.facts.byte_order_omissions > 0),
            "{}",
            says("ByteOrder omission in the other order")
        );
    }
    // (g) each of the four pairs has a section with a non-empty entry list.
    for (i, n) in pair_with_entry.iter().enumerate() {
        assert!(
            *n > 0,
            "{}: no section with an entry",
            pair(i / 2 == 1, i % 2 == 1)
        );
    }
}

// ── AC6: the comparator is red on edited records ───────────────────────────

/// The record of `sample/le` (a source with Exif, GPS and Interop entries).
const SAMPLE: &str = "sample/le";
const SECTION: &str = "placed same 8";

/// A control run (the record as committed passes), then the edited record,
/// which must fail with a message naming the shape and the section, and
/// containing `what`. Returns the messages.
fn must_fail(edit: impl FnOnce(&mut Record), shape: &str, section: &str, what: &str) -> String {
    let mut rec = parse_record(&committed(shape)).expect("parse the committed record");
    let control = check_record(&rec.to_text());
    assert!(control.is_ok(), "control {shape}: {control:?}");
    edit(&mut rec);
    let Err(msgs) = check_record(&rec.to_text()) else {
        panic!("{shape} {section}: the edited record still passes");
    };
    let all = msgs.join("\n");
    let named = format!("{shape} {section}");
    assert!(all.contains(&named), "no message names {named:?}:\n{all}");
    assert!(all.contains(what), "no message holds {what:?}:\n{all}");
    all
}

fn section_mut<'a>(rec: &'a mut Record, name: &str) -> &'a mut exif_block_records::SectionRec {
    rec.sections
        .iter_mut()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no section {name}"))
}

/// The index of the first line of `lines` that is an entry (not a warning).
fn first_entry(lines: &[String]) -> usize {
    lines
        .iter()
        .position(|l| exif_block_judge::parse_line(l).is_some_and(|p| p.2 != "Warning"))
        .expect("a section with an entry")
}

#[test]
fn exif_block_comparator_is_red_when_value_changed() {
    must_fail(
        |rec| {
            let s = section_mut(rec, SECTION);
            let i = first_entry(&s.lines);
            s.lines[i].push_str("-CHANGED");
        },
        SAMPLE,
        SECTION,
        "entries differ",
    );
}

#[test]
fn exif_block_comparator_is_red_when_line_removed() {
    must_fail(
        |rec| {
            let s = section_mut(rec, SECTION);
            let i = first_entry(&s.lines);
            s.lines.remove(i);
        },
        SAMPLE,
        SECTION,
        "entries differ",
    );
}

#[test]
fn exif_block_comparator_is_red_when_omitted_line_added() {
    // Find, from the records and the plans, a section the library leaves an
    // entry out of whose source prints that entry; add the source's line to the
    // placed reading.
    let (shape, section, line) = recorded_shapes()
        .iter()
        .find_map(|s| {
            let rec = parse_record(&committed(&s.name)).ok()?;
            let exif_block_records::SourceRec::Input { lines, .. } = &rec.source else {
                return None;
            };
            let planned = plan_shape(s).ok()?;
            let src = parse_lines(lines);
            planned
                .sections
                .iter()
                .filter(|p| p.placed.is_ok())
                .find_map(|p| {
                    let at = src
                        .iter()
                        .position(|l| p.omitted.contains(&(l.0.clone(), l.1.clone())))?;
                    let raw = lines
                        .iter()
                        .find(|l| exif_block_judge::parse_line(l).as_ref() == Some(&src[at]))?;
                    Some((s.name.clone(), p.name.clone(), raw.clone()))
                })
        })
        .expect("a shape whose omitted entry the source prints");
    must_fail(
        |rec| section_mut(rec, &section).lines.push(line),
        &shape,
        &section,
        "entries differ",
    );
}

#[test]
fn exif_block_comparator_is_red_when_new_warning() {
    must_fail(
        |rec| {
            section_mut(rec, SECTION)
                .lines
                .push("[ExifTool] -      Warning : invented by the red-proof".to_string());
        },
        SAMPLE,
        SECTION,
        "new warning",
    );
}

#[test]
fn exif_block_comparator_is_red_when_source_line_removed() {
    must_fail(
        |rec| {
            // A source line the placed file also prints: dropping it from the
            // source leaves the placed reading with an extra line.
            let placed = parse_lines(&section_mut(rec, SECTION).lines);
            let exif_block_records::SourceRec::Input { lines, .. } = &mut rec.source else {
                panic!("the sample's source is run");
            };
            let at = lines
                .iter()
                .position(|l| {
                    exif_block_judge::parse_line(l)
                        .is_some_and(|p| p.2 != "Warning" && placed.contains(&p))
                })
                .expect("a source line the placed file prints");
            lines.remove(at);
        },
        SAMPLE,
        SECTION,
        "entries differ",
    );
}

#[test]
fn exif_block_comparator_is_red_when_digest_changed() {
    let all = must_fail(
        |rec| {
            let s = section_mut(rec, SECTION);
            let (len, digest) = s.output.expect("an output");
            s.output = Some((len, digest ^ 1));
            // Also change a line of the same section, so the judge would fail
            // if it were reached: without this, the assertion below holds
            // whether or not the digest failure stops the section.
            let i = first_entry(&s.lines);
            s.lines[i].push_str("-CHANGED");
        },
        SAMPLE,
        SECTION,
        "output digest differs",
    );
    // Refused before judging: the section's lines describe other bytes.
    assert!(
        !all.contains(&format!("{SAMPLE} {SECTION}: entries differ")),
        "the digest failure must stop the section before the judge:\n{all}"
    );
}

/// SPEC-050 AC5: a record holds an undecoded value by its bytes, so one hex
/// digit changed in a placed section is a difference the comparator must see.
#[test]
fn exif_block_comparator_is_red_when_blob_byte_changed() {
    must_fail(
        |rec| {
            let s = section_mut(rec, SECTION);
            let i = s
                .lines
                .iter()
                .position(|l| l.contains(" 0xa40b "))
                .expect("a 0xa40b line in the section");
            let line = &mut s.lines[i];
            let (head, hex) = line
                .rsplit_once("bytes: ")
                .unwrap_or_else(|| panic!("the line holds no hex: {line}"));
            let hex = hex.trim_end_matches(')').to_string();
            let first = if hex.starts_with('0') { '1' } else { '0' };
            *line = format!("{head}bytes: {first}{})", &hex[1..]);
        },
        "oecf-sfr-dsd/le",
        SECTION,
        "entries differ",
    );
}

// ── AC5: live re-recording ─────────────────────────────────────────────────

/// ExifTool is run again over every recorded shape and each record must come
/// back byte for byte as committed (the CI `oracle-records` job does the same
/// through `just oracle-record`). Skips loudly without ExifTool, and fails
/// without it under `DIAMOND_EXIF_REQUIRE_ORACLE=1`. Every run is under a 60 s
/// limit (`exif_block_records::RUN_LIMIT`); `-m` is never passed; the shapes
/// never hold a 0x014A probe and `two-hop-cycle` is not among them.
#[test]
fn exif_block_records_reproduce_live() {
    let test = "exif_block_records_reproduce_live";
    if !live_gate(test) {
        return;
    }
    let version = tools::exiftool_version().expect("exiftool -ver");
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    let fresh = record_all(&version, threads).unwrap_or_else(|e| panic!("{test}: {e}"));
    let committed: BTreeMap<String, String> = load_records(root()).into_iter().collect();
    let mut failures: Vec<String> = Vec::new();
    for (name, text) in &fresh {
        // SPEC-074: the live evidence is checked as well as compared.
        match parse_record(text) {
            Ok(rec) => failures.extend(exif_block_records::check_read_evidence(&rec)),
            Err(e) => failures.push(format!("{name}: the fresh record does not parse: {e}")),
        }
        match committed.get(name) {
            None => failures.push(format!("{name}: ExifTool made a record, none is committed")),
            Some(old) if old != text => {
                let at = old
                    .lines()
                    .zip(text.lines())
                    .position(|(a, b)| a != b)
                    .map_or_else(|| "a line count".to_string(), |i| format!("line {}", i + 1));
                failures.push(format!("{name}: differs from the committed record at {at}"));
            }
            Some(_) => {}
        }
    }
    let fresh_names: BTreeSet<&String> = fresh.iter().map(|(n, _)| n).collect();
    for name in committed.keys() {
        if !fresh_names.contains(name) {
            failures.push(format!("{name}: committed, but not in the recorded set"));
        }
    }
    println!(
        "{} records re-recorded with ExifTool {version}, {} differ",
        fresh.len(),
        failures.len()
    );
    assert!(failures.is_empty(), "{failures:#?}");
}

// ── Live helpers for AC7 and AC8 ───────────────────────────────────────────

/// One ExifTool run (60 s limit, the judge's selectors, no `-m`) over `files`
/// (at least two, so ExifTool prints a header for each): its listing by name.
/// Every file must first be read-succeeded as `tif` (SPEC-074): an `Err` names
/// the file and what ExifTool said. There is no exemption table here.
fn read_live_checked(
    label: &str,
    files: &[(&str, &[u8])],
) -> Result<BTreeMap<String, Vec<Line>>, String> {
    assert!(files.len() >= 2, "ExifTool prints no header for one file");
    let scratch = Scratch::new(label);
    for (name, bytes) in files {
        std::fs::write(scratch.0.join(name), bytes).expect("write file");
    }
    let paths: Vec<_> = files.iter().map(|(n, _)| scratch.0.join(n)).collect();
    // SPEC-074: ExifTool must have read each file as a TIFF before its listing
    // means anything. No exemption table: a live file that fails is a failure.
    let evidence =
        exif_block_records::evidence_run(&paths).unwrap_or_else(|e| panic!("{label}: {e}"));
    let unread: Vec<String> = files
        .iter()
        .filter_map(|(name, _)| {
            let Some((ft, err)) = evidence.get(*name) else {
                return Some(format!(
                    "exif_block_read: {label} {name}: the evidence run has no row"
                ));
            };
            exif_block_records::check_reading(
                label,
                name,
                "tif",
                std::slice::from_ref(ft),
                std::slice::from_ref(err),
                &[],
            )
            .err()
        })
        .collect();
    if !unread.is_empty() {
        return Err(unread.join("\n"));
    }
    let (last, rest) = paths.split_last().expect("files");
    let text = read_block_text(|selectors| {
        let mut args = selectors.to_vec();
        args.extend(rest.iter().map(|p| p.display().to_string()));
        tools::run_tool_with_limit("exiftool", &args, last, Duration::from_secs(60))
            .map(|o| o.stdout)
            .map_err(|e| format!("{e:?}"))
    })
    .unwrap_or_else(|e| panic!("{label}: exiftool: {e}"));
    let map = listing(&text);
    for (name, _) in files {
        assert!(map.contains_key(*name), "{label}: no listing for {name}");
    }
    Ok(map)
}

/// [`read_live_checked`], failing the test on an `Err`.
fn read_live(label: &str, files: &[(&str, &[u8])]) -> BTreeMap<String, Vec<Line>> {
    read_live_checked(label, files).unwrap_or_else(|e| panic!("{label}: {e}"))
}

fn rd16(b: &[u8], at: usize, be: bool) -> u16 {
    let w: [u8; 2] = b[at..at + 2].try_into().expect("two bytes");
    if be {
        u16::from_be_bytes(w)
    } else {
        u16::from_le_bytes(w)
    }
}

fn rd32(b: &[u8], at: usize, be: bool) -> u32 {
    let w: [u8; 4] = b[at..at + 4].try_into().expect("four bytes");
    if be {
        u32::from_be_bytes(w)
    } else {
        u32::from_le_bytes(w)
    }
}

/// An IFD's entries as (offset of the entry, tag, type, count, value field).
fn ifd_entries(b: &[u8], ifd: usize, be: bool) -> Vec<(usize, u16, u16, u32, u32)> {
    (0..usize::from(rd16(b, ifd, be)))
        .map(|i| {
            let e = ifd + 2 + i * 12;
            (
                e,
                rd16(b, e, be),
                rd16(b, e + 2, be),
                rd32(b, e + 4, be),
                rd32(b, e + 8, be),
            )
        })
        .collect()
}

/// IFD0's entry for `tag` (the placed file's IFD0 follows the block): the
/// entry's offset and its pointer value.
fn ifd0_pointer(b: &[u8], tag: u16, be: bool) -> (usize, usize) {
    let ifd0 = rd32(b, 4, be) as usize;
    let (e, _, _, _, v) = ifd_entries(b, ifd0, be)
        .into_iter()
        .find(|e| e.1 == tag)
        .unwrap_or_else(|| panic!("no 0x{tag:04x} in IFD0"));
    (e, v as usize)
}

/// The offset of the value of the first out-of-line RATIONAL (type 5, more than
/// 4 bytes) in the Exif, GPS or Interop IFD of a little-endian placed file.
fn out_of_line_rational(b: &[u8]) -> usize {
    let exif = ifd0_pointer(b, 0x8769, false).1;
    let gps = ifd0_pointer(b, 0x8825, false).1;
    let mut ifds = vec![exif, gps];
    if let Some(i) = ifd_entries(b, exif, false).iter().find(|e| e.1 == 0xA005) {
        ifds.push(i.4 as usize);
    }
    ifds.iter()
        .flat_map(|&i| ifd_entries(b, i, false))
        .find(|e| e.2 == 5 && e.3 * 8 > 4)
        .map(|e| e.4 as usize)
        .expect("an out-of-line RATIONAL in the placed block")
}

/// AC7: `sample/le` placed at base 8 in its own order. A control run of the
/// uncorrupted file passes the judge; the corrupted one must fail it.
fn judge_is_red_on(test: &str, corrupt: impl FnOnce(&mut Vec<u8>)) -> Vec<String> {
    judge_is_red_on_shape(test, SAMPLE, corrupt)
}

/// [`judge_is_red_on`] for any recorded shape, placed at base 8 in its own
/// order.
fn judge_is_red_on_shape(
    test: &str,
    shape_name: &str,
    corrupt: impl FnOnce(&mut Vec<u8>),
) -> Vec<String> {
    if !live_gate(test) {
        return Vec::new();
    }
    let shape = recorded_shapes()
        .iter()
        .find(|s| s.name == shape_name)
        .unwrap_or_else(|| panic!("no shape {shape_name}"));
    let planned = plan_shape(shape).expect("plan the sample");
    let section = planned
        .sections
        .iter()
        .find(|s| s.name == SECTION)
        .expect("placed same 8");
    let good = section.placed.clone().expect("the sample builds");
    let mut bad = good.clone();
    corrupt(&mut bad);
    assert_ne!(good, bad, "{test}: the corruption changed nothing");
    let read = read_live(
        test,
        &[
            ("src.tif", &shape.bytes),
            ("good.tif", &good),
            ("bad.tif", &bad),
        ],
    );
    let run = |file: &str| {
        judge(
            shape_name,
            SECTION,
            true,
            &section.omitted,
            Some(&read["src.tif"]),
            &read[file],
        )
    };
    assert_eq!(run("good.tif"), Ok(()), "{test}: the control must pass");
    let Err(msgs) = run("bad.tif") else {
        panic!("{test}: the judge passed the corrupted file");
    };
    println!("{test}: red with {} message(s): {}", msgs.len(), msgs[0]);
    msgs
}

#[test]
fn exif_block_judge_is_red_on_flipped_value_byte() {
    judge_is_red_on("exif_block_judge_is_red_on_flipped_value_byte", |b| {
        let at = out_of_line_rational(b);
        b[at] ^= 0x01;
    });
}

#[test]
fn exif_block_judge_is_red_on_moved_exif_pointer() {
    judge_is_red_on("exif_block_judge_is_red_on_moved_exif_pointer", |b| {
        let (entry, target) = ifd0_pointer(b, 0x8769, false);
        let moved = u32::try_from(target + 2).expect("offset");
        b[entry + 8..entry + 12].copy_from_slice(&moved.to_le_bytes());
    });
}

#[test]
fn exif_block_judge_is_red_on_short_gps_count() {
    judge_is_red_on("exif_block_judge_is_red_on_short_gps_count", |b| {
        let gps = ifd0_pointer(b, 0x8825, false).1;
        let count = rd16(b, gps, false);
        assert!(count > 1, "the sample's GPS IFD has entries");
        b[gps..gps + 2].copy_from_slice(&(count - 1).to_le_bytes());
    });
}

/// The offset of the value of `tag` (more than 4 bytes, so out of line) in the
/// Exif IFD of a little-endian placed file.
fn exif_value_offset(b: &[u8], tag: u16) -> usize {
    let exif = ifd0_pointer(b, 0x8769, false).1;
    ifd_entries(b, exif, false)
        .into_iter()
        .find(|e| e.1 == tag && e.3 > 4)
        .map(|e| e.4 as usize)
        .unwrap_or_else(|| panic!("no out-of-line 0x{tag:04x} in the Exif IFD"))
}

/// `every-type/le`'s 0xF202 (ASCII) and 0xF207 (UNDEFINED) both hold the seven
/// bytes `01 26 4b 70 95 ba df`. ExifTool prints a control byte as `.` in a
/// plain value and a byte that is not UTF-8 as its own (invalid) byte; the
/// harness used to turn that byte into U+FFFD, so changing `0x95` to `0x94`
/// went unseen. SPEC-026 verify round 1, item 1.
const EVERY_TYPE: &str = "every-type/le";
const SEVEN_BYTES: [u8; 7] = [0x01, 0x26, 0x4b, 0x70, 0x95, 0xba, 0xdf];

#[test]
fn exif_block_judge_is_red_on_non_utf8_byte() {
    judge_is_red_on_shape(
        "exif_block_judge_is_red_on_non_utf8_byte",
        EVERY_TYPE,
        |b| {
            let at = exif_value_offset(b, 0xF207);
            assert_eq!(b[at..at + 7], SEVEN_BYTES, "0xF207 holds other bytes");
            b[at + 4] = 0x94;
        },
    );
}

#[test]
fn exif_block_judge_is_red_on_control_byte() {
    judge_is_red_on_shape("exif_block_judge_is_red_on_control_byte", EVERY_TYPE, |b| {
        let at = exif_value_offset(b, 0xF202);
        assert_eq!(b[at..at + 7], SEVEN_BYTES, "0xF202 holds other bytes");
        b[at] = 0x02;
    });
}

/// SPEC-050: `oecf-sfr-dsd/le` holds three undecoded values in its Exif IFD
/// (0x8828, 0xA20C and 0xA40B). ExifTool lists 0x8828 and 0xA40B as
/// `(Binary data N bytes, ...)`, so a changed byte of either was invisible to
/// the list-mode judge. Each test flips one byte of one of them; together they
/// show that two blob lines of one file are each paired with their own bytes.
const OECF_SFR_DSD: &str = "oecf-sfr-dsd/le";

#[test]
fn exif_block_judge_is_red_on_changed_blob_byte() {
    let test = "exif_block_judge_is_red_on_changed_blob_byte";
    let msgs = judge_is_red_on_shape(test, OECF_SFR_DSD, |b| {
        // 0xA40B: `X\0`, `01 00 02 00` after two SHORTs; its last byte.
        let at = exif_value_offset(b, 0xA40B);
        b[at + 9] ^= 0x01;
    });
    if msgs.is_empty() {
        return; // skipped without ExifTool (the gate printed it)
    }
    assert!(
        msgs.iter()
            .any(|m| m.contains("entries differ") && m.contains("DeviceSettingDescription")),
        "{test}: {msgs:?}"
    );
}

#[test]
fn exif_block_judge_is_red_on_changed_oecf_byte() {
    let test = "exif_block_judge_is_red_on_changed_oecf_byte";
    let msgs = judge_is_red_on_shape(test, OECF_SFR_DSD, |b| {
        // 0x8828: `02 00 02 00`, then `A\0B\0`: byte 4 is `A`.
        let at = exif_value_offset(b, 0x8828);
        assert_eq!(b[at + 4], b'A', "0x8828 holds other bytes");
        b[at + 4] ^= 0x02;
    });
    if msgs.is_empty() {
        return; // skipped without ExifTool (the gate printed it)
    }
    assert!(
        msgs.iter()
            .any(|m| m.contains("entries differ") && m.contains("Opto-ElectricConvFactor")),
        "{test}: {msgs:?}"
    );
}

// ── SPEC-074: the read-succeeded check ────────────────────────────────────

/// AC2: the readings that are not read-succeeded are exactly
/// `EXIF_BLOCK_READ_FAILS`, field for field, over every run section of every
/// committed record.
#[test]
fn exif_block_read_fails_is_exactly_the_failed_readings() {
    let mut failed: BTreeSet<(String, String, String, String)> = BTreeSet::new();
    let mut run = 0usize;
    let mut problems: Vec<String> = Vec::new();
    for (file, text) in load_records(root()) {
        let rec = parse_record(&text).unwrap_or_else(|e| panic!("{file}: {e}"));
        for r in readings(&rec) {
            run += 1;
            let (Some(ft), Some(err)) = (r.filetype.first(), r.error.first()) else {
                problems.push(format!("{} {}: no evidence", rec.shape, r.section));
                continue;
            };
            if r.filetype.len() != 1 || r.error.len() != 1 {
                problems.push(format!("{} {}: doubled evidence", rec.shape, r.section));
            }
            if !read_succeeded(r.expected, ft, err) {
                failed.insert((
                    rec.shape.clone(),
                    r.section.clone(),
                    ft.clone(),
                    err.clone(),
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
    let want: BTreeSet<(String, String, String, String)> = EXIF_BLOCK_READ_FAILS
        .iter()
        .map(|r| {
            (
                r.shape.to_string(),
                r.section.to_string(),
                r.filetype.to_string(),
                r.error.to_string(),
            )
        })
        .collect();
    assert_eq!(
        failed, want,
        "the readings that are not read-succeeded, against EXIF_BLOCK_READ_FAILS"
    );
    assert_eq!(run, 3048, "run sections counted (608 sources, 2440 placed)");
}

/// An edit of one reading of `shape`, which `check_record` must refuse with a
/// message that names the shape and the section and holds `what`.
fn must_fail_read(
    shape: &str,
    section: &str,
    what: &str,
    edit: impl FnOnce(&mut Vec<String>, &mut Vec<String>),
) {
    let all = must_fail(
        |rec| {
            let (filetype, error) = match section {
                "source" => match &mut rec.source {
                    SourceRec::Input {
                        filetype, error, ..
                    } => (filetype, error),
                    SourceRec::NotRun(_) => panic!("{shape}: the source is not run"),
                },
                other => {
                    let s = section_mut(rec, other);
                    (&mut s.filetype, &mut s.error)
                }
            };
            edit(filetype, error);
        },
        shape,
        section,
        "exif_block_read:",
    );
    assert!(all.contains(what), "no message holds {what:?}:\n{all}");
}

#[test]
fn red_replay_placed_read_as_txt() {
    must_fail_read(
        SAMPLE,
        SECTION,
        "filetype \"txt\" is not \"tif\"",
        |ft, _| {
            *ft = vec!["txt".to_string()];
        },
    );
}

#[test]
fn red_replay_placed_with_an_error() {
    must_fail_read(
        SAMPLE,
        SECTION,
        "error \"File format error\" is not \"-\"",
        |_, err| *err = vec!["File format error".to_string()],
    );
}

#[test]
fn red_replay_dng_source_read_as_tif() {
    must_fail_read(
        "dng/le",
        "source",
        "filetype \"tif\" is not \"dng\"",
        |ft, _| {
            *ft = vec!["tif".to_string()];
        },
    );
}

#[test]
fn red_replay_dng_placed_read_as_dng() {
    must_fail_read(
        "dng/le",
        SECTION,
        "filetype \"dng\" is not \"tif\"",
        |ft, _| *ft = vec!["dng".to_string()],
    );
}

#[test]
fn red_replay_section_without_a_filetype() {
    must_fail_read(SAMPLE, SECTION, "has no `# filetype:` line", |ft, _| {
        ft.clear();
    });
}

#[test]
fn red_replay_duplicate_evidence() {
    must_fail_read(SAMPLE, SECTION, "has 2 `# error:` lines", |_, err| {
        err.push("-".to_string());
    });
}

/// AC4: an exempt reading must match its row exactly.
#[test]
fn red_exempt_row_must_match() {
    must_fail_read(
        "no-ifd0/le",
        "source",
        "its EXIF_BLOCK_READ_FAILS row says",
        |_, err| *err = vec!["x".to_string()],
    );
}

/// AC5: a file that is not a TIFF, named `.tif`, fails the live read. The
/// control, two real files, passes.
fn live_read_fails_on(test: &str, bad: &[u8], what: &str) {
    if !live_gate(test) {
        return;
    }
    let shape = recorded_shapes()
        .iter()
        .find(|s| s.name == SAMPLE)
        .expect("the sample shape");
    let control = read_live_checked(test, &[("a.tif", &shape.bytes), ("b.tif", &shape.bytes)]);
    assert!(
        control.is_ok(),
        "{test}: the control must pass: {control:?}"
    );
    let Err(e) = read_live_checked(test, &[("a.tif", &shape.bytes), ("bad.tif", bad)]) else {
        panic!("{test}: the live read passed a file that is not a TIFF");
    };
    assert!(e.contains("exif_block_read:"), "{test}: {e}");
    assert!(
        e.contains("bad.tif"),
        "{test}: the error names no file: {e}"
    );
    assert!(e.contains(what), "{test}: no {what:?} in: {e}");
}

#[test]
fn red_live_plain_text_tif() {
    live_read_fails_on(
        "red_live_plain_text_tif",
        b"This is plain text, not a TIFF.\n",
        "txt",
    );
}

#[test]
fn red_live_random_bytes_tif() {
    // 256 fixed pseudo-random bytes (an LCG), so the file never changes.
    let mut x: u32 = 0x1234_5678;
    let bytes: Vec<u8> = (0..256)
        .map(|_| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            x.to_be_bytes()[0]
        })
        .collect();
    live_read_fails_on("red_live_random_bytes_tif", &bytes, "File format error");
}

// ── SPEC-050 AC1: `fill_blobs` and `has_blob`, no ExifTool ─────────────────

/// ExifTool's list line for a blob of `n` bytes.
fn blob_line(id: &str, name: &str, n: usize) -> String {
    format!("[ExifIFD]       {id} {name:<30} : (Binary data {n} bytes, use -b option to extract)")
}

const DSD: &str = "DeviceSettingDescription";

#[test]
fn fill_blobs_writes_base64_blob_bytes_as_hex() {
    let list = format!(
        "======== /d/a.tif\n[ExifIFD]       0x8827 ISO                            : 100\n{}\n",
        blob_line("0xa40b", DSD, 10)
    );
    // Bytes 0x0A to 0x13, as `exiftool -j -b` prints them.
    let json = r#"[{
  "SourceFile": "/d/a.tif",
  "ExifIFD:ISO": 100,
  "ExifIFD:DeviceSettingDescription": "base64:CgsMDQ4PEBESEw=="
}]"#;
    assert!(exif_block_judge::has_blob(&list));
    let got = exif_block_judge::fill_blobs(&list, json).expect("fill");
    let want = list.replace(
        "(Binary data 10 bytes, use -b option to extract)",
        "(Binary data 10 bytes: 0a0b0c0d0e0f10111213)",
    );
    assert_eq!(got, want);
}

#[test]
fn fill_blobs_writes_text_blob_bytes_as_hex() {
    let list = format!(
        "======== /d/a.tif\n{}\n{}\n",
        blob_line("0xa40b", DSD, 10),
        blob_line("0x8828", "Opto-ElectricConvFactor", 5)
    );
    // A printable value comes as its own text, and one with a quote, a
    // backslash and a non-ASCII character as an escaped JSON string
    // (`"q\é` is 5 bytes in UTF-8).
    let json = r#"[{
  "SourceFile": "/d/a.tif",
  "ExifIFD:DeviceSettingDescription": "HELLOWORLD",
  "ExifIFD:Opto-ElectricConvFactor": "\"q\\é"
}]"#;
    let got = exif_block_judge::fill_blobs(&list, json).expect("fill");
    assert!(
        got.contains("(Binary data 10 bytes: 48454c4c4f574f524c44)"),
        "{got}"
    );
    assert!(got.contains("(Binary data 5 bytes: 22715cc3a9)"), "{got}");
    assert!(!got.contains("use -b option"), "{got}");
}

#[test]
fn fill_blobs_reads_a_number_as_its_text() {
    // A one-entry value ExifTool holds as binary: the list says N = the length
    // of the number's text, and `-j -b` gives the number unquoted.
    let list = format!("======== /d/a.tif\n{}\n", blob_line("0xa40b", DSD, 3));
    let json = r#"[{"SourceFile": "/d/a.tif", "ExifIFD:DeviceSettingDescription": 300}]"#;
    let got = exif_block_judge::fill_blobs(&list, json).expect("fill");
    assert!(got.contains("(Binary data 3 bytes: 333030)"), "{got}");
    // The length check holds for a number too.
    let json = r#"[{"SourceFile": "/d/a.tif", "ExifIFD:DeviceSettingDescription": 30}]"#;
    let e = exif_block_judge::fill_blobs(&list, json).expect_err("length");
    assert!(e.contains("length"), "{e}");
}

#[test]
fn fill_blobs_pairs_copies_in_order() {
    // Two entries of one tag in one file: the first is `Copy1:` in the JSON,
    // the second the plain key. Another file's object holds the same tag with
    // other bytes and must not be mixed in.
    let list = format!(
        "======== /d/a.tif\n{}\n{}\n======== /d/b.tif\n{}\n",
        blob_line("0xa40b", DSD, 3),
        blob_line("0xa40b", DSD, 4),
        blob_line("0xa40b", DSD, 1),
    );
    let json = r#"[{
  "SourceFile": "/d/a.tif",
  "ExifIFD:Copy1:DeviceSettingDescription": "base64:AQID",
  "ExifIFD:DeviceSettingDescription": "base64:BAUGBw=="
},{
  "SourceFile": "/d/b.tif",
  "ExifIFD:DeviceSettingDescription": "base64:/w=="
}]"#;
    let got = exif_block_judge::fill_blobs(&list, json).expect("fill");
    let hex: Vec<&str> = got
        .lines()
        .filter_map(|l| l.rsplit_once("bytes: "))
        .map(|(_, h)| h)
        .collect();
    assert_eq!(hex, ["010203)", "04050607)", "ff)"]);
}

#[test]
fn fill_blobs_refuses_a_bad_pairing() {
    let list = |n: usize, copies: usize| {
        let mut t = "======== /d/a.tif\n".to_string();
        for _ in 0..copies {
            t.push_str(&blob_line("0xa40b", DSD, n));
            t.push('\n');
        }
        t
    };
    let obj = |keys: &str| format!("[{{\"SourceFile\": \"/d/a.tif\"{keys}}}]");
    let key = |k: &str, v: &str| format!(",\"ExifIFD:{k}\": {v}");
    let fails = |list: String, json: String, cause: &str| {
        let e = exif_block_judge::fill_blobs(&list, &json).expect_err(cause);
        assert!(
            e.contains("/d/a.tif"),
            "{cause}: the error names no file: {e}"
        );
        assert!(e.contains(DSD), "{cause}: the error names no tag: {e}");
        assert!(e.contains(cause), "{cause}: not in the error: {e}");
    };
    // The control: a good pairing fills.
    let good = obj(&key(DSD, "\"base64:AQID\""));
    assert!(exif_block_judge::fill_blobs(&list(3, 1), &good).is_ok());
    // A length that is not the line's N.
    fails(list(4, 1), good.clone(), "length");
    // No key for the tag.
    fails(list(3, 1), obj(&key("ISO", "100")), "no key");
    // Two lines, one key.
    fails(list(3, 2), good.clone(), "line(s)");
    // A value that is not a string.
    fails(list(3, 1), obj(&key(DSD, "[1,2,3]")), "not a string");
    // Invalid base64, and an invalid escape.
    fails(list(3, 1), obj(&key(DSD, "\"base64:A*ID\"")), "base64");
    fails(list(3, 1), obj(&key(DSD, "\"a\\qb\"")), "escape");
    // A lone surrogate escape.
    fails(list(3, 1), obj(&key(DSD, "\"\\ud83d\"")), "escape");
    // Strict base64, each against a line whose N is what a lax decode would
    // give, so only the strictness can refuse it: unused bits not zero
    // (`AQJ=` is 01 02 lax), a length that is not a multiple of 4 (`AQI` is
    // 01 02 lax), and padding before the last group (`AQ==AQID` is 01 01 02 03
    // lax).
    fails(list(2, 1), obj(&key(DSD, "\"base64:AQJ=\"")), "base64");
    fails(list(2, 1), obj(&key(DSD, "\"base64:AQI\"")), "base64");
    fails(list(4, 1), obj(&key(DSD, "\"base64:AQ==AQID\"")), "base64");
    // The controls: the strict forms of the same bytes fill.
    assert!(exif_block_judge::fill_blobs(&list(2, 1), &obj(&key(DSD, "\"base64:AQI=\""))).is_ok());
}

#[test]
fn fill_blobs_pairs_each_group_with_its_own_key() {
    // The same tag name in two groups of one file: each line takes the bytes
    // of its own group's key, wherever the keys sit in the object. The Interop
    // key comes first, so an in-order pairing that ignores the group fails.
    let list = "======== /d/a.tif\n\
[ExifIFD]       0xa40b DeviceSettingDescription       : (Binary data 2 bytes, use -b option to extract)\n\
[InteropIFD]    0xa40b DeviceSettingDescription       : (Binary data 3 bytes, use -b option to extract)\n";
    let json = r#"[{
  "SourceFile": "/d/a.tif",
  "InteropIFD:Copy1:DeviceSettingDescription": "base64:BAUG",
  "ExifIFD:DeviceSettingDescription": "base64:AQI="
}]"#;
    let got = exif_block_judge::fill_blobs(list, json).expect("fill");
    let want = list
        .replacen(
            "(Binary data 2 bytes, use -b option to extract)",
            "(Binary data 2 bytes: 0102)",
            1,
        )
        .replacen(
            "(Binary data 3 bytes, use -b option to extract)",
            "(Binary data 3 bytes: 040506)",
            1,
        );
    assert_eq!(got, want);
}

#[test]
fn fill_blobs_matches_each_file_by_its_full_path() {
    // Two files with one last path component: each section takes the object
    // of its own full path, whatever the order of the objects.
    let list = format!(
        "======== /d1/a.tif\n{}\n======== /d2/a.tif\n{}\n",
        blob_line("0xa40b", DSD, 1),
        blob_line("0xa40b", DSD, 1),
    );
    let json = r#"[{
  "SourceFile": "/d2/a.tif",
  "ExifIFD:DeviceSettingDescription": "base64:Ag=="
},{
  "SourceFile": "/d1/a.tif",
  "ExifIFD:DeviceSettingDescription": "base64:AQ=="
}]"#;
    let got = exif_block_judge::fill_blobs(&list, json).expect("fill");
    let hex: Vec<&str> = got
        .lines()
        .filter_map(|l| l.rsplit_once("bytes: "))
        .map(|(_, h)| h)
        .collect();
    assert_eq!(hex, ["01)", "02)"]);
}

#[test]
fn fill_blobs_refuses_a_blob_under_no_header_or_no_object() {
    let line = blob_line("0xa40b", DSD, 3);
    let json = r#"[{"SourceFile": "/d/a.tif", "ExifIFD:DeviceSettingDescription": "base64:AQID"}]"#;
    // A blob line before any `========` header.
    let e = exif_block_judge::fill_blobs(&format!("{line}\n"), json).expect_err("no header");
    assert!(e.contains(DSD), "{e}");
    // A header whose file has no object.
    let e = exif_block_judge::fill_blobs(&format!("======== /d/other.tif\n{line}\n"), json)
        .expect_err("no object");
    assert!(e.contains("/d/other.tif"), "{e}");
}

#[test]
fn fill_blobs_leaves_a_listing_without_blobs_unchanged() {
    let list = "======== /d/a.tif\n[ExifIFD]       0x8827 ISO                            : 100\n[ExifTool]      -      Warning                        : x : (Binary data 3 bytes)\r\n\n";
    assert!(!exif_block_judge::has_blob(list));
    let got = exif_block_judge::fill_blobs(list, "[]").expect("no blob, no pairing");
    assert_eq!(got, list);
}

/// The second run is made only for a listing with a blob line, with the blob
/// selectors and a `-Group:Name` for each such tag; a listing without one is
/// returned as read after one run.
#[test]
fn read_block_text_makes_the_second_run_only_for_a_blob() {
    let selectors = exif_block_judge::selector_args();
    let blob_selectors = exif_block_judge::blob_selector_args();
    assert!(!blob_selectors.iter().any(|a| a == "-m" || a == "-H"));

    let plain = "======== /d/a.tif\n[ExifIFD]       0x8827 ISO                            : 100\n";
    let mut calls: Vec<Vec<String>> = Vec::new();
    let got = exif_block_judge::read_block_text(|args| {
        calls.push(args.to_vec());
        Ok(plain.as_bytes().to_vec())
    });
    assert_eq!(got.as_deref(), Ok(plain));
    assert_eq!(calls.len(), 1, "one run for a listing with no blob");
    assert_eq!(calls[0], selectors);

    let list = format!("======== /d/a.tif\n{}\n", blob_line("0xa40b", DSD, 3));
    let json = r#"[{"SourceFile": "/d/a.tif", "ExifIFD:DeviceSettingDescription": "base64:AQID"}]"#;
    let mut calls: Vec<Vec<String>> = Vec::new();
    let got = exif_block_judge::read_block_text(|args| {
        calls.push(args.to_vec());
        Ok(if calls.len() == 1 { &list } else { json }
            .as_bytes()
            .to_vec())
    })
    .expect("read");
    assert!(got.contains("(Binary data 3 bytes: 010203)"), "{got}");
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0], selectors);
    let mut want = blob_selectors;
    want.push(format!("-ExifIFD:{DSD}"));
    assert_eq!(calls[1], want);

    // A run that fails, or JSON that is not UTF-8, is an `Err`, never a skip.
    let e = exif_block_judge::read_block_text(|args| {
        if args == selectors.as_slice() {
            Ok(list.as_bytes().to_vec())
        } else {
            Ok(vec![b'[', 0xff])
        }
    })
    .expect_err("not UTF-8");
    assert!(e.contains("not UTF-8"), "{e}");
}

// ── AC8: a fault the block's own self-check shares ─────────────────────────

/// SPEC-026 Design measurements: `type_size` in `src/tiff/types.rs` serves the
/// walk and the block's readback self-check alike. Sizing DOUBLE (12) as 4 in a
/// staged copy leaves `exif_block` and `write` succeeding (the self-check reads
/// with the same wrong size), and ExifTool reads `every-type`'s 0xF20C (DOUBLE,
/// count 3) differently in the Exif, GPS and Interop IFDs. It shows only with
/// `-u` (0xF2xx has no name) and only in the same-order run, which is why the
/// judge reads `-u` and the live test compares `order_shapes()` in both runs.
///
/// A control copy (no injection) and the mutant are staged apart, each with its
/// own target directory (one shared directory gave the second run the first's
/// binary at design). Per shape, `every-type/le` and `every-type/be` at base 8:
/// the control's placed file equals the repo library's and the judge passes;
/// the mutant's `write` succeeds, the judge fails, and 0xF20C differs in all
/// three groups.
#[test]
fn exif_block_judge_catches_a_fault_the_self_check_shares() {
    let test = "exif_block_judge_catches_a_fault_the_self_check_shares";
    if !live_gate(test) {
        return;
    }
    let control_dir = probe::TempDir::new("block-control");
    let mutant_dir = probe::TempDir::new("block-mutant");
    probe::stage_probe_crate(control_dir.path(), None);
    let inject = |src: &Path| {
        probe::inject_replace(
            &src.join("tiff/types.rs"),
            "5 | 10 | 12 => Some(8),",
            &format!("5 | 10 => Some(8), 12 => Some(4), {}", probe::MARKER),
        );
    };
    probe::stage_probe_crate(mutant_dir.path(), Some(&inject));
    let control_bin = probe::build_probe(control_dir.path()).expect("build the control probe");
    let mutant_bin = probe::build_probe(mutant_dir.path()).expect("build the mutant probe");
    assert_ne!(control_bin, mutant_bin, "the two copies share a binary");

    let work = Scratch::new("block-shared-fault");
    for tag in ["le", "be"] {
        let name = format!("every-type/{tag}");
        let shape = recorded_shapes()
            .iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("no shape {name}"));
        let planned = plan_shape(shape).expect("plan every-type");
        let section = planned
            .sections
            .iter()
            .find(|s| s.name == SECTION)
            .expect("placed same 8");
        let repo = section.placed.clone().expect("every-type builds");
        let input = work.0.join(format!("every-type-{tag}.tif"));
        std::fs::write(&input, &shape.bytes).expect("write the source");

        let control = probe::run_probe_block(&control_bin, &input, 8)
            .unwrap_or_else(|e| panic!("{name}: control probe: {e}"));
        assert_eq!(control, repo, "{name}: the control copy places other bytes");
        let mutant = probe::run_probe_block(&mutant_bin, &input, 8)
            .unwrap_or_else(|e| panic!("{name}: the mutant's write must succeed: {e}"));
        assert_ne!(mutant, repo, "{name}: the mutant made the same file");

        let read = read_live(
            &format!("{test}-{tag}"),
            &[
                ("src.tif", &shape.bytes),
                ("control.tif", &control),
                ("mutant.tif", &mutant),
            ],
        );
        let run = |file: &str| {
            judge(
                &name,
                SECTION,
                true,
                &section.omitted,
                Some(&read["src.tif"]),
                &read[file],
            )
        };
        assert_eq!(run("control.tif"), Ok(()), "{name}: the control must pass");
        let Err(msgs) = run("mutant.tif") else {
            panic!("{name}: the judge passed the DOUBLE-is-4 mutant");
        };
        assert!(msgs
            .iter()
            .all(|m| m.starts_with(&format!("{name} {SECTION}: "))));

        // 0xF20C must differ in each of the three groups, computed from the two
        // readings (the judge's message prints both lists whole).
        let f20c = |lines: &[Line], group: &str| -> Vec<String> {
            lines
                .iter()
                .filter(|l| l.0 == group && l.1 == "0xf20c")
                .map(|l| l.3.clone())
                .collect()
        };
        for group in ["ExifIFD", "GPS", "InteropIFD"] {
            let (src, got) = (
                f20c(&read["src.tif"], group),
                f20c(&read["mutant.tif"], group),
            );
            assert!(
                !src.is_empty(),
                "{name}: the source prints no {group} 0xF20C"
            );
            assert_ne!(src, got, "{name}: 0xF20C reads the same in {group}");
        }
        println!(
            "{name}: control green, mutant red ({} message(s))",
            msgs.len()
        );
    }
}
