//! SPEC-063 / DEC-020 amendment of 2026-12-17: the audit of a HEIC against
//! ExifTool, category presence.
//!
//! For every HEIC oracle fixture and every committed `heic_boxes` seed that has
//! a committed ExifTool record, the audit has a `Gps` finding iff ExifTool
//! printed a `Composite:GPS*` value; for the fixtures (whose records carry the
//! two region selectors) an `Xmp` finding iff it printed `XMP-xmp:CreatorTool`
//! and an `Icc` finding iff it printed `ICC-header:ProfileFileSignature`. The
//! audit LOCATES and ExifTool VALIDATES, and ExifTool reads QuickTime boxes
//! this library counts and does not decode, so two kinds of difference exist.
//! Each is pinned below by fixture and category, in two lists:
//!
//! * [`READS_MORE`]: ExifTool prints a category the audit has no finding for.
//!   Every one of them must leave the audit **not clean** (the file reads
//!   `unreadable`), which this test asserts, so a pin can never hide a file
//!   the audit calls clean.
//! * [`LOCATES_MORE`]: the audit locates a non-empty XMP or ICC region that
//!   ExifTool prints nothing for (a packet that does not parse, a profile
//!   that does not validate).
//!
//! The test requires each list to be exactly the observed differences, so it
//! can neither grow nor rot. Replay (committed records, no tool), a perturbed
//! record naming its fixture (the red-proof), and a live run that skips loudly
//! without ExifTool (a failure with `DIAMOND_EXIF_REQUIRE_ORACLE=1`).

#![allow(dead_code)]

#[path = "support/oracle.rs"]
mod oracle;
#[path = "support/oracle_heic.rs"]
mod oracle_heic;
#[path = "support/oracle_png.rs"]
mod oracle_png;
#[path = "support/oracle_tiff.rs"]
mod oracle_tiff;
#[path = "support/read_check.rs"]
mod read_check;
#[path = "support/tools.rs"]
mod tools;

use exif_core::audit::{audit, Category};
use oracle::SELECTORS;
use std::collections::BTreeSet;
use std::path::PathBuf;

const REQUIRE_VAR: &str = "DIAMOND_EXIF_REQUIRE_ORACLE";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The text of the committed record `name`.
fn record_text(name: &str) -> String {
    let path = root()
        .join("tests/oracle-fixtures/exiftool")
        .join(format!("{name}.txt"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "cannot read {} ({e}; run `just oracle-record`)",
            path.display()
        )
    })
}

/// SPEC-076: parse a record's text and prove ExifTool read the file it was
/// recorded from (`read_check::check_read`: read-succeeded as this family, or
/// exactly its `READ_FAILS` row). Every replay in this file loads through it.
fn load_record(name: &str, text: &str) -> Result<tools::Record, String> {
    let rec = tools::parse_record(text).ok_or_else(|| "bad record header".to_string())?;
    read_check::check_read(name, &rec, oracle::family_of_record(name))?;
    Ok(rec)
}

