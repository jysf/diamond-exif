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

#[path = "support/oracle.rs"]
mod oracle;
#[path = "support/oracle_heic.rs"]
mod oracle_heic;
#[path = "support/oracle_png.rs"]
mod oracle_png;
#[path = "support/oracle_tiff.rs"]
mod oracle_tiff;
#[path = "support/tools.rs"]
mod tools;

use exif_core::heic::metadata::read_with;
use exif_core::tiff::Container;
use oracle::{Mismatch, SELECTORS};
use std::path::PathBuf;

const REQUIRE_VAR: &str = "DIAMOND_EXIF_REQUIRE_ORACLE";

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

fn record_path(name: &str) -> PathBuf {
    root()
        .join("tests/oracle-fixtures/exiftool")
        .join(format!("{name}.txt"))
}

fn read_record(name: &str) -> tools::Record {
    let path = record_path(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "cannot read {} ({e}; run `just oracle-record`)",
            path.display()
        )
    });
    tools::parse_record(&text).unwrap_or_else(|| panic!("{}: bad record header", path.display()))
}

/// The committed `heic_boxes` seeds, sorted by name.
fn heic_seed_files() -> Vec<(String, Vec<u8>)> {
    let dir = root().join("fuzz/seeds/heic_boxes");
    let mut out: Vec<(String, Vec<u8>)> = std::fs::read_dir(&dir)
        .expect("read seeds dir")
        .map(|e| {
            let path = e.expect("dir entry").path();
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            (name, std::fs::read(&path).expect("read seed"))
        })
        .collect();
    out.sort();
    out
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

fn note_version(test: &str, recorded: &str) {
    let live = tools::exiftool_version().unwrap_or_else(|e| format!("unknown ({e})"));
    println!("{test}: live exiftool {live}");
    if live != recorded {
        println!("NOTE {test}: live exiftool {live} differs from recorded {recorded}");
    }
}

fn recorded_version() -> String {
    read_record("heic-exif-basic").version
}

/// The ExifTool fields of a fixture's record (22: Exif, then regions).
fn theirs_fixture(name: &str) -> Vec<Option<String>> {
    let rec = read_record(name);
    tools::parse_fields(&oracle::heic_names(), &rec.stdout)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The ExifTool fields of a seed's record (20: Exif only), padded with the two
/// region slots as `None` so the 22-wide comparator applies.
fn theirs_seed(name: &str) -> Vec<Option<String>> {
    let rec = read_record(&format!("heic-seed-{name}"));
    let mut v = tools::parse_fields(&oracle::names(SELECTORS), &rec.stdout)
        .unwrap_or_else(|e| panic!("seed {name}: {e}"));
    v.extend(oracle::HEIC_REGION_SELECTORS.iter().map(|_| None));
    v
}

/// Our 22-wide reading of a fixture: all `None` when the input is not a HEIC at
/// all (`Err`).
fn ours_fixture(bytes: &[u8]) -> Vec<Option<String>> {
    let mut scratch = Vec::new();
    match read_with(bytes, &mut scratch) {
        Ok(m) => oracle::read_heic_all(&m),
        Err(_) => vec![None; SELECTORS.len() + oracle::HEIC_REGION_SELECTORS.len()],
    }
}

/// Our reading of a seed: the Exif selectors only (the seeds' packets need not
/// carry the compared tags).
fn ours_seed(bytes: &[u8]) -> Vec<Option<String>> {
    let mut scratch = Vec::new();
    let mut v = match read_with(bytes, &mut scratch) {
        Ok(m) => oracle::read_ours_heic(&m, SELECTORS),
        Err(_) => vec![None; SELECTORS.len()],
    };
    v.extend(oracle::HEIC_REGION_SELECTORS.iter().map(|_| None));
    v
}

fn describe(m: &[Mismatch]) -> String {
    m.iter()
        .map(|m| format!("{m}"))
        .collect::<Vec<_>>()
        .join("; ")
}

fn hand_built_names() -> Vec<String> {
    oracle_heic::fixtures()
        .into_iter()
        .map(|(n, _)| n)
        .collect()
}

/// [`oracle::compare_heic`] with the pin a wildcard divergence needs: ExifTool's
/// fields of the committed record of the same TIFF in a place both tools read.
fn compare(
    name: &str,
    ours: &[Option<String>],
    theirs: &[Option<String>],
) -> oracle::JpegComparison {
    let pin = oracle::heic_pin_record(name).map(theirs_fixture);
    oracle::compare_heic(name, ours, theirs, pin.as_deref())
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
        "heic-uuid-xmp",
        "heic-moov-udta-xmp",
        "heic-moov-trak-udta-xmp",
        "heic-moov-udta-gps-coordinates",
        "heic-moov-udta-meta-ilst-gps-coordinates",
        "heic-exif-iloc-v2-idat-two-boxes",
        "heic-exif-iloc-v1-idat-two-boxes",
        "heic-exif-iloc-v1-idat-two-boxes-23",
        "heic-moov-uuid-canon-cmt1",
        "heic-moov-uuid-canon-cmt1-beside-exif-item",
        "heic-moov-udta-rmkn",
        "heic-meta-keys-location-iso6709",
        "heic-moov-meta-ilst-xyz",
        "heic-moov-udta-at-xyz",
        "heic-moov-udta-loci",
        "heic-moov-trak-uuid-spherical-xmp",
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

// ── Replay (no tool needed) ────────────────────────────────────────────────

#[test]
fn replay_heic_records_are_clean_on_an_unmodified_reading() {
    let mut fixtures = 0usize;
    for (name, bytes) in oracle_heic::fixtures() {
        let cmp = compare(&name, &ours_fixture(&bytes), &theirs_fixture(&name));
        assert!(
            cmp.is_clean(),
            "{name}: unexplained [{}] stale {:?}",
            describe(&cmp.unexplained),
            cmp.stale
        );
        for m in &cmp.explained {
            println!("KNOWN DIVERGENCE {name} {}", m.selector);
        }
        fixtures += 1;
    }
    let mut seeds = 0usize;
    for (seed, bytes) in heic_seed_files() {
        let name = format!("heic-seed-{seed}");
        let rec = read_record(&name);
        assert!(
            rec.outcome.is_none() && oracle::not_run_divergence(&name).is_none(),
            "{name}: no HEIC seed is a not-run input (every one was probed and returned)"
        );
        let cmp = compare(&name, &ours_seed(&bytes), &theirs_seed(&seed));
        assert!(
            cmp.is_clean(),
            "{name}: unexplained [{}] stale {:?}",
            describe(&cmp.unexplained),
            cmp.stale
        );
        for m in &cmp.explained {
            println!("KNOWN DIVERGENCE {name} {}", m.selector);
        }
        seeds += 1;
    }
    assert_eq!(fixtures, oracle_heic::fixtures().len());
    assert_eq!(seeds, 223, "the committed heic_boxes seeds");
}

#[test]
fn replay_heic_headers_record_command_version_and_stderr() {
    let fixture_cmd = tools::exiftool_command_line(&oracle::heic_names());
    let seed_cmd = tools::exiftool_command_line(&oracle::names(SELECTORS));
    let mut all: Vec<(String, String, String)> = hand_built_names()
        .into_iter()
        .map(|n| (n.clone(), fixture_cmd.clone(), format!("fixture {n}")))
        .collect();
    all.extend(heic_seed_files().into_iter().map(|(n, _)| {
        (
            format!("heic-seed-{n}"),
            seed_cmd.clone(),
            format!("seed heic_boxes/{n}"),
        )
    }));
    let mut with_warnings = 0usize;
    for (name, cmd, source) in all {
        let rec = read_record(&name);
        assert_eq!(rec.command, cmd, "{name}: recorded command");
        assert_eq!(rec.source, source, "{name}: recorded source");
        assert_eq!(rec.version, "13.55", "{name}: recorded version");
        for line in &rec.stderr {
            assert!(
                line.starts_with("Warning: ") || line.starts_with("Error: "),
                "{name}: {line:?}"
            );
            assert!(
                !line.contains("/Users") && !line.contains("/tmp") && !line.contains("/var"),
                "{name}: the path leaked into {line:?}"
            );
        }
        if !rec.stderr.is_empty() {
            with_warnings += 1;
        }
    }
    assert!(
        with_warnings >= 10,
        "only {with_warnings} records have warnings"
    );
}

#[test]
fn the_heic_record_set_is_exactly_the_fixtures_and_the_seeds() {
    let dir = root().join("tests/oracle-fixtures/exiftool");
    let mut on_disk: Vec<String> = std::fs::read_dir(&dir)
        .expect("read records")
        .map(|e| {
            e.expect("dir entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|n| n.starts_with("heic-"))
        .collect();
    on_disk.sort();
    let mut want: Vec<String> = hand_built_names()
        .into_iter()
        .map(|n| format!("{n}.txt"))
        .collect();
    want.extend(
        heic_seed_files()
            .into_iter()
            .map(|(n, _)| format!("heic-seed-{n}.txt")),
    );
    // And the one extra record: ExifTool's warnings for the warning table.
    want.push(oracle_heic::WARNINGS_RECORD.to_string());
    want.sort();
    assert_eq!(on_disk, want);
}

/// Container independence, offline: every wrapped fixture's committed HEIC record
/// carries exactly the Exif fields (and no region field) of the committed record
/// of its bare TIFF, and our reading agrees bare and wrapped.
#[test]
fn container_independence_every_wrapped_fixture_reads_the_same_bare_and_in_heic() {
    let tiff_names = oracle::names(SELECTORS);
    for (tiff_name, tiff) in oracle_tiff::fixtures() {
        let bare_theirs = tools::parse_fields(&tiff_names, &read_record(tiff_name).stdout)
            .unwrap_or_else(|e| panic!("{tiff_name}: {e}"));
        let name = format!("heic-{tiff_name}");
        let heic_theirs = theirs_fixture(&name);
        assert_eq!(
            &heic_theirs[..SELECTORS.len()],
            &bare_theirs[..],
            "{name}: ExifTool's tags differ bare and in a HEIC"
        );
        assert!(
            heic_theirs[SELECTORS.len()..].iter().all(Option::is_none),
            "{name}: no region fields"
        );

        let bare = Container::parse(&tiff).unwrap_or_else(|e| panic!("{tiff_name}: {e:?}"));
        let bare_ours = oracle::read_ours(&bare, SELECTORS);
        let bytes = fixture(&name);
        let mut scratch = Vec::new();
        let meta = read_with(&bytes, &mut scratch).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let wrapped_ours = oracle::read_ours_heic(&meta, SELECTORS);
        assert_eq!(
            wrapped_ours, bare_ours,
            "{name}: our reading, bare vs in a HEIC"
        );
        let has = |v: &[Option<String>]| v.iter().map(Option::is_some).collect::<Vec<_>>();
        assert_eq!(has(&wrapped_ours), has(&bare_theirs), "{name}: tag set");
        assert!(oracle::diff(&bare_ours, &bare_theirs, SELECTORS).is_empty());
        assert!(
            compare(&name, &ours_fixture(&bytes), &heic_theirs).is_clean(),
            "{name}"
        );
    }
}

// ── Live (skip loudly without ExifTool) ────────────────────────────────────

/// Run ExifTool on `bytes` under the name `name` (a `.heic` temp file) with the
/// given selectors; returns (fields, stdout, recorded warnings).
fn live_run(
    name: &str,
    bytes: &[u8],
    selectors: &[&str],
) -> (Vec<Option<String>>, String, Vec<String>) {
    let path = tools::temp_file_with_ext(name, "heic", bytes).expect("temp file");
    let run = tools::run_exiftool_full(&path, selectors);
    let _ = std::fs::remove_file(&path);
    let (stdout, stderr) = run.unwrap_or_else(|e| panic!("{name}: {e}"));
    let fields = tools::parse_fields(selectors, &stdout).unwrap_or_else(|e| panic!("{name}: {e}"));
    (
        fields,
        stdout,
        oracle::heic_warning_lines(tools::warning_lines(&stderr, &path)),
    )
}

#[test]
fn live_container_independence_against_exiftool() {
    let test = "live_container_independence_against_exiftool";
    if !live_gate(test) {
        return;
    }
    note_version(test, &recorded_version());
    let names = oracle::names(SELECTORS);
    let mut compared = 0usize;
    for (tiff_name, tiff) in oracle_tiff::fixtures() {
        let bare_path = tools::temp_file_for(tiff_name, &tiff).expect("temp file");
        let bare = tools::run_exiftool(&bare_path, &names);
        let _ = std::fs::remove_file(&bare_path);
        let bare = bare.unwrap_or_else(|e| panic!("{tiff_name}: {e}"));

        let name = format!("heic-{tiff_name}");
        let (wrapped, _, _) = live_run(&name, &fixture(&name), &names);
        assert_eq!(wrapped, bare, "{name}: live ExifTool, bare vs in a HEIC");
        compared += wrapped.iter().filter(|v| v.is_some()).count();
    }
    println!("{test}: {compared} ExifTool values identical bare and in a HEIC");
    assert!(compared > 60, "only {compared} values");
}

#[test]
fn live_heic_parity_on_fixtures() {
    let test = "live_heic_parity_on_fixtures";
    if !live_gate(test) {
        return;
    }
    note_version(test, &recorded_version());
    let names = oracle::heic_names();
    let (mut compared, mut explained) = (0usize, 0usize);
    let mut failures: Vec<String> = Vec::new();
    for (name, bytes) in oracle_heic::fixtures() {
        let (theirs, stdout, warnings) = live_run(&name, &bytes, &names);
        let cmp = compare(&name, &ours_fixture(&bytes), &theirs);
        for m in &cmp.unexplained {
            failures.push(format!("{name}: {m}"));
        }
        for s in &cmp.stale {
            failures.push(s.clone());
        }
        explained += cmp.explained.len();
        compared += theirs.iter().filter(|t| t.is_some()).count();
        // The committed record is what the live tool prints today.
        let rec = read_record(&name);
        if rec.stdout != stdout || rec.stderr != warnings {
            failures.push(format!(
                "{name}: the committed record is stale (run `just oracle-record`): stdout {:?} vs \
                 {:?}, stderr {:?} vs {:?}",
                rec.stdout, stdout, rec.stderr, warnings
            ));
        }
    }
    println!(
        "{test}: {} fixtures, {compared} ExifTool values compared, {explained} explained by a \
         known divergence",
        oracle_heic::fixtures().len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn live_heic_parity_on_the_heic_seeds() {
    let test = "live_heic_parity_on_the_heic_seeds";
    if !live_gate(test) {
        return;
    }
    note_version(test, &recorded_version());
    let names = oracle::names(SELECTORS);
    let started = std::time::Instant::now();
    let (mut compared, mut explained) = (0usize, 0usize);
    let mut failures: Vec<String> = Vec::new();
    let seeds = heic_seed_files();
    for (seed, bytes) in &seeds {
        let name = format!("heic-seed-{seed}");
        // A `.heic` copy of the committed seed, alone, under the wall-clock
        // limit; a timeout is a failure, not a skip.
        let (mut theirs, stdout, warnings) = live_run(&name, bytes, &names);
        compared += theirs.iter().filter(|t| t.is_some()).count();
        theirs.extend(oracle::HEIC_REGION_SELECTORS.iter().map(|_| None));
        let cmp = compare(&name, &ours_seed(bytes), &theirs);
        for m in &cmp.unexplained {
            failures.push(format!("{name}: {m}"));
        }
        for s in &cmp.stale {
            failures.push(s.clone());
        }
        explained += cmp.explained.len();
        let rec = read_record(&name);
        if rec.stdout != stdout || rec.stderr != warnings {
            failures.push(format!("{name}: the committed record is stale"));
        }
    }
    println!(
        "{test}: {} seeds, {compared} ExifTool values compared, {explained} explained by a \
         known divergence, {:.1} s",
        seeds.len(),
        started.elapsed().as_secs_f64()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn run_self_without_exiftool(test: &str, require: bool) -> std::process::Output {
    let exe = std::env::current_exe().expect("current_exe");
    let mut cmd = std::process::Command::new(exe);
    cmd.args(["--exact", test, "--nocapture", "--test-threads=1"])
        .env("PATH", "/nonexistent-diamond-exif-path");
    if require {
        cmd.env(REQUIRE_VAR, "1");
    } else {
        cmd.env_remove(REQUIRE_VAR);
    }
    cmd.output().expect("spawn the test binary")
}

#[test]
fn live_heic_skip_is_loud_and_required_mode_fails() {
    for test in [
        "live_container_independence_against_exiftool",
        "live_heic_parity_on_fixtures",
        "live_heic_parity_on_the_heic_seeds",
    ] {
        let out = run_self_without_exiftool(test, false);
        // lossy-ok: not ExifTool output (the test binary re-running itself)
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success(),
            "{test}: should pass when skipped\n{stdout}"
        );
        assert!(
            stdout.contains(&format!("SKIP {test}")) && stdout.contains("exiftool not on PATH"),
            "{test}: expected a SKIP line, got:\n{stdout}"
        );
        let out = run_self_without_exiftool(test, true);
        let both = format!(
            "{}{}",
            // lossy-ok: not ExifTool output (the test binary re-running itself)
            String::from_utf8_lossy(&out.stdout),
            // lossy-ok: not ExifTool output (the test binary re-running itself)
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            !out.status.success(),
            "{test}: {REQUIRE_VAR}=1 must fail\n{both}"
        );
        assert!(
            both.contains(&format!(
                "{test}: exiftool is not on PATH and {REQUIRE_VAR}=1"
            )),
            "{test}: failed, but not with the required-mode message\n{both}"
        );
    }
}

// ── Measured behaviour (written from the committed records) ────────────────

fn named(m: &[Mismatch]) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = m.iter().map(|m| m.selector).collect();
    v.sort_unstable();
    v
}

/// The index of a selector by its ExifTool spelling.
fn index_of(selector: &str) -> usize {
    oracle::heic_names()
        .iter()
        .position(|n| *n == selector)
        .unwrap_or_else(|| panic!("{selector} is not a HEIC selector"))
}

/// Compare one fixture, ours against its record, and require it clean.
fn assert_clean(name: &str) {
    let cmp = compare(name, &ours_fixture(&fixture(name)), &theirs_fixture(name));
    assert!(
        cmp.is_clean(),
        "{name}: unexplained [{}] stale {:?}",
        describe(&cmp.unexplained),
        cmp.stale
    );
}

fn issue_kind(e: &exif_core::Error) -> String {
    let d = format!("{e:?}");
    d.split([' ', '{', '('])
        .next()
        .unwrap_or_default()
        .to_string()
}

fn run_length(items: &[String]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < items.len() {
        let mut j = i;
        while j < items.len() && items[j] == items[i] {
            j += 1;
        }
        if j - i > 1 {
            out.push(format!("{}*{}", items[i], j - i));
        } else {
            out.push(items[i].clone());
        }
        i = j;
    }
    out.join(",")
}

/// Our HEIC-layer issue kinds (the walk's and the extraction's), run-length
/// encoded, in report order.
fn our_heic_issue_kinds(bytes: &[u8]) -> String {
    let mut scratch = Vec::new();
    match read_with(bytes, &mut scratch) {
        Ok(m) => run_length(
            &m.heic_issues()
                .iter()
                .map(|i| issue_kind(i.error()))
                .collect::<Vec<_>>(),
        ),
        Err(e) => format!("fatal:{}", issue_kind(&e)),
    }
}

/// Our Exif block states, run-length encoded.
fn our_block_states(bytes: &[u8]) -> String {
    let mut scratch = Vec::new();
    match read_with(bytes, &mut scratch) {
        Ok(m) => run_length(
            &m.exif_blocks()
                .iter()
                .map(|b| match b.container() {
                    Ok(c) if c.issues().is_empty() => "ok".to_string(),
                    Ok(c) => format!("issues={}", c.issues().len()),
                    Err(_) => "fatal".to_string(),
                })
                .collect::<Vec<_>>(),
        ),
        Err(_) => "-".to_string(),
    }
}

/// Our 20 Exif values of `tiff_full(v)` read bare.
fn bare_full(v: u16) -> Vec<Option<String>> {
    let tiff = oracle_tiff::tiff_full(v);
    let c = Container::parse(&tiff).expect("a TIFF");
    oracle::read_ours(&c, SELECTORS)
}

/// The several-Exif rule, measured (M1 to M3; records `heic-two-exif-ab`, `-ba`,
/// `-ids-out-of-order`): two full blocks that differ in every selector. The winner
/// is PER SELECTOR and by item ID: the first item wins `ImageWidth`, `ImageHeight`,
/// `Orientation` and `XResolution`, the last wins the other 16. It is exactly
/// WebP's rule and not PNG's (first block only).
#[test]
fn several_exif_model_is_per_selector_by_item_id_and_pinned() {
    let same = |a: &Option<String>, b: &Option<String>| match (a, b) {
        (Some(x), Some(y)) => {
            x == y
                || matches!((x.parse::<f64>(), y.parse::<f64>()),
                    (Ok(p), Ok(q)) if (p - q).abs() < 1e-9)
        }
        (None, None) => true,
        _ => false,
    };
    let (one, two) = (bare_full(1), bare_full(2));
    let names = oracle::names(SELECTORS);
    let mut first_wins: Vec<&str> = Vec::new();
    // `ids-out-of-order` lists ID 3 (block 1) before ID 2 (block 2): by ID the
    // order is block 2 then block 1, the same as `two-exif-ba`.
    let cases = [
        ("heic-two-exif-ab", &one, &two),
        ("heic-two-exif-ba", &two, &one),
        ("heic-two-exif-ids-out-of-order", &two, &one),
    ];
    for (i, sel) in names.iter().enumerate() {
        assert!(
            one[i].is_some() && two[i].is_some() && one[i] != two[i],
            "{sel}: the two blocks must each read and differ"
        );
        for (name, first, last) in cases {
            let theirs = &theirs_fixture(name)[i];
            assert!(
                same(theirs, &first[i]) || same(theirs, &last[i]),
                "{name} {sel}: ExifTool printed {theirs:?}, neither {:?} nor {:?}",
                first[i],
                last[i]
            );
            assert!(
                same(&ours_fixture(&fixture(name))[i], theirs),
                "{name} {sel}"
            );
        }
        let a = &theirs_fixture("heic-two-exif-ab")[i];
        let b = &theirs_fixture("heic-two-exif-ba")[i];
        if same(a, &one[i]) && same(b, &two[i]) {
            first_wins.push(sel);
        } else {
            assert!(
                same(a, &two[i]) && same(b, &one[i]),
                "{sel}: ExifTool is not first or last"
            );
        }
        // Item-ID order, not file order.
        assert!(
            same(
                &theirs_fixture("heic-two-exif-ids-out-of-order")[i],
                &theirs_fixture("heic-two-exif-ba")[i]
            ),
            "{sel}: ID order"
        );
    }
    assert_eq!(first_wins, oracle::WEBP_FIRST_BLOCK_WINS, "first-wins set");
    assert_eq!(first_wins.len(), 4);
    for name in [
        "heic-two-exif-ab",
        "heic-two-exif-ba",
        "heic-two-exif-ids-out-of-order",
    ] {
        assert_clean(name);
        let bytes = fixture(name);
        assert_eq!(our_heic_issue_kinds(&bytes), "ExtraExif", "{name}");
        let mut scratch = Vec::new();
        let meta = read_with(&bytes, &mut scratch).expect("a HEIC");
        assert_eq!(meta.exif_blocks().len(), 2, "{name}");
        // The library hands over the blocks in item-ID order.
        let ids: Vec<u32> = meta
            .exif_blocks()
            .iter()
            .filter_map(|b| b.item_id())
            .collect();
        assert_eq!(ids, vec![2, 3], "{name}: item-ID order");
    }
}

#[test]
fn exif_item_header_rules_agree() {
    let make = index_of("IFD0:Make");
    // H1 to H2 and H5: read by both. H5 (no offset field) is read with an issue.
    for (name, issues) in [
        ("heic-exif-basic", ""),
        ("heic-exif-camera-prefix", ""),
        ("heic-exif-offset-4", ""),
        ("heic-exif-no-offset", "MissingExifOffset"),
    ] {
        assert!(theirs_fixture(name)[make].is_some(), "{name}: ExifTool");
        assert!(ours_fixture(&fixture(name))[make].is_some(), "{name}: ours");
        assert_eq!(our_heic_issue_kinds(&fixture(name)), issues, "{name}");
        assert_clean(name);
    }
    // H3: both read nothing; ours is a block whose TIFF failed.
    let name = "heic-exif-prefix-plus-junk";
    assert!(theirs_fixture(name).iter().all(Option::is_none), "{name}");
    assert!(ours_fixture(&fixture(name)).iter().all(Option::is_none));
    assert_eq!(our_block_states(&fixture(name)), "fatal", "{name}");
    assert_clean(name);
    // H4: an offset past the item: no block at all.
    let name = "heic-exif-offset-past-item";
    assert!(theirs_fixture(name).iter().all(Option::is_none), "{name}");
    assert_eq!(our_block_states(&fixture(name)), "", "{name}");
    assert_eq!(
        our_heic_issue_kinds(&fixture(name)),
        "ExifOffsetOutOfRange",
        "{name}"
    );
    assert_clean(name);
}

/// The four sips + ExifTool files that carry every selector agree on all 22, in
/// both byte orders, on the other values, and tiled, with no divergence.
#[test]
fn real_encoder_files_agree_on_every_selector() {
    let xmp = index_of("XMP-xmp:CreatorTool");
    let icc = index_of("ICC-header:ProfileFileSignature");
    for name in [
        "heic-file-sips-full-ii",
        "heic-file-sips-full-mm",
        "heic-file-sips-other-ii",
        "heic-file-sips-grid-full",
    ] {
        let theirs = theirs_fixture(name);
        let ours = ours_fixture(&fixture(name));
        assert!(
            theirs[..SELECTORS.len()].iter().all(Option::is_some),
            "{name}: ExifTool reads all 20"
        );
        assert!(theirs[xmp].is_some() && theirs[icc].is_none(), "{name}");
        let cmp = compare(name, &ours, &theirs);
        assert!(
            cmp.is_clean() && cmp.explained.is_empty(),
            "{name}: no divergence allowed: {} {:?}",
            describe(&cmp.unexplained),
            cmp.stale
        );
        assert!(
            oracle::KNOWN_DIVERGENCES.iter().all(|d| d.fixture != name),
            "{name}"
        );
        // 20 values and an XMP region, no issue.
        assert_eq!(ours.iter().filter(|v| v.is_some()).count(), 21, "{name}");
        assert_eq!(our_heic_issue_kinds(&fixture(name)), "", "{name}");
    }
    // The values themselves: the byte orders carry the same values, `other` has others.
    let ii = ours_fixture(&fixture("heic-file-sips-full-ii"));
    let mm = ours_fixture(&fixture("heic-file-sips-full-mm"));
    let other = ours_fixture(&fixture("heic-file-sips-other-ii"));
    assert_eq!(ii, mm);
    assert_ne!(ii[..SELECTORS.len()], other[..SELECTORS.len()]);
    // The other two real files.
    for name in [
        "heic-file-sips-bare",
        "heic-file-sips-xmp-only",
        "heic-file-sips-exif-removed",
    ] {
        assert_clean(name);
    }
    // R6: the Exif item is emptied. ExifTool is silent, we say `EmptyItem`.
    let name = "heic-file-sips-exif-removed";
    assert_eq!(our_heic_issue_kinds(&fixture(name)), "EmptyItem");
    assert!(theirs_fixture(name)[xmp].is_some());
}

#[test]
fn region_presence_xmp_and_icc_agree_with_exiftool() {
    let xmp = index_of("XMP-xmp:CreatorTool");
    let icc = index_of("ICC-header:ProfileFileSignature");
    for (name, has_xmp, has_icc) in [
        ("heic-xmp-basic", true, false),
        ("heic-xmp-deflate", true, false),
        ("heic-xmp-in-idat", true, false),
        ("heic-xmp-past-eof", true, false),
        ("heic-icc-valid", false, true),
        ("heic-icc-rICC", false, true),
        ("heic-icc-two-profiles", false, true),
        ("heic-exif-xmp-icc", true, true),
        ("heic-exif-basic", false, false),
        ("heic-file-sips-xmp-only", true, false),
    ] {
        let theirs = theirs_fixture(name);
        assert_eq!(theirs[xmp].is_some(), has_xmp, "{name}: ExifTool XMP");
        assert_eq!(theirs[icc].is_some(), has_icc, "{name}: ExifTool ICC");
        let ours = ours_fixture(&fixture(name));
        assert_eq!(ours[xmp].is_some(), has_xmp, "{name}: our XMP");
        assert_eq!(ours[icc].is_some(), has_icc, "{name}: our ICC");
        assert_clean(name);
    }
}

#[test]
fn empty_regions_never_count_as_present() {
    let xmp = index_of("XMP-xmp:CreatorTool");
    let icc = index_of("ICC-header:ProfileFileSignature");
    for (name, idx) in [("heic-xmp-empty-item", xmp), ("heic-icc-empty", icc)] {
        // The library locates nothing for an empty item or an empty profile ...
        let bytes = fixture(name);
        let mut scratch = Vec::new();
        let meta = read_with(&bytes, &mut scratch).expect("a HEIC");
        assert!(meta.regions().is_empty(), "{name}: located regions");
        // ... and neither it nor ExifTool counts one.
        assert!(ours_fixture(&bytes)[idx].is_none(), "{name}: ours");
        assert!(theirs_fixture(name)[idx].is_none(), "{name}: theirs");
        assert_clean(name);
    }
}

// ── Divergences ────────────────────────────────────────────────────────────

const READS_MORE: &str = "heic-dec026-reads-more";
const READS_LESS: &str = "heic-dec026-reads-less-counted";
const TIFF_GAP: &str = "heic-tiff-ifd-without-next-pointer";
const XMP_OUTSIDE: &str = "heic-xmp-outside-items";
const QT_GPS_OUTSIDE: &str = "heic-quicktime-gps-outside-items";
const QT_EXIF_OUTSIDE: &str = "heic-quicktime-exif-outside-items";
const IDAT_COLLISION: &str = "heic-exiftool-idat-address-collision";

/// The reads-less divergences that are NOT counted by `unread_items()`, by name,
/// each with the spec that removes it. Anything else where ExifTool reads more must
/// be counted. `(fixture, question id, the spec that removes it)`.
const UNCOUNTED: &[(&str, &str, &str)] = &[
    ("heic-ifd0-without-next-pointer", TIFF_GAP, "SPEC-066"),
    ("heic-uuid-xmp", XMP_OUTSIDE, "SPEC-067"),
    ("heic-moov-udta-xmp", XMP_OUTSIDE, "SPEC-067"),
    ("heic-moov-trak-udta-xmp", XMP_OUTSIDE, "SPEC-067"),
    ("heic-moov-udta-gps-coordinates", QT_GPS_OUTSIDE, "SPEC-067"),
    (
        "heic-moov-udta-meta-ilst-gps-coordinates",
        QT_GPS_OUTSIDE,
        "SPEC-067",
    ),
    // Verify round 3: one pinned shape per family of places outside the items.
    ("heic-moov-uuid-canon-cmt1", QT_EXIF_OUTSIDE, "SPEC-067"),
    (
        "heic-moov-uuid-canon-cmt1-beside-exif-item",
        QT_EXIF_OUTSIDE,
        "SPEC-067",
    ),
    ("heic-moov-udta-rmkn", QT_EXIF_OUTSIDE, "SPEC-067"),
    (
        "heic-meta-keys-location-iso6709",
        QT_GPS_OUTSIDE,
        "SPEC-067",
    ),
    ("heic-moov-meta-ilst-xyz", QT_GPS_OUTSIDE, "SPEC-067"),
    ("heic-moov-udta-at-xyz", QT_GPS_OUTSIDE, "SPEC-067"),
    ("heic-moov-udta-loci", QT_GPS_OUTSIDE, "SPEC-067"),
    ("heic-moov-trak-uuid-spherical-xmp", XMP_OUTSIDE, "SPEC-067"),
];

/// Every `KNOWN_DIVERGENCES` entry of a HEIC fixture or seed.
fn heic_entries() -> Vec<&'static oracle::Divergence> {
    oracle::KNOWN_DIVERGENCES
        .iter()
        .filter(|d| d.fixture.starts_with("heic-"))
        .collect()
}

/// `(ours, theirs)` for a fixture, or a seed (`heic-seed-<name>`).
fn readings(name: &str) -> (Vec<Option<String>>, Vec<Option<String>>) {
    match name.strip_prefix("heic-seed-") {
        Some(seed) => {
            let bytes = heic_seed_files()
                .into_iter()
                .find(|(n, _)| n == seed)
                .map(|(_, b)| b)
                .unwrap_or_else(|| panic!("no seed {seed}"));
            (ours_seed(&bytes), theirs_seed(seed))
        }
        None => (ours_fixture(&fixture(name)), theirs_fixture(name)),
    }
}

fn input_bytes(name: &str) -> Vec<u8> {
    match name.strip_prefix("heic-seed-") {
        Some(seed) => heic_seed_files()
            .into_iter()
            .find(|(n, _)| n == seed)
            .map(|(_, b)| b)
            .unwrap_or_else(|| panic!("no seed {seed}")),
        None => fixture(name),
    }
}

/// Every divergence is tracked: its `question_id` is a question in
/// `guidance/questions.yaml` (process rule 2 of SPEC-011).
#[test]
fn every_known_divergence_has_a_question_entry() {
    let questions = std::fs::read_to_string(root().join("guidance/questions.yaml"))
        .expect("read guidance/questions.yaml");
    let entries = heic_entries();
    assert!(!entries.is_empty());
    for d in &entries {
        assert!(
            questions.contains(&format!("- id: {}\n", d.question_id)),
            "{} {}: no question `{}` in guidance/questions.yaml",
            d.fixture,
            d.selector,
            d.question_id
        );
        assert!(!d.command.is_empty() && !d.measured_stdout.is_empty() && !d.right_side.is_empty());
        assert_eq!(d.exiftool_version, "13.55");
        // The recorded command is the one the records carry.
        let want = if d.fixture.starts_with("heic-seed-") {
            tools::exiftool_command_line(&oracle::names(SELECTORS))
        } else {
            tools::exiftool_command_line(&oracle::heic_names())
        };
        assert_eq!(d.command, want, "{}: command", d.fixture);
        assert_eq!(read_record(d.fixture).command, d.command, "{}", d.fixture);
    }
    // The ones the spec names are present, with the fixtures it names.
    for (id, fixture) in [
        ("heic-icc-profile-not-validated", "heic-icc-junk"),
        ("heic-icc-profile-not-validated", "heic-icc-stub-132"),
        ("heic-icc-profile-not-validated", "heic-icc-header-only"),
        ("heic-xmp-content-not-parsed", "heic-xmp-garbage"),
        ("heic-xmp-content-not-parsed", "heic-xmp-cut-to-40"),
        ("heic-xmp-content-not-parsed", "heic-file-sips-exif-xmp"),
        (READS_MORE, "heic-dup-infe-exif-then-mime"),
        (READS_MORE, "heic-dup-infe-mime-then-exif"),
        (READS_MORE, "heic-exif-zero-extent-first"),
        (READS_MORE, "heic-exif-zero-extent-between"),
        (READS_MORE, "heic-exif-first-extent-past-eof"),
        (READS_MORE, "heic-seed-item-s10-exif-first"),
        (READS_MORE, "heic-seed-item-s10-mime-first"),
        (READS_MORE, "heic-seed-item-z4-zero-extent-between"),
        (READS_MORE, "heic-seed-item-z6-first-extent-past-eof"),
        (READS_MORE, "heic-seed-item-z8-first-extent-length-0"),
        (READS_LESS, "heic-exif-17-items-gps-last"),
        (READS_LESS, "heic-exif-extent-twice"),
        (READS_LESS, "heic-seed-item-v5-17-valid-gps-last"),
        (READS_LESS, "heic-seed-item-v7-exif-extent-twice"),
        (READS_LESS, "heic-seed-item-v8-issue-cap-hides-the-flag"),
        (TIFF_GAP, "heic-ifd0-without-next-pointer"),
        (XMP_OUTSIDE, "heic-uuid-xmp"),
        (XMP_OUTSIDE, "heic-moov-udta-xmp"),
        (XMP_OUTSIDE, "heic-moov-trak-udta-xmp"),
        (QT_GPS_OUTSIDE, "heic-moov-udta-gps-coordinates"),
        (QT_GPS_OUTSIDE, "heic-moov-udta-meta-ilst-gps-coordinates"),
        (QT_EXIF_OUTSIDE, "heic-moov-uuid-canon-cmt1"),
        (
            QT_EXIF_OUTSIDE,
            "heic-moov-uuid-canon-cmt1-beside-exif-item",
        ),
        (QT_EXIF_OUTSIDE, "heic-moov-udta-rmkn"),
        (QT_GPS_OUTSIDE, "heic-meta-keys-location-iso6709"),
        (QT_GPS_OUTSIDE, "heic-moov-meta-ilst-xyz"),
        (QT_GPS_OUTSIDE, "heic-moov-udta-at-xyz"),
        (QT_GPS_OUTSIDE, "heic-moov-udta-loci"),
        (XMP_OUTSIDE, "heic-moov-trak-uuid-spherical-xmp"),
        (IDAT_COLLISION, "heic-exif-iloc-v2-idat-two-boxes"),
        (IDAT_COLLISION, "heic-exif-iloc-v1-idat-two-boxes-23"),
    ] {
        assert!(
            entries
                .iter()
                .any(|d| d.question_id == id && d.fixture == fixture),
            "missing divergence {id} on {fixture}"
        );
    }
}

#[test]
fn a_divergence_that_stops_being_one_fails() {
    let mut names: Vec<&str> = heic_entries().iter().map(|d| d.fixture).collect();
    names.dedup();
    names.sort_unstable();
    names.dedup();
    for name in names {
        let (ours, theirs) = readings(name);
        let honest = compare(name, &ours, &theirs);
        assert!(
            honest.is_clean() && !honest.explained.is_empty(),
            "{name}: {honest:?}"
        );
        // Flip: ExifTool is made to agree with us (as if it were fixed).
        let flipped = compare(name, &ours, &ours);
        assert!(!flipped.is_clean(), "{name}: the list must not rot");
        assert!(!flipped.stale.is_empty(), "{name}");
        // The same difference on a fixture with NO entry is just a failure.
        let stranger = compare("heic-exif-basic", &ours, &theirs);
        assert!(
            !stranger.unexplained.is_empty(),
            "{name}: not covered elsewhere"
        );
    }
}

/// Reads-less is always counted: for every pinned divergence where ExifTool reads
/// a selector we do not (or reads another value), `unread_items()` is not zero on
/// our reading. The exceptions are the named [`UNCOUNTED`] ones, each beside the
/// spec that removes it: SPEC-066's TIFF-engine gap, and SPEC-067's Exif, XMP and
/// GPS outside the items (see the table for the places). The other direction:
/// where we read more, ExifTool reads nothing for that selector.
#[test]
fn every_divergence_where_exiftool_reads_more_is_counted_in_unread_items() {
    let (mut less, mut more, mut gap) = (0usize, 0usize, 0usize);
    let mut uncounted_seen: Vec<&str> = Vec::new();
    let mut names: Vec<&str> = heic_entries().iter().map(|d| d.fixture).collect();
    names.sort_unstable();
    names.dedup();
    for name in names {
        let (ours, theirs) = readings(name);
        let mut scratch = Vec::new();
        let unread = read_with(&input_bytes(name), &mut scratch)
            .map(|m| m.unread_items() + m.unread_boxes())
            .unwrap_or(0);
        let cmp = compare(name, &ours, &theirs);
        assert!(cmp.is_clean(), "{name}");
        for m in &cmp.explained {
            let entry = heic_entries()
                .into_iter()
                .find(|e| {
                    e.fixture == name
                        && (e.selector == m.selector
                            || (e.selector == oracle::EXIF_ANY
                                && m.ours.is_some()
                                && m.theirs.is_none())
                            || (e.selector == oracle::EXIF_UNREAD
                                && m.ours.is_none()
                                && m.theirs.is_some()))
                })
                .unwrap_or_else(|| panic!("{name} {}: no entry", m.selector));
            if m.theirs.is_some() && m.ours != m.theirs {
                if let Some((_, _, spec)) = UNCOUNTED
                    .iter()
                    .find(|(f, q, _)| *f == name && *q == entry.question_id)
                {
                    // A named exception: nothing is counted, and the spec that
                    // removes it is beside it in UNCOUNTED.
                    assert_eq!(unread, 0, "{name}: uncounted until {spec}");
                    uncounted_seen.push(name);
                    gap += 1;
                } else {
                    assert!(
                        unread > 0,
                        "{name} {}: ExifTool reads more, unread_items() is 0",
                        m.selector
                    );
                    less += 1;
                }
            } else {
                // We read more: ExifTool prints nothing for the selector.
                assert!(m.theirs.is_none() && m.ours.is_some(), "{name}");
                more += 1;
            }
            match entry.question_id {
                READS_MORE => assert!(m.theirs.is_none(), "{name} {}", m.selector),
                READS_LESS => assert!(unread > 0, "{name}: reads-less is counted"),
                _ => {}
            }
        }
    }
    // SPEC-066: 3 selectors of one fixture. SPEC-067: 1 selector on each of the 3
    // XMP fixtures, and 2 (latitude and longitude) on each of the 2 GPS ones; then
    // the verify round 3 families: 20 selectors (Canon `CMT1`), 16 (`CMT1` beside
    // an Exif item: the four first-block-wins ones agree), 20 (`RMKN`), 2 + 2 + 1 +
    // 2 (the GPS pair in a `keys`/`ilst` of the `meta`, a plain `moov/meta`,
    // `@xyz` which prints only a latitude, and `loci`), and 1 (`CreatorTool` in a
    // `trak/uuid`).
    // SPEC-067 (red): only SPEC-066's three selectors stay uncounted; the full
    // count of reads-less selectors is set when the walker lands.
    assert_eq!(
        gap, 3,
        "uncounted selectors: SPEC-066's alone (less {less})"
    );
    uncounted_seen.sort_unstable();
    uncounted_seen.dedup();
    let mut named_ones: Vec<&str> = UNCOUNTED.iter().map(|(f, _, _)| *f).collect();
    named_ones.sort_unstable();
    assert_eq!(
        uncounted_seen, named_ones,
        "every named exception is exercised, and nothing else is uncounted"
    );
    assert!(more >= 100, "{more} reads-more selectors");
}

// ── The warning table ──────────────────────────────────────────────────────

/// `(fixture, our HEIC-layer issue kinds, our Exif block states, substrings of
/// ExifTool's warnings: exactly one line each)`. Where ExifTool is silent and we
/// are not, or the reverse, the row says so.
const WARNING_TABLE: &[(&str, &str, &str, &[&str])] = &[
    // H4: an offset past the item. Both sides warn, neither reads.
    (
        "heic-exif-offset-past-item",
        "ExifOffsetOutOfRange",
        "",
        &["Invalid EXIF header"],
    ),
    // H5: no offset field. Both sides warn and both read.
    (
        "heic-exif-no-offset",
        "MissingExifOffset",
        "ok",
        &["Missing Exif header"],
    ),
    // H1, H2: read by both, silent on both.
    ("heic-exif-camera-prefix", "", "ok", &[]),
    ("heic-exif-offset-4", "", "ok", &[]),
    // H3: both read nothing; ours is a failed block, ExifTool is silent.
    ("heic-exif-prefix-plus-junk", "", "fatal", &[]),
    // Two Exif items: we say `ExtraExif`, ExifTool is silent.
    ("heic-two-exif-ab", "ExtraExif", "ok*2", &[]),
    // M3: IDs out of order. ExifTool warns; we only say `ExtraExif`.
    (
        "heic-two-exif-ids-out-of-order",
        "ExtraExif",
        "ok*2",
        &["Item info entries are out of order"],
    ),
    // R6: the emptied Exif item. We say `EmptyItem`, ExifTool is silent.
    ("heic-file-sips-exif-removed", "EmptyItem", "", &[]),
    // C2: ExifTool is louder, it validates what we only locate.
    (
        "heic-icc-junk",
        "",
        "",
        &["Bad length ICC_Profile (length 16843009)"],
    ),
    (
        "heic-icc-stub-132",
        "",
        "",
        &["Bad length ICC_Profile (length 0)"],
    ),
    (
        "heic-icc-header-only",
        "",
        "",
        &["Bad length ICC_Profile (length 161)"],
    ),
    // X1: an extent 200 bytes past the end of the file. We say `ExtentOutOfRange`;
    // ExifTool is silent (the file itself is whole) and reads the packet.
    ("heic-xmp-past-eof", "ExtentOutOfRange", "", &[]),
    // X2: the file is cut inside the packet: both warn.
    (
        "heic-xmp-cut-to-40",
        "ExtentOutOfRange,Truncated",
        "",
        &["[minor] Empty XMP", "Truncated 'mdat' data"],
    ),
    // Garbage XMP: ExifTool is louder.
    ("heic-xmp-garbage", "", "", &["[minor] Empty XMP"]),
    // A `meta` cut short: both warn.
    (
        "heic-meta-truncated",
        "Truncated",
        "",
        &["Truncated 'meta' data"],
    ),
    // A brand that is not `heic`: ExifTool says nothing, we read it.
    ("heic-brand-avif", "", "ok", &[]),
    // Clean on both sides.
    ("heic-exif-basic", "", "ok", &[]),
    ("heic-xmp-basic", "", "", &[]),
    ("heic-icc-valid", "", "", &[]),
    ("heic-xmp-deflate", "", "", &[]),
    // An empty Exif item: we say `EmptyItem`, ExifTool is silent.
    ("heic-exif-empty-item", "EmptyItem", "", &[]),
    // DEC-026 differences: ExifTool's own warnings beside our issues.
    (
        "heic-dup-infe-exif-then-mime",
        "DuplicateItem",
        "ok",
        &["Item info entries are out of order", "[minor] Empty XMP"],
    ),
    ("heic-exif-zero-extent-first", "", "ok", &[]),
    (
        "heic-exif-zero-extent-between",
        "",
        "ok",
        &["Bad ExifIFD directory", "Bad GPSInfo SubDirectory start"],
    ),
    (
        "heic-exif-first-extent-past-eof",
        "ExtentOutOfRange",
        "ok",
        &[],
    ),
    (
        "heic-exif-17-items-gps-last",
        "ExtraExif*15,TooManyExifBlocks",
        "ok*16",
        &[],
    ),
    ("heic-exif-extent-twice", "ItemTooLarge", "", &[]),
    // SPEC-066's shape: ExifTool reads it silently, our block fails.
    ("heic-ifd0-without-next-pointer", "", "fatal", &[]),
    // The address collision: ExifTool warns and prints no ExifIFD selector, we read
    // all 20 and say nothing. The v1 17-byte layout control is silent on both sides.
    (
        "heic-exif-iloc-v2-idat-two-boxes",
        "",
        "ok",
        &["ExifIFD pointer references previous EXIF directory"],
    ),
    ("heic-exif-iloc-v1-idat-two-boxes", "", "ok", &[]),
    // The same collision with iloc v1, which needs a 23-byte first idat: the
    // trigger is the layout, not the version.
    (
        "heic-exif-iloc-v1-idat-two-boxes-23",
        "",
        "ok",
        &["ExifIFD pointer references previous EXIF directory"],
    ),
];

/// The committed warning record: `## name` sections of ExifTool's
/// `[group] Warning : text` lines.
fn recorded_warnings(section: &str) -> Vec<String> {
    let text = std::fs::read_to_string(record_path("heic-warnings")).unwrap_or_else(|e| {
        panic!("cannot read heic-warnings.txt ({e}); run `just oracle-record`")
    });
    let mut in_section = false;
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("## ") {
            in_section = name == section;
        } else if in_section && !line.is_empty() {
            out.push(line.to_string());
        }
    }
    out
}

#[test]
fn warning_table_pins_our_issue_kinds_beside_exiftools_warnings() {
    // The recorded set is exactly the table's fixtures, in the table's order.
    let text = std::fs::read_to_string(record_path("heic-warnings")).expect("heic-warnings.txt");
    let sections: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("## ")).collect();
    let rows: Vec<&str> = WARNING_TABLE.iter().map(|r| r.0).collect();
    assert_eq!(
        sections, rows,
        "heic-warnings.txt must hold the table's fixtures"
    );
    assert_eq!(
        rows,
        oracle_heic::WARNING_FIXTURES,
        "the recorder's list is the table"
    );
    let header = tools::parse_record(&text).expect("header");
    assert_eq!(header.version, "13.55");

    for (name, ours_kinds, blocks, warnings) in WARNING_TABLE {
        let bytes = fixture(name);
        assert_eq!(
            &our_heic_issue_kinds(&bytes),
            ours_kinds,
            "{name}: our HEIC-layer issues"
        );
        assert_eq!(&our_block_states(&bytes), blocks, "{name}: our Exif blocks");
        let theirs = recorded_warnings(name);
        assert_eq!(
            theirs.len(),
            warnings.len(),
            "{name}: ExifTool printed {theirs:?}"
        );
        for sub in *warnings {
            assert!(
                theirs.iter().any(|l| l.contains(sub)),
                "{name}: ExifTool printed {theirs:?}, expected a line with {sub:?}"
            );
        }
    }
}

/// The Exif item in a second `meta` is read by both sides (we add `ExtraMeta`).
#[test]
fn exif_in_a_second_meta_is_read_by_both() {
    let name = "heic-exif-in-second-meta";
    assert!(theirs_fixture(name)[..SELECTORS.len()]
        .iter()
        .all(Option::is_some));
    assert_eq!(our_heic_issue_kinds(&fixture(name)), "ExtraMeta");
    assert_clean(name);
}

// ── Replay-and-perturb ─────────────────────────────────────────────────────

/// A committed record's ExifTool fields with field `i` changed to `value` (`None`
/// is ExifTool printing `-`), re-parsed from the record's own stdout text.
fn perturbed_record(name: &str, i: usize, value: Option<&str>) -> Vec<Option<String>> {
    let rec = read_record(name);
    let line = rec.stdout.strip_suffix('\n').unwrap_or(&rec.stdout);
    let mut fields: Vec<String> = line.split('\t').map(str::to_string).collect();
    fields[i] = value.unwrap_or("-").to_string();
    let text = format!("{}\n", fields.join("\t"));
    tools::parse_fields(&oracle::heic_names(), &text).expect("a perturbed record parses")
}

/// Replay-and-perturb: for every field of a committed record, change exactly that
/// field of the RECORD (a value, or, for a region, whether ExifTool printed one)
/// and require the comparison to go red naming exactly that selector. Control
/// first: the unmodified record is clean. Fixtures with a pinned divergence are
/// left out (their reading is by design not equal to the record).
#[test]
fn oracle_names_the_one_field_perturbed_in_a_heic_record() {
    let mut perturbed_fields = 0usize;
    let mut norms_seen: Vec<std::mem::Discriminant<oracle::Norm>> = Vec::new();
    for (name, bytes) in oracle_heic::fixtures() {
        if oracle::KNOWN_DIVERGENCES.iter().any(|d| d.fixture == name) {
            continue;
        }
        let theirs = theirs_fixture(&name);
        let ours = ours_fixture(&bytes);
        // Control: the record, unmodified, is clean.
        assert!(compare(&name, &ours, &theirs).is_clean(), "control {name}");
        for (i, v) in theirs.iter().enumerate() {
            let Some(v) = v else { continue };
            let new = if i < SELECTORS.len() {
                norms_seen.push(std::mem::discriminant(&SELECTORS[i].norm));
                oracle::perturb(SELECTORS[i].norm, v)
            } else {
                // ExifTool printed a region field: the record now says it did not.
                String::new()
            };
            let p = perturbed_record(&name, i, (i < SELECTORS.len()).then_some(new.as_str()));
            let cmp = compare(&name, &ours, &p);
            assert_eq!(
                named(&cmp.unexplained),
                vec![oracle::heic_names()[i]],
                "{name} field {i}: {}",
                describe(&cmp.unexplained)
            );
            perturbed_fields += 1;
        }
    }
    assert!(
        perturbed_fields > 150,
        "only {perturbed_fields} fields perturbed"
    );
    for needed in [
        oracle::Norm::Ascii,
        oracle::Norm::Uint,
        oracle::Norm::Sint,
        oracle::Norm::Float,
        oracle::Norm::Rational,
        oracle::Norm::SRational,
        oracle::Norm::GpsCoord { ref_tag: 1 },
    ] {
        assert!(
            norms_seen.contains(&std::mem::discriminant(&needed)),
            "no HEIC record exercised {needed:?}"
        );
    }
    // The two region selectors, in both directions, on real records. Control first.
    let xmp = index_of("XMP-xmp:CreatorTool");
    let icc = index_of("ICC-header:ProfileFileSignature");
    for (name, idx) in [
        ("heic-file-sips-full-ii", xmp),
        ("heic-xmp-basic", xmp),
        ("heic-icc-valid", icc),
    ] {
        let ours = ours_fixture(&fixture(name));
        assert!(
            compare(name, &ours, &theirs_fixture(name)).is_clean(),
            "control {name}"
        );
        // ExifTool no longer prints it: only that selector is named.
        let cmp = compare(name, &ours, &perturbed_record(name, idx, None));
        assert_eq!(
            named(&cmp.unexplained),
            vec![oracle::heic_names()[idx]],
            "{name}"
        );
    }
    for (name, idx) in [
        ("heic-exif-basic", xmp),
        ("heic-file-sips-full-ii", icc),
        ("heic-exif-basic", icc),
    ] {
        let ours = ours_fixture(&fixture(name));
        assert!(
            compare(name, &ours, &theirs_fixture(name)).is_clean(),
            "control {name}"
        );
        // ExifTool now prints one, we locate none: only that selector is named.
        let cmp = compare(name, &ours, &perturbed_record(name, idx, Some("x")));
        assert_eq!(
            named(&cmp.unexplained),
            vec![oracle::heic_names()[idx]],
            "{name}"
        );
    }
}

// ── Fix round 1 of SPEC-062 (verify of 2026-12-17) ─────────────────────────

/// The indices (of the 22) ExifTool printed a value for in a fixture's record.
fn printed(name: &str) -> Vec<usize> {
    theirs_fixture(name)
        .iter()
        .enumerate()
        .filter(|(_, v)| v.is_some())
        .map(|(i, _)| i)
        .collect()
}

/// The indices of the selectors whose ExifTool name starts with `prefix`.
fn indices_of(prefix: &str) -> Vec<usize> {
    oracle::heic_names()
        .iter()
        .enumerate()
        .filter(|(_, n)| n.starts_with(prefix))
        .map(|(i, _)| i)
        .collect()
}

/// A wildcard entry covers every selector where we read a value and ExifTool does
/// not, so a record that quietly loses a value would stay green. This is what
/// closes that: the record prints EXACTLY `want`, and each value equals that of
/// `heic-exif-basic` (the same TIFF, read where both tools agree).
fn assert_prints_exactly(name: &str, want: &[usize]) {
    assert_eq!(
        printed(name),
        want,
        "{name}: the selectors ExifTool printed"
    );
    let (theirs, basic) = (theirs_fixture(name), theirs_fixture("heic-exif-basic"));
    for &i in want {
        assert_eq!(
            theirs[i],
            basic[i],
            "{name}: {} differs from heic-exif-basic",
            oracle::heic_names()[i]
        );
    }
}

/// Difference 7 (DEC-026, reworded at the verify): with an empty extent between two
/// end-to-end ones ExifTool prints what lies before it, the ten IFD0 selectors, and
/// warns; we read all 20. The `exif:*` wildcard cannot see a value that goes missing
/// from the record, so the printed set is pinned here (the choice: an assertion,
/// not twenty explicit entries).
#[test]
fn difference_7_partial_read_is_exactly_the_ten_ifd0_selectors() {
    let name = "heic-exif-zero-extent-between";
    let ifd0 = indices_of("IFD0:");
    assert_eq!(ifd0.len(), 10);
    assert_prints_exactly(name, &ifd0);
    // The control it is equal to: all of heic-exif-basic's ten IFD0 values.
    assert_eq!(
        &printed("heic-exif-basic")[..10],
        &ifd0[..],
        "the control reads the same ten"
    );
    // We read the whole item.
    assert_eq!(
        ours_fixture(&fixture(name))[..SELECTORS.len()]
            .iter()
            .filter(|v| v.is_some())
            .count(),
        SELECTORS.len()
    );
}

/// The unnumbered `idat` collision (DEC-026 amendment of 2026-12-17): construction
/// method 1, two `idat` boxes, the items in the second. ExifTool warns "ExifIFD
/// pointer references previous EXIF directory" and prints no ExifIFD selector (the
/// ten IFD0 ones and the two GPS ones); we read all 20. It depends on where the
/// ExifIFD lands in the file, not on the `iloc` version: v2 warns at a 17-byte
/// first `idat` and v1 at 23 (the 6-byte gap is v2's longer `iloc`). The v1 file
/// with 17 bytes is a layout control: both read all 20 and ExifTool is silent.
#[test]
fn the_idat_collision_depends_on_the_layout_and_its_v1_17_byte_control_agrees() {
    let ok = "heic-exif-iloc-v1-idat-two-boxes";
    assert_eq!(
        printed(ok).len(),
        SELECTORS.len(),
        "{ok}: ExifTool reads all 20"
    );
    assert_clean(ok);
    assert!(oracle::KNOWN_DIVERGENCES.iter().all(|d| d.fixture != ok));

    for name in [
        "heic-exif-iloc-v2-idat-two-boxes",
        "heic-exif-iloc-v1-idat-two-boxes-23",
    ] {
        assert_idat_collision(name, ok);
    }
}

/// One warning fixture of the `idat` collision: ExifTool prints exactly the twelve
/// non-ExifIFD selectors, we read all 20 against the control `ok`.
fn assert_idat_collision(name: &str, ok: &str) {
    let mut want = indices_of("IFD0:");
    want.extend(indices_of("Composite:"));
    assert_eq!(want.len(), 12);
    assert_prints_exactly(name, &want);
    assert!(
        indices_of("ExifIFD:")
            .iter()
            .all(|&i| theirs_fixture(name)[i].is_none()),
        "{name}: ExifTool prints no ExifIFD selector"
    );
    let ours = ours_fixture(&fixture(name));
    assert_eq!(
        ours[..SELECTORS.len()],
        ours_fixture(&fixture(ok))[..SELECTORS.len()]
    );
    assert!(
        ours[..SELECTORS.len()].iter().all(Option::is_some),
        "{name}: we read all 20"
    );
    assert_eq!(our_heic_issue_kinds(&fixture(name)), "", "{name}");
    let entries: Vec<_> = heic_entries()
        .into_iter()
        .filter(|d| d.fixture == name)
        .collect();
    assert_eq!(entries.len(), 1, "{name}: one wildcard entry");
    assert_eq!(entries[0].question_id, IDAT_COLLISION);
    assert_eq!(entries[0].selector, oracle::EXIF_ANY);
    assert_eq!(
        oracle::heic_pin_record(name),
        Some("heic-exif-basic"),
        "{name}: pinned"
    );
    assert_clean(name);
}

/// XMP that ExifTool reads from a top-level XMP `uuid` box, from `moov/udta/XMP_`
/// and from `moov/trak/udta/XMP_`: we locate nothing there and `unread_items()`
/// stays 0 (SPEC-067 locates all three and removes the entries). Pinned under
/// `heic-xmp-outside-items`.
#[test]
fn xmp_outside_the_items_is_read_by_exiftool_and_not_located_by_us() {
    let xmp = index_of("XMP-xmp:CreatorTool");
    for name in [
        "heic-uuid-xmp",
        "heic-moov-udta-xmp",
        "heic-moov-trak-udta-xmp",
    ] {
        assert_eq!(
            printed(name),
            vec![xmp],
            "{name}: ExifTool prints CreatorTool only"
        );
        assert_eq!(theirs_fixture(name)[xmp].as_deref(), Some("DiamondTool"));
        let bytes = fixture(name);
        assert!(
            ours_fixture(&bytes).iter().all(Option::is_none),
            "{name}: ours"
        );
        let mut scratch = Vec::new();
        let meta = read_with(&bytes, &mut scratch).expect("a HEIC");
        assert!(meta.regions().is_empty(), "{name}: located regions");
        assert_eq!(meta.unread_items(), 0, "{name}");
        assert!(
            UNCOUNTED
                .iter()
                .any(|(f, q, s)| *f == name && *q == XMP_OUTSIDE && *s == "SPEC-067"),
            "{name}: a named uncounted exception"
        );
        let entries: Vec<_> = heic_entries()
            .into_iter()
            .filter(|d| d.fixture == name)
            .collect();
        assert_eq!(entries.len(), 1, "{name}");
        assert_eq!(entries[0].selector, "XMP-xmp:CreatorTool");
        assert_eq!(entries[0].question_id, XMP_OUTSIDE);
        assert_clean(name);
    }
}

/// QuickTime GPS that ExifTool reads from `moov/udta/©xyz` and from
/// `moov/udta/meta/ilst/©xyz` (`UserData:GPSCoordinates`, which fills
/// `Composite:GPSLatitude` and `GPSLongitude`): we locate nothing there and
/// `unread_items()` stays 0 (SPEC-067 locates both and removes the entries).
/// Pinned under `heic-quicktime-gps-outside-items`.
#[test]
fn quicktime_gps_outside_the_items_is_read_by_exiftool_and_not_located_by_us() {
    let lat = index_of("Composite:GPSLatitude");
    let lon = index_of("Composite:GPSLongitude");
    for name in [
        "heic-moov-udta-gps-coordinates",
        "heic-moov-udta-meta-ilst-gps-coordinates",
    ] {
        assert_eq!(
            printed(name),
            vec![lat, lon],
            "{name}: ExifTool prints latitude and longitude only"
        );
        assert_eq!(theirs_fixture(name)[lat].as_deref(), Some("37.4175"));
        assert_eq!(theirs_fixture(name)[lon].as_deref(), Some("-122.1"));
        let bytes = fixture(name);
        assert!(
            ours_fixture(&bytes).iter().all(Option::is_none),
            "{name}: ours"
        );
        let mut scratch = Vec::new();
        let meta = read_with(&bytes, &mut scratch).expect("a HEIC");
        assert!(meta.regions().is_empty(), "{name}: located regions");
        assert_eq!(meta.unread_items(), 0, "{name}");
        assert!(
            UNCOUNTED
                .iter()
                .any(|(f, q, s)| *f == name && *q == QT_GPS_OUTSIDE && *s == "SPEC-067"),
            "{name}: a named uncounted exception"
        );
        let entries: Vec<_> = heic_entries()
            .into_iter()
            .filter(|d| d.fixture == name)
            .collect();
        let mut selectors: Vec<&str> = entries.iter().map(|d| d.selector).collect();
        selectors.sort_unstable();
        assert_eq!(
            selectors,
            vec!["Composite:GPSLatitude", "Composite:GPSLongitude"],
            "{name}"
        );
        assert!(entries.iter().all(|d| d.question_id == QT_GPS_OUTSIDE));
        assert_clean(name);
    }
}

/// What every "outside the items" shape shares: we read nothing and locate
/// nothing, `unread_items()` is 0, the shape is a named [`UNCOUNTED`] exception
/// under `question` (removed by SPEC-067), and its entries are exactly
/// `selectors`, each an exact selector (no wildcard).
fn assert_outside_pinned(name: &str, question: &str, selectors: &[&str], ours_reads_nothing: bool) {
    let bytes = fixture(name);
    if ours_reads_nothing {
        assert!(
            ours_fixture(&bytes).iter().all(Option::is_none),
            "{name}: ours"
        );
    }
    let mut scratch = Vec::new();
    let meta = read_with(&bytes, &mut scratch).expect("a HEIC");
    assert!(meta.regions().is_empty(), "{name}: located regions");
    assert_eq!(meta.unread_items(), 0, "{name}");
    assert!(
        UNCOUNTED
            .iter()
            .any(|(f, q, s)| *f == name && *q == question && *s == "SPEC-067"),
        "{name}: a named uncounted exception"
    );
    let mut got: Vec<&str> = heic_entries()
        .into_iter()
        .filter(|d| d.fixture == name)
        .inspect(|d| assert_eq!(d.question_id, question, "{name}"))
        .map(|d| d.selector)
        .collect();
    got.sort_unstable();
    let mut want = selectors.to_vec();
    want.sort_unstable();
    assert_eq!(got, want, "{name}: exact-selector entries, no wildcard");
    assert_clean(name);
}

/// A TIFF that ExifTool reads from Canon's `moov/uuid` `CMT1` box and from
/// `moov/udta/RMKN`: all 20 selectors, equal to the same TIFF read from an Exif
/// item (`heic-exif-basic`). We read none of them. Pinned under
/// `heic-quicktime-exif-outside-items`; SPEC-067 removes the entries.
#[test]
fn exif_outside_the_items_is_read_by_exiftool_and_not_located_by_us() {
    let basic = theirs_fixture("heic-exif-basic");
    let all: Vec<&str> = oracle::heic_names().into_iter().take(20).collect();
    for name in ["heic-moov-uuid-canon-cmt1", "heic-moov-udta-rmkn"] {
        assert_eq!(
            printed(name),
            (0..20).collect::<Vec<_>>(),
            "{name}: ExifTool prints the 20 Exif selectors and nothing else"
        );
        assert_eq!(&theirs_fixture(name)[..20], &basic[..20], "{name}");
        assert_outside_pinned(name, QT_EXIF_OUTSIDE, &all, true);
    }
}

/// The same `CMT1` beside a real Exif item whose 20 values all differ. ExifTool
/// merges the two blocks per selector, as for several Exif items (the item is
/// the first block): the four first-block-wins selectors keep the item's value,
/// the other 16 take the outside box's. Ours is the item's for all 20, so the 16
/// are value conflicts, not reads-less ones. SPEC-067 must resolve them.
#[test]
fn canon_cmt1_beside_an_exif_item_gives_exiftools_outside_values_for_sixteen_selectors() {
    let name = "heic-moov-uuid-canon-cmt1-beside-exif-item";
    let outside = theirs_fixture("heic-exif-basic");
    let ours = ours_fixture(&fixture(name));
    let theirs = theirs_fixture(name);
    let names = oracle::heic_names();
    let mut conflicts: Vec<&str> = Vec::new();
    for i in 0..20 {
        assert!(
            ours[i].is_some(),
            "{name}: ours reads the item: {}",
            names[i]
        );
        if oracle::WEBP_FIRST_BLOCK_WINS.contains(&names[i]) {
            assert_eq!(theirs[i], ours[i], "{}: the item's value wins", names[i]);
        } else {
            assert_eq!(theirs[i], outside[i], "{}: the outside value", names[i]);
            assert_ne!(theirs[i], ours[i], "{}: ours is the item's", names[i]);
            conflicts.push(names[i]);
        }
    }
    assert_eq!(conflicts.len(), 16);
    assert_eq!(printed(name), (0..20).collect::<Vec<_>>());
    assert_outside_pinned(name, QT_EXIF_OUTSIDE, &conflicts, false);
}

/// QuickTime GPS in four more places: `keys`/`ilst` inside the HEIC's own
/// `meta`, a plain `moov/meta` with `ilst/©xyz`, 3GPP `moov/udta/loci`, and
/// `moov/udta/@xyz`. ExifTool fills `Composite:GPSLatitude` and `GPSLongitude`
/// from the first three; from `@xyz` it prints only the raw string as the
/// latitude (the verifier's atom has no Composite). Pinned under
/// `heic-quicktime-gps-outside-items`.
#[test]
fn quicktime_gps_in_more_places_is_read_by_exiftool_and_not_located_by_us() {
    let lat = index_of("Composite:GPSLatitude");
    let lon = index_of("Composite:GPSLongitude");
    for (name, la, lo) in [
        ("heic-meta-keys-location-iso6709", "37.4175", "-122.1"),
        ("heic-moov-meta-ilst-xyz", "37.4175", "-122.1"),
        ("heic-moov-udta-loci", "37.41750", "-122.09999"),
    ] {
        assert_eq!(printed(name), vec![lat, lon], "{name}");
        assert_eq!(theirs_fixture(name)[lat].as_deref(), Some(la), "{name}");
        assert_eq!(theirs_fixture(name)[lon].as_deref(), Some(lo), "{name}");
        assert_outside_pinned(
            name,
            QT_GPS_OUTSIDE,
            &["Composite:GPSLatitude", "Composite:GPSLongitude"],
            true,
        );
    }
    let name = "heic-moov-udta-at-xyz";
    assert_eq!(printed(name), vec![lat], "{name}: a latitude only");
    assert!(
        theirs_fixture(name)[lat]
            .as_deref()
            .is_some_and(|v| v.ends_with("+37.4175-122.1000/")),
        "{name}: the raw ISO 6709 string"
    );
    assert_outside_pinned(name, QT_GPS_OUTSIDE, &["Composite:GPSLatitude"], true);
}

/// XMP that ExifTool reads from a `uuid` box of a `trak` (the SphericalVideoXML
/// UUID): `CreatorTool`, which we do not locate. Pinned under
/// `heic-xmp-outside-items`.
#[test]
fn xmp_in_a_trak_uuid_is_read_by_exiftool_and_not_located_by_us() {
    let name = "heic-moov-trak-uuid-spherical-xmp";
    let xmp = index_of("XMP-xmp:CreatorTool");
    assert_eq!(printed(name), vec![xmp], "{name}");
    assert_eq!(theirs_fixture(name)[xmp].as_deref(), Some("DiamondTool"));
    assert_outside_pinned(name, XMP_OUTSIDE, &["XMP-xmp:CreatorTool"], true);
}

/// The wildcard pins are shown red. For every pinned fixture and every Exif
/// selector: perturb our value, set our value to `None`, and perturb ExifTool's
/// value. Each must name exactly that selector. Control first: the unmodified pair
/// is clean and its divergence is exercised. Mutants: deleting the pin diff of
/// `compare_heic` fails the "ours" cases, and letting `exif:*` cover a mismatch
/// where both sides have a value fails the "ExifTool's value" cases.
#[test]
fn oracle_names_the_one_selector_perturbed_in_every_pinned_heic_fixture() {
    let names = oracle::heic_names();
    let (mut ours_changed, mut ours_none, mut theirs_changed) = (0usize, 0usize, 0usize);
    let mut ours_set_over_none = 0usize;
    for (name, _) in oracle::HEIC_PINS {
        let (ours, theirs) = readings(name);
        let control = compare(name, &ours, &theirs);
        assert!(
            control.is_clean() && !control.explained.is_empty(),
            "control {name}: {}",
            describe(&control.unexplained)
        );
        for i in 0..SELECTORS.len() {
            let check = |what: &str, o: &[Option<String>], t: &[Option<String>]| {
                let cmp = compare(name, o, t);
                let mut got = named(&cmp.unexplained);
                got.dedup();
                assert_eq!(
                    got,
                    vec![names[i]],
                    "{name} {} ({what}): {} stale {:?}",
                    names[i],
                    describe(&cmp.unexplained),
                    cmp.stale
                );
            };
            if let Some(v) = &ours[i] {
                let mut o = ours.clone();
                o[i] = Some(oracle::perturb(SELECTORS[i].norm, v));
                check("our value changed", &o, &theirs);
                ours_changed += 1;
                let mut o = ours.clone();
                o[i] = None;
                check("our value gone", &o, &theirs);
                ours_none += 1;
            }
            if let Some(v) = &theirs[i] {
                let mut t = theirs.clone();
                t[i] = Some(oracle::perturb(SELECTORS[i].norm, v));
                check("ExifTool's value changed", &ours, &t);
                theirs_changed += 1;
            }
            // Ours absent, ExifTool's present: the `EXIF_UNREAD` side. Setting our
            // value to a perturbed copy of theirs makes both sides hold a value
            // that differs, which no wildcard may cover (mutant F': dropping the
            // `ours.is_none()` test of the `EXIF_UNREAD` clause).
            if ours[i].is_none() {
                if let Some(v) = &theirs[i] {
                    let mut o = ours.clone();
                    o[i] = Some(oracle::perturb(SELECTORS[i].norm, v));
                    check("ours absent, ExifTool's present: ours set", &o, &theirs);
                    ours_set_over_none += 1;
                }
            }
        }
    }
    assert!(
        ours_changed >= 80,
        "{ours_changed} cases: our value changed"
    );
    assert_eq!(ours_none, ours_changed);
    assert!(
        theirs_changed >= 20,
        "{theirs_changed} cases: ExifTool's value changed"
    );
    // Only the pins covered by an EXIF_UNREAD entry (ExifTool reads more) have an
    // absent ours beside a present theirs.
    assert!(
        ours_set_over_none >= 1,
        "{ours_set_over_none} cases: ours absent, ExifTool's present"
    );
}

/// The numeric fallback is in `read_one` itself, so JPEG, PNG, WebP and HEIC share
/// it (SPEC-062 fix round 1): a FLOAT selector reads a RATIONAL tag and a signed one
/// reads an unsigned tag, as ExifTool prints them whatever type stores them.
#[test]
fn read_one_reads_a_numeric_tag_of_another_type_for_every_format() {
    use oracle_tiff as t;
    let tiff = t::assemble(
        false,
        &[
            t::ifd(vec![t::ptr(t::T_EXIF_IFD, 1)]),
            t::ifd(vec![
                t::rational(false, t::T_EXPOSURE_TIME, &[(1, 8)]),
                t::short(false, t::T_EXPOSURE_PROGRAM, 2),
                t::long(false, t::T_EXIF_IMAGE_WIDTH, 4000),
                t::rational(false, t::T_FOCAL_LENGTH, &[(35, 1)]),
            ]),
        ],
    );
    let c = Container::parse(&tiff).expect("a TIFF");
    let read = |exiftool: &str| {
        let s = SELECTORS
            .iter()
            .find(|s| s.exiftool == exiftool)
            .unwrap_or_else(|| panic!("no selector {exiftool}"));
        oracle::read_one(&c, s)
    };
    assert_eq!(read("ExifIFD:ExposureTime").as_deref(), Some("0.125"));
    assert_eq!(read("ExifIFD:ExposureProgram").as_deref(), Some("2"));
    assert_eq!(read("ExifIFD:ExifImageWidth").as_deref(), Some("4000"));
    assert_eq!(read("ExifIFD:FocalLength").as_deref(), Some("35"));
    // The other tags are absent, whatever the fallback.
    assert_eq!(read("ExifIFD:ISO"), None);
    // And HEIC's reading is the shared one: no reader of its own.
    let real = fixture("heic-file-sips-full-ii");
    let mut scratch = Vec::new();
    let meta = read_with(&real, &mut scratch).expect("a HEIC");
    let first = meta.exif_blocks()[0].container().expect("a TIFF");
    for s in SELECTORS {
        assert_eq!(
            oracle::read_ours_heic(&meta, std::slice::from_ref(s))[0],
            oracle::read_one(first, s),
            "{}",
            s.exiftool
        );
    }
}

// ── SPEC-067: metadata outside the items ───────────────────────────────────

/// Everything that was counted as "SPEC-067 removes it" is gone: the one row left
/// is SPEC-066's TIFF-engine gap.
#[test]
fn uncounted_holds_only_the_spec_066_row() {
    assert_eq!(
        UNCOUNTED,
        &[("heic-ifd0-without-next-pointer", TIFF_GAP, "SPEC-066")]
    );
}

/// `(fixture, Exif blocks, XMP regions, unread_boxes())` as we read it: the
/// measured table of SPEC-067. The located ones agree with ExifTool and have no
/// entry; the counted ones are reads-less (or reads-more) and pinned.
const OUTSIDE_SHAPES: &[(&str, usize, usize, usize)] = &[
    ("heic-uuid-xmp", 0, 1, 0),
    ("heic-moov-udta-xmp", 0, 1, 0),
    ("heic-moov-trak-udta-xmp", 0, 1, 0),
    ("heic-moov-trak-uuid-spherical-xmp", 0, 1, 0),
    ("heic-moov-uuid-canon-cmt1", 1, 0, 0),
    ("heic-moov-uuid-canon-cmt1-beside-exif-item", 2, 0, 0),
    ("heic-moov-udta-rmkn", 1, 0, 0),
    ("heic-moov-trak-udta-rmkn", 1, 0, 0),
    ("heic-moov-udta-gps-coordinates", 0, 0, 1),
    ("heic-moov-udta-meta-ilst-gps-coordinates", 0, 0, 1),
    ("heic-meta-keys-location-iso6709", 0, 0, 1),
    ("heic-moov-meta-ilst-xyz", 0, 0, 1),
    ("heic-moov-udta-at-xyz", 0, 0, 1),
    ("heic-moov-udta-at-xyz-raw", 0, 0, 1),
    ("heic-moov-udta-loci", 0, 0, 1),
    ("heic-canon-cmt2-only", 0, 0, 2),
    ("heic-canon-cmt4-only", 0, 0, 2),
    ("heic-canon-cmt1-cmt2-cmt4", 1, 0, 1),
    ("heic-moov-udta-mvtg", 0, 0, 1),
    ("heic-toplevel-uuid-canon-cmt1", 0, 0, 0),
    ("heic-moov-trak-uuid-canon-cmt1", 0, 0, 0),
    ("heic-moov-uuid-xmp-uuid", 0, 0, 1),
    ("heic-moov-udta-meta-ilst-xmp", 0, 0, 1),
    ("heic-free-wrapped-moov-udta-xmp", 0, 0, 0),
    ("heic-skip-wrapped-uuid-xmp", 0, 0, 0),
    ("heic-moov-mvhd-zero", 0, 0, 0),
    ("heic-moov-mvhd-dated", 0, 0, 1),
    ("heic-moov-empty", 0, 0, 0),
    ("heic-moov-trak-empty", 0, 0, 0),
    ("heic-toplevel-idit", 0, 0, 1),
    ("heic-moov-udta-strings", 0, 0, 12),
    ("heic-exif-item-then-moov-cmt1", 2, 0, 0),
    ("heic-moov-cmt1-then-exif-item", 2, 0, 0),
    ("heic-exif-item-then-moov-rmkn", 2, 0, 0),
    ("heic-moov-rmkn-then-exif-item", 2, 0, 0),
    ("heic-moov-cmt1-then-rmkn", 2, 0, 0),
    ("heic-moov-rmkn-then-cmt1", 2, 0, 0),
    ("heic-xmp-item-then-uuid-xmp", 0, 2, 0),
    ("heic-uuid-xmp-then-xmp-item", 0, 2, 0),
    ("heic-xmp-item-then-moov-udta-xmp", 0, 2, 0),
    ("heic-uuid-xmp-and-moov-udta-xmp", 0, 2, 0),
];

/// Every outside-items shape: we locate or count what the table says, the
/// reading agrees with the record or is a named, pinned divergence (an exact
/// selector, never a wildcard on a counted file), and `unread_boxes()` equals
/// the number of `UnreadMetadataBox` issues. A shape counted by us has no
/// `UNCOUNTED` row.
#[test]
fn outside_items_shapes_agree_or_are_pinned_and_counted() {
    for (name, blocks, regions, unread) in OUTSIDE_SHAPES {
        let bytes = fixture(name);
        let mut scratch = Vec::new();
        let m = read_with(&bytes, &mut scratch).expect("a HEIC");
        let issues = m
            .heic_issues()
            .iter()
            .filter(|i| matches!(i.error(), exif_core::Error::UnreadMetadataBox { .. }))
            .count();
        assert_eq!(
            (
                m.exif_blocks().len(),
                m.regions().len(),
                m.unread_boxes(),
                issues
            ),
            (*blocks, *regions, *unread, *unread),
            "{name}: blocks, regions, unread_boxes(), issues"
        );
        assert_eq!(m.unread_items(), 0, "{name}");
        assert!(UNCOUNTED.iter().all(|(f, _, _)| f != name), "{name}");
        assert_clean(name);
        // Located shapes agree with ExifTool: no entry at all. Counted ones are
        // exact-selector entries, and ExifTool read something for each.
        let entries: Vec<_> = heic_entries()
            .into_iter()
            .filter(|d| d.fixture == *name)
            .collect();
        if *unread == 0 {
            assert!(entries.is_empty(), "{name}: located means agreeing");
        } else {
            assert!(
                entries.iter().all(|d| d.selector != oracle::EXIF_ANY),
                "{name}: a counted file has no wildcard entry"
            );
        }
    }
}

/// E1 to E6: an Exif item and outside TIFFs. ExifTool merges every block in file
/// order, per selector: the first block wins ImageWidth, ImageHeight, Orientation
/// and XResolution, the last wins the other 16. Item `tiff_full(2)`, outside
/// `tiff_full(1)`; each shape lists its blocks in file order.
#[test]
fn exiftool_merges_item_and_outside_exif_blocks_in_file_order() {
    let (one, two) = (bare_full(1), bare_full(2));
    let names = oracle::heic_names();
    let shapes: &[(&str, &[bool])] = &[
        // true is the item (`tiff_full(2)`), false the outside box (`tiff_full(1)`).
        ("heic-exif-item-then-moov-cmt1", &[true, false]),
        ("heic-moov-cmt1-then-exif-item", &[false, true]),
        ("heic-exif-item-then-moov-rmkn", &[true, false]),
        ("heic-moov-rmkn-then-exif-item", &[false, true]),
    ];
    for (name, order) in shapes {
        let theirs = theirs_fixture(name);
        let ours = ours_fixture(&fixture(name));
        let value = |is_item: bool, i: usize| if is_item { &two[i] } else { &one[i] };
        for i in 0..20 {
            let winner = if oracle::WEBP_FIRST_BLOCK_WINS.contains(&names[i]) {
                order[0]
            } else {
                order[order.len() - 1]
            };
            assert_eq!(
                theirs[i],
                *value(winner, i),
                "{name}: ExifTool {}",
                names[i]
            );
            assert_eq!(ours[i], theirs[i], "{name}: ours {}", names[i]);
        }
        assert!(heic_entries().iter().all(|d| d.fixture != *name), "{name}");
        assert_clean(name);
    }
    // E5, E6: `CMT1` is `tiff_full(1)`, `RMKN` is `tiff_full(2)`, in box order.
    for (name, cmt1_first) in [
        ("heic-moov-cmt1-then-rmkn", true),
        ("heic-moov-rmkn-then-cmt1", false),
    ] {
        let theirs = theirs_fixture(name);
        for i in 0..20 {
            let first_wins = oracle::WEBP_FIRST_BLOCK_WINS.contains(&names[i]);
            let cmt1_wins = cmt1_first == first_wins;
            let want = if cmt1_wins { &one[i] } else { &two[i] };
            assert_eq!(theirs[i], *want, "{name}: {}", names[i]);
        }
        assert_eq!(ours_fixture(&fixture(name)), theirs, "{name}");
        assert_clean(name);
    }
}

/// X4: `CreatorTool` is the last XMP packet in file order, item or outside box.
/// The item packet names `DiamondTool`; the outside ones name another tool.
#[test]
fn the_last_xmp_in_file_order_gives_creator_tool() {
    let xmp = index_of("XMP-xmp:CreatorTool");
    for (name, tool) in [
        ("heic-xmp-item-then-uuid-xmp", "UuidTool"),
        ("heic-uuid-xmp-then-xmp-item", "DiamondTool"),
        ("heic-xmp-item-then-moov-udta-xmp", "UdtaTool"),
        ("heic-uuid-xmp-and-moov-udta-xmp", "UdtaTool"),
    ] {
        assert_eq!(theirs_fixture(name)[xmp].as_deref(), Some(tool), "{name}");
        assert_eq!(
            ours_fixture(&fixture(name))[xmp].as_deref(),
            Some(tool),
            "{name}: ours is the last region's packet"
        );
        assert_clean(name);
    }
}

/// AC7: no seed of the 218 originals and none of the real encoder files has a
/// metadata box we count; the five SPEC-067 seeds exist to exercise the walk.
#[test]
fn seeds_and_sips_files_have_no_unread_boxes() {
    let mut originals = 0usize;
    for (seed, bytes) in heic_seed_files() {
        let mut scratch = Vec::new();
        let Ok(m) = read_with(&bytes, &mut scratch) else {
            continue;
        };
        if seed.starts_with("outside-") {
            let counted = !matches!(seed.as_str(), "outside-tiff" | "outside-xmp");
            assert_eq!(m.unread_boxes() > 0, counted, "seed {seed}");
        } else {
            assert_eq!(m.unread_boxes(), 0, "seed {seed}");
            originals += 1;
        }
    }
    assert!(originals >= 200, "{originals} original seeds read");
    for (name, bytes) in oracle_heic::fixtures() {
        if name.starts_with("heic-file-sips-") {
            let mut scratch = Vec::new();
            let m = read_with(&bytes, &mut scratch).expect("a HEIC");
            assert_eq!(m.unread_boxes(), 0, "{name}");
        }
    }
}
