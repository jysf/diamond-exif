//! TIFF/IFD container reader: bounded, panic-free, cycle-guarded, tolerant.
//!
//! **Unstable until M2 (DEC-027).** This module is public, but its items carry no
//! stability promise: they may change in any 0.x release. `api/exif-core.txt` lists
//! every one, and CI fails on a change that does not update that file.
//! The exception is [`IfdKind`], which is stable because stable signatures name it.
//!
//! This module walks the container and nothing else: it finds the IFDs, reads
//! their entries, and resolves each entry's payload **inside the buffer it was
//! handed**. It decodes no pixels.
//!
//! Tolerant policy (DEC-001): only a bad header or an unreadable IFD0 makes
//! [`Container::parse`] return `Err`. Any other structurally bad IFD is omitted
//! and reported as a [`ParseIssue`] on the container, so one corrupt GPS or
//! sub-IFD cannot discard a readable IFD0.
//!
//! Pointer tags (DEC-005): the walk follows `SubIFDs` (330), the Exif IFD
//! (0x8769), the GPS IFD (0x8825) and, from inside the Exif IFD only, the
//! Interop IFD (0xA005). Every [`Ifd`] reports how it was reached as an
//! [`IfdKind`]. The next-word of Exif, GPS and Interop IFDs is recorded but
//! never followed. [`Container::parse_strict`] turns any issue
//! back into `Err` for callers that want the old all-or-nothing behaviour.
//!
//! # Provenance
//!
//! Copied from irradiance `src/ifd.rs` and edited (DNG removed, `payload`
//! returns slices tied to the input). The original was written from the TIFF
//! 6.0 specification (1992) §2 "Image File Header" and "Image File
//! Directory". See `docs/provenance-ledger.md` and DEC-003.
//!
//! # Panic policy, and what makes it mechanical
//!
//! Every offset, length and count in a TIFF comes from the file, which means it
//! comes from whoever made the file. So every one of them is checked:
//! `.get(range)` for every slice, `try_into()` for every fixed-width read
//! (never `.get()` followed by an index; that pattern is what the crate's
//! `#![deny(clippy::indexing_slicing)]` exists to reject), `checked_*` for
//! every product or sum that could overflow, and a typed [`Error`] on every
//! failure.
//!
//! # The guards
//!
//! A TIFF is a graph, not a tree, and nothing in the format stops it being
//! cyclic:
//!
//! - **Cycle guard.** Every IFD offset reached is recorded; reaching one twice
//!   is an [`Error::CyclicIfd`] issue, not a second visit.
//! - **Depth guard.** Pointer-tag recursion stops at [`MAX_IFD_DEPTH`] with
//!   [`Error::IfdDepthExceeded`]. Native stack depth is bounded by that
//!   constant, which is why the recursion below is safe to write as recursion.
//! - **Count guard.** [`MAX_IFDS`] caps the total number of IFDs walked, so an
//!   acyclic-but-enormous chain cannot burn unbounded time, and
//!   [`MAX_TAG_VALUES`] caps how many values one entry can be asked to
//!   materialise, so a tag declaring 4 billion `LONG`s cannot allocate a Vec
//!   the size of the machine. A `SubIFDs` entry declaring more than
//!   [`MAX_IFDS`] offsets is rejected before any offset is decoded, and
//!   [`MAX_ISSUES`] bounds the issue list.
//! - **Entry budget.** The entries of all recorded IFDs together may not
//!   exceed [`entry_budget`] (`data.len() / 12`). Overlapping tables are the
//!   only way to reach it, since a real file's entries each occupy their own
//!   12 bytes. The IFD that would cross it is omitted whole (decided from its
//!   declared count, before any entry is decoded), one
//!   [`Error::TooManyEntries`] issue is recorded and the walk ends, like
//!   [`Error::TooManyIfds`]. Memory is linear in the input, not in
//!   `MAX_IFDS x 65,535`.

pub mod issue;
pub mod tags;
pub mod types;

pub use issue::{Link, ParseIssue};
pub use types::{
    Ascii, SRational, URational, TYPE_ASCII, TYPE_DOUBLE, TYPE_FLOAT, TYPE_SBYTE, TYPE_SLONG,
    TYPE_SSHORT,
};

use crate::error::Error;
use crate::reader::{offset_to_usize, read_u16, read_u32, ByteOrder};

// ─────────────────────────────────────────────────────────────────────────────
// Limits
// ─────────────────────────────────────────────────────────────────────────────

/// Maximum pointer-tag nesting depth (`SubIFDs`, Exif, GPS, Interop). IFD0 is
/// depth 0.
///
/// Real TIFFs nest one level (`IFD0` → `SubIFD`); TIFF/EP and Exif chains add
/// a second. Exif → Interop → MakerNote is deeper than that, but still three
/// or four levels at most, so eight holds: far past anything a camera writes
/// and far short of anything that could exhaust the stack.
pub const MAX_IFD_DEPTH: u32 = 8;

/// Maximum number of IFDs walked in one container.
///
/// The cycle guard already makes a walk terminate; this bounds how long
/// terminating takes on a file with a very long acyclic chain. The cycle
/// guard's `visited` list is searched linearly, which is fine at this size.
pub const MAX_IFDS: usize = 512;

/// Guaranteed upper bound on `Container::issues().len()` (DEC-005).
///
/// At most one failed attempt per budgeted visit, plus one halting issue
/// (`TooManyIfds` or `TooManyEntries`, never both: the first ends the walk,
/// and a `TooManyEntries` attempt is itself one of the budgeted visits;
/// together `MAX_IFDS + 1`), plus at most four pointer-tag issues
/// (`SubIFDs`, Exif, GPS, Interop) per recorded IFD (`4 * MAX_IFDS`).
pub const MAX_ISSUES: usize = 5 * MAX_IFDS + 1;

/// Maximum number of values one entry may be asked to materialise.
///
/// Bounds allocation from a hostile `count` independently of the file's own
/// length: 1,048,576 values.
pub const MAX_TAG_VALUES: usize = 1 << 20;

/// TIFF 6.0 §2: the 42 that follows the byte-order mark.
const TIFF_VERSION: u16 = 42;

/// TIFF 6.0 §2: every IFD entry is exactly 12 bytes.
const ENTRY_SIZE: usize = 12;

/// The total number of IFD entries one walk may retain for an input of
/// `data_len` bytes: `data_len / 12` (DEC-001, SPEC-017).
///
/// In a real file every entry occupies its own 12 bytes and IFD tables do not
/// overlap, so the entries of all its IFDs together can never exceed this.
/// Only overlapping tables (distinct offsets, shared bytes) can, and they are
/// how a small input would otherwise buy an enormous `Vec<Entry>` (511
/// SubIFDs of 65,535 entries each in 790 KB). The bound makes the memory the
/// entries cost linear in the input: at most `2 x data_len` bytes at 24 bytes
/// per [`Entry`]. There is no constant to tune.
pub fn entry_budget(data_len: usize) -> usize {
    // `checked_div` rather than `/`: the divisor is a non-zero constant, but
    // the library denies the arithmetic lint and there is no `unwrap` here.
    data_len.checked_div(ENTRY_SIZE).unwrap_or(0)
}

// ─────────────────────────────────────────────────────────────────────────────
// Entries and IFDs
// ─────────────────────────────────────────────────────────────────────────────

/// One 12-byte IFD entry (TIFF 6.0 §2): tag, type, count, and a 4-byte field
/// that holds the value itself when it fits and an offset to it when it does
/// not.
///
/// The 4-byte field is kept **raw**. Whether it is a value or an offset
/// depends on `count × sizeof(type)`, which is exactly the product a hostile
/// file wants to overflow, so it is computed once, checked, in
/// [`Container::payload`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    tag: u16,
    field_type: u16,
    count: u32,
    value: [u8; 4],
    /// Where in the input the 4-byte value field sits. Lets an inline payload
    /// be returned as a slice of the input (DEC-002) rather than of this
    /// `Copy` entry, so every payload outlives the `Container`.
    value_at: usize,
}

impl Entry {
    /// The tag number.
    pub fn tag(&self) -> u16 {
        self.tag
    }

    /// The TIFF field type (TIFF 6.0 §2, "Types").
    pub fn field_type(&self) -> u16 {
        self.field_type
    }

    /// The declared value count. **Unvalidated**: this is a number from the
    /// file, and it is only trustworthy after [`Container::payload`] has
    /// checked it against the buffer.
    pub fn count(&self) -> u32 {
        self.count
    }

    /// Offset, inside the blob the container was parsed from, of this entry's
    /// 4-byte value field (the entry itself starts 8 bytes earlier).
    pub fn value_at(&self) -> usize {
        self.value_at
    }

    /// Total payload size in bytes, or `None` for an unknown field type or a
    /// `count × size` that overflows.
    pub fn byte_len(&self) -> Option<u64> {
        types::type_size(self.field_type)?.checked_mul(u64::from(self.count))
    }

    /// `value_at` is the input offset of this entry's 4-byte value field.
    fn parse(chunk: &[u8], order: ByteOrder, value_at: usize) -> Result<Entry, Error> {
        let tag: [u8; 2] = chunk
            .get(0..2)
            .ok_or(Error::Truncated {
                at: 0,
                len: ENTRY_SIZE,
            })?
            .try_into()
            .map_err(|_| Error::Truncated {
                at: 0,
                len: ENTRY_SIZE,
            })?;
        let field_type: [u8; 2] = chunk
            .get(2..4)
            .ok_or(Error::Truncated {
                at: 2,
                len: ENTRY_SIZE,
            })?
            .try_into()
            .map_err(|_| Error::Truncated {
                at: 2,
                len: ENTRY_SIZE,
            })?;
        let count: [u8; 4] = chunk
            .get(4..8)
            .ok_or(Error::Truncated {
                at: 4,
                len: ENTRY_SIZE,
            })?
            .try_into()
            .map_err(|_| Error::Truncated {
                at: 4,
                len: ENTRY_SIZE,
            })?;
        let value: [u8; 4] = chunk
            .get(8..12)
            .ok_or(Error::Truncated {
                at: 8,
                len: ENTRY_SIZE,
            })?
            .try_into()
            .map_err(|_| Error::Truncated {
                at: 8,
                len: ENTRY_SIZE,
            })?;

        Ok(Entry {
            tag: order.u16(tag),
            field_type: order.u16(field_type),
            count: order.u32(count),
            value,
            value_at,
        })
    }
}

/// How an IFD was reached (DEC-005).
///
/// **Stable** (DEC-027), though the rest of [`tiff`](self) is not: stable
/// signatures in [`write`](mod@crate::write) and [`audit`](mod@crate::audit) name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum IfdKind {
    /// The first IFD, named by the header.
    Ifd0,
    /// The IFD after IFD0 in the top-level chain (conventionally the thumbnail).
    Ifd1,
    /// A later IFD in the top-level chain.
    Chain,
    /// Reached through a `SubIFDs` tag, or chained after one that was.
    Sub,
    /// The Exif IFD (tag 0x8769).
    Exif,
    /// The GPS IFD (tag 0x8825).
    Gps,
    /// The Interoperability IFD (tag 0xA005), reached from an Exif IFD.
    Interop,
}

/// What follows an IFD's entry table (SPEC-066).
#[derive(Debug, Clone, Copy)]
enum NextWord {
    /// All four bytes were in the input: the next IFD's offset (0 for none).
    Whole(u32),
    /// The table ends at the data end with `len` (0 or 2) of the 4 bytes: the
    /// IFD is read, the chain ends, and the walk records an issue.
    Missing {
        /// Offset where the word should start.
        at: usize,
        /// Bytes of it present.
        len: usize,
    },
}

impl NextWord {
    /// The next IFD's offset; 0 when the word is missing (never followed).
    fn next(self) -> u32 {
        match self {
            NextWord::Whole(next) => next,
            NextWord::Missing { .. } => 0,
        }
    }

    /// Bytes of the word present when it is missing, `None` when whole.
    fn present(self) -> Option<usize> {
        match self {
            NextWord::Whole(_) => None,
            NextWord::Missing { len, .. } => Some(len),
        }
    }
}

/// One Image File Directory: its entries, where it was found, and how it was
/// reached.
#[derive(Debug, Clone)]
pub struct Ifd {
    offset: u32,
    depth: u32,
    parent: Option<usize>,
    kind: IfdKind,
    next: u32,
    /// `Some(n)` when the 4-byte next-IFD word is not whole: the table ends at
    /// the data end with `n` (0 or 2) bytes of it (SPEC-066).
    next_word_present: Option<usize>,
    entries: Vec<Entry>,
}

impl Ifd {
    /// Byte offset this IFD was read from.
    pub fn offset(&self) -> u32 {
        self.offset
    }

    /// Pointer-tag nesting depth (`SubIFDs`, Exif, GPS, Interop); IFD0 and its
    /// chain are depth 0.
    pub fn depth(&self) -> u32 {
        self.depth
    }

    /// Index of the IFD whose pointer tag (`SubIFDs`, Exif, GPS, Interop)
    /// pointed here, if any. A chained IFD has the parent of the IFD it
    /// followed.
    pub fn parent(&self) -> Option<usize> {
        self.parent
    }

    /// How this IFD was reached (DEC-005).
    pub fn kind(&self) -> IfdKind {
        self.kind
    }

    /// Offset of the next IFD in this chain, or 0 for the last. Also 0 for an
    /// IFD whose next-IFD word is missing at the data end (the chain ends
    /// there; see [`Error::NextIfdPointerMissing`]).
    pub fn next(&self) -> u32 {
        self.next
    }

    /// Every entry, in file order.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The bytes of this IFD's table in the blob: the count word, the entries
    /// and the next-IFD word (`offset .. offset + 2 + 12 * entries + 4`).
    /// For an IFD whose next-IFD word is missing at the data end (SPEC-066)
    /// only the bytes actually present: the word's 0 or 2 bytes, so the range
    /// ends at the data end. `None` if that end does not fit `usize`.
    pub fn table_range(&self) -> Option<core::ops::Range<usize>> {
        let start = usize::try_from(self.offset).ok()?;
        let end = start
            .checked_add(2)?
            .checked_add(self.entries.len().checked_mul(ENTRY_SIZE)?)?
            .checked_add(self.next_word_present.unwrap_or(4))?;
        Some(start..end)
    }

    /// Blob offset of this IFD's next-IFD word (the last four bytes of the
    /// table). `None` if the table range does not fit `usize`, and `None` when
    /// the word is not whole in the input (SPEC-066: the table ends at the
    /// data end with 0 or 2 bytes of it).
    pub fn next_at(&self) -> Option<usize> {
        if self.next_word_present.is_some() {
            return None;
        }
        self.table_range()?.end.checked_sub(4)
    }

    /// The first entry with this tag, if present.
    pub fn entry(&self, tag: u16) -> Option<&Entry> {
        self.entries.iter().find(|e| e.tag == tag)
    }

