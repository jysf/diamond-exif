//! SPEC-058: what each preset does to an ICC profile and an IPTC block, in
//! JPEG, TIFF, PNG and WebP, judged by ExifTool.
//!
//! Four fixtures built in code, each carrying the one ICC profile of
//! `oracle_png::icc_profile()`, IPTC IIM `2:25 Keywords = kwd` and
//! `2:80 By-line = byme` (none in WebP, which has no IPTC carrier) and a GPS
//! latitude of 10. A hand-typed expectation table ([`expect`]), a reading of
//! each file by ExifTool (two runs, [`Reading`]), a judge ([`judge`]) and the
//! record format that `examples/oracle_record.rs` writes and
//! `tests/passthrough_oracle.rs` replays.
//!
//! Shared by `tests/passthrough_oracle.rs` and `examples/oracle_record.rs`.
//! ExifTool is run, never read or linked, and never given `-m` (DEC-023).

#![allow(dead_code)]

use exif_core::policy::StripPolicy;

use crate::oracle_jpeg as j;
use crate::oracle_png as p;
use crate::oracle_tiff as t;
use crate::oracle_webp as w;
use crate::tools;

/// The four containers, in record order.
pub const CONTAINERS: [&str; 4] = ["jpeg", "tiff", "png", "webp"];

/// The `Keywords` value of the IPTC block (`2:25`).
pub const KEYWORDS: &str = "kwd";
/// The `By-line` value of the IPTC block (`2:80`).
pub const BYLINE: &str = "byme";

// ── the fixtures ────────────────────────────────────────────────────────────

/// One IPTC IIM dataset of record 2: `1C 02 <dataset> <len16> <data>`.
fn iim_dataset(dataset: u8, data: &[u8]) -> Vec<u8> {
    let mut v = vec![0x1C, 0x02, dataset];
    v.extend_from_slice(&u16::try_from(data.len()).expect("short").to_be_bytes());
    v.extend_from_slice(data);
    v
}

/// The IPTC block: `2:25 Keywords = kwd`, `2:80 By-line = byme`.
fn iim() -> Vec<u8> {
    [
        iim_dataset(25, KEYWORDS.as_bytes()),
        iim_dataset(80, BYLINE.as_bytes()),
    ]
    .concat()
}

/// The IPTC block as Photoshop image resource 0x0404: `8BIM`, id, an empty
/// Pascal name and its pad byte, the size, the data padded to even.
fn photoshop_resource() -> Vec<u8> {
    let data = iim();
    let mut v = b"8BIM".to_vec();
    v.extend_from_slice(&0x0404u16.to_be_bytes());
    v.extend_from_slice(&[0, 0]);
    v.extend_from_slice(&u32::try_from(data.len()).expect("short").to_be_bytes());
    v.extend_from_slice(&data);
    if !data.len().is_multiple_of(2) {
        v.push(0);
    }
    v
}

/// IFD0 entries `extra`, then a pointer to a GPS IFD with `GPSLatitudeRef` `N`
/// and `GPSLatitude` 10 (10/1, 0/1, 0/1), little-endian.
fn tiff_with_gps(extra: Vec<t::Ent>) -> Vec<u8> {
    let mut ifd0 = extra;
    ifd0.push(t::ptr(t::T_GPS_IFD, 1));
    let gps = vec![
        t::ascii(t::T_GPS_LAT_REF, b"N\0"),
        t::rational(false, t::T_GPS_LAT, &[(10, 1), (0, 1), (0, 1)]),
    ];
    t::assemble(false, &[t::ifd(ifd0), t::ifd(gps)])
}

/// The JPEG: `SOI`, an Exif APP1 with the GPS, the ICC profile in one APP2, the
/// IPTC in an APP13 Photoshop segment, a scan, `EOI`.
fn jpeg() -> Vec<u8> {
    let icc = j::seg(
        0xE2,
        &[&b"ICC_PROFILE\0"[..], &[1, 1][..], &p::icc_profile()].concat(),
    );
    let iptc = j::seg(
        0xED,
        &[&b"Photoshop 3.0\0"[..], &photoshop_resource()].concat(),
    );
    j::clean_for_tests(&[j::exif_app1(&tiff_with_gps(vec![])), icc, iptc])
}

