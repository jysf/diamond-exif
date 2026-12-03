//! SPEC-044 (STAGE-016, review findings #3 and #5): the strip bookkeeping is
//! linear in the records. Each test strips a 64,000-record input built here,
//! and fails if the strip takes 4 s or more in the test (debug) build. Before
//! SPEC-044 the same strips took 28 s (TIFF), 10 s (WebP `LIST`) and 21 s
//! (WebP `XMP `) in a debug build, because every patch, scrub and chunk
//! rescanned every edit or target.
//!
//! The bound is deliberately generous (the linear strip takes well under a
//! second in a debug build); the exact output length and record counts guard
//! correctness. The shapes are the design probe's.

use exif_core::{strip, StripPolicy};
use std::time::{Duration, Instant};

const N: usize = 64_000;
const BOUND: Duration = Duration::from_secs(4);

/// A little-endian TIFF whose IFD0 holds `n` Artist (0x013B) ASCII entries,
/// each an out-of-line 8-byte value (`Jane Do\0`).
fn tiff_out_of_line(n: usize) -> Vec<u8> {
    let ifd_len = 2 + 12 * n + 4;
    let data_at = 8 + ifd_len;
    let mut v = b"II*\0\x08\0\0\0".to_vec();
    v.extend_from_slice(&u16::try_from(n).unwrap().to_le_bytes());
    for i in 0..n {
        v.extend_from_slice(&0x013Bu16.to_le_bytes());
        v.extend_from_slice(&2u16.to_le_bytes());
        v.extend_from_slice(&8u32.to_le_bytes());
        v.extend_from_slice(&u32::try_from(data_at + 8 * i).unwrap().to_le_bytes());
    }
    v.extend_from_slice(&0u32.to_le_bytes());
    for _ in 0..n {
        v.extend_from_slice(b"Jane Do\0");
    }
    v
}

fn riff_chunk(out: &mut Vec<u8>, code: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(code);
    out.extend_from_slice(&u32::try_from(data.len()).unwrap().to_le_bytes());
    out.extend_from_slice(data);
    if data.len() % 2 == 1 {
        out.push(0);
    }
}

fn riff(body: &[u8]) -> Vec<u8> {
    let mut v = b"RIFF".to_vec();
    v.extend_from_slice(&u32::try_from(body.len()).unwrap().to_le_bytes());
    v.extend_from_slice(body);
    v
}

/// A WebP with a `VP8X`, `n` `LIST` chunks and a `VP8L`.
fn webp_list(n: usize) -> Vec<u8> {
    let mut body = b"WEBP".to_vec();
    riff_chunk(&mut body, b"VP8X", &[0x08, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    for _ in 0..n {
        riff_chunk(&mut body, b"LIST", b"INFOIART\x04\0\0\0Jane");
    }
    riff_chunk(&mut body, b"VP8L", &[0x2f, 0, 0, 0, 0]);
    riff(&body)
}

/// A WebP with a `VP8X` that announces XMP, a `VP8L` and `n` `XMP ` chunks.
fn webp_xmp(n: usize) -> Vec<u8> {
    let mut body = b"WEBP".to_vec();
    riff_chunk(&mut body, b"VP8X", &[0x04, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    riff_chunk(&mut body, b"VP8L", &[0x2f, 0, 0, 0, 0]);
    for _ in 0..n {
        riff_chunk(&mut body, b"XMP ", b"<x:xmpmeta/>");
    }
    riff(&body)
}

fn timed(data: &[u8], policy: StripPolicy) -> (exif_core::Stripped, Duration) {
    let started = Instant::now();
    let stripped = strip(data, policy).unwrap();
    (stripped, started.elapsed())
}

#[test]
fn tiff_out_of_line_entries_strip_in_linear_time() {
    let data = tiff_out_of_line(N);
    let (s, elapsed) = timed(&data, StripPolicy::AllPii);
    // No removal: every Artist value is zeroed in place and the table is
    // patched once.
    assert_eq!(s.bytes().len(), data.len());
    assert_eq!(s.removals().len(), 0);
    assert_eq!(s.patches().len(), N + 1);
    assert_eq!(s.scrubs().len(), N);
    assert!(s.scrubs().windows(2).all(|w| w[0].offset < w[1].offset));
    assert!(
        elapsed < BOUND,
        "stripping {N} TIFF entries took {elapsed:?}"
    );
}

#[test]
fn webp_list_chunks_strip_in_linear_time() {
    let data = webp_list(N);
    let (s, elapsed) = timed(&data, StripPolicy::Gps);
    assert_eq!(s.bytes().len(), 44);
    assert_eq!(s.removals().len(), N);
    assert_eq!(s.patches().len(), 1);
    assert_eq!(s.scrubs().len(), 0);
    assert!(
        elapsed < BOUND,
        "stripping {N} LIST chunks took {elapsed:?}"
    );
}

#[test]
fn webp_xmp_chunks_strip_in_linear_time() {
    let data = webp_xmp(N);
    let (s, elapsed) = timed(&data, StripPolicy::All);
    assert_eq!(s.bytes().len(), 44);
    assert_eq!(s.removals().len(), N);
    assert_eq!(s.patches().len(), 2);
    assert_eq!(s.scrubs().len(), 0);
    assert!(elapsed < BOUND, "stripping {N} XMP chunks took {elapsed:?}");
}