fn read_record(name: &str) -> tools::Record {
    load_record(name, &record_text(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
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

/// Which of the three categories a side has.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct Presence {
    gps: bool,
    xmp: bool,
    icc: bool,
}

/// One input of the check.
struct Case {
    name: String,
    bytes: Vec<u8>,
    /// The committed record the ExifTool answer is read from.
    record: String,
    /// Whether the record has the XMP and ICC selectors (a hand-built fixture
    /// does, a seed does not).
    regions_known: bool,
}

fn cases() -> Vec<Case> {
    let mut v = Vec::new();
    for (name, bytes) in oracle_heic::fixtures() {
        v.push(Case {
            record: name.clone(),
            name,
            bytes,
            regions_known: true,
        });
    }
    let seeds = root().join("fuzz/seeds/heic_boxes");
    let mut files: Vec<_> = std::fs::read_dir(&seeds)
        .expect("read seeds")
        .map(|e| e.expect("entry").path())
        .collect();
    files.sort();
    for path in files {
        let n = path
            .file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        v.push(Case {
            name: format!("heic-seed-{n}"),
            bytes: std::fs::read(&path).expect("read seed"),
            record: format!("heic-seed-{n}"),
            regions_known: false,
        });
    }
    v
}

fn field_names(c: &Case) -> Vec<&'static str> {
    if c.regions_known {
        oracle::heic_names()
    } else {
        oracle::names(SELECTORS)
    }
}

/// What ExifTool printed, from the fields of a record (a seed's record has the
/// Exif selectors only: its XMP and ICC slots stay `false`, and its audit side
/// is compared on GPS only).
fn theirs(c: &Case, fields: &[Option<String>]) -> Presence {
    let names = field_names(c);
    let on = |wanted: &dyn Fn(&str) -> bool| {
        names
            .iter()
            .zip(fields)
            .any(|(n, f)| wanted(n) && f.is_some())
    };
    Presence {
        gps: on(&|n| n.starts_with("Composite:GPS")),
        xmp: c.regions_known && on(&|n| n == "XMP-xmp:CreatorTool"),
        icc: c.regions_known && on(&|n| n == "ICC-header:ProfileFileSignature"),
    }
}

/// What the audit has.
fn ours(c: &Case) -> Presence {
    let a = audit(&c.bytes);
    let has = |cat: Category| a.findings().iter().any(|f| f.category == cat);
    Presence {
        gps: has(Category::Gps),
        xmp: c.regions_known && has(Category::Xmp),
        icc: c.regions_known && has(Category::Icc),
    }
}

/// ExifTool's fields for a case, from its committed record; `None` when the
/// record says ExifTool was not run on the input.
fn recorded_fields(c: &Case) -> Option<Vec<Option<String>>> {
    let rec = read_record(&c.record);
    if rec.outcome.is_some() {
        return None;
    }
    Some(
        tools::parse_fields(&field_names(c), &rec.stdout)
            .unwrap_or_else(|e| panic!("{}: {e}", c.record)),
    )
}

/// `(input, categories)` where ExifTool has a category the audit lacks, and
/// where the audit has one ExifTool lacks, from `(input, ours, theirs)` rows.
type Rows = Vec<(String, Presence, Presence)>;

fn categories(want: impl Fn(bool, bool) -> bool, o: Presence, t: Presence) -> String {
    let mut out = Vec::new();
    for (name, a, b) in [
        ("gps", o.gps, t.gps),
        ("xmp", o.xmp, t.xmp),
        ("icc", o.icc, t.icc),
    ] {
        if want(a, b) {
            out.push(name);
        }
    }
    out.join("+")
}

fn observed(rows: &Rows, want: impl Fn(bool, bool) -> bool + Copy) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = rows
        .iter()
        .filter_map(|(n, o, t)| {
            let d = categories(want, *o, *t);
            (!d.is_empty()).then(|| (n.clone(), d))
        })
        .collect();
    out.sort();
    out
}

/// ExifTool prints it, the audit has no finding for it.
fn reads_more(rows: &Rows) -> Vec<(String, String)> {
    observed(rows, |ours, theirs| theirs && !ours)
}

/// The audit has a finding, ExifTool prints nothing for it.
fn locates_more(rows: &Rows) -> Vec<(String, String)> {
    observed(rows, |ours, theirs| ours && !theirs)
}

fn replay_rows() -> Rows {
    let mut out = Vec::new();
    for c in cases() {
        let Some(fields) = recorded_fields(&c) else {
            continue;
        };
        out.push((c.name.clone(), ours(&c), theirs(&c, &fields)));
    }
    out
}

/// Where ExifTool reads more and the audit is not clean: the input, the
/// categories, and why.
struct Pin {
    input: &'static str,
    categories: &'static str,
    why: &'static str,
}

