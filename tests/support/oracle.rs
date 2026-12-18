//! The ExifTool parity comparator (SPEC-005): a normalisation table that maps
//! what `exif-core` reads onto ExifTool's `-n` text forms, and a field-by-field
//! `diff`. Net-new; nothing here is ported.
//!
//! Test support only (`#[path]`-included). ExifTool is run, never read: every
//! claim about its output in this file is a measurement with a command and a
//! version in `tests/oracle-fixtures/exiftool/` or in `KNOWN_DIVERGENCES`, not
//! a statement about what ExifTool does in general.

#![allow(dead_code)]

use exif_core::heic::metadata::{HeicMetadata, HeicRegion};
use exif_core::jpeg::{JpegMetadata, Region};
use exif_core::png::{PngMetadata, PngRegion};
use exif_core::tiff::{Container, IfdKind};
use exif_core::webp::{WebpMetadata, WebpRegion};

/// How a selector's value is rendered and compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Norm {
    /// ASCII text, compared exactly.
    Ascii,
    /// Unsigned integer(s), decimal, compared exactly.
    Uint,
    /// Signed integer(s), decimal, compared exactly.
    Sint,
    /// `RATIONAL` as its quotient, compared as `f64` with tolerance.
    Rational,
    /// `SRATIONAL` as its quotient, compared as `f64` with tolerance.
    SRational,
    /// `FLOAT`/`DOUBLE`, compared as `f64` with tolerance.
    Float,
    /// Three `RATIONAL`s (degrees, minutes, seconds) as signed decimal
    /// degrees, negated for `S`/`W` per the ref tag in the same IFD.
    GpsCoord { ref_tag: u16 },
}

/// One compared field: the ExifTool selector and where we read the same thing.
#[derive(Debug, Clone, Copy)]
pub struct Selector {
    /// `Group:Tag` in ExifTool's family-1 spelling, e.g. `IFD0:Make`.
    pub exiftool: &'static str,
    /// The kind of IFD we look in (first IFD of that kind that has the tag).
    pub kind: IfdKind,
    pub tag: u16,
    pub norm: Norm,
}

const fn sel(exiftool: &'static str, kind: IfdKind, tag: u16, norm: Norm) -> Selector {
    Selector {
        exiftool,
        kind,
        tag,
        norm,
    }
}

/// The whole selector table. Minimal and exact. The GPS selectors are
/// ExifTool's `Composite:` (signed) forms: measured with ExifTool 13.55 on the
/// `exif-gps-sw-be` fixture, `-n -GPS:GPSLatitude` prints `37.4252083333333`
/// (unsigned, the ref is the separate `GPS:GPSLatitudeRef` tag) while
/// `-n -Composite:GPSLatitude` prints `-37.4252083333333`. Selector names are ExifTool's
/// own spellings (measured by running it on `exif-basic`): where its name for a
/// tag differs from the spec name, the spec name is in the comment.
pub const SELECTORS: &[Selector] = &[
    sel("IFD0:ImageWidth", IfdKind::Ifd0, 256, Norm::Uint),
    sel("IFD0:ImageHeight", IfdKind::Ifd0, 257, Norm::Uint), // spec: ImageLength
    sel("IFD0:Make", IfdKind::Ifd0, 271, Norm::Ascii),
    sel("IFD0:Model", IfdKind::Ifd0, 272, Norm::Ascii),
    sel("IFD0:Orientation", IfdKind::Ifd0, 274, Norm::Uint),
    sel("IFD0:XResolution", IfdKind::Ifd0, 282, Norm::Rational),
    sel("IFD0:Software", IfdKind::Ifd0, 305, Norm::Ascii),
    sel("IFD0:ModifyDate", IfdKind::Ifd0, 306, Norm::Ascii), // spec: DateTime
    sel("IFD0:Artist", IfdKind::Ifd0, 315, Norm::Ascii),
    sel("IFD0:Copyright", IfdKind::Ifd0, 33432, Norm::Ascii),
    sel("ExifIFD:FNumber", IfdKind::Exif, 0x829D, Norm::Rational),
    sel("ExifIFD:ISO", IfdKind::Exif, 0x8827, Norm::Uint), // spec: ISOSpeedRatings
    sel(
        "ExifIFD:DateTimeOriginal",
        IfdKind::Exif,
        0x9003,
        Norm::Ascii,
    ),
    sel(
        "ExifIFD:ExposureCompensation", // spec: ExposureBiasValue
        IfdKind::Exif,
        0x9204,
        Norm::SRational,
    ),
    // SPEC-008: the first selectors that read a signed integer and a float.
    // Measured with ExifTool 13.55 on hand-built files (`exiftool -n -G1 -a -u
    // -U`): a type-8 SSHORT -2 in tag 0x8822 prints `-2`, a type-9 SLONG -5 in
    // 0xA002 prints `-5`, a type-11 FLOAT 0.125 in 0x829A prints `0.125`, a
    // type-12 DOUBLE 4.5 in 0x920A prints `4.5` (the full command/output list
    // is in the SPEC-008 handback).
    sel("ExifIFD:ExposureTime", IfdKind::Exif, 0x829A, Norm::Float),
    sel("ExifIFD:ExposureProgram", IfdKind::Exif, 0x8822, Norm::Sint),
    sel("ExifIFD:FocalLength", IfdKind::Exif, 0x920A, Norm::Float),
    sel("ExifIFD:ExifImageWidth", IfdKind::Exif, 0xA002, Norm::Sint),
    sel(
        "Composite:GPSLatitude",
        IfdKind::Gps,
        2,
        Norm::GpsCoord { ref_tag: 1 },
    ),
    sel(
        "Composite:GPSLongitude",
        IfdKind::Gps,
        4,
        Norm::GpsCoord { ref_tag: 3 },
    ),
];

/// The three selectors the seed sweep compares.
pub const SEED_SELECTORS: &[Selector] = &[
    sel("IFD0:ImageWidth", IfdKind::Ifd0, 256, Norm::Uint),
    sel("IFD0:ImageHeight", IfdKind::Ifd0, 257, Norm::Uint),
    sel("IFD0:Orientation", IfdKind::Ifd0, 274, Norm::Uint),
];

/// The ExifTool selector strings of a table, in order.
pub fn names(selectors: &[Selector]) -> Vec<&'static str> {
    selectors.iter().map(|s| s.exiftool).collect()
}

/// A reading that is deliberately not compared (zero denominator: ExifTool's
/// `inf`/`undef` forms are out of scope for SPEC-005).
pub const SKIPPED: &str = "\u{1}skipped-zero-denominator";

/// Quotient as `f64` text, or `None` for a zero denominator.
fn quotient(num: f64, den: f64) -> Option<f64> {
    if den == 0.0 {
        None
    } else {
        Some(num / den)
    }
}

fn render_f64(v: f64) -> String {
    format!("{v}")
}

/// Our reading of one selector, in ExifTool's `-n` form. `None` when the IFD or
/// tag is absent or its payload cannot be decoded. A zero-denominator rational
/// reads as [`SKIPPED`].
///
/// ExifTool prints a numeric tag whatever numeric type stores it, while the
/// selectors name the type the hand-built TIFFs use (SPEC-008). A real encoder
/// writes `ExposureTime` and `FocalLength` as RATIONAL (the selector is FLOAT) and
/// `ExposureProgram` and `ExifImageWidth` as unsigned (the selector is signed), so
/// the typed reading gives `None` where the value is plainly there (SPEC-062
/// measured, on `sips` + ExifTool files). When the typed reading fails, a FLOAT
/// selector is read as a RATIONAL and a signed one as unsigned. Every format uses
/// this reading: JPEG, PNG, WebP and HEIC.
pub fn read_one(container: &Container<'_>, s: &Selector) -> Option<String> {
    read_one_typed(container, s).or_else(|| {
        let norm = match s.norm {
            Norm::Float => Norm::Rational,
            Norm::Sint => Norm::Uint,
            _ => return None,
        };
        read_one_typed(container, &Selector { norm, ..*s })
    })
}

/// [`read_one`] with the selector's own numeric type only.
fn read_one_typed(container: &Container<'_>, s: &Selector) -> Option<String> {
    let ifd = container
        .ifds()
        .iter()
        .find(|ifd| ifd.kind() == s.kind && ifd.has(s.tag))?;
    let entry = ifd.entry(s.tag)?;
    match s.norm {
        Norm::Ascii => {
            let a = container.ascii(entry).ok()?;
            Some(a.to_string_lossy().into_owned())
        }
        Norm::Uint => {
            let v = container.uints(entry).ok()?;
            join(v.iter().map(|x| x.to_string()))
        }
        Norm::Sint => {
            let v = container.sints(entry).ok()?;
            join(v.iter().map(|x| x.to_string()))
        }
        Norm::Rational => {
            let r = container.urationals(entry).ok()?;
            let first = r.first()?;
            match quotient(f64::from(first.num), f64::from(first.den)) {
                Some(q) => Some(render_f64(q)),
                None => Some(SKIPPED.to_string()),
            }
        }
        Norm::SRational => {
            let r = container.srationals(entry).ok()?;
            let first = r.first()?;
            match quotient(f64::from(first.num), f64::from(first.den)) {
                Some(q) => Some(render_f64(q)),
                None => Some(SKIPPED.to_string()),
            }
        }
        Norm::Float => {
            let v = container.floats(entry).ok()?;
            join(v.iter().map(|x| render_f64(*x)))
        }
        Norm::GpsCoord { ref_tag } => {
            let r = container.urationals(entry).ok()?;
            let ref_entry = ifd.entry(ref_tag)?;
            let ref_text = container.ascii(ref_entry).ok()?;
            let sign = match ref_text.as_bytes().first()? {
                b'N' | b'E' => 1.0,
                b'S' | b'W' => -1.0,
                _ => return None,
            };
            // A coordinate is exactly three values; any other count is
            // undecodable for this selector (None), not a zero denominator.
            let [d, m, sec] = r.as_slice() else {
                return None;
            };
            let part =
                |x: &exif_core::tiff::URational| quotient(f64::from(x.num), f64::from(x.den));
            let (Some(d), Some(m), Some(sec)) = (part(d), part(m), part(sec)) else {
                return Some(SKIPPED.to_string());
            };
            Some(render_f64(sign * (d + m / 60.0 + sec / 3600.0)))
        }
    }
}

fn join(it: impl Iterator<Item = String>) -> Option<String> {
    let parts: Vec<String> = it.collect();
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" "))
    }
}

/// Our reading of every selector, in order.
pub fn read_ours(container: &Container<'_>, selectors: &[Selector]) -> Vec<Option<String>> {
    selectors.iter().map(|s| read_one(container, s)).collect()
}

/// One field where ours and theirs disagree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch {
    pub selector: &'static str,
    pub ours: Option<String>,
    pub theirs: Option<String>,
}

impl std::fmt::Display for Mismatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}: ours={:?} theirs={:?}",
            self.selector, self.ours, self.theirs
        )
    }
}

/// Relative tolerance for `f64` comparisons, absolute near zero (see
/// [`floats_agree`]).
pub const REL_TOL: f64 = 1e-9;
pub const ABS_TOL: f64 = 1e-12;

fn floats_agree(a: f64, b: f64) -> bool {
    let d = (a - b).abs();
    d <= ABS_TOL || d <= REL_TOL * a.abs().max(b.abs())
}

fn texts_agree(norm: Norm, ours: &str, theirs: &str) -> bool {
    match norm {
        // Text and integers compare exactly.
        Norm::Ascii | Norm::Uint | Norm::Sint => ours == theirs,
        // Rational, signed rational, float and GPS compare as f64 with a
        // relative tolerance of 1e-9 (absolute 1e-12 near zero).
        Norm::Rational | Norm::SRational | Norm::Float | Norm::GpsCoord { .. } => {
            match (ours.parse::<f64>(), theirs.parse::<f64>()) {
                (Ok(a), Ok(b)) => floats_agree(a, b),
                _ => false,
            }
        }
    }
}

/// Compare readings field by field. `None` equals `None`; `Some` vs `None` in
/// either direction is a mismatch. A selector whose reading is [`SKIPPED`] is
/// skipped with a printed note.
pub fn diff(
    ours: &[Option<String>],
    theirs: &[Option<String>],
    selectors: &[Selector],
) -> Vec<Mismatch> {
    assert_eq!(ours.len(), selectors.len(), "ours/selectors length");
    assert_eq!(theirs.len(), selectors.len(), "theirs/selectors length");
    let mut out = Vec::new();
    for ((s, o), t) in selectors.iter().zip(ours).zip(theirs) {
        if o.as_deref() == Some(SKIPPED) {
            println!("NOTE {}: zero denominator, not compared", s.exiftool);
            continue;
        }
        let agree = match (o, t) {
            (None, None) => true,
            (Some(a), Some(b)) => texts_agree(s.norm, a, b),
            _ => false,
        };
        if !agree {
            out.push(Mismatch {
                selector: s.exiftool,
                ours: o.clone(),
                theirs: t.clone(),
            });
        }
    }
    out
}

/// A measured disagreement between ExifTool and `exif-core` that has been
/// reported and is tracked in `guidance/questions.yaml`. An entry is only
/// allowed with all of these fields filled from a real measurement; it is
/// never a way to loosen a comparison.
#[derive(Debug)]
pub struct Divergence {
    /// Fixture or seed name.
    pub fixture: &'static str,
    /// The selector that disagrees, or `"*"` when ExifTool produces no output
    /// at all for the input (then neither the recorder nor the live sweep runs
    /// it, see [`not_run_divergence`]).
    pub selector: &'static str,
    pub command: &'static str,
    pub exiftool_version: &'static str,
    pub measured_stdout: &'static str,
    /// Which side is right per the format spec, in one sentence.
    pub right_side: &'static str,
    pub question_id: &'static str,
}

