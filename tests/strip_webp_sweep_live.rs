//! SPEC-038 fix round (verify H1 and L3): the completeness sweep of the WebP
//! carrier table, against ExifTool's own list of tag ids.
//!
//! The strip's table (`tests/support/webp_carriers.rs`, DEC-022) was measured
//! by the builders from their own list of chunk types, and a list typed by the
//! same people who wrote the strip can only be complete against itself: the
//! verify found a chunk coded `RIFF` that ExifTool walks into and the table
//! never named. This test takes the list from ExifTool instead.
//!
//! Candidates: every four-character tag id in `exiftool -listx`, every code of
//! the measured table, the codes with a rule of their own (`EXIF`, `XMP `,
//! `XMP\0`, `ICCP`), the not-metadata list, the structure codes and the
//! RIFF, AVI, WAV and WebP container codes. Each candidate is one chunk (before
//! the image data) in a bare WebP, in eight payload shapes: text, a TIFF with
//! an Artist, an XMP packet, an ID3 header, a JUMBF manifest, zeros, a
//! nested RIFF file and a `LIST/INFO` body. ExifTool runs once over all of them (`-a -u -G1 -s -r`).
//!
//! A file FAILS when it prints a tag that the bare file does not, other than an
//! `Unknown_*` dump or a tag of the `File`, `System` or `ExifTool` groups
//! (structure), and its code is neither in the measured table, nor one of the
//! four codes with a rule, nor in the pinned structure list with exactly the
//! tag names pinned there. So a code ExifTool decodes that the strip does not
//! know about turns this red, whoever forgot it.
//!
//! **Read check (SPEC-079).** `sweep::check_batch_read` requires every section of
//! the ExifTool run to read as `webp` with no `Error`, and the sweep asserts the
//! number of files checked equals the number it wrote, so a file ExifTool did
//! not read cannot count as "prints nothing".
//!
//! Live only, never replayed: the answer is about the installed ExifTool.
//! Without it the test prints `SKIP` and passes, unless
//! `DIAMOND_EXIF_REQUIRE_ORACLE=1`. ExifTool is run, never read or linked.

#[path = "support/sweep.rs"]
mod sweep;
#[path = "support/tools.rs"]
mod tools;
#[path = "support/webp_carriers.rs"]
mod webp_carriers;
#[path = "support/webp_shapes.rs"]
mod webp_shapes;

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;
use sweep::{
    check_batch_read, exiftool_listx, listx_ids, live_gate, new_tags, parse_listing, unexplained,
    Scratch,
};
use webp_carriers::Payload;

/// Codes with a rule of their own in the strip (not table rows): `EXIF`, the
/// two XMP spellings and `ICCP`.
const RULE_CODES: [[u8; 4]; 4] = [*b"EXIF", *b"XMP ", *b"XMP\0", *b"ICCP"];

/// Chunk codes the strip never removes because they are image structure:
/// ExifTool prints these tag names for them (pinned; a name outside the list is
/// a failure). Measured on ExifTool 13.55 over the eight payload shapes.
const STRUCTURE: [([u8; 4], &[&str]); 6] = [
    (
        *b"VP8X",
        &["ImageHeight", "WebP_Flags", "ImageSize", "Megapixels"],
    ),
    (
        *b"ALPH",
        &["AlphaCompression", "AlphaFiltering", "AlphaPreprocessing"],
    ),
    (*b"ANIM", &["AnimationLoopCount", "BackgroundColor"]),
    (*b"ANMF", &["Duration"]),
    (*b"VP8 ", &[]),
    (*b"VP8L", &[]),
];

/// The RIFF, AVI, WAV and WebP container codes the sweep always tries (some are
/// not listed by `-listx` because ExifTool decodes them as sub-directories).
const CONTAINER_CODES: [&[u8; 4]; 21] = [
    b"RIFF", b"RF64", b"RIFX", b"LIST", b"AVI ", b"WAVE", b"WEBP", b"INFO", b"INF0", b"hdrl",
    b"movi", b"idx1", b"adtl", b"fmt ", b"data", b"JUNK", b"junk", b"PAD ", b"strl", b"odml",
    b"ISFT",
];

/// The eight payload shapes of one candidate chunk.
const SHAPES: [&str; 8] = [
    "text", "tiff", "xmp", "id3", "jumbf", "zeros", "nested", "list",
];

/// A TIFF with one `Artist` entry (`Jane Doe`).
fn tiff_artist() -> Vec<u8> {
    let value = b"Jane Doe\0";
    let mut v = b"II*\0".to_vec();
    v.extend_from_slice(&8u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&0x013Bu16.to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&(value.len() as u32).to_le_bytes());
    v.extend_from_slice(&26u32.to_le_bytes());
    v.extend_from_slice(&0u32.to_le_bytes());
    v.extend_from_slice(value);
    v
}

