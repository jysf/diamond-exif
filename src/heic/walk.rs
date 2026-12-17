//! The HEIC walk (SPEC-060, DEC-025): box framing, the container loop, and
//! the `ftyp`, `meta`, `hdlr`, `pitm`, `iinf`/`infe`, `iloc` and `iref`
//! readers.
//!
//! The descent is a fixed tree driven by one explicit stack of at most five
//! frames; nothing recurses. Every issue goes through [`Walk::record`], so no
//! code path can bypass the issue cap or record after a halt.

use std::collections::BTreeSet;

use super::{
    kind_of, BoxKind, Extent, Ftyp, Heic, HeicIssue, IsoBox, ItemInfo, ItemLocation, ItemRef, Meta,
    MAX_HEIC_BOXES, MAX_HEIC_EXTENTS, MAX_HEIC_ISSUES, MAX_HEIC_ITEMS,
};
use crate::error::Error;

/// The size and type of every box header.
const HEADER: usize = 8;

fn u64_of(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// `data[at..]`; `at` never exceeds the length where this is called, and the
/// fallback is the whole slice, so the result always borrows from `data`.
fn tail(data: &[u8], at: usize) -> &[u8] {
    data.get(at..).unwrap_or(data)
}

fn be_bytes(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0u64, |acc, &b| acc.rotate_left(8) | u64::from(b))
}

// ── A byte cursor over one payload ────────────────────────────────────────

/// A cursor over `data`, which starts at input offset `base`. A read that
/// does not fit returns `None` and remembers where it started and how many
/// bytes it needed, for the `Truncated` issue.
struct Cur<'a> {
    data: &'a [u8],
    pos: usize,
    base: usize,
    fail: Option<(usize, usize)>,
}

impl<'a> Cur<'a> {
    fn new(data: &'a [u8], pos: usize, base: usize) -> Cur<'a> {
        Cur {
            data,
            pos,
            base,
            fail: None,
        }
    }

    /// The input offset of the cursor.
    fn at(&self) -> usize {
        self.base.saturating_add(self.pos)
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let slice = self
            .pos
            .checked_add(n)
            .and_then(|end| self.data.get(self.pos..end).map(|s| (end, s)));
        match slice {
            Some((end, s)) => {
                self.pos = end;
                Some(s)
            }
            None => {
                if self.fail.is_none() {
                    self.fail = Some((self.at(), n));
                }
                None
            }
        }
    }

    /// A big-endian unsigned integer of `n` (0 to 8) bytes; 0 bytes read 0.
    fn uint(&mut self, n: usize) -> Option<u64> {
        self.take(n).map(be_bytes)
    }

    /// An `iloc` base or index field of `n` (0 to 15) bytes. 1 to 8 bytes
    /// are big-endian; 9 to 15 bytes are the last 8 when the leading bytes
    /// are all zero, and 0 when one is not (the value does not fit 64 bits).
    /// `be_bytes` would rotate a wider field, so this has its own decode.
    fn field(&mut self, n: usize) -> Option<u64> {
        let bytes = self.take(n)?;
        let split = bytes.len().saturating_sub(8);
        let lead = bytes.get(..split).unwrap_or_default();
        let low = bytes.get(split..).unwrap_or_default();
        if lead.iter().any(|&b| b != 0) {
            return Some(0);
        }
        Some(be_bytes(low))
    }

    /// A NUL-terminated string bounded by the data: a missing NUL means "to
    /// the end", not an error. The result always borrows from the data.
    fn cstr(&mut self) -> &'a [u8] {
        let rest = tail(self.data, self.pos);
        match rest.iter().position(|&b| b == 0) {
            Some(i) => {
                self.pos = self.pos.saturating_add(i).saturating_add(1);
                rest.get(..i).unwrap_or(rest)
            }
            None => {
                self.pos = self.data.len();
                rest
            }
        }
    }

    /// The `Truncated` error for the read that failed.
    fn truncation(&self) -> Error {
        let (at, len) = self.fail.unwrap_or((self.at(), 0));
        Error::Truncated { at, len }
    }
}

// ── Box framing ───────────────────────────────────────────────────────────

/// One box framed out of its container, borrowing the input.
struct RawBox<'a> {
    offset: usize,
    ty: [u8; 4],
    usertype: Option<&'a [u8; 16]>,
    header_len: usize,
    payload: &'a [u8],
    total: usize,
}

