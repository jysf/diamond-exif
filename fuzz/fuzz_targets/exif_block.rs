//! Fuzz target for the Exif block builder (SPEC-025, DEC-014, DEC-015).
//!
//! `exif_core::write::exif_block(source, &options)` then `write(base)`: the
//! first two bytes are the base (`u16`, little-endian, made even; bit 0 asks
//! for the OTHER byte order than the source's, SPEC-041), the third byte chooses
//! the strip policy (SPEC-027: `b % 8`, 0 none, 1 to 5 `StripPolicy::PRESETS`,
//! 6 `Custom` of everything but `Gps`, 7 `Custom` of the empty set), the rest is
//! the source. Each input is planned under a small budget, and under the
//! default when the small one refuses.
//!
//! The invariants live in `fuzz/shared/exif_block_invariants.rs` (included
//! below, and shared with `tests/fuzz_layout.rs`, which shows each guard going
//! red when its bug is planted). The harness has its own placer and reads the
//! placed bytes back with the crate's walk, never with the builder's own code:
//!
//! * no panic, and every refusal is typed (`Source`, `Unbuildable`,
//!   `OverBudget`); `write` never fails on a plan that was made, except a base
//!   inside the TIFF header for a non-empty block;
//! * `write(base)` has length `len()`; positions are even and inside the block;
//! * the placed file parses clean with exactly the IFDs the source has, and its
//!   entries equal the source's less `omissions()`;
//! * every omission names an entry that exists in the source;
//! * two runs give equal bytes and omissions;
//! * (SPEC-041) the plan reports the order asked for and the source's own;
//!   `ByteOrder` is a reason only in cross order; entries equal the source's
//!   decoded each in its own order (the harness applies the CFAPattern and
//!   UNICODE rules itself); the placed file rebuilds to the same block, and
//!   there and back (cross order) gives the block again;
//! * (SPEC-027) with a policy: no entry of a category in the set is left in the
//!   placed file (the AC2 lookup, with the Interop IFD by IFD0's); no GPS IFD
//!   under a set holding `Gps`; the policy build refuses exactly when the
//!   no-policy build does, its non-`Policy` omissions are the no-policy ones and
//!   its `Policy` omissions are the no-policy block's entries in the set; every
//!   `Policy` omission's category is in the set and is its tag's; the empty set
//!   gives the no-policy bytes and omissions.
//!
//! This target CANNOT be run with the default PATH (see `audit.rs`): use
//! `just fuzz-smoke exif_block`. Seeds are written by
//! `cargo run --example fuzz_seeds`.

#![no_main]

use libfuzzer_sys::fuzz_target;

// `exif_block_invariants::check`, shared with `tests/fuzz_layout.rs`.
include!("../shared/exif_block_invariants.rs");

fuzz_target!(|data: &[u8]| {
    exif_block_invariants::check(data);
});
