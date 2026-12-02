// The SPEC-025 invariants of `exif_core::write::exif_block` (DEC-014, DEC-015),
// shared by the fuzz target (`fuzz/fuzz_targets/exif_block.rs`) and the
// stable-toolchain layout test (`tests/fuzz_layout.rs`) with `include!`, so the
// two cannot drift. This file is not a crate root; it is text included at module
// level, and it defines one module, `exif_block_invariants`.
//
// The harness is INDEPENDENT of `src/write/block.rs`: it has its own placer
// (the TIFF header, zeros up to `base`, the block, then IFD0 holding 0x8769 and
// 0x8825 as `base + position`) and its own comparison, and it reads the placed
// bytes back with the crate's WALK (`Container`), not with anything of the
// builder's. What it calls in the library, exactly: `exif_block`,
// `BlockOptions`, `ExifBlock` and its accessors, `Omission` and its accessors,
// the error type, and `Container` / `IfdKind` for the two reads (the source and
// the placed file). A test in `tests/fuzz_layout.rs` asserts that no line of
// code here names the builder's module or its internals.
//
// What it does NOT do: predict the omission REASONS. The omission table is a
// decision (DEC-014's amendment), checked by `tests/exif_block.rs` against
// three hand-typed mirrors; here an omission only has to name an entry that
// exists in the source's selected IFD.
//
// Input layout: bytes 0 and 1 are the base (`u16`, little-endian; bit 0 chooses
// the OTHER byte order than the source's, SPEC-041, and the base is then made
// even); byte 2 chooses the strip policy (SPEC-027: `b % 8`, 0 none, 1 to 5 the
// presets in `StripPolicy::PRESETS` order, 6 `Custom` of everything but `Gps`, 7
// `Custom` of the empty set); the rest is the source. Each input is planned under a small budget
// (`SMALL_BUDGET`), and again under the default budget when the small one
// refuses, or when the small one cannot write at that base (the self-check's
// scratch image counts against the budget).
//
// Every guard is its own function over `Facts` (the library's answer,
// flattened), so a planted bug in the flattened answer turns exactly its guard
// red (see `tests/fuzz_layout.rs`).

mod exif_block_invariants {
    use std::collections::BTreeSet;

    use exif_core::audit::{categorize, Category};
    use exif_core::reader::ByteOrder;
    use exif_core::tiff::{Container, IfdKind};
    use exif_core::write::{exif_block, BlockError, BlockIfd, BlockOptions, ExifBlock, OmitReason};
    use exif_core::{StripPolicy, StripSpec};

    /// The small budget of the first run. Small enough that a few hundred
    /// entries refuse it.
    pub const SMALL_BUDGET: u32 = 2048;

    /// One omission as the harness sees it: IFD (0 Exif, 1 Interop, 2 GPS),
    /// tag, field type.
    pub type Omit = (u8, u16, u16);

    /// The library's answer for one input, flattened.
    #[derive(Clone, Debug)]
    pub struct Facts {
        pub base: u32,
        pub source: Vec<u8>,
        /// The block's byte order, as the plan reports it.
        pub be: bool,
        /// The harness's own reading of the source's header.
        pub source_be: bool,
        /// What the plan reports as the source's order.
        pub reported_source_be: bool,
        /// The order the input asked for (bit 0 of the base word).
        pub cross: bool,
        /// Omissions whose reason is `ByteOrder`.
        pub order_reasons: usize,
        /// Rebuilding the placed file in its own order: the block, or `None`
        /// when that failed; and the number of omissions it reported.
        pub rebuilt_same: Vec<u8>,
        pub rebuilt_omissions: usize,
        pub rebuilt_ok: bool,
        /// Cross order only: the placed file rebuilt into the source's order,
        /// placed, and built once more into the block's order.
        pub there_and_back: Option<Vec<u8>>,
        pub len: u32,
        pub exif_pos: Option<u32>,
        pub gps_pos: Option<u32>,
        pub omissions: Vec<Omit>,
        /// `write(base)` of the plan.
        pub block: Vec<u8>,
        /// The same, from a second `exif_block` and `write`.
        pub again: Vec<u8>,
        pub again_omissions: Vec<Omit>,
        pub again_len: u32,
        /// SPEC-027: the policy the input chose.
        pub policy: Option<StripPolicy>,
        /// The omissions whose reason is `Policy`, with their category.
        pub policy_omits: Vec<(u8, u16, u16, Category)>,
        /// The same input built with no policy, under the default budget, in
        /// the same order; `None` when that build refused.
        pub plain: Option<Plain>,
    }