fn shape_bytes(shape: &str) -> Vec<u8> {
    match shape {
        "text" => webp_carriers::payload(Payload::Text),
        "tiff" => tiff_artist(),
        "xmp" => webp_carriers::payload(Payload::Xmp),
        "id3" => webp_carriers::payload(Payload::Id3),
        "jumbf" => webp_carriers::payload(Payload::Jumbf),
        "zeros" => webp_carriers::payload(Payload::Zeros),
        "nested" => webp_carriers::riff_nested(1),
        "list" => webp_carriers::payload(Payload::ListInfo),
        other => panic!("unknown shape {other}"),
    }
}

fn candidates(listx: &str) -> BTreeSet<[u8; 4]> {
    let mut all = listx_ids(listx);
    all.extend(webp_carriers::ROWS.iter().map(|r| r.code));
    all.extend(webp_carriers::NOT_METADATA.iter().copied());
    all.extend(RULE_CODES);
    all.extend(STRUCTURE.iter().map(|s| s.0));
    all.extend(CONTAINER_CODES.iter().map(|c| **c));
    all
}

/// One chunk before the image data in a minimal WebP.
fn file_of(code: &[u8; 4], shape: &str) -> Vec<u8> {
    webp_shapes::riff(&[
        webp_shapes::chunk(code, &shape_bytes(shape)),
        webp_shapes::vp8l(),
    ])
}

/// The measured table's codes plus the four codes with a rule of their own.
fn known_codes() -> BTreeSet<[u8; 4]> {
    let mut known: BTreeSet<[u8; 4]> = webp_carriers::ROWS.iter().map(|r| r.code).collect();
    known.extend(RULE_CODES);
    known
}

/// A parsed listing and the number of files checked.
type Listed = (BTreeMap<String, BTreeSet<String>>, usize);

