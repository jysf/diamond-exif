//! SPEC-061, DEC-026: HEIC metadata regions judged against ExifTool.
//!
//! The fixtures of the measured table (rows P to C, the cases DEC-026 is silent
//! on, and the V rows of the SPEC-061 verify) and the two real files
//! (`tests/support/heic_item_shapes.rs`) are read by ExifTool
//! (`-a -G1 -s -IFD0:Artist -XMP-dc:Creator -ICC_Profile:ProfileDescription
//! -ICC_Profile2:ProfileDescription -GPSLatitude -Warning`) and by the library
//! (`read_with`). The judge (`tests/support/heic_item_judge.rs`) checks J1
//! (our reading and issues), J2 (ExifTool's reading), J3 (agreement, or each
//! recorded difference in its stated direction) and J4 (the warnings) against
//! a hand-typed table. The record
//! (`tests/oracle-fixtures/exiftool-heic-items/records.txt`) is replayed by
//! default and re-recorded by `just oracle-record`; the live tests re-run
//! ExifTool and print `SKIP` without it (`DIAMOND_EXIF_REQUIRE_ORACLE=1` makes
//! that a failure). ExifTool is run, never read or linked. The `red_*` tests
//! edit the committed record's text in memory and require the judge to fail
//! naming the check.

#[path = "support/heic_item_judge.rs"]
mod heic_item_judge;
#[path = "support/heic_item_shapes.rs"]
mod heic_item_shapes;
#[path = "support/heic_shapes.rs"]
mod heic_shapes;
#[path = "support/tools.rs"]
mod tools;

use std::sync::OnceLock;

use heic_item_judge::{judge, judge_record, ours_reading, parse_record, record_path, Reading};
use heic_item_shapes::{rows, Row};

const REQUIRE_VAR: &str = "DIAMOND_EXIF_REQUIRE_ORACLE";

fn all_rows() -> &'static Vec<Row> {
    static ROWS: OnceLock<Vec<Row>> = OnceLock::new();
    ROWS.get_or_init(rows)
}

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
    let path = record_path();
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
        heic_item_judge::record_text(&version, all_rows()).unwrap_or_else(|e| panic!("{e}"))
    })
}

// ── live ────────────────────────────────────────────────────────────────────

#[test]
fn heic_items_oracle_live() {
    if !live_gate("heic_items_oracle_live") {
        return;
    }
    let text = live_record();
    let sections = parse_record(text).expect("parse");
    assert_eq!(sections.len(), all_rows().len(), "the fixtures");
    for (row, (_, got)) in all_rows().iter().zip(&sections) {
        let (ours, _) = ours_reading(row.bytes());
        println!(
            "{}: ours {:?}, ExifTool artists {:?} creators {:?} icc {:?}",
            row.name,
            (&ours.artists, &ours.creators, &ours.icc),
            got.artists(),
            got.creators(),
            got.icc()
        );
    }
    if let Err(e) = judge_record(text, all_rows()) {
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
    let junk = tools::temp_file_with_ext("not_an_image", "heic", b"not an image at all")
        .expect("temp file");
    let result = heic_item_judge::read_file(&junk, false);
    let _ = std::fs::remove_file(&junk);
    let err = result.expect_err("a non-image must not read as an empty reading");
    println!("{err}");
    assert!(err.contains("not_an_image"), "{err}");
}

// ── replay ──────────────────────────────────────────────────────────────────

#[test]
fn heic_items_records_replay() {
    let text = committed();
    let sections = parse_record(&text).expect("parse");
    let names: Vec<&str> = sections.iter().map(|(n, _)| n.as_str()).collect();
    let want: Vec<&str> = all_rows().iter().map(|r| r.name).collect();
    assert_eq!(names, want, "sections");
    if let Err(e) = judge_record(&text, all_rows()) {
        panic!("{e}");
    }
}

// ── shown red, one test per check ───────────────────────────────────────────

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

/// The reading of one fixture's section of a record text.
fn section_reading(text: &str, fixture: &str) -> Reading {
    parse_record(text)
        .expect("parse")
        .into_iter()
        .find(|(n, _)| n == fixture)
        .unwrap_or_else(|| panic!("no section {fixture}"))
        .1
}

fn row_of(name: &str) -> &'static Row {
    all_rows()
        .iter()
        .find(|r| r.name == name)
        .unwrap_or_else(|| panic!("no row {name}"))
}

