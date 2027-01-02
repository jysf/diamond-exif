//! SPEC-093 (design §8): the oracle matrix. Every cell of container x
//! operation x condition is measured against ExifTool, or pinned as refused,
//! and a cell with neither fails.
//!
//! Six containers (JPEG, TIFF, DNG, PNG, WebP, HEIC), three conditions (an ICC
//! profile, a C2PA manifest, a thumbnail) and six operations (read and the five
//! strip presets): 108 cells over 18 fixtures that share one Exif block.
//!
//! **What the thumbnail column is about.** It is the thumbnail of IFD1, and
//! nothing else. A preview outside IFD1, such as a DNG's SubIFD preview, and
//! the metadata inside one, are kept by every preset
//! (`preview-outside-ifd1-not-thumbnail`). The DNG column is not a claim about
//! previews.
//!
//! Well-formed files only: damage is covered by the write differential and the
//! strip tests.
//!
//! **What a reading cannot see.** ExifTool does not report bytes that nothing
//! points at, such as an unlinked thumbnail that was not zeroed. So each removed
//! value, and the thumbnail, profile or manifest, is also searched for in the
//! output's bytes, in pieces of 4 bytes (8 for the last three). Less than a
//! piece, and a run with fewer than 4 different bytes, is not seen here. Nor are
//! the inline values that say nothing of a person (ISO, orientation).
//!
//! The records (`tests/oracle-fixtures/exiftool-matrix/`, one per fixture)
//! replay without ExifTool: our `strip` is recomputed and must match the length
//! and digest each section was read from. `records_reproduce_live` re-runs
//! ExifTool. Without it that test prints `SKIP` and passes, unless
//! `DIAMOND_EXIF_REQUIRE_ORACLE=1`. ExifTool is run, never read or linked.
//!
//! Every rule is shown red on an in-memory edit (`red_*`), after a control that
//! passes.

#[path = "support/c2pa_shapes.rs"]
mod c2pa_shapes;
#[path = "support/exif_layout.rs"]
mod exif_layout;
#[path = "support/exif_records.rs"]
mod exif_records;
#[path = "support/exiftool_write.rs"]
mod exiftool_write;
#[path = "support/heic_item_shapes.rs"]
mod heic_item_shapes;
#[path = "support/heic_shapes.rs"]
mod heic_shapes;
#[path = "support/listing_read.rs"]
mod listing_read;
#[path = "support/matrix_records.rs"]
mod matrix_records;
#[path = "support/matrix_shapes.rs"]
mod matrix_shapes;
#[path = "support/oracle_jpeg.rs"]
mod oracle_jpeg;
#[path = "support/oracle_png.rs"]
mod oracle_png;
#[path = "support/oracle_tiff.rs"]
mod oracle_tiff;
#[path = "support/oracle_webp.rs"]
mod oracle_webp;
#[path = "support/passthrough_shapes.rs"]
mod passthrough_shapes;
#[path = "support/real_shapes.rs"]
mod real_shapes;
#[path = "support/strip_shapes.rs"]
mod strip_shapes;
#[path = "support/tiff_shapes.rs"]
mod tiff_shapes;
#[path = "support/tools.rs"]
mod tools;
#[path = "support/write_records.rs"]
mod write_records;
#[path = "support/write_shapes.rs"]
mod write_shapes;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::OnceLock;

use exif_core::StripPolicy;

use matrix_records::{
    cells, condition_bytes, coverage, judge_m1, judge_m2, judge_m3, judge_m4, judge_m5, judge_m6,
    judge_m7, judge_replay, matches, our_reading, pinned_refusal, refusal_text, stale_pins,
    unused_entries, Cell, Coverage, Op, Parity, Records, LOST, PARITY, REFUSED, REMOVED_BYTES,
};
use matrix_shapes::{is_tiff_file, MatrixFixture, CONDITIONS, CONTAINERS};
use write_records::{parse_record, Line, Record};

const REQUIRE_VAR: &str = "DIAMOND_EXIF_REQUIRE_ORACLE";

fn live_gate(test: &str) -> bool {
    if tools::exiftool_available() {
        return true;
    }
    if std::env::var(REQUIRE_VAR).as_deref() == Ok("1") {
        panic!("{test}: exiftool is not on PATH and {REQUIRE_VAR}=1 makes that a failure");
    }
    println!("SKIP {test} \u{2014} exiftool not on PATH");
    false
}

fn fixtures() -> &'static Vec<MatrixFixture> {
    static F: OnceLock<Vec<MatrixFixture>> = OnceLock::new();
    F.get_or_init(matrix_shapes::fixtures)
}

fn fixture(name: &str) -> &'static MatrixFixture {
    fixtures()
        .iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("no fixture named {name}"))
}

fn record_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(matrix_records::RECORD_DIR)
}

fn committed_text(name: &str) -> String {
    let path = record_dir().join(format!("{name}.txt"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "cannot read {}: {e} (run `just oracle-record`)",
            path.display()
        )
    })
}

fn records() -> &'static Records {
    static R: OnceLock<Records> = OnceLock::new();
    R.get_or_init(|| {
        fixtures()
            .iter()
            .map(|f| {
                let text = committed_text(&f.name);
                let record = parse_record(&text).unwrap_or_else(|e| panic!("{}: {e}", f.name));
                (f.name.clone(), record)
            })
            .collect()
    })
}

