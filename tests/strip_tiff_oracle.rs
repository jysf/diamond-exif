//! SPEC-022: ExifTool as the oracle for the TIFF and DNG strip's output.
//!
//! Records in `tests/oracle-fixtures/exiftool-strip-tiff/` (one file per
//! fixture: an `## input` section and one per recorded policy that strips) are
//! replayed by default and re-recorded by `just oracle-record`; the live test
//! runs the same comparator on fresh ExifTool output and SKIPs loudly without
//! ExifTool (`DIAMOND_EXIF_REQUIRE_ORACLE=1` makes the skip a failure).
//! ExifTool is run, never read or linked.

#[path = "support/listing_read.rs"]
mod listing_read;
#[path = "support/tiff_records.rs"]
mod tiff_records;
#[path = "support/tiff_shapes.rs"]
mod tiff_shapes;
#[path = "support/tools.rs"]
mod tools;

use std::path::PathBuf;

use exif_core::policy::StripSpec;
use tiff_records::{check, parse_checked, policies, Section};

const REQUIRE_VAR: &str = "DIAMOND_EXIF_REQUIRE_ORACLE";

fn record_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/oracle-fixtures/exiftool-strip-tiff")
        .join(format!("{name}.txt"))
}

fn section<'a>(r: &'a [Section], name: &str) -> &'a Section {
    r.iter().find(|s| s.name == name).unwrap()
}

fn each(records: &dyn Fn(&tiff_shapes::Shape) -> Vec<Section>) -> usize {
    let mut n = 0;
    for shape in tiff_shapes::all() {
        let rec = records(&shape);
        let input = section(&rec, "input");
        for (name, policy) in policies() {
            if exif_core::strip(&shape.bytes, policy).is_err() {
                assert!(rec.iter().all(|s| s.name != name), "{} {name}", shape.name);
                continue;
            }
            check(policy.spec(), section(&rec, name), input)
                .unwrap_or_else(|e| panic!("{} under {name}: {e}", shape.name));
            n += 1;
        }
    }
    n
}