/// The command line of a hand-built PNG fixture's ExifTool run (SPEC-031), `<file>`
/// standing for the temporary file; the PNG divergences below were measured with it.
const PNG_COMMAND: &str = "exiftool -T -n -s3 -IFD0:ImageWidth -IFD0:ImageHeight -IFD0:Make \
     -IFD0:Model -IFD0:Orientation -IFD0:XResolution -IFD0:Software -IFD0:ModifyDate -IFD0:Artist \
     -IFD0:Copyright -ExifIFD:FNumber -ExifIFD:ISO -ExifIFD:DateTimeOriginal \
     -ExifIFD:ExposureCompensation -ExifIFD:ExposureTime -ExifIFD:ExposureProgram \
     -ExifIFD:FocalLength -ExifIFD:ExifImageWidth -Composite:GPSLatitude -Composite:GPSLongitude \
     -XMP-xmp:CreatorTool -PNG:ProfileName -ICC-header:ProfileFileSignature <file>";

/// The command line of a hand-built WebP fixture's ExifTool run (SPEC-034);
/// the WebP divergences below were measured with it.
const WEBP_COMMAND: &str = "exiftool -T -n -s3 -IFD0:ImageWidth -IFD0:ImageHeight -IFD0:Make \
     -IFD0:Model -IFD0:Orientation -IFD0:XResolution -IFD0:Software -IFD0:ModifyDate -IFD0:Artist \
     -IFD0:Copyright -ExifIFD:FNumber -ExifIFD:ISO -ExifIFD:DateTimeOriginal \
     -ExifIFD:ExposureCompensation -ExifIFD:ExposureTime -ExifIFD:ExposureProgram \
     -ExifIFD:FocalLength -ExifIFD:ExifImageWidth -Composite:GPSLatitude -Composite:GPSLongitude \
     -XMP-xmp:CreatorTool -ICC-header:ProfileFileSignature <file>";

