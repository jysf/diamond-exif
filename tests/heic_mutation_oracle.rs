//! Red-proofs for the HEIC ExifTool comparison (SPEC-065): a FAULT in the HEIC
//! layer of the library must turn the comparison with ExifTool's committed
//! answers red, naming the selectors (or the stale entry) it should.
//!
//! Same apparatus as `tests/webp_mutation_oracle.rs`, unchanged:
//! `tests/support/probe.rs` stages a throw-away copy of `src/`, injects one
//! expression marked `RED-PROOF INJECTION` located by a needle that must occur
//! exactly once, builds a probe crate and runs it over each fixture; the probe
//! reads a file whose bytes 4..8 are `ftyp` through
//! `heic::metadata::read_with` and the harness model (`oracle::read_heic_all`).
//! `just mutation-oracle` runs the four files.
//!
//! Every fault has the oracle-must-be-shown-red shape: a CONTROL first (the
//! unmutated apparatus equals ExifTool's committed record on the same fixtures,
//! no unexplained mismatch and no stale entry), then the mutant, which must
//! produce the expected selectors and no others. Everything compares against
//! the COMMITTED records, so this file needs no ExifTool and prints no `SKIP`.
//! Faults that only change counts or issues are proven by
//! `tests/heic_metadata.rs` and `tests/heic_walk.rs`, not here (SPEC-065).
//! `src/` is never modified.

#[path = "support/oracle.rs"]
mod oracle;
#[path = "support/oracle_heic.rs"]
mod oracle_heic;
#[path = "support/oracle_png.rs"]
mod oracle_png;
#[path = "support/oracle_tiff.rs"]
mod oracle_tiff;
#[path = "support/probe.rs"]
mod probe;
#[path = "support/read_check.rs"]
mod read_check;
#[path = "support/tools.rs"]
mod tools;

use exif_core::heic::metadata::read_with;
use oracle::{JpegComparison, Mismatch};
use probe::{TempDir, MARKER};
use std::path::{Path, PathBuf};

const XMP: &str = "XMP-xmp:CreatorTool";
const ICC: &str = "ICC-header:ProfileFileSignature";

/// The two selectors a Composite GPS fault names.
const GPS_SELECTORS: [&str; 2] = ["Composite:GPSLatitude", "Composite:GPSLongitude"];

/// The four Exif selectors where the FIRST block wins (the others: the last).
const FIRST_WINS: [&str; 4] = [
    "IFD0:ImageWidth",
    "IFD0:ImageHeight",
    "IFD0:Orientation",
    "IFD0:XResolution",
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn marked(code: &str) -> String {
    format!("{code} {MARKER}")
}

fn named(m: &[Mismatch]) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = m.iter().map(|m| m.selector).collect();
    v.sort_unstable();
    v
}

fn sorted(mut v: Vec<&'static str>) -> Vec<&'static str> {
    v.sort_unstable();
    v
}

fn describe(m: &[Mismatch]) -> String {
    m.iter()
        .map(|m| format!("{m}"))
        .collect::<Vec<_>>()
        .join("; ")
}

fn heic_fixture(name: &str) -> Vec<u8> {
    oracle_heic::fixtures()
        .into_iter()
        .find(|(n, _)| n == name)
        .map(|(_, b)| b)
        .unwrap_or_else(|| panic!("no HEIC fixture named {name}"))
}

/// The text of the committed record `name`.
fn record_text(name: &str) -> String {
    let path = root()
        .join("tests/oracle-fixtures/exiftool")
        .join(format!("{name}.txt"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "cannot read {} ({e}); run `just oracle-record`",
            path.display()
        )
    })
}

/// SPEC-076: ExifTool's 22 fields (Exif, then regions) from the text of the
/// record `name`, after `read_check::check_read`.
fn theirs_text(name: &str, text: &str) -> Result<Vec<Option<String>>, String> {
    let rec = tools::parse_record(text).ok_or_else(|| format!("{name}: bad record header"))?;
    read_check::check_read(name, &rec, oracle::family_of_record(name))?;
    tools::parse_fields(&oracle::heic_names(), &rec.stdout).map_err(|e| format!("{name}: {e}"))
}

