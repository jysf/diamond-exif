//! SPEC-092, DEC-023 (amendment of 2027-01-01): the JPEG, TIFF and DNG strip
//! against ExifTool's own writer.
//!
//! `Everything` against `exiftool -all=` and `Gps` against `-gps:all=`, over 139
//! fixtures: ExifTool's readings of the two outputs must agree, apart from the
//! pinned differences, each of which belongs to a stated class (W1 to W5). Our
//! output is also judged on its own against the input, in every pair: that is
//! the only judge where ExifTool refuses to write.
//! The per-category judge for these formats is `strip_oracle.rs` and
//! `strip_tiff_oracle.rs`.
//!
//! The records (`tests/oracle-fixtures/exiftool-write/`, one file per fixture)
//! replay without ExifTool: our `strip` is recomputed and must match the length
//! and digest the record was read from. The live tests re-run ExifTool and must
//! reproduce each record byte for byte. Without ExifTool they print `SKIP` and
//! pass, unless `DIAMOND_EXIF_REQUIRE_ORACLE=1`. ExifTool is run, never read or
//! linked.
//!
//! Every rule is shown red on an in-memory edit of a committed record
//! (`red_*`), after a control that passes.

#[path = "support/exif_layout.rs"]
mod exif_layout;
#[path = "support/exif_records.rs"]
mod exif_records;
#[path = "support/exiftool_write.rs"]
mod exiftool_write;
#[path = "support/listing_read.rs"]
mod listing_read;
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

use write_records::{
    check_digest, check_reads, class_of, compare, judge_fixture, may_be_left, pins,
    pins_for_no_pair, substitute_payloads, Class, Family, Judged, Line, Outcome, Pin, Pins, Record,
    Side, PAIRS, READ_FAILS,
};
use write_shapes::Fixture;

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

fn fixtures() -> &'static Vec<Fixture> {
    static F: OnceLock<Vec<Fixture>> = OnceLock::new();
    F.get_or_init(write_shapes::fixtures)
}

fn fixture(name: &str) -> &'static Fixture {
    fixtures()
        .iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("no fixture named {name}"))
}

fn record_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(write_records::RECORD_DIR)
}

fn committed_text(fx: &Fixture) -> String {
    let path = record_dir().join(format!("{}.txt", fx.name));
    std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "cannot read {}: {e} (run `just oracle-record`)",
            path.display()
        )
    })
}

fn parsed(text: &str, name: &str) -> Record {
    write_records::parse_record(text).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn committed(fx: &Fixture) -> Record {
    parsed(&committed_text(fx), &fx.name)
}

/// Fresh ExifTool records of every fixture, made once per process.
fn live_texts() -> &'static BTreeMap<String, String> {
    static LIVE: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    LIVE.get_or_init(|| {
        let version = tools::exiftool_version().expect("exiftool -ver");
        write_records::record_all(fixtures(), &version, 8)
            .into_iter()
            .collect()
    })
}

fn live(fx: &Fixture) -> Record {
    parsed(live_texts().get(&fx.name).expect("live record"), &fx.name)
}

// ── AC1, AC2: the fixtures and the records ──────────────────────────────────

#[test]
fn the_fixture_set_is_the_designed_one() {
    let f = fixtures();
    assert_eq!(f.len(), 139);
    let names: BTreeSet<_> = f.iter().map(|x| x.name.to_ascii_lowercase()).collect();
    assert_eq!(names.len(), f.len(), "names are unique even case-folded");
    // The prefixes, in order, with their counts and extensions.
    let table: [(&str, usize, &[&str]); 9] = [
        ("jshape-", 29, &["jpg"]),
        ("joracle-", 48, &["jpg"]),
        ("jexif-", 12, &["jpg"]),
        ("jpass-", 1, &["jpg"]),
        ("tshape-", 16, &["dng", "tif"]),
        ("toracle-", 16, &["tif"]),
        ("texif-", 12, &["tif"]),
        ("tpass-", 1, &["tif"]),
        ("textra-", 4, &["tif"]),
    ];
    let mut at = 0;
    for (prefix, count, exts) in table {
        for x in &f[at..at + count] {
            assert!(x.name.starts_with(prefix), "{} is not {prefix}", x.name);
            assert!(exts.contains(&x.ext), "{}: {}", x.name, x.ext);
        }
        at += count;
    }
    assert_eq!(at, f.len());
    assert_eq!(f.iter().filter(|x| x.ext == "jpg").count(), 90);
    assert_eq!(f.iter().filter(|x| x.ext != "jpg").count(), 49);
    let dng: Vec<&str> = f
        .iter()
        .filter(|x| x.ext == "dng")
        .map(|x| x.name.as_str())
        .collect();
    assert_eq!(dng.len(), 6, "{dng:?}");
}

/// The sections a record must have: the input, our output for each pair we do
/// not refuse, then ExifTool's two writes.
fn expected_sections(fx: &Fixture) -> Vec<&'static str> {
    let mut want = vec!["input"];
    for (_, ours, policy, _) in PAIRS {
        if exif_core::strip(&fx.bytes, policy).is_ok() {
            want.push(ours);
        }
    }
    want.extend(PAIRS.iter().map(|p| p.3));
    want
}