/// The control, then the edit. The judge is handed the row's own reading and
/// issues, so what is under test is the record and the check, not the library:
/// the committed section judges `Ok`; the edited one fails, and the failure
/// names the fixture and the check.
fn red(fixture: &str, check: &str, edited: impl FnOnce(&str) -> String) {
    let text = committed();
    let row = row_of(fixture);
    let issues: Vec<String> = row
        .exp
        .issues
        .iter()
        .map(|i| i.variant().to_string())
        .collect();
    assert_eq!(
        judge(row, &row.ours, &issues, &section_reading(&text, fixture)),
        Ok(()),
        "{fixture}: the control (unedited section) must judge Ok"
    );
    let bad = edited(&text);
    assert_ne!(bad, text, "the edit changed nothing");
    let err = judge(row, &row.ours, &issues, &section_reading(&bad, fixture))
        .expect_err("the judge accepted the edited section");
    println!("{err}");
    assert!(
        err.lines()
            .any(|l| l.starts_with(&format!("{fixture}: {check}"))),
        "the failure must name {fixture} and {check}: {err}"
    );
}

#[test]
fn red_j2_j3_an_artist_dropped_from_a_read_row() {
    // J2: ExifTool's reading no longer has the Artist the row says it reads.
    red("p1", "J2", |text| {
        edit(text, "p1", |lines| {
            lines
                .into_iter()
                .filter(|l| !l.contains("Artist"))
                .collect()
        })
    });
    // J3: and ours reads it, so the two no longer agree.
    red("p1", "J3", |text| {
        edit(text, "p1", |lines| {
            lines
                .into_iter()
                .filter(|l| !l.contains("Artist"))
                .collect()
        })
    });
}

#[test]
fn red_j3_a_creator_added_to_an_x2_row() {
    red("x2-upper", "J3", |text| {
        edit(text, "x2-upper", |mut lines| {
            lines.push("[XMP-dc]        Creator                         : Tester".to_string());
            lines
        })
    });
}

#[test]
fn red_j4_a_warning_deleted() {
    red("p5-ii", "J4", |text| {
        edit(text, "p5-ii", |lines| {
            lines
                .into_iter()
                .filter(|l| !l.contains("Warning"))
                .collect()
        })
    });
}

#[test]
fn red_j3_a_recorded_difference_flipped_to_agree() {
    // S10: ExifTool reads no Artist from a TIFF held in an XMP-and-Exif item;
    // we do (difference 1). Record the Artist and the rows agree, so the
    // difference row must fail.
    red("s10-exif-first", "J3", |text| {
        edit(text, "s10-exif-first", |mut lines| {
            lines.push("[IFD0]          Artist                          : Tester".to_string());
            lines
        })
    });
    // X5: ExifTool inflates the XMP and reads the creator; we only locate it
    // (difference 2). Take the creator away and the difference is gone.
    red("x5", "J3", |text| {
        edit(text, "x5", |lines| {
            lines
                .into_iter()
                .filter(|l| !l.contains("Creator"))
                .collect()
        })
    });
}

#[test]
fn red_j4_a_warning_the_row_does_not_name() {
    red("p1", "J4", |text| {
        edit(text, "p1", |mut lines| {
            lines.push(
                "[ExifTool]      Warning                         : Something unexpected"
                    .to_string(),
            );
            lines
        })
    });
}

#[test]
fn red_j1_our_reading_differs_from_the_row() {
    let text = committed();
    let row = row_of("p1");
    let issues: Vec<String> = Vec::new();
    let got = section_reading(&text, "p1");
    assert_eq!(judge(row, &row.ours, &issues, &got), Ok(()));
    let mut ours = row.ours.clone();
    ours.artists.clear();
    let err = judge(row, &ours, &issues, &got).expect_err("J1 must fail");
    println!("{err}");
    assert!(err.contains("p1: J1"), "{err}");
    let err = judge(row, &row.ours, &["ExtraExif".to_string()], &got).expect_err("J1 must fail");
    assert!(err.contains("p1: J1 our issues"), "{err}");
}