impl<'a> RawBox<'a> {
    fn payload_start(&self) -> usize {
        self.offset.saturating_add(self.header_len)
    }

    fn end(&self) -> usize {
        self.payload_start().saturating_add(self.payload.len())
    }
}

/// What framing at one offset found.
enum Framed<'a> {
    /// Nothing is left.
    Done,
    /// One to seven stray bytes are left: a trailer at the top level, skipped
    /// inside a container, never an issue.
    Stray,
    Box(RawBox<'a>),
    /// A header that does not fit.
    TooShort {
        need: usize,
    },
    /// A size that cannot hold its own header.
    BadSize {
        ty: [u8; 4],
        size: u64,
    },
    /// A box that runs past its container; `total` is its declared size.
    Past {
        total: usize,
    },
}

/// Frame the box that starts at input offset `p` inside a container that ends
/// at `end` (`end` is at most the input length). The size is compared with the
/// bytes remaining before anything is added to it.
fn frame(data: &[u8], p: usize, end: usize) -> Framed<'_> {
    let remaining = end.saturating_sub(p);
    if remaining == 0 {
        return Framed::Done;
    }
    if remaining < HEADER {
        return Framed::Stray;
    }
    let head = data.get(p..p.saturating_add(HEADER));
    let (Some(size), Some(ty)) = (
        head.and_then(|h| h.get(..4)).map(be_bytes),
        head.and_then(|h| h.get(4..))
            .and_then(|t| <[u8; 4]>::try_from(t).ok()),
    ) else {
        return Framed::Stray;
    };
    let mut header_len = HEADER;
    let mut declared = size;
    if size == 1 {
        let large = data
            .get(p.saturating_add(HEADER)..p.saturating_add(16))
            .filter(|_| remaining >= 16)
            .map(be_bytes);
        let Some(large) = large else {
            return Framed::TooShort { need: 16 };
        };
        declared = large;
        header_len = 16;
    }
    // A `uuid` box declaring fewer bytes than its 16-byte user type needs
    // (`size` 8 to 23, `largesize` 16 to 31) is framed at its declared size
    // with no user type; ExifTool reads on past it (DEC-025 clarification 2).
    // `size` 0 is excluded: it declares nothing and runs to the end.
    let is_uuid = &ty == b"uuid";
    let mut has_usertype = is_uuid;
    if is_uuid {
        let full = header_len.saturating_add(16);
        if size != 0 && declared < u64_of(full) {
            has_usertype = false;
        } else {
            header_len = full;
            if remaining < header_len {
                return Framed::TooShort { need: header_len };
            }
        }
    }
    let total = if size == 0 {
        u64_of(remaining)
    } else {
        declared
    };
    if size != 0 && total < u64_of(header_len) {
        return Framed::BadSize { ty, size: declared };
    }
    if total > u64_of(remaining) {
        return Framed::Past {
            total: usize::try_from(total).unwrap_or(usize::MAX),
        };
    }
    // `total <= remaining`, so none of these can overflow.
    let total = usize::try_from(total).unwrap_or(remaining);
    let payload_start = p.saturating_add(header_len);
    let payload_end = p.saturating_add(total);
    let usertype = if has_usertype {
        let from = p.saturating_add(header_len.saturating_sub(16));
        data.get(from..payload_start)
            .and_then(|u| <&[u8; 16]>::try_from(u).ok())
    } else {
        None
    };
    let Some(payload) = data.get(payload_start..payload_end) else {
        return Framed::Stray;
    };
    Framed::Box(RawBox {
        offset: p,
        ty,
        usertype,
        header_len,
        payload,
        total,
    })
}

// ── The container stack ───────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ctx {
    Top,
    Meta,
    Iinf,
    Iref,
    Iprp,
    Ipco,
}

struct Frame {
    ctx: Ctx,
    cursor: usize,
    end: usize,
    depth: u8,
    parent: Option<usize>,
    /// `iref`: the IDs are 32-bit.
    wide: bool,
    /// `iinf`: the declared entry count, the `infe` boxes seen, the box's
    /// offset and the item IDs seen (for duplicates).
    declared: u32,
    found: usize,
    box_offset: usize,
    seen: BTreeSet<u32>,
}