#[test]
fn every_fixture_has_a_record_with_the_expected_sections() {
    for fx in fixtures() {
        let rec = committed(fx);
        assert_eq!(rec.fixture, fx.name);
        assert_eq!(rec.version, "13.55", "{}", fx.name);
        assert_eq!(rec.names(), expected_sections(fx), "{}", fx.name);
        for s in &rec.sections {
            let ours = PAIRS.iter().any(|p| p.1 == s.name);
            assert_eq!(s.output.is_some(), ours, "{} {}", fx.name, s.name);
            assert!(
                s.refused.is_none() || (s.name.starts_with("exiftool:") && s.lines.is_empty()),
                "{} {}: only an ExifTool write is refused, and it has no tag lines",
                fx.name,
                s.name
            );
            assert!(
                s.refused.is_some() || !s.lines.is_empty(),
                "{} {}: an empty reading",
                fx.name,
                s.name
            );
        }
        // No machine path in a record (a temp dir, a home directory).
        let text = committed_text(fx);
        for needle in ["/var/", "/tmp/", "/Users/", "/private/", "diamond-exif-"] {
            assert!(!text.contains(needle), "{}: path text {needle}", fx.name);
        }
    }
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
}

#[test]
fn records_replay_and_bind_to_todays_output_bytes() {
    let mut checked = 0usize;
    for fx in fixtures() {
        let rec = committed(fx);
        for (_, ours, policy, _) in PAIRS {
            match exif_core::strip(&fx.bytes, policy) {
                Ok(out) => {
                    let s = rec
                        .section(ours)
                        .unwrap_or_else(|| panic!("{}: no {ours} section", fx.name));
                    if let Err(e) = check_digest(&fx.name, s, out.bytes()) {
                        panic!("{e}");
                    }
                    checked += 1;
                }
                Err(e) => assert!(
                    rec.section(ours).is_none(),
                    "{}: we refuse {ours} ({e:?}) but the record has its reading",
                    fx.name
                ),
            }
        }
    }
    // 278 pairs, less the 31 only we refuse and the 13 both refuse.
    assert_eq!(checked, 234);
}

#[test]
fn records_reproduce_live() {
    if !live_gate("records_reproduce_live") {
        return;
    }
    for fx in fixtures() {
        let have = committed_text(fx);
        let now = live_texts().get(&fx.name).expect("live record");
        assert_eq!(
            &have, now,
            "{}: re-record with `just oracle-record`",
            fx.name
        );
    }
}

#[test]
fn every_section_was_read_except_the_pinned_failures() {
    assert_eq!(READ_FAILS.len(), 4);
    for r in READ_FAILS {
        fixture(r.fixture);
    }
    let faults: Vec<String> = fixtures()
        .iter()
        .flat_map(|fx| check_reads(fx, &committed(fx), READ_FAILS))
        .collect();
    assert!(faults.is_empty(), "{faults:#?}");
}

// ── AC3, AC4, AC5: the differential ─────────────────────────────────────────

fn kind_of(o: &Outcome) -> &'static str {
    match o {
        Outcome::Same => "same",
        Outcome::BothUnread => "neither output can be read",
        Outcome::Differ { .. } => "different",
        Outcome::ExiftoolRefuses(_) => "only exiftool refuses",
        Outcome::WeRefuse(_) => "only we refuse",
        Outcome::BothRefuse => "both refuse",
    }
}

/// `(outcome, JPEG pairs, TIFF and DNG pairs)`: the table of SPEC-092.
const OUTCOME_TABLE: [(&str, usize, usize); 6] = [
    ("same", 101, 35),
    ("neither output can be read", 1, 0),
    ("different", 39, 37),
    ("only exiftool refuses", 14, 7),
    ("only we refuse", 14, 17),
    ("both refuse", 11, 2),
];

/// Pairs with at least one line of each class.
const CLASS_COUNTS: [(Class, usize); 5] = [
    (Class::W1, 36),
    (Class::W2, 37),
    (Class::W3, 9),
    (Class::W4, 2),
    (Class::W5, 2),
];

fn differential(source: &dyn Fn(&Fixture) -> Record) {
    let pins = pins();
    let mut faults = Vec::new();
    let mut compared = 0usize;
    let mut outcomes: BTreeMap<(&str, Family), usize> = BTreeMap::new();
    let mut classes: BTreeMap<Class, usize> = BTreeMap::new();
    for fx in fixtures() {
        let j = judge_fixture(fx, &source(fx), &pins, READ_FAILS);
        faults.extend(j.faults().into_iter().cloned());
        for (_, outcome, found) in &j.results {
            compared += 1;
            *outcomes
                .entry((kind_of(outcome), write_records::family_of(fx.ext)))
                .or_insert(0) += 1;
            for c in found {
                *classes.entry(*c).or_insert(0) += 1;
            }
        }
    }
    // A pin for a fixture that does not exist is stale too.
    assert_eq!(pins_for_no_pair(&pins, fixtures()), []);
    assert!(faults.is_empty(), "{faults:#?}");
    assert_eq!(compared, 278);
    for (kind, jpeg, tiff) in OUTCOME_TABLE {
        let n = |f| outcomes.get(&(kind, f)).copied().unwrap_or(0);
        assert_eq!(
            (n(Family::Jpeg), n(Family::Tiff)),
            (jpeg, tiff),
            "{kind} (JPEG, TIFF and DNG)"
        );
    }
    for (class, n) in CLASS_COUNTS {
        assert_eq!(
            classes.get(&class).copied().unwrap_or(0),
            n,
            "pairs with a {class:?} line"
        );
    }
}