fn replay(shape: &tiff_shapes::Shape) -> Vec<Section> {
    let path = record_path(&shape.name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "cannot read {}: {e} (run `just oracle-record`)",
            path.display()
        )
    });
    parse_checked(&shape.name, &text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn recorded_exiftool_agrees_with_every_stripped_output() {
    assert!(each(&replay) > 20);
}

#[test]
fn live_exiftool_agrees_with_every_stripped_output() {
    if !tools::exiftool_available() {
        if std::env::var(REQUIRE_VAR).as_deref() == Ok("1") {
            panic!("exiftool is not on PATH and {REQUIRE_VAR}=1 makes that a failure");
        }
        println!("SKIP live_exiftool_agrees_with_every_stripped_output - exiftool not on PATH");
        return;
    }
    let version = tools::exiftool_version().unwrap();
    let n = each(&|s| {
        parse_checked(&s.name, &tiff_records::record_text(s, &version).unwrap())
            .unwrap_or_else(|e| panic!("{e}"))
    });
    assert!(n > 20);
}

/// Red-proof of the comparator: each planted fault must make it fail.
#[test]
fn the_comparator_goes_red_on_planted_faults() {
    let shape = tiff_shapes::stripped(false);
    let rec = replay(&shape);
    let input = section(&rec, "input");
    let gps = section(&rec, "gps");
    let spec = exif_core::StripPolicy::Gps.spec();
    check(spec, gps, input).unwrap();
    // 1. A GPS line left in the output.
    let mut leaked = gps.clone();
    leaked.lines.push(tiff_records::Line {
        group: "GPS".into(),
        tag: "GPSLatitude".into(),
        value: "52".into(),
    });
    assert!(check(spec, &leaked, input).is_err());
    // 2. A StripOffsets value changed.
    let mut moved = gps.clone();
    for l in moved.lines.iter_mut().filter(|l| l.tag == "StripOffsets") {
        l.value.push_str(" 1");
    }
    assert!(check(spec, &moved, input).is_err());
    // 3. A kept tag lost (Make under a GPS-only policy).
    let mut lost = gps.clone();
    lost.lines.retain(|l| l.tag != "Make");
    assert!(check(spec, &lost, input).is_err());
    // 4. The input itself is not a stripped output.
    assert!(check(spec, input, input).is_err());
    let _ = StripSpec::none();
}

const DNG_IDENTITY_NAMES: [&str; 4] = [
    "UniqueCameraModel",
    "LocalizedCameraModel",
    "OriginalRawFileName",
    "DNGPrivateData",
];

fn has_any(s: &Section, names: &[&str]) -> bool {
    s.lines.iter().any(|l| names.contains(&l.tag.as_str()))
}

/// SPEC-023: ExifTool prints none of the DNG identity tags after `everything`
/// (the case recorded in the `dng-identity-tags-have-no-category` question).
fn dng_identity_after_everything(rec: &[Section]) {
    let input = section(rec, "input");
    // Red-proof: the input does carry them, so an empty output means something.
    assert!(has_any(
        input,
        &["UniqueCameraModel", "OriginalRawFileName"]
    ));
    let out = section(rec, "everything");
    assert!(!has_any(out, &DNG_IDENTITY_NAMES), "identity tags survive");
    // Mutated copy: with one planted line the same check goes red.
    let mut planted = out.clone();
    planted.lines.push(tiff_records::Line {
        group: "IFD0".into(),
        tag: "UniqueCameraModel".into(),
        value: "x".into(),
    });
    assert!(has_any(&planted, &DNG_IDENTITY_NAMES));
    check(exif_core::StripPolicy::Everything.spec(), out, input).unwrap();
    assert!(check(exif_core::StripPolicy::Everything.spec(), &planted, input).is_err());
}

#[test]
fn exiftool_agrees_on_the_dng_identity_fixture_after_everything() {
    for be in [false, true] {
        dng_identity_after_everything(&replay(&tiff_shapes::dng_identity(be)));
    }
}

/// SPEC-023: a page IFD1 is kept under `all_pii`: ExifTool still reads the
/// page's strips and the output differs from the input only by removed tags.
fn multipage_after_all_pii(rec: &[Section]) {
    let input = section(rec, "input");
    let out = section(rec, "all_pii");
    let spec = exif_core::StripPolicy::AllPii.spec();
    check(spec, out, input).unwrap();
    // IFD1 is still a page (strips); Make is gone, the page's Software kept.
    assert!(out
        .lines
        .iter()
        .any(|l| l.group == "IFD1" && l.tag == "StripOffsets"));
    assert!(!out.lines.iter().any(|l| l.tag == "Make"));
    assert!(out
        .lines
        .iter()
        .any(|l| l.group == "IFD1" && l.tag == "Software"));
    // Red-proof: a lost page strip makes the comparator fail.
    let mut lost = out.clone();
    lost.lines
        .retain(|l| !(l.group == "IFD1" && l.tag == "StripOffsets"));
    assert!(check(spec, &lost, input).is_err());
}

#[test]
fn exiftool_agrees_on_the_multipage_fixture_after_all_pii() {
    for be in [false, true] {
        multipage_after_all_pii(&replay(&tiff_shapes::multipage(be)));
    }
}

#[test]
fn live_exiftool_agrees_on_the_spec_023_fixtures() {
    if !tools::exiftool_available() {
        if std::env::var(REQUIRE_VAR).as_deref() == Ok("1") {
            panic!("exiftool is not on PATH and {REQUIRE_VAR}=1 makes that a failure");
        }
        println!("SKIP live_exiftool_agrees_on_the_spec_023_fixtures - exiftool not on PATH");
        return;
    }
    let version = tools::exiftool_version().unwrap();
    let live = |s: &tiff_shapes::Shape| {
        parse_checked(&s.name, &tiff_records::record_text(s, &version).unwrap())
            .unwrap_or_else(|e| panic!("{e}"))
    };
    for be in [false, true] {
        dng_identity_after_everything(&live(&tiff_shapes::dng_identity(be)));
        multipage_after_all_pii(&live(&tiff_shapes::multipage(be)));
    }
}

// ── SPEC-072: ExifTool read the file (read-succeeded) ──────────────────────

/// The committed text of the record `name`, with the lines of `section`
/// passed through `edit`.
fn edited_text(name: &str, section: &str, edit: &dyn Fn(&mut Vec<String>)) -> String {
    let text = std::fs::read_to_string(record_path(name)).expect("committed record");
    let mut out: Vec<String> = Vec::new();
    let mut body: Vec<String> = Vec::new();
    let mut inside = false;
    let flush = |body: &mut Vec<String>, inside: bool, out: &mut Vec<String>| {
        if inside {
            edit(body);
        }
        out.append(body);
    };
    for l in text.lines() {
        if let Some(n) = l.strip_prefix("## ") {
            flush(&mut body, inside, &mut out);
            inside = n == section;
            out.push(l.to_string());
        } else {
            body.push(l.to_string());
        }
    }
    flush(&mut body, inside, &mut out);
    out.join("\n") + "\n"
}

const TYPE_LINE: &str = "File\tFileTypeExtension\t";

/// Load the record of `shape` (read from `name`'s file) with `section` edited,
/// through the judge's checked load, and return the error.
fn load_error(shape: &str, name: &str, section: &str, edit: &dyn Fn(&mut Vec<String>)) -> String {
    let text = edited_text(name, section, edit);
    parse_checked(shape, &text).expect_err("the load check must fail")
}

fn set_type(to: &'static str) -> impl Fn(&mut Vec<String>) {
    move |b| {
        for l in b.iter_mut().filter(|l| l.starts_with(TYPE_LINE)) {
            *l = format!("{TYPE_LINE}{to}");
        }
    }
}

#[test]
fn every_committed_section_reads_as_its_shapes_type() {
    for shape in tiff_shapes::all() {
        replay(&shape);
    }
}

#[test]
fn red_replay_section_read_as_txt() {
    let e = load_error("dng-le", "dng-le", "gps", &set_type("TXT"));
    assert!(e.starts_with("listing_read: dng-le section `gps`:"), "{e}");
    assert!(e.contains("TXT"), "{e}");
}

#[test]
fn red_replay_section_with_an_error_line() {
    let e = load_error("dng-le", "dng-le", "gps", &|b| {
        b.push("ExifTool\tError\tFile format error".to_string());
    });
    assert!(e.starts_with("listing_read: dng-le section `gps`:"), "{e}");
    assert!(e.contains("File format error"), "{e}");
}

#[test]
fn red_replay_section_without_a_type() {
    let e = load_error("dng-le", "dng-le", "gps", &|b| {
        b.retain(|l| !l.starts_with(TYPE_LINE));
    });
    assert!(e.starts_with("listing_read: dng-le section `gps`:"), "{e}");
    assert!(e.contains("no File:FileTypeExtension"), "{e}");
}

#[test]
fn red_dng_shape_read_as_tif() {
    let e = load_error("dng-le", "dng-le", "gps", &set_type("TIF"));
    assert!(e.starts_with("listing_read: dng-le section `gps`:"), "{e}");
    assert!(e.contains("\"TIF\"") && e.contains("\"DNG\""), "{e}");
}

#[test]
fn red_tif_shape_read_as_dng() {
    let e = load_error("thumb-le", "thumb-le", "gps", &set_type("DNG"));
    assert!(
        e.starts_with("listing_read: thumb-le section `gps`:"),
        "{e}"
    );
    assert!(e.contains("\"DNG\"") && e.contains("\"TIF\""), "{e}");
}

#[test]
fn red_unknown_shape_prefix() {
    let e = load_error("pagejpeg-le", "dng-le", "gps", &|_| {});
    assert!(e.starts_with("listing_read: shape `pagejpeg-le`"), "{e}");
}

/// 256 fixed pseudo-random bytes (a linear congruential generator).
fn random_bytes() -> Vec<u8> {
    let mut x: u32 = 0x1234_5678;
    (0..256)
        .map(|_| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            x.to_be_bytes()[0]
        })
        .collect()
}

