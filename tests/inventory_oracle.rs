//! SPEC-013: inventory parity against ExifTool.
//!
//! The audit model lists every IFD entry it found and every located region. This
//! file checks that listing, as a multiset of `(group, tag id)` plus the set of
//! region kinds, against `exiftool -a -u -G1 -H -s` over five corpora: the
//! hand-built fixtures, the DEC-008 one-entry TIFFs and the three fuzz-seed
//! directories (249 inputs, 180 distinct by content). The model and the pinned
//! divergences are in `tests/support/inventory.rs`; the committed ExifTool
//! listings are in `tests/oracle-fixtures/exiftool-inventory/`.
//!
//! Live tests run ExifTool (they skip loudly without it;
//! `DIAMOND_EXIF_REQUIRE_ORACLE=1` turns a missing tool into a failure); replay
//! tests run the same comparator against the committed records with no tool.
//! Both go through `inventory::{ours, theirs, diff}` and `KNOWN_DIVERGENCES`:
//! an input either agrees exactly or has a pinned divergence that names the
//! exact difference. ExifTool is run, never read, never linked.

#[path = "support/audit_tags.rs"]
mod audit_tags;
#[path = "support/inventory.rs"]
mod inventory;
#[path = "support/inventory_corpus.rs"]
mod inventory_corpus;
#[path = "support/mutate.rs"]
mod mutate;
#[path = "support/oracle_jpeg.rs"]
mod oracle_jpeg;
#[path = "support/oracle_png.rs"]
mod oracle_png;
#[path = "support/oracle_tiff.rs"]
mod oracle_tiff;
#[path = "support/oracle_webp.rs"]
mod oracle_webp;
#[path = "support/png_shapes.rs"]
mod png_shapes;
#[path = "support/real_shapes.rs"]
mod real_shapes;
#[path = "support/tools.rs"]
mod tools;
#[path = "support/webp_shapes.rs"]
mod webp_shapes;

use exif_core::audit::audit;
use exif_core::tiff::{entry_budget, Container};
use exif_core::Error;
use inventory::{
    check_against, diff, inventory_of, ours, ours_of, parse_stdout, theirs, CheckError, Class,
    Inventory, Line, ParseError, RegionKind, Side, KNOWN_DIVERGENCES,
};
use inventory_corpus::{Distinct, Input};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

const REQUIRE_VAR: &str = "DIAMOND_EXIF_REQUIRE_ORACLE";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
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

// ── helpers ─────────────────────────────────────────────────────────────────

fn all_inputs() -> Vec<Input> {
    inventory_corpus::all_inputs(&root())
}

fn distinct_inputs() -> Vec<Distinct> {
    inventory_corpus::distinct(&all_inputs())
}

fn records() -> BTreeMap<&'static str, inventory::RecordFile> {
    inventory_corpus::CORPORA
        .iter()
        .map(|&corpus| (corpus, inventory_corpus::checked_record(&root(), corpus)))
        .collect()
}

/// The committed section of an input key (`<corpus>/<name>`).
fn section_of(
    recs: &BTreeMap<&'static str, inventory::RecordFile>,
    key: &str,
) -> inventory::Section {
    let (corpus, name) = key.split_once('/').expect("a corpus/name key");
    recs.get(corpus)
        .unwrap_or_else(|| panic!("no record for corpus {corpus}"))
        .sections
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no section {name} in the {corpus} record"))
        .clone()
}

fn bytes_of(key: &str) -> Vec<u8> {
    all_inputs()
        .into_iter()
        .find(|i| i.key() == key)
        .unwrap_or_else(|| panic!("no input {key}"))
        .bytes
}

/// Their inventory of a committed section, for an input of the given container.
/// For a bare TIFF the region-group lines are the decoded contents of a
/// directory-valued tag (Class H) and are dropped.
fn their_inventory(lines: &[Line], is_jpeg: bool) -> Inventory {
    let mut inv = inventory_of(lines).expect("classifiable groups");
    if !is_jpeg {
        inv.regions.clear();
    }
    inv
}

/// Compare one distinct input against `their` inventory and the table.
fn check_input(d: &Distinct, their: &Inventory) -> Result<(), CheckError> {
    let a = audit(&d.canonical.bytes);
    let mine = ours_of(&d.canonical.bytes, &a);
    let d_ = diff(&mine, their);
    check_against(KNOWN_DIVERGENCES, &d.canonical.key(), &d_, a.health().clean)
}

fn replay_all() -> Vec<CheckError> {
    let recs = records();
    let mut errors = Vec::new();
    for d in distinct_inputs() {
        if inventory_corpus::is_not_run(&d) {
            continue;
        }
        let sec = section_of(&recs, &d.canonical.key());
        let their = their_inventory(&sec.lines, d.canonical.is_jpeg());
        if let Err(e) = check_input(&d, &their) {
            errors.push(e);
        }
    }
    errors
}

/// One live ExifTool run: the warnings, the kept lines and the read-succeeded
/// evidence of the same `-H` listing.
struct Live {
    stderr: Vec<String>,
    lines: Vec<Line>,
    evidence: inventory::Evidence,
}

/// Run ExifTool alone on one input, under the tool time limit.
fn live_read(input: &Input) -> Live {
    let path = tools::temp_file_with_ext("inventory-live", input.ext(), &input.bytes)
        .expect("write temp file");
    let args: Vec<String> = inventory::COMMAND_ARGS
        .iter()
        .map(|s| s.to_string())
        .collect();
    let run = tools::run_tool("exiftool", &args, &path);
    let _ = std::fs::remove_file(&path);
    let out = run.unwrap_or_else(|e| panic!("exiftool on {}: {e}", input.key()));
    let stdout = tools::decode_lossless(&out.stdout);
    let stderr = tools::decode_lossless(&out.stderr);
    let lines = parse_stdout(&stdout).unwrap_or_else(|e| panic!("{}: {e}", input.key()));
    let evidence =
        inventory::evidence_of(&stdout).unwrap_or_else(|e| panic!("{}: {e}", input.key()));
    Live {
        stderr: tools::warning_lines(&stderr, &path),
        lines,
        evidence,
    }
}

/// The live read-succeeded check of one reading, by the section key the input
/// is recorded under (SPEC-075).
fn live_check(key: &str, input: &Input, live: &Live) -> Result<(), String> {
    inventory::check_read(key, input.ext(), &live.evidence)
}

/// [`live_read`] and the read-succeeded check: ExifTool must have read the file
/// as its expected type, or the section must be one of the pinned rows.
fn live_checked(input: &Input) -> Result<Live, String> {
    let live = live_read(input);
    live_check(&input.key(), input, &live)?;
    Ok(live)
}

/// The warnings and the kept lines of a checked live run.
fn live_lines(input: &Input) -> (Vec<String>, Vec<Line>) {
    let live = live_checked(input).unwrap_or_else(|e| panic!("{e}"));
    (live.stderr, live.lines)
}

/// Live parity over the distinct inputs selected by `pick`: ExifTool's answer
/// is the committed one and the comparison against the table is clean.
fn live_parity(pick: impl Fn(&Distinct) -> bool) -> usize {
    let recs = records();
    let mut checked = 0usize;
    let mut errors: Vec<String> = Vec::new();
    for d in distinct_inputs().into_iter().filter(|d| pick(d)) {
        if inventory_corpus::is_not_run(&d) {
            // Never run: ExifTool does not return on it.
            continue;
        }
        let live = live_read(&d.canonical);
        let (stderr, lines) = (live.stderr.clone(), live.lines.clone());
        let sec = section_of(&recs, &d.canonical.key());
        if lines != sec.lines || stderr != sec.stderr {
            errors.push(format!(
                "{}: the live listing differs from the committed record (re-record and review)",
                d.canonical.key()
            ));
        }
        // Read-succeeded, by the canonical key, and the same evidence as the
        // committed section (SPEC-075).
        if let Err(e) = live_check(&d.canonical.key(), &d.canonical, &live) {
            errors.push(e);
        }
        if sec.evidence().ok().flatten().as_ref() != Some(&live.evidence) {
            errors.push(format!(
                "inventory_read: {}: the live evidence {:?} differs from the committed one (re-record and review)",
                d.canonical.key(),
                live.evidence
            ));
        }
        match inventory_of(&lines) {
            Ok(mut their) => {
                if !d.canonical.is_jpeg() {
                    their.regions.clear();
                }
                if let Err(e) = check_input(&d, &their) {
                    errors.push(e.to_string());
                }
            }
            Err(e) => errors.push(format!("{}: {e}", d.canonical.key())),
        }
        checked += 1;
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    checked
}

fn divergences_of(class: Class) -> Vec<&'static inventory::Divergence> {
    KNOWN_DIVERGENCES
        .iter()
        .filter(|k| k.class == class)
        .collect()
}

fn keys_of(class: Class) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = divergences_of(class).iter().map(|k| k.fixture).collect();
    v.sort_unstable();
    v
}

fn count_of(inv: &Inventory, group: &str, id: u16) -> usize {
    inv.tags.get(&(group.to_string(), id)).copied().unwrap_or(0)
}

fn ours_of_key(key: &str) -> Inventory {
    let bytes = bytes_of(key);
    ours_of(&bytes, &audit(&bytes))
}

fn theirs_of_key(key: &str) -> Inventory {
    let recs = records();
    let is_jpeg = bytes_of(key).starts_with(&[0xFF, 0xD8]);
    their_inventory(&section_of(&recs, key).lines, is_jpeg)
}

// ── the parser and the model ────────────────────────────────────────────────

#[test]
fn directory_valued_ids_are_exactly_the_eight_and_each_has_a_fixture() {
    let mut ids = inventory::DIRECTORY_VALUED.to_vec();
    ids.sort_unstable();
    assert_eq!(
        ids,
        vec![0x014A, 0x02BC, 0x83BB, 0x8649, 0x8769, 0x8773, 0x8825, 0xA005]
    );
    // Each id is an entry of at least one input, read by the audit itself.
    let mut seen: BTreeSet<u16> = BTreeSet::new();
    for input in all_inputs() {
        for item in audit(&input.bytes).items() {
            if let exif_core::audit::ItemKind::Tag { tag, .. } = item.kind() {
                if inventory::DIRECTORY_VALUED.contains(&tag) {
                    seen.insert(tag);
                }
            }
        }
    }
    let want: BTreeSet<u16> = inventory::DIRECTORY_VALUED.iter().copied().collect();
    assert_eq!(seen, want, "every directory-valued id has an input");
    // And the one-entry fixture of each of the four decoded ids is in the
    // audit-tags corpus, which is where ExifTool's non-listing of them is
    // measured (see the next test).
    for id in [0x02BC_u16, 0x83BB, 0x8649, 0x8773] {
        let key = format!("audit-tags/tag-{id:04x}");
        assert!(
            all_inputs().iter().any(|i| i.key() == key),
            "no fixture {key}"
        );
    }
}

/// Class H, the other half: a bare TIFF's region-group lines come only from the
/// four ids whose content ExifTool decodes elsewhere.
#[test]
fn tiff_region_lines_come_only_from_directory_valued_ids() {
    let recs = records();
    let mut with_regions = 0usize;
    for d in distinct_inputs() {
        if d.canonical.is_jpeg() || inventory_corpus::is_not_run(&d) {
            continue;
        }
        let sec = section_of(&recs, &d.canonical.key());
        let raw = inventory_of(&sec.lines).expect("classifiable");
        if raw.regions.is_empty() {
            continue;
        }
        with_regions += 1;
        let a = audit(&d.canonical.bytes);
        let carries = a.items().iter().any(|i| {
            matches!(i.kind(), exif_core::audit::ItemKind::Tag { tag, .. }
                if [0x02BC_u16, 0x83BB, 0x8649, 0x8773].contains(&tag))
        });
        assert!(
            carries,
            "{}: ExifTool lists region groups {:?} but the TIFF has none of the four decoded ids",
            d.canonical.key(),
            raw.regions
        );
    }
    println!("TIFF inputs with region-group lines: {with_regions}");
}

#[test]
fn inventory_groups_map_ifd_kinds_and_number_the_chain() {
    use exif_core::tiff::IfdKind;
    assert_eq!(inventory::group_of(IfdKind::Ifd0, 0), "IFD0");
    assert_eq!(inventory::group_of(IfdKind::Ifd1, 0), "IFD1");
    assert_eq!(inventory::group_of(IfdKind::Exif, 0), "ExifIFD");
    assert_eq!(inventory::group_of(IfdKind::Gps, 0), "GPS");
    assert_eq!(inventory::group_of(IfdKind::Interop, 0), "InteropIFD");
    assert_eq!(inventory::group_of(IfdKind::Sub, 7), "SubIFD*");
    assert_eq!(inventory::group_of(IfdKind::Chain, 0), "IFD2");
    assert_eq!(inventory::group_of(IfdKind::Chain, 1), "IFD3");

    // The chain fixture, read by the audit: IFD0, IFD1, IFD2, IFD3.
    let chain = ours_of_key("fixtures/tiff-chain-four");
    let want: BTreeMap<(String, u16), usize> = [
        (("IFD0".to_string(), 0x010f), 1),
        (("IFD1".to_string(), 0x0110), 1),
        (("IFD2".to_string(), 0x0131), 1),
        (("IFD3".to_string(), 0x013b), 1),
    ]
    .into_iter()
    .collect();
    assert_eq!(chain.tags, want);

    // Numbered per Exif block: two blocks that each carry a four-IFD chain give
    // IFD2 and IFD3 twice, never IFD4 and IFD5.
    let tiff = oracle_tiff::inventory_fixtures()
        .into_iter()
        .find(|(n, _)| *n == "tiff-chain-four")
        .expect("fixture")
        .1;
    let mut jpeg = oracle_jpeg::SOI.to_vec();
    jpeg.extend(oracle_jpeg::exif_app1(&tiff));
    jpeg.extend(oracle_jpeg::exif_app1(&tiff));
    jpeg.extend(oracle_jpeg::sos_header());
    jpeg.extend(oracle_jpeg::SCAN);
    jpeg.extend(oracle_jpeg::EOI);
    let two = ours(&audit(&jpeg));
    assert_eq!(count_of(&two, "IFD2", 0x0131), 2);
    assert_eq!(count_of(&two, "IFD3", 0x013b), 2);
    assert_eq!(count_of(&two, "IFD0", 0x010f), 2);
    assert!(two.tags.keys().all(|(g, _)| g != "IFD4" && g != "IFD5"));

    // The Exif, GPS and Interop groups, and the pointer tags left out.
    let gi = ours_of_key("seed-tiff_ifd/exif-gps-interop");
    for g in ["ExifIFD", "GPS", "InteropIFD"] {
        assert!(gi.tags.keys().any(|(grp, _)| grp == g), "{g}");
    }
    assert!(gi
        .tags
        .keys()
        .all(|(_, id)| !inventory::DIRECTORY_VALUED.contains(id)));
}

#[test]
fn sub_ifd_names_are_pinned_on_the_three_subifd_fixture() {
    // ExifTool names the three leaf IFDs SubIFD, SubIFD1 and SubIFD2; the
    // inventory normalises the numbering to SubIFD*.
    let recs = records();
    let sec = section_of(&recs, "fixtures/tiff-subifds-three");
    let groups: Vec<&str> = sec.lines.iter().map(|l| l.group.as_str()).collect();
    assert_eq!(groups, vec!["IFD0", "SubIFD", "SubIFD1", "SubIFD2"]);
    let ids: Vec<Option<u32>> = sec.lines.iter().map(|l| l.id).collect();
    assert_eq!(
        ids,
        vec![Some(0x010f), Some(0x0100), Some(0x0101), Some(0x0112)]
    );
    let their = inventory_of(&sec.lines).expect("classifiable");
    assert_eq!(count_of(&their, "SubIFD*", 0x0100), 1);
    assert_eq!(count_of(&their, "SubIFD*", 0x0101), 1);
    assert_eq!(count_of(&their, "SubIFD*", 0x0112), 1);
    // Ours lists the same three, in the same normalised group.
    let mine = ours_of_key("fixtures/tiff-subifds-three");
    assert_eq!(mine.tags, their.tags);
}

#[test]
fn theirs_parser_drops_file_level_groups_and_synthetic_ids() {
    let stdout = "\
[ExifTool]           - ExifToolVersion                 : 13.55
[System]             - FileName                        : x
[File]               - FileType                        : TIFF
[IFD0]          0x010f Make                            : Canon
[IFD0]               - ThumbnailImage                  : (Binary data 3 bytes)
[ExifIFD]       0x9003 DateTimeOriginal                : 2024:01:01 00:00:00
a continuation line of a multi-line value
[GPS]           0x0001 GPSLatitudeRef                  : North
[Composite]          - ImageSize                       : 4x2
";
    let lines = parse_stdout(stdout).expect("parses");
    // File-level groups are gone; the synthetic IFD0 line is still a line (it
    // is kept in the record) but is not an inventory entry.
    let kept: Vec<(&str, Option<u32>)> = lines.iter().map(|l| (l.group.as_str(), l.id)).collect();
    assert_eq!(
        kept,
        vec![
            ("IFD0", Some(0x010f)),
            ("IFD0", None),
            ("ExifIFD", Some(0x9003)),
            ("GPS", Some(0x0001)),
        ]
    );
    let inv = theirs(stdout).expect("classifies");
    assert_eq!(inv.tags.len(), 3, "{:?}", inv.tags);
    assert_eq!(count_of(&inv, "IFD0", 0x010f), 1);
    assert!(inv.regions.is_empty());
}