#[test]
fn ours_and_exiftools_writer_agree_except_the_pinned_differences() {
    differential(&committed);
    if live_gate("ours_and_exiftools_writer_agree_except_the_pinned_differences (live)") {
        differential(&live);
    }
}

#[test]
fn payload_lines_follow_the_bytes_not_the_offset() {
    let line = |tag: &str, value: &str| Line::new("IFD0", tag, value);
    let sub = |mut lines: Vec<Line>, file: &[u8]| {
        substitute_payloads(&mut lines, file);
        lines.into_iter().map(|l| l.value).collect::<Vec<_>>()
    };
    let pair = |offset: &str, count: &str| {
        vec![line("StripOffsets", offset), line("StripByteCounts", count)]
    };
    // The same bytes at another offset give the same value.
    let a = sub(pair("2", "3"), b"..abc....");
    let b = sub(pair("5", "3"), b".....abc.");
    assert_eq!(a, b);
    assert_eq!(
        a[0],
        format!("payload 3:{:016x}", exiftool_write::fnv1a64(b"abc"))
    );
    assert_eq!(a[1], "3", "the length line stays");
    // One changed byte gives another.
    assert_ne!(sub(pair("2", "3"), b"..abd....")[0], a[0]);
    // Several ranges, each with its own length.
    let two = sub(pair("0 4", "2 3"), b"ab..cde");
    assert_eq!(
        two[0],
        format!(
            "payload 2:{:016x} payload 3:{:016x}",
            exiftool_write::fnv1a64(b"ab"),
            exiftool_write::fnv1a64(b"cde")
        )
    );
    // A range past the end.
    assert_eq!(sub(pair("2", "9"), b"abcd")[0], "outside 2+9");
    // A missing length line, unequal counts, and a length in another group.
    assert_eq!(
        sub(vec![line("StripOffsets", "2")], b"abcd")[0],
        "unpaired 2"
    );
    assert_eq!(sub(pair("0 1", "1"), b"abcd")[0], "unpaired 0 1");
    assert_eq!(
        sub(
            vec![
                line("StripOffsets", "0"),
                Line::new("IFD1", "StripByteCounts", "1"),
            ],
            b"abcd"
        )[0],
        "unpaired 0"
    );
    // The k-th offset line goes with the k-th length line of its group.
    let both = sub(
        vec![
            line("PreviewImageStart", "0"),
            line("PreviewImageStart", "2"),
            line("PreviewImageLength", "1"),
            line("PreviewImageLength", "2"),
        ],
        b"abcd",
    );
    let want = |b: &[u8]| format!("payload {}:{:016x}", b.len(), exiftool_write::fnv1a64(b));
    assert_eq!(both[0], want(b"a"));
    assert_eq!(both[1], want(b"cd"));
    // Every offset tag of the spec is substituted.
    for (offset, length) in write_records::PAYLOAD_TAGS {
        let got = sub(vec![line(offset, "1"), line(length, "2")], b"abcd");
        assert_eq!(got[0], want(b"bc"), "{offset}");
    }
    assert_eq!(write_records::PAYLOAD_TAGS.len(), 7);
}

