//! SPEC-070, DEC-026 amendment of 2026-12-19: a HEIC's top-level `udta`. Each
//! child ExifTool prints is counted (an `UnreadMetadataBox` issue, and one in
//! `unread_boxes()`); nothing in it is entered, decoded or located.
//!
//! Forty fixtures (`tests/support/heic_udta_shapes.rs`: rows A to AN) are read by
//! ExifTool (`-a -G1 -s -u -FLIR:all -EXIF:all -XMP:all -Composite:GPSLatitude
//! -Composite:GPSLongitude -Warning`) and by the reader. The judge checks U1 (the
//! `[FLIR]` names map to box types), U2 (the two lists, row by row), U3 (nothing
//! is decoded, and the command is not blind) and U4 (the warnings) against a
//! hand-typed table. The record
//! (`tests/oracle-fixtures/exiftool-heic-udta/records.txt`) is replayed by
//! default and re-recorded by `just oracle-record`; the live tests re-run
//! ExifTool and print `SKIP` without it (`DIAMOND_EXIF_REQUIRE_ORACLE=1` makes
//! that a failure). ExifTool is run, never read or linked. The `red_*` tests edit
//! the committed record's text (or ours) in memory and require the judge to fail
//! naming the check and the fixture.

#![allow(dead_code)]

#[path = "support/heic_udta_shapes.rs"]
mod heic_udta_shapes;
#[path = "support/tools.rs"]
mod tools;

// The HEIC box walker's independent model, which counts a top-level `udta`'s
// children again from the bytes (the test below uses `check`, `compare_with` and
// `counted`; the model's other entry points belong to `tests/fuzz_layout.rs`,
// hence the `dead_code` allowance at the top of this file).
include!("../fuzz/shared/heic_box_invariants.rs");

use std::sync::OnceLock;

use exif_core::audit::{audit, Category};
use exif_core::heic::Heic;
use exif_core::report::{status_of, FileResult};
use heic_udta_shapes::{build, fixture, judge, ours, row_of, Ours, Reading, Row, FIXTURES};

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
    let path = heic_udta_shapes::record_path();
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
        heic_udta_shapes::record_text(&version).unwrap_or_else(|e| panic!("{e}"))
    })
}

/// The ours a row's table gives, for a test of the judge alone.
fn row_ours(row: &Row) -> Ours {
    Ours {
        unread: row.ours.iter().map(|t| **t).collect(),
        offsets: Vec::new(),
        other: row.issue.iter().map(|s| (*s).to_string()).collect(),
        unread_boxes: row.ours.len(),
        regions: 0,
        blocks: 0,
    }
}

// ── AC2: live ───────────────────────────────────────────────────────────────

#[test]
fn heic_udta_oracle_live() {
    if !live_gate("heic_udta_oracle_live") {
        return;
    }
    let text = live_record();
    let sections = heic_udta_shapes::parse_record(text).expect("parse");
    assert_eq!(sections.len(), FIXTURES.len(), "the fixtures");
    for (row, (_, got)) in FIXTURES.iter().zip(&sections) {
        println!(
            "{} {}: ExifTool {:?}, ours {:?}",
            row.id,
            row.name,
            got.flir_names(),
            ours(&fixture(row.name)).unread.len()
        );
    }
    if let Err(e) = heic_udta_shapes::judge_record(text) {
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
fn a_non_heic_reads_as_an_error() {
    if !live_gate("a_non_heic_reads_as_an_error") {
        return;
    }
    let junk =
        tools::temp_file_with_ext("not_a_heic", "heic", b"not an image at all").expect("temp file");
    let result = heic_udta_shapes::read_file(&junk);
    let _ = std::fs::remove_file(&junk);
    let err = result.expect_err("a non-image must not read as an empty reading");
    println!("{err}");
    assert!(err.contains("not_a_heic"), "{err}");
}

// ── AC2: replay ─────────────────────────────────────────────────────────────

#[test]
fn heic_udta_records_replay() {
    let text = committed();
    let sections = heic_udta_shapes::parse_record(&text).expect("parse");
    let names: Vec<&str> = sections.iter().map(|(n, _)| n.as_str()).collect();
    let want: Vec<&str> = FIXTURES.iter().map(|r| r.name).collect();
    assert_eq!(names, want, "exactly one section per fixture");
    if let Err(e) = heic_udta_shapes::judge_record(&text) {
        panic!("{e}");
    }
}

// ── AC3: shown red, one test per check ──────────────────────────────────────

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
    heic_udta_shapes::parse_record(text)
        .expect("parse")
        .into_iter()
        .find(|(n, _)| n == fixture)
        .unwrap_or_else(|| panic!("no section {fixture}"))
        .1
}

/// The failure lines of `err` that name `fixture` and `check`.
fn names(err: &str, fixture: &str, check: &str) -> bool {
    err.lines()
        .any(|l| l.starts_with(&format!("{fixture}: {check}")))
}

/// The control, then the edit. The judge is handed the row's own ours, so what
/// is under test is the record and the check, not the library: the committed
/// section judges `Ok`; the edited one fails, and the failure names the fixture
/// and the check.
fn red(fixture: &str, check: &str, edited: impl FnOnce(&str) -> String) {
    let text = committed();
    let row = row_of(fixture).expect("row");
    let ours = row_ours(row);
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
        names(&err, fixture, check),
        "the failure must name {fixture} and {check}: {err}"
    );
}