const READS_MORE: &[Pin] = &[
    Pin {
        input: "heic-canon-cmt4-only",
        categories: "gps",
        why: "ExifTool reads Canon's CMT4 (a TIFF whose root IFD holds GPS tags) inside a moov/uuid and prints Composite GPS; the audit counts the box (a failed block, OtherSegment) and does not decode it (question heic-quicktime-exif-outside-items).",
    },
    Pin {
        input: "heic-exif-17-items-gps-last",
        categories: "gps",
        why: "ExifTool reads the 17th Exif item, the library keeps 16 (MAX_HEIC_EXIF_BLOCKS) so its GPS is not listed; the audit counts the unread item as a failed block (SPEC-061, DEC-026).",
    },
    Pin {
        input: "heic-exif-extent-twice",
        categories: "gps",
        why: "ExifTool reads an Exif item whose iloc entry repeats the same extent and prints its GPS; the library refuses the item (unread_items() 1), a failed block.",
    },
    Pin {
        input: "heic-meta-keys-location-iso6709",
        categories: "gps",
        why: "ExifTool prints GPS from a QuickTime keys/ilst location in the HEIC's own meta; the audit counts the ilst (OtherSegment, a failed block) and does not decode it.",
    },
    Pin {
        input: "heic-moof-traf-meta-keys-location",
        categories: "gps",
        why: "ExifTool prints GPS from a keys/ilst location under moof/traf/meta; the audit counts the meta (OtherSegment, a failed block) and does not decode it.",
    },
    Pin {
        input: "heic-moov-meta-ilst-xyz",
        categories: "gps",
        why: "ExifTool prints GPS from a (c)xyz atom inside moov/meta/ilst; the audit counts the meta (OtherSegment, a failed block) and does not decode it.",
    },
    Pin {
        input: "heic-moov-udta-meta-ilst-gps-coordinates",
        categories: "gps",
        why: "ExifTool prints GPS from a GPSCoordinates atom inside udta/meta/ilst; the audit counts the meta (OtherSegment, a failed block) and does not decode it.",
    },
    Pin {
        input: "heic-seed-item-v5-17-valid-gps-last",
        categories: "gps",
        why: "The seed of the 17-items shape: ExifTool reads the 17th item, the audit counts it unread (a failed block).",
    },
    Pin {
        input: "heic-seed-item-v7-exif-extent-twice",
        categories: "gps",
        why: "The seed of the repeated-extent shape: ExifTool reads the item, the library refuses it (unread_items() 1, a failed block).",
    },
    Pin {
        input: "heic-seed-item-v8-issue-cap-hides-the-flag",
        categories: "gps",
        why: "ExifTool reads the Exif items past the block cap, the library refuses them; the unread count is kept outside the capped issue list, so the audit is not clean.",
    },
];