    /// Whether this IFD carries a tag at all: presence without reading the
    /// payload.
    pub fn has(&self, tag: u16) -> bool {
        self.entry(tag).is_some()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// The container
// ─────────────────────────────────────────────────────────────────────────────

/// A parsed TIFF container: every IFD reachable from IFD0, flattened.
///
/// Borrows the input; nothing is copied out of it except the 12-byte entry
/// headers.
#[derive(Debug, Clone)]
pub struct Container<'a> {
    data: &'a [u8],
    byte_order: ByteOrder,
    ifd0_offset: u32,
    ifds: Vec<Ifd>,
    issues: Vec<ParseIssue>,
}

/// One row of the DEC-005 pointer table: which tag, from which holder kinds,
/// leading to which child kind. The single walking routine consults this; there
/// is no per-tag walker.
struct PointerSpec {
    tag: u16,
    /// Whether an IFD of this kind may hold (and so follow) this pointer.
    allowed_from: fn(IfdKind) -> bool,
    child: IfdKind,
    /// `SubIFDs` is an offset array; the others carry exactly one offset.
    is_array: bool,
}

fn from_any(_: IfdKind) -> bool {
    true
}

fn from_top_level_or_sub(kind: IfdKind) -> bool {
    matches!(
        kind,
        IfdKind::Ifd0 | IfdKind::Ifd1 | IfdKind::Chain | IfdKind::Sub
    )
}

fn from_exif_only(kind: IfdKind) -> bool {
    kind == IfdKind::Exif
}

/// DEC-005, in walk order (rule 2): `SubIFDs`, Exif, GPS, then Interop (which
/// only an Exif IFD may hold).
const POINTERS: [PointerSpec; 4] = [
    PointerSpec {
        tag: tags::SUB_IFDS,
        allowed_from: from_any,
        child: IfdKind::Sub,
        is_array: true,
    },
    PointerSpec {
        tag: tags::EXIF_IFD,
        allowed_from: from_top_level_or_sub,
        child: IfdKind::Exif,
        is_array: false,
    },
    PointerSpec {
        tag: tags::GPS_INFO,
        allowed_from: from_top_level_or_sub,
        child: IfdKind::Gps,
        is_array: false,
    },
    PointerSpec {
        tag: tags::INTEROP_IFD,
        allowed_from: from_exif_only,
        child: IfdKind::Interop,
        is_array: false,
    },
];

/// The kind of the IFD that follows one of `kind` along a chain, or `None` for
/// the leaf kinds whose next-word is never followed (DEC-005).
fn chain_successor(kind: IfdKind) -> Option<IfdKind> {
    match kind {
        IfdKind::Ifd0 => Some(IfdKind::Ifd1),
        IfdKind::Ifd1 | IfdKind::Chain => Some(IfdKind::Chain),
        IfdKind::Sub => Some(IfdKind::Sub),
        IfdKind::Exif | IfdKind::Gps | IfdKind::Interop => None,
    }
}

/// Mutable state of one tolerant walk (private to `parse`).
struct Walk {
    /// Every IFD offset read (or being read), IFD0 included: the cycle guard.
    visited: Vec<u32>,
    /// Non-zero pointers followed so far, IFD0 counting as the first.
    attempts: usize,
    /// Entries of the IFDs recorded so far, IFD0 included: spent against
    /// [`entry_budget`].
    entries: usize,
    /// Set when a global budget (IFD visits or retained entries) is
    /// exhausted: ends the whole walk.
    halted: bool,
}

impl<'a> Container<'a> {
    /// Parse the header and walk every IFD reachable from IFD0, tolerantly
    /// (DEC-001).
    ///
    /// Only a bad header or an unreadable IFD0 (entry table, or 1 or 3 bytes
    /// of its next-word at the end of the data) is `Err`. An IFD whose table
    /// ends at the data end with 0 or 2 bytes of the next-word is read, and
    /// recorded as [`Error::NextIfdPointerMissing`] (SPEC-066). Every other
    /// structural failure omits the bad IFD
    /// and is recorded as a [`ParseIssue`], see [`Container::issues`]. Depth
    /// first: an IFD is recorded, then its `SubIFDs`, Exif, GPS and Interop
    /// pointers are walked (DEC-005), then the chain continues.
    ///
    /// Two global budgets end the whole walk: [`MAX_IFDS`] visits
    /// ([`Error::TooManyIfds`]) and [`entry_budget`] retained entries
    /// ([`Error::TooManyEntries`], the IFD that would cross it is omitted).
    /// Everything recorded before the halt stays readable.
    pub fn parse(data: &'a [u8]) -> Result<Container<'a>, Error> {
        let mark: [u8; 2] = data
            .get(0..2)
            .ok_or(Error::Truncated { at: 0, len: 8 })?
            .try_into()
            .map_err(|_| Error::Truncated { at: 0, len: 8 })?;
        let byte_order = match &mark {
            b"II" => ByteOrder::Little,
            b"MM" => ByteOrder::Big,
            _ => return Err(Error::NotTiff { mark }),
        };

        let version = read_u16(data, 2, byte_order)?;
        if version != TIFF_VERSION {
            return Err(Error::UnsupportedTiffVersion { version });
        }
        let ifd0_offset = read_u32(data, 4, byte_order)?;

        let mut container = Container {
            data,
            byte_order,
            ifd0_offset,
            ifds: Vec::new(),
            issues: Vec::new(),
        };
        if ifd0_offset == 0 {
            return Ok(container);
        }

        // IFD0 is the only fatal IFD: it does not go through `follow`, and
        // there is no partial IFD0.
        // Its table must lie inside the input, so it cannot exceed the entry
        // budget (`count * 12 <= len`); it is still counted against it.
        let budget = entry_budget(data.len());
        let (entries, word) = container.read_ifd(ifd0_offset, budget)?;
        let ifd0_entries = entries.len();
        container.push_ifd(
            Ifd {
                offset: ifd0_offset,
                depth: 0,
                parent: None,
                kind: IfdKind::Ifd0,
                next: word.next(),
                next_word_present: word.present(),
                entries,
            },
            word,
        );
        let mut walk = Walk {
            visited: vec![ifd0_offset],
            attempts: 1,
            entries: ifd0_entries,
            halted: false,
        };
        container.walk_from(&mut walk, 0);
        Ok(container)
    }

    /// Like [`Container::parse`], but any [`ParseIssue`] becomes `Err`: the
    /// first issue's error is returned. This is the pre-DEC-001 behaviour.
    pub fn parse_strict(data: &'a [u8]) -> Result<Container<'a>, Error> {
        let container = Container::parse(data)?;
        // Take the first issue by value: the container is being consumed.
        match container.issues.into_iter().next() {
            Some(issue) => Err(issue.into_error()),
            None => Ok(Container {
                issues: Vec::new(),
                ..container
            }),
        }
    }

    /// The container's byte order.
    pub fn byte_order(&self) -> ByteOrder {
        self.byte_order
    }

    /// Offset of IFD0, as the header declared it.
    pub fn ifd0_offset(&self) -> u32 {
        self.ifd0_offset
    }

    /// Every IFD walked, in depth-first order. IFD0 is first.
    pub fn ifds(&self) -> &[Ifd] {
        &self.ifds
    }

    /// Every recoverable problem found by the walk, in walk order.
    pub fn issues(&self) -> &[ParseIssue] {
        &self.issues
    }

    /// The total number of entries retained, summed over every recorded IFD
    /// (IFD0 included). Never more than [`entry_budget`] of the input length.
    pub fn entry_count(&self) -> usize {
        self.ifds
            .iter()
            .fold(0usize, |total, ifd| total.saturating_add(ifd.entries.len()))
    }

    /// Whether the walk found no issues at all.
    pub fn is_clean(&self) -> bool {
        self.issues.is_empty()
    }

    /// The first IFD of this kind in walk order, if any.
    pub fn ifd_of_kind(&self, kind: IfdKind) -> Option<&Ifd> {
        self.ifds.iter().find(|ifd| ifd.kind == kind)
    }

    /// IFD0: present whenever [`Container::parse`] succeeded with a non-zero
    /// IFD0 offset.
    pub fn ifd0(&self) -> Option<&Ifd> {
        self.ifds.first()
    }

    // ── the walk ────────────────────────────────────────────────────────────

    /// From the IFD just recorded at `index`: walk its pointer tags (DEC-005
    /// table), then continue along its chain. The chain is a loop (chains are
    /// long and their length is attacker-chosen); recursion happens only into
    /// pointer tags and is bounded by [`MAX_IFD_DEPTH`], so native stack depth
    /// is bounded too. Leaf kinds (Exif, GPS, Interop) never continue.
    fn walk_from(&mut self, walk: &mut Walk, index: usize) {
        let mut cur = index;
        loop {
            if walk.halted {
                return;
            }
            let Some((depth, parent, next, kind)) = self
                .ifds
                .get(cur)
                .map(|ifd| (ifd.depth, ifd.parent, ifd.next, ifd.kind))
            else {
                return;
            };

            for spec in &POINTERS {
                // Once the budget halts the walk nothing more is recorded, not
                // even a pointer-value issue (rule 7).
                if walk.halted {
                    return;
                }
                self.walk_pointer(walk, cur, spec);
            }
            let Some(next_kind) = chain_successor(kind) else {
                return;
            };
            if walk.halted || next == 0 {
                return;
            }
            match self.follow(walk, next, (depth, parent, next_kind), Link::Next, cur) {
                Some(new_index) => cur = new_index,
                None => return,
            }
        }
    }

    /// Walk the pointer `spec` of the IFD at `holder`, if it carries one and
    /// is allowed to. A malformed pointer tag costs the branch, never the
    /// holding IFD (DEC-001); a pointer tag in a place DEC-005 does not allow
    /// is an ordinary entry and is ignored without an issue.
    fn walk_pointer(&mut self, walk: &mut Walk, holder: usize, spec: &PointerSpec) {
        if walk.halted {
            return;
        }
        // `Entry` is `Copy`: copying ends the borrow of `self.ifds`, which the
        // recursive walk below mutates. Only the first entry with the tag is
        // used (`Ifd::entry`).
        let Some((entry, depth)) = self.ifds.get(holder).and_then(|ifd| {
            if !(spec.allowed_from)(ifd.kind) {
                return None;
            }
            ifd.entry(spec.tag).map(|entry| (*entry, ifd.depth))
        }) else {
            return;
        };

        let link = Link::Tag(spec.tag);
        let offsets = match self.pointer_offsets(&entry, spec) {
            Ok(offsets) => offsets,
            Err(error) => {
                self.issues.push(ParseIssue::new(error, link, holder, None));
                return;
            }
        };
        let child_depth = depth.saturating_add(1);
        for offset in offsets {
            if walk.halted {
                return;
            }
            // A zero offset is "no IFD here" and costs no attempt.
            if offset == 0 {
                continue;
            }
            let child = (child_depth, Some(holder), spec.child);
            if let Some(index) = self.follow(walk, offset, child, link, holder) {
                self.walk_from(walk, index);
            }
        }
    }

    /// The offsets a pointer entry carries, validated per DEC-005 *before* the
    /// payload is touched: for `SubIFDs` the count cap, for the single-offset
    /// pointers the type and then the count.
    fn pointer_offsets(&self, entry: &Entry, spec: &PointerSpec) -> Result<Vec<u32>, Error> {
        if spec.is_array {
            // The cap is checked on the declared count alone, so a hostile
            // count costs nothing: no offset is decoded.
            let over_cap = usize::try_from(entry.count).map_or(true, |n| n > MAX_IFDS);
            if over_cap {
                return Err(Error::TagTooLarge {
                    tag: entry.tag,
                    count: entry.count,
                    limit: MAX_IFDS,
                });
            }
            return self.uints(entry);
        }
        if !matches!(entry.field_type, types::TYPE_LONG | types::TYPE_IFD) {
            return Err(Error::UnexpectedFieldType {
                tag: entry.tag,
                field_type: entry.field_type,
            });
        }
        if entry.count != 1 {
            return Err(Error::BadPointerCount {
                tag: entry.tag,
                count: entry.count,
            });
        }
        self.uints(entry)
    }

    /// Try to read and record the non-zero IFD at `offset`. `child` is its
    /// `(depth, parent, kind)`. Returns its index, or `None` after recording
    /// an issue: the IFD is omitted entirely and the branch (or chain) stops.
    fn follow(
        &mut self,
        walk: &mut Walk,
        offset: u32,
        child: (u32, Option<usize>, IfdKind),
        link: Link,
        from_ifd: usize,
    ) -> Option<usize> {
        let (depth, parent, kind) = child;
        walk.attempts = walk.attempts.saturating_add(1);

        // The budget is global, so exhausting it ends the whole walk.
        if walk.attempts > MAX_IFDS {
            self.issues.push(ParseIssue::new(
                Error::TooManyIfds { limit: MAX_IFDS },
                link,
                from_ifd,
                Some(offset),
            ));
            walk.halted = true;
            return None;
        }
        if depth > MAX_IFD_DEPTH {
            self.issues.push(ParseIssue::new(
                Error::IfdDepthExceeded {
                    limit: MAX_IFD_DEPTH,
                },
                link,
                from_ifd,
                Some(offset),
            ));
            return None;
        }
        // `visited` spans the whole walk, so a SubIFD pointing back at IFD0
        // is caught too.
        if walk.visited.contains(&offset) {
            self.issues.push(ParseIssue::new(
                Error::CyclicIfd { offset },
                link,
                from_ifd,
                Some(offset),
            ));
            return None;
        }
        walk.visited.push(offset);

        // What is left of the retained-entry budget (DEC-001, SPEC-017). The
        // check itself is in `read_ifd`, on the declared count, before any
        // entry is decoded or allocated.
        let budget = entry_budget(self.data.len());
        match self.read_ifd(offset, budget.saturating_sub(walk.entries)) {
            Ok((entries, word)) => {
                walk.entries = walk.entries.saturating_add(entries.len());
                let index = self.ifds.len();
                self.push_ifd(
                    Ifd {
                        offset,
                        depth,
                        parent,
                        kind,
                        next: word.next(),
                        next_word_present: word.present(),
                        entries,
                    },
                    word,
                );
                Some(index)
            }
            Err(error) => {
                // Like `TooManyIfds`, the budget is global: every other branch
                // would fail the same way, so the whole walk ends here and
                // nothing more is recorded.
                if matches!(error, Error::TooManyEntries { .. }) {
                    walk.halted = true;
                }
                self.issues
                    .push(ParseIssue::new(error, link, from_ifd, Some(offset)));
                None
            }
        }
    }

    /// Record `ifd` and, if its next-IFD word was missing, the issue for it.
    /// The IFD goes first so the issue's `from_ifd` is a recorded index. The
    /// issue does not halt the walk (SPEC-066, DEC-001 amendment).
    fn push_ifd(&mut self, ifd: Ifd, word: NextWord) {
        let index = self.ifds.len();
        self.ifds.push(ifd);
        if let NextWord::Missing { at, len } = word {
            self.issues.push(ParseIssue::new(
                Error::NextIfdPointerMissing { at, len },
                Link::Next,
                index,
                None,
            ));
        }
    }

    /// Read the entry table at `offset` and the chain pointer after it.
    ///
    /// `budget_left` is how many more entries the walk may retain. Order of
    /// checks: the count word, then the table's bounds (`Truncated`), then the
    /// declared count against `budget_left` (`TooManyEntries`), then the bytes
    /// left after the table: 0 or 2 mean the next-IFD word is missing and the
    /// IFD is read with no next ([`NextWord::Missing`], SPEC-066), 1 or 3 are a
    /// `Truncated` pointer; and only then the `Vec<Entry>` is allocated and
    /// entries decoded. The over-budget IFD therefore allocates nothing; a
    /// table that is not in the input is a plain `Truncated` branch loss and
    /// spends no budget.
    fn read_ifd(&self, offset: u32, budget_left: usize) -> Result<(Vec<Entry>, NextWord), Error> {
        let at = offset_to_usize(offset)?;
        let count = read_u16(self.data, at, self.byte_order)?;

        let entries_at = at.checked_add(2).ok_or(Error::Truncated { at, len: 2 })?;
        let table_len = usize::from(count)
            .checked_mul(ENTRY_SIZE)
            .ok_or(Error::Truncated {
                at: entries_at,
                len: ENTRY_SIZE,
            })?;
        let entries_end = entries_at.checked_add(table_len).ok_or(Error::Truncated {
            at: entries_at,
            len: table_len,
        })?;
        let table = self
            .data
            .get(entries_at..entries_end)
            .ok_or(Error::Truncated {
                at: entries_at,
                len: table_len,
            })?;

        if usize::from(count) > budget_left {
            return Err(Error::TooManyEntries {
                limit: entry_budget(self.data.len()),
            });
        }

        // The next-IFD pointer is read before any entry, so a table that does
        // not leave room for it fails here, after the header checks and not
        // after one entry parse per row (a failed parse costs O(1), which
        // the HEIC reader relies on: it parses many hostile Exif items).
        // `entries_end <= data.len()` (the table slice above exists), so
        // `left` is exact. ExifTool 13.55 reads an IFD that ends 0 or 2 bytes
        // short of its word and rejects 1 or 3, whatever the byte order.
        let left = self.data.len().saturating_sub(entries_end);
        let word = if left == 0 || left == 2 {
            NextWord::Missing {
                at: entries_end,
                len: left,
            }
        } else {
            NextWord::Whole(read_u32(self.data, entries_end, self.byte_order)?)
        };

        let mut entries = Vec::with_capacity(usize::from(count));
        // `as_chunks` rather than `chunks_exact`: it yields `&[u8; ENTRY_SIZE]`,
        // so the length is a type-level fact rather than a runtime one.
        let mut chunk_at = entries_at;
        for chunk in table.as_chunks::<ENTRY_SIZE>().0 {
            // The value field is the last four bytes of the 12-byte entry.
            // Both sums stay inside `entries_end`, which was checked above.
            let value_at = chunk_at.checked_add(8).ok_or(Error::Truncated {
                at: chunk_at,
                len: ENTRY_SIZE,
            })?;
            entries.push(Entry::parse(chunk, self.byte_order, value_at)?);
            chunk_at = chunk_at.checked_add(ENTRY_SIZE).ok_or(Error::Truncated {
                at: chunk_at,
                len: ENTRY_SIZE,
            })?;
        }

        Ok((entries, word))
    }

    // ── payloads ────────────────────────────────────────────────────────────

    /// The raw payload bytes of an entry, as a slice of the **input** (not of
    /// this `Container`), so it stays valid after the `Container` is dropped
    /// (DEC-002).
    ///
    /// Inline when `count × sizeof(type) <= 4`, otherwise the bytes at the
    /// offset the entry carries, bounds-checked against the whole buffer. This
    /// is the one place the hostile product is computed, and it is computed in
    /// `u64` and `checked_mul`.
    pub fn payload(&self, entry: &Entry) -> Result<&'a [u8], Error> {
        let size = types::type_size(entry.field_type).ok_or(Error::UnexpectedFieldType {
            tag: entry.tag,
            field_type: entry.field_type,
        })?;
        let len_u64 = u64::from(entry.count)
            .checked_mul(size)
            .ok_or(Error::ValueOverflow { tag: entry.tag })?;
        let len = usize::try_from(len_u64).map_err(|_| Error::ValueOverflow { tag: entry.tag })?;

        if len <= 4 {
            // Fits in the entry itself (TIFF 6.0 §2, "Value/Offset"): the
            // bytes are the start of the entry's value field in the input.
            let end = entry
                .value_at
                .checked_add(len)
                .ok_or(Error::ValueOverflow { tag: entry.tag })?;
            self.data.get(entry.value_at..end).ok_or(Error::Truncated {
                at: entry.value_at,
                len,
            })
        } else {
            let at = offset_to_usize(self.byte_order.u32(entry.value))?;
            let end = at.checked_add(len).ok_or(Error::Truncated { at, len })?;
            self.data.get(at..end).ok_or(Error::Truncated { at, len })
        }
    }

    /// Where an entry's **out-of-line** payload lies in the blob: `Some` only
    /// when the value does not fit the 4-byte field and the whole payload is
    /// inside the blob. `None` for an inline value and for an unreadable one
    /// (an unknown type, an overflowing size, a range outside the blob).
    pub fn payload_range(&self, entry: &Entry) -> Option<core::ops::Range<usize>> {
        let len = usize::try_from(entry.byte_len()?).ok()?;
        if len <= 4 {
            return None;
        }
        let at = offset_to_usize(self.byte_order.u32(entry.value)).ok()?;
        let end = at.checked_add(len)?;
        self.data.get(at..end)?;
        Some(at..end)
    }

    /// First value of `tag` in `ifd`, or `None` when the tag is absent.
    pub fn scalar(&self, ifd: &Ifd, tag: u16) -> Result<Option<u32>, Error> {
        match ifd.entry(tag) {
            None => Ok(None),
            Some(entry) => Ok(self.uints(entry)?.first().copied()),
        }
    }

    /// First value of `tag` in `ifd`, or [`Error::MissingTag`].
    pub fn required_scalar(&self, ifd: &Ifd, tag: u16) -> Result<u32, Error> {
        self.scalar(ifd, tag)?.ok_or(Error::MissingTag { tag })
    }

    /// All values of `tag` in `ifd`, or an empty Vec when absent.
    pub fn values(&self, ifd: &Ifd, tag: u16) -> Result<Vec<u32>, Error> {
        match ifd.entry(tag) {
            None => Ok(Vec::new()),
            Some(entry) => self.uints(entry),
        }
    }
}

#[cfg(test)]
#[allow(
    // Test code is not a parse/decode path exercised on untrusted input
    // (AGENTS.md §11, guidance/toolchain-brief.md). Same five lints, same
    // sanctioned exception as irradiance's `ifd.rs` test module. `just
    // forbid-unsafe` / the `-F unsafe_code` re-check runs `--lib`, where this
    // module does not exist.
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::types::{TYPE_LONG, TYPE_RATIONAL, TYPE_SHORT, TYPE_SRATIONAL};
    use super::*;