#[test]
fn red_u1_an_unmappable_name() {
    // The spec's `Unknown_0x0001` is not unmappable under U1: `0`, `x00` (a NUL),
    // `0`, `1` are four bytes (see `the_name_of_a_type`). Five bytes are not.
    red("heic-udta-xyz", "U1", |text| {
        edit(text, "heic-udta-xyz", |lines| {
            lines
                .iter()
                .map(|l| l.replace("UserData_xyz", "Unknown_0x00001"))
                .collect()
        })
    });
}

#[test]
fn red_u2_agree_exiftool_side() {
    red("heic-udta-xyz", "U2", |text| {
        edit(text, "heic-udta-xyz", |lines| {
            lines
                .into_iter()
                .filter(|l| !l.starts_with("[FLIR]"))
                .collect()
        })
    });
}

#[test]
fn red_u2_agree_ours_side() {
    let text = committed();
    let row = row_of("heic-udta-mak-uuid-too").expect("row");
    let got = section_reading(&text, "heic-udta-mak-uuid-too");
    // Control: the row's own ours.
    assert_eq!(judge(row, &row_ours(row), &got), Ok(()));
    let mut moved = row_ours(row);
    moved.unread.push(*b"\xa9mak");
    let err = judge(row, &moved, &got).expect_err("U2 must fail");
    println!("{err}");
    assert!(names(&err, "heic-udta-mak-uuid-too", "U2"), "{err}");
}

/// A Difference row whose two sides have come to agree must fail on the
/// "closed" check itself. The row is AE with its ExifTool list typed equal to
/// its ours list, and the record edited to match: no "moved" check can fire,
/// so only the closed check is left to catch it (verify round 1, P4).
#[test]
fn red_u2_difference_closed() {
    let fixture = "heic-udta-empty-abcd-then-mak";
    let text = committed();
    let row = row_of(fixture).expect("row");
    let ours = row_ours(row);
    assert_eq!(
        judge(row, &ours, &section_reading(&text, fixture)),
        Ok(()),
        "{fixture}: the control (unedited section) must judge Ok"
    );
    let closed = Row {
        exiftool: row.ours,
        ..*row
    };
    let bad = edit(&text, fixture, |lines| {
        lines
            .into_iter()
            .filter(|l| !l.contains("Unknown_abcd"))
            .collect()
    });
    let err = judge(&closed, &ours, &section_reading(&bad, fixture))
        .expect_err("the judge accepted a closed difference");
    println!("{err}");
    assert!(
        err.lines()
            .any(|l| l.starts_with(&format!("{fixture}: U2 difference D1 closed"))),
        "the failure must be the closed check: {err}"
    );
    assert!(
        !err.contains("moved"),
        "only the closed check may fire: {err}"
    );
}

#[test]
fn red_u3_decoded_on_a_counted_row() {
    red("heic-udta-rmkn", "U3", |text| {
        edit(text, "heic-udta-rmkn", |mut lines| {
            lines.push("[IFD0]          Make                            : X".to_string());
            lines
        })
    });
}

#[test]
fn red_u3_blind_control() {
    red("heic-udta-control-moov-rmkn", "U3", |text| {
        edit(text, "heic-udta-control-moov-rmkn", |lines| {
            lines
                .into_iter()
                .filter(|l| l.starts_with("[ExifTool]"))
                .collect()
        })
    });
}

#[test]
fn red_u4_warning_dropped() {
    red("heic-udta-overrun", "U4", |text| {
        edit(text, "heic-udta-overrun", |lines| {
            lines
                .into_iter()
                .filter(|l| !l.contains("Warning"))
                .collect()
        })
    });
}

#[test]
fn red_u4_warning_added() {
    red("heic-udta-xyz", "U4", |text| {
        edit(text, "heic-udta-xyz", |mut lines| {
            lines.push(
                "[ExifTool]      Warning                         : Truncated 'udta' data (missing 1 bytes)"
                    .to_string(),
            );
            lines
        })
    });
}

