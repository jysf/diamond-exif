// The SPEC-060 invariants of the HEIC box walker (DEC-025), shared by the fuzz
// target (`fuzz/fuzz_targets/heic_boxes.rs`) and the stable-toolchain layout
// test (`tests/fuzz_layout.rs`) with `include!`, so the two cannot drift. This
// file is not a crate root; it is text included at module level, and it
// defines one module, `heic_box_invariants`, whose `check` is the harness
// body.
//
// The walk is re-derived here, independently of the library: a second,
// deliberately naive implementation of the DEC-025 descent over the raw bytes,
// with its own box-header reader and its own `iloc`, `infe` and `iref`
// readers (no call into `src/heic`). Its answer is compared with
// `Heic::parse` for the box list (depth, offset, size, type) and, per `meta`,
// the item IDs and every item's extents (absolute offset and length), plus the
// number of out-of-range extents. The model keeps its own counters for the
// box, item and extent caps so the halts line up. The one thing it does not
// predict is the ordinary-issue cap, so when the library reports
// `TooManyIssues` the box list, and the last `meta`'s items and locations, are
// only required to be prefixes of the model's.
//
// SPEC-067: the model also walks the boxes outside the items (`moov`, `meco`,
// `moof`, to depth 6) and says what the library must locate (XMP packets, plain
// TIFFs, in file order beside the items) and count (`unread_boxes()`, one
// issue each), again from the decision text and without a call into `src/heic`.
//
// SPEC-070: and a `udta` at the top level, entered wherever it is among the other
// boxes, whose direct children it counts by type and emptiness alone (not a
// `uuid`, not empty), again from the decision text.

mod heic_box_invariants {
    use exif_core::heic::{
        Heic, MAX_HEIC_BOXES, MAX_HEIC_EXTENTS, MAX_HEIC_ISSUES, MAX_HEIC_ITEMS,
    };
    use exif_core::Error;

    const BOXES: usize = 65_536;
    const ITEMS: usize = 65_536;
    const EXTENTS: usize = 65_536;
    const ISSUES: usize = 1024;

    /// `(depth, offset, size, type)` of one box.
    type BoxRow = (u8, usize, usize, [u8; 4]);
    /// `(absolute offset, length)` of one extent.
    type ExtentRow = (Option<u64>, u64);

    /// What the walker (or the model) says about the file.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(super) struct Observed {
        pub(super) boxes: Vec<BoxRow>,
        pub(super) metas: Vec<ObsMeta>,
        pub(super) out_of_range: usize,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(super) struct ObsMeta {
        pub(super) item_ids: Vec<u32>,
        pub(super) locs: Vec<(u32, Vec<ExtentRow>)>,
        /// `(from item, target count)` of each `iref` child (SPEC-061).
        pub(super) refs: Vec<(u32, usize)>,
    }

    /// Big-endian unsigned integer of `n` (at most 8) bytes at `at`.
    fn be(d: &[u8], at: usize, n: usize) -> Option<u64> {
        let s = d.get(at..at.checked_add(n)?)?;
        Some(s.iter().fold(0u64, |a, &b| (a << 8) | u64::from(b)))
    }

    /// A base or index field of `n` (0 to 15) bytes at `at` (SPEC-064): 1 to 8
    /// bytes read big-endian, 9 to 15 bytes read as the last 8 when the
    /// leading bytes are all zero and as 0 when one is not (the value does not
    /// fit 64 bits). `None` when the bytes run out.
    fn be_field(d: &[u8], at: usize, n: usize) -> Option<u64> {
        let s = d.get(at..at.checked_add(n)?)?;
        let split = s.len().saturating_sub(8);
        let (lead, low) = s.split_at(split);
        if lead.iter().any(|&b| b != 0) {
            return Some(0);
        }
        Some(low.iter().fold(0u64, |a, &b| (a << 8) | u64::from(b)))
    }

    enum Hdr {
        /// Fewer than 8 bytes left: stray bytes, the container ends quietly.
        End,
        /// A header that does not fit, a bad size, or a box past the end.
        Stop,
        Box {
            total: usize,
            hlen: usize,
            ty: [u8; 4],
        },
    }

