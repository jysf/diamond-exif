//! SPEC-027, AC7: ExifTool reads a block built under a strip policy as the
//! source less the library's omissions, and prints none of the eight tag
//! categories the policy removes.
//!
//! Shapes: `policy/every-category` (and `policy/interop-all-categorised`), the
//! DNG and the JPEG Exif TIFF blob, each in both source orders, built in the
//! source's order and in the other one, placed at base 8, under each of the five
//! presets. The judge, its selectors and its pins are the shared
//! `tests/support/exif_block_judge.rs` (SPEC-026), unchanged; this file builds,
//! places and runs.
//!
//! (a) `judge(...)` passes with the library's omissions. (b) no line of
//! ExifTool's reading of the placed file is in the policy's set by the AC2
//! lookup (`ExifIFD` as the Exif IFD, `GPS` as the GPS IFD, `InteropIFD` by the
//! IFD0 lookup), warnings aside, and under `Gps` no `GPS` line at all. What this
//! cannot see: 0x02BC, 0x83BB, 0x8773 and 0xC634 in the Exif IFD are parsed by
//! ExifTool as subdirectories and print no `ExifIFD` line, so (b) covers the
//! eight tag categories only; the AC4 table of `tests/exif_block.rs` covers the
//! block categories. The red-proofs: (i) the judge, given the omissions less the
//! `Policy` ones, fails with `entries differ`; (ii) check (b), run on the
//! SOURCE's reading, reports exactly the tag categories each preset holds.
//!
//! SPEC-052: `policy/exif-emptied` (the Exif IFD holds only a DeviceId entry) and
//! `policy/exif-emptied-to-interop` (0xA005 and a DeviceId entry, the Interop
//! IFD holding only a DeviceId entry) are the Exif IFD a preset empties, which
//! SPEC-027 still writes. ExifTool prints nothing for such a file, so (a) and (b)
//! judge that it prints no entry and no new warning. Red-proofs: (iii) the judge,
//! given the omissions less the `Policy` ones, fails on them; (iv) a copy with the
//! Exif IFD's count raised by 2 makes ExifTool warn, and the judge fails with
//! `new warning`. Residual: a count raised by 1 prints no warning in any of the
//! 16 measured files, so ExifTool cannot see an off-by-one count in an emptied
//! IFD; the unit tests and the fuzz readback guard that, with the crate's own walk.
//! The DNG and the JPEG Exif blob are already emptied under `AllPii`, `All` and
//! `Everything` (Exif IFD count 0), so 56 placed files are emptied: 32 of the two
//! new shapes and 24 of those two; (iii) and (iv) run on all of them.
//!
//! Live only: without ExifTool it prints `SKIP` and passes, unless
//! `DIAMOND_EXIF_REQUIRE_ORACLE=1`. ExifTool is run, never read or linked; every
//! run has a time limit; no source given to it holds 0x014A or a SubIFD cycle.

#[path = "support/exif_block_judge.rs"]
mod exif_block_judge;
#[path = "support/exif_block_place.rs"]
mod exif_block_place;
#[path = "support/exif_block_records.rs"]
mod exif_block_records;
#[path = "support/exif_block_shapes.rs"]
mod exif_block_shapes;
#[path = "support/oracle_tiff.rs"]
mod oracle_tiff;
#[path = "support/real_shapes.rs"]
mod real_shapes;
#[path = "support/strip_shapes.rs"]
mod strip_shapes;
#[path = "support/sweep.rs"]
mod sweep;
#[path = "support/tiff_shapes.rs"]
mod tiff_shapes;
#[path = "support/tools.rs"]
mod tools;

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use exif_block_judge::{judge, listing, omitted_of, read_block_text, Line};
use exif_block_place::place;
use exif_block_records::BatchCheck;
use exif_block_shapes::{policy_shapes, Expect, Shape};
use exif_core::audit::{categorize, Category};
use exif_core::reader::ByteOrder;
use exif_core::tiff::IfdKind;
use exif_core::write::{exif_block, BlockOptions, ExifBlock, OmitReason};
use exif_core::StripPolicy;
use sweep::{live_gate, Scratch};

