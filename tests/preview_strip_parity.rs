//! SPEC-046 AC2: for a PNG or WebP, the preview's disposition of every region
//! finding is what `strip` does (DEC-020 amendment of 2026-12-03).
//!
//! Every distinct input of `fuzz/seeds/rewrite_png` and `rewrite_webp` (less
//! its first byte, the fuzz policy selector) is previewed and stripped under
//! the five presets, the 16 single-category `Custom` policies and
//! `Custom(none)`. For each strip that succeeds, the findings are grouped per
//! region kind and category, and the number the preview marks `Removed` is
//! compared with the number the output's audit no longer has. A group that the
//! strip removed only in part is a disagreement, and so is a preview that
//! disagrees with the strip's count. A refused strip is skipped and counted:
//! a refusal stays a typed error at strip time, not something the preview
//! promises (2026-11-24 amendment, item 2).

use exif_core::audit::{audit, preview, Category, Disposition, ItemKind, RegionKind};
use exif_core::policy::StripSpec;
use exif_core::{strip, StripPolicy};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The seed `name` of `corpus`, less its policy byte.
fn seed(corpus: &str, name: &str) -> Vec<u8> {
    let raw = std::fs::read(root().join("fuzz/seeds").join(corpus).join(name)).unwrap();
    raw.get(1..).unwrap().to_vec()
}

/// The 22 policies: the presets, the 16 single-category `Custom`s, `Custom(none)`.
fn policies() -> Vec<(String, StripPolicy)> {
    let mut v: Vec<(String, StripPolicy)> = StripPolicy::PRESETS
        .iter()
        .map(|p| (p.name().to_string(), *p))
        .collect();
    for c in Category::ALL {
        v.push((
            format!("custom-{c:?}"),
            StripPolicy::Custom(StripSpec::none().include(c)),
        ));
    }
    v.push(("custom-none".into(), StripPolicy::Custom(StripSpec::none())));
    v
}

/// The distinct inputs of the two corpora, in sorted seed order.
fn inputs() -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for corpus in ["rewrite_png", "rewrite_webp"] {
        let mut names: Vec<_> = std::fs::read_dir(root().join("fuzz/seeds").join(corpus))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        for name in names {
            let raw = std::fs::read(root().join("fuzz/seeds").join(corpus).join(&name)).unwrap();
            if raw.len() < 2 {
                continue;
            }
            let data = raw.get(1..).unwrap().to_vec();
            if seen.insert(data.clone()) {
                out.push((format!("{corpus}/{name}"), data));
            }
        }
    }
    out
}

fn key(kind: RegionKind, category: Category) -> String {
    format!("{kind:?}/{category:?}")
}

#[derive(Default)]
struct Totals {
    inputs: usize,
    compared: usize,
    refused: usize,
    /// Findings in disagreeing groups (the design's figure: 1,635 of 6,379).
    disagreeing_findings: usize,
    disagreements: Vec<String>,
}

fn compare_all() -> Totals {
    compare(inputs())
}

fn compare(inputs: Vec<(String, Vec<u8>)>) -> Totals {
    let mut t = Totals::default();
    let pols = policies();
    for (name, data) in inputs {
        t.inputs += 1;
        let before = audit(&data);
        for (pname, pol) in &pols {
            let pv = preview(&before, *pol);
            let Ok(stripped) = strip(&data, *pol) else {
                t.refused += 1;
                continue;
            };
            let after = audit(stripped.bytes());
            // Per (kind, category): findings, and how many the preview removes.
            let mut groups: BTreeMap<String, (usize, usize)> = BTreeMap::new();
            for (i, f) in before.findings().iter().enumerate() {
                let ItemKind::Region { kind, .. } = f.at.kind() else {
                    continue;
                };
                let g = groups.entry(key(kind, f.category)).or_default();
                g.0 += 1;
                if pv.dispositions().get(i) == Some(&Disposition::Removed) {
                    g.1 += 1;
                }
            }
            let mut left: BTreeMap<String, usize> = BTreeMap::new();
            for f in after.findings() {
                let ItemKind::Region { kind, .. } = f.at.kind() else {
                    continue;
                };
                *left.entry(key(kind, f.category)).or_default() += 1;
            }
            for (k, (n, predicted)) in groups {
                t.compared += n;
                let removed = n.saturating_sub(left.get(&k).copied().unwrap_or(0));
                let whole_or_nothing = removed == 0 || removed == n;
                if !whole_or_nothing || predicted != removed {
                    t.disagreeing_findings += n;
                    t.disagreements.push(format!(
                        "{name} under {pname}: {k}: {n} findings, preview removes {predicted}, strip removed {removed}"
                    ));
                }
            }
        }
    }
    t
}

