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
    }

    #[derive(Default, Clone)]
    struct MetaState {
        item_ids: Vec<u32>,
        locs: Vec<Loc>,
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
        boxes: Vec<BoxRow>,
        metas: Vec<ObsMeta>,
        /// Each parsed `meta`'s full state, for the item model.
        states: Vec<MetaState>,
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
        model_full(d, swap).0
    }

    fn model_full(d: &[u8], swap: bool) -> (Observed, Vec<MetaState>) {
        let mut m = Model {
            d,
            swap,
            boxes: Vec::new(),
            metas: Vec::new(),
            states: Vec::new(),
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
        let Ok(h) = Heic::parse(data) else {
            return true;
        };
        let mut seen = observe(&h);
        tamper(&mut seen);
        let want = model(data, swap);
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

    /// What the model says one block or region is: `(meta, id, bytes,
    /// joined, encoding)`; for an ICC region `id` is the `colr` offset.
    type Want = (usize, u32, Vec<u8>, bool, Option<Vec<u8>>);

    struct Items {
        blocks: Vec<Want>,
        xmps: Vec<(u8, Want)>,
        issues: Vec<Error>,
    }

    /// The model's DEC-026: every item of every parsed `meta`, written from
    /// the decision text over owned copies (no call into `src/heic`).
    /// `fault` plants a bug: 1 a join that drops its last piece, 2 an extent
    /// running past its source is skipped instead of cut, 3 the first `iloc`
    /// entry of an ID wins instead of the last.
    fn model_items(
        d: &[u8],
        states: &[MetaState],
        walker_issues: usize,
        can_join: bool,
        fault: u8,
    ) -> Items {
        let mut out = Items {
            blocks: Vec::new(),
            xmps: Vec::new(),
            issues: Vec::new(),
        };
        let mut halted = false;
        let mut used = 0usize;
        let mut exif_seen = 0usize;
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
        for (mi, ms) in states.iter().enumerate() {
            let mut ids: Vec<u32> = ms.infos.iter().map(|i| i.id).collect();
            ids.sort_unstable();
            ids.dedup();
            for id in ids {
                let infos: Vec<&Info> = ms.infos.iter().filter(|i| i.id == id).collect();
                let is_exif = infos.iter().any(|i| i.item_type == Some(*b"Exif"));
                let xmp = infos.iter().rev().find(|i| {
                    i.item_type == Some(*b"mime")
                        && i.content_type.as_deref() == Some(&b"application/rdf+xml"[..])
                });
                let mut want_exif = false;
                if is_exif {
                    if exif_seen > 0 {
                        note(&mut out, &mut halted, Error::ExtraExif { at: 0 });
                    }
                    want_exif = exif_seen < 16;
                    exif_seen += 1;
                }
                if !want_exif && xmp.is_none() {
                    continue;
                }
                let loc = if fault == 3 {
                    ms.locs.iter().find(|l| l.id == id)
                } else {
                    ms.locs.iter().rev().find(|l| l.id == id)
                };
                // Method, protection, data reference, then extents.
                if let Some(l) = loc {
                    if l.method > 1 {
                        note(
                            &mut out,
                            &mut halted,
                            Error::UnsupportedItemLocation {
                                item_id: id,
                                construction_method: l.method as u8,
                                data_reference_index: l.dref,
                            },
                        );
                        continue;
                    }
                }
                let prot = infos.last().map_or(0, |i| i.protection);
                if prot != 0 {
                    note(
                        &mut out,
                        &mut halted,
                        Error::ProtectedItem {
                            item_id: id,
                            protection_index: prot,
                        },
                    );
                    continue;
                }
                if let Some(l) = loc {
                    if l.dref != 0 {
                        note(
                            &mut out,
                            &mut halted,
                            Error::UnsupportedItemLocation {
                                item_id: id,
                                construction_method: l.method as u8,
                                data_reference_index: l.dref,
                            },
                        );
                        continue;
                    }
                }
                let Some(l) = loc.filter(|l| !l.extents.is_empty()) else {
                    note(&mut out, &mut halted, Error::NoItemExtents { item_id: id });
                    continue;
                };
                // The source and the pieces.
                let (sbase, slen) = if l.method == 0 {
                    (0usize, d.len())
                } else {
                    match ms.idat_range {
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
                    note(&mut out, &mut halted, Error::EmptyItem { item_id: id });
                    continue;
                }
                let end_to_end = pieces.windows(2).all(|w| w[0].1 == w[1].0);
                let (bytes, joined) = if end_to_end {
                    (
                        Bytes::In(sbase + pieces[0].0, sbase + pieces[pieces.len() - 1].1),
                        false,
                    )
                } else if !can_join {
                    note(
                        &mut out,
                        &mut halted,
                        Error::FragmentedItem {
                            item_id: id,
                            pieces: pieces.len(),
                        },
                    );
                    continue;
                } else {
                    let needed: u64 = pieces.iter().map(|p| (p.1 - p.0) as u64).sum();
                    let budget = (d.len() - used) as u64;
                    if needed > budget {
                        note(
                            &mut out,
                            &mut halted,
                            Error::ItemTooLarge {
                                item_id: id,
                                needed,
                                budget,
                            },
                        );
                        continue;
                    }
                    used += needed as usize;
                    let mut v = Vec::new();
                    let keep = if fault == 1 {
                        pieces.len() - 1
                    } else {
                        pieces.len()
                    };
                    for &(a, b) in &pieces[..keep] {
                        v.extend_from_slice(&d[sbase + a..sbase + b]);
                    }
                    (Bytes::Own(v), true)
                };
                let b = bytes.view(d);
                if let Some(x) = xmp {
                    out.xmps.push((
                        1,
                        (
                            mi,
                            id,
                            b.to_vec(),
                            joined,
                            x.encoding.clone().filter(|e| !e.is_empty()),
                        ),
                    ));
                }
                if want_exif {
                    let tiff: Option<&[u8]> = if b.starts_with(b"Exif\0\0") {
                        note(
                            &mut out,
                            &mut halted,
                            Error::MissingExifOffset { item_id: id },
                        );
                        Some(&b[6..])
                    } else if b.starts_with(b"II*\0") || b.starts_with(b"MM\0*") {
                        note(
                            &mut out,
                            &mut halted,
                            Error::MissingExifOffset { item_id: id },
                        );
                        Some(b)
                    } else {
                        let o = be(b, 0, 4);
                        match o {
                            Some(o) if 4 + o <= b.len() as u64 => Some(&b[4 + o as usize..]),
                            _ => {
                                note(
                                    &mut out,
                                    &mut halted,
                                    Error::ExifOffsetOutOfRange {
                                        item_id: id,
                                        offset: o.unwrap_or(0) as u32,
                                        len: b.len(),
                                    },
                                );
                                None
                            }
                        }
                    };
                    if let Some(t) = tiff {
                        out.blocks.push((mi, id, t.to_vec(), joined, None));
                    }
                }
            }
            for &(at, a, b) in &ms.colrs {
                let p = &d[a..b];
                if p.len() >= 4 && (&p[..4] == b"prof" || &p[..4] == b"rICC") && p.len() > 4 {
                    out.xmps
                        .push((2, (mi, at as u32, p[4..].to_vec(), false, None)));
                }
            }
        }
        out
    }

    /// SPEC-061: the library's blocks, regions and extraction issues equal the
    /// model's, under `read` and `read_with`. `fault` plants a bug in the model
    /// (see [`model_items`]). Returns how many blocks and regions it
    /// compared; `Err` names the first difference.
    pub(super) fn check_items(data: &[u8], fault: u8) -> Result<usize, String> {
        use exif_core::heic::metadata::{read, read_with, HeicRegion};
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
        let (_, states) = model_full(data, false);
        let mut compared = 0usize;
        for (can_join, m) in [(true, &with), (false, &plain)] {
            let want = model_items(data, &states, walker, can_join, fault);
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
            if m.exif_blocks().len() != want.blocks.len() {
                return Err(format!(
                    "{} blocks, the model has {}",
                    m.exif_blocks().len(),
                    want.blocks.len()
                ));
            }
            for (b, w) in m.exif_blocks().iter().zip(&want.blocks) {
                if (b.meta(), b.item_id(), b.tiff(), b.joined()) != (w.0, w.1, &w.2[..], w.3) {
                    return Err(format!("block of item {} differs", w.1));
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
                let ok = match (r, kind) {
                    (
                        HeicRegion::Xmp {
                            meta,
                            item_id,
                            data: bytes,
                            encoding,
                            joined,
                        },
                        1,
                    ) => {
                        (
                            *meta,
                            *item_id,
                            *bytes,
                            *joined,
                            encoding.map(|e| e.to_vec()),
                        ) == (w.0, w.1, &w.2[..], w.3, w.4.clone())
                    }
                    (
                        HeicRegion::Icc {
                            meta,
                            offset,
                            data: bytes,
                            ..
                        },
                        2,
                    ) => (*meta, *offset as u32, *bytes) == (w.0, w.1, &w.2[..]),
                    _ => false,
                };
                if !ok {
                    return Err(format!("region of meta {} item {} differs", w.0, w.1));
                }
            }
            compared += want.blocks.len() + want.xmps.len();
        }
        Ok(compared)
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