#[test]
fn theirs_parser_rejects_an_unknown_group() {
    let err = theirs("[MakerNotes]    0x0001 Quality : 1\n").expect_err("unknown group");
    assert!(
        matches!(&err, ParseError::UnknownGroup { group, .. } if group == "MakerNotes"),
        "{err:?}"
    );
    assert!(err.to_string().contains("UNMODELLED_GROUPS"), "{err}");
    // Not a silent drop even when it is the only line of a file.
    assert!(theirs("[Nikon] 0x0001 Foo : 1").is_err());
    // The two SPEC-019 shape-only groups are named, so they are accepted.
    assert!(theirs("[Canon] 0x0001 Foo : 1").is_ok());
    assert!(theirs("[AROT] 0x0006 HDRGainCurveSize : 256").is_ok());
    // A bad id is its own error.
    assert!(matches!(
        theirs("[IFD0] zzz Make : x"),
        Err(ParseError::BadId(_))
    ));
    // An EXIF-family id wider than 16 bits cannot be a tag number.
    assert!(matches!(
        theirs("[IFD0] 0x10000 Make : x"),
        Err(ParseError::BadId(_))
    ));
    // The two named groups are accepted, and nothing else is.
    assert!(theirs("[JFIF] 0x0000 JFIFVersion : 1.01").is_ok());
    assert!(theirs("[Photoshop] 0x0408 GridGuidesInfo : x").is_ok());
}

#[test]
fn theirs_parser_maps_region_groups_by_prefix() {
    let cases = [
        ("[XMP-xmp]            - CreatorTool : T", RegionKind::Xmp),
        ("[XMP-dc]             - Title : T", RegionKind::Xmp),
        ("[IPTC]          0x0005 ObjectName : T", RegionKind::Iptc),
        ("[ICC-header]    0x0004 ProfileCMMType : ", RegionKind::Icc),
        (
            "[ICC_Profile]        - ProfileDescription : x",
            RegionKind::Icc,
        ),
        ("[JUMBF]              - JUMDType : 0", RegionKind::Jumbf),
    ];
    for (line, kind) in cases {
        let inv = theirs(line).unwrap_or_else(|e| panic!("{line}: {e}"));
        assert_eq!(
            inv.regions.iter().copied().collect::<Vec<_>>(),
            vec![kind],
            "{line}"
        );
        assert!(inv.tags.is_empty(), "{line}: a region line is not a tag");
    }
    // Unmodelled groups are dropped without a region.
    let inv = theirs("[JFIF] 0x0000 JFIFVersion : 1.01\n[Photoshop] 0x0408 X : y").expect("ok");
    assert!(inv.regions.is_empty() && inv.tags.is_empty());
    // Several region lines give one region.
    let inv = theirs("[ICC-header] 0x0004 A : \n[ICC-header] 0x0008 B : \n[ICC_Profile] - C : x")
        .expect("ok");
    assert_eq!(inv.regions.len(), 1);
}

#[test]
fn distinct_inputs_are_counted_once_across_seed_directories() {
    let all = all_inputs();
    // 255 + the 8 `jfif-*` seeds SPEC-040 added to the JPEG corpus and the
    // same 8 copied into the audit corpus.
    // SPEC-066: and 4 + 4 hand-built (TIFF and JPEG), 4 `tiff_ifd` seeds and
    // their 4 copies in the audit corpus.
    // SPEC-068: and the four C2PA audit seeds (two JPEG into `seed-audit`, a PNG
    // and a WebP into `png-webp`, which is not one of the five).
    assert_eq!(all.len(), 289, "inputs over the five corpora");
    let per_corpus: Vec<usize> = inventory_corpus::CORPORA
        .iter()
        .map(|c| all.iter().filter(|i| i.corpus == *c).count())
        .collect();
    // 63 hand-built (12 + 2 TIFF, 44 + 5 JPEG; SPEC-035 added two), 41 DEC-008 ids, and the seeds
    // (32 TIFF, 37 JPEG, 82 audit; SPEC-033 added `audit-copyright-only-le`;
    // SPEC-040 added 8 JFIF seeds to each of the JPEG and audit corpora).
    // SPEC-068: and the two JPEG C2PA seeds in the audit corpus.
    assert_eq!(per_corpus, vec![71, 41, 36, 45, 96]);
    let keys: BTreeSet<String> = all.iter().map(Input::key).collect();
    assert_eq!(keys.len(), all.len(), "keys are unique");

    let distinct = inventory_corpus::distinct(&all);
    assert_eq!(distinct.len(), 204, "distinct inputs by content");
    let members: usize = distinct.iter().map(|d| d.keys.len()).sum();
    assert_eq!(members, all.len(), "every input belongs to one group");

    // The audit directory copies the other two seed directories under a prefix:
    // 32 + 37 of its 78 seeds are aliases of an earlier seed, none is a
    // canonical name.
    let aliases = |prefix: &str, target: &str| -> usize {
        distinct
            .iter()
            .filter(|d| {
                d.canonical.corpus == target
                    && d.keys
                        .iter()
                        .any(|k| k.starts_with(&format!("seed-audit/{prefix}")))
            })
            .count()
    };
    assert_eq!(aliases("tiff-", "seed-tiff_ifd"), 32);
    // 37 + the 8 `jfif-*` seeds of SPEC-040.
    assert_eq!(aliases("jpeg-", "seed-jpeg_segments"), 45);
    let audit_canonical = distinct
        .iter()
        .filter(|d| d.canonical.corpus == "seed-audit")
        .count();
    // SPEC-068: and `jpeg-c2pa`, `jpeg-c2pa-split`.
    assert_eq!(audit_canonical, 15, "the fifteen audit-only shapes");
    // A canonical key is the first corpus's: fixtures before audit-tags before
    // the seed directories.
    for d in &distinct {
        assert_eq!(d.keys[0], d.canonical.key());
    }
}

// ── replay ──────────────────────────────────────────────────────────────────

#[test]
fn replay_every_corpus_is_clean_except_pinned_divergences() {
    let recs = records();
    // The record of each corpus has exactly the corpus's inputs, in order, and
    // byte-identical inputs have identical listings.
    let all = all_inputs();
    let mut by_bytes: BTreeMap<&[u8], Vec<Line>> = BTreeMap::new();
    for corpus in inventory_corpus::CORPORA {
        let rec = &recs[corpus];
        let names: Vec<&str> = rec.sections.iter().map(|s| s.name.as_str()).collect();
        let want: Vec<String> = all
            .iter()
            .filter(|i| i.corpus == corpus)
            .map(|i| i.name.clone())
            .collect();
        assert_eq!(names, want, "{corpus}: sections are the corpus's inputs");
    }
    for input in &all {
        let sec = section_of(&recs, &input.key());
        match by_bytes.get(input.bytes.as_slice()) {
            Some(lines) => assert_eq!(lines, &sec.lines, "{}: twin listings differ", input.key()),
            None => {
                by_bytes.insert(input.bytes.as_slice(), sec.lines.clone());
            }
        }
    }

    let errors = replay_all();
    assert!(
        errors.is_empty(),
        "{} unexplained or changed differences:\n{}",
        errors.len(),
        errors
            .iter()
            .map(CheckError::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    );

    // The table is exactly what was compared: every row names a distinct input,
    // no row twice, and the count of rows is the measured set.
    // (The png-webp rows, Class P, are SPEC-036's and are checked by its own
    // tests; this replay covers the five older corpora.)
    let old: Vec<&inventory::Divergence> = KNOWN_DIVERGENCES
        .iter()
        .filter(|k| k.class != Class::P)
        .collect();
    let keys: BTreeSet<&str> = old.iter().map(|k| k.fixture).collect();
    assert_eq!(keys.len(), old.len(), "a row twice");
    let canonical: BTreeSet<String> = distinct_inputs()
        .iter()
        .map(|d| d.canonical.key())
        .collect();
    for k in &keys {
        assert!(canonical.contains(*k), "{k} is not a canonical input key");
    }
    assert_eq!(
        old.len(),
        34,
        "5 A, 2 B, 1 C, 4 D, 1 E, 6 F, 15 R (one R row is new: DEC-012's Photoshop rule)"
    );
}

#[test]
fn replay_inventory_headers_record_command_version_and_stderr() {
    let recs = records();
    for corpus in inventory_corpus::CORPORA {
        let rec = &recs[corpus];
        assert_eq!(rec.command, "exiftool -a -u -G1 -H -s <file>", "{corpus}");
        assert_eq!(rec.version, "13.55", "{corpus}");
        assert_eq!(rec.corpus, corpus);
        // No file-level group ever reaches a record, and every group is one
        // the comparator classifies.
        for s in &rec.sections {
            for l in &s.lines {
                assert!(
                    !inventory::FILE_LEVEL_GROUPS.contains(&l.group.as_str()),
                    "{corpus}/{}: file-level group {}",
                    s.name,
                    l.group
                );
                assert!(
                    inventory::classify_group(&l.group).is_some(),
                    "{corpus}/{}: unclassified group {}",
                    s.name,
                    l.group
                );
            }
            // Measured: ExifTool wrote nothing to stderr for any input.
            assert!(s.stderr.is_empty(), "{corpus}/{}: {:?}", s.name, s.stderr);
        }
    }
    // The record format carries stderr lines and outcomes (round trip).
    let sec = inventory::section_text(
        "x",
        Some("not run: because"),
        None,
        &["Warning: a - <file>".to_string(), "Warning: b".to_string()],
        &[Line {
            group: "IFD0".into(),
            id: Some(0x010f),
            name: "Make".into(),
        }],
    );
    let text = format!("{}{sec}", inventory::record_header("13.55", "c"));
    let parsed = inventory::parse_record(&text).expect("round trip");
    assert_eq!(parsed.sections.len(), 1);
    let s = &parsed.sections[0];
    assert_eq!(s.outcome.as_deref(), Some("not run: because"));
    assert_eq!(s.stderr, vec!["Warning: a - <file>", "Warning: b"]);
    assert_eq!(s.lines.len(), 1);
}

#[test]
fn replay_two_hop_cycle_is_recorded_not_run() {
    let recs = records();
    for key in [
        "seed-tiff_ifd/two-hop-cycle",
        "seed-audit/tiff-two-hop-cycle",
    ] {
        let sec = section_of(&recs, key);
        let outcome = sec.outcome.as_deref().unwrap_or("");
        assert!(outcome.starts_with("not run:"), "{key}: {outcome:?}");
        assert!(outcome.contains("exiftool-two-hop-cycle-does-not-return"));
        assert!(sec.lines.is_empty() && sec.stderr.is_empty(), "{key}");
    }
    // It is the only one.
    let not_run = recs
        .values()
        .flat_map(|r| r.sections.iter())
        .filter(|s| s.outcome.is_some())
        .count();
    assert_eq!(not_run, 2, "the seed and its audit-directory copy");
    // And the table says so: a Class E row, never compared.
    let e = divergences_of(Class::E);
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].fixture, "seed-tiff_ifd/two-hop-cycle");
    assert_eq!(e[0].right_side, Side::Neither);
    let d = inventory_corpus::distinct(&all_inputs());
    let hop = d
        .iter()
        .find(|d| d.canonical.key() == "seed-tiff_ifd/two-hop-cycle")
        .expect("input");
    assert!(inventory_corpus::is_not_run(hop));
    assert_eq!(hop.keys.len(), 2);
}

// ── live ────────────────────────────────────────────────────────────────────

#[test]
fn live_inventory_parity_on_hand_built_fixtures() {
    if !live_gate("live_inventory_parity_on_hand_built_fixtures") {
        return;
    }
    let n = live_parity(|d| d.canonical.corpus == "fixtures");
    assert_eq!(n, 71, "all 71 hand-built fixtures are distinct and run");
}

#[test]
fn live_inventory_parity_on_the_audit_tag_fixtures() {
    if !live_gate("live_inventory_parity_on_the_audit_tag_fixtures") {
        return;
    }
    let n = live_parity(|d| d.canonical.corpus == "audit-tags");
    assert_eq!(n, 41);
}

#[test]
fn live_inventory_parity_on_the_seed_corpora() {
    if !live_gate("live_inventory_parity_on_the_seed_corpora") {
        return;
    }
    let n = live_parity(|d| d.canonical.corpus.starts_with("seed-"));
    // 82 distinct seeds (SPEC-033 added one) and the 8 JFIF seeds of SPEC-040,
    // minus the one ExifTool never returns on; SPEC-068: and the two JPEG C2PA seeds.
    assert_eq!(n, 91);
}

// ── the classes ─────────────────────────────────────────────────────────────

#[test]
fn class_a_unreadable_values_are_ours_only_and_still_present() {
    assert_eq!(
        keys_of(Class::A),
        vec![
            "seed-tiff_ifd/ascii-count-past-eof",
            "seed-tiff_ifd/count-overflow",
            "seed-tiff_ifd/count-overflow-be",
            "seed-tiff_ifd/payload-past-eof",
            "seed-tiff_ifd/payload-past-eof-be",
        ]
    );
    for k in divergences_of(Class::A) {
        assert!(k.theirs_only.is_empty() && !k.ours_hides && k.right_side == Side::Ours);
        let mine = ours_of_key(k.fixture);
        let their = theirs_of_key(k.fixture);
        for &(g, id, n) in k.ours_only {
            // The entry is in the audit, and ExifTool lists none of it.
            assert!(count_of(&mine, g, id) >= n, "{}: {g} {id:#06x}", k.fixture);
            assert_eq!(count_of(&their, g, id), 0, "{}: {g} {id:#06x}", k.fixture);
        }
    }
}

#[test]
fn class_b_revisited_ifd_is_theirs_only_and_still_present() {
    assert_eq!(
        keys_of(Class::B),
        vec![
            "seed-tiff_ifd/exif-points-at-ifd0",
            "seed-tiff_ifd/self-cycle"
        ]
    );
    for k in divergences_of(Class::B) {
        assert!(k.ours_only.is_empty() && k.ours_hides && k.right_side == Side::Ours);
        let bytes = bytes_of(k.fixture);
        let a = audit(&bytes);
        // The same bytes: the entry ExifTool lists a second time is already in
        // our IFD0 listing, once; we visit an offset once (DEC-005) and say so.
        let mine = ours(&a);
        let their = theirs_of_key(k.fixture);
        assert_eq!(count_of(&mine, "IFD0", 0x0100), 1, "{}", k.fixture);
        assert_eq!(count_of(&their, "IFD0", 0x0100), 1, "{}", k.fixture);
        assert!(
            !a.health().clean && a.health().exif_issues > 0,
            "{}",
            k.fixture
        );
        let c = Container::parse(&bytes).expect("parses");
        assert!(
            c.issues()
                .iter()
                .any(|i| matches!(i.error(), Error::CyclicIfd { .. })),
            "{}: {:?}",
            k.fixture,
            c.issues()
        );
    }
}

#[test]
fn class_c_depth_limit_is_theirs_only_and_the_file_is_not_clean() {
    assert_eq!(keys_of(Class::C), vec!["seed-tiff_ifd/deep-nesting"]);
    let key = "seed-tiff_ifd/deep-nesting";
    let bytes = bytes_of(key);
    let a = audit(&bytes);
    // 8 SubIFD entries here, 11 there: the three extra levels.
    assert_eq!(count_of(&ours(&a), "SubIFD*", 0x0100), 8);
    assert_eq!(count_of(&theirs_of_key(key), "SubIFD*", 0x0100), 11);
    // Not silent: the depth limit is an issue and the file is not clean.
    assert!(!a.health().clean && a.health().exif_issues > 0);
    let c = Container::parse(&bytes).expect("parses");
    assert!(c
        .issues()
        .iter()
        .any(|i| matches!(i.error(), Error::IfdDepthExceeded { .. })));
}

#[test]
fn class_d_caps_and_budget_are_ours_only_and_still_present() {
    assert_eq!(
        keys_of(Class::D),
        vec![
            "seed-audit/audit-many-overlapping-ifds",
            "seed-tiff_ifd/entry-budget-exact",
            "seed-tiff_ifd/entry-budget-over",
            "seed-tiff_ifd/overlapping-subifds",
        ]
    );
    for k in divergences_of(Class::D) {
        assert!(k.theirs_only.is_empty() && !k.ours_hides && k.right_side == Side::Neither);
        let bytes = bytes_of(k.fixture);
        let mine = ours(&audit(&bytes));
        for &(g, id, n) in k.ours_only {
            assert!(count_of(&mine, g, id) >= n, "{}: {g} {id:#06x}", k.fixture);
        }
        // Ours is within the documented len/12 entry budget (DEC-001).
        let c = Container::parse(&bytes).expect("parses");
        assert!(
            c.entry_count() <= entry_budget(bytes.len()),
            "{}: {} entries, budget {}",
            k.fixture,
            c.entry_count(),
            entry_budget(bytes.len())
        );
    }
    // ExifTool keeps the first 10 SubIFDs of an array: it lists no SubIFD entry
    // at all for the 255 and 767 overlapping ones.
    for key in [
        "seed-tiff_ifd/overlapping-subifds",
        "seed-audit/audit-many-overlapping-ifds",
    ] {
        assert!(
            theirs_of_key(key).tags.keys().all(|(g, _)| g != "SubIFD*"),
            "{key}"
        );
    }
}