    /// What the no-policy build of the same input says.
    #[derive(Clone, Debug)]
    pub struct Plain {
        pub omissions: Vec<Omit>,
        /// `(IFD code, tag, type)` of every entry its block holds, read back
        /// from the harness's own placed file at base 8.
        pub kept: Vec<(u8, u16, u16)>,
        /// Its block at the input's base, when that writes.
        pub block: Option<Vec<u8>>,
        pub len: u32,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Guard {
        /// `write(base)` has length `len()`.
        Length,
        /// Positions are even, inside the block, and absent only with no IFD.
        Positions,
        /// Two runs give equal bytes, length and omissions.
        Deterministic,
        /// The placed file parses clean, with the IFDs the source has.
        PlacesClean,
        /// The placed entries equal the source's minus the omissions.
        EntriesEqual,
        /// Every omission names an entry that exists in the source.
        OmissionsExist,
        /// The plan reports the order asked for and the source's own.
        Order,
        /// `ByteOrder` is an omission reason only when the orders differ.
        ReasonOnlyCross,
        /// The placed file rebuilds to itself, and there and back is stable.
        RoundTrip,
        /// (SPEC-027) No entry of the placed Exif, Interop or GPS IFD has a
        /// category in the policy's set (the AC2 lookup).
        PolicyEntries,
        /// (SPEC-027) The placed file has no GPS IFD under a set holding `Gps`.
        PolicyGps,
        /// (SPEC-027) With a policy the plan was made exactly when the no-policy
        /// plan was; its non-`Policy` omissions are the no-policy ones, and its
        /// `Policy` omissions are the no-policy block's entries in the set.
        PolicyPlain,
        /// (SPEC-027) The empty set gives the no-policy block and omissions.
        PolicyEmptySet,
        /// (SPEC-027) Every `Policy` omission's category is in the set and is
        /// the lookup's for its tag.
        PolicyCategory,
    }

    pub const GUARDS: [Guard; 14] = [
        Guard::Length,
        Guard::Positions,
        Guard::Deterministic,
        Guard::PlacesClean,
        Guard::EntriesEqual,
        Guard::OmissionsExist,
        Guard::Order,
        Guard::ReasonOnlyCross,
        Guard::RoundTrip,
        Guard::PolicyEntries,
        Guard::PolicyGps,
        Guard::PolicyPlain,
        Guard::PolicyEmptySet,
        Guard::PolicyCategory,
    ];

    /// The policy byte's meaning (`b % 8`).
    pub fn policy_of(b: u8) -> Option<StripPolicy> {
        match b % 8 {
            0 => None,
            n @ 1..=5 => StripPolicy::PRESETS
                .get(usize::from(n.saturating_sub(1)))
                .copied(),
            6 => Some(StripPolicy::Custom(StripSpec::all().exclude(Category::Gps))),
            _ => Some(StripPolicy::Custom(StripSpec::none())),
        }
    }

    /// `(base, cross, policy, source)` of an input, or `None` when it is under
    /// three bytes.
    pub fn decode(data: &[u8]) -> Option<(u32, bool, Option<StripPolicy>, &[u8])> {
        let (head, rest) = data.split_first_chunk::<3>()?;
        let word = u16::from_le_bytes([head[0], head[1]]);
        Some((
            u32::from(word & !1),
            word & 1 == 1,
            policy_of(head[2]),
            rest,
        ))
    }