const LOCATES_MORE: &[Pin] = &[
    Pin {
        input: "heic-dup-infe-exif-then-mime",
        categories: "gps+xmp",
        why: "Two infe boxes for one item ID: exif-core reads the Exif item where ExifTool does not print its GPS (DEC-026 reads more than ExifTool for this shape; question heic-dec026-reads-more): the safe side for an audit. The XMP is located, not parsed (question heic-xmp-content-not-parsed).",
    },
    Pin {
        input: "heic-dup-infe-mime-then-exif",
        categories: "gps+xmp",
        why: "Two infe boxes for one item ID: exif-core reads the Exif item where ExifTool does not print its GPS (DEC-026 reads more than ExifTool for this shape; question heic-dec026-reads-more): the safe side for an audit. The XMP is located, not parsed (question heic-xmp-content-not-parsed).",
    },
    Pin {
        input: "heic-exif-first-extent-past-eof",
        categories: "gps",
        why: "exif-core reads the Exif item where ExifTool does not print its GPS (DEC-026 reads more than ExifTool for this shape; question heic-dec026-reads-more): the safe side for an audit.",
    },
    Pin {
        input: "heic-exif-zero-extent-between",
        categories: "gps",
        why: "exif-core reads the Exif item where ExifTool does not print its GPS (DEC-026 reads more than ExifTool for this shape; question heic-dec026-reads-more): the safe side for an audit.",
    },
    Pin {
        input: "heic-exif-zero-extent-first",
        categories: "gps",
        why: "exif-core reads the Exif item where ExifTool does not print its GPS (DEC-026 reads more than ExifTool for this shape; question heic-dec026-reads-more): the safe side for an audit.",
    },
    Pin {
        input: "heic-file-sips-exif-xmp",
        categories: "xmp",
        why: "ExifTool parses the XMP packet (it prints XMP-dc:Creator and XMP-x:XMPToolkit) and the packet has no CreatorTool, so the selector is absent; the audit locates the non-empty XMP item, a selector gap and not an invalid packet (question heic-xmp-content-not-parsed).",
    },
    Pin {
        input: "heic-icc-header-only",
        categories: "icc",
        why: "ExifTool validates the ICC profile and prints no signature for it; the audit locates a non-empty colr profile (located, not valid).",
    },
    Pin {
        input: "heic-icc-junk",
        categories: "icc",
        why: "ExifTool validates the ICC profile and prints no signature for it; the audit locates a non-empty colr profile (located, not valid).",
    },
    Pin {
        input: "heic-icc-stub-132",
        categories: "icc",
        why: "ExifTool validates the ICC profile and prints no signature for it; the audit locates a non-empty colr profile (located, not valid).",
    },
    Pin {
        input: "heic-meco-xyz",
        categories: "gps",
        why: "ExifTool prints the position as QuickTime:UserData_xyz, a raw value that no Composite:GPS selector holds; the audit has a Gps finding for the (c)xyz atom (box-type table) and the file is not clean. A selector gap, not a divergence in what is read.",
    },
    Pin {
        input: "heic-moof-xyz",
        categories: "gps",
        why: "ExifTool prints the position as QuickTime:UserData_xyz, a raw value that no Composite:GPS selector holds; the audit has a Gps finding for the (c)xyz atom (box-type table) and the file is not clean. A selector gap, not a divergence in what is read.",
    },
    Pin {
        input: "heic-moov-trak-mdia-xyz",
        categories: "gps",
        why: "ExifTool prints the position as QuickTime:UserData_xyz, a raw value that no Composite:GPS selector holds; the audit has a Gps finding for the (c)xyz atom (box-type table) and the file is not clean. A selector gap, not a divergence in what is read.",
    },
    Pin {
        input: "heic-moov-trak-udta-rmkn",
        categories: "gps",
        why: "ExifTool prints the GPS of a TIFF in moov/trak/udta/RMKN as Track1:GPS* tags and prints Composite:GPSPosition but no Composite:GPSLatitude or GPSLongitude selector; exif-core locates the box as a plain TIFF and reads its GPS IFD (the HEIC_QT_TRAK_RMKN divergence).",
    },
    Pin {
        input: "heic-moov-trak-xyz",
        categories: "gps",
        why: "ExifTool prints the position as QuickTime:UserData_xyz, a raw value that no Composite:GPS selector holds; the audit has a Gps finding for the (c)xyz atom (box-type table) and the file is not clean. A selector gap, not a divergence in what is read.",
    },
    Pin {
        input: "heic-moov-xyz",
        categories: "gps",
        why: "ExifTool prints the position as QuickTime:UserData_xyz, a raw value that no Composite:GPS selector holds; the audit has a Gps finding for the (c)xyz atom (box-type table) and the file is not clean. A selector gap, not a divergence in what is read.",
    },
    Pin {
        input: "heic-seed-outside-copyright-atoms",
        categories: "gps",
        why: "ExifTool prints the position as QuickTime:UserData_xyz, a raw value that no Composite:GPS selector holds; the audit has a Gps finding for the (c)xyz atom (box-type table) and the file is not clean. A selector gap, not a divergence in what is read.",
    },
    Pin {
        // SPEC-070: the `udta-xyz` seed (fixture A), a top-level `udta` holding `(c)xyz`.
        input: "heic-seed-udta-xyz",
        categories: "gps",
        why: "ExifTool prints the position as FLIR:UserData_xyz (a top-level udta is read through its FLIR table), a raw value that no Composite:GPS selector holds; the audit has a Gps finding for the (c)xyz atom (box-type table) and the file is not clean. A selector gap, not a divergence in what is read.",
    },
    Pin {
        input: "heic-toplevel-xyz",
        categories: "gps",
        why: "ExifTool prints the position as QuickTime:UserData_xyz, a raw value that no Composite:GPS selector holds; the audit has a Gps finding for the (c)xyz atom (box-type table) and the file is not clean. A selector gap, not a divergence in what is read.",
    },
    Pin {
        input: "heic-xmp-cut-to-40",
        categories: "xmp",
        why: "ExifTool warns Empty XMP for this packet and prints no XMP tag at all; the audit locates the non-empty XMP item and never parses it (question heic-xmp-content-not-parsed).",
    },
    Pin {
        input: "heic-xmp-garbage",
        categories: "xmp",
        why: "ExifTool warns Empty XMP for this packet and prints no XMP tag at all; the audit locates the non-empty XMP item and never parses it (question heic-xmp-content-not-parsed).",
    },
];

fn pins(list: &[Pin]) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = list
        .iter()
        .map(|p| (p.input.to_string(), p.categories.to_string()))
        .collect();
    v.sort();
    v
}