    /// `ExposureBiasValue`: an Exif `SRATIONAL` tag. Local to the tests because
    /// Exif-IFD value tags arrive with their decoders (SPEC-007).
    const EXPOSURE_BIAS_VALUE: u16 = 0x9204;

    /// A minimal byte-level TIFF builder, deliberately independent of any
    /// shared test builder: these are the unit tests of the reader, and a
    /// shared builder would let one bug hide the other.
    struct Build {
        big: bool,
        out: Vec<u8>,
    }

    impl Build {
        fn new(big: bool, ifd0: u32) -> Build {
            let mut b = Build {
                big,
                out: Vec::new(),
            };
            b.out.extend_from_slice(if big { b"MM" } else { b"II" });
            let v = b.u16_bytes(42);
            b.out.extend_from_slice(&v);
            let o = b.u32_bytes(ifd0);
            b.out.extend_from_slice(&o);
            b
        }
        fn u16_bytes(&self, v: u16) -> [u8; 2] {
            if self.big {
                v.to_be_bytes()
            } else {
                v.to_le_bytes()
            }
        }
        fn u32_bytes(&self, v: u32) -> [u8; 4] {
            if self.big {
                v.to_be_bytes()
            } else {
                v.to_le_bytes()
            }
        }
        /// Write an IFD at `at`. Entries are `(tag, type, count, value word)`.
        fn ifd(mut self, at: u32, entries: &[(u16, u16, u32, u32)], next: u32) -> Build {
            let mut block = Vec::new();
            block.extend_from_slice(&self.u16_bytes(entries.len() as u16));
            for (tag, ty, count, value) in entries {
                block.extend_from_slice(&self.u16_bytes(*tag));
                block.extend_from_slice(&self.u16_bytes(*ty));
                block.extend_from_slice(&self.u32_bytes(*count));
                block.extend_from_slice(&self.u32_bytes(*value));
            }
            block.extend_from_slice(&self.u32_bytes(next));
            let at = at as usize;
            if self.out.len() < at + block.len() {
                self.out.resize(at + block.len(), 0);
            }
            self.out[at..at + block.len()].copy_from_slice(&block);
            self
        }
        fn done(self) -> Vec<u8> {
            self.out
        }
        /// A SHORT value packs at the START of the 4-byte field, so it sits in
        /// the high half on a big-endian file.
        fn short_word(&self, v: u16) -> u32 {
            if self.big {
                u32::from(v) << 16
            } else {
                u32::from(v)
            }
        }
        /// Write raw bytes at `at`, growing the buffer: the external payload
        /// block a `RATIONAL`/`SRATIONAL` array (8+ bytes, never inline) needs.
        fn data_at(mut self, at: u32, bytes: &[u8]) -> Build {
            let at = at as usize;
            if self.out.len() < at + bytes.len() {
                self.out.resize(at + bytes.len(), 0);
            }
            self.out[at..at + bytes.len()].copy_from_slice(bytes);
            self
        }
        /// `SRATIONAL` payload bytes for `(num, den)` pairs, byte-order-correct.
        fn srational_bytes(&self, pairs: &[(i32, i32)]) -> Vec<u8> {
            let mut v = Vec::new();
            for (n, d) in pairs {
                v.extend_from_slice(&if self.big {
                    n.to_be_bytes()
                } else {
                    n.to_le_bytes()
                });
                v.extend_from_slice(&if self.big {
                    d.to_be_bytes()
                } else {
                    d.to_le_bytes()
                });
            }
            v
        }
        /// `RATIONAL` (unsigned) payload bytes for `(num, den)` pairs.
        fn rational_bytes(&self, pairs: &[(u32, u32)]) -> Vec<u8> {
            let mut v = Vec::new();
            for (n, d) in pairs {
                v.extend_from_slice(&self.u32_bytes(*n));
                v.extend_from_slice(&self.u32_bytes(*d));
            }
            v
        }
    }

    /// A small baseline-TIFF entry set: 4x2, 14-bit, Orientation 6.
    fn baseline(b: &Build) -> Vec<(u16, u16, u32, u32)> {
        vec![
            (tags::IMAGE_WIDTH, TYPE_LONG, 1, 4),
            (tags::IMAGE_LENGTH, TYPE_LONG, 1, 2),
            (tags::BITS_PER_SAMPLE, TYPE_SHORT, 1, b.short_word(14)),
            (tags::ORIENTATION, TYPE_SHORT, 1, b.short_word(6)),
        ]
    }

    // ── header ──────────────────────────────────────────────────────────────

    #[test]
    fn header_reads_both_byte_orders() {
        for big in [false, true] {
            let b = Build::new(big, 8);
            let entries = baseline(&b);
            let data = b.ifd(8, &entries, 0).done();
            let c = Container::parse(&data).unwrap();
            assert_eq!(
                c.byte_order(),
                if big {
                    ByteOrder::Big
                } else {
                    ByteOrder::Little
                }
            );
            assert_eq!(c.ifd0_offset(), 8);
            let ifd0 = c.ifd0().unwrap();
            // The same values must come out of MM and II alike; a byte-order
            // bug shows up here as 1024 instead of 4.
            assert_eq!(c.required_scalar(ifd0, tags::IMAGE_WIDTH).unwrap(), 4);
            assert_eq!(c.required_scalar(ifd0, tags::IMAGE_LENGTH).unwrap(), 2);
            assert_eq!(c.required_scalar(ifd0, tags::BITS_PER_SAMPLE).unwrap(), 14);
            assert_eq!(c.scalar(ifd0, tags::ORIENTATION).unwrap(), Some(6));
            assert_eq!(c.scalar(ifd0, tags::COMPRESSION).unwrap(), None);
            assert!(matches!(
                c.required_scalar(ifd0, tags::COMPRESSION),
                Err(Error::MissingTag { tag: 259 })
            ));
            assert_eq!(
                c.values(ifd0, tags::COMPRESSION).unwrap(),
                Vec::<u32>::new()
            );
        }
    }

    #[test]
    fn empty_input_is_truncated_not_a_panic() {
        assert!(matches!(
            Container::parse(&[]),
            Err(Error::Truncated { .. })
        ));
    }

    #[test]
    fn a_non_tiff_mark_is_rejected() {
        assert!(matches!(
            Container::parse(b"XX\x2a\x00\x08\x00\x00\x00"),
            Err(Error::NotTiff { .. })
        ));
    }

    #[test]
    fn a_wrong_version_word_is_rejected() {
        assert!(matches!(
            Container::parse(b"II\x2b\x00\x08\x00\x00\x00"),
            Err(Error::UnsupportedTiffVersion { version: 43 })
        ));
    }

    #[test]
    fn an_ifd0_offset_of_zero_yields_no_ifds() {
        let data = Build::new(false, 0).done();
        let c = Container::parse(&data).unwrap();
        assert!(c.ifds().is_empty());
        assert!(c.ifd0().is_none());
        assert!(c.is_clean());
        assert!(c.issues().is_empty());
    }

    // ── bounds ──────────────────────────────────────────────────────────────

    #[test]
    fn an_ifd_offset_past_eof_is_truncated() {
        let data = Build::new(false, 0xFFFF_0000).done();
        assert!(matches!(
            Container::parse(&data),
            Err(Error::Truncated { .. })
        ));
    }

    #[test]
    fn an_entry_count_past_eof_is_truncated() {
        let mut data = Build::new(false, 8)
            .ifd(8, &[(tags::IMAGE_WIDTH, TYPE_LONG, 1, 4)], 0)
            .done();
        data[8..10].copy_from_slice(&1000u16.to_le_bytes());
        assert!(matches!(
            Container::parse(&data),
            Err(Error::Truncated { .. })
        ));
    }

    #[test]
    fn ifd0_with_one_or_three_next_word_bytes_is_still_fatal() {
        // The entry table is complete; the file ends 1 or 3 bytes into the
        // 4-byte next word. IFD0 is atomic, so this is `Err`, not a partial
        // IFD0 (SPEC-066: only 0 or 2 trailing bytes are read).
        for trailing in [1usize, 3] {
            let mut data = Build::new(false, 8)
                .ifd(8, &[(tags::IMAGE_WIDTH, TYPE_LONG, 1, 4)], 0)
                .done();
            data.truncate(data.len() - 4 + trailing);
            assert!(matches!(
                Container::parse(&data),
                Err(Error::Truncated { .. })
            ));
            assert!(matches!(
                Container::parse_strict(&data),
                Err(Error::Truncated { .. })
            ));
        }
    }

    /// A TIFF whose last IFD is of `shape` and ends `trailing` bytes (0, 2, 1
    /// or 3) into its next-IFD word, at the end of the data. Returns the data,
    /// the index the short IFD has among the recorded ones and its offset.
    fn ending_at_the_data_end(big: bool, shape: IfdKind, trailing: usize) -> (Vec<u8>, usize, u32) {
        let entry = (tags::IMAGE_WIDTH, TYPE_LONG, 1, 4);
        let (b, index) = match shape {
            IfdKind::Ifd0 => (Build::new(big, 8).ifd(8, &[entry], 0), 0),
            IfdKind::Exif => (
                Build::new(big, 8)
                    .ifd(8, &[(tags::EXIF_IFD, TYPE_LONG, 1, 200)], 0)
                    .ifd(200, &[entry], 0),
                1,
            ),
            _ => (
                Build::new(big, 8)
                    .ifd(8, &[entry], 200)
                    .ifd(200, &[entry], 0),
                1,
            ),
        };
        let mut data = b.done();
        data.truncate(data.len() - 4 + trailing);
        let offset = if index == 0 { 8 } else { 200 };
        (data, index, offset)
    }

    #[test]
    fn a_table_ending_at_the_data_end_is_read_and_flagged() {
        for big in [false, true] {
            for shape in [IfdKind::Ifd0, IfdKind::Exif, IfdKind::Ifd1] {
                for trailing in [0usize, 2] {
                    let (data, index, offset) = ending_at_the_data_end(big, shape, trailing);
                    let c = Container::parse(&data).unwrap();
                    let ifd = &c.ifds()[index];
                    assert_eq!(ifd.offset(), offset);
                    assert_eq!(ifd.entries().len(), 1);
                    assert_eq!(ifd.next(), 0);
                    // Ranges: the bytes actually present, no next word.
                    let start = offset as usize;
                    assert_eq!(ifd.table_range(), Some(start..data.len()));
                    assert_eq!(ifd.next_at(), None);
                    // The one issue, naming the end of the table.
                    assert_eq!(c.issues().len(), 1, "{big} {shape:?} {trailing}");
                    let issue = &c.issues()[0];
                    assert_eq!(
                        issue.error(),
                        &Error::NextIfdPointerMissing {
                            at: start + 2 + 12,
                            len: trailing
                        }
                    );
                    assert_eq!(issue.link(), Link::Next);
                    assert_eq!(issue.from_ifd(), index);
                    assert_eq!(issue.offset(), None);
                    // Strict and clean.
                    assert!(!c.is_clean());
                    assert!(matches!(
                        Container::parse_strict(&data),
                        Err(Error::NextIfdPointerMissing { .. })
                    ));
                }
            }
        }
    }

    #[test]
    fn a_normal_ifd_keeps_its_ranges() {
        let data = Build::new(false, 8)
            .ifd(8, &[(tags::IMAGE_WIDTH, TYPE_LONG, 1, 4)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        let ifd = &c.ifds()[0];
        assert_eq!(ifd.table_range(), Some(8..data.len()));
        assert_eq!(ifd.next_at(), Some(data.len() - 4));
        assert!(c.is_clean());
    }

    #[test]
    fn one_or_three_trailing_bytes_still_fail() {
        for big in [false, true] {
            for trailing in [1usize, 3] {
                // IFD0: fatal.
                let (data, _, _) = ending_at_the_data_end(big, IfdKind::Ifd0, trailing);
                assert!(matches!(
                    Container::parse(&data),
                    Err(Error::Truncated { .. })
                ));
                // Any other IFD: omitted whole, with a `Truncated` issue.
                for shape in [IfdKind::Exif, IfdKind::Ifd1] {
                    let (data, _, offset) = ending_at_the_data_end(big, shape, trailing);
                    let c = Container::parse(&data).unwrap();
                    assert_eq!(c.ifds().len(), 1);
                    assert_eq!(c.issues().len(), 1);
                    assert!(matches!(c.issues()[0].error(), Error::Truncated { .. }));
                    assert_eq!(c.issues()[0].offset(), Some(offset));
                }
            }
        }
    }

    #[test]
    fn four_trailing_bytes_read_the_word_as_before() {
        let (data, _, _) = ending_at_the_data_end(false, IfdKind::Ifd0, 4);
        let c = Container::parse(&data).unwrap();
        assert!(c.is_clean());
        assert_eq!(c.ifds()[0].next_at(), Some(data.len() - 4));
    }

    #[test]
    fn a_missing_next_word_does_not_halt_the_walk() {
        // IFD0 has an Exif pointer and ends at the data end with 0 bytes of
        // its next word: the Exif IFD (at 100, before IFD0, so inside the
        // data) must still be followed.
        let mut b = Build::new(false, 200)
            .ifd(100, &[(tags::IMAGE_LENGTH, TYPE_LONG, 1, 2)], 0)
            .ifd(
                200,
                &[
                    (tags::IMAGE_WIDTH, TYPE_LONG, 1, 4),
                    (tags::EXIF_IFD, TYPE_LONG, 1, 100),
                ],
                0,
            );
        b.out.truncate(b.out.len() - 4);
        let data = b.done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), 2);
        assert_eq!(c.ifds()[1].kind(), IfdKind::Exif);
        assert_eq!(c.ifds()[1].offset(), 100);
        assert_eq!(c.issues().len(), 1);
        assert!(matches!(
            c.issues()[0].error(),
            Error::NextIfdPointerMissing { len: 0, .. }
        ));
        assert_eq!(c.issues()[0].from_ifd(), 0);
    }