impl Frame {
    fn new(ctx: Ctx, cursor: usize, end: usize, depth: u8, parent: Option<usize>) -> Frame {
        Frame {
            ctx,
            cursor,
            end,
            depth,
            parent,
            wide: false,
            declared: 0,
            found: 0,
            box_offset: 0,
            seen: BTreeSet::new(),
        }
    }
}

/// The walk's mutable state.
struct Walk<'a> {
    data: &'a [u8],
    boxes: Vec<IsoBox<'a>>,
    ftyp: Option<Ftyp<'a>>,
    ftyp_seen: bool,
    metas: Vec<Meta<'a>>,
    issues: Vec<HeicIssue>,
    /// Set by a halting issue or a cap: stops the walk and suppresses the
    /// end-of-walk issues.
    halted: bool,
    trailer_start: usize,
    items: usize,
    extents: usize,
    top_metas: usize,
    /// The `meta` being read, if any (they never nest).
    cur: Option<Meta<'a>>,
}

/// The four `iloc` field sizes, as the box declared them.
#[derive(Clone, Copy)]
struct IlocSizes {
    offset: usize,
    length: usize,
    base: usize,
    index: usize,
}

impl<'a> Walk<'a> {
    /// The one place an issue is recorded. After a halt nothing is recorded.
    /// When the ordinary-issue count has reached [`MAX_HEIC_ISSUES`] the issue
    /// is replaced by a single terminal `TooManyIssues` and the walk halts.
    fn record(&mut self, error: Error, offset: usize) {
        if self.halted {
            return;
        }
        if self.issues.len() >= MAX_HEIC_ISSUES {
            self.issues.push(HeicIssue::new(
                Error::TooManyIssues {
                    limit: MAX_HEIC_ISSUES,
                },
                offset,
            ));
            self.halted = true;
            return;
        }
        self.issues.push(HeicIssue::new(error, offset));
    }

    /// Record a halting issue and stop.
    fn halt(&mut self, error: Error, offset: usize) {
        self.record(error, offset);
        self.halted = true;
    }

    /// Count one item record (an `infe`, an `iloc` entry or an `iref` child);
    /// the one after [`MAX_HEIC_ITEMS`] halts the walk.
    fn bump_item(&mut self, at: usize) -> bool {
        if self.items >= MAX_HEIC_ITEMS {
            self.halt(
                Error::TooManyItems {
                    limit: MAX_HEIC_ITEMS,
                },
                at,
            );
            return false;
        }
        self.items = self.items.saturating_add(1);
        true
    }

    fn truncated_at(&mut self, cur: &Cur<'_>, offset: usize) {
        let error = cur.truncation();
        self.record(error, offset);
    }

    /// The `Truncated` issue for a full box too short for its version and
    /// flags.
    fn short_full_box(&mut self, raw: &RawBox<'_>) {
        self.record(
            Error::Truncated {
                at: raw.offset,
                len: raw.header_len.saturating_add(4),
            },
            raw.offset,
        );
    }

    /// The container loop. Returns when the walk ends for any reason.
    fn run(&mut self) {
        let len = self.data.len();
        let mut stack = vec![Frame::new(Ctx::Top, 0, len, 0, None)];
        while !self.halted {
            let Some(top) = stack.last() else { break };
            let (ctx, p, end, depth, parent) =
                (top.ctx, top.cursor, top.end, top.depth, top.parent);
            match frame(self.data, p, end) {
                Framed::Done => self.pop(&mut stack, false),
                Framed::Stray => {
                    if ctx == Ctx::Top {
                        self.trailer_start = p;
                    }
                    self.pop(&mut stack, false);
                }
                Framed::TooShort { need } => {
                    self.record(Error::Truncated { at: p, len: need }, p);
                    self.pop(&mut stack, true);
                }
                Framed::BadSize { ty, size } => {
                    self.record(
                        Error::BadBoxSize {
                            box_type: ty,
                            size,
                            at: p,
                        },
                        p,
                    );
                    self.pop(&mut stack, true);
                }
                Framed::Past { total } => {
                    self.record(Error::Truncated { at: p, len: total }, p);
                    self.pop(&mut stack, true);
                }
                Framed::Box(raw) => {
                    if self.boxes.len() >= MAX_HEIC_BOXES {
                        self.halt(
                            Error::TooManyBoxes {
                                limit: MAX_HEIC_BOXES,
                            },
                            p,
                        );
                        break;
                    }
                    let index = self.boxes.len();
                    self.boxes.push(IsoBox {
                        offset: p,
                        box_type: raw.ty,
                        usertype: raw.usertype,
                        header_len: raw.header_len,
                        payload: raw.payload,
                        depth,
                        parent,
                        kind: kind_of(raw.ty),
                    });
                    if let Some(top) = stack.last_mut() {
                        top.cursor = p.saturating_add(raw.total);
                    }
                    self.dispatch(ctx, index, &raw, depth, &mut stack);
                }
            }
        }
        // A halt can leave a `meta` open: keep what it read.
        if let Some(meta) = self.cur.take() {
            self.finish_meta(meta);
        }
    }

