//! SPEC-059, DEC-006 amendment of 2026-12-08: the audit names a JUMBF box
//! `c2pa` when it is a C2PA manifest store, in JPEG, PNG and WebP, and `jumbf`
//! otherwise; judged against ExifTool.
//!
//! Fifty-five fixtures (`tests/support/c2pa_shapes.rs`: twenty-three in JPEG, PNG
//! and WebP, then the thirty-two HEIC fixtures of SPEC-069) are read by ExifTool
//! (`-a -G1 -s -u -JUMBF:JUMDType -Warning`) and by the audit. The judge checks
//! J1 (our names), J2 (the class of ExifTool's first `JUMDType`), J3 (agreement),
//! J4 (the recorded differences), J5 (the warnings), J6 (a HEIC box neither side
//! reads) and J7 (a HEIC box only we locate) against a hand-typed table. The record
//! (`tests/oracle-fixtures/exiftool-c2pa/records.txt`) is replayed by default and
//! re-recorded by `just oracle-record`; the live tests re-run ExifTool and print
//! `SKIP` without it (`DIAMOND_EXIF_REQUIRE_ORACLE=1` makes that a failure).
//! ExifTool is run, never read or linked. The `red_*` tests edit the committed
//! record's text in memory and require the judge to fail naming the check.

#![allow(dead_code)]

#[path = "support/c2pa_shapes.rs"]
mod c2pa_shapes;
#[path = "support/oracle_jpeg.rs"]
mod oracle_jpeg;
#[path = "support/oracle_png.rs"]
mod oracle_png;
#[path = "support/oracle_tiff.rs"]
mod oracle_tiff;
#[path = "support/oracle_webp.rs"]
mod oracle_webp;
#[path = "support/tools.rs"]
mod tools;

// The audit fuzz harness's independent model, run over the fixtures. SPEC-068
// added four of them (`jpeg-c2pa`, `jpeg-split`, `png-c2pa`, `webp-c2pa`) to the
// `audit` seed directory too; SPEC-059 could not, as the inventory and budget
// records pin that directory.
include!("../fuzz/shared/audit_invariants.rs");
// SPEC-069: and the HEIC box walker's independent model, which locates the C2PA
// box again from the bytes. The test below uses `check` and `compare_with`; the
// model's other entry points belong to `tests/fuzz_layout.rs`, hence the
// `dead_code` allowance at the top of this file.
include!("../fuzz/shared/heic_box_invariants.rs");

use std::sync::OnceLock;

use c2pa_shapes::{judge, judge_control, judge_record, row_of, Class, Reading, Relation, FIXTURES};
use exif_core::audit::{audit, preview, Category};
use exif_core::policy::StripPolicy;
use exif_core::write::RemovalKind;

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

fn committed() -> String {
    let path = c2pa_shapes::record_path();
    std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "cannot read {}: {e} (run `just oracle-record`)",
            path.display()
        )
    })
}

/// A fresh record of the fixtures, made once per process.
fn live_record() -> &'static String {
    static LIVE: OnceLock<String> = OnceLock::new();
    LIVE.get_or_init(|| {
        let version = tools::exiftool_version().expect("exiftool -ver");
        c2pa_shapes::record_text(&version).unwrap_or_else(|e| panic!("{e}"))
    })
}

// ── AC5: live ───────────────────────────────────────────────────────────────

#[test]
fn c2pa_oracle_live() {
    if !live_gate("c2pa_oracle_live") {
        return;
    }
    let text = live_record();
    let sections = c2pa_shapes::parse_record(text).expect("parse");
    assert_eq!(sections.len(), FIXTURES.len(), "the fixtures");
    for (row, (_, got)) in FIXTURES.iter().zip(&sections) {
        let ours = c2pa_shapes::our_names(&c2pa_shapes::fixture(row.name));
        println!(
            "{}: ours {ours:?}, ExifTool first JUMDType {:?} ({})",
            row.name,
            got.first_jumd_type(),
            got.class().name()
        );
    }
    if let Err(e) = judge_record(text) {
        panic!("{e}");
    }
}

#[test]
fn committed_records_match_live() {
    if !live_gate("committed_records_match_live") {
        return;
    }
    assert_eq!(
        &committed(),
        live_record(),
        "the committed record is stale (run `just oracle-record`)"
    );
}