/// Divergences measured so far (SPEC-005, ExifTool 13.55, macOS).
pub const KNOWN_DIVERGENCES: &[Divergence] = &[
    Divergence {
        fixture: "two-hop-cycle",
        selector: "*",
        command: "exiftool -T -n -s3 -IFD0:ImageWidth -IFD0:ImageHeight -IFD0:Orientation \
              fuzz/seeds/tiff_ifd/two-hop-cycle",
        exiftool_version: "13.55",
        measured_stdout: "empty stdout; the process grew to about 8.9 GB resident within 5 s, \
                      was killed by SIGKILL (exit status 137) after 53.4 s, and wrote \
                      'Deep recursion on subroutine ProcessDirectory' and \
                      'Deep recursion on subroutine ProcessExif' to stderr. exif-core reads \
                      IFD0:ImageWidth = 1, records a CyclicIfd issue at offset 8, and returns.",
        right_side:
            "exif-core: the TIFF Supplement / Tech Note 1 define SubIFDs as a list of IFDs \
                 hanging off IFD0, so one pointing back at IFD0 is malformed input that a \
                 reader must survive, which exif-core does by reporting the cycle and keeping what \
                 it read.",
        question_id: "exiftool-two-hop-cycle-does-not-return",
    },
    // ── SPEC-011: JPEG (ExifTool 13.55, macOS). Each command line is the one the
    // recorder runs: the 20 Exif selectors, then the two region selectors for a
    // hand-built fixture, the 20 for a fuzz seed. ─────────────────────────────────
    Divergence {
        fixture: "jpeg-exif-after-scan",
        selector: EXIF_ANY,
        command: "exiftool -T -n -s3 <the 22 selectors of oracle::jpeg_names()> \
              jpeg-exif-after-scan (SOI, SOS header, 2 scan bytes, APP1 Exif\\0\\0 + \
              exif-basic-le, EOI)",
        exiftool_version: "13.55",
        measured_stdout: "all 22 fields are '-' and nothing is written to stderr. exif-core reads \
                      the Exif block (Segment::after_scan() is true for it): IFD0:Make = \
                      DiamondCam and the rest of exif-basic-le.",
        right_side:
            "exif-core, for an upload audit and sanitiser: metadata that sits after the scan \
                 is still metadata another reader can pick up, and reading more than the \
                 reference is the safe direction; callers that care ask Segment::after_scan().",
        question_id: "exiftool-ignores-exif-after-scan",
    },
    Divergence {
        fixture: "jpeg-seed-exif-after-scan",
        selector: EXIF_ANY,
        command: "exiftool -T -n -s3 <the 20 Exif selectors of oracle::SELECTORS> \
              fuzz/seeds/jpeg_segments/exif-after-scan",
        exiftool_version: "13.55",
        measured_stdout: "all 20 fields are '-' and nothing is written to stderr. exif-core reads \
                      the Exif block after the scan: IFD0:Make = DiamondCam.",
        right_side: "exif-core, as for jpeg-exif-after-scan (the same finding on the fuzz seed).",
        question_id: "exiftool-ignores-exif-after-scan",
    },
    Divergence {
        fixture: "jpeg-exif-last-segment-at-eof",
        selector: EXIF_ANY,
        command: "exiftool -T -n -s3 <the 22 selectors of oracle::jpeg_names()> \
              jpeg-exif-last-segment-at-eof (SOI, APP1 Exif\\0\\0 + exif-basic-le, and the \
              file ends exactly at the end of that segment)",
        exiftool_version: "13.55",
        measured_stdout: "all 22 fields are '-'; stderr is 'Warning: JPEG format error - <file>'. \
                      exif-core reads the Exif block and records MissingSos and MissingEoi \
                      at the JPEG layer.",
        right_side:
            "exif-core: the segment is complete (its declared length fits), so the Exif is \
                 readable; reporting the missing SOS and EOI is the right place for the damage. \
                 Reading more than the reference is the safe direction for an audit.",
        question_id: "exiftool-drops-exif-when-last-segment-ends-at-eof",
    },
    Divergence {
        fixture: "jpeg-seventeen-exif-last-differs",
        selector: "IFD0:Make",
        command: "exiftool -T -n -s3 <the 22 selectors of oracle::jpeg_names()> \
              jpeg-seventeen-exif-last-differs (seventeen Exif APP1s; the first sixteen say \
              Make = SameFirst16, the seventeenth says LastOnly17)",
        exiftool_version: "13.55",
        measured_stdout: "IFD0:Make = LastOnly17 and every other field '-': ExifTool reads all \
                      seventeen segments and the last one wins. exif-core parses at most \
                      MAX_EXIF_BLOCKS = 16 blocks, so the harness's last-block model reads \
                      IFD0:Make = SameFirst16.",
        right_side: "neither is wrong per the format (the Exif standard allows one Exif APP1); \
                 exif-core's cap is the documented bounded-work choice (DEC-006) and the 17th \
                 segment still costs an ExtraExif issue.",
        question_id: "exiftool-reads-17th-exif-block",
    },
    Divergence {
        fixture: "jpeg-exif-before-and-after-scan",
        selector: "IFD0:Make",
        command: "exiftool -T -n -s3 <the 22 selectors of oracle::jpeg_names()> \
              jpeg-exif-before-and-after-scan (SOI, Exif A: Make AlphaCam + Model OnlyInA, SOS \
              header, 2 scan bytes, Exif B: Make BravoCam, EOI)",
        exiftool_version: "13.55",
        measured_stdout: "IFD0:Make = AlphaCam, IFD0:Model = OnlyInA, every other field '-', no \
                      stderr: the block after the scan is ignored. The harness model reads \
                      blocks after the scan too (the library does), so the later block B wins: \
                      IFD0:Make = BravoCam, IFD0:Model = OnlyInA.",
        right_side:
            "exif-core for an audit (a block after the scan is metadata another reader can \
                 pick up); the divergence is the same finding as exiftool-ignores-exif-after-scan \
                 seen on a value both sides read.",
        question_id: "exiftool-ignores-exif-after-scan",
    },
    Divergence {
        fixture: "jpeg-gps-split-across-two-blocks",
        selector: "Composite:GPSLatitude",
        command: "exiftool -T -n -s3 <the 22 selectors of oracle::jpeg_names()> \
              jpeg-gps-split-across-two-blocks (Exif A: GPS IFD with GPSLatitudeRef N and \
              GPSLatitude 37/1 30/1 0/1; Exif B: GPS IFD with only GPSLatitudeRef S)",
        exiftool_version: "13.55",
        measured_stdout:
            "Composite:GPSLatitude = -37.5 (ExifTool combines A's latitude with B's ref \
                      S; it also reports GPS:GPSLatitudeRef = S). The harness model computes the \
                      composite inside ONE block, the latest block that can: A alone, N, so it \
                      reads 37.5.",
        right_side: "neither: a documented limit of the harness model (it merges tags per block, \
                 ExifTool merges them across blocks before deriving the composite); the library \
                 reads each block on its own by design.",
        question_id: "exiftool-composite-gps-across-exif-blocks",
    },
    // ── SPEC-019 / DEC-012 section 1: every `Photoshop 3.0` APP13 segment is an
    // `Iptc` region. ───────────────────────────────────────────────────────────
    Divergence {
        fixture: "jpeg-iptc-without-0404",
        selector: "IPTC:ObjectName",
        command: "exiftool -T -n -s3 <the 22 selectors of oracle::jpeg_names()> \
              jpeg-iptc-without-0404 (one Photoshop 3.0 APP13 segment holding a single \
              0x0405 resource, no 0x0404)",
        exiftool_version: "13.55",
        measured_stdout: "all 22 fields are '-' (ExifTool prints no IPTC group for it); \
                      exif-core now locates the segment as an Iptc region, so the region \
                      presence selector reads 'present'.",
        right_side: "exif-core, by DEC-012: a Photoshop block is a block the writer must handle \
                 whatever it holds (SPIKE-001 found one split across two segments), so every \
                 Photoshop segment is a region; this is a presence difference, not a decode.",
        question_id: "iptc-photoshop-resources-across-app13-segments",
    },
    Divergence {
        fixture: "png-raw-exif-text",
        selector: EXIF_UNREAD,
        command: PNG_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool decodes the ImageMagick raw profile (hex text, zlib first for zTXt and compressed iTXt) and prints all 14 Exif values of the TIFF inside it: 4000 3000 DiamondCam 'Model One' 6 72 'oracle-fixtures 1.0' 2024:05:06 07:08:09 'A. Photographer' '(c) nobody' 2.8 400 2024:05:06 07:08:08 -0.3333333333; exif-core locates a RawProfile region and reads no Exif value (every Exif selector is '-' on our side).",
        right_side: "neither is wrong: the profile is a de-facto ImageMagick convention, not the PNG specification (which has eXIf); ExifTool reads more, exif-core stays no-inflate and no-hex-decode by DEC-018 and only locates the chunk.",
        question_id: "png-raw-profile-not-decoded",
    },
    Divergence {
        fixture: "png-raw-exif-ztxt",
        selector: EXIF_UNREAD,
        command: PNG_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool decodes the ImageMagick raw profile (hex text, zlib first for zTXt and compressed iTXt) and prints all 14 Exif values of the TIFF inside it: 4000 3000 DiamondCam 'Model One' 6 72 'oracle-fixtures 1.0' 2024:05:06 07:08:09 'A. Photographer' '(c) nobody' 2.8 400 2024:05:06 07:08:08 -0.3333333333; exif-core locates a RawProfile region and reads no Exif value (every Exif selector is '-' on our side).",
        right_side: "neither is wrong: the profile is a de-facto ImageMagick convention, not the PNG specification (which has eXIf); ExifTool reads more, exif-core stays no-inflate and no-hex-decode by DEC-018 and only locates the chunk.",
        question_id: "png-raw-profile-not-decoded",
    },
    Divergence {
        fixture: "png-raw-exif-itxt",
        selector: EXIF_UNREAD,
        command: PNG_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool decodes the ImageMagick raw profile (hex text, zlib first for zTXt and compressed iTXt) and prints all 14 Exif values of the TIFF inside it: 4000 3000 DiamondCam 'Model One' 6 72 'oracle-fixtures 1.0' 2024:05:06 07:08:09 'A. Photographer' '(c) nobody' 2.8 400 2024:05:06 07:08:08 -0.3333333333; exif-core locates a RawProfile region and reads no Exif value (every Exif selector is '-' on our side).",
        right_side: "neither is wrong: the profile is a de-facto ImageMagick convention, not the PNG specification (which has eXIf); ExifTool reads more, exif-core stays no-inflate and no-hex-decode by DEC-018 and only locates the chunk.",
        question_id: "png-raw-profile-not-decoded",
    },
    Divergence {
        fixture: "png-raw-xmp-text",
        selector: "XMP-xmp:CreatorTool",
        command: PNG_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool decodes the raw profile and prints XMP-xmp:CreatorTool = DiamondTool; exif-core locates a RawProfile region and no readable XMP, so its presence reads absent.",
        right_side: "neither is wrong: the profile is a de-facto ImageMagick convention, not the PNG specification (which has eXIf); ExifTool reads more, exif-core stays no-inflate and no-hex-decode by DEC-018 and only locates the chunk.",
        question_id: "png-raw-profile-not-decoded",
    },
    Divergence {
        fixture: "png-raw-xmp-ztxt",
        selector: "XMP-xmp:CreatorTool",
        command: PNG_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool decodes the raw profile and prints XMP-xmp:CreatorTool = DiamondTool; exif-core locates a RawProfile region and no readable XMP, so its presence reads absent.",
        right_side: "neither is wrong: the profile is a de-facto ImageMagick convention, not the PNG specification (which has eXIf); ExifTool reads more, exif-core stays no-inflate and no-hex-decode by DEC-018 and only locates the chunk.",
        question_id: "png-raw-profile-not-decoded",
    },
    Divergence {
        fixture: "png-raw-xmp-itxt",
        selector: "XMP-xmp:CreatorTool",
        command: PNG_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool decodes the raw profile and prints XMP-xmp:CreatorTool = DiamondTool; exif-core locates a RawProfile region and no readable XMP, so its presence reads absent.",
        right_side: "neither is wrong: the profile is a de-facto ImageMagick convention, not the PNG specification (which has eXIf); ExifTool reads more, exif-core stays no-inflate and no-hex-decode by DEC-018 and only locates the chunk.",
        question_id: "png-raw-profile-not-decoded",
    },
    Divergence {
        fixture: "png-exif-and-raw-exif",
        selector: "IFD0:Make",
        command: PNG_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool reads both the eXIf chunk (Make AlphaCam, Model OnlyInA) and the raw-profile Exif (Make RawCam) and prints the later: Make = RawCam, Model = OnlyInA; exif-core reads the eXIf only: Make = AlphaCam, Model = OnlyInA.",
        right_side: "exif-core for the specification (eXIf is the one defined Exif chunk, DEC-006/DEC-018 first block is primary); the raw profile is a convention, and the merge rule between the two is ExifTool's choice. Consequence: ExifTool merges both chunks and the later (raw) value wins, so an audit or strip that trusts the eXIf chunk alone can miss values a reader shows, including tags that exist only in the raw profile (such as GPS).",
        question_id: "png-raw-profile-not-decoded",
    },
    Divergence {
        fixture: "png-xmp-itxt-compressed",
        selector: "XMP-xmp:CreatorTool",
        command: PNG_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool inflates the zlib stream (a stored-deflate stream written by the harness) and prints XMP-xmp:CreatorTool = DiamondTool; exif-core locates an Xmp region with compressed = true and does not inflate, so its readable-XMP presence reads absent. The chunk IS located (asserted by xmp_keyword_rules_agree).",
        right_side: "neither is wrong: the PNG specification allows compressed XMP (iTXt flag 1, zTXt); ExifTool reads more, exif-core stays no-inflate by DEC-018 and locates the chunk without reading its content.",
        question_id: "png-compressed-xmp-not-inflated",
    },
    Divergence {
        fixture: "png-iccp-bad-header",
        selector: "ICC-header:ProfileFileSignature",
        command: PNG_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool prints PNG:ProfileName = diamond but no ICC-header tags: the inflated profile (20 zero bytes) is not an ICC header; exif-core locates an Icc region without inflating or validating it, so its selector reads present.",
        right_side: "neither is wrong; exif-core stays no-inflate by DEC-018 and an Icc region means an iCCP chunk with a name and a method byte, not a valid profile.",
        question_id: "png-iccp-profile-not-validated",
    },
    Divergence {
        fixture: "png-xmp-ztxt",
        selector: "XMP-xmp:CreatorTool",
        command: PNG_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool inflates the zlib stream (a stored-deflate stream written by the harness) and prints XMP-xmp:CreatorTool = DiamondTool; exif-core locates an Xmp region with compressed = true and does not inflate, so its readable-XMP presence reads absent. The chunk IS located (asserted by xmp_keyword_rules_agree).",
        right_side: "neither is wrong: the PNG specification allows compressed XMP (iTXt flag 1, zTXt); ExifTool reads more, exif-core stays no-inflate by DEC-018 and locates the chunk without reading its content.",
        question_id: "png-compressed-xmp-not-inflated",
    },
    Divergence {
        fixture: "webp-exif-16-then-gps",
        selector: "Composite:GPSLatitude",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool reads the 17th EXIF chunk (the first 16 are the same TIFF with no GPS, the 17th holds GPS only) and prints the GPS value; exif-core keeps at most 16 EXIF blocks (MAX_WEBP_EXIF_BLOCKS), drops the 17th, and reads no GPS.",
        right_side: "neither: the cap is a bounded-work policy of ours (DEC-019), not a format rule. The audit must report blocks past the cap, because 16 decoy blocks can hide GPS.",
        question_id: "webp-exif-block-cap",
    },
    Divergence {
        fixture: "webp-exif-16-then-gps",
        selector: "Composite:GPSLongitude",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool reads the 17th EXIF chunk (the first 16 are the same TIFF with no GPS, the 17th holds GPS only) and prints the GPS value; exif-core keeps at most 16 EXIF blocks (MAX_WEBP_EXIF_BLOCKS), drops the 17th, and reads no GPS.",
        right_side: "neither: the cap is a bounded-work policy of ours (DEC-019), not a format rule. The audit must report blocks past the cap, because 16 decoy blocks can hide GPS.",
        question_id: "webp-exif-block-cap",
    },
    Divergence {
        fixture: "webp-null-chunk-before-exif",
        selector: "IFD0:Make",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool warns Encountered empty null chunk. Processing aborted at an 8-byte all-zero chunk before the EXIF chunk and prints no Make or Model; exif-core treats the null chunk as an unknown empty chunk, walks on and reads the EXIF.",
        right_side: "neither is wrong: ExifTool stops at a null chunk, exif-core reads on (the over-read is the safe side for an audit, DEC-019 unchanged); the null chunk is recorded in the warning table.",
        question_id: "webp-null-chunk-not-a-stop",
    },
    Divergence {
        fixture: "webp-null-chunk-before-exif",
        selector: "IFD0:Model",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool warns Encountered empty null chunk. Processing aborted at an 8-byte all-zero chunk before the EXIF chunk and prints no Make or Model; exif-core treats the null chunk as an unknown empty chunk, walks on and reads the EXIF.",
        right_side: "neither is wrong: ExifTool stops at a null chunk, exif-core reads on (the over-read is the safe side for an audit, DEC-019 unchanged); the null chunk is recorded in the warning table.",
        question_id: "webp-null-chunk-not-a-stop",
    },
    Divergence {
        fixture: "webp-exif-make-short-later",
        selector: "IFD0:Make",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool prints 7 for IFD0:Make when the later EXIF block stores Make as a SHORT (type 3) 7 and the earlier block holds the ASCII AlphaCam; the harness model cannot read a SHORT as text, skips that block and reads AlphaCam.",
        right_side: "ExifTool: the later block's tag wins whatever its type. The library exposes the typed entry; only the harness text selector cannot render it (webp-exif-nonascii-make).",
        question_id: "webp-exif-nonascii-make",
    },
    Divergence {
        fixture: "webp-icc-garbage",
        selector: "ICC-header:ProfileFileSignature",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool prints no ICC-header:ProfileFileSignature (warnings such as Bad length ICC_Profile or Bad ICC_Profile table); exif-core locates a non-empty Icc region without validating it, so its selector reads present.",
        right_side: "neither is wrong: ExifTool validates the profile, exif-core only locates the ICCP chunk (DEC-019) and the audit must say located, not valid.",
        question_id: "webp-iccp-profile-not-validated",
    },
    Divergence {
        fixture: "webp-icc-stub-132",
        selector: "ICC-header:ProfileFileSignature",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool prints no ICC-header:ProfileFileSignature (warnings such as Bad length ICC_Profile or Bad ICC_Profile table); exif-core locates a non-empty Icc region without validating it, so its selector reads present.",
        right_side: "neither is wrong: ExifTool validates the profile, exif-core only locates the ICCP chunk (DEC-019) and the audit must say located, not valid.",
        question_id: "webp-iccp-profile-not-validated",
    },
    Divergence {
        fixture: "webp-icc-header-only",
        selector: "ICC-header:ProfileFileSignature",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool prints no ICC-header:ProfileFileSignature (warnings such as Bad length ICC_Profile or Bad ICC_Profile table); exif-core locates a non-empty Icc region without validating it, so its selector reads present.",
        right_side: "neither is wrong: ExifTool validates the profile, exif-core only locates the ICCP chunk (DEC-019) and the audit must say located, not valid.",
        question_id: "webp-iccp-profile-not-validated",
    },
    Divergence {
        fixture: "webp-icc-zero-tags",
        selector: "ICC-header:ProfileFileSignature",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool prints no ICC-header:ProfileFileSignature (warnings such as Bad length ICC_Profile or Bad ICC_Profile table); exif-core locates a non-empty Icc region without validating it, so its selector reads present.",
        right_side: "neither is wrong: ExifTool validates the profile, exif-core only locates the ICCP chunk (DEC-019) and the audit must say located, not valid.",
        question_id: "webp-iccp-profile-not-validated",
    },
    Divergence {
        fixture: "webp-xmp-garbage",
        selector: "XMP-xmp:CreatorTool",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool prints no XMP-xmp:CreatorTool and warns [minor] Empty XMP (the bytes are not an XMP packet); exif-core locates a non-empty Xmp region without parsing it, so its selector reads present.",
        right_side: "neither is wrong: ExifTool parses the packet, exif-core only locates the XMP chunk and never decodes its content (DEC-019).",
        question_id: "webp-xmp-content-not-parsed",
    },
    Divergence {
        fixture: "webp-xmp-nul-id-1-bytes",
        selector: "XMP-xmp:CreatorTool",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool prints no XMP-xmp:CreatorTool and warns [minor] Empty XMP (the bytes are not an XMP packet); exif-core locates a non-empty Xmp region without parsing it, so its selector reads present.",
        right_side: "neither is wrong: ExifTool parses the packet, exif-core only locates the XMP chunk and never decodes its content (DEC-019).",
        question_id: "webp-xmp-content-not-parsed",
    },
    Divergence {
        fixture: "webp-xmp-nul-id-2-bytes",
        selector: "XMP-xmp:CreatorTool",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool prints no XMP-xmp:CreatorTool and warns [minor] Empty XMP (the bytes are not an XMP packet); exif-core locates a non-empty Xmp region without parsing it, so its selector reads present.",
        right_side: "neither is wrong: ExifTool parses the packet, exif-core only locates the XMP chunk and never decodes its content (DEC-019).",
        question_id: "webp-xmp-content-not-parsed",
    },
    Divergence {
        fixture: "webp-xmp-nul-id-3-bytes",
        selector: "XMP-xmp:CreatorTool",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool prints no XMP-xmp:CreatorTool and warns [minor] Empty XMP (the bytes are not an XMP packet); exif-core locates a non-empty Xmp region without parsing it, so its selector reads present.",
        right_side: "neither is wrong: ExifTool parses the packet, exif-core only locates the XMP chunk and never decodes its content (DEC-019).",
        question_id: "webp-xmp-content-not-parsed",
    },
    Divergence {
        fixture: "webp-xmp-nul-id-4-bytes",
        selector: "XMP-xmp:CreatorTool",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool prints no XMP-xmp:CreatorTool and warns [minor] Empty XMP (the bytes are not an XMP packet); exif-core locates a non-empty Xmp region without parsing it, so its selector reads present.",
        right_side: "neither is wrong: ExifTool parses the packet, exif-core only locates the XMP chunk and never decodes its content (DEC-019).",
        question_id: "webp-xmp-content-not-parsed",
    },
    Divergence {
        fixture: "webp-xmp-nul-id-5-bytes",
        selector: "XMP-xmp:CreatorTool",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool prints no XMP-xmp:CreatorTool and warns [minor] Empty XMP (the bytes are not an XMP packet); exif-core locates a non-empty Xmp region without parsing it, so its selector reads present.",
        right_side: "neither is wrong: ExifTool parses the packet, exif-core only locates the XMP chunk and never decodes its content (DEC-019).",
        question_id: "webp-xmp-content-not-parsed",
    },
    Divergence {
        fixture: "webp-xmp-nul-id-6-bytes",
        selector: "XMP-xmp:CreatorTool",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool prints no XMP-xmp:CreatorTool and warns [minor] Empty XMP (the bytes are not an XMP packet); exif-core locates a non-empty Xmp region without parsing it, so its selector reads present.",
        right_side: "neither is wrong: ExifTool parses the packet, exif-core only locates the XMP chunk and never decodes its content (DEC-019).",
        question_id: "webp-xmp-content-not-parsed",
    },
    Divergence {
        fixture: "webp-xmp-nul-id-7-bytes",
        selector: "XMP-xmp:CreatorTool",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool prints no XMP-xmp:CreatorTool and warns [minor] Empty XMP (the bytes are not an XMP packet); exif-core locates a non-empty Xmp region without parsing it, so its selector reads present.",
        right_side: "neither is wrong: ExifTool parses the packet, exif-core only locates the XMP chunk and never decodes its content (DEC-019).",
        question_id: "webp-xmp-content-not-parsed",
    },
    Divergence {
        fixture: "webp-header-wave",
        selector: "IFD0:Make",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool reads the EXIF chunk of this RIFF file as another format and prints IFD0:Make; exif-core returns an error (not a WebP), so every selector reads none.",
        right_side: "exif-core is right for a WebP reader: the form type or the RIFF magic is not WEBP; ExifTool dispatches on the extension and reads the file as WAV, AVI or TIFF-like data (RIFX). Recorded, not silenced.",
        question_id: "webp-riff-other-forms-read-by-exiftool",
    },
    Divergence {
        fixture: "webp-header-rifx",
        selector: "IFD0:Make",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool reads the EXIF chunk of this RIFF file as another format and prints IFD0:Make; exif-core returns an error (not a WebP), so every selector reads none.",
        right_side: "exif-core is right for a WebP reader: the form type or the RIFF magic is not WEBP; ExifTool dispatches on the extension and reads the file as WAV, AVI or TIFF-like data (RIFX). Recorded, not silenced.",
        question_id: "webp-riff-other-forms-read-by-exiftool",
    },
    Divergence {
        fixture: "webp-header-avi",
        selector: "IFD0:Make",
        command: WEBP_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: "ExifTool reads the EXIF chunk of this RIFF file as another format and prints IFD0:Make; exif-core returns an error (not a WebP), so every selector reads none.",
        right_side: "exif-core is right for a WebP reader: the form type or the RIFF magic is not WEBP; ExifTool dispatches on the extension and reads the file as WAV, AVI or TIFF-like data (RIFX). Recorded, not silenced.",
        question_id: "webp-riff-other-forms-read-by-exiftool",
    },
    Divergence {
        fixture: "heic-icc-junk",
        selector: "ICC-header:ProfileFileSignature",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_ICC_MEASURED,
        right_side: HEIC_ICC_RIGHT,
        question_id: "heic-icc-profile-not-validated",
    },
    Divergence {
        fixture: "heic-icc-stub-132",
        selector: "ICC-header:ProfileFileSignature",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_ICC_MEASURED,
        right_side: HEIC_ICC_RIGHT,
        question_id: "heic-icc-profile-not-validated",
    },
    Divergence {
        fixture: "heic-icc-header-only",
        selector: "ICC-header:ProfileFileSignature",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_ICC_MEASURED,
        right_side: HEIC_ICC_RIGHT,
        question_id: "heic-icc-profile-not-validated",
    },
    Divergence {
        fixture: "heic-xmp-garbage",
        selector: "XMP-xmp:CreatorTool",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_XMP_MEASURED,
        right_side: HEIC_XMP_RIGHT,
        question_id: "heic-xmp-content-not-parsed",
    },
    Divergence {
        fixture: "heic-xmp-cut-to-40",
        selector: "XMP-xmp:CreatorTool",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_XMP_MEASURED,
        right_side: HEIC_XMP_RIGHT,
        question_id: "heic-xmp-content-not-parsed",
    },
    Divergence {
        fixture: "heic-file-sips-exif-xmp",
        selector: "XMP-xmp:CreatorTool",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_XMP_MEASURED,
        right_side: HEIC_XMP_RIGHT,
        question_id: "heic-xmp-content-not-parsed",
    },
    Divergence {
        fixture: "heic-dup-infe-exif-then-mime",
        selector: "XMP-xmp:CreatorTool",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_XMP_MEASURED,
        right_side: HEIC_XMP_RIGHT,
        question_id: "heic-xmp-content-not-parsed",
    },
    Divergence {
        fixture: "heic-dup-infe-mime-then-exif",
        selector: "XMP-xmp:CreatorTool",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_XMP_MEASURED,
        right_side: HEIC_XMP_RIGHT,
        question_id: "heic-xmp-content-not-parsed",
    },
    Divergence {
        fixture: "heic-dup-infe-exif-then-mime",
        selector: EXIF_ANY,
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_MORE_MEASURED,
        right_side: HEIC_MORE_RIGHT,
        question_id: "heic-dec026-reads-more",
    },
    Divergence {
        fixture: "heic-dup-infe-mime-then-exif",
        selector: EXIF_ANY,
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_MORE_MEASURED,
        right_side: HEIC_MORE_RIGHT,
        question_id: "heic-dec026-reads-more",
    },
    Divergence {
        fixture: "heic-exif-zero-extent-first",
        selector: EXIF_ANY,
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_MORE_MEASURED,
        right_side: HEIC_MORE_RIGHT,
        question_id: "heic-dec026-reads-more",
    },
    Divergence {
        fixture: "heic-exif-zero-extent-between",
        selector: EXIF_ANY,
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_MORE_MEASURED,
        right_side: HEIC_MORE_RIGHT,
        question_id: "heic-dec026-reads-more",
    },
    Divergence {
        fixture: "heic-exif-first-extent-past-eof",
        selector: EXIF_ANY,
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_MORE_MEASURED,
        right_side: HEIC_MORE_RIGHT,
        question_id: "heic-dec026-reads-more",
    },
    Divergence {
        fixture: "heic-exif-extent-twice",
        selector: EXIF_UNREAD,
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_LESS_MEASURED,
        right_side: HEIC_LESS_RIGHT,
        question_id: "heic-dec026-reads-less-counted",
    },
    Divergence {
        fixture: "heic-exif-17-items-gps-last",
        selector: "Composite:GPSLatitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_LESS_MEASURED,
        right_side: HEIC_LESS_RIGHT,
        question_id: "heic-dec026-reads-less-counted",
    },
    Divergence {
        fixture: "heic-exif-17-items-gps-last",
        selector: "Composite:GPSLongitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_LESS_MEASURED,
        right_side: HEIC_LESS_RIGHT,
        question_id: "heic-dec026-reads-less-counted",
    },
    Divergence {
        fixture: "heic-ifd0-without-next-pointer",
        selector: "IFD0:Make",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_GAP_MEASURED,
        right_side: HEIC_GAP_RIGHT,
        question_id: "heic-tiff-ifd-without-next-pointer",
    },
    Divergence {
        fixture: "heic-ifd0-without-next-pointer",
        selector: "IFD0:Model",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_GAP_MEASURED,
        right_side: HEIC_GAP_RIGHT,
        question_id: "heic-tiff-ifd-without-next-pointer",
    },
    Divergence {
        fixture: "heic-ifd0-without-next-pointer",
        selector: "IFD0:Orientation",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_GAP_MEASURED,
        right_side: HEIC_GAP_RIGHT,
        question_id: "heic-tiff-ifd-without-next-pointer",
    },
    Divergence {
        fixture: "heic-uuid-xmp",
        selector: "XMP-xmp:CreatorTool",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_OUTSIDE_MEASURED,
        right_side: HEIC_OUTSIDE_RIGHT,
        question_id: "heic-xmp-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-xmp",
        selector: "XMP-xmp:CreatorTool",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_OUTSIDE_MEASURED,
        right_side: HEIC_OUTSIDE_RIGHT,
        question_id: "heic-xmp-outside-items",
    },
    Divergence {
        fixture: "heic-moov-trak-udta-xmp",
        selector: "XMP-xmp:CreatorTool",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_OUTSIDE_MEASURED,
        right_side: HEIC_OUTSIDE_RIGHT,
        question_id: "heic-xmp-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-gps-coordinates",
        selector: "Composite:GPSLatitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_GPS_MEASURED,
        right_side: HEIC_QT_GPS_RIGHT,
        question_id: "heic-quicktime-gps-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-gps-coordinates",
        selector: "Composite:GPSLongitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_GPS_MEASURED,
        right_side: HEIC_QT_GPS_RIGHT,
        question_id: "heic-quicktime-gps-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-meta-ilst-gps-coordinates",
        selector: "Composite:GPSLatitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_GPS_MEASURED,
        right_side: HEIC_QT_GPS_RIGHT,
        question_id: "heic-quicktime-gps-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-meta-ilst-gps-coordinates",
        selector: "Composite:GPSLongitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_GPS_MEASURED,
        right_side: HEIC_QT_GPS_RIGHT,
        question_id: "heic-quicktime-gps-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "IFD0:ImageWidth",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "IFD0:ImageHeight",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "IFD0:Make",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "IFD0:Model",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "IFD0:Orientation",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "IFD0:XResolution",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "IFD0:Software",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "IFD0:ModifyDate",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "IFD0:Artist",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "IFD0:Copyright",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "ExifIFD:FNumber",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "ExifIFD:ISO",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "ExifIFD:DateTimeOriginal",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "ExifIFD:ExposureCompensation",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "ExifIFD:ExposureTime",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "ExifIFD:ExposureProgram",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "ExifIFD:FocalLength",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "ExifIFD:ExifImageWidth",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "Composite:GPSLatitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1",
        selector: "Composite:GPSLongitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "IFD0:ImageWidth",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "IFD0:ImageHeight",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "IFD0:Make",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "IFD0:Model",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "IFD0:Orientation",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "IFD0:XResolution",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "IFD0:Software",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "IFD0:ModifyDate",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "IFD0:Artist",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "IFD0:Copyright",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "ExifIFD:FNumber",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "ExifIFD:ISO",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "ExifIFD:DateTimeOriginal",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "ExifIFD:ExposureCompensation",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "ExifIFD:ExposureTime",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "ExifIFD:ExposureProgram",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "ExifIFD:FocalLength",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "ExifIFD:ExifImageWidth",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "Composite:GPSLatitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-rmkn",
        selector: "Composite:GPSLongitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_MEASURED,
        right_side: HEIC_QT_EXIF_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "IFD0:Make",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "IFD0:Model",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "IFD0:Software",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "IFD0:ModifyDate",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "IFD0:Artist",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "IFD0:Copyright",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "ExifIFD:FNumber",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "ExifIFD:ISO",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "ExifIFD:DateTimeOriginal",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "ExifIFD:ExposureCompensation",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "ExifIFD:ExposureTime",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "ExifIFD:ExposureProgram",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "ExifIFD:FocalLength",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "ExifIFD:ExifImageWidth",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "Composite:GPSLatitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-moov-uuid-canon-cmt1-beside-exif-item",
        selector: "Composite:GPSLongitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_EXIF_BESIDE_MEASURED,
        right_side: HEIC_QT_EXIF_BESIDE_RIGHT,
        question_id: "heic-quicktime-exif-outside-items",
    },
    Divergence {
        fixture: "heic-meta-keys-location-iso6709",
        selector: "Composite:GPSLatitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_GPS_MEASURED,
        right_side: HEIC_QT_GPS_RIGHT,
        question_id: "heic-quicktime-gps-outside-items",
    },
    Divergence {
        fixture: "heic-meta-keys-location-iso6709",
        selector: "Composite:GPSLongitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_GPS_MEASURED,
        right_side: HEIC_QT_GPS_RIGHT,
        question_id: "heic-quicktime-gps-outside-items",
    },
    Divergence {
        fixture: "heic-moov-meta-ilst-xyz",
        selector: "Composite:GPSLatitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_GPS_MEASURED,
        right_side: HEIC_QT_GPS_RIGHT,
        question_id: "heic-quicktime-gps-outside-items",
    },
    Divergence {
        fixture: "heic-moov-meta-ilst-xyz",
        selector: "Composite:GPSLongitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_GPS_MEASURED,
        right_side: HEIC_QT_GPS_RIGHT,
        question_id: "heic-quicktime-gps-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-loci",
        selector: "Composite:GPSLatitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_GPS_MEASURED,
        right_side: HEIC_QT_GPS_RIGHT,
        question_id: "heic-quicktime-gps-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-loci",
        selector: "Composite:GPSLongitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_GPS_MEASURED,
        right_side: HEIC_QT_GPS_RIGHT,
        question_id: "heic-quicktime-gps-outside-items",
    },
    Divergence {
        fixture: "heic-moov-udta-at-xyz",
        selector: "Composite:GPSLatitude",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_QT_GPS_MEASURED,
        right_side: HEIC_QT_GPS_RIGHT,
        question_id: "heic-quicktime-gps-outside-items",
    },
    Divergence {
        fixture: "heic-moov-trak-uuid-spherical-xmp",
        selector: "XMP-xmp:CreatorTool",
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_OUTSIDE_MEASURED,
        right_side: HEIC_OUTSIDE_RIGHT,
        question_id: "heic-xmp-outside-items",
    },
    Divergence {
        fixture: "heic-exif-iloc-v2-idat-two-boxes",
        selector: EXIF_ANY,
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_IDAT_MEASURED,
        right_side: HEIC_IDAT_RIGHT,
        question_id: "heic-exiftool-idat-address-collision",
    },
    Divergence {
        fixture: "heic-exif-iloc-v1-idat-two-boxes-23",
        selector: EXIF_ANY,
        command: HEIC_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_IDAT_MEASURED,
        right_side: HEIC_IDAT_RIGHT,
        question_id: "heic-exiftool-idat-address-collision",
    },
    Divergence {
        fixture: "heic-seed-item-s10-exif-first",
        selector: "IFD0:Artist",
        command: HEIC_SEED_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_MORE_MEASURED,
        right_side: HEIC_MORE_RIGHT,
        question_id: "heic-dec026-reads-more",
    },
    Divergence {
        fixture: "heic-seed-item-s10-mime-first",
        selector: "IFD0:Artist",
        command: HEIC_SEED_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_MORE_MEASURED,
        right_side: HEIC_MORE_RIGHT,
        question_id: "heic-dec026-reads-more",
    },
    Divergence {
        fixture: "heic-seed-item-z4-zero-extent-between",
        selector: "IFD0:Artist",
        command: HEIC_SEED_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_MORE_MEASURED,
        right_side: HEIC_MORE_RIGHT,
        question_id: "heic-dec026-reads-more",
    },
    Divergence {
        fixture: "heic-seed-item-z6-first-extent-past-eof",
        selector: "IFD0:Artist",
        command: HEIC_SEED_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_MORE_MEASURED,
        right_side: HEIC_MORE_RIGHT,
        question_id: "heic-dec026-reads-more",
    },
    Divergence {
        fixture: "heic-seed-item-z8-first-extent-length-0",
        selector: "IFD0:Artist",
        command: HEIC_SEED_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_MORE_MEASURED,
        right_side: HEIC_MORE_RIGHT,
        question_id: "heic-dec026-reads-more",
    },
    Divergence {
        fixture: "heic-seed-item-v5-17-valid-gps-last",
        selector: "IFD0:Artist",
        command: HEIC_SEED_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_LESS_MEASURED,
        right_side: HEIC_LESS_RIGHT,
        question_id: "heic-dec026-reads-less-counted",
    },
    Divergence {
        fixture: "heic-seed-item-v5-17-valid-gps-last",
        selector: "Composite:GPSLatitude",
        command: HEIC_SEED_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_LESS_MEASURED,
        right_side: HEIC_LESS_RIGHT,
        question_id: "heic-dec026-reads-less-counted",
    },
    Divergence {
        fixture: "heic-seed-item-v7-exif-extent-twice",
        selector: "IFD0:Artist",
        command: HEIC_SEED_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_LESS_MEASURED,
        right_side: HEIC_LESS_RIGHT,
        question_id: "heic-dec026-reads-less-counted",
    },
    Divergence {
        fixture: "heic-seed-item-v7-exif-extent-twice",
        selector: "Composite:GPSLatitude",
        command: HEIC_SEED_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_LESS_MEASURED,
        right_side: HEIC_LESS_RIGHT,
        question_id: "heic-dec026-reads-less-counted",
    },
    Divergence {
        fixture: "heic-seed-item-v8-issue-cap-hides-the-flag",
        selector: "IFD0:Artist",
        command: HEIC_SEED_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_LESS_MEASURED,
        right_side: HEIC_LESS_RIGHT,
        question_id: "heic-dec026-reads-less-counted",
    },
    Divergence {
        fixture: "heic-seed-item-v8-issue-cap-hides-the-flag",
        selector: "Composite:GPSLatitude",
        command: HEIC_SEED_COMMAND,
        exiftool_version: "13.55",
        measured_stdout: HEIC_LESS_MEASURED,
        right_side: HEIC_LESS_RIGHT,
        question_id: "heic-dec026-reads-less-counted",
    },
];

