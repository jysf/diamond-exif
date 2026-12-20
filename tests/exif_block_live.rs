//! SPEC-025, AC9(a): ExifTool reads the placed block as it reads the source.
//!
//! For every fixture the builder does not refuse (the AC10 grid, a DNG and a
//! JPEG's Exif TIFF blob, in both byte orders), at bases 8 and 1000: the block
//! is placed by the test placer (`tests/support/exif_block_place.rs`), ExifTool
//! reads the source and the placed file for the three block IFDs
//! (`-a -G1 -s -n -H -u -Warning -ExifIFD:All -GPS:All -InteropIFD:All`), and
//! the two must agree, less the entries in `omissions()`. The placed file must
//! print no warning the source did not print. The judge, its selectors and its
//! pins are `tests/support/exif_block_judge.rs`, shared with the replay test
//! and the recorder (SPEC-026); this file only builds, places and runs.
//!
//! The judge is ExifTool's reading of the builder's OUTPUT (the SPEC-037
//! lesson), not the library's own self-check. The recorded and red-proofed
//! form is `tests/exif_block_oracle.rs` (SPEC-026). Live only: without
//! ExifTool the test prints `SKIP` and passes, unless
//! `DIAMOND_EXIF_REQUIRE_ORACLE=1`. ExifTool is run, never read or linked.
//!
//! One shape's source is never given to ExifTool (a SubIFD cycle it recurses on
//! without bound); see `SOURCE_NOT_RUN` in the judge.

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

use exif_block_judge::{judge, listing, omitted_of, read_block_text, source_not_run, Line};
use exif_block_place::place;
use exif_block_records::BatchCheck;
use exif_block_shapes::{grid, order_shapes, Expect, Shape};
use exif_core::reader::ByteOrder;
use exif_core::write::{exif_block, BlockOptions};
use sweep::{live_gate, Scratch};

/// One shape: index, name, the files written for it, the omitted entries.
struct Case {
    n: usize,
    name: String,
    files: Vec<(String, Vec<u8>)>,
    omitted: BTreeSet<(String, String)>,
}