/// The control, then the edit, for a difference that reads less (9 or 10):
/// the row's own reading and issues judge `Ok`; the same with its named issue
/// deleted from the issues fails J3 naming the difference.
fn red_reads_less(fixture: &str, n: u8, issue: &str) {
    let text = committed();
    let row = row_of(fixture);
    let issues: Vec<String> = row
        .exp
        .issues
        .iter()
        .map(|i| i.variant().to_string())
        .collect();
    let got = section_reading(&text, fixture);
    assert!(issues.iter().any(|i| i == issue), "{fixture} names {issue}");
    assert_eq!(
        judge(row, &row.ours, &issues, &got),
        Ok(()),
        "{fixture}: the control (the issue present) must judge Ok"
    );
    let bare: Vec<String> = issues.iter().filter(|i| *i != issue).cloned().collect();
    let err = judge(row, &row.ours, &bare, &got).expect_err("J3 must fail without the issue");
    println!("{err}");
    assert!(
        err.lines()
            .any(|l| l.starts_with(&format!("{fixture}: J3 difference {n}"))),
        "the failure must name {fixture} and difference {n}: {err}"
    );
}

#[test]
fn red_j3_difference_9_reads_less_without_its_issue() {
    red_reads_less("v5-17-valid-gps-last", 9, "TooManyExifBlocks");
}

#[test]
fn red_j3_difference_10_reads_less_without_its_issue() {
    red_reads_less("v6-xmp-decoy-then-split-exif", 10, "ItemTooLarge");
    red_reads_less("v7-exif-extent-twice", 10, "ItemTooLarge");
    red_reads_less("v7-xmp-extent-twice", 10, "ItemTooLarge");
}

/// PV2-2: a difference that reads less needs `unread_items()` above 0, and the
/// issue list cannot stand in for it. Control first (the row's own reading
/// judges `Ok`); then the same reading with the count forced to 0 fails J3
/// naming the difference, even though the named issue is present.
fn red_reads_less_without_the_count(fixture: &str, n: u8) {
    let text = committed();
    let row = row_of(fixture);
    let issues: Vec<String> = row
        .exp
        .issues
        .iter()
        .map(|i| i.variant().to_string())
        .collect();
    let got = section_reading(&text, fixture);
    assert!(row.ours.unread > 0, "{fixture} counts an unread item");
    assert_eq!(
        judge(row, &row.ours, &issues, &got),
        Ok(()),
        "{fixture}: the control (the count set) must judge Ok"
    );
    let mut ours = row.ours.clone();
    ours.unread = 0;
    let err = judge(row, &ours, &issues, &got).expect_err("J3 must fail with unread_items() 0");
    println!("{err}");
    assert!(
        err.lines()
            .any(|l| l.starts_with(&format!("{fixture}: J3 difference {n}"))),
        "the failure must name {fixture} and difference {n}: {err}"
    );
}

#[test]
fn red_j3_reads_less_with_a_zero_unread_count() {
    red_reads_less_without_the_count("v5-17-valid-gps-last", 9);
    red_reads_less_without_the_count("v8-issue-cap-hides-the-flag", 9);
    red_reads_less_without_the_count("v6-xmp-decoy-then-split-exif", 10);
    red_reads_less_without_the_count("v7-exif-extent-twice", 10);
    red_reads_less_without_the_count("v7-xmp-extent-twice", 10);
}