#[test]
fn class_f_jpeg_shapes_match_the_recorded_divergences() {
    assert_eq!(
        keys_of(Class::F),
        vec![
            "fixtures/jpeg-exif-after-scan",
            "fixtures/jpeg-exif-before-and-after-scan",
            "fixtures/jpeg-exif-last-segment-at-eof",
            "fixtures/jpeg-seventeen-exif-last-differs",
            "seed-jpeg_segments/exif-after-scan",
            "seed-jpeg_segments/seventeen-exif",
        ]
    );
    // After the scan: ExifTool lists nothing; every entry we list is flagged as
    // lying after the scan (the audit says where it came from).
    for key in [
        "fixtures/jpeg-exif-after-scan",
        "seed-jpeg_segments/exif-after-scan",
    ] {
        let bytes_tmp = bytes_of(key);
        let a = audit(&bytes_tmp);
        assert!(!a.items().is_empty(), "{key}");
        assert!(a.items().iter().all(|i| i.origin().after_scan), "{key}");
        assert!(theirs_of_key(key).tags.is_empty(), "{key}");
    }
    // Before and after: the first block is shared, the second adds one copy of
    // the tag the block carries.
    let key = "fixtures/jpeg-exif-before-and-after-scan";
    let bytes_tmp = bytes_of(key);
    let a = audit(&bytes_tmp);
    assert!(a.items().iter().any(|i| i.origin().after_scan));
    assert_eq!(count_of(&ours(&a), "IFD0", 0x010f), 2);
    assert_eq!(count_of(&theirs_of_key(key), "IFD0", 0x010f), 1);
    // The last segment ends the file: ExifTool lists nothing, and the audit
    // reports the JPEG-layer damage (no scan, no EOI).
    let key = "fixtures/jpeg-exif-last-segment-at-eof";
    let bytes_tmp = bytes_of(key);
    let a = audit(&bytes_tmp);
    assert!(a.health().jpeg_issues > 0 && !a.health().clean);
    assert!(theirs_of_key(key).tags.is_empty());
    // And the divergence rows say which side is right.
    for k in divergences_of(Class::F) {
        let hides = k.fixture.contains("seventeen");
        assert_eq!(k.ours_hides, hides, "{}", k.fixture);
        assert_eq!(
            k.right_side,
            if hides { Side::Neither } else { Side::Ours },
            "{}",
            k.fixture
        );
    }
}

#[test]
fn seventeenth_block_is_theirs_only_and_the_file_is_not_clean() {
    for (key, tag_group, tag) in [
        (
            "fixtures/jpeg-seventeen-exif-last-differs",
            "IFD0",
            0x010f_u16,
        ),
        ("seed-jpeg_segments/seventeen-exif", "IFD0", 0x010f),
    ] {
        let bytes = bytes_of(key);
        let a = audit(&bytes);
        // Sixteen blocks parsed (the cap), seventeen read by ExifTool.
        assert_eq!(count_of(&ours(&a), tag_group, tag), 16, "{key}");
        assert_eq!(count_of(&theirs_of_key(key), tag_group, tag), 17, "{key}");
        // Not silent: the extra block is an ExtraExif issue and the file is not
        // clean.
        assert!(!a.health().clean && a.health().jpeg_issues > 0, "{key}");
        let meta = exif_core::jpeg::read(&bytes).expect("a JPEG");
        let extra = meta
            .jpeg_issues()
            .iter()
            .filter(|i| matches!(i.error(), Error::ExtraExif { .. }))
            .count();
        assert!(extra >= 1, "{key}: no ExtraExif issue");
        let k = KNOWN_DIVERGENCES
            .iter()
            .find(|k| k.fixture == key)
            .expect("a row");
        assert!(k.ours_hides && k.ours_only.is_empty() && !k.theirs_only.is_empty());
    }
}

/// Process rule 2: every divergence has a question in `guidance/questions.yaml`.
#[test]
fn every_divergence_names_an_existing_question() {
    let text = std::fs::read_to_string(root().join("guidance/questions.yaml"))
        .expect("read guidance/questions.yaml");
    for k in KNOWN_DIVERGENCES {
        assert!(
            text.contains(&format!("  - id: {}\n", k.question)),
            "{}: no question {} in guidance/questions.yaml",
            k.fixture,
            k.question
        );
        assert!(!k.measured.is_empty(), "{}: no measured output", k.fixture);
    }
}

#[test]
fn ours_hides_implies_not_clean_for_every_divergence() {
    let mut hiding = 0usize;
    for k in KNOWN_DIVERGENCES {
        assert!(
            k.hides_is_consistent(),
            "{}: ours_hides disagrees with its sets",
            k.fixture
        );
        if k.class == Class::E || k.class == Class::P {
            // The png-webp rows (Class P) have their own test, SPEC-036.
            continue;
        }
        if k.ours_hides {
            hiding += 1;
            let bytes_tmp = bytes_of(k.fixture);
            let a = audit(&bytes_tmp);
            assert!(
                !a.health().clean,
                "{}: ExifTool lists entries we do not, yet the audit says clean",
                k.fixture
            );
        }
    }
    // B (2), C (1) and F (2: the 17th block).
    assert_eq!(hiding, 5);
}

#[test]
fn the_hides_invariant_goes_red_on_a_clean_file() {
    // Control: the deep-nesting divergence with its real health (not clean)
    // passes the comparison.
    let key = "seed-tiff_ifd/deep-nesting";
    let bytes = bytes_of(key);
    let a = audit(&bytes);
    let their = theirs_of_key(key);
    let d = diff(&ours(&a), &their);
    assert!(!a.health().clean);
    assert_eq!(
        check_against(KNOWN_DIVERGENCES, key, &d, a.health().clean),
        Ok(())
    );
    // Red: the same divergence on a hand-patched clean `Health` is refused, by
    // name.
    let mut patched = *a.health();
    patched.clean = true;
    match check_against(KNOWN_DIVERGENCES, key, &d, patched.clean) {
        Err(CheckError::HidesButClean { fixture, diff }) => {
            assert_eq!(fixture, key);
            assert!(diff.contains("theirs only: SubIFD* 0x0100 x3"), "{diff}");
        }
        other => panic!("expected HidesButClean, got {other:?}"),
    }
    // A divergence that hides nothing does not need `clean == false`.
    let key = "seed-tiff_ifd/payload-past-eof";
    let bytes_tmp = bytes_of(key);
    let a = audit(&bytes_tmp);
    assert!(a.health().clean);
    let d = diff(&ours(&a), &theirs_of_key(key));
    assert_eq!(check_against(KNOWN_DIVERGENCES, key, &d, true), Ok(()));
}

#[test]
fn a_divergence_that_stops_being_one_fails() {
    // The input agrees with ExifTool (we feed our own inventory as theirs), yet
    // the table pins a difference for it.
    let key = "seed-tiff_ifd/self-cycle";
    let bytes_tmp = bytes_of(key);
    let a = audit(&bytes_tmp);
    let mine = ours(&a);
    let d = diff(&mine, &mine);
    assert!(d.is_empty());
    assert_eq!(
        check_against(KNOWN_DIVERGENCES, key, &d, false),
        Err(CheckError::StoppedDiverging {
            fixture: key.to_string()
        })
    );
    // And an input with no row and no difference is fine.
    assert_eq!(
        check_against(KNOWN_DIVERGENCES, "fixtures/exif-basic-le", &d, true),
        Ok(())
    );
}

#[test]
fn a_divergence_that_changes_its_diff_fails() {
    let key = "seed-tiff_ifd/deep-nesting";
    let bytes_tmp = bytes_of(key);
    let a = audit(&bytes_tmp);
    let their = theirs_of_key(key);
    let real = diff(&ours(&a), &their);
    assert_eq!(check_against(KNOWN_DIVERGENCES, key, &real, false), Ok(()));

    let changed = |d: &inventory::InventoryDiff| -> bool {
        matches!(
            check_against(KNOWN_DIVERGENCES, key, d, false),
            Err(CheckError::ChangedDiff { .. })
        )
    };
    // Shrinks: one fewer entry.
    let mut shrunk = real.clone();
    *shrunk
        .theirs_only
        .get_mut(&("SubIFD*".to_string(), 0x0100))
        .expect("pinned entry") = 2;
    assert!(changed(&shrunk));
    // Grows: a second entry.
    let mut grown = real.clone();
    grown.theirs_only.insert(("SubIFD*".to_string(), 0x0101), 1);
    assert!(changed(&grown));
    // Grows on the other side.
    let mut other = real.clone();
    other.ours_only.insert(("IFD0".to_string(), 0x010f), 1);
    assert!(changed(&other));
    // A different region difference.
    let mut region = real.clone();
    region.regions_ours_only.insert(RegionKind::Xmp);
    assert!(changed(&region));
    // A difference on an input with no row is unexplained.
    assert!(matches!(
        check_against(KNOWN_DIVERGENCES, "fixtures/exif-basic-le", &real, true),
        Err(CheckError::Unexplained { .. })
    ));
    // The failure message names the pinned and the actual difference.
    let msg = check_against(KNOWN_DIVERGENCES, key, &grown, false)
        .expect_err("changed")
        .to_string();
    assert!(msg.contains("pinned") && msg.contains("0x0101"), "{msg}");
}

// ── regions ─────────────────────────────────────────────────────────────────

#[test]
fn regions_agree_on_xmp_iptc_icc_and_jumbf_fixtures() {
    for (key, kind) in [
        ("fixtures/jpeg-xmp", Some(RegionKind::Xmp)),
        ("fixtures/jpeg-iptc", Some(RegionKind::Iptc)),
        ("fixtures/jpeg-icc-valid", Some(RegionKind::Icc)),
        ("fixtures/jpeg-jumbf-valid", Some(RegionKind::Jumbf)),
        ("fixtures/jpeg-extended-xmp-pair", Some(RegionKind::Xmp)),
        // The absent case: XMP in the wrong marker.
        ("fixtures/jpeg-xmp-in-wrong-marker", None),
    ] {
        let mine = ours_of_key(key).regions;
        let their = theirs_of_key(key).regions;
        let want: BTreeSet<RegionKind> = kind.into_iter().collect();
        assert_eq!(mine, want, "{key}: ours");
        assert_eq!(their, want, "{key}: theirs");
    }
    // DEC-012 changed one case (SPEC-019): Photoshop resources without the
    // 0x0404 one used to give no region; every Photoshop segment is an Iptc
    // region now, and ExifTool lists the Photoshop group only (a pinned row).
    let key = "fixtures/jpeg-iptc-without-0404";
    assert_eq!(
        ours_of_key(key).regions,
        [RegionKind::Iptc].into_iter().collect()
    );
    assert!(theirs_of_key(key).regions.is_empty());
    // The ICC fixture's ExifTool listing: sixteen header lines and the
    // description (measured; the SPEC-013 design predicted fifteen).
    let recs = records();
    let sec = section_of(&recs, "fixtures/jpeg-icc-valid");
    let header = sec.lines.iter().filter(|l| l.group == "ICC-header").count();
    assert_eq!(header, 16);
    assert!(sec
        .lines
        .iter()
        .any(|l| l.group == "ICC_Profile" && l.id.is_none() && l.name == "ProfileDescription"));
    let sec = section_of(&recs, "fixtures/jpeg-jumbf-valid");
    let names: Vec<&str> = sec.lines.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, vec!["JUMDType", "JUMDToggles", "JUMDLabel"]);
}

#[test]
fn stub_icc_and_jumbf_are_listed_by_us_and_not_by_exiftool() {
    let recs = records();
    for (key, kind) in [
        ("fixtures/jpeg-icc-stub", RegionKind::Icc),
        ("fixtures/jpeg-jumbf-stub", RegionKind::Jumbf),
    ] {
        // ExifTool lists nothing at all.
        let sec = section_of(&recs, key);
        assert!(sec.lines.is_empty(), "{key}: {:?}", sec.lines);
        // We locate the region.
        let mine = ours_of_key(key);
        assert_eq!(mine.regions, [kind].into_iter().collect(), "{key}");
        // And the table pins exactly that.
        let k = KNOWN_DIVERGENCES
            .iter()
            .find(|k| k.fixture == key)
            .expect("a row");
        assert_eq!(k.class, Class::R);
        assert_eq!(k.regions_ours_only, &[kind]);
        assert!(k.theirs_only.is_empty() && k.regions_theirs_only.is_empty());
    }
    // Every Class R row (the stub and seed payloads) is a region
    // only ours lists, and ours is the side that locates the segment.
    let r = divergences_of(Class::R);
    assert_eq!(r.len(), 15);
    for k in r {
        assert!(k.ours_only.is_empty() && k.theirs_only.is_empty());
        assert!(!k.regions_ours_only.is_empty() && k.regions_theirs_only.is_empty());
        assert_eq!(k.right_side, Side::Ours);
        let their = theirs_of_key(k.fixture);
        assert!(
            k.regions_ours_only
                .iter()
                .all(|r| !their.regions.contains(r)),
            "{}",
            k.fixture
        );
    }
}