/// ExifTool's fields from a committed record: 22 wide (Exif, then regions).
fn theirs(name: &str) -> Vec<Option<String>> {
    theirs_text(name, &record_text(name)).unwrap_or_else(|e| panic!("{e}"))
}

/// The comparison `tests/heic_oracle.rs` makes, with the pin a wildcard
/// divergence needs.
fn compare(name: &str, ours: &[Option<String>]) -> JpegComparison {
    let pin = oracle::heic_pin_record(name).map(theirs);
    oracle::compare_heic(name, ours, &theirs(name), pin.as_deref())
}

/// Our in-process reading of a HEIC (22 fields).
fn ours_in_process(bytes: &[u8]) -> Vec<Option<String>> {
    let mut scratch = Vec::new();
    match read_with(bytes, &mut scratch) {
        Ok(m) => oracle::read_heic_all(&m),
        Err(_) => vec![None; oracle::heic_names().len()],
    }
}

/// Stage + build a probe crate, run it on each HEIC fixture and compare with the
/// committed record (divergences applied). `Err` only for apparatus failures.
fn heic_probe(
    label: &str,
    fixtures: &[&str],
    inject: Option<&dyn Fn(&Path)>,
) -> Result<Vec<(String, JpegComparison)>, String> {
    let files = TempDir::new(&format!("{label}-files"));
    let paths: Vec<(String, PathBuf)> = fixtures
        .iter()
        .map(|n| {
            let path = files.path().join(format!("{n}.heic"));
            std::fs::write(&path, heic_fixture(n)).expect("write fixture");
            ((*n).to_string(), path)
        })
        .collect();
    let crate_dir = TempDir::new(label);
    probe::stage_probe_crate(crate_dir.path(), inject);
    let bin = probe::build_probe(crate_dir.path())?;
    let mut out = Vec::new();
    for (name, path) in &paths {
        let ours = probe::run_probe(&bin, path)?;
        assert_eq!(
            ours.len(),
            oracle::heic_names().len(),
            "{name}: the probe's HEIC mode prints one field per HEIC selector"
        );
        out.push((name.clone(), compare(name, &ours)));
    }
    Ok(out)
}

fn assert_control_clean(label: &str, fixtures: &[&str]) {
    let control = heic_probe(&format!("{label}-control"), fixtures, None)
        .unwrap_or_else(|e| panic!("{label}: the CONTROL could not be built or run: {e}"));
    for (name, cmp) in control {
        assert!(
            cmp.is_clean(),
            "{label}: the unmutated control is not clean on {name}: unexplained [{}] stale {:?}",
            describe(&cmp.unexplained),
            cmp.stale
        );
    }
}

/// Control first (clean), then the mutant.
fn control_then_mutant(
    label: &str,
    fixtures: &[&str],
    inject: &dyn Fn(&Path),
) -> Vec<(String, JpegComparison)> {
    assert_control_clean(label, fixtures);
    heic_probe(&format!("{label}-mutant"), fixtures, Some(inject))
        .unwrap_or_else(|e| panic!("{label}: the MUTANT could not be built or run: {e}"))
}

fn cmp_for<'a>(all: &'a [(String, JpegComparison)], fixture: &str) -> &'a JpegComparison {
    let c = all
        .iter()
        .find(|(n, _)| n == fixture)
        .map(|(_, c)| c)
        .unwrap_or_else(|| panic!("no result for {fixture}"));
    // Printed so the red result is visible in `--nocapture` output.
    println!(
        "MUTANT RESULT {fixture}: unexplained [{}] stale {:?} explained [{}]",
        describe(&c.unexplained),
        c.stale,
        describe(&c.explained)
    );
    c
}