#[test]
fn a_non_image_reads_as_an_error() {
    if !live_gate("a_non_image_reads_as_an_error") {
        return;
    }
    let junk = tools::temp_file_with_ext("not_an_image", "jpg", b"not an image at all")
        .expect("temp file");
    let result = c2pa_shapes::read_file(&junk);
    let _ = std::fs::remove_file(&junk);
    let err = result.expect_err("a non-image must not read as an empty reading");
    println!("{err}");
    assert!(err.contains("not_an_image"), "{err}");
    // Unlike SPEC-058's reading, a truncated WebP is not an `Err` here: `-Warning`
    // is a requested tag, so ExifTool prints its warning on stdout, not stderr
    // (measured, 13.55). The warning is recorded, and the judge (J2) fails a
    // fixture whose box no longer reads.
}

// ── AC5: replay ─────────────────────────────────────────────────────────────

#[test]
fn c2pa_records_replay() {
    let text = committed();
    let sections = c2pa_shapes::parse_record(&text).expect("parse");
    let names: Vec<&str> = sections.iter().map(|(n, _)| n.as_str()).collect();
    let want: Vec<&str> = FIXTURES.iter().map(|r| r.name).collect();
    assert_eq!(names, want, "sections");
    if let Err(e) = judge_record(&text) {
        panic!("{e}");
    }
}

// ── AC6: shown red, one test per check ──────────────────────────────────────

/// `text` with the lines of the section `fixture` replaced by `f(lines)`.
fn edit(text: &str, fixture: &str, f: impl FnOnce(Vec<String>) -> Vec<String>) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let start = lines
        .iter()
        .position(|l| l.strip_prefix("## ") == Some(fixture))
        .unwrap_or_else(|| panic!("no section {fixture}"))
        + 1;
    let end = lines[start..]
        .iter()
        .position(|l| l.starts_with("## "))
        .map_or(lines.len(), |n| start + n);
    let new = f(lines[start..end].to_vec());
    lines.splice(start..end, new);
    let mut s = lines.join("\n");
    s.push('\n');
    s
}

/// `line` with the value of its `JUMDType` replaced.
fn retype(line: &str, value: &str) -> String {
    match line.split_once(':') {
        Some((left, _)) if left.trim_end().ends_with("JUMDType") => format!("{left}: {value}"),
        _ => line.to_string(),
    }
}

/// The reading of one fixture's section of a record text.
fn section_reading(text: &str, fixture: &str) -> Reading {
    c2pa_shapes::parse_record(text)
        .expect("parse")
        .into_iter()
        .find(|(n, _)| n == fixture)
        .unwrap_or_else(|| panic!("no section {fixture}"))
        .1
}

/// The control, then the edit. The judge is handed the row's own `ours` list, so
/// what is under test is the record and the check, not the library: the
/// committed section judges `Ok`; the edited one fails, and the failure names
/// the fixture and the check.
fn red(fixture: &str, check: &str, edited: impl FnOnce(&str) -> String) {
    let text = committed();
    let row = row_of(fixture).expect("row");
    let ours = strings(row.ours);
    assert_eq!(
        judge(row, &ours, &section_reading(&text, fixture)),
        Ok(()),
        "{fixture}: the control (unedited section) must judge Ok"
    );
    let bad = edited(&text);
    assert_ne!(bad, text, "the edit changed nothing");
    let err = judge(row, &ours, &section_reading(&bad, fixture))
        .expect_err("the judge accepted the edited section");
    println!("{err}");
    assert!(
        err.lines()
            .any(|l| l.starts_with(&format!("{fixture}: {check}"))),
        "the failure must name {fixture} and {check}: {err}"
    );
}

#[test]
fn red_j2_a_c2pa_store_read_as_json() {
    red("jpeg-c2pa", "J2", |text| {
        edit(text, "jpeg-c2pa", |lines| {
            lines
                .iter()
                .map(|l| retype(l, "(json)-0011-0010-800000aa00389b71"))
                .collect()
        })
    });
}

#[test]
fn red_j2_a_json_box_read_as_c2pa() {
    red("jpeg-other", "J2", |text| {
        edit(text, "jpeg-other", |lines| {
            lines
                .iter()
                .map(|l| retype(l, "(c2pa)-0011-0010-800000aa00389b71"))
                .collect()
        })
    });
}