/// Each condition of each class, refused on its own.
#[test]
fn classes_refuse_each_condition_they_name() {
    use Family::{Jpeg, Tiff};
    use Side::{Ours, Theirs};
    let l = Line::new;
    let jfif = l("JFIF", "XResolution", "1");
    let make = l("IFD0", "Make", "m");
    let iso = l("ExifIFD", "ISO", "100");
    let skipped = l(
        "ExifTool",
        "Warning",
        "[minor] Skipped unknown 3 bytes after JPEG APP0 segment",
    );
    let order = l("File", "ExifByteOrder", "II");
    let yes = [
        (&jfif, Ours, "all", Jpeg, Class::W1),
        (&make, Theirs, "all", Tiff, Class::W2),
        (&iso, Ours, "all", Tiff, Class::W3),
        (&skipped, Ours, "all", Jpeg, Class::W4),
        (&skipped, Ours, "gps", Jpeg, Class::W4),
        (&order, Ours, "gps", Jpeg, Class::W5),
    ];
    for (line, side, pair, family, class) in yes {
        assert_eq!(
            class_of(line, side, pair, family),
            Some(class),
            "{line:?} {side:?} {pair} {family:?}"
        );
    }
    for group in ["SubIFD", "SubIFD1"] {
        let sub = l(group, "Artist", "a");
        assert_eq!(class_of(&sub, Theirs, "all", Tiff), Some(Class::W2));
    }
    for tag in [
        "JFIFVersion",
        "ResolutionUnit",
        "XResolution",
        "YResolution",
    ] {
        let line = l("JFIF", tag, "1");
        assert_eq!(class_of(&line, Ours, "all", Jpeg), Some(Class::W1));
    }
    for (group, tag) in [
        ("InteropIFD", "InteropIndex"),
        ("Composite", "Aperture"),
        ("Composite", "ShutterSpeed"),
        ("Composite", "FocalLength35efl"),
    ] {
        let line = l(group, tag, "1");
        assert_eq!(class_of(&line, Ours, "all", Tiff), Some(Class::W3));
    }
    let no = [
        // W1: side, pair, family, group, and the closed list of header tags.
        (l("JFIF", "ThumbnailTIFF", "x"), Ours, "all", Jpeg),
        (jfif.clone(), Theirs, "all", Jpeg),
        (jfif.clone(), Ours, "gps", Jpeg),
        (jfif.clone(), Ours, "all", Tiff),
        (l("JFXX", "ThumbnailImage", "x"), Ours, "all", Jpeg),
        // W2: side, pair, family, group.
        (make.clone(), Ours, "all", Tiff),
        (make.clone(), Theirs, "gps", Tiff),
        (make.clone(), Theirs, "all", Jpeg),
        (l("IFD", "Make", "m"), Theirs, "all", Tiff),
        (l("ExifIFD", "Make", "m"), Theirs, "all", Tiff),
        (l("IFD0x", "Make", "m"), Theirs, "all", Tiff),
        // W3: side, pair, family, and the closed list (group and tag).
        (iso.clone(), Theirs, "all", Tiff),
        (iso.clone(), Ours, "gps", Tiff),
        (iso.clone(), Ours, "all", Jpeg),
        (l("ExifIFD", "SerialNumber", "1"), Ours, "all", Tiff),
        (l("IFD0", "ISO", "100"), Ours, "all", Tiff),
        (l("InteropIFD", "ISO", "100"), Ours, "all", Tiff),
        (l("Composite", "ImageSize", "1"), Ours, "all", Tiff),
        // W4: side, family, group, tag, value.
        (skipped.clone(), Theirs, "all", Jpeg),
        (skipped.clone(), Ours, "all", Tiff),
        (l("File", "Warning", &skipped.value), Ours, "all", Jpeg),
        (l("ExifTool", "Error", &skipped.value), Ours, "all", Jpeg),
        (l("ExifTool", "Warning", "Bad IFD"), Ours, "all", Jpeg),
        // W5: side, pair, family, group, tag.
        (order.clone(), Theirs, "gps", Jpeg),
        (order.clone(), Ours, "all", Jpeg),
        (order.clone(), Ours, "gps", Tiff),
        (l("ExifIFD", "ExifByteOrder", "II"), Ours, "gps", Jpeg),
        (l("File", "Comment", "c"), Ours, "gps", Jpeg),
    ];
    for (line, side, pair, family) in &no {
        assert_eq!(
            class_of(line, *side, pair, *family),
            None,
            "{line:?} {side:?} {pair} {family:?}"
        );
    }
}

/// Each condition of the closed list for our `Everything` output.
#[test]
fn what_everything_may_leave_is_a_closed_list() {
    use Family::{Jpeg, Tiff};
    let l = |group: &str, tag: &str| Line::new(group, tag, "1");
    let warning = |value: &str| Line::new("ExifTool", "Warning", value);
    // (line, in a JPEG, in a TIFF)
    let cases = [
        (l("File", "FileType"), true, true),
        (l("File", "ExifByteOrder"), false, true),
        (l("File", "Comment"), false, false),
        (l("File", "CurrentIPTCDigest"), false, false),
        (l("JFIF", "XResolution"), true, false),
        (l("JFIF", "ThumbnailTIFF"), false, false),
        (l("Adobe", "ColorTransform"), true, false),
        (l("Adobe", "Other"), false, false),
        (l("Composite", "ImageSize"), true, true),
        (l("Composite", "GPSPosition"), false, false),
        (l("Composite", "Aperture"), false, true),
        (l("IFD0", "Orientation"), false, true),
        (l("SubIFD", "TileOffsets"), false, true),
        (l("IFD0", "Make"), false, false),
        (l("IFD0", "Artist"), false, false),
        (l("IFD0", "Copyright"), false, false),
        (l("IFD0", "ModifyDate"), false, false),
        (l("IFD1", "ThumbnailImage"), false, false),
        (l("ExifIFD", "Orientation"), false, false),
        (l("ExifIFD", "ISO"), false, true),
        (l("ExifIFD", "SerialNumber"), false, false),
        (l("InteropIFD", "InteropIndex"), false, true),
        (l("GPS", "GPSLatitude"), false, false),
        (l("XMP-dc", "Creator"), false, false),
        (warning("JPEG format error"), true, false),
        (warning("Missing JPEG SOS"), true, false),
        (
            warning("[minor] Skipped unknown 6 bytes after x"),
            true,
            false,
        ),
        (warning("JPEG format error in APP1"), false, false),
        (warning("Malformed APP1 EXIF segment"), false, false),
        (warning("[minor] Unknown APP1 'Exif' segment"), false, false),
        (
            Line::new("ExifTool", "Error", "JPEG format error"),
            false,
            false,
        ),
        (
            Line::new("XMP-dc", "Warning", "JPEG format error"),
            false,
            false,
        ),
    ];
    for (line, jpeg, tiff) in cases {
        assert_eq!(may_be_left(&line, Jpeg), jpeg, "{line:?} in a JPEG");
        assert_eq!(may_be_left(&line, Tiff), tiff, "{line:?} in a TIFF");
    }
}