fn record(name: &str) -> &'static Record {
    &records()[name]
}

fn lines(name: &str, section: &str) -> Vec<Line> {
    record(name)
        .section(section)
        .unwrap_or_else(|| panic!("{name}: no {section} section"))
        .lines
        .clone()
}

/// Today's strip of a fixture, `Err` with the refusal.
fn strip_of(fx: &MatrixFixture, policy: StripPolicy) -> Result<Vec<u8>, String> {
    exif_core::strip(&fx.bytes, policy)
        .map(|s| s.bytes().to_vec())
        .map_err(|e| refusal_text(&e))
}

/// One strip output: the fixture, the preset and its bytes.
struct Output {
    fx: &'static MatrixFixture,
    preset: &'static str,
    bytes: Vec<u8>,
}

fn outputs() -> &'static Vec<Output> {
    static O: OnceLock<Vec<Output>> = OnceLock::new();
    O.get_or_init(|| {
        let mut out = Vec::new();
        for fx in fixtures() {
            for policy in StripPolicy::PRESETS {
                if let Ok(bytes) = strip_of(fx, policy) {
                    out.push(Output {
                        fx,
                        preset: policy.name(),
                        bytes,
                    });
                }
            }
        }
        out
    })
}

fn output(name: &str, preset: &str) -> &'static Output {
    outputs()
        .iter()
        .find(|o| o.fx.name == name && o.preset == preset)
        .unwrap_or_else(|| panic!("no output {name} {preset}"))
}

fn no_faults(faults: Vec<String>) {
    assert!(faults.is_empty(), "{faults:#?}");
}

/// A red proof: the judge has a fault that holds every needle.
fn red(faults: &[String], needles: &[&str]) {
    assert!(
        faults.iter().any(|f| needles.iter().all(|n| f.contains(n))),
        "no fault with {needles:?} in {faults:#?}"
    );
}

// ── the fixtures and the cells ──────────────────────────────────────────────

#[test]
fn the_fixtures_are_the_designed_ones() {
    assert_eq!(CONTAINERS, ["jpeg", "tiff", "dng", "png", "webp", "heic"]);
    assert_eq!(CONDITIONS, ["icc", "c2pa", "thumb"]);
    let names: Vec<&str> = fixtures().iter().map(|f| f.name.as_str()).collect();
    let mut want = Vec::new();
    for c in CONTAINERS {
        for k in CONDITIONS {
            want.push(format!("{c}-{k}"));
        }
    }
    assert_eq!(names, want);

    let has = |bytes: &[u8], needle: &[u8]| bytes.windows(needle.len()).any(|w| w == needle);
    for fx in fixtures() {
        let b = &fx.bytes;
        // The Exif block: IFD0 at 8, or at 14 in a `c2pa` fixture that embeds it.
        let block = b
            .windows(4)
            .position(|w| w == b"II*\0")
            .unwrap_or_else(|| panic!("{}: no little-endian block", fx.name));
        let ifd0 = u32::from_le_bytes(b[block + 4..block + 8].try_into().expect("four"));
        let shifted = fx.condition == "c2pa" && !is_tiff_file(fx.container);
        assert_eq!(ifd0, if shifted { 14 } else { 8 }, "{}", fx.name);
        if is_tiff_file(fx.container) {
            assert_eq!(block, 0, "{}", fx.name);
        }

        // The carrier of the condition, and no other.
        let icc: &[u8] = match fx.container {
            "jpeg" => b"ICC_PROFILE\0",
            "tiff" | "dng" => &[0x73, 0x87, 7, 0],
            "png" => b"iCCP",
            "webp" => b"ICCP",
            _ => b"colrprof",
        };
        let c2pa: &[u8] = match fx.container {
            "jpeg" => b"\xff\xeb",
            "tiff" | "dng" => &[0x41, 0xCD, 7, 0],
            "png" => b"caBX",
            "webp" => b"C2PA",
            _ => &c2pa_shapes::C2PA_BMFF_UUID,
        };
        assert_eq!(has(b, icc), fx.condition == "icc", "{}", fx.name);
        assert_eq!(has(b, c2pa), fx.condition == "c2pa", "{}", fx.name);
        assert_eq!(
            has(b, &exif_layout::thumb_jpeg()),
            fx.condition == "thumb",
            "{}",
            fx.name
        );
        // DNGVersion, type BYTE, in DNG only.
        assert_eq!(
            has(b, &[0x12, 0xC6, 1, 0, 4, 0, 0, 0, 1, 4, 0, 0]),
            fx.container == "dng",
            "{}",
            fx.name
        );
    }
}

/// The table of SPEC-093.
fn designed_coverage() -> Coverage {
    Coverage {
        read: 18,
        embedded_strip: 45,
        tiff_strip: 20,
        tiff_refused: 10,
        heic_refused: 15,
        faults: Vec::new(),
    }
}

#[test]
fn every_cell_is_measured_or_refused() {
    let all = cells(&CONTAINERS, &CONDITIONS);
    assert_eq!(all.len(), 108);
    let names: BTreeSet<String> = all.iter().map(Cell::name).collect();
    assert_eq!(names.len(), 108);
    assert_eq!(StripPolicy::PRESETS.len(), 5);
    assert_eq!(coverage(&all, records()), designed_coverage());
}