#[test]
fn red_j4_a_difference_row_read_as_json() {
    red("jpeg-not-first", "J4", |text| {
        edit(text, "jpeg-not-first", |lines| {
            lines
                .iter()
                .map(|l| retype(l, "(json)-0011-0010-800000aa00389b71"))
                .collect()
        })
    });
}

#[test]
fn red_j2_a_jumd_type_appears_on_an_unreadable_box() {
    red("jpeg-short-jumd", "J2", |text| {
        edit(text, "jpeg-short-jumd", |mut lines| {
            lines.insert(
                0,
                "[JUMBF]         JUMDType                        : (c2pa)-0011-0010-800000aa00389b71"
                    .to_string(),
            );
            lines
        })
    });
}

/// `lines` with the value of each `Warning` line replaced by `value`.
fn rewarn(lines: &[String], value: &str) -> Vec<String> {
    lines
        .iter()
        .map(|l| match l.split_once(':') {
            Some((left, _)) if left.trim_end().ends_with("Warning") => format!("{left}: {value}"),
            _ => l.clone(),
        })
        .collect()
}

#[test]
fn red_j5_a_container_warning_instead_of_the_jumbf_one() {
    // The file was cut short and ExifTool never reached the box: no `JUMDType`
    // and a container warning. Class `none` alone would judge it Ok.
    red("jpeg-short-jumd", "J5", |text| {
        edit(text, "jpeg-short-jumd", |lines| {
            rewarn(&lines, "JPEG format error")
        })
    });
    red("jpeg-lbox0", "J5", |text| {
        edit(text, "jpeg-lbox0", |lines| {
            rewarn(&lines, "JPEG format error")
        })
    });
}

#[test]
fn red_j5_no_warning_on_a_row_of_class_none() {
    red("jpeg-short-jumd", "J5", |text| {
        edit(text, "jpeg-short-jumd", |lines| {
            lines
                .into_iter()
                .filter(|l| !l.contains("Warning"))
                .collect()
        })
    });
}

#[test]
fn red_j5_a_container_warning_on_a_row_that_reads() {
    for (fixture, warning) in [
        ("jpeg-c2pa", "JPEG format error"),
        ("png-c2pa", "Corrupted PNG image"),
        ("webp-c2pa", "Error reading RIFF file (corrupted?)"),
    ] {
        red(fixture, "J5", |text| {
            edit(text, fixture, |mut lines| {
                lines.push(format!(
                    "[ExifTool]      Warning                         : {warning}"
                ));
                lines
            })
        });
    }
}

/// A reading whose first `JUMDType` has `value`.
fn reading(value: &str) -> Reading {
    Reading {
        lines: vec![format!("[JUMBF]  JUMDType  : {value}")],
    }
}

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn red_j1_a_wrong_name_list() {
    let row = row_of("jpeg-c2pa").expect("row");
    let got = reading("(c2pa)-0011-0010-800000aa00389b71");
    // Control: our names as the table has them.
    assert_eq!(judge(row, &strings(&["c2pa"]), &got), Ok(()));
    let err = judge(row, &strings(&["jumbf"]), &got).expect_err("J1 must fail");
    println!("{err}");
    assert!(err.contains("jpeg-c2pa") && err.contains("J1"), "{err}");
    let err = judge(row, &strings(&["c2pa", "c2pa"]), &got).expect_err("J1 must fail");
    assert!(err.contains("J1"), "{err}");
    let err = judge(row, &[], &got).expect_err("J1 must fail");
    assert!(err.contains("J1"), "{err}");
}

#[test]
fn red_j3_agreement_broken_in_both_directions() {
    // ExifTool says c2pa, ours says jumbf.
    let row = row_of("jpeg-c2pa").expect("row");
    let got = reading("(c2pa)-0011-0010-800000aa00389b71");
    let err = judge(row, &strings(&["jumbf"]), &got).expect_err("J3 must fail");
    println!("{err}");
    assert!(err.contains("jpeg-c2pa") && err.contains("J3"), "{err}");
    // ExifTool says json, ours says c2pa.
    let row = row_of("jpeg-other").expect("row");
    let got = reading("(json)-0011-0010-800000aa00389b71");
    assert_eq!(judge(row, &strings(&["jumbf"]), &got), Ok(()));
    let err = judge(row, &strings(&["c2pa"]), &got).expect_err("J3 must fail");
    println!("{err}");
    assert!(err.contains("jpeg-other") && err.contains("J3"), "{err}");
}