// ── AC6: each rule is shown red ─────────────────────────────────────────────

fn judged(name: &str, rec: &Record, pins: &Pins) -> Judged {
    judge_fixture(fixture(name), rec, pins, READ_FAILS)
}

/// The committed record, after it passes as it is.
fn control(name: &str) -> Record {
    let rec = committed(fixture(name));
    let j = judged(name, &rec, &pins());
    assert!(j.faults().is_empty(), "control {name}: {:#?}", j.faults());
    assert!(
        check_reads(fixture(name), &rec, READ_FAILS).is_empty(),
        "control {name}"
    );
    rec
}

fn assert_says(messages: &[String], needles: &[&str]) {
    let found = messages
        .iter()
        .find(|m| needles.iter().all(|n| m.contains(n)));
    let Some(found) = found else {
        panic!("{needles:?} not in {messages:#?}");
    };
    println!("red: {found}");
}

fn input_line(rec: &Record, group: &str, tag: &str) -> Line {
    rec.section("input")
        .expect("input")
        .lines
        .iter()
        .find(|l| l.group == group && l.tag == tag)
        .unwrap_or_else(|| panic!("{}: no input {group}:{tag}", rec.fixture))
        .clone()
}

#[test]
fn red_when_a_comment_is_left_in() {
    let name = "jshape-comment-only";
    let mut rec = control(name);
    let comment = input_line(&rec, "File", "Comment");
    rec.section_mut("everything").lines.push(comment.clone());
    let j = judged(name, &rec, &pins());
    assert_says(&j.unpinned, &[name, "all", "only we have", &comment.text()]);
}

#[test]
fn red_when_a_strip_payload_changes() {
    let name = "tshape-thumb-le";
    let mut rec = control(name);
    let line = rec
        .section_mut("gps")
        .lines
        .iter_mut()
        .find(|l| l.tag == "StripOffsets" && l.value.starts_with("payload "))
        .expect("a strip payload");
    let last = line.value.pop().expect("a digit");
    line.value.push(if last == '0' { '1' } else { '0' });
    let j = judged(name, &rec, &pins());
    assert_says(&j.unpinned, &[name, "gps", "only we have", "StripOffsets"]);
    assert_says(
        &j.unpinned,
        &[name, "gps", "only ExifTool has", "StripOffsets"],
    );
}

#[test]
fn red_when_a_gps_tag_is_left_in() {
    for name in ["jexif-full-le", "toracle-exif-gps-ne-le"] {
        let mut rec = control(name);
        let gps = input_line(&rec, "GPS", "GPSLatitude");
        rec.section_mut("gps").lines.push(gps.clone());
        let j = judged(name, &rec, &pins());
        assert_says(&j.unpinned, &[name, "gps", "only we have", &gps.text()]);
    }
}

#[test]
fn red_on_a_stale_pin() {
    let name = "jexif-full-le";
    let mut rec = control(name);
    rec.section_mut("everything")
        .lines
        .retain(|l| l.group != "JFIF");
    let j = judged(name, &rec, &pins());
    assert_says(&j.stale, &[name, "all", "stale pin", "JFIF:"]);
    // A pair that still differs, with one pinned line gone.
    let other = "texif-full-le";
    let mut rec = control(other);
    let make = Line::new("IFD0", "Make", "CANARY-MAKE-0001");
    let theirs = &mut rec.section_mut("exiftool:all").lines;
    let at = theirs
        .iter()
        .position(|l| *l == make)
        .expect("ExifTool keeps the make");
    theirs.remove(at);
    let j = judged(other, &rec, &pins());
    assert!(matches!(j.results[0].1, Outcome::Differ { .. }));
    assert_says(
        &j.stale,
        &[other, "all", "no longer only ExifTool has", &make.text()],
    );
    // A pin on a pair that now agrees or is refused is stale too.
    let agree = "jexif-full-le";
    let mut planted = pins();
    planted.insert(
        (agree.to_string(), "gps".to_string()),
        Pin::Differ {
            ours: vec!["JFIF:XResolution=1".to_string()],
            theirs: Vec::new(),
        },
    );
    let j = judged(agree, &committed(fixture(agree)), &planted);
    assert_says(&j.stale, &[agree, "gps", "stale pin"]);
}

/// Add `line` to our `everything` reading and to the pin of the `all` pair.
fn keep_and_pin(name: &str, rec: &mut Record, line: &Line) -> Judged {
    rec.section_mut("everything").lines.push(line.clone());
    let mut planted = pins();
    let Some(Pin::Differ { ours, .. }) = planted.get_mut(&(name.to_string(), "all".to_string()))
    else {
        panic!("{name}: no pinned difference under `all`");
    };
    ours.push(line.text());
    judged(name, rec, &planted)
}

#[test]
fn red_when_a_kept_exif_tag_is_not_on_the_w3_list() {
    let name = "texif-full-le";
    let mut rec = control(name);
    let serial = Line::new("ExifIFD", "SerialNumber", "CANARY-BODYSERIAL-0008");
    // The input prints it, so only the class rule can catch it.
    if !rec.section("input").expect("input").lines.contains(&serial) {
        rec.section_mut("input").lines.push(serial.clone());
    }
    let j = keep_and_pin(name, &mut rec, &serial);
    assert!(j.unpinned.is_empty() && j.stale.is_empty() && j.invented.is_empty());
    assert_says(&j.unclassed, &[name, "no class", &serial.text()]);
}