/// The eight categories a tag in the Exif, Interop or GPS IFD can have and
/// ExifTool prints (the shape holds one tag of each).
const TAG_CATEGORIES: [Category; 8] = [
    Category::Gps,
    Category::DeviceId,
    Category::Authorship,
    Category::Rights,
    Category::FreeText,
    Category::Timestamps,
    Category::CameraModel,
    Category::Software,
];

fn shapes() -> Vec<Shape> {
    let mut v = policy_shapes();
    for be in [false, true] {
        let tag = if be { "be" } else { "le" };
        v.push(Shape {
            name: format!("dng/{tag}"),
            bytes: tiff_shapes::dng(be).bytes,
            expect: Expect::Block,
        });
        v.push(Shape {
            name: format!("jpeg-exif-blob/{tag}"),
            bytes: strip_shapes::full_tiff(be),
            expect: Expect::Block,
        });
    }
    v
}

/// AC7(b): the lines of `lines` whose category the policy removes, by the AC2
/// lookup, as `(group, id, category)`. Under `Gps`, every `GPS` line counts
/// whatever its id. Warnings are not entries.
fn violations(policy: StripPolicy, lines: &[Line]) -> Vec<(String, String, Category)> {
    let spec = policy.spec();
    let mut out = Vec::new();
    for (group, id, name, _) in lines {
        if name == "Warning" {
            continue;
        }
        let kind = match group.as_str() {
            "ExifIFD" => IfdKind::Exif,
            "GPS" => IfdKind::Gps,
            // The strip's lookup for an Interop entry is IFD0's.
            "InteropIFD" => IfdKind::Ifd0,
            _ => continue,
        };
        let tag = id
            .strip_prefix("0x")
            .and_then(|h| u16::from_str_radix(h, 16).ok())
            .unwrap_or_else(|| panic!("an id {id:?} that is not 0xHHHH"));
        if let Some(c) = categorize(kind, tag).filter(|c| spec.contains(*c)) {
            out.push((group.clone(), id.clone(), c));
        }
    }
    if spec.contains(Category::Gps) {
        for (group, id, name, _) in lines {
            if group == "GPS"
                && name != "Warning"
                && !out.iter().any(|o| &o.0 == group && &o.1 == id)
            {
                out.push((group.clone(), id.clone(), Category::Gps));
            }
        }
    }
    out
}

fn is_policy(o: &exif_core::write::Omission) -> bool {
    matches!(o.reason(), OmitReason::Policy { .. })
}

struct Case {
    n: usize,
    name: String,
    /// `(file name, policy, cross, the plan's omitted entries, its Policy-less
    /// omitted entries)` of every placed file.
    placed: Vec<Placed>,
}

struct Placed {
    file: String,
    policy: StripPolicy,
    cross: bool,
    omitted: BTreeSet<(String, String)>,
    omitted_less_policy: BTreeSet<(String, String)>,
    /// SPEC-052: the plan's Exif IFD, read from the written block at
    /// `exif_position()` in the plan's byte order, has count 0, or count 1 with
    /// tag 0xA005 (an Exif IFD the policy emptied).
    emptied: bool,
    /// The file offset of the Exif IFD's entry count (`8 + exif_position()`).
    exif_count_at: Option<usize>,
    /// The plan's byte order, and the placed file's bytes (for the mutated copies).
    be: bool,
    bytes: Vec<u8>,
}

/// SPEC-052: the two shapes built so that a preset empties their Exif IFD. Used
/// only as a vacuity check in `live`: exactly 32 emptied files come from them, so
/// the 56 emptied files cannot all be the DNG's and the blob's.
fn is_emptied_shape(name: &str) -> bool {
    name.starts_with("policy/exif-emptied")
}