/// For a fixture covered by an [`EXIF_ANY`] divergence: the committed record of
/// the SAME TIFF in a place both tools read, whose ExifTool fields our Exif
/// reading must equal. Without it the wildcard would let any value of ours pass
/// (verify finding M1).
pub const EXIF_PINS: &[(&str, &str)] = &[
    ("jpeg-exif-after-scan", "jpeg-exif-basic-le"),
    ("jpeg-exif-last-segment-at-eof", "jpeg-exif-basic-le"),
    // The seed's TIFF is the one in seed `exif-in-jpeg`.
    ("jpeg-seed-exif-after-scan", "jpeg-seed-exif-in-jpeg"),
];

/// The record name that pins `fixture`, if it has an [`EXIF_ANY`] divergence.
pub fn exif_pin_record(fixture: &str) -> Option<&'static str> {
    EXIF_PINS
        .iter()
        .find(|(f, _)| *f == fixture)
        .map(|(_, r)| *r)
}

/// An input ExifTool 13.55 does not return on (a `"*"` divergence). Neither the
/// recorder nor the live sweep runs ExifTool on it: the measured behaviour is
/// unbounded memory growth (about 9 GB in 5 s) until the OS kills it.
pub fn not_run_divergence(name: &str) -> Option<&'static Divergence> {
    known_divergence(name, "*")
}