    /// End the container on top of the stack. `early` is set when an issue
    /// ended it, which also suppresses the end-of-container checks.
    fn pop(&mut self, stack: &mut Vec<Frame>, early: bool) {
        let Some(frame) = stack.pop() else { return };
        match frame.ctx {
            Ctx::Top => {
                if early {
                    // The walk ended on an issue: no trailer, no `MissingMeta`.
                    self.trailer_start = self.data.len();
                } else if self.top_metas == 0 {
                    self.record(Error::MissingMeta, self.data.len());
                }
            }
            Ctx::Meta => {
                if let Some(meta) = self.cur.take() {
                    self.finish_meta(meta);
                }
            }
            Ctx::Iinf => {
                if !early && usize::try_from(frame.declared).ok() != Some(frame.found) {
                    self.record(
                        Error::ItemCountMismatch {
                            declared: frame.declared,
                            found: frame.found,
                            at: frame.box_offset,
                        },
                        frame.box_offset,
                    );
                }
            }
            Ctx::Iref | Ctx::Iprp | Ctx::Ipco => {}
        }
    }

    /// What a box means, by the container it is in and its type.
    fn dispatch(
        &mut self,
        ctx: Ctx,
        index: usize,
        raw: &RawBox<'a>,
        depth: u8,
        stack: &mut Vec<Frame>,
    ) {
        let child_depth = depth.saturating_add(1);
        match (ctx, kind_of(raw.ty)) {
            (Ctx::Top, BoxKind::Ftyp) => self.read_ftyp(raw),
            (Ctx::Top, BoxKind::Meta) => self.enter_meta(index, raw, child_depth, stack),
            (Ctx::Meta, BoxKind::Hdlr) => self.read_hdlr(raw),
            (Ctx::Meta, BoxKind::Pitm) => self.read_pitm(raw),
            (Ctx::Meta, BoxKind::Idat) => {
                if let Some(meta) = self.cur.as_mut() {
                    // The last one wins, as in ExifTool.
                    meta.idat = Some(raw.payload);
                }
            }
            (Ctx::Meta, BoxKind::Iloc) => self.read_iloc(raw),
            (Ctx::Meta, BoxKind::Iinf) => self.enter_iinf(index, raw, child_depth, stack),
            (Ctx::Meta, BoxKind::Iref) => self.enter_iref(index, raw, child_depth, stack),
            (Ctx::Meta, BoxKind::Iprp) => stack.push(Frame::new(
                Ctx::Iprp,
                raw.payload_start(),
                raw.end(),
                child_depth,
                Some(index),
            )),
            (Ctx::Iprp, BoxKind::Ipco) => stack.push(Frame::new(
                Ctx::Ipco,
                raw.payload_start(),
                raw.end(),
                child_depth,
                Some(index),
            )),
            (Ctx::Iprp, BoxKind::Ipma) => {
                if let Some(meta) = self.cur.as_mut() {
                    if meta.ipma.is_none() {
                        meta.ipma = Some(index);
                    }
                }
            }
            (Ctx::Ipco, _) => {
                if let Some(meta) = self.cur.as_mut() {
                    meta.properties.push(index);
                }
            }
            (Ctx::Iinf, BoxKind::Infe) => self.read_infe(index, raw, stack),
            (Ctx::Iref, _) => {
                let keep = self.read_iref_child(index, raw, stack);
                if !keep {
                    self.pop(stack, true);
                }
            }
            _ => {}
        }
    }