    /// The model's own box-header reader over `d[p..end]`.
    fn header(d: &[u8], p: usize, end: usize) -> Hdr {
        let rem = end - p;
        if rem < 8 {
            return Hdr::End;
        }
        let size = be(d, p, 4).unwrap_or(0);
        let ty = [d[p + 4], d[p + 5], d[p + 6], d[p + 7]];
        let mut hlen = 8usize;
        let mut total = size;
        if size == 1 {
            if rem < 16 {
                return Hdr::Stop;
            }
            total = be(d, p + 8, 8).unwrap_or(0);
            hlen = 16;
        }
        // A `uuid` box needs 16 more header bytes for its user type, unless it
        // declares fewer bytes than that: then it is just a small box, and
        // the size rules below see its base header only.
        if &ty == b"uuid" && !(size != 0 && total < (hlen + 16) as u64) {
            hlen += 16;
            if rem < hlen {
                return Hdr::Stop;
            }
        }
        if size == 0 {
            total = rem as u64;
        } else if total < hlen as u64 {
            return Hdr::Stop;
        }
        if total > rem as u64 {
            return Hdr::Stop;
        }
        Hdr::Box {
            total: total as usize,
            hlen,
            ty,
        }
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Ctx {
        Top,
        Meta,
        Iinf,
        Iref {
            wide: bool,
        },
        Iprp,
        Ipco,
        // SPEC-067: the outside walk.
        Moov,
        Trak,
        Mdia,
        Udta,
        /// SPEC-070: a `udta` at the top level of the file.
        TopUdta,
        /// `moof`: the one place a `traf` is entered.
        Moof,
        /// `meco`, `minf`, `traf`: only their table containers are entered.
        Other,
        /// A `meta` outside the items: its children are boxes, never entered.
        OutMeta,
    }

    const XMP_UUID: [u8; 16] = [
        0xBE, 0x7A, 0xCF, 0xCB, 0x97, 0xA9, 0x42, 0xE8, 0x9C, 0x71, 0x99, 0x94, 0x91, 0xE3, 0xAF,
        0xAC,
    ];
    /// SPEC-069: the C2PA BMFF user type, typed again from the C2PA
    /// specification.
    const C2PA_BMFF_USER_TYPE: [u8; 16] = [
        0xD8, 0xFE, 0xC3, 0xD6, 0x1B, 0x0E, 0x48, 0x3C, 0x92, 0x97, 0x58, 0x28, 0x87, 0x7E, 0xC4,
        0x81,
    ];
    const CANON_UUID: [u8; 16] = [
        0x85, 0xC0, 0xB6, 0x87, 0x82, 0x0F, 0x11, 0xE0, 0x81, 0x11, 0xF4, 0xCE, 0x46, 0x2B, 0x6A,
        0x48,
    ];
    const SPHERICAL_UUID: [u8; 16] = [
        0xFF, 0xCC, 0x82, 0x63, 0xF8, 0x55, 0x4A, 0x93, 0x88, 0x14, 0x58, 0x7A, 0x02, 0x52, 0x1F,
        0xDD,
    ];

    /// What the outside walk says, in file order.
    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Out {
        /// `(box offset, type, payload start, payload end)` of an XMP packet.
        Xmp(usize, [u8; 4], usize, usize),
        /// The same for a plain TIFF.
        Tiff(usize, [u8; 4], usize, usize),
        /// `(type, offset)` of a box present and not read.
        Unread([u8; 4], usize),
        /// `(box offset, JUMBF start, JUMBF end)` of a top-level C2PA box.
        Jumbf(usize, usize, usize),
    }

    /// SPEC-069, rule 2, from the bytes: where the JUMBF of a C2PA `uuid` box
    /// starts, given its payload `d[from..to]` after the user type. `None` when
    /// the box is not located. 4 bytes of version and flags are skipped; the
    /// purpose is the bytes to the first NUL after them and must be `manifest`;
    /// 8 offset bytes follow that NUL; the JUMBF is the rest and may be empty.
    fn c2pa_jumbf_start(d: &[u8], from: usize, to: usize) -> Option<usize> {
        let purpose_at = from + 4;
        if purpose_at > to {
            return None;
        }
        let nul = d[purpose_at..to].iter().position(|&b| b == 0)? + purpose_at;
        if &d[purpose_at..nul] != b"manifest" {
            return None;
        }
        let start = nul + 1 + 8;
        (start <= to).then_some(start)
    }

    /// A header that has a creation or modification time, written without a
    /// helper: version 0 holds two 32-bit times at payload bytes 4 to 11,
    /// version 1 two 64-bit times at 4 to 19; anything else is counted.
    fn dated(payload: &[u8]) -> bool {
        let n = match payload.first() {
            Some(0) => 8,
            Some(1) => 16,
            _ => return true,
        };
        match payload.get(4..4 + n) {
            Some(times) => times.iter().any(|&b| b != 0),
            None => true,
        }
    }

    #[derive(Clone)]
    struct Loc {
        id: u32,
        method: u16,
        dref: u16,
        base: u64,
        extents: Vec<(u64, u64)>,
    }

    /// One `infe`, as the model reads it.
    #[derive(Clone)]
    struct Info {
        id: u32,
        item_type: Option<[u8; 4]>,
        content_type: Option<Vec<u8>>,
        encoding: Option<Vec<u8>>,
        protection: u16,
        /// Version 0 or 1: no item type.
        legacy: bool,
    }

    #[derive(Default, Clone)]
    struct MetaState {
        item_ids: Vec<u32>,
        locs: Vec<Loc>,
        /// Input offset of the `meta` box.
        box_at: usize,
        idat: Option<usize>,
        /// Input range of the last `idat` payload.
        idat_range: Option<(usize, usize)>,
        infos: Vec<Info>,
        /// `(box offset, payload start, payload end)` of each `colr` among
        /// the `ipco` children.
        colrs: Vec<(usize, usize, usize)>,
        refs: Vec<(u32, usize)>,
    }

    struct Model<'d> {
        d: &'d [u8],
        /// Exchange field sizes 4 and 8 when reading `iloc` (a red-proof).
        swap: bool,
        /// Refuse an `iloc` whose base or index size is not 0, 4 or 8, the
        /// rule before SPEC-064 (a red-proof).
        refuse: bool,
        /// Decode a base field of a size other than 0, 4 or 8 instead of
        /// taking it as 0, the rule of SPEC-064 round 1 (a red-proof).
        decode_base: bool,
        boxes: Vec<BoxRow>,
        metas: Vec<ObsMeta>,
        /// Each parsed `meta`'s full state, for the item model.
        states: Vec<MetaState>,
        /// SPEC-067: what the outside walk located or counted.
        outs: Vec<Out>,
        /// Canon children read in place, counted against the box cap.
        inner: usize,
        items: usize,
        extents: usize,
        halted: bool,
        out_of_range: usize,
    }

    impl Model<'_> {
        fn container(&mut self, ctx: Ctx, start: usize, end: usize, depth: u8, ms: &mut MetaState) {
            let mut p = start;
            while p < end && !self.halted {
                let (total, hlen, ty) = match header(self.d, p, end) {
                    Hdr::End | Hdr::Stop => return,
                    Hdr::Box { total, hlen, ty } => (total, hlen, ty),
                };
                if self.boxes.len() >= BOXES {
                    self.halted = true;
                    return;
                }
                self.boxes.push((depth, p, total, ty));
                let payload = &self.d[p + hlen..p + total];
                let inner = p + hlen;
                let next = p + total;
                let base = if be(self.d, p, 4) == Some(1) { 16 } else { 8 };
                let user: Option<[u8; 16]> = if &ty == b"uuid" && hlen == base + 16 {
                    self.d[p + hlen - 16..p + hlen].try_into().ok()
                } else {
                    None
                };
                match (ctx, &ty) {
                    (Ctx::Top, b"meta") => self.meta(p, inner, next, depth),
                    (Ctx::Top, b"moov") => self.container(Ctx::Moov, inner, next, depth + 1, ms),
                    (Ctx::Top, b"meco") => {
                        self.container(Ctx::Other, inner, next, depth + 1, ms);
                    }
                    (Ctx::Top, b"moof") => self.container(Ctx::Moof, inner, next, depth + 1, ms),
                    // SPEC-070, rule 2: every top-level `udta` is entered, and each
                    // direct child is counted unless its type is `uuid` or its
                    // payload is empty. None is entered, decoded or located.
                    (Ctx::Top, b"udta") => {
                        self.container(Ctx::TopUdta, inner, next, depth + 1, ms);
                    }
                    (Ctx::TopUdta, t) => {
                        if t != b"uuid" && !payload.is_empty() {
                            self.outs.push(Out::Unread(ty, p));
                        }
                    }
                    (Ctx::Top, b"uuid") => {
                        if user == Some(XMP_UUID) {
                            self.outs.push(Out::Xmp(p, ty, inner, next));
                        } else if user == Some(C2PA_BMFF_USER_TYPE) {
                            // SPEC-069: top level only; a box not located is
                            // not counted and the walk goes on.
                            if let Some(start) = c2pa_jumbf_start(self.d, inner, next) {
                                self.outs.push(Out::Jumbf(p, start, next));
                            }
                        }
                    }
                    (Ctx::Top, b"IDIT") => self.outs.push(Out::Unread(ty, p)),
                    // A `©` atom at the top level.
                    (Ctx::Top, t) if t[0] == 0xA9 => self.outs.push(Out::Unread(ty, p)),
                    (Ctx::Meta, b"ilst") => self.outs.push(Out::Unread(ty, p)),
                    (Ctx::OutMeta, _) => {}
                    (Ctx::Moov | Ctx::Trak | Ctx::Mdia | Ctx::Udta | Ctx::Moof | Ctx::Other, _) => {
                        self.outside(ctx, (p, inner, next), ty, user, depth, ms);
                    }
                    (Ctx::Meta, b"iinf") => {
                        let need = match payload.first() {
                            Some(0) => 6,
                            Some(_) => 8,
                            None => usize::MAX,
                        };
                        if payload.len() >= need && payload.len() >= 4 {
                            self.container(Ctx::Iinf, inner + need, next, depth + 1, ms);
                        }
                    }
                    (Ctx::Meta, b"iref") => {
                        if let Some(&v) = payload.first() {
                            if payload.len() >= 4 && v <= 1 {
                                let wide = v == 1;
                                self.container(Ctx::Iref { wide }, inner + 4, next, depth + 1, ms);
                            }
                        }
                    }
                    (Ctx::Meta, b"iprp") => {
                        self.container(Ctx::Iprp, inner, next, depth + 1, ms);
                    }
                    (Ctx::Meta, b"iloc") => self.iloc(payload, ms),
                    (Ctx::Meta, b"idat") => {
                        // The last `idat` wins.
                        ms.idat = Some(payload.len());
                        ms.idat_range = Some((inner, next));
                    }
                    (Ctx::Iprp, b"ipco") => {
                        self.container(Ctx::Ipco, inner, next, depth + 1, ms);
                    }
                    (Ctx::Ipco, b"colr") => ms.colrs.push((p, inner, next)),
                    (Ctx::Iinf, b"infe") => self.infe(payload, ms),
                    (Ctx::Iref { wide }, _) => {
                        let keep = self.iref_child(payload, wide, ms);
                        if !keep {
                            return;
                        }
                    }
                    _ => {}
                }
                p = next;
            }
        }