/// SPEC-052: is the Exif IFD at `pos` in `block` one a policy emptied: no entry,
/// or only 0xA005?
fn is_emptied(block: &[u8], pos: Option<u32>, be: bool) -> bool {
    let Some(pos) = pos.map(|p| p as usize) else {
        return false;
    };
    let u16_at = |at: usize| -> Option<u16> {
        let b: [u8; 2] = block.get(at..at + 2)?.try_into().ok()?;
        Some(if be {
            u16::from_be_bytes(b)
        } else {
            u16::from_le_bytes(b)
        })
    };
    match u16_at(pos) {
        Some(0) => true,
        Some(1) => u16_at(pos + 2) == Some(0xA005),
        _ => false,
    }
}

fn omitted_less_policy(p: &ExifBlock<'_>) -> BTreeSet<(String, String)> {
    let kept: Vec<_> = p
        .omissions()
        .iter()
        .filter(|o| !is_policy(o))
        .copied()
        .collect();
    omitted_of(&kept)
}

#[test]
fn placed_policy_block_reads_as_source_less_omissions_in_exiftool() {
    live("placed_policy_block_reads_as_source_less_omissions_in_exiftool");
}

/// The three tests share nothing: each runs ExifTool itself, in a scratch
/// directory of its own (they run in parallel).
fn run(label: &str) -> (Vec<Case>, BTreeMap<String, Vec<Line>>) {
    let scratch = Scratch::new(label);
    let mut cases: Vec<Case> = Vec::new();
    let mut files_by_case: Vec<Vec<String>> = Vec::new();
    for s in shapes() {
        let n = cases.len();
        let mut files = vec![format!("{n:04}_src.tif")];
        std::fs::write(scratch.0.join(&files[0]), &s.bytes).expect("write source");
        let mut placed = Vec::new();
        let own = exif_block(&s.bytes, &BlockOptions::new()).expect("a block");
        let src_order = own.byte_order();
        for cross in [false, true] {
            let order = match (cross, src_order) {
                (false, o) => o,
                (true, ByteOrder::Big) => ByteOrder::Little,
                (true, _) => ByteOrder::Big,
            };
            for policy in StripPolicy::PRESETS {
                let plan = exif_block(
                    &s.bytes,
                    &BlockOptions::new()
                        .with_policy(policy)
                        .with_byte_order(order),
                )
                .unwrap_or_else(|e| panic!("{} {policy:?}: {e}", s.name));
                let block = plan.write(8).unwrap_or_else(|e| panic!("{}: {e}", s.name));
                let file = format!(
                    "{n:04}_{}_{}.tif",
                    if cross { "other" } else { "same" },
                    policy.name()
                );
                let be = plan.byte_order() == ByteOrder::Big;
                let bytes = place(be, 8, &block, plan.exif_position(), plan.gps_position());
                std::fs::write(scratch.0.join(&file), &bytes).expect("write placed");
                files.push(file.clone());
                placed.push(Placed {
                    file,
                    policy,
                    cross,
                    omitted: omitted_of(plan.omissions()),
                    omitted_less_policy: omitted_less_policy(&plan),
                    emptied: is_emptied(&block, plan.exif_position(), be),
                    exif_count_at: plan.exif_position().map(|p| 8 + p as usize),
                    be,
                    bytes,
                });
            }
        }
        files_by_case.push(files);
        cases.push(Case {
            n,
            name: s.name.clone(),
            placed,
        });
    }
    // One ExifTool run per shape (its source and its ten placed files), on a few
    // threads, each with a time limit.
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get().min(8));
    let results: Vec<(usize, Result<String, String>, Result<BatchCheck, String>)> =
        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..workers)
                .map(|w| {
                    let (files_by_case, dir, cases) = (&files_by_case, &scratch.0, &cases);
                    scope.spawn(move || {
                        files_by_case
                            .iter()
                            .enumerate()
                            .skip(w)
                            .step_by(workers)
                            .map(|(n, files)| {
                                let paths: Vec<_> = files.iter().map(|f| dir.join(f)).collect();
                                let Some((last, rest)) = paths.split_last() else {
                                    return (
                                        n,
                                        Err("no files".to_string()),
                                        Err("no files".to_string()),
                                    );
                                };
                                // SPEC-077: every file read as its expected type, first.
                                let checked =
                                    exif_block_records::check_live_batch(&cases[n].name, &paths);
                                let r = read_block_text(|selectors| {
                                    let mut a = selectors.to_vec();
                                    a.extend(rest.iter().map(|p| p.display().to_string()));
                                    tools::run_tool_with_limit(
                                        "exiftool",
                                        &a,
                                        last,
                                        Duration::from_secs(60),
                                    )
                                    .map(|o| o.stdout)
                                    .map_err(|e| format!("{e:?}"))
                                });
                                (n, r, checked)
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().expect("worker"))
                .collect()
        });
    let mut listed: BTreeMap<String, Vec<Line>> = BTreeMap::new();
    let mut read_checked = 0usize;
    for (n, r, checked) in results {
        match checked {
            Ok(c) => {
                read_checked += c.checked;
                // No policy file or source is a `no-ifd0` shape: no row is used.
                assert!(
                    c.by_row.is_empty(),
                    "shape {n} {}: passed through an EXIF_BLOCK_READ_FAILS row: {:?}",
                    cases[n].name,
                    c.by_row
                );
            }
            Err(e) => panic!("shape {n} {}: {e}", cases[n].name),
        }
        match r {
            Ok(text) => listed.extend(listing(&text)),
            Err(e) => panic!("shape {n} {}: exiftool: {e}", cases[n].name),
        }
    }
    let written: usize = files_by_case.iter().map(Vec::len).sum();
    assert_eq!(read_checked, written, "files given to the read check");
    (cases, listed)
}

fn reading<'a>(listed: &'a BTreeMap<String, Vec<Line>>, file: &str) -> &'a [Line] {
    listed
        .get(file)
        .unwrap_or_else(|| panic!("no listing for {file}"))
}