#[test]
fn red_j3_a_full_issue_list_excuses_the_issue_but_not_the_count() {
    // V8: the list ends in `TooManyIssues` and holds no `TooManyExifBlocks`,
    // and the row still judges Ok (the control in the helper above). The
    // same list on a row whose list is not full would fail: V5 with the
    // named issue removed and no `TooManyIssues` is the existing red test.
    let text = committed();
    let row = row_of("v8-issue-cap-hides-the-flag");
    let issues: Vec<String> = row
        .exp
        .issues
        .iter()
        .map(|i| i.variant().to_string())
        .collect();
    assert_eq!(issues.last().map(String::as_str), Some("TooManyIssues"));
    assert!(!issues.iter().any(|i| i == "TooManyExifBlocks"));
    let got = section_reading(&text, row.name);
    assert_eq!(judge(row, &row.ours, &issues, &got), Ok(()), "control");
    // Without the terminal `TooManyIssues` the list is not full, and the
    // missing named issue fails J3.
    let open: Vec<String> = issues[..issues.len() - 1].to_vec();
    let err = judge(row, &row.ours, &open, &got).expect_err("J3 must fail on an open list");
    println!("{err}");
    assert!(
        err.lines()
            .any(|l| l.starts_with("v8-issue-cap-hides-the-flag: J3 difference 9")),
        "{err}"
    );
}

#[test]
fn red_j3_no_other_difference_may_read_less() {
    // The control: the row judges Ok as difference 9. As difference 7 (a
    // difference that reads more) the same reading must fail.
    let text = committed();
    let mut row = row_of("v5-17-valid-gps-last").clone();
    let issues: Vec<String> = row
        .exp
        .issues
        .iter()
        .map(|i| i.variant().to_string())
        .collect();
    let got = section_reading(&text, row.name);
    assert_eq!(judge(&row, &row.ours, &issues, &got), Ok(()), "control");
    row.rel = heic_item_shapes::Rel::OursReadsLess(7);
    let err = judge(&row, &row.ours, &issues, &got).expect_err("difference 7 may not read less");
    println!("{err}");
    assert!(
        err.lines()
            .any(|l| l.starts_with("v5-17-valid-gps-last: J3 difference 7")),
        "{err}"
    );
    // And a row that agrees must still agree: a reading short of ExifTool's
    // on an `Agree` row fails J3 (here, one Artist dropped from ours).
    let row = row_of("v4-16-junk-then-gps");
    let issues: Vec<String> = row
        .exp
        .issues
        .iter()
        .map(|i| i.variant().to_string())
        .collect();
    let got = section_reading(&text, "v4-16-junk-then-gps");
    assert_eq!(judge(row, &row.ours, &issues, &got), Ok(()), "control");
    let mut ours = row.ours.clone();
    ours.artists.clear();
    let err = judge(row, &ours, &issues, &got).expect_err("an Agree row must not read less");
    assert!(err.contains("v4-16-junk-then-gps: J3 agree"), "{err}");
}

/// SPEC-064 verify, P1: ExifTool takes the base of a nonstandard size as 0, so
/// on a file with absolute extent offsets beside a non-zero base it reads the
/// item. A reading that decodes the base misses it. B7 and B8 are `Agree` rows:
/// both tools read Artist. The control is the committed section judged against
/// the row's own reading (`Ok`); the same section judged against what a decoded
/// base reads (no block, the extent out of range) fails J3 agree. The real
/// walker is held to the row by `iloc_size_rows_fi1_to_fl1` in
/// `heic_metadata.rs`.
#[test]
fn red_j3_a_decoded_nonstandard_base_misses_b7_and_b8() {
    let text = committed();
    for fixture in ["f-b7-base-2-absolute", "f-b8-base-12-overflow-absolute"] {
        let row = row_of(fixture);
        assert_eq!(row.rel, heic_item_shapes::Rel::Agree, "{fixture}");
        let issues: Vec<String> = row
            .exp
            .issues
            .iter()
            .map(|i| i.variant().to_string())
            .collect();
        let got = section_reading(&text, fixture);
        assert_eq!(
            got.artists(),
            ["Tester"],
            "{fixture}: ExifTool reads Artist"
        );
        assert_eq!(
            judge(row, &row.ours, &issues, &got),
            Ok(()),
            "{fixture}: the control (the base read as 0) must judge Ok"
        );
        // A decoded base: the extent is out of range, nothing is read.
        let mut decoded = row.ours.clone();
        decoded.artists.clear();
        let mut with_range = issues.clone();
        with_range.push("ExtentOutOfRange".to_string());
        let err = judge(row, &decoded, &with_range, &got)
            .expect_err("a reading that decodes the base must fail");
        println!("{err}");
        assert!(
            err.lines()
                .any(|l| l.starts_with(&format!("{fixture}: J3 agree"))),
            "the failure must name {fixture} and J3 agree: {err}"
        );
    }
    // The library reads Artist on both, with the one nonstandard-size issue.
    for fixture in ["f-b7-base-2-absolute", "f-b8-base-12-overflow-absolute"] {
        let (ours, issues) = ours_reading(row_of(fixture).bytes());
        assert_eq!(ours.artists, ["Tester"], "{fixture}");
        assert_eq!(issues, ["NonstandardIlocFieldSize"], "{fixture}");
    }
    // B2 to B4 agree too: the wrong place is read by both, no Artist.
    for fixture in [
        "f-b2-base-2-nonzero",
        "f-b3-base-1-nonzero",
        "f-b4-base-12-fits",
    ] {
        assert_eq!(
            row_of(fixture).rel,
            heic_item_shapes::Rel::Agree,
            "{fixture}"
        );
        assert!(row_of(fixture).ours.artists.is_empty(), "{fixture}");
    }
}