#[test]
fn red_j4_a_difference_row_where_ours_detects() {
    let row = row_of("jpeg-nested").expect("row");
    let got = reading("(c2pa)-0011-0010-800000aa00389b71");
    assert_eq!(judge(row, &strings(&["jumbf"]), &got), Ok(()));
    let err = judge(row, &strings(&["c2pa"]), &got).expect_err("J4 must fail");
    println!("{err}");
    assert!(err.contains("jpeg-nested") && err.contains("J4"), "{err}");
}

#[test]
fn the_class_of_a_reading() {
    assert_eq!(Reading { lines: vec![] }.class(), Class::None);
    assert_eq!(reading("(c2pa)-0011").class(), Class::C2pa);
    assert_eq!(reading("(json)-0011").class(), Class::Other);
    assert_eq!(
        reading("00000000-0000-0000-0000-000000000000").class(),
        Class::Other
    );
    // A warning line is not a type.
    let warn = Reading {
        lines: vec![
            "[ExifTool]      Warning                         : Truncated JUMD directory".into(),
        ],
    };
    assert_eq!(warn.class(), Class::None);
    // Only the first `JUMDType` counts.
    let two = Reading {
        lines: vec![
            "[JUMBF]  JUMDType  : (json)-0011".into(),
            "[JUMBF]  JUMDType  : (c2pa)-0011".into(),
        ],
    };
    assert_eq!(two.class(), Class::Other);
}

// ── SPEC-069: J5 for a HEIC, J6, J7 ─────────────────────────────────────────

/// A `JUMDType` line of class `c2pa`, as the record prints it.
const C2PA_LINE: &str =
    "[JUMBF]         JUMDType                        : (c2pa)-0011-0010-800000aa00389b71";

#[test]
fn red_j5_the_heic_container_warning() {
    // ExifTool's HEIC reader gave up on the file (`Truncated 'meta' data`, a
    // file cut at 200 bytes, measured at design): the box was never reached.
    red("heic-c2pa", "J5", |text| {
        edit(text, "heic-c2pa", |mut lines| {
            lines.push(
                "[ExifTool]      Warning                         : Truncated 'meta' data (missing 1 bytes)"
                    .to_string(),
            );
            lines
        })
    });
}

#[test]
fn red_j6_ours_names_a_region_on_an_unread_row() {
    let text = committed();
    let row = row_of("heic-purpose-merkle").expect("row");
    let got = section_reading(&text, "heic-purpose-merkle");
    // Control: no region.
    assert_eq!(judge(row, &[], &got), Ok(()));
    for name in ["jumbf", "c2pa"] {
        let err = judge(row, &strings(&[name]), &got).expect_err("J6 must fail");
        println!("{err}");
        assert!(
            err.lines()
                .any(|l| l.starts_with("heic-purpose-merkle: J6")),
            "{err}"
        );
    }
}

#[test]
fn red_j6_a_jumd_type_on_an_unread_row() {
    red("heic-purpose-merkle", "J6", |text| {
        edit(text, "heic-purpose-merkle", |mut lines| {
            lines.insert(0, C2PA_LINE.to_string());
            lines
        })
    });
}

#[test]
fn red_j6_a_jumbf_warning_on_an_unread_row() {
    red("heic-in-meta", "J6", |text| {
        edit(text, "heic-in-meta", |mut lines| {
            lines.push(
                "[ExifTool]      Warning                         : Truncated JPEG 2000 box"
                    .to_string(),
            );
            lines
        })
    });
}

#[test]
fn red_j6_the_control_does_not_read() {
    let text = committed();
    let good = c2pa_shapes::parse_record(&text).expect("parse");
    let bad_text = edit(&text, "heic-c2pa", |lines| {
        lines
            .into_iter()
            .filter(|l| !l.contains("JUMDType"))
            .collect()
    });
    assert_ne!(bad_text, text, "the edit changed nothing");
    let bad = c2pa_shapes::parse_record(&bad_text).expect("parse");
    let mut unread = 0;
    for row in &FIXTURES {
        let Relation::Unread { control } = row.relation else {
            continue;
        };
        unread += 1;
        assert_eq!(control, "heic-c2pa", "{}: the control", row.name);
        // Control: the committed record's control reads.
        assert_eq!(judge_control(row, &good), Ok(()), "{}", row.name);
        let err = judge_control(row, &bad).expect_err("J6's control must fail");
        println!("{err}");
        assert!(
            err.starts_with(&format!("{}: J6 control", row.name)),
            "{err}"
        );
    }
    assert_eq!(unread, 16, "the Unread rows");
    // The control row itself no longer reads as c2pa: J2.
    let row = row_of("heic-c2pa").expect("row");
    let err = judge(
        row,
        &strings(row.ours),
        &section_reading(&bad_text, "heic-c2pa"),
    )
    .expect_err("J2 must fail");
    println!("{err}");
    assert!(err.lines().any(|l| l.starts_with("heic-c2pa: J2")), "{err}");
}

