//! ExifTool read-parity oracle for HEIC (SPEC-062).
//!
//! The same shape as `tests/webp_oracle.rs`: live tests run the installed
//! ExifTool (`-T -n -s3`) over the hand-built HEIC fixtures (a variant grid, see
//! `tests/support/oracle_heic.rs`), the committed `sips` + ExifTool files and the
//! committed `heic_boxes` seeds and compare with what
//! `exif_core::heic::metadata::read_with` reads; replay tests run the SAME
//! comparator against the committed records
//! (`tests/oracle-fixtures/exiftool/heic-*.txt`) with no tool installed. A live
//! test with no ExifTool prints `SKIP` and passes, unless
//! `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
//!
//! ExifTool is run, never read or linked. Every claim about its output is in a
//! committed record or in a `KNOWN_DIVERGENCES` entry with a command and a
//! version.

#[path = "support/oracle_heic.rs"]
mod oracle_heic;
#[path = "support/oracle_png.rs"]
mod oracle_png;
#[path = "support/oracle_tiff.rs"]
mod oracle_tiff;

use exif_core::heic::metadata::read_with;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fixture(name: &str) -> Vec<u8> {
    oracle_heic::fixtures()
        .into_iter()
        .find(|(n, _)| n == name)
        .map(|(_, b)| b)
        .unwrap_or_else(|| panic!("no HEIC fixture named {name}"))
}

// ── Fixtures ───────────────────────────────────────────────────────────────

#[test]
fn heic_fixtures_are_deterministic_and_uniquely_named() {
    let a = oracle_heic::fixtures();
    let b = oracle_heic::fixtures();
    assert_eq!(a, b, "two calls must give identical bytes");
    let mut names: Vec<&str> = a.iter().map(|(n, _)| n.as_str()).collect();
    let count = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), count, "fixture names must be unique");
    assert_eq!(oracle_heic::wrapped().len(), oracle_tiff::fixtures().len());
    assert!(count >= 12 + 36 + 8, "{count} fixtures: the grid shrank");
    for (tiff, _) in oracle_tiff::fixtures() {
        assert!(
            !names.contains(&tiff),
            "{tiff} collides with a TIFF fixture"
        );
    }
    assert!(names.iter().all(|n| n.starts_with("heic-")));
    assert!(names.iter().all(|n| !n.starts_with("heic-seed-")));
    // The normative shapes of the spec are all there.
    for shape in [
        "heic-exif-basic",
        "heic-exif-camera-prefix",
        "heic-exif-offset-4",
        "heic-exif-prefix-plus-junk",
        "heic-exif-offset-past-item",
        "heic-exif-no-offset",
        "heic-two-exif-ab",
        "heic-two-exif-ba",
        "heic-two-exif-ids-out-of-order",
        "heic-exif-split-two-extents",
        "heic-exif-in-idat",
        "heic-xmp-in-idat",
        "heic-exif-iloc-v2",
        "heic-exif-base-offset-4",
        "heic-xmp-basic",
        "heic-xmp-deflate",
        "heic-xmp-past-eof",
        "heic-xmp-cut-to-40",
        "heic-xmp-garbage",
        "heic-icc-valid",
        "heic-icc-rICC",
        "heic-icc-two-profiles",
        "heic-icc-junk",
        "heic-icc-stub-132",
        "heic-icc-header-only",
        "heic-exif-xmp-icc",
        "heic-exif-empty-item",
        "heic-dup-infe-exif-then-mime",
        "heic-dup-infe-mime-then-exif",
        "heic-exif-zero-extent-first",
        "heic-exif-zero-extent-between",
        "heic-exif-first-extent-past-eof",
        "heic-exif-17-items-gps-last",
        "heic-exif-extent-twice",
        "heic-ifd0-without-next-pointer",
        "heic-meta-truncated",
        "heic-brand-avif",
    ] {
        assert!(names.contains(&shape), "missing fixture {shape}");
    }
}

#[test]
fn every_wrapped_tiff_fixture_is_present_and_matches_its_tiff_bytes() {
    let wrapped = oracle_heic::wrapped();
    assert_eq!(wrapped.len(), oracle_tiff::fixtures().len());
    for (tiff_name, tiff) in oracle_tiff::fixtures() {
        let name = format!("heic-{tiff_name}");
        let bytes = wrapped
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, b)| b)
            .unwrap_or_else(|| panic!("{name} is not a wrapped fixture"));
        let mut scratch = Vec::new();
        let meta = read_with(bytes, &mut scratch).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert!(meta.heic().is_clean(), "{name}: {:?}", meta.heic_issues());
        assert_eq!(meta.exif_blocks().len(), 1, "{name}: one Exif item");
        assert_eq!(meta.exif_blocks()[0].tiff(), &tiff[..], "{name}: the TIFF");
        assert_eq!(meta.unread_items(), 0, "{name}");
        assert_eq!(
            oracle_heic::unwrapped_name(&name),
            Some(tiff_name),
            "{name}"
        );
    }
}

#[test]
fn every_committed_heic_file_is_a_fixture() {
    let dir = root().join("tests/fixtures/heic");
    let mut on_disk: Vec<String> = std::fs::read_dir(&dir)
        .expect("read the heic fixture dir")
        .filter_map(|e| {
            let p = e.expect("dir entry").path();
            (p.extension()? == "heic")
                .then(|| p.file_stem().expect("stem").to_string_lossy().into_owned())
        })
        .collect();
    on_disk.sort();
    assert_eq!(on_disk.len(), 8, "the committed HEIC files: {on_disk:?}");
    let files = oracle_heic::files();
    assert_eq!(files.len(), on_disk.len());
    for stem in &on_disk {
        let name = format!("heic-file-{stem}");
        let want = std::fs::read(dir.join(format!("{stem}.heic"))).expect("read the file");
        assert_eq!(
            fixture(&name),
            want,
            "{name}: bytes read from disk, unchanged"
        );
        assert!(files.iter().any(|(n, _)| *n == name), "{name}");
    }
}