    // ── ftyp, meta, hdlr, pitm ────────────────────────────────────────────

    fn read_ftyp(&mut self, raw: &RawBox<'a>) {
        if self.ftyp_seen {
            return;
        }
        self.ftyp_seen = true;
        let mut cur = Cur::new(raw.payload, 0, raw.payload_start());
        let major = cur.take(4).and_then(|b| <[u8; 4]>::try_from(b).ok());
        let minor = cur.uint(4);
        match (major, minor) {
            (Some(major_brand), Some(minor)) => {
                self.ftyp = Some(Ftyp {
                    major_brand,
                    minor_version: u32::try_from(minor).unwrap_or(0),
                    brands: tail(raw.payload, cur.pos),
                });
            }
            _ => self.record(
                Error::BadFtyp {
                    length: raw.payload.len(),
                    at: raw.offset,
                },
                raw.offset,
            ),
        }
    }

    fn enter_meta(&mut self, index: usize, raw: &RawBox<'a>, depth: u8, stack: &mut Vec<Frame>) {
        self.top_metas = self.top_metas.saturating_add(1);
        if self.top_metas > 1 {
            self.record(Error::ExtraMeta { at: raw.offset }, raw.offset);
        }
        let Some(&version) = raw.payload.first().filter(|_| raw.payload.len() >= 4) else {
            self.short_full_box(raw);
            return;
        };
        if version != 0 {
            self.record(
                Error::UnsupportedBoxVersion {
                    box_type: raw.ty,
                    version,
                    at: raw.offset,
                },
                raw.offset,
            );
        }
        self.cur = Some(Meta {
            version,
            box_index: index,
            handler: None,
            primary_item: None,
            items: Vec::new(),
            locations: Vec::new(),
            references: Vec::new(),
            idat: None,
            properties: Vec::new(),
            ipma: None,
        });
        stack.push(Frame::new(
            Ctx::Meta,
            raw.payload_start().saturating_add(4),
            raw.end(),
            depth,
            Some(index),
        ));
    }

    fn read_hdlr(&mut self, raw: &RawBox<'a>) {
        let mut cur = Cur::new(raw.payload, 4, raw.payload_start());
        let handler = cur
            .take(4)
            .and_then(|_| cur.take(4))
            .and_then(|b| <[u8; 4]>::try_from(b).ok());
        match handler {
            Some(h) if raw.payload.len() >= 4 => {
                if let Some(meta) = self.cur.as_mut() {
                    if meta.handler.is_none() {
                        meta.handler = Some(h);
                    }
                }
            }
            _ if raw.payload.len() < 4 => self.short_full_box(raw),
            _ => self.truncated_at(&cur, raw.offset),
        }
    }

    fn read_pitm(&mut self, raw: &RawBox<'a>) {
        let Some(&version) = raw.payload.first().filter(|_| raw.payload.len() >= 4) else {
            self.short_full_box(raw);
            return;
        };
        if version > 1 {
            self.record(
                Error::UnsupportedBoxVersion {
                    box_type: raw.ty,
                    version,
                    at: raw.offset,
                },
                raw.offset,
            );
            return;
        }
        let mut cur = Cur::new(raw.payload, 4, raw.payload_start());
        match cur.uint(if version == 0 { 2 } else { 4 }) {
            Some(id) => {
                if let Some(meta) = self.cur.as_mut() {
                    if meta.primary_item.is_none() {
                        meta.primary_item = Some(id as u32);
                    }
                }
            }
            None => self.truncated_at(&cur, raw.offset),
        }
    }

    // ── iinf and infe ─────────────────────────────────────────────────────

    fn enter_iinf(&mut self, index: usize, raw: &RawBox<'a>, depth: u8, stack: &mut Vec<Frame>) {
        let Some(&version) = raw.payload.first().filter(|_| raw.payload.len() >= 4) else {
            self.short_full_box(raw);
            return;
        };
        let mut cur = Cur::new(raw.payload, 4, raw.payload_start());
        let Some(declared) = cur.uint(if version == 0 { 2 } else { 4 }) else {
            self.truncated_at(&cur, raw.offset);
            return;
        };
        let mut frame = Frame::new(Ctx::Iinf, cur.at(), raw.end(), depth, Some(index));
        frame.declared = declared as u32;
        frame.box_offset = raw.offset;
        stack.push(frame);
    }