/// The selectors ExifTool reported on a fixture (those a "reads nothing" fault
/// must turn into mismatches).
fn reported(fixture: &str) -> Vec<&'static str> {
    sorted(
        oracle::heic_names()
            .into_iter()
            .zip(theirs(fixture))
            .filter(|(_, t)| t.is_some())
            .map(|(n, _)| n)
            .collect(),
    )
}

/// The 20 Exif selectors (the first 20 of the 22).
fn exif_selectors() -> Vec<&'static str> {
    oracle::heic_names()
        .into_iter()
        .take(oracle::SELECTORS.len())
        .collect()
}

/// A mutant that makes us read nothing of what ExifTool reads: exactly those
/// selectors, all `ours = None, theirs = Some`, nothing stale.
fn assert_reads_nothing(all: &[(String, JpegComparison)], fixture: &str) {
    let c = cmp_for(all, fixture);
    assert_eq!(
        named(&c.unexplained),
        reported(fixture),
        "{fixture}: {}",
        describe(&c.unexplained)
    );
    assert!(
        c.unexplained
            .iter()
            .all(|m| m.ours.is_none() && m.theirs.is_some()),
        "{fixture}: {}",
        describe(&c.unexplained)
    );
    assert!(c.stale.is_empty(), "{fixture}: {:?}", c.stale);
}

/// A fixture the mutant must leave clean.
fn assert_clean(all: &[(String, JpegComparison)], fixture: &str) {
    let c = cmp_for(all, fixture);
    assert!(
        c.is_clean(),
        "{fixture}: {} stale {:?}",
        describe(&c.unexplained),
        c.stale
    );
}

