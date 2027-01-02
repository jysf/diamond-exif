//! SPEC-044 AC4: stripping changes no byte, record or refusal.
//!
//! Every seed of the four `rewrite_*` fuzz corpora (the first byte of each is
//! the fuzz policy selector and is dropped) is stripped under each of the five
//! presets. For each corpus and preset, `format!("{name}\0{result:?}\n")` of
//! every seed, in sorted seed-name order, is folded into a 64-bit FNV-1a
//! digest. The 20 digests and the Ok and Err counts are compared with
//! `tests/golden/strip-digests.txt`, which was blessed once from the writer as
//! it was before SPEC-044 (the red commit). The `Debug` of the result covers
//! the output bytes, every removal, patch, entry and scrub record, and every
//! refusal.
//!
//! The file is written, and the test then fails so a blessed run is never
//! mistaken for a pass, only with `DIAMOND_EXIF_BLESS_STRIP_DIGESTS=1`. Do not
//! re-bless it: a changed digest is a finding, not a file to refresh. SPEC-095
//! re-blessed 5 lines, because it changes what the writer refuses and adds
//! seeds; it accounts for each.

use exif_core::{strip, StripPolicy};
use std::fmt::Write as _;
use std::path::PathBuf;

const CORPORA: [&str; 4] = [
    "rewrite_jpeg",
    "rewrite_tiff",
    "rewrite_png",
    "rewrite_webp",
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn golden_path() -> PathBuf {
    root().join("tests/golden/strip-digests.txt")
}

fn fnv1a(state: &mut u64, bytes: &[u8]) {
    for b in bytes {
        *state ^= u64::from(*b);
        *state = state.wrapping_mul(0x0000_0100_0000_01b3);
    }
}

/// One line per corpus and preset: `corpus preset digest ok=N err=M`.
fn digest_lines() -> String {
    let mut out = String::new();
    for corpus in CORPORA {
        let dir = root().join("fuzz/seeds").join(corpus);
        let mut seeds: Vec<(String, Vec<u8>)> = std::fs::read_dir(&dir)
            .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
            .map(|entry| {
                let path = entry.unwrap().path();
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                (name, std::fs::read(&path).unwrap())
            })
            .collect();
        seeds.sort();
        assert!(!seeds.is_empty(), "{corpus} has no seeds");
        for policy in StripPolicy::PRESETS {
            let mut state: u64 = 0xcbf2_9ce4_8422_2325;
            let (mut ok, mut err) = (0usize, 0usize);
            for (name, bytes) in &seeds {
                let candidate = bytes.get(1..).unwrap_or(&[]);
                let result = strip(candidate, policy);
                if result.is_ok() {
                    ok += 1;
                } else {
                    err += 1;
                }
                fnv1a(&mut state, format!("{name}\0{result:?}\n").as_bytes());
            }
            writeln!(out, "{corpus} {policy:?} {state:016x} ok={ok} err={err}").unwrap();
        }
    }
    out
}

/// `Ok` when every line of `actual` equals the line of `golden`; otherwise the
/// first difference, naming the corpus and the preset.
fn compare(golden: &str, actual: &str) -> Result<(), String> {
    let (g, a): (Vec<&str>, Vec<&str>) = (golden.lines().collect(), actual.lines().collect());
    if g.len() != a.len() {
        return Err(format!("{} golden lines, {} actual", g.len(), a.len()));
    }
    for (want, got) in g.iter().zip(&a) {
        if want != got {
            let mut parts = want.split(' ');
            let (corpus, preset) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
            return Err(format!(
                "{corpus} under {preset}: golden `{want}`, actual `{got}`"
            ));
        }
    }
    Ok(())
}

#[test]
fn strip_output_and_records_match_the_golden_digests() {
    let actual = digest_lines();
    if std::env::var_os("DIAMOND_EXIF_BLESS_STRIP_DIGESTS").is_some_and(|v| v == "1") {
        std::fs::write(golden_path(), &actual).unwrap();
        panic!(
            "blessed {}; run again without the variable",
            golden_path().display()
        );
    }
    let golden = std::fs::read_to_string(golden_path()).unwrap();
    assert_eq!(golden.lines().count(), 20, "the golden file holds 20 lines");
    if let Err(diff) = compare(&golden, &actual) {
        panic!("the strip output changed: {diff}");
    }
}

#[test]
fn red_proof_a_changed_digest_is_reported() {
    let golden = std::fs::read_to_string(golden_path()).unwrap();
    // Change one hex digit of the digest of `rewrite_png` under `AllPii`.
    let tampered: String = golden
        .lines()
        .map(|line| {
            if line.starts_with("rewrite_png AllPii ") {
                let mut parts: Vec<String> = line.split(' ').map(str::to_owned).collect();
                let digest = parts.get_mut(2).unwrap();
                let first = digest.remove(0);
                digest.insert(0, if first == '0' { '1' } else { '0' });
                format!("{}\n", parts.join(" "))
            } else {
                format!("{line}\n")
            }
        })
        .collect();
    assert_ne!(tampered, golden);
    let err = compare(&tampered, &golden).unwrap_err();
    assert!(
        err.contains("rewrite_png under AllPii"),
        "the mismatch names the corpus and the preset: {err}"
    );
    assert!(compare(&golden, &golden).is_ok());
}