fn live(test: &str) {
    if !live_gate(test) {
        return;
    }
    let (cases, listed) = run("block-policy-live-a");
    let (mut judged, mut with_entries, mut checked_b) = (0usize, 0usize, 0usize);
    let (mut emptied, mut emptied_shapes) = (0usize, 0usize);
    let mut failures: Vec<String> = Vec::new();
    for Case { n, name, placed } in &cases {
        let source = reading(&listed, &format!("{n:04}_src.tif"));
        for p in placed {
            let lines = reading(&listed, &p.file);
            judged += 1;
            emptied += usize::from(p.emptied);
            emptied_shapes += usize::from(p.emptied && is_emptied_shape(name));
            with_entries += usize::from(lines.iter().any(|l| l.2 != "Warning"));
            let section = format!(
                "placed {} {} 8",
                if p.cross { "other" } else { "same" },
                p.policy.name()
            );
            // (a)
            if let Err(e) = judge(name, &section, !p.cross, &p.omitted, Some(source), lines) {
                failures.extend(e);
            }
            // (b)
            let v = violations(p.policy, lines);
            checked_b += 1;
            if !v.is_empty() {
                failures.push(format!("{name} {section}: ExifTool prints {v:?}"));
            }
            if p.policy.spec().contains(Category::Gps) {
                assert!(
                    !lines.iter().any(|l| l.0 == "GPS"),
                    "{name} {section}: a GPS line under Gps"
                );
            }
        }
    }
    println!(
        "{} shapes, {judged} placed files judged ({with_entries} with an entry), {checked_b} category checks, {emptied} emptied Exif IFDs",
        cases.len()
    );
    assert!(
        failures.is_empty(),
        "{} failures:\n{failures:#?}",
        failures.len()
    );
    assert_eq!(judged, cases.len() * 10);
    // SPEC-052: the two new shapes, 2 x 2 source orders x 2 build orders x 4
    // presets; plus the DNG and the JPEG blob under 3 presets (24).
    assert_eq!(
        emptied_shapes, 32,
        "emptied Exif IFDs of the two new shapes"
    );
    assert_eq!(emptied, 56, "emptied Exif IFDs");
    assert!(
        with_entries >= judged / 2,
        "{with_entries} files printed an entry"
    );
}