/// The TIFF: IFD0 holds the IPTC (0x83BB), the ICC profile (0x8773) and the
/// GPS IFD pointer (0x8825), in tag order. No 0x8649, so ExifTool has no
/// Photoshop resource to warn about.
fn tiff() -> Vec<u8> {
    tiff_with_gps(vec![
        t::undef(0x83BB, &iim()),
        t::undef(0x8773, &p::icc_profile()),
    ])
}

/// The PNG: `iCCP`, an `eXIf` with the GPS, and the IPTC as a `zTXt` raw
/// profile of type `iptc` (the form ExifTool itself writes), all before `IDAT`.
fn png() -> Vec<u8> {
    p::png(
        &[
            p::iccp(b"icc", &p::icc_profile()),
            p::exif_chunk(&tiff_with_gps(vec![])),
            p::ztxt(
                b"Raw profile type iptc",
                &p::raw_profile_body("iptc", &photoshop_resource()),
            ),
        ],
        &[],
        &[],
    )
}

/// The WebP: `VP8X` (ICC and Exif flags), `ICCP`, the image, `EXIF`. WebP has
/// no IPTC carrier.
fn webp() -> Vec<u8> {
    w::riff(&[
        w::vp8x(0x20 | 0x08),
        w::chunk(b"ICCP", &p::icc_profile()),
        w::vp8l(),
        w::chunk(b"EXIF", &tiff_with_gps(vec![])),
    ])
}

/// The four fixtures, `(container, bytes)`, in [`CONTAINERS`] order.
pub fn fixtures() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("jpeg", jpeg()),
        ("tiff", tiff()),
        ("png", png()),
        ("webp", webp()),
    ]
}

/// The file extension ExifTool needs to read a fixture of this container.
pub fn extension(container: &str) -> &'static str {
    match container {
        "jpeg" => "jpg",
        "tiff" => "tif",
        "png" => "png",
        _ => "webp",
    }
}

// ── the expectation table ───────────────────────────────────────────────────

/// What a preset leaves of the two blocks in one container.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Expect {
    /// The ICC profile is kept, byte for byte.
    pub icc_kept: bool,
    /// The IPTC block is kept (`Some(true)`), removed (`Some(false)`), or the
    /// container has none (`None`).
    pub iptc_kept: Option<bool>,
}

/// The table, typed by hand from DEC-009 and DEC-021 clause 4 (SPEC-058):
///
/// * `Icc` is removed only by `Everything`, in every container (DEC-009).
/// * `Iptc` is removed by `All` and `Everything`, so a JPEG's and a TIFF's
///   IPTC is kept by the three smaller presets (DEC-009).
/// * A PNG `Raw profile type …` text chunk is an opaque carrier, removed by
///   every preset, so a PNG's IPTC is gone under all five (DEC-021 clause 4).
/// * WebP has no IPTC carrier (DEC-022): `None`.
///
/// `container` is one of [`CONTAINERS`]; a `Custom` policy has no row.
pub fn expect(container: &str, preset: StripPolicy) -> Expect {
    let icc_kept = !matches!(preset, StripPolicy::Everything);
    let iptc_kept = match (container, preset) {
        ("webp", _) => None,
        ("png", _) => Some(false),
        (_, StripPolicy::Gps | StripPolicy::GpsAndDevice | StripPolicy::AllPii) => Some(true),
        _ => Some(false),
    };
    Expect {
        icc_kept,
        iptc_kept,
    }
}

// ── ExifTool's reading ──────────────────────────────────────────────────────

/// The tag selectors of the first run.
const SELECTORS: [&str; 4] = [
    "-ICC_Profile:ProfileDescription",
    "-IPTC:Keywords",
    "-IPTC:By-line",
    "-GPS:GPSLatitude",
];

