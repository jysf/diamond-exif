// The SPEC-012 invariants of `audit`, shared by the fuzz target
// (`fuzz/fuzz_targets/audit.rs`) and the stable-toolchain layout test
// (`tests/fuzz_layout.rs`) with `include!`, so the two cannot drift. This file
// is not a crate root; it is text included at module level, and it defines one
// module, `audit_invariants`, whose `check` is the harness body. `cargo fmt`
// does not follow `include!`, so this file is formatted by hand.
//
// The audit is re-derived here, independently of `exif_core::audit` (a second,
// deliberately naive implementation: it writes the magics, the DEC-008 table,
// the severities and the thumbnail rule again and never calls `sniff` or
// `categorize`; it uses only the readers, `Container::parse` and `jpeg::read`,
// which the audit sits on). The library's answer is flattened to `Facts` (plain
// data, categories and kinds as their `Debug` names) and compared with the
// re-derived `Facts` by a list of named GUARDS. Every rule that is an iff is
// checked in BOTH directions: an expected item that is missing and an item that
// was not expected both fail, so a constant-true or constant-false
// implementation fails one of them.
//
// Each guard is a pure function of `(data, got, want)` and runs ALONE through
// `run_guard`, so the plants in `tests/fuzz_layout.rs` can show that every guard
// goes red on its own bug even when other guards overlap with it (the lesson of
// HANDOFF-009).

#[allow(dead_code)]
mod audit_invariants {
    use exif_core::audit::{audit, ContainerKind, FileAudit, ItemKind, Sniffed};
    use exif_core::heic::metadata::{self as heic_meta, HeicRegion, HeicSource};
    use exif_core::heic::Heic;
    use exif_core::jpeg::{self, Region, SegmentKind};
    use exif_core::png::{self, PngRegion};
    use exif_core::tiff::Container;
    use exif_core::webp::{self, WebpRegion};
    use std::collections::HashMap;

    /// The documented cap on items and, separately, on findings.
    pub const CAP: usize = 65_536;

    thread_local! {
        /// Work units the guards have done on this thread: one per element
        /// they touch and one per input byte they re-read (SPEC-013 F5). The
        /// linearity test in `tests/fuzz_layout.rs` counts them instead of
        /// timing: a guard that rescans the findings per item, or re-parses
        /// the input per finding, is quadratic in a count, on any host.
        static STEPS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    }

    fn tick(n: usize) {
        STEPS.with(|s| s.set(s.get().saturating_add(n as u64)));
    }

    /// The work counter, see [`STEPS`].
    pub fn steps() -> u64 {
        STEPS.with(std::cell::Cell::get)
    }

    pub fn reset_steps() {
        STEPS.with(|s| s.set(0));
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum What {
        Tag {
            ifd: String,
            ifd_index: usize,
            tag: u16,
            field_type: u16,
            count: u32,
        },
        Region {
            kind: String,
            segment: usize,
            len: usize,
        },
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct ItemF {
        pub block: Option<usize>,
        pub segment: Option<usize>,
        pub after_scan: bool,
        pub what: What,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct ThumbF {
        pub range: Option<(u32, u32)>,
        pub ffd8: bool,
    }

    /// What an embedded image holds (DEC-012 section 3), flattened: `holds` is
    /// the category names in DEC-008/DEC-012 table order.
    #[derive(Clone, Debug, PartialEq)]
    pub struct EmbF {
        pub offset: usize,
        pub length: usize,
        pub ffd8: bool,
        pub holds: Vec<String>,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct FindingF {
        pub category: String,
        pub item: Option<usize>,
        pub at: ItemF,
        pub thumb: Option<ThumbF>,
        pub embedded: Option<EmbF>,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct HealthF {
        pub clean: bool,
        pub jpeg_issues: usize,
        pub exif_issues: usize,
        pub failed_blocks: usize,
        pub truncated: bool,
    }

    /// Everything the audit says, as plain data.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Facts {
        pub kind: String,
        pub items: Vec<ItemF>,
        pub findings: Vec<FindingF>,
        pub health: HealthF,
        pub max: Option<String>,
    }

    /// The PNG bytes after `IEND`, as the harness frames them (SPEC-046).
    /// Model-only: the library keeps its own record crate-private, so it is
    /// not part of [`Facts`] (which are compared with the library's) and
    /// travels beside them, into [`h_want`]. Each chunk: its type, and the
    /// `(region kind, category)` of the region the reader located in it.
    #[derive(Clone, Debug, Default)]
    pub struct TrailerF {
        pub fully_framed: bool,
        pub chunks: Vec<TrailerChunkF>,
    }

    /// A framed chunk's type bytes and its located `(kind, category)`.
    pub type TrailerChunkF = ([u8; 4], Option<(String, String)>);

    fn item_f(i: &exif_core::audit::Item<'_>) -> ItemF {
        let o = i.origin();
        let what = match i.kind() {
            ItemKind::Tag {
                ifd,
                ifd_index,
                tag,
                field_type,
                count,
            } => What::Tag {
                ifd: format!("{ifd:?}"),
                ifd_index,
                tag,
                field_type,
                count,
            },
            ItemKind::Region { kind, segment, len } => What::Region {
                kind: format!("{kind:?}"),
                segment,
                len,
            },
        };
        ItemF {
            block: o.block,
            segment: o.segment,
            after_scan: o.after_scan,
            what,
        }
    }

    /// The library's answer, flattened.
    pub fn facts(a: &FileAudit<'_>) -> Facts {
        let h = a.health();
        Facts {
            kind: format!("{:?}", a.kind()),
            items: a.items().iter().map(item_f).collect(),
            findings: a
                .findings()
                .iter()
                .map(|f| FindingF {
                    category: format!("{:?}", f.category),
                    item: f.item,
                    at: item_f(&f.at),
                    thumb: f.thumbnail.map(|t| ThumbF {
                        range: t.range,
                        ffd8: t.starts_with_ffd8,
                    }),
                    embedded: f.embedded.map(|e| EmbF {
                        offset: e.offset,
                        length: e.length,
                        ffd8: e.starts_with_ffd8,
                        holds: e.holds.categories().map(|c| format!("{c:?}")).collect(),
                    }),
                })
                .collect(),
            health: HealthF {
                clean: h.clean,
                jpeg_issues: h.jpeg_issues,
                exif_issues: h.exif_issues,
                failed_blocks: h.failed_blocks,
                truncated: h.inventory_truncated,
            },
            max: a.max_severity().map(|s| format!("{s:?}")),
        }
    }

    // ── the independent re-derivation ───────────────────────────────────────

    /// The container's name from the first bytes, written out again.
    fn magic(d: &[u8]) -> &'static str {
        let head = &d[..d.len().min(12)];
        if head.is_empty() {
            "Empty"
        } else if head.starts_with(&[0xFF, 0xD8]) {
            "Jpeg"
        } else if head.starts_with(b"II*\0") || head.starts_with(b"MM\0*") {
            "Tiff"
        } else if head.starts_with(b"II+\0") || head.starts_with(b"MM\0+") {
            "BigTiff"
        } else if head.starts_with(b"\x89PNG\r\n\x1a\n") {
            "Png"
        } else if head.len() == 12 && &head[..4] == b"RIFF" && &head[8..] == b"WEBP" {
            "Webp"
        } else if head.len() >= 8 && &head[4..8] == b"ftyp" {
            "Heic"
        } else if head.starts_with(b"GIF87a") || head.starts_with(b"GIF89a") {
            "Gif"
        } else {
            "Unknown"
        }
    }

    pub fn kind_label(d: &[u8]) -> String {
        match magic(d) {
            m @ ("Jpeg" | "Tiff" | "Png" | "Webp" | "Heic") => m.to_string(),
            m => format!("Unsupported({m})"),
        }
    }

    /// DEC-008, typed again: the category of a tag id outside GPS and Interop
    /// IFDs, where the id decides.
    pub fn by_id(tag: u16) -> Option<&'static str> {
        let table: [(u16, &str); 44] = [
            (0x010E, "FreeText"),
            (0x010F, "CameraModel"),
            (0x0110, "CameraModel"),
            (0x0131, "Software"),
            (0x0132, "Timestamps"),
            (0x013B, "Authorship"),
            (0x8298, "Rights"),
            (0x9003, "Timestamps"),
            (0x9004, "Timestamps"),
            (0x9010, "Timestamps"),
            (0x9011, "Timestamps"),
            (0x9012, "Timestamps"),
            (0x9290, "Timestamps"),
            (0x9291, "Timestamps"),
            (0x9292, "Timestamps"),
            (0x9286, "FreeText"),
            (0x927C, "MakerNote"),
            (0xA420, "DeviceId"),
            (0xA430, "Authorship"),
            (0xA431, "DeviceId"),
            (0xA435, "DeviceId"),
            (0xA433, "CameraModel"),
            (0xA434, "CameraModel"),
            (0xC62F, "DeviceId"),
            (0xC614, "CameraModel"),
            (0xC615, "CameraModel"),
            (0xC68B, "FreeText"),
            (0xC634, "MakerNote"),
            (0x9C9B, "FreeText"),
            (0x9C9C, "FreeText"),
            (0x9C9E, "FreeText"),
            (0x9C9F, "FreeText"),
            (0x9C9D, "Authorship"),
            (0xA436, "FreeText"),
            (0xA437, "Authorship"),
            (0xA438, "Authorship"),
            (0xA439, "Software"),
            (0xA43A, "Software"),
            (0xA43B, "Software"),
            (0xA43C, "Software"),
            (0x02BC, "Xmp"),
            (0x83BB, "Iptc"),
            (0x8649, "Iptc"),
            (0x8773, "Icc"),
        ];
        table.iter().find(|r| r.0 == tag).map(|r| r.1)
    }

    pub fn severity_of(category: &str) -> &'static str {
        match category {
            "Gps" | "DeviceId" => "High",
            "Authorship" | "Rights" | "FreeText" | "Thumbnail" | "MakerNote" | "Xmp" | "Iptc"
            | "Jumbf" | "EmbeddedImage" | "OtherSegment" => "Medium",
            _ => "Low",
        }
    }

    pub fn rank(severity: &str) -> u8 {
        match severity {
            "High" => 2,
            "Medium" => 1,
            _ => 0,
        }
    }

    /// Accumulates the expected audit under the caps.
    struct Acc {
        items: Vec<ItemF>,
        findings: Vec<FindingF>,
        truncated: bool,
        max: Option<&'static str>,
    }

    impl Acc {
        fn push(&mut self, at: ItemF, category: Option<&'static str>, thumb: Option<ThumbF>) {
            self.push_emb(at, category, thumb, None);
        }

        fn push_emb(
            &mut self,
            at: ItemF,
            category: Option<&'static str>,
            thumb: Option<ThumbF>,
            embedded: Option<EmbF>,
        ) {
            let index = if self.items.len() < CAP {
                self.items.push(at.clone());
                Some(self.items.len() - 1)
            } else {
                self.truncated = true;
                None
            };
            let Some(category) = category else { return };
            let sev = severity_of(category);
            if self.max.is_none_or(|m| rank(m) < rank(sev)) {
                self.max = Some(sev);
            }
            if self.findings.len() < CAP {
                let thumb = if category == "Thumbnail" { thumb } else { None };
                let embedded = if category == "EmbeddedImage" {
                    embedded
                } else {
                    None
                };
                self.findings.push(FindingF {
                    category: category.to_string(),
                    item: index,
                    at,
                    thumb,
                    embedded,
                });
            } else {
                self.truncated = true;
            }
        }
    }

    /// The thumbnail range of an IFD1, read byte by byte.
    fn thumb_of(c: &Container<'_>, ifd: &exif_core::tiff::Ifd, blob: &[u8]) -> ThumbF {
        let none = ThumbF {
            range: None,
            ffd8: false,
        };
        let le = blob.starts_with(b"II");
        let get = |tag: u16| -> Option<u32> {
            let e = ifd.entries().iter().find(|e| e.tag() == tag)?;
            if e.count() != 1 || !(e.field_type() == 3 || e.field_type() == 4) {
                return None;
            }
            let p = c.payload(e).ok()?;
            if e.field_type() == 3 {
                let b: [u8; 2] = p.get(..2)?.try_into().ok()?;
                Some(u32::from(if le {
                    u16::from_le_bytes(b)
                } else {
                    u16::from_be_bytes(b)
                }))
            } else {
                let b: [u8; 4] = p.get(..4)?.try_into().ok()?;
                Some(if le {
                    u32::from_le_bytes(b)
                } else {
                    u32::from_be_bytes(b)
                })
            }
        };
        let (Some(o), Some(l)) = (get(0x0201), get(0x0202)) else {
            return none;
        };
        let end = u64::from(o) + u64::from(l);
        if end > blob.len() as u64 {
            return none;
        }
        ThumbF {
            range: Some((o, l)),
            ffd8: blob[o as usize..end as usize].starts_with(&[0xFF, 0xD8]),
        }
    }

    fn walk_container(
        acc: &mut Acc,
        c: &Container<'_>,
        blob: &[u8],
        block: Option<usize>,
        segment: Option<usize>,
        after_scan: bool,
    ) {
        for (ifd_index, ifd) in c.ifds().iter().enumerate() {
            let kind = format!("{:?}", ifd.kind());
            let has_0201 = ifd.entries().iter().any(|e| e.tag() == 0x0201);
            let thumb = (kind == "Ifd1").then(|| thumb_of(c, ifd, blob));
            for e in ifd.entries() {
                let tag = e.tag();
                let category: Option<&'static str> = if kind == "Gps" {
                    Some("Gps")
                } else if kind == "Interop" {
                    None
                } else if kind == "Ifd1"
                    && (tag == 0x0201 || (tag == 0x0111 && !has_0201 && block.is_some()))
                {
                    Some("Thumbnail")
                } else {
                    by_id(tag)
                };
                let at = ItemF {
                    block,
                    segment,
                    after_scan,
                    what: What::Tag {
                        ifd: kind.clone(),
                        ifd_index,
                        tag,
                        field_type: e.field_type(),
                        count: e.count(),
                    },
                };
                let t = if category == Some("Thumbnail") {
                    if tag == 0x0201 {
                        thumb.clone()
                    } else {
                        Some(ThumbF {
                            range: None,
                            ffd8: false,
                        })
                    }
                } else {
                    None
                };
                acc.push(at, category, t);
            }
        }
    }

