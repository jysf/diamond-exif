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
    assert_eq!(seeds, 218, "the committed heic_boxes seeds");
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
        let ids: Vec<u32> = meta.exif_blocks().iter().map(|b| b.item_id()).collect();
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