#[test]
fn unmodelled_groups_are_exactly_jfif_and_photoshop() {
    assert_eq!(inventory::UNMODELLED_GROUPS, ["JFIF", "Photoshop"]);
    // Both occur in the committed records, and no other group is dropped for
    // being unmodelled: every group in every record classifies, and the ones
    // that classify as unmodelled are exactly these two.
    let recs = records();
    let mut unmodelled: BTreeSet<String> = BTreeSet::new();
    let mut all_groups: BTreeSet<String> = BTreeSet::new();
    for rec in recs.values() {
        for s in &rec.sections {
            for l in &s.lines {
                all_groups.insert(l.group.clone());
                match inventory::classify_group(&l.group) {
                    Some(inventory::GroupClass::Unmodelled) => {
                        unmodelled.insert(l.group.clone());
                    }
                    Some(_) => {}
                    None => panic!("{}: unclassified group {}", s.name, l.group),
                }
            }
        }
    }
    let want: BTreeSet<String> = ["JFIF", "Photoshop"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(unmodelled, want);
    println!("groups seen in the records: {all_groups:?}");
}

// ── the existing records ────────────────────────────────────────────────────

/// FNV-1a 64, written out (std only).
fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[test]
fn existing_oracle_records_are_byte_identical_to_the_committed_set() {
    assert_eq!(EXISTING_RECORDS.len(), 125);
    let dir = root().join("tests/oracle-fixtures/exiftool");
    for (name, hash) in EXISTING_RECORDS {
        let bytes = std::fs::read(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        // SPEC-071 added `# filetype:` and `# error:` to every `-T` record; the
        // hash is of the record without them.
        let text = std::str::from_utf8(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        let bytes = tools::without_evidence(text).into_bytes();
        assert_eq!(fnv1a_64(&bytes), hash, "{name}: the record changed");
    }
    // And there is nothing else in the directory: the inventory records live in
    // their own directory, so adding them moved none of these.
    let mut on_disk: Vec<String> = std::fs::read_dir(&dir)
        .expect("read records")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        // SPEC-031: the PNG records (`png-*`) are checked by `tests/png_oracle.rs`.
        .filter(|n| !n.starts_with("png-") && !n.starts_with("webp-") && !n.starts_with("heic-"))
        // SPEC-035: the two full-block several-Exif JPEG records are additions.
        .filter(|n| !n.starts_with("jpeg-exif-full-"))
        // SPEC-040: the records of the eight JFIF thumbnail seeds are additions.
        .filter(|n| !n.starts_with("jpeg-seed-jfif-"))
        // SPEC-066: the records of the four fixtures whose IFD table ends at the
        // data end (bare and in a JPEG) and of the four `tiff_ifd` seeds.
        .filter(|n| {
            ![
                "ifd0-next-",
                "exif-ifd-next-",
                "jpeg-ifd0-next-",
                "jpeg-exif-ifd-next-",
                "next-word-",
            ]
            .iter()
            .any(|p| n.starts_with(p))
        })
        .collect();
    on_disk.sort();
    let want: Vec<String> = EXISTING_RECORDS
        .iter()
        .map(|(n, _)| n.to_string())
        .collect();
    assert_eq!(on_disk, want);
}

// Generated from the 125 records committed before SPEC-013 (FNV-1a 64, sorted).
const EXISTING_RECORDS: [(&str, u64); 125] = [
    ("ascii-count-past-eof.txt", 0x79e5bf42df00b8ac),
    ("ascii-edges.txt", 0xf65f8c527883ff8e),
    ("ascii-shapes.txt", 0x848c6dbffc48ee87),
    ("audit-tag-names.txt", 0xa6ea70fd5020a6e3),
    ("chain-be.txt", 0xacf0cb4535868af2),
    ("chain.txt", 0x69389d8e521587ae),
    ("corrupt-subifd.txt", 0xc2bdaef8cfc2c2a4),
    ("count-overflow-be.txt", 0xc0f070639491719f),
    ("count-overflow.txt", 0xa30617cde6c10ae5),
    ("deep-nesting.txt", 0x93e85e0840d5ba7e),
    ("depth-limit-exact.txt", 0x698437094860321a),
    ("entry-budget-exact.txt", 0x01745a4cd47b58c9),
    ("entry-budget-over.txt", 0xec0548c9a8f60be0),
    ("entry-count-past-eof.txt", 0x51cf96191aa10fef),
    ("exif-basic-be.txt", 0x4f5dfcbdc9ffd5b2),
    ("exif-basic-le.txt", 0xf15687e6310fb37c),
    ("exif-gps-full-le.txt", 0x5d005bbc9c3bd39d),
    ("exif-gps-interop.txt", 0x9543dd3371fd046c),
    ("exif-gps-ne-le.txt", 0x200213b7db4f4b42),
    ("exif-gps-nw-le.txt", 0xfbc77992ab83f9b3),
    ("exif-gps-se-be.txt", 0xbe7cac24c2a4ec26),
    ("exif-gps-sw-be.txt", 0xd2d4550bb2975ee3),
    ("exif-points-at-ifd0.txt", 0x40eeeeddae8f2b7d),
    ("gps-corrupt-exif-ok.txt", 0xd0a4cdc254b677dd),
    ("gps-past-eof-exif-ok.txt", 0x9a122437ab1596ff),
    ("hostile-subifds-overlap.txt", 0x7c6146948b8cdf1c),
    ("ifd0-offset-zero.txt", 0x719852073e2e32af),
    ("ifd1-corrupt.txt", 0xbb91d0ce1818840e),
    ("jpeg-ascii-edges.txt", 0x70e8a5d1d231d398),
    ("jpeg-bad-length.txt", 0xd7e2eaf698e5143d),
    ("jpeg-bad-tiff-in-exif.txt", 0x8627f1e82ffaa974),
    ("jpeg-exif-after-eoi.txt", 0x013f1468e62f0d92),
    ("jpeg-exif-after-scan.txt", 0xa0afaf869cbcb677),
    ("jpeg-exif-basic-be.txt", 0xc93f1b138aa91330),
    ("jpeg-exif-basic-le.txt", 0x0b79dc57b7fff27e),
    ("jpeg-exif-before-and-after-scan.txt", 0x70a9c3f019500cec),
    ("jpeg-exif-eoi-no-sos.txt", 0x82cc3101bd7f2863),
    ("jpeg-exif-fatal-then-good.txt", 0xa0d2f3539f742ba2),
    ("jpeg-exif-fifth-byte-nonzero.txt", 0x32a8d3ca7523a88d),
    ("jpeg-exif-five-byte-payload.txt", 0x750038f6d1be61a9),
    ("jpeg-exif-good-then-fatal.txt", 0xf104dd6a10bdd8c6),
    ("jpeg-exif-gps-full-le.txt", 0xb71b115b84728ee7),
    ("jpeg-exif-gps-ne-le.txt", 0x859454d665a3460c),
    ("jpeg-exif-gps-nw-le.txt", 0x7edf18d11916fe7d),
    ("jpeg-exif-gps-se-be.txt", 0x0ca40f58360de708),
    ("jpeg-exif-gps-sw-be.txt", 0xea4b80c677c13c0d),
    ("jpeg-exif-in-app2.txt", 0xdfa3d20ddb409d28),
    ("jpeg-exif-last-segment-at-eof.txt", 0x558d65dd4945cb59),
    ("jpeg-exif-sixth-byte-nonzero.txt", 0xdc2c946ee92f2501),
    ("jpeg-exif-then-com-at-eof.txt", 0x7426b75e945103b4),
    ("jpeg-exif-then-jfif.txt", 0x817c933dcdddcc41),
    ("jpeg-extended-xmp-pair.txt", 0xe019f45220072967),
    ("jpeg-gps-corrupt-exif-ok.txt", 0xe152dd18c2c84457),
    ("jpeg-gps-split-across-two-blocks.txt", 0xe0f5887d8fc831bc),
    ("jpeg-ifd1-corrupt.txt", 0xb52f835ff53bca30),
    ("jpeg-iptc-without-0404.txt", 0xdcb1b4f0ffbadc9c),
    ("jpeg-iptc.txt", 0xf8a480a996f61117),
    ("jpeg-jfif-then-exif.txt", 0x196708ffdc51f939),
    ("jpeg-seed-app-after-scan.txt", 0x47dde5d69188ccdc),
    ("jpeg-seed-app1-len-0.txt", 0xbe004aff6ee1d758),
    ("jpeg-seed-app1-len-1.txt", 0xe2ad2fc9e0b97dc5),
    ("jpeg-seed-app1-len-2.txt", 0xef45e34cfa211ecb),
    ("jpeg-seed-app1-len-ffff.txt", 0x1b97889916c91b39),
    ("jpeg-seed-app1-past-eof.txt", 0x0739ff1a79e2aea3),
    ("jpeg-seed-exif-after-scan.txt", 0x3496649c76aee6ab),
    ("jpeg-seed-exif-and-xmp.txt", 0x008d077d068e0e7b),
    ("jpeg-seed-exif-bad-tiff.txt", 0x2c7e7aff7e1f0be6),
    ("jpeg-seed-exif-five-byte-payload.txt", 0x83113275eb9942f5),
    ("jpeg-seed-exif-in-jpeg.txt", 0xcddea91ebf189f4f),
    ("jpeg-seed-exif-sixth-byte-nonzero.txt", 0x4686a4213a8a5406),
    ("jpeg-seed-extended-xmp-pair.txt", 0xf51ab685b1707678),
    ("jpeg-seed-extended-xmp-short.txt", 0xf6c6c7858faefddc),
    ("jpeg-seed-ff00-stray.txt", 0x5c4f003fe5d1c23e),
    ("jpeg-seed-fill-bytes.txt", 0x8ea669115f2856a3),
    ("jpeg-seed-icc-chunks-mismatch.txt", 0x37643c067051c5cd),
    ("jpeg-seed-icc-chunks-ok.txt", 0xe545397db2c64af2),
    ("jpeg-seed-icc-iptc-jumbf.txt", 0xcc51b1d0903502e0),
    ("jpeg-seed-icc-seq-zero.txt", 0x1b579e270636d755),
    ("jpeg-seed-iptc-8bim.txt", 0xb090def53ad335f8),
    ("jpeg-seed-iptc-truncated-resource.txt", 0x4a5c7e84de200581),
    ("jpeg-seed-jumbf-header.txt", 0xd57ab7a2104563dc),
    ("jpeg-seed-jumbf-short.txt", 0xd7b03bc35ec0eac9),
    ("jpeg-seed-many-ff00.txt", 0xd301cb5ea70c5753),
    ("jpeg-seed-many-segments.txt", 0x440cf02b981ed010),
    ("jpeg-seed-minimal.txt", 0xab66a8c5b0ec8439),
    ("jpeg-seed-no-sos.txt", 0xd48ff6ad1c0f2870),
    ("jpeg-seed-progressive-two-scans.txt", 0x5c8181ae649fca4d),
    ("jpeg-seed-seventeen-exif.txt", 0x573d9e45ac34c616),
    (
        "jpeg-seed-signatures-under-wrong-marker.txt",
        0x28e3e717a6b27a07,
    ),
    ("jpeg-seed-soi-only.txt", 0x1dbe03f85a5f7f48),
    ("jpeg-seed-sos-no-eoi.txt", 0x717fa4dc2c30c69b),
    ("jpeg-seed-stray-bytes.txt", 0x479cd74316cda12e),
    ("jpeg-seed-trailer-after-eoi.txt", 0x260f85812722b476),
    ("jpeg-seed-two-exif.txt", 0x7f099eccd905d1be),
    ("jpeg-seed-xmp-and-extended-xmp.txt", 0xacbb500ed1e6c01d),
    ("jpeg-seventeen-exif-last-differs.txt", 0xdbe7f27734f3491c),
    ("jpeg-signed-float-be.txt", 0xa40158e4c2cb3d76),
    ("jpeg-signed-float-le.txt", 0x9b5e2d76bd453bcc),
    ("jpeg-stray-bytes.txt", 0x380e36e68de3ab4e),
    (
        "jpeg-truncated-between-app1-and-sos.txt",
        0x015ff76d2d5ce7d1,
    ),
    ("jpeg-truncated-mid-app1.txt", 0xeaadc9bf1d09dda9),
    ("jpeg-truncated-mid-scan.txt", 0x9e40825943c0998e),
    ("jpeg-two-exif-disjoint-tags.txt", 0x21144da5f036c0d4),
    ("jpeg-two-exif-same-tag-reversed.txt", 0xd0ddaeff8f4ea86f),
    ("jpeg-two-exif-same-tag.txt", 0xfa105de6e3f837f2),
    ("jpeg-xmp-in-wrong-marker.txt", 0xb1d91dd69e4dc1c4),
    ("jpeg-xmp.txt", 0xe430011a5cea4fd8),
    ("leaf-next-word.txt", 0x78b80209148a3c2e),
    ("malformed-subifds-tag.txt", 0xad15d98b40e631b2),
    ("next-past-eof.txt", 0x414e768fd731d370),
    ("overlapping-subifds.txt", 0x178d1a4554d807f7),
    ("payload-past-eof-be.txt", 0x488e10efe866a5e0),
    ("payload-past-eof.txt", 0x97e2d3649c26c27e),
    ("pointer-bad-count.txt", 0x2edc1519d5238d1a),
    ("self-cycle.txt", 0x08bc8d1b106ce626),
    ("signed-and-float.txt", 0xfea308cb93380378),
    ("signed-float-be.txt", 0x4eaa0e5baf1cc8c8),
    ("signed-float-le.txt", 0x13f0c74d9b84a30a),
    ("subifd-be.txt", 0x7907d79c74cf0b68),
    ("subifd.txt", 0xaef48c028e0b4d14),
    ("subifds-count-over-cap.txt", 0xe770cce2034c9dd3),
    ("truncated-header.txt", 0x02bac1febad20af1),
    ("two-hop-cycle.txt", 0x85d904043923ed71),
    ("valid-be.txt", 0x2a8146e15f893d30),
    ("valid-le.txt", 0xe015beb701611dbe),
];

// ── red-proofs: ours-side perturbation ──────────────────────────────────────

/// The inventory pair of an input: ours (from the bytes) and theirs (from the
/// committed record).
fn pair(key: &str) -> (Inventory, Inventory) {
    (ours_of_key(key), theirs_of_key(key))
}

/// Control first: the unperturbed pair has no difference and no table row.
fn control(key: &str) -> (Inventory, Inventory) {
    let (mine, their) = pair(key);
    let d = diff(&mine, &their);
    assert!(d.is_empty(), "{key}: control run is not clean:\n{d}");
    assert!(KNOWN_DIVERGENCES.iter().all(|k| k.fixture != key));
    (mine, their)
}

#[test]
fn oracle_names_a_dropped_entry() {
    let key = "fixtures/exif-gps-full-le";
    let (mut mine, their) = control(key);
    assert_eq!(mine.tags.remove(&("IFD0".to_string(), 0x010f)), Some(1));
    let d = diff(&mine, &their);
    let want: Multiset = [(("IFD0".to_string(), 0x010f), 1)].into_iter().collect();
    assert_eq!(d.theirs_only, want);
    assert!(d.ours_only.is_empty());
    assert!(d.to_string().contains("theirs only: IFD0 0x010f x1"), "{d}");
    assert!(matches!(
        check_against(&[], key, &d, true),
        Err(CheckError::Unexplained { .. })
    ));
}

type Multiset = inventory::Multiset;

#[test]
fn oracle_names_an_invented_entry() {
    let key = "fixtures/exif-gps-full-le";
    let (mut mine, their) = control(key);
    mine.tags.insert(("ExifIFD".to_string(), 0x9999), 1);
    let d = diff(&mine, &their);
    let want: Multiset = [(("ExifIFD".to_string(), 0x9999), 1)].into_iter().collect();
    assert_eq!(d.ours_only, want);
    assert!(d.theirs_only.is_empty());
    assert!(
        d.to_string().contains("ours only:   ExifIFD 0x9999 x1"),
        "{d}"
    );
    // One more copy of an entry that is there is named by its count.
    let (mut mine, their) = control(key);
    *mine
        .tags
        .get_mut(&("IFD0".to_string(), 0x010f))
        .expect("entry") += 1;
    let d = diff(&mine, &their);
    assert!(d.to_string().contains("ours only:   IFD0 0x010f x1"), "{d}");
}

#[test]
fn oracle_names_a_regrouped_entry() {
    let key = "fixtures/exif-gps-full-le";
    let (mut mine, their) = control(key);
    // A GPS entry labelled as an Exif IFD entry.
    assert_eq!(mine.tags.remove(&("GPS".to_string(), 0x0001)), Some(1));
    mine.tags.insert(("ExifIFD".to_string(), 0x0001), 1);
    let d = diff(&mine, &their);
    let ours_only: Multiset = [(("ExifIFD".to_string(), 0x0001), 1)].into_iter().collect();
    let theirs_only: Multiset = [(("GPS".to_string(), 0x0001), 1)].into_iter().collect();
    assert_eq!(
        (d.ours_only.clone(), d.theirs_only.clone()),
        (ours_only, theirs_only)
    );
    let text = d.to_string();
    assert!(text.contains("ours only:   ExifIFD 0x0001 x1"), "{text}");
    assert!(text.contains("theirs only: GPS 0x0001 x1"), "{text}");
}

#[test]
fn oracle_names_a_renumbered_chain_group() {
    let key = "fixtures/tiff-chain-four";
    let (mine, their) = control(key);
    // IFD2 renumbered as IFD3 (and IFD3 as IFD4, the off-by-one of a chain
    // position).
    let mut moved = Inventory::default();
    for ((g, id), n) in &mine.tags {
        let g2 = match g.as_str() {
            "IFD2" => "IFD3",
            "IFD3" => "IFD4",
            other => other,
        };
        moved.tags.insert((g2.to_string(), *id), *n);
    }
    let d = diff(&moved, &their);
    let ours_only: Multiset = [
        (("IFD3".to_string(), 0x0131), 1),
        (("IFD4".to_string(), 0x013b), 1),
    ]
    .into_iter()
    .collect();
    let theirs_only: Multiset = [
        (("IFD2".to_string(), 0x0131), 1),
        (("IFD3".to_string(), 0x013b), 1),
    ]
    .into_iter()
    .collect();
    assert_eq!(d.ours_only, ours_only);
    assert_eq!(d.theirs_only, theirs_only);
}

#[test]
fn oracle_names_an_extra_region() {
    let key = "fixtures/jpeg-xmp";
    let (mut mine, their) = control(key);
    assert_eq!(mine.regions, [RegionKind::Xmp].into_iter().collect());
    mine.regions.insert(RegionKind::Iptc);
    let d = diff(&mine, &their);
    assert_eq!(
        d.regions_ours_only,
        [RegionKind::Iptc].into_iter().collect()
    );
    assert!(d.to_string().contains("ours only:   region Iptc"), "{d}");
    // And a region we fail to list is named on the other side.
    let (mut mine, their) = control(key);
    mine.regions.clear();
    let d = diff(&mine, &their);
    assert_eq!(
        d.regions_theirs_only,
        [RegionKind::Xmp].into_iter().collect()
    );
    assert!(d.to_string().contains("theirs only: region Xmp"), "{d}");
}

/// SPEC-040 AC12: ExifTool's one `JFIF:ThumbnailTIFF` line (id `0x0009`) is the
/// counterpart of our `JfifThumbnail` region; every other `JFIF` line stays
/// dropped.
#[test]
fn jfif_thumbnail_tiff_is_the_jfif_thumbnail_region() {
    let want: BTreeSet<RegionKind> = [RegionKind::JfifThumbnail].into_iter().collect();
    // A 2x2 thumbnail, a short one, and the bytes-past-the-thumbnail one: both
    // sides list the region, and the diff is empty.
    for name in [
        "jfif-thumbnail",
        "jfif-thumbnail-short",
        "jfif-thumbnail-extra-bytes",
        "jfif-after-exif-version-2",
        "jfif-two-segments",
    ] {
        let key = format!("seed-jpeg_segments/{name}");
        let (mine, their) = control(&key);
        assert_eq!(mine.regions, want, "{key}: ours");
        assert_eq!(their.regions, want, "{key}: theirs");
        assert!(diff(&mine, &their).is_empty(), "{key}");
    }
    // No thumbnail (declared and absent, 0x0 with text, a cut header): neither
    // side lists a region.
    for name in [
        "jfif-thumbnail-declared-no-data",
        "jfif-zero-size-with-text",
        "jfif-header-cut-short",
    ] {
        let key = format!("seed-jpeg_segments/{name}");
        let (mine, their) = control(&key);
        assert!(mine.regions.is_empty(), "{key}: ours");
        assert!(their.regions.is_empty(), "{key}: theirs");
    }
    // The parser: that one line is a region, the header lines are not, and the
    // group stays unmodelled for everything else.
    let inv = theirs(
        "[JFIF] 0x0000 JFIFVersion : 1.01\n[JFIF] 0x0003 ThumbnailWidth : 2\n\
         [JFIF] 0x0009 ThumbnailTIFF : (Binary data 12 bytes)",
    )
    .expect("ok");
    assert_eq!(inv.regions, want);
    assert!(inv.tags.is_empty());
    let inv =
        theirs("[JFIF] 0x0000 JFIFVersion : 1.01\n[JFIF] 0x0003 ThumbnailWidth : 2").expect("ok");
    assert!(inv.regions.is_empty() && inv.tags.is_empty());

    // Red-proof 1: the record's line is dropped, so ExifTool "lists" nothing
    // and the audit's region is ours-only.
    let key = "seed-jpeg_segments/jfif-thumbnail";
    let (mine, _) = control(key);
    let mut lines = lines_of(key);
    let at = lines
        .iter()
        .position(|l| l.group == "JFIF" && l.name == "ThumbnailTIFF")
        .expect("the ThumbnailTIFF line");
    lines.remove(at);
    let d = diff(&mine, &their_inventory(&lines, true));
    assert_eq!(d.regions_ours_only, want);
    assert!(
        d.to_string().contains("ours only:   region JfifThumbnail"),
        "{d}"
    );
    // Red-proof 2: the audit side's region is dropped, so ExifTool's line is
    // theirs-only.
    let (mut mine, their) = control(key);
    mine.regions.clear();
    let d = diff(&mine, &their);
    assert_eq!(d.regions_theirs_only, want);
    assert!(
        d.to_string().contains("theirs only: region JfifThumbnail"),
        "{d}"
    );
}

// ── red-proofs: their-side perturbation of a committed record ───────────────

fn lines_of(key: &str) -> Vec<Line> {
    section_of(&records(), key).lines
}

#[test]
fn oracle_names_a_deleted_line_in_a_record() {
    let key = "fixtures/exif-gps-full-le";
    let (mine, _) = control(key);
    let mut lines = lines_of(key);
    let at = lines
        .iter()
        .position(|l| l.group == "GPS" && l.id == Some(0x0002))
        .expect("the GPS latitude line");
    lines.remove(at);
    let d = diff(&mine, &their_inventory(&lines, false));
    let want: Multiset = [(("GPS".to_string(), 0x0002), 1)].into_iter().collect();
    assert_eq!(d.ours_only, want);
    assert!(d.theirs_only.is_empty());
}

#[test]
fn oracle_names_a_changed_id_in_a_record() {
    let key = "fixtures/exif-gps-full-le";
    let (mine, _) = control(key);
    let mut lines = lines_of(key);
    let l = lines
        .iter_mut()
        .find(|l| l.group == "IFD0" && l.id == Some(0x010f))
        .expect("the Make line");
    l.id = Some(0x0123);
    let d = diff(&mine, &their_inventory(&lines, false));
    let ours_only: Multiset = [(("IFD0".to_string(), 0x010f), 1)].into_iter().collect();
    let theirs_only: Multiset = [(("IFD0".to_string(), 0x0123), 1)].into_iter().collect();
    assert_eq!(d.ours_only, ours_only);
    assert_eq!(d.theirs_only, theirs_only);
}

#[test]
fn oracle_names_a_changed_group_in_a_record() {
    let key = "fixtures/exif-gps-full-le";
    let (mine, _) = control(key);
    let mut lines = lines_of(key);
    let l = lines
        .iter_mut()
        .find(|l| l.group == "GPS" && l.id == Some(0x0001))
        .expect("the GPS ref line");
    l.group = "ExifIFD".to_string();
    let d = diff(&mine, &their_inventory(&lines, false));
    let ours_only: Multiset = [(("GPS".to_string(), 0x0001), 1)].into_iter().collect();
    let theirs_only: Multiset = [(("ExifIFD".to_string(), 0x0001), 1)].into_iter().collect();
    assert_eq!(d.ours_only, ours_only);
    assert_eq!(d.theirs_only, theirs_only);
}

// ── red-proofs: byte mutation of a fixture ──────────────────────────────────

#[test]
fn byte_mutation_changes_one_tag_id_in_a_tiff_and_is_named() {
    let key = "fixtures/exif-basic-le";
    // Control: the committed record is the unmutated file's answer.
    let (_, their) = control(key);
    let mut bytes = bytes_of(key);
    let order = mutate::order_of(&bytes).expect("TIFF header");
    let loc = mutate::locate_entry(&bytes, 8, 0x010f).expect("the Make entry in IFD0");
    assert!(mutate::set_u16_at(&mut bytes, loc.entry_at, 0x0123, order));
    let d = diff(&ours(&audit(&bytes)), &their);
    let ours_only: Multiset = [(("IFD0".to_string(), 0x0123), 1)].into_iter().collect();
    let theirs_only: Multiset = [(("IFD0".to_string(), 0x010f), 1)].into_iter().collect();
    assert_eq!(d.ours_only, ours_only, "{d}");
    assert_eq!(d.theirs_only, theirs_only, "{d}");
}

/// Where the TIFF blob of a JPEG's first Exif APP1 starts.
fn tiff_start_in_jpeg(bytes: &[u8]) -> usize {
    bytes
        .windows(6)
        .position(|w| w == b"Exif\0\0")
        .expect("an Exif signature")
        + 6
}

#[test]
fn byte_mutation_changes_one_tag_id_in_a_jpeg_app1_and_is_named() {
    let key = "fixtures/jpeg-exif-basic-le";
    let (_, their) = control(key);
    let mut bytes = bytes_of(key);
    let start = tiff_start_in_jpeg(&bytes);
    let tiff = bytes.get(start..).expect("TIFF bytes").to_vec();
    let order = mutate::order_of(&tiff).expect("TIFF header");
    let loc = mutate::locate_entry(&tiff, 8, 0x010f).expect("the Make entry in IFD0");
    // The tag field sits at (TIFF offset + 10 + 12 * index) inside the APP1.
    assert!(loc.entry_at >= 10 && (loc.entry_at - 10).is_multiple_of(12));
    assert!(mutate::set_u16_at(
        &mut bytes,
        start + loc.entry_at,
        0x0123,
        order
    ));
    let d = diff(&ours(&audit(&bytes)), &their);
    let ours_only: Multiset = [(("IFD0".to_string(), 0x0123), 1)].into_iter().collect();
    let theirs_only: Multiset = [(("IFD0".to_string(), 0x010f), 1)].into_iter().collect();
    assert_eq!(d.ours_only, ours_only, "{d}");
    assert_eq!(d.theirs_only, theirs_only, "{d}");
}

#[test]
fn truncating_between_app1_and_sos_leaves_the_inventory_unchanged() {
    let key = "fixtures/jpeg-exif-basic-le";
    let (_, their) = control(key);
    let mut bytes = bytes_of(key);
    // SOI (2) + APP1 marker (2) + the APP1 length (which counts its own two
    // bytes): the end of the Exif segment, where the SOS header begins.
    let len = usize::from(u16::from_be_bytes([bytes[4], bytes[5]]));
    let cut = 2 + 2 + len;
    assert_eq!(
        &bytes[cut..cut + 2],
        &[0xFF, 0xDA],
        "the SOS follows the APP1"
    );
    mutate::truncate_at(&mut bytes, cut);
    let a = audit(&bytes);
    // The typed outcome of SPEC-011: the inventory is the same; what changed is
    // the JPEG layer (no scan, no EOI), which the health reports.
    assert!(diff(&ours(&a), &their).is_empty());
    assert!(a.health().jpeg_issues > 0 && !a.health().clean);
    // And the committed record of the hand-built truncated shape agrees.
    let (mine, their) = control("fixtures/jpeg-truncated-between-app1-and-sos");
    assert!(diff(&mine, &their).is_empty());
}

// ── SPEC-019: the real-shapes corpus ─────────────────────────────────────────
//
// The new fixtures have their own record (`real-shapes.txt`), so the five
// older records, their counts (249 inputs, 180 distinct) and their pinned
// divergences stay exactly as they were; the two Photoshop-rule pins above are
// the only change to the old table, and they are DEC-012's.

fn shape_record() -> inventory::RecordFile {
    inventory_corpus::checked_record(&root(), "real-shapes")
}

fn shape_bytes(name: &str) -> Vec<u8> {
    real_shapes::fixtures()
        .into_iter()
        .find(|(n, _)| *n == name)
        .map(|(_, b)| b)
        .unwrap_or_else(|| panic!("no shape {name}"))
}

fn shape_lines(name: &str) -> Vec<Line> {
    shape_record()
        .sections
        .into_iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no section {name}"))
        .lines
}

/// The one pinned difference of the real-shapes corpus: ExifTool decodes a
/// Canon MakerNote into its own `Canon` group and lists no `0x927c` entry; the
/// audit lists the entry (the MakerNote is one block, DEC-008, never parsed).
const SHAPE_PINS: [(&str, &str, u16); 2] = [
    ("canon-style-note", "ExifIFD", 0x927c),
    ("canon-style-note-moved", "ExifIFD", 0x927c),
];

/// The relation on every fixture: `(name, our regions, ExifTool MPImage
/// groups)`. Well-formed files follow `groups == regions + 1`; for the damaged
/// ones ExifTool still names every index entry, so the pair is pinned as
/// measured.
const MPIMAGE_PINNED: [(&str, usize, usize); 4] = [
    ("mpo-truncated-index", 0, 0),
    ("mpo-offset-out-of-range", 1, 3),
    ("mpo-image-not-jpeg", 1, 3),
    ("mpo-seventeen", 15, 17),
];
const MPO_WELL_FORMED: [&str; 3] = ["mpo-two-le", "mpo-two-be", "mpo-inner-mpf"];

#[test]
fn mpimage_group_count_equals_embedded_image_regions_on_the_mpo_fixtures() {
    // ExifTool counts the primary: MPImage1 is the primary image, so the
    // groups are our regions plus one (recorded as a constant).
    assert_eq!(inventory::MPIMAGE_PRIMARY_OFFSET, 1);
    // Replay.
    for name in MPO_WELL_FORMED {
        let ours_n = inventory::embedded_regions(&audit(&shape_bytes(name)));
        let groups = inventory::mpimage_groups(&shape_lines(name));
        assert!(ours_n >= 1, "{name}");
        inventory::check_embedded_relation(ours_n, groups, inventory::MPIMAGE_PRIMARY_OFFSET)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
    }
    for (name, regions, groups) in MPIMAGE_PINNED {
        assert_eq!(
            inventory::embedded_regions(&audit(&shape_bytes(name))),
            regions,
            "{name}: our regions"
        );
        assert_eq!(
            inventory::mpimage_groups(&shape_lines(name)),
            groups,
            "{name}: ExifTool's groups"
        );
    }
    // Every other fixture has no Multi-Picture image on either side.
    for (name, bytes) in real_shapes::fixtures() {
        if name.starts_with("mpo-") {
            continue;
        }
        assert_eq!(inventory::embedded_regions(&audit(&bytes)), 0, "{name}");
        assert_eq!(inventory::mpimage_groups(&shape_lines(name)), 0, "{name}");
    }
    // Live.
    if !live_gate("mpimage_group_count_equals_embedded_image_regions_on_the_mpo_fixtures") {
        return;
    }
    for name in MPO_WELL_FORMED
        .iter()
        .copied()
        .chain(MPIMAGE_PINNED.iter().map(|p| p.0))
    {
        let bytes = shape_bytes(name);
        let input = Input {
            corpus: "real-shapes",
            name: name.to_string(),
            bytes: bytes.clone(),
        };
        let (_, lines) = live_lines(&input);
        let groups = inventory::mpimage_groups(&lines);
        if MPO_WELL_FORMED.contains(&name) {
            let n = inventory::embedded_regions(&audit(&bytes));
            inventory::check_embedded_relation(n, groups, inventory::MPIMAGE_PRIMARY_OFFSET)
                .unwrap_or_else(|e| panic!("live {name}: {e}"));
        } else {
            let pinned = MPIMAGE_PINNED.iter().find(|p| p.0 == name).unwrap();
            assert_eq!(groups, pinned.2, "live {name}");
        }
    }
}

#[test]
fn class_s_region_kinds_are_excluded_exactly_and_the_existing_pins_are_unchanged() {
    use exif_core::audit::RegionKind as K;
    // The exclusion is an exact list: three audit-only kinds, and nothing else.
    assert_eq!(
        inventory::CLASS_S_KINDS,
        [K::Comment, K::OtherApp, K::Trailer]
    );
    assert!(
        !inventory::CLASS_S_KINDS.contains(&K::Iptc),
        "Iptc is compared"
    );
    assert!(!inventory::CLASS_S_KINDS.contains(&K::EmbeddedImage));
    // A file with only class S kinds has an empty region set on our side; a
    // file with an Iptc region keeps it.
    for name in ["com-segment", "app10-arot", "app2-fpxr", "trailer-313"] {
        let inv = ours(&audit(&shape_bytes(name)));
        assert!(inv.regions.is_empty(), "{name}: {:?}", inv.regions);
    }
    let split = ours(&audit(&shape_bytes("split-app13")));
    assert_eq!(
        split.regions,
        [RegionKind::Iptc].into_iter().collect::<BTreeSet<_>>()
    );
    // The five old corpora are the five old corpora, with their old counts.
    assert_eq!(inventory_corpus::CORPORA.len(), 5);
    // SPEC-068: + the two JPEG C2PA audit seeds, each new content.
    assert_eq!(all_inputs().len(), 289);
    assert_eq!(distinct_inputs().len(), 204);
    // The pinned table: the same rows as before plus DEC-012's one new row
    // (`fixtures/jpeg-iptc-without-0404`); the seed row that gained `Iptc` is
    // the other change. Counted by class.
    let by_class = |c: Class| divergences_of(c).len();
    assert_eq!(
        [
            by_class(Class::A),
            by_class(Class::B),
            by_class(Class::C),
            by_class(Class::D),
            by_class(Class::E),
            by_class(Class::F),
            by_class(Class::R),
        ],
        [5, 2, 1, 4, 1, 6, 15]
    );
    let iptc_rows: Vec<&str> = KNOWN_DIVERGENCES
        .iter()
        .filter(|k| k.regions_ours_only.contains(&RegionKind::Iptc))
        .map(|k| k.fixture)
        .collect();
    assert_eq!(
        iptc_rows,
        [
            "seed-jpeg_segments/icc-iptc-jumbf",
            "fixtures/jpeg-iptc-without-0404",
            "seed-jpeg_segments/iptc-8bim",
            "seed-jpeg_segments/iptc-truncated-resource",
        ]
    );
    // And the whole old corpus still replays against the table.
    assert!(replay_all().is_empty());
}

#[test]
fn new_fixture_records_replay_and_reproduce() {
    let rec = shape_record();
    assert_eq!(rec.corpus, "real-shapes");
    assert_eq!(rec.command, inventory::command_line());
    let names: Vec<&str> = rec.sections.iter().map(|s| s.name.as_str()).collect();
    let want: Vec<&str> = real_shapes::fixtures().iter().map(|f| f.0).collect();
    assert_eq!(names, want, "one section per fixture, in order");
    // Replay: each fixture agrees with its record, but for the pinned rows.
    for (name, bytes) in real_shapes::fixtures() {
        let a = audit(&bytes);
        let d = diff(
            &ours(&a),
            &inventory_of(&shape_lines(name)).expect("groups"),
        );
        let pin = SHAPE_PINS.iter().find(|p| p.0 == name);
        match pin {
            None => assert!(d.is_empty(), "{name}: unexplained difference\n{d}"),
            Some((_, group, id)) => {
                let want: Multiset = [(((*group).to_string(), *id), 1)].into_iter().collect();
                assert_eq!(d.ours_only, want, "{name}");
                assert!(d.theirs_only.is_empty());
                assert!(d.regions_ours_only.is_empty() && d.regions_theirs_only.is_empty());
            }
        }
    }
    // Reproduce: ExifTool prints exactly what was recorded.
    if !live_gate("new_fixture_records_replay_and_reproduce") {
        return;
    }
    for (name, bytes) in real_shapes::fixtures() {
        let input = Input {
            corpus: "real-shapes",
            name: name.to_string(),
            bytes,
        };
        let (_, lines) = live_lines(&input);
        assert_eq!(lines, shape_lines(name), "{name}: live equals the record");
    }
}

#[test]
fn comparator_is_red_when_an_embedded_image_is_dropped_added_or_the_primary_miscounted() {
    let name = "mpo-two-le";
    let ours_n = inventory::embedded_regions(&audit(&shape_bytes(name)));
    let groups = inventory::mpimage_groups(&shape_lines(name));
    let offset = inventory::MPIMAGE_PRIMARY_OFFSET;
    // Control first: the true counts satisfy the relation.
    inventory::check_embedded_relation(ours_n, groups, offset).expect("control is clean");
    // An embedded image dropped from our side: named.
    let e = inventory::check_embedded_relation(ours_n - 1, groups, offset).unwrap_err();
    assert!(e.contains("MPImage group we do not list"), "{e}");
    // A phantom one added: named.
    let e = inventory::check_embedded_relation(ours_n + 1, groups, offset).unwrap_err();
    assert!(
        e.contains("embedded image we list that ExifTool does not"),
        "{e}"
    );
    // The primary miscounted (taken as not counted by ExifTool): named.
    let e = inventory::check_embedded_relation(ours_n, groups, 0).unwrap_err();
    assert!(e.contains("MPImage group we do not list"), "{e}");
    let e = inventory::check_embedded_relation(ours_n, groups, 2).unwrap_err();
    assert!(
        e.contains("embedded image we list that ExifTool does not"),
        "{e}"
    );
    // The same, one level up: a record with an MPImage group removed or added
    // disagrees with our regions (the record is what ExifTool said).
    let mut lines = shape_lines(name);
    let at = lines
        .iter()
        .position(|l| l.group == "MPImage3")
        .expect("a third image group");
    lines.retain(|l| l.group != "MPImage3");
    assert!(
        inventory::check_embedded_relation(ours_n, inventory::mpimage_groups(&lines), offset)
            .is_err()
    );
    let extra = Line {
        group: "MPImage4".to_string(),
        id: Some(4),
        name: "MPImageLength".to_string(),
    };
    let mut lines = shape_lines(name);
    lines.insert(at, extra);
    assert!(
        inventory::check_embedded_relation(ours_n, inventory::mpimage_groups(&lines), offset)
            .is_err()
    );
}

// ── SPEC-036 part A: the png-webp corpus and the PNG/WebP classifier ─────────
//
// The corpus has its own record (`png-webp.txt`) and its own counts, so the five
// older corpora, their records and their pins cannot move. The replay, live and
// red-proof tests that compare it with the audit are part B; these are the
// corpus pins and the classifier cases.

fn png_webp_inputs() -> Vec<Input> {
    inventory_corpus::inputs(&root(), "png-webp")
}

fn png_webp_record() -> inventory::RecordFile {
    inventory_corpus::checked_record(&root(), "png-webp")
}

fn line(group: &str, id: Option<u32>, name: &str) -> Line {
    Line {
        group: group.to_string(),
        id,
        name: name.to_string(),
    }
}

/// The `png-webp` corpus: 628 inputs (555 of Part A and the 73 hostile extras of
/// Part B and the fix rounds, three of them the SPEC-038 RIFF-chunk seeds), 367 distinct by content; the five older
/// corpora are untouched and `png-webp` is not one of them.
#[test]
fn png_webp_corpus_counts_are_pinned() {
    assert_eq!(inventory_corpus::CORPORA.len(), 5);
    assert!(!inventory_corpus::CORPORA.contains(&"png-webp"));
    assert!(inventory_corpus::NEW_CORPORA.contains(&"png-webp"));
    let all = png_webp_inputs();
    // SPEC-068: + `audit-png-c2pa` and `audit-webp-c2pa`.
    assert_eq!(all.len(), 638, "inputs of png-webp");
    assert_eq!(inventory_corpus::distinct(&all).len(), 377, "distinct");
    // Every name is unique (a record section is keyed by it).
    let names: BTreeSet<&str> = all.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names.len(), all.len());
    // The record has one section per input, in the corpus order.
    let rec = png_webp_record();
    assert_eq!(rec.corpus, "png-webp");
    let want: Vec<&str> = all.iter().map(|i| i.name.as_str()).collect();
    let have: Vec<&str> = rec.sections.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(have, want);
    // The old corpora take none of the PNG/WebP inputs this one does, except
    // the one bare signature `audit-png-magic` they always had.
    for i in inventory_corpus::all_inputs(&root()) {
        let png = i.bytes.starts_with(b"\x89PNG");
        let webp = i.bytes.starts_with(b"RIFF");
        assert!(
            !(png || webp) || i.name == "audit-png-magic",
            "{} is a PNG/WebP in an old corpus",
            i.key()
        );
    }
}

/// The extension of the file ExifTool is run on: `png` for a PNG signature,
/// `webp` for `RIFF`, by name for a corrupted signature; the old corpora keep
/// `jpg`/`tif`.
#[test]
fn png_webp_extension_rule() {
    for i in png_webp_inputs() {
        let want = if i.bytes.starts_with(b"\x89PNG") {
            "png"
        } else if i.bytes.starts_with(b"RIFF") || i.name.contains("webp") {
            "webp"
        } else {
            "png"
        };
        assert_eq!(i.ext(), want, "{}", i.key());
    }
    for i in inventory_corpus::all_inputs(&root()) {
        assert!(["jpg", "tif"].contains(&i.ext()), "{}", i.key());
    }
}

/// `PNG` with a hex id is structural (dropped), `PNG` with no id is counted.
#[test]
fn classifier_png_hex_dropped_and_dash_counted() {
    use inventory::GroupClass;
    assert_eq!(inventory::classify_group("PNG"), Some(GroupClass::Png));
    let lines = [
        line("PNG", Some(0), "ImageWidth"),
        line("PNG", Some(0x0c), "Interlace"),
        line("PNG", None, "Comment"),
        line("PNG", None, "tIME"),
    ];
    let inv = inventory_of(&lines).expect("classifiable");
    assert_eq!(inv.text_tags, 2);
    assert!(inv.tags.is_empty() && inv.regions.is_empty());
}

/// `PNG-<chunk>` groups and `RIFF` are structural whatever their ids; none of
/// them reaches the multiset or the text count. `Trailer` is not structural any
/// more (fix round, H2): its id-less lines are bucket (b).
#[test]
fn classifier_structural_groups_are_dropped_by_name() {
    use inventory::GroupClass;
    assert_eq!(
        inventory::classify_group("Trailer"),
        Some(GroupClass::Trailer)
    );
    for g in ["PNG-pHYs", "PNG-gAMA", "RIFF"] {
        assert_eq!(
            inventory::classify_group(g),
            Some(GroupClass::Structural),
            "{g}"
        );
    }
    let lines = [
        line("PNG-pHYs", Some(0), "PixelsPerUnitX"),
        line("PNG-pHYs", Some(4), "PixelsPerUnitY"),
        line("RIFF", Some(1), "ImageWidth"),
        line("RIFF", None, "Unknown_exif"),
        line("Trailer", None, "Warning"),
        line("Trailer", None, "ExifByteOrder"),
    ];
    assert_eq!(
        inventory_of(&lines).expect("classifiable"),
        Inventory::default()
    );
}

/// The three text buckets of ExifTool's side: normal `PNG` lines (a), the
/// id-less chunk tags of `Trailer` (b), the unparseable-chunk names in either
/// group (c). A dropped chunk name is dropped in both groups.
#[test]
fn theirs_splits_the_id_less_lines_into_three_buckets() {
    let lines = [
        line("PNG", None, "Comment"),
        line("PNG", None, "ModifyDate"),
        line("PNG", None, "Gamma"),
        line("PNG", None, "TextualData"),
        line("PNG", None, "InternationalText"),
        line("Trailer", None, "Warning"),
        line("Trailer", None, "Comment"),
        line("Trailer", None, "TagY"),
        line("Trailer", None, "ProfileName"),
        line("Trailer", None, "CompressedText"),
    ];
    let inv = inventory_of(&lines).expect("classifiable");
    assert_eq!(
        (inv.text_tags, inv.trailer_text_tags, inv.bad_text_tags),
        (2, 2, 3)
    );
}

/// Bucket (c) equality, measured: ExifTool's `TextualData`, `InternationalText`
/// and `CompressedText` lines equal the `BadTextChunk` issues of `png::read` on
/// chunks that gave no region. On every png-webp input except the two pinned
/// rows (our walk has halted before the chunk) it holds; a `BadTextChunk` WITH
/// a region (an empty keyword, 80 bytes or more) is an ordinary tag of bucket
/// (a) and is not counted in (c); and a file with such a chunk is never clean.
#[test]
fn bad_text_bucket_is_the_issues_without_a_region() {
    let pinned: BTreeMap<&str, usize> = png_webp_rows()
        .iter()
        .filter(|k| k.bad_ours_only > 0 || k.bad_theirs_only > 0)
        .map(|k| (k.fixture, k.bad_theirs_only))
        .collect();
    assert_eq!(
        pinned,
        BTreeMap::from([
            ("png-webp/png-shape-bad-crc-texts-1100", 1100),
            ("png-webp/png-shape-meta-halted-after-text", 1),
        ])
    );
    let mut with_bad = 0usize;
    let mut with_region_issue = 0usize;
    for d in png_webp_distinct() {
        if inventory_corpus::is_not_run(&d) {
            continue;
        }
        let b = &d.canonical.bytes;
        let a = audit(b);
        let ours = ours_of(b, &a);
        let theirs = png_webp_theirs(&d.canonical.name);
        assert_eq!(
            (
                ours.bad_text_tags.saturating_sub(theirs.bad_text_tags),
                theirs.bad_text_tags.saturating_sub(ours.bad_text_tags),
            ),
            (
                0,
                pinned.get(d.canonical.key().as_str()).copied().unwrap_or(0)
            ),
            "{}",
            d.canonical.key()
        );
        if ours.bad_text_tags > 0 {
            with_bad += 1;
            assert!(!a.health().clean, "{}", d.canonical.key());
        }
        if let Ok(meta) = exif_core::png::read(b) {
            let issues = meta
                .png_issues()
                .iter()
                .filter(|i| matches!(i.error(), exif_core::Error::BadTextChunk { .. }))
                .count();
            if issues > inventory::bad_text_chunks(&meta) {
                with_region_issue += 1;
            }
        }
    }
    // The inputs that have a bad chunk and an issue-with-region chunk exist, so
    // both halves of the rule are exercised.
    assert!(with_bad >= 5, "{with_bad}");
    assert!(with_region_issue >= 1, "{with_region_issue}");
}

/// XMP and ICC groups, with the numbered ICC groups of a second profile, are
/// region presence for these formats as for JPEG; an unknown group is still a
/// parse error, never a silent drop.
#[test]
fn classifier_regions_and_unknown_group_for_png_webp() {
    let lines = [
        line("XMP-xmp", None, "CreatorTool"),
        line("ICC-header2", Some(4), "ProfileCMMType"),
        line("ICC_Profile3", None, "ProfileDescription"),
    ];
    let inv = inventory_of(&lines).expect("classifiable");
    assert_eq!(
        inv.regions,
        [RegionKind::Xmp, RegionKind::Icc].into_iter().collect()
    );
    assert_eq!(inv.text_tags, 0);
    // `PNG-` is a prefix rule for chunk groups only: a group that merely
    // contains "PNG" is unknown.
    for g in ["APNG", "PNGX", "RIFX", "Trailers", "WebP"] {
        let err = inventory_of(&[line(g, Some(1), "X")]).unwrap_err();
        assert!(
            matches!(&err, ParseError::UnknownGroup { group, .. } if group == g),
            "{g}: {err}"
        );
    }
}

/// The text count takes part in the diff and in its display; the probe text
/// carries it only when it is not zero, and round-trips.
#[test]
fn text_count_diffs_displays_and_round_trips() {
    let a = Inventory {
        text_tags: 3,
        ..Inventory::default()
    };
    let b = Inventory {
        text_tags: 1,
        ..Inventory::default()
    };
    let d = diff(&a, &b);
    assert_eq!((d.text_ours_only, d.text_theirs_only), (2, 0));
    assert!(!d.is_empty());
    assert_eq!(d.to_string(), "ours only:   text tags x2");
    let d = diff(&b, &a);
    assert_eq!((d.text_ours_only, d.text_theirs_only), (0, 2));
    assert_eq!(d.to_string(), "theirs only: text tags x2");
    assert!(diff(&a, &a).is_empty());
    let text = inventory::probe_text(&a);
    assert_eq!(text, "text\t3\n");
    assert_eq!(inventory::parse_probe_text(&text).expect("parses"), a);
    // An inventory with no text tags prints exactly what it always did.
    assert_eq!(inventory::probe_text(&Inventory::default()), "");
}

/// PNG: only the first `eXIf` block's entries are counted (ExifTool lists the
/// first even with `-a`), and the later block is still in the audit; WebP:
/// every block's entries, duplicates kept.
#[test]
fn per_format_block_rule_of_ours() {
    let by_name = |name: &str| -> Vec<u8> {
        png_webp_inputs()
            .into_iter()
            .find(|i| i.name == name)
            .unwrap_or_else(|| panic!("no input {name}"))
            .bytes
    };
    let make = |inv: &Inventory| inv.tags.get(&("IFD0".to_string(), 0x010f)).copied();

    let png = by_name("png-two-exif-same-tag");
    let a = audit(&png);
    let blocks: BTreeSet<Option<usize>> = a
        .items()
        .iter()
        .filter(|i| matches!(i.kind(), exif_core::audit::ItemKind::Tag { .. }))
        .map(|i| i.origin().block)
        .collect();
    assert_eq!(blocks, BTreeSet::from([Some(0), Some(1)]), "both listed");
    assert_eq!(
        make(&ours_of(&png, &a)),
        Some(1),
        "only the first block is counted"
    );

    let webp = by_name("webp-exif-two-same-tag");
    assert_eq!(
        make(&ours_of(&webp, &audit(&webp))),
        Some(2),
        "every block is counted"
    );

    // The committed ExifTool sections say the same.
    let rec = png_webp_record();
    let theirs = |name: &str| {
        let s = rec
            .sections
            .iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("no section {name}"));
        inventory_of(&s.lines).expect("classifiable")
    };
    assert_eq!(make(&theirs("png-two-exif-same-tag")), Some(1));
    assert_eq!(make(&theirs("webp-exif-two-same-tag")), Some(2));
}

/// Our side: a PNG's `Text` and `Time` regions are the text count.
#[test]
fn ours_counts_text_and_time_regions() {
    let all = png_webp_inputs();
    let bytes = all
        .iter()
        .find(|i| i.name == "png-text-keywords")
        .expect("the keywords fixture")
        .bytes
        .clone();
    let a = audit(&bytes);
    let n = a
        .items()
        .iter()
        .filter(|i| {
            matches!(
                i.kind(),
                exif_core::audit::ItemKind::Region {
                    kind: exif_core::audit::RegionKind::Text | exif_core::audit::RegionKind::Time,
                    ..
                }
            )
        })
        .count();
    assert!(n > 0, "the keywords fixture has text regions");
    assert_eq!(ours_of(&bytes, &a).text_tags, n);
}

/// Every group ExifTool printed on the corpus classifies: nothing in the
/// committed record is an unknown group (the measured table is in the handback
/// of HANDOFF-073; the comparison itself is part B).
#[test]
fn every_group_of_the_png_webp_record_classifies() {
    for s in png_webp_record().sections {
        inventory_of(&s.lines).unwrap_or_else(|e| panic!("{}: {e}", s.name));
    }
}

// ── SPEC-036 part B: replay, live, divergences ──────────────────────────────

/// Every distinct input of `png-webp` that ExifTool returned on, with its
/// committed inventory and ours.
fn png_webp_distinct() -> Vec<Distinct> {
    inventory_corpus::distinct(&png_webp_inputs())
}

fn png_webp_replay() -> Vec<CheckError> {
    let rec = png_webp_record();
    let mut errors = Vec::new();
    for d in png_webp_distinct() {
        if inventory_corpus::is_not_run(&d) {
            continue;
        }
        let sec = rec
            .sections
            .iter()
            .find(|s| s.name == d.canonical.name)
            .unwrap_or_else(|| panic!("no section {}", d.canonical.name));
        let their = inventory_of(&sec.lines).expect("classifiable groups");
        if let Err(e) = check_input(&d, &their) {
            errors.push(e);
        }
    }
    errors
}

#[test]
fn png_webp_replay_is_clean_or_pinned() {
    let errors = png_webp_replay();
    assert!(
        errors.is_empty(),
        "{} differences:\n{}",
        errors.len(),
        errors
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    );
}

fn png_webp_bytes(name: &str) -> Vec<u8> {
    png_webp_inputs()
        .into_iter()
        .find(|i| i.name == name)
        .unwrap_or_else(|| panic!("no input {name}"))
        .bytes
}

fn png_webp_theirs(name: &str) -> Inventory {
    let rec = png_webp_record();
    let s = rec
        .sections
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no section {name}"));
    inventory_of(&s.lines).expect("classifiable")
}

fn png_webp_ours(name: &str) -> Inventory {
    let b = png_webp_bytes(name);
    ours_of(&b, &audit(&b))
}

fn png_webp_rows() -> Vec<&'static inventory::Divergence> {
    KNOWN_DIVERGENCES
        .iter()
        .filter(|k| k.class == Class::P)
        .collect()
}