// ── M1, M2 ──────────────────────────────────────────────────────────────────

#[test]
fn every_input_holds_its_cell() {
    let mut faults = Vec::new();
    for fx in fixtures() {
        faults.extend(judge_m1(&fx.name, fx.condition, &lines(&fx.name, "input")));
    }
    no_faults(faults);
    assert_eq!(fixtures().len(), 18);
}

#[test]
fn we_read_what_exiftool_reads() {
    let mut faults = Vec::new();
    for fx in fixtures() {
        let ours = our_reading(fx.container, &fx.bytes);
        let at = format!("{} input", fx.name);
        faults.extend(judge_m2(
            &at,
            fx.container,
            &ours,
            &lines(&fx.name, "input"),
        ));
        // The input's conditions are exactly the fixture's.
        let mut have: Vec<&str> = ours.conditions.keys().copied().collect();
        if !ours.tag_cd41.is_empty() {
            have.push("c2pa");
        }
        assert_eq!(have, [fx.condition], "{at}");
        assert_eq!(ours.tags.len(), 11, "{at}");
    }
    for o in outputs() {
        let ours = our_reading(o.fx.container, &o.bytes);
        let at = format!("{} {}", o.fx.name, o.preset);
        faults.extend(judge_m2(
            &at,
            o.fx.container,
            &ours,
            &lines(&o.fx.name, o.preset),
        ));
    }
    no_faults(faults);
    assert_eq!(outputs().len(), 65);
}

// ── M3, M4 ──────────────────────────────────────────────────────────────────

fn m3_of(name: &str, preset: &str, input: &[Line], out: &[Line]) -> Vec<String> {
    let fx = fixture(name);
    let at = format!("{name} {preset}");
    judge_m3(&at, fx.container, fx.condition, preset, input, out)
}

#[test]
fn each_preset_removes_its_list_and_nothing_else() {
    let mut faults = Vec::new();
    for o in outputs() {
        let input = lines(&o.fx.name, "input");
        let out = lines(&o.fx.name, o.preset);
        faults.extend(m3_of(&o.fx.name, o.preset, &input, &out));
    }
    faults.extend(unused_of(outputs().iter()));
    no_faults(faults);
}

/// [`unused_entries`] over some of the outputs.
fn unused_of<'a>(some: impl Iterator<Item = &'a Output>) -> Vec<String> {
    let inputs: Vec<(&str, &str, Vec<Line>)> = some
        .map(|o| (o.fx.container, o.preset, lines(&o.fx.name, "input")))
        .collect();
    let measured: Vec<(&str, &str, &[Line])> = inputs
        .iter()
        .map(|(c, p, l)| (*c, *p, l.as_slice()))
        .collect();
    unused_entries(&measured)
}

#[test]
fn red_m3_a_list_entry_that_takes_no_line() {
    no_faults(unused_of(outputs().iter()));
    // Without the thumbnail fixtures, and without the PNG ones, an entry has no
    // line left to take.
    let faults = unused_of(outputs().iter().filter(|o| o.fx.condition != "thumb"));
    red(&faults, &["IFD1:* takes no line"]);
    let faults = unused_of(outputs().iter().filter(|o| o.fx.container != "png"));
    red(&faults, &["PNG:ProfileName takes no line"]);
}

#[test]
fn image_bytes_do_not_change() {
    let mut faults = Vec::new();
    for o in outputs() {
        let at = format!("{} {}", o.fx.name, o.preset);
        faults.extend(judge_m4(&at, o.fx.container, &o.fx.bytes, &o.bytes));
    }
    no_faults(faults);
    assert_eq!(outputs().len(), 65);
}

// ── M7 ──────────────────────────────────────────────────────────────────────

#[test]
fn no_removed_bytes_are_left_behind() {
    let mut faults = Vec::new();
    for fx in fixtures() {
        faults.extend(judge_m7(
            &fx.name,
            fx.container,
            fx.condition,
            "input",
            &fx.bytes,
        ));
    }
    for o in outputs() {
        let at = format!("{} {}", o.fx.name, o.preset);
        faults.extend(judge_m7(
            &at,
            o.fx.container,
            o.fx.condition,
            o.preset,
            &o.bytes,
        ));
    }
    no_faults(faults);
}

/// M7's list against M3's, which was typed separately: each text value ExifTool
/// loses by name is searched for from the same preset on.
#[test]
fn every_lost_text_value_is_searched_for() {
    let input = lines("jpeg-icc", "input");
    let mut want: Vec<(&str, String)> = Vec::new();
    for (preset, patterns) in LOST {
        for pattern in patterns
            .iter()
            .filter(|p| (p.starts_with("IFD0:") || p.starts_with("ExifIFD:")) && !p.ends_with('*'))
        {
            let line = input.iter().find(|l| matches(pattern, l));
            want.push((preset, line.expect("the line").value.clone()));
        }
    }
    let mut got: Vec<(&str, String)> = REMOVED_BYTES
        .iter()
        .filter(|(what, _, _)| !what.starts_with("latitude"))
        .map(|(_, preset, v)| (*preset, String::from_utf8(v.to_vec()).expect("text")))
        .collect();
    want.sort();
    got.sort();
    assert_eq!(got, want);
    assert_eq!(
        REMOVED_BYTES.len(),
        got.len() + 2,
        "and the two latitude values"
    );
}