// ── P2: Perl's "uninitialized value" stderr only where a row declares it ────

#[test]
fn stderr_uninitialized_value_is_tolerated_only_when_declared() {
    let uninit = "Use of uninitialized value $x in addition (+) at exiftool line 1.\n";
    // Control: a declaring row tolerates them.
    assert!(!heic_item_judge::stray_stderr(uninit, true));
    // A row that does not declare them fails on that line.
    assert!(heic_item_judge::stray_stderr(uninit, false));
    // Any other stderr text fails on every row, and silence passes on every row.
    for declared in [false, true] {
        assert!(heic_item_judge::stray_stderr("Error: boom\n", declared));
        assert!(heic_item_judge::stray_stderr(
            &format!("{uninit}Error: boom\n"),
            declared
        ));
        assert!(!heic_item_judge::stray_stderr("", declared));
    }
}

#[test]
fn only_the_offset_size_row_declares_uninitialized_stderr() {
    let declared: Vec<&str> = all_rows()
        .iter()
        .filter(|r| r.uninit_stderr)
        .map(|r| r.name)
        .collect();
    assert_eq!(declared, ["f-o1-offset-2"]);
}

#[test]
fn a_row_without_the_flag_fails_on_the_uninitialized_value_line() {
    if !live_gate("a_row_without_the_flag_fails_on_the_uninitialized_value_line") {
        return;
    }
    let row = row_of("f-o1-offset-2");
    assert!(row.uninit_stderr);
    // Control: with the declaration the file reads.
    let path = tools::temp_file_with_ext("o1_control", "heic", row.bytes()).expect("temp file");
    let control = heic_item_judge::read_file(&path, true);
    let _ = std::fs::remove_file(&path);
    control.expect("the declaring row must read");
    // Without it the same file fails on the stderr line.
    let path = tools::temp_file_with_ext("o1_undeclared", "heic", row.bytes()).expect("temp file");
    let result = heic_item_judge::read_file(&path, false);
    let _ = std::fs::remove_file(&path);
    let err = result.expect_err("an undeclared uninitialized-value line must fail");
    println!("{err}");
    assert!(err.contains("Use of uninitialized value"), "{err}");
}

#[test]
fn the_record_path_passes_each_rows_own_uninitialized_flag() {
    if !live_gate("the_record_path_passes_each_rows_own_uninitialized_flag") {
        return;
    }
    let version = tools::exiftool_version().expect("exiftool -ver");
    let declaring = row_of("f-o1-offset-2").clone();
    assert!(declaring.uninit_stderr);
    // Control: the declaring row records.
    heic_item_judge::record_text(&version, std::slice::from_ref(&declaring))
        .expect("the declaring row must record");
    // The same row without the declaration fails on the stderr line, through
    // the record path (not read_file directly).
    let mut undeclared = declaring;
    undeclared.uninit_stderr = false;
    let err = heic_item_judge::record_text(&version, &[undeclared])
        .expect_err("an undeclared uninitialized-value line must fail the record");
    println!("{err}");
    assert!(err.contains("Use of uninitialized value"), "{err}");
}