#[test]
fn category_presence_replay_on_heic_fixtures() {
    let rows = replay_rows();
    assert_eq!(
        reads_more(&rows),
        pins(READS_MORE),
        "ExifTool prints more than the audit has, on exactly these inputs (input, categories): \
         a new one needs a reason and an audit that is not clean, a resolved one must leave the list"
    );
    assert_eq!(
        locates_more(&rows),
        pins(LOCATES_MORE),
        "the audit locates more than ExifTool prints, on exactly these inputs (input, categories)"
    );
    // A useful number of inputs, with and without each category.
    let n = |f: &dyn Fn(&Presence) -> bool| rows.iter().filter(|(_, o, _)| f(o)).count();
    assert!(rows.len() > 300, "{} inputs compared", rows.len());
    assert!(n(&|p| p.gps) > 10, "{} inputs with GPS", n(&|p| p.gps));
    assert!(n(&|p| p.xmp) > 5, "{} inputs with XMP", n(&|p| p.xmp));
    assert!(n(&|p| p.icc) > 5, "{} inputs with ICC", n(&|p| p.icc));
    assert!(n(&|p| !p.gps && !p.xmp && !p.icc) > 20, "inputs with none");
}

#[test]
fn the_reads_more_pins_are_exact() {
    // Each pin is an input of the check; its audit is NOT clean (the file reads
    // `unreadable`: failed blocks); and the pin carries a reason.
    let all = cases();
    let names: BTreeSet<&str> = all.iter().map(|c| c.name.as_str()).collect();
    for p in READS_MORE {
        assert!(names.contains(p.input), "{}: not an input", p.input);
        assert!(!p.why.is_empty() && !p.categories.is_empty());
        let c = all.iter().find(|c| c.name == p.input).expect("case");
        let a = audit(&c.bytes);
        assert!(
            !a.health().clean && a.health().failed_blocks > 0,
            "{}: ExifTool reads more and the audit calls the file clean ({:?})",
            p.input,
            a.health()
        );
    }
    for p in LOCATES_MORE {
        assert!(names.contains(p.input), "{}: not an input", p.input);
        assert!(!p.why.is_empty() && !p.categories.is_empty());
    }
    // Sorted, no repeats.
    for list in [READS_MORE, LOCATES_MORE] {
        let v = pins(list);
        let mut d = v.clone();
        d.dedup();
        assert_eq!(v, d, "a repeated pin");
    }
}

#[test]
fn a_perturbed_record_names_the_fixture() {
    // Flip each category's presence in the record of one named fixture, one at
    // a time, and require the comparison to name exactly that fixture.
    let all = cases();
    let pick = |name: &str| all.iter().find(|c| c.name == name).expect(name);
    for (fixture, category) in [
        ("heic-exif-basic", "gps"),
        ("heic-xmp-basic", "xmp"),
        ("heic-icc-valid", "icc"),
        ("heic-moov-udta-loci", "gps"),
    ] {
        let c = pick(fixture);
        let fields = recorded_fields(c).expect("recorded");
        let t = theirs(c, &fields);
        let o = ours(c);
        // Control: the unperturbed record agrees on this category.
        let row = |t: Presence| -> Rows { vec![(fixture.to_string(), o, t)] };
        assert!(reads_more(&row(t)).is_empty(), "control {fixture}");
        assert!(locates_more(&row(t)).is_empty(), "control {fixture}");
        // Perturbation: the record claims the opposite. Ours has the category,
        // so ExifTool "not printing it" is `locates_more`.
        let mut bad = t;
        match category {
            "gps" => bad.gps = !bad.gps,
            "xmp" => bad.xmp = !bad.xmp,
            _ => bad.icc = !bad.icc,
        }
        assert_eq!(
            locates_more(&row(bad)),
            vec![(fixture.to_string(), category.to_string())],
            "{fixture}: perturbed {category}"
        );
    }
    // And through the real path: blank the GPS fields of a record's text.
    let c = pick("heic-exif-basic");
    let rec = read_record(&c.record);
    let names = field_names(c);
    let mut fields = tools::parse_fields(&names, &rec.stdout).expect("fields");
    for (n, f) in names.iter().zip(fields.iter_mut()) {
        if n.starts_with("Composite:GPS") {
            *f = None;
        }
    }
    let t = theirs(c, &fields);
    assert!(!t.gps, "the perturbed record has no GPS");
    assert_eq!(
        locates_more(&vec![(c.name.clone(), ours(c), t)]),
        vec![(c.name.clone(), "gps".to_string())]
    );
    // The other direction: a record that claims GPS the audit lacks is named
    // as `reads_more`.
    let c = pick("heic-xmp-basic");
    let fields = recorded_fields(c).expect("recorded");
    let mut t = theirs(c, &fields);
    t.gps = true;
    assert_eq!(
        reads_more(&vec![(c.name.clone(), ours(c), t)]),
        vec![(c.name.clone(), "gps".to_string())]
    );
}