#[test]
fn the_name_of_a_type() {
    use heic_udta_shapes::type_of_name;
    assert_eq!(type_of_name("UserData_xyz"), Some(*b"\xa9xyz"));
    assert_eq!(type_of_name("Unknown_x40xyz"), Some(*b"@xyz"));
    assert_eq!(type_of_name("Unknown_abcd"), Some(*b"abcd"));
    assert_eq!(type_of_name("Unknown_RMKN"), Some(*b"RMKN"));
    // Not four bytes, or not a name of the table.
    assert_eq!(type_of_name("Unknown_0x00001"), None);
    // `0`, `x00`, `0`, `1`: four bytes, so this one maps.
    assert_eq!(type_of_name("Unknown_0x0001"), Some([b'0', 0, b'0', b'1']));
    assert_eq!(type_of_name("UserData_xy"), None);
    assert_eq!(type_of_name("Unknown_abc"), None);
    assert_eq!(type_of_name("Make"), None);
}

// ── AC1: the reader ─────────────────────────────────────────────────────────

#[test]
fn top_level_udta_children_are_counted_at_their_offsets() {
    // The base file: no issue, nothing counted, nothing located.
    let base = ours(heic_udta_shapes::SIPS_BARE);
    assert_eq!(base.unread_boxes, 0);
    assert!(base.unread.is_empty() && base.other.is_empty(), "{base:?}");
    for row in &FIXTURES {
        let built = build(row.name);
        let o = ours(&built.bytes);
        let want: Vec<[u8; 4]> = row.ours.iter().map(|t| **t).collect();
        assert_eq!(o.unread, want, "{} {}: the counted types", row.id, row.name);
        assert_eq!(
            built.offsets.len(),
            want.len(),
            "{}: the builder's offsets",
            row.name
        );
        assert_eq!(
            o.offsets, built.offsets,
            "{} {}: the input offsets",
            row.id, row.name
        );
        assert_eq!(o.unread_boxes, want.len(), "{}: unread_boxes()", row.name);
        let other: Vec<String> = row.issue.iter().map(|s| (*s).to_string()).collect();
        assert_eq!(o.other, other, "{}: the other issues", row.name);
        // Nothing in a top-level `udta` is located: not an `XMP_`, not an
        // `RMKN`, `SIGM` or `MVTG` (K, L, M). A control's `moov/udta` is read
        // by SPEC-067's rule, and locates its one block or packet.
        let (blocks, regions) = match row.name {
            "heic-udta-control-moov-rmkn" => (base.blocks + 1, base.regions),
            "heic-udta-control-moov-xmp" => (base.blocks, base.regions + 1),
            _ => (base.blocks, base.regions),
        };
        assert_eq!(
            (o.blocks, o.regions),
            (blocks, regions),
            "{}: located blocks and regions",
            row.name
        );
    }
}

#[test]
fn a_counted_child_is_in_the_box_list_under_its_udta() {
    let built = build("heic-udta-xyz");
    let h = Heic::parse(&built.bytes).expect("parses");
    let udta = h
        .boxes()
        .iter()
        .position(|b| b.box_type() == *b"udta")
        .expect("the udta is recorded");
    let child = h
        .boxes()
        .iter()
        .find(|b| b.box_type() == *b"\xa9xyz")
        .expect("the child is recorded");
    assert_eq!(h.boxes()[udta].depth(), 0);
    assert_eq!(h.boxes()[udta].offset(), heic_udta_shapes::SIPS_BARE.len());
    assert_eq!(child.depth(), 1);
    assert_eq!(child.offset(), built.offsets[0]);
    assert_eq!(child.parent(), Some(udta));
}

#[test]
fn a_bad_child_ends_the_udta_and_the_walk_goes_on() {
    // Z (a child of size 4) and AA (a child past the `udta`): the `udta` ends
    // there. A `free` box after the `udta` is still recorded at the top level.
    for name in ["heic-udta-bad-size", "heic-udta-overrun"] {
        let mut bytes = fixture(name);
        let free_at = bytes.len();
        bytes.extend_from_slice(&heic_udta_shapes::bx(b"free", b"after"));
        let h = Heic::parse(&bytes).expect("parses");
        assert!(
            h.boxes()
                .iter()
                .any(|b| b.depth() == 0 && b.box_type() == *b"free" && b.offset() == free_at),
            "{name}: the box after the udta is recorded"
        );
        let row = row_of(name).expect("row");
        let o = ours(&bytes);
        let other: Vec<String> = row.issue.iter().map(|s| (*s).to_string()).collect();
        assert_eq!(o.other, other, "{name}: the one issue");
        let want: Vec<[u8; 4]> = row.ours.iter().map(|t| **t).collect();
        assert_eq!(o.unread, want, "{name}: the counted children");
    }
    // AC: a `udta` past the end of the file is a top-level `Truncated`, as any
    // top-level box, and the box list ends with the boxes before it.
    let bytes = fixture("heic-udta-past-eof");
    let h = Heic::parse(&bytes).expect("parses");
    assert!(h
        .boxes()
        .iter()
        .all(|b| b.box_type() != *b"udta" && b.box_type() != *b"\xa9mak"));
    assert_eq!(h.boxes().last().map(|b| b.box_type()), Some(*b"mdat"));
}