/// SPEC-079: the one ExifTool run over `dir` (`-a -u -G1 -s -r`), its listing
/// and the number of files checked: every section must be read as a WebP with
/// no error before the listing is used.
fn try_sweep_listing(dir: &std::path::Path, limit: Duration) -> Result<Listed, String> {
    let args: Vec<String> = ["-a", "-u", "-G1", "-s", "-r"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    let out = tools::run_tool_with_limit("exiftool", &args, dir, limit)
        .map_err(|e| format!("exiftool over the sweep: {e:?}"))?;
    let text = tools::decode_lossless(&out.stdout);
    let checked = check_batch_read(&dir.display().to_string(), &text, &|_| "webp".to_string())?;
    Ok((parse_listing(&text), checked))
}

/// The sweep: every candidate code in every shape, one ExifTool run.
#[test]
fn every_code_exiftool_knows_is_in_the_table_or_prints_nothing() {
    if !live_gate("every_code_exiftool_knows_is_in_the_table_or_prints_nothing") {
        return;
    }
    let codes: Vec<[u8; 4]> = candidates(&exiftool_listx()).into_iter().collect();
    assert!(
        codes.len() > 2000,
        "only {} candidate codes: did -listx change shape?",
        codes.len()
    );
    let scratch = Scratch::new("webp");
    let name = |i: usize, s: usize| format!("{i:05}_{s}.webp");
    for (i, code) in codes.iter().enumerate() {
        for (s, shape) in SHAPES.iter().enumerate() {
            std::fs::write(scratch.0.join(name(i, s)), file_of(code, shape)).expect("write");
        }
    }
    std::fs::write(
        scratch.0.join("bare.webp"),
        webp_shapes::riff(&[webp_shapes::vp8l()]),
    )
    .expect("write bare");
    let (listing, checked) =
        try_sweep_listing(&scratch.0, Duration::from_secs(240)).unwrap_or_else(|e| panic!("{e}"));
    // SPEC-079: every file written was checked (the bare file and every
    // code in every shape).
    assert_eq!(
        checked,
        1 + codes.len() * SHAPES.len(),
        "the sweep: files checked"
    );
    let bare = listing.get("bare.webp").cloned().expect("the bare file");
    assert!(!bare.is_empty(), "the bare file printed nothing");

    let known = known_codes();
    let mut failures: Vec<String> = Vec::new();
    let mut printing: BTreeSet<[u8; 4]> = BTreeSet::new();
    for (i, code) in codes.iter().enumerate() {
        for (s, shape) in SHAPES.iter().enumerate() {
            let file = name(i, s);
            let tags = new_tags(
                listing
                    .get(&file)
                    .unwrap_or_else(|| panic!("no listing for {file}")),
                &bare,
            );
            if !tags.is_empty() {
                printing.insert(*code);
            }
            if let Some(why) = unexplained(code, &tags, &known, &STRUCTURE) {
                failures.push(format!(
                    "{:?} ({shape}): ExifTool prints {why}, and the code is neither in the measured \
                     table nor pinned as structure",
                    // lossy-ok: not ExifTool output (a chunk code, carrier or canary in a name or message)
                    String::from_utf8_lossy(code)
                ));
            }
        }
    }
    println!(
        "sweep: {} codes x {} shapes = {} files; {} codes print a tag the bare file does not",
        codes.len(),
        SHAPES.len(),
        codes.len() * SHAPES.len(),
        printing.len()
    );
    assert!(failures.is_empty(), "{:#?}", failures);
    // Not vacuous: every table row printed under at least one shape, and the
    // sweep saw a fair number of decoding codes.
    for row in webp_carriers::ROWS {
        assert!(
            printing.contains(&row.code),
            "{:?} printed nothing in any shape, so the sweep proves nothing for it",
            // lossy-ok: not ExifTool output (a chunk code, carrier or canary in a name or message)
            String::from_utf8_lossy(&row.code)
        );
    }
    assert!(printing.len() >= 30, "{} printing codes", printing.len());
}

/// The judge goes red: a chunk coded `RIFF` holding a nested file prints a tag
/// ExifTool decodes; with the `RIFF` row left out of the table (the state of
/// the strip before the SPEC-038 fix round) the judge reports it, and with the
/// row in it does not.
#[test]
fn the_sweep_goes_red_on_a_code_missing_from_the_table() {
    // The judge alone, on a made-up listing.
    let riff = *b"RIFF";
    let tags = vec!["RIFF:Artist".to_string()];
    let mut known = known_codes();
    assert!(unexplained(&riff, &tags, &known, &STRUCTURE).is_none());
    known.remove(&riff);
    assert!(unexplained(&riff, &tags, &known, &STRUCTURE).is_some());
    // A structure code prints only its pinned names.
    assert!(unexplained(b"ANMF", &["RIFF:Duration".to_string()], &known, &STRUCTURE).is_none());
    assert!(unexplained(b"ANMF", &["RIFF:Artist".to_string()], &known, &STRUCTURE).is_some());
    assert!(unexplained(b"PAD ", &["RIFF:Artist".to_string()], &known, &STRUCTURE).is_some());
    assert!(unexplained(b"PAD ", &[], &known, &STRUCTURE).is_none());
}

/// The same, against the real ExifTool: the nested-RIFF file prints `Artist`
/// and the bare file does not, so a table without the `RIFF` row is caught.
#[test]
fn the_nested_riff_file_prints_a_tag_the_bare_file_does_not() {
    if !live_gate("the_nested_riff_file_prints_a_tag_the_bare_file_does_not") {
        return;
    }
    let args: Vec<String> = ["-a", "-u", "-G1", "-s"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    let run = |bytes: &[u8], label: &str| {
        let path = tools::temp_file_with_ext(label, "webp", bytes).expect("temp file");
        let out = tools::run_tool_with_limit("exiftool", &args, &path, Duration::from_secs(8))
            .unwrap_or_else(|e| panic!("exiftool: {e:?}"));
        let _ = std::fs::remove_file(&path);
        let text = tools::decode_lossless(&out.stdout);
        let named = format!("======== x.webp\n{text}");
        parse_listing(&named).remove("x.webp").unwrap_or_default()
    };
    let bare = run(&webp_shapes::riff(&[webp_shapes::vp8l()]), "sweep-bare");
    let nested = run(&file_of(b"RIFF", "nested"), "sweep-nested");
    let tags = new_tags(&nested, &bare);
    assert!(tags.iter().any(|k| k == "RIFF:Artist"), "{tags:?}");
    let mut known = known_codes();
    known.remove(b"RIFF");
    assert!(unexplained(b"RIFF", &tags, &known, &STRUCTURE).is_some());
}

// ── SPEC-079: the read check on the batch, red and control ─────────────────

/// A 1x1 PNG, for a PNG named `.webp`.
const TINY_PNG: [u8; 67] = [
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
    0x42, 0x60, 0x82,
];

/// A PNG named `.webp` in the batch reads as `png`.
#[test]
fn red_batch_png_named_webp() {
    if !live_gate("red_batch_png_named_webp") {
        return;
    }
    let scratch = Scratch::new("webp-red-png");
    std::fs::write(
        scratch.0.join("bare.webp"),
        webp_shapes::riff(&[webp_shapes::vp8l()]),
    )
    .expect("write");
    std::fs::write(scratch.0.join("imposter.webp"), TINY_PNG).expect("write");
    let e = try_sweep_listing(&scratch.0, Duration::from_secs(30)).unwrap_err();
    assert!(e.starts_with("check_read:"), "{e}");
    assert!(e.contains("imposter.webp") && e.contains("\"png\""), "{e}");
    assert!(!e.contains("bare.webp"), "{e}");
}

/// The control: a small directory of real WebPs passes, with its count.
#[test]
fn batch_of_real_webps_is_read_and_counted() {
    if !live_gate("batch_of_real_webps_is_read_and_counted") {
        return;
    }
    let scratch = Scratch::new("webp-control");
    let bare = webp_shapes::riff(&[webp_shapes::vp8l()]);
    std::fs::write(scratch.0.join("bare.webp"), &bare).expect("write");
    std::fs::write(scratch.0.join("one.webp"), file_of(b"EXIF", "tiff")).expect("write");
    std::fs::write(scratch.0.join("two.webp"), file_of(b"ICCP", "zeros")).expect("write");
    let (listing, checked) =
        try_sweep_listing(&scratch.0, Duration::from_secs(30)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(checked, 3);
    assert_eq!(listing.len(), 3);
}