        /// One child of an outside container, `at` being its `(offset, payload
        /// start, end)` and `depth` its own depth.
        fn outside(
            &mut self,
            ctx: Ctx,
            at: (usize, usize, usize),
            ty: [u8; 4],
            user: Option<[u8; 16]>,
            depth: u8,
            ms: &mut MetaState,
        ) {
            let (p, inner, next) = at;
            let enter = match &ty {
                b"trak" => Some(Ctx::Trak),
                b"mdia" => Some(Ctx::Mdia),
                b"minf" | b"meco" => Some(Ctx::Other),
                b"traf" if ctx == Ctx::Moof => Some(Ctx::Other),
                b"udta" => Some(Ctx::Udta),
                b"meta" => Some(Ctx::OutMeta),
                _ => None,
            };
            if let Some(c) = enter {
                let is_meta = c == Ctx::OutMeta;
                if is_meta {
                    self.outs.push(Out::Unread(ty, p));
                }
                if depth < 6 {
                    let mut start = inner;
                    if is_meta && self.d[inner..next].starts_with(&[0, 0, 0, 0]) {
                        start += 4;
                    }
                    self.container(c, start, next, depth + 1, ms);
                } else if !is_meta {
                    self.outs.push(Out::Unread(ty, p));
                }
                return;
            }
            let payload = &self.d[inner..next];
            match (ctx, &ty) {
                (Ctx::Moov, b"mvhd") | (Ctx::Trak, b"tkhd") | (Ctx::Mdia, b"mdhd") => {
                    if dated(payload) {
                        self.outs.push(Out::Unread(ty, p));
                    }
                }
                (Ctx::Moov, b"uuid") => {
                    if user == Some(CANON_UUID) {
                        self.canon(p, inner, next);
                    } else {
                        self.outs.push(Out::Unread(ty, p));
                    }
                }
                (Ctx::Trak, b"uuid") => {
                    if user == Some(SPHERICAL_UUID) {
                        self.outs.push(Out::Xmp(p, ty, inner, next));
                    }
                }
                (Ctx::Udta, b"XMP_") => self.outs.push(Out::Xmp(p, ty, inner, next)),
                (Ctx::Udta, b"RMKN" | b"SIGM") => self.outs.push(Out::Tiff(p, ty, inner, next)),
                (Ctx::Udta, _) => self.outs.push(Out::Unread(ty, p)),
                // A `©` atom directly in a table container other than a `udta`.
                (_, t) if t[0] == 0xA9 => self.outs.push(Out::Unread(ty, p)),
                _ => {}
            }
        }

        /// Canon's `uuid` of a `moov`: its children are read in place.
        fn canon(&mut self, p: usize, inner: usize, next: usize) {
            let (mut q, mut other, mut cmt1) = (inner, false, false);
            while q < next && !self.halted {
                let (total, hlen, ty) = match header(self.d, q, next) {
                    Hdr::End | Hdr::Stop => break,
                    Hdr::Box { total, hlen, ty } => (total, hlen, ty),
                };
                if self.boxes.len() + self.inner >= BOXES {
                    self.halted = true;
                    break;
                }
                self.inner += 1;
                if &ty == b"CMT1" {
                    cmt1 = true;
                    self.outs.push(Out::Tiff(q, ty, q + hlen, q + total));
                } else {
                    other = true;
                }
                q += total;
            }
            let count = usize::from(other) + usize::from(!cmt1);
            for _ in 0..count {
                self.outs.push(Out::Unread(*b"uuid", p));
            }
        }

        /// A top-level `meta`: parsed only when it has a version and flags.
        fn meta(&mut self, box_at: usize, inner: usize, next: usize, depth: u8) {
            if next - inner < 4 {
                return;
            }
            let mut ms = MetaState {
                box_at,
                ..MetaState::default()
            };
            self.container(Ctx::Meta, inner + 4, next, depth + 1, &mut ms);
            self.finish(ms);
        }

        fn finish(&mut self, ms: MetaState) {
            let len = self.d.len() as u64;
            for l in &ms.locs {
                let limit = match (l.dref, l.method) {
                    (0, 0) => Some(len),
                    (0, 1) => ms.idat.map(|n| n as u64),
                    _ => continue,
                };
                for &(off, length) in &l.extents {
                    let end = l.base.checked_add(off).and_then(|a| a.checked_add(length));
                    match (limit, end) {
                        (Some(lim), Some(e)) if e <= lim => {}
                        _ => self.out_of_range += 1,
                    }
                }
            }
            let item_ids = ms.item_ids.clone();
            let locs = ms
                .locs
                .iter()
                .map(|l| {
                    let ex = l
                        .extents
                        .iter()
                        .map(|&(off, length)| (l.base.checked_add(off), length))
                        .collect();
                    (l.id, ex)
                })
                .collect();
            self.metas.push(ObsMeta {
                item_ids,
                locs,
                refs: ms.refs.clone(),
            });
            self.states.push(ms);
        }

        fn bump_item(&mut self) -> bool {
            if self.items >= ITEMS {
                self.halted = true;
                return false;
            }
            self.items += 1;
            true
        }