    fn enter_iref(&mut self, index: usize, raw: &RawBox<'a>, depth: u8, stack: &mut Vec<Frame>) {
        let Some(&version) = raw.payload.first().filter(|_| raw.payload.len() >= 4) else {
            self.short_full_box(raw);
            return;
        };
        if version > 1 {
            self.record(
                Error::UnsupportedBoxVersion {
                    box_type: raw.ty,
                    version,
                    at: raw.offset,
                },
                raw.offset,
            );
            return;
        }
        let mut frame = Frame::new(
            Ctx::Iref,
            raw.payload_start().saturating_add(4),
            raw.end(),
            depth,
            Some(index),
        );
        frame.wide = version == 1;
        stack.push(frame);
    }

    /// One `infe`: parse it, and keep the item unless it is skipped.
    fn read_infe(&mut self, index: usize, raw: &RawBox<'a>, stack: &mut [Frame]) {
        if let Some(top) = stack.last_mut() {
            top.found = top.found.saturating_add(1);
        }
        let Some(item) = self.parse_infe(index, raw) else {
            return;
        };
        if !self.bump_item(raw.offset) {
            return;
        }
        let duplicate = stack
            .last_mut()
            .is_some_and(|top| !top.seen.insert(item.item_id));
        if duplicate {
            self.record(
                Error::DuplicateItem {
                    item_id: item.item_id,
                    box_type: *b"infe",
                    at: raw.offset,
                },
                raw.offset,
            );
        }
        if self.halted {
            return;
        }
        if let Some(meta) = self.cur.as_mut() {
            meta.items.push(item);
        }
    }