// ── AC4: the audit ──────────────────────────────────────────────────────────

/// The categories of the findings, in order.
fn categories(bytes: &[u8]) -> Vec<Category> {
    audit(bytes).findings().iter().map(|f| f.category).collect()
}

/// The audit's status name, `failed_blocks` and `clean`.
fn status(bytes: &[u8]) -> (&'static str, usize, bool) {
    let a = audit(bytes);
    let (failed, clean) = (a.health().failed_blocks, a.health().clean);
    let name = status_of(&FileResult::Audited(a)).name();
    (name, failed, clean)
}

#[test]
fn top_level_udta_audit_findings() {
    // A: one `gps` finding on the `©xyz` box.
    let bytes = fixture("heic-udta-xyz");
    let a = audit(&bytes);
    let h = Heic::parse(&bytes).expect("parses");
    assert_eq!(a.findings().len(), 1);
    let f = a.findings().first().expect("a finding");
    assert_eq!(f.category, Category::Gps);
    let at = f.at.origin().segment.expect("a segment");
    assert_eq!(h.boxes().get(at).map(|b| b.box_type()), Some(*b"\xa9xyz"));
    assert_eq!(
        h.boxes().get(at).map(|b| b.offset()),
        Some(build("heic-udta-xyz").offsets[0])
    );
    assert_eq!(status(&bytes), ("unreadable", 1, false));

    // V: a camera model and a software finding, two failed blocks.
    let bytes = fixture("heic-udta-mak-uuid-too");
    assert_eq!(
        categories(&bytes),
        [Category::CameraModel, Category::Software]
    );
    assert_eq!(status(&bytes), ("unreadable", 2, false));

    // S, P and Q: nothing counted, nothing found, a clean file.
    for name in [
        "heic-udta-empty",
        "heic-udta-uuid-xmp",
        "heic-udta-uuid-c2pa",
    ] {
        let bytes = fixture(name);
        assert_eq!(categories(&bytes), [], "{name}");
        assert_eq!(status(&bytes), ("ok", 0, true), "{name}");
    }

    // H, K and I: each one `other_segment` finding (no `Xmp` finding for an
    // `XMP_` here: ExifTool decodes no XMP tag from it).
    for name in ["heic-udta-xmp", "heic-udta-rmkn", "heic-udta-meta"] {
        let bytes = fixture(name);
        assert_eq!(categories(&bytes), [Category::OtherSegment], "{name}");
        assert_eq!(status(&bytes), ("unreadable", 1, false), "{name}");
    }
}

// ── AC5: the fuzz model ─────────────────────────────────────────────────────

/// The `heic_boxes` model computes rule 2 from the bytes (a top-level `udta` is
/// entered, each child is counted unless it is a `uuid` or empty) and is
/// compared with the walker and the reader on every fixture, as the audit
/// harness is for the C2PA fixtures.
#[test]
fn the_heic_box_fuzz_model_agrees_on_every_udta_fixture() {
    for row in &FIXTURES {
        let built = build(row.name);
        heic_box_invariants::check(&built.bytes);
        assert!(
            heic_box_invariants::compare_with(&built.bytes, |_| {}, false),
            "{}: the model and the walker disagree",
            row.name
        );
        let want: Vec<([u8; 4], usize)> = row
            .ours
            .iter()
            .map(|t| **t)
            .zip(built.offsets.iter().copied())
            .collect();
        assert_eq!(
            heic_box_invariants::counted(&built.bytes),
            want,
            "{} {}: what the model counts",
            row.id,
            row.name
        );
        println!("{}: the model agrees", row.name);
    }
}

// ── AC6: the seeds ──────────────────────────────────────────────────────────

/// Two fixtures are `heic_boxes` seeds, byte for byte, and `audit` seeds with the
/// `heic-` prefix.
#[test]
fn the_udta_seeds_are_fixtures_a_and_v() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds");
    assert_eq!(
        heic_udta_shapes::HEIC_SEEDS,
        [
            ("udta-xyz", "heic-udta-xyz"),
            ("udta-mak-uuid-too", "heic-udta-mak-uuid-too")
        ]
    );
    for (seed, fixture_name) in heic_udta_shapes::HEIC_SEEDS {
        for path in [
            root.join("heic_boxes").join(seed),
            root.join("audit").join(format!("heic-{seed}")),
        ] {
            let got = std::fs::read(&path)
                .unwrap_or_else(|e| panic!("seed {} is missing: {e}", path.display()));
            assert_eq!(
                got,
                fixture(fixture_name),
                "{}: not byte-identical to fixture {fixture_name}",
                path.display()
            );
        }
    }
}
