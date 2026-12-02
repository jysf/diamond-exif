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
#[path = "support/real_shapes.rs"]
mod real_shapes;
#[path = "support/strip_shapes.rs"]
mod strip_shapes;
#[path = "support/tiff_shapes.rs"]
mod tiff_shapes;
#[path = "support/tools.rs"]
mod tools;

use std::collections::BTreeSet;
use std::path::Path;

use exif_block_judge::parse_lines;
use exif_block_records::{
    check_record, file_name, load_records, parse_record, plan_shape, recorded_shapes, Checked,
    Record,
};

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
        println!("  {}: {} sections, {n} with an entry", pair(sb, bb), in_pair.len());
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

fn sample_record() -> Record {
    parse_record(&committed(SAMPLE)).expect("parse the committed record")
}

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