#[test]
fn red_j7_exiftool_reads_an_ours_only_row() {
    red("heic-gap-before-jumb", "J7", |text| {
        edit(text, "heic-gap-before-jumb", |mut lines| {
            lines.insert(0, C2PA_LINE.to_string());
            lines
        })
    });
}

#[test]
fn red_j7_ours_names_nothing() {
    let text = committed();
    let row = row_of("heic-gap-before-jumb").expect("row");
    let got = section_reading(&text, "heic-gap-before-jumb");
    assert_eq!(judge(row, &strings(&["jumbf"]), &got), Ok(()));
    let err = judge(row, &[], &got).expect_err("J7 must fail");
    println!("{err}");
    assert!(
        err.lines()
            .any(|l| l.starts_with("heic-gap-before-jumb: J7")),
        "{err}"
    );
    assert!(
        err.lines()
            .any(|l| l.starts_with("heic-gap-before-jumb: J1")),
        "{err}"
    );
}

// ── AC3: nothing else changes ───────────────────────────────────────────────

/// Each C2PA fixture and the `json`-type fixture of the same container.
const PAIRS: [(&str, &str); 4] = [
    ("jpeg-c2pa", "jpeg-other"),
    ("jpeg-split", "jpeg-split-other"),
    ("png-c2pa", "png-other"),
    ("webp-c2pa", "webp-other"),
];

/// A C2PA fixture and its json-type twin have the same findings, the same
/// preview under every preset, and the same strip: the box goes only under
/// `Everything`, as a `Jumbf` removal. The twin is the control: its names are
/// `jumbf`, so the twin's behaviour is today's.
#[test]
fn nothing_else_changes() {
    for (c2pa, twin) in PAIRS {
        let (c_bytes, t_bytes) = (c2pa_shapes::fixture(c2pa), c2pa_shapes::fixture(twin));
        let (ca, ta) = (audit(&c_bytes), audit(&t_bytes));
        let cats = |a: &exif_core::audit::FileAudit<'_>| -> Vec<Category> {
            a.findings().iter().map(|f| f.category).collect()
        };
        assert_eq!(cats(&ca), cats(&ta), "{c2pa}: findings");
        assert!(!cats(&ca).is_empty() && cats(&ca).iter().all(|c| *c == Category::Jumbf));
        assert_eq!(ca.max_severity(), ta.max_severity(), "{c2pa}: severity");
        assert_eq!(ca.health(), ta.health(), "{c2pa}: health");
        for preset in StripPolicy::PRESETS {
            let name = preset.name();
            let (cp, tp) = (preview(&ca, preset), preview(&ta, preset));
            assert_eq!(
                cp.dispositions(),
                tp.dispositions(),
                "{c2pa} {name}: dispositions"
            );
            assert_eq!(cp.counts(), tp.counts(), "{c2pa} {name}: counts");
            assert_eq!(
                cp.residual_severity(),
                tp.residual_severity(),
                "{c2pa} {name}: residual"
            );
            assert_eq!(cp.reliable(), tp.reliable(), "{c2pa} {name}: reliable");

            let cs = exif_core::strip(&c_bytes, preset).expect("strip the C2PA fixture");
            let ts = exif_core::strip(&t_bytes, preset).expect("strip the twin");
            let shape = |s: &exif_core::write::Stripped| -> Vec<(RemovalKind, Category)> {
                s.removals().iter().map(|r| (r.kind, r.category)).collect()
            };
            assert_eq!(shape(&cs), shape(&ts), "{c2pa} {name}: removals");
            let jumbf: Vec<_> = cs
                .removals()
                .iter()
                .filter(|r| r.kind == RemovalKind::Jumbf)
                .collect();
            if preset == StripPolicy::Everything {
                assert!(!jumbf.is_empty(), "{c2pa} {name}: the box must go");
                assert!(
                    jumbf.iter().all(|r| r.category == Category::Jumbf),
                    "{c2pa} {name}: category"
                );
            } else {
                assert!(jumbf.is_empty(), "{c2pa} {name}: the box must stay");
            }
            let marker: &[u8] = b"c2pa.manifest";
            let kept = cs.bytes().windows(marker.len()).any(|w| w == marker);
            assert_eq!(
                kept,
                preset != StripPolicy::Everything,
                "{c2pa} {name}: the manifest's bytes"
            );
        }
    }
}

