//! SPEC-045 AC1: a PNG or WebP strip peaks at about twice the input.
//!
//! Each parent test runs this test binary's own `#[ignore]` child under
//! `/usr/bin/time` (`-l` on macOS, `-v` on Linux) and reads the child's peak
//! resident memory with the same parser the CLI tests use. The child builds a
//! 32 MiB image in place (no second full-size buffer, so the builder's own peak
//! does not hide the strip's), strips it and reports the lengths. The peak
//! must stay within 2.5 times the input: the input, the output, and slack.
//! Before SPEC-045 it was about 4.05 times, because check (c) of the verifier
//! copied every kept chunk on both sides.

#[path = "support/cli_tree.rs"]
mod cli_tree;

use exif_core::{strip, StripPolicy};
use std::process::Command;

/// Selects the shape the child builds: `png` or `webp`.
const KIND_VAR: &str = "DIAMOND_EXIF_STRIP_MEMORY_KIND";

/// Bytes of image data in the child's input.
const IMAGE_BYTES: usize = 32 << 20;

/// The most the strip may peak at, in tenths of the input length.
const MAX_TENTHS: u64 = 25;

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in data {
        c ^= u32::from(b);
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
    }
    !c
}

fn png_chunk(v: &mut Vec<u8>, ty: &[u8; 4], data: &[u8]) {
    v.extend_from_slice(&u32::try_from(data.len()).expect("small").to_be_bytes());
    v.extend_from_slice(ty);
    v.extend_from_slice(data);
    let mut td = ty.to_vec();
    td.extend_from_slice(data);
    v.extend_from_slice(&crc32(&td).to_be_bytes());
}

/// A PNG with one `IMAGE_BYTES` `IDAT` and a `tEXt` chunk to remove. The
/// image chunk's CRC is zero: the strip accepts it and computing one over
/// 32 MiB would only slow a debug build.
fn build_png() -> Vec<u8> {
    let n = IMAGE_BYTES;
    let mut v = Vec::with_capacity(n + 200);
    v.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    png_chunk(&mut v, b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0]);
    png_chunk(&mut v, b"tEXt", b"Comment\0hello");
    v.extend_from_slice(&u32::try_from(n).expect("fits").to_be_bytes());
    v.extend_from_slice(b"IDAT");
    v.resize(v.len() + n, 0x55);
    v.extend_from_slice(&0u32.to_be_bytes());
    png_chunk(&mut v, b"IEND", &[]);
    v
}

fn webp_chunk(b: &mut Vec<u8>, code: &[u8; 4], data: &[u8]) {
    b.extend_from_slice(code);
    b.extend_from_slice(&u32::try_from(data.len()).expect("small").to_le_bytes());
    b.extend_from_slice(data);
    if data.len() % 2 == 1 {
        b.push(0);
    }
}

/// A WebP with one `IMAGE_BYTES` `VP8L` and an `XMP ` chunk to remove. The
/// RIFF header is spliced in front of the body in place.
fn build_webp() -> Vec<u8> {
    let n = IMAGE_BYTES;
    let mut body = Vec::with_capacity(n + 200);
    body.extend_from_slice(b"WEBP");
    webp_chunk(&mut body, b"VP8X", &[0x04, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    body.extend_from_slice(b"VP8L");
    body.extend_from_slice(&u32::try_from(n).expect("fits").to_le_bytes());
    body.resize(body.len() + n, 0x55);
    if n % 2 == 1 {
        body.push(0);
    }
    webp_chunk(&mut body, b"XMP ", b"<x:xmpmeta xmlns:x='adobe:ns:meta/'/>");
    let mut head = b"RIFF".to_vec();
    head.extend_from_slice(&u32::try_from(body.len()).expect("fits").to_le_bytes());
    body.splice(0..0, head);
    body
}

/// Run the child for `kind` under `/usr/bin/time` and assert the peak.
fn peak_is_about_twice_the_input(kind: &str) {
    let time = std::path::Path::new("/usr/bin/time");
    if !time.is_file() {
        cli_tree::skip("/usr/bin/time is absent: peak memory cannot be measured");
        return;
    }
    let flag = if cfg!(target_os = "macos") {
        "-l"
    } else {
        "-v"
    };
    let exe = std::env::current_exe().expect("current_exe");
    let out = Command::new(time)
        .arg(flag)
        .arg(exe)
        .args([
            "--ignored",
            "--exact",
            "strip_memory_child",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(KIND_VAR, kind)
        .output()
        .expect("spawn the child under /usr/bin/time");
    // lossy-ok: not ExifTool output (the /usr/bin/time child running our binary)
    let stdout = String::from_utf8_lossy(&out.stdout);
    // lossy-ok: not ExifTool output (the /usr/bin/time child running our binary)
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "child failed:\n{stdout}\n{stderr}");
    let input_len: u64 = stdout
        .lines()
        .find_map(|l| l.split_once("STRIP-MEMORY in=").map(|(_, rest)| rest))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("no length line from the child:\n{stdout}"));
    let Some(peak) = cli_tree::peak_from(&stderr) else {
        panic!("no peak resident size in /usr/bin/time output:\n{stderr}");
    };
    let ratio = peak as f64 / input_len as f64;
    println!("{kind}: input {input_len} peak {peak} ratio {ratio:.2}");
    assert!(
        peak.saturating_mul(10) <= input_len.saturating_mul(MAX_TENTHS),
        "{kind} strip peaked at {peak} bytes, {ratio:.2}x its {input_len}-byte input (limit 2.5x)"
    );
}

#[test]
fn png_strip_peak_memory_is_about_twice_the_input() {
    peak_is_about_twice_the_input("png");
}

#[test]
fn webp_strip_peak_memory_is_about_twice_the_input() {
    peak_is_about_twice_the_input("webp");
}

#[test]
#[ignore = "run by the two peak-memory tests under /usr/bin/time"]
fn strip_memory_child() {
    let kind = std::env::var(KIND_VAR).expect("run by a parent test");
    let (data, policy) = match kind.as_str() {
        "png" => (build_png(), StripPolicy::AllPii),
        "webp" => (build_webp(), StripPolicy::All),
        other => panic!("unknown kind {other}"),
    };
    let stripped = strip(&data, policy).expect("the strip succeeds");
    assert!(!stripped.removals().is_empty(), "something was removed");
    println!(
        "STRIP-MEMORY in={} out={}",
        data.len(),
        stripped.bytes().len()
    );
}