// ── M5 ──────────────────────────────────────────────────────────────────────

#[test]
fn write_parity_with_exiftool() {
    let mut faults = Vec::new();
    let mut counts: BTreeMap<Parity, usize> = BTreeMap::new();
    let mut compared = BTreeSet::new();
    for fx in fixtures().iter().filter(|f| f.container != "heic") {
        for (preset, _) in PARITY {
            let (parity, f) = judge_m5(&fx.name, preset, record(&fx.name));
            faults.extend(f);
            compared.insert((fx.name.as_str(), preset));
            if let Some(p) = parity {
                *counts.entry(p).or_insert(0) += 1;
            }
        }
    }
    faults.extend(stale_pins(&compared));
    no_faults(faults);
    assert_eq!(compared.len(), 30);
    let n = |p| counts.get(&p).copied().unwrap_or(0);
    assert_eq!(
        (n(Parity::Same), n(Parity::Differ), n(Parity::WeRefuse)),
        (18, 8, 4)
    );
}

// ── M6 ──────────────────────────────────────────────────────────────────────

#[test]
fn refused_cells_are_the_pinned_ones() {
    let mut faults = Vec::new();
    let mut refused = 0usize;
    let mut judged = 0usize;
    for fx in fixtures() {
        for policy in StripPolicy::PRESETS {
            let result = strip_of(fx, policy).map(|_| ());
            let at = format!("{} {}", fx.name, policy.name());
            faults.extend(judge_m6(&at, fx.container, fx.condition, &result));
            judged += 1;
            refused += usize::from(result.is_err());
        }
    }
    // A pin that names no fixture is stale.
    for (container, condition, _) in REFUSED {
        fixture(&format!("{container}-{condition}"));
    }
    no_faults(faults);
    assert_eq!((judged, refused), (90, 25));
}

// ── the records ─────────────────────────────────────────────────────────────