/// The `# outcome:` text the recorder writes for a not-run input.
pub fn not_run_outcome(d: &Divergence) -> String {
    format!(
        "not run: exiftool {} does not return on this input (see {}); measured: {}",
        d.exiftool_version, d.question_id, d.measured_stdout
    )
}

/// The `selector` of a [`Divergence`] that covers every Exif value selector in
/// [`SELECTORS`] (not the region presence selectors): "ExifTool reads none of
/// the Exif in this input, ours reads it" is one finding, not twenty.
pub const EXIF_ANY: &str = "exif:*";

/// Whether `selector` is one of the Exif value selectors in [`SELECTORS`].
pub fn is_exif_selector(selector: &str) -> bool {
    SELECTORS.iter().any(|s| s.exiftool == selector)
}

/// Whether `(fixture, selector)` is a reported divergence. A divergence whose
/// selector is [`EXIF_ANY`] covers every Exif value selector.
pub fn known_divergence(fixture: &str, selector: &str) -> Option<&'static Divergence> {
    KNOWN_DIVERGENCES.iter().find(|d| {
        d.fixture == fixture
            && (d.selector == selector || (d.selector == EXIF_ANY && is_exif_selector(selector)))
    })
}

/// A value that differs from `v` in exactly the way `norm` compares: used by
/// the perturbation red-proofs.
pub fn perturb(norm: Norm, v: &str) -> String {
    match norm {
        Norm::Ascii => format!("{v}!"),
        Norm::Uint | Norm::Sint => match v.parse::<i64>() {
            Ok(n) => (n + 1).to_string(),
            Err(_) => format!("{v}!"),
        },
        Norm::Rational | Norm::SRational | Norm::Float | Norm::GpsCoord { .. } => {
            match v.parse::<f64>() {
                Ok(x) => render_f64(x + 1.0),
                Err(_) => format!("{v}!"),
            }
        }
    }
}

// ── JPEG (SPEC-011) ─────────────────────────────────────────────────────────

/// The Exif selectors for which ExifTool 13.55 keeps the FIRST Exif APP1's
/// value when a JPEG has several, not the last. Measured per selector (SPEC-035)
/// on `jpeg-exif-full-one-two` and `jpeg-exif-full-two-one`, two full blocks that
/// differ in every one of the 20 selectors: these four keep the first block's
/// value in both orders, the other 16 take the later block's. The same four as
/// WebP ([`WEBP_FIRST_BLOCK_WINS`]).
/// `tests/jpeg_oracle.rs::several_exif_model_is_per_selector_and_pinned` reads
/// all 20 in both orders and fails if this list is wrong.
pub const JPEG_FIRST_BLOCK_WINS: &[&str] = &[
    "IFD0:ImageWidth",
    "IFD0:ImageHeight",
    "IFD0:Orientation",
    "IFD0:XResolution",
];

/// Our reading of every selector from a JPEG, modelled on what ExifTool 13.55
/// was measured to do with several Exif segments: the UNION of the tags of the
/// blocks, a block whose container did not parse is ignored, and the winner is
/// PER SELECTOR (SPEC-035): the FIRST block that has the tag for the four
/// selectors in [`JPEG_FIRST_BLOCK_WINS`], the LAST block that has it for the
/// other 16 (`jpeg-two-exif-same-tag`, `-reversed`,
/// `jpeg-seventeen-exif-last-differs` and the two `jpeg-exif-full-*` records).
/// For a file with at most one Exif block this equals [`read_ours`] of that
/// block.
///
/// The Make-as-SHORT limit (L1) of the WebP model holds for JPEG too (SPEC-035
/// verify, measured): a block whose value for a selector is of a type
/// `read_one` cannot read is skipped, so another block's value is read where
/// ExifTool prints this block's. Last-wins side: Make as SHORT in the later
/// block, ExifTool prints it, we read the earlier Make. First-wins side:
/// Orientation as ASCII in the first block, ExifTool prints it, we read the
/// later block's. No committed fixture has such a block.
///
/// This is the harness's model, deliberately not a library feature: the library
/// keeps "the first block is primary, the rest cost `ExtraExif`" (DEC-006) and
/// the question of exposing a merged view is open (`several-exif-segments`).
pub fn read_ours_jpeg(meta: &JpegMetadata<'_>, selectors: &[Selector]) -> Vec<Option<String>> {
    selectors
        .iter()
        .map(|s| {
            let mut read = meta
                .exif_blocks()
                .iter()
                .filter_map(|b| b.container().ok().and_then(|c| read_one(c, s)));
            if JPEG_FIRST_BLOCK_WINS.contains(&s.exiftool) {
                read.next()
            } else {
                read.next_back()
            }
        })
        .collect()
}

/// A selector compared by PRESENCE only: some located region exists on our side
/// and ExifTool prints a value for its tag. No value comparison (SPEC-011
/// non-goal).
#[derive(Debug, Clone, Copy)]
pub struct RegionSelector {
    pub exiftool: &'static str,
    pub kind: RegionKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionKind {
    /// Any `Region::Xmp`.
    Xmp,
    /// Any `Region::Iptc`.
    Iptc,
    /// PNG (SPEC-031): an `XML:com.adobe.xmp` chunk whose text we can READ,
    /// that is not compressed (a compressed one is located, never inflated).
    PngXmpReadable,
    /// PNG (SPEC-031): any located `iCCP` chunk WITH a profile name.
    PngIcc,
    /// PNG (SPEC-031 verify, round 2): any located `iCCP` chunk, named or not.
    /// ExifTool prints `ICC-header:ProfileFileSignature` when it can read the
    /// profile, whatever the name; we only locate, so a chunk whose profile is
    /// not a valid ICC header is a recorded divergence.
    PngIccRead,
    /// WebP (SPEC-034): any located NON-EMPTY `XMP ` (or `XMP\0`) chunk.
    WebpXmp,
    /// WebP (SPEC-034): any located NON-EMPTY `ICCP` chunk.
    WebpIcc,
    /// HEIC (SPEC-062): any located NON-EMPTY XMP item.
    HeicXmp,
    /// HEIC (SPEC-062): any located NON-EMPTY `colr` profile (`prof` or `rICC`).
    HeicIcc,
}

/// `XMP-xmp:CreatorTool` <-> a located XMP packet, `IPTC:ObjectName` <-> a
/// located IPTC (`0x0404`) resource. Only meaningful on fixtures whose packet
/// or dataset really carries that tag (the hand-built `jpeg-xmp*` and
/// `jpeg-iptc*` fixtures); the fuzz seeds are compared on [`SELECTORS`] only.
pub const REGION_SELECTORS: &[RegionSelector] = &[
    RegionSelector {
        exiftool: "XMP-xmp:CreatorTool",
        kind: RegionKind::Xmp,
    },
    RegionSelector {
        exiftool: "IPTC:ObjectName",
        kind: RegionKind::Iptc,
    },
];

/// What a present region reads as.
pub const PRESENT: &str = "present";

/// The ExifTool selector strings of [`SELECTORS`] then [`REGION_SELECTORS`]:
/// the command line of a hand-built JPEG fixture.
pub fn jpeg_names() -> Vec<&'static str> {
    let mut v = names(SELECTORS);
    v.extend(REGION_SELECTORS.iter().map(|r| r.exiftool));
    v
}

/// Our region presence, one entry per [`REGION_SELECTORS`].
pub fn read_regions(meta: &JpegMetadata<'_>) -> Vec<Option<String>> {
    REGION_SELECTORS
        .iter()
        .map(|r| {
            let found = meta.regions().iter().any(|region| {
                matches!(
                    (r.kind, region),
                    (RegionKind::Xmp, Region::Xmp { .. }) | (RegionKind::Iptc, Region::Iptc { .. })
                )
            });
            found.then(|| PRESENT.to_string())
        })
        .collect()
}

/// Our whole JPEG reading: the Exif selectors (the harness model above), then
/// the region presence.
pub fn read_jpeg_all(meta: &JpegMetadata<'_>) -> Vec<Option<String>> {
    let mut v = read_ours_jpeg(meta, SELECTORS);
    v.extend(read_regions(meta));
    v
}

/// ExifTool's values reduced to presence (`Some(_)` -> `Some("present")`).
fn presence(theirs: &[Option<String>]) -> Vec<Option<String>> {
    theirs
        .iter()
        .map(|t| t.as_ref().map(|_| PRESENT.to_string()))
        .collect()
}

/// Compare a [`read_jpeg_all`] reading with ExifTool's fields for
/// [`jpeg_names`]: value comparison for the Exif selectors, presence for the
/// region selectors. Nothing is filtered: [`compare_jpeg`] applies the known
/// divergences.
pub fn diff_jpeg(ours: &[Option<String>], theirs: &[Option<String>]) -> Vec<Mismatch> {
    let n = SELECTORS.len();
    assert_eq!(ours.len(), n + REGION_SELECTORS.len(), "ours length");
    assert_eq!(theirs.len(), n + REGION_SELECTORS.len(), "theirs length");
    let mut out = diff(
        ours.get(..n).unwrap_or_default(),
        theirs.get(..n).unwrap_or_default(),
        SELECTORS,
    );
    let (o, t) = (
        ours.get(n..).unwrap_or_default(),
        presence(theirs.get(n..).unwrap_or_default()),
    );
    for ((r, a), b) in REGION_SELECTORS.iter().zip(o).zip(&t) {
        if a != b {
            out.push(Mismatch {
                selector: r.exiftool,
                ours: a.clone(),
                theirs: b.clone(),
            });
        }
    }
    out
}

/// The result of comparing one JPEG with ExifTool, with the known divergences
/// applied in BOTH directions: a mismatch covered by an entry is `explained`;
/// an entry that no mismatch matches any more is `stale` (a divergence that
/// stops being one fails the test, so the list cannot rot).
#[derive(Debug, Default)]
pub struct JpegComparison {
    /// Mismatches no [`KNOWN_DIVERGENCES`] entry covers.
    pub unexplained: Vec<Mismatch>,
    /// Mismatches a [`KNOWN_DIVERGENCES`] entry covers.
    pub explained: Vec<Mismatch>,
    /// Entries for this fixture that no mismatch exercises.
    pub stale: Vec<String>,
}

impl JpegComparison {
    pub fn is_clean(&self) -> bool {
        self.unexplained.is_empty() && self.stale.is_empty()
    }
}

/// [`diff_jpeg`] plus the known-divergence accounting for fixture `name`. For a
/// wildcard ([`EXIF_ANY`]) entry every covered mismatch must also be of one
/// shape: ours reads a value, ExifTool reads none.
pub fn compare_jpeg(
    name: &str,
    ours: &[Option<String>],
    theirs: &[Option<String>],
) -> JpegComparison {
    compare_jpeg_pinned(name, ours, theirs, None)
}