    /// The source's byte order from its header, by the harness's own reading.
    fn header_order(source: &[u8]) -> Option<bool> {
        match source.get(..2)? {
            b"MM" => Some(true),
            b"II" => Some(false),
            _ => None,
        }
    }

    fn order_of(be: bool) -> ByteOrder {
        if be {
            ByteOrder::Big
        } else {
            ByteOrder::Little
        }
    }

    fn ifd_code(i: BlockIfd) -> u8 {
        match i {
            BlockIfd::Exif => 0,
            BlockIfd::Interop => 1,
            _ => 2,
        }
    }

    fn omit_list(plan: &ExifBlock<'_>) -> Vec<Omit> {
        plan.omissions()
            .iter()
            .map(|o| (ifd_code(o.ifd()), o.tag(), o.field_type()))
            .collect()
    }

    /// A refusal is typed: one of the three classes `exif_block` has.
    fn assert_typed_refusal(e: &BlockError) {
        match e {
            BlockError::Source(_)
            | BlockError::Unbuildable { .. }
            | BlockError::OverBudget { .. } => {}
            other => panic!("exif_block refused with an unexpected class: {other:?}"),
        }
    }

    /// The options of an input: the order asked for (when the header can be
    /// read) and the policy (SPEC-027).
    fn options(order: Option<bool>, policy: Option<StripPolicy>) -> BlockOptions {
        let mut o = BlockOptions::new();
        if let Some(be) = order {
            o = o.with_byte_order(order_of(be));
        }
        if let Some(p) = policy {
            o = o.with_policy(p);
        }
        o
    }

    /// Plan under the small budget, then the default when the small refuses.
    fn plan_for(
        source: &[u8],
        order: Option<bool>,
        policy: Option<StripPolicy>,
    ) -> Result<ExifBlock<'_>, BlockError> {
        let small = options(order, policy).with_max_len(SMALL_BUDGET);
        match exif_block(source, &small) {
            Err(BlockError::OverBudget { .. }) => exif_block(source, &options(order, policy)),
            other => other,
        }
    }

    /// `(block, be, exif_pos, gps_pos, omissions)` of `source` built at `base`
    /// in `order`, under the small budget and then the default.
    type Built = (Vec<u8>, bool, Option<u32>, Option<u32>, usize);

    fn build_at(source: &[u8], base: u32, order: Option<bool>) -> Option<Built> {
        let plan = plan_for(source, order, None).ok()?;
        let block = match plan.write(base) {
            Ok(b) => b,
            Err(_) => {
                let big = exif_block(source, &options(order, None)).ok()?;
                return Some((
                    big.write(base).ok()?,
                    big.byte_order() == ByteOrder::Big,
                    big.exif_position(),
                    big.gps_position(),
                    big.omissions().len(),
                ));
            }
        };
        Some((
            block,
            plan.byte_order() == ByteOrder::Big,
            plan.exif_position(),
            plan.gps_position(),
            plan.omissions().len(),
        ))
    }