    /// Versions 0 and 1 carry no item type; 2 and 3 do (with a 16- or 32-bit
    /// ID). Anything above 3 is skipped.
    fn parse_infe(&mut self, index: usize, raw: &RawBox<'a>) -> Option<ItemInfo<'a>> {
        let Some(&version) = raw.payload.first().filter(|_| raw.payload.len() >= 4) else {
            self.short_full_box(raw);
            return None;
        };
        if version > 3 {
            self.record(
                Error::UnsupportedBoxVersion {
                    box_type: raw.ty,
                    version,
                    at: raw.offset,
                },
                raw.offset,
            );
            return None;
        }
        let mut cur = Cur::new(raw.payload, 4, raw.payload_start());
        let id = cur.uint(if version >= 3 { 4 } else { 2 });
        let protection = cur.uint(2);
        let item_type = if version >= 2 {
            cur.take(4).and_then(|b| <[u8; 4]>::try_from(b).ok())
        } else {
            None
        };
        let (Some(id), Some(protection)) = (id, protection) else {
            self.truncated_at(&cur, raw.offset);
            return None;
        };
        if version >= 2 && item_type.is_none() {
            self.truncated_at(&cur, raw.offset);
            return None;
        }
        let name = cur.cstr();
        let (content_type, content_encoding) = if version < 2 || item_type == Some(*b"mime") {
            let content_type = (cur.remaining() > 0).then(|| cur.cstr());
            let content_encoding = (cur.remaining() > 0).then(|| cur.cstr());
            (content_type, content_encoding)
        } else {
            (None, None)
        };
        Some(ItemInfo {
            item_id: id as u32,
            protection_index: protection as u16,
            item_type,
            name,
            content_type,
            content_encoding,
            infe_version: version,
            box_index: index,
        })
    }

    // ── iref ──────────────────────────────────────────────────────────────

    /// One `iref` child. `false` ends the `iref` (too short, or a halt).
    fn read_iref_child(&mut self, index: usize, raw: &RawBox<'a>, stack: &[Frame]) -> bool {
        let wide = stack.last().is_some_and(|top| top.wide);
        let id_size: usize = if wide { 4 } else { 2 };
        let mut cur = Cur::new(raw.payload, 0, raw.payload_start());
        let from = cur.uint(id_size);
        let count = cur.uint(2);
        let to = count
            .and_then(|c| usize::try_from(c).ok())
            .and_then(|c| c.checked_mul(id_size))
            .and_then(|n| cur.take(n));
        let (Some(from), Some(to)) = (from, to) else {
            self.truncated_at(&cur, raw.offset);
            return false;
        };
        if !self.bump_item(raw.offset) {
            return false;
        }
        if let Some(meta) = self.cur.as_mut() {
            meta.references.push(ItemRef {
                reference_type: raw.ty,
                from_id: from as u32,
                to,
                id_size,
                box_index: index,
            });
        }
        true
    }

    // ── iloc ──────────────────────────────────────────────────────────────

    fn read_iloc(&mut self, raw: &RawBox<'a>) {
        let Some(&version) = raw.payload.first().filter(|_| raw.payload.len() >= 4) else {
            self.short_full_box(raw);
            return;
        };
        if version > 2 {
            self.record(
                Error::UnsupportedBoxVersion {
                    box_type: raw.ty,
                    version,
                    at: raw.offset,
                },
                raw.offset,
            );
            return;
        }
        let mut cur = Cur::new(raw.payload, 4, raw.payload_start());
        let (Some(b0), Some(b1)) = (cur.uint(1), cur.uint(1)) else {
            self.truncated_at(&cur, raw.offset);
            return;
        };
        let (b0, b1) = (b0 as u8, b1 as u8);
        // Byte 1's low nibble is the index size for versions 1 and 2, and
        // reserved (ignored) for version 0.
        let nibbles = [
            ("offset_size", b0 >> 4),
            ("length_size", b0 & 0x0F),
            ("base_offset_size", b1 >> 4),
            ("index_size", if version >= 1 { b1 & 0x0F } else { 0 }),
        ];
        // `offset_size` and `length_size` outside {0, 4, 8} make the `iloc`
        // unusable (ExifTool reads nothing through it either). The base and
        // index sizes are read at any size from 0 to 15 (DEC-025 amendment of
        // 2026-12-16): one non-halting issue each, base before index. A base
        // of a nonstandard size has its bytes read and its value taken as 0;
        // an index is decoded.
        for &(field, size) in nibbles.iter().take(2) {
            if !matches!(size, 0 | 4 | 8) {
                self.record(
                    Error::BadIlocField {
                        field,
                        size,
                        at: raw.offset,
                    },
                    raw.offset,
                );
                return;
            }
        }
        for &(field, size) in nibbles.iter().skip(2) {
            if !matches!(size, 0 | 4 | 8) {
                self.record(
                    Error::NonstandardIlocFieldSize {
                        field,
                        size,
                        at: raw.offset,
                    },
                    raw.offset,
                );
            }
        }
        if self.halted {
            return;
        }
        let sizes = IlocSizes {
            offset: usize::from(nibbles[0].1),
            length: usize::from(nibbles[1].1),
            base: usize::from(nibbles[2].1),
            index: usize::from(nibbles[3].1),
        };
        let id_len = if version < 2 { 2 } else { 4 };
        let Some(count) = cur.uint(id_len) else {
            self.truncated_at(&cur, raw.offset);
            return;
        };
        let mut seen = BTreeSet::new();
        // Each entry takes at least six bytes, so the loop ends within the
        // payload however large the declared count is.
        for _ in 0..count {
            let entry_offset = cur.at();
            let Some(location) = self.read_loc_entry(&mut cur, version, sizes, entry_offset) else {
                if !self.halted {
                    // Ran out of bytes mid-entry: the entries read so far are
                    // kept and the partial one is dropped.
                    self.truncated_at(&cur, raw.offset);
                }
                return;
            };
            if !self.bump_item(entry_offset) {
                return;
            }
            if !seen.insert(location.item_id) {
                self.record(
                    Error::DuplicateItem {
                        item_id: location.item_id,
                        box_type: *b"iloc",
                        at: entry_offset,
                    },
                    entry_offset,
                );
                // A halting issue stops all recording, this entry included.
                if self.halted {
                    return;
                }
            }
            if let Some(meta) = self.cur.as_mut() {
                meta.locations.push(location);
            }
        }
    }

    /// One `iloc` entry. `None` when the bytes run out, or when an extent cap
    /// halted the walk (`self.halted` tells which).
    fn read_loc_entry(
        &mut self,
        cur: &mut Cur<'_>,
        version: u8,
        sizes: IlocSizes,
        entry_offset: usize,
    ) -> Option<ItemLocation> {
        let item_id = cur.uint(if version < 2 { 2 } else { 4 })?;
        let construction_method = if version >= 1 {
            (cur.uint(2)? & 0x0F) as u8
        } else {
            0
        };
        let data_reference_index = cur.uint(2)? as u16;
        // The base's bytes are always read, so the entry stays aligned. Its
        // value is used only at a size of 0, 4 or 8; at any other size it is 0,
        // as ExifTool takes it (DEC-025 amendment as changed at the verify).
        let base_field = cur.field(sizes.base)?;
        let base_offset = if matches!(sizes.base, 0 | 4 | 8) {
            base_field
        } else {
            0
        };
        let extent_count = cur.uint(2)?;
        let mut extents = Vec::new();
        for _ in 0..extent_count {
            if self.extents >= MAX_HEIC_EXTENTS {
                // DEC-025 names no extent variant: `TooManyItems` it is.
                self.halt(
                    Error::TooManyItems {
                        limit: MAX_HEIC_EXTENTS,
                    },
                    entry_offset,
                );
                return None;
            }
            let index = if version >= 1 && sizes.index > 0 {
                Some(cur.field(sizes.index)?)
            } else {
                None
            };
            let offset = cur.uint(sizes.offset)?;
            let length = cur.uint(sizes.length)?;
            self.extents = self.extents.saturating_add(1);
            extents.push(Extent {
                index,
                offset,
                length,
                base: base_offset,
            });
        }
        Some(ItemLocation {
            item_id: item_id as u32,
            construction_method,
            data_reference_index,
            base_offset,
            extents,
            entry_offset,
        })
    }

    // ── extents checked at the end of a meta ──────────────────────────────

    /// Check every extent of a finished `meta` (its `idat` may come after its
    /// `iloc`, so this waits for the end), record the issues, and keep it.
    fn finish_meta(&mut self, meta: Meta<'a>) {
        let input_len = u64_of(self.data.len());
        let idat_len = meta.idat.map(|i| u64_of(i.len()));
        let mut found = Vec::new();
        for location in &meta.locations {
            // Method 0 is checked against the input, method 1 against the
            // `idat` (none: every extent fails). Method 2 and a data
            // reference to another file are recorded, not checked.
            let limit = match (location.data_reference_index, location.construction_method) {
                (0, 0) => Some(Some(input_len)),
                (0, 1) => Some(idat_len),
                _ => None,
            };
            let Some(limit) = limit else { continue };
            for extent in &location.extents {
                let fits = limit.is_some_and(|limit| {
                    extent
                        .absolute()
                        .and_then(|start| start.checked_add(extent.length))
                        .is_some_and(|end| end <= limit)
                });
                if !fits {
                    found.push((
                        Error::ExtentOutOfRange {
                            item_id: location.item_id,
                            construction_method: location.construction_method,
                            base_offset: location.base_offset,
                            offset: extent.offset,
                            length: extent.length,
                            limit: limit.unwrap_or(0),
                            at: location.entry_offset,
                        },
                        location.entry_offset,
                    ));
                }
            }
        }
        for (error, at) in found {
            self.record(error, at);
        }
        self.metas.push(meta);
    }
}

/// Walk `data`. `Err` only when it is not ISOBMFF (DEC-025).
pub(super) fn parse(data: &[u8]) -> Result<Heic<'_>, Error> {
    let Some(head) = data.get(..HEADER) else {
        return Err(Error::Truncated { at: 0, len: HEADER });
    };
    let mark = head
        .get(4..)
        .and_then(|b| <[u8; 4]>::try_from(b).ok())
        .unwrap_or([0; 4]);
    if &mark != b"ftyp" {
        return Err(Error::NotIsobmff { mark });
    }
    let mut walk = Walk {
        data,
        boxes: Vec::new(),
        ftyp: None,
        ftyp_seen: false,
        metas: Vec::new(),
        issues: Vec::new(),
        halted: false,
        trailer_start: data.len(),
        items: 0,
        extents: 0,
        top_metas: 0,
        cur: None,
    };
    walk.run();
    let trailer = tail(data, walk.trailer_start);
    Ok(Heic {
        boxes: walk.boxes,
        ftyp: walk.ftyp,
        metas: walk.metas,
        trailer,
        issues: walk.issues,
    })
}