#[test]
fn red_when_a_line_is_in_neither_the_pin_nor_the_input() {
    let name = "jexif-full-le";
    let mut rec = control(name);
    // On the W1 list, with a value the input does not have.
    let phantom = Line::new("JFIF", "XResolution", "31337");
    let j = keep_and_pin(name, &mut rec, &phantom);
    assert!(j.unpinned.is_empty() && j.stale.is_empty() && j.unclassed.is_empty());
    assert_says(&j.invented, &[name, "does not print", &phantom.text()]);
}

/// The pairs ExifTool gives no reading for: only `check_alone` can see these.
#[test]
fn red_when_our_output_alone_keeps_what_it_should_remove() {
    let cases = [
        ("texif-full-le", "gps", "gps", "GPS", "GPSLatitude"),
        ("tshape-stripped-le", "gps", "gps", "GPS", "GPSLatitude"),
        ("tpass-tiff", "all", "everything", "IFD0", "Make"),
        ("jshape-missing-eoi", "all", "everything", "File", "Comment"),
        (
            "joracle-jpeg-stray-bytes",
            "all",
            "everything",
            "IFD0",
            "Make",
        ),
    ];
    for (name, pair, section, group, tag) in cases {
        let mut rec = control(name);
        let line = Line::new(group, tag, "left in");
        // The input prints it, so only the rule about what may stay can object.
        rec.section_mut("input").lines.push(line.clone());
        rec.section_mut(section).lines.push(line.clone());
        let j = judged(name, &rec, &pins());
        let (_, outcome, _) = j
            .results
            .iter()
            .find(|(p, _, _)| *p == pair)
            .expect("the pair");
        assert!(
            matches!(outcome, Outcome::ExiftoolRefuses(_) | Outcome::BothUnread),
            "{name} {pair}: {outcome:?}"
        );
        assert!(
            j.unpinned.is_empty() && j.stale.is_empty(),
            "{name}: {:?}",
            j.faults()
        );
        let text = line.text();
        assert_says(&j.alone, &[name, pair, "left in our output", &text]);
    }
}

/// A segment ExifTool cannot read leaves no tag, only a warning.
#[test]
fn red_when_only_a_warning_shows_what_was_left_in() {
    let add = |rec: &mut Record, section: &str, value: &str| {
        let line = Line::new("ExifTool", "Warning", value);
        rec.section_mut(section).lines.push(line);
    };
    let malformed = "Malformed APP1 EXIF segment";
    for (name, pair, section) in [
        ("joracle-jpeg-exif-eoi-no-sos", "all", "everything"),
        ("joracle-jpeg-stray-bytes", "all", "everything"),
        ("tpass-tiff", "all", "everything"),
    ] {
        let mut rec = control(name);
        add(&mut rec, "input", malformed);
        add(&mut rec, section, malformed);
        let j = judged(name, &rec, &pins());
        assert_says(&j.alone, &[name, pair, "left in our output", malformed]);
    }
    // `Gps` keeps the input's warnings, but none about GPS and no new one.
    let name = "texif-full-le";
    let mut rec = control(name);
    add(&mut rec, "gps", malformed);
    let j = judged(name, &rec, &pins());
    assert_says(&j.alone, &[name, "gps", "the input does not", malformed]);
    let mut rec = control(name);
    add(&mut rec, "input", "Bad GPS directory");
    add(&mut rec, "gps", "Bad GPS directory");
    let j = judged(name, &rec, &pins());
    assert_says(&j.alone, &[name, "gps", "left in our", "Bad GPS directory"]);
    // A listed warning is new too if the input does not print it.
    let name = "jshape-missing-eoi";
    let mut rec = control(name);
    add(&mut rec, "everything", "JPEG format error");
    let j = judged(name, &rec, &pins());
    let needles = [name, "all", "the input does not", "JPEG format error"];
    assert_says(&j.alone, &needles);
    assert_says(&j.alone, &[name, "all", "no expected bytes are pinned"]);
    // A payload left without its marker is only "unknown bytes".
    let name = "jshape-missing-eoi";
    let mut rec = control(name);
    let skip = "[minor] Skipped unknown 900 bytes after JPEG APP0 segment";
    add(&mut rec, "everything", skip);
    let j = judged(name, &rec, &pins());
    assert_says(&j.alone, &[name, "all", "900 unknown bytes, the input 0"]);
}