/// Live parity on the distinct inputs of `png-webp`: ExifTool's answer is the
/// committed one and the comparison against the table is clean (gated like its
/// siblings, `DIAMOND_EXIF_REQUIRE_ORACLE`).
#[test]
fn png_webp_live_parity() {
    if !live_gate("png_webp_live_parity") {
        return;
    }
    let rec = png_webp_record();
    let mut checked = 0usize;
    let mut errors: Vec<String> = Vec::new();
    for d in png_webp_distinct() {
        if inventory_corpus::is_not_run(&d) {
            continue;
        }
        let live = live_read(&d.canonical);
        let (stderr, lines) = (live.stderr.clone(), live.lines.clone());
        let sec = rec
            .sections
            .iter()
            .find(|s| s.name == d.canonical.name)
            .expect("a committed section");
        // Read-succeeded, by the canonical key, and the same evidence as the
        // committed section (SPEC-075).
        if let Err(e) = live_check(&d.canonical.key(), &d.canonical, &live) {
            errors.push(e);
        }
        if sec.evidence().ok().flatten().as_ref() != Some(&live.evidence) {
            errors.push(format!(
                "inventory_read: {}: the live evidence {:?} differs from the committed one (re-record and review)",
                d.canonical.key(),
                live.evidence
            ));
        }
        if lines != sec.lines || stderr != sec.stderr {
            // Say WHAT differs: the committed and the live text of the side that
            // does (a record made on another ExifTool or perl build shows here).
            errors.push(format!(
                "{}: the live listing differs from the committed record (re-record and review)\n  stderr: committed {:?} live {:?}\n  lines: committed {:?} live {:?}",
                d.canonical.key(),
                sec.stderr,
                stderr,
                sec.lines,
                lines
            ));
        }
        match inventory_of(&lines) {
            Ok(their) => {
                if let Err(e) = check_input(&d, &their) {
                    errors.push(e.to_string());
                }
            }
            Err(e) => errors.push(format!("{}: {e}", d.canonical.key())),
        }
        checked += 1;
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    assert_eq!(checked, 377, "every distinct png-webp input runs live");
}

/// The dropped `[PNG]` names are measured, listed as constants and pinned: the
/// exact names, the prefix and the suffix; each constant occurs in the record.
#[test]
fn png_dropped_names_are_pinned() {
    assert_eq!(
        inventory::PNG_DROPPED_NAMES,
        [
            "ProfileName",
            "ICC_Profile",
            "Palette",
            "eXIf",
            "XMP",
            "Gamma",
            "SRGBRendering",
            "BackgroundColor",
            "Transparency",
            "SignificantBits",
            "ImageOffset",
            "AppleDataOffsets",
            "PixelCalibration",
            "PaletteHistogram",
            "SuggestedPalette",
            "DigitalSignature",
            "OLEInfo",
            "GIFGraphicControlExtension",
            "GIFApplicationExtension",
            "FractalParameters",
            "MeTa",
            "zxIf",
        ]
    );
    assert_eq!(
        inventory::PNG_BAD_TEXT_NAMES,
        ["TextualData", "InternationalText", "CompressedText"]
    );
    assert_eq!(
        inventory::TRAILER_STRUCTURAL_NAMES,
        ["Warning", "ExifByteOrder"]
    );
    assert_eq!(inventory::PNG_DROPPED_PREFIX, "RawProfileType");
    assert_eq!(inventory::PNG_DROPPED_SUFFIX, "_Profile");
    for n in inventory::PNG_DROPPED_NAMES {
        assert!(!inventory::png_dashed_name_is_counted(n), "{n}");
    }
    for n in [
        "EXIF_Profile",
        "XMP_Profile",
        "RawProfileTypeFoo",
        "RawProfileTypeXxxx:",
    ] {
        assert!(!inventory::png_dashed_name_is_counted(n), "{n}");
    }
    for n in [
        "Comment",
        "Xmlcomadobexmp",
        "CreationTime",
        "PNGWarning",
        "Title-fr",
        "Profile",
        "xmp",
    ] {
        assert!(inventory::png_dashed_name_is_counted(n), "{n}");
    }
    // The measured set: every dropped constant occurs in the record.
    let mut seen_exact: BTreeSet<&str> = BTreeSet::new();
    let (mut seen_prefix, mut seen_suffix) = (false, false);
    let rec = png_webp_record();
    for s in &rec.sections {
        for l in s
            .lines
            .iter()
            .filter(|l| l.group == "PNG" && l.id.is_none())
        {
            if let Some(n) = inventory::PNG_DROPPED_NAMES
                .iter()
                .find(|n| **n == l.name.as_str())
            {
                seen_exact.insert(n);
            }
            seen_prefix |= l.name.starts_with(inventory::PNG_DROPPED_PREFIX);
            seen_suffix |= l.name.ends_with(inventory::PNG_DROPPED_SUFFIX);
        }
    }
    assert_eq!(
        seen_exact,
        inventory::PNG_DROPPED_NAMES
            .into_iter()
            .collect::<BTreeSet<_>>()
    );
    assert!(seen_prefix && seen_suffix);
}

/// PNG: ExifTool reads the first `eXIf` block that is a valid TIFF and stops.
/// The caller computes that block (the audit cannot tell); the later blocks are
/// still in the audit (asserted, not silently dropped).
#[test]
fn png_first_block_rule_and_later_blocks_listed() {
    let blocks_with_tags = |b: &[u8]| -> BTreeSet<Option<usize>> {
        audit(b)
            .items()
            .iter()
            .filter(|i| matches!(i.kind(), exif_core::audit::ItemKind::Tag { .. }))
            .map(|i| i.origin().block)
            .collect()
    };
    let total = |inv: &Inventory| -> usize { inv.tags.values().sum() };

    // First block parses: only it counts; the second is still listed.
    let b = png_webp_bytes("png-two-exif-same-tag");
    assert_eq!(inventory::png_first_ok_block(&b), Some(0));
    assert_eq!(blocks_with_tags(&b), BTreeSet::from([Some(0), Some(1)]));
    assert_eq!(
        png_webp_ours("png-two-exif-same-tag"),
        png_webp_theirs("png-two-exif-same-tag")
    );

    // First block fatal, second good: ExifTool reads the second.
    let b = png_webp_bytes("png-exif-fatal-then-good");
    assert_eq!(inventory::png_first_ok_block(&b), Some(1));
    assert!(blocks_with_tags(&b).contains(&Some(1)));
    let (o, t) = (
        png_webp_ours("png-exif-fatal-then-good"),
        png_webp_theirs("png-exif-fatal-then-good"),
    );
    assert!(total(&o) > 0, "the second block's entries count");
    assert_eq!(o, t);

    // A valid first block with no entries: ExifTool stops there.
    let name = "png-shape-meta-exif-two";
    let b = png_webp_bytes(name);
    assert_eq!(inventory::png_first_ok_block(&b), Some(0));
    assert_eq!(png_webp_ours(name), png_webp_theirs(name));

    // No parseable block: nothing counts, on either side.
    for name in ["png-exif-not-tiff", "png-exif-empty"] {
        let b = png_webp_bytes(name);
        assert_eq!(inventory::png_first_ok_block(&b), None, "{name}");
        assert_eq!(total(&png_webp_ours(name)), 0, "{name}");
        assert_eq!(png_webp_ours(name), png_webp_theirs(name), "{name}");
    }
}

/// WebP: every listed block is compared, duplicates kept; the 17th block is
/// pinned (`webp-exif-block-cap`).
#[test]
fn webp_every_block_compared_and_cap_pinned() {
    let make = |inv: &Inventory| inv.tags.get(&("IFD0".to_string(), 0x010f)).copied();
    assert_eq!(make(&png_webp_ours("webp-exif-two-same-tag")), Some(2));
    assert_eq!(make(&png_webp_theirs("webp-exif-two-same-tag")), Some(2));
    assert_eq!(
        png_webp_ours("webp-exif-two-same-tag-reversed"),
        png_webp_theirs("webp-exif-two-same-tag-reversed")
    );
    // Sixteen blocks agree; the seventeenth is the pinned cap.
    assert_eq!(
        png_webp_ours("webp-exif-blocks-16"),
        png_webp_theirs("webp-exif-blocks-16")
    );
    let row = png_webp_rows()
        .into_iter()
        .find(|k| k.fixture == "png-webp/webp-exif-16-then-gps")
        .expect("the 17th-block row");
    assert_eq!(row.question, "webp-exif-block-cap");
    assert!(row.ours_hides);
    let gps = |inv: &Inventory| -> usize {
        inv.tags
            .iter()
            .filter(|((g, _), _)| g == "GPS")
            .map(|(_, n)| *n)
            .sum()
    };
    assert_eq!(
        (
            gps(&png_webp_ours("webp-exif-16-then-gps")),
            gps(&png_webp_theirs("webp-exif-16-then-gps"))
        ),
        (0, 4),
        "ExifTool lists the 17th block's GPS"
    );
}

/// The text counts, bucket by bucket: (a) ours (Text and Time regions not after
/// `IEND`) against ExifTool's id-less `[PNG]` lines, (b) our Text regions after
/// `IEND` against its id-less `Trailer` lines, (c) bad text chunks (see
/// `bad_text_bucket_is_the_issues_without_a_region`). Each bucket equals on
/// every input except the pinned ones, and the pinned differences are exactly
/// the rows with a count; every `tIME` length 0 to 12 agrees.
#[test]
fn text_and_time_count_agrees() {
    type Key = (usize, usize, usize, usize, usize, usize);
    let pinned: BTreeMap<String, Key> = png_webp_rows()
        .iter()
        .filter(|k| {
            k.text_ours_only
                + k.text_theirs_only
                + k.trailer_ours_only
                + k.trailer_theirs_only
                + k.bad_ours_only
                + k.bad_theirs_only
                > 0
        })
        .map(|k| {
            (
                k.fixture.to_string(),
                (
                    k.text_ours_only,
                    k.text_theirs_only,
                    k.trailer_ours_only,
                    k.trailer_theirs_only,
                    k.bad_ours_only,
                    k.bad_theirs_only,
                ),
            )
        })
        .collect();
    assert_eq!(
        pinned.len(),
        13,
        "10 keyword collisions (a), the trailer row (b), 2 halted walks (c)"
    );
    for d in png_webp_distinct() {
        if inventory_corpus::is_not_run(&d) {
            continue;
        }
        let b = &d.canonical.bytes;
        let ours = ours_of(b, &audit(b));
        let theirs = png_webp_theirs(&d.canonical.name);
        let want = pinned.get(&d.canonical.key()).copied().unwrap_or_default();
        let sub = |x: usize, y: usize| x.saturating_sub(y);
        assert_eq!(
            (
                sub(ours.text_tags, theirs.text_tags),
                sub(theirs.text_tags, ours.text_tags),
                sub(ours.trailer_text_tags, theirs.trailer_text_tags),
                sub(theirs.trailer_text_tags, ours.trailer_text_tags),
                sub(ours.bad_text_tags, theirs.bad_text_tags),
                sub(theirs.bad_text_tags, ours.bad_text_tags),
            ),
            want,
            "{}",
            d.canonical.key()
        );
    }
    for len in 0..=12usize {
        let name = format!("png-extra-time-len-{len}");
        assert_eq!(
            png_webp_ours(&name).text_tags,
            png_webp_theirs(&name).text_tags,
            "{name}"
        );
    }
}

/// An unknown group in a listing of these formats is a parse error.
#[test]
fn unknown_group_is_a_parse_error() {
    for g in ["Trailer2", "RIFX", "PNG2", "Foo", "WebP", "APP14"] {
        let err = inventory_of(&[line(g, Some(1), "X"), line("PNG", None, "Comment")]).unwrap_err();
        assert!(
            matches!(&err, ParseError::UnknownGroup { group, .. } if group == g),
            "{g}: {err}"
        );
    }
}

/// Every png-webp divergence names an existing question.
#[test]
fn every_png_webp_divergence_has_a_question_entry() {
    let text = std::fs::read_to_string(root().join("guidance/questions.yaml"))
        .expect("read guidance/questions.yaml");
    let rows = png_webp_rows();
    assert_eq!(
        rows.len(),
        63,
        "46 of the first replay and 17 of the extras (7 raw profile, 10 keyword collisions)"
    );
    let mut ids = BTreeSet::new();
    for k in rows {
        assert!(k.fixture.starts_with("png-webp/"), "{}", k.fixture);
        assert!(
            text.contains(&format!("  - id: {}\n", k.question)),
            "{}: no question {} in guidance/questions.yaml",
            k.fixture,
            k.question
        );
        assert!(!k.measured.is_empty(), "{}: no measured output", k.fixture);
        assert!(k.hides_is_consistent(), "{}", k.fixture);
        ids.insert(k.question);
    }
    assert_eq!(
        ids,
        BTreeSet::from([
            "png-after-iend-in-trailer",
            "png-bad-text-chunk-not-listed",
            "png-iccp-located-no-exiftool-group",
            "png-raw-profile-not-decoded",
            "png-text-keyword-collides-with-chunk-tag-name",
            "png-xmp-content-not-parsed",
            "png-xmp-flag-2-located-not-read",
            "webp-exif-block-cap",
            "webp-iccp-profile-not-validated",
            "webp-null-chunk-not-a-stop",
            "webp-riff-other-forms-read-by-exiftool",
            "webp-xmp-content-not-parsed",
        ])
    );
}

/// SPEC-036 verify M2: the text keywords that print like a name the by-name
/// classification drops. ExifTool's printed tag of each is read from the
/// committed record, the list of collisions is pinned, each is dropped by the
/// classifier (so counted on neither side, an ours-only text tag on ours) and
/// is a pinned divergence of the one class; `eXIf` is NOT a collision (ExifTool
/// prints `EXIf`, which is counted, and the sides agree).
#[test]
fn text_keyword_collisions_are_listed_and_pinned() {
    let rec = png_webp_record();
    let printed = |input: &str| -> Vec<String> {
        let s = rec
            .sections
            .iter()
            .find(|s| s.name == input)
            .unwrap_or_else(|| panic!("no section {input}"));
        s.lines
            .iter()
            .filter(|l| l.group == "PNG" && l.id.is_none())
            .map(|l| l.name.clone())
            .collect()
    };
    let listed: Vec<&str> = inventory_corpus::COLLISION_KEYWORDS
        .iter()
        .map(|(n, _)| *n)
        .collect();
    assert_eq!(
        listed,
        [
            "xmp",
            "palette",
            "profilename",
            "icc-profile",
            "my-profile",
            "exif-profile",
            "rawprofiletypex",
            "raw-mixed-case",
            "gamma",
            "exif-like"
        ]
    );
    let pinned: BTreeSet<&str> = png_webp_rows()
        .iter()
        .filter(|k| k.question == "png-text-keyword-collides-with-chunk-tag-name")
        .map(|k| k.fixture)
        .collect();
    for (name, keyword) in inventory_corpus::COLLISION_KEYWORDS {
        let input = format!("png-extra-kw-{name}");
        let tags = printed(&input);
        assert_eq!(tags.len(), 1, "{input}: {tags:?}");
        let key = format!("png-webp/{input}");
        if keyword == b"eXIf" {
            assert_eq!(tags[0], "EXIf");
            assert!(inventory::png_dashed_name_is_counted(&tags[0]));
            assert!(!pinned.contains(key.as_str()), "{key}");
        } else {
            assert!(!inventory::png_dashed_name_is_counted(&tags[0]), "{input}");
            assert!(pinned.contains(key.as_str()), "{key}");
        }
    }
    // The input with a collision beside a bad text chunk is the tenth row.
    assert!(pinned.contains("png-webp/png-extra-kw-xmp-plus-badtext"));
    assert_eq!(pinned.len(), 10);
}

/// SPEC-036 verify H2: the three inputs where opposite differences used to
/// cancel in one net text count. Each bucket is now compared on its own: two
/// agree in every bucket (with a count in two different buckets, so a net count
/// could not have told them from a clean file), and the third shows its
/// collision loudly. A perturbed ExifTool listing names the bucket.
#[test]
fn the_cancelling_inputs_are_compared_bucket_by_bucket() {
    let buckets = |i: &Inventory| (i.text_tags, i.trailer_text_tags, i.bad_text_tags);
    let cases = [
        // (input, ours, theirs)
        (
            "png-extra-cancel-after-iend-text-plus-badtext",
            (0, 1, 1),
            (0, 1, 1),
        ),
        (
            "png-extra-cancel-gama-plus-after-iend-text",
            (0, 1, 0),
            (0, 1, 0),
        ),
        ("png-extra-kw-xmp-plus-badtext", (1, 0, 1), (0, 0, 1)),
    ];
    for (name, ours, theirs) in cases {
        assert_eq!(buckets(&png_webp_ours(name)), ours, "{name} ours");
        assert_eq!(buckets(&png_webp_theirs(name)), theirs, "{name} theirs");
    }
    // Perturbation: one more `Trailer` Comment on ExifTool's side of the first
    // input is a named difference in bucket (b), not a cancellation.
    let name = "png-extra-cancel-after-iend-text-plus-badtext";
    let mut lines = png_webp_lines(name);
    lines.push(line("Trailer", None, "Comment"));
    let d = diff(
        &png_webp_ours(name),
        &inventory_of(&lines).expect("classifiable"),
    );
    assert!(
        d.to_string().contains("theirs only: trailer text tags x1"),
        "{d}"
    );
    // And dropping their Trailer Comment is named in bucket (b) as ours only,
    // although (a) and (c) agree.
    let mut lines = png_webp_lines(name);
    lines.retain(|l| l.group != "Trailer" || l.name == "Warning");
    let d = diff(
        &png_webp_ours(name),
        &inventory_of(&lines).expect("classifiable"),
    );
    assert!(
        d.to_string().contains("ours only:   trailer text tags x1"),
        "{d}"
    );
}

/// SPEC-036 verify L1: every Class P row names the canonical key of a distinct
/// input (the first input with those bytes), and no key is named twice, so no
/// row is dead (a duplicate-bytes input would never be replayed under its key).
#[test]
fn class_p_rows_have_canonical_unique_keys() {
    let canonical: BTreeSet<String> = png_webp_distinct()
        .iter()
        .map(|d| d.canonical.key())
        .collect();
    let mut seen = BTreeSet::new();
    for k in KNOWN_DIVERGENCES.iter().filter(|k| k.class == Class::P) {
        assert!(
            canonical.contains(k.fixture),
            "{}: not the canonical key of a distinct input",
            k.fixture
        );
        assert!(seen.insert(k.fixture), "{}: named twice", k.fixture);
    }
    assert_eq!(seen.len(), png_webp_rows().len());
}

/// Every row that hides something (ExifTool lists what we do not) is on a file
/// the audit does not call clean.
#[test]
fn png_webp_hiding_rows_are_never_clean() {
    let mut hiding = 0usize;
    for k in png_webp_rows() {
        if k.ours_hides {
            hiding += 1;
            let b = png_webp_bytes(k.fixture.trim_start_matches("png-webp/"));
            assert!(!audit(&b).health().clean, "{}", k.fixture);
        }
    }
    // 14 raw profile, 2 bad text (our walk halted), 1 cap, 3 other forms (the
    // keyword collisions list more, not less, than ExifTool; the trailer row is
    // a located XMP whose contents ExifTool prints as an id-less Trailer line).
    assert_eq!(hiding, 20);
}

/// A pinned divergence that stops holding fails, and one whose difference
/// changes fails, by name.
#[test]
fn a_png_webp_divergence_that_stops_being_one_fails() {
    let name = "png-shape-meta-halted-after-text";
    let key = format!("png-webp/{name}");
    let b = png_webp_bytes(name);
    let a = audit(&b);
    let mine = ours_of(&b, &a);
    // Control: the real difference matches its row.
    let real = diff(&mine, &png_webp_theirs(name));
    assert_eq!((real.bad_ours_only, real.bad_theirs_only), (0, 1));
    assert_eq!(
        check_against(KNOWN_DIVERGENCES, &key, &real, a.health().clean),
        Ok(())
    );
    // Stops being one: ExifTool agrees with us.
    let none = diff(&mine, &mine);
    assert_eq!(
        check_against(KNOWN_DIVERGENCES, &key, &none, a.health().clean),
        Err(CheckError::StoppedDiverging {
            fixture: key.clone()
        })
    );
    // Changes: one more unparseable chunk on their side.
    let mut grown = real.clone();
    grown.bad_theirs_only += 1;
    assert!(matches!(
        check_against(KNOWN_DIVERGENCES, &key, &grown, a.health().clean),
        Err(CheckError::ChangedDiff { .. })
    ));
    // A clean file with a hidden text tag is refused.
    assert!(matches!(
        check_against(KNOWN_DIVERGENCES, &key, &real, true),
        Err(CheckError::HidesButClean { .. })
    ));
}

// ── SPEC-036 red-proofs: perturbing the committed record ─────────────────────

fn png_webp_lines(name: &str) -> Vec<Line> {
    png_webp_record()
        .sections
        .into_iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no section {name}"))
        .lines
}

/// Replay-and-perturb: an entry deleted from, or a text line added to, the
/// committed ExifTool record is named by the comparison; the control is clean.
#[test]
fn png_webp_oracle_names_a_perturbed_record() {
    let name = "png-exif-basic-le";
    let key = format!("png-webp/{name}");
    let b = png_webp_bytes(name);
    let a = audit(&b);
    let mine = ours_of(&b, &a);
    let lines = png_webp_lines(name);
    let control = diff(&mine, &inventory_of(&lines).expect("classifiable"));
    assert!(control.is_empty(), "control: {control}");

    // Delete the IFD0 Make line (0x010f).
    let cut: Vec<Line> = lines
        .iter()
        .filter(|l| !(l.group == "IFD0" && l.id == Some(0x010f)))
        .cloned()
        .collect();
    assert_eq!(cut.len() + 1, lines.len());
    let d = diff(&mine, &inventory_of(&cut).expect("classifiable"));
    let err = check_against(KNOWN_DIVERGENCES, &key, &d, a.health().clean).unwrap_err();
    assert!(
        err.to_string().contains("ours only:   IFD0 0x010f x1"),
        "{err}"
    );

    // Add one id-less [PNG] tag: the count is named.
    let mut more = lines.clone();
    more.push(line("PNG", None, "Comment"));
    let d = diff(&mine, &inventory_of(&more).expect("classifiable"));
    let err = check_against(KNOWN_DIVERGENCES, &key, &d, a.health().clean).unwrap_err();
    assert!(
        err.to_string().contains("theirs only: text tags x1"),
        "{err}"
    );

    // Change the group of a line: both sides are named.
    let regrouped: Vec<Line> = lines
        .iter()
        .map(|l| {
            if l.group == "IFD0" && l.id == Some(0x0110) {
                Line {
                    group: "GPS".to_string(),
                    ..l.clone()
                }
            } else {
                l.clone()
            }
        })
        .collect();
    let d = diff(&mine, &inventory_of(&regrouped).expect("classifiable"));
    let msg = d.to_string();
    assert!(msg.contains("ours only:   IFD0 0x0110 x1"), "{msg}");
    assert!(msg.contains("theirs only: GPS 0x0110 x1"), "{msg}");

    // An unknown group injected into the record is a parse error, not a drop.
    let mut bad = lines.clone();
    bad.push(line("Mystery", Some(1), "X"));
    assert!(matches!(
        inventory_of(&bad),
        Err(ParseError::UnknownGroup { .. })
    ));
}

// ── SPEC-075: the read-succeeded check of the inventory judge ───────────────
//
// Every run section of a record carries `# filetype:` and `# error:`, the
// `FileTypeExtension` and `Error` of the same `-H` run. A reading passes if
// the filetype is the expected type (`Input::ext()`) or if it is the exact row
// of `INVENTORY_READ_FAILS`; a right-typed reading must have no `Error`
// (SPEC-075 verify round 1). Every record load goes through
// `inventory_corpus::checked_record`, every live run through `live_checked`
// or `live_check`.

/// A record text with one section's lines edited.
fn edit_section(text: &str, name: &str, edit: impl FnOnce(&mut Vec<String>)) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let start = lines
        .iter()
        .position(|l| l == &format!("## {name}"))
        .unwrap_or_else(|| panic!("no section {name}"));
    let end = lines[start + 1..]
        .iter()
        .position(|l| l.starts_with("## "))
        .map_or(lines.len(), |p| start + 1 + p);
    let mut section: Vec<String> = lines[start..end].to_vec();
    edit(&mut section);
    lines.splice(start..end, section);
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// The first run section of `corpus` whose recorded filetype is `filetype`.
fn first_run_section(corpus: &str, filetype: &str) -> String {
    let rec = inventory_corpus::checked_record(&root(), corpus);
    rec.sections
        .iter()
        .find(|s| s.outcome.is_none() && s.filetype == [filetype])
        .unwrap_or_else(|| panic!("no {corpus} section of filetype {filetype}"))
        .name
        .clone()
}

fn load_text(corpus: &str, text: &str) -> Result<inventory::RecordFile, String> {
    inventory_corpus::checked_record_text(&root(), corpus, text)
}

fn set_line(section: &mut [String], prefix: &str, value: &str) {
    let l = section
        .iter_mut()
        .find(|l| l.starts_with(prefix))
        .unwrap_or_else(|| panic!("no {prefix} line"));
    *l = format!("{prefix}{value}");
}

/// Every run section: the corpus it is in, its name, its expected type, and
/// what ExifTool said; read without the check.
fn all_readings() -> Vec<(String, &'static str, inventory::Evidence)> {
    let mut out = Vec::new();
    let mut run = 0usize;
    for corpus in inventory_corpus::CORPORA
        .iter()
        .chain(inventory_corpus::NEW_CORPORA.iter())
    {
        let rec = inventory::parse_record(&inventory_corpus::record_text(&root(), corpus))
            .unwrap_or_else(|e| panic!("{corpus}: {e}"));
        let expected = inventory_corpus::expected_types(&root(), corpus);
        for s in &rec.sections {
            let Some(ev) = s.evidence().unwrap_or_else(|e| panic!("{e}")) else {
                continue;
            };
            run += 1;
            out.push((format!("{corpus}/{}", s.name), expected[&s.name], ev));
        }
    }
    assert_eq!(run, out.len());
    out
}

#[test]
fn inventory_read_fails_is_exactly_the_failed_readings() {
    let readings = all_readings();
    assert_eq!(readings.len(), 942, "the run sections of the seven records");
    let failed: BTreeSet<(String, String, String)> = readings
        .iter()
        .filter(|(_, expected, ev)| ev.filetype != *expected)
        .map(|(key, _, ev)| (key.clone(), ev.filetype.clone(), ev.error.clone()))
        .collect();
    let table: BTreeSet<(String, String, String)> = inventory::INVENTORY_READ_FAILS
        .iter()
        .map(|(k, f, e)| (k.to_string(), f.to_string(), e.to_string()))
        .collect();
    assert_eq!(
        table.len(),
        inventory::INVENTORY_READ_FAILS.len(),
        "no key twice"
    );
    assert_eq!(table.len(), 30);
    let extra: Vec<_> = table.difference(&failed).collect();
    let missing: Vec<_> = failed.difference(&table).collect();
    assert!(
        extra.is_empty() && missing.is_empty(),
        "rows that read as the expected type, or do not match field for field: {extra:?}; \
         failed readings with no row: {missing:?}"
    );
}

#[test]
fn every_record_round_trips_with_its_evidence() {
    let mut run = 0usize;
    let mut not_run = 0usize;
    for corpus in inventory_corpus::CORPORA
        .iter()
        .chain(inventory_corpus::NEW_CORPORA.iter())
    {
        let text = inventory_corpus::record_text(&root(), corpus);
        let rec = inventory::parse_record(&text).expect("parse");
        let mut again = inventory::record_header(&rec.version, &rec.corpus);
        for s in &rec.sections {
            let ev = s.evidence().unwrap_or_else(|e| panic!("{e}"));
            match &ev {
                Some(_) => run += 1,
                None => not_run += 1,
            }
            again.push_str(&inventory::section_text(
                &s.name,
                s.outcome.as_deref(),
                ev.as_ref(),
                &s.stderr,
                &s.lines,
            ));
        }
        assert_eq!(again, text, "{corpus} round-trips");
    }
    assert_eq!((run, not_run), (942, 2));
}

#[test]
fn red_replay_jpg_read_as_txt() {
    let name = first_run_section("fixtures", "jpg");
    let text = edit_section(
        &inventory_corpus::record_text(&root(), "fixtures"),
        &name,
        |s| set_line(s, "# filetype: ", "txt"),
    );
    let err = load_text("fixtures", &text).expect_err("a jpg read as txt must fail");
    assert!(err.contains("inventory_read:"), "{err}");
    assert!(err.contains(&format!("fixtures/{name}")), "{err}");
    assert!(err.contains("\"txt\""), "{err}");
}

#[test]
fn red_replay_png_with_no_type() {
    let name = first_run_section("png-webp", "png");
    let text = edit_section(
        &inventory_corpus::record_text(&root(), "png-webp"),
        &name,
        |s| set_line(s, "# filetype: ", "-"),
    );
    let err = load_text("png-webp", &text).expect_err("a png with no type must fail");
    assert!(err.contains("inventory_read:"), "{err}");
    assert!(err.contains(&format!("png-webp/{name}")), "{err}");
}

#[test]
fn red_replay_section_without_a_filetype() {
    let name = first_run_section("seed-audit", "tif");
    let text = edit_section(
        &inventory_corpus::record_text(&root(), "seed-audit"),
        &name,
        |s| s.retain(|l| !l.starts_with("# filetype: ")),
    );
    let err = load_text("seed-audit", &text).expect_err("a missing filetype line must fail");
    assert!(err.contains("inventory_read:"), "{err}");
    assert!(err.contains(&name), "{err}");
    assert!(err.contains("no `# filetype:` line"), "{err}");
}

/// The same check on the other line: a run section with no `# error:` line.
/// Its filetype is right. With the missing-line check disabled, the error
/// check would still reject the empty error, so the message assertion is what
/// pins the missing-line check.
#[test]
fn red_replay_section_without_an_error() {
    let name = first_run_section("seed-audit", "tif");
    let text = edit_section(
        &inventory_corpus::record_text(&root(), "seed-audit"),
        &name,
        |s| s.retain(|l| !l.starts_with("# error: ")),
    );
    let err = load_text("seed-audit", &text).expect_err("a missing error line must fail");
    assert!(err.contains("inventory_read:"), "{err}");
    assert!(err.contains(&name), "{err}");
    assert!(err.contains("no `# error:` line"), "{err}");
}

#[test]
fn red_replay_duplicate_error() {
    let name = first_run_section("seed-jpeg_segments", "jpg");
    let text = edit_section(
        &inventory_corpus::record_text(&root(), "seed-jpeg_segments"),
        &name,
        |s| {
            let at = s
                .iter()
                .position(|l| l.starts_with("# error: "))
                .expect("an error line");
            let dup = s[at].clone();
            s.insert(at + 1, dup);
        },
    );
    let err = load_text("seed-jpeg_segments", &text).expect_err("a duplicate error line must fail");
    assert!(err.contains("inventory_read:"), "{err}");
    assert!(err.contains(&name), "{err}");
    assert!(err.contains("2 `# error:` lines"), "{err}");
}

#[test]
fn red_replay_not_run_with_evidence() {
    let name = "two-hop-cycle";
    let text = edit_section(
        &inventory_corpus::record_text(&root(), "seed-tiff_ifd"),
        name,
        |s| {
            let at = s
                .iter()
                .position(|l| l.starts_with("# outcome: "))
                .expect("an outcome line");
            s.insert(at + 1, "# filetype: tif".to_string());
        },
    );
    let err = load_text("seed-tiff_ifd", &text).expect_err("a not-run section with evidence");
    assert!(err.contains("inventory_read:"), "{err}");
    assert!(err.contains(name), "{err}");
    assert!(err.contains("not-run"), "{err}");
}

#[test]
fn red_exempt_row_must_match() {
    let text = edit_section(
        &inventory_corpus::record_text(&root(), "seed-audit"),
        "audit-empty-marker",
        |s| set_line(s, "# error: ", "x"),
    );
    let err = load_text("seed-audit", &text).expect_err("a changed exempt row must fail");
    assert!(err.contains("inventory_read:"), "{err}");
    assert!(err.contains("seed-audit/audit-empty-marker"), "{err}");
}

/// A right-typed reading with an `Error` fails (jysf, 2026-12-20, SPEC-075
/// verify round 1): ExifTool prints damage inside a right-typed file as a
/// `Warning`, so an `Error` there is new and must be looked at.
#[test]
fn red_replay_right_type_with_an_error() {
    let name = first_run_section("png-webp", "png");
    let text = edit_section(
        &inventory_corpus::record_text(&root(), "png-webp"),
        &name,
        |s| set_line(s, "# error: ", "File format error"),
    );
    let err = load_text("png-webp", &text).expect_err("an error on a right-typed reading fails");
    assert!(err.contains("inventory_read:"), "{err}");
    assert!(err.contains(&format!("png-webp/{name}")), "{err}");
    assert!(err.contains("reports error"), "{err}");
}

#[test]
fn evidence_of_reads_both_values_and_the_absent_ones() {
    let listing = "[ExifTool]  - ExifToolVersion : 13.55\n\
                   [File]      - FileTypeExtension : jpg\n\
                   [ExifTool]  - Error : Error reading: a: b\n\
                   [IFD0]      0x010f Make : Acme\n";
    let ev = inventory::evidence_of(listing).expect("evidence");
    assert_eq!(ev.filetype, "jpg");
    assert_eq!(ev.error, "Error reading: a: b");
    let none = inventory::evidence_of("[IFD0] 0x010f Make : Acme\n").expect("evidence");
    assert_eq!((none.filetype.as_str(), none.error.as_str()), ("-", "-"));
}

#[test]
fn red_evidence_of_duplicate_filetype() {
    let two_types = "[File] - FileTypeExtension : jpg\n[File] - FileTypeExtension : tif\n";
    let err = inventory::evidence_of(two_types).expect_err("two FileTypeExtension lines");
    assert!(err.to_string().starts_with("inventory_read:"), "{err}");
    assert!(err.to_string().contains("FileTypeExtension"), "{err}");
    let two_errors = "[ExifTool] - Error : a\n[ExifTool] - Error : b\n";
    let err = inventory::evidence_of(two_errors).expect_err("two Error lines");
    assert!(err.to_string().contains("Error"), "{err}");
}

/// A plain-text file named `.png` is read by ExifTool as `txt`, which is not
/// the expected type and in no row: the live check fails, naming `txt`.
#[test]
fn red_live_plain_text_png() {
    if !live_gate("red_live_plain_text_png") {
        return;
    }
    let input = Input {
        corpus: "png-webp",
        name: "plain-text-named-png".to_string(),
        bytes: b"this is plain text, not a PNG\n".to_vec(),
    };
    assert_eq!(input.ext(), "png");
    let err = match live_checked(&input) {
        Ok(_) => panic!("a plain-text file read as txt must fail the live check"),
        Err(e) => e,
    };
    assert!(err.contains("inventory_read:"), "{err}");
    assert!(err.contains("png-webp/plain-text-named-png"), "{err}");
    assert!(err.contains("\"txt\""), "{err}");
}