/// [`compare_jpeg`] with the pin for an [`EXIF_ANY`] fixture: `pin` is
/// ExifTool's fields (at least the Exif selectors) for the record named by
/// [`exif_pin_record`]. Our Exif reading must equal them; a fixture that has a
/// wildcard entry and is compared WITHOUT a pin is itself a failure (`stale`).
pub fn compare_jpeg_pinned(
    name: &str,
    ours: &[Option<String>],
    theirs: &[Option<String>],
    pin: Option<&[Option<String>]>,
) -> JpegComparison {
    let found = diff_jpeg(ours, theirs);
    let mut cmp = JpegComparison::default();
    for m in &found {
        match known_divergence(name, m.selector) {
            Some(d) if d.selector == EXIF_ANY && !(m.ours.is_some() && m.theirs.is_none()) => {
                cmp.unexplained.push(m.clone());
            }
            Some(_) => cmp.explained.push(m.clone()),
            None => cmp.unexplained.push(m.clone()),
        }
    }
    if KNOWN_DIVERGENCES
        .iter()
        .any(|d| d.fixture == name && d.selector == EXIF_ANY)
    {
        let n = SELECTORS.len();
        match (pin, ours.get(..n)) {
            (Some(p), Some(o)) if p.len() >= n => {
                let p = p.get(..n).unwrap_or_default();
                cmp.unexplained.extend(diff(o, p, SELECTORS));
            }
            _ => cmp.stale.push(format!(
                "{name}: a wildcard ({EXIF_ANY}) divergence needs the pinned reading of {:?}",
                exif_pin_record(name)
            )),
        }
    }
    for d in KNOWN_DIVERGENCES
        .iter()
        .filter(|d| d.fixture == name && d.selector != "*")
    {
        let exercised = cmp.explained.iter().any(|m| {
            d.selector == m.selector || (d.selector == EXIF_ANY && is_exif_selector(m.selector))
        });
        if !exercised {
            cmp.stale.push(format!(
                "{} {}: the divergence ({}) is no longer present",
                d.fixture, d.selector, d.question_id
            ));
        }
    }
    cmp
}

// ── PNG (SPEC-031) ──────────────────────────────────────────────────────────

/// Our reading of every selector from a PNG, modelled on what ExifTool 13.55
/// was measured to do with several `eXIf` chunks (`png-two-exif-same-tag`,
/// `-reversed`, `-disjoint-tags`, `png-exif-good-then-fatal`, `-fatal-then-good`):
/// it reads the FIRST `eXIf` that is a TIFF and ignores every later one (it warns
/// "IFD0 pointer references previous IFD0 directory"), whereas for a JPEG the
/// tags of all the blocks merge and the later one wins. A block that is not a TIFF
/// ("Invalid eXIf chunk") is skipped, in either order. So each selector reads from
/// the first block whose container parsed; `None` if there is none.
///
/// This equals the library's own "first block is primary" policy (DEC-006,
/// DEC-018) whenever the first block parses, so no model beyond that is needed.
pub fn read_ours_png(meta: &PngMetadata<'_>, selectors: &[Selector]) -> Vec<Option<String>> {
    let first = meta.exif_blocks().iter().find_map(|b| b.container().ok());
    selectors
        .iter()
        .map(|s| first.and_then(|c| read_one(c, s)))
        .collect()
}

/// `XMP-xmp:CreatorTool` <-> XMP carrying `xmp:CreatorTool` (every XMP fixture
/// holds that tag): ours is present when an XMP text chunk we can READ
/// (uncompressed) is located, so a located-but-compressed one is a recorded
/// divergence (DEC-018). `PNG:ProfileName` <-> a located `iCCP` chunk WITH a
/// name: ExifTool prints the profile name for any `iCCP` chunk that has one,
/// valid profile or not (measured: `png-iccp-valid`, `png-iccp-bad-header`,
/// names of 1, 79, 80, 81 and 200 bytes), and none for an empty name although it
/// still reads the ICC (`png-iccp-name-empty`): that is what the
/// `ICC-header:ProfileFileSignature` selector pins, present for every `iCCP` that
/// carries a valid profile and absent for one that does not (`png-iccp-bad-header`). The located bytes themselves are
/// checked against the builders' by `png_oracle`
/// (`located_region_bytes_equal_what_the_builders_wrote`); no ICC content is
/// compared with ExifTool.
pub const PNG_REGION_SELECTORS: &[RegionSelector] = &[
    RegionSelector {
        exiftool: "XMP-xmp:CreatorTool",
        kind: RegionKind::PngXmpReadable,
    },
    RegionSelector {
        exiftool: "PNG:ProfileName",
        kind: RegionKind::PngIcc,
    },
    RegionSelector {
        exiftool: "ICC-header:ProfileFileSignature",
        kind: RegionKind::PngIccRead,
    },
];

/// The ExifTool selector strings of [`SELECTORS`] then [`PNG_REGION_SELECTORS`]:
/// the command line of a hand-built PNG fixture.
pub fn png_names() -> Vec<&'static str> {
    let mut v = names(SELECTORS);
    v.extend(PNG_REGION_SELECTORS.iter().map(|r| r.exiftool));
    v
}

/// Our PNG region presence, one entry per [`PNG_REGION_SELECTORS`].
pub fn read_png_regions(meta: &PngMetadata<'_>) -> Vec<Option<String>> {
    PNG_REGION_SELECTORS
        .iter()
        .map(|r| {
            let found = meta.regions().iter().any(|region| match (r.kind, region) {
                (RegionKind::PngXmpReadable, PngRegion::Xmp { compressed, .. }) => !*compressed,
                (RegionKind::PngIcc, PngRegion::Icc { name, .. }) => !name.is_empty(),
                (RegionKind::PngIccRead, PngRegion::Icc { .. }) => true,
                _ => false,
            });
            found.then(|| PRESENT.to_string())
        })
        .collect()
}

/// Our whole PNG reading: the Exif selectors (the model above), then the region
/// presence.
pub fn read_png_all(meta: &PngMetadata<'_>) -> Vec<Option<String>> {
    let mut v = read_ours_png(meta, SELECTORS);
    v.extend(read_png_regions(meta));
    v
}

/// [`diff_jpeg`] with the PNG region selectors: value comparison for the Exif
/// selectors, presence for the two region selectors. Nothing is filtered.
pub fn diff_png(ours: &[Option<String>], theirs: &[Option<String>]) -> Vec<Mismatch> {
    let n = SELECTORS.len();
    assert_eq!(ours.len(), n + PNG_REGION_SELECTORS.len(), "ours length");
    assert_eq!(
        theirs.len(),
        n + PNG_REGION_SELECTORS.len(),
        "theirs length"
    );
    let mut out = diff(
        ours.get(..n).unwrap_or_default(),
        theirs.get(..n).unwrap_or_default(),
        SELECTORS,
    );
    let (o, t) = (
        ours.get(n..).unwrap_or_default(),
        presence(theirs.get(n..).unwrap_or_default()),
    );
    for ((r, a), b) in PNG_REGION_SELECTORS.iter().zip(o).zip(&t) {
        if a != b {
            out.push(Mismatch {
                selector: r.exiftool,
                ours: a.clone(),
                theirs: b.clone(),
            });
        }
    }
    out
}

/// The `selector` of a [`Divergence`] that covers every Exif value selector for
/// which ExifTool prints a value and we print none: "ExifTool decodes a raw
/// profile (hex, zlib) that we only locate" (DEC-018) is one finding, not twenty.
/// The other direction, and a differing value, are never covered.
pub const EXIF_UNREAD: &str = "exif:unread";

/// For a fixture covered by an [`EXIF_UNREAD`] divergence: the committed record of
/// the SAME TIFF in a place both tools read. ExifTool's own fields for the
/// fixture must equal that record's, so the wildcard cannot hide a changed
/// ExifTool reading.
pub const PNG_PINS: &[(&str, &str)] = &[
    ("png-raw-exif-text", "png-exif-basic-le"),
    ("png-raw-exif-ztxt", "png-exif-basic-le"),
    ("png-raw-exif-itxt", "png-exif-basic-le"),
];

/// The record name that pins `fixture`, if it has an [`EXIF_UNREAD`] divergence.
pub fn png_pin_record(fixture: &str) -> Option<&'static str> {
    PNG_PINS
        .iter()
        .find(|(f, _)| *f == fixture)
        .map(|(_, r)| *r)
}

/// ExifTool's warnings for a PNG as recorded: only the lines that start
/// `Warning: ` or `Error: `. ExifTool 13.55 also prints Perl diagnostics for two
/// malformed `zTXt`/`iCCP` shapes (`Use of uninitialized value ... at
/// /opt/homebrew/...`); those name the host's install path, so they are not
/// recorded (stdout is unaffected).
/// Applied to the output of `tools::warning_lines` (this file is also compiled
/// into the probe crate, which has no `tools` module).
pub fn png_warning_lines(lines: Vec<String>) -> Vec<String> {
    lines
        .into_iter()
        .filter(|l| l.starts_with("Warning: ") || l.starts_with("Error: "))
        .collect()
}

/// The PNG divergence matching `(fixture, selector)`: an exact selector entry,
/// or an [`EXIF_UNREAD`] entry for an Exif selector.
fn known_png_divergence(fixture: &str, selector: &str) -> Option<&'static Divergence> {
    KNOWN_DIVERGENCES.iter().find(|d| {
        d.fixture == fixture
            && (d.selector == selector || (d.selector == EXIF_UNREAD && is_exif_selector(selector)))
    })
}

/// [`diff_png`] plus the known-divergence accounting for fixture `name`, in both
/// directions as [`compare_jpeg_pinned`] does. An [`EXIF_UNREAD`] entry covers
/// only "ours reads nothing, ExifTool reads a value", and needs `pin` (ExifTool's
/// fields of the record named by [`png_pin_record`]): ExifTool's Exif fields for
/// the fixture must equal it.
pub fn compare_png(
    name: &str,
    ours: &[Option<String>],
    theirs: &[Option<String>],
    pin: Option<&[Option<String>]>,
) -> JpegComparison {
    let found = diff_png(ours, theirs);
    let mut cmp = JpegComparison::default();
    for m in &found {
        match known_png_divergence(name, m.selector) {
            Some(d) if d.selector == EXIF_UNREAD && !(m.ours.is_none() && m.theirs.is_some()) => {
                cmp.unexplained.push(m.clone());
            }
            Some(_) => cmp.explained.push(m.clone()),
            None => cmp.unexplained.push(m.clone()),
        }
    }
    if KNOWN_DIVERGENCES
        .iter()
        .any(|d| d.fixture == name && d.selector == EXIF_UNREAD)
    {
        let n = SELECTORS.len();
        match (pin, theirs.get(..n)) {
            (Some(p), Some(t)) if p.len() >= n => {
                let p = p.get(..n).unwrap_or_default();
                cmp.unexplained.extend(diff(p, t, SELECTORS));
            }
            _ => cmp.stale.push(format!(
                "{name}: an unread-wildcard ({EXIF_UNREAD}) divergence needs the pinned reading of {:?}",
                png_pin_record(name)
            )),
        }
    }
    for d in KNOWN_DIVERGENCES
        .iter()
        .filter(|d| d.fixture == name && d.selector != "*")
    {
        let exercised = cmp.explained.iter().any(|m| {
            d.selector == m.selector || (d.selector == EXIF_UNREAD && is_exif_selector(m.selector))
        });
        if !exercised {
            cmp.stale.push(format!(
                "{} {}: the divergence ({}) is no longer present",
                d.fixture, d.selector, d.question_id
            ));
        }
    }
    cmp
}

// ── WebP (SPEC-034) ─────────────────────────────────────────────────────────

/// The Exif selectors for which ExifTool 13.55 keeps the FIRST `EXIF` block's
/// value when a WebP has several, not the last. Measured per selector (SPEC-034
/// verify H1) on `webp-exif-full-one-two` and `webp-exif-full-two-one`, two
/// full blocks that differ in every one of the 20 selectors: these four keep
/// the first block's value in both orders, the other 16 take the later block's.
/// `tests/webp_oracle.rs::several_exif_model_is_per_selector_and_pinned`
/// reads all 20 in both orders and fails if this list is wrong.
pub const WEBP_FIRST_BLOCK_WINS: &[&str] = &[
    "IFD0:ImageWidth",
    "IFD0:ImageHeight",
    "IFD0:Orientation",
    "IFD0:XResolution",
];

/// Our reading of every selector from a WebP, modelled on what ExifTool 13.55
/// was measured to do with several `EXIF` chunks: the tags of the blocks MERGE,
/// a block that is not a TIFF is ignored, and the winner is PER SELECTOR: the
/// FIRST block that has the tag for the four selectors in
/// [`WEBP_FIRST_BLOCK_WINS`], the LAST block that has it for the other 16.
/// This is neither the JPEG model ([`read_ours_jpeg`]: per selector, SPEC-035) nor the PNG one ([`read_ours_png`]: first block only).
///
/// A known limit (L1): a block whose value for a selector is of a type
/// `read_one` cannot read (Make stored as SHORT) is skipped, so the earlier
/// block's value is read, while ExifTool prints the later block's value
/// (`webp-exif-make-short-later`, pinned as `webp-exif-nonascii-make`).
///
/// This is the harness's model, not a library feature: the library keeps "the
/// first block is primary" (DEC-019).
pub fn read_ours_webp(meta: &WebpMetadata<'_>, selectors: &[Selector]) -> Vec<Option<String>> {
    let containers: Vec<&Container<'_>> = meta
        .exif_blocks()
        .iter()
        .filter_map(|b| b.container().ok())
        .collect();
    read_ours_first_or_last(&containers, selectors, read_one)
}