    /// The facts for one input, or `None` when the library refused it (typed)
    /// or the input is too short. Panics on an untyped refusal, a refusal
    /// where the library has no right to one, or a failed self-check.
    pub fn facts(data: &[u8]) -> Option<Facts> {
        let (base, cross, policy, source) = decode(data)?;
        let header_be = header_order(source);
        // The order asked for: the other one, when bit 0 is set and the header
        // can be read (an unreadable one is refused by the library anyway).
        let asked = header_be.map(|be| be != cross);
        let plan = match plan_for(source, asked, policy) {
            Ok(p) => p,
            Err(e) => {
                assert_typed_refusal(&e);
                // A policy never changes whether a source builds (SPEC-027).
                if policy.is_some() {
                    let plain_refused = exif_block(source, &options(asked, None)).is_err();
                    assert!(
                        refusal_matches(true, plain_refused),
                        "the policy build refused ({e:?}) where the no-policy build did not"
                    );
                }
                return None;
            }
        };
        // The default budget is the roomy one: a refusal under the small budget
        // must not be a refusal under it.
        let (plan, block) = match plan.write(base) {
            Ok(b) => (plan, b),
            Err(BlockError::OverBudget { .. }) => {
                let big = exif_block(source, &options(asked, policy))
                    .expect("a plan the small budget made is a plan under the default");
                match big.write(base) {
                    Ok(b) => (big, b),
                    // The scratch image alone is over 16 MiB: not at 64 KiB.
                    Err(e) => panic!("write({base}) under the default budget: {e:?}"),
                }
            }
            // An odd base cannot happen here; a base inside the TIFF header is
            // refused for a non-empty block (DEC-015, SPEC-025 AC2).
            Err(BlockError::BadBase { base: b }) if b < 8 && !plan.is_empty() => return None,
            Err(e) => panic!("write({base}) failed on a plan that was made: {e:?}"),
        };
        let again_plan = plan_for(source, asked, policy).expect("the same input plans twice");
        let again = again_plan
            .write(base)
            .or_else(|_| {
                exif_block(source, &options(asked, policy))
                    .expect("plans under the default")
                    .write(base)
            })
            .expect("the same input writes twice");
        let be = plan.byte_order() == ByteOrder::Big;
        let order_reasons = plan
            .omissions()
            .iter()
            .filter(|o| o.reason() == OmitReason::ByteOrder)
            .count();
        // The round trips of SPEC-041 AC8, on the harness's own placed file.
        let placed = place_parts(be, base, &block, plan.exif_position(), plan.gps_position());
        let same = build_at(&placed, base, None);
        let (rebuilt_ok, rebuilt_same, rebuilt_omissions) = match same {
            Some((b, _, _, _, n)) => (true, b, n),
            None => (false, Vec::new(), 0),
        };
        let there_and_back = match (header_be, be) {
            (Some(src_be), be) if src_be != be => {
                build_at(&placed, base, Some(src_be)).and_then(|(b, _, e, g, n)| {
                    let back = place_parts(src_be, base, &b, e, g);
                    let (again_block, ..) = build_at(&back, base, Some(be))?;
                    // Converting back must not leave anything out either.
                    (n == 0).then_some(again_block)
                })
            }
            _ => None,
        };
        let plain = exif_block(source, &options(asked, None))
            .ok()
            .map(|pp| plain_of(&pp, base));
        let policy_omits = plan
            .omissions()
            .iter()
            .filter_map(|o| match o.reason() {
                OmitReason::Policy { category } => {
                    Some((ifd_code(o.ifd()), o.tag(), o.field_type(), category))
                }
                _ => None,
            })
            .collect();
        Some(Facts {
            base,
            source: source.to_vec(),
            be,
            source_be: header_be.unwrap_or(false),
            reported_source_be: plan.source_byte_order() == ByteOrder::Big,
            cross,
            order_reasons,
            rebuilt_same,
            rebuilt_omissions,
            rebuilt_ok,
            there_and_back,
            len: plan.len(),
            exif_pos: plan.exif_position(),
            gps_pos: plan.gps_position(),
            omissions: omit_list(&plan),
            block,
            again,
            again_omissions: omit_list(&again_plan),
            again_len: again_plan.len(),
            policy,
            policy_omits,
            plain,
        })
    }

    /// Whether a policy build and the no-policy build of the same input both
    /// refused or both built.
    pub fn refusal_matches(policy_refused: bool, plain_refused: bool) -> bool {
        policy_refused == plain_refused
    }

    /// The no-policy build's facts, for the policy guards.
    fn plain_of(pp: &ExifBlock<'_>, base: u32) -> Plain {
        let be = pp.byte_order() == ByteOrder::Big;
        let at8 = pp
            .write(8)
            .expect("a no-policy plan that was made writes at base 8");
        let placed = place_parts(be, 8, &at8, pp.exif_position(), pp.gps_position());
        let mut kept = Vec::new();
        if let Ok(c) = Container::parse(&placed) {
            let (e, i, g) = selected(&c);
            for (code, idx) in [(0u8, e), (1, i), (2, g)] {
                kept.extend(
                    rows(&c, idx.unwrap_or(usize::MAX), code, be)
                        .into_iter()
                        .map(|r| (code, r.0, r.1)),
                );
            }
        }
        Plain {
            omissions: omit_list(pp),
            kept,
            block: pp.write(base).ok(),
            len: pp.len(),
        }
    }