    /// Every category by `Debug` name, in table order, typed again.
    const ORDER_16: [&str; 16] = [
        "Gps",
        "DeviceId",
        "Authorship",
        "FreeText",
        "Thumbnail",
        "MakerNote",
        "Xmp",
        "Iptc",
        "Jumbf",
        "Timestamps",
        "CameraModel",
        "Software",
        "Icc",
        "EmbeddedImage",
        "OtherSegment",
        "Rights",
    ];

    /// DEC-012 section 3, re-derived: the categories of the ordinary audit of an
    /// embedded image's bytes with embedded-image location OFF. The public
    /// audit locates embedded images, so the difference is applied by hand: an
    /// inner file with an APP2 `MPF\0` segment has that segment as an unrecognised
    /// APPn (an `OtherSegment`), and its own `EmbeddedImage` findings are not
    /// there. Everything else is identical with location on and off.
    fn inner_holds(bytes: &[u8]) -> Vec<String> {
        let inner = rederive(bytes);
        let has_mpf = jpeg::Jpeg::parse(bytes).is_ok_and(|j| {
            j.segments()
                .iter()
                .any(|s| s.marker() == 0xE2 && s.payload().starts_with(b"MPF\0"))
        });
        ORDER_16
            .iter()
            .filter(|name| {
                tick(1);
                if **name == "EmbeddedImage" {
                    return false;
                }
                if **name == "OtherSegment" && has_mpf {
                    return true;
                }
                inner.findings.iter().any(|f| f.category == **name)
            })
            .map(|n| n.to_string())
            .collect()
    }

    /// A region the expected audit lists after the Exif blocks: where it starts
    /// in the input (the inventory order), what it is, and its category
    /// (`None`: an item and no finding).
    struct Located {
        offset: usize,
        at: ItemF,
        category: Option<&'static str>,
    }