/// AC7(i): the judge goes red when it is given the omissions less the `Policy`
/// ones, for each preset, on the policy shape (the control is the full set, which
/// passes).
#[test]
fn policy_judge_is_red_without_the_policy_omissions() {
    let test = "policy_judge_is_red_without_the_policy_omissions";
    if !live_gate(test) {
        return;
    }
    let (cases, listed) = run("block-policy-live-i");
    let mut red = 0usize;
    for Case { n, name, placed } in cases
        .iter()
        .filter(|c| c.name.starts_with("policy/every-category"))
    {
        let source = reading(&listed, &format!("{n:04}_src.tif"));
        for p in placed.iter().filter(|p| !p.cross) {
            let lines = reading(&listed, &p.file);
            let section = format!("placed same {} 8", p.policy.name());
            // The control: with the library's omissions the judge passes.
            judge(name, &section, true, &p.omitted, Some(source), lines)
                .unwrap_or_else(|e| panic!("control {name} {section}: {e:?}"));
            let err = judge(
                name,
                &section,
                true,
                &p.omitted_less_policy,
                Some(source),
                lines,
            )
            .expect_err("the judge must fail without the Policy omissions");
            assert!(
                err.iter().any(|m| m.contains("entries differ")),
                "{name} {section}: {err:?}"
            );
            red += 1;
        }
    }
    println!("{red} presets x orders shown red (2 source orders x 5 presets)");
    assert_eq!(red, 10);
}

/// AC7(ii): check (b), run on the SOURCE's reading, reports exactly the tag
/// categories each preset holds, so it can see each of them.
#[test]
fn policy_category_check_sees_every_tag_category_in_the_source() {
    let test = "policy_category_check_sees_every_tag_category_in_the_source";
    if !live_gate(test) {
        return;
    }
    let (cases, listed) = run("block-policy-live-ii");
    let mut seen = 0usize;
    for Case { n, name, .. } in cases
        .iter()
        .filter(|c| c.name.starts_with("policy/every-category"))
    {
        let source = reading(&listed, &format!("{n:04}_src.tif"));
        let mut by_preset: Vec<(String, usize)> = Vec::new();
        for policy in StripPolicy::PRESETS {
            let spec = policy.spec();
            let got: BTreeSet<String> = violations(policy, source)
                .into_iter()
                .filter(|v| TAG_CATEGORIES.contains(&v.2))
                .map(|v| v.2.name().to_string())
                .collect();
            let want: BTreeSet<String> = TAG_CATEGORIES
                .iter()
                .filter(|c| spec.contains(**c))
                .map(|c| c.name().to_string())
                .collect();
            assert_eq!(got, want, "{name} {}", policy.name());
            assert!(!want.is_empty());
            seen += want.len();
            by_preset.push((policy.name().to_string(), want.len()));
        }
        println!("{name}: categories seen per preset {by_preset:?}");
    }
    assert_eq!(seen, 2 * (1 + 2 + 6 + 8 + 8), "{seen}");
}

/// SPEC-052 AC3, red-proof (iii): on every emptied placed file built in the
/// source's order (16 of the two new shapes and 12 of the DNG and the blob), the judge passes with the library's omissions (the control)
/// and fails with `entries differ` when given the omissions less the `Policy`
/// ones, so the check sees the omissions of an emptied Exif IFD.
#[test]
fn policy_judge_is_red_on_an_emptied_exif_ifd_without_the_policy_omissions() {
    let test = "policy_judge_is_red_on_an_emptied_exif_ifd_without_the_policy_omissions";
    if !live_gate(test) {
        return;
    }
    let (cases, listed) = run("block-policy-live-iii");
    let mut red = 0usize;
    for Case { n, name, placed } in &cases {
        let source = reading(&listed, &format!("{n:04}_src.tif"));
        for p in placed.iter().filter(|p| p.emptied && !p.cross) {
            let lines = reading(&listed, &p.file);
            let section = format!("placed same {} 8", p.policy.name());
            judge(name, &section, true, &p.omitted, Some(source), lines)
                .unwrap_or_else(|e| panic!("control {name} {section}: {e:?}"));
            let err = judge(
                name,
                &section,
                true,
                &p.omitted_less_policy,
                Some(source),
                lines,
            )
            .expect_err("the judge must fail without the Policy omissions");
            assert!(
                err.iter().any(|m| m.contains("entries differ")),
                "{name} {section}: {err:?}"
            );
            red += 1;
        }
    }
    println!("{red} emptied files shown red (16 of the new shapes + 12 of the DNG and the blob)");
    assert_eq!(red, 28);
}