fn live_presence(c: &Case) -> Option<Presence> {
    if oracle::not_run_divergence(&c.record).is_some() {
        return None;
    }
    let names = field_names(c);
    let path = tools::temp_file_with_ext(&c.name, "heic", &c.bytes).expect("temp file");
    // SPEC-076: ExifTool's own account of the file it is about to read, and
    // the committed record's, are both read-succeeded and equal.
    let read = read_check::check_live_read(
        &c.record,
        &path,
        &read_record(&c.record),
        oracle::family_of_record(&c.record),
    );
    let run = tools::run_exiftool_full(&path, &names);
    let _ = std::fs::remove_file(&path);
    read.unwrap_or_else(|e| panic!("{e}"));
    let (stdout, _) = run.unwrap_or_else(|e| panic!("{}: {e}", c.name));
    let fields = tools::parse_fields(&names, &stdout).unwrap_or_else(|e| panic!("{}: {e}", c.name));
    Some(theirs(c, &fields))
}

#[test]
fn category_presence_live_on_heic_fixtures() {
    let test = "category_presence_live_on_heic_fixtures";
    if !live_gate(test) {
        return;
    }
    let live = tools::exiftool_version().unwrap_or_default();
    println!("{test}: live exiftool {live}");
    // Each case is read live once (SPEC-076): the rows and the stale
    // comparison below share the reading.
    let mut readings: Vec<(Case, Presence)> = Vec::new();
    for c in cases() {
        let Some(t) = live_presence(&c) else { continue };
        readings.push((c, t));
    }
    let mut rows: Rows = Vec::new();
    for (c, t) in &readings {
        rows.push((c.name.clone(), ours(c), *t));
    }
    assert_eq!(reads_more(&rows), pins(READS_MORE), "live ExifTool {live}");
    assert_eq!(
        locates_more(&rows),
        pins(LOCATES_MORE),
        "live ExifTool {live}"
    );
    // The committed replay data is what the live tool prints today.
    for (c, t) in &readings {
        let Some(fields) = recorded_fields(c) else {
            continue;
        };
        assert_eq!(
            theirs(c, &fields),
            *t,
            "{}: the committed record is stale (run `just oracle-record`)",
            c.name
        );
    }
}

// ── SPEC-076: the read-succeeded check is red on an unreadable output ───────

/// The loader refuses a record whose reading is not read-succeeded: one
/// non-exempt HEIC record, edited in memory to `# filetype: txt`, fails
/// `load_record`, naming the record and `txt`.
#[test]
fn red_replay_record_read_as_txt() {
    let name = "heic-exif-basic";
    let text = record_text(name);
    load_record(name, &text).expect("control: the committed record passes check_read");
    let edited = tools::set_header_line(&text, "filetype", Some("txt"));
    let err = load_record(name, &edited).expect_err("a record read as txt must fail check_read");
    assert!(
        err.contains("check_read") && err.contains(name) && err.contains("txt"),
        "{err}"
    );
}

/// A pinned `READ_FAILS` row is still exact: `heic-seed-brand-avif` (read as
/// AVIF, no error) loads, and with its `# error:` edited to `x` it fails,
/// naming the record.
#[test]
fn red_audit_heic_pinned_row_must_match() {
    let name = "heic-seed-brand-avif";
    let text = record_text(name);
    load_record(name, &text).expect("control: the pinned record passes check_read");
    let edited = tools::set_header_line(&text, "error", Some("x"));
    let err = load_record(name, &edited).expect_err("a pinned row that moved must fail");
    assert!(
        err.contains("check_read") && err.contains(name) && err.contains("READ_FAILS"),
        "{err}"
    );
}
