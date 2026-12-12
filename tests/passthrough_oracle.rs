//! SPEC-058, DEC-009, DEC-021 clause 4, DEC-022, DEC-023: what each preset does
//! to an ICC profile and an IPTC block in JPEG, TIFF, PNG and WebP, judged by
//! ExifTool.
//!
//! Four fixtures (`tests/support/passthrough_shapes.rs`) carry one ICC profile,
//! IPTC and GPS. Each is stripped under the five presets and read twice by
//! ExifTool (`-a -G1 -s -n -u -t` of four selectors, and `-b -ICC_Profile` for
//! the profile's bytes). The judge applies the rules R1 to R6 against a
//! hand-typed expectation table. The records
//! (`tests/oracle-fixtures/exiftool-passthrough/`) are replayed by default and
//! re-recorded by `just oracle-record`; the live tests re-run ExifTool and print
//! `SKIP` without it (`DIAMOND_EXIF_REQUIRE_ORACLE=1` makes that a failure).
//! ExifTool is run, never read or linked. The `red_*` tests edit a committed
//! record's text in memory and require the judge to fail naming the rule.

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
#[path = "support/tools.rs"]
mod tools;

use std::sync::OnceLock;

use exif_core::audit::Category;
use exif_core::policy::StripPolicy;
use passthrough_shapes::{judge_record, CONTAINERS};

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

fn committed(container: &str) -> String {
    let path = passthrough_shapes::record_path(container);
    std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "cannot read {}: {e} (run `just oracle-record`)",
            path.display()
        )
    })
}