#[test]
fn records_replay_and_bind_to_todays_output_bytes() {
    let mut faults = Vec::new();
    for fx in fixtures() {
        let rec = record(&fx.name);
        faults.extend(judge_replay(fx, rec));
        assert_eq!(rec.version, "13.55", "{}", fx.name);
        for s in &rec.sections {
            assert_eq!(
                s.output.is_some(),
                StripPolicy::PRESETS.iter().any(|p| p.name() == s.name),
                "{} {}",
                fx.name,
                s.name
            );
            assert!(
                s.refused.is_none() && !s.lines.is_empty(),
                "{} {}: no reading",
                fx.name,
                s.name
            );
        }
        // No machine path in a record.
        let text = committed_text(&fx.name);
        for needle in ["/var/", "/tmp/", "/Users/", "/private/", "diamond-exif-"] {
            assert!(!text.contains(needle), "{}: path text {needle}", fx.name);
        }
    }
    no_faults(faults);
    // No record without a fixture.
    let want: BTreeSet<String> = fixtures()
        .iter()
        .map(|f| format!("{}.txt", f.name))
        .collect();
    let have: BTreeSet<String> = std::fs::read_dir(record_dir())
        .expect("record directory")
        .map(|e| {
            e.expect("dir entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(have, want);
    assert_eq!(have.len(), 18);
}

#[test]
fn records_reproduce_live() {
    if !live_gate("records_reproduce_live") {
        return;
    }
    let version = matrix_records::version().expect("exiftool -ver");
    for (name, now) in matrix_records::record_all(fixtures(), &version) {
        assert_eq!(
            committed_text(&name),
            now,
            "{name}: re-record with `just oracle-record`"
        );
    }
}

// ── the red proofs ──────────────────────────────────────────────────────────

/// `lines` without those of `group` (and `tag`, unless it is `*`).
fn without(lines: &[Line], group: &str, tag: &str) -> Vec<Line> {
    let out: Vec<Line> = lines
        .iter()
        .filter(|l| !(l.group == group && (tag == "*" || l.tag == tag)))
        .cloned()
        .collect();
    assert!(out.len() < lines.len(), "no {group}:{tag} to remove");
    out
}

fn plus(lines: &[Line], line: Line) -> Vec<Line> {
    let mut out = lines.to_vec();
    out.push(line);
    out
}

fn with_value(lines: &[Line], group: &str, tag: &str, value: &str) -> Vec<Line> {
    let mut out = lines.to_vec();
    let line = out
        .iter_mut()
        .find(|l| l.group == group && l.tag == tag)
        .unwrap_or_else(|| panic!("no {group}:{tag} to change"));
    assert_ne!(line.value, value);
    line.value = value.to_string();
    out
}

#[test]
fn red_a_record_without_one_presets_section_is_named() {
    let all = cells(&CONTAINERS, &CONDITIONS);
    assert_eq!(coverage(&all, records()), designed_coverage());

    let mut edited = records().clone();
    edited
        .get_mut("png-thumb")
        .expect("record")
        .sections
        .retain(|s| s.name != "all_pii");
    let c = coverage(&all, &edited);
    assert_eq!(c.faults, ["png/all_pii/thumb: no measurement"]);
    assert_eq!(c.embedded_strip, 44);

    // A refused cell that has a reading.
    let mut edited = records().clone();
    let section = record("tiff-icc").section("gps").expect("gps").clone();
    edited
        .get_mut("tiff-c2pa")
        .expect("record")
        .sections
        .push(section);
    let c = coverage(&all, &edited);
    assert_eq!(c.faults, ["tiff/gps/c2pa: pinned as refused, but measured"]);
}

#[test]
fn red_a_container_or_condition_with_no_record_is_named() {
    let all = cells(&CONTAINERS, &CONDITIONS);
    no_faults(coverage(&all, records()).faults);

    let mut containers = CONTAINERS.to_vec();
    containers.push("gif");
    let faults = coverage(&cells(&containers, &CONDITIONS), records()).faults;
    assert_eq!(faults.len(), 18);
    red(&faults, &["gif/read/icc: no measurement"]);
    red(&faults, &["gif/everything/thumb: no measurement"]);

    let mut conditions = CONDITIONS.to_vec();
    conditions.push("xmp");
    let faults = coverage(&cells(&CONTAINERS, &conditions), records()).faults;
    assert_eq!(faults.len(), 36);
    red(&faults, &["heic/gps/xmp: no measurement"]);
    red(&faults, &["dng/read/xmp: no measurement"]);

    // A refusal pinned for a container is not a measurement of its input.
    let mut edited = records().clone();
    edited.remove("heic-icc");
    let faults = coverage(&all, &edited).faults;
    assert_eq!(faults.len(), 6);
    red(&faults, &["heic/gps/icc: no measurement"]);
}

#[test]
fn red_m1_the_input_must_hold_its_cell() {
    for fx in fixtures() {
        no_faults(judge_m1(&fx.name, fx.condition, &lines(&fx.name, "input")));
    }
    let judge = |condition: &str, input: &[Line]| judge_m1("x", condition, input);
    let input = lines("jpeg-icc", "input");

    for (group, tag) in [
        ("GPS", "GPSLatitude"),
        ("ExifIFD", "SerialNumber"),
        ("ExifIFD", "DateTimeOriginal"),
        ("ExifIFD", "ISO"),
        ("IFD0", "Make"),
        ("IFD0", "Model"),
        ("IFD0", "Orientation"),
        ("IFD0", "Software"),
        ("IFD0", "ModifyDate"),
        ("IFD0", "Artist"),
        ("IFD0", "Copyright"),
    ] {
        red(
            &judge("icc", &without(&input, group, tag)),
            &[&format!("{group}:{tag} is []")],
        );
    }
    red(
        &judge("icc", &with_value(&input, "IFD0", "Make", "Other")),
        &["IFD0:Make is [\"Other\"]"],
    );
    // The condition's lines removed, for each condition.
    for (name, condition, group, tag) in [
        ("jpeg-icc", "icc", "ICC_Profile", "ProfileDescription"),
        ("jpeg-c2pa", "c2pa", "JUMBF", "JUMDLabel"),
        ("jpeg-thumb", "thumb", "IFD1", "ThumbnailImage"),
    ] {
        red(
            &judge(condition, &without(&lines(name, "input"), group, tag)),
            &["is not shown"],
        );
    }
    // A C2PA store of another label.
    let c2pa = lines("jpeg-c2pa", "input");
    let relabelled: Vec<Line> = c2pa
        .iter()
        .map(|l| match l.tag.as_str() {
            "JUMDLabel" => Line::new(&l.group, &l.tag, "other"),
            _ => l.clone(),
        })
        .collect();
    red(&judge("c2pa", &relabelled), &["c2pa is not shown"]);
    // A second condition, of each kind.
    for (second, line) in [
        ("c2pa", Line::new("JUMBF", "JUMDLabel", "c2pa")),
        ("thumb", Line::new("IFD1", "Compression", "6")),
    ] {
        red(
            &judge("icc", &plus(&input, line)),
            &["a second condition", second],
        );
    }
    red(
        &judge(
            "thumb",
            &plus(
                &lines("jpeg-thumb", "input"),
                Line::new("ICC-header", "ProfileClass", "mntr"),
            ),
        ),
        &["a second condition, icc"],
    );
    for tag in ["Warning", "Error"] {
        red(
            &judge("icc", &plus(&input, Line::new("ExifTool", tag, "bad"))),
            &[&format!("ExifTool:{tag}=bad")],
        );
    }
}

#[test]
fn red_m2_our_reading_must_be_exiftools() {
    for name in ["jpeg-icc", "png-c2pa", "heic-thumb", "tiff-c2pa"] {
        let fx = fixture(name);
        let ours = our_reading(fx.container, &fx.bytes);
        no_faults(judge_m2(name, fx.container, &ours, &lines(name, "input")));
    }
    let judge = |name: &str, ours: &matrix_records::Ours, theirs: &[Line]| {
        judge_m2(name, fixture(name).container, ours, theirs)
    };
    let reading = |name: &str| {
        let fx = fixture(name);
        (our_reading(fx.container, &fx.bytes), lines(name, "input"))
    };

    // One value changed in ExifTool's reading; one of our values changed.
    let (ours, theirs) = reading("jpeg-icc");
    red(
        &judge(
            "jpeg-icc",
            &ours,
            &with_value(&theirs, "ExifIFD", "ISO", "400"),
        ),
        &["tags differ"],
    );
    let mut changed = ours.clone();
    changed
        .tags
        .insert(("IFD0".into(), "Make".into()), vec!["Other".into()]);
    red(&judge("jpeg-icc", &changed, &theirs), &["tags differ"]);

    // A condition we do not list, one ExifTool does not show, and other bytes.
    let mut changed = ours.clone();
    changed.conditions.clear();
    red(
        &judge("jpeg-icc", &changed, &theirs),
        &["conditions differ"],
    );
    red(
        &judge(
            "jpeg-icc",
            &ours,
            &without(&without(&theirs, "ICC_Profile", "*"), "ICC-header", "*"),
        ),
        &["conditions differ"],
    );
    for name in ["jpeg-icc", "png-icc", "webp-c2pa", "heic-thumb"] {
        let (mut ours, theirs) = reading(name);
        let bytes = ours.conditions.values_mut().next().expect("a condition");
        bytes[10] ^= 1;
        red(
            &judge(name, &ours, &theirs),
            &["are not what the builder put in"],
        );
    }

    // A thumbnail offset that points somewhere else.
    let (ours, theirs) = reading("png-thumb");
    red(
        &judge(
            "png-thumb",
            &ours,
            &with_value(&theirs, "IFD1", "ThumbnailOffset", "payload 25:0"),
        ),
        &["is not the thumbnail"],
    );

    // The TIFF limit: 0xCD41 is listed, with its bytes, and not called C2PA.
    let (ours, theirs) = reading("tiff-c2pa");
    let mut changed = ours.clone();
    changed.tag_cd41.clear();
    red(&judge("tiff-c2pa", &changed, &theirs), &["0xCD41"]);
    let mut changed = ours.clone();
    changed.tag_cd41[0][10] ^= 1;
    red(&judge("tiff-c2pa", &changed, &theirs), &["0xCD41"]);
    let mut changed = ours.clone();
    changed.conditions.insert("c2pa", c2pa_shapes::store());
    red(
        &judge("tiff-c2pa", &changed, &theirs),
        &["conditions differ"],
    );
}

#[test]
fn red_m3_the_whole_reading_is_judged() {
    for name in ["jpeg-thumb", "tiff-icc"] {
        let input = lines(name, "input");
        let out = lines(name, "all");
        let judge = |out: &[Line]| m3_of(name, "all", &input, out);
        no_faults(judge(&out));

        // A line on the list put back.
        let software = Line::new("IFD0", "Software", "MxSoft");
        red(
            &judge(&plus(&out, software)),
            &["left in: IFD0:Software=MxSoft"],
        );
        // A line not on the list removed.
        red(
            &judge(&without(&out, "File", "FileType")),
            &["lost: File:FileType="],
        );
        // A new line, and a second copy of a kept one.
        red(
            &judge(&plus(&out, Line::new("IFD0", "XPTitle", "new"))),
            &["added: IFD0:XPTitle=new"],
        );
        let kept = out
            .iter()
            .find(|l| l.group == "File" && l.tag == "FileType")
            .expect("a file type")
            .clone();
        red(&judge(&plus(&out, kept)), &["added: File:FileType="]);
        red(
            &judge(&plus(&out, Line::new("ExifTool", "Warning", "bad"))),
            &["added: ExifTool:Warning=bad"],
        );
        // A changed value is a loss and an addition.
        red(
            &judge(&with_value(&out, "File", "FileType", "TXT")),
            &["added: File:FileType=TXT"],
        );
    }
    // A preset may not lose the next preset's lines.
    let input = lines("jpeg-icc", "input");
    let later = lines("jpeg-icc", "all_pii");
    red(
        &m3_of("jpeg-icc", "gps", &input, &later),
        &["lost: IFD0:Make=MxMake"],
    );
}

#[test]
fn red_m3_a_wrong_webp_flags_value() {
    for (name, preset, right) in [
        ("webp-icc", "all", "32"),
        ("webp-icc", "everything", "0"),
        ("webp-thumb", "all", "0"),
    ] {
        let input = lines(name, "input");
        let out = lines(name, preset);
        no_faults(m3_of(name, preset, &input, &out));
        assert!(out.contains(&Line::new("RIFF", "WebP_Flags", right)));
        for wrong in ["8", "40", "16"] {
            let out = with_value(&out, "RIFF", "WebP_Flags", wrong);
            red(
                &m3_of(name, preset, &input, &out),
                &["added: RIFF:WebP_Flags=", wrong],
            );
        }
    }
    // Under the other presets the flags do not change.
    let input = lines("webp-icc", "input");
    let out = with_value(&lines("webp-icc", "gps"), "RIFF", "WebP_Flags", "32");
    red(
        &m3_of("webp-icc", "gps", &input, &out),
        &["lost: RIFF:WebP_Flags=40"],
    );
}

#[test]
fn red_m4_one_changed_image_byte() {
    for (name, needle) in [
        ("jpeg-icc", &b"\x12\x34"[..]),
        ("png-icc", &b"IDAT"[..]),
        ("webp-icc", &b"VP8L"[..]),
        ("tiff-icc", &matrix_shapes::STRIP_BYTES[..]),
    ] {
        let o = output(name, "gps");
        let judge = |bytes: &[u8]| judge_m4(name, o.fx.container, &o.fx.bytes, bytes);
        no_faults(judge(&o.bytes));
        let at = o
            .bytes
            .windows(needle.len())
            .rposition(|w| w == needle)
            .expect("the image bytes");
        // For a chunk, a byte of its data and not of its name.
        let at = if needle.len() == 4 && needle[0].is_ascii_uppercase() {
            at + 8
        } else {
            at
        };
        let mut bytes = o.bytes.clone();
        bytes[at] ^= 1;
        // A PNG chunk with a changed byte has a wrong CRC first.
        let fault = if name == "png-icc" {
            "M4: no image region"
        } else {
            "M4: the image bytes differ"
        };
        red(&judge(&bytes), &[fault]);
        red(&judge(&o.bytes[..10]), &["M4: no image region"]);
    }
}

/// What is not pixels but still breaks the file.
#[test]
fn red_m4_a_lost_table_or_an_unsound_frame() {
    let cut = |name: &str, from: usize, len: usize| {
        let o = output(name, "everything");
        let mut bytes = o.bytes.clone();
        bytes.drain(from..from + len);
        judge_m4(name, o.fx.container, &o.fx.bytes, &bytes)
    };
    let find = |name: &str, needle: &[u8]| {
        let bytes = &output(name, "everything").bytes;
        bytes
            .windows(needle.len())
            .position(|w| w == needle)
            .expect("the needle")
    };
    for table in [
        strip_shapes::dqt(),
        strip_shapes::sof0(),
        strip_shapes::dht(),
    ] {
        let at = find("jpeg-icc", &table);
        red(
            &cut("jpeg-icc", at, table.len()),
            &["M4: the image bytes differ"],
        );
    }
    // IHDR's whole chunk: length, type, 13 bytes, CRC.
    let at = find("png-icc", b"IHDR") - 4;
    red(&cut("png-icc", at, 25), &["M4: the image bytes differ"]);

    let flipped = |name: &str, at: usize| {
        let o = output(name, "gps");
        let mut bytes = o.bytes.clone();
        bytes[at] ^= 1;
        judge_m4(name, o.fx.container, &o.fx.bytes, &bytes)
    };
    let exif = output("png-icc", "gps")
        .bytes
        .windows(4)
        .position(|w| w == b"eXIf")
        .expect("eXIf");
    red(
        &flipped("png-icc", exif + 4),
        &["M4: no image region", "CRC"],
    );
    red(&flipped("webp-icc", 4), &["M4: no image region", "RIFF"]);
    let o = output("tiff-icc", "gps");
    let longer = [&o.bytes[..], b"junk"].concat();
    red(
        &judge_m4("tiff-icc", "tiff", &o.fx.bytes, &longer),
        &["M4: the image bytes differ"],
    );
}

#[test]
fn red_m7_removed_bytes_left_in_or_kept_bytes_gone() {
    for container in ["jpeg", "tiff", "dng", "png", "webp"] {
        for condition in CONDITIONS {
            if pinned_refusal(container, condition).is_some() {
                continue;
            }
            let name = format!("{container}-{condition}");
            let judge =
                |preset: &str, bytes: &[u8]| judge_m7(&name, container, condition, preset, bytes);
            let (first, own) = condition_bytes(container, condition);
            let values = REMOVED_BYTES
                .iter()
                .map(|(what, first, value)| (*what, *first, value.to_vec()))
                .chain([(condition, first, own)]);
            for (what, first, value) in values {
                // Put back unreferenced, after the end, where no reading sees it.
                let out = &output(&name, first).bytes;
                no_faults(judge(first, out));
                let left = [&out[..], &value].concat();
                red(
                    &judge(first, &left),
                    &[&format!("M7: bytes of the {what} are still there")],
                );
                // Zeroed in part, from either end. Of a tag's value 4 bytes are
                // left, of a longer one all but 4. The reference is one letter.
                if what != "latitude reference" {
                    let left = if value.len() <= 24 {
                        4
                    } else {
                        value.len() - 4
                    };
                    let zeros = vec![0; value.len() - left];
                    for part in [
                        [&value[..left], &zeros].concat(),
                        [&zeros, &value[value.len() - left..]].concat(),
                    ] {
                        red(
                            &judge(first, &[&out[..], &part].concat()),
                            &[&format!("M7: bytes of the {what} are still there")],
                        );
                    }
                }
            }
        }
    }
    // An output that kept nothing is not a pass.
    red(
        &judge_m7("x", "jpeg", "icc", "gps", b""),
        &["M7: the bytes of the serial number are gone"],
    );
}

#[test]
fn red_m5_an_unpinned_difference_and_a_stale_pin() {
    let judge = |name: &str, preset: &str, rec: &Record| judge_m5(name, preset, rec);
    let control = |name: &str, preset: &str| {
        let (_, faults) = judge(name, preset, record(name));
        no_faults(faults);
        record(name).clone()
    };

    // A difference that is not pinned, in a pair that agrees.
    let mut rec = control("jpeg-icc", "gps");
    rec.section_mut("gps")
        .lines
        .push(Line::new("IFD0", "XPTitle", "new"));
    let (parity, faults) = judge("jpeg-icc", "gps", &rec);
    assert_eq!(parity, Some(Parity::Differ));
    red(
        &faults,
        &["unpinned difference, only we have: IFD0:XPTitle"],
    );
    // And one more line in a pinned pair, on ExifTool's side.
    let mut rec = control("tiff-icc", "everything");
    rec.section_mut("exiftool:all")
        .lines
        .push(Line::new("IFD0", "XPTitle", "new"));
    let (_, faults) = judge("tiff-icc", "everything", &rec);
    red(
        &faults,
        &["unpinned difference, only ExifTool has: IFD0:XPTitle"],
    );

    // A pin that no longer occurs: ExifTool's reading becomes ours.
    let mut rec = control("webp-icc", "everything");
    let ours = rec.section("everything").expect("section").lines.clone();
    rec.section_mut("exiftool:all").lines = ours;
    let (parity, faults) = judge("webp-icc", "everything", &rec);
    assert_eq!(parity, Some(Parity::Same));
    red(&faults, &["stale pin, no longer only we have"]);
    red(&faults, &["stale pin, no longer only ExifTool has"]);

    // A refusal of ours that is not pinned, and a pinned one that is gone.
    let mut rec = control("jpeg-icc", "gps");
    rec.sections.retain(|s| s.name != "gps");
    let (parity, faults) = judge("jpeg-icc", "gps", &rec);
    assert_eq!(parity, Some(Parity::WeRefuse));
    red(&faults, &["unpinned refusal"]);
    let mut rec = control("tiff-c2pa", "gps");
    let section = record("tiff-icc").section("gps").expect("gps").clone();
    rec.sections.push(section);
    let (_, faults) = judge("tiff-c2pa", "gps", &rec);
    red(&faults, &["stale pin: we no longer refuse"]);

    // A pinned difference in a pair we now refuse.
    let mut rec = control("tiff-icc", "everything");
    rec.sections.retain(|s| s.name != "everything");
    let (_, faults) = judge("tiff-icc", "everything", &rec);
    red(&faults, &["stale pin: we refuse now"]);

    // A pin on a pair that is not compared.
    let mut compared: BTreeSet<(&str, &str)> = fixtures()
        .iter()
        .filter(|f| f.container != "heic")
        .flat_map(|f| PARITY.map(|(preset, _)| (f.name.as_str(), preset)))
        .collect();
    no_faults(stale_pins(&compared));
    compared.remove(&("webp-icc", "everything"));
    compared.remove(&("dng-c2pa", "gps"));
    let faults = stale_pins(&compared);
    red(&faults, &["no pair webp-icc everything"]);
    red(&faults, &["dng-c2pa"]);

    // ExifTool's side missing or refused is never agreement.
    let mut rec = control("jpeg-icc", "gps");
    rec.section_mut("exiftool:gps:all").refused = Some("Error: no".into());
    let (parity, faults) = judge("jpeg-icc", "gps", &rec);
    assert_eq!(parity, None);
    red(&faults, &["wrote no reading"]);
}

#[test]
fn red_m6_the_refusals_are_pinned() {
    let result = |name: &str| strip_of(fixture(name), StripPolicy::Gps).map(|_| ());
    let judge = |c: &str, k: &str, r: &Result<(), String>| judge_m6("x", c, k, r);
    for (c, k) in [("tiff", "c2pa"), ("heic", "icc"), ("jpeg", "icc")] {
        no_faults(judge(c, k, &result(&format!("{c}-{k}"))));
    }
    // Another reason, and another variant.
    for other in ["Uneditable(BlockNotClean)", "Unsupported(Heic)", "Overlap"] {
        red(
            &judge("tiff", "c2pa", &Err(other.into())),
            &["refused with", other],
        );
    }
    red(
        &judge("heic", "icc", &Err("NotJpeg".into())),
        &["refused with NotJpeg"],
    );
    // A pinned cell that strips, and a refusal that is not pinned.
    red(&judge("dng", "c2pa", &Ok(())), &["but it strips"]);
    red(
        &judge("jpeg", "icc", &Err("Overlap".into())),
        &["not pinned"],
    );
}

#[test]
fn red_a_changed_digit_in_an_output_digest() {
    let fx = fixture("webp-c2pa");
    no_faults(judge_replay(fx, record("webp-c2pa")));
    for preset in StripPolicy::PRESETS {
        let mut rec = record("webp-c2pa").clone();
        let section = rec.section_mut(preset.name());
        let (len, digest) = section.output.expect("an output line");
        section.output = Some((len, digest ^ 1));
        red(&judge_replay(fx, &rec), &["under", preset.name(), "digest"]);
        let section = rec.section_mut(preset.name());
        section.output = Some((len + 1, digest));
        red(&judge_replay(fx, &rec), &["under", preset.name()]);
        rec.section_mut(preset.name()).output = None;
        red(&judge_replay(fx, &rec), &["no output line"]);
    }
    // A section too few, and another fixture's record.
    let mut rec = record("webp-c2pa").clone();
    rec.sections.retain(|s| s.name != "exiftool:all");
    red(&judge_replay(fx, &rec), &["the record has sections"]);
    red(
        &judge_replay(fx, record("webp-icc")),
        &["the record names webp-icc"],
    );
}

#[test]
fn the_operations_are_read_and_the_five_presets() {
    let ops: Vec<String> = cells(&["jpeg"], &["icc"]).iter().map(Cell::name).collect();
    assert_eq!(
        ops,
        [
            "jpeg/read/icc",
            "jpeg/gps/icc",
            "jpeg/gps_and_device/icc",
            "jpeg/all_pii/icc",
            "jpeg/all/icc",
            "jpeg/everything/icc"
        ]
    );
    assert_eq!(cells(&["jpeg"], &["icc"])[0].op, Op::Read);
}