/// The fuzz harness re-derives the audit (its own copy of the rule, typed
/// again) and compares it with the library: every fixture, every container.
#[test]
fn the_audit_fuzz_harness_agrees_on_every_fixture() {
    for (name, bytes) in c2pa_shapes::fixtures() {
        audit_invariants::check(&bytes);
        println!("{name}: harness agrees");
    }
}

/// SPEC-069: the `heic_boxes` model computes the C2PA rule from the bytes and
/// is compared with the walker and the reader on every HEIC fixture: it finds
/// the same regions, at the same offsets, with the same bytes.
#[test]
fn the_heic_box_fuzz_model_agrees_on_every_heic_fixture() {
    let mut located = 0;
    for (name, bytes) in c2pa_shapes::fixtures() {
        if !name.starts_with("heic-") {
            continue;
        }
        heic_box_invariants::check(&bytes);
        assert!(
            heic_box_invariants::compare_with(&bytes, |_| {}, false),
            "{name}: the model and the walker disagree"
        );
        let m = exif_core::heic::metadata::read(&bytes).expect("reads");
        located += m
            .regions()
            .iter()
            .filter(|r| matches!(r, exif_core::heic::metadata::HeicRegion::Jumbf { .. }))
            .count();
        println!("{name}: the model agrees");
    }
    // 18 located boxes in all: 16 in the 15 rows ExifTool reads or warns on
    // (`heic-two-boxes` holds two), `heic-gap-before-jumb` (ours only) and
    // `heic-empty-jumbf` (an empty region, which has no finding).
    assert_eq!(located, 18, "located boxes over the HEIC fixtures");
}

/// SPEC-068: four of the fixtures are also `audit` fuzz seeds, byte for byte,
/// so the `audit` target starts from a C2PA store in each container and from
/// a split JPEG store. The inventory oracle covers the same four inputs.
/// SPEC-069 adds three HEIC seeds: the `heic_boxes` seeds `c2pa-manifest`,
/// `c2pa-other` and `c2pa-merkle`, and their `heic-` copies in `audit`.
#[test]
fn c2pa_audit_seeds_are_the_spec_059_fixtures() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds");
    // (directory, seed file, fixture it copies, the region names the audit gives it)
    let seeds: [(&str, &str, &str, &[&str]); 10] = [
        ("audit", "jpeg-c2pa", "jpeg-c2pa", &["c2pa"]),
        ("audit", "jpeg-c2pa-split", "jpeg-split", &["c2pa", "c2pa"]),
        ("audit", "png-c2pa", "png-c2pa", &["c2pa"]),
        ("audit", "webp-c2pa", "webp-c2pa", &["c2pa"]),
        ("heic_boxes", "c2pa-manifest", "heic-c2pa", &["c2pa"]),
        ("heic_boxes", "c2pa-other", "heic-other", &["jumbf"]),
        ("heic_boxes", "c2pa-merkle", "heic-purpose-merkle", &[]),
        ("audit", "heic-c2pa-manifest", "heic-c2pa", &["c2pa"]),
        ("audit", "heic-c2pa-other", "heic-other", &["jumbf"]),
        ("audit", "heic-c2pa-merkle", "heic-purpose-merkle", &[]),
    ];
    for (dir, seed, fixture, names) in seeds {
        let path = root.join(dir).join(seed);
        let got = std::fs::read(&path)
            .unwrap_or_else(|e| panic!("seed {} is missing: {e}", path.display()));
        assert_eq!(
            got,
            c2pa_shapes::fixture(fixture),
            "{dir}/{seed}: not byte-identical to fixture {fixture}"
        );
        let ours = c2pa_shapes::our_names(&got);
        assert_eq!(ours, names, "{dir}/{seed}: the audit's region names");
    }
}