/// ExifTool stops reading these outputs early, so more bytes in them change no
/// line of the record except the length and the digest. Nor do fewer, or others.
#[test]
fn red_when_bytes_are_left_in_where_exiftool_stops_early() {
    let mut judged_by_bytes = [0usize; 2];
    for fx in fixtures() {
        let rec = control(&fx.name);
        for (i, (pair, ours, policy, _)) in PAIRS.into_iter().enumerate() {
            let Some(section) = rec.section(ours) else {
                continue;
            };
            let stops = section.lines.iter().any(|l| {
                l.group == "ExifTool"
                    && ["JPEG format error", "Missing JPEG SOS", "File format error"]
                        .contains(&l.value.as_str())
            });
            if !stops {
                continue;
            }
            judged_by_bytes[i] += 1;
            let out = exif_core::strip(&fx.bytes, policy).expect("strips");
            let good = out.bytes();
            let longer = [good, b"Exif left in"].concat();
            let shorter = good[..good.len() - 1].to_vec();
            let mut changed = good.to_vec();
            changed[good.len() - 1] ^= 1;
            for bytes in [longer, shorter, changed] {
                let mut left = rec.clone();
                left.section_mut(ours).output =
                    Some((bytes.len(), exiftool_write::fnv1a64(&bytes)));
                let j = judged(&fx.name, &left, &pins());
                assert_eq!(j.faults().len(), 1, "{:#?}", j.faults());
                assert_says(&j.alone, &[&fx.name, pair, "not the expected"]);
            }
        }
    }
    assert_eq!(judged_by_bytes, [7, 6], "`Everything` and `Gps` outputs");
}

#[test]
fn red_when_our_output_alone_loses_or_invents_a_line() {
    let name = "texif-full-le";
    let mut rec = control(name);
    let make = input_line(&rec, "IFD0", "Make");
    rec.section_mut("gps").lines.retain(|l| *l != make);
    let j = judged(name, &rec, &pins());
    assert_says(&j.alone, &[name, "gps", "lost from our", &make.text()]);

    let mut rec = control(name);
    let phantom = Line::new("IFD0", "Make", "nobody");
    rec.section_mut("gps").lines.push(phantom.clone());
    let j = judged(name, &rec, &pins());
    assert_says(
        &j.alone,
        &[name, "gps", "the input does not", &phantom.text()],
    );
}

#[test]
fn red_when_a_line_both_sides_have_is_there_twice() {
    let name = "jexif-full-le";
    let mut rec = control(name);
    let line = input_line(&rec, "IFD0", "Artist");
    assert!(rec
        .section("exiftool:gps:all")
        .expect("their section")
        .lines
        .contains(&line));
    rec.section_mut("gps").lines.push(line.clone());
    let j = judged(name, &rec, &pins());
    assert_says(&j.unpinned, &[name, "gps", "only we have", &line.text()]);
}

#[test]
fn red_when_an_unread_output_is_not_pinned() {
    // A pinned failure without its pin.
    let name = "joracle-jpeg-stray-bytes";
    let rec = control(name);
    let faults = check_reads(fixture(name), &rec, &[]);
    assert_says(&faults, &[name, "everything", "File format error"]);
    // An output that stops reading.
    let name = "jexif-full-le";
    let mut rec = control(name);
    rec.section_mut("gps")
        .lines
        .push(Line::new("ExifTool", "Error", "File format error"));
    let faults = check_reads(fixture(name), &rec, READ_FAILS);
    assert_says(&faults, &[name, "gps", "File format error"]);
}

#[test]
fn red_when_a_pinned_read_failure_reads() {
    let name = "joracle-jpeg-stray-bytes";
    let mut rec = control(name);
    let input = rec.section("input").expect("input").lines.clone();
    rec.section_mut("everything").lines = input;
    let faults = check_reads(fixture(name), &rec, READ_FAILS);
    assert_says(&faults, &[name, "everything", "no longer fails"]);
    // It still does not read, but not with the pinned error.
    rec.section_mut("everything").lines = Vec::new();
    let faults = check_reads(fixture(name), &rec, READ_FAILS);
    assert_says(&faults, &[name, "everything", "no longer fails"]);
    // There is no reading at all.
    rec.sections.retain(|s| s.name != "everything");
    let faults = check_reads(fixture(name), &rec, READ_FAILS);
    assert_says(&faults, &[name, "everything", "has no reading"]);
}

#[test]
fn red_when_only_one_side_is_a_pinned_read_failure() {
    let name = "joracle-jpeg-stray-bytes";
    let rec = control(name);
    let refusal = || "unused".to_string();
    let both = compare(name, &rec, "all", &refusal, READ_FAILS);
    assert_eq!(both, Outcome::BothUnread, "control");
    for side in ["everything", "exiftool:all"] {
        let one: Vec<_> = READ_FAILS
            .iter()
            .filter(|r| r.fixture == name && r.section == side)
            .copied()
            .collect();
        assert_eq!(one.len(), 1);
        let got = compare(name, &rec, "all", &refusal, &one);
        assert_ne!(got, Outcome::BothUnread, "only {side} is pinned");
        println!("red: only {side} pinned gives {}", kind_of(&got));
    }
}