/// The per-selector several-block model shared by WebP and HEIC (both measured
/// to behave alike, SPEC-034 and SPEC-062): over the blocks whose TIFF parsed,
/// in order, the FIRST block that has the tag for the four selectors in
/// [`WEBP_FIRST_BLOCK_WINS`], the LAST block that has it for the other 16.
pub fn read_ours_first_or_last(
    containers: &[&Container<'_>],
    selectors: &[Selector],
    read: fn(&Container<'_>, &Selector) -> Option<String>,
) -> Vec<Option<String>> {
    selectors
        .iter()
        .map(|s| {
            let mut found = containers.iter().filter_map(|c| read(c, s));
            if WEBP_FIRST_BLOCK_WINS.contains(&s.exiftool) {
                found.next()
            } else {
                found.next_back()
            }
        })
        .collect()
}

/// `XMP-xmp:CreatorTool` <-> a located NON-EMPTY XMP region; `ICC-header:
/// ProfileFileSignature` <-> a located NON-EMPTY `ICCP` region. Empty regions
/// never count (DEC-019). Fixtures that are meant to read carry a
/// `xmp:CreatorTool` packet and a valid profile; ExifTool VALIDATES, we only
/// LOCATE, so garbage is a recorded divergence.
pub const WEBP_REGION_SELECTORS: &[RegionSelector] = &[
    RegionSelector {
        exiftool: "XMP-xmp:CreatorTool",
        kind: RegionKind::WebpXmp,
    },
    RegionSelector {
        exiftool: "ICC-header:ProfileFileSignature",
        kind: RegionKind::WebpIcc,
    },
];

/// The ExifTool selector strings of [`SELECTORS`] then [`WEBP_REGION_SELECTORS`].
pub fn webp_names() -> Vec<&'static str> {
    let mut v = names(SELECTORS);
    v.extend(WEBP_REGION_SELECTORS.iter().map(|r| r.exiftool));
    v
}

/// Our WebP region presence, one entry per [`WEBP_REGION_SELECTORS`].
pub fn read_webp_regions(meta: &WebpMetadata<'_>) -> Vec<Option<String>> {
    WEBP_REGION_SELECTORS
        .iter()
        .map(|r| {
            let found = meta.regions().iter().any(|region| match (r.kind, region) {
                (RegionKind::WebpXmp, WebpRegion::Xmp { data, .. }) => !data.is_empty(),
                (RegionKind::WebpIcc, WebpRegion::Icc { data, .. }) => !data.is_empty(),
                _ => false,
            });
            found.then(|| PRESENT.to_string())
        })
        .collect()
}

/// Our whole WebP reading: the Exif selectors (the model above), then the
/// region presence.
pub fn read_webp_all(meta: &WebpMetadata<'_>) -> Vec<Option<String>> {
    let mut v = read_ours_webp(meta, SELECTORS);
    v.extend(read_webp_regions(meta));
    v
}

/// [`diff_png`] for WebP: value comparison for the Exif selectors, presence for
/// the region selectors. Nothing is filtered.
pub fn diff_webp(ours: &[Option<String>], theirs: &[Option<String>]) -> Vec<Mismatch> {
    let n = SELECTORS.len();
    assert_eq!(ours.len(), n + WEBP_REGION_SELECTORS.len(), "ours length");
    assert_eq!(
        theirs.len(),
        n + WEBP_REGION_SELECTORS.len(),
        "theirs length"
    );
    let mut out = diff(
        ours.get(..n).unwrap_or_default(),
        theirs.get(..n).unwrap_or_default(),
        SELECTORS,
    );
    let (o, t) = (
        ours.get(n..).unwrap_or_default(),
        presence(theirs.get(n..).unwrap_or_default()),
    );
    for ((r, a), b) in WEBP_REGION_SELECTORS.iter().zip(o).zip(&t) {
        if a != b {
            out.push(Mismatch {
                selector: r.exiftool,
                ours: a.clone(),
                theirs: b.clone(),
            });
        }
    }
    out
}

/// ExifTool's warnings for a WebP as recorded: the lines that start `Warning: `
/// or `Error: ` (stderr of a `-T` run). Applied to `tools::warning_lines`.
pub fn webp_warning_lines(lines: Vec<String>) -> Vec<String> {
    lines
        .into_iter()
        .filter(|l| l.starts_with("Warning: ") || l.starts_with("Error: "))
        .collect()
}

/// [`diff_webp`] plus the known-divergence accounting for fixture `name`, in
/// both directions as [`compare_jpeg_pinned`] does: every mismatch must be
/// covered by an exact `(fixture, selector)` entry, and every entry must still
/// be exercised. No wildcard entry exists for WebP.
pub fn compare_webp(
    name: &str,
    ours: &[Option<String>],
    theirs: &[Option<String>],
) -> JpegComparison {
    let mut cmp = JpegComparison::default();
    for m in diff_webp(ours, theirs) {
        match known_divergence(name, m.selector) {
            Some(_) => cmp.explained.push(m),
            None => cmp.unexplained.push(m),
        }
    }
    for d in KNOWN_DIVERGENCES
        .iter()
        .filter(|d| d.fixture == name && d.selector != "*")
    {
        if !cmp.explained.iter().any(|m| m.selector == d.selector) {
            cmp.stale.push(format!(
                "{} {}: the divergence ({}) is no longer present",
                d.fixture, d.selector, d.question_id
            ));
        }
    }
    cmp
}

// ── HEIC (SPEC-062) ─────────────────────────────────────────────────────────

/// The command line of a hand-built HEIC fixture's ExifTool run (SPEC-062);
/// the HEIC divergences on fixtures below were measured with it.
const HEIC_COMMAND: &str = "exiftool -T -n -s3 -IFD0:ImageWidth -IFD0:ImageHeight -IFD0:Make \
     -IFD0:Model -IFD0:Orientation -IFD0:XResolution -IFD0:Software -IFD0:ModifyDate -IFD0:Artist \
     -IFD0:Copyright -ExifIFD:FNumber -ExifIFD:ISO -ExifIFD:DateTimeOriginal \
     -ExifIFD:ExposureCompensation -ExifIFD:ExposureTime -ExifIFD:ExposureProgram \
     -ExifIFD:FocalLength -ExifIFD:ExifImageWidth -Composite:GPSLatitude -Composite:GPSLongitude \
     -XMP-xmp:CreatorTool -ICC-header:ProfileFileSignature <file>";

/// The command line of a committed `heic_boxes` seed's ExifTool run: the 20 Exif
/// selectors only.
const HEIC_SEED_COMMAND: &str = "exiftool -T -n -s3 -IFD0:ImageWidth -IFD0:ImageHeight -IFD0:Make \
     -IFD0:Model -IFD0:Orientation -IFD0:XResolution -IFD0:Software -IFD0:ModifyDate -IFD0:Artist \
     -IFD0:Copyright -ExifIFD:FNumber -ExifIFD:ISO -ExifIFD:DateTimeOriginal \
     -ExifIFD:ExposureCompensation -ExifIFD:ExposureTime -ExifIFD:ExposureProgram \
     -ExifIFD:FocalLength -ExifIFD:ExifImageWidth -Composite:GPSLatitude -Composite:GPSLongitude \
     <file>";

/// What ExifTool 13.55 and `exif-core` do with a `colr` profile that is not a whole
/// valid profile (SPEC-062, `heic-icc-junk`, `-stub-132`, `-header-only`).
const HEIC_ICC_MEASURED: &str = "ExifTool prints no ICC-header:ProfileFileSignature and warns Bad length ICC_Profile (heic-warnings.txt) for a colr prof body that is 200 bytes of 0x01, a 132-byte stub, or a valid 128-byte header with no tag table; exif-core locates a non-empty Icc region without validating it, so its selector reads present.";
const HEIC_ICC_RIGHT: &str = "neither is wrong: ExifTool validates the profile, exif-core only locates the colr box (DEC-026) and the audit must say located, not valid.";

/// An XMP item whose content ExifTool does not accept as a packet with CreatorTool.
const HEIC_XMP_MEASURED: &str = "ExifTool prints no XMP-xmp:CreatorTool for the item (non-XML bytes, a packet cut to 40 bytes, a packet whose only property is dc:creator, or Exif bytes that the file also lists as XMP; the first two warn [minor] Empty XMP); exif-core locates a non-empty Xmp region, so its selector reads present.";
const HEIC_XMP_RIGHT: &str = "neither is wrong: ExifTool parses the packet, exif-core only locates the item (DEC-026); a located region is not a packet that parses or that carries CreatorTool. The audit must say located.";

/// DEC-026 recorded differences 1, 7 and 8: exif-core reads at least as much.
const HEIC_MORE_MEASURED: &str = "ExifTool prints nothing for the selector (for a zero-length extent between two end-to-end extents it prints only what lies before the empty extent): the item lists an empty first extent, an empty extent between two, a first extent past the end, or one ID under both an Exif and a mime infe. exif-core skips the empty or out-of-range extent (or also tries the duplicate infe as Exif) and reads the item.";
const HEIC_MORE_RIGHT: &str = "neither is wrong: exif-core reads at least what ExifTool reads here (DEC-026 differences 1, 7, 8); the over-read is the safe side for an audit. The value is pinned to the same TIFF read where both agree.";

/// DEC-026 recorded differences 9 and 10: exif-core reads less, always counted.
const HEIC_LESS_MEASURED: &str = "ExifTool reads an Exif item that exif-core refuses to bound its work: a 17th item after 16 parsed blocks (TooManyExifBlocks), or a split item whose join passes the budget (ItemTooLarge). unread_items() on our reading is not zero.";
const HEIC_LESS_RIGHT: &str = "neither: the block cap and the join budget are bounded-work policies of ours (DEC-026 differences 9 and 10), not format rules. The audit must treat a non-zero unread_items() as metadata present but unread.";

/// XMP that ExifTool reads from a place outside the meta items.
const HEIC_OUTSIDE_MEASURED: &str = "ExifTool prints XMP-xmp:CreatorTool from a packet that is not an item: in a top-level uuid box with the XMP UUID (BE7ACFCB-97A9-42E8-9C71-999491E3AFAC), in moov/udta/XMP_, in moov/trak/udta/XMP_, or in a uuid box of a trak with the SphericalVideoXML UUID (FFCC8263-F855-4A93-8814-587A02521FDD). exif-core locates no region there, so the selector reads absent on our side, and unread_items() is 0.";
const HEIC_OUTSIDE_RIGHT: &str = "ExifTool: the packet is XMP, and a reader of a HEIC finds XMP where the format puts it. SPEC-067 locates these places and removes these entries.";

/// QuickTime GPS that ExifTool reads from a place outside the meta items.
const HEIC_QT_GPS_MEASURED: &str = "ExifTool prints Composite:GPSLatitude and Composite:GPSLongitude (from UserData:GPSCoordinates in udta, ItemList:GPSCoordinates in a plain meta, Keys:GPSCoordinates in the HEIC's own meta, and UserData:LocationInformation for loci) for an ISO 6709 string in a QuickTime atom that is not an item: moov/udta/©xyz, moov/udta/meta/ilst/©xyz, a plain moov/meta with ilst/©xyz, keys and ilst (com.apple.quicktime.location.ISO6709) inside the HEIC's own meta, or a 3GPP moov/udta/loci. (A moov/udta/@xyz atom prints only the raw string as Composite:GPSLatitude, and no longitude.) exif-core locates no region there, so the selectors read absent on our side, and unread_items() is 0.";
const HEIC_QT_GPS_RIGHT: &str = "ExifTool: the atom is the GPS position of the file, and a reader of a HEIC finds it where QuickTime puts it. SPEC-067 locates these places and removes these entries.";

/// A TIFF that ExifTool reads from a QuickTime box that is not an item: Canon's
/// `moov/uuid` `CMT1` and `moov/udta/RMKN`.
const HEIC_QT_EXIF_MEASURED: &str = "ExifTool prints all 20 Exif selectors (the same values as the TIFF in an Exif item) for a TIFF in Canon's CMT1 box (moov/uuid 85C0B687-820F-11E0-8111-F4CE462B6A48) or in moov/udta/RMKN. exif-core locates no Exif block there, so every selector reads absent on our side, and unread_items() is 0.";
const HEIC_QT_EXIF_RIGHT: &str = "ExifTool: a camera's own TIFF in the QuickTime part of the file is the file's Exif. SPEC-067 locates these boxes and removes these entries.";
/// The same `CMT1` beside a real Exif item whose values all differ.
const HEIC_QT_EXIF_BESIDE_MEASURED: &str = "With a Canon CMT1 TIFF in moov/uuid and a real Exif item whose 20 values all differ, ExifTool merges the two per selector like several Exif items: the four first-block-wins selectors (ImageWidth, ImageHeight, Orientation, XResolution) keep the item's value, the other 16 take the CMT1 box's. exif-core reads only the item, so on these 16 both sides have a value and the values differ; unread_items() is 0.";
const HEIC_QT_EXIF_BESIDE_RIGHT: &str = "ExifTool: the outside box is one more Exif block of the file. SPEC-067 locates it, and resolves which value an audit reports, and removes these entries.";

/// Construction method 1, two `idat` boxes (`iloc` v2 at 17 bytes, v1 at 23).
const HEIC_IDAT_MEASURED: &str = "ExifTool warns 'ExifIFD pointer references previous EXIF directory' and prints no ExifIFD selector (it prints the ten IFD0 selectors and the two GPS ones); exif-core reads all 20. The warning depends on where the ExifIFD lands in the file, not on the iloc version: with the same TIFF, iloc v2 warns at a 17-byte first idat (ExifIFD at TIFF offset 230) and iloc v1 at 23. The iloc v1 file with a 17-byte first idat is a layout control: both read all 20.";
const HEIC_IDAT_RIGHT: &str = "exif-core: the ExifIFD is where its pointer says, inside the item; ExifTool's address bookkeeping takes it for a directory it already read. We read at least what ExifTool reads, the safe side for an audit.";

/// SPEC-066's TIFF-engine gap.
const HEIC_GAP_MEASURED: &str = "ExifTool reads an IFD0 whose entry table ends where the data ends, with no 4-byte next-IFD pointer after it (it prints Make, Model and Orientation); exif-core's TIFF engine fails the block (Truncated, a fatal container) and reads none; unread_items() is 0.";
const HEIC_GAP_RIGHT: &str = "ExifTool: the entries are intact and a missing pointer is tolerable. SPEC-066 changes the TIFF engine's next-IFD rule and removes these entries.";

/// Our reading of every selector from a HEIC, modelled on what ExifTool 13.55
/// was measured to do with several `Exif` items (SPEC-062 M1 to M3, records
/// `heic-two-exif-ab`, `-ba`, `-ids-out-of-order`): over the Exif items in
/// item-ID order (`HeicMetadata::exif_blocks`), the tags MERGE, a block whose TIFF
/// did not parse is ignored, and the winner is PER SELECTOR, exactly as for WebP
/// ([`read_ours_webp`]): the FIRST block that has the tag for the four selectors
/// in [`WEBP_FIRST_BLOCK_WINS`], the LAST block that has it for the other 16. It
/// is neither the PNG model ([`read_ours_png`]: the first block only) nor a
/// "last block wins" one.
///
/// This is the harness's model, not a library feature: the library hands over
/// every block and `HeicMetadata::exif` is the first one that parsed.
pub fn read_ours_heic(meta: &HeicMetadata<'_>, selectors: &[Selector]) -> Vec<Option<String>> {
    let containers: Vec<&Container<'_>> = meta
        .exif_blocks()
        .iter()
        .filter_map(|b| b.container().ok())
        .collect();
    read_ours_first_or_last(&containers, selectors, read_one)
}

/// `XMP-xmp:CreatorTool` <-> a located NON-EMPTY XMP item; `ICC-header:
/// ProfileFileSignature` <-> a located NON-EMPTY `colr` profile. Empty regions
/// never count. Fixtures that are meant to read carry a `xmp:CreatorTool` packet
/// and a valid profile; ExifTool PARSES the packet and VALIDATES the profile, we
/// only LOCATE them, so garbage is a recorded divergence.
pub const HEIC_REGION_SELECTORS: &[RegionSelector] = &[
    RegionSelector {
        exiftool: "XMP-xmp:CreatorTool",
        kind: RegionKind::HeicXmp,
    },
    RegionSelector {
        exiftool: "ICC-header:ProfileFileSignature",
        kind: RegionKind::HeicIcc,
    },
];

/// The ExifTool selector strings of [`SELECTORS`] then [`HEIC_REGION_SELECTORS`].
pub fn heic_names() -> Vec<&'static str> {
    let mut v = names(SELECTORS);
    v.extend(HEIC_REGION_SELECTORS.iter().map(|r| r.exiftool));
    v
}