/// Fresh records of the four fixtures, made once per process (one thread per
/// container).
fn live_records() -> &'static Vec<(&'static str, String)> {
    static LIVE: OnceLock<Vec<(&'static str, String)>> = OnceLock::new();
    LIVE.get_or_init(|| {
        let version = tools::exiftool_version().expect("exiftool -ver");
        std::thread::scope(|scope| {
            let handles: Vec<_> = passthrough_shapes::fixtures()
                .into_iter()
                .map(|(name, bytes)| {
                    let version = version.clone();
                    scope.spawn(move || {
                        let text = passthrough_shapes::record_text(name, &bytes, &version)
                            .unwrap_or_else(|e| panic!("{name}: {e}"));
                        (name, text)
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().expect("thread"))
                .collect()
        })
    })
}

// ── AC1, AC2, AC3: live ─────────────────────────────────────────────────────

#[test]
fn fixtures_read_as_intended() {
    if !live_gate("fixtures_read_as_intended") {
        return;
    }
    let mut bad = Vec::new();
    for (container, text) in live_records() {
        let sections = passthrough_shapes::parse_record(text).expect("parse");
        let (_, source) = sections
            .iter()
            .find(|(n, _)| n == "source")
            .expect("source");
        println!(
            "{container} source: {}\n  icc: {} bytes",
            source.lines.join(" | "),
            source.icc.len()
        );
        if let Err(e) = passthrough_shapes::check_source(container, source) {
            bad.push(e);
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn passthrough_grid_live() {
    if !live_gate("passthrough_grid_live") {
        return;
    }
    let mut outputs = 0;
    let mut bad = Vec::new();
    for (container, text) in live_records() {
        outputs += StripPolicy::PRESETS.len();
        if let Err(e) = judge_record(container, text) {
            bad.push(e);
        }
    }
    assert_eq!(outputs, 20, "four containers, five presets");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    println!("judged {outputs} live outputs");
}

#[test]
fn committed_records_match_live() {
    if !live_gate("committed_records_match_live") {
        return;
    }
    for (container, text) in live_records() {
        assert_eq!(
            &committed(container),
            text,
            "{container}: the committed record is stale (run `just oracle-record`)"
        );
    }
}

// ── AC4: replay ─────────────────────────────────────────────────────────────

#[test]
fn passthrough_records_replay() {
    let mut bad = Vec::new();
    for container in CONTAINERS {
        let text = committed(container);
        let sections = passthrough_shapes::parse_record(&text).expect("parse");
        let names: Vec<&str> = sections.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            names,
            [
                "source",
                "gps",
                "gps_and_device",
                "all_pii",
                "all",
                "everything"
            ],
            "{container}: sections"
        );
        if let Err(e) = judge_record(container, &text) {
            bad.push(e);
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn a_non_image_reads_as_an_error() {
    if !live_gate("a_non_image_reads_as_an_error") {
        return;
    }
    let junk = tools::temp_file_with_ext("not_an_image", "jpg", b"not an image at all")
        .expect("temp file");
    let result = passthrough_shapes::read_file(&junk);
    let _ = std::fs::remove_file(&junk);
    let err = result.expect_err("a non-image must not read as an empty reading");
    println!("{err}");
    assert!(err.contains("not_an_image"), "{err}");

    // A truncated WebP: ExifTool exits 0 with a warning on stderr.
    let webp = passthrough_shapes::fixtures()
        .into_iter()
        .find(|(n, _)| *n == "webp")
        .expect("webp fixture")
        .1;
    let cut =
        tools::temp_file_with_ext("truncated", "webp", &webp[..webp.len() / 2]).expect("temp file");
    let result = passthrough_shapes::read_file(&cut);
    let _ = std::fs::remove_file(&cut);
    let err = result.expect_err("a truncated WebP must not read as an empty reading");
    println!("{err}");
}

// ── AC5: shown red, one test per rule ───────────────────────────────────────

/// The lines of one section of a record (not the `## name` line).
fn section_lines(text: &str, section: &str) -> Vec<String> {
    let mut inside = false;
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("## ") {
            inside = name == section;
        } else if inside {
            out.push(line.to_string());
        }
    }
    out
}

/// `text` with the lines of `section` replaced by `f(lines)`.
fn edit(text: &str, section: &str, f: impl FnOnce(Vec<String>) -> Vec<String>) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let start = lines
        .iter()
        .position(|l| l.strip_prefix("## ") == Some(section))
        .unwrap_or_else(|| panic!("no section {section}"))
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

/// The control, then the edit: the unedited text judges `Ok`; the edited text
/// fails, and the failure names the container, the preset and the rule.
fn red(container: &str, preset: &str, rule: &str, edited: impl FnOnce(&str) -> String) {
    let text = committed(container);
    assert_eq!(
        judge_record(container, &text),
        Ok(()),
        "{container}: the control (unedited record) must judge Ok"
    );
    let bad = edited(&text);
    assert_ne!(bad, text, "the edit changed nothing");
    let err = judge_record(container, &bad).expect_err("the judge accepted the edited record");
    println!("{err}");
    assert!(
        err.contains(container) && err.contains(preset) && err.contains(rule),
        "the failure must name {container}, {preset} and {rule}: {err}"
    );
}

/// The source's lines of one group (a prefix) of a record.
fn source_lines(text: &str, group: &str) -> Vec<String> {
    section_lines(text, "source")
        .into_iter()
        .filter(|l| l.starts_with(group))
        .collect()
}

#[test]
fn red_r1_icc_byte_changed() {
    red("png", "gps", "R1", |text| {
        edit(text, "gps", |lines| {
            lines
                .into_iter()
                .map(|l| match l.strip_prefix("icc-hex\t") {
                    Some(hex) => {
                        let flipped = if hex.starts_with('0') { '1' } else { '0' };
                        format!("icc-hex\t{flipped}{}", &hex[1..])
                    }
                    None => l,
                })
                .collect()
        })
    });
}

#[test]
fn red_r2_icc_kept_under_everything() {
    red("webp", "everything", "R2", |text| {
        let icc_lines = source_lines(text, "ICC_Profile");
        let icc_hex = section_lines(text, "source")
            .into_iter()
            .find(|l| l.starts_with("icc-hex"))
            .expect("source icc-hex");
        edit(text, "everything", |mut lines| {
            lines.retain(|l| !l.starts_with("icc-hex"));
            lines.extend(icc_lines);
            lines.push(icc_hex);
            lines
        })
    });
}

#[test]
fn red_r3_iptc_lost_under_all_pii() {
    red("jpeg", "all_pii", "R3", |text| {
        edit(text, "all_pii", |mut lines| {
            lines.retain(|l| !l.contains("\tKeywords\t"));
            lines
        })
    });
}

#[test]
fn red_r4a_tiff_iptc_kept_under_all() {
    red("tiff", "all", "R4", |text| {
        let keywords = source_lines(text, "IPTC")
            .into_iter()
            .find(|l| l.contains("\tKeywords\t"))
            .expect("source Keywords");
        edit(text, "all", |mut lines| {
            lines.insert(0, keywords);
            lines
        })
    });
}

#[test]
fn red_r4b_png_iptc_kept_under_gps() {
    red("png", "gps", "R4", |text| {
        let keywords = source_lines(text, "IPTC")
            .into_iter()
            .find(|l| l.contains("\tKeywords\t"))
            .expect("source Keywords");
        edit(text, "gps", |mut lines| {
            lines.insert(0, keywords);
            lines
        })
    });
}

#[test]
fn red_r5_webp_iptc_appears() {
    red("webp", "gps", "R5", |text| {
        edit(text, "gps", |mut lines| {
            lines.insert(0, "IPTC\tKeywords\tkwd".to_string());
            lines
        })
    });
}

#[test]
fn red_r6_gps_kept() {
    red("jpeg", "gps_and_device", "R6", |text| {
        let gps = source_lines(text, "GPS")
            .into_iter()
            .find(|l| l.contains("\tGPSLatitude\t"))
            .expect("source GPSLatitude");
        edit(text, "gps_and_device", |mut lines| {
            lines.insert(0, gps);
            lines
        })
    });
}

#[test]
fn red_r3_byline_lost() {
    red("jpeg", "all_pii", "R3", |text| {
        edit(text, "all_pii", |mut lines| {
            lines.retain(|l| !l.contains("\tBy-line\t"));
            lines
        })
    });
}

#[test]
fn red_r4_byline_only_kept() {
    red("tiff", "all", "R4", |text| {
        let byline = source_lines(text, "IPTC")
            .into_iter()
            .find(|l| l.contains("\tBy-line\t"))
            .expect("source By-line");
        edit(text, "all", |mut lines| {
            lines.insert(0, byline);
            lines
        })
    });
}

#[test]
fn red_r2_icc_bytes_only() {
    red("webp", "everything", "R2", |text| {
        let icc_hex = section_lines(text, "source")
            .into_iter()
            .find(|l| l.starts_with("icc-hex"))
            .expect("source icc-hex");
        edit(text, "everything", |mut lines| {
            lines.retain(|l| !l.starts_with("icc-hex"));
            lines.push(icc_hex);
            lines
        })
    });
}

#[test]
fn red_r2_icc_line_only() {
    red("webp", "everything", "R2", |text| {
        let icc_lines = source_lines(text, "ICC_Profile");
        edit(text, "everything", |mut lines| {
            lines.retain(|l| !l.starts_with("icc-hex"));
            lines.extend(icc_lines);
            lines.push("icc-hex\t".to_string());
            lines
        })
    });
}

#[test]
fn red_r1_description_changed() {
    red("png", "gps", "R1", |text| {
        edit(text, "gps", |lines| {
            lines
                .into_iter()
                .map(|l| {
                    if l.starts_with("ICC_Profile\tProfileDescription\t") {
                        "ICC_Profile\tProfileDescription\tchanged".to_string()
                    } else {
                        l
                    }
                })
                .collect()
        })
    });
}

// ── the table against the policy, no ExifTool ───────────────────────────────

/// `expect` is typed by hand from the DEC; `StripPolicy::spec` is the code. A
/// second, independent typing: a wrong hand-typed cell is caught here.
#[test]
fn expect_table_matches_policy() {
    for container in CONTAINERS {
        for preset in StripPolicy::PRESETS {
            let exp = passthrough_shapes::expect(container, preset);
            let spec = preset.spec();
            let cell = format!("{container} {}", preset.name());
            assert_eq!(
                spec.contains(Category::Icc),
                !exp.icc_kept,
                "{cell}: Icc in the spec iff the profile is not kept"
            );
            match container {
                "jpeg" | "tiff" => assert_eq!(
                    spec.contains(Category::Iptc),
                    exp.iptc_kept == Some(false),
                    "{cell}: Iptc in the spec iff the IPTC is removed"
                ),
                // DEC-021 clause 4: a raw profile is a carrier, removed by every preset.
                "png" => assert_eq!(exp.iptc_kept, Some(false), "{cell}"),
                _ => assert_eq!(exp.iptc_kept, None, "{cell}: WebP has no IPTC"),
            }
        }
    }
}