/// Exactly these selectors are named, nothing stale.
fn assert_names(all: &[(String, JpegComparison)], fixture: &str, want: &[&'static str]) {
    let c = cmp_for(all, fixture);
    assert_eq!(
        named(&c.unexplained),
        sorted(want.to_vec()),
        "{fixture}: {}",
        describe(&c.unexplained)
    );
    assert!(c.stale.is_empty(), "{fixture}: {:?}", c.stale);
}

/// No unexplained mismatch, exactly one stale entry, naming `divergence`.
fn assert_one_stale(all: &[(String, JpegComparison)], fixture: &str, divergence: &str) {
    let c = cmp_for(all, fixture);
    assert!(
        c.unexplained.is_empty(),
        "{fixture}: {}",
        describe(&c.unexplained)
    );
    assert_eq!(c.stale.len(), 1, "{fixture}: {:?}", c.stale);
    assert!(
        c.stale.iter().all(|s| s.contains(divergence)),
        "{fixture}: {:?} does not name {divergence}",
        c.stale
    );
}

/// Both sides read a value and the values differ, on exactly `want`.
fn assert_both_some(all: &[(String, JpegComparison)], fixture: &str, want: &[&'static str]) {
    assert_names(all, fixture, want);
    let c = cmp_for(all, fixture);
    assert!(
        c.unexplained
            .iter()
            .all(|m| m.ours.is_some() && m.theirs.is_some() && m.ours != m.theirs),
        "{fixture}: {}",
        describe(&c.unexplained)
    );
}

#[test]
fn controls_are_green() {
    // One control over every fixture `read_with` accepts: the unmutated
    // apparatus (copy, build, HEIC-mode probe, rendering) reproduces the
    // committed ExifTool answers, with the known divergences exercised. Not the
    // fixtures `read_with` rejects: the probe reports a parse error with exit
    // status 3 for them, which is the apparatus saying "not a HEIC"; their
    // all-`None` reading is the replay test's.
    let all: Vec<String> = oracle_heic::fixtures()
        .into_iter()
        .filter(|(_, b)| read_with(b, &mut Vec::new()).is_ok())
        .map(|(n, _)| n)
        .collect();
    for used in MUTANT_FIXTURES {
        assert!(all.iter().any(|n| n == used), "{used} is not a fixture");
    }
    let refs: Vec<&str> = all.iter().map(String::as_str).collect();
    assert_control_clean("heic-all-fixtures", &refs);

    // And the control is not vacuous: the probe's reading is the in-process one.
    let files = TempDir::new("heic-control-same-files");
    let crate_dir = TempDir::new("heic-control-same");
    probe::stage_probe_crate(crate_dir.path(), None);
    let bin = probe::build_probe(crate_dir.path()).expect("build");
    for name in [
        "heic-exif-gps-ne-le",
        "heic-two-exif-ab",
        "heic-xmp-basic",
        "heic-icc-valid",
        "heic-moov-rmkn-then-exif-item",
    ] {
        let path = files.path().join(format!("{name}.heic"));
        std::fs::write(&path, heic_fixture(name)).expect("write");
        let via_probe = probe::run_probe(&bin, &path).expect("run");
        assert_eq!(via_probe, ours_in_process(&heic_fixture(name)), "{name}");
    }
}

/// Every fixture any HEIC mutant uses.
const MUTANT_FIXTURES: &[&str] = &[
    "heic-exif-basic",
    "heic-exif-gps-ne-le",
    "heic-exif-in-idat",
    "heic-exif-base-offset-4",
    "heic-exif-split-two-extents",
    "heic-xmp-basic",
    "heic-moov-rmkn-then-exif-item",
    "heic-exif-item-then-moov-rmkn",
    "heic-uuid-xmp",
    "heic-moov-udta-rmkn",
    "heic-icc-valid",
    "heic-icc-junk",
    "heic-xmp-garbage",
    "heic-two-exif-ab",
];

// Mutant H1. Needle (src/heic/metadata.rs, the Exif item payload): the
// `checked_add(4)` that skips the 4-byte TIFF offset field. The TIFF starts one
// byte late, so no TIFF header is found and no tag is read.
#[test]
fn mutant_h1_exif_tiff_starts_one_byte_late_is_named() {
    let inject = |src: &Path| {
        probe::inject_replace(
            &src.join("heic/metadata.rs"),
            ".and_then(|o| usize::try_from(o).ok()?.checked_add(4));",
            &marked(".and_then(|o| usize::try_from(o).ok()?.checked_add(5));"),
        );
    };
    let fixtures = ["heic-exif-basic", "heic-exif-gps-ne-le"];
    let got = control_then_mutant("heic-h1-offset", &fixtures, &inject);
    for f in fixtures {
        assert_reads_nothing(&got, f);
    }
    assert!(cmp_for(&got, "heic-exif-gps-ne-le")
        .unexplained
        .iter()
        .any(|m| m.selector == "IFD0:Make"));
    assert!(
        cmp_for(&got, "heic-exif-gps-ne-le")
            .unexplained
            .iter()
            .filter(|m| GPS_SELECTORS.contains(&m.selector))
            .count()
            == 2
    );
}

// Mutant H2: an item stored in `idat` (construction method 1) is read from the
// file start. Needle: `= if l.construction_method() == 0 {`.
#[test]
fn mutant_h2_idat_item_read_from_the_file_start_is_named() {
    let inject = |src: &Path| {
        probe::inject_replace(
            &src.join("heic/metadata.rs"),
            "= if l.construction_method() == 0 {",
            &marked("= if l.construction_method() <= 1 {"),
        );
    };
    let fixtures = ["heic-exif-in-idat", "heic-exif-basic"];
    let got = control_then_mutant("heic-h2-idat", &fixtures, &inject);
    assert_reads_nothing(&got, "heic-exif-in-idat");
    assert_clean(&got, "heic-exif-basic");
}

// Mutant H3: the `iloc` base offset is ignored. Needle:
// `self.base.checked_add(self.offset)` (src/heic/mod.rs).
#[test]
fn mutant_h3_iloc_base_offset_ignored_is_named() {
    let inject = |src: &Path| {
        probe::inject_replace(
            &src.join("heic/mod.rs"),
            "self.base.checked_add(self.offset)",
            &marked("Some(self.offset)"),
        );
    };
    let fixtures = ["heic-exif-base-offset-4", "heic-exif-basic"];
    let got = control_then_mutant("heic-h3-base", &fixtures, &inject);
    assert_reads_nothing(&got, "heic-exif-base-offset-4");
    assert_clean(&got, "heic-exif-basic");
}

// Mutant H4: a split item's join keeps only the first piece. Needle:
// `for p in &pieces {`. The Exif IFD and the GPS IFD sit in the second piece;
// IFD0 is in the first.
#[test]
fn mutant_h4_join_keeps_only_the_first_piece_is_named() {
    let inject = |src: &Path| {
        probe::inject_replace(
            &src.join("heic/metadata.rs"),
            "for p in &pieces {",
            &marked("for p in pieces.iter().take(1) {"),
        );
    };
    let fixtures = ["heic-exif-split-two-extents", "heic-exif-basic"];
    let got = control_then_mutant("heic-h4-join", &fixtures, &inject);
    let mut want: Vec<&'static str> = exif_selectors()
        .into_iter()
        .filter(|n| n.starts_with("ExifIFD:"))
        .collect();
    assert_eq!(want.len(), 8, "the Exif IFD selectors: {want:?}");
    want.extend(GPS_SELECTORS);
    assert_names(&got, "heic-exif-split-two-extents", &want);
    let c = cmp_for(&got, "heic-exif-split-two-extents");
    assert!(
        c.unexplained
            .iter()
            .all(|m| m.ours.is_none() && m.theirs.is_some()),
        "{}",
        describe(&c.unexplained)
    );
    assert_clean(&got, "heic-exif-basic");
}

// Mutant H5: a version-2 `infe` item ID read as 4 bytes. Needle (walk.rs):
// `let id = cur.uint(if version >= 3 { 4 } else { 2 });`. Every item is
// misnumbered, so the Exif item and the XMP item are both lost.
#[test]
fn mutant_h5_infe_v2_item_id_width_is_named() {
    let inject = |src: &Path| {
        probe::inject_replace(
            &src.join("heic/walk.rs"),
            "let id = cur.uint(if version >= 3 { 4 } else { 2 });",
            &marked("let id = cur.uint(if version >= 2 { 4 } else { 2 });"),
        );
    };
    let fixtures = ["heic-exif-basic", "heic-xmp-basic"];
    let got = control_then_mutant("heic-h5-infe", &fixtures, &inject);
    assert_reads_nothing(&got, "heic-exif-basic");
    assert_names(&got, "heic-xmp-basic", &[XMP]);
}

// Mutant H6: blocks are not sorted into file order. Needle:
// `pending.sort_by_key(|(at, _)| *at);`. The outside block comes before the item
// in the file, so the model swaps the first-wins and last-wins sides.
#[test]
fn mutant_h6_blocks_not_in_file_order_is_named() {
    let inject = |src: &Path| {
        probe::inject_replace(
            &src.join("heic/metadata.rs"),
            "pending.sort_by_key(|(at, _)| *at);",
            &marked("let _ = pending.len();"),
        );
    };
    let fixtures = [
        "heic-moov-rmkn-then-exif-item",
        "heic-exif-item-then-moov-rmkn",
    ];
    let got = control_then_mutant("heic-h6-order", &fixtures, &inject);
    assert_both_some(&got, "heic-moov-rmkn-then-exif-item", &exif_selectors());
    assert_clean(&got, "heic-exif-item-then-moov-rmkn");
}

// Mutant H7: a top-level XMP `uuid` is not located. Needle (walk.rs):
// `if raw.usertype == Some(&XMP_UUID) {`.
#[test]
fn mutant_h7_top_level_xmp_uuid_not_located_is_named() {
    let inject = |src: &Path| {
        probe::inject_replace(
            &src.join("heic/walk.rs"),
            "if raw.usertype == Some(&XMP_UUID) {",
            &marked("if raw.usertype == Some(&[0u8; 16]) {"),
        );
    };
    let fixtures = ["heic-uuid-xmp", "heic-xmp-basic"];
    let got = control_then_mutant("heic-h7-uuid", &fixtures, &inject);
    assert_names(&got, "heic-uuid-xmp", &[XMP]);
    assert_clean(&got, "heic-xmp-basic");
}

// Mutant H8: `RMKN` in `udta` is not located. Needle (walk.rs):
// `(Ctx::Udta, b"RMKN" | b"SIGM") => self.locate_tiff(raw),`.
#[test]
fn mutant_h8_rmkn_not_located_is_named() {
    let inject = |src: &Path| {
        probe::inject_replace(
            &src.join("heic/walk.rs"),
            "(Ctx::Udta, b\"RMKN\" | b\"SIGM\") => self.locate_tiff(raw),",
            &marked("(Ctx::Udta, b\"SIGM\") => self.locate_tiff(raw),"),
        );
    };
    let fixtures = [
        "heic-moov-udta-rmkn",
        "heic-exif-item-then-moov-rmkn",
        "heic-moov-rmkn-then-exif-item",
    ];
    let got = control_then_mutant("heic-h8-rmkn", &fixtures, &inject);
    // Only the outside block carries the tags: nothing is read.
    assert_reads_nothing(&got, "heic-moov-udta-rmkn");
    // The item is read, the RMKN block is lost: where the RMKN block came last
    // the 16 last-wins selectors differ, where it came first the 4 first-wins.
    let last_wins: Vec<&'static str> = exif_selectors()
        .into_iter()
        .filter(|n| !FIRST_WINS.contains(n))
        .collect();
    assert_eq!(last_wins.len(), 16);
    assert_both_some(&got, "heic-exif-item-then-moov-rmkn", &last_wins);
    assert_both_some(&got, "heic-moov-rmkn-then-exif-item", &FIRST_WINS);
}

// Mutant H9: a `colr` of type `prof` is not located. Needle:
// `if colour_type != *b"prof" && colour_type != *b"rICC" {`. On `heic-icc-junk`
// ExifTool reads the junk profile as an ICC and we do not (a known divergence);
// without the cause the entry is stale.
#[test]
fn mutant_h9_icc_prof_not_located_is_named() {
    let inject = |src: &Path| {
        probe::inject_replace(
            &src.join("heic/metadata.rs"),
            "if colour_type != *b\"prof\" && colour_type != *b\"rICC\" {",
            &marked("if colour_type != *b\"rICC\" {"),
        );
    };
    let fixtures = ["heic-icc-valid", "heic-icc-junk"];
    let got = control_then_mutant("heic-h9-icc", &fixtures, &inject);
    assert_names(&got, "heic-icc-valid", &[ICC]);
    assert_one_stale(&got, "heic-icc-junk", "heic-icc-profile-not-validated");
}

// Mutant H10: the XMP item's content type is compared with the wrong string.
// Needle: `&& i.content_type() == Some(&b"application/rdf+xml"[..])`.
#[test]
fn mutant_h10_xmp_content_type_wrong_is_named() {
    let inject = |src: &Path| {
        probe::inject_replace(
            &src.join("heic/metadata.rs"),
            "&& i.content_type() == Some(&b\"application/rdf+xml\"[..])",
            &marked("&& i.content_type() == Some(&b\"application/xml\"[..])"),
        );
    };
    let fixtures = ["heic-xmp-basic", "heic-xmp-garbage"];
    let got = control_then_mutant("heic-h10-xmp", &fixtures, &inject);
    assert_names(&got, "heic-xmp-basic", &[XMP]);
    assert_one_stale(&got, "heic-xmp-garbage", "heic-xmp-content-not-parsed");
}

// ── The injection scaffolding is itself guarded ────────────────────────────

/// Every file under `dir` (recursively, skipping `target` and `.git`) that
/// contains the injection marker, except `skip` (by file name).
fn marker_hits(dir: &Path, skip: &[&str], hits: &mut Vec<PathBuf>, scanned: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let path = e.path();
        let name = e.file_name();
        if name == "target" || name == ".git" {
            continue;
        }
        if path.is_dir() {
            marker_hits(&path, skip, hits, scanned);
        } else if skip.iter().any(|s| name == *s) {
            continue;
        } else if let Ok(text) = std::fs::read_to_string(&path) {
            scanned.push(path.clone());
            if text.contains(MARKER) {
                hits.push(path);
            }
        }
    }
}

/// No `RED-PROOF INJECTION` marker in the library, the examples, the fuzz graph,
/// the scripts, or any support file (`probe.rs` alone DEFINES it): an injection
/// can only live in a staged copy. The scan is checked to cover the HEIC files,
/// and each needle is in its file exactly once.
#[test]
fn injection_marker_does_not_leak_into_src_or_tests_support() {
    let mut hits = Vec::new();
    let mut scanned = Vec::new();
    for dir in ["src", "examples", "fuzz", "scripts"] {
        marker_hits(&root().join(dir), &[], &mut hits, &mut scanned);
    }
    marker_hits(
        &root().join("tests/support"),
        &["probe.rs"],
        &mut hits,
        &mut scanned,
    );
    assert!(hits.is_empty(), "injection marker leaked into: {hits:?}");
    let support = root().join("tests/support");
    for needed in ["oracle.rs", "oracle_heic.rs", "oracle_tiff.rs", "tools.rs"] {
        assert!(
            scanned.contains(&support.join(needed)),
            "{needed} is not in the scanned set"
        );
    }
    for file in [
        "src/heic/metadata.rs",
        "src/heic/mod.rs",
        "src/heic/walk.rs",
    ] {
        assert!(
            scanned.contains(&root().join(file)),
            "{file}, a file the HEIC mutants inject into, is scanned"
        );
    }
    for (file, needles) in [
        (
            "src/heic/metadata.rs",
            vec![
                ".and_then(|o| usize::try_from(o).ok()?.checked_add(4));",
                "= if l.construction_method() == 0 {",
                "for p in &pieces {",
                "pending.sort_by_key(|(at, _)| *at);",
                "if colour_type != *b\"prof\" && colour_type != *b\"rICC\" {",
                "&& i.content_type() == Some(&b\"application/rdf+xml\"[..])",
            ],
        ),
        (
            "src/heic/mod.rs",
            vec!["self.base.checked_add(self.offset)"],
        ),
        (
            "src/heic/walk.rs",
            vec![
                "let id = cur.uint(if version >= 3 { 4 } else { 2 });",
                "if raw.usertype == Some(&XMP_UUID) {",
                "(Ctx::Udta, b\"RMKN\" | b\"SIGM\") => self.locate_tiff(raw),",
            ],
        ),
    ] {
        let src = std::fs::read_to_string(root().join(file)).expect("read");
        for needle in needles {
            assert_eq!(src.matches(needle).count(), 1, "{file}: needle `{needle}`");
        }
    }
    // The scan does catch a marker in a file named like a support file.
    let dir = TempDir::new("heic-marker-scan");
    let fake = dir.path().join("tests/support");
    std::fs::create_dir_all(&fake).expect("mkdir");
    for name in ["oracle.rs", "oracle_heic.rs"] {
        std::fs::write(fake.join(name), format!("let x = 1; {MARKER}\n")).expect("write");
    }
    let mut found = Vec::new();
    marker_hits(&fake, &["probe.rs"], &mut found, &mut Vec::new());
    assert_eq!(found.len(), 2, "{found:?}");
}

// ── SPEC-076: the read-succeeded check is red on an unreadable output ───────

/// The loader refuses a record whose reading is not read-succeeded: one
/// committed HEIC record, edited in memory to `# filetype: txt`, fails
/// `theirs_text`, naming the record and `txt`.
#[test]
fn red_replay_record_read_as_txt() {
    let name = "heic-exif-basic";
    let text = record_text(name);
    theirs_text(name, &text).expect("control: the committed record passes check_read");
    let edited = tools::set_header_line(&text, "filetype", Some("txt"));
    let err = theirs_text(name, &edited).expect_err("a record read as txt must fail check_read");
    assert!(
        err.contains("check_read") && err.contains(name) && err.contains("txt"),
        "{err}"
    );
}