    /// The PNG text keyword rule, typed again from DEC-020 and MEASURED against
    /// ExifTool 13.55: the keyword is compared exactly, and again after its
    /// first letter is upper-cased. The two date keywords are spelled lower case
    /// in ExifTool's table, so the second comparison cannot reach them: only
    /// the exact spelling does (`create-date`, `modify-date`; measured).
    fn png_keyword_category(keyword: &[u8]) -> &'static str {
        if keyword == b"create-date" || keyword == b"modify-date" {
            return "Timestamps";
        }
        let mut k = keyword.to_vec();
        if let Some(first) = k.first_mut() {
            *first = first.to_ascii_uppercase();
        }
        match k.as_slice() {
            b"Author" | b"Artist" => "Authorship",
            b"Copyright" => "Rights",
            b"Creation Time" => "Timestamps",
            b"Software" => "Software",
            b"Make" | b"Model" => "CameraModel",
            b"TimeStamp" => "Timestamps",
            _ => "FreeText",
        }
    }

    /// Items for the located regions, in input-offset order (ties keep the
    /// order they were found in). A WebP region of length 0 is an item with no
    /// finding; a PNG region of length 0 keeps its finding (DEC-020 clause 3,
    /// measured: ExifTool prints a tag for each empty PNG region).
    fn push_located(acc: &mut Acc, mut located: Vec<Located>, drop_empty: bool) {
        located.sort_by_key(|l| l.offset);
        for l in located {
            let len_zero = matches!(&l.at.what, What::Region { len: 0, .. });
            let category = if len_zero && drop_empty {
                None
            } else {
                l.category
            };
            acc.push(l.at, category, None);
        }
    }

    /// The DEC-006 amendment of 2026-12-08, rule 1, typed again: a `jumb` box of
    /// a 32-bit length 8 or more that fits `b`, whose first child is a `jumd`
    /// (length 24 or more, fitting its parent) of the C2PA type UUID.
    fn model_is_c2pa(b: &[u8]) -> bool {
        const UUID: [u8; 16] = [
            0x63, 0x32, 0x70, 0x61, 0x00, 0x11, 0x00, 0x10, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38,
            0x9B, 0x71,
        ];
        if b.len() < 32 || &b[4..8] != b"jumb" || &b[12..16] != b"jumd" {
            return false;
        }
        let len = |at: usize| u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]) as usize;
        let (outer, inner) = (len(0), len(8));
        outer >= 8 && outer <= b.len() && inner >= 24 && inner <= outer - 8 && b[16..32] == UUID
    }

    /// Which JUMBF regions of a JPEG are named `c2pa`, typed again from the
    /// DEC-006 amendment of 2026-12-08, rule 2. A `Z` = 1 segment starts a run:
    /// the later segments of the same `En` with `Z` = 2, 3, ... in order and
    /// each beginning with the first segment's 8 header bytes. The run ends at
    /// the first same-`En` segment that is not the next in it; other `En`
    /// values in between are skipped. The run is joined (the first segment,
    /// then each continuation without its repeated header); if that box is a
    /// store, the whole run is `c2pa`.
    fn model_c2pa_regions(regions: &[Region<'_>]) -> Vec<bool> {
        let mut named = vec![false; regions.len()];
        for (start, r) in regions.iter().enumerate() {
            let Region::Jumbf {
                en,
                z: 1,
                data: first,
                ..
            } = r
            else {
                continue;
            };
            let mut joined = first.to_vec();
            let mut members = vec![start];
            let mut next_z = 2u32;
            for (at, later) in regions.iter().enumerate().skip(start + 1) {
                let Region::Jumbf { en: e, z, data, .. } = later else {
                    continue;
                };
                if e != en {
                    continue;
                }
                if *z != next_z || first.len() < 8 || data.len() < 8 || data[..8] != first[..8] {
                    break;
                }
                joined.extend_from_slice(&data[8..]);
                members.push(at);
                next_z += 1;
            }
            if model_is_c2pa(&joined) {
                for m in members {
                    named[m] = true;
                }
            }
        }
        named
    }

    /// The region kind and category of a located PNG region, typed again from
    /// DEC-020 and DEC-021 clause 4.
    fn png_region_class(r: &PngRegion<'_>) -> (&'static str, &'static str) {
        match r {
            PngRegion::Xmp { .. } => ("Xmp", "Xmp"),
            PngRegion::Icc { .. } => ("Icc", "Icc"),
            PngRegion::RawProfile { .. } => ("RawProfile", "OtherSegment"),
            PngRegion::Text { keyword, .. } => ("Text", png_keyword_category(keyword)),
            // The class by type bytes, typed again from DEC-021 clause 4.
            PngRegion::Chunk { chunk_type, .. } => match chunk_type {
                b"tIME" => ("Time", "Timestamps"),
                t if t.eq_ignore_ascii_case(b"zxif") || t.eq_ignore_ascii_case(b"exif") => {
                    ("Carrier", "OtherSegment")
                }
                b"tXMP" | b"meTa" | b"seAl" => ("Carrier", "OtherSegment"),
                b"caBX" if model_is_c2pa(r.data()) => ("C2pa", "Jumbf"),
                b"caBX" => ("Jumbf", "Jumbf"),
                _ => ("OtherChunk", "OtherSegment"),
            },
            _ => panic!("a PngRegion variant the harness does not know"),
        }
    }

    /// The bytes after `IEND`, framed by the harness (SPEC-046): the length
    /// word, the four type bytes, the data and the CRC, at most 4096 chunks,
    /// the first that does not fit ends it; each chunk with the region the
    /// reader located at its start.
    fn derive_trailer(meta: &png::PngMetadata<'_>, data: &[u8]) -> TrailerF {
        let mut out = TrailerF::default();
        let len = meta.png().trailer().len();
        if len == 0 {
            return out;
        }
        let located: HashMap<usize, (&str, &str)> = meta
            .regions()
            .iter()
            .map(|r| (r.offset(), png_region_class(r)))
            .collect();
        let mut at = data.len() - len;
        for _ in 0..4096 {
            let Some(head) = data.get(at..at + 8) else {
                break;
            };
            let n = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
            let ty = [head[4], head[5], head[6], head[7]];
            if n > 0x7FFF_FFFF || data.len() - at < 12 + n {
                break;
            }
            out.chunks.push((
                ty,
                located
                    .get(&at)
                    .map(|(k, c)| (k.to_string(), c.to_string())),
            ));
            at += 12 + n;
        }
        // Every byte framed, and the scan did not stop at the cap with a
        // chunk still to come (4096 chunks at most are examined).
        out.fully_framed = at == data.len();
        out
    }

    /// DEC-021 clause 4 and DEC-022 clause 4, typed again: opaque carriers go
    /// with any tag category, `Xmp`, `Iptc` or `OtherSegment`.
    fn h_removes_carriers(removed: &[&str]) -> bool {
        const REACH: [&str; 12] = [
            "Gps",
            "DeviceId",
            "Authorship",
            "Rights",
            "FreeText",
            "Timestamps",
            "CameraModel",
            "Thumbnail",
            "MakerNote",
            "Software",
            "Xmp",
            "Iptc",
        ];
        removed.contains(&"OtherSegment") || REACH.iter().any(|c| removed.contains(c))
    }

    /// Whether the strip leaves no byte after `IEND` (SPEC-046): all framed,
    /// and every chunk removed by its own rule.
    fn h_trailer_emptied(t: &TrailerF, removed: &[&str]) -> bool {
        const EXIF10: [&str; 10] = [
            "Gps",
            "DeviceId",
            "Authorship",
            "Rights",
            "FreeText",
            "Timestamps",
            "CameraModel",
            "Thumbnail",
            "MakerNote",
            "Software",
        ];
        t.fully_framed
            && !t.chunks.is_empty()
            && t.chunks.iter().all(|(ty, loc)| {
                if ty == b"eXIf" {
                    return EXIF10.iter().all(|c| removed.contains(c));
                }
                match loc {
                    Some((k, _)) if k == "Carrier" || k == "RawProfile" => {
                        h_removes_carriers(removed)
                    }
                    Some((_, c)) => removed.contains(&c.as_str()),
                    None => match ty {
                        b"tEXt" | b"zTXt" | b"iTXt" => removed.contains(&"FreeText"),
                        b"iCCP" => removed.contains(&"Icc"),
                        b"tIME" => removed.contains(&"Timestamps"),
                        _ => false,
                    },
                }
            })
    }

    /// The expected audit of a PNG, from the chunk list and the metadata
    /// reader's blocks and regions. Returns the TIFF-layer issue count.
    fn derive_png(
        acc: &mut Acc,
        meta: &png::PngMetadata<'_>,
        data_len: usize,
        failed: &mut usize,
    ) -> usize {
        let chunks = meta.png().chunks();
        // Chunk index by input offset: a chunk after `IEND` is not in the list.
        let index_of: HashMap<usize, usize> = chunks
            .iter()
            .enumerate()
            .map(|(i, c)| (c.offset(), i))
            .collect();
        tick(chunks.len());
        let first_idat = chunks.iter().position(|c| &c.chunk_type() == b"IDAT");
        let segment_of = |offset: usize| index_of.get(&offset).copied().unwrap_or(chunks.len());
        // After the image data: after the first IDAT, or not in the list (after
        // IEND).
        let after =
            |segment: usize| segment >= chunks.len() || first_idat.is_some_and(|p| segment > p);
        let mut exif_issues = 0usize;
        for (b, block) in meta.exif_blocks().iter().enumerate() {
            match block.container() {
                Err(_) => *failed += 1,
                Ok(c) => {
                    exif_issues += c.issues().len();
                    let segment = segment_of(block.offset());
                    walk_container(acc, c, block.tiff(), Some(b), Some(segment), after(segment));
                }
            }
        }
        let mut located: Vec<Located> = Vec::new();
        let region_at = |kind: &str, segment: usize, len: usize, scan: bool| ItemF {
            block: None,
            segment: Some(segment),
            after_scan: scan,
            what: What::Region {
                kind: kind.to_string(),
                segment,
                len,
            },
        };
        for r in meta.regions() {
            tick(1);
            // DEC-020 clause 5, typed again: a non-empty raw profile may hold
            // Exif the audit cannot read, so it is a failed block.
            if matches!(r, PngRegion::RawProfile { .. }) && !r.data().is_empty() {
                *failed += 1;
            }
            // SPEC-037: a chunk whose Exif or XMP the library cannot read is
            // as opaque as a raw profile.
            if let PngRegion::Chunk {
                chunk_type: ty,
                data,
                ..
            } = r
            {
                let opaque = ty.eq_ignore_ascii_case(b"zxif")
                    || ty.eq_ignore_ascii_case(b"exif")
                    || matches!(ty, b"tXMP" | b"meTa" | b"seAl");
                if opaque && !data.is_empty() {
                    *failed += 1;
                }
            }
            let (name, category) = png_region_class(r);
            let segment = segment_of(r.offset());
            located.push(Located {
                offset: r.offset(),
                at: region_at(name, segment, r.data().len(), after(segment)),
                category: Some(category),
            });
        }
        // The bytes after `IEND`.
        let trailer = meta.png().trailer();
        if !trailer.is_empty() {
            located.push(Located {
                offset: data_len - trailer.len(),
                at: region_at("Trailer", chunks.len(), trailer.len(), true),
                category: Some("OtherSegment"),
            });
        }
        push_located(acc, located, false);
        exif_issues
    }

    /// The expected audit of a WebP. Returns the TIFF-layer issue count.
    fn derive_webp(acc: &mut Acc, meta: &webp::WebpMetadata<'_>, failed: &mut usize) -> usize {
        let chunks = meta.webp().chunks();
        let index_of: HashMap<usize, usize> = chunks
            .iter()
            .enumerate()
            .map(|(i, c)| (c.offset(), i))
            .collect();
        tick(chunks.len());
        // The first chunk that carries pixels, by its four-character code.
        let first_image = chunks
            .iter()
            .position(|c| matches!(&c.fourcc(), b"VP8 " | b"VP8L" | b"ANMF"))
            .unwrap_or(chunks.len());
        let segment_of = |offset: usize| index_of.get(&offset).copied().unwrap_or(chunks.len());
        let mut exif_issues = 0usize;
        for (b, block) in meta.exif_blocks().iter().enumerate() {
            match block.container() {
                Err(_) => *failed += 1,
                Ok(c) => {
                    exif_issues += c.issues().len();
                    let segment = segment_of(block.offset());
                    walk_container(
                        acc,
                        c,
                        block.tiff(),
                        Some(b),
                        Some(segment),
                        segment > first_image,
                    );
                }
            }
        }
        let mut located: Vec<Located> = Vec::new();
        for r in meta.regions() {
            tick(1);
            let (name, category) = match r {
                WebpRegion::Xmp { .. } => ("Xmp", "Xmp"),
                WebpRegion::Icc { .. } => ("Icc", "Icc"),
                // SPEC-038: the class by code bytes, typed again from DEC-022
                // clause 4. A non-empty XML carrier is a failed block.
                WebpRegion::Chunk {
                    chunk_type, data, ..
                } => match chunk_type {
                    b"C2PA" if model_is_c2pa(data) => ("C2pa", "Jumbf"),
                    b"C2PA" => ("Jumbf", "Jumbf"),
                    b"CSET" | b"acid" | b"ds64" | b"fact" | b"fmt " | b"inst" | b"smpl"
                    | b"cue " | b"plst" | b"gsen" => ("OtherChunk", "OtherSegment"),
                    t => {
                        if matches!(t, b"_PMX" | b"SEAL" | b"aXML" | b"iXML" | b"JUNQ" | b"RIFF")
                            && !data.is_empty()
                        {
                            *failed += 1;
                        }
                        ("Carrier", "OtherSegment")
                    }
                },
                _ => panic!("a WebpRegion variant the harness does not know"),
            };
            let segment = segment_of(r.offset());
            located.push(Located {
                offset: r.offset(),
                at: ItemF {
                    block: None,
                    segment: Some(segment),
                    after_scan: segment > first_image,
                    what: What::Region {
                        kind: name.to_string(),
                        segment,
                        len: r.data().len(),
                    },
                },
                category: Some(category),
            });
        }
        push_located(acc, located, true);
        exif_issues
    }

    /// The box type to category table of a HEIC counted box, typed again from
    /// SPEC-063 "Measured at design" (ExifTool 13.55).
    fn heic_box_class(box_type: [u8; 4]) -> &'static str {
        match &box_type {
            b"\xa9xyz" | b"@xyz" | b"loci" => "Gps",
            b"\xa9mak" | b"\xa9mod" | b"manu" | b"modl" => "CameraModel",
            b"slno" => "DeviceId",
            b"\xa9day" | b"mvhd" | b"tkhd" | b"mdhd" | b"IDIT" => "Timestamps",
            b"\xa9too" | b"\xa9swr" => "Software",
            b"auth" => "Authorship",
            b"cprt" => "Rights",
            b"finm" | b"fsid" => "FreeText",
            _ => "OtherSegment",
        }
    }

    /// The index in the box list of the box at `offset`, or of the walked box
    /// that holds it (a `CMT1` or `CMT2` inside a `uuid` payload), or one past
    /// the last box.
    fn heic_segment(heic: &Heic<'_>, by_offset: &HashMap<usize, usize>, offset: usize) -> usize {
        let boxes = heic.boxes();
        if let Some(i) = by_offset.get(&offset) {
            return *i;
        }
        let mut at = boxes
            .partition_point(|b| b.offset() <= offset)
            .checked_sub(1);
        while let Some(i) = at {
            let Some(b) = boxes.get(i) else { break };
            if b.range().contains(&offset) {
                return i;
            }
            at = b.parent();
        }
        boxes.len()
    }

    /// How many counted boxes the public API lists (one `UnreadMetadataBox`
    /// issue each) against how many it counts: they differ only when the
    /// issue list was full, which needs more than 1,024 such boxes, an input
    /// over 8 KB.
    pub fn heic_counted_boxes_listed(data: &[u8]) -> Option<(usize, usize)> {
        let mut scratch = Vec::new();
        let meta = heic_meta::read_with(data, &mut scratch).ok()?;
        let listed = meta
            .heic_issues()
            .iter()
            .filter(|i| matches!(i.error(), exif_core::Error::UnreadMetadataBox { .. }))
            .count();
        Some((listed, meta.unread_boxes()))
    }

    /// The expected audit of a HEIC (SPEC-063, DEC-020 amendment of
    /// 2026-12-17): each Exif block, then the located regions and the counted
    /// boxes in input order. Returns the HEIC-layer and TIFF-layer issue counts.
    fn derive_heic(acc: &mut Acc, data: &[u8], failed: &mut usize) -> (usize, usize) {
        let mut scratch = Vec::new();
        let Ok(meta) = heic_meta::read_with(data, &mut scratch) else {
            *failed = 1;
            return (0, 0);
        };
        let heic = meta.heic();
        tick(heic.boxes().len());
        let by_offset: HashMap<usize, usize> = heic
            .boxes()
            .iter()
            .enumerate()
            .map(|(i, b)| (b.offset(), i))
            .collect();
        let past = heic.boxes().len();
        // Anything unread is a failed block: refused items, counted boxes, and
        // a walk that hit a cap (typed again: the two cap errors).
        *failed += meta.unread_items() + meta.unread_boxes();
        if meta.heic_issues().iter().any(|i| {
            matches!(
                i.error(),
                exif_core::Error::TooManyBoxes { .. } | exif_core::Error::TooManyItems { .. }
            )
        }) {
            *failed += 1;
        }
        let mut exif_issues = 0usize;
        for (b, block) in meta.exif_blocks().iter().enumerate() {
            let Ok(c) = block.container() else {
                *failed += 1;
                continue;
            };
            exif_issues += c.issues().len();
            let segment = match block.source() {
                HeicSource::Item { meta: m, .. } => {
                    heic.metas().get(m).map_or(past, |m| m.box_index())
                }
                HeicSource::Box { offset, .. } => heic_segment(heic, &by_offset, offset),
                _ => past,
            };
            walk_container(acc, c, block.tiff(), Some(b), Some(segment), false);
        }
        let mut located: Vec<Located> = Vec::new();
        for r in meta.regions() {
            tick(1);
            let (name, category, segment, offset) = match r {
                HeicRegion::Xmp { meta: m, .. } => {
                    let at = heic.metas().get(*m).map_or(past, |m| m.box_index());
                    let offset = heic.boxes().get(at).map_or(0, |b| b.offset());
                    ("Xmp", "Xmp", at, offset)
                }
                HeicRegion::XmpBox { offset, .. } => (
                    "Xmp",
                    "Xmp",
                    heic_segment(heic, &by_offset, *offset),
                    *offset,
                ),
                // SPEC-069: named by the same rule as the other containers.
                HeicRegion::Jumbf { offset, data } => (
                    if model_is_c2pa(data) { "C2pa" } else { "Jumbf" },
                    "Jumbf",
                    heic_segment(heic, &by_offset, *offset),
                    *offset,
                ),
                HeicRegion::Icc { offset, .. } => (
                    "Icc",
                    "Icc",
                    heic_segment(heic, &by_offset, *offset),
                    *offset,
                ),
                _ => panic!("a HeicRegion variant the harness does not know"),
            };
            let len = r.data().len();
            located.push(Located {
                offset,
                at: ItemF {
                    block: None,
                    segment: Some(segment),
                    after_scan: false,
                    what: What::Region {
                        kind: name.to_string(),
                        segment,
                        len,
                    },
                },
                // A length-0 region is an item and no finding.
                category: if len == 0 { None } else { Some(category) },
            });
        }
        for i in meta.heic_issues() {
            let exif_core::Error::UnreadMetadataBox { box_type, offset } = i.error() else {
                continue;
            };
            tick(1);
            let segment = heic_segment(heic, &by_offset, *offset);
            // The payload length: the walked box's own, or from the header of a
            // box inside a `uuid` payload.
            let len = match heic.boxes().get(segment) {
                Some(b) if b.offset() == *offset => b.payload().len(),
                _ => {
                    let at = data.get(*offset..).unwrap_or(&[]);
                    let size = at
                        .get(..4)
                        .map_or(0, |x| u32::from_be_bytes([x[0], x[1], x[2], x[3]]) as usize);
                    match size {
                        0 => at.len().saturating_sub(8),
                        1 => at
                            .get(8..16)
                            .map_or(0, |x| {
                                u64::from_be_bytes([x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]])
                                    as usize
                            })
                            .min(at.len())
                            .saturating_sub(16),
                        n => n.min(at.len()).saturating_sub(8),
                    }
                }
            };
            located.push(Located {
                offset: *offset,
                at: ItemF {
                    block: None,
                    segment: Some(segment),
                    after_scan: false,
                    what: What::Region {
                        kind: "Carrier".to_string(),
                        segment,
                        len,
                    },
                },
                category: Some(heic_box_class(*box_type)),
            });
        }
        push_located(acc, located, false);
        (meta.heic_issues().len(), exif_issues)
    }

    /// The expected audit of `data`, from scratch.
    pub fn rederive(data: &[u8]) -> Facts {
        let kind = kind_label(data);
        let mut acc = Acc {
            items: Vec::new(),
            findings: Vec::new(),
            truncated: false,
            max: None,
        };
        let (mut jpeg_issues, mut exif_issues, mut failed) = (0usize, 0usize, 0usize);
        match kind.as_str() {
            "Tiff" => match Container::parse(data) {
                Err(_) => failed = 1,
                Ok(c) => {
                    exif_issues = c.issues().len();
                    walk_container(&mut acc, &c, data, None, None, false);
                }
            },
            "Jpeg" => match jpeg::read(data) {
                Err(_) => failed = 1,
                Ok(meta) => {
                    jpeg_issues = meta.jpeg_issues().len();
                    let segs = meta.jpeg().segments();
                    let first_sos = segs.iter().position(|s| s.kind() == SegmentKind::Sos);
                    let after = |i: usize| first_sos.is_some_and(|p| i > p);
                    for (b, block) in meta.exif_blocks().iter().enumerate() {
                        match block.container() {
                            Err(_) => failed += 1,
                            Ok(c) => {
                                exif_issues += c.issues().len();
                                walk_container(
                                    &mut acc,
                                    c,
                                    block.tiff(),
                                    Some(b),
                                    Some(block.segment()),
                                    after(block.segment()),
                                );
                            }
                        }
                    }
                    // Which JUMBF regions are `c2pa`, typed again from the DEC-006
                    // amendment of 2026-12-08, rule 2.
                    let c2pa_regions = model_c2pa_regions(meta.regions());
                    for (ri, r) in meta.regions().iter().enumerate() {
                        let (name, category) = match r {
                            Region::Xmp { .. } => ("Xmp", "Xmp"),
                            Region::ExtendedXmp { .. } => ("ExtendedXmp", "Xmp"),
                            Region::Icc { .. } => ("Icc", "Icc"),
                            Region::Iptc { .. } => ("Iptc", "Iptc"),
                            Region::Jumbf { .. } => {
                                let hit = c2pa_regions[ri];
                                if hit {
                                    ("C2pa", "Jumbf")
                                } else {
                                    ("Jumbf", "Jumbf")
                                }
                            }
                            // DEC-012 section 4, typed again.
                            Region::EmbeddedImage { .. } => ("EmbeddedImage", "EmbeddedImage"),
                            Region::Comment { .. } => ("Comment", "FreeText"),
                            // DEC-012 amendment of 2026-11-24, typed again.
                            Region::JfifThumbnail { .. } => ("JfifThumbnail", "Thumbnail"),
                            Region::OtherApp { .. } => ("OtherApp", "OtherSegment"),
                            Region::Trailer { .. } => ("Trailer", "OtherSegment"),
                            _ => panic!("a Region variant the harness does not know"),
                        };
                        // A trailer lies after the scan whatever the segments say.
                        let trailing = matches!(r, Region::Trailer { .. });
                        let at = ItemF {
                            block: None,
                            segment: Some(r.segment()),
                            after_scan: trailing || after(r.segment()),
                            what: What::Region {
                                kind: name.to_string(),
                                segment: r.segment(),
                                len: r.data().len(),
                            },
                        };
                        let embedded = match r {
                            Region::EmbeddedImage { offset, data, .. } => Some(EmbF {
                                offset: *offset,
                                length: data.len(),
                                ffd8: data.starts_with(&[0xFF, 0xD8]),
                                holds: inner_holds(data),
                            }),
                            _ => None,
                        };
                        // A JFIF thumbnail has no TIFF range: the marker is
                        // range-less and not a JPEG (the Thumbnail category
                        // always carries one).
                        let thumb = matches!(r, Region::JfifThumbnail { .. }).then_some(ThumbF {
                            range: None,
                            ffd8: false,
                        });
                        acc.push_emb(at, Some(category), thumb, embedded);
                    }
                }
            },
            "Png" => match png::read(data) {
                Err(_) => failed = 1,
                Ok(meta) => {
                    jpeg_issues = meta.png_issues().len();
                    exif_issues = derive_png(&mut acc, &meta, data.len(), &mut failed);
                }
            },
            "Webp" => match webp::read(data) {
                Err(_) => failed = 1,
                Ok(meta) => {
                    jpeg_issues = meta.webp_issues().len();
                    exif_issues = derive_webp(&mut acc, &meta, &mut failed);
                }
            },
            "Heic" => {
                let (h, e) = derive_heic(&mut acc, data, &mut failed);
                jpeg_issues = h;
                exif_issues = e;
            }
            _ => {}
        }
        let supported = matches!(kind.as_str(), "Tiff" | "Jpeg" | "Png" | "Webp" | "Heic");
        let clean =
            supported && jpeg_issues == 0 && exif_issues == 0 && failed == 0 && !acc.truncated;
        Facts {
            kind,
            items: acc.items,
            findings: acc.findings,
            health: HealthF {
                clean,
                jpeg_issues,
                exif_issues,
                failed_blocks: failed,
                truncated: acc.truncated,
            },
            max: acc.max.map(str::to_string),
        }
    }

    /// The expected trailer model of `data`: the harness's own framing of the
    /// bytes after a PNG's `IEND`; empty for any other input.
    pub fn rederive_trailer(data: &[u8]) -> TrailerF {
        if kind_label(data) != "Png" {
            return TrailerF::default();
        }
        png::read(data).map_or_else(|_| TrailerF::default(), |meta| derive_trailer(&meta, data))
    }

    // ── the guards ──────────────────────────────────────────────────────────

    /// The first position at which two slices differ, as a short message.
    fn same<T: PartialEq + std::fmt::Debug>(
        what: &str,
        got: &[T],
        want: &[T],
    ) -> Result<(), String> {
        for (i, (g, w)) in got.iter().zip(want).enumerate() {
            if g != w {
                return Err(format!("{what}[{i}]: got {g:?}, want {w:?}"));
            }
        }
        if got.len() != want.len() {
            return Err(format!(
                "{what}: {} entries, want {}",
                got.len(),
                want.len()
            ));
        }
        Ok(())
    }

    type Guard = fn(&[u8], &Facts, &Facts) -> Result<(), String>;

    fn is_gps_tag(w: &What) -> bool {
        matches!(w, What::Tag { ifd, .. } if ifd == "Gps")
    }

    fn g_kind(_: &[u8], got: &Facts, want: &Facts) -> Result<(), String> {
        if got.kind != want.kind {
            return Err(format!("kind {:?}, want {:?}", got.kind, want.kind));
        }
        Ok(())
    }

    fn g_unsupported(_: &[u8], got: &Facts, _: &Facts) -> Result<(), String> {
        let unsupported = got.kind.starts_with("Unsupported");
        if unsupported {
            if !got.items.is_empty() || !got.findings.is_empty() {
                return Err("an unsupported container has items or findings".into());
            }
            if got.health.clean {
                return Err("an unsupported container is clean".into());
            }
            if got.max.is_some() {
                return Err("an unsupported container has a severity".into());
            }
        }
        // And the other direction: clean means a readable, supported container.
        if got.health.clean && unsupported {
            return Err("clean but unsupported".into());
        }
        if got.health.clean
            && !(got.kind == "Tiff"
                || got.kind == "Jpeg"
                || got.kind == "Png"
                || got.kind == "Webp"
                || got.kind == "Heic")
        {
            return Err(format!("clean for kind {:?}", got.kind));
        }
        Ok(())
    }

    fn g_caps(_: &[u8], got: &Facts, _: &Facts) -> Result<(), String> {
        if got.items.len() > CAP {
            return Err(format!("{} items over the cap", got.items.len()));
        }
        if got.findings.len() > CAP {
            return Err(format!("{} findings over the cap", got.findings.len()));
        }
        // A finding that did not fit the inventory means the inventory is full.
        if got.findings.iter().any(|f| f.item.is_none()) && got.items.len() != CAP {
            return Err("an unlisted finding but the inventory is not full".into());
        }
        Ok(())
    }

    fn g_indices(_: &[u8], got: &Facts, _: &Facts) -> Result<(), String> {
        for (n, f) in got.findings.iter().enumerate() {
            match f.item {
                Some(i) => match got.items.get(i) {
                    None => return Err(format!("finding {n}: item index {i} out of range")),
                    Some(item) if *item != f.at => {
                        return Err(format!("finding {n}: item {i} is not the finding's item"))
                    }
                    Some(_) => {}
                },
                None => {
                    if !got.health.truncated {
                        return Err(format!("finding {n} has no item but nothing was truncated"));
                    }
                }
            }
        }
        // Findings are in item order: the listed indices never go backwards.
        let listed: Vec<usize> = got.findings.iter().filter_map(|f| f.item).collect();
        if listed.windows(2).any(|w| w[0] >= w[1]) {
            return Err("finding item indices are not strictly increasing".into());
        }
        Ok(())
    }

    fn g_category_shape(_: &[u8], got: &Facts, _: &Facts) -> Result<(), String> {
        for (n, f) in got.findings.iter().enumerate() {
            tick(1);
            // A region item is exactly its DEC-008 region category. The other
            // direction is NOT "region categories only on regions": DEC-008
            // also puts the TIFF tags 0x02BC (XMP), 0x83BB / 0x8649 (IPTC) and
            // 0x8773 (ICC) in Xmp, Iptc and Icc. Only Jumbf is region-only.
            match &f.at.what {
                What::Region { kind, .. } => {
                    let want = match kind.as_str() {
                        "Xmp" | "ExtendedXmp" => "Xmp",
                        "Iptc" => "Iptc",
                        "Icc" => "Icc",
                        "Jumbf" | "C2pa" => "Jumbf",
                        "EmbeddedImage" => "EmbeddedImage",
                        "Comment" => "FreeText",
                        "JfifThumbnail" => "Thumbnail",
                        // A HEIC counted box is a Carrier under its box type's
                        // category (SPEC-063): any of the table's categories.
                        "Carrier" if got.kind == "Heic" => match f.category.as_str() {
                            "Gps" | "CameraModel" | "DeviceId" | "Timestamps" | "Software"
                            | "Authorship" | "Rights" | "FreeText" | "OtherSegment" => {
                                f.category.as_str()
                            }
                            _ => "OtherSegment",
                        },
                        "OtherApp" | "Trailer" | "RawProfile" | "Carrier" | "OtherChunk" => {
                            "OtherSegment"
                        }
                        "Time" => "Timestamps",
                        // A text chunk is categorised by its keyword: one of
                        // these six, never a block category. CameraModel is
                        // the Make and Model rows of the DEC-020 amendment of
                        // 2026-11-24 (SPEC-039 AC1).
                        "Text" => match f.category.as_str() {
                            "FreeText" | "Authorship" | "Rights" | "Timestamps" | "Software"
                            | "CameraModel" => f.category.as_str(),
                            _ => "FreeText",
                        },
                        other => return Err(format!("finding {n}: unknown region kind {other}")),
                    };
                    if f.category != want {
                        return Err(format!(
                            "finding {n}: a {kind} region categorised {}",
                            f.category
                        ));
                    }
                }
                What::Tag { .. } => {
                    if f.category == "Jumbf" {
                        return Err(format!("finding {n}: Jumbf on a tag item"));
                    }
                    // The two DEC-012 categories exist only on regions.
                    if f.category == "EmbeddedImage" || f.category == "OtherSegment" {
                        return Err(format!("finding {n}: {} on a tag item", f.category));
                    }
                }
            }
            // Gps iff the item is a tag of a GPS IFD (both directions).
            let heic_box = got.kind == "Heic"
                && matches!(&f.at.what, What::Region { kind, .. } if kind == "Carrier");
            if (f.category == "Gps") != is_gps_tag(&f.at.what) && !heic_box {
                return Err(format!(
                    "finding {n}: Gps iff a GPS-IFD tag ({})",
                    f.category
                ));
            }
            // A thumbnail range accompanies exactly the Thumbnail category.
            if (f.category == "Thumbnail") != f.thumb.is_some() {
                return Err(format!("finding {n}: thumbnail range iff Thumbnail"));
            }
        }
        // Every region item has exactly one finding (they are all categorised).
        // One pass over the findings marks the items they point at; one pass
        // over the items reads the marks (linear, not a rescan per item).
        let mut has_finding = vec![false; got.items.len()];
        for f in &got.findings {
            tick(1);
            if let Some(slot) = f.item.and_then(|i| has_finding.get_mut(i)) {
                *slot = true;
            }
        }
        for (i, item) in got.items.iter().enumerate() {
            tick(1);
            if let What::Region { len, .. } = item.what {
                let found = has_finding.get(i).copied().unwrap_or(false);
                // DEC-020 clause 3: a length-0 WebP region is inventoried and
                // has no finding (ExifTool shows nothing for it); a length-0
                // PNG region keeps its finding (ExifTool prints a tag for each,
                // measured); every other region has exactly one.
                // A HEIC XMP or ICC region of length 0 likewise; a HEIC counted
                // box of length 0 keeps its finding (it is unread, not empty).
                let carrier = matches!(&item.what, What::Region { kind, .. } if kind == "Carrier");
                let no_finding_expected = (got.kind == "Webp" && len == 0)
                    || (got.kind == "Heic" && len == 0 && !carrier);
                if no_finding_expected && found {
                    return Err(format!("an empty region item {i} has a finding"));
                }
                if !no_finding_expected && !found {
                    return Err(format!("region item {i} has no finding"));
                }
            }
        }
        Ok(())
    }

    fn g_inventory(_: &[u8], got: &Facts, want: &Facts) -> Result<(), String> {
        same("items", &got.items, &want.items)
    }

    fn g_findings(_: &[u8], got: &Facts, want: &Facts) -> Result<(), String> {
        same("findings", &got.findings, &want.findings)
    }

    fn g_gps_iff(_: &[u8], got: &Facts, _: &Facts) -> Result<(), String> {
        let gps_item = got
            .items
            .iter()
            .chain(got.findings.iter().map(|f| &f.at))
            .any(|i| is_gps_tag(&i.what));
        // A HEIC counted box (a Carrier) is a Gps finding without a GPS-IFD tag.
        let gps_finding = got
            .findings
            .iter()
            .any(|f| f.category == "Gps" && matches!(f.at.what, What::Tag { .. }));
        if gps_item != gps_finding {
            return Err(format!(
                "a GPS-IFD tag item exists: {gps_item}, a Gps finding exists: {gps_finding}"
            ));
        }
        Ok(())
    }

    /// The TIFF bytes an origin's offsets are relative to: the whole input for
    /// a bare TIFF, the block's own blob (a slice of the input, from `meta`,
    /// the JPEG read once) for a JPEG.
    fn blob_for<'a>(
        data: &'a [u8],
        blobs: Option<&Vec<&'a [u8]>>,
        block: Option<usize>,
    ) -> Option<&'a [u8]> {
        match block {
            None => Some(data),
            Some(b) => blobs?.get(b).copied(),
        }
    }

    /// The TIFF blob of every Exif block of a JPEG, a PNG or a WebP, from the
    /// format's own reader.
    fn exif_blobs<'a>(
        kind: &str,
        data: &'a [u8],
        scratch: &'a mut Vec<u8>,
    ) -> Option<Vec<&'a [u8]>> {
        match kind {
            // A joined HEIC item lives in `scratch`, which the caller keeps.
            "Heic" => heic_meta::read_with(data, scratch)
                .ok()
                .map(|m| m.exif_blocks().iter().map(|x| x.tiff()).collect()),
            "Jpeg" => jpeg::read(data)
                .ok()
                .map(|m| m.exif_blocks().iter().map(|x| x.tiff()).collect()),
            "Png" => png::read(data)
                .ok()
                .map(|m| m.exif_blocks().iter().map(|x| x.tiff()).collect()),
            "Webp" => webp::read(data)
                .ok()
                .map(|m| m.exif_blocks().iter().map(|x| x.tiff()).collect()),
            _ => None,
        }
    }

    fn g_thumbnail(data: &[u8], got: &Facts, _: &Facts) -> Result<(), String> {
        // The JPEG is read at most once, not once per thumbnail finding (that
        // is O(findings x input) on a hostile JPEG; SPEC-013 F5).
        let needs_jpeg = got.findings.iter().any(|f| {
            f.category == "Thumbnail"
                && f.thumb.as_ref().is_some_and(|t| t.range.is_some())
                && f.at.block.is_some()
        });
        let mut scratch = Vec::new();
        let meta = if needs_jpeg {
            tick(data.len());
            exif_blobs(&got.kind, data, &mut scratch)
        } else {
            None
        };
        for (n, f) in got.findings.iter().enumerate() {
            tick(1);
            let (Some(t), "Thumbnail") = (&f.thumb, f.category.as_str()) else {
                continue;
            };
            match t.range {
                None => {
                    if t.ffd8 {
                        return Err(format!("finding {n}: FF D8 flag without a range"));
                    }
                }
                Some((o, l)) => {
                    let blob = blob_for(data, meta.as_ref(), f.at.block).ok_or_else(|| {
                        format!("finding {n}: no blob for block {:?}", f.at.block)
                    })?;
                    let end = u64::from(o) + u64::from(l);
                    if end > blob.len() as u64 {
                        return Err(format!(
                            "finding {n}: range ({o}, {l}) outside a {} byte blob",
                            blob.len()
                        ));
                    }
                    let starts = blob[o as usize..end as usize].starts_with(&[0xFF, 0xD8]);
                    if starts != t.ffd8 {
                        return Err(format!(
                            "finding {n}: FF D8 flag is {}, the bytes say {starts}",
                            t.ffd8
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    /// DEC-012 section 3: the `embedded` object accompanies exactly the
    /// EmbeddedImage findings (both directions); its range lies inside the
    /// input and its flag says what the bytes say; `holds` is in table order
    /// without repeats and never lists EmbeddedImage itself.
    fn g_embedded(data: &[u8], got: &Facts, _: &Facts) -> Result<(), String> {
        for (n, f) in got.findings.iter().enumerate() {
            tick(1);
            let is_embedded = f.category == "EmbeddedImage";
            match (&f.embedded, is_embedded) {
                (Some(_), false) => {
                    return Err(format!("finding {n}: an embedded object on {}", f.category))
                }
                (None, true) => {
                    return Err(format!("finding {n}: an EmbeddedImage finding without one"))
                }
                (None, false) => continue,
                (Some(e), true) => {
                    let end = e.offset.checked_add(e.length);
                    let Some(bytes) = end.and_then(|end| data.get(e.offset..end)) else {
                        return Err(format!(
                            "finding {n}: range ({}, {}) outside {} bytes",
                            e.offset,
                            e.length,
                            data.len()
                        ));
                    };
                    tick(1);
                    if bytes.starts_with(&[0xFF, 0xD8]) != e.ffd8 {
                        return Err(format!("finding {n}: FF D8 flag disagrees with the bytes"));
                    }
                    // The item is the region of that length.
                    if !matches!(&f.at.what, What::Region { kind, len, .. }
                        if kind == "EmbeddedImage" && *len == e.length)
                    {
                        return Err(format!("finding {n}: embedded length is not the item's"));
                    }
                    let pos = |name: &String| ORDER_16.iter().position(|c| c == name);
                    let mut last: Option<usize> = None;
                    for h in &e.holds {
                        tick(1);
                        let Some(p) = pos(h) else {
                            return Err(format!("finding {n}: unknown holds name {h}"));
                        };
                        if h == "EmbeddedImage" {
                            return Err(format!("finding {n}: holds lists EmbeddedImage"));
                        }
                        if last.is_some_and(|l| l >= p) {
                            return Err(format!("finding {n}: holds is out of table order"));
                        }
                        last = Some(p);
                    }
                }
            }
        }
        // Counts: the number of embedded objects equals the number of
        // EmbeddedImage region items (both directions).
        let objects = got.findings.iter().filter(|f| f.embedded.is_some()).count();
        let regions = got
            .items
            .iter()
            .filter(|i| matches!(&i.what, What::Region { kind, .. } if kind == "EmbeddedImage"))
            .count();
        if objects != regions {
            return Err(format!(
                "{objects} embedded objects for {regions} EmbeddedImage items"
            ));
        }
        Ok(())
    }

    fn g_health(_: &[u8], got: &Facts, want: &Facts) -> Result<(), String> {
        if got.health != want.health {
            return Err(format!("health {:?}, want {:?}", got.health, want.health));
        }
        // `clean` iff readable, no issue of any layer, no failed block, no
        // truncation; restated from `got` alone so it cannot ride on `want`.
        let supported = matches!(got.kind.as_str(), "Tiff" | "Jpeg" | "Png" | "Webp" | "Heic");
        let clean = supported
            && got.health.jpeg_issues == 0
            && got.health.exif_issues == 0
            && got.health.failed_blocks == 0
            && !got.health.truncated;
        if got.health.clean != clean {
            return Err(format!(
                "clean is {}, its definition says {clean}",
                got.health.clean
            ));
        }
        Ok(())
    }

    fn g_max(_: &[u8], got: &Facts, want: &Facts) -> Result<(), String> {
        if got.max != want.max {
            return Err(format!("max severity {:?}, want {:?}", got.max, want.max));
        }
        // Never below the severity of a finding the audit lists.
        let listed = got
            .findings
            .iter()
            .map(|f| rank(severity_of(&f.category)))
            .max();
        if let Some(l) = listed {
            if got.max.as_deref().map(rank) < Some(l) {
                return Err("max severity below a listed finding".into());
            }
        }
        Ok(())
    }

    // ── SPEC-014: the strip-policy preview ──────────────────────────────────
    //
    // DEC-009 is written out AGAIN here, as data over category names. The
    // harness never calls `StripPolicy::spec`, `may_hold` or `Category::is_block`
    // to decide what is expected; it calls `preview` only to get the library's
    // answer, which is flattened to `PreviewF` and compared with a naive
    // re-derivation from the flattened audit.

    /// Preset name and the categories it removes (DEC-009 columns), smallest
    /// preset first.
    pub const H_PRESETS: [(&str, &[&str]); 5] = [
        ("gps", &["Gps"]),
        ("gps_and_device", &["Gps", "DeviceId"]),
        (
            "all_pii",
            &[
                "Gps",
                "DeviceId",
                "Authorship",
                "FreeText",
                "Timestamps",
                "CameraModel",
                "Thumbnail",
                "MakerNote",
            ],
        ),
        (
            "all",
            &[
                "Gps",
                "DeviceId",
                "Authorship",
                "FreeText",
                "Timestamps",
                "CameraModel",
                "Thumbnail",
                "MakerNote",
                "Software",
                "Xmp",
                "Iptc",
                "Rights",
            ],
        ),
        (
            "everything",
            &[
                "Gps",
                "DeviceId",
                "Authorship",
                "FreeText",
                "Timestamps",
                "CameraModel",
                "Thumbnail",
                "MakerNote",
                "Software",
                "Xmp",
                "Iptc",
                "Icc",
                "Jumbf",
                "EmbeddedImage",
                "OtherSegment",
                "Rights",
            ],
        ),
    ];

    /// Every category, by `Debug` name.
    pub const H_ALL: [&str; 16] = [
        "Gps",
        "DeviceId",
        "Authorship",
        "FreeText",
        "Timestamps",
        "CameraModel",
        "Thumbnail",
        "MakerNote",
        "Software",
        "Xmp",
        "Iptc",
        "Icc",
        "Jumbf",
        "EmbeddedImage",
        "OtherSegment",
        "Rights",
    ];

    /// The eight block categories (DEC-009 and DEC-012).
    const H_BLOCKS: [&str; 8] = [
        "Thumbnail",
        "MakerNote",
        "Xmp",
        "Iptc",
        "Jumbf",
        "Icc",
        "EmbeddedImage",
        "OtherSegment",
    ];

    /// DEC-009's may-hold table as amended by DEC-012.
    fn h_may_hold(block: &str) -> &'static [&'static str] {
        match block {
            // DEC-012 section 5: every category except itself.
            "EmbeddedImage" => &[
                "Gps",
                "DeviceId",
                "Authorship",
                "FreeText",
                "Timestamps",
                "CameraModel",
                "Thumbnail",
                "MakerNote",
                "Software",
                "Xmp",
                "Iptc",
                "Icc",
                "Jumbf",
                "OtherSegment",
                "Rights",
            ],
            "OtherSegment" => &[
                "Gps",
                "DeviceId",
                "Authorship",
                "FreeText",
                "Timestamps",
                "CameraModel",
                "Thumbnail",
                "MakerNote",
                "Software",
                "Xmp",
                "Iptc",
                "Icc",
                "Jumbf",
                "EmbeddedImage",
                "Rights",
            ],
            "Thumbnail" | "Xmp" | "Jumbf" => &[
                "Gps",
                "DeviceId",
                "Authorship",
                "Rights",
                "FreeText",
                "Timestamps",
                "CameraModel",
                "Software",
            ],
            "MakerNote" => &[
                "Gps",
                "DeviceId",
                "CameraModel",
                "Timestamps",
                "Software",
                "EmbeddedImage",
            ],
            "Iptc" => &["Authorship", "Rights", "FreeText", "Timestamps"],
            _ => &[],
        }
    }

    /// The library's preview, flattened.
    #[derive(Clone, Debug, PartialEq)]
    pub struct PreviewF {
        pub dispositions: Vec<String>,
        pub removed: usize,
        pub kept: usize,
        pub kept_unread: usize,
        pub residual: usize,
        pub residual_sev: Option<String>,
        pub reliable: bool,
        /// Whether the writer can strip the container (DEC-020).
        pub strippable: bool,
    }

    /// Whether the writer can strip a container of this kind (DEC-020 clause
    /// 6, amended 2026-11-24). The harness holds the kind as a label, so it maps the label back to
    /// a `ContainerKind` and asks the ONE definition, `ContainerKind::strippable`
    /// (true for JPEG, TIFF, PNG and WebP since SPEC-039); it keeps no copy of the rule.
    pub fn strippable_kind(kind: &str) -> bool {
        let k = match kind {
            "Tiff" => ContainerKind::Tiff,
            "Jpeg" => ContainerKind::Jpeg,
            "Png" => ContainerKind::Png,
            "Webp" => ContainerKind::Webp,
            _ => ContainerKind::Unsupported(Sniffed::Unknown),
        };
        k.strippable()
    }

    /// `Preview::reliable`, re-derived: strippable, clean and not truncated.
    pub fn reliable_of(f: &Facts) -> bool {
        strippable_kind(&f.kind) && f.health.clean && !f.health.truncated
    }

    /// One policy applied to the audit: what the library said (`got`) and what
    /// the harness derives (`want`).
    #[derive(Clone, Debug)]
    pub struct CaseF {
        pub label: String,
        pub got: PreviewF,
        pub want: PreviewF,
    }

    /// The audit facts the preview guards need, and the six cases (the five
    /// presets in order, then one custom spec chosen from the input bytes).
    #[derive(Clone, Debug)]
    pub struct PreviewInput {
        pub findings: Vec<String>,
        pub clean: bool,
        pub truncated: bool,
        pub strippable: bool,
        pub cases: Vec<CaseF>,
    }

    fn preview_flat(p: &exif_core::audit::Preview) -> PreviewF {
        let c = p.counts();
        PreviewF {
            dispositions: p
                .dispositions()
                .iter()
                .map(|d| d.name().to_string())
                .collect(),
            removed: c.removed,
            kept: c.kept,
            kept_unread: c.kept_unread,
            residual: p.residual_findings(),
            residual_sev: p.residual_severity().map(|s| format!("{s:?}")),
            reliable: p.reliable(),
            strippable: p.strippable(),
        }
    }

    /// The expected preview, from the flattened audit and the categories the
    /// policy removes.
    pub fn h_want(f: &Facts, trailer: &TrailerF, removed: &[&str]) -> PreviewF {
        let mut dispositions = Vec::new();
        let (mut r, mut k, mut u) = (0usize, 0usize, 0usize);
        let mut sev: Option<&'static str> = None;
        let strippable = strippable_kind(&f.kind);
        for fi in &f.findings {
            let c = fi.category.as_str();
            // SPEC-046 (DEC-020 amendment of 2026-12-03): a PNG or WebP carrier
            // or raw profile goes by the carrier rule, and a PNG's trailer
            // also goes when the strip leaves none of its bytes.
            let region = match &fi.at.what {
                What::Region { kind, .. } => Some(kind.as_str()),
                What::Tag { .. } => None,
            };
            let by_container = strippable
                && match (f.kind.as_str(), region) {
                    ("Png" | "Webp", Some("Carrier" | "RawProfile")) => h_removes_carriers(removed),
                    ("Png", Some("Trailer")) => h_trailer_emptied(trailer, removed),
                    _ => false,
                };
            let d = if by_container || (strippable && removed.contains(&c)) {
                r += 1;
                "removed"
            } else {
                let s = severity_of(c);
                if sev.is_none_or(|m| rank(m) < rank(s)) {
                    sev = Some(s);
                }
                if strippable
                    && H_BLOCKS.contains(&c)
                    && h_may_hold(c).iter().any(|x| removed.contains(x))
                {
                    u += 1;
                    "kept_unread"
                } else {
                    k += 1;
                    "kept"
                }
            };
            dispositions.push(d.to_string());
        }
        let residual_sev = if f.health.truncated {
            if strippable && H_ALL.iter().all(|n| removed.contains(n)) {
                None
            } else {
                f.max.clone()
            }
        } else {
            sev.map(str::to_string)
        };
        PreviewF {
            dispositions,
            removed: r,
            kept: k,
            kept_unread: u,
            residual: k + u,
            residual_sev,
            reliable: reliable_of(f),
            strippable,
        }
    }

    /// A category set chosen deterministically from the input bytes.
    pub fn custom_names(data: &[u8]) -> Vec<&'static str> {
        let mut m: u16 = 0x5A5A;
        for b in data {
            m = m.rotate_left(5) ^ u16::from(*b);
        }
        H_ALL
            .iter()
            .enumerate()
            .filter(|(i, _)| m & (1u16 << i) != 0)
            .map(|(_, n)| *n)
            .collect()
    }

    /// The six cases for one audit.
    pub fn preview_input(data: &[u8], a: &FileAudit<'_>, f: &Facts) -> PreviewInput {
        use exif_core::audit::{preview, Category};
        use exif_core::{StripPolicy, StripSpec};
        // The trailer model comes from the harness's own framing of `data`.
        let trailer = rederive_trailer(data);
        let mut cases = Vec::new();
        for (i, (label, names)) in H_PRESETS.iter().enumerate() {
            let policy = StripPolicy::PRESETS[i];
            cases.push(CaseF {
                label: label.to_string(),
                got: preview_flat(&preview(a, policy)),
                want: h_want(f, &trailer, names),
            });
        }
        let names = custom_names(data);
        let spec = Category::ALL
            .into_iter()
            .filter(|c| names.contains(&format!("{c:?}").as_str()))
            .fold(StripSpec::none(), |s, c| s.include(c));
        cases.push(CaseF {
            label: "custom".to_string(),
            got: preview_flat(&preview(a, StripPolicy::Custom(spec))),
            want: h_want(f, &trailer, &names),
        });
        PreviewInput {
            findings: f.findings.iter().map(|x| x.category.clone()).collect(),
            clean: f.health.clean,
            truncated: f.health.truncated,
            strippable: strippable_kind(&f.kind),
            cases,
        }
    }

    /// Lengths, counts sum, residual equals kept plus kept-unread; the counts
    /// are the tally of the dispositions (both directions).
    fn p_shape(inp: &PreviewInput) -> Result<(), String> {
        for c in &inp.cases {
            tick(1);
            let g = &c.got;
            if g.dispositions.len() != inp.findings.len() {
                return Err(format!(
                    "{}: {} dispositions for {} findings",
                    c.label,
                    g.dispositions.len(),
                    inp.findings.len()
                ));
            }
            let (mut r, mut k, mut u) = (0usize, 0usize, 0usize);
            for d in &g.dispositions {
                tick(1);
                match d.as_str() {
                    "removed" => r += 1,
                    "kept" => k += 1,
                    "kept_unread" => u += 1,
                    other => return Err(format!("{}: unknown disposition {other}", c.label)),
                }
            }
            if (g.removed, g.kept, g.kept_unread) != (r, k, u) {
                return Err(format!(
                    "{}: counts ({}, {}, {}) but the dispositions tally ({r}, {k}, {u})",
                    c.label, g.removed, g.kept, g.kept_unread
                ));
            }
            if g.removed + g.kept + g.kept_unread != inp.findings.len() {
                return Err(format!("{}: counts do not sum to the findings", c.label));
            }
            if g.residual != g.kept + g.kept_unread {
                return Err(format!(
                    "{}: residual {} is not kept + kept_unread",
                    c.label, g.residual
                ));
            }
        }
        Ok(())
    }

    /// Every disposition equals the re-derived one; an expected `removed` that
    /// is missing and an unexpected `removed` both fail, and the same for
    /// `kept_unread`.
    fn p_dispositions(inp: &PreviewInput) -> Result<(), String> {
        for c in &inp.cases {
            if c.got.dispositions.len() != c.want.dispositions.len() {
                return Err(format!("{}: disposition count differs", c.label));
            }
            for (n, (g, w)) in c
                .got
                .dispositions
                .iter()
                .zip(&c.want.dispositions)
                .enumerate()
            {
                tick(1);
                if g == w {
                    continue;
                }
                for kind in ["removed", "kept_unread"] {
                    if w == kind {
                        return Err(format!(
                            "{}: finding {n}: expected {kind}, got {g}",
                            c.label
                        ));
                    }
                    if g == kind {
                        return Err(format!(
                            "{}: finding {n}: unexpected {kind} (want {w})",
                            c.label
                        ));
                    }
                }
                return Err(format!("{}: finding {n}: got {g}, want {w}", c.label));
            }
        }
        Ok(())
    }

    /// Removed non-decreasing, residual non-increasing along the five presets;
    /// `everything` leaves nothing.
    fn p_nesting(inp: &PreviewInput) -> Result<(), String> {
        let presets = &inp.cases[..H_PRESETS.len().min(inp.cases.len())];
        for pair in presets.windows(2) {
            tick(1);
            if pair[0].got.removed > pair[1].got.removed {
                return Err(format!(
                    "removed shrinks from {} ({}) to {} ({})",
                    pair[0].label, pair[0].got.removed, pair[1].label, pair[1].got.removed
                ));
            }
            if pair[0].got.residual < pair[1].got.residual {
                return Err(format!(
                    "residual grows from {} ({}) to {} ({})",
                    pair[0].label, pair[0].got.residual, pair[1].label, pair[1].got.residual
                ));
            }
        }
        // DEC-020: the writer refuses this container, so no preset removes
        // anything and every finding stays.
        if !inp.strippable {
            for c in presets {
                tick(1);
                if c.got.removed != 0 || c.got.residual != inp.findings.len() {
                    return Err(format!(
                        "{}: a container the writer refuses removed {} and left {} of {}",
                        c.label,
                        c.got.removed,
                        c.got.residual,
                        inp.findings.len()
                    ));
                }
            }
            return Ok(());
        }
        if let Some(last) = presets.last() {
            tick(1);
            if last.got.residual != 0 || last.got.residual_sev.is_some() {
                return Err(format!(
                    "everything leaves residual {} / {:?}",
                    last.got.residual, last.got.residual_sev
                ));
            }
        }
        Ok(())
    }

    /// Residual severity per rule 4 (re-derived), and `reliable` iff the audit
    /// is clean and not truncated (both directions).
    fn p_residual_and_reliable(inp: &PreviewInput) -> Result<(), String> {
        for c in &inp.cases {
            tick(1);
            if c.got.residual_sev != c.want.residual_sev {
                return Err(format!(
                    "{}: residual severity {:?}, want {:?}",
                    c.label, c.got.residual_sev, c.want.residual_sev
                ));
            }
            let reliable = inp.strippable && inp.clean && !inp.truncated;
            if c.got.reliable != reliable {
                return Err(format!(
                    "{}: reliable is {}, strippable && clean && !truncated is {reliable}",
                    c.label, c.got.reliable
                ));
            }
            if c.got.strippable != inp.strippable || c.want.strippable != inp.strippable {
                return Err(format!(
                    "{}: strippable is {} (want {}), the kind says {}",
                    c.label, c.got.strippable, c.want.strippable, inp.strippable
                ));
            }
            // Without truncation the severity is the maximum over the
            // dispositions the library itself reported as not removed.
            if !inp.truncated {
                let mut m: Option<&'static str> = None;
                for (cat, d) in inp.findings.iter().zip(&c.got.dispositions) {
                    tick(1);
                    if d != "removed" {
                        let s = severity_of(cat);
                        if m.is_none_or(|x| rank(x) < rank(s)) {
                            m = Some(s);
                        }
                    }
                }
                if c.got.residual_sev.as_deref() != m {
                    return Err(format!(
                        "{}: residual severity {:?} is not the maximum over the kept findings ({m:?})",
                        c.label, c.got.residual_sev
                    ));
                }
            }
        }
        Ok(())
    }

    type PreviewGuard = fn(&PreviewInput) -> Result<(), String>;

    /// The preview guards, by name. Each one runs alone through
    /// [`run_preview_guard`].
    pub const PREVIEW_GUARDS: [(&str, PreviewGuard); 4] = [
        ("preview_shape", p_shape),
        ("preview_dispositions", p_dispositions),
        ("preview_nesting", p_nesting),
        ("preview_residual_and_reliable", p_residual_and_reliable),
    ];

    /// Run ONE preview guard by name.
    pub fn run_preview_guard(name: &str, inp: &PreviewInput) -> Result<(), String> {
        let guard = PREVIEW_GUARDS
            .iter()
            .find(|g| g.0 == name)
            .unwrap_or_else(|| panic!("no preview guard named {name}"));
        (guard.1)(inp)
    }

    /// Every preview guard that fails, with its message.
    pub fn preview_violations(inp: &PreviewInput) -> Vec<(&'static str, String)> {
        PREVIEW_GUARDS
            .iter()
            .filter_map(|(name, g)| g(inp).err().map(|m| (*name, m)))
            .collect()
    }

    /// Every guard, by name. Each one runs alone through [`run_guard`].
    pub const GUARDS: [(&str, Guard); 12] = [
        ("kind", g_kind),
        ("unsupported", g_unsupported),
        ("caps", g_caps),
        ("indices", g_indices),
        ("category_shape", g_category_shape),
        ("inventory", g_inventory),
        ("findings", g_findings),
        ("gps_iff", g_gps_iff),
        ("thumbnail", g_thumbnail),
        ("embedded", g_embedded),
        ("health", g_health),
        ("max_severity", g_max),
    ];

    /// Run ONE guard by name.
    pub fn run_guard(name: &str, data: &[u8], got: &Facts, want: &Facts) -> Result<(), String> {
        let guard = GUARDS
            .iter()
            .find(|g| g.0 == name)
            .unwrap_or_else(|| panic!("no guard named {name}"));
        (guard.1)(data, got, want)
    }

    /// Every guard that fails, with its message.
    pub fn violations(data: &[u8], got: &Facts, want: &Facts) -> Vec<(&'static str, String)> {
        GUARDS
            .iter()
            .filter_map(|(name, g)| g(data, got, want).err().map(|m| (*name, m)))
            .collect()
    }

    /// The harness body: `audit` returns, is deterministic, and satisfies
    /// every guard.
    pub fn check(data: &[u8]) {
        let a = audit(data);
        let got = facts(&a);
        let again = facts(&audit(data));
        assert!(got == again, "audit is not deterministic");
        // A HEIC with more counted boxes than its issue list holds (an input
        // over 8 KB) cannot be re-derived from the public API: the library's
        // answer is checked for determinism only.
        if let Some((listed, counted)) = heic_counted_boxes_listed(data) {
            if listed != counted {
                return;
            }
        }
        let want = rederive(data);
        let bad = violations(data, &got, &want);
        assert!(bad.is_empty(), "audit invariants violated: {bad:?}");
        // SPEC-014: the policy preview over this audit.
        let pin = preview_input(data, &a, &got);
        let bad = preview_violations(&pin);
        assert!(bad.is_empty(), "preview invariants violated: {bad:?}");
    }
}