fn live_gate(test: &str) -> bool {
    if tools::exiftool_available() {
        return true;
    }
    if std::env::var(REQUIRE_VAR).as_deref() == Ok("1") {
        panic!("{test}: exiftool is not on PATH and {REQUIRE_VAR}=1 makes that a failure");
    }
    println!("SKIP {test} - exiftool not on PATH");
    false
}

#[test]
fn red_live_plain_text_tif() {
    if !live_gate("red_live_plain_text_tif") {
        return;
    }
    let (lines, _) =
        tiff_records::run_exiftool("red-live-text", b"plain text, not an image\n").unwrap();
    let e = tiff_records::check_lines_read("plain-text.tif", "thumb-le", &lines).unwrap_err();
    assert!(e.starts_with("listing_read: plain-text.tif:"), "{e}");
    assert!(e.contains("TXT"), "{e}");
}

#[test]
fn red_live_random_bytes_tif() {
    if !live_gate("red_live_random_bytes_tif") {
        return;
    }
    let (lines, _) = tiff_records::run_exiftool("red-live-random", &random_bytes()).unwrap();
    let e = tiff_records::check_lines_read("random.tif", "dng-le", &lines).unwrap_err();
    assert!(e.starts_with("listing_read: random.tif:"), "{e}");
    assert!(e.contains("File format error"), "{e}");
}