#[test]
fn preview_dispositions_match_what_strip_removed() {
    let t = compare_all();
    println!(
        "inputs: {}; region findings compared: {}; strips refused (skipped): {}; disagreeing groups: {}; findings in them: {}",
        t.inputs,
        t.compared,
        t.refused,
        t.disagreements.len(),
        t.disagreeing_findings
    );
    // A walk that finds nothing must not pass.
    assert!(t.compared > 6_000, "compared only {}", t.compared);
    assert!(
        t.disagreements.is_empty(),
        "{} of {} region findings disagree ({} groups), first ten:\n{}",
        t.disagreeing_findings,
        t.compared,
        t.disagreements.len(),
        t.disagreements
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// A PNG with the given chunks after `IEND`, each framed with a correct CRC.
fn png_with_trailer(trailer: &[TrailerChunk<'_>]) -> Vec<u8> {
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    png.extend(chunk(b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0]));
    png.extend(chunk(b"IDAT", &[0x78, 1, 0x63, 0x60, 0, 0]));
    png.extend(chunk(b"IEND", &[]));
    for (ty, data) in trailer {
        png.extend(chunk(ty, data));
    }
    png
}

/// A chunk to frame after `IEND`: its type and data.
type TrailerChunk<'a> = (&'a [u8; 4], &'a [u8]);

/// Constructed trailers whose chunks the reader cannot locate, so no seed
/// reaches the planner's `None` arm for them (HANDOFF-118 cases A1 to A7). Not
/// in `fuzz/seeds/rewrite_png`: the golden digests cover that corpus. They are
/// compared by the same counting as the seeds, under the same 22 policies.
fn constructed_inputs() -> Vec<(String, Vec<u8>)> {
    // No NUL after the keyword: an unlocated text chunk. No NUL or method
    // byte: an unlocated `iCCP`.
    let cases: Vec<(&str, Vec<TrailerChunk>)> = vec![
        (
            "a1-txmp-text-iccp",
            vec![(b"tXMP", b"<x/>"), (b"tEXt", b"abc"), (b"iCCP", b"abc")],
        ),
        ("a1b-txmp-text", vec![(b"tXMP", b"<x/>"), (b"tEXt", b"abc")]),
        ("a1c-txmp-iccp", vec![(b"tXMP", b"<x/>"), (b"iCCP", b"abc")]),
        ("a2-ztxt", vec![(b"zTXt", b"abc")]),
        ("a2b-itxt", vec![(b"iTXt", b"abc")]),
        ("a7-time", vec![(b"tIME", &[7, 0xE9, 12, 4, 1, 2, 3])]),
    ];
    cases
        .into_iter()
        .map(|(n, t)| (format!("constructed/{n}"), png_with_trailer(&t)))
        .collect()
}

#[test]
fn constructed_png_trailers_match_what_strip_removed() {
    let inputs = constructed_inputs();
    // Every input must have a `Trailer` finding, or it guards nothing.
    for (name, data) in &inputs {
        let a = audit(data);
        assert!(
            a.findings().iter().any(|f| matches!(
                f.at.kind(),
                ItemKind::Region {
                    kind: RegionKind::Trailer,
                    ..
                }
            )),
            "{name}: no Trailer finding"
        );
    }
    let t = compare(inputs);
    println!(
        "constructed inputs: {}; region findings compared: {}; strips refused (skipped): {}; disagreeing groups: {}; findings in them: {}",
        t.inputs,
        t.compared,
        t.refused,
        t.disagreements.len(),
        t.disagreeing_findings
    );
    assert!(t.compared >= 6 * 22 - t.refused, "compared {}", t.compared);
    assert!(
        t.disagreements.is_empty(),
        "{} groups disagree, first ten:\n{}",
        t.disagreements.len(),
        t.disagreements
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// The parity test above compares the preview with the strip, and a fault in
/// the rule they share moves both. This one pins the rule's answer, typed by
/// hand: which constructed trailers a policy empties. Each row: the input, the
/// categories of a `Custom` policy, and whether the strip leaves no byte after
/// `IEND` (and so whether the preview says `Removed`).
#[test]
fn constructed_png_trailers_are_emptied_exactly_where_the_rules_say() {
    use Category::{FreeText, Gps, Icc, Timestamps};
    let rows: [(&str, &[Category], bool); 14] = [
        // An unlocated text chunk goes by `FreeText`, and only by it.
        ("a2-ztxt", &[FreeText], true),
        ("a2-ztxt", &[Gps, Icc, Timestamps], false),
        ("a2b-itxt", &[FreeText], true),
        ("a2b-itxt", &[Gps, Icc], false),
        // A `tXMP` goes by the carrier rule (any tag category), so under
        // `FreeText` the text goes with it.
        ("a1b-txmp-text", &[FreeText], true),
        ("a1b-txmp-text", &[Gps], false),
        // An unlocated `iCCP` goes by `Icc`; `Icc` alone does not reach the
        // carrier, `FreeText` alone does not reach the profile.
        ("a1c-txmp-iccp", &[FreeText, Icc], true),
        ("a1c-txmp-iccp", &[FreeText], false),
        ("a1c-txmp-iccp", &[Icc], false),
        ("a1-txmp-text-iccp", &[FreeText, Icc], true),
        ("a1-txmp-text-iccp", &[FreeText], false),
        ("a1-txmp-text-iccp", &[Icc], false),
        // A `tIME` goes by `Timestamps`.
        ("a7-time", &[Timestamps], true),
        ("a7-time", &[Gps, FreeText, Icc], false),
    ];
    let bare = png_with_trailer(&[]).len();
    let inputs = constructed_inputs();
    for (name, cats, emptied) in rows {
        let data = &inputs
            .iter()
            .find(|(n, _)| n == &format!("constructed/{name}"))
            .unwrap()
            .1;
        let spec = cats.iter().fold(StripSpec::none(), |s, c| s.include(*c));
        let pol = StripPolicy::Custom(spec);
        let (d, _) = region_dispositions(data, pol, RegionKind::Trailer);
        assert_eq!(
            d.iter().all(|x| *x == Disposition::Removed),
            emptied,
            "{name} under {cats:?}: preview {d:?}"
        );
        let out = strip(data, pol).unwrap();
        assert_eq!(
            out.bytes().len() == bare,
            emptied,
            "{name} under {cats:?}: strip left {} of {} bytes, bare file is {bare}",
            out.bytes().len(),
            data.len()
        );
    }
}

/// The disposition of the first finding of region kind `want`.
fn region_dispositions(
    data: &[u8],
    pol: StripPolicy,
    want: RegionKind,
) -> (Vec<Disposition>, bool) {
    let a = audit(data);
    let pv = preview(&a, pol);
    let mut v = Vec::new();
    for (i, f) in a.findings().iter().enumerate() {
        if matches!(f.at.kind(), ItemKind::Region { kind, .. } if kind == want) {
            v.push(pv.dispositions()[i]);
        }
    }
    (v, pv.reliable())
}

#[test]
fn a_webp_list_info_chunk_previews_removed_under_gps_as_the_strip_removes_it() {
    let data = seed("rewrite_webp", "gps-carrier-list-info");
    let (d, reliable) = region_dispositions(&data, StripPolicy::Gps, RegionKind::Carrier);
    assert!(!d.is_empty(), "premise: the seed has a carrier finding");
    assert!(d.iter().all(|x| *x == Disposition::Removed), "{d:?}");
    assert!(reliable, "premise: the preview is reliable");
    let out = strip(&data, StripPolicy::Gps).unwrap();
    assert!(
        !audit(out.bytes()).findings().iter().any(|f| matches!(
            f.at.kind(),
            ItemKind::Region {
                kind: RegionKind::Carrier,
                ..
            }
        )),
        "the strip removed the LIST"
    );
}

#[test]
fn a_png_trailer_of_carriers_previews_removed_under_gps() {
    let data = seed("rewrite_png", "all-after-iend-carriers");
    let (d, _) = region_dispositions(&data, StripPolicy::Gps, RegionKind::Trailer);
    assert_eq!(d, vec![Disposition::Removed]);
}

#[test]
fn a_png_trailer_exif_chunk_previews_removed_under_all() {
    let data = seed("rewrite_png", "all-after-iend-exif");
    let (d, _) = region_dispositions(&data, StripPolicy::All, RegionKind::Trailer);
    assert_eq!(d, vec![Disposition::Removed]);
}

fn crc32(ty: &[u8], data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for b in ty.iter().chain(data) {
        c ^= u32::from(*b);
        for _ in 0..8 {
            c = if c & 1 == 1 {
                (c >> 1) ^ 0xEDB8_8320
            } else {
                c >> 1
            };
        }
    }
    !c
}

fn chunk(ty: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut v = u32::try_from(data.len()).unwrap().to_be_bytes().to_vec();
    v.extend_from_slice(ty);
    v.extend_from_slice(data);
    v.extend_from_slice(&crc32(ty, data).to_be_bytes());
    v
}

/// A guard: a trailer with a carrier and a chunk the policy keeps is not
/// emptied, so its finding stays `KeptUnread` and the kept chunk's bytes stay.
#[test]
fn a_png_trailer_with_a_carrier_and_a_kept_chunk_stays_kept_unread_under_gps() {
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    png.extend(chunk(b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0]));
    png.extend(chunk(b"IDAT", &[0x78, 1, 0x63, 0x60, 0, 0]));
    png.extend(chunk(b"IEND", &[]));
    png.extend(chunk(b"tXMP", b"<x/>"));
    // A structure chunk: never located, never removed by any policy but a
    // whole-trailer one.
    let kept = chunk(b"pHYs", &[0, 0, 0, 1, 0, 0, 0, 1, 1]);
    png.extend_from_slice(&kept);
    let (d, _) = region_dispositions(&png, StripPolicy::Gps, RegionKind::Trailer);
    assert_eq!(d, vec![Disposition::KeptUnread]);
    let out = strip(&png, StripPolicy::Gps).unwrap();
    assert!(out.bytes().ends_with(&kept), "the kept chunk's bytes stay");
    assert!(out.bytes().len() < png.len(), "the carrier went");
}
