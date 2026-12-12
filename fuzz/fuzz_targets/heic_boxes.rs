//! Fuzz target for the HEIC box walker (SPEC-060, DEC-025).
//!
//! The blocking constraint `panic-free-library` stated executably: **for every
//! byte string, `Heic::parse` and `Heic::parse_strict` return, and neither
//! panics.** Any answer, including every `Err`, is acceptable. An abort is
//! not.
//!
//! The target also asserts an independent model, in a file included here and
//! shared with `tests/fuzz_layout.rs`: `fuzz/shared/heic_box_invariants.rs`
//! re-derives the walk from the raw bytes (its own box-header reader and its
//! own `iloc`, `infe` and `iref` readers), so the box list, every `meta`'s
//! item IDs and every item's absolute extents are asserted in both directions,
//! with the caps. The walk's own invariants (borrowing, nesting, file order,
//! the trailer) are asserted too.

#![no_main]

use libfuzzer_sys::fuzz_target;

include!("../shared/heic_box_invariants.rs");

fuzz_target!(|data: &[u8]| {
    heic_box_invariants::check(data);
});