fn run1_args() -> Vec<String> {
    let mut args: Vec<String> = ["-a", "-G1", "-s", "-n", "-u", "-t"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    args.extend(SELECTORS.iter().map(|s| (*s).to_string()));
    args
}

fn run2_args() -> Vec<String> {
    ["-b", "-ICC_Profile"]
        .iter()
        .map(|s| (*s).to_string())
        .collect()
}

/// The two command lines, for a record header (`<file>` stands for the path).
pub fn command_lines() -> [String; 2] {
    [
        format!("exiftool {} <file>", run1_args().join(" ")),
        format!("exiftool {} <file>", run2_args().join(" ")),
    ]
}

/// What ExifTool prints for one file: the lines of run 1 (`group TAB tag TAB
/// value`, decoded by `decode_lossless`) and the raw bytes of run 2 (the ICC
/// profile; empty when the file has none).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub lines: Vec<String>,
    pub icc: Vec<u8>,
}

impl Reading {
    /// The value of the first line of `group` (a prefix, so `IPTC` also
    /// matches `IPTC2`) and `tag`.
    pub fn value(&self, group: &str, tag: &str) -> Option<&str> {
        self.lines.iter().find_map(|l| {
            let mut f = l.splitn(3, '\t');
            let (g, tg, v) = (f.next()?, f.next()?, f.next()?);
            (g.starts_with(group) && tg == tag).then_some(v)
        })
    }

    /// Whether any line belongs to `group` (a prefix).
    pub fn has_group(&self, group: &str) -> bool {
        self.lines.iter().any(|l| l.starts_with(group))
    }
}

/// Run both ExifTool commands on the file at `path`. A run that exits non-zero
/// or writes anything to stderr is an error: an empty stdout is what a removed
/// profile and removed IPTC look like, so a failed run must not read as "removed".
/// Measured (ExifTool 13.55): a `.jpg` of plain text exits 0 with empty stderr
/// and is read as `txt`, so a third run, `-s3 -FileTypeExtension` (not part of the
/// records), must name the type the extension says.
pub fn read_file(path: &std::path::Path) -> Result<Reading, String> {
    let out1 = tools::run_tool("exiftool", &run1_args(), path).map_err(|e| e.to_string())?;
    let out2 = tools::run_tool("exiftool", &run2_args(), path).map_err(|e| e.to_string())?;
    let out3 = tools::run_tool(
        "exiftool",
        &["-s3".to_string(), "-FileTypeExtension".to_string()],
        path,
    )
    .map_err(|e| e.to_string())?;
    let want_type = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_string();
    let got_type = tools::decode_lossless(&out3.stdout);
    if got_type.trim() != want_type {
        return Err(format!(
            "{}: exiftool reads the file as extension {:?}, not {want_type:?}",
            path.display(),
            got_type.trim()
        ));
    }
    for (run, out) in [(1, &out1), (2, &out2), (3, &out3)] {
        if !out.status.success() || !out.stderr.is_empty() {
            return Err(format!(
                "{}: exiftool run {run} exited {} with stderr {:?}",
                path.display(),
                out.status,
                tools::decode_lossless(&out.stderr)
            ));
        }
    }
    let text = tools::decode_lossless(&out1.stdout);
    Ok(Reading {
        lines: text
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect(),
        icc: out2.stdout,
    })
}

/// Write `bytes` to a temp file of the container's extension, read it, remove it.
fn read_bytes(container: &str, name: &str, bytes: &[u8]) -> Result<Reading, String> {
    let path = tools::temp_file_with_ext(name, extension(container), bytes)
        .map_err(|e| format!("{container}: temp file: {e}"))?;
    let reading = read_file(&path);
    let _ = std::fs::remove_file(&path);
    reading.map_err(|e| format!("{container} {name}: {e}"))
}

// ── the records ─────────────────────────────────────────────────────────────

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Result<Vec<u8>, String> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return Err(format!("icc-hex is not whole hex bytes: {text}"));
    }
    (0..text.len())
        .step_by(2)
        .map(|i| {
            text.get(i..i + 2)
                .and_then(|d| u8::from_str_radix(d, 16).ok())
                .ok_or_else(|| format!("icc-hex has a non-hex digit near byte {}", i / 2))
        })
        .collect()
}

