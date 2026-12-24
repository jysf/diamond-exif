//! `exif-core`: a panic-free, pure-Rust, zero-copy EXIF/XMP/IPTC/ICC metadata
//! reader, privacy auditor and stripper. Pre-release: the API may change between
//! `0.2.0-alpha.N` versions, so pin one exactly.
//!
//! # Stability
//!
//! The public API has two tiers (DEC-027). The **stable** tier is the crate-root
//! re-exports and every public item of [`audit`], [`error`], [`policy`], [`report`]
//! and [`mod@write`], plus [`reader::ByteOrder`] and [`tiff::IfdKind`], which
//! their signatures name. While the version is 0.x, a change to a stable item is
//! deliberate and is listed under `### API` in the changelog, and a removal or an
//! incompatible change bumps the minor version. The **unstable** tier is every
//! other public item, in [`heic`], [`jpeg`], [`png`], [`tiff`], [`webp`] and
//! [`reader`]: public for the tests, the command line and callers who accept
//! churn, with no version promise until M2.
//!
//! `api/exif-core.txt` in the repository lists every public item of both tiers,
//! generated from rustdoc JSON, and CI fails on any change to it that does not
//! update that file.
//!
//! # Reading
//!
//! Four containers are read tolerantly, one issue at a time rather than failing
//! the whole file (DEC-001): TIFF ([`tiff`]), JPEG ([`jpeg`]: segments and
//! [`jpeg::read`]), PNG ([`png`], DEC-017: chunks and [`png::read`], DEC-018) and
//! WebP ([`webp`], DEC-019: RIFF chunks and [`webp::read`]). Exif goes through the
//! same TIFF engine in every container. The other regions are located and borrowed
//! from the input, never decoded, and only where the container carries them: the
//! JPEG, PNG and WebP readers locate XMP and ICC; IPTC is located in JPEG and, as
//! a raw-profile text chunk, in PNG, but not in WebP; in TIFF such blocks are
//! ordinary IFD entries.
//!
//! HEIC ([`heic`], DEC-025) is walked tolerantly too, box by box, read-only: the
//! boxes, `ftyp` and the item tables (`iinf`, `iloc`, `iref`) of every `meta`.
//! Its regions, parity with ExifTool and the audit follow in later specs; the
//! audit still reports a HEIC as unsupported.
//!
//! # Auditing
//!
//! [`audit::audit`] sniffs the container and builds a read-only privacy audit of
//! any of the four: an inventory, findings by category and a health summary.
//! [`audit::preview`] shows what each [`StripPolicy`] would remove from that audit,
//! and [`report`] renders audits as text, JSON or CSV. The `exif-audit` binary is
//! the command line over these; it never writes a file.
//!
//! # Stripping
//!
//! [`strip`] and [`sanitize`] (module [`mod@write`]) remove metadata from a JPEG,
//! TIFF, PNG or WebP under a [`StripPolicy`] (five presets in [`policy`], or a
//! custom set of categories). They fail closed: a file that cannot be cut safely
//! is a typed refusal with no bytes, and every output is checked before it is
//! returned. [`write::exif_block`] builds a relocatable Exif, GPS and Interop
//! block for another TIFF writer, at a caller-given base, read back before it is
//! returned (DEC-014, DEC-015).

#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects
)]

pub mod audit;
pub mod error;
pub mod heic;
pub mod jpeg;
pub mod png;
pub mod policy;
pub mod reader;
pub mod report;
pub mod tiff;
pub mod webp;
pub mod write;

pub use error::{Error, Result};
pub use policy::{StripPolicy, StripSpec};
pub use write::{sanitize, strip, StripError, Stripped};
