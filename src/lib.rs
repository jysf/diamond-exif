//! `exif-core`: a panic-free, pure-Rust, zero-copy EXIF/XMP/IPTC/ICC metadata
//! reader, privacy auditor and stripper. Pre-release: the API may change between
//! `0.2.0-alpha.N` versions, so pin one exactly.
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