/// SPEC-052 AC4, red-proof (iv): a copy of each emptied placed file (56: 32 of the two new shapes, 24 of the DNG and the blob) with the
/// Exif IFD's entry count raised by 2 makes ExifTool warn, so the judge, given
/// the library's omissions, fails with a `new warning`.
///
/// Residual, measured at design: raising the count by 1 printed no warning in any
/// of the 16 emptied files of the two new shapes measured, so ExifTool cannot see an off-by-one count in an emptied
/// IFD. The unit tests and the fuzz readback guard that with the crate's own
/// walk; this test does not try to cover it.
#[test]
fn policy_judge_is_red_on_a_malformed_emptied_exif_ifd() {
    let test = "policy_judge_is_red_on_a_malformed_emptied_exif_ifd";
    if !live_gate(test) {
        return;
    }
    let (cases, listed) = run("block-policy-live-iv");
    let scratch = Scratch::new("block-policy-live-iv-copies");
    let (mut red, mut read_checked) = (0usize, 0usize);
    for Case { n, name, placed } in &cases {
        let emptied: Vec<&Placed> = placed.iter().filter(|p| p.emptied).collect();
        if emptied.is_empty() {
            continue;
        }
        let mut paths = Vec::new();
        for p in &emptied {
            let at = p.exif_count_at.expect("an emptied file has an Exif IFD");
            let mut bytes = p.bytes.clone();
            let count: [u8; 2] = bytes[at..at + 2].try_into().expect("a count");
            let raised = if p.be {
                u16::from_be_bytes(count) + 2
            } else {
                u16::from_le_bytes(count) + 2
            };
            bytes[at..at + 2].copy_from_slice(&if p.be {
                raised.to_be_bytes()
            } else {
                raised.to_le_bytes()
            });
            let path = scratch.0.join(&p.file);
            std::fs::write(&path, bytes).expect("write copy");
            paths.push(path);
        }
        let (last, rest) = paths.split_last().expect("a copy");
        // SPEC-077: the copies are read as `tif` with no error, first.
        let c = exif_block_records::check_live_batch(name, &paths)
            .unwrap_or_else(|e| panic!("shape {n} {name}: {e}"));
        assert_eq!(c.checked, paths.len(), "shape {n} {name}: files checked");
        assert!(c.by_row.is_empty(), "shape {n} {name}: {:?}", c.by_row);
        read_checked += c.checked;
        let text = read_block_text(|selectors| {
            let mut a = selectors.to_vec();
            a.extend(rest.iter().map(|p| p.display().to_string()));
            tools::run_tool_with_limit("exiftool", &a, last, Duration::from_secs(60))
                .map(|o| o.stdout)
                .map_err(|e| format!("{e:?}"))
        })
        .unwrap_or_else(|e| panic!("shape {n} {name}: exiftool: {e}"));
        let copies = listing(&text);
        let source = reading(&listed, &format!("{n:04}_src.tif"));
        for p in emptied {
            let lines = reading(&copies, &p.file);
            let section = format!(
                "malformed {} {} 8",
                if p.cross { "other" } else { "same" },
                p.policy.name()
            );
            let err = judge(name, &section, !p.cross, &p.omitted, Some(source), lines)
                .expect_err("the judge must fail on a malformed emptied Exif IFD");
            assert!(
                err.iter().any(|m| m.contains("new warning")),
                "{name} {section}: {err:?}"
            );
            red += 1;
        }
    }
    println!("{red} malformed emptied files shown red");
    assert_eq!(red, 56);
    assert_eq!(read_checked, 56, "files given to the read check");
}