    // ── the harness's own placer ────────────────────────────────────────────

    /// The placed file: header, zeros to `base`, the block, IFD0 after it with
    /// the pointers as `base + position` (LONG, count 1, ascending tag order),
    /// next-word 0. An empty block places nothing and IFD0 is at 8.
    pub fn place(f: &Facts) -> Vec<u8> {
        place_parts(f.be, f.base, &f.block, f.exif_pos, f.gps_pos)
    }

    fn place_parts(
        be: bool,
        base: u32,
        block: &[u8],
        exif_pos: Option<u32>,
        gps_pos: Option<u32>,
    ) -> Vec<u8> {
        let w16 = |v: u16| {
            if be {
                v.to_be_bytes()
            } else {
                v.to_le_bytes()
            }
        };
        let w32 = |v: u32| {
            if be {
                v.to_be_bytes()
            } else {
                v.to_le_bytes()
            }
        };
        let mut out = Vec::new();
        out.extend_from_slice(if be { b"MM\0\x2A" } else { b"II\x2A\0" });
        let ifd0_at = if block.is_empty() {
            8
        } else {
            base.saturating_add(u32::try_from(block.len()).unwrap_or(0))
        };
        out.extend_from_slice(&w32(ifd0_at));
        if !block.is_empty() {
            out.resize(usize::try_from(base).unwrap_or(0), 0);
            out.extend_from_slice(block);
        }
        let mut ptrs = Vec::new();
        if let Some(p) = exif_pos {
            ptrs.push((0x8769u16, base.saturating_add(p)));
        }
        if let Some(p) = gps_pos {
            ptrs.push((0x8825u16, base.saturating_add(p)));
        }
        out.extend_from_slice(&w16(u16::try_from(ptrs.len()).unwrap_or(0)));
        for (tag, value) in ptrs {
            out.extend_from_slice(&w16(tag));
            out.extend_from_slice(&w16(4));
            out.extend_from_slice(&w32(1));
            out.extend_from_slice(&w32(value));
        }
        out.extend_from_slice(&w32(0));
        out
    }

    // ── reading the IFDs back ───────────────────────────────────────────────

    /// `(tag, type, count, value as numbers)` of every entry of IFD `idx`.
    type Row = (u16, u16, u32, Vec<u64>);

    /// One unit read as a number in the given order.
    fn read_unit(be: bool, unit: &[u8]) -> u64 {
        let fold = |acc: u64, b: &u8| acc.wrapping_shl(8) | u64::from(*b);
        if be {
            unit.iter().fold(0, fold)
        } else {
            unit.iter().rev().fold(0, fold)
        }
    }

    /// `bytes` as numbers: whole `width`-byte units in the given order, then a
    /// trailing partial unit byte by byte.
    fn units(be: bool, bytes: &[u8], width: usize) -> Vec<u64> {
        let mut out: Vec<u64> = bytes
            .chunks_exact(width)
            .map(|u| read_unit(be, u))
            .collect();
        out.extend(
            bytes
                .chunks_exact(width)
                .remainder()
                .iter()
                .map(|b| u64::from(*b)),
        );
        out
    }

    /// The swap unit of a declared type (a RATIONAL swaps each 4-byte half).
    fn unit_width(ty: u16) -> usize {
        match ty {
            3 | 8 => 2,
            4 | 5 | 9 | 10 | 11 => 4,
            12 => 8,
            _ => 1,
        }
    }