        fn infe(&mut self, payload: &[u8], ms: &mut MetaState) {
            let Some(&v) = payload.first() else { return };
            if payload.len() < 4 || v > 3 {
                return;
            }
            let (need, id) = match v {
                0 | 1 => (8, be(payload, 4, 2)),
                2 => (12, be(payload, 4, 2)),
                _ => (14, be(payload, 4, 4)),
            };
            if payload.len() < need {
                return;
            }
            if !self.bump_item() {
                return;
            }
            ms.item_ids.push(id.unwrap_or(0) as u32);
            let protection = be(payload, if v >= 3 { 8 } else { 6 }, 2).unwrap_or(0) as u16;
            let item_type = if v >= 2 {
                let o = if v >= 3 { 10 } else { 8 };
                payload.get(o..o + 4).map(|t| [t[0], t[1], t[2], t[3]])
            } else {
                None
            };
            // NUL-terminated strings from `at`; a missing NUL ends at the end.
            let cstr = |pos: &mut usize| -> Vec<u8> {
                let rest = payload.get(*pos..).unwrap_or(&[]);
                match rest.iter().position(|&b| b == 0) {
                    Some(i) => {
                        *pos += i + 1;
                        rest[..i].to_vec()
                    }
                    None => {
                        *pos = payload.len();
                        rest.to_vec()
                    }
                }
            };
            let mut pos = need;
            let _name = cstr(&mut pos);
            let (content_type, encoding) = if v < 2 || item_type == Some(*b"mime") {
                let ct = (pos < payload.len()).then(|| cstr(&mut pos));
                let en = (pos < payload.len()).then(|| cstr(&mut pos));
                (ct, en)
            } else {
                (None, None)
            };
            ms.infos.push(Info {
                id: id.unwrap_or(0) as u32,
                item_type,
                content_type,
                encoding,
                protection,
                legacy: v < 2,
            });
        }

        /// One `iref` child; `false` ends the `iref`.
        fn iref_child(&mut self, payload: &[u8], wide: bool, ms: &mut MetaState) -> bool {
            let w = if wide { 4 } else { 2 };
            if payload.len() < w + 2 {
                return false;
            }
            let count = be(payload, w, 2).unwrap_or(0) as usize;
            if payload.len() < w + 2 + count * w {
                return false;
            }
            if self.bump_item() {
                ms.refs.push((be(payload, 0, w).unwrap_or(0) as u32, count));
            }
            true
        }

        fn size(&self, n: u8) -> usize {
            match (self.swap, n) {
                (true, 4) => 8,
                (true, 8) => 4,
                _ => usize::from(n),
            }
        }