#[test]
fn red_when_an_outcome_is_not_the_pinned_one() {
    // We refuse, for another reason than the pin says.
    let name = "jshape-gps-count-overflow";
    let rec = control(name);
    let mut planted = pins();
    let key = (name.to_string(), "gps".to_string());
    planted.insert(
        key.clone(),
        Pin::Refused {
            who: "we-refuse".to_string(),
            detail: "Overlap".to_string(),
        },
    );
    let j = judged(name, &rec, &planted);
    assert_says(&j.unpinned, &[name, "gps", "unpinned outcome, we-refuse"]);
    assert_says(&j.stale, &[name, "gps", "stale pin", "Overlap"]);
    // The refusal without any pin.
    planted.remove(&key);
    let j = judged(name, &rec, &planted);
    assert_says(&j.unpinned, &[name, "gps", "unpinned outcome, we-refuse"]);

    // ExifTool refuses with another line.
    let name = "tpass-tiff";
    let mut rec = control(name);
    rec.section_mut("exiftool:all").refused = Some("Error: something else".to_string());
    let j = judged(name, &rec, &pins());
    assert_says(&j.unpinned, &[name, "all", "Error: something else"]);
    assert_says(&j.stale, &[name, "all", "stale pin"]);

    // A refusal pinned where the two outputs differ.
    let name = "jexif-full-le";
    let mut planted = pins();
    planted.insert(
        (name.to_string(), "all".to_string()),
        Pin::Refused {
            who: "we-refuse".to_string(),
            detail: "Overlap".to_string(),
        },
    );
    let j = judged(name, &control(name), &planted);
    assert_says(&j.stale, &[name, "all", "stale pin", "Overlap"]);
    assert_says(&j.unpinned, &[name, "all", "JFIF:"]);
}

#[test]
fn red_when_a_pin_names_no_pair() {
    assert_eq!(pins_for_no_pair(&pins(), fixtures()), [], "control");
    for key in [("jshape-no-such", "gps"), ("jexif-full-le", "icc")] {
        let mut planted = pins();
        let key = (key.0.to_string(), key.1.to_string());
        planted.insert(
            key.clone(),
            Pin::Differ {
                ours: Vec::new(),
                theirs: Vec::new(),
            },
        );
        assert_eq!(
            pins_for_no_pair(&planted, fixtures()),
            std::slice::from_ref(&key)
        );
        println!("red: {key:?} is pinned for no pair");
    }
}

#[test]
fn red_when_an_output_digest_differs() {
    let fx = fixture("jexif-full-le");
    let rec = control(&fx.name);
    let (_, ours, policy, _) = PAIRS[0];
    let mut bytes = exif_core::strip(&fx.bytes, policy)
        .expect("strips")
        .bytes()
        .to_vec();
    let section = rec.section(ours).expect("our section");
    check_digest(&fx.name, section, &bytes).expect("control");
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    let e = check_digest(&fx.name, section, &bytes).expect_err("one changed byte");
    assert!(e.contains("jexif-full-le under everything"), "{e}");
    println!("red: {e}");
}

// ── SPEC-095: no cut JPEG comes back with its metadata ──────────────────────

/// The Exif signature and the marker strings the JPEG fixtures hide in their
/// metadata.
const CUT_MARKERS: [&[u8]; 4] = [b"Exif\0\0", b"CANARY", b"SERIAL", b"Diamond"];

/// `None` for a refusal, else whether the output of `bytes` cut at `cut` holds
/// a marker.
fn cut_output_holds_a_marker(bytes: &[u8], cut: usize) -> Option<bool> {
    let out = exif_core::strip(&bytes[..cut], exif_core::StripPolicy::Everything).ok()?;
    let out = out.bytes();
    // One pass over the output: a window per marker is slow in a debug build.
    Some((0..out.len()).any(|i| {
        matches!(out[i], b'E' | b'C' | b'S' | b'D')
            && CUT_MARKERS.iter().any(|k| out[i..].starts_with(k))
    }))
}

#[test]
fn no_cut_jpeg_keeps_its_metadata() {
    let jpegs: Vec<&Fixture> = fixtures().iter().filter(|f| f.ext == "jpg").collect();
    assert_eq!(jpegs.len(), 90);
    // The markers are in the fixtures, so a clean sweep is not an empty one.
    for k in CUT_MARKERS {
        assert!(
            jpegs
                .iter()
                .any(|f| f.bytes.windows(k.len()).any(|w| w == k)),
            "no fixture holds {k:?}"
        );
    }
    assert!(CUT_MARKERS.iter().all(|k| b"ECSD".contains(&k[0])));
    // Shared out by cut, not by fixture: one large fixture is most of the work.
    let work: Vec<(&Fixture, usize)> = jpegs
        .iter()
        .flat_map(|f| (2..f.bytes.len()).map(move |cut| (*f, cut)))
        .collect();
    let cuts = work.len();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    let total = std::sync::Mutex::new((0usize, Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let (mut ok, mut leaks) = (0usize, Vec::new());
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    let Some(&(fx, cut)) = work.get(i) else { break };
                    if let Some(leak) = cut_output_holds_a_marker(&fx.bytes, cut) {
                        ok += 1;
                        if leak {
                            leaks.push((fx.name.clone(), cut));
                        }
                    }
                }
                let mut t = total.lock().unwrap();
                t.0 += ok;
                t.1.extend(leaks);
            });
        }
    });
    let (ok, leaks) = total.into_inner().unwrap();
    println!("no_cut_jpeg_keeps_its_metadata: {cuts} cuts, {ok} Ok");
    let names: BTreeSet<&str> = leaks.iter().map(|(n, _)| n.as_str()).collect();
    assert!(
        leaks.is_empty(),
        "{} Ok outputs of {} fixtures hold a marker ({cuts} cuts, {ok} Ok): {names:?}",
        leaks.len(),
        names.len()
    );
    assert!(cuts > 0 && ok > 0);
}