    /// A value as numbers read in its own order, with the harness's own copy of
    /// DEC-014's items 4 and 5: a CFAPattern's two header words and a UNICODE
    /// text's 16-bit units are numbers, not bytes. A value that holds the same
    /// numbers in its own order is the same value.
    fn decoded(code: u8, tag: u16, ty: u16, bytes: &[u8], be: bool) -> Vec<u64> {
        let exif_like = code < 2;
        if exif_like && tag == 0xA302 && ty == 7 {
            if let Some((head, rest)) = bytes.split_at_checked(4) {
                let mut v = units(be, head, 2);
                v.extend(rest.iter().map(|b| u64::from(*b)));
                return v;
            }
        }
        let text_place = if exif_like {
            tag == 0x9286 && matches!(ty, 1 | 2 | 6 | 7)
        } else {
            matches!(tag, 0x001B | 0x001C) && matches!(ty, 2 | 7)
        };
        if text_place && bytes.get(..7) == Some(b"UNICODE".as_slice()) {
            if let (Some(0x00 | 0x20), Some((code_bytes, text))) =
                (bytes.get(7), bytes.split_at_checked(8))
            {
                let mut v: Vec<u64> = code_bytes.iter().map(|b| u64::from(*b)).collect();
                v.extend(units(be, text, 2));
                return v;
            }
        }
        units(be, bytes, unit_width(ty))
    }

    fn by_parent(c: &Container<'_>, kind: IfdKind, parent: usize) -> Option<usize> {
        c.ifds()
            .iter()
            .position(|i| i.kind() == kind && i.parent() == Some(parent))
    }

