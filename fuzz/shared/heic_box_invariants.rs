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
        Iref { wide: bool },
        Iprp,
        Ipco,
    }

    struct Loc {
        id: u32,
        method: u16,
        dref: u16,
        base: u64,
        extents: Vec<(u64, u64)>,
    }

    #[derive(Default)]
    struct MetaState {
        item_ids: Vec<u32>,
        locs: Vec<Loc>,
        idat: Option<usize>,
    }

    struct Model<'d> {
        d: &'d [u8],
        /// Exchange field sizes 4 and 8 when reading `iloc` (a red-proof).
        swap: bool,
        boxes: Vec<BoxRow>,
        metas: Vec<ObsMeta>,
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
                match (ctx, &ty) {
                    (Ctx::Top, b"meta") => self.meta(inner, next, depth),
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
                    }
                    (Ctx::Iprp, b"ipco") => {
                        self.container(Ctx::Ipco, inner, next, depth + 1, ms);
                    }
                    (Ctx::Iinf, b"infe") => self.infe(payload, ms),
                    (Ctx::Iref { wide }, _) => {
                        let keep = self.iref_child(payload, wide);
                        if !keep {
                            return;
                        }
                    }
                    _ => {}
                }
                p = next;
            }
        }

        /// A top-level `meta`: parsed only when it has a version and flags.
        fn meta(&mut self, inner: usize, next: usize, depth: u8) {
            if next - inner < 4 {
                return;
            }
            let mut ms = MetaState::default();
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
            let item_ids = ms.item_ids;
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
                refs: Vec::new(),
            });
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
        }

        /// One `iref` child; `false` ends the `iref`.
        fn iref_child(&mut self, payload: &[u8], wide: bool) -> bool {
            let w = if wide { 4 } else { 2 };
            if payload.len() < w + 2 {
                return false;
            }
            let count = be(payload, w, 2).unwrap_or(0) as usize;
            if payload.len() < w + 2 + count * w {
                return false;
            }
            self.bump_item();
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
            if raw.iter().any(|n| !matches!(n, 0 | 4 | 8)) {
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
                let Some(base) = be(payload, at, bs) else {
                    return;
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
                        if be(payload, at, is).is_none() {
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
    fn model(d: &[u8], swap: bool) -> Observed {
        let mut m = Model {
            d,
            swap,
            boxes: Vec::new(),
            metas: Vec::new(),
            items: 0,
            extents: 0,
            halted: false,
            out_of_range: 0,
        };
        let mut ms = MetaState::default();
        m.container(Ctx::Top, 0, d.len(), 0, &mut ms);
        Observed {
            boxes: m.boxes,
            metas: m.metas,
            out_of_range: m.out_of_range,
        }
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
        let Ok(h) = Heic::parse(data) else {
            return true;
        };
        let mut seen = observe(&h);
        tamper(&mut seen);
        let want = model(data, swap);
        // RED STUB: the model does not read `iref` counts yet.
        for m in seen.metas.iter_mut() {
            m.refs.clear();
        }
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

    /// RED STUB: the independent join model of SPEC-061 (`fault`: 0 none, 1 a
    /// join that drops the last piece, 2 a clamp that keeps one byte past the
    /// end, 3 first-wins for duplicate `iloc` entries). Returns how many
    /// blocks and regions it compared.
    pub(super) fn check_items(data: &[u8], fault: u8) -> Result<usize, String> {
        let _ = (data, fault);
        Ok(0)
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