fn all_shapes() -> Vec<Shape> {
    let mut v = grid();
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

#[test]
fn placed_block_reads_as_source_in_exiftool() {
    live("placed_block_reads_as_source_in_exiftool", false);
}

/// SPEC-041, AC9(a): the same judge over the block built in the OTHER byte
/// order, both directions (every shape is built in both source orders, so
/// asking for the opposite of each source's own order covers a big-endian
/// source to little-endian and the reverse). The omissions now include the
/// `ByteOrder` ones; a value that converted must read as the source's.
#[test]
fn placed_cross_order_block_reads_as_source_in_exiftool() {
    live("placed_cross_order_block_reads_as_source_in_exiftool", true);
}

fn live(test: &str, cross: bool) {
    if !live_gate(test) {
        return;
    }
    let scratch = Scratch::new(if cross {
        "block-live-cross"
    } else {
        "block-live"
    });
    // One directory, one ExifTool run: `<n>_src`, `<n>_b8`, `<n>_b1000`.
    let mut cases: Vec<Case> = Vec::new();
    // SPEC-026 AC1: both runs compare `order_shapes()` too, and read with
    // `-u` so ExifTool prints the tags it has no name for.
    let mut shapes = all_shapes();
    shapes.extend(order_shapes());
    let mut converted = 0usize;
    for s in shapes {
        if s.expect != Expect::Block {
            continue;
        }
        let own = exif_block(&s.bytes, &BlockOptions::new())
            .unwrap_or_else(|e| panic!("{}: expected a block, got {e}", s.name));
        let plan = if cross {
            let other = match own.byte_order() {
                ByteOrder::Big => ByteOrder::Little,
                _ => ByteOrder::Big,
            };
            let p = exif_block(&s.bytes, &BlockOptions::new().with_byte_order(other))
                .unwrap_or_else(|e| panic!("{} in {other:?}: {e}", s.name));
            assert_ne!(p.byte_order(), p.source_byte_order(), "{}", s.name);
            converted += usize::from(!p.is_empty());
            p
        } else {
            own
        };
        let be = plan.byte_order() == ByteOrder::Big;
        let n = cases.len();
        let mut files = Vec::new();
        if source_not_run(&s.name).is_none() {
            files.push((format!("{n:04}_src.tif"), s.bytes.clone()));
        }
        for base in [8u32, 1000] {
            let block = plan
                .write(base)
                .unwrap_or_else(|e| panic!("{} at {base}: {e}", s.name));
            files.push((
                format!("{n:04}_b{base}.tif"),
                place(be, base, &block, plan.exif_position(), plan.gps_position()),
            ));
        }
        // The omitted entries, as ExifTool names them: (group, id).
        let omitted = omitted_of(plan.omissions());
        for (name, bytes) in &files {
            std::fs::write(scratch.0.join(name), bytes).expect("write file");
        }
        cases.push(Case {
            n,
            name: s.name.clone(),
            files,
            omitted,
        });
    }

    // One ExifTool run per shape (its three files), spread over a few threads:
    // a hostile source must not be able to take the rest of the batch with it.
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get().min(8));
    let results: Vec<(usize, Result<String, String>, Result<BatchCheck, String>)> =
        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..workers)
                .map(|w| {
                    let (cases, dir) = (&cases, &scratch.0);
                    scope.spawn(move || {
                        cases
                            .iter()
                            .skip(w)
                            .step_by(workers)
                            .map(|Case { n, name, files, .. }| {
                                let paths: Vec<_> =
                                    files.iter().map(|(name, _)| dir.join(name)).collect();
                                let Some((last, rest)) = paths.split_last() else {
                                    return (
                                        *n,
                                        Err("no files".to_string()),
                                        Err("no files".to_string()),
                                    );
                                };
                                // The judge's selectors, and a second `-j -b` run when
                                // the listing holds an undecoded value (SPEC-050).
                                // SPEC-077: ExifTool must have read every file as its
                                // expected type before the listing is judged.
                                let checked = exif_block_records::check_live_batch(name, &paths);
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
                                (*n, r, checked)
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
    let mut run_failures: Vec<String> = Vec::new();
    // SPEC-077: the files the read-succeeded check covered, and those that
    // passed only through an `EXIF_BLOCK_READ_FAILS` row.
    let (mut read_checked, mut by_row) = (0usize, Vec::<String>::new());
    for (n, r, checked) in results {
        match checked {
            Ok(c) => {
                read_checked += c.checked;
                by_row.extend(c.by_row);
            }
            Err(e) => run_failures.push(format!("shape {n} {}: {e}", cases[n].name)),
        }
        match r {
            Ok(text) => listed.extend(listing(&text)),
            Err(e) => run_failures.push(format!("shape {n} {}: exiftool: {e}", cases[n].name)),
        }
    }
    assert!(run_failures.is_empty(), "{run_failures:#?}");
    // Every file written was checked, and exactly the two `no-ifd0` sources
    // passed through their table rows.
    let written: usize = cases.iter().map(|c| c.files.len()).sum();
    assert_eq!(read_checked, written, "files given to the read check");
    by_row.sort();
    assert_eq!(
        by_row,
        ["no-ifd0/be source", "no-ifd0/le source"],
        "files that passed through an EXIF_BLOCK_READ_FAILS row"
    );

    let mut failures: Vec<String> = Vec::new();
    let (mut compared, mut with_entries) = (0usize, 0usize);
    let (order, same_order) = if cross {
        ("other", false)
    } else {
        ("same", true)
    };
    for Case {
        n, name, omitted, ..
    } in &cases
    {
        let read = |suffix: &str| -> Vec<Line> {
            listed
                .get(&format!("{n:04}_{suffix}.tif"))
                .cloned()
                .unwrap_or_else(|| panic!("no listing for {n:04}_{suffix}.tif"))
        };
        let source = source_not_run(name).is_none().then(|| read("src"));
        for base in [8u32, 1000] {
            let placed = read(&format!("b{base}"));
            compared += 1;
            with_entries += usize::from(placed.iter().any(|l| l.2 != "Warning"));
            if let Err(e) = judge(
                name,
                &format!("placed {order} {base}"),
                same_order,
                omitted,
                source.as_deref(),
                &placed,
            ) {
                failures.extend(e);
            }
        }
    }
    println!(
        "{} shapes, {} placed files compared with ExifTool, {} with at least one entry",
        cases.len(),
        compared,
        with_entries
    );
    assert!(
        failures.is_empty(),
        "{} failures:\n{:#?}",
        failures.len(),
        failures
    );
    // SPEC-026 AC1: both runs now cover `order_shapes()` too (976 shapes and
    // 1,952 placed files at design; 1,660 with an entry in the same order).
    assert!(cases.len() > 900, "{} shapes", cases.len());
    assert_eq!(compared, cases.len() * 2);
    assert!(with_entries > 1500, "{with_entries} files printed an entry");
    if cross {
        println!("{converted} non-empty cross-order blocks");
        assert!(converted > 200, "{converted} non-empty cross-order blocks");
    }
}

// ── SPEC-077: the live batch is checked read-succeeded ─────────────────────
//
// Each batch of files `read_block_text` reads is also given to
// `exif_block_records::check_live_batch` (one `exiftool -T -FileName
// -FileTypeExtension -Error` run over the same paths), so the judge cannot
// pass a file ExifTool did not read as its expected type. The red tests drive
// the helper directly.

/// A valid TIFF source: the first buildable grid shape.
fn plain_tif() -> Vec<u8> {
    grid()
        .into_iter()
        .find(|s| s.expect == Expect::Block)
        .expect("a buildable grid shape")
        .bytes
}

/// Writes `files` (name, bytes) into a scratch directory and runs the batch
/// helper over them, in the order given.
fn check_batch(
    test: &str,
    shape: &str,
    files: &[(&str, &[u8])],
) -> Result<exif_block_records::BatchCheck, String> {
    let scratch = Scratch::new(test);
    let paths: Vec<_> = files
        .iter()
        .map(|(name, bytes)| {
            let p = scratch.0.join(name);
            std::fs::write(&p, bytes).expect("write file");
            p
        })
        .collect();
    exif_block_records::check_live_batch(shape, &paths)
}

/// A red test: the batch must fail, naming the shape, the section and `what`.
fn batch_fails(test: &str, shape: &str, files: &[(&str, &[u8])], section: &str, what: &str) {
    if !live_gate(test) {
        return;
    }
    let Err(e) = check_batch(test, shape, files) else {
        panic!("{test}: the batch check passed a bad reading");
    };
    assert!(e.contains("exif_block_read:"), "{test}: {e}");
    assert!(e.contains(&format!("{shape} {section}")), "{test}: {e}");
    assert!(e.contains(what), "{test}: no {what:?} in: {e}");
}

#[test]
fn red_live_batch_source_plain_text() {
    let tif = plain_tif();
    batch_fails(
        "red_live_batch_source_plain_text",
        "grid/sample",
        &[
            ("0000_src.tif", b"This is plain text, not a TIFF.\n"),
            ("0000_b8.tif", &tif),
            ("0000_b1000.tif", &tif),
        ],
        "source",
        "txt",
    );
}

#[test]
fn red_live_batch_placed_random_bytes() {
    let tif = plain_tif();
    // 256 fixed pseudo-random bytes (an LCG), so the file never changes.
    let mut x: u32 = 0x1234_5678;
    let bytes: Vec<u8> = (0..256)
        .map(|_| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            x.to_be_bytes()[0]
        })
        .collect();
    batch_fails(
        "red_live_batch_placed_random_bytes",
        "grid/sample",
        &[
            ("0000_src.tif", &tif),
            ("0000_b8.tif", &tif),
            ("0000_b1000.tif", &bytes),
        ],
        "b1000",
        "File format error",
    );
}

#[test]
fn red_live_batch_dng_source_as_tif() {
    let tif = plain_tif();
    let test = "red_live_batch_dng_source_as_tif";
    if !live_gate(test) {
        return;
    }
    // The control: a real `dng/le` source reads as `dng`.
    let dng = tiff_shapes::dng(false).bytes;
    let control = check_batch(
        test,
        "dng/le",
        &[("0000_src.tif", &dng), ("0000_b8.tif", &tif)],
    );
    let control = control.unwrap_or_else(|e| panic!("{test}: the control must pass: {e}"));
    assert_eq!(control.checked, 2, "{test}: files checked");
    assert!(control.by_row.is_empty(), "{test}: {:?}", control.by_row);
    batch_fails(
        test,
        "dng/le",
        &[("0000_src.tif", &tif), ("0000_b8.tif", &tif)],
        "source",
        "\"dng\"",
    );
}

#[test]
fn red_live_batch_missing_row() {
    let test = "red_live_batch_missing_row";
    if !live_gate(test) {
        return;
    }
    let tif = plain_tif();
    let scratch = Scratch::new(test);
    let paths: Vec<_> = ["0000_src.tif", "0000_b8.tif"]
        .iter()
        .map(|n| {
            let p = scratch.0.join(n);
            std::fs::write(&p, &tif).expect("write file");
            p
        })
        .collect();
    // ExifTool's rows for the source only; the placed file has none.
    let evidence = exif_block_records::evidence_run(&paths[..1]).expect("evidence run");
    let Err(e) = exif_block_records::check_batch_evidence("grid/sample", &paths, &evidence) else {
        panic!("{test}: a file with no evidence row passed");
    };
    assert!(e.contains("exif_block_read:"), "{test}: {e}");
    assert!(e.contains("grid/sample b8"), "{test}: {e}");
    assert!(e.contains("no row"), "{test}: {e}");
}

/// The control: a `no-ifd0` source ExifTool cannot read passes by its
/// `EXIF_BLOCK_READ_FAILS` row, and is counted as having done so.
#[test]
fn live_batch_no_ifd0_source_passes_by_its_row() {
    let test = "live_batch_no_ifd0_source_passes_by_its_row";
    if !live_gate(test) {
        return;
    }
    let tif = plain_tif();
    let shape = grid()
        .into_iter()
        .find(|s| s.name == "no-ifd0/le")
        .expect("the no-ifd0/le shape");
    let scratch = Scratch::new(test);
    let files = [("0000_src.tif", &shape.bytes), ("0000_b8.tif", &tif)];
    let paths: Vec<_> = files
        .iter()
        .map(|(name, bytes)| {
            let p = scratch.0.join(name);
            std::fs::write(&p, bytes).expect("write file");
            p
        })
        .collect();
    let c = exif_block_records::check_live_batch("no-ifd0/le", &paths).expect("passes by its row");
    assert_eq!(c.checked, 2);
    assert_eq!(c.by_row, vec!["no-ifd0/le source".to_string()]);
}