    #[test]
    fn a_two_byte_word_is_never_followed() {
        // The 2 bytes, read as a number, name offset 8 (IFD0 itself, then an
        // earlier IFD in the general case): they must never be followed.
        let mut data = Build::new(false, 100)
            .ifd(8, &[(tags::IMAGE_LENGTH, TYPE_LONG, 1, 2)], 0)
            .ifd(100, &[(tags::IMAGE_WIDTH, TYPE_LONG, 1, 4)], 0)
            .done();
        data.truncate(data.len() - 2);
        data[100 + 2 + 12..].copy_from_slice(&8u16.to_le_bytes());
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), 1);
        assert_eq!(c.ifds()[0].next(), 0);
        assert_eq!(c.issues().len(), 1);
        assert!(matches!(
            c.issues()[0].error(),
            Error::NextIfdPointerMissing { len: 2, .. }
        ));
    }

    #[test]
    fn parse_strict_agrees_with_parse_on_fatal_input() {
        let past_eof = Build::new(false, 0xFFFF_0000).done();
        let mut bad_count = Build::new(false, 8)
            .ifd(8, &[(tags::IMAGE_WIDTH, TYPE_LONG, 1, 4)], 0)
            .done();
        bad_count[8..10].copy_from_slice(&1000u16.to_le_bytes());
        let inputs: [&[u8]; 5] = [
            b"",
            b"XX\x2a\x00\x08\x00\x00\x00",
            b"II\x2b\x00\x08\x00\x00\x00",
            &past_eof,
            &bad_count,
        ];
        for data in inputs {
            let lenient = Container::parse(data).err();
            assert!(lenient.is_some(), "{data:?} should be fatal");
            assert_eq!(lenient, Container::parse_strict(data).err());
        }
    }

    #[test]
    fn a_payload_offset_past_eof_is_truncated() {
        let data = Build::new(false, 8)
            .ifd(8, &[(tags::STRIP_OFFSETS, TYPE_LONG, 64, 0xFFFF_FF00)], 0)
            .done();
        // The walk itself succeeds: the entry table is intact.
        let c = Container::parse(&data).unwrap();
        let ifd = c.ifd0().unwrap();
        let entry = ifd.entry(tags::STRIP_OFFSETS).unwrap();
        assert!(matches!(c.payload(entry), Err(Error::Truncated { .. })));
    }

    #[test]
    fn a_count_that_overflows_the_size_product_is_typed() {
        // u32::MAX LONGs is 16 GiB; the product must be computed in a width
        // that cannot wrap, and rejected rather than truncated.
        let data = Build::new(false, 8)
            .ifd(8, &[(tags::STRIP_OFFSETS, TYPE_LONG, u32::MAX, 64)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        let entry = c.ifd0().unwrap().entry(tags::STRIP_OFFSETS).unwrap();
        assert!(matches!(c.payload(entry), Err(Error::Truncated { .. })));
        assert!(matches!(c.uints(entry), Err(Error::TagTooLarge { .. })));
    }

    #[test]
    fn an_inline_value_is_read_from_the_entry_not_the_file() {
        let data = Build::new(false, 8)
            .ifd(8, &[(tags::IMAGE_WIDTH, TYPE_LONG, 1, 0xDEAD_BEEF)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        let entry = c.ifd0().unwrap().entry(tags::IMAGE_WIDTH).unwrap();
        assert_eq!(c.payload(entry).unwrap().len(), 4);
        assert_eq!(c.uints(entry).unwrap(), vec![0xDEAD_BEEFu32]);
    }

    #[test]
    fn an_unknown_field_type_costs_the_entry_not_the_file() {
        let data = Build::new(false, 8)
            .ifd(8, &[(60000, 250, 4, 400)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        let entry = c.ifd0().unwrap().entry(60000).unwrap();
        assert_eq!(entry.byte_len(), None);
        assert!(matches!(
            c.payload(entry),
            Err(Error::UnexpectedFieldType {
                field_type: 250,
                ..
            })
        ));
    }

    #[test]
    fn a_readable_type_this_module_does_not_widen_is_typed() {
        // SRATIONAL (10) has a known size, so `payload` works; `uints` is
        // what refuses, naming the type. Plain RATIONAL (5) is refused by
        // `uints` too: rationals are read verbatim by their own readers.
        let data = Build::new(false, 8)
            .ifd(8, &[(tags::IMAGE_WIDTH, 10, 1, 200)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        let entry = c.ifd0().unwrap().entry(tags::IMAGE_WIDTH).unwrap();
        assert_eq!(entry.byte_len(), Some(8));
        assert!(matches!(
            c.uints(entry),
            Err(Error::UnexpectedFieldType { field_type: 10, .. })
        ));
    }

    // ── the guards ──────────────────────────────────────────────────────────

    /// `n` IFDs nested by `SubIFDs`, one per level (depths `0..n`), at offsets
    /// `8 + i * 40`. The deepest carries no `SubIFDs`, so only a limit can stop
    /// the walk. Distinct offsets, so the cycle guard is never what stops it.
    fn nested(n: u32) -> Vec<u8> {
        let mut b = Build::new(false, 8);
        for i in 0..n {
            let at = 8 + i * 40;
            b = if i + 1 < n {
                b.ifd(at, &[(tags::SUB_IFDS, TYPE_LONG, 1, at + 40)], 0)
            } else {
                b.ifd(at, &[], 0)
            };
        }
        b.done()
    }

    /// `n` empty IFDs chained by their next-words, at offsets `8 + i * 20`.
    fn chained(n: u32) -> Vec<u8> {
        let mut b = Build::new(false, 8);
        for i in 0..n {
            let at = 8 + i * 20;
            let next = if i + 1 < n { at + 20 } else { 0 };
            b = b.ifd(at, &[], next);
        }
        b.done()
    }

    #[test]
    fn a_self_referential_subifd_terminates() {
        let data = Build::new(false, 8)
            .ifd(8, &[(tags::SUB_IFDS, TYPE_LONG, 1, 8)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), 1);
        assert!(!c.is_clean());
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert_eq!(issue.error(), &Error::CyclicIfd { offset: 8 });
        assert_eq!(issue.link(), Link::Tag(tags::SUB_IFDS));
        assert_eq!(issue.from_ifd(), 0);
        assert_eq!(issue.offset(), Some(8));
        assert!(matches!(
            Container::parse_strict(&data),
            Err(Error::CyclicIfd { offset: 8 })
        ));
    }

    #[test]
    fn a_two_hop_subifd_cycle_terminates() {
        let data = Build::new(false, 8)
            .ifd(8, &[(tags::SUB_IFDS, TYPE_LONG, 1, 200)], 0)
            .ifd(200, &[(tags::SUB_IFDS, TYPE_LONG, 1, 8)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), 2);
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert_eq!(issue.error(), &Error::CyclicIfd { offset: 8 });
        assert_eq!(issue.link(), Link::Tag(tags::SUB_IFDS));
        assert_eq!(issue.from_ifd(), 1);
        assert_eq!(issue.offset(), Some(8));
        assert!(matches!(
            Container::parse_strict(&data),
            Err(Error::CyclicIfd { offset: 8 })
        ));
    }

    #[test]
    fn a_chain_that_points_at_itself_terminates() {
        let data = Build::new(false, 8)
            .ifd(8, &[(tags::IMAGE_WIDTH, TYPE_LONG, 1, 4)], 8)
            .done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), 1);
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert_eq!(issue.error(), &Error::CyclicIfd { offset: 8 });
        assert_eq!(issue.link(), Link::Next);
        assert_eq!(issue.from_ifd(), 0);
        assert_eq!(issue.offset(), Some(8));
        assert!(matches!(
            Container::parse_strict(&data),
            Err(Error::CyclicIfd { offset: 8 })
        ));
    }

    #[test]
    fn nesting_past_the_depth_limit_terminates() {
        // Depths 0..=9: one more level than MAX_IFD_DEPTH allows.
        let data = nested(MAX_IFD_DEPTH + 2);
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), 9);
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert_eq!(
            issue.error(),
            &Error::IfdDepthExceeded {
                limit: MAX_IFD_DEPTH
            }
        );
        assert_eq!(issue.link(), Link::Tag(tags::SUB_IFDS));
        assert_eq!(issue.from_ifd(), 8);
        assert_eq!(issue.offset(), Some(8 + 9 * 40));
        assert!(matches!(
            Container::parse_strict(&data),
            Err(Error::IfdDepthExceeded {
                limit: MAX_IFD_DEPTH
            })
        ));
    }

    #[test]
    fn nesting_at_exactly_the_depth_limit_is_clean() {
        // Depths 0..=8: the deepest allowed IFD is reached, with no issue.
        let data = nested(MAX_IFD_DEPTH + 1);
        let c = Container::parse(&data).unwrap();
        assert!(c.is_clean());
        assert_eq!(c.ifds().len(), 9);
        assert_eq!(c.ifds().last().unwrap().depth(), MAX_IFD_DEPTH);
    }

    #[test]
    fn a_long_chain_stops_at_the_ifd_limit() {
        let data = chained(MAX_IFDS as u32 + 1);
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), MAX_IFDS);
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert_eq!(issue.error(), &Error::TooManyIfds { limit: MAX_IFDS });
        assert_eq!(issue.link(), Link::Next);
        assert_eq!(issue.from_ifd(), MAX_IFDS - 1);
        assert_eq!(issue.offset(), Some(8 + MAX_IFDS as u32 * 20));
        assert!(matches!(
            Container::parse_strict(&data),
            Err(Error::TooManyIfds { limit: MAX_IFDS })
        ));
    }

    #[test]
    fn a_chain_of_exactly_max_ifds_is_clean() {
        let data = chained(MAX_IFDS as u32);
        let c = Container::parse(&data).unwrap();
        assert!(c.is_clean());
        assert_eq!(c.ifds().len(), MAX_IFDS);
    }

    // ── tolerant behaviour ──────────────────────────────────────────────────

    #[test]
    fn a_corrupt_subifd_leaves_ifd0_readable() {
        let b = Build::new(false, 8);
        let mut entries = baseline(&b);
        entries.push((tags::SUB_IFDS, TYPE_LONG, 1, 0xFFFF_FF00));
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), 1);
        let ifd0 = c.ifd0().unwrap();
        assert_eq!(c.required_scalar(ifd0, tags::IMAGE_WIDTH).unwrap(), 4);
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert!(matches!(issue.error(), Error::Truncated { .. }));
        assert_eq!(issue.link(), Link::Tag(tags::SUB_IFDS));
        assert_eq!(issue.from_ifd(), 0);
        assert_eq!(issue.offset(), Some(0xFFFF_FF00));
        assert!(matches!(
            Container::parse_strict(&data),
            Err(Error::Truncated { .. })
        ));
    }

    #[test]
    fn one_bad_subifd_does_not_hide_its_siblings() {
        let b = Build::new(false, 8);
        let mut data = b
            .ifd(8, &[(tags::SUB_IFDS, TYPE_LONG, 3, 600)], 0)
            .ifd(200, &[(tags::IMAGE_WIDTH, TYPE_LONG, 1, 5)], 0)
            .ifd(400, &[(tags::IMAGE_WIDTH, TYPE_LONG, 1, 7)], 0)
            .done();
        data.resize(612, 0);
        data[600..604].copy_from_slice(&200u32.to_le_bytes());
        data[604..608].copy_from_slice(&0xFFFF_FF00u32.to_le_bytes());
        data[608..612].copy_from_slice(&400u32.to_le_bytes());
        let c = Container::parse(&data).unwrap();
        let offsets: Vec<u32> = c.ifds().iter().map(Ifd::offset).collect();
        assert_eq!(offsets, vec![8, 200, 400]);
        assert_eq!(c.ifds()[1].parent(), Some(0));
        assert_eq!(c.ifds()[2].parent(), Some(0));
        assert_eq!(c.issues().len(), 1);
        assert_eq!(c.issues()[0].offset(), Some(0xFFFF_FF00));
    }

    #[test]
    fn a_corrupt_ifd1_keeps_ifd0() {
        let mut data = Build::new(false, 8)
            .ifd(8, &[(tags::IMAGE_WIDTH, TYPE_LONG, 1, 4)], 200)
            .ifd(200, &[(tags::IMAGE_WIDTH, TYPE_LONG, 1, 5)], 0)
            .done();
        data[200..202].copy_from_slice(&1000u16.to_le_bytes());
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), 1);
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert!(matches!(issue.error(), Error::Truncated { .. }));
        assert_eq!(issue.link(), Link::Next);
        assert_eq!(issue.from_ifd(), 0);
        assert_eq!(issue.offset(), Some(200));
    }

    #[test]
    fn a_bad_subifd_is_omitted_atomically() {
        // The sub-IFD's entry table is complete but the file ends 1 or 3 bytes
        // into its next-word (0 and 2 are read since SPEC-066): the IFD is
        // omitted whole, never partially included.
        for cut in [1usize, 3] {
            let mut data = Build::new(false, 8)
                .ifd(8, &[(tags::SUB_IFDS, TYPE_LONG, 1, 200)], 0)
                .ifd(200, &[(tags::IMAGE_WIDTH, TYPE_LONG, 1, 5)], 0)
                .done();
            data.truncate(data.len() - cut);
            let c = Container::parse(&data).unwrap();
            assert_eq!(c.ifds().len(), 1);
            assert_eq!(c.issues().len(), 1);
            assert!(matches!(c.issues()[0].error(), Error::Truncated { .. }));
        }
    }

    #[test]
    fn a_malformed_subifds_tag_costs_the_branch_not_the_ifd() {
        let data = Build::new(false, 8)
            .ifd(8, &[(tags::SUB_IFDS, TYPE_SRATIONAL, 1, 200)], 300)
            .ifd(300, &[(tags::IMAGE_WIDTH, TYPE_LONG, 1, 5)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        // IFD0 is kept and its chain still followed.
        assert_eq!(c.ifds().len(), 2);
        assert_eq!(c.ifds()[1].offset(), 300);
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert_eq!(
            issue.error(),
            &Error::UnexpectedFieldType {
                tag: tags::SUB_IFDS,
                field_type: 10
            }
        );
        assert_eq!(issue.link(), Link::Tag(tags::SUB_IFDS));
        assert_eq!(issue.from_ifd(), 0);
        assert_eq!(issue.offset(), None);
    }

    #[test]
    fn a_subifds_payload_past_eof_is_a_pointer_issue() {
        let data = Build::new(false, 8)
            .ifd(8, &[(tags::SUB_IFDS, TYPE_LONG, 4, 0xFFFF_FF00)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), 1);
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert!(matches!(issue.error(), Error::Truncated { .. }));
        assert_eq!(issue.link(), Link::Tag(tags::SUB_IFDS));
        assert_eq!(issue.offset(), None);
    }

    #[test]
    fn issues_arrive_in_walk_order() {
        let mut data = Build::new(false, 8)
            .ifd(8, &[(tags::SUB_IFDS, TYPE_LONG, 1, 0xFFFF_FF00)], 200)
            .ifd(200, &[(tags::IMAGE_WIDTH, TYPE_LONG, 1, 5)], 0)
            .done();
        data[200..202].copy_from_slice(&1000u16.to_le_bytes());
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.issues().len(), 2);
        assert_eq!(c.issues()[0].link(), Link::Tag(tags::SUB_IFDS));
        assert_eq!(c.issues()[1].link(), Link::Next);
    }

    #[test]
    fn a_hostile_subifds_array_cannot_flood_the_issue_list() {
        // 100,000 sub-offsets, every one pointing back at IFD0. Since DEC-005
        // the count is capped at MAX_IFDS before any offset is decoded, so the
        // whole tag costs exactly one issue instead of a 512-issue flood.
        let n: u32 = 100_000;
        let mut data = Build::new(false, 8)
            .ifd(8, &[(tags::SUB_IFDS, TYPE_LONG, n, 600)], 0)
            .done();
        data.resize(600 + n as usize * 4, 0);
        for i in 0..n as usize {
            let at = 600 + i * 4;
            data[at..at + 4].copy_from_slice(&8u32.to_le_bytes());
        }
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), 1);
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert_eq!(
            issue.error(),
            &Error::TagTooLarge {
                tag: tags::SUB_IFDS,
                count: n,
                limit: MAX_IFDS
            }
        );
        assert_eq!(issue.offset(), None);
    }

    #[test]
    fn parse_issue_display_for_new_pointer_tags() {
        assert_eq!(Link::Tag(tags::GPS_INFO).to_string(), "tag 0x8825");
        assert_eq!(Link::Tag(tags::EXIF_IFD).to_string(), "tag 0x8769");
        assert_eq!(Link::Tag(tags::INTEROP_IFD).to_string(), "tag 0xa005");
    }

    #[test]
    fn parse_issue_display_names_error_and_location() {
        let data = Build::new(false, 8)
            .ifd(8, &[(tags::SUB_IFDS, TYPE_LONG, 1, 8)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        let text = c.issues()[0].to_string();
        assert!(!text.is_empty());
        assert!(text.contains(&Error::CyclicIfd { offset: 8 }.to_string()));
        assert!(text.contains("IFD #0"));
        assert!(text.contains("to offset 8"));
        assert_eq!(Link::Tag(330).to_string(), "tag 0x014a");
        assert_eq!(Link::Next.to_string(), "next-IFD pointer");
        let no_offset = ParseIssue::new(Error::MissingTag { tag: 1 }, Link::Next, 3, None);
        assert!(!no_offset.to_string().contains("to offset"));
    }

    // ── rationals, verbatim ─────────────────────────────────────────────────

    const EXPOSURE_BIASES: &[(i32, i32)] = &[(-382, 10000), (11150, 10000), (-1, 3), (7, -2)];

    #[test]
    fn srational_reads_signed_and_fractional_verbatim() {
        // Both byte orders: a signed-read byte-order bug would surface as a
        // different (or wildly wrong) numerator out of one of them.
        for big in [false, true] {
            let b = Build::new(big, 8);
            let block = b.srational_bytes(EXPOSURE_BIASES);
            let data = b
                .ifd(8, &[(EXPOSURE_BIAS_VALUE, TYPE_SRATIONAL, 4, 300)], 0)
                .data_at(300, &block)
                .done();

            let c = Container::parse(&data).unwrap();
            let entry = c.ifd0().unwrap().entry(EXPOSURE_BIAS_VALUE).unwrap();
            let expected: Vec<SRational> = EXPOSURE_BIASES
                .iter()
                .map(|&(num, den)| SRational { num, den })
                .collect();
            assert_eq!(c.srationals(entry).unwrap(), expected);
            // `uints()` (integer-only) must refuse this very entry, and the
            // unsigned reader must too: the signedness is the type's.
            assert!(matches!(
                c.uints(entry),
                Err(Error::UnexpectedFieldType { field_type: 10, .. })
            ));
            assert!(matches!(
                c.urationals(entry),
                Err(Error::UnexpectedFieldType { field_type: 10, .. })
            ));
        }
    }

    #[test]
    fn rational_reads_verbatim_without_integer_division() {
        // 606276/1000000 is non-integral: exactly the kind of value an
        // integer-dividing reader would reject. `urationals` keeps it verbatim.
        let pairs: &[(u32, u32)] = &[(606276, 1000000), (1000000, 1000000), (461885, 1000000)];
        for big in [false, true] {
            let b = Build::new(big, 8);
            let block = b.rational_bytes(pairs);
            let data = b
                .ifd(8, &[(tags::X_RESOLUTION, TYPE_RATIONAL, 3, 300)], 0)
                .data_at(300, &block)
                .done();

            let c = Container::parse(&data).unwrap();
            let entry = c.ifd0().unwrap().entry(tags::X_RESOLUTION).unwrap();
            let expected: Vec<URational> = pairs
                .iter()
                .map(|&(num, den)| URational { num, den })
                .collect();
            assert_eq!(c.urationals(entry).unwrap(), expected);
            // The integer reader and the signed reader both refuse the entry.
            assert!(matches!(
                c.uints(entry),
                Err(Error::UnexpectedFieldType { field_type: 5, .. })
            ));
            assert!(matches!(
                c.srationals(entry),
                Err(Error::UnexpectedFieldType { field_type: 5, .. })
            ));
        }
    }

    #[test]
    fn rational_holds_zero_denominator_and_values_above_i32_max_verbatim() {
        // Unsigned: 0/0, 5/0 and values above i32::MAX are representable and
        // returned as-is; nothing here divides or narrows.
        let u: &[(u32, u32)] = &[(0, 0), (5, 0), (u32::MAX, 0x8000_0000), (0x8000_0001, 1)];
        // Signed: the extremes and a zero denominator.
        let s: &[(i32, i32)] = &[(i32::MIN, 0), (i32::MAX, i32::MIN), (0, 0), (-1, -1)];
        for big in [false, true] {
            let b = Build::new(big, 8);
            let ublock = b.rational_bytes(u);
            let sblock = b.srational_bytes(s);
            let data = b
                .ifd(
                    8,
                    &[
                        (tags::X_RESOLUTION, TYPE_RATIONAL, 4, 300),
                        (EXPOSURE_BIAS_VALUE, TYPE_SRATIONAL, 4, 400),
                    ],
                    0,
                )
                .data_at(300, &ublock)
                .data_at(400, &sblock)
                .done();
            let c = Container::parse(&data).unwrap();
            let ifd0 = c.ifd0().unwrap();

            let got_u = c
                .urationals(ifd0.entry(tags::X_RESOLUTION).unwrap())
                .unwrap();
            let want_u: Vec<URational> =
                u.iter().map(|&(num, den)| URational { num, den }).collect();
            assert_eq!(got_u, want_u);
            assert_eq!(got_u.get(2).map(|r| r.num), Some(u32::MAX));
            assert_eq!(got_u.get(2).map(|r| r.den), Some(0x8000_0000));

            let got_s = c
                .srationals(ifd0.entry(EXPOSURE_BIAS_VALUE).unwrap())
                .unwrap();
            let want_s: Vec<SRational> =
                s.iter().map(|&(num, den)| SRational { num, den }).collect();
            assert_eq!(got_s, want_s);
        }
    }

    // ── borrowing ───────────────────────────────────────────────────────────

    #[test]
    fn payload_borrows_from_the_input_not_the_container() {
        let b = Build::new(false, 8);
        let block = b.rational_bytes(&[(1, 2), (3, 4)]);
        let data = b
            .ifd(
                8,
                &[
                    (tags::X_RESOLUTION, TYPE_RATIONAL, 2, 300),
                    (tags::IMAGE_WIDTH, TYPE_LONG, 1, 0xCAFE_F00D),
                ],
                0,
            )
            .data_at(300, &block)
            .done();

        // Both slices are taken while a `Container` exists and used after it
        // is dropped. This only compiles if `payload` returns `&'a [u8]` tied
        // to `data`, not to `&self` (DEC-002).
        let (external, inline): (&[u8], &[u8]) = {
            let c = Container::parse(&data).unwrap();
            let ifd0 = c.ifd0().unwrap();
            let external = c.payload(ifd0.entry(tags::X_RESOLUTION).unwrap()).unwrap();
            let inline = c.payload(ifd0.entry(tags::IMAGE_WIDTH).unwrap()).unwrap();
            (external, inline)
        };

        assert_eq!(external, &data[300..316]);
        assert_eq!(inline, &0xCAFE_F00Du32.to_le_bytes());
        // No copy: each slice points into the input buffer itself.
        let range = data.as_ptr_range();
        assert!(range.contains(&external.as_ptr()));
        assert!(range.contains(&inline.as_ptr()));
        assert_eq!(external.as_ptr(), data[300..].as_ptr());
    }

    // ── walk order and error surface ────────────────────────────────────────

    #[test]
    fn subifd_offsets_are_walked_in_order_and_recorded_with_their_parent() {
        let b = Build::new(false, 8);
        let plane = baseline(&b);
        let mut data = b
            .ifd(
                8,
                &[
                    (tags::NEW_SUBFILE_TYPE, TYPE_LONG, 1, 1),
                    (tags::SUB_IFDS, TYPE_LONG, 2, 600),
                ],
                0,
            )
            .ifd(200, &plane, 0)
            .ifd(400, &[(tags::IMAGE_WIDTH, TYPE_LONG, 1, 7)], 0)
            .done();
        data.resize(608, 0);
        data[600..604].copy_from_slice(&200u32.to_le_bytes());
        data[604..608].copy_from_slice(&400u32.to_le_bytes());
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), 3);
        assert_eq!(c.ifds()[1].offset(), 200);
        assert_eq!(c.ifds()[1].depth(), 1);
        assert_eq!(c.ifds()[1].parent(), Some(0));
        assert_eq!(c.ifds()[2].offset(), 400);
        assert!(c.is_clean());
        assert!(c.issues().is_empty());
    }

    #[test]
    fn every_error_variant_this_module_returns_displays_something() {
        // Display is the only surface a consumer has for these; an empty one
        // is a silent error (constraint: errors carry their context).
        let errors = [
            Error::Truncated { at: 1, len: 2 },
            Error::NotTiff { mark: *b"XX" },
            Error::UnsupportedTiffVersion { version: 43 },
            Error::CyclicIfd { offset: 8 },
            Error::IfdDepthExceeded { limit: 8 },
            Error::TooManyIfds { limit: 512 },
            Error::UnexpectedFieldType {
                tag: 1,
                field_type: 250,
            },
            Error::ValueOverflow { tag: 1 },
            Error::TagTooLarge {
                tag: 1,
                count: 2,
                limit: 3,
            },
            Error::MissingTag { tag: 256 },
            Error::OffsetOutOfRange { offset: 9 },
            Error::BadPointerCount {
                tag: 0x8769,
                count: 2,
            },
            Error::NotJpeg { mark: [1, 2] },
            Error::StrayBytes { at: 3, len: 4 },
            Error::BadSegmentLength {
                marker: 0xE1,
                length: 1,
            },
            Error::MissingSos,
            Error::MissingEoi,
            Error::TooManySegments { limit: 4096 },
            Error::TooManyIssues { limit: 1024 },
            Error::ExtraExif { at: 5 },
            Error::RegionTooShort {
                what: "x",
                at: 1,
                need: 2,
                have: 1,
            },
            Error::IccChunkMismatch { at: 9 },
            Error::TooManyEntries { limit: 65_536 },
            Error::MpfMalformed { at: 3 },
            Error::MpfImageOutsideInput { at: 3, index: 2 },
            Error::MpfImageNotJpeg { at: 3, index: 2 },
            Error::TooManyMpfImages { at: 3, limit: 16 },
        ];
        for e in &errors {
            assert!(!e.to_string().is_empty(), "{e:?} has an empty Display");
        }

        // The list above must be the whole enum: this match has no wildcard
        // (within the crate `#[non_exhaustive]` does not force one), so a new
        // variant fails to compile here until it is added, and the index check
        // proves every variant is in the list exactly once.
        fn index(e: &Error) -> usize {
            match e {
                Error::Truncated { .. } => 0,
                Error::NotTiff { .. } => 1,
                Error::UnsupportedTiffVersion { .. } => 2,
                Error::CyclicIfd { .. } => 3,
                Error::IfdDepthExceeded { .. } => 4,
                Error::TooManyIfds { .. } => 5,
                Error::UnexpectedFieldType { .. } => 6,
                Error::ValueOverflow { .. } => 7,
                Error::TagTooLarge { .. } => 8,
                Error::MissingTag { .. } => 9,
                Error::OffsetOutOfRange { .. } => 10,
                Error::BadPointerCount { .. } => 11,
                Error::NotJpeg { .. } => 12,
                Error::StrayBytes { .. } => 13,
                Error::BadSegmentLength { .. } => 14,
                Error::MissingSos => 15,
                Error::MissingEoi => 16,
                Error::TooManySegments { .. } => 17,
                Error::TooManyIssues { .. } => 18,
                Error::ExtraExif { .. } => 19,
                Error::RegionTooShort { .. } => 20,
                Error::IccChunkMismatch { .. } => 21,
                Error::TooManyEntries { .. } => 22,
                Error::MpfMalformed { .. } => 23,
                Error::MpfImageOutsideInput { .. } => 24,
                Error::MpfImageNotJpeg { .. } => 25,
                Error::TooManyMpfImages { .. } => 26,
                Error::NotPng { .. } => 27,
                Error::BadChunkCrc { .. } => 28,
                Error::BadChunkType { .. } => 29,
                Error::BadChunkLength { .. } => 30,
                Error::MissingIhdr => 31,
                Error::BadIhdr { .. } => 32,
                Error::MissingIend => 33,
                Error::TooManyChunks { .. } => 34,
                Error::ImproperExifHeader { .. } => 35,
                Error::BadTextChunk { .. } => 36,
                Error::BadIccpChunk { .. } => 37,
                Error::TooManyRegions { .. } => 38,
                Error::NotWebp { .. } => 39,
                Error::RiffSizeMismatch { .. } => 40,
                Error::MissingPad { .. } => 41,
                Error::BadVp8x { .. } => 42,
                Error::MisplacedVp8x { .. } => 43,
                Error::ChunkFlagMismatch { .. } => 44,
                Error::MetadataWithoutVp8x => 45,
                Error::NonCanonicalChunkId { .. } => 46,
                Error::NotIsobmff { .. } => 47,
                Error::BadBoxSize { .. } => 48,
                Error::BadFtyp { .. } => 49,
                Error::UnsupportedBoxVersion { .. } => 50,
                Error::BadIlocField { .. } => 51,
                Error::ItemCountMismatch { .. } => 52,
                Error::DuplicateItem { .. } => 53,
                Error::ExtentOutOfRange { .. } => 54,
                Error::ExtraMeta { .. } => 55,
                Error::MissingMeta => 56,
                Error::TooManyBoxes { .. } => 57,
                Error::TooManyItems { .. } => 58,
                Error::NoItemExtents { .. } => 59,
                Error::ProtectedItem { .. } => 60,
                Error::UnsupportedItemLocation { .. } => 61,
                Error::EmptyItem { .. } => 62,
                Error::FragmentedItem { .. } => 63,
                Error::ItemTooLarge { .. } => 64,
                Error::MissingExifOffset { .. } => 65,
                Error::ExifOffsetOutOfRange { .. } => 66,
                Error::TooManyExifBlocks { .. } => 67,
                Error::NonstandardIlocFieldSize { .. } => 68,
                Error::UnreadMetadataBox { .. } => 69,
                Error::NextIfdPointerMissing { .. } => 70,
            }
        }
        let indices: Vec<usize> = errors.iter().map(index).collect();
        assert_eq!(indices, (0..27).collect::<Vec<usize>>());
    }

    // ── pointer tags (SPEC-004, DEC-005) ─────────────────────────────────────

    /// A single-offset pointer entry: `LONG`, count 1.
    fn ptr(tag: u16, to: u32) -> (u16, u16, u32, u32) {
        (tag, TYPE_LONG, 1, to)
    }

    fn kinds(c: &Container<'_>) -> Vec<IfdKind> {
        c.ifds().iter().map(Ifd::kind).collect()
    }

    fn offsets(c: &Container<'_>) -> Vec<u32> {
        c.ifds().iter().map(Ifd::offset).collect()
    }

    #[test]
    fn exif_gps_and_interop_are_reached_and_labelled() {
        for big in [false, true] {
            let b = Build::new(big, 8);
            let mut ifd0 = baseline(&b);
            ifd0.push(ptr(tags::EXIF_IFD, 100));
            ifd0.push(ptr(tags::GPS_INFO, 300));
            let data = b
                .ifd(8, &ifd0, 0)
                .ifd(100, &[ptr(tags::INTEROP_IFD, 200)], 0)
                .ifd(200, &[], 0)
                .ifd(300, &[], 0)
                .done();
            let c = Container::parse(&data).unwrap();
            assert!(c.is_clean(), "{:?}", c.issues());
            // Depth first: E's Interop is walked inside E, before IFD0's GPS.
            assert_eq!(offsets(&c), vec![8, 100, 200, 300]);
            assert_eq!(
                kinds(&c),
                vec![IfdKind::Ifd0, IfdKind::Exif, IfdKind::Interop, IfdKind::Gps]
            );
            let parents: Vec<Option<usize>> = c.ifds().iter().map(Ifd::parent).collect();
            assert_eq!(parents, vec![None, Some(0), Some(1), Some(0)]);
            let depths: Vec<u32> = c.ifds().iter().map(Ifd::depth).collect();
            assert_eq!(depths, vec![0, 1, 2, 1]);
            assert_eq!(c.ifd_of_kind(IfdKind::Gps).unwrap().offset(), 300);
            assert_eq!(c.ifd_of_kind(IfdKind::Exif).unwrap().offset(), 100);
            assert_eq!(c.ifd_of_kind(IfdKind::Interop).unwrap().offset(), 200);
            assert!(c.ifd_of_kind(IfdKind::Ifd1).is_none());
            let ifd0 = c.ifd0().unwrap();
            assert_eq!(ifd0.kind(), IfdKind::Ifd0);
            assert_eq!(c.required_scalar(ifd0, tags::IMAGE_WIDTH).unwrap(), 4);
        }
    }

    #[test]
    fn an_ifd0_chain_is_labelled_ifd1_then_chain() {
        let data = Build::new(false, 8)
            .ifd(8, &[], 100)
            .ifd(100, &[], 200)
            .ifd(200, &[], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert!(c.is_clean());
        assert_eq!(
            kinds(&c),
            vec![IfdKind::Ifd0, IfdKind::Ifd1, IfdKind::Chain]
        );
        assert_eq!(c.ifd_of_kind(IfdKind::Ifd1).unwrap().offset(), 100);

        // A chain inside a SubIFDs branch stays `Sub`; the top-level chain
        // still counts Ifd1 / Chain around it.
        let data = Build::new(false, 8)
            .ifd(8, &[ptr(tags::SUB_IFDS, 300)], 100)
            .ifd(100, &[], 200)
            .ifd(200, &[], 0)
            .ifd(300, &[], 400)
            .ifd(400, &[], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert!(c.is_clean());
        assert_eq!(offsets(&c), vec![8, 300, 400, 100, 200]);
        assert_eq!(
            kinds(&c),
            vec![
                IfdKind::Ifd0,
                IfdKind::Sub,
                IfdKind::Sub,
                IfdKind::Ifd1,
                IfdKind::Chain
            ]
        );
    }

    #[test]
    fn a_chain_pointer_inside_a_leaf_ifd_is_not_followed() {
        // The Exif, GPS and Interop IFDs all carry a next-word to a valid IFD.
        let data = Build::new(false, 8)
            .ifd(8, &[ptr(tags::EXIF_IFD, 100), ptr(tags::GPS_INFO, 300)], 0)
            .ifd(100, &[ptr(tags::INTEROP_IFD, 200)], 500)
            .ifd(200, &[], 500)
            .ifd(300, &[], 500)
            .ifd(500, &[], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert!(c.is_clean(), "{:?}", c.issues());
        assert_eq!(offsets(&c), vec![8, 100, 200, 300]);
        for ifd in &c.ifds()[1..] {
            assert_eq!(ifd.next(), 500);
        }
    }

    #[test]
    fn pointer_tags_in_unexpected_places_are_ignored_silently() {
        // 0xA005 in IFD0; 0x8769 inside the Exif IFD; 0x8825 inside the GPS
        // IFD. The targets at 200 and 300 are valid IFDs that must not appear.
        let data = Build::new(false, 8)
            .ifd(
                8,
                &[
                    ptr(tags::EXIF_IFD, 100),
                    ptr(tags::GPS_INFO, 150),
                    ptr(tags::INTEROP_IFD, 200),
                ],
                0,
            )
            .ifd(100, &[ptr(tags::EXIF_IFD, 300)], 0)
            .ifd(
                150,
                &[ptr(tags::GPS_INFO, 300), ptr(tags::INTEROP_IFD, 200)],
                0,
            )
            .ifd(200, &[], 0)
            .ifd(300, &[], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert!(c.is_clean(), "{:?}", c.issues());
        assert_eq!(offsets(&c), vec![8, 100, 150]);

        // 0xA005 inside a Sub IFD is ignored too.
        let data = Build::new(false, 8)
            .ifd(8, &[ptr(tags::SUB_IFDS, 100)], 0)
            .ifd(100, &[ptr(tags::INTEROP_IFD, 200)], 0)
            .ifd(200, &[], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert!(c.is_clean(), "{:?}", c.issues());
        assert_eq!(offsets(&c), vec![8, 100]);
    }

    #[test]
    fn duplicate_pointer_tags_use_the_first_entry() {
        let data = Build::new(false, 8)
            .ifd(8, &[ptr(tags::EXIF_IFD, 100), ptr(tags::EXIF_IFD, 200)], 0)
            .ifd(100, &[], 0)
            .ifd(200, &[], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert!(c.is_clean());
        assert_eq!(offsets(&c), vec![8, 100]);
    }

    // ── pointer tags: tolerance ─────────────────────────────────────────────

    /// IFD0 (baseline + Exif at 100 + GPS at `gps`), an empty Exif IFD at 100.
    fn with_gps(gps: u32) -> Vec<u8> {
        let b = Build::new(false, 8);
        let mut ifd0 = baseline(&b);
        ifd0.push(ptr(tags::EXIF_IFD, 100));
        ifd0.push(ptr(tags::GPS_INFO, gps));
        b.ifd(8, &ifd0, 0).ifd(100, &[], 0).done()
    }

    #[test]
    fn a_corrupt_gps_ifd_leaves_ifd0_and_exif_readable() {
        let mut data = with_gps(200);
        data.resize(260, 0);
        // A GPS IFD whose entry count runs past EOF.
        data[200..202].copy_from_slice(&1000u16.to_le_bytes());
        let c = Container::parse(&data).unwrap();
        assert_eq!(kinds(&c), vec![IfdKind::Ifd0, IfdKind::Exif]);
        let ifd0 = c.ifd0().unwrap();
        assert_eq!(c.required_scalar(ifd0, tags::IMAGE_WIDTH).unwrap(), 4);
        assert!(c.ifd_of_kind(IfdKind::Gps).is_none());
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert!(matches!(issue.error(), Error::Truncated { .. }));
        assert_eq!(issue.link(), Link::Tag(tags::GPS_INFO));
        assert_eq!(issue.from_ifd(), 0);
        assert_eq!(issue.offset(), Some(200));
        assert!(matches!(
            Container::parse_strict(&data),
            Err(Error::Truncated { .. })
        ));
    }

    #[test]
    fn a_gps_pointer_past_eof_with_a_readable_exif_ifd() {
        let data = with_gps(0xFFFF_FF00);
        let c = Container::parse(&data).unwrap();
        assert_eq!(kinds(&c), vec![IfdKind::Ifd0, IfdKind::Exif]);
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert!(matches!(issue.error(), Error::Truncated { .. }));
        assert_eq!(issue.link(), Link::Tag(tags::GPS_INFO));
        assert_eq!(issue.from_ifd(), 0);
        assert_eq!(issue.offset(), Some(0xFFFF_FF00));
        assert!(c.ifd_of_kind(IfdKind::Gps).is_none());
        assert!(matches!(
            Container::parse_strict(&data),
            Err(Error::Truncated { .. })
        ));
    }

    #[test]
    fn a_pointer_with_the_wrong_type_costs_the_branch_not_the_ifd() {
        for ty in [TYPE_SHORT, TYPE_RATIONAL] {
            let data = Build::new(false, 8)
                .ifd(
                    8,
                    &[ptr(tags::EXIF_IFD, 100), (tags::GPS_INFO, ty, 1, 0)],
                    300,
                )
                .ifd(100, &[], 0)
                .ifd(300, &[], 0)
                .done();
            let c = Container::parse(&data).unwrap();
            // IFD0 and Exif kept, and the chain to IFD1 still followed.
            assert_eq!(offsets(&c), vec![8, 100, 300]);
            assert_eq!(c.issues().len(), 1);
            let issue = &c.issues()[0];
            assert_eq!(
                issue.error(),
                &Error::UnexpectedFieldType {
                    tag: tags::GPS_INFO,
                    field_type: ty
                }
            );
            assert_eq!(issue.link(), Link::Tag(tags::GPS_INFO));
            assert_eq!(issue.from_ifd(), 0);
            assert_eq!(issue.offset(), None);
        }
    }

    #[test]
    fn a_pointer_with_the_wrong_count_is_typed() {
        // Count 2 points at an external payload that is absent; count 0 is
        // inline and must not read garbage. Both are checked before the
        // payload is touched.
        for count in [2u32, 0] {
            let data = Build::new(false, 8)
                .ifd(8, &[(tags::EXIF_IFD, TYPE_LONG, count, 0xFFFF_FF00)], 300)
                .ifd(300, &[], 0)
                .done();
            let c = Container::parse(&data).unwrap();
            assert_eq!(offsets(&c), vec![8, 300]);
            assert_eq!(c.issues().len(), 1);
            let issue = &c.issues()[0];
            assert_eq!(
                issue.error(),
                &Error::BadPointerCount {
                    tag: tags::EXIF_IFD,
                    count
                }
            );
            assert_eq!(issue.link(), Link::Tag(tags::EXIF_IFD));
            assert_eq!(issue.from_ifd(), 0);
            assert_eq!(issue.offset(), None);
        }
    }

    #[test]
    fn a_zero_pointer_value_is_skipped_silently() {
        let data = Build::new(false, 8)
            .ifd(8, &[ptr(tags::GPS_INFO, 0)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert!(c.is_clean());
        assert_eq!(c.ifds().len(), 1);
        assert!(c.ifd_of_kind(IfdKind::Gps).is_none());
    }

    #[test]
    fn exif_pointing_back_at_ifd0_is_cyclic() {
        let data = Build::new(false, 8)
            .ifd(8, &[ptr(tags::EXIF_IFD, 8)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), 1);
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert_eq!(issue.error(), &Error::CyclicIfd { offset: 8 });
        assert_eq!(issue.link(), Link::Tag(tags::EXIF_IFD));
        assert_eq!(issue.from_ifd(), 0);
        assert_eq!(issue.offset(), Some(8));
        assert!(matches!(
            Container::parse_strict(&data),
            Err(Error::CyclicIfd { offset: 8 })
        ));
    }

    #[test]
    fn exif_and_gps_pointing_at_the_same_ifd_report_the_second() {
        let data = Build::new(false, 8)
            .ifd(8, &[ptr(tags::EXIF_IFD, 100), ptr(tags::GPS_INFO, 100)], 0)
            .ifd(100, &[], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(kinds(&c), vec![IfdKind::Ifd0, IfdKind::Exif]);
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert_eq!(issue.error(), &Error::CyclicIfd { offset: 100 });
        assert_eq!(issue.link(), Link::Tag(tags::GPS_INFO));
        assert_eq!(issue.offset(), Some(100));
    }

    #[test]
    fn a_bad_interop_pointer_keeps_the_exif_ifd() {
        let data = Build::new(false, 8)
            .ifd(8, &[ptr(tags::EXIF_IFD, 100)], 0)
            .ifd(100, &[ptr(tags::INTEROP_IFD, 0xFFFF_FF00)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(kinds(&c), vec![IfdKind::Ifd0, IfdKind::Exif]);
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert!(matches!(issue.error(), Error::Truncated { .. }));
        assert_eq!(issue.link(), Link::Tag(tags::INTEROP_IFD));
        assert_eq!(issue.from_ifd(), 1);
        assert_eq!(issue.offset(), Some(0xFFFF_FF00));
    }

    #[test]
    fn issues_arrive_in_walk_order_across_pointer_kinds() {
        let bad = 0xFFFF_FF00;
        let data = Build::new(false, 8)
            .ifd(
                8,
                &[
                    ptr(tags::SUB_IFDS, bad),
                    ptr(tags::EXIF_IFD, bad),
                    ptr(tags::GPS_INFO, bad),
                ],
                0,
            )
            .done();
        let c = Container::parse(&data).unwrap();
        let links: Vec<Link> = c.issues().iter().map(ParseIssue::link).collect();
        assert_eq!(
            links,
            vec![
                Link::Tag(tags::SUB_IFDS),
                Link::Tag(tags::EXIF_IFD),
                Link::Tag(tags::GPS_INFO)
            ]
        );
    }

    // ── pointer tags: bounds and work ───────────────────────────────────────

    #[test]
    fn a_subifds_count_above_the_cap_is_rejected_before_decoding() {
        // The payload is absent (offset past EOF), so decoding it would yield
        // `Truncated`; the expected issue proves the cap ran first.
        let n: u32 = 100_000;
        let data = Build::new(false, 8)
            .ifd(8, &[(tags::SUB_IFDS, TYPE_LONG, n, 0xFFFF_FF00)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), 1);
        assert_eq!(c.issues().len(), 1);
        let issue = &c.issues()[0];
        assert_eq!(
            issue.error(),
            &Error::TagTooLarge {
                tag: tags::SUB_IFDS,
                count: n,
                limit: MAX_IFDS
            }
        );
        assert_eq!(issue.link(), Link::Tag(tags::SUB_IFDS));
        assert_eq!(issue.offset(), None);
    }

    #[test]
    fn a_subifds_count_one_over_the_cap_is_rejected_before_decoding() {
        // MAX_IFDS + 1 offsets with the payload absent: the cap is exact, so
        // this must be `TagTooLarge` and not a `Truncated` from decoding. An
        // off-by-one cap (`n > MAX_IFDS + 1`) would let it through to decode.
        let n = u32::try_from(MAX_IFDS).unwrap() + 1;
        let data = Build::new(false, 8)
            .ifd(8, &[(tags::SUB_IFDS, TYPE_LONG, n, 0xFFFF_FF00)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.issues().len(), 1);
        assert_eq!(
            c.issues()[0].error(),
            &Error::TagTooLarge {
                tag: tags::SUB_IFDS,
                count: n,
                limit: MAX_IFDS
            }
        );
    }

    #[test]
    fn a_subifds_count_at_the_cap_is_accepted() {
        // 512 offsets, all pointing at IFD0. IFD0 is attempt 1; offsets
        // 1..=511 are attempts 2..=512 (cyclic, one issue each); offset 512 is
        // attempt 513, over budget.
        let n = MAX_IFDS as u32;
        let mut data = Build::new(false, 8)
            .ifd(8, &[(tags::SUB_IFDS, TYPE_LONG, n, 600)], 0)
            .done();
        data.resize(600 + n as usize * 4, 0);
        for i in 0..n as usize {
            let at = 600 + i * 4;
            data[at..at + 4].copy_from_slice(&8u32.to_le_bytes());
        }
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.issues().len(), 512);
        let (last, cyclic) = c.issues().split_last().unwrap();
        assert_eq!(cyclic.len(), 511);
        for issue in cyclic {
            assert_eq!(issue.error(), &Error::CyclicIfd { offset: 8 });
        }
        assert_eq!(last.error(), &Error::TooManyIfds { limit: MAX_IFDS });
    }

    #[test]
    fn nothing_is_recorded_after_the_budget_halts_the_walk() {
        // IFD0: SubIFDs -> a 600-IFD chain, then a malformed Exif and GPS.
        // The chain exhausts the budget; the pointers after it must not add
        // issues once the walk is halted.
        let n: u32 = 600;
        let mut b = Build::new(false, 8).ifd(
            8,
            &[
                ptr(tags::SUB_IFDS, 100),
                (tags::EXIF_IFD, TYPE_SHORT, 1, 0),
                (tags::GPS_INFO, TYPE_LONG, 2, 0),
            ],
            0,
        );
        for i in 0..n {
            let at = 100 + i * 20;
            let next = if i + 1 < n { at + 20 } else { 0 };
            b = b.ifd(at, &[], next);
        }
        let data = b.done();
        let c = Container::parse(&data).unwrap();
        let last = c.issues().last().unwrap();
        assert_eq!(last.error(), &Error::TooManyIfds { limit: MAX_IFDS });
        let halts = c
            .issues()
            .iter()
            .filter(|i| matches!(i.error(), Error::TooManyIfds { .. }))
            .count();
        assert_eq!(halts, 1);
        assert_eq!(c.issues().len(), 1);
    }

    #[test]
    fn the_issue_list_never_exceeds_max_issues() {
        // Every IFD of a MAX_IFDS-long chain carries all four pointer tags,
        // each malformed (wrong type). Exif / GPS / SubIFDs each cost one
        // issue per IFD; Interop is ignored outside an Exif IFD.
        let n = MAX_IFDS as u32;
        let mut b = Build::new(false, 8);
        for i in 0..n {
            let at = 8 + i * 60;
            // The last IFD points one past the budget so the chain ends in
            // TooManyIfds.
            let next = at + 60;
            b = b.ifd(
                at,
                &[
                    (tags::SUB_IFDS, TYPE_SRATIONAL, 1, 0),
                    (tags::EXIF_IFD, TYPE_SHORT, 1, 0),
                    (tags::GPS_INFO, TYPE_SHORT, 1, 0),
                    (tags::INTEROP_IFD, TYPE_SHORT, 1, 0),
                ],
                next,
            );
        }
        let data = b.done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), MAX_IFDS);
        assert_eq!(c.issues().len(), 3 * MAX_IFDS + 1);
        assert!(c.issues().len() <= MAX_ISSUES);
        let last = c.issues().last().unwrap();
        assert_eq!(last.error(), &Error::TooManyIfds { limit: MAX_IFDS });
    }

    // ── the total entry budget (SPEC-017, DEC-001) ──────────────────────────

    /// IFD0 with a `SubIFDs` array of `subs` offsets (plus `extra` IFD0
    /// entries), the sub-IFDs at offsets two bytes apart so their tables
    /// overlap. Every sub-IFD declares `c` entries; the bytes under the tables
    /// are `0xFF` and the next-words are zero. `pad` zero bytes are appended
    /// (each 12 of them raise the budget by one).
    fn overlapping(c: u16, subs: usize, extra: &[(u16, u16, u32, u32)], pad: usize) -> Vec<u8> {
        let array_at = 8 + 2 + 12 * (1 + extra.len()) + 4;
        let base = array_at + 4 * subs;
        let mut out = b"II\x2A\x00\x08\x00\x00\x00".to_vec();
        out.extend_from_slice(&u16::try_from(1 + extra.len()).unwrap().to_le_bytes());
        let mut entries = vec![(
            tags::SUB_IFDS,
            TYPE_LONG,
            u32::try_from(subs).unwrap(),
            u32::try_from(array_at).unwrap(),
        )];
        entries.extend_from_slice(extra);
        for (tag, ty, count, value) in entries {
            out.extend_from_slice(&tag.to_le_bytes());
            out.extend_from_slice(&ty.to_le_bytes());
            out.extend_from_slice(&count.to_le_bytes());
            out.extend_from_slice(&value.to_le_bytes());
        }
        out.extend_from_slice(&0u32.to_le_bytes());
        for k in 0..subs {
            out.extend_from_slice(&u32::try_from(base + 2 * k).unwrap().to_le_bytes());
        }
        let region = 2 * subs.saturating_sub(1) + 2 + 12 * usize::from(c) + 4;
        out.resize(base + region, 0xFF);
        // Zero every sub-IFD's next-word (they all lie at or after this).
        let next_words = base + 2 + 12 * usize::from(c);
        for b in out.iter_mut().skip(next_words) {
            *b = 0;
        }
        for k in 0..subs {
            let at = base + 2 * k;
            out[at..at + 2].copy_from_slice(&c.to_le_bytes());
        }
        out.resize(out.len() + pad, 0);
        out
    }

    /// The N-sub-IFD shape of the SPEC-012 measurement: every sub-IFD claims
    /// 65,535 entries inside the same ~786 KB.
    fn hostile_overlap(n_sub: usize) -> Vec<u8> {
        const ENTRIES: usize = 0xFFFF;
        let array_at = 8 + 2 + 12 + 4;
        let base = array_at + 4 * n_sub;
        let base = base + (base % 2);
        let mut out = b"II\x2A\x00\x08\x00\x00\x00".to_vec();
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&330u16.to_le_bytes());
        out.extend_from_slice(&4u16.to_le_bytes());
        out.extend_from_slice(&u32::try_from(n_sub).unwrap().to_le_bytes());
        out.extend_from_slice(&u32::try_from(array_at).unwrap().to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        for k in 0..n_sub {
            out.extend_from_slice(&u32::try_from(base + 2 * k).unwrap().to_le_bytes());
        }
        while out.len() < base {
            out.push(0);
        }
        out.resize(
            base + 2 * n_sub.saturating_sub(1) + 2 + 12 * ENTRIES + 4,
            0xFF,
        );
        for b in out.iter_mut().skip(base + 2 + 12 * ENTRIES) {
            *b = 0;
        }
        out
    }

    #[test]
    fn entry_budget_is_input_length_over_twelve() {
        assert_eq!(entry_budget(0), 0);
        assert_eq!(entry_budget(11), 0);
        assert_eq!(entry_budget(12), 1);
        assert_eq!(entry_budget(13), 1);
        assert_eq!(entry_budget(24), 2);
        assert_eq!(entry_budget(usize::MAX), usize::MAX / 12);
    }

    #[test]
    fn a_total_exactly_on_the_budget_parses_clean() {
        // IFD0 (1 entry) + two overlapping sub-IFDs of 2 entries: 5 entries
        // in a 66-byte file, budget 66 / 12 = 5.
        let data = overlapping(2, 2, &[], 0);
        assert_eq!(data.len(), 66);
        let c = Container::parse(&data).unwrap();
        assert!(c.is_clean(), "{:?}", c.issues());
        assert_eq!(c.ifds().len(), 3);
        assert_eq!(c.entry_count(), 5);
        assert_eq!(c.entry_count(), entry_budget(data.len()));
    }

    #[test]
    fn one_entry_over_the_budget_omits_that_ifd_and_halts() {
        // 1 + 3 + 3 = 7 entries in a 78-byte file: budget 6.
        let data = overlapping(3, 2, &[], 0);
        assert_eq!(data.len(), 78);
        assert_eq!(entry_budget(data.len()), 6);
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.issues().len(), 1, "{:?}", c.issues());
        let issue = &c.issues()[0];
        assert_eq!(issue.error(), &Error::TooManyEntries { limit: 6 });
        assert_eq!(issue.link(), Link::Tag(tags::SUB_IFDS));
        assert_eq!(issue.from_ifd(), 0);
        assert_eq!(issue.offset(), Some(36));
        // Omitted atomically: the second sub-IFD is absent, not truncated.
        assert_eq!(offsets(&c), vec![8, 34]);
        assert_eq!(c.entry_count(), 4);
        assert!(!c.is_clean());
    }

    #[test]
    fn the_over_budget_ifd_allocates_no_entries() {
        // The order inside `follow`/`read_ifd`, pinned (SPEC-017 handoff):
        // attempts (TooManyIfds), depth, cycle; then in `read_ifd` the count
        // word, the table's bounds (Truncated), and only then count-vs-budget,
        // all before the `Vec<Entry>` is allocated or any entry decoded.
        //
        // In bounds and over budget: the budget error.
        let data = overlapping(3, 2, &[], 0);
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.issues()[0].error(), &Error::TooManyEntries { limit: 6 });
        // The same tables with the file cut short so the second table runs
        // past the end: Truncated wins (a table that is not there holds no
        // entries to count), the walk is not halted and the budget is intact.
        let cut = data.get(..data.len() - 12).unwrap();
        let c = Container::parse(cut).unwrap();
        assert!(matches!(c.issues()[0].error(), Error::Truncated { .. }));
        // Direct: the decision is made from the declared count alone.
        let ok = Container::parse(&data).unwrap();
        assert_eq!(
            ok.read_ifd(36, 2).map(|(e, _)| e.len()),
            Err(Error::TooManyEntries { limit: 6 })
        );
        assert_eq!(ok.read_ifd(36, 3).map(|(e, _)| e.len()), Ok(3));
    }

    #[test]
    fn entries_before_the_crossing_ifd_are_kept_and_readable() {
        let data = overlapping(3, 2, &[], 0);
        let c = Container::parse(&data).unwrap();
        let ifd0 = c.ifd0().unwrap();
        assert_eq!(ifd0.entries().len(), 1);
        assert!(ifd0.has(tags::SUB_IFDS));
        let first_sub = c.ifds().get(1).unwrap();
        assert_eq!(first_sub.kind(), IfdKind::Sub);
        assert_eq!(first_sub.entries().len(), 3);
        // The count word of the second sub-IFD lies in this entry's tag.
        assert!(first_sub.has(3));
    }

    #[test]
    fn ifd0_is_counted_in_the_budget() {
        // Without IFD0 the two sub-IFDs total 6, exactly the budget of the
        // 78-byte file; with IFD0's entry it is 7 and the second is omitted.
        let data = overlapping(3, 2, &[], 0);
        assert_eq!(entry_budget(data.len()), 6);
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), 2);
        assert_eq!(c.entry_count(), 1 + 3);
        // Two more IFD0 entries in 24 more bytes: budget 8; IFD0's 3 plus
        // the first sub-IFD's 3 leave 2, so the second (3) is omitted.
        let more = overlapping(3, 2, &[ptr(0x0100, 0), ptr(0x0101, 0)], 0);
        assert_eq!(entry_budget(more.len()), 8);
        let c = Container::parse(&more).unwrap();
        assert_eq!(c.ifd0().unwrap().entries().len(), 3);
        assert_eq!(c.entry_count(), 6);
        assert_eq!(
            c.issues().last().map(|i| i.error()),
            Some(&Error::TooManyEntries { limit: 8 })
        );
    }

    #[test]
    fn too_many_entries_is_the_last_issue_and_never_with_too_many_ifds() {
        // The crossing is followed by a third sub-IFD and a malformed Exif
        // pointer; none of them may be recorded after the halt.
        let data = overlapping(4, 3, &[(tags::EXIF_IFD, TYPE_SHORT, 1, 0)], 0);
        assert_eq!(entry_budget(data.len()), 9);
        let c = Container::parse(&data).unwrap();
        let errs: Vec<&Error> = c.issues().iter().map(|i| i.error()).collect();
        assert_eq!(errs, vec![&Error::TooManyEntries { limit: 9 }]);
        assert_eq!(c.ifds().len(), 2);
        // A walk that exhausts the IFD budget retains few entries and so ends
        // in TooManyIfds alone.
        let mut b = Build::new(false, 8);
        for i in 0..600u32 {
            let at = 8 + i * 20;
            b = b.ifd(at, &[], at + 20);
        }
        let chain = b.done();
        let c = Container::parse(&chain).unwrap();
        let halts = c
            .issues()
            .iter()
            .filter(|i| {
                matches!(
                    i.error(),
                    Error::TooManyIfds { .. } | Error::TooManyEntries { .. }
                )
            })
            .count();
        assert_eq!(halts, 1);
        assert_eq!(
            c.issues().last().unwrap().error(),
            &Error::TooManyIfds { limit: MAX_IFDS }
        );
    }

    #[test]
    fn the_hostile_overlapping_subifds_file_is_bounded() {
        let data = hostile_overlap(MAX_IFDS - 1);
        assert_eq!(data.len(), 789_516);
        let c = Container::parse(&data).unwrap();
        let budget = entry_budget(data.len());
        assert_eq!(budget, 65_793);
        assert!(c.entry_count() <= budget, "{} entries", c.entry_count());
        // IFD0 (1) + the first sub-IFD (65,535) fit; the second would cross.
        assert_eq!(c.ifds().len(), 2);
        assert_eq!(c.entry_count(), 65_536);
        assert_eq!(c.issues().len(), 1);
        assert_eq!(
            c.issues()[0].error(),
            &Error::TooManyEntries { limit: budget }
        );
        assert!(!c
            .issues()
            .iter()
            .any(|i| matches!(i.error(), Error::TooManyIfds { .. })));
    }

    #[test]
    fn max_issues_bound_still_holds_with_the_entry_budget() {
        // 511 chain IFDs, each with three malformed pointer tags (Exif, GPS,
        // SubIFDs: 3 issues each), then a 512th IFD that crosses the entry
        // budget: its count word sits in the unused gap of the first chain
        // IFD's slot, so its table overlaps the whole chain.
        let n = MAX_IFDS as u32 - 1;
        let mut b = Build::new(false, 8);
        let gap_count_at = 8 + 54;
        for i in 0..n {
            let at = 8 + i * 60;
            let next = if i + 1 < n { at + 60 } else { gap_count_at };
            b = b.ifd(
                at,
                &[
                    (tags::SUB_IFDS, TYPE_SRATIONAL, 1, 0),
                    (tags::EXIF_IFD, TYPE_SHORT, 1, 0),
                    (tags::GPS_INFO, TYPE_SHORT, 1, 0),
                    (tags::INTEROP_IFD, TYPE_SHORT, 1, 0),
                ],
                next,
            );
        }
        let mut data = b.done();
        let at = gap_count_at as usize;
        let rest = data.len() - at - 6;
        let c = u16::try_from(rest / 12).unwrap();
        data[at..at + 2].copy_from_slice(&c.to_le_bytes());
        let parsed = Container::parse(&data).unwrap();
        assert_eq!(parsed.ifds().len(), MAX_IFDS - 1);
        assert_eq!(parsed.issues().len(), 3 * (MAX_IFDS - 1) + 1);
        assert!(parsed.issues().len() <= MAX_ISSUES);
        let last = parsed.issues().last().unwrap();
        assert!(
            matches!(last.error(), Error::TooManyEntries { .. }),
            "{last:?}"
        );
    }

    #[test]
    fn parse_strict_reports_too_many_entries() {
        let data = overlapping(3, 2, &[], 0);
        assert_eq!(
            Container::parse_strict(&data).unwrap_err(),
            Error::TooManyEntries { limit: 6 }
        );
        let exact = overlapping(2, 2, &[], 0);
        assert!(Container::parse_strict(&exact).is_ok());
    }

    // ── ASCII, signed and float decoders (SPEC-007) ─────────────────────────

    use super::types::{
        TYPE_ASCII, TYPE_BYTE, TYPE_DOUBLE, TYPE_FLOAT, TYPE_SBYTE, TYPE_SLONG, TYPE_SSHORT,
        TYPE_UNDEFINED,
    };

    /// A one-entry file: IFD0 at 8 holding `tag` with the given type and
    /// declared count. A payload of up to 4 bytes goes inline (zero padded,
    /// the bytes exactly as given, which is how every order stores them);
    /// longer payloads go external at offset 100.
    fn one_entry(big: bool, tag: u16, ty: u16, count: u32, payload: &[u8]) -> Vec<u8> {
        let b = Build::new(big, 8);
        if payload.len() <= 4 {
            let mut word = [0u8; 4];
            word[..payload.len()].copy_from_slice(payload);
            // `ifd` writes the word with the file's byte order, so feed it the
            // integer whose bytes in that order are the payload bytes.
            let v = if big {
                u32::from_be_bytes(word)
            } else {
                u32::from_le_bytes(word)
            };
            b.ifd(8, &[(tag, ty, count, v)], 0).done()
        } else {
            b.ifd(8, &[(tag, ty, count, 100)], 0)
                .data_at(100, payload)
                .done()
        }
    }

    /// Like `one_entry` but the value word is a raw offset (for payloads that
    /// are deliberately out of bounds).
    fn raw_entry(big: bool, tag: u16, ty: u16, count: u32, word: u32) -> Vec<u8> {
        Build::new(big, 8)
            .ifd(8, &[(tag, ty, count, word)], 0)
            .done()
    }

    fn entry_of<'d>(c: &'d Container<'_>, tag: u16) -> &'d Entry {
        c.ifd0().unwrap().entry(tag).unwrap()
    }

    fn le_or_be<const N: usize>(big: bool, le: [u8; N], be: [u8; N]) -> [u8; N] {
        if big {
            be
        } else {
            le
        }
    }

    #[test]
    fn ascii_reads_a_terminated_external_string() {
        for big in [false, true] {
            let data = one_entry(big, tags::MAKE, TYPE_ASCII, 6, b"Canon\0");
            let c = Container::parse(&data).unwrap();
            let a = c.ascii(entry_of(&c, tags::MAKE)).unwrap();
            assert_eq!(a.as_bytes(), b"Canon");
            assert!(a.is_terminated());
            assert!(a.rest().is_empty());
            assert_eq!(a.to_str(), Ok("Canon"));
        }
    }

    #[test]
    fn ascii_reads_inline_values() {
        for big in [false, true] {
            // (count, payload, expected text, terminated)
            for (count, payload, text, terminated) in [
                (1u32, &b"\0"[..], &b""[..], true),
                (3, b"ab\0", b"ab", true),
                (4, b"abc\0", b"abc", true),
                (4, b"abcd", b"abcd", false),
            ] {
                let data = one_entry(big, tags::MODEL, TYPE_ASCII, count, payload);
                let c = Container::parse(&data).unwrap();
                let a = c.ascii(entry_of(&c, tags::MODEL)).unwrap();
                assert_eq!(a.as_bytes(), text);
                assert_eq!(a.is_terminated(), terminated);
                assert!(a.rest().is_empty());
                // The value comes from the entry's value field in the input.
                assert!(data.as_ptr_range().contains(&a.as_bytes().as_ptr()));
            }
        }
    }

    #[test]
    fn ascii_count_zero_is_empty_and_unterminated() {
        for big in [false, true] {
            let data = one_entry(big, tags::MAKE, TYPE_ASCII, 0, b"");
            let c = Container::parse(&data).unwrap();
            let a = c.ascii(entry_of(&c, tags::MAKE)).unwrap();
            assert!(a.as_bytes().is_empty());
            assert!(!a.is_terminated());
            assert!(a.rest().is_empty());
            assert_eq!(a.to_str(), Ok(""));
        }
    }

    #[test]
    fn ascii_without_a_terminator_is_data_not_an_error() {
        let data = one_entry(false, tags::MAKE, TYPE_ASCII, 5, b"Canon");
        let c = Container::parse(&data).unwrap();
        let a = c.ascii(entry_of(&c, tags::MAKE)).unwrap();
        assert_eq!(a.as_bytes(), b"Canon");
        assert!(!a.is_terminated());
        assert!(a.rest().is_empty());
    }

    #[test]
    fn ascii_splits_at_the_first_nul() {
        let data = one_entry(false, tags::MAKE, TYPE_ASCII, 6, b"ab\0cd\0");
        let c = Container::parse(&data).unwrap();
        let a = c.ascii(entry_of(&c, tags::MAKE)).unwrap();
        assert_eq!(a.as_bytes(), b"ab");
        assert!(a.is_terminated());
        assert_eq!(a.rest(), b"cd\0");
        // The partition invariant the fuzz target also asserts.
        assert_eq!(
            a.as_bytes().len() + usize::from(a.is_terminated()) + a.rest().len(),
            6
        );
        // A leading NUL: empty text, everything else is `rest`.
        let data = one_entry(false, tags::MAKE, TYPE_ASCII, 5, b"\0abcd");
        let c = Container::parse(&data).unwrap();
        let a = c.ascii(entry_of(&c, tags::MAKE)).unwrap();
        assert!(a.as_bytes().is_empty());
        assert!(a.is_terminated());
        assert_eq!(a.rest(), b"abcd");
    }

    #[test]
    fn ascii_non_utf8_is_exposed_not_rejected() {
        let data = one_entry(false, tags::ARTIST, TYPE_ASCII, 3, &[0x43, 0xE9, 0x00]);
        let c = Container::parse(&data).unwrap();
        let a = c.ascii(entry_of(&c, tags::ARTIST)).unwrap();
        assert_eq!(a.as_bytes(), &[0x43, 0xE9]);
        assert!(a.to_str().is_err());
        assert_eq!(a.to_string_lossy(), "C\u{FFFD}");

        let data = one_entry(false, tags::ARTIST, TYPE_ASCII, 3, b"Ce\0");
        let c = Container::parse(&data).unwrap();
        let a = c.ascii(entry_of(&c, tags::ARTIST)).unwrap();
        assert!(matches!(
            a.to_string_lossy(),
            std::borrow::Cow::Borrowed("Ce")
        ));
    }

    #[test]
    fn ascii_refuses_other_types_before_touching_the_buffer() {
        for ty in [TYPE_BYTE, TYPE_UNDEFINED] {
            // Offset past EOF: the type gate must win over `Truncated`.
            let data = raw_entry(false, tags::MAKE, ty, 16, 0xFFFF_FF00);
            let c = Container::parse(&data).unwrap();
            assert_eq!(
                c.ascii(entry_of(&c, tags::MAKE)),
                Err(Error::UnexpectedFieldType {
                    tag: tags::MAKE,
                    field_type: ty
                })
            );
        }
    }

    #[test]
    fn ascii_count_past_eof_is_truncated() {
        let data = raw_entry(false, tags::MAKE, TYPE_ASCII, 64, 0xFFFF_FF00);
        let c = Container::parse(&data).unwrap();
        assert!(matches!(
            c.ascii(entry_of(&c, tags::MAKE)),
            Err(Error::Truncated { .. })
        ));
        // An in-range offset whose count runs off the end.
        let data = raw_entry(true, tags::MAKE, TYPE_ASCII, 64, 20);
        let c = Container::parse(&data).unwrap();
        assert!(matches!(
            c.ascii(entry_of(&c, tags::MAKE)),
            Err(Error::Truncated { .. })
        ));
    }

    #[test]
    fn ascii_count_over_the_cap_is_too_large() {
        let over = u32::try_from(MAX_TAG_VALUES).unwrap() + 1;
        let data = raw_entry(false, tags::MAKE, TYPE_ASCII, over, 0xFFFF_FF00);
        let c = Container::parse(&data).unwrap();
        // The cap is checked before the payload (which would be Truncated).
        assert_eq!(
            c.ascii(entry_of(&c, tags::MAKE)),
            Err(Error::TagTooLarge {
                tag: tags::MAKE,
                count: over,
                limit: MAX_TAG_VALUES
            })
        );
    }

    #[test]
    fn ascii_borrows_from_the_input_not_the_container() {
        let data = one_entry(false, tags::MAKE, TYPE_ASCII, 6, b"ab\0cd\0");
        let (text, rest): (&[u8], &[u8]) = {
            let c = Container::parse(&data).unwrap();
            let a = c.ascii(entry_of(&c, tags::MAKE)).unwrap();
            (a.as_bytes(), a.rest())
        };
        // Only compiles if the slices are tied to `data`, not the container.
        let range = data.as_ptr_range();
        assert!(range.contains(&text.as_ptr()));
        assert!(range.contains(&rest.as_ptr()));
        assert_eq!(text, b"ab");
        assert_eq!(text.as_ptr(), data[100..].as_ptr());
        assert_eq!(rest.as_ptr(), data[103..].as_ptr());
    }

    // Signed integers.

    fn i8_bytes(v: &[i8]) -> Vec<u8> {
        v.iter().map(|x| x.to_ne_bytes()[0]).collect()
    }
    fn i16_bytes(big: bool, v: &[i16]) -> Vec<u8> {
        v.iter()
            .flat_map(|x| le_or_be(big, x.to_le_bytes(), x.to_be_bytes()))
            .collect()
    }
    fn i32_bytes(big: bool, v: &[i32]) -> Vec<u8> {
        v.iter()
            .flat_map(|x| le_or_be(big, x.to_le_bytes(), x.to_be_bytes()))
            .collect()
    }

    #[test]
    fn sints_sign_extend_every_width_in_both_orders() {
        for big in [false, true] {
            // Inline (<= 4 bytes) and external (> 4 bytes) for every width.
            let cases: [(u16, Vec<u8>, Vec<i32>); 8] = [
                (TYPE_SBYTE, i8_bytes(&[-1, 127, -128]), vec![-1, 127, -128]),
                (
                    TYPE_SBYTE,
                    i8_bytes(&[-128, 1, -1, 5, -2, 3]),
                    vec![-128, 1, -1, 5, -2, 3],
                ),
                (
                    TYPE_SSHORT,
                    i16_bytes(big, &[-2, 32767, -32768]),
                    vec![-2, 32767, -32768],
                ),
                (TYPE_SSHORT, i16_bytes(big, &[-32768]), vec![-32768]),
                (TYPE_SSHORT, i16_bytes(big, &[-2, 32767]), vec![-2, 32767]),
                (
                    TYPE_SLONG,
                    i32_bytes(big, &[i32::MIN, -1, i32::MAX]),
                    vec![i32::MIN, -1, i32::MAX],
                ),
                (TYPE_SLONG, i32_bytes(big, &[-7]), vec![-7]),
                (TYPE_SLONG, i32_bytes(big, &[i32::MAX]), vec![i32::MAX]),
            ];
            for (ty, bytes, expected) in cases {
                let width = match ty {
                    TYPE_SBYTE => 1,
                    TYPE_SSHORT => 2,
                    _ => 4,
                };
                let count = u32::try_from(bytes.len() / width).unwrap();
                let data = one_entry(big, tags::MAKE, ty, count, &bytes);
                let c = Container::parse(&data).unwrap();
                assert_eq!(
                    c.sints(entry_of(&c, tags::MAKE)).unwrap(),
                    expected,
                    "type {ty}, big {big}, {} bytes",
                    bytes.len()
                );
            }
        }
    }

    #[test]
    fn sints_refuse_unsigned_and_unsigned_readers_refuse_signed() {
        for ty in [
            TYPE_BYTE,
            TYPE_ASCII,
            TYPE_SHORT,
            TYPE_LONG,
            TYPE_RATIONAL,
            TYPE_UNDEFINED,
            TYPE_FLOAT,
            TYPE_DOUBLE,
            TYPE_SRATIONAL,
            13,
            99,
        ] {
            // Out-of-bounds payload: the gate must precede the buffer.
            let data = raw_entry(false, tags::MAKE, ty, 4, 0xFFFF_FF00);
            let c = Container::parse(&data).unwrap();
            assert_eq!(
                c.sints(entry_of(&c, tags::MAKE)),
                Err(Error::UnexpectedFieldType {
                    tag: tags::MAKE,
                    field_type: ty
                }),
                "sints on type {ty}"
            );
        }
        for ty in [TYPE_SBYTE, TYPE_SSHORT, TYPE_SLONG, TYPE_FLOAT, TYPE_DOUBLE] {
            let data = raw_entry(false, tags::MAKE, ty, 4, 0xFFFF_FF00);
            let c = Container::parse(&data).unwrap();
            assert_eq!(
                c.uints(entry_of(&c, tags::MAKE)),
                Err(Error::UnexpectedFieldType {
                    tag: tags::MAKE,
                    field_type: ty
                }),
                "uints on type {ty}"
            );
        }
    }

    #[test]
    fn sints_count_cap_and_truncation() {
        let over = u32::try_from(MAX_TAG_VALUES).unwrap() + 1;
        for ty in [TYPE_SBYTE, TYPE_SSHORT, TYPE_SLONG] {
            let data = raw_entry(false, tags::MAKE, ty, over, 0xFFFF_FF00);
            let c = Container::parse(&data).unwrap();
            assert!(matches!(
                c.sints(entry_of(&c, tags::MAKE)),
                Err(Error::TagTooLarge { .. })
            ));
            let data = raw_entry(false, tags::MAKE, ty, 64, 0xFFFF_FF00);
            let c = Container::parse(&data).unwrap();
            assert!(matches!(
                c.sints(entry_of(&c, tags::MAKE)),
                Err(Error::Truncated { .. })
            ));
            // A hostile count must not allocate (the cap precedes
            // `with_capacity`); it is an error, not an OOM.
            let data = raw_entry(true, tags::MAKE, ty, u32::MAX, 0xFFFF_FF00);
            let c = Container::parse(&data).unwrap();
            assert!(c.sints(entry_of(&c, tags::MAKE)).is_err());
        }
    }

    // Floats.

    /// FLOAT bit patterns: 1.5, -0.0, +inf, a NaN with a nonzero payload, the
    /// smallest positive subnormal.
    const F32_BITS: [u32; 5] = [
        0x3FC0_0000,
        0x8000_0000,
        0x7F80_0000,
        0x7FC0_1234,
        0x0000_0001,
    ];
    /// DOUBLE bit patterns: 1e300, -0.0, -inf, a NaN with a payload, subnormal.
    const F64_BITS: [u64; 5] = [
        0x7E37_E43C_8800_759C,
        0x8000_0000_0000_0000,
        0xFFF0_0000_0000_0000,
        0x7FF8_0000_DEAD_BEEF,
        0x0000_0000_0000_0001,
    ];

    #[test]
    fn floats_read_verbatim_in_both_orders() {
        for big in [false, true] {
            let f32_payload: Vec<u8> = F32_BITS
                .iter()
                .flat_map(|x| le_or_be(big, x.to_le_bytes(), x.to_be_bytes()))
                .collect();
            let data = one_entry(big, tags::MAKE, TYPE_FLOAT, 5, &f32_payload);
            let c = Container::parse(&data).unwrap();
            let got = c.floats(entry_of(&c, tags::MAKE)).unwrap();
            assert_eq!(got.len(), 5);
            for (g, bits) in got.iter().zip(F32_BITS) {
                // Widening is exact for every non-NaN value; NaN stays NaN.
                let widened = f64::from(f32::from_bits(bits));
                if widened.is_nan() {
                    assert!(g.is_nan(), "bits {bits:#x}");
                } else {
                    assert_eq!(g.to_bits(), widened.to_bits(), "bits {bits:#x}");
                }
            }
            assert_eq!(got.first().copied(), Some(1.5));
            assert!(got
                .get(1)
                .is_some_and(|v| v.is_sign_negative() && *v == 0.0));
            assert_eq!(got.get(2).copied(), Some(f64::INFINITY));

            // One FLOAT inline (count 1) as well.
            let inline = le_or_be(big, 1.5f32.to_le_bytes(), 1.5f32.to_be_bytes());
            let data = one_entry(big, tags::MAKE, TYPE_FLOAT, 1, &inline);
            let c = Container::parse(&data).unwrap();
            assert_eq!(c.floats(entry_of(&c, tags::MAKE)).unwrap(), vec![1.5]);

            let f64_payload: Vec<u8> = F64_BITS
                .iter()
                .flat_map(|x| le_or_be(big, x.to_le_bytes(), x.to_be_bytes()))
                .collect();
            let data = one_entry(big, tags::MAKE, TYPE_DOUBLE, 5, &f64_payload);
            let c = Container::parse(&data).unwrap();
            let got = c.floats(entry_of(&c, tags::MAKE)).unwrap();
            let bits: Vec<u64> = got.iter().map(|v| v.to_bits()).collect();
            assert_eq!(bits, F64_BITS.to_vec(), "big {big}");
            assert_eq!(got.first().copied(), Some(1e300));
        }
    }

    #[test]
    fn floats_refuse_other_types() {
        for ty in [
            TYPE_RATIONAL,
            TYPE_SLONG,
            TYPE_LONG,
            TYPE_ASCII,
            TYPE_SRATIONAL,
            13,
            99,
        ] {
            let data = raw_entry(false, tags::MAKE, ty, 4, 0xFFFF_FF00);
            let c = Container::parse(&data).unwrap();
            assert_eq!(
                c.floats(entry_of(&c, tags::MAKE)),
                Err(Error::UnexpectedFieldType {
                    tag: tags::MAKE,
                    field_type: ty
                }),
                "floats on type {ty}"
            );
        }
    }

    #[test]
    fn floats_count_cap_and_truncation() {
        let over = u32::try_from(MAX_TAG_VALUES).unwrap() + 1;
        for ty in [TYPE_FLOAT, TYPE_DOUBLE] {
            let data = raw_entry(false, tags::MAKE, ty, over, 0xFFFF_FF00);
            let c = Container::parse(&data).unwrap();
            assert!(matches!(
                c.floats(entry_of(&c, tags::MAKE)),
                Err(Error::TagTooLarge { .. })
            ));
            let data = raw_entry(false, tags::MAKE, ty, 64, 0xFFFF_FF00);
            let c = Container::parse(&data).unwrap();
            assert!(matches!(
                c.floats(entry_of(&c, tags::MAKE)),
                Err(Error::Truncated { .. })
            ));
            let data = raw_entry(true, tags::MAKE, ty, u32::MAX, 0xFFFF_FF00);
            let c = Container::parse(&data).unwrap();
            assert!(c.floats(entry_of(&c, tags::MAKE)).is_err());
        }
    }

    // Constants.

    #[test]
    fn field_type_constants_match_the_tiff_spec_and_type_size() {
        for (constant, value, size) in [
            (TYPE_ASCII, 2, 1),
            (TYPE_SBYTE, 6, 1),
            (TYPE_SSHORT, 8, 2),
            (TYPE_SLONG, 9, 4),
            (TYPE_FLOAT, 11, 4),
            (TYPE_DOUBLE, 12, 8),
        ] {
            assert_eq!(constant, value);
            assert_eq!(types::type_size(constant), Some(size));
        }
    }

    #[test]
    fn tag_constants_match_the_spec() {
        assert_eq!(tags::IMAGE_DESCRIPTION, 270);
        assert_eq!(tags::MAKE, 271);
        assert_eq!(tags::MODEL, 272);
        assert_eq!(tags::SOFTWARE, 305);
        assert_eq!(tags::DATE_TIME, 306);
        assert_eq!(tags::ARTIST, 315);
        assert_eq!(tags::COPYRIGHT, 33432);
        assert_eq!(tags::DATE_TIME_ORIGINAL, 0x9003);
    }
}

#[cfg(test)]
#[path = "accessor_tests.rs"]
mod accessor_tests;