fn section(name: &str, r: &Reading) -> String {
    let mut s = format!("## {name}\n");
    for l in &r.lines {
        s.push_str(l);
        s.push('\n');
    }
    s.push_str(&format!("icc-hex\t{}\n", hex(&r.icc)));
    s
}

/// The committed record of one container: the header, `## source`, then one
/// section per preset (in `StripPolicy::PRESETS` order), each the lines of run
/// 1 and one `icc-hex` line. Strips the fixture with the library, so it needs
/// ExifTool and nothing else.
pub fn record_text(container: &str, bytes: &[u8], version: &str) -> Result<String, String> {
    let [c1, c2] = command_lines();
    let mut s = format!(
        "# command: {c1}\n# command: {c2}\n# exiftool-version: {version}\n# container: {container}\n"
    );
    s.push_str(&section("source", &read_bytes(container, "source", bytes)?));
    for preset in StripPolicy::PRESETS {
        let out = exif_core::strip(bytes, preset)
            .map_err(|e| format!("{container} {}: strip: {e}", preset.name()))?;
        s.push_str(&section(
            preset.name(),
            &read_bytes(container, preset.name(), out.bytes())?,
        ));
    }
    Ok(s)
}

/// A parsed record: `(section name, reading)` in file order.
pub type Sections = Vec<(String, Reading)>;

/// Parse a record's text. The `#` header lines are skipped.
pub fn parse_record(text: &str) -> Result<Sections, String> {
    let mut out: Sections = Vec::new();
    let mut current: Option<(String, Vec<String>, Option<Vec<u8>>)> = None;
    let finish = |cur: Option<(String, Vec<String>, Option<Vec<u8>>)>,
                  out: &mut Sections|
     -> Result<(), String> {
        if let Some((name, lines, icc)) = cur {
            let icc = icc.ok_or_else(|| format!("section {name}: no icc-hex line"))?;
            out.push((name, Reading { lines, icc }));
        }
        Ok(())
    };
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("## ") {
            finish(current.take(), &mut out)?;
            current = Some((name.to_string(), Vec::new(), None));
        } else if line.starts_with('#') || line.is_empty() {
            continue;
        } else if let Some(h) = line.strip_prefix("icc-hex\t") {
            let cur = current.as_mut().ok_or("icc-hex before any section")?;
            cur.2 = Some(unhex(h)?);
        } else if line == "icc-hex" {
            let cur = current.as_mut().ok_or("icc-hex before any section")?;
            cur.2 = Some(Vec::new());
        } else {
            let cur = current
                .as_mut()
                .ok_or("a reading line before any section")?;
            cur.1.push(line.to_string());
        }
    }
    finish(current.take(), &mut out)?;
    Ok(out)
}

// ── the judge ───────────────────────────────────────────────────────────────

/// AC1: the source fixture reads as intended. Every failure names the container.
pub fn check_source(container: &str, r: &Reading) -> Result<(), String> {
    let mut bad = Vec::new();
    if r.value("ICC_Profile", "ProfileDescription") != Some("abcd") {
        bad.push(format!(
            "ProfileDescription is {:?}, not abcd",
            r.value("ICC_Profile", "ProfileDescription")
        ));
    }
    if r.icc != p::icc_profile() {
        bad.push(format!(
            "-b -ICC_Profile is {} bytes, not the source profile's {}",
            r.icc.len(),
            p::icc_profile().len()
        ));
    }
    if r.value("GPS", "GPSLatitude") != Some("10") {
        bad.push(format!(
            "GPSLatitude is {:?}, not 10",
            r.value("GPS", "GPSLatitude")
        ));
    }
    if expect(container, StripPolicy::Gps).iptc_kept.is_some() {
        for (tag, want) in [("Keywords", KEYWORDS), ("By-line", BYLINE)] {
            if r.value("IPTC", tag) != Some(want) {
                bad.push(format!("{tag} is {:?}, not {want}", r.value("IPTC", tag)));
            }
        }
    } else if r.has_group("IPTC") {
        bad.push("an IPTC line is present, and WebP has no IPTC".to_string());
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(format!("{container} source: {}", bad.join("; ")))
    }
}