        /// The model's own `iloc` reader (versions 0 to 2).
        fn iloc(&mut self, payload: &[u8], ms: &mut MetaState) {
            let Some(&v) = payload.first() else { return };
            if payload.len() < 6 || v > 2 {
                return;
            }
            let (b0, b1) = (payload[4], payload[5]);
            let raw = [b0 >> 4, b0 & 15, b1 >> 4, if v >= 1 { b1 & 15 } else { 0 }];
            // `offset_size` and `length_size` refuse the whole `iloc` outside
            // {0, 4, 8}; the base and index sizes are read at any size from
            // 0 to 15 (SPEC-064), unless the planted fault restores the old
            // rule.
            let strict = if self.refuse { 4 } else { 2 };
            if raw[..strict].iter().any(|n| !matches!(n, 0 | 4 | 8)) {
                return;
            }
            let (os, ls, bs, is) = (
                self.size(raw[0]),
                self.size(raw[1]),
                self.size(raw[2]),
                self.size(raw[3]),
            );
            let mut at = 6usize;
            let count_len = if v < 2 { 2 } else { 4 };
            let Some(count) = be(payload, at, count_len) else {
                return;
            };
            at += count_len;
            let id_len = if v < 2 { 2 } else { 4 };
            for _ in 0..count {
                let Some(id) = be(payload, at, id_len) else {
                    return;
                };
                at += id_len;
                let mut method = 0u16;
                if v >= 1 {
                    let Some(m) = be(payload, at, 2) else { return };
                    method = (m as u16) & 0xF;
                    at += 2;
                }
                let Some(dref) = be(payload, at, 2) else {
                    return;
                };
                at += 2;
                // The base's bytes are always read; its value is 0 at a size
                // other than 0, 4 or 8 (ExifTool takes such a base as 0).
                let Some(read) = be_field(payload, at, bs) else {
                    return;
                };
                let base = if matches!(raw[2], 0 | 4 | 8) || self.decode_base {
                    read
                } else {
                    0
                };
                at += bs;
                let Some(n_ext) = be(payload, at, 2) else {
                    return;
                };
                at += 2;
                let mut extents = Vec::new();
                for _ in 0..n_ext {
                    if self.extents >= EXTENTS {
                        self.halted = true;
                        return;
                    }
                    if v >= 1 && is > 0 {
                        if be_field(payload, at, is).is_none() {
                            return;
                        }
                        at += is;
                    }
                    let Some(off) = be(payload, at, os) else {
                        return;
                    };
                    at += os;
                    let Some(length) = be(payload, at, ls) else {
                        return;
                    };
                    at += ls;
                    self.extents += 1;
                    extents.push((off, length));
                }
                if !self.bump_item() {
                    return;
                }
                ms.locs.push(Loc {
                    id: id as u32,
                    method,
                    dref: dref as u16,
                    base,
                    extents,
                });
            }
        }
    }

    /// The model's answer for `d`, which must start with `size` + `ftyp`.
    fn model_full(d: &[u8], swap: bool) -> (Observed, Vec<MetaState>, Vec<Out>) {
        model_with(d, swap, false, false)
    }

    fn model_with(
        d: &[u8],
        swap: bool,
        refuse: bool,
        decode_base: bool,
    ) -> (Observed, Vec<MetaState>, Vec<Out>) {
        let mut m = Model {
            d,
            swap,
            refuse,
            decode_base,
            boxes: Vec::new(),
            metas: Vec::new(),
            states: Vec::new(),
            outs: Vec::new(),
            inner: 0,
            items: 0,
            extents: 0,
            halted: false,
            out_of_range: 0,
        };
        let mut ms = MetaState::default();
        m.container(Ctx::Top, 0, d.len(), 0, &mut ms);
        (
            Observed {
                boxes: m.boxes,
                metas: m.metas,
                out_of_range: m.out_of_range,
            },
            m.states,
            m.outs,
        )
    }

    fn observe(h: &Heic<'_>) -> Observed {
        let boxes = h
            .boxes()
            .iter()
            .map(|b| (b.depth(), b.offset(), b.range().len(), b.box_type()))
            .collect();
        let metas = h
            .metas()
            .iter()
            .map(|m| ObsMeta {
                item_ids: m.items().iter().map(|i| i.item_id()).collect(),
                locs: m
                    .locations()
                    .iter()
                    .map(|l| {
                        let ex = l
                            .extents()
                            .iter()
                            .map(|e| (e.absolute(), e.length))
                            .collect();
                        (l.item_id(), ex)
                    })
                    .collect(),
                refs: m
                    .references()
                    .iter()
                    .map(|r| (r.from_id(), r.to_ids().count()))
                    .collect(),
            })
            .collect();
        let out_of_range = h
            .issues()
            .iter()
            .filter(|i| matches!(i.error(), Error::ExtentOutOfRange { .. }))
            .count();
        Observed {
            boxes,
            metas,
            out_of_range,
        }
    }

    /// Whether the walker, after `tamper` has altered what it observed, agrees
    /// with the model (read with swapped `iloc` field sizes when `swap`). A
    /// non-HEIC input has nothing to compare and agrees.
    pub(super) fn compare_with(data: &[u8], tamper: fn(&mut Observed), swap: bool) -> bool {
        compare_planted(data, tamper, swap, false, false)
    }

    /// Whether the walker agrees with the model that has today's pre-SPEC-064
    /// rule planted: it refuses an `iloc` whose base or index size is not 0, 4
    /// or 8. A red-proof, true only on a file that has no such size.
    // Used by the layout test only; the fuzz target never plants a fault.
    #[cfg(test)]
    pub(super) fn compare_refusing(data: &[u8]) -> bool {
        compare_planted(data, |_| {}, false, true, false)
    }

    /// Whether the walker agrees with the model that has the SPEC-064 round 1
    /// rule planted: it decodes a base of a size other than 0, 4 or 8 instead
    /// of taking it as 0. A red-proof, true only on a file whose such base is
    /// 0 (the extents are the same either way).
    // Used by the layout test only; the fuzz target never plants a fault.
    #[cfg(test)]
    pub(super) fn compare_decoding_base(data: &[u8]) -> bool {
        compare_planted(data, |_| {}, false, false, true)
    }

    fn compare_planted(
        data: &[u8],
        tamper: fn(&mut Observed),
        swap: bool,
        refuse: bool,
        decode_base: bool,
    ) -> bool {
        let Ok(h) = Heic::parse(data) else {
            return true;
        };
        let mut seen = observe(&h);
        tamper(&mut seen);
        let want = model_with(data, swap, refuse, decode_base).0;
        let issue_cap = h
            .issues()
            .iter()
            .any(|i| matches!(i.error(), Error::TooManyIssues { .. }));
        let halted = h.issues().iter().any(|i| {
            matches!(
                i.error(),
                Error::TooManyIssues { .. }
                    | Error::TooManyBoxes { .. }
                    | Error::TooManyItems { .. }
            )
        });
        if issue_cap {
            // The model does not predict the ordinary-issue cap: the walker's
            // boxes must be a prefix of the model's, and what it recorded
            // must be a prefix too (nothing after the halt, nothing invented
            // before it): every `meta` but the last equals the model's, the
            // last has a prefix of the model's items and locations.
            let n = seen.metas.len();
            let metas_ok = n <= want.metas.len()
                && seen.metas[..n.saturating_sub(1)] == want.metas[..n.saturating_sub(1)]
                && seen.metas.last().is_none_or(|last| {
                    let w = &want.metas[n - 1];
                    w.item_ids.starts_with(&last.item_ids) && w.locs.starts_with(&last.locs)
                });
            return want.boxes.starts_with(&seen.boxes) && metas_ok;
        }
        if seen.boxes != want.boxes || seen.metas != want.metas {
            return false;
        }
        // Out-of-range counts are only comparable while no cap swallowed an
        // issue.
        halted || seen.out_of_range == want.out_of_range
    }

    /// The walker equals the model (panics when it does not).
    pub(super) fn compare(data: &[u8], tamper: fn(&mut Observed)) {
        assert!(
            compare_with(data, tamper, false),
            "the walker disagrees with the independent model"
        );
    }

    /// One piece of an item's bytes the model keeps: a range of the input, or
    /// bytes it joined itself.
    enum Bytes {
        In(usize, usize),
        Own(Vec<u8>),
    }

    impl Bytes {
        fn view<'x>(&'x self, d: &'x [u8]) -> &'x [u8] {
            match self {
                Bytes::In(a, b) => &d[*a..*b],
                Bytes::Own(v) => v,
            }
        }
    }

    /// Where a block or region came from (SPEC-067): an item of a `meta`, or a
    /// box outside the items with its offset, type and payload start.
    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Src {
        Item(usize, u32),
        Boxed(usize, [u8; 4], usize),
    }

    /// What the model says one block or region is: `(source, bytes, joined,
    /// encoding)`; for an ICC region the item ID is the `colr` offset.
    type Want = (Src, Vec<u8>, bool, Option<Vec<u8>>);

    struct Items {
        blocks: Vec<Want>,
        xmps: Vec<(u8, Want)>,
        /// The boxes outside the items present and not read.
        unread_boxes: usize,
        issues: Vec<Error>,
        /// The items present but refused by the block cap or the join
        /// budget, counted from the rules (not from the issue list).
        unread: usize,
    }

    /// One item of the model, with what happens to it. Slots are kept in the
    /// reporting order (each `meta`'s items by ID, then its `colr` boxes); the
    /// joins run in two passes over them (DEC-026 "Budget").
    enum Slot<'i> {
        Item(Work<'i>),
        Colrs(usize),
    }

    struct Work<'i> {
        mi: usize,
        id: u32,
        infos: Vec<&'i Info>,
        is_exif: bool,
        xmp: Option<&'i Info>,
        /// The location, found once.
        loc: Option<&'i Loc>,
        /// The `idat` range of its `meta`.
        idat: Option<(usize, usize)>,
        /// What happened to the item, in order.
        issues: Vec<Error>,
        /// Refused by the block cap or the join budget.
        unread: bool,
        /// Its joined bytes, once resolved: `(bytes, joined)`.
        bytes: Option<(Bytes, bool)>,
        /// The TIFF data of its Exif block.
        block: Option<Vec<u8>>,
    }

    /// The model's DEC-026: every item of every parsed `meta`, written from
    /// the decision text over owned copies (no call into `src/heic`).
    /// `fault` plants a bug: 1 a join that drops its last piece, 2 an extent
    /// running past its source is skipped instead of cut, 3 the first `iloc`
    /// entry of an ID wins instead of the last, 4 the Exif cap counts items
    /// instead of parsed blocks, 5 the joins run in one pass (the order the
    /// build had, XMP decoys first), 6 an `infe` of version 0 or 1 is never XMP,
    /// 7 the unread count is taken from the recorded issues, so the issue cap
    /// hides what it dropped, 8 a split item refused under `read` is not
    /// counted.
    fn model_items(
        d: &[u8],
        states: &[MetaState],
        outs: &[Out],
        walker_issues: usize,
        can_join: bool,
        fault: u8,
    ) -> Items {
        let mut slots: Vec<Slot<'_>> = Vec::new();
        for (mi, ms) in states.iter().enumerate() {
            let mut ids: Vec<u32> = ms.infos.iter().map(|i| i.id).collect();
            ids.sort_unstable();
            ids.dedup();
            for id in ids {
                let infos: Vec<&Info> = ms.infos.iter().filter(|i| i.id == id).collect();
                let is_exif = infos.iter().any(|i| i.item_type == Some(*b"Exif"));
                // XMP: the content type exactly, and item type `mime` or an
                // `infe` of version 0 or 1 (which has no item type).
                let xmp = infos.iter().rev().copied().find(|i| {
                    (i.item_type == Some(*b"mime") || (i.legacy && fault != 6))
                        && i.content_type.as_deref() == Some(&b"application/rdf+xml"[..])
                });
                let loc = if fault == 3 {
                    ms.locs.iter().find(|l| l.id == id)
                } else {
                    ms.locs.iter().rev().find(|l| l.id == id)
                };
                slots.push(Slot::Item(Work {
                    mi,
                    id,
                    infos,
                    is_exif,
                    xmp,
                    loc,
                    idat: ms.idat_range,
                    issues: Vec::new(),
                    unread: false,
                    bytes: None,
                    block: None,
                }));
            }
            slots.push(Slot::Colrs(mi));
        }

        // Pass 1: Exif items, in the reporting order. Pass 2: the others
        // with XMP. (Fault 5: one pass over all of them.)
        let mut used = 0usize;
        let mut exif_seen = 0usize;
        let mut parsed = 0usize;
        for pass in 1..=2 {
            for slot in slots.iter_mut() {
                let Slot::Item(w) = slot else { continue };
                let in_pass = if fault == 5 {
                    pass == 1
                } else {
                    (pass == 1) == w.is_exif
                };
                if !in_pass || (!w.is_exif && w.xmp.is_none()) {
                    continue;
                }
                let mut want_exif = false;
                if w.is_exif {
                    let counted = if fault == 4 { exif_seen } else { parsed };
                    if exif_seen > 0 {
                        if counted >= 16 {
                            w.issues.push(Error::TooManyExifBlocks {
                                item_id: w.id,
                                cap: 16,
                            });
                        } else {
                            w.issues.push(Error::ExtraExif { at: 0 });
                        }
                    }
                    want_exif = counted < 16;
                    // Over the cap the item is refused, counted once
                    // whatever else happens to it (Z12 reads its XMP).
                    if !want_exif {
                        w.unread = true;
                    }
                    exif_seen += 1;
                }
                if !want_exif && w.xmp.is_none() {
                    continue;
                }
                if !model_resolve(d, w, can_join, fault, &mut used) {
                    continue;
                }
                if want_exif {
                    let Some((bytes, _)) = w.bytes.as_ref() else {
                        continue;
                    };
                    let b = bytes.view(d);
                    let id = w.id;
                    let tiff: Option<Vec<u8>> = if b.starts_with(b"Exif\0\0") {
                        w.issues.push(Error::MissingExifOffset { item_id: id });
                        Some(b[6..].to_vec())
                    } else if b.starts_with(b"II*\0") || b.starts_with(b"MM\0*") {
                        w.issues.push(Error::MissingExifOffset { item_id: id });
                        Some(b.to_vec())
                    } else {
                        let o = be(b, 0, 4);
                        match o {
                            Some(o) if 4 + o <= b.len() as u64 => {
                                Some(b[4 + o as usize..].to_vec())
                            }
                            _ => {
                                w.issues.push(Error::ExifOffsetOutOfRange {
                                    item_id: id,
                                    offset: o.unwrap_or(0) as u32,
                                    len: b.len(),
                                });
                                None
                            }
                        }
                    };
                    if let Some(t) = tiff {
                        // Only a block whose TIFF parsed counts toward the cap.
                        if exif_core::tiff::Container::parse(&t).is_ok() {
                            parsed += 1;
                        }
                        w.block = Some(t);
                    }
                }
            }
        }

        // Report in the reporting order, through the issue cap.
        let mut out = Items {
            blocks: Vec::new(),
            xmps: Vec::new(),
            unread_boxes: 0,
            issues: Vec::new(),
            unread: 0,
        };
        // Each block and region with its place in the file: an item and a
        // profile at their `meta`'s offset, an outside box at its own.
        let mut placed_blocks: Vec<(usize, Want)> = Vec::new();
        let mut placed_xmps: Vec<(usize, (u8, Want))> = Vec::new();
        let mut halted = false;
        let note = |out: &mut Items, halted: &mut bool, e: Error| {
            if *halted {
                return;
            }
            if walker_issues + out.issues.len() >= ISSUES {
                out.issues.push(Error::TooManyIssues { limit: ISSUES });
                *halted = true;
                return;
            }
            out.issues.push(e);
        };
        for slot in slots {
            match slot {
                Slot::Item(w) => {
                    out.unread += usize::from(w.unread);
                    for e in w.issues {
                        note(&mut out, &mut halted, e);
                    }
                    if let (Some(x), Some((bytes, joined))) = (w.xmp, w.bytes.as_ref()) {
                        placed_xmps.push((
                            states[w.mi].box_at,
                            (
                                1,
                                (
                                    Src::Item(w.mi, w.id),
                                    bytes.view(d).to_vec(),
                                    *joined,
                                    x.encoding.clone().filter(|e| !e.is_empty()),
                                ),
                            ),
                        ));
                    }
                    if let (Some(t), Some((_, joined))) = (w.block, w.bytes.as_ref()) {
                        placed_blocks.push((
                            states[w.mi].box_at,
                            (Src::Item(w.mi, w.id), t, *joined, None),
                        ));
                    }
                }
                Slot::Colrs(mi) => {
                    for &(at, a, b) in &states[mi].colrs {
                        let p = &d[a..b];
                        if p.len() >= 4 && (&p[..4] == b"prof" || &p[..4] == b"rICC") && p.len() > 4
                        {
                            placed_xmps.push((
                                states[mi].box_at,
                                (2, (Src::Item(mi, at as u32), p[4..].to_vec(), false, None)),
                            ));
                        }
                    }
                }
            }
        }
        // SPEC-067: the boxes outside the items, in file order, after every
        // item. A TIFF is refused at the block cap like an item (no ID: 0).
        for o in outs {
            match o {
                Out::Tiff(at, ty, a, b) => {
                    if parsed < 16 {
                        let t = d[*a..*b].to_vec();
                        if exif_core::tiff::Container::parse(&t).is_ok() {
                            parsed += 1;
                        }
                        placed_blocks.push((*at, (Src::Boxed(*at, *ty, *a), t, false, None)));
                    } else {
                        out.unread += 1;
                        note(
                            &mut out,
                            &mut halted,
                            Error::TooManyExifBlocks {
                                item_id: 0,
                                cap: 16,
                            },
                        );
                    }
                }
                Out::Xmp(at, ty, a, b) => placed_xmps.push((
                    *at,
                    (
                        3,
                        (Src::Boxed(*at, *ty, *a), d[*a..*b].to_vec(), false, None),
                    ),
                )),
                Out::Jumbf(at, a, b) => placed_xmps.push((
                    *at,
                    (
                        4,
                        (
                            Src::Boxed(*at, *b"uuid", *a),
                            d[*a..*b].to_vec(),
                            false,
                            None,
                        ),
                    ),
                )),
                Out::Unread(ty, at) => {
                    out.unread_boxes += 1;
                    note(
                        &mut out,
                        &mut halted,
                        Error::UnreadMetadataBox {
                            box_type: *ty,
                            offset: *at,
                        },
                    );
                }
            }
        }
        // File order; stable, so what shares a `meta` keeps its order.
        placed_blocks.sort_by_key(|(at, _)| *at);
        placed_xmps.sort_by_key(|(at, _)| *at);
        out.blocks = placed_blocks.into_iter().map(|(_, w)| w).collect();
        out.xmps = placed_xmps.into_iter().map(|(_, w)| w).collect();
        if fault == 7 {
            // The count taken from the recorded issues: the issue cap hides
            // the items it dropped.
            out.unread = out
                .issues
                .iter()
                .filter(|e| {
                    matches!(
                        e,
                        Error::TooManyExifBlocks { .. } | Error::ItemTooLarge { .. }
                    )
                })
                .count();
        }
        out
    }

    /// Resolve one item's location and join its bytes (DEC-026 "When an item
    /// is not read" and "Joining extents"): the reason it is not read goes to
    /// `w.issues`, and `false` is returned; otherwise `w.bytes` is set.
    fn model_resolve(
        d: &[u8],
        w: &mut Work<'_>,
        can_join: bool,
        fault: u8,
        used: &mut usize,
    ) -> bool {
        let id = w.id;
        let loc = w.loc;
        // Method, protection, data reference, then extents.
        if let Some(l) = loc {
            if l.method > 1 {
                w.issues.push(Error::UnsupportedItemLocation {
                    item_id: id,
                    construction_method: l.method as u8,
                    data_reference_index: l.dref,
                });
                return false;
            }
        }
        let prot = w.infos.last().map_or(0, |i| i.protection);
        if prot != 0 {
            w.issues.push(Error::ProtectedItem {
                item_id: id,
                protection_index: prot,
            });
            return false;
        }
        if let Some(l) = loc {
            if l.dref != 0 {
                w.issues.push(Error::UnsupportedItemLocation {
                    item_id: id,
                    construction_method: l.method as u8,
                    data_reference_index: l.dref,
                });
                return false;
            }
        }
        let Some(l) = loc.filter(|l| !l.extents.is_empty()) else {
            w.issues.push(Error::NoItemExtents { item_id: id });
            return false;
        };
        // The source and the pieces.
        let (sbase, slen) = if l.method == 0 {
            (0usize, d.len())
        } else {
            match w.idat {
                Some((a, b)) => (a, b - a),
                None => (0, 0),
            }
        };
        let mut pieces: Vec<(usize, usize)> = Vec::new();
        for &(off, length) in &l.extents {
            let Some(start) = l.base.checked_add(off) else {
                continue;
            };
            if start >= slen as u64 {
                continue;
            }
            let start = start as usize;
            let want_end = (start as u64).saturating_add(length);
            if fault == 2 && want_end > slen as u64 {
                continue;
            }
            let end = want_end.min(slen as u64) as usize;
            if end > start {
                pieces.push((start, end));
            }
        }
        if pieces.is_empty() {
            w.issues.push(Error::EmptyItem { item_id: id });
            return false;
        }
        let end_to_end = pieces.windows(2).all(|p| p[0].1 == p[1].0);
        if end_to_end {
            w.bytes = Some((
                Bytes::In(sbase + pieces[0].0, sbase + pieces[pieces.len() - 1].1),
                false,
            ));
            return true;
        }
        if !can_join {
            // Refused as split under `read`: counted once, whether or not
            // the issue is recorded (DEC-026).
            if fault != 8 {
                w.unread = true;
            }
            w.issues.push(Error::FragmentedItem {
                item_id: id,
                pieces: pieces.len(),
            });
            return false;
        }
        let needed: u64 = pieces.iter().map(|p| (p.1 - p.0) as u64).sum();
        let budget = (d.len() - *used) as u64;
        if needed > budget {
            w.unread = true;
            w.issues.push(Error::ItemTooLarge {
                item_id: id,
                needed,
                budget,
            });
            return false;
        }
        *used += needed as usize;
        let mut v = Vec::new();
        let keep = if fault == 1 {
            pieces.len() - 1
        } else {
            pieces.len()
        };
        for &(a, b) in &pieces[..keep] {
            v.extend_from_slice(&d[sbase + a..sbase + b]);
        }
        w.bytes = Some((Bytes::Own(v), true));
        true
    }

    /// SPEC-061: the library's blocks, regions and extraction issues equal the
    /// model's, under `read` and `read_with`. `fault` plants a bug in the model
    /// (see [`model_items`]). Returns how many blocks and regions it
    /// compared; `Err` names the first difference.
    pub(super) fn check_items(data: &[u8], fault: u8) -> Result<usize, String> {
        use exif_core::heic::metadata::{read, read_with, HeicRegion, HeicSource};
        let Ok(h) = Heic::parse(data) else {
            return Ok(0);
        };
        let walker = h.issues().len();
        let halting = h.issues().iter().any(|i| {
            matches!(
                i.error(),
                Error::TooManyIssues { .. }
                    | Error::TooManyBoxes { .. }
                    | Error::TooManyItems { .. }
            )
        });
        let mut scratch = Vec::new();
        let with = read_with(data, &mut scratch).map_err(|e| format!("read_with: {e}"))?;
        let plain = read(data).map_err(|e| format!("read: {e}"))?;
        if with.heic_issues().len() > MAX_HEIC_ISSUES + 1
            || plain.heic_issues().len() > MAX_HEIC_ISSUES + 1
        {
            return Err("more issues than the cap allows".into());
        }
        if halting {
            // A halted walk is extracted but records nothing more.
            if with.heic_issues().len() != walker || plain.heic_issues().len() != walker {
                return Err("an extraction issue after a halt".into());
            }
            return Ok(0);
        }
        let (_, states, outs) = model_full(data, false);
        let mut compared = 0usize;
        for (can_join, m) in [(true, &with), (false, &plain)] {
            let want = model_items(data, &states, &outs, walker, can_join, fault);
            let got_issues: Vec<&Error> = m
                .heic_issues()
                .iter()
                .skip(walker)
                .map(|i| i.error())
                .collect();
            let want_issues: Vec<&Error> = want.issues.iter().collect();
            // `ExtraExif` carries an offset the model does not track.
            let norm = |e: &Error| match e {
                Error::ExtraExif { .. } => "ExtraExif".to_string(),
                e => format!("{e:?}"),
            };
            let g: Vec<String> = got_issues.iter().map(|e| norm(e)).collect();
            let w: Vec<String> = want_issues.iter().map(|e| norm(e)).collect();
            if g != w {
                return Err(format!(
                    "extraction issues differ (join {can_join}): library {g:?}, model {w:?}"
                ));
            }
            if m.unread_items() != want.unread {
                return Err(format!(
                    "unread_items() is {} (join {can_join}), the model has {}",
                    m.unread_items(),
                    want.unread
                ));
            }
            if m.unread_boxes() != want.unread_boxes {
                return Err(format!(
                    "unread_boxes() is {} (join {can_join}), the model has {}",
                    m.unread_boxes(),
                    want.unread_boxes
                ));
            }
            if m.exif_blocks().len() != want.blocks.len() {
                return Err(format!(
                    "{} blocks, the model has {}",
                    m.exif_blocks().len(),
                    want.blocks.len()
                ));
            }
            for (b, w) in m.exif_blocks().iter().zip(&want.blocks) {
                let src_ok = match &w.0 {
                    Src::Item(mi, id) => (b.meta(), b.item_id()) == (Some(*mi), Some(*id)),
                    Src::Boxed(at, ty, data_at) => {
                        b.source()
                            == HeicSource::Box {
                                offset: *at,
                                box_type: *ty,
                            }
                            && b.tiff_at() == Some(*data_at)
                    }
                };
                if !src_ok || (b.tiff(), b.joined()) != (&w.1[..], w.2) {
                    return Err(format!("block {:?} differs", w.0));
                }
                if b.joined() == b.tiff_at().is_some() {
                    return Err("tiff_at and joined disagree".into());
                }
                // A joined block borrows the buffer (the borrow checker holds
                // the buffer; the input check is for the other kind).
                if !b.joined() && !inside(data, b.tiff()) {
                    return Err("a block does not borrow the input".into());
                }
            }
            if m.regions().len() != want.xmps.len() {
                return Err(format!(
                    "{} regions, the model has {}",
                    m.regions().len(),
                    want.xmps.len()
                ));
            }
            for (r, (kind, w)) in m.regions().iter().zip(&want.xmps) {
                let ok = match (r, kind, &w.0) {
                    (
                        HeicRegion::Xmp {
                            meta,
                            item_id,
                            data: bytes,
                            encoding,
                            joined,
                        },
                        1,
                        Src::Item(mi, id),
                    ) => {
                        (
                            *meta,
                            *item_id,
                            *bytes,
                            *joined,
                            encoding.map(|e| e.to_vec()),
                        ) == (*mi, *id, &w.1[..], w.2, w.3.clone())
                    }
                    (
                        HeicRegion::Icc {
                            meta,
                            offset,
                            data: bytes,
                            ..
                        },
                        2,
                        Src::Item(mi, id),
                    ) => (*meta, *offset as u32, *bytes) == (*mi, *id, &w.1[..]),
                    (
                        HeicRegion::XmpBox {
                            offset,
                            box_type,
                            data: bytes,
                        },
                        3,
                        Src::Boxed(at, ty, data_at),
                    ) => {
                        (*offset, *box_type, *bytes) == (*at, *ty, &w.1[..])
                            && inside(data, bytes)
                            && std::ptr::eq(bytes.as_ptr(), data[*data_at..].as_ptr())
                    }
                    (
                        HeicRegion::Jumbf {
                            offset,
                            data: bytes,
                        },
                        4,
                        Src::Boxed(at, _, data_at),
                    ) => {
                        (*offset, *bytes) == (*at, &w.1[..])
                            && inside(data, bytes)
                            && std::ptr::eq(bytes.as_ptr(), data[*data_at..].as_ptr())
                    }
                    _ => false,
                };
                if !ok {
                    return Err(format!("region {:?} differs", w.0));
                }
            }
            compared += want.blocks.len() + want.xmps.len();
        }
        Ok(compared)
    }

    /// SPEC-070: the box types the model counts as unread, in file order, with
    /// the offset of each. The model computes them from the bytes alone.
    // Used by `tests/heic_udta_oracle.rs` only; the other includers do not call it.
    #[allow(dead_code)]
    pub(super) fn counted(data: &[u8]) -> Vec<([u8; 4], usize)> {
        model_full(data, false)
            .2
            .iter()
            .filter_map(|o| match o {
                Out::Unread(ty, at) => Some((*ty, *at)),
                _ => None,
            })
            .collect()
    }

    fn inside(outer: &[u8], inner: &[u8]) -> bool {
        let o = outer.as_ptr() as usize;
        let i = inner.as_ptr() as usize;
        i >= o && i + inner.len() <= o + outer.len()
    }

    /// The harness body: neither entry point panics, the walk's own
    /// invariants hold, and the walk equals the independent model.
    pub(super) fn check(data: &[u8]) {
        assert_eq!(
            (
                MAX_HEIC_BOXES,
                MAX_HEIC_ITEMS,
                MAX_HEIC_EXTENTS,
                MAX_HEIC_ISSUES
            ),
            (BOXES, ITEMS, EXTENTS, ISSUES),
            "the model's caps are the library's"
        );
        let strict = Heic::parse_strict(data);
        let h = match Heic::parse(data) {
            Ok(h) => h,
            Err(e) => {
                // Fatal exactly when not ISOBMFF; both entry points agree.
                assert!(data.len() < 8 || &data[4..8] != b"ftyp", "fatal on ISOBMFF");
                if data.len() < 8 {
                    assert_eq!(e, Error::Truncated { at: 0, len: 8 });
                } else {
                    let mark = [data[4], data[5], data[6], data[7]];
                    assert_eq!(e, Error::NotIsobmff { mark });
                }
                assert_eq!(strict.err(), Some(e), "strict disagrees on a fatal input");
                return;
            }
        };
        assert!(
            data.len() >= 8 && &data[4..8] == b"ftyp",
            "non-ISOBMFF accepted"
        );

        // parse_strict is Ok iff clean; Err is the first issue's error.
        assert_eq!(strict.is_ok(), h.is_clean(), "strict iff clean");
        assert_eq!(h.is_clean(), h.issues().is_empty());
        if let Err(e) = strict {
            assert_eq!(Some(&e), h.issues().first().map(|i| i.error()));
        }
        assert!(h.issues().len() <= ISSUES + 1);
        assert!(h.boxes().len() <= BOXES);

        // Boxes: file order, framed in the input, borrowed, nested properly.
        let mut prev: Option<usize> = None;
        for (ix, b) in h.boxes().iter().enumerate() {
            let r = b.range();
            assert!(r.end <= data.len() && b.header_len() >= 8, "box framing");
            if let Some(p) = prev {
                assert!(b.offset() > p, "boxes are not in file order");
            }
            prev = Some(b.offset());
            assert!(inside(data, b.payload()), "payload not borrowed");
            assert_eq!(&data[r.clone()][b.header_len()..], b.payload());
            match b.parent() {
                None => assert_eq!(b.depth(), 0),
                Some(pi) => {
                    assert!(pi < ix, "parent after child");
                    let pb = &h.boxes()[pi];
                    assert_eq!(pb.depth() + 1, b.depth());
                    assert!(r.start >= pb.range().start + pb.header_len());
                    assert!(r.end <= pb.range().end);
                }
            }
            if let Some(u) = b.usertype() {
                assert_eq!(b.box_type(), *b"uuid");
                assert!(inside(data, &u[..]), "usertype not borrowed");
            }
        }
        assert!(h.trailer().len() < 8 && inside(data, h.trailer()));
        assert_eq!(h.trailer().as_ptr_range().end, data.as_ptr_range().end);

        for m in h.metas() {
            assert!(m.box_index() < h.boxes().len());
            if let Some(i) = m.idat() {
                assert!(inside(data, i));
            }
            for it in m.items() {
                assert!(inside(data, it.name()));
                assert!(it.content_type().is_none_or(|c| inside(data, c)));
                assert!(it.content_encoding().is_none_or(|c| inside(data, c)));
            }
            for r in m.references() {
                assert!(inside(data, r.to_bytes()));
            }
            for &p in m.properties() {
                assert!(p < h.boxes().len());
            }
            for l in m.locations() {
                for e in l.extents() {
                    assert_eq!(e.absolute(), l.base_offset().checked_add(e.offset));
                }
            }
        }

        compare(data, |_| {});
        if let Err(e) = check_items(data, 0) {
            panic!("{e}");
        }
    }
}