/// Our HEIC region presence, one entry per [`HEIC_REGION_SELECTORS`].
pub fn read_heic_regions(meta: &HeicMetadata<'_>) -> Vec<Option<String>> {
    HEIC_REGION_SELECTORS
        .iter()
        .map(|r| {
            let found = meta.regions().iter().any(|region| match (r.kind, region) {
                (RegionKind::HeicXmp, HeicRegion::Xmp { data, .. }) => !data.is_empty(),
                (RegionKind::HeicIcc, HeicRegion::Icc { data, .. }) => !data.is_empty(),
                _ => false,
            });
            found.then(|| PRESENT.to_string())
        })
        .collect()
}

/// Our whole HEIC reading: the Exif selectors (the model above), then the region
/// presence.
pub fn read_heic_all(meta: &HeicMetadata<'_>) -> Vec<Option<String>> {
    let mut v = read_ours_heic(meta, SELECTORS);
    v.extend(read_heic_regions(meta));
    v
}

/// [`diff_webp`] for HEIC: value comparison for the Exif selectors, presence for
/// the region selectors. Nothing is filtered.
pub fn diff_heic(ours: &[Option<String>], theirs: &[Option<String>]) -> Vec<Mismatch> {
    let n = SELECTORS.len();
    assert_eq!(ours.len(), n + HEIC_REGION_SELECTORS.len(), "ours length");
    assert_eq!(
        theirs.len(),
        n + HEIC_REGION_SELECTORS.len(),
        "theirs length"
    );
    let mut out = diff(
        ours.get(..n).unwrap_or_default(),
        theirs.get(..n).unwrap_or_default(),
        SELECTORS,
    );
    let (o, t) = (
        ours.get(n..).unwrap_or_default(),
        presence(theirs.get(n..).unwrap_or_default()),
    );
    for ((r, a), b) in HEIC_REGION_SELECTORS.iter().zip(o).zip(&t) {
        if a != b {
            out.push(Mismatch {
                selector: r.exiftool,
                ours: a.clone(),
                theirs: b.clone(),
            });
        }
    }
    out
}

/// ExifTool's warnings for a HEIC as recorded: the lines that start `Warning: `
/// or `Error: ` (stderr of a `-T` run). Applied to `tools::warning_lines`.
pub fn heic_warning_lines(lines: Vec<String>) -> Vec<String> {
    lines
        .into_iter()
        .filter(|l| l.starts_with("Warning: ") || l.starts_with("Error: "))
        .collect()
}

/// For a fixture covered by an [`EXIF_ANY`] or [`EXIF_UNREAD`] HEIC divergence:
/// the committed record of the SAME TIFF in a place both tools read. With
/// [`EXIF_ANY`] our Exif reading must equal that record's ExifTool fields; with
/// [`EXIF_UNREAD`] ExifTool's own Exif fields must. Without it the wildcard
/// would let any value pass.
pub const HEIC_PINS: &[(&str, &str)] = &[
    ("heic-dup-infe-exif-then-mime", "heic-exif-basic"),
    ("heic-dup-infe-mime-then-exif", "heic-exif-basic"),
    ("heic-exif-zero-extent-first", "heic-exif-basic"),
    ("heic-exif-zero-extent-between", "heic-exif-basic"),
    ("heic-exif-first-extent-past-eof", "heic-exif-basic"),
    ("heic-exif-extent-twice", "heic-exif-basic"),
    ("heic-exif-iloc-v2-idat-two-boxes", "heic-exif-basic"),
    ("heic-exif-iloc-v1-idat-two-boxes-23", "heic-exif-basic"),
];

/// The record name that pins `fixture`, if it has a wildcard divergence.
pub fn heic_pin_record(fixture: &str) -> Option<&'static str> {
    HEIC_PINS
        .iter()
        .find(|(f, _)| *f == fixture)
        .map(|(_, r)| *r)
}

/// Whether the divergence `d` covers the mismatch `m`: an exact selector, an
/// [`EXIF_ANY`] entry for an Exif selector where ours reads a value and ExifTool
/// none, or an [`EXIF_UNREAD`] entry for the opposite.
fn heic_entry_covers(d: &Divergence, m: &Mismatch) -> bool {
    if d.selector == m.selector {
        return true;
    }
    if !is_exif_selector(m.selector) {
        return false;
    }
    (d.selector == EXIF_ANY && m.ours.is_some() && m.theirs.is_none())
        || (d.selector == EXIF_UNREAD && m.ours.is_none() && m.theirs.is_some())
}

/// [`diff_heic`] plus the known-divergence accounting for fixture `name`, in both
/// directions as [`compare_jpeg_pinned`] does: every mismatch must be covered by
/// an entry, and every entry must still be exercised. The wildcard entries need
/// `pin` (see [`HEIC_PINS`]).
pub fn compare_heic(
    name: &str,
    ours: &[Option<String>],
    theirs: &[Option<String>],
    pin: Option<&[Option<String>]>,
) -> JpegComparison {
    let mut cmp = JpegComparison::default();
    let entries: Vec<&Divergence> = KNOWN_DIVERGENCES
        .iter()
        .filter(|d| d.fixture == name && d.selector != "*")
        .collect();
    for m in diff_heic(ours, theirs) {
        if entries.iter().any(|d| heic_entry_covers(d, &m)) {
            cmp.explained.push(m);
        } else {
            cmp.unexplained.push(m);
        }
    }
    let n = SELECTORS.len();
    for (wildcard, ours_side) in [(EXIF_ANY, true), (EXIF_UNREAD, false)] {
        if !entries.iter().any(|d| d.selector == wildcard) {
            continue;
        }
        let side = if ours_side { ours } else { theirs };
        match (pin, side.get(..n)) {
            (Some(p), Some(s)) if p.len() >= n => {
                cmp.unexplained
                    .extend(diff(s, p.get(..n).unwrap_or_default(), SELECTORS));
            }
            _ => cmp.stale.push(format!(
                "{name}: a wildcard ({wildcard}) divergence needs the pinned reading of {:?}",
                heic_pin_record(name)
            )),
        }
    }
    for d in entries {
        if !cmp.explained.iter().any(|m| heic_entry_covers(d, m)) {
            cmp.stale.push(format!(
                "{} {}: the divergence ({}) is no longer present",
                d.fixture, d.selector, d.question_id
            ));
        }
    }
    cmp
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: &[(Norm, &str)] = &[
        (Norm::Ascii, "DiamondCam"),
        (Norm::Uint, "6"),
        (Norm::Sint, "-3"),
        (Norm::Rational, "2.8"),
        (Norm::SRational, "-0.333333333333333"),
        (Norm::Float, "0.5"),
        (Norm::GpsCoord { ref_tag: 1 }, "-37.4175"),
    ];

    fn synthetic(norm: Norm) -> Selector {
        sel("Synthetic:Field", IfdKind::Ifd0, 1, norm)
    }

    #[test]
    fn diff_is_clean_for_equal_readings() {
        for (norm, v) in ALL {
            let s = [synthetic(*norm)];
            let r = [Some((*v).to_string())];
            assert!(diff(&r, &r, &s).is_empty(), "{norm:?}");
        }
    }

    #[test]
    fn diff_applies_the_float_tolerance() {
        let s = [synthetic(Norm::Float)];
        let ours = [Some("1.0".to_string())];
        // 1e-10 relative passes.
        let close = [Some("1.0000000001".to_string())];
        assert!(diff(&ours, &close, &s).is_empty());
        // 1e-8 relative fails: pins the tolerance within ~10x of 1e-9, so
        // widening it by orders of magnitude turns this red.
        let near = [Some("1.00000001".to_string())];
        assert_eq!(diff(&ours, &near, &s).len(), 1);
        // 1e-6 relative fails.
        let far = [Some("1.000001".to_string())];
        assert_eq!(diff(&ours, &far, &s).len(), 1);
        // Near zero the absolute tolerance applies.
        let tiny_a = [Some("0".to_string())];
        let tiny_b = [Some("1e-13".to_string())];
        assert!(diff(&tiny_a, &tiny_b, &s).is_empty());
    }

    #[test]
    fn diff_reports_a_missing_field() {
        for (norm, v) in ALL {
            let s = [synthetic(*norm)];
            let got = diff(&[None], &[Some((*v).to_string())], &s);
            assert_eq!(got.len(), 1, "{norm:?}");
            assert_eq!(got[0].selector, "Synthetic:Field");
            assert_eq!(got[0].ours, None);
        }
    }

    #[test]
    fn diff_reports_an_extra_field() {
        for (norm, v) in ALL {
            let s = [synthetic(*norm)];
            let got = diff(&[Some((*v).to_string())], &[None], &s);
            assert_eq!(got.len(), 1, "{norm:?}");
            assert_eq!(got[0].theirs, None);
        }
    }

    #[test]
    fn diff_skips_a_zero_denominator_reading() {
        let s = [synthetic(Norm::Rational)];
        let got = diff(&[Some(SKIPPED.to_string())], &[Some("inf".to_string())], &s);
        assert!(got.is_empty());
    }

    #[test]
    fn perturbing_one_value_yields_exactly_one_mismatch_per_norm() {
        // One field per Norm variant, all in one comparison: perturb each in
        // turn and require that exactly that selector is named.
        let sels: Vec<Selector> = ALL
            .iter()
            .enumerate()
            .map(|(i, (n, _))| {
                let names = [
                    "S:Ascii",
                    "S:Uint",
                    "S:Sint",
                    "S:Rational",
                    "S:SRational",
                    "S:Float",
                    "S:GpsCoord",
                ];
                sel(names[i], IfdKind::Ifd0, 1, *n)
            })
            .collect();
        let theirs: Vec<Option<String>> = ALL.iter().map(|(_, v)| Some((*v).to_string())).collect();
        for i in 0..sels.len() {
            let mut ours = theirs.clone();
            ours[i] = ours[i].as_deref().map(|v| perturb(sels[i].norm, v));
            let got = diff(&ours, &theirs, &sels);
            assert_eq!(got.len(), 1, "{:?}: {got:?}", sels[i].norm);
            assert_eq!(got[0].selector, sels[i].exiftool);
        }
    }

    // ── GPS sign follows the ref tag ────────────────────────────────────────

    fn gps_container(lat_ref: u8, lon_ref: u8) -> Vec<u8> {
        // Local copy of the layout via the fixture builder.
        use crate::oracle_tiff as t;
        let ifd0 = t::ifd(vec![t::ptr(t::T_GPS_IFD, 1)]);
        let gps = t::ifd(vec![
            t::ascii(t::T_GPS_LAT_REF, &[lat_ref, 0]),
            t::rational(false, t::T_GPS_LAT, &[(10, 1), (30, 1), (0, 1)]),
            t::ascii(t::T_GPS_LON_REF, &[lon_ref, 0]),
            t::rational(false, t::T_GPS_LON, &[(20, 1), (15, 1), (36, 1)]),
        ]);
        t::assemble(false, &[ifd0, gps])
    }

    #[test]
    fn gps_coordinate_sign_follows_the_ref_tag() {
        let cases = [
            (b'N', b'E', 1.0, 1.0),
            (b'N', b'W', 1.0, -1.0),
            (b'S', b'E', -1.0, 1.0),
            (b'S', b'W', -1.0, -1.0),
        ];
        for (la, lo, lat_sign, lon_sign) in cases {
            let bytes = gps_container(la, lo);
            let c = Container::parse(&bytes).expect("parses");
            let got = read_ours(&c, &SELECTORS[SELECTORS.len() - 2..]);
            let lat: f64 = got[0].as_deref().expect("lat").parse().expect("num");
            let lon: f64 = got[1].as_deref().expect("lon").parse().expect("num");
            assert!(floats_agree(lat, lat_sign * 10.5), "{la} {lat}");
            assert!(floats_agree(lon, lon_sign * 20.26), "{lo} {lon}");
        }
    }
}