/// The rules R1 to R6 (SPEC-058 AC2) for one output. Every failure names the
/// container, the preset and the rule.
pub fn judge(
    container: &str,
    preset: StripPolicy,
    got: &Reading,
    source: &Reading,
) -> Result<(), String> {
    let exp = expect(container, preset);
    let name = preset.name();
    let mut bad: Vec<String> = Vec::new();
    let mut fail =
        |rule: &str, what: String| bad.push(format!("{container} {name}: {rule}: {what}"));

    // R1: the ICC profile is kept byte for byte, and reads the same.
    if exp.icc_kept {
        if got.icc != source.icc {
            fail(
                "R1 ICC kept",
                format!(
                    "-b -ICC_Profile is {} bytes ({}), the source's is {} bytes ({})",
                    got.icc.len(),
                    hex(&got.icc),
                    source.icc.len(),
                    hex(&source.icc)
                ),
            );
        }
        let want = source.value("ICC_Profile", "ProfileDescription");
        let have = got.value("ICC_Profile", "ProfileDescription");
        if want.is_none() || have != want {
            fail(
                "R1 ICC kept",
                format!("ProfileDescription is {have:?}, the source's is {want:?}"),
            );
        }
    }
    // R2: under `Everything` the profile is gone.
    if !exp.icc_kept && (got.has_group("ICC_Profile") || !got.icc.is_empty()) {
        fail(
            "R2 ICC removed",
            format!(
                "an ICC_Profile line or profile bytes remain ({} bytes)",
                got.icc.len()
            ),
        );
    }
    match exp.iptc_kept {
        // R3: the IPTC values are kept.
        Some(true) => {
            for tag in ["Keywords", "By-line"] {
                let want = source.value("IPTC", tag);
                let have = got.value("IPTC", tag);
                if want.is_none() || have != want {
                    fail(
                        "R3 IPTC kept",
                        format!("{tag} is {have:?}, the source's is {want:?}"),
                    );
                }
            }
        }
        // R4: no IPTC line at all.
        Some(false) => {
            if got.has_group("IPTC") {
                fail("R4 IPTC removed", "an IPTC line remains".to_string());
            }
        }
        // R5: the container has no IPTC, in the source or the output.
        None => {
            if got.has_group("IPTC") || source.has_group("IPTC") {
                fail("R5 no IPTC", "an IPTC line appears".to_string());
            }
        }
    }
    // R6: the control, GPS is gone, so the preset acted.
    if got.has_group("GPS") {
        fail("R6 GPS removed", "a GPS line remains".to_string());
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join("\n"))
    }
}

/// Judge a whole record: the source reads as intended and every preset section
/// satisfies the rules. All failures, one per line.
pub fn judge_record(container: &str, text: &str) -> Result<(), String> {
    let sections = parse_record(text).map_err(|e| format!("{container}: {e}"))?;
    let source = sections
        .iter()
        .find(|(n, _)| n == "source")
        .map(|(_, r)| r)
        .ok_or_else(|| format!("{container}: no source section"))?;
    let mut bad: Vec<String> = Vec::new();
    if let Err(e) = check_source(container, source) {
        bad.push(e);
    }
    for preset in StripPolicy::PRESETS {
        match sections.iter().find(|(n, _)| n == preset.name()) {
            None => bad.push(format!("{container} {}: no section", preset.name())),
            Some((_, got)) => {
                if let Err(e) = judge(container, preset, got, source) {
                    bad.push(e);
                }
            }
        }
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join("\n"))
    }
}

/// The path of a container's committed record.
pub fn record_path(container: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/oracle-fixtures/exiftool-passthrough")
        .join(format!("{container}.txt"))
}