    fn rows(c: &Container<'_>, idx: usize, code: u8, be: bool) -> Vec<Row> {
        c.ifds()
            .get(idx)
            .map(|i| {
                i.entries()
                    .iter()
                    .map(|e| {
                        let payload = c.payload(e).unwrap_or_default();
                        let value = decoded(code, e.tag(), e.field_type(), payload, be);
                        (e.tag(), e.field_type(), e.count(), value)
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The three IFDs the block holds, selected by parent (the walk visits
    /// SubIFDs before IFD0's Exif pointer, so the first Exif IFD can be a
    /// SubIFD's): `(Exif, Interop, GPS)` indices.
    fn selected(c: &Container<'_>) -> (Option<usize>, Option<usize>, Option<usize>) {
        let exif = by_parent(c, IfdKind::Exif, 0);
        let interop = exif.and_then(|e| by_parent(c, IfdKind::Interop, e));
        let gps = by_parent(c, IfdKind::Gps, 0);
        (exif, interop, gps)
    }

    fn omitted_in(f: &Facts, code: u8) -> BTreeSet<u16> {
        f.omissions
            .iter()
            .filter(|o| o.0 == code)
            .map(|o| o.1)
            .collect()
    }

    // ── the guards ──────────────────────────────────────────────────────────

    fn length_holds(f: &Facts) -> bool {
        usize::try_from(f.len).ok() == Some(f.block.len())
    }

    fn positions_hold(f: &Facts) -> bool {
        let ok = |p: Option<u32>| p.is_none_or(|p| p.is_multiple_of(2) && p < f.len);
        ok(f.exif_pos)
            && ok(f.gps_pos)
            && f.len.is_multiple_of(2)
            && (f.len != 0 || (f.exif_pos.is_none() && f.gps_pos.is_none()))
    }

    fn deterministic_holds(f: &Facts) -> bool {
        f.block == f.again && f.omissions == f.again_omissions && f.len == f.again_len
    }

    fn placed_clean_holds(f: &Facts) -> bool {
        let placed = place(f);
        let (Ok(c), Ok(s)) = (Container::parse(&placed), Container::parse(&f.source)) else {
            return false;
        };
        if !c.is_clean() {
            return false;
        }
        let (se, si, sg) = selected(&s);
        let (pe, pi, pg) = selected(&c);
        // An IFD is in the block when the source has it, whatever its entries;
        // except the GPS IFD under a set holding `Gps` (SPEC-027): the placed
        // file has no GPS IFD exactly when the source has none or the set holds
        // `Gps`.
        let gps_gone = f.policy.is_some_and(|p| p.spec().contains(Category::Gps));
        let present = se.is_some() == pe.is_some()
            && si.is_some() == pi.is_some()
            && pg.is_none() == (sg.is_none() || gps_gone);
        let want =
            1 + usize::from(pe.is_some()) + usize::from(pi.is_some()) + usize::from(pg.is_some());
        present && c.ifds().len() == want
    }

    fn entries_equal_holds(f: &Facts) -> bool {
        let placed = place(f);
        let (Ok(c), Ok(s)) = (Container::parse(&placed), Container::parse(&f.source)) else {
            return false;
        };
        let (se, si, sg) = selected(&s);
        let (pe, pi, pg) = selected(&c);
        for (code, src, plc) in [(0u8, se, pe), (1, si, pi), (2, sg, pg)] {
            let (Some(src), Some(plc)) = (src, plc) else {
                continue;
            };
            let omitted = omitted_in(f, code);
            let mut want: Vec<Row> = rows(&s, src, code, f.source_be)
                .into_iter()
                .filter(|r| !omitted.contains(&r.0))
                .collect();
            want.sort_by_key(|r| r.0);
            let mut got = rows(&c, plc, code, f.be);
            // The Interop pointer is rewritten: LONG, count 1, to the placed
            // Interop IFD.
            if code == 0 {
                // The pointer's value, read in the block's order, is the
                // placed Interop IFD's offset.
                let pointer = got
                    .iter()
                    .find(|r| r.0 == 0xA005)
                    .and_then(|r| r.3.first().copied());
                if let (Some(value), Some(pi)) = (pointer, pi) {
                    if Some(value) != c.ifds().get(pi).map(|i| u64::from(i.offset())) {
                        return false;
                    }
                }
                for r in want.iter_mut().chain(got.iter_mut()) {
                    if r.0 == 0xA005 {
                        *r = (0xA005, 4, 1, Vec::new());
                    }
                }
            }
            if got != want || c.ifds().get(plc).map(|i| i.next()) != Some(0) {
                return false;
            }
        }
        true
    }

    fn omissions_exist_holds(f: &Facts) -> bool {
        let Ok(s) = Container::parse(&f.source) else {
            return false;
        };
        let (se, si, sg) = selected(&s);
        f.omissions.iter().all(|o| {
            let idx = match o.0 {
                0 => se,
                1 => si,
                _ => sg,
            };
            idx.is_some_and(|i| {
                rows(&s, i, o.0, f.source_be)
                    .iter()
                    .any(|r| r.0 == o.1 && r.1 == o.2)
            })
        })
    }

    fn order_holds(f: &Facts) -> bool {
        f.be == (f.source_be != f.cross) && f.reported_source_be == f.source_be
    }

    fn reason_only_cross_holds(f: &Facts) -> bool {
        f.cross || f.order_reasons == 0
    }

    fn round_trip_holds(f: &Facts) -> bool {
        let same = f.rebuilt_ok && f.rebuilt_same == f.block && f.rebuilt_omissions == 0;
        let back = if f.be != f.source_be {
            f.there_and_back.as_ref() == Some(&f.block)
        } else {
            f.there_and_back.is_none()
        };
        same && back
    }

    /// The category the policy's lookup gives an entry of the IFD with code
    /// `code` (0 Exif, 1 Interop, 2 GPS): by tag id in the Exif IFD, always
    /// `Gps` in the GPS IFD, and IFD0's lookup in the Interop IFD (the strip's).
    fn lookup(code: u8, tag: u16) -> Option<Category> {
        match code {
            0 => categorize(IfdKind::Exif, tag),
            1 => categorize(IfdKind::Ifd0, tag),
            _ => categorize(IfdKind::Gps, tag),
        }
    }

    fn policy_entries_holds(f: &Facts) -> bool {
        let Some(policy) = f.policy else {
            return true;
        };
        let set = policy.spec();
        let placed = place(f);
        let Ok(c) = Container::parse(&placed) else {
            return false;
        };
        let (e, i, g) = selected(&c);
        [(0u8, e), (1, i), (2, g)].into_iter().all(|(code, idx)| {
            rows(&c, idx.unwrap_or(usize::MAX), code, f.be)
                .iter()
                .all(|r| !lookup(code, r.0).is_some_and(|cat| set.contains(cat)))
        })
    }

    fn policy_gps_holds(f: &Facts) -> bool {
        let Some(policy) = f.policy else {
            return true;
        };
        if !policy.spec().contains(Category::Gps) {
            return true;
        }
        let placed = place(f);
        Container::parse(&placed)
            .map(|c| selected(&c).2.is_none())
            .unwrap_or(false)
    }

    fn policy_plain_holds(f: &Facts) -> bool {
        let Some(policy) = f.policy else {
            return true;
        };
        let Some(plain) = &f.plain else {
            return false;
        };
        let set = policy.spec();
        let is_policy = |o: &Omit| f.policy_omits.iter().any(|p| (p.0, p.1, p.2) == *o);
        let rest: Vec<Omit> = f
            .omissions
            .iter()
            .filter(|o| !is_policy(o))
            .copied()
            .collect();
        let mut taken: Vec<(u8, u16, u16)> =
            f.policy_omits.iter().map(|p| (p.0, p.1, p.2)).collect();
        taken.sort_unstable();
        let mut want: Vec<(u8, u16, u16)> = plain
            .kept
            .iter()
            .filter(|k| lookup(k.0, k.1).is_some_and(|c| set.contains(c)))
            .copied()
            .collect();
        want.sort_unstable();
        rest == plain.omissions && taken == want
    }

    fn policy_empty_set_holds(f: &Facts) -> bool {
        let Some(policy) = f.policy else {
            return true;
        };
        if !policy.spec().is_empty() {
            return true;
        }
        f.plain.as_ref().is_some_and(|p| {
            p.block.as_ref() == Some(&f.block) && p.omissions == f.omissions && p.len == f.len
        })
    }

    fn policy_category_holds(f: &Facts) -> bool {
        let set = f.policy.map(StripPolicy::spec);
        f.policy_omits.iter().all(|(code, tag, _, cat)| {
            set.is_some_and(|s| s.contains(*cat)) && lookup(*code, *tag) == Some(*cat)
        })
    }

    /// The guards SPEC-027 added: they do nothing with no policy.
    pub const POLICY_GUARDS: [Guard; 5] = [
        Guard::PolicyEntries,
        Guard::PolicyGps,
        Guard::PolicyPlain,
        Guard::PolicyEmptySet,
        Guard::PolicyCategory,
    ];

    pub fn holds(g: Guard, f: &Facts) -> bool {
        match g {
            Guard::Length => length_holds(f),
            Guard::Positions => positions_hold(f),
            Guard::Deterministic => deterministic_holds(f),
            Guard::PlacesClean => placed_clean_holds(f),
            Guard::EntriesEqual => entries_equal_holds(f),
            Guard::OmissionsExist => omissions_exist_holds(f),
            Guard::Order => order_holds(f),
            Guard::ReasonOnlyCross => reason_only_cross_holds(f),
            Guard::RoundTrip => round_trip_holds(f),
            Guard::PolicyEntries => policy_entries_holds(f),
            Guard::PolicyGps => policy_gps_holds(f),
            Guard::PolicyPlain => policy_plain_holds(f),
            Guard::PolicyEmptySet => policy_empty_set_holds(f),
            Guard::PolicyCategory => policy_category_holds(f),
        }
    }

    /// The guards that fail on `f`.
    pub fn failures(f: &Facts) -> Vec<Guard> {
        GUARDS.iter().copied().filter(|g| !holds(*g, f)).collect()
    }

    /// The fuzz target's body and the layout test's entry point.
    pub fn check(data: &[u8]) {
        let Some(f) = facts(data) else {
            return;
        };
        let failed = failures(&f);
        assert!(
            failed.is_empty(),
            "exif_block invariants failed: {failed:?} (base {})",
            f.base
        );
    }
}
