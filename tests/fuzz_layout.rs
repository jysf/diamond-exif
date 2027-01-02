//! Layout and seed checks for the `tiff_ifd` fuzz target (SPEC-006, DEC-004).
//! std only. The target itself needs nightly; these tests run on stable and
//! catch the regressions that do not need a fuzzer: a fuzz crate that leaked
//! into the library graph, a `.gitignore` that swallows the seeds, a seed that
//! went missing, or a seed that makes the parser panic.

use std::fs;
use std::path::PathBuf;

// SPEC-019: the synthetic real-world shapes, to compare the committed `shape-*`
// seeds with the builders byte for byte.
#[path = "support/oracle_tiff.rs"]
mod oracle_tiff;
#[path = "support/real_shapes.rs"]
mod real_shapes;
// SPEC-020: the strip fixtures, for the `rewrite_jpeg` harness plants and seeds.
#[path = "support/strip_shapes.rs"]
mod strip_shapes;
// SPEC-021: the Exif entry fixtures and leak inputs.
#[path = "support/exif_layout.rs"]
mod exif_layout;
#[path = "support/exif_records.rs"]
mod exif_records;

use exif_core::jpeg::{Jpeg, SegmentKind, MAX_JPEG_ISSUES, MAX_JPEG_SEGMENTS};
use exif_core::tiff::{Container, Entry, IfdKind, MAX_IFDS, MAX_ISSUES, MAX_TAG_VALUES};
use exif_core::Error;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

/// Every `IfdKind`, mirrored from the fuzz target.
const ALL_KINDS: [IfdKind; 7] = [
    IfdKind::Ifd0,
    IfdKind::Ifd1,
    IfdKind::Chain,
    IfdKind::Sub,
    IfdKind::Exif,
    IfdKind::Gps,
    IfdKind::Interop,
];

/// Seed names are fixed by `examples/fuzz_seeds.rs`.
const SEEDS: [&str; 29] = [
    "valid-le",
    "valid-be",
    "subifd",
    "chain",
    "truncated-header",
    "ifd0-offset-zero",
    "entry-count-past-eof",
    "payload-past-eof",
    "count-overflow",
    "self-cycle",
    "two-hop-cycle",
    "deep-nesting",
    "corrupt-subifd",
    "malformed-subifds-tag",
    "depth-limit-exact",
    "exif-gps-interop",
    "gps-past-eof-exif-ok",
    "exif-points-at-ifd0",
    "pointer-bad-count",
    "subifds-count-over-cap",
    "leaf-next-word",
    "ascii-shapes",
    "signed-and-float",
    "ascii-count-past-eof",
    "chain-be",
    "count-overflow-be",
    "next-past-eof",
    "payload-past-eof-be",
    "subifd-be",
];

/// JPEG seed names are fixed by `examples/fuzz_seeds.rs`.
const JPEG_SEEDS: [&str; 45] = [
    // SPEC-040: the eight JFIF thumbnail shapes (DEC-012 amendment of
    // 2026-11-24).
    "jfif-thumbnail",
    "jfif-thumbnail-short",
    "jfif-thumbnail-declared-no-data",
    "jfif-thumbnail-extra-bytes",
    "jfif-zero-size-with-text",
    "jfif-header-cut-short",
    "jfif-two-segments",
    "jfif-after-exif-version-2",
    "minimal",
    "soi-only",
    "fill-bytes",
    "app1-len-0",
    "app1-len-1",
    "app1-len-2",
    "app1-len-ffff",
    "app1-past-eof",
    "exif-and-xmp",
    "extended-xmp-pair",
    "stray-bytes",
    "ff00-stray",
    "no-sos",
    "sos-no-eoi",
    "progressive-two-scans",
    "trailer-after-eoi",
    "app-after-scan",
    "many-segments",
    "many-ff00",
    "icc-iptc-jumbf",
    "signatures-under-wrong-marker",
    // SPEC-010: Exif hand-off and located regions.
    "exif-in-jpeg",
    "two-exif",
    "exif-bad-tiff",
    "exif-after-scan",
    "xmp-and-extended-xmp",
    "extended-xmp-short",
    "icc-chunks-ok",
    "icc-chunks-mismatch",
    "iptc-8bim",
    "iptc-truncated-resource",
    "jumbf-header",
    "jumbf-short",
    "seventeen-exif",
    // SPEC-011: DEC-007 and the SPEC-010 verify gap I1.
    "exif-sixth-byte-nonzero",
    "exif-five-byte-payload",
    "icc-seq-zero",
];

/// The 63 seeds that existed before SPEC-011 (29 `tiff_ifd` + 34
/// `jpeg_segments`): `(target, name, length, FNV-1a 64 of the bytes)`, taken
/// from the committed files before SPEC-011 changed anything. Regenerating the
/// seeds must leave every one of them byte-identical (std has no stable hash
/// API with fixed output, so FNV-1a is computed by hand below).
const PRE_SPEC_011_SEEDS: [(&str, &str, usize, u64); 63] = [
    ("tiff_ifd", "ascii-count-past-eof", 79, 0xf9fb168ecf63c873),
    ("tiff_ifd", "ascii-shapes", 161, 0x40686d2b31db9f20),
    ("tiff_ifd", "chain", 62, 0x5103cafa5ffe6da1),
    ("tiff_ifd", "chain-be", 62, 0x0e7a1e63dbe9517d),
    ("tiff_ifd", "corrupt-subifd", 38, 0x8dad61eefdeaa933),
    ("tiff_ifd", "count-overflow", 86, 0x0ca614f0bde8ce1c),
    ("tiff_ifd", "count-overflow-be", 86, 0x46a5d940e364b10e),
    ("tiff_ifd", "deep-nesting", 356, 0x86bc5a943f3da84d),
    ("tiff_ifd", "depth-limit-exact", 266, 0x2d1ea0dcff4e5a83),
    ("tiff_ifd", "entry-count-past-eof", 13, 0x78590c388acc9606),
    ("tiff_ifd", "exif-gps-interop", 116, 0x662b025c31b0e761),
    ("tiff_ifd", "exif-points-at-ifd0", 38, 0xbd387c33c1a06741),
    ("tiff_ifd", "gps-past-eof-exif-ok", 68, 0xc46df5c8bc378c6b),
    ("tiff_ifd", "ifd0-offset-zero", 8, 0x432d45b4d7c255d5),
    ("tiff_ifd", "leaf-next-word", 74, 0x85063aa66064a89b),
    ("tiff_ifd", "malformed-subifds-tag", 56, 0xb547aa14c20643ba),
    ("tiff_ifd", "next-past-eof", 26, 0x802bbf014b971d79),
    ("tiff_ifd", "payload-past-eof", 50, 0x24228b3502290f30),
    ("tiff_ifd", "payload-past-eof-be", 50, 0xb936734a88d49c7a),
    ("tiff_ifd", "pointer-bad-count", 50, 0x41444d715968b875),
    ("tiff_ifd", "self-cycle", 26, 0x7e9d0243fc17108b),
    ("tiff_ifd", "signed-and-float", 226, 0xc64c538111f83ebb),
    ("tiff_ifd", "subifd", 82, 0x6f3e5be266b40257),
    ("tiff_ifd", "subifd-be", 82, 0xb367930d24976e8b),
    ("tiff_ifd", "subifds-count-over-cap", 38, 0x29ca58ae79ebcb95),
    ("tiff_ifd", "truncated-header", 5, 0x50e0a90335f50b17),
    ("tiff_ifd", "two-hop-cycle", 68, 0xba54c41e6b2198b3),
    ("tiff_ifd", "valid-be", 126, 0xd14e46fc095cffa9),
    ("tiff_ifd", "valid-le", 126, 0x80fe123345fe5215),
    ("jpeg_segments", "app-after-scan", 39, 0x3c0b74c4ea41965e),
    ("jpeg_segments", "app1-len-0", 24, 0xa71f9b333b778368),
    ("jpeg_segments", "app1-len-1", 24, 0xd3cb0a5e7ebf3f1f),
    ("jpeg_segments", "app1-len-2", 18, 0x03f1c23d02e437f0),
    ("jpeg_segments", "app1-len-ffff", 65551, 0xc760bd59985fc432),
    ("jpeg_segments", "app1-past-eof", 16, 0xf7f17c5736b2e083),
    ("jpeg_segments", "exif-after-scan", 148, 0x10ad14693c9e9c6b),
    ("jpeg_segments", "exif-and-xmp", 84, 0xadb9ce26dd6e2b38),
    ("jpeg_segments", "exif-bad-tiff", 32, 0xb11d03c3f7ca9288),
    ("jpeg_segments", "exif-in-jpeg", 148, 0x7c21afba5dea8c89),
    (
        "jpeg_segments",
        "extended-xmp-pair",
        149,
        0x8768c0104678fa1d,
    ),
    (
        "jpeg_segments",
        "extended-xmp-short",
        171,
        0xc2fb6f7d331f2226,
    ),
    ("jpeg_segments", "ff00-stray", 28, 0x329ecc00b7b39d86),
    ("jpeg_segments", "fill-bytes", 35, 0x0c6af3c3636b50db),
    (
        "jpeg_segments",
        "icc-chunks-mismatch",
        77,
        0xcf9d799ac0d0f1e6,
    ),
    ("jpeg_segments", "icc-chunks-ok", 61, 0xd70da14137a10c3a),
    ("jpeg_segments", "icc-iptc-jumbf", 73, 0xbe84bb0a5f3b3ec3),
    ("jpeg_segments", "iptc-8bim", 68, 0xc12b2f98a1b99274),
    (
        "jpeg_segments",
        "iptc-truncated-resource",
        61,
        0xd533a41f8b100bb4,
    ),
    ("jpeg_segments", "jumbf-header", 30, 0xbca67c1eeca4ff73),
    ("jpeg_segments", "jumbf-short", 25, 0xb3cae112b487977c),
    ("jpeg_segments", "many-ff00", 2202, 0x1a0b709fa81c45f2),
    ("jpeg_segments", "many-segments", 16414, 0xc675c75e5ea8ad5e),
    ("jpeg_segments", "minimal", 68, 0x47af3ff740559a4a),
    ("jpeg_segments", "no-sos", 28, 0x1bdded91eb609b96),
    (
        "jpeg_segments",
        "progressive-two-scans",
        55,
        0xd126899024ddea18,
    ),
    ("jpeg_segments", "seventeen-exif", 2173, 0x6e50da0b2ab0c175),
    (
        "jpeg_segments",
        "signatures-under-wrong-marker",
        168,
        0xe0544e0816d47269,
    ),
    ("jpeg_segments", "soi-only", 2, 0x0a99ee07b6f68642),
    ("jpeg_segments", "sos-no-eoi", 19, 0x0e30d944ac162394),
    ("jpeg_segments", "stray-bytes", 34, 0xcaad01d80bb242c1),
    ("jpeg_segments", "trailer-after-eoi", 36, 0x10a1ad72a76b0149),
    ("jpeg_segments", "two-exif", 277, 0x546b67de32768525),
    (
        "jpeg_segments",
        "xmp-and-extended-xmp",
        228,
        0x7cd5037ca5f8982e,
    ),
];

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[test]
fn the_existing_63_seeds_are_byte_identical() {
    assert_eq!(PRE_SPEC_011_SEEDS.len(), 63);
    for (target, name, len, hash) in PRE_SPEC_011_SEEDS {
        let path = root().join("fuzz/seeds").join(target).join(name);
        let bytes = fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(bytes.len(), len, "{target}/{name}: length");
        assert_eq!(fnv1a_64(&bytes), hash, "{target}/{name}: contents changed");
    }
    // And nothing but the three SPEC-011 seeds was added (the three SPEC-017
    // `tiff_ifd` seeds make 32 and the four SPEC-066 ones 36;
    // `new_tiff_seeds_have_the_shapes_they_claim`).
    let count = |t: &str| {
        fs::read_dir(root().join("fuzz/seeds").join(t))
            .unwrap_or_else(|e| panic!("{t}: {e}"))
            .count()
    };
    assert_eq!(count("tiff_ifd"), 36);
    // 37 + the 15 `shape-*` seeds SPEC-019 added (none of the 37 changed) + the
    // 8 `jfif-*` seeds SPEC-040 added.
    assert_eq!(count("jpeg_segments"), 37 + 8 + SHAPE_SEEDS.len());
}

#[test]
fn fuzz_crate_is_separate_and_licensed() {
    let fuzz = read("fuzz/Cargo.toml");
    assert!(
        fuzz.contains("license = \"MIT OR Apache-2.0\""),
        "fuzz/Cargo.toml needs a license field (a missing one is an ERROR to cargo-deny)"
    );
    assert!(
        fuzz.contains("name = \"tiff_ifd\""),
        "fuzz/Cargo.toml must declare the tiff_ifd bin"
    );
    assert!(
        fuzz.contains("name = \"jpeg_segments\""),
        "fuzz/Cargo.toml must declare the jpeg_segments bin"
    );
    assert!(
        root().join("fuzz/fuzz_targets/jpeg_segments.rs").is_file(),
        "the jpeg_segments target source is missing"
    );
    assert!(
        fuzz.contains("libfuzzer-sys"),
        "fuzz crate must depend on libfuzzer-sys"
    );
    let root_manifest = read("Cargo.toml");
    assert!(
        !root_manifest.contains("libfuzzer-sys"),
        "libfuzzer-sys must stay out of the root manifest (DEC-002, DEC-004)"
    );
}

#[test]
fn fuzz_gitignore_keeps_seeds_and_ignores_corpus() {
    let ignore = read("fuzz/.gitignore");
    let lines: Vec<&str> = ignore.lines().map(str::trim).collect();
    for needed in ["corpus", "artifacts"] {
        assert!(
            lines.iter().any(|l| l.trim_end_matches('/') == needed),
            "fuzz/.gitignore must ignore {needed}"
        );
    }
    assert!(
        !lines.iter().any(|l| l.contains("seeds")),
        "fuzz/.gitignore must not ignore seeds"
    );
}

#[test]
fn seeds_are_committed_and_cover_the_hostile_shapes() {
    let dir = root().join("fuzz/seeds/tiff_ifd");
    for name in SEEDS {
        let path = dir.join(name);
        assert!(path.is_file(), "missing seed {}", path.display());
    }
}

/// Whether `inner` lies wholly inside `outer` (empty slices included).
fn lies_inside(outer: &[u8], inner: &[u8]) -> bool {
    let (o, i) = (outer.as_ptr_range(), inner.as_ptr_range());
    i.start >= o.start && i.end <= o.end
}

/// `r` is the type-gate error for `entry` (and nothing else is).
fn is_type_gate<T>(r: &Result<T, Error>, entry: &Entry) -> bool {
    matches!(
        r,
        Err(Error::UnexpectedFieldType { tag, field_type })
            if *tag == entry.tag() && *field_type == entry.field_type()
    )
}

/// Every reader on one entry, with the SPEC-004/SPEC-007 invariants. Each rule
/// that is an iff is asserted in both directions, so a constant-true or
/// constant-false reader fails one of them.
fn check_entry(data: &[u8], container: &Container, entry: &Entry) {
    let ty = entry.field_type();
    let _ = entry.byte_len();
    let payload = container.payload(entry);

    let uints = container.uints(entry);
    let urationals = container.urationals(entry);
    let srationals = container.srationals(entry);
    let ascii = container.ascii(entry);
    let sints = container.sints(entry);
    let floats = container.floats(entry);

    // Type gate: UnexpectedFieldType iff the type is outside the reader's set.
    // The sets are written out here, independent of the library's own gates.
    assert_eq!(
        is_type_gate(&uints, entry),
        !matches!(ty, 1 | 3 | 4 | 7 | 13),
        "uints type gate, type {ty}"
    );
    assert_eq!(
        is_type_gate(&urationals, entry),
        ty != 5,
        "urationals type gate, type {ty}"
    );
    assert_eq!(
        is_type_gate(&srationals, entry),
        ty != 10,
        "srationals type gate, type {ty}"
    );
    assert_eq!(
        is_type_gate(&ascii, entry),
        ty != 2,
        "ascii type gate, type {ty}"
    );
    assert_eq!(
        is_type_gate(&sints, entry),
        !matches!(ty, 6 | 8 | 9),
        "sints type gate, type {ty}"
    );
    assert_eq!(
        is_type_gate(&floats, entry),
        !matches!(ty, 11 | 12),
        "floats type gate, type {ty}"
    );

    // Length: an Ok result has exactly `count` values.
    let count = usize::try_from(entry.count()).unwrap_or(usize::MAX);
    if let Ok(v) = &uints {
        assert_eq!(v.len(), count, "uints length");
    }
    if let Ok(v) = &sints {
        assert_eq!(v.len(), count, "sints length");
    }
    if let Ok(v) = &floats {
        assert_eq!(v.len(), count, "floats length");
    }

    // ASCII is Ok iff the type is ASCII, the count is within the cap and the
    // payload resolves.
    assert_eq!(
        ascii.is_ok(),
        ty == 2 && count <= MAX_TAG_VALUES && payload.is_ok(),
        "ascii Ok iff type, cap and payload"
    );

    if let (Ok(a), Ok(p)) = (&ascii, &payload) {
        let text = a.as_bytes();
        let rest = a.rest();
        // Partition: text, the NUL if any, then rest cover the payload.
        assert_eq!(
            text.len() + usize::from(a.is_terminated()) + rest.len(),
            p.len(),
            "ascii partition"
        );
        assert!(!text.contains(&0), "NUL inside ascii text");
        // Terminated iff the payload contains a NUL, and it sits right after
        // the text.
        assert_eq!(a.is_terminated(), p.contains(&0), "terminated iff NUL");
        if a.is_terminated() {
            assert_eq!(p.get(text.len()), Some(&0), "NUL not at end of text");
        } else {
            assert!(rest.is_empty(), "unterminated but rest is not empty");
        }
        // Zero-copy: both parts lie inside the input, and are the payload's
        // own bytes (text first, rest after the NUL).
        assert!(lies_inside(data, text), "ascii text escapes the input");
        assert!(lies_inside(data, rest), "ascii rest escapes the input");
        assert_eq!(text.as_ptr(), p.as_ptr(), "text is not the payload start");
        assert_eq!(
            rest.as_ptr(),
            p.as_ptr()
                .wrapping_add(text.len() + usize::from(a.is_terminated())),
            "rest is not right after the text"
        );
        assert_eq!(p.get(..text.len()), Some(text));
        // to_str is Ok iff the text is UTF-8; the lossy form never panics.
        assert_eq!(
            a.to_str().is_ok(),
            core::str::from_utf8(text).is_ok(),
            "to_str iff UTF-8"
        );
        let lossy = a.to_string_lossy();
        if let Ok(s) = a.to_str() {
            assert_eq!(lossy, s, "lossy differs on valid UTF-8");
        }
    }
}

/// The harness contract from `fuzz/fuzz_targets/tiff_ifd.rs`, run once on a
/// plain input. Any `Err` is fine; a panic or a broken invariant is the failure.
fn exercise(data: &[u8]) {
    let strict = Container::parse_strict(data);
    let container = match Container::parse(data) {
        Ok(container) => container,
        Err(error) => {
            // Fatal input: both entry points must say the same thing.
            assert_eq!(strict.err(), Some(error));
            return;
        }
    };

    // Differential: strict is Ok iff the walk was clean, else the first issue.
    match strict {
        Ok(_) => assert!(container.is_clean(), "strict Ok but issues present"),
        Err(error) => {
            assert!(!container.is_clean(), "strict Err but is_clean");
            let first = container
                .issues()
                .first()
                .expect("strict Err needs an issue");
            assert_eq!(&error, first.error());
        }
    }

    // Containment: every recorded IFD lies fully inside the input. An IFD whose
    // next-IFD word is missing (SPEC-066, DEC-001) carries exactly one
    // `NextIfdPointerMissing` issue, ends at the data end with 0 or 2 bytes of
    // the word, chains nowhere and has no next-word offset; every other IFD
    // has none of these.
    for (i, ifd) in container.ifds().iter().enumerate() {
        let range = ifd.table_range().expect("an IFD offset fits usize");
        assert!(range.end <= data.len(), "an IFD escapes the input");
        let missing: Vec<&exif_core::Error> = container
            .issues()
            .iter()
            .filter(|issue| issue.from_ifd() == i)
            .map(|issue| issue.error())
            .filter(|e| matches!(e, exif_core::Error::NextIfdPointerMissing { .. }))
            .collect();
        assert!(missing.len() <= 1, "two missing-word issues for one IFD");
        assert_eq!(
            ifd.next_at().is_none(),
            missing.len() == 1,
            "next_at is None iff the word is missing"
        );
        if let Some(exif_core::Error::NextIfdPointerMissing { at, len }) = missing.first() {
            assert!(*len == 0 || *len == 2, "missing word of {len} bytes");
            assert_eq!(ifd.next(), 0, "a missing word chains nowhere");
            assert_eq!(range.end, data.len(), "a missing word ends the data");
            assert_eq!(at + len, data.len(), "the word starts at the table end");
        }
    }

    // Bounds.
    assert!(container.ifds().len() <= MAX_IFDS);
    assert!(container.issues().len() <= MAX_ISSUES);
    for issue in container.issues() {
        assert!(issue.from_ifd() < container.ifds().len());
        let _ = (issue.error(), issue.link(), issue.offset());
        assert!(!issue.to_string().is_empty());
    }

    // The attempt budget halts the walk, so TooManyIfds is always the last
    // issue (iff-style: present implies last, and a non-last one is a bug).
    let halts = container
        .issues()
        .iter()
        .enumerate()
        .filter(|(_, i)| matches!(i.error(), exif_core::Error::TooManyIfds { .. }))
        .map(|(idx, _)| idx)
        .collect::<Vec<usize>>();
    assert!(halts.len() <= 1, "more than one TooManyIfds");
    if let Some(idx) = halts.first() {
        assert_eq!(
            *idx + 1,
            container.issues().len(),
            "issue recorded after halt"
        );
    }

    // Kinds and parents (DEC-005). Each rule is an iff where one exists, so a
    // constant-true or constant-false labeller fails in one direction.
    for (i, ifd) in container.ifds().iter().enumerate() {
        // Only the first IFD is IFD0, and it is always IFD0.
        assert_eq!(
            ifd.kind() == IfdKind::Ifd0,
            i == 0,
            "Ifd0 kind iff first IFD"
        );
        // Top-level chain kinds have no parent; every other kind has one.
        let top_level = matches!(ifd.kind(), IfdKind::Ifd0 | IfdKind::Ifd1 | IfdKind::Chain);
        assert_eq!(top_level, ifd.parent().is_none(), "top-level iff no parent");
        let Some(parent_index) = ifd.parent() else {
            assert_eq!(ifd.depth(), 0, "a top-level IFD is depth 0");
            continue;
        };
        // The parent was recorded before its child.
        assert!(parent_index < i, "parent index is not earlier");
        let parent = &container.ifds()[parent_index];
        assert_eq!(ifd.depth(), parent.depth() + 1, "child depth is parent + 1");
        match ifd.kind() {
            // Interop only ever hangs off an Exif IFD.
            IfdKind::Interop => assert_eq!(parent.kind(), IfdKind::Exif),
            // Exif and GPS hang off a top-level or Sub IFD, never a leaf kind.
            IfdKind::Exif | IfdKind::Gps => assert!(!matches!(
                parent.kind(),
                IfdKind::Exif | IfdKind::Gps | IfdKind::Interop
            )),
            _ => {}
        }
        // Converse: an Exif parent only has Interop or Sub children, and
        // GPS / Interop parents only Sub children (leaf kinds do not chain).
        match parent.kind() {
            IfdKind::Exif => assert!(matches!(ifd.kind(), IfdKind::Interop | IfdKind::Sub)),
            IfdKind::Gps | IfdKind::Interop => assert_eq!(ifd.kind(), IfdKind::Sub),
            _ => {}
        }
    }
    // `ifd_of_kind` is the first IFD of the kind, and `None` iff there is none.
    for kind in ALL_KINDS {
        let scan = container.ifds().iter().find(|ifd| ifd.kind() == kind);
        match (container.ifd_of_kind(kind), scan) {
            (Some(a), Some(b)) => assert!(core::ptr::eq(a, b), "ifd_of_kind is not the first"),
            (None, None) => {}
            _ => panic!("ifd_of_kind disagrees with a linear scan"),
        }
    }

    for ifd in container.ifds() {
        for entry in ifd.entries() {
            check_entry(data, &container, entry);
        }
    }
    if let Some(ifd0) = container.ifd0() {
        for tag in [256, 257, 258, 274, 330, 0xFFFF] {
            let _ = container.scalar(ifd0, tag);
            let _ = container.values(ifd0, tag);
        }
    }
}

#[test]
fn every_seed_parses_or_errors_without_panicking() {
    let dir = root().join("fuzz/seeds/tiff_ifd");
    let mut seen = 0;
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
    {
        let path = entry.expect("dir entry").path();
        let data =
            fs::read(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        exercise(&data);
        seen += 1;
    }
    assert!(
        seen >= SEEDS.len(),
        "expected at least {} seeds, saw {seen}",
        SEEDS.len()
    );
}

#[test]
fn jpeg_seeds_are_committed() {
    let dir = root().join("fuzz/seeds/jpeg_segments");
    for name in JPEG_SEEDS {
        let path = dir.join(name);
        assert!(path.is_file(), "missing seed {}", path.display());
    }
}

#[test]
fn every_jpeg_seed_walks_without_panicking() {
    let dir = root().join("fuzz/seeds/jpeg_segments");
    let mut seen = 0;
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
    {
        let path = entry.expect("dir entry").path();
        let data =
            fs::read(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        exercise_jpeg(&data);
        seen += 1;
    }
    assert!(
        seen >= JPEG_SEEDS.len(),
        "expected at least {} seeds, saw {seen}",
        JPEG_SEEDS.len()
    );
}

/// Each SPEC-010 seed has the shape its name promises, so a seed that stopped
/// reaching its code path fails here rather than silently going stale.
#[test]
fn spec_010_seeds_have_the_shapes_they_claim() {
    use exif_core::jpeg::{self, Region};
    let dir = root().join("fuzz/seeds/jpeg_segments");
    let load = |name: &str| fs::read(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
    let issues = |m: &jpeg::JpegMetadata<'_>| -> Vec<Error> {
        m.jpeg_issues().iter().map(|i| i.error().clone()).collect()
    };

    let d = load("exif-in-jpeg");
    let m = jpeg::read(&d).unwrap();
    assert!(m.is_clean() && m.exif().is_some());
    assert_eq!(m.exif().unwrap().ifds().len(), 3);

    let d = load("two-exif");
    let m = jpeg::read(&d).unwrap();
    assert_eq!(m.exif_blocks().len(), 2);
    assert!(matches!(issues(&m)[..], [Error::ExtraExif { .. }]));

    let d = load("exif-bad-tiff");
    let m = jpeg::read(&d).unwrap();
    assert!(m.exif().is_none() && m.exif_blocks()[0].container().is_err());

    let d = load("exif-after-scan");
    let m = jpeg::read(&d).unwrap();
    assert!(m.jpeg().segments()[1].after_scan() && m.exif().is_some());

    let d = load("xmp-and-extended-xmp");
    let m = jpeg::read(&d).unwrap();
    assert!(matches!(m.regions()[0], Region::Xmp { .. }));
    assert_eq!(
        m.regions()
            .iter()
            .filter(|r| matches!(r, Region::ExtendedXmp { .. }))
            .count(),
        2
    );

    let d = load("extended-xmp-short");
    let m = jpeg::read(&d).unwrap();
    assert_eq!(m.regions().len(), 1);
    assert!(matches!(
        issues(&m)[..],
        [Error::RegionTooShort { have: 39, .. }]
    ));

    let d = load("icc-chunks-ok");
    assert!(jpeg::read(&d).unwrap().is_clean());
    let d = load("icc-chunks-mismatch");
    let m = jpeg::read(&d).unwrap();
    // The third chunk has no room for seq/count; the aggregate comes last.
    assert!(matches!(
        issues(&m)[..],
        [
            Error::RegionTooShort {
                what: "ICC chunk header",
                ..
            },
            Error::IccChunkMismatch { .. }
        ]
    ));

    let d = load("iptc-8bim");
    let m = jpeg::read(&d).unwrap();
    assert!(m.is_clean());
    assert_eq!(m.regions().len(), 1);
    // DEC-012: the region is the segment's payload after the header.
    let body = m.regions()[0].data();
    assert!(body.starts_with(b"8BIM"));
    assert!(body.windows(5).any(|w| w == [1u8, 2, 3, 4, 5]));

    let d = load("iptc-truncated-resource");
    let m = jpeg::read(&d).unwrap();
    assert_eq!(m.regions().len(), 1);
    assert!(matches!(
        issues(&m)[..],
        [Error::RegionTooShort {
            what: "8BIM resource",
            ..
        }]
    ));

    let d = load("jumbf-header");
    let m = jpeg::read(&d).unwrap();
    assert!(matches!(
        m.regions()[0],
        Region::Jumbf {
            en: 7,
            z: 0x0102_0304,
            ..
        }
    ));
    let d = load("jumbf-short");
    let m = jpeg::read(&d).unwrap();
    assert!(m.regions().is_empty());
    assert!(matches!(
        issues(&m)[..],
        [Error::RegionTooShort {
            what: "JUMBF header",
            ..
        }]
    ));

    let d = load("seventeen-exif");
    let m = jpeg::read(&d).unwrap();
    assert_eq!(m.exif_blocks().len(), jpeg::MAX_EXIF_BLOCKS);
    assert_eq!(m.jpeg_issues().len(), 16);
}

/// The `jpeg_segments` harness contract on a few extra shapes the seeds do not
/// cover: fatal inputs and an all-`FF` run.
#[test]
fn jpeg_harness_holds_on_fatal_and_degenerate_inputs() {
    for data in [
        &[][..],
        &[0xFF][..],
        &[0x89, 0x50][..],
        &[0xFF, 0xD8, 0xFF][..],
    ] {
        exercise_jpeg(data);
    }
    exercise_jpeg(&[0xFF; 4096]);
    // A signature under the wrong marker is not that kind (the marker guard of
    // the iff), and a plain APP1 without the signature is not Exif (the
    // signature guard).
    exercise_jpeg(&[
        0xFF, 0xD8, 0xFF, 0xE2, 0x00, 0x08, b'E', b'x', b'i', b'f', 0, 0, 0xFF, 0xD9,
    ]);
    exercise_jpeg(&[0xFF, 0xD8, 0xFF, 0xE1, 0x00, 0x04, 1, 2, 0xFF, 0xD9]);
}

/// DEC-007, both directions of the iff, on the harness itself: the shared
/// `exif_by_signature` and the mirrored `expected_kind` agree with the library
/// on every case, and each case is one a six-byte rule would get wrong or one a
/// "first four bytes" rule would get wrong. A harness that only checked the
/// canonical signature would fail the first group; one that accepted any
/// `Exif` prefix would fail the second.
#[test]
fn jpeg_harness_five_byte_iff_both_directions() {
    fn jpeg_with(marker: u8, payload: &[u8]) -> Vec<u8> {
        let l = u16::try_from(payload.len() + 2).expect("short");
        let mut d = vec![0xFF, 0xD8, 0xFF, marker, (l >> 8) as u8, l as u8];
        d.extend_from_slice(payload);
        d.extend_from_slice(&[0xFF, 0xDA, 0, 8, 1, 1, 0, 0, 0x3F, 0, 0xFF, 0xD9]);
        d
    }
    let is_exif: [(&[u8], bool); 12] = [
        (b"Exif\0\0II*\0", true),
        (b"Exif\0\x01II*\0", true),
        (b"Exif\0\xFF", true),
        (b"Exif\0\0", true),
        (b"Exif\0", false),
        (b"Exif", false),
        (b"Exi", false),
        (b"", false),
        (b"Exif\x01\0II*\0", false),
        (b"Exif \0II*\0", false),
        (b"exif\0\0II*\0", false),
        (b"xExif\0\0II*\0", false),
    ];
    for (payload, expect) in is_exif {
        assert_eq!(
            metadata_invariants::exif_by_signature(0xE1, payload),
            expect,
            "{payload:?}"
        );
        let d = jpeg_with(0xE1, payload);
        let jpeg = Jpeg::parse(&d).expect("walks");
        assert_eq!(
            jpeg.segments()[0].kind() == SegmentKind::Exif,
            expect,
            "library kind of {payload:?}"
        );
        assert_eq!(
            expected_kind(0xE1, payload) == SegmentKind::Exif,
            expect,
            "harness kind of {payload:?}"
        );
        exercise_jpeg(&d);
        // The marker half of the iff: the same payload under APP2 is never Exif.
        assert!(!metadata_invariants::exif_by_signature(0xE2, payload));
        exercise_jpeg(&jpeg_with(0xE2, payload));
    }
    // A six-byte rule and a five-byte rule differ exactly on a non-zero sixth
    // byte: the case this test exists to keep.
    let six = |p: &[u8]| p.starts_with(b"Exif\0\0");
    assert!(metadata_invariants::exif_by_signature(0xE1, b"Exif\0\x01II") && !six(b"Exif\0\x01II"));
}

/// The three SPEC-011 seeds have the shapes they claim.
#[test]
fn new_seeds_have_the_shapes_they_claim() {
    use exif_core::jpeg;
    let dir = root().join("fuzz/seeds/jpeg_segments");
    let load = |name: &str| fs::read(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));

    // DEC-007: `Exif\0` + a non-zero sixth byte + a valid TIFF is an Exif block.
    let d = load("exif-sixth-byte-nonzero");
    let m = jpeg::read(&d).unwrap();
    let seg = m.jpeg().segments()[0];
    assert_eq!(seg.kind(), SegmentKind::Exif);
    assert_eq!(&seg.payload()[..6], b"Exif\0\x01");
    assert_eq!(m.exif_blocks().len(), 1);
    assert!(m.is_clean() && m.exif().is_some());

    // DEC-007: a payload of exactly `Exif\0` is not Exif.
    let d = load("exif-five-byte-payload");
    let m = jpeg::read(&d).unwrap();
    let seg = m.jpeg().segments()[0];
    assert_eq!(seg.payload(), b"Exif\0");
    assert_eq!(seg.kind(), SegmentKind::App(1));
    assert!(m.exif_blocks().is_empty() && m.is_clean());
}

/// SPEC-010 verify I1: an ICC chunk with sequence number 0 is one
/// inconsistent-set issue, naming that chunk, and nothing else.
#[test]
fn icc_seq_zero_seed_yields_one_mismatch_issue() {
    use exif_core::jpeg;
    let d = fs::read(root().join("fuzz/seeds/jpeg_segments/icc-seq-zero")).expect("seed");
    let m = jpeg::read(&d).unwrap();
    assert_eq!(m.regions().len(), 1);
    assert!(matches!(
        m.regions()[0],
        jpeg::Region::Icc {
            seq: 0,
            count: 1,
            ..
        }
    ));
    let issues: Vec<(Error, usize)> = m
        .jpeg_issues()
        .iter()
        .map(|i| (i.error().clone(), i.offset()))
        .collect();
    let at = m.jpeg().segments()[0].offset();
    assert_eq!(issues, vec![(Error::IccChunkMismatch { at }, at)]);
}

/// Every TIFF seed, wrapped as the Exif of a JPEG, satisfies the shared
/// invariants. This is where a TIFF-layer issue meets a clean JPEG layer (the
/// layered view and `is_clean`), and where a JPEG-layer issue (no EOI) meets a
/// TIFF-layer one (the issue order).
#[test]
fn every_tiff_seed_wrapped_in_a_jpeg_satisfies_the_harness() {
    let dir = root().join("fuzz/seeds/tiff_ifd");
    let mut wrapped = 0;
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
    {
        let path = entry.expect("dir entry").path();
        let tiff = fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let payload = [&b"Exif\0\0"[..], &tiff].concat();
        let Ok(len) = u16::try_from(payload.len() + 2) else {
            continue; // does not fit one segment
        };
        let mut app1 = vec![0xFF, 0xE1, (len >> 8) as u8, len as u8];
        app1.extend_from_slice(&payload);
        let sos = [0xFF, 0xDA, 0, 8, 1, 1, 0, 0, 0x3F, 0];
        // Clean around the Exif, and the same without SOS and EOI.
        let mut clean = vec![0xFF, 0xD8];
        clean.extend_from_slice(&app1);
        clean.extend_from_slice(&sos);
        clean.extend_from_slice(&[0xFF, 0xD9]);
        exercise_jpeg(&clean);
        let mut open = vec![0xFF, 0xD8];
        open.extend_from_slice(&app1);
        exercise_jpeg(&open);
        wrapped += 1;
    }
    assert!(wrapped >= SEEDS.len(), "wrapped only {wrapped} TIFF seeds");
}

/// Shapes for each guard of the SPEC-010 extraction, one guard at a time, so
/// the shared invariants see every single-guard variant a planted bug could
/// leave behind (the seeds alone overlap: several guards would catch the same
/// input). Each is a clean-walking JPEG around the given segments.
#[test]
fn jpeg_harness_holds_on_each_extraction_guard_alone() {
    fn seg(marker: u8, payload: &[u8]) -> Vec<u8> {
        let l = u16::try_from(payload.len() + 2).expect("short");
        let mut v = vec![0xFF, marker, (l >> 8) as u8, l as u8];
        v.extend_from_slice(payload);
        v
    }
    fn jpeg(segs: &[Vec<u8>]) -> Vec<u8> {
        let mut d = vec![0xFF, 0xD8];
        for s in segs {
            d.extend_from_slice(s);
        }
        d.extend_from_slice(&seg(0xDA, &[1, 1, 0, 0, 0x3F, 0]));
        d.extend_from_slice(&[0xFF, 0xD9]);
        d
    }
    let icc = |seq: u8, count: u8| seg(0xE2, &[&b"ICC_PROFILE\0"[..], &[seq, count, 9]].concat());
    // ICC: each fault alone, and the consistent orders.
    for chunks in [
        vec![(1, 2), (2, 2)],
        vec![(2, 2), (1, 2)],
        vec![(1, 2), (2, 3)], // count differs, seqs fine
        vec![(1, 3), (2, 2)], // first is the odd one out
        vec![(0, 2), (1, 2)], // seq 0 only
        vec![(1, 2), (0, 2)],
        vec![(1, 2), (3, 2)], // seq above count only
        vec![(1, 2), (1, 2)], // repeated seq only
        vec![(1, 3), (2, 3)], // count 3, two chunks
        vec![(1, 2), (2, 2), (2, 2)],
        vec![(1, 1)],
        vec![(1, 0)],
    ] {
        let segs: Vec<Vec<u8>> = chunks.iter().map(|&(s, c)| icc(s, c)).collect();
        exercise_jpeg(&jpeg(&segs));
    }
    // Extended XMP either side of the 75-byte boundary (35 + 40).
    let ext = |n: usize| {
        seg(
            0xE1,
            &[&b"http://ns.adobe.com/xmp/extension/\0"[..], &vec![5u8; n]].concat(),
        )
    };
    for n in [0, 39, 40, 41] {
        exercise_jpeg(&jpeg(&[ext(n)]));
    }
    // JUMBF and ICC headers either side of their limits.
    for n in [0, 5, 6, 7] {
        exercise_jpeg(&jpeg(&[seg(0xEB, &[&b"JP"[..], &vec![1u8; n]].concat())]));
    }
    for n in [0, 1, 2, 3] {
        exercise_jpeg(&jpeg(&[seg(
            0xE2,
            &[&b"ICC_PROFILE\0"[..], &vec![1u8; n]].concat(),
        )]));
    }
    // IPTC: name and data parity, a missing last pad, a short size, stray bytes.
    let res = |id: u16, name: &[u8], data: &[u8], pad: bool| {
        let mut v = b"8BIM".to_vec();
        v.extend_from_slice(&id.to_be_bytes());
        v.push(name.len() as u8);
        v.extend_from_slice(name);
        if (1 + name.len()) % 2 == 1 {
            v.push(0);
        }
        v.extend_from_slice(&(data.len() as u32).to_be_bytes());
        v.extend_from_slice(data);
        if pad && data.len() % 2 == 1 {
            v.push(0);
        }
        v
    };
    let ps = |body: &[u8]| seg(0xED, &[&b"Photoshop 3.0\0"[..], body].concat());
    for name in [&b""[..], b"a", b"ab", b"abc"] {
        for data in [&b""[..], b"1", b"12", b"123"] {
            let body = [res(0x0408, name, data, true), res(0x0404, name, data, true)].concat();
            exercise_jpeg(&jpeg(&[ps(&body)]));
            // The last resource without its pad byte.
            exercise_jpeg(&jpeg(&[ps(&res(0x0404, name, data, false))]));
        }
    }
    let good = res(0x0404, b"x", b"abc", true);
    for cut in 1..good.len() {
        exercise_jpeg(&jpeg(&[ps(&[
            res(0x0404, b"", b"z", true),
            good[..cut].to_vec(),
        ]
        .concat())]));
    }
    exercise_jpeg(&jpeg(&[ps(&[good.clone(), b"JUNK".to_vec()].concat())]));
    exercise_jpeg(&jpeg(&[ps(&[good.clone(), b"8B".to_vec()].concat())]));
    // Exif: signature only, junk, a second and a 17th segment.
    let exif = |tiff: &[u8]| seg(0xE1, &[&b"Exif\0\0"[..], tiff].concat());
    exercise_jpeg(&jpeg(&[exif(b"")]));
    exercise_jpeg(&jpeg(&[
        exif(b"NOPE"),
        exif(b"II*\0\x08\0\0\0\0\0\0\0\0\0"),
    ]));
    for n in [1, 2, 16, 17, 18] {
        let segs: Vec<Vec<u8>> = (0..n)
            .map(|_| exif(b"II*\0\x08\0\0\0\0\0\0\0\0\0"))
            .collect();
        exercise_jpeg(&jpeg(&segs));
    }
    // A halt: two Exif segments, then 1100 stray FF00 pairs (issue cap), and
    // 4097 short segments (segment cap). Nothing may be recorded after either.
    let mut d = vec![0xFF, 0xD8];
    d.extend_from_slice(&exif(b"II*\0\x08\0\0\0\0\0\0\0\0\0"));
    d.extend_from_slice(&exif(b"II*\0\x08\0\0\0\0\0\0\0\0\0"));
    for _ in 0..1100 {
        d.extend_from_slice(&[0xFF, 0x00]);
    }
    exercise_jpeg(&d);
    let mut d = vec![0xFF, 0xD8];
    for _ in 0..4097 {
        d.extend_from_slice(&ext(0));
    }
    exercise_jpeg(&d);
    // Not halted, with extraction issues after walker issues.
    let mut d = vec![0xFF, 0xD8, 0x00, 0x01];
    for _ in 0..50 {
        d.extend_from_slice(&ext(3));
    }
    exercise_jpeg(&d);
}

// ── the jpeg_segments harness body, mirrored from the fuzz target ───────────

/// The kind a segment must have, written out independently of the library.
fn expected_kind(marker: u8, payload: &[u8]) -> SegmentKind {
    match marker {
        0xE0 if payload.starts_with(b"JFIF\0") => SegmentKind::Jfif,
        // DEC-007: five signature bytes and at least six bytes of payload.
        0xE1 if payload.len() >= 6 && payload.starts_with(b"Exif\0") => SegmentKind::Exif,
        0xE1 if payload.starts_with(b"http://ns.adobe.com/xap/1.0/\0") => SegmentKind::Xmp,
        0xE1 if payload.starts_with(b"http://ns.adobe.com/xmp/extension/\0") => {
            SegmentKind::ExtendedXmp
        }
        0xE2 if payload.starts_with(b"ICC_PROFILE\0") => SegmentKind::Icc,
        0xED if payload.starts_with(b"Photoshop 3.0\0") => SegmentKind::Iptc,
        0xEB if payload.starts_with(b"JP") => SegmentKind::Jumbf,
        0xE0..=0xEF => SegmentKind::App(marker - 0xE0),
        0xC4 => SegmentKind::Dht,
        0xC8 | 0xCC => SegmentKind::Other(marker),
        0xC0..=0xCF => SegmentKind::Sof(marker),
        0xDB => SegmentKind::Dqt,
        0xDD => SegmentKind::Dri,
        0xFE => SegmentKind::Com,
        0xDA => SegmentKind::Sos,
        _ => SegmentKind::Other(marker),
    }
}

// The SPEC-010 `jpeg::read` invariants, shared with the fuzz target.
include!("../fuzz/shared/jpeg_metadata_invariants.rs");

fn exercise_jpeg(data: &[u8]) {
    metadata_invariants::check(data);
    let strict = Jpeg::parse_strict(data);
    let jpeg = match Jpeg::parse(data) {
        Ok(jpeg) => jpeg,
        Err(error) => {
            // A rejected input is a SUCCESS: both entry points say the same.
            assert_eq!(
                strict.err(),
                Some(error),
                "parse_strict disagrees on a fatal input"
            );
            return;
        }
    };

    // Differential, both directions.
    assert_eq!(
        strict.is_ok(),
        jpeg.is_clean(),
        "parse_strict Ok iff is_clean"
    );
    assert_eq!(jpeg.is_clean(), jpeg.issues().is_empty());
    if let Err(error) = strict {
        let first = jpeg
            .issues()
            .first()
            .expect("parse_strict Err on a jpeg with no issues");
        assert_eq!(&error, first.error(), "strict error is not the first issue");
    }

    let len = data.len();

    // Segments: framing, containment, order, zero-copy.
    let mut prev_end = 2usize;
    for seg in jpeg.segments() {
        let off = seg.offset();
        let payload = seg.payload();
        assert!(off >= prev_end, "segment overlaps the previous one");
        assert_eq!(data.get(off), Some(&0xFF), "segment does not start at FF");
        assert_eq!(data.get(off + 1), Some(&seg.marker()), "marker mismatch");
        let declared = data
            .get(off + 2..off + 4)
            .map(|b| usize::from(u16::from_be_bytes([b[0], b[1]])));
        assert_eq!(declared, Some(payload.len() + 2), "length field mismatch");
        let end = off + 4 + payload.len();
        assert!(end <= len, "segment escapes the input");
        assert_eq!(
            payload.as_ptr(),
            data[off + 4..].as_ptr(),
            "payload is not at offset + 4"
        );
        assert!(lies_inside(data, payload), "payload escapes the input");
        prev_end = end;

        // Kind: each signature kind holds iff marker and signature match.
        let want = expected_kind(seg.marker(), payload);
        assert_eq!(seg.kind(), want, "kind");
        let k = seg.kind();
        let m = seg.marker();
        assert_eq!(
            k == SegmentKind::Exif,
            m == 0xE1 && payload.len() >= 6 && payload.starts_with(b"Exif\0"),
            "Exif iff APP1, at least 6 bytes and the first five are Exif\\0 (DEC-007)"
        );
        assert_eq!(
            k == SegmentKind::Xmp,
            m == 0xE1 && payload.starts_with(b"http://ns.adobe.com/xap/1.0/\0")
        );
        assert_eq!(
            k == SegmentKind::ExtendedXmp,
            m == 0xE1 && payload.starts_with(b"http://ns.adobe.com/xmp/extension/\0")
        );
        assert_eq!(
            k == SegmentKind::Icc,
            m == 0xE2 && payload.starts_with(b"ICC_PROFILE\0")
        );
        assert_eq!(
            k == SegmentKind::Iptc,
            m == 0xED && payload.starts_with(b"Photoshop 3.0\0")
        );
        assert_eq!(
            k == SegmentKind::Jumbf,
            m == 0xEB && payload.starts_with(b"JP")
        );
        assert_eq!(
            k == SegmentKind::Jfif,
            m == 0xE0 && payload.starts_with(b"JFIF\0")
        );
        assert_eq!(k == SegmentKind::Sos, m == 0xDA);
        let _ = (format!("{k}"), format!("{k:?}"));
    }
    assert!(jpeg.segments().len() <= MAX_JPEG_SEGMENTS);

    // Scan region, EOI and trailer.
    let first_sos = jpeg
        .segments()
        .iter()
        .find(|s| s.kind() == SegmentKind::Sos);
    assert_eq!(jpeg.scan_region().is_some(), first_sos.is_some());
    if let (Some(region), Some(sos)) = (jpeg.scan_region(), first_sos) {
        assert_eq!(region.get(..2), Some(&[0xFF, 0xDA][..]), "region start");
        assert_eq!(
            region.as_ptr(),
            data[sos.offset()..].as_ptr(),
            "region is not at the first SOS"
        );
        let end = jpeg.eoi_offset().map_or(len, |e| e + 2);
        assert_eq!(sos.offset() + region.len(), end, "region end");
    }
    match jpeg.eoi_offset() {
        None => assert!(jpeg.trailer().is_empty(), "trailer without EOI"),
        Some(eoi) => {
            assert_eq!(data.get(eoi..eoi + 2), Some(&[0xFF, 0xD9][..]), "EOI bytes");
            assert_eq!(jpeg.trailer(), &data[eoi + 2..], "trailer");
            assert!(
                jpeg.segments().iter().all(|s| s.offset() < eoi),
                "a segment after EOI"
            );
        }
    }
    assert!(lies_inside(data, jpeg.trailer()));

    // after_scan iff the segment is after the first SOS segment.
    for seg in jpeg.segments() {
        let expect = first_sos.is_some_and(|sos| seg.offset() > sos.offset());
        assert_eq!(seg.after_scan(), expect, "after_scan iff after first SOS");
    }

    // Issues: bounds, halts, and the end-of-walk pair.
    let errors: Vec<&Error> = jpeg.issues().iter().map(|i| i.error()).collect();
    assert!(errors.len() <= MAX_JPEG_ISSUES + 1);
    for issue in jpeg.issues() {
        assert!(issue.offset() <= len, "issue offset past the input");
        assert!(!issue.to_string().is_empty());
        let _ = format!("{issue:?}");
    }
    let halt = errors.iter().position(|e| {
        matches!(
            e,
            Error::TooManySegments { .. } | Error::TooManyIssues { .. }
        )
    });
    if let Some(idx) = halt {
        assert_eq!(idx + 1, errors.len(), "issue recorded after a halt");
    }
    assert_eq!(
        errors
            .iter()
            .any(|e| matches!(e, Error::TooManyIssues { .. })),
        errors.len() == MAX_JPEG_ISSUES + 1,
        "TooManyIssues iff the list is one over the cap"
    );
    // The segment cap halts only a full list.
    if errors
        .iter()
        .any(|e| matches!(e, Error::TooManySegments { .. }))
    {
        assert_eq!(
            jpeg.segments().len(),
            MAX_JPEG_SEGMENTS,
            "cap on a short list"
        );
    }
    let has_sos = first_sos.is_some();
    let has_eoi = jpeg.eoi_offset().is_some();
    let missing_sos = errors.iter().any(|e| matches!(e, Error::MissingSos));
    let missing_eoi = errors.iter().any(|e| matches!(e, Error::MissingEoi));
    if let Some(idx) = halt {
        // A halt inside the walk suppresses the end-of-walk pair. The one
        // exception is the issue cap firing INSIDE the end-of-walk step
        // (1023 ordinary issues, then MissingSos is the 1024th and MissingEoi
        // becomes TooManyIssues): the pair is then a contiguous run directly
        // before the halting issue, and each member is still true.
        let tail = errors.get(..idx).unwrap_or(&[]);
        let pair = tail
            .iter()
            .filter(|e| matches!(e, Error::MissingSos | Error::MissingEoi))
            .count();
        if matches!(errors.get(idx), Some(Error::TooManySegments { .. })) {
            assert_eq!(pair, 0, "end-of-walk issue after the segment cap");
        } else {
            assert!(
                tail.iter()
                    .rev()
                    .take(pair)
                    .all(|e| matches!(e, Error::MissingSos | Error::MissingEoi)),
                "end-of-walk issues are not directly before the cap"
            );
            assert!(!missing_sos || !has_sos, "MissingSos but there is an SOS");
            assert!(!missing_eoi || !has_eoi, "MissingEoi but there is an EOI");
        }
    } else {
        assert_eq!(missing_sos, !has_sos, "MissingSos iff no SOS segment");
        assert_eq!(missing_eoi, !has_eoi, "MissingEoi iff no EOI");
    }
}

// ── SPEC-012: the `audit` target ─────────────────────────────────────────────

include!("../fuzz/shared/audit_invariants.rs");

use audit_invariants::{EmbF, Facts, FindingF, ItemF, ThumbF, What, CAP};

/// All 66 seeds that existed before SPEC-012 (29 `tiff_ifd` + 37
/// `jpeg_segments`): `(target, name, length, FNV-1a 64 of the bytes)`, taken
/// from the files committed at HEAD before SPEC-012 changed anything.
/// Regenerating the seeds (which now also writes `fuzz/seeds/audit/`) must
/// leave every one of them byte-identical.
const PRE_SPEC_012_SEEDS: [(&str, &str, usize, u64); 66] = [
    ("tiff_ifd", "ascii-count-past-eof", 79, 0xf9fb168ecf63c873),
    ("tiff_ifd", "ascii-shapes", 161, 0x40686d2b31db9f20),
    ("tiff_ifd", "chain", 62, 0x5103cafa5ffe6da1),
    ("tiff_ifd", "chain-be", 62, 0x0e7a1e63dbe9517d),
    ("tiff_ifd", "corrupt-subifd", 38, 0x8dad61eefdeaa933),
    ("tiff_ifd", "count-overflow", 86, 0x0ca614f0bde8ce1c),
    ("tiff_ifd", "count-overflow-be", 86, 0x46a5d940e364b10e),
    ("tiff_ifd", "deep-nesting", 356, 0x86bc5a943f3da84d),
    ("tiff_ifd", "depth-limit-exact", 266, 0x2d1ea0dcff4e5a83),
    ("tiff_ifd", "entry-count-past-eof", 13, 0x78590c388acc9606),
    ("tiff_ifd", "exif-gps-interop", 116, 0x662b025c31b0e761),
    ("tiff_ifd", "exif-points-at-ifd0", 38, 0xbd387c33c1a06741),
    ("tiff_ifd", "gps-past-eof-exif-ok", 68, 0xc46df5c8bc378c6b),
    ("tiff_ifd", "ifd0-offset-zero", 8, 0x432d45b4d7c255d5),
    ("tiff_ifd", "leaf-next-word", 74, 0x85063aa66064a89b),
    ("tiff_ifd", "malformed-subifds-tag", 56, 0xb547aa14c20643ba),
    ("tiff_ifd", "next-past-eof", 26, 0x802bbf014b971d79),
    ("tiff_ifd", "payload-past-eof", 50, 0x24228b3502290f30),
    ("tiff_ifd", "payload-past-eof-be", 50, 0xb936734a88d49c7a),
    ("tiff_ifd", "pointer-bad-count", 50, 0x41444d715968b875),
    ("tiff_ifd", "self-cycle", 26, 0x7e9d0243fc17108b),
    ("tiff_ifd", "signed-and-float", 226, 0xc64c538111f83ebb),
    ("tiff_ifd", "subifd", 82, 0x6f3e5be266b40257),
    ("tiff_ifd", "subifd-be", 82, 0xb367930d24976e8b),
    ("tiff_ifd", "subifds-count-over-cap", 38, 0x29ca58ae79ebcb95),
    ("tiff_ifd", "truncated-header", 5, 0x50e0a90335f50b17),
    ("tiff_ifd", "two-hop-cycle", 68, 0xba54c41e6b2198b3),
    ("tiff_ifd", "valid-be", 126, 0xd14e46fc095cffa9),
    ("tiff_ifd", "valid-le", 126, 0x80fe123345fe5215),
    ("jpeg_segments", "app-after-scan", 39, 0x3c0b74c4ea41965e),
    ("jpeg_segments", "app1-len-0", 24, 0xa71f9b333b778368),
    ("jpeg_segments", "app1-len-1", 24, 0xd3cb0a5e7ebf3f1f),
    ("jpeg_segments", "app1-len-2", 18, 0x03f1c23d02e437f0),
    ("jpeg_segments", "app1-len-ffff", 65551, 0xc760bd59985fc432),
    ("jpeg_segments", "app1-past-eof", 16, 0xf7f17c5736b2e083),
    ("jpeg_segments", "exif-after-scan", 148, 0x10ad14693c9e9c6b),
    ("jpeg_segments", "exif-and-xmp", 84, 0xadb9ce26dd6e2b38),
    ("jpeg_segments", "exif-bad-tiff", 32, 0xb11d03c3f7ca9288),
    (
        "jpeg_segments",
        "exif-five-byte-payload",
        23,
        0xe5ae7fec035eef93,
    ),
    ("jpeg_segments", "exif-in-jpeg", 148, 0x7c21afba5dea8c89),
    (
        "jpeg_segments",
        "exif-sixth-byte-nonzero",
        148,
        0x929d86c9b12852c6,
    ),
    (
        "jpeg_segments",
        "extended-xmp-pair",
        149,
        0x8768c0104678fa1d,
    ),
    (
        "jpeg_segments",
        "extended-xmp-short",
        171,
        0xc2fb6f7d331f2226,
    ),
    ("jpeg_segments", "ff00-stray", 28, 0x329ecc00b7b39d86),
    ("jpeg_segments", "fill-bytes", 35, 0x0c6af3c3636b50db),
    (
        "jpeg_segments",
        "icc-chunks-mismatch",
        77,
        0xcf9d799ac0d0f1e6,
    ),
    ("jpeg_segments", "icc-chunks-ok", 61, 0xd70da14137a10c3a),
    ("jpeg_segments", "icc-iptc-jumbf", 73, 0xbe84bb0a5f3b3ec3),
    ("jpeg_segments", "icc-seq-zero", 36, 0x49e811923270b17b),
    ("jpeg_segments", "iptc-8bim", 68, 0xc12b2f98a1b99274),
    (
        "jpeg_segments",
        "iptc-truncated-resource",
        61,
        0xd533a41f8b100bb4,
    ),
    ("jpeg_segments", "jumbf-header", 30, 0xbca67c1eeca4ff73),
    ("jpeg_segments", "jumbf-short", 25, 0xb3cae112b487977c),
    ("jpeg_segments", "many-ff00", 2202, 0x1a0b709fa81c45f2),
    ("jpeg_segments", "many-segments", 16414, 0xc675c75e5ea8ad5e),
    ("jpeg_segments", "minimal", 68, 0x47af3ff740559a4a),
    ("jpeg_segments", "no-sos", 28, 0x1bdded91eb609b96),
    (
        "jpeg_segments",
        "progressive-two-scans",
        55,
        0xd126899024ddea18,
    ),
    ("jpeg_segments", "seventeen-exif", 2173, 0x6e50da0b2ab0c175),
    (
        "jpeg_segments",
        "signatures-under-wrong-marker",
        168,
        0xe0544e0816d47269,
    ),
    ("jpeg_segments", "soi-only", 2, 0x0a99ee07b6f68642),
    ("jpeg_segments", "sos-no-eoi", 19, 0x0e30d944ac162394),
    ("jpeg_segments", "stray-bytes", 34, 0xcaad01d80bb242c1),
    ("jpeg_segments", "trailer-after-eoi", 36, 0x10a1ad72a76b0149),
    ("jpeg_segments", "two-exif", 277, 0x546b67de32768525),
    (
        "jpeg_segments",
        "xmp-and-extended-xmp",
        228,
        0x7cd5037ca5f8982e,
    ),
];

#[test]
fn the_existing_66_seeds_are_byte_identical() {
    assert_eq!(PRE_SPEC_012_SEEDS.len(), 66);
    for (target, name, len, hash) in PRE_SPEC_012_SEEDS {
        let path = root().join("fuzz/seeds").join(target).join(name);
        let bytes = fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(bytes.len(), len, "{target}/{name}: length");
        assert_eq!(fnv1a_64(&bytes), hash, "{target}/{name}: contents changed");
    }
    // Nothing was added to or removed from the two older targets, except the
    // three SPEC-017 and four SPEC-066 `tiff_ifd` seeds.
    let count = |t: &str| {
        fs::read_dir(root().join("fuzz/seeds").join(t))
            .unwrap_or_else(|e| panic!("{t}: {e}"))
            .count()
    };
    assert_eq!(count("tiff_ifd"), 36);
    assert_eq!(count("jpeg_segments"), 37 + 8 + SHAPE_SEEDS.len());
}

#[test]
fn audit_target_is_declared_and_runs_in_ci() {
    let fuzz = read("fuzz/Cargo.toml");
    assert!(
        fuzz.contains("name = \"audit\"") && fuzz.contains("fuzz_targets/audit.rs"),
        "fuzz/Cargo.toml must declare the audit bin"
    );
    assert!(root().join("fuzz/fuzz_targets/audit.rs").is_file());
    assert!(root().join("fuzz/shared/audit_invariants.rs").is_file());
    let ci = read(".github/workflows/ci.yml");
    assert!(
        ci.contains(
            "target: [tiff_ifd, jpeg_segments, rewrite_jpeg, rewrite_tiff, rewrite_png, rewrite_webp, exif_block, audit, audit_render, cli_args, png_chunks, webp_riff, heic_boxes]"
        ),
        "the fuzz-smoke matrix must run the audit target"
    );
}

fn audit_seed(name: &str) -> Vec<u8> {
    let path = root().join("fuzz/seeds/audit").join(name);
    fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

const AUDIT_NEW_SEEDS: [&str; 18] = [
    "audit-png-magic",
    "audit-bigtiff-magic",
    "audit-empty-marker",
    "audit-exif-gps-and-thumbnail",
    "audit-two-blocks-same-tag",
    "audit-ifd1-strips",
    "audit-many-overlapping-ifds",
    // SPEC-015 (carried SPEC-014 F1): the two full-house inputs.
    "audit-full-house-tiff",
    "audit-full-house-jpeg",
    // SPEC-023 (verify L2): the DNG identity and page-IFD1 seeds.
    "audit-dng-identity-le",
    "audit-dng-identity-be",
    "audit-page-identity-le",
    // SPEC-032: PNG and WebP shapes (every region kind, the keyword rule, the
    // empty-region rule, the trailer).
    "audit-png-text-time-trailer",
    "audit-png-two-exif-regions",
    "audit-png-empty-regions",
    "audit-webp-exif-xmp-icc",
    "audit-webp-empty-regions",
    // SPEC-033: Copyright alone, so `Rights` is in an audit seed.
    "audit-copyright-only-le",
];

#[test]
fn audit_seeds_are_committed_and_have_the_shapes_they_claim() {
    use exif_core::audit::{audit, Category};

    // The 66 older seeds are copied byte for byte under a prefix, and the
    // directory holds exactly those 66 plus the nine new shapes.
    let dir = root().join("fuzz/seeds/audit");
    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let mut want: Vec<String> = SEEDS.iter().map(|n| format!("tiff-{n}")).collect();
    want.extend(JPEG_SEEDS.iter().map(|n| format!("jpeg-{n}")));
    want.extend(AUDIT_NEW_SEEDS.iter().map(|n| n.to_string()));
    // SPEC-017: the three new `tiff_ifd` seeds are copied under the same prefix.
    // SPEC-066: and the four seeds whose IFD table ends at the data end.
    for n in [
        "entry-budget-exact",
        "entry-budget-over",
        "overlapping-subifds",
        "next-word-missing",
        "next-word-two-bytes",
        "exif-ifd-next-word-missing",
        "next-word-three-bytes",
    ] {
        want.push(format!("tiff-{n}"));
    }
    // SPEC-019: the shape seeds, written as they are.
    want.extend(SHAPE_SEEDS.iter().map(|n| format!("shape-{n}")));
    // SPEC-032: every `png_chunks` and `webp_riff` seed, copied under a prefix.
    for (dir, prefix) in [("png_chunks", "png"), ("webp_riff", "webp")] {
        let seeds = root().join("fuzz/seeds").join(dir);
        for e in fs::read_dir(&seeds).unwrap_or_else(|e| panic!("{}: {e}", seeds.display())) {
            let n = e.expect("entry").file_name().to_string_lossy().into_owned();
            let old = fs::read(seeds.join(&n)).expect("old seed");
            assert_eq!(
                audit_seed(&format!("{prefix}-{n}")),
                old,
                "{prefix}-{n} is a copy"
            );
            want.push(format!("{prefix}-{n}"));
        }
    }
    // SPEC-063: every `heic_boxes` seed, copied under a prefix.
    let seeds = root().join("fuzz/seeds/heic_boxes");
    for e in fs::read_dir(&seeds).unwrap_or_else(|e| panic!("{}: {e}", seeds.display())) {
        let n = e.expect("entry").file_name().to_string_lossy().into_owned();
        let old = fs::read(seeds.join(&n)).expect("old seed");
        assert_eq!(audit_seed(&format!("heic-{n}")), old, "heic-{n} is a copy");
        want.push(format!("heic-{n}"));
    }
    // SPEC-068: the SPEC-059 C2PA fixtures `jpeg-c2pa`, `jpeg-split` (a store split
    // over two APP11 segments), `png-c2pa` and `webp-c2pa`, byte for byte (checked
    // by `tests/c2pa_oracle.rs`).
    want.extend(["jpeg-c2pa", "jpeg-c2pa-split", "png-c2pa", "webp-c2pa"].map(String::from));
    want.sort();
    assert_eq!(
        names, want,
        "fuzz/seeds/audit holds exactly the expected seeds"
    );
    for n in SEEDS {
        let old = fs::read(root().join("fuzz/seeds/tiff_ifd").join(n)).expect("old seed");
        assert_eq!(audit_seed(&format!("tiff-{n}")), old, "tiff-{n} is a copy");
    }
    for n in JPEG_SEEDS {
        let old = fs::read(root().join("fuzz/seeds/jpeg_segments").join(n)).expect("old seed");
        assert_eq!(audit_seed(&format!("jpeg-{n}")), old, "jpeg-{n} is a copy");
    }

    // Each new shape reaches what its name promises.
    let kind = |b: &[u8]| format!("{:?}", audit(b).kind());
    assert_eq!(kind(&audit_seed("audit-png-magic")), "Png");
    assert_eq!(
        kind(&audit_seed("audit-bigtiff-magic")),
        "Unsupported(BigTiff)"
    );
    // SPEC-032: the PNG and WebP shapes reach what their names promise.
    {
        let a = audit_seed("audit-png-text-time-trailer");
        let au = audit(&a);
        assert_eq!(kind(&a), "Png");
        let regions: Vec<String> = au
            .items()
            .iter()
            .filter_map(|i| match i.kind() {
                exif_core::audit::ItemKind::Region { kind, .. } => Some(format!("{kind:?}")),
                _ => None,
            })
            .collect();
        for k in ["Text", "Time", "Trailer"] {
            assert!(regions.iter().any(|r| r == k), "{k} in {regions:?}");
        }
        // Author, author, Copyright, Creation Time, Software: the keyword rule's
        // positive side; AUTHOR, Title, Comment stay free text. Copyright is
        // `Rights` since SPEC-033; Author and author stay authorship.
        let cats = |c: Category| au.findings().iter().filter(|f| f.category == c).count();
        assert_eq!(cats(Category::Authorship), 2);
        assert_eq!(cats(Category::Rights), 1);
        assert_eq!(cats(Category::Software), 1);
        // One `tIME` is the 7-byte form, the other is short; both are times
        // (ExifTool prints `PNG:ModifyDate` for a `tIME` of any length).
        assert_eq!(cats(Category::Timestamps), 3, "Creation Time and two tIME");
        let two = audit_seed("audit-png-two-exif-regions");
        let au = audit(&two);
        assert_eq!(kind(&two), "Png");
        assert!(au.findings_in(Category::Gps).count() >= 2);
        for c in [Category::Xmp, Category::Icc, Category::OtherSegment] {
            assert!(au.findings_in(c).next().is_some(), "{c:?}");
        }
        let e = audit_seed("audit-png-empty-regions");
        let au = audit(&e);
        let empties = au
            .items()
            .iter()
            .filter(|i| matches!(i.kind(), exif_core::audit::ItemKind::Region { len: 0, .. }))
            .count();
        assert_eq!(empties, 3, "an empty Author, XMP and ICC region");
        assert_eq!(
            au.findings().len(),
            4,
            "the Title text and the three empty PNG regions (ExifTool prints a tag for each)"
        );
        let w = audit_seed("audit-webp-exif-xmp-icc");
        let au = audit(&w);
        assert_eq!(kind(&w), "Webp");
        for c in [Category::Gps, Category::Xmp, Category::Icc] {
            assert!(au.findings_in(c).next().is_some(), "{c:?}");
        }
        let e = audit_seed("audit-webp-empty-regions");
        let au = audit(&e);
        assert_eq!(kind(&e), "Webp");
        assert_eq!(au.items().len(), 2);
        assert!(au.findings().is_empty());
    }
    // SPEC-033: one finding, Copyright, and it is `Rights`.
    let c = audit_seed("audit-copyright-only-le");
    let au = audit(&c);
    assert_eq!(kind(&c), "Tiff");
    assert_eq!(au.findings().len(), 1);
    assert_eq!(au.findings_in(Category::Rights).count(), 1);
    let empty = audit_seed("audit-empty-marker");
    assert!(empty.is_empty(), "a zero-byte seed (libFuzzer accepts it)");
    assert_eq!(kind(&empty), "Unsupported(Empty)");

    let rich = audit_seed("audit-exif-gps-and-thumbnail");
    let a = audit(&rich);
    assert_eq!(kind(&rich), "Jpeg");
    assert!(a.health().clean, "{:?}", a.health());
    assert_eq!(a.findings_in(Category::Gps).count(), 2);
    assert_eq!(a.findings_in(Category::Thumbnail).count(), 1);
    let thumb = a
        .findings_in(Category::Thumbnail)
        .next()
        .expect("thumbnail");
    let range = thumb.thumbnail.expect("range");
    assert!(range.range.is_some() && range.starts_with_ffd8, "{range:?}");
    assert_eq!(a.findings_in(Category::Timestamps).count(), 1);
    assert_eq!(a.findings_in(Category::CameraModel).count(), 1);

    let two = audit_seed("audit-two-blocks-same-tag");
    let a = audit(&two);
    assert_eq!(a.findings_in(Category::CameraModel).count(), 2);
    let blocks: Vec<Option<usize>> = a
        .findings_in(Category::CameraModel)
        .map(|f| f.at.origin().block)
        .collect();
    assert_eq!(blocks, vec![Some(0), Some(1)]);

    // An IFD1 of strips with no JPEG pointer: in a bare TIFF a page (SPEC-023),
    // in a JPEG's Exif block a Thumbnail finding on 0x0111 with no range.
    let strips = audit_seed("audit-ifd1-strips");
    let a = audit(&strips);
    assert!(a.health().clean, "{:?}", a.health());
    assert_eq!(a.findings_in(Category::Thumbnail).count(), 0);
    let wrapped = jpeg_ifd1_strips();
    let a = audit(&wrapped);
    assert!(a.health().clean, "{:?}", a.health());
    let t: Vec<_> = a.findings_in(Category::Thumbnail).collect();
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].thumbnail.expect("range").range, None);

    // The amplification shape at survivable size: 255 overlapping IFDs of 767
    // entries from a file of about 11 KB. Before SPEC-017 it parsed to 256 IFDs
    // and 195,586 entries and overflowed the inventory cap; the entry budget
    // (`len / 12`) now keeps IFD0 and the first sub-IFD and omits the second,
    // so the file is still the same bytes and the answer is a bounded one.
    let many = audit_seed("audit-many-overlapping-ifds");
    assert!(many.len() < 12 * 1024, "{} bytes", many.len());
    let c = Container::parse(&many).expect("parses");
    assert_eq!(c.ifds().len(), 2);
    let entries: usize = c.ifds().iter().map(|i| i.entries().len()).sum();
    assert_eq!(entries, 1 + 767);
    assert!(entries <= many.len() / 12, "within the entry budget");
    assert!(matches!(
        c.issues().last().map(|i| i.error()),
        Some(Error::TooManyEntries { .. })
    ));
    let a = audit(&many);
    assert_eq!(a.items().len(), 1 + 767);
    assert!(!a.health().inventory_truncated);
    assert!(!a.health().clean, "a TooManyEntries issue is not clean");
    assert_eq!(a.health().exif_issues, 1);
}

fn audit_degenerate_inputs() -> Vec<Vec<u8>> {
    let mut v: Vec<Vec<u8>> = vec![
        vec![],
        vec![0],
        vec![0xFF],
        vec![0xFF, 0xD8],
        vec![0xFF, 0xD8, 0xFF],
        b"II*\0".to_vec(),
        b"MM\0*".to_vec(),
        b"II*\0\x08\0\0\0".to_vec(),
        b"II+\0".to_vec(),
        b"RIFF\0\0\0\0WEBP".to_vec(),
        b"RIFF\0\0\0\0WEB".to_vec(),
        b"\0\0\0\x18ftyp".to_vec(),
        b"GIF89a".to_vec(),
        vec![0; 12],
        vec![0xFF; 64],
        vec![0xFF; 70_000],
    ];
    // Every prefix of the rich seed, to hit every truncation point.
    let rich = audit_seed("audit-exif-gps-and-thumbnail");
    for n in 0..rich.len() {
        v.push(rich[..n].to_vec());
    }
    v
}

#[test]
fn audit_harness_holds_on_every_seed_and_degenerate_inputs() {
    let dir = root().join("fuzz/seeds/audit");
    let mut seen = 0usize;
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.expect("entry").path();
        let data = fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        audit_invariants::check(&data);
        seen += 1;
    }
    assert_eq!(
        seen,
        91 + 8 + 17 + 72 + 56 + 230 + 4,
        "36 TIFF + 37 JPEG + 8 SPEC-040 JFIF + 18 new + 17 SPEC-019 shapes + 72 PNG + 56 WebP + 230 HEIC (SPEC-069: + 3 C2PA box; SPEC-070: + 2 udta) + 4 SPEC-068 C2PA"
    );
    for data in audit_degenerate_inputs() {
        audit_invariants::check(&data);
    }
}

/// The input CI's 60 s `audit` smoke found on PR #72 (2026-11-28): a PNG whose
/// `tEXt` keyword is `Make`. SPEC-039 AC1 categorises the Make and Model
/// keywords CameraModel (DEC-020 amendment of 2026-11-24), and the
/// `category_shape` guard's list of text-chunk categories had not caught up.
#[test]
fn audit_harness_holds_on_a_png_make_text_chunk() {
    use exif_core::audit::{audit, Category};
    const HEX: [&str; 11] = [
        "89504e470d0a1a0a0000000d49484452000000010000000108000000003a7e9b",
        "550000000e74455874417574686f7200736f6d656f6e65bf83d1c00000000e74",
        "455874617554686f7200736f6d656f6e6572e7a9180000000e744558744d616b",
        "65002a000000080002010000040000000100000001014a000400000002000000",
        "26000000000000002e0000004000010100000400000001000000010000000000",
        "0101000004000000010000000100000000c50000000d74455874536f66747761",
        "726500746f6f6c3b184646000000450d7454587469746c65006120ffffffffff",
        "ff7469746c6537c2e00d0000000774494d4507e80102030405b7ea5da6000000",
        "0374494d4507e801455a1be200000006494441547801636000008ba32c110000",
        "001c74455874436f6d6d656e740061667465722074686520696d616765206461",
        "7461f83948f40000000049454e44ae426082545241494c4552204259544553",
    ];
    let hex: String = HEX.concat();
    let data: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex"))
        .collect();
    assert_eq!(data.len(), 351);
    let cats: Vec<Category> = audit(&data).findings().iter().map(|f| f.category).collect();
    assert!(cats.contains(&Category::CameraModel), "{cats:?}");
    audit_invariants::check(&data);
}

/// One planted bug: a wrong answer put into the library's flattened answer for
/// `input`, which the named guard, run ALONE, must reject.
/// A plant input built in the test rather than read from a seed: the one
/// honest way left to overflow the inventory cap (65,536 items) is a TIFF of
/// about 786 KB with more than 65,536 real, disjoint entries, which is too big
/// to commit (and no longer reachable with overlapping tables: SPEC-017).
const GENERATED_BIG_INVENTORY: &str = "generated:big-inventory";

/// 65,537 disjoint entries (an unremarkable tag, so no finding) in two IFDs:
/// IFD0 with 65,535 and an IFD1 with 2, in 786,464 bytes (budget 65,538).
fn big_inventory() -> Vec<u8> {
    let first: usize = 65_535;
    let mut out = b"II\x2A\x00\x08\x00\x00\x00".to_vec();
    out.extend_from_slice(&u16::try_from(first).expect("u16").to_le_bytes());
    for _ in 0..first {
        out.extend_from_slice(&0xC000u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u32.to_le_bytes());
        out.extend_from_slice(&[0, 0, 0, 0]);
    }
    let ifd1_at = u32::try_from(out.len() + 4).expect("u32");
    out.extend_from_slice(&ifd1_at.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    for _ in 0..2 {
        out.extend_from_slice(&0xC000u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u32.to_le_bytes());
        out.extend_from_slice(&[0, 0, 0, 0]);
    }
    out.extend_from_slice(&0u32.to_le_bytes());
    out
}

/// SPEC-023: the `audit-ifd1-strips` TIFF inside a JPEG's Exif block, where an
/// IFD1 of strips is still a `Thumbnail` (in the bare TIFF it is a page).
const GENERATED_JPEG_IFD1_STRIPS: &str = "generated:jpeg-ifd1-strips";

fn jpeg_ifd1_strips() -> Vec<u8> {
    let tiff = audit_seed("audit-ifd1-strips");
    let payload = [&b"Exif\0\0"[..], &tiff[..]].concat();
    let len = u16::try_from(payload.len() + 2).expect("fits one segment");
    let mut v = vec![0xFF, 0xD8, 0xFF, 0xE1];
    v.extend_from_slice(&len.to_be_bytes());
    v.extend_from_slice(&payload);
    v.extend_from_slice(&[
        0xFF, 0xDA, 0x00, 0x08, 1, 1, 0, 0, 0x3F, 0, 0x12, 0x34, 0xFF, 0xD9,
    ]);
    v
}

fn plant_input(name: &str) -> Vec<u8> {
    if name == GENERATED_BIG_INVENTORY {
        big_inventory()
    } else if name == GENERATED_JPEG_IFD1_STRIPS {
        jpeg_ifd1_strips()
    } else {
        audit_seed(name)
    }
}

#[test]
fn the_generated_big_inventory_really_overflows_the_cap() {
    use exif_core::audit::audit;
    let data = big_inventory();
    let c = Container::parse(&data).expect("parses");
    assert!(c.is_clean(), "{:?}", c.issues());
    assert_eq!(c.entry_count(), 65_537);
    assert!(c.entry_count() <= exif_core::tiff::entry_budget(data.len()));
    let a = audit(&data);
    assert_eq!(a.items().len(), CAP);
    assert!(a.health().inventory_truncated);
}

struct Plant {
    name: &'static str,
    input: &'static str,
    guard: &'static str,
    apply: fn(&mut Facts),
}

fn first_tag_finding(f: &Facts) -> usize {
    f.findings
        .iter()
        .position(|x| matches!(x.at.what, What::Tag { .. }) && x.category != "Gps")
        .expect("a non-GPS tag finding")
}

fn first_region_finding(f: &Facts) -> usize {
    f.findings
        .iter()
        .position(|x| matches!(x.at.what, What::Region { .. }))
        .expect("a region finding")
}

fn first_gps_finding(f: &Facts) -> usize {
    f.findings
        .iter()
        .position(|x| x.category == "Gps")
        .expect("a Gps finding")
}

fn thumb_finding(f: &Facts) -> usize {
    f.findings
        .iter()
        .position(|x| x.category == "Thumbnail")
        .expect("a Thumbnail finding")
}

fn dummy_item() -> ItemF {
    ItemF {
        block: None,
        segment: None,
        after_scan: false,
        what: What::Tag {
            ifd: "Ifd0".into(),
            ifd_index: 0,
            tag: 0x010F,
            field_type: 2,
            count: 1,
        },
    }
}

/// The index of the first finding of a category.
fn finding_of(f: &Facts, category: &str) -> usize {
    f.findings
        .iter()
        .position(|x| x.category == category)
        .unwrap_or_else(|| panic!("a {category} finding"))
}

/// SPEC-019 plants: the new region kinds, categories and the `embedded`
/// object, each rejected by its own guard alone, in both directions (a thing
/// expected that is missing, a thing present that was not expected).
fn new_region_plants() -> Vec<Plant> {
    vec![
        // embedded: the object lost / invented (the two directions of iff).
        Plant {
            name: "an EmbeddedImage finding without its embedded object",
            input: "shape-mpo-two-le",
            guard: "embedded",
            apply: |f| {
                let i = finding_of(f, "EmbeddedImage");
                f.findings[i].embedded = None;
            },
        },
        Plant {
            name: "an embedded object on a camera-model finding",
            input: "shape-mpo-two-le",
            guard: "embedded",
            apply: |f| {
                let e = f.findings[finding_of(f, "EmbeddedImage")].embedded.clone();
                let i = finding_of(f, "CameraModel");
                f.findings[i].embedded = e;
            },
        },
        Plant {
            name: "an embedded object on a tag finding of a TIFF",
            input: "tiff-valid-le",
            guard: "embedded",
            apply: |f| {
                let i = first_tag_finding(f);
                f.findings[i].embedded = Some(EmbF {
                    offset: 0,
                    length: 0,
                    ffd8: false,
                    holds: vec![],
                });
            },
        },
        Plant {
            name: "an EmbeddedImage finding dropped but its item kept",
            input: "shape-mpo-two-le",
            guard: "embedded",
            apply: |f| {
                let i = finding_of(f, "EmbeddedImage");
                f.findings.remove(i);
            },
        },
        Plant {
            name: "an embedded range outside the input",
            input: "shape-mpo-two-le",
            guard: "embedded",
            apply: |f| {
                let i = finding_of(f, "EmbeddedImage");
                f.findings[i].embedded.as_mut().unwrap().offset = usize::MAX - 3;
            },
        },
        Plant {
            name: "an embedded range that runs past the end",
            input: "shape-mpo-two-le",
            guard: "embedded",
            apply: |f| {
                let i = finding_of(f, "EmbeddedImage");
                f.findings[i].embedded.as_mut().unwrap().length += 1_000_000;
            },
        },
        Plant {
            name: "the FF D8 flag flipped",
            input: "shape-mpo-two-le",
            guard: "embedded",
            apply: |f| {
                let i = finding_of(f, "EmbeddedImage");
                let e = f.findings[i].embedded.as_mut().unwrap();
                e.ffd8 = !e.ffd8;
            },
        },
        Plant {
            name: "holds out of table order",
            input: "shape-mpo-two-le",
            guard: "embedded",
            apply: |f| {
                let i = finding_of(f, "EmbeddedImage");
                f.findings[i].embedded.as_mut().unwrap().holds.reverse();
            },
        },
        Plant {
            name: "holds listing EmbeddedImage",
            input: "shape-mpo-two-le",
            guard: "embedded",
            apply: |f| {
                let i = finding_of(f, "EmbeddedImage");
                f.findings[i]
                    .embedded
                    .as_mut()
                    .unwrap()
                    .holds
                    .push("EmbeddedImage".into());
            },
        },
        // findings: holds compared with the independent derivation (both ways).
        Plant {
            name: "holds emptied",
            input: "shape-mpo-two-le",
            guard: "findings",
            apply: |f| {
                let i = finding_of(f, "EmbeddedImage");
                f.findings[i].embedded.as_mut().unwrap().holds.clear();
            },
        },
        Plant {
            name: "holds with a category that is not inside",
            input: "shape-mpo-two-le",
            guard: "findings",
            apply: |f| {
                let i = finding_of(f, "EmbeddedImage");
                f.findings[i].embedded.as_mut().unwrap().holds = vec!["Gps".into()];
            },
        },
        Plant {
            name: "an embedded image whose inner MPF is recursed into",
            input: "shape-mpo-inner-mpf",
            guard: "findings",
            apply: |f| {
                // With location on inside, the inner MPF would be an
                // EmbeddedImage (not an OtherSegment) in `holds`.
                let i = finding_of(f, "EmbeddedImage");
                let e = f.findings[i].embedded.as_mut().unwrap();
                e.holds = e
                    .holds
                    .iter()
                    .map(|h| {
                        if h == "OtherSegment" {
                            "Gps".to_string()
                        } else {
                            h.clone()
                        }
                    })
                    .collect();
            },
        },
        // category_shape: the region-kind to category map of DEC-012.
        Plant {
            name: "an EmbeddedImage region categorised Xmp",
            input: "shape-mpo-two-le",
            guard: "category_shape",
            apply: |f| {
                let i = finding_of(f, "EmbeddedImage");
                f.findings[i].category = "Xmp".into();
            },
        },
        Plant {
            name: "a Comment region categorised OtherSegment",
            input: "shape-com-segment",
            guard: "category_shape",
            apply: |f| {
                let i = finding_of(f, "FreeText");
                f.findings[i].category = "OtherSegment".into();
            },
        },
        Plant {
            name: "an OtherApp region categorised FreeText",
            input: "shape-app10-arot",
            guard: "category_shape",
            apply: |f| {
                let i = finding_of(f, "OtherSegment");
                f.findings[i].category = "FreeText".into();
            },
        },
        Plant {
            name: "a Trailer region categorised EmbeddedImage",
            input: "shape-trailer-313",
            guard: "category_shape",
            apply: |f| {
                let i = finding_of(f, "OtherSegment");
                f.findings[i].category = "EmbeddedImage".into();
            },
        },
        Plant {
            name: "OtherSegment on a tag item",
            input: "tiff-valid-le",
            guard: "category_shape",
            apply: |f| {
                let i = first_tag_finding(f);
                f.findings[i].category = "OtherSegment".into();
            },
        },
        // inventory / health: the new regions are items, and issues make it unclean.
        Plant {
            name: "a trailer item lost",
            input: "shape-trailer-313",
            guard: "inventory",
            apply: |f| {
                f.items.pop();
            },
        },
        Plant {
            name: "an invented comment item",
            input: "shape-com-segment",
            guard: "inventory",
            apply: |f| {
                let mut it = f.items[0].clone();
                if let What::Region { kind, .. } = &mut it.what {
                    *kind = "Comment".into();
                }
                f.items.push(it);
            },
        },
        Plant {
            name: "a malformed-MPF file reported clean",
            input: "shape-mpo-truncated-index",
            guard: "health",
            apply: |f| f.health.clean = true,
        },
        Plant {
            name: "an MPF image outside the input forgotten in the issue count",
            input: "shape-mpo-offset-out-of-range",
            guard: "health",
            apply: |f| f.health.jpeg_issues = 0,
        },
    ]
}

/// SPEC-032 plants: the PNG and WebP derivations of the audit model, each
/// rejected by its own guard alone.
fn png_webp_plants() -> Vec<Plant> {
    const TEXT: &str = "audit-png-text-time-trailer";
    const TWO: &str = "audit-png-two-exif-regions";
    const EMPTY: &str = "audit-png-empty-regions";
    const WEBP: &str = "audit-webp-exif-xmp-icc";
    const WEBP_EMPTY: &str = "audit-webp-empty-regions";
    fn region_item(f: &Facts, name: &str) -> usize {
        f.items
            .iter()
            .position(|i| matches!(&i.what, What::Region { kind, .. } if kind == name))
            .unwrap_or_else(|| panic!("a {name} region item"))
    }
    vec![
        Plant {
            name: "a PNG called a WebP",
            input: TEXT,
            guard: "kind",
            apply: |f| f.kind = "Webp".into(),
        },
        Plant {
            name: "a tIME item left out of the inventory",
            input: TEXT,
            guard: "inventory",
            apply: |f| {
                let i = region_item(f, "Time");
                f.items.remove(i);
            },
        },
        Plant {
            name: "a PNG trailer item moved before the image data",
            input: TEXT,
            guard: "inventory",
            apply: |f| {
                let i = region_item(f, "Trailer");
                f.items[i].after_scan = false;
            },
        },
        Plant {
            name: "a lower-case author keyword not read as the author",
            input: TEXT,
            guard: "findings",
            apply: |f| {
                let i = finding_of(f, "Authorship");
                f.findings[i].category = "FreeText".into();
            },
        },
        Plant {
            name: "an upper-case AUTHOR keyword read as the author",
            input: TEXT,
            guard: "findings",
            apply: |f| {
                let i = f
                    .findings
                    .iter()
                    .rposition(|x| {
                        x.category == "FreeText"
                            && matches!(&x.at.what, What::Region { kind, .. } if kind == "Text")
                    })
                    .expect("a free-text keyword finding");
                f.findings[i].category = "Authorship".into();
            },
        },
        Plant {
            name: "a tIME finding categorised as free text",
            input: TEXT,
            guard: "category_shape",
            apply: |f| {
                let i = f
                    .findings
                    .iter()
                    .position(|x| matches!(&x.at.what, What::Region { kind, .. } if kind == "Time"))
                    .expect("a Time finding");
                f.findings[i].category = "FreeText".into();
            },
        },
        Plant {
            name: "a raw profile categorised as XMP",
            input: TWO,
            guard: "category_shape",
            apply: |f| {
                let i = f
                    .findings
                    .iter()
                    .position(
                        |x| matches!(&x.at.what, What::Region { kind, .. } if kind == "RawProfile"),
                    )
                    .expect("a RawProfile finding");
                f.findings[i].category = "Xmp".into();
            },
        },
        Plant {
            name: "an empty WebP region with a finding",
            input: WEBP_EMPTY,
            guard: "category_shape",
            apply: |f| {
                let i = f
                    .items
                    .iter()
                    .position(|x| matches!(&x.what, What::Region { len: 0, .. }))
                    .expect("an empty region item");
                f.findings.push(FindingF {
                    category: "FreeText".into(),
                    item: Some(i),
                    at: f.items[i].clone(),
                    thumb: None,
                    embedded: None,
                });
            },
        },
        Plant {
            name: "an empty PNG region without a finding",
            input: EMPTY,
            guard: "category_shape",
            apply: |f| {
                let i = f
                    .items
                    .iter()
                    .position(|x| matches!(&x.what, What::Region { len: 0, .. }))
                    .expect("an empty region item");
                let n = f.findings.len();
                f.findings.retain(|x| x.item != Some(i));
                assert!(
                    f.findings.len() < n,
                    "premise: the empty region has a finding"
                );
            },
        },
        Plant {
            name: "a short tIME item left out of the inventory",
            input: TEXT,
            guard: "inventory",
            apply: |f| {
                let i = f
                    .items
                    .iter()
                    .position(|x| {
                        matches!(&x.what, What::Region { kind, len, .. } if kind == "Time" && *len != 7)
                    })
                    .expect("a short tIME item");
                f.items.remove(i);
            },
        },
        Plant {
            name: "a raw profile not counted as a failed block",
            input: TWO,
            guard: "health",
            apply: |f| f.health.failed_blocks = 0,
        },
        Plant {
            name: "a PNG with a raw profile reported clean",
            input: TWO,
            guard: "health",
            apply: |f| {
                f.health.failed_blocks = 0;
                f.health.jpeg_issues = 0;
                f.health.exif_issues = 0;
                f.health.clean = true;
            },
        },
        Plant {
            name: "a non-empty WebP region without a finding",
            input: WEBP,
            guard: "category_shape",
            apply: |f| {
                let i = finding_of(f, "Xmp");
                f.findings.remove(i);
            },
        },
        Plant {
            name: "a second PNG Exif block's GPS entry forgotten",
            input: TWO,
            guard: "gps_iff",
            apply: |f| {
                let n = f.findings.len();
                f.findings.retain(|x| x.category != "Gps");
                assert!(f.findings.len() < n, "premise: GPS findings");
            },
        },
        Plant {
            name: "a PNG Exif thumbnail flag disagreeing with the bytes",
            input: TWO,
            guard: "thumbnail",
            apply: |f| {
                let i = thumb_finding(f);
                let t = f.findings[i].thumb.as_mut().expect("range");
                t.ffd8 = !t.ffd8;
            },
        },
        Plant {
            name: "a WebP Exif thumbnail range outside the blob",
            input: WEBP,
            guard: "thumbnail",
            apply: |f| {
                let i = thumb_finding(f);
                f.findings[i].thumb = Some(ThumbF {
                    range: Some((u32::MAX - 1, 8)),
                    ffd8: false,
                });
            },
        },
        Plant {
            name: "a PNG with a second Exif block reported clean",
            input: TWO,
            guard: "health",
            apply: |f| f.health.clean = true,
        },
        Plant {
            name: "a PNG container issue forgotten",
            input: TWO,
            guard: "health",
            apply: |f| f.health.jpeg_issues = 0,
        },
        Plant {
            name: "a PNG reported with a severity below its GPS finding",
            input: TWO,
            guard: "max_severity",
            apply: |f| f.max = Some("Low".into()),
        },
    ]
}

fn plants() -> Vec<Plant> {
    let mut all = png_webp_plants();
    all.extend(new_region_plants());
    all.extend(plants_before_spec_019());
    all
}

fn plants_before_spec_019() -> Vec<Plant> {
    vec![
        // kind: both directions (a supported container called another, an
        // unsupported one called a supported one).
        Plant {
            name: "a TIFF called a JPEG",
            input: "tiff-valid-le",
            guard: "kind",
            apply: |f| f.kind = "Jpeg".into(),
        },
        Plant {
            name: "a PNG called a TIFF",
            input: "audit-png-magic",
            guard: "kind",
            apply: |f| f.kind = "Tiff".into(),
        },
        // unsupported => nothing, never clean.
        Plant {
            name: "an unsupported file reported clean",
            input: "audit-bigtiff-magic",
            guard: "unsupported",
            apply: |f| f.health.clean = true,
        },
        Plant {
            name: "an unsupported file with an item",
            input: "audit-bigtiff-magic",
            guard: "unsupported",
            apply: |f| f.items.push(dummy_item()),
        },
        Plant {
            name: "an unsupported file with a severity",
            input: "audit-bigtiff-magic",
            guard: "unsupported",
            apply: |f| f.max = Some("Low".into()),
        },
        Plant {
            name: "an unsupported file with a finding",
            input: "audit-bigtiff-magic",
            guard: "unsupported",
            apply: |f| {
                f.findings.push(FindingF {
                    category: "Gps".into(),
                    item: None,
                    at: dummy_item(),
                    thumb: None,
                    embedded: None,
                })
            },
        },
        // caps.
        Plant {
            name: "items over the cap",
            input: "audit-exif-gps-and-thumbnail",
            guard: "caps",
            apply: |f| {
                let it = f.items[0].clone();
                f.items = vec![it; CAP + 1];
            },
        },
        Plant {
            name: "findings over the cap",
            input: "audit-exif-gps-and-thumbnail",
            guard: "caps",
            apply: |f| {
                let x = f.findings[0].clone();
                f.findings = vec![x; CAP + 1];
            },
        },
        Plant {
            name: "an unlisted finding with room in the inventory",
            input: "audit-exif-gps-and-thumbnail",
            guard: "caps",
            apply: |f| f.findings[0].item = None,
        },
        // indices.
        Plant {
            name: "a finding index out of range",
            input: "audit-exif-gps-and-thumbnail",
            guard: "indices",
            apply: |f| {
                let n = f.items.len();
                f.findings[0].item = Some(n + 5);
            },
        },
        Plant {
            name: "a finding pointing at another item",
            input: "audit-exif-gps-and-thumbnail",
            guard: "indices",
            apply: |f| {
                let i = f.findings[0].item.expect("listed");
                f.findings[0].item = Some(i + 1);
            },
        },
        Plant {
            name: "an unlisted finding without truncation",
            input: "audit-exif-gps-and-thumbnail",
            guard: "indices",
            apply: |f| f.findings[0].item = None,
        },
        Plant {
            name: "findings out of item order",
            input: "audit-exif-gps-and-thumbnail",
            guard: "indices",
            apply: |f| f.findings.swap(0, 1),
        },
        // category shape, both directions.
        Plant {
            name: "Jumbf on a tag item",
            input: "audit-exif-gps-and-thumbnail",
            guard: "category_shape",
            apply: |f| {
                let i = first_tag_finding(f);
                f.findings[i].category = "Jumbf".into();
            },
        },
        Plant {
            name: "a tag category on a region item",
            input: "jpeg-exif-and-xmp",
            guard: "category_shape",
            apply: |f| {
                let i = first_region_finding(f);
                f.findings[i].category = "Software".into();
            },
        },
        Plant {
            name: "an XMP region called another region category",
            input: "jpeg-exif-and-xmp",
            guard: "category_shape",
            apply: |f| {
                let i = first_region_finding(f);
                f.findings[i].category = "Icc".into();
            },
        },
        Plant {
            name: "Gps on a non-GPS tag",
            input: "audit-exif-gps-and-thumbnail",
            guard: "category_shape",
            apply: |f| {
                let i = first_tag_finding(f);
                f.findings[i].category = "Gps".into();
            },
        },
        Plant {
            name: "a GPS-IFD tag not called Gps",
            input: "audit-exif-gps-and-thumbnail",
            guard: "category_shape",
            apply: |f| {
                let i = first_gps_finding(f);
                f.findings[i].category = "Software".into();
            },
        },
        Plant {
            name: "a thumbnail range on another category",
            input: "audit-exif-gps-and-thumbnail",
            guard: "category_shape",
            apply: |f| {
                let i = first_tag_finding(f);
                f.findings[i].thumb = Some(ThumbF {
                    range: None,
                    ffd8: false,
                });
            },
        },
        Plant {
            name: "a Thumbnail finding without a range",
            input: "audit-exif-gps-and-thumbnail",
            guard: "category_shape",
            apply: |f| {
                let i = thumb_finding(f);
                f.findings[i].thumb = None;
            },
        },
        Plant {
            name: "a region item with no finding",
            input: "jpeg-exif-and-xmp",
            guard: "category_shape",
            apply: |f| {
                let i = first_region_finding(f);
                f.findings.remove(i);
            },
        },
        // inventory and findings equal the re-derivation, both directions.
        Plant {
            name: "a dropped item",
            input: "audit-exif-gps-and-thumbnail",
            guard: "inventory",
            apply: |f| {
                f.items.remove(0);
            },
        },
        Plant {
            name: "an extra item",
            input: "audit-exif-gps-and-thumbnail",
            guard: "inventory",
            apply: |f| f.items.push(dummy_item()),
        },
        Plant {
            name: "an after-scan flag flipped",
            input: "jpeg-exif-after-scan",
            guard: "inventory",
            apply: |f| f.items[0].after_scan = !f.items[0].after_scan,
        },
        Plant {
            name: "a count changed",
            input: "tiff-valid-le",
            guard: "inventory",
            apply: |f| {
                if let What::Tag { count, .. } = &mut f.items[0].what {
                    *count += 1;
                }
            },
        },
        Plant {
            name: "the second block's finding deduplicated away",
            input: "audit-two-blocks-same-tag",
            guard: "findings",
            apply: |f| {
                f.findings.pop();
            },
        },
        Plant {
            name: "an extra finding",
            input: "tiff-valid-le",
            guard: "findings",
            apply: |f| {
                f.findings.push(FindingF {
                    category: "Software".into(),
                    item: Some(0),
                    at: f.items[0].clone(),
                    thumb: None,
                    embedded: None,
                })
            },
        },
        Plant {
            name: "a finding in the wrong category",
            input: "tiff-valid-le",
            guard: "findings",
            apply: |f| f.findings[0].category = "DeviceId".into(),
        },
        // gps iff.
        Plant {
            name: "every Gps finding lost",
            input: "audit-exif-gps-and-thumbnail",
            guard: "gps_iff",
            apply: |f| f.findings.retain(|x| x.category != "Gps"),
        },
        Plant {
            name: "a Gps finding with no GPS tag",
            input: "tiff-valid-le",
            guard: "gps_iff",
            apply: |f| {
                f.findings.push(FindingF {
                    category: "Gps".into(),
                    item: Some(0),
                    at: f.items[0].clone(),
                    thumb: None,
                    embedded: None,
                })
            },
        },
        // thumbnail range.
        Plant {
            name: "a thumbnail range outside the blob",
            input: "audit-exif-gps-and-thumbnail",
            guard: "thumbnail",
            apply: |f| {
                let i = thumb_finding(f);
                f.findings[i].thumb = Some(ThumbF {
                    range: Some((u32::MAX - 1, 8)),
                    ffd8: false,
                });
            },
        },
        Plant {
            name: "an FF D8 flag true over bytes that do not start FF D8",
            input: "audit-exif-gps-and-thumbnail",
            guard: "thumbnail",
            apply: |f| {
                let i = thumb_finding(f);
                let t = f.findings[i].thumb.as_mut().expect("range");
                t.range = Some((0, 4));
                t.ffd8 = true;
            },
        },
        Plant {
            name: "an FF D8 flag false over a JPEG start",
            input: "audit-exif-gps-and-thumbnail",
            guard: "thumbnail",
            apply: |f| {
                let i = thumb_finding(f);
                f.findings[i].thumb.as_mut().expect("range").ffd8 = false;
            },
        },
        Plant {
            name: "an FF D8 flag without a range",
            input: "audit-exif-gps-and-thumbnail",
            guard: "thumbnail",
            apply: |f| {
                let i = thumb_finding(f);
                f.findings[i].thumb = Some(ThumbF {
                    range: None,
                    ffd8: true,
                });
            },
        },
        // health, both directions of `clean`.
        Plant {
            name: "clean constant-false on a clean file",
            input: "audit-exif-gps-and-thumbnail",
            guard: "health",
            apply: |f| f.health.clean = false,
        },
        Plant {
            name: "clean constant-true on an unreadable block",
            input: "jpeg-exif-bad-tiff",
            guard: "health",
            apply: |f| f.health.clean = true,
        },
        Plant {
            name: "a failed block not counted",
            input: "jpeg-exif-bad-tiff",
            guard: "health",
            apply: |f| f.health.failed_blocks = 0,
        },
        Plant {
            name: "truncation not flagged",
            input: GENERATED_BIG_INVENTORY,
            guard: "health",
            apply: |f| f.health.truncated = false,
        },
        Plant {
            name: "an issue not counted",
            input: "jpeg-exif-after-scan",
            guard: "health",
            apply: |f| f.health.jpeg_issues += 1,
        },
        // max severity.
        Plant {
            name: "no severity although findings exist",
            input: "audit-exif-gps-and-thumbnail",
            guard: "max_severity",
            apply: |f| f.max = None,
        },
        Plant {
            name: "a severity below a listed finding",
            input: "audit-exif-gps-and-thumbnail",
            guard: "max_severity",
            apply: |f| f.max = Some("Low".into()),
        },
        Plant {
            name: "a severity above every finding",
            input: "tiff-valid-le",
            guard: "max_severity",
            apply: |f| f.max = Some("High".into()),
        },
        // The IFD1-strips rule, both directions.
        Plant {
            name: "an IFD1 strips entry with no thumbnail finding",
            input: GENERATED_JPEG_IFD1_STRIPS,
            guard: "findings",
            apply: |f| f.findings.retain(|x| x.category != "Thumbnail"),
        },
        Plant {
            name: "a thumbnail finding on the wrong IFD1 entry",
            input: GENERATED_JPEG_IFD1_STRIPS,
            guard: "findings",
            apply: |f| {
                let i = thumb_finding(f);
                let other = f
                    .items
                    .iter()
                    .position(|x| {
                        *x != f.findings[i].at
                            && matches!(&x.what, What::Tag { ifd, .. } if ifd == "Ifd1")
                    })
                    .expect("another IFD1 entry");
                f.findings[i].at = f.items[other].clone();
                f.findings[i].item = Some(other);
            },
        },
    ]
}

#[test]
fn audit_harness_each_iff_invariant_goes_red_when_planted() {
    use exif_core::audit::audit;
    let plants = plants();
    // Every guard has at least one plant (so none is untested), and the
    // two-directional ones have more than one.
    for (name, _) in audit_invariants::GUARDS {
        assert!(
            plants.iter().any(|p| p.guard == name),
            "no plant for guard {name}"
        );
    }
    for p in &plants {
        let data = plant_input(p.input);
        let got = audit_invariants::facts(&audit(&data));
        let want = audit_invariants::rederive(&data);
        // CONTROL: the unplanted answer satisfies every guard.
        let control = audit_invariants::violations(&data, &got, &want);
        assert!(
            control.is_empty(),
            "{}: control on {}: {control:?}",
            p.name,
            p.input
        );
        // MUTATION: the planted answer is rejected by the named guard ALONE
        // (the other guards do not run), so an overlap between guards cannot
        // hide an untested one.
        let mut bad = got.clone();
        (p.apply)(&mut bad);
        assert_ne!(bad, got, "{}: the plant changed nothing", p.name);
        let alone = audit_invariants::run_guard(p.guard, &data, &bad, &want);
        assert!(
            alone.is_err(),
            "{}: guard {} did not reject the planted bug on {}",
            p.name,
            p.guard,
            p.input
        );
    }
    println!(
        "{} plants, each rejected by its own guard alone",
        plants.len()
    );
}

// ── SPEC-017: the total entry budget ─────────────────────────────────────────

include!("../fuzz/shared/entry_budget_invariants.rs");

fn tiff_seed(name: &str) -> Vec<u8> {
    let path = root().join("fuzz/seeds/tiff_ifd").join(name);
    fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// SPEC-066: the four seeds whose IFD table ends at the data end reach each
/// arm of the next-word rule: 0 and 2 bytes read and flagged (IFD0, and an Exif
/// IFD that is last in the data), 3 bytes still fatal.
#[test]
fn next_word_seeds_have_the_shapes_they_claim() {
    let at_end = |name: &str, want_ifds: usize, len: usize| {
        let data = tiff_seed(name);
        let c = Container::parse(&data).expect("parses");
        assert_eq!(c.ifds().len(), want_ifds, "{name}");
        let last = c.ifds().last().expect("an IFD");
        assert_eq!(last.next(), 0, "{name}");
        assert_eq!(last.next_at(), None, "{name}");
        assert_eq!(
            last.table_range().map(|r| r.end),
            Some(data.len()),
            "{name}"
        );
        assert_eq!(c.issues().len(), 1, "{name}");
        assert_eq!(
            c.issues()[0].error(),
            &Error::NextIfdPointerMissing {
                at: data.len() - len,
                len
            },
            "{name}"
        );
        assert_eq!(c.issues()[0].from_ifd(), want_ifds - 1, "{name}");
    };
    at_end("next-word-missing", 1, 0);
    at_end("next-word-two-bytes", 1, 2);
    at_end("exif-ifd-next-word-missing", 2, 0);
    // 3 bytes: nothing is read, by either reader.
    assert!(matches!(
        Container::parse(&tiff_seed("next-word-three-bytes")),
        Err(Error::Truncated { .. })
    ));
}

#[test]
fn new_tiff_seeds_have_the_shapes_they_claim() {
    use exif_core::tiff::entry_budget;

    // Exactly on the budget: clean.
    let exact = tiff_seed("entry-budget-exact");
    assert_eq!(exact.len(), 66);
    let c = Container::parse(&exact).expect("parses");
    assert!(c.is_clean(), "{:?}", c.issues());
    assert_eq!(c.entry_count(), 5);
    assert_eq!(c.entry_count(), entry_budget(exact.len()));

    // One over: the second sub-IFD is omitted whole, one issue.
    let over = tiff_seed("entry-budget-over");
    assert_eq!(over.len(), 78);
    let c = Container::parse(&over).expect("parses");
    assert_eq!(entry_budget(over.len()), 6);
    assert_eq!(c.entry_count(), 4);
    assert_eq!(c.ifds().len(), 2);
    assert_eq!(c.issues().len(), 1);
    assert_eq!(c.issues()[0].error(), &Error::TooManyEntries { limit: 6 });

    // The reduced hostile shape: 40 sub-IFDs of 255 entries in 3.3 KB.
    let many = tiff_seed("overlapping-subifds");
    assert!(many.len() < 4 * 1024, "{} bytes", many.len());
    let c = Container::parse(&many).expect("parses");
    let budget = entry_budget(many.len());
    assert_eq!(c.entry_count(), 1 + 255);
    assert!(c.entry_count() <= budget);
    assert!(
        c.entry_count() + 255 > budget,
        "the second sub-IFD must cross"
    );
    assert_eq!(c.ifds().len(), 2);
    assert_eq!(c.issues().len(), 1);
    assert_eq!(
        c.issues()[0].error(),
        &Error::TooManyEntries { limit: budget }
    );
    // Without the budget this file would have kept IFD0 and 40 sub-IFDs.
    let ifd0 = c.ifd0().expect("ifd0");
    assert_eq!(ifd0.entry(330).expect("SubIFDs").count(), 40);
}

#[test]
fn tiff_harness_entry_budget_invariants_hold_on_every_seed() {
    let mut seen = 0usize;
    for target in ["tiff_ifd", "audit"] {
        let dir = root().join("fuzz/seeds").join(target);
        for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = entry.expect("entry").path();
            let data = fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            entry_budget_invariants::check_input(&data);
            if let Ok(c) = Container::parse(&data) {
                entry_budget_invariants::check_container(&data, &c);
            }
            seen += 1;
        }
    }
    // SPEC-068: + the four C2PA audit seeds. SPEC-069: + three HEIC C2PA box
    // seeds (228 HEIC in all). SPEC-070: + two top-level `udta` seeds (230).
    assert_eq!(seen, 36 + 91 + 8 + 17 + 72 + 56 + 230 + 4);
    // The degenerate inputs too, and the generated big inventory.
    for data in audit_degenerate_inputs() {
        entry_budget_invariants::check_input(&data);
    }
    entry_budget_invariants::check_input(&big_inventory());
}

/// One planted bug, applied to the flattened answer of a seed; the named
/// guard, run ALONE, must reject it.
struct BudgetPlant {
    name: &'static str,
    seed: &'static str,
    guard: &'static str,
    apply: fn(&mut entry_budget_invariants::Shape),
}

fn budget_plants() -> Vec<BudgetPlant> {
    use entry_budget_invariants::Halt;
    vec![
        // The check removed: more entries than the budget are retained.
        BudgetPlant {
            name: "check removed (one entry over the budget retained)",
            seed: "entry-budget-exact",
            guard: "budget",
            apply: |s| {
                s.entry_count = s.budget + 1;
                s.reported_count = s.entry_count;
            },
        },
        BudgetPlant {
            name: "entry_count() disagrees with the IFDs",
            seed: "entry-budget-exact",
            guard: "budget",
            apply: |s| s.reported_count += 1,
        },
        // `>` against `>=`: a halt where the total only EQUALS the budget.
        BudgetPlant {
            name: "halts on an exact fit (>= instead of >)",
            seed: "entry-budget-over",
            guard: "crossing",
            apply: |s| s.declared_at_halt = Some(s.budget - s.entry_count),
        },
        // The refused IFD was recorded anyway: the omission is not atomic.
        BudgetPlant {
            name: "the refused IFD was recorded (omission not atomic)",
            seed: "entry-budget-over",
            guard: "crossing",
            apply: |s| {
                let at = s.issues[0].1.expect("offset");
                s.ifd_offsets.push(at);
            },
        },
        BudgetPlant {
            name: "wrong limit reported",
            seed: "entry-budget-over",
            guard: "crossing",
            apply: |s| s.limits[0] += 1,
        },
        BudgetPlant {
            name: "TooManyEntries pushed twice",
            seed: "entry-budget-over",
            guard: "once-last",
            apply: |s| {
                let again = s.issues[0];
                s.issues.push(again);
                s.limits.push(s.budget);
            },
        },
        BudgetPlant {
            name: "halt skipped (an issue recorded after it)",
            seed: "entry-budget-over",
            guard: "once-last",
            apply: |s| s.issues.push((Halt::Other, None)),
        },
        BudgetPlant {
            name: "TooManyIfds recorded with it",
            seed: "entry-budget-over",
            guard: "exclusive",
            apply: |s| s.issues.insert(0, (Halt::Ifds, None)),
        },
    ]
}

#[test]
fn entry_budget_plants_are_each_rejected_by_their_own_guard_alone() {
    let plants = budget_plants();
    for (name, _) in entry_budget_invariants::GUARDS {
        assert!(
            plants.iter().any(|p| p.guard == name),
            "no plant for guard {name}"
        );
    }
    for p in &plants {
        let data = tiff_seed(p.seed);
        let c = Container::parse(&data).expect("parses");
        let good = entry_budget_invariants::shape(&data, &c);
        // CONTROL: the unplanted answer satisfies every guard.
        let control = entry_budget_invariants::violations(&good);
        assert!(
            control.is_empty(),
            "{}: control on {}: {control:?}",
            p.name,
            p.seed
        );
        let mut bad = good.clone();
        (p.apply)(&mut bad);
        assert_ne!(bad, good, "{}: the plant changed nothing", p.name);
        // MUTATION: rejected by the named guard ALONE.
        assert!(
            entry_budget_invariants::run_guard(p.guard, &bad).is_err(),
            "{}: guard {} did not reject the planted bug on {}",
            p.name,
            p.guard,
            p.seed
        );
    }
    println!(
        "{} entry-budget plants, each rejected by its own guard alone",
        plants.len()
    );
}

// ── SPEC-013 F5: the audit harness's guards are linear in the input ─────────

/// A JPEG segment: `FF marker length payload` (the length counts its own two
/// bytes).
fn lin_seg(marker: u8, payload: &[u8]) -> Vec<u8> {
    let len = u16::try_from(payload.len() + 2).expect("segment fits");
    let mut v = vec![0xFF, marker];
    v.extend_from_slice(&len.to_be_bytes());
    v.extend_from_slice(payload);
    v
}

fn lin_jpeg(segments: &[Vec<u8>]) -> Vec<u8> {
    let mut d = vec![0xFF, 0xD8];
    for s in segments {
        d.extend_from_slice(s);
    }
    d.extend_from_slice(&lin_seg(0xDA, &[1, 1, 0, 0, 0x3F, 0]));
    d.extend_from_slice(&[0x12, 0x34, 0xFF, 0xD9]);
    d
}

/// The TIFF of one Exif block whose IFD1 holds `k` thumbnail-pointer entries:
/// the first `0x0201`/`0x0202` pair gives every `0x0201` entry a valid range,
/// so every one of the `k - 1` thumbnail findings has a range to re-read.
fn thumbnail_tiff(k: usize) -> Vec<u8> {
    let entry = |t: &mut Vec<u8>, tag: u16, v: u32| {
        t.extend_from_slice(&tag.to_le_bytes());
        t.extend_from_slice(&4u16.to_le_bytes());
        t.extend_from_slice(&1u32.to_le_bytes());
        t.extend_from_slice(&v.to_le_bytes());
    };
    let mut t = b"II\x2A\x00\x08\x00\x00\x00".to_vec();
    t.extend_from_slice(&0u16.to_le_bytes()); // IFD0: no entries
    t.extend_from_slice(&14u32.to_le_bytes()); // next: IFD1, right here
    t.extend_from_slice(&u16::try_from(k).expect("k").to_le_bytes());
    entry(&mut t, 0x0201, 0);
    entry(&mut t, 0x0202, 4);
    for _ in 2..k {
        entry(&mut t, 0x0201, 0);
    }
    t.extend_from_slice(&0u32.to_le_bytes());
    t
}

/// One Exif APP1 whose IFD1 holds `k` thumbnail-pointer entries.
fn many_thumbnails(k: usize) -> Vec<u8> {
    lin_jpeg(&[lin_seg(
        0xE1,
        &[&b"Exif\0\0"[..], &thumbnail_tiff(k)].concat(),
    )])
}

/// `n` JUMBF APP11 segments: `n` region items, each with one finding.
fn many_regions(n: usize) -> Vec<u8> {
    let one = lin_seg(
        0xEB,
        &[0x4A, 0x50, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x6A],
    );
    lin_jpeg(&vec![one; n])
}

/// Many findings AND many regions at once: `blocks` Exif blocks of 5,000
/// thumbnail entries (each under the 64 KiB segment limit; 4,999 findings
/// each) and `regions` JUMBF segments. A guard that rescans the findings once
/// per region item is `O(regions x findings)` here.
fn heavy_findings_and_regions(blocks: usize, regions: usize) -> Vec<u8> {
    let exif = lin_seg(0xE1, &[&b"Exif\0\0"[..], &thumbnail_tiff(5_000)].concat());
    let jumbf = lin_seg(
        0xEB,
        &[0x4A, 0x50, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x6A],
    );
    let mut segments = vec![exif; blocks];
    segments.extend(std::iter::repeat_n(jumbf, regions));
    lin_jpeg(&segments)
}

/// The rounds each measurement is repeated in; the minimum over them is kept.
const GUARD_TIME_ROUNDS: usize = 7;

/// Wall time of each audit guard on the small and the large input, measured in
/// interleaved rounds (small, large, small, large, ...) so a burst of load hits
/// both sides alike; the minimum over the rounds is kept for each. Returns
/// `(guard, small, large)`.
fn guard_times_interleaved(
    small: &[u8],
    large: &[u8],
) -> Vec<(&'static str, std::time::Duration, std::time::Duration)> {
    let prep = |d: &[u8]| {
        let a = exif_core::audit::audit(d);
        (audit_invariants::facts(&a), audit_invariants::rederive(d))
    };
    let (sg, sw) = prep(small);
    let (lg, lw) = prep(large);
    assert!(
        lg.findings.len() > 59_000 && sg.findings.len() > 14_000,
        "{} {}",
        lg.findings.len(),
        sg.findings.len()
    );
    let mut out = Vec::new();
    for (name, _) in audit_invariants::GUARDS {
        let mut best_s = std::time::Duration::MAX;
        let mut best_l = std::time::Duration::MAX;
        for _ in 0..GUARD_TIME_ROUNDS {
            let t = std::time::Instant::now();
            let r = audit_invariants::run_guard(name, small, &sg, &sw);
            best_s = best_s.min(t.elapsed());
            assert!(r.is_ok(), "{name}: {r:?}");
            let t = std::time::Instant::now();
            let r = audit_invariants::run_guard(name, large, &lg, &lw);
            best_l = best_l.min(t.elapsed());
            assert!(r.is_ok(), "{name}: {r:?}");
        }
        out.push((name, best_s, best_l));
    }
    out
}

/// A guard that is linear takes about 4 times as long on 4 times the input; a
/// quadratic one about 16 times. The bound sits between, and compares two runs
/// on the same host in the same process, so it does not depend on host speed.
const GUARD_TIME_RATIO_BOUND: u32 = 8;
/// Below this the small run is timer noise and the guard is not in question.
const GUARD_TIME_FLOOR: std::time::Duration = std::time::Duration::from_millis(5);
/// A quadratic guard exceeds the bound on every attempt; load noise has to hit
/// all of them to fail a linear one.
const GUARD_TIME_ATTEMPTS: usize = 3;

/// The work the guards do on `data` (counted, not timed), with the facts and
/// the re-derivation computed before the counter is reset.
fn guard_steps(data: &[u8]) -> (u64, usize, usize) {
    let a = exif_core::audit::audit(data);
    let got = audit_invariants::facts(&a);
    let want = audit_invariants::rederive(data);
    audit_invariants::reset_steps();
    let bad = audit_invariants::violations(data, &got, &want);
    assert!(
        bad.is_empty(),
        "guards fail on the linearity input: {bad:?}"
    );
    (
        audit_invariants::steps(),
        got.items.len(),
        got.findings.len(),
    )
}

/// F5 (HANDOFF-024): `g_category_shape`'s region loop and `g_thumbnail`'s
/// per-finding re-read were O(items x findings) and O(findings x input) on a
/// hostile JPEG. The guards now count their work; it must stay within a fixed
/// multiple of (items + findings + input bytes), however large the input, and
/// double when the input doubles.
#[test]
fn audit_harness_guards_are_linear_in_the_input() {
    let big_thumbs = many_thumbnails(5_000);
    let small_thumbs = many_thumbnails(2_500);
    let big_regions = many_regions(3_000);
    let small_regions = many_regions(1_500);
    // The shapes are what they claim.
    let (_, items, findings) = guard_steps(&big_thumbs);
    assert!(items >= 5_000 && findings >= 4_990, "{items} {findings}");
    let (_, items, findings) = guard_steps(&big_regions);
    assert!(items >= 3_000 && findings >= 3_000, "{items} {findings}");

    for (name, big, small) in [
        ("thumbnails", &big_thumbs, &small_thumbs),
        ("regions", &big_regions, &small_regions),
    ] {
        let (steps, items, findings) = guard_steps(big);
        let bound = 8 * (items + findings) as u64 + 2 * big.len() as u64;
        assert!(
            steps <= bound,
            "{name}: {steps} steps for {items} items, {findings} findings and {} bytes \
             (bound {bound}): a guard is not linear",
            big.len()
        );
        // Doubling the input at most doubles (with slack for rounding) the work.
        let (half, _, _) = guard_steps(small);
        println!("{name}: {half} steps at half size, {steps} at full ({bound} allowed)");
        assert!(
            steps <= 3 * half,
            "{name}: {half} steps at half the size, {steps} at full: not linear"
        );
    }

    // The counter above only sees the places a `tick()` sits. A guard can be
    // linear in the counter and quadratic in time (the SPEC-013 verify's `f5`
    // mutant restores a per-region rescan of the findings with no tick), so
    // each guard is also timed on an input with many findings and many regions
    // and on one a quarter of its size, in the same run: time(N) must stay
    // under 8 x time(N/4).
    let big = heavy_findings_and_regions(12, 4_000);
    let small = heavy_findings_and_regions(3, 1_000);
    let mut last_failures = Vec::new();
    for attempt in 1..=GUARD_TIME_ATTEMPTS {
        let times = guard_times_interleaved(&small, &big);
        let mut failures = Vec::new();
        let mut worst = 0.0f64;
        for (name, small_t, big_t) in &times {
            let ratio = big_t.as_secs_f64() / small_t.as_secs_f64().max(1e-9);
            let reference = (*small_t).max(GUARD_TIME_FLOOR);
            let effective = big_t.as_secs_f64() / reference.as_secs_f64();
            worst = worst.max(effective);
            println!(
                "attempt {attempt} guard {name}: {small_t:?} at N/4, {big_t:?} at N, ratio {ratio:.1} (against the floor {effective:.1})"
            );
            if *big_t >= reference * GUARD_TIME_RATIO_BOUND {
                failures.push(format!(
                    "guard {name} took {big_t:?} at N and {small_t:?} at N/4 (ratio {ratio:.1}, bound {GUARD_TIME_RATIO_BOUND})"
                ));
            }
        }
        println!("attempt {attempt}: worst effective ratio {worst:.1}");
        if failures.is_empty() {
            return;
        }
        last_failures = failures;
    }
    panic!("superlinear in time on all {GUARD_TIME_ATTEMPTS} attempts: {last_failures:?}");
}

// ── SPEC-014: the strip-policy preview guards ────────────────────────────────

use audit_invariants::PreviewInput;

fn preview_input_of(data: &[u8]) -> PreviewInput {
    let a = exif_core::audit::audit(data);
    let f = audit_invariants::facts(&a);
    audit_invariants::preview_input(data, &a, &f)
}

/// One little-endian IFD: `(tag, type, count, value-field)` entries (inline
/// values only), then the next-IFD offset.
fn le_ifd(entries: &[(u16, u16, u32, u32)], next: u32) -> Vec<u8> {
    let mut v = u16::try_from(entries.len())
        .expect("few")
        .to_le_bytes()
        .to_vec();
    for (tag, typ, count, val) in entries {
        v.extend_from_slice(&tag.to_le_bytes());
        v.extend_from_slice(&typ.to_le_bytes());
        v.extend_from_slice(&count.to_le_bytes());
        v.extend_from_slice(&val.to_le_bytes());
    }
    v.extend_from_slice(&next.to_le_bytes());
    v
}

/// A TIFF with a tag of each of the seven older tag categories (IFD0, ExifIFD, GPS,
/// IFD1), a MakerNote and an IFD1 thumbnail; every value is inline.
fn full_house_tiff_bytes() -> Vec<u8> {
    const A: u32 = 0x0000_0061; // "a\0" as an inline ASCII value
    let ifd0_len = 2 + 12 * 8 + 4;
    let exif_len = 2 + 12 * 3 + 4;
    let gps_len = 2 + 12 + 4;
    let exif_at = u32::try_from(8 + ifd0_len).expect("small");
    let gps_at = exif_at + u32::try_from(exif_len).expect("small");
    let ifd1_at = gps_at + u32::try_from(gps_len).expect("small");
    let mut t = b"II\x2A\x00\x08\x00\x00\x00".to_vec();
    t.extend(le_ifd(
        &[
            (0x010E, 2, 2, A), // FreeText
            (0x010F, 2, 2, A), // CameraModel
            (0x0131, 2, 2, A), // Software
            (0x0132, 2, 2, A), // Timestamps
            (0x013B, 2, 2, A), // Authorship
            (0x8769, 4, 1, exif_at),
            (0x8825, 4, 1, gps_at),
            (0xA431, 2, 2, A), // DeviceId
        ],
        ifd1_at,
    ));
    t.extend(le_ifd(
        &[(0x9003, 2, 2, A), (0xA431, 2, 2, A), (0x927C, 7, 4, A)],
        0,
    ));
    t.extend(le_ifd(&[(0x0001, 2, 2, A)], 0));
    t.extend(le_ifd(&[(0x0201, 4, 1, 0), (0x0202, 4, 1, 0)], 0));
    t
}

/// The full-house JPEG: that TIFF in an Exif APP1, plus XMP, IPTC, ICC, JUMBF.
fn full_house_jpeg_bytes() -> Vec<u8> {
    let iptc_data = [0x1C, 0x02, 0x05, 0x00, 0x01, b'T'];
    let mut res = b"8BIM".to_vec();
    res.extend_from_slice(&0x0404u16.to_be_bytes());
    res.extend_from_slice(&[0, 0, 0, 0, 0, 6]);
    res.extend_from_slice(&iptc_data);
    lin_jpeg(&[
        lin_seg(0xE1, &[&b"Exif\0\0"[..], &full_house_tiff_bytes()].concat()),
        lin_seg(
            0xE1,
            &[&b"http://ns.adobe.com/xap/1.0/\0"[..], &b"<x/>"[..]].concat(),
        ),
        lin_seg(0xED, &[&b"Photoshop 3.0\0"[..], &res].concat()),
        lin_seg(0xE2, b"ICC_PROFILE\0\x01\x01profile"),
        lin_seg(
            0xEB,
            &[0x4A, 0x50, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x6A],
        ),
    ])
}

#[test]
fn the_full_house_inputs_carry_every_category() {
    use exif_core::audit::{audit, Category};
    let tiff = full_house_tiff_bytes();
    let a = audit(&tiff);
    let have: Vec<Category> = a.findings().iter().map(|f| f.category).collect();
    for c in [
        Category::Gps,
        Category::DeviceId,
        Category::Authorship,
        Category::FreeText,
        Category::Timestamps,
        Category::CameraModel,
        Category::Software,
        Category::MakerNote,
        Category::Thumbnail,
    ] {
        assert!(have.contains(&c), "tiff lacks {c:?}");
    }
    assert!(a.health().clean);
    let jpeg = full_house_jpeg_bytes();
    let a = audit(&jpeg);
    let have: Vec<Category> = a.findings().iter().map(|f| f.category).collect();
    // The 13 DEC-008 categories; the two DEC-012 categories are carried by the
    // shape seeds (`shape_seeds_carry_the_two_dec_012_categories`) and `Rights`
    // (SPEC-033) by the `audit-copyright-only-le` seed, so the committed
    // full-house inputs and their golden reports stay as they were.
    for c in Category::ALL {
        if matches!(
            c,
            Category::EmbeddedImage | Category::OtherSegment | Category::Rights
        ) {
            continue;
        }
        assert!(have.contains(&c), "jpeg lacks {c:?}");
    }
    assert!(a.health().clean);
    audit_invariants::check(&tiff);
    audit_invariants::check(&jpeg);
}

#[test]
fn preview_guards_hold_on_every_seed_and_degenerate_inputs() {
    let mut inputs: Vec<(String, Vec<u8>)> = Vec::new();
    for target in ["tiff_ifd", "jpeg_segments", "audit"] {
        let dir = root().join("fuzz/seeds").join(target);
        for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = entry.expect("entry").path();
            let data = fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            inputs.push((path.display().to_string(), data));
        }
    }
    // SPEC-068: + the four C2PA audit seeds. SPEC-069: + three HEIC C2PA box
    // seeds (228 HEIC in all). SPEC-070: + two top-level `udta` seeds (230).
    assert_eq!(
        inputs.len(),
        36 + 37 + 8 + 91 + 8 + 17 + 17 + 72 + 56 + 230 + 4
    );
    for (i, d) in audit_degenerate_inputs().into_iter().enumerate() {
        inputs.push((format!("degenerate {i}"), d));
    }
    // A truncated audit (the inventory cap is overflowed) exercises rule 4's
    // conservative branch.
    inputs.push((GENERATED_BIG_INVENTORY.to_string(), big_inventory()));
    // The seeds hold no DeviceId, MakerNote or Jumbf-next-to-Exif shape; the
    // full-house inputs put every category in front of the guards.
    inputs.push(("full-house tiff".to_string(), full_house_tiff_bytes()));
    inputs.push(("full-house jpeg".to_string(), full_house_jpeg_bytes()));
    let mut with_findings = 0usize;
    let mut truncated = 0usize;
    for (name, data) in &inputs {
        let pin = preview_input_of(data);
        let bad = audit_invariants::preview_violations(&pin);
        assert!(bad.is_empty(), "{name}: {bad:?}");
        assert_eq!(pin.cases.len(), 6, "five presets and one custom");
        if !pin.findings.is_empty() {
            with_findings += 1;
        }
        if pin.truncated {
            truncated += 1;
        }
    }
    assert!(with_findings > 20, "inputs with findings: {with_findings}");
    assert_eq!(truncated, 1, "exactly the generated big inventory");
}

/// One planted bug in the flattened preview of `input`, which the named guard,
/// run ALONE, must reject.
struct PreviewPlant {
    name: &'static str,
    input: &'static str,
    guard: &'static str,
    apply: fn(&mut PreviewInput),
}

/// The index of the first disposition equal to `what` in case `case`.
fn disp_at(p: &PreviewInput, case: usize, what: &str) -> usize {
    p.cases[case]
        .got
        .dispositions
        .iter()
        .position(|d| d == what)
        .unwrap_or_else(|| panic!("no {what} disposition in case {case}"))
}

fn preview_plants() -> Vec<PreviewPlant> {
    const RICH: &str = "audit-exif-gps-and-thumbnail";
    // SPEC-032 / SPEC-039 (DEC-020): a PNG is audited and strippable, here
    // not clean (two Exif regions), so never reliable.
    const PNG: &str = "audit-png-two-exif-regions";
    vec![
        PreviewPlant {
            name: "a PNG preview reported reliable",
            input: PNG,
            guard: "preview_residual_and_reliable",
            apply: |p| p.cases[0].got.reliable = true,
        },
        PreviewPlant {
            name: "a PNG preview reported not strippable",
            input: PNG,
            guard: "preview_residual_and_reliable",
            apply: |p| p.cases[2].got.strippable = false,
        },
        PreviewPlant {
            // The first finding is CameraModel, which `gps` (case 0) keeps.
            name: "a PNG finding a preset keeps shown as removed",
            input: PNG,
            guard: "preview_dispositions",
            apply: |p| p.cases[0].got.dispositions[0] = "removed".into(),
        },
        PreviewPlant {
            name: "a PNG preset that removes less than the one before it",
            input: PNG,
            guard: "preview_nesting",
            apply: |p| p.cases[4].got.removed = 0,
        },
        // preview_shape
        PreviewPlant {
            name: "a disposition is missing",
            input: RICH,
            guard: "preview_shape",
            apply: |p| {
                p.cases[0].got.dispositions.pop();
            },
        },
        PreviewPlant {
            name: "a count disagrees with the tally of the dispositions",
            input: RICH,
            guard: "preview_shape",
            apply: |p| p.cases[0].got.kept += 1,
        },
        PreviewPlant {
            name: "residual is not kept plus kept-unread",
            input: RICH,
            guard: "preview_shape",
            apply: |p| p.cases[0].got.residual += 1,
        },
        PreviewPlant {
            name: "a kept disposition becomes removed with the counts untouched",
            input: RICH,
            guard: "preview_shape",
            apply: |p| {
                let i = disp_at(p, 0, "kept");
                p.cases[0].got.dispositions[i] = "removed".into();
            },
        },
        // preview_dispositions: removed and kept_unread, each direction.
        PreviewPlant {
            name: "an expected removed is missing",
            input: RICH,
            guard: "preview_dispositions",
            apply: |p| {
                let i = disp_at(p, 0, "removed");
                p.cases[0].got.dispositions[i] = "kept".into();
            },
        },
        PreviewPlant {
            name: "an unexpected removed appears",
            input: RICH,
            guard: "preview_dispositions",
            apply: |p| {
                let i = disp_at(p, 0, "kept");
                p.cases[0].got.dispositions[i] = "removed".into();
            },
        },
        PreviewPlant {
            name: "an expected kept_unread is missing",
            input: RICH,
            guard: "preview_dispositions",
            apply: |p| {
                let i = disp_at(p, 0, "kept_unread");
                p.cases[0].got.dispositions[i] = "kept".into();
            },
        },
        PreviewPlant {
            name: "an unexpected kept_unread appears",
            input: RICH,
            guard: "preview_dispositions",
            apply: |p| {
                let i = disp_at(p, 0, "kept");
                p.cases[0].got.dispositions[i] = "kept_unread".into();
            },
        },
        PreviewPlant {
            name: "dispositions in reverse order",
            input: RICH,
            guard: "preview_dispositions",
            apply: |p| p.cases[0].got.dispositions.reverse(),
        },
        // preview_nesting
        PreviewPlant {
            name: "removed shrinks along the presets",
            input: RICH,
            guard: "preview_nesting",
            apply: |p| p.cases[0].got.removed += 100,
        },
        PreviewPlant {
            name: "residual grows along the presets",
            input: RICH,
            guard: "preview_nesting",
            apply: |p| p.cases[1].got.residual += 100,
        },
        PreviewPlant {
            name: "everything leaves a residual finding",
            input: RICH,
            guard: "preview_nesting",
            apply: |p| p.cases[4].got.residual = 1,
        },
        PreviewPlant {
            name: "everything leaves a residual severity",
            input: RICH,
            guard: "preview_nesting",
            apply: |p| p.cases[4].got.residual_sev = Some("Low".into()),
        },
        // preview_residual_and_reliable
        PreviewPlant {
            name: "residual severity ignores the kept findings",
            input: RICH,
            guard: "preview_residual_and_reliable",
            apply: |p| {
                assert!(p.cases[0].want.residual_sev.is_some(), "premise");
                p.cases[0].got.residual_sev = None;
            },
        },
        PreviewPlant {
            name: "a residual severity appears where none remains",
            input: RICH,
            guard: "preview_residual_and_reliable",
            apply: |p| {
                assert!(p.cases[4].want.residual_sev.is_none(), "premise");
                p.cases[4].got.residual_sev = Some("High".into());
            },
        },
        PreviewPlant {
            name: "an unsupported file is reported reliable",
            input: "audit-bigtiff-magic",
            guard: "preview_residual_and_reliable",
            apply: |p| p.cases[0].got.reliable = true,
        },
        PreviewPlant {
            name: "a clean file is reported unreliable",
            input: "tiff-valid-le",
            guard: "preview_residual_and_reliable",
            apply: |p| p.cases[2].got.reliable = false,
        },
    ]
}

#[test]
fn each_preview_guard_goes_red_alone_when_planted() {
    let plants = preview_plants();
    for (name, _) in audit_invariants::PREVIEW_GUARDS {
        let n = plants.iter().filter(|p| p.guard == name).count();
        // Every preview guard is an iff or a two-sided bound: a plant for each
        // direction.
        assert!(n >= 2, "guard {name} has {n} plant(s), want at least two");
    }
    for p in &plants {
        let data = plant_input(p.input);
        let good = preview_input_of(&data);
        // CONTROL: the unplanted answer satisfies every preview guard.
        let control = audit_invariants::preview_violations(&good);
        assert!(
            control.is_empty(),
            "{}: control on {}: {control:?}",
            p.name,
            p.input
        );
        // MUTATION: rejected by the named guard ALONE.
        let mut bad = good.clone();
        (p.apply)(&mut bad);
        assert_ne!(
            format!("{bad:?}"),
            format!("{good:?}"),
            "{}: the plant changed nothing",
            p.name
        );
        let alone = audit_invariants::run_preview_guard(p.guard, &bad);
        assert!(
            alone.is_err(),
            "{}: guard {} did not reject the planted bug on {}",
            p.name,
            p.guard,
            p.input
        );
    }
    println!(
        "{} preview plants, each rejected by its own guard alone",
        plants.len()
    );
}

/// The work the preview guards do on `data`, counted not timed.
fn preview_guard_steps(data: &[u8]) -> (u64, usize) {
    let pin = preview_input_of(data);
    audit_invariants::reset_steps();
    let bad = audit_invariants::preview_violations(&pin);
    assert!(
        bad.is_empty(),
        "preview guards fail on the linearity input: {bad:?}"
    );
    (audit_invariants::steps(), pin.findings.len())
}

#[test]
fn preview_guards_are_linear() {
    for (name, big, small) in [
        ("thumbnails", many_thumbnails(5_000), many_thumbnails(2_500)),
        ("regions", many_regions(3_000), many_regions(1_500)),
    ] {
        let (steps, findings) = preview_guard_steps(&big);
        assert!(findings >= 2_900, "{name}: {findings} findings");
        // Six cases, three guards that touch every disposition: about 18 steps
        // per finding; a rescan per finding would be quadratic.
        let bound = 24 * findings as u64 + 64;
        assert!(
            steps <= bound,
            "{name}: {steps} steps for {findings} findings (bound {bound}): not linear"
        );
        let (half, _) = preview_guard_steps(&small);
        println!("{name}: {half} steps at half size, {steps} at full ({bound} allowed)");
        assert!(
            steps <= 3 * half,
            "{name}: {half} steps at half the size, {steps} at full: not linear"
        );
    }
}

// ── SPEC-015: the report renderers ───────────────────────────────────────────

include!("../fuzz/shared/render_check.rs");
include!("../fuzz/shared/render_invariants.rs");

use render_invariants::Ctx;

fn render_seed_path(name: &str) -> PathBuf {
    root().join("fuzz/seeds/audit_render").join(name)
}

fn render_seed(name: &str) -> Vec<u8> {
    let path = render_seed_path(name);
    fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn render_ctx(seed: &str) -> Ctx {
    render_invariants::build(&render_seed(seed))
}

const SEMICOLON: &str = "render-label-semicolon-formula";

const AUDIT_RENDER_SEEDS: [&str; 32] = [
    "render-ascii-payload-300-bytes",
    "render-empty-file",
    "render-full-house-jpeg-all-pii-inventory-values",
    "render-full-house-jpeg-custom-policy",
    "render-full-house-jpeg-everything-inventory",
    "render-full-house-jpeg-no-policy",
    "render-full-house-tiff-gps-values",
    "render-gif-all-pii-values",
    "render-heic-outside-udta-gps-inventory",
    "render-heic-real-all-pii-inventory-values",
    "render-heic-split-exif-everything-inventory-values",
    "render-label-255-bytes",
    "render-label-control-characters",
    "render-label-cr-lf",
    "render-label-empty-png",
    "render-label-formula-at",
    "render-label-formula-equals",
    "render-label-invalid-utf8",
    "render-label-invisible-characters",
    "render-label-quotes-comma",
    "render-label-right-to-left-override",
    "render-label-semicolon-formula",
    "render-png-all-pii-inventory-values",
    "render-png-signature-values",
    "render-shape-mpo-all-pii-inventory-values",
    "render-shape-mpo-custom-failure",
    "render-shape-mpo-everything-inventory",
    "render-shape-mpo-gps-values",
    "render-shape-split-app13-all-inventory-values",
    "render-shape-split-app13-gps",
    "render-shape-trailer-no-policy-inventory",
    "render-webp-gps-inventory-values",
];

const HOUSE_ALL_PII: &str = "render-full-house-jpeg-all-pii-inventory-values";
const HOUSE_EVERYTHING: &str = "render-full-house-jpeg-everything-inventory";
const LONG_ASCII: &str = "render-ascii-payload-300-bytes";
const PNG_VALUES: &str = "render-png-signature-values";
/// An unsupported file with a policy and values (the plants that need a file
/// that is not read at all).
const GIF_VALUES: &str = "render-gif-all-pii-values";
/// The PNG with inventory: audited and strippable (SPEC-039).
const PNG_INVENTORY: &str = "render-png-all-pii-inventory-values";

#[test]
fn audit_render_target_is_declared_and_runs_in_ci() {
    let fuzz = read("fuzz/Cargo.toml");
    assert!(
        fuzz.contains("name = \"audit_render\"") && fuzz.contains("fuzz_targets/audit_render.rs"),
        "fuzz/Cargo.toml must declare the audit_render bin"
    );
    for f in [
        "fuzz/fuzz_targets/audit_render.rs",
        "fuzz/shared/render_invariants.rs",
        "fuzz/shared/render_check.rs",
    ] {
        assert!(root().join(f).is_file(), "{f}");
    }
    let ci = read(".github/workflows/ci.yml");
    assert!(
        ci.contains("audit_render, cli_args, png_chunks, webp_riff, heic_boxes]"),
        "the fuzz-smoke matrix must run the audit_render target"
    );
    let app = read("app.just");
    assert!(
        app.contains("audit audit_render cli_args png_chunks webp_riff heic_boxes\"")
            && app.contains("`audit_render`"),
        "`just fuzz-smoke` must know audit_render"
    );
}

#[test]
fn audit_render_seeds_are_committed_and_have_the_shapes_they_claim() {
    use exif_core::audit::audit;
    let dir = root().join("fuzz/seeds/audit_render");
    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, AUDIT_RENDER_SEEDS, "the audit_render seed set");
    assert!(names.len() >= 14);

    let by = |n: &str| render_ctx(&format!("render-{n}"));
    // The two full-house inputs under several option bytes.
    let a = render_ctx(HOUSE_ALL_PII);
    assert_eq!(a.file, full_house_jpeg_bytes());
    assert_eq!(
        (a.policy, a.inventory, a.values),
        (Some(2), true, true),
        "all_pii, inventory, values"
    );
    let b = by("full-house-tiff-gps-values");
    assert_eq!(b.file, full_house_tiff_bytes());
    assert_eq!((b.policy, b.inventory, b.values), (Some(0), false, true));
    let e = render_ctx(HOUSE_EVERYTHING);
    assert_eq!(
        (e.policy, e.inventory, e.values, e.reason),
        (Some(4), true, false, 1)
    );
    let c = by("full-house-jpeg-custom-policy");
    assert_eq!(c.policy, Some(5));
    assert!(
        !c.removed.is_empty() && c.removed.len() < 13,
        "the seed's custom set is non-trivial: {:?}",
        c.removed
    );
    assert_eq!(by("full-house-jpeg-no-policy").policy, None);
    // Hostile labels.
    let label = |n: &str| by(n).label;
    assert!(label("label-control-characters").iter().any(|b| *b < 0x20));
    let q = label("label-quotes-comma");
    assert!(q.contains(&b'"') && q.contains(&b','));
    let crlf = label("label-cr-lf");
    assert!(crlf.windows(2).any(|w| w == b"\r\n"));
    assert!(std::str::from_utf8(&label("label-invalid-utf8")).is_err());
    // Invisible characters in a valid-UTF-8 label: the harness's own
    // `safe_text` must see them (zero-width space, BOM, soft hyphen, a tag
    // character).
    let invisible = label("label-invisible-characters");
    let text = String::from_utf8(invisible).expect("valid UTF-8");
    for c in ['\u{200B}', '\u{FEFF}', '\u{AD}', '\u{E0041}', 'a', 'b'] {
        assert!(text.contains(c), "{c:?}");
    }
    assert!(by("label-invisible-characters").values);
    // lossy-ok: not ExifTool output (our own label bytes)
    assert!(String::from_utf8_lossy(&label("label-right-to-left-override")).contains('\u{202E}'));
    assert_eq!(label("label-formula-equals"), b"=cmd|' /C calc'!A0");
    assert_eq!(label("label-formula-at"), b"@SUM(1)");
    assert_eq!(label("label-semicolon-formula"), b"a;=1+cmd|' /C calc'!A0");
    assert_eq!(label("label-255-bytes").len(), 255);
    assert!(label("label-empty-png").is_empty());
    // A 300-byte ASCII payload: the excerpt is cut and flagged.
    let long = render_ctx(LONG_ASCII);
    assert!(long.values && long.payloads.iter().flatten().any(|p| p.len() == 65));
    assert!(long.json.contains("\"truncated\":true"));
    // A PNG (GPS Exif, keywords, XMP, `tIME`, trailer: audited, strippable), a WebP, a GIF that stays unsupported, and an empty file.
    let png = render_ctx(PNG_VALUES);
    assert_eq!(format!("{:?}", audit(&png.file).kind()), "Png");
    assert!(png.json.contains("\"strippable\":true"));
    assert!(!png.text.contains("not strippable"));
    let webp = render_ctx("render-webp-gps-inventory-values");
    assert_eq!(format!("{:?}", audit(&webp.file).kind()), "Webp");
    let gif = render_ctx("render-gif-all-pii-values");
    assert_eq!(format!("{:?}", audit(&gif.file).kind()), "Unsupported(Gif)");
    let empty = by("empty-file");
    assert!(empty.file.is_empty());
    assert_eq!(
        format!("{:?}", audit(&empty.file).kind()),
        "Unsupported(Empty)"
    );
    // The hostile labels reach the outputs escaped, never raw.
    for n in AUDIT_RENDER_SEEDS {
        let c = render_ctx(n);
        assert!(
            c.text.chars().all(|ch| !ch.is_control() || ch == '\n'),
            "{n}"
        );
    }
}

#[test]
fn the_two_full_house_inputs_are_audit_seeds() {
    assert_eq!(
        audit_seed("audit-full-house-tiff"),
        full_house_tiff_bytes(),
        "the TIFF seed is the full-house TIFF of the layout tests"
    );
    assert_eq!(audit_seed("audit-full-house-jpeg"), full_house_jpeg_bytes());
    // And the real audit target's guards hold on them.
    audit_invariants::check(&audit_seed("audit-full-house-tiff"));
    audit_invariants::check(&audit_seed("audit-full-house-jpeg"));
    // They carry every category, so the preview guards discriminate on them.
    let jpeg = audit_seed("audit-full-house-jpeg");
    let a = exif_core::audit::audit(&jpeg);
    for c in exif_core::audit::Category::ALL {
        // `Rights` is carried by `audit-copyright-only-le` (SPEC-033).
        if matches!(
            c,
            exif_core::audit::Category::EmbeddedImage
                | exif_core::audit::Category::OtherSegment
                | exif_core::audit::Category::Rights
        ) {
            continue;
        }
        assert!(a.findings_in(c).count() > 0, "{c:?}");
    }
}

/// Every committed seed of the four targets, plus the degenerate inputs and
/// the full-house inputs, as raw `audit_render` inputs (the first bytes pick
/// the options, so each is some case).
fn render_harness_inputs() -> Vec<(String, Vec<u8>)> {
    let mut inputs: Vec<(String, Vec<u8>)> = Vec::new();
    for target in ["tiff_ifd", "jpeg_segments", "audit", "audit_render"] {
        let dir = root().join("fuzz/seeds").join(target);
        for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = entry.expect("entry").path();
            let data = fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            inputs.push((path.display().to_string(), data));
        }
    }
    for (i, d) in audit_degenerate_inputs().into_iter().enumerate() {
        inputs.push((format!("degenerate {i}"), d));
    }
    inputs.push(("full-house tiff".into(), full_house_tiff_bytes()));
    inputs.push(("full-house jpeg".into(), full_house_jpeg_bytes()));
    inputs
}

/// A little-endian TIFF with one ASCII Make holding `payload`.
fn make_tiff(payload: &[u8]) -> Vec<u8> {
    let mut p = payload.to_vec();
    p.push(0);
    let mut t = b"II\x2A\x00\x08\x00\x00\x00".to_vec();
    t.extend_from_slice(&1u16.to_le_bytes());
    t.extend_from_slice(&0x010Fu16.to_le_bytes());
    t.extend_from_slice(&2u16.to_le_bytes());
    t.extend_from_slice(&u32::try_from(p.len()).expect("small").to_le_bytes());
    t.extend_from_slice(&26u32.to_le_bytes());
    t.extend_from_slice(&0u32.to_le_bytes());
    t.extend_from_slice(&p);
    t
}

#[test]
fn render_harness_holds_on_every_seed_and_degenerate_inputs() {
    let inputs = render_harness_inputs();
    for (name, data) in &inputs {
        let bad = render_invariants::violations(&render_invariants::build(data));
        assert!(bad.is_empty(), "{name}: {bad:?}");
    }
    // Every option byte over a rich input and a hostile one: all 256 option
    // bytes (policies, inventory, values, reasons).
    let rich = full_house_jpeg_bytes();
    for opt in 0..=255u8 {
        for (label_len, extra) in [
            (0u8, &rich[..]),
            (4, &rich[..]),
            (3, &b"\xFF\xFE\x00ab"[..]),
        ] {
            let mut input = vec![opt, label_len];
            input.extend_from_slice(&b"=a,\"\r\x1b"[..usize::from(label_len).min(7)]);
            input.extend_from_slice(extra);
            render_invariants::check(&input);
        }
    }
    // Hostile text is ignored by the phrase check: a label, a failure detail
    // and an excerpt that say "safe", "clean file" and "no personal data" are
    // data, not the report's own words.
    let t = make_tiff(b"safe no personal data clean file");
    let c = render_invariants::build_case(
        &t,
        b"safe clean file no personal data",
        b"safe",
        render_invariants::CaseOpts {
            policy: Some(2),
            custom_byte: 0,
            inventory: true,
            values: true,
            reason: 0,
        },
    );
    assert!(c.text.contains("safe clean file no personal data"));
    assert!(render_invariants::violations(&c).is_empty());
    // Found by the fuzzer: an empty label and a failure detail that ends in
    // "file: " put the label line text inside another line.
    let c = render_invariants::build_case(
        b"",
        b"",
        b"x file: ",
        render_invariants::CaseOpts {
            policy: None,
            custom_byte: 0,
            inventory: false,
            values: false,
            reason: 0,
        },
    );
    assert!(c.text.contains("file: \n"));
    assert!(render_invariants::violations(&c).is_empty());
    // Hostile bytes in every position at once.
    render_invariants::check(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00]);
    render_invariants::check(&[]);
    render_invariants::check(&[0x1B]);
    println!("{} inputs", inputs.len());
}

/// One planted bug: a wrong output (or summary) put into the case built from
/// `input`, which the named guard, run ALONE, must reject.
struct RenderPlant {
    name: &'static str,
    input: &'static str,
    guard: &'static str,
    apply: fn(&mut Ctx),
}

fn rep(s: &mut String, from: &str, to: &str) {
    assert!(
        s.contains(from),
        "the plant's anchor {from:?} is not in the output"
    );
    *s = s.replacen(from, to, 1);
}

/// Add one to the digit run right after `marker`.
fn bump_after(s: &mut String, marker: &str) {
    let at = s.find(marker).unwrap_or_else(|| panic!("no {marker:?}")) + marker.len();
    let digits: String = s[at..].chars().take_while(char::is_ascii_digit).collect();
    let n: u64 = digits.parse().expect("a number");
    s.replace_range(at..at + digits.len(), &(n + 1).to_string());
}

fn csv_rows_of(s: &str) -> Vec<String> {
    s.split_inclusive("\r\n").map(str::to_string).collect()
}

/// Every plant the generic render-guard test runs: the fact guards' plants and
/// the builder guard's.
fn render_plants() -> Vec<RenderPlant> {
    let mut all = fact_render_plants();
    all.extend(builder_plants().into_iter().map(|p| RenderPlant {
        name: p.name,
        input: p.input,
        guard: "builder_equals_oneshot",
        apply: p.apply,
    }));
    all
}

fn fact_render_plants() -> Vec<RenderPlant> {
    vec![
        // SPEC-032 / SPEC-039 (DEC-020): a PNG is audited and strippable.
        RenderPlant {
            name: "a PNG preview reported not strippable (JSON)",
            input: PNG_INVENTORY,
            guard: "json_facts",
            apply: |c| rep(&mut c.json, "\"strippable\":true", "\"strippable\":false"),
        },
        RenderPlant {
            name: "a PNG preview reported not reliable (JSON)",
            input: PNG_INVENTORY,
            guard: "json_facts",
            apply: |c| rep(&mut c.json, "\"reliable\":true", "\"reliable\":false"),
        },
        RenderPlant {
            name: "a PNG finding shown as not strippable (CSV)",
            input: PNG_INVENTORY,
            guard: "csv_rows",
            apply: |c| rep(&mut c.csv, ",removed,", ",not_strippable,"),
        },
        RenderPlant {
            name: "a clean strippable PNG counted as an unreliable file",
            input: PNG_INVENTORY,
            guard: "summary_facts",
            apply: |c| {
                c.summary.reliable = 0;
                c.summary.unreliable = 1;
            },
        },
        // json_wellformed
        RenderPlant {
            name: "a trailing comma in the files array",
            input: HOUSE_ALL_PII,
            guard: "json_wellformed",
            apply: |c| rep(&mut c.json, "]}\n", ",]}\n"),
        },
        RenderPlant {
            name: "the document is cut in half",
            input: HOUSE_ALL_PII,
            guard: "json_wellformed",
            apply: |c| {
                let n = c.json.len() / 2;
                c.json.truncate(n);
            },
        },
        RenderPlant {
            name: "a raw control character inside a string",
            input: HOUSE_ALL_PII,
            guard: "json_wellformed",
            apply: |c| rep(&mut c.json, "\"label\":\"", "\"label\":\"\u{1}"),
        },
        RenderPlant {
            name: "a duplicate key",
            input: HOUSE_ALL_PII,
            guard: "json_wellformed",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"schema_version\":2,",
                    "\"schema_version\":2,\"schema_version\":2,",
                )
            },
        },
        RenderPlant {
            name: "a lone surrogate escape",
            input: HOUSE_ALL_PII,
            guard: "json_wellformed",
            apply: |c| rep(&mut c.json, "\"label\":\"", "\"label\":\"\\ud800"),
        },
        // json_shape
        RenderPlant {
            name: "a key is renamed",
            input: HOUSE_ALL_PII,
            guard: "json_shape",
            apply: |c| rep(&mut c.json, "\"status\":", "\"state\":"),
        },
        RenderPlant {
            name: "two keys swap places",
            input: HOUSE_ALL_PII,
            guard: "json_shape",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"inventory\":true,\"values\":true}",
                    "\"values\":true,\"inventory\":true}",
                )
            },
        },
        RenderPlant {
            name: "an enumeration value outside its set",
            input: HOUSE_ALL_PII,
            guard: "json_shape",
            apply: |c| rep(&mut c.json, "\"status\":\"ok\"", "\"status\":\"fine\""),
        },
        RenderPlant {
            name: "a negative count",
            input: HOUSE_ALL_PII,
            guard: "json_shape",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"summary\":{\"files\":2",
                    "\"summary\":{\"files\":-2",
                )
            },
        },
        RenderPlant {
            name: "an extra key",
            input: HOUSE_ALL_PII,
            guard: "json_shape",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"schema_version\":2,",
                    "\"schema_version\":2,\"extra\":0,",
                )
            },
        },
        RenderPlant {
            name: "a severity outside its set",
            input: HOUSE_ALL_PII,
            guard: "json_shape",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"severity\":\"medium\"",
                    "\"severity\":\"urgent\"",
                )
            },
        },
        RenderPlant {
            name: "a tag number not in 0xNNNN form",
            input: HOUSE_ALL_PII,
            guard: "json_shape",
            apply: |c| rep(&mut c.json, "\"tag\":\"0x010e\"", "\"tag\":\"0x10e\""),
        },
        // json_facts: both directions of the status iff
        RenderPlant {
            name: "a clean file reported with issues",
            input: HOUSE_ALL_PII,
            guard: "json_facts",
            apply: |c| rep(&mut c.json, "\"status\":\"ok\"", "\"status\":\"issues\""),
        },
        RenderPlant {
            name: "an unsupported file reported ok",
            input: GIF_VALUES,
            guard: "json_facts",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"status\":\"unsupported\"",
                    "\"status\":\"ok\"",
                )
            },
        },
        RenderPlant {
            name: "a finding in the wrong category",
            input: HOUSE_ALL_PII,
            guard: "json_facts",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"category\":\"free_text\"",
                    "\"category\":\"gps\"",
                )
            },
        },
        RenderPlant {
            name: "a finding at the wrong tag",
            input: HOUSE_ALL_PII,
            guard: "json_facts",
            apply: |c| rep(&mut c.json, "\"tag\":\"0x010e\"", "\"tag\":\"0x010f\""),
        },
        RenderPlant {
            name: "a removed finding reported kept",
            input: HOUSE_ALL_PII,
            guard: "json_facts",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"disposition\":\"removed\"",
                    "\"disposition\":\"kept\"",
                )
            },
        },
        RenderPlant {
            name: "a kept_unread finding reported kept",
            input: HOUSE_ALL_PII,
            guard: "json_facts",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"disposition\":\"kept_unread\"",
                    "\"disposition\":\"kept\"",
                )
            },
        },
        RenderPlant {
            name: "the label is changed",
            input: HOUSE_ALL_PII,
            guard: "json_facts",
            apply: |c| {
                rep(
                    &mut c.json,
                    "photos/full-house.jpg",
                    "photos/full-house.jpG",
                )
            },
        },
        RenderPlant {
            name: "residual findings are off by one on a reliable preview",
            input: HOUSE_ALL_PII,
            guard: "json_facts",
            apply: |c| bump_after(&mut c.json, "\"reliable\":true,\"residual_findings\":"),
        },
        RenderPlant {
            name: "residual findings printed for an unreliable preview",
            input: GIF_VALUES,
            guard: "json_facts",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"reliable\":false,\"residual_findings\":null",
                    "\"reliable\":false,\"residual_findings\":0",
                )
            },
        },
        RenderPlant {
            name: "an excerpt text is wrong",
            input: HOUSE_ALL_PII,
            guard: "json_facts",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"value\":{\"text\":\"a\"",
                    "\"value\":{\"text\":\"b\"",
                )
            },
        },
        RenderPlant {
            name: "an excerpt is missing with values on",
            input: HOUSE_ALL_PII,
            guard: "json_facts",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"value\":{\"text\":\"a\",\"truncated\":false}",
                    "\"value\":null",
                )
            },
        },
        RenderPlant {
            name: "an inventory item names a category it has no finding for",
            input: HOUSE_ALL_PII,
            guard: "json_facts",
            apply: |c| {
                let at = c.json.find("\"inventory\":[").expect("inventory");
                let tail = c.json.split_off(at);
                c.json
                    .push_str(&tail.replacen("\"category\":null", "\"category\":\"gps\"", 1));
            },
        },
        RenderPlant {
            name: "the inventory item count is off by one",
            input: HOUSE_ALL_PII,
            guard: "json_facts",
            apply: |c| bump_after(&mut c.json, "\"inventory_items\":"),
        },
        RenderPlant {
            name: "the failure reason is changed",
            input: HOUSE_EVERYTHING,
            guard: "json_facts",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"reason\":\"too_large\"",
                    "\"reason\":\"other\"",
                )
            },
        },
        // csv_wellformed
        RenderPlant {
            name: "the final CRLF is missing",
            input: HOUSE_ALL_PII,
            guard: "csv_wellformed",
            apply: |c| {
                c.csv.pop();
                c.csv.pop();
            },
        },
        RenderPlant {
            name: "a ragged row",
            input: HOUSE_ALL_PII,
            guard: "csv_wellformed",
            apply: |c| rep(&mut c.csv, ",removed,a,false\r\n", ",removed,a\r\n"),
        },
        RenderPlant {
            name: "a bare LF line end",
            input: HOUSE_ALL_PII,
            guard: "csv_wellformed",
            apply: |c| rep(&mut c.csv, "\r\nphotos", "\nphotos"),
        },
        RenderPlant {
            name: "a bare quote in an unquoted field",
            input: HOUSE_ALL_PII,
            guard: "csv_wellformed",
            apply: |c| rep(&mut c.csv, "\r\nphotos/", "\r\npho\"tos/"),
        },
        RenderPlant {
            name: "an unterminated quoted field",
            input: HOUSE_ALL_PII,
            guard: "csv_wellformed",
            apply: |c| rep(&mut c.csv, "\r\nphotos/", "\r\n\"photos/"),
        },
        // csv_rows
        RenderPlant {
            name: "the header is changed",
            input: HOUSE_ALL_PII,
            guard: "csv_rows",
            apply: |c| rep(&mut c.csv, "value_truncated", "value_trunc"),
        },
        RenderPlant {
            name: "a row is missing",
            input: HOUSE_ALL_PII,
            guard: "csv_rows",
            apply: |c| {
                let mut rows = csv_rows_of(&c.csv);
                rows.remove(2);
                c.csv = rows.concat();
            },
        },
        RenderPlant {
            name: "the failed file has no row",
            input: HOUSE_ALL_PII,
            guard: "csv_rows",
            apply: |c| {
                let mut rows = csv_rows_of(&c.csv);
                rows.pop();
                c.csv = rows.concat();
            },
        },
        RenderPlant {
            name: "an inventory item without a finding is dropped",
            input: HOUSE_ALL_PII,
            guard: "csv_rows",
            apply: |c| {
                let mut rows = csv_rows_of(&c.csv);
                let at = rows
                    .iter()
                    .position(|r| r.contains(",0x8769,"))
                    .expect("pointer");
                rows.remove(at);
                c.csv = rows.concat();
            },
        },
        RenderPlant {
            name: "a label that starts a formula is not guarded",
            input: HOUSE_ALL_PII,
            guard: "csv_rows",
            apply: |c| {
                rep(
                    &mut c.csv,
                    "\r\nphotos/full-house.jpg,",
                    "\r\n=photos/full-house.jpg,",
                )
            },
        },
        RenderPlant {
            name: "a label is guarded that needs no guard",
            input: HOUSE_ALL_PII,
            guard: "csv_rows",
            apply: |c| {
                rep(
                    &mut c.csv,
                    "\r\nphotos/full-house.jpg,",
                    "\r\n'photos/full-house.jpg,",
                )
            },
        },
        RenderPlant {
            name: "a finding row names the wrong category",
            input: HOUSE_ALL_PII,
            guard: "csv_rows",
            apply: |c| rep(&mut c.csv, ",free_text,", ",gps,"),
        },
        RenderPlant {
            name: "a field with a semicolon written unquoted",
            input: SEMICOLON,
            guard: "csv_rows",
            apply: |c| {
                rep(
                    &mut c.csv,
                    "\"a;=1+cmd|' /C calc'!A0\"",
                    "a;=1+cmd|' /C calc'!A0",
                )
            },
        },
        RenderPlant {
            name: "a plain field written quoted",
            input: SEMICOLON,
            guard: "csv_rows",
            apply: |c| rep(&mut c.csv, ",tiff,", ",\"tiff\","),
        },
        // text_safe
        RenderPlant {
            name: "a zero-width space",
            input: HOUSE_ALL_PII,
            guard: "text_safe",
            apply: |c| c.text.insert(3, '\u{200B}'),
        },
        RenderPlant {
            name: "a tag character",
            input: HOUSE_ALL_PII,
            guard: "text_safe",
            apply: |c| c.text.insert(3, '\u{E0041}'),
        },
        RenderPlant {
            name: "a soft hyphen and a BOM",
            input: HOUSE_ALL_PII,
            guard: "text_safe",
            apply: |c| {
                c.text.insert(3, '\u{AD}');
                c.text.insert(3, '\u{FEFF}');
            },
        },
        RenderPlant {
            name: "a terminal escape character",
            input: HOUSE_ALL_PII,
            guard: "text_safe",
            apply: |c| c.text.insert(0, '\u{1b}'),
        },
        RenderPlant {
            name: "a right-to-left override",
            input: HOUSE_ALL_PII,
            guard: "text_safe",
            apply: |c| c.text.insert(3, '\u{202E}'),
        },
        RenderPlant {
            name: "a C1 control",
            input: HOUSE_ALL_PII,
            guard: "text_safe",
            apply: |c| c.text.insert(3, '\u{85}'),
        },
        RenderPlant {
            name: "a DEL",
            input: HOUSE_ALL_PII,
            guard: "text_safe",
            apply: |c| c.text.insert(3, '\u{7f}'),
        },
        RenderPlant {
            name: "the word safe",
            input: HOUSE_ALL_PII,
            guard: "text_safe",
            apply: |c| c.text.push_str("this report is safe\n"),
        },
        RenderPlant {
            name: "the phrase clean file",
            input: HOUSE_ALL_PII,
            guard: "text_safe",
            apply: |c| c.text.push_str("a clean file\n"),
        },
        RenderPlant {
            name: "the phrase no personal data",
            input: GIF_VALUES,
            guard: "text_safe",
            apply: |c| c.text.push_str("  No Personal Data\n"),
        },
        RenderPlant {
            name: "the text is not deterministic",
            input: HOUSE_ALL_PII,
            guard: "text_safe",
            apply: |c| c.text_again.push('x'),
        },
        RenderPlant {
            name: "the label line is wrong",
            input: HOUSE_ALL_PII,
            guard: "text_safe",
            apply: |c| {
                rep(
                    &mut c.text,
                    "file: photos/full-house.jpg",
                    "file: photos/other.jpg",
                )
            },
        },
        RenderPlant {
            name: "no final newline",
            input: HOUSE_ALL_PII,
            guard: "text_safe",
            apply: |c| {
                c.text.pop();
            },
        },
        // values_gate: values off
        RenderPlant {
            name: "a JSON excerpt with values off",
            input: HOUSE_EVERYTHING,
            guard: "values_gate",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"value\":null",
                    "\"value\":{\"text\":\"a\",\"truncated\":false}",
                )
            },
        },
        RenderPlant {
            name: "a CSV excerpt with values off",
            input: HOUSE_EVERYTHING,
            guard: "values_gate",
            apply: |c| rep(&mut c.csv, ",removed,,\r\n", ",removed,a,false\r\n"),
        },
        RenderPlant {
            name: "a text excerpt with values off",
            input: HOUSE_EVERYTHING,
            guard: "values_gate",
            apply: |c| {
                rep(
                    &mut c.text,
                    " block=0 segment=0",
                    " value=\"a\" block=0 segment=0",
                )
            },
        },
        // values_gate: values on
        RenderPlant {
            name: "an excerpt flagged truncated that is not",
            input: HOUSE_ALL_PII,
            guard: "values_gate",
            apply: |c| rep(&mut c.json, "\"truncated\":false", "\"truncated\":true"),
        },
        RenderPlant {
            name: "a cut excerpt not flagged truncated",
            input: LONG_ASCII,
            guard: "values_gate",
            apply: |c| rep(&mut c.json, "\"truncated\":true", "\"truncated\":false"),
        },
        RenderPlant {
            name: "an excerpt longer than 64 source bytes",
            input: LONG_ASCII,
            guard: "values_gate",
            apply: |c| {
                let long = "x".repeat(300);
                rep(&mut c.json, "\"text\":\"", &format!("\"text\":\"{long}"))
            },
        },
        RenderPlant {
            name: "a text excerpt is missing with values on",
            input: HOUSE_ALL_PII,
            guard: "values_gate",
            apply: |c| rep(&mut c.text, " value=\"a\"", ""),
        },
        RenderPlant {
            name: "the CSV truncated flag disagrees",
            input: HOUSE_ALL_PII,
            guard: "values_gate",
            apply: |c| rep(&mut c.csv, ",a,false\r\n", ",a,true\r\n"),
        },
        // summary_facts
        RenderPlant {
            name: "ok is counted twice",
            input: HOUSE_ALL_PII,
            guard: "summary_facts",
            apply: |c| c.summary.ok += 1,
        },
        RenderPlant {
            name: "findings are over-counted",
            input: HOUSE_ALL_PII,
            guard: "summary_facts",
            apply: |c| c.summary.findings += 1,
        },
        RenderPlant {
            name: "a category count is off by one",
            input: HOUSE_ALL_PII,
            guard: "summary_facts",
            apply: |c| c.summary.by_category[0].1 += 1,
        },
        RenderPlant {
            name: "reliable and unreliable swapped",
            input: HOUSE_ALL_PII,
            guard: "summary_facts",
            apply: |c| {
                c.summary.reliable = 0;
                c.summary.unreliable = 1;
            },
        },
        RenderPlant {
            name: "residual findings missing with a policy",
            input: HOUSE_ALL_PII,
            guard: "summary_facts",
            apply: |c| c.summary.residual = None,
        },
        RenderPlant {
            name: "an unreliable file's residuals are counted",
            input: GIF_VALUES,
            guard: "summary_facts",
            apply: |c| c.summary.residual = Some(3),
        },
        RenderPlant {
            name: "a zero residual over no reliable file (summary)",
            input: GIF_VALUES,
            guard: "summary_facts",
            apply: |c| c.summary.residual = Some(0),
        },
        RenderPlant {
            name: "a zero residual over no reliable file (JSON summary)",
            input: GIF_VALUES,
            guard: "summary_facts",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"residual_findings\":null,\"reliable_files\"",
                    "\"residual_findings\":0,\"reliable_files\"",
                )
            },
        },
        RenderPlant {
            name: "the maximum severity is wrong",
            input: HOUSE_ALL_PII,
            guard: "summary_facts",
            apply: |c| c.summary.max_severity = Some("Low".into()),
        },
        RenderPlant {
            name: "the JSON summary disagrees",
            input: HOUSE_ALL_PII,
            guard: "summary_facts",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"summary\":{\"files\":2",
                    "\"summary\":{\"files\":3",
                )
            },
        },
        RenderPlant {
            name: "unsupported is counted as zero",
            input: GIF_VALUES,
            guard: "summary_facts",
            apply: |c| {
                rep(
                    &mut c.json,
                    "\"unsupported\":1,\"unreadable\":0",
                    "\"unsupported\":0,\"unreadable\":0",
                )
            },
        },
        // render_linear
        RenderPlant {
            name: "a JSON document far larger than its items",
            input: HOUSE_ALL_PII,
            guard: "render_linear",
            apply: |c| c.json.push_str(&" ".repeat(10_000_000)),
        },
        RenderPlant {
            name: "a text report far larger than its items",
            input: HOUSE_ALL_PII,
            guard: "render_linear",
            apply: |c| c.text.push_str(&"x".repeat(10_000_000)),
        },
        RenderPlant {
            name: "a CSV with far more rows than items",
            input: HOUSE_ALL_PII,
            guard: "render_linear",
            apply: |c| c.csv.push_str(&"a\r\n".repeat(10_000)),
        },
    ]
}

// ── SPEC-018: the builder guard (`builder_equals_oneshot`) ───────────────────

/// Which side of a comparison a plant breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    /// The builder is wrong, the one-shot is right.
    Builder,
    /// The builder is right, the one-shot (or the bookkeeping) is wrong.
    OneShot,
}

struct BuilderPlant {
    name: &'static str,
    input: &'static str,
    side: Side,
    apply: fn(&mut Ctx),
}

/// Index of a pair by name (`scenario/format`).
fn pair_at(c: &Ctx, name: &str) -> usize {
    c.pairs
        .iter()
        .position(|p| p.name == name)
        .unwrap_or_else(|| panic!("no comparison {name}"))
}

/// Change one letter's case: the same length, different content.
fn same_length_corrupt(s: &mut String) {
    let before = s.len();
    let at = s
        .char_indices()
        .find(|(_, ch)| ch.is_ascii_alphabetic())
        .map(|(i, _)| i)
        .expect("a letter to flip");
    let flipped = if s[at..].starts_with(|c: char| c.is_ascii_lowercase()) {
        s[at..at + 1].to_ascii_uppercase()
    } else {
        s[at..at + 1].to_ascii_lowercase()
    };
    s.replace_range(at..at + 1, &flipped);
    assert_eq!(s.len(), before);
}

/// Where `same_length_corrupt_at` flips a letter.
#[derive(Clone, Copy)]
enum Where {
    /// The last ASCII letter of the output.
    End,
    /// The ASCII letter nearest the middle byte.
    Middle,
}

/// Change one letter's case at `at`, keeping the length (SPEC-018 verify D1: a
/// guard that compares the length plus the first 16 bytes must not pass).
fn same_length_corrupt_at(s: &mut String, at: Where) {
    let before = s.len();
    let letters: Vec<usize> = s
        .char_indices()
        .filter(|(_, ch)| ch.is_ascii_alphabetic())
        .map(|(i, _)| i)
        .collect();
    let i = match at {
        Where::End => *letters.last().expect("a letter"),
        Where::Middle => *letters
            .iter()
            .min_by_key(|i| i.abs_diff(before / 2))
            .expect("a letter"),
    };
    assert!(i >= 16, "the flipped letter is past the first 16 bytes");
    let flipped = if s[i..].starts_with(|c: char| c.is_ascii_lowercase()) {
        s[i..i + 1].to_ascii_uppercase()
    } else {
        s[i..i + 1].to_ascii_lowercase()
    };
    s.replace_range(i..=i, &flipped);
    assert_eq!(s.len(), before);
}

fn builder_plants() -> Vec<BuilderPlant> {
    vec![
        BuilderPlant {
            name: "same-length corruption at the END of the builder output of reverse/json",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "reverse/json");
                same_length_corrupt_at(&mut c.pairs[i].builder, Where::End);
            },
        },
        BuilderPlant {
            name: "same-length corruption at the END of the builder output of reverse/text",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "reverse/text");
                same_length_corrupt_at(&mut c.pairs[i].builder, Where::End);
            },
        },
        BuilderPlant {
            name: "same-length corruption in the MIDDLE of the builder output of reverse/csv",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "reverse/csv");
                same_length_corrupt_at(&mut c.pairs[i].builder, Where::Middle);
            },
        },
        BuilderPlant {
            name:
                "same-length corruption in the MIDDLE of the builder output of alone-audited/json",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "alone-audited/json");
                same_length_corrupt_at(&mut c.pairs[i].builder, Where::Middle);
            },
        },
        BuilderPlant {
            name: "same-length corruption at the END of the one-shot output of alone-failed/csv",
            input: HOUSE_ALL_PII,
            side: Side::OneShot,
            apply: |c| {
                let i = pair_at(c, "alone-failed/csv");
                same_length_corrupt_at(&mut c.pairs[i].oneshot, Where::End);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the builder output of forward/text",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "forward/text");
                same_length_corrupt(&mut c.pairs[i].builder);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the builder output of forward/json",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "forward/json");
                same_length_corrupt(&mut c.pairs[i].builder);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the builder output of forward/csv",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "forward/csv");
                same_length_corrupt(&mut c.pairs[i].builder);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the builder output of reverse/text",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "reverse/text");
                same_length_corrupt(&mut c.pairs[i].builder);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the builder output of reverse/json",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "reverse/json");
                same_length_corrupt(&mut c.pairs[i].builder);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the builder output of reverse/csv",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "reverse/csv");
                same_length_corrupt(&mut c.pairs[i].builder);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the builder output of alone-audited/text",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "alone-audited/text");
                same_length_corrupt(&mut c.pairs[i].builder);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the builder output of alone-audited/json",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "alone-audited/json");
                same_length_corrupt(&mut c.pairs[i].builder);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the builder output of alone-audited/csv",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "alone-audited/csv");
                same_length_corrupt(&mut c.pairs[i].builder);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the builder output of alone-failed/text",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "alone-failed/text");
                same_length_corrupt(&mut c.pairs[i].builder);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the builder output of alone-failed/json",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "alone-failed/json");
                same_length_corrupt(&mut c.pairs[i].builder);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the builder output of alone-failed/csv",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "alone-failed/csv");
                same_length_corrupt(&mut c.pairs[i].builder);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the one-shot output of forward/json",
            input: HOUSE_ALL_PII,
            side: Side::OneShot,
            apply: |c| {
                let i = pair_at(c, "forward/json");
                same_length_corrupt(&mut c.pairs[i].oneshot);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the one-shot output of reverse/text",
            input: HOUSE_ALL_PII,
            side: Side::OneShot,
            apply: |c| {
                let i = pair_at(c, "reverse/text");
                same_length_corrupt(&mut c.pairs[i].oneshot);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the one-shot output of reverse/csv",
            input: HOUSE_ALL_PII,
            side: Side::OneShot,
            apply: |c| {
                let i = pair_at(c, "reverse/csv");
                same_length_corrupt(&mut c.pairs[i].oneshot);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the one-shot output of alone-audited/json",
            input: HOUSE_ALL_PII,
            side: Side::OneShot,
            apply: |c| {
                let i = pair_at(c, "alone-audited/json");
                same_length_corrupt(&mut c.pairs[i].oneshot);
            },
        },
        BuilderPlant {
            name: "same-length corruption of the one-shot output of alone-failed/csv",
            input: HOUSE_ALL_PII,
            side: Side::OneShot,
            apply: |c| {
                let i = pair_at(c, "alone-failed/csv");
                same_length_corrupt(&mut c.pairs[i].oneshot);
            },
        },
        // The builder is wrong.
        BuilderPlant {
            name: "the builder drops the last fragment (the CSV loses its last row)",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "forward/csv");
                let b = &mut c.pairs[i].builder;
                let body = &b[..b.len() - 2];
                let cut = body.rfind("\r\n").expect("a row boundary") + 2;
                b.truncate(cut);
            },
        },
        BuilderPlant {
            name: "a fragment is rendered with the options of a different builder (no values)",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "alone-audited/text");
                rep(&mut c.pairs[i].builder, " value=\"", " v=\"");
            },
        },
        BuilderPlant {
            name: "the builder's summary is the one of the entries before the last",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let before_last = c.summary_pairs[1].0.clone();
                c.summary_pairs[2].0 = before_last;
            },
        },
        BuilderPlant {
            name: "the builder joins JSON fragments with a space after the comma",
            input: HOUSE_ALL_PII,
            side: Side::Builder,
            apply: |c| {
                let i = pair_at(c, "reverse/json");
                rep(&mut c.pairs[i].builder, "},{\"label\":", "}, {\"label\":");
            },
        },
        // The builder is right and the other side is wrong: an iff.
        BuilderPlant {
            name: "the one-shot output gains a byte",
            input: HOUSE_ALL_PII,
            side: Side::OneShot,
            apply: |c| {
                let i = pair_at(c, "reverse/csv");
                c.pairs[i].oneshot.push('x');
            },
        },
        BuilderPlant {
            name: "the summarize side counts one more file",
            input: HOUSE_ALL_PII,
            side: Side::OneShot,
            apply: |c| c.summary_pairs[1].1.files += 1,
        },
        BuilderPlant {
            name: "a comparison is missing",
            input: HOUSE_ALL_PII,
            side: Side::OneShot,
            apply: |c| {
                c.pairs.pop();
            },
        },
        BuilderPlant {
            name: "builder and one-shot agree with each other but not with the case's JSON",
            input: HOUSE_ALL_PII,
            side: Side::OneShot,
            apply: |c| {
                let i = pair_at(c, "forward/json");
                c.pairs[i].builder.push(' ');
                c.pairs[i].oneshot.push(' ');
            },
        },
    ]
}

#[test]
fn builder_guard_holds_on_every_seed_and_degenerate_inputs() {
    let inputs = render_harness_inputs();
    for (name, data) in &inputs {
        let c = render_invariants::build(data);
        assert_eq!(c.pairs.len(), render_invariants::BUILDER_PAIRS, "{name}");
        render_invariants::run_guard("builder_equals_oneshot", &c)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
    }
    // All 256 option bytes over a rich input and a hostile one.
    let rich = full_house_jpeg_bytes();
    for opt in 0..=255u8 {
        for (label_len, extra) in [
            (0u8, &rich[..]),
            (3, &b"\xFF\xFE\x00ab"[..]),
            (4, &rich[..]),
        ] {
            let mut input = vec![opt, label_len];
            input.extend_from_slice(&b"=a,\"\r\x1b"[..usize::from(label_len).min(7)]);
            input.extend_from_slice(extra);
            let c = render_invariants::build(&input);
            render_invariants::run_guard("builder_equals_oneshot", &c)
                .unwrap_or_else(|e| panic!("option byte {opt}: {e}"));
        }
    }
    // Degenerate: nothing at all, one byte, an empty label and file.
    for input in [&[][..], &[0x1B], &[0xFF, 0xFF, 0xFF], &[0x18, 0x00]] {
        let c = render_invariants::build(input);
        render_invariants::run_guard("builder_equals_oneshot", &c).expect("degenerate input");
    }
    // The seeds' policies cover the Custom case.
    for seed in AUDIT_RENDER_SEEDS {
        let c = render_ctx(seed);
        render_invariants::run_guard("builder_equals_oneshot", &c)
            .unwrap_or_else(|e| panic!("{seed}: {e}"));
    }
    println!("{} inputs", inputs.len());
}

#[test]
fn builder_guard_goes_red_alone_when_planted() {
    let plants = builder_plants();
    for side in [Side::Builder, Side::OneShot] {
        let n = plants.iter().filter(|p| p.side == side).count();
        assert!(n >= 2, "{side:?}: {n} plant(s), want at least two");
    }
    for p in &plants {
        let good = render_ctx(p.input);
        // CONTROL: the unplanted case is green, for this guard alone and for
        // all of them.
        assert_eq!(
            render_invariants::run_guard("builder_equals_oneshot", &good),
            Ok(()),
            "{}: control",
            p.name
        );
        let mut bad = good.clone();
        (p.apply)(&mut bad);
        let flat = |c: &Ctx| format!("{:?}", (&c.pairs, &c.summary_pairs));
        assert!(
            flat(&bad) != flat(&good),
            "{}: the plant changed nothing",
            p.name
        );
        let alone = render_invariants::run_guard("builder_equals_oneshot", &bad);
        assert!(
            alone.is_err(),
            "{}: the builder guard did not reject the planted bug ({:?})",
            p.name,
            p.side
        );
    }
    // The other direction of the iff: a change that keeps builder and
    // one-shot EQUAL is accepted (the guard compares them, it does not pin
    // the text), on every scenario that is not the case's own rendering.
    let good = render_ctx(HOUSE_ALL_PII);
    for name in [
        "reverse/text",
        "reverse/json",
        "reverse/csv",
        "alone-audited/csv",
        "alone-failed/json",
    ] {
        let mut same = good.clone();
        let i = pair_at(&same, name);
        same.pairs[i].builder.push_str("<changed>");
        same.pairs[i].oneshot.push_str("<changed>");
        assert_eq!(
            render_invariants::run_guard("builder_equals_oneshot", &same),
            Ok(()),
            "{name}: equal sides are accepted"
        );
        // And a same-length change applied identically to both sides.
        let mut same = good.clone();
        same_length_corrupt(&mut same.pairs[i].builder);
        same_length_corrupt(&mut same.pairs[i].oneshot);
        assert_eq!(
            render_invariants::run_guard("builder_equals_oneshot", &same),
            Ok(()),
            "{name}: equal sides are accepted"
        );
    }
    println!("{} builder plants, each rejected alone", plants.len());
}

#[test]
fn builder_guard_is_linear() {
    let steps_of = |data: &[u8]| -> (u64, usize) {
        let mut input = vec![3 | 8 | 16, 4];
        input.extend_from_slice(b"f.jp");
        input.extend_from_slice(data);
        let c = render_invariants::build(&input);
        render_invariants::reset_steps();
        render_invariants::run_guard("builder_equals_oneshot", &c).expect("guard holds");
        (
            render_invariants::steps(),
            c.want.items.len() + c.want.findings.len(),
        )
    };
    for (name, big, small) in [
        ("thumbnails", many_thumbnails(5_000), many_thumbnails(2_500)),
        ("regions", many_regions(3_000), many_regions(1_500)),
    ] {
        let (steps, n) = steps_of(&big);
        assert!(n >= 5_900, "{name}: {n} items and findings");
        let (half, n_half) = steps_of(&small);
        assert!(n_half * 2 <= n + 8, "{name}: the small input is half size");
        // Steps are items and findings plus output bytes / 256 (about eight
        // per item at the largest): a rescan per finding would be quadratic.
        let bound = 40 * n as u64 + 256;
        println!("{name}: {half} steps at half size, {steps} at full ({bound} allowed)");
        assert!(
            steps <= bound,
            "{name}: {steps} steps for {n} items and findings (bound {bound}): not linear"
        );
        assert!(
            steps <= 3 * half,
            "{name}: {half} steps at half the size, {steps} at full: not linear"
        );
    }
}

#[test]
fn each_render_guard_goes_red_alone_when_planted() {
    let plants = render_plants();
    // Every guard has at least two plants (an iff or a bound: one per
    // direction where it has both).
    for (name, _) in render_invariants::GUARDS {
        let n = plants.iter().filter(|p| p.guard == name).count();
        assert!(n >= 2, "guard {name} has {n} plant(s), want at least two");
    }
    for p in &plants {
        let good = render_ctx(p.input);
        // CONTROL: the unplanted case satisfies every guard.
        let control = render_invariants::violations(&good);
        assert!(
            control.is_empty(),
            "{}: control on {}: {control:?}",
            p.name,
            p.input
        );
        // MUTATION: rejected by the named guard ALONE.
        let mut bad = good.clone();
        (p.apply)(&mut bad);
        let flat = |c: &Ctx| {
            format!(
                "{:?}",
                (
                    &c.json,
                    &c.csv,
                    &c.text,
                    &c.text_again,
                    &c.summary,
                    &c.pairs,
                    &c.summary_pairs
                )
            )
        };
        assert!(
            flat(&bad) != flat(&good),
            "{}: the plant changed nothing",
            p.name
        );
        let alone = render_invariants::run_guard(p.guard, &bad);
        assert!(
            alone.is_err(),
            "{}: guard {} did not reject the planted bug on {}",
            p.name,
            p.guard,
            p.input
        );
    }
    println!(
        "{} render plants, each rejected by its own guard alone",
        plants.len()
    );
}

/// The steps the render guards take on `data` as a case (counted, not timed).
fn render_guard_steps(data: &[u8]) -> (u64, usize) {
    let mut input = vec![3 | 8 | 16, 4];
    input.extend_from_slice(b"f.jp");
    input.extend_from_slice(data);
    let c = render_invariants::build(&input);
    render_invariants::reset_steps();
    let bad = render_invariants::violations(&c);
    assert!(
        bad.is_empty(),
        "render guards fail on the linearity input: {bad:?}"
    );
    (
        render_invariants::steps(),
        c.want.items.len() + c.want.findings.len(),
    )
}

#[test]
fn render_guards_are_linear() {
    for (name, big, small) in [
        ("thumbnails", many_thumbnails(5_000), many_thumbnails(2_500)),
        ("regions", many_regions(3_000), many_regions(1_500)),
    ] {
        let (steps, n) = render_guard_steps(&big);
        assert!(n >= 5_900, "{name}: {n} items and findings");
        // About a dozen steps per item and per finding across the nine guards;
        // a rescan per finding would be quadratic.
        let bound = 40 * n as u64 + 256;
        assert!(
            steps <= bound,
            "{name}: {steps} steps for {n} items and findings (bound {bound}): not linear"
        );
        let (half, _) = render_guard_steps(&small);
        println!("{name}: {half} steps at half size, {steps} at full ({bound} allowed)");
        assert!(
            steps <= 3 * half,
            "{name}: {half} steps at half the size, {steps} at full: not linear"
        );
    }
}

// ── SPEC-014 F3: the preview harness's Custom case is non-trivial ────────────

#[test]
fn preview_custom_case_is_non_trivial() {
    // Over the inputs of the layout tests, the harness's `Custom` case must
    // sometimes remove a set that is neither empty nor `all()`, and on some
    // audit that set must split the dispositions: otherwise the case could
    // silently become `Custom(none)` and test nothing (the vG mutant).
    let mut nontrivial_sets = 0usize;
    let mut splitting = 0usize;
    for (name, data) in render_harness_inputs() {
        let names = audit_invariants::custom_names(&data);
        if !names.is_empty() && names.len() < 13 {
            nontrivial_sets += 1;
        }
        let pin = preview_input_of(&data);
        let custom = &pin.cases[5];
        assert_eq!(custom.label, "custom", "{name}");
        let d = &custom.want.dispositions;
        if d.iter().any(|x| x == "removed") && d.iter().any(|x| x != "removed") {
            splitting += 1;
        }
    }
    assert!(
        nontrivial_sets >= 50,
        "only {nontrivial_sets} inputs give a non-trivial custom set"
    );
    assert!(
        splitting >= 3,
        "only {splitting} audits are split by their custom set"
    );
}

// ── SPEC-016: the `cli_args` target (argument parser, DEC-011 part 1) ────────

// The real parser, as the fuzz target includes it.
#[allow(dead_code)]
#[path = "../src/bin/exif-audit/args.rs"]
mod cli_args_src;
include!("../fuzz/shared/cli_invariants.rs");

use cli_args_src::Outcome as CliOutcome;
use cli_invariants::Ctx as CliCtx;

fn cli_seed_path(name: &str) -> PathBuf {
    root().join("fuzz/seeds/cli_args").join(name)
}

fn cli_ctx(seed: &str) -> CliCtx {
    let path = cli_seed_path(seed);
    let bytes = fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    cli_invariants::build(&bytes)
}

/// The outcome of parsing these arguments (a way to get a `Usage` or a `Run`
/// value without constructing the parser's private types).
fn cli_outcome_of(args: &[&str]) -> CliOutcome {
    let os: Vec<std::ffi::OsString> = args.iter().map(std::ffi::OsString::from).collect();
    cli_args_src::parse(&os)
}

/// Every committed `cli_args` seed with the class of outcome it claims.
const CLI_ARGS_SEEDS: [(&str, &str); 30] = [
    ("cli-csv-shorthand", "run"),
    ("cli-defaults", "run"),
    ("cli-double-dash", "run"),
    ("cli-empty-path-and-option", "run"),
    ("cli-equals-forms", "run"),
    ("cli-every-option", "run"),
    (
        "cli-flag-with-value",
        "usage: --strict does not take a value",
    ),
    (
        "cli-format-json-conflict",
        "usage: only one of --format, --json and --csv may be given",
    ),
    ("cli-help-after-dash-dash", "run"),
    ("cli-help-after-invalid", "help"),
    ("cli-help-and-version", "help"),
    ("cli-hostile-bytes", "usage: unknown option: --\\xff\\xfe"),
    (
        "cli-json-csv-conflict",
        "usage: only one of --format, --json and --csv may be given",
    ),
    ("cli-json-shorthand", "run"),
    ("cli-lone-dash", "usage: a lone - is not a path"),
    ("cli-long-unknown-option", "usage: unknown option: --aaaa"),
    ("cli-missing-value", "usage: missing value for --format"),
    ("cli-no-path", "usage: no path given"),
    ("cli-non-utf8-value", "usage: bad value for --format: \\xff"),
    ("cli-repeat-flag", "usage: --strict given more than once"),
    ("cli-repeat-option", "usage: --policy given more than once"),
    ("cli-size-largest-fit", "run"),
    (
        "cli-size-lowercase-suffix",
        "usage: bad value for --max-size: 1k",
    ),
    (
        "cli-size-overflow",
        "usage: bad value for --max-size: 18446744073709551616",
    ),
    ("cli-size-zero", "usage: bad value for --max-size: 0"),
    ("cli-two-empty-arguments", "run"),
    ("cli-two-paths", "run"),
    ("cli-unknown-option", "usage: unknown option: -x"),
    (
        "cli-value-looks-like-option",
        "usage: bad value for --policy: --json",
    ),
    ("cli-version", "version"),
];

#[test]
fn cli_args_target_is_declared_and_runs_in_ci() {
    let fuzz = read("fuzz/Cargo.toml");
    assert!(
        fuzz.contains("name = \"cli_args\"") && fuzz.contains("fuzz_targets/cli_args.rs"),
        "fuzz/Cargo.toml must declare the cli_args bin"
    );
    for f in [
        "fuzz/fuzz_targets/cli_args.rs",
        "fuzz/shared/cli_invariants.rs",
    ] {
        assert!(root().join(f).is_file(), "{f}");
    }
    let target = read("fuzz/fuzz_targets/cli_args.rs");
    assert!(
        target.contains("../../src/bin/exif-audit/args.rs"),
        "the target must fuzz the real parser through #[path]"
    );
    assert!(read(".github/workflows/ci.yml")
        .contains("audit_render, cli_args, png_chunks, webp_riff, heic_boxes]"));
    assert!(
        read("app.just").contains("audit audit_render cli_args png_chunks webp_riff heic_boxes\"")
    );
}

/// A seed's claimed outcome, for this platform. On Unix it is the claim as
/// written. On Windows an argument is UTF-16, so a byte that is not UTF-8
/// reaches the parser as U+FFFD, and the message quotes that, where a Unix
/// message shows `\xNN`. Only the two seeds that hold invalid bytes name them
/// (`\xff`, `\xfe`); each becomes `\u{fffd}`.
fn cli_claim(class: &str) -> String {
    if cfg!(unix) {
        class.to_string()
    } else {
        class
            .replace("\\xff", "\\u{fffd}")
            .replace("\\xfe", "\\u{fffd}")
    }
}

#[test]
fn cli_args_seeds_are_committed_and_have_the_shapes_they_claim() {
    let dir = root().join("fuzz/seeds/cli_args");
    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let want: Vec<&str> = CLI_ARGS_SEEDS.iter().map(|s| s.0).collect();
    assert_eq!(names, want, "the cli_args seed set");
    assert!(names.len() >= 16);
    for (name, class) in CLI_ARGS_SEEDS {
        let c = cli_ctx(name);
        let class = &cli_claim(class);
        match (&c.outcome, class.as_str()) {
            (CliOutcome::Run(_), "run") => {}
            (CliOutcome::Help, "help") => {}
            (CliOutcome::Version, "version") => {}
            (CliOutcome::Usage(e), cl) if cl.starts_with("usage: ") => {
                let m = e.message();
                assert!(
                    m.starts_with(&cl["usage: ".len()..]),
                    "{name}: message {m:?}, want prefix {cl:?}"
                );
            }
            (o, class) => panic!("{name}: outcome {o:?}, claimed {class}"),
        }
        assert!(cli_invariants::violations(&c).is_empty(), "{name}");
    }
    // The Run seeds say what they mean.
    let run = |n: &str| match cli_ctx(n).outcome {
        CliOutcome::Run(o) => o,
        other => panic!("{n}: {other:?}"),
    };
    use exif_core::audit::Severity;
    use exif_core::report::Format;
    use exif_core::StripPolicy;
    let d = run("cli-defaults");
    assert_eq!(
        (
            d.format,
            d.policy,
            d.fail_on,
            d.strict,
            d.values,
            d.inventory,
            d.max_size
        ),
        (
            Format::Text,
            Some(StripPolicy::AllPii),
            Some(Severity::High),
            false,
            false,
            false,
            256 * 1024 * 1024
        )
    );
    let e = run("cli-every-option");
    assert_eq!(
        (
            e.format,
            e.policy,
            e.fail_on,
            e.strict,
            e.values,
            e.inventory,
            e.max_size
        ),
        (
            Format::Json,
            Some(StripPolicy::Gps),
            Some(Severity::Low),
            true,
            true,
            true,
            512 * 1024
        )
    );
    assert_eq!(e.paths.len(), 2);
    let q = run("cli-equals-forms");
    assert_eq!(
        (q.format, q.policy, q.fail_on, q.max_size),
        (Format::Csv, None, None, 1 << 30)
    );
    let dd = run("cli-double-dash");
    assert!(dd.strict);
    let paths: Vec<&[u8]> = dd.paths.iter().map(|p| p.as_encoded_bytes()).collect();
    assert_eq!(paths, [&b"--json"[..], b"-", b"-h", b"--"]);
    assert_eq!(run("cli-help-after-dash-dash").paths.len(), 2);
    assert_eq!(
        run("cli-size-largest-fit").max_size,
        17_179_869_183 * (1 << 30)
    );
    let empties = run("cli-two-empty-arguments");
    assert!(empties.paths.iter().all(|p| p.is_empty()) && empties.paths.len() == 2);
    // The hostile seed really holds non-UTF-8 bytes, in the committed file
    // (on Windows the parser receives them as U+FFFD, see `cli_claim`).
    let raw = fs::read(cli_seed_path("cli-hostile-bytes")).expect("seed");
    assert!(raw
        .split(|b| *b == 0)
        .any(|a| std::str::from_utf8(a).is_err()));
    let h = cli_ctx("cli-hostile-bytes");
    assert!(h.args.iter().any(|a| a.contains(&0x1B)));
    // The long argument is long, and its message is cut.
    let l = cli_ctx("cli-long-unknown-option");
    assert!(l.args[0].len() > 300);
    assert!(l.message.expect("usage").len() <= 300);
}

/// Every committed seed of every target read as an argument list, plus
/// degenerate inputs.
fn cli_harness_inputs() -> Vec<(String, Vec<u8>)> {
    let mut inputs: Vec<(String, Vec<u8>)> = Vec::new();
    for target in [
        "tiff_ifd",
        "jpeg_segments",
        "audit",
        "audit_render",
        "cli_args",
    ] {
        let dir = root().join("fuzz/seeds").join(target);
        for e in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let e = e.expect("entry");
            inputs.push((
                format!("{target}/{}", e.file_name().to_string_lossy()),
                fs::read(e.path()).expect("seed"),
            ));
        }
    }
    for (name, data) in [
        ("empty", &b""[..]),
        ("one NUL", b"\0"),
        ("three NULs", b"\0\0\0"),
        ("trailing NUL", b"p\0"),
        ("leading NUL", b"\0p"),
        ("only dash-dash", b"--"),
        ("dash-dash NUL dash-dash", b"--\0--"),
        ("every byte", &(0..=255u8).collect::<Vec<u8>>()),
    ] {
        inputs.push((name.to_string(), data.to_vec()));
    }
    inputs
}

const CLI_VOCAB: [&[u8]; 30] = [
    b"p",
    b"-",
    b"--",
    b"-h",
    b"--help",
    b"-V",
    b"--version",
    b"--format",
    b"--format=json",
    b"--json",
    b"--csv",
    b"json",
    b"text",
    b"--policy",
    b"--policy=none",
    b"gps",
    b"none",
    b"--fail-on",
    b"high",
    b"--strict",
    b"--values",
    b"--inventory",
    b"--max-size",
    b"--max-size=1K",
    b"0",
    b"1G",
    b"\xFF",
    b"-x",
    b"--strict=1",
    b"",
];

fn cli_sweep(seq: &mut Vec<&[u8]>, depth: usize, n: &mut u64) {
    if !seq.is_empty() {
        cli_invariants::check(&seq.join(&0u8));
        *n += 1;
    }
    if depth == 0 {
        return;
    }
    for t in CLI_VOCAB {
        seq.push(t);
        cli_sweep(seq, depth - 1, n);
        seq.pop();
    }
}

#[test]
fn cli_args_harness_holds_on_every_seed_and_degenerate_inputs() {
    let inputs = cli_harness_inputs();
    for (name, data) in &inputs {
        let bad = cli_invariants::violations(&cli_invariants::build(data));
        assert!(bad.is_empty(), "{name}: {bad:?}");
    }
    // An exhaustive sweep: every sequence of up to three tokens from a
    // vocabulary that covers every option, its values, the separators and the
    // hostile shapes (30^3 argument lists), then a deterministic sample of
    // longer ones.
    let mut n = 0u64;
    cli_sweep(&mut Vec::new(), 3, &mut n);
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..20_000 {
        let len = 4 + (x % 8) as usize;
        let mut toks: Vec<&[u8]> = Vec::new();
        for _ in 0..len {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            toks.push(CLI_VOCAB[((x >> 33) % 30) as usize]);
        }
        cli_invariants::check(&toks.join(&0u8));
        n += 1;
    }
    println!(
        "{} seeds and degenerate inputs, {n} swept argument lists",
        inputs.len()
    );
}

/// One planted bug: a wrong outcome (or message) put into the case built from
/// the seed, which the named guard, run ALONE, must reject.
struct CliPlant {
    name: &'static str,
    input: &'static str,
    guard: &'static str,
    apply: fn(&mut CliCtx),
}

fn run_of(args: &[&str]) -> CliOutcome {
    match cli_outcome_of(args) {
        o @ CliOutcome::Run(_) => o,
        other => panic!("{args:?}: {other:?}"),
    }
}

fn usage_of(args: &[&str]) -> CliOutcome {
    match cli_outcome_of(args) {
        o @ CliOutcome::Usage(_) => o,
        other => panic!("{args:?}: {other:?}"),
    }
}

fn with_run(c: &mut CliCtx, f: impl FnOnce(&mut cli_args_src::Options)) {
    match &mut c.outcome {
        CliOutcome::Run(o) => f(o),
        other => panic!("the plant needs a Run, got {other:?}"),
    }
}

fn cli_plants() -> Vec<CliPlant> {
    vec![
        // args_total
        CliPlant {
            name: "the second parse is Help",
            input: "cli-defaults",
            guard: "args_total",
            apply: |c| c.again = CliOutcome::Help,
        },
        CliPlant {
            name: "the second parse flips --strict",
            input: "cli-every-option",
            guard: "args_total",
            apply: |c| {
                c.again = c.outcome.clone();
                if let CliOutcome::Run(o) = &mut c.again {
                    o.strict = !o.strict;
                }
            },
        },
        CliPlant {
            name: "the second parse is a usage error",
            input: "cli-defaults",
            guard: "args_total",
            apply: |c| c.again = usage_of(&["--bogus"]),
        },
        // args_help_iff, both directions
        CliPlant {
            name: "Help for arguments with no help argument",
            input: "cli-defaults",
            guard: "args_help_iff",
            apply: |c| c.outcome = CliOutcome::Help,
        },
        CliPlant {
            name: "a usage error for a help argument after an invalid option",
            input: "cli-help-after-invalid",
            guard: "args_help_iff",
            apply: |c| c.outcome = usage_of(&["--bogus"]),
        },
        CliPlant {
            name: "Version for -h next to --version",
            input: "cli-help-and-version",
            guard: "args_help_iff",
            apply: |c| c.outcome = CliOutcome::Version,
        },
        CliPlant {
            name: "Help honoured after `--`",
            input: "cli-help-after-dash-dash",
            guard: "args_help_iff",
            apply: |c| c.outcome = CliOutcome::Help,
        },
        CliPlant {
            name: "Run for -V",
            input: "cli-version",
            guard: "args_help_iff",
            apply: |c| c.outcome = run_of(&["p"]),
        },
        CliPlant {
            name: "Help for -V",
            input: "cli-version",
            guard: "args_help_iff",
            apply: |c| c.outcome = CliOutcome::Help,
        },
        // args_run_shape, both directions and each field
        CliPlant {
            name: "a default changed: --fail-on none",
            input: "cli-defaults",
            guard: "args_run_shape",
            apply: |c| with_run(c, |o| o.fail_on = None),
        },
        CliPlant {
            name: "a default changed: --policy none",
            input: "cli-defaults",
            guard: "args_run_shape",
            apply: |c| with_run(c, |o| o.policy = None),
        },
        CliPlant {
            name: "a default changed: --format json",
            input: "cli-defaults",
            guard: "args_run_shape",
            apply: |c| with_run(c, |o| o.format = exif_core::report::Format::Json),
        },
        CliPlant {
            name: "a default changed: --max-size one lower",
            input: "cli-defaults",
            guard: "args_run_shape",
            apply: |c| with_run(c, |o| o.max_size -= 1),
        },
        CliPlant {
            name: "a flag lost: --values",
            input: "cli-every-option",
            guard: "args_run_shape",
            apply: |c| with_run(c, |o| o.values = false),
        },
        CliPlant {
            name: "paths in the wrong order",
            input: "cli-two-paths",
            guard: "args_run_shape",
            apply: |c| with_run(c, |o| o.paths.reverse()),
        },
        CliPlant {
            name: "the last path dropped after `--`",
            input: "cli-double-dash",
            guard: "args_run_shape",
            apply: |c| {
                with_run(c, |o| {
                    o.paths.pop();
                })
            },
        },
        CliPlant {
            name: "no path at all",
            input: "cli-defaults",
            guard: "args_run_shape",
            apply: |c| with_run(c, |o| o.paths.clear()),
        },
        CliPlant {
            name: "Run for a repeated option",
            input: "cli-repeat-option",
            guard: "args_run_shape",
            apply: |c| c.outcome = run_of(&["p"]),
        },
        CliPlant {
            name: "Run for a lone dash",
            input: "cli-lone-dash",
            guard: "args_run_shape",
            apply: |c| c.outcome = run_of(&["p"]),
        },
        CliPlant {
            name: "a usage error for valid arguments",
            input: "cli-every-option",
            guard: "args_run_shape",
            apply: |c| c.outcome = usage_of(&["--bogus"]),
        },
        CliPlant {
            name: "a usage error for arguments after `--`",
            input: "cli-help-after-dash-dash",
            guard: "args_run_shape",
            apply: |c| c.outcome = usage_of(&["--bogus"]),
        },
        // args_usage_message
        CliPlant {
            name: "an empty message",
            input: "cli-size-zero",
            guard: "args_usage_message",
            apply: |c| c.message = Some(String::new()),
        },
        CliPlant {
            name: "a non-ASCII message",
            input: "cli-size-zero",
            guard: "args_usage_message",
            apply: |c| c.message = Some("bad value for --max-size: caf\u{e9}".into()),
        },
        CliPlant {
            name: "a control character in the message",
            input: "cli-unknown-option",
            guard: "args_usage_message",
            apply: |c| c.message = Some("unknown option: a\nb".into()),
        },
        CliPlant {
            name: "a 301-byte message",
            input: "cli-long-unknown-option",
            guard: "args_usage_message",
            apply: |c| c.message = Some("a".repeat(301)),
        },
        CliPlant {
            name: "an ESC in the message",
            input: "cli-hostile-bytes",
            guard: "args_usage_message",
            apply: |c| c.message = Some("unknown option: \u{1b}[31m".into()),
        },
        CliPlant {
            name: "a message on a Run",
            input: "cli-defaults",
            guard: "args_usage_message",
            apply: |c| c.message = Some("no path given".into()),
        },
        // args_format_conflict
        CliPlant {
            name: "--json with --csv gives Run",
            input: "cli-json-csv-conflict",
            guard: "args_format_conflict",
            apply: |c| c.outcome = run_of(&["--json", "p"]),
        },
        CliPlant {
            name: "--format with --json gives Run",
            input: "cli-format-json-conflict",
            guard: "args_format_conflict",
            apply: |c| c.outcome = run_of(&["--format", "text", "p"]),
        },
        CliPlant {
            name: "--json with --csv gives a Run with the last format",
            input: "cli-json-csv-conflict",
            guard: "args_format_conflict",
            apply: |c| c.outcome = run_of(&["--csv", "p"]),
        },
    ]
}

#[test]
fn each_cli_args_guard_goes_red_alone_when_planted() {
    let plants = cli_plants();
    // Every guard has at least two plants (one per direction where it has two).
    for (name, _) in cli_invariants::GUARDS {
        let n = plants.iter().filter(|p| p.guard == *name).count();
        assert!(n >= 2, "guard {name} has {n} plant(s), want at least two");
    }
    for p in &plants {
        let good = cli_ctx(p.input);
        // CONTROL: the unplanted case satisfies every guard.
        let control = cli_invariants::violations(&good);
        assert!(
            control.is_empty(),
            "{}: control on {}: {control:?}",
            p.name,
            p.input
        );
        // MUTATION: rejected by the named guard ALONE.
        let mut bad = good.clone();
        (p.apply)(&mut bad);
        assert!(
            format!("{bad:?}") != format!("{good:?}"),
            "{}: the plant changed nothing",
            p.name
        );
        let alone = cli_invariants::run_guard(p.guard, &bad);
        assert!(
            alone.is_err(),
            "{}: guard {} did not reject the planted bug on {}",
            p.name,
            p.guard,
            p.input
        );
    }
    println!(
        "{} cli plants, each rejected by its own guard alone",
        plants.len()
    );
}

// ── SPEC-019: the real-world shapes (DEC-012) ────────────────────────────────

/// The 17 `shape-*` seed names (without the prefix), typed by hand.
const SHAPE_SEEDS: [&str; 17] = [
    "mpo-two-le",
    "mpo-two-be",
    "mpo-truncated-index",
    "mpo-offset-out-of-range",
    "mpo-image-not-jpeg",
    "mpo-inner-mpf",
    "mpo-seventeen",
    "mpo-nested-ranges",
    "app3-mpf-signature",
    "split-app13",
    "app10-arot",
    "app2-fpxr",
    "com-segment",
    "trailer-313",
    "canon-style-note",
    "canon-style-note-moved",
    "exif-64k",
];

#[test]
fn new_seeds_are_committed_and_have_the_shapes_they_claim() {
    use exif_core::audit::{audit, Category, RegionKind};
    use exif_core::jpeg::{self, Region};
    let fixtures = real_shapes::fixtures();
    assert_eq!(fixtures.len(), SHAPE_SEEDS.len());
    for ((name, bytes), want) in fixtures.iter().zip(SHAPE_SEEDS) {
        assert_eq!(*name, want, "the builders and the seed names agree");
        // Byte for byte the builder's output, in both JPEG-reading targets.
        for target in ["jpeg_segments", "audit"] {
            let path = root()
                .join("fuzz/seeds")
                .join(target)
                .join(format!("shape-{name}"));
            let on_disk = fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert_eq!(&on_disk, bytes, "{target}/shape-{name}");
        }
    }
    let seed = |n: &str| {
        fs::read(
            root()
                .join("fuzz/seeds/jpeg_segments")
                .join(format!("shape-{n}")),
        )
        .unwrap()
    };
    let regions = |n: &str| -> Vec<&'static str> {
        let d = seed(n);
        let m = jpeg::read(&d).unwrap();
        m.regions()
            .iter()
            .map(|r| match r {
                Region::EmbeddedImage { .. } => "embedded",
                Region::Comment { .. } => "comment",
                Region::OtherApp { .. } => "other_app",
                Region::Trailer { .. } => "trailer",
                Region::Iptc { .. } => "iptc",
                _ => "other",
            })
            .collect()
    };
    assert_eq!(regions("mpo-two-le"), ["embedded", "embedded"]);
    assert_eq!(regions("mpo-two-be"), ["embedded", "embedded"]);
    // A truncated index: the MPF segment is an unrecognised APPn.
    assert_eq!(regions("mpo-truncated-index"), ["other_app", "trailer"]);
    // One bad range, one good image; the bytes of the bad one stay a trailer.
    assert_eq!(regions("mpo-offset-out-of-range"), ["embedded", "trailer"]);
    assert_eq!(regions("mpo-image-not-jpeg"), ["embedded", "trailer"]);
    // Only the outer image: the inner MPF belongs to it.
    assert_eq!(regions("mpo-inner-mpf"), ["embedded"]);
    // 17 images: 15 regions and one TooManyMpfImages issue.
    let r17 = regions("mpo-seventeen");
    assert_eq!(r17.iter().filter(|r| **r == "embedded").count(), 15);
    assert_eq!(
        r17.last(),
        Some(&"trailer"),
        "the 16th secondary stays a trailer"
    );
    let d = seed("mpo-seventeen");
    let m = jpeg::read(&d).unwrap();
    assert!(m
        .jpeg_issues()
        .iter()
        .any(|i| matches!(i.error(), Error::TooManyMpfImages { .. })));
    // Nested ranges: no phantom trailer. MPF only on APP2: an unrecognised APPn.
    assert_eq!(regions("mpo-nested-ranges"), ["embedded", "embedded"]);
    assert_eq!(regions("app3-mpf-signature"), ["other_app"]);
    let d = seed("app3-mpf-signature");
    assert!(jpeg::read(&d).unwrap().jpeg_issues().is_empty());
    assert_eq!(regions("split-app13"), ["iptc", "iptc"]);
    assert_eq!(regions("app10-arot"), ["other_app"]);
    assert_eq!(regions("app2-fpxr"), ["other_app"]);
    assert_eq!(regions("com-segment"), ["comment"]);
    assert_eq!(regions("trailer-313"), ["trailer"]);
    assert!(regions("canon-style-note").is_empty());
    assert!(regions("exif-64k").is_empty());
    // The Canon-style note and the 64 KB Exif parse as Exif blocks.
    for n in ["canon-style-note", "canon-style-note-moved", "exif-64k"] {
        let d = seed(n);
        let m = jpeg::read(&d).unwrap();
        assert!(m.exif().is_some(), "{n}");
    }
    assert!(seed("exif-64k").len() > 65_000);
    // And the audit sees what the names say.
    let mpo = seed("mpo-two-le");
    let a = audit(&mpo);
    assert_eq!(a.findings_in(Category::EmbeddedImage).count(), 2);
    let trailer = seed("trailer-313");
    let a = audit(&trailer);
    let kinds: Vec<RegionKind> = a
        .items()
        .iter()
        .filter_map(|i| match i.kind() {
            exif_core::audit::ItemKind::Region { kind, .. } => Some(kind),
            exif_core::audit::ItemKind::Tag { .. } => None,
        })
        .collect();
    assert_eq!(kinds, [RegionKind::Trailer]);
}

#[test]
fn shape_seeds_carry_the_two_dec_012_categories() {
    use exif_core::audit::{audit, Category};
    let mut have: Vec<Category> = Vec::new();
    for n in SHAPE_SEEDS {
        let d = fs::read(root().join("fuzz/seeds/audit").join(format!("shape-{n}"))).unwrap();
        have.extend(audit(&d).findings().iter().map(|f| f.category));
    }
    for c in [
        Category::EmbeddedImage,
        Category::OtherSegment,
        Category::FreeText,
    ] {
        assert!(have.contains(&c), "the shape seeds lack {c:?}");
    }
}

#[test]
fn existing_seeds_and_records_are_byte_identical() {
    // The two older hash lists still hold (63 + 66 seeds); the SPEC-019 seeds
    // only added `shape-*` files. The ExifTool records are checked by
    // `existing_oracle_records_are_byte_identical_to_the_committed_set`.
    the_existing_63_seeds_are_byte_identical();
    the_existing_66_seeds_are_byte_identical();
    // A shape seed is never among the pinned names.
    for (target, name, _, _) in PRE_SPEC_011_SEEDS {
        assert!(!name.starts_with("shape-"), "{target}/{name}");
    }
}

#[test]
fn jpeg_metadata_harness_holds_on_every_seed_and_degenerate_inputs() {
    let dir = root().join("fuzz/seeds/jpeg_segments");
    let mut seen = 0usize;
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.expect("entry").path();
        let data = fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        metadata_invariants::check(&data);
        seen += 1;
    }
    assert_eq!(seen, 37 + 8 + SHAPE_SEEDS.len());
    for data in audit_degenerate_inputs() {
        metadata_invariants::check(&data);
    }
    // Every prefix of the MPO and of the split file, to hit every truncation.
    for n in ["mpo-two-le", "mpo-two-be", "split-app13", "mpo-inner-mpf"] {
        let d = fs::read(dir.join(format!("shape-{n}"))).unwrap();
        for k in 0..d.len() {
            metadata_invariants::check(&d[..k]);
        }
    }
}

#[test]
fn each_new_region_guard_goes_red_alone_when_planted() {
    use exif_core::audit::audit;
    let plants = new_region_plants();
    // Each new-region guard has at least two plants (an iff or a two-sided
    // bound is not tested by one).
    for guard in [
        "embedded",
        "category_shape",
        "inventory",
        "health",
        "findings",
    ] {
        let n = plants.iter().filter(|p| p.guard == guard).count();
        assert!(n >= 2, "guard {guard} has {n} new-region plant(s)");
    }
    for p in &plants {
        let data = plant_input(p.input);
        let got = audit_invariants::facts(&audit(&data));
        let want = audit_invariants::rederive(&data);
        // CONTROL: the unplanted answer satisfies every guard.
        let control = audit_invariants::violations(&data, &got, &want);
        assert!(control.is_empty(), "{}: control: {control:?}", p.name);
        let mut bad = got.clone();
        (p.apply)(&mut bad);
        assert_ne!(bad, got, "{}: the plant changed nothing", p.name);
        let alone = audit_invariants::run_guard(p.guard, &data, &bad, &want);
        assert!(
            alone.is_err(),
            "{}: guard {} did not reject the planted bug on {}",
            p.name,
            p.guard,
            p.input
        );
    }
}

// ── SPEC-020: the `rewrite_jpeg` target (the JPEG strip writer, DEC-013) ─────

include!("../fuzz/shared/rewrite_invariants.rs");

fn rewrite_seed_files() -> Vec<(String, Vec<u8>)> {
    let dir = root().join("fuzz/seeds/rewrite_jpeg");
    let mut v: Vec<(String, Vec<u8>)> = fs::read_dir(&dir)
        .expect("read rewrite_jpeg seeds")
        .map(|e| {
            let p = e.unwrap().path();
            (
                p.file_name().unwrap().to_string_lossy().into_owned(),
                fs::read(&p).unwrap(),
            )
        })
        .collect();
    v.sort();
    v
}

/// Degenerate inputs the policy byte can be put in front of.
fn rewrite_degenerate() -> Vec<Vec<u8>> {
    let seg = |m: u8, p: &[u8]| {
        let mut v = vec![0xFF, m];
        v.extend_from_slice(&((p.len() + 2) as u16).to_be_bytes());
        v.extend_from_slice(p);
        v
    };
    let mut many = vec![0xFF, 0xD8];
    for _ in 0..4100 {
        many.extend_from_slice(&seg(0xFE, b"c"));
    }
    let mut stray = vec![0xFF, 0xD8];
    for _ in 0..1100 {
        stray.extend_from_slice(&[0xFF, 0x00]);
    }
    stray.extend_from_slice(&seg(0xFE, b"after"));
    vec![
        vec![],
        vec![0xFF],
        vec![0xFF, 0xD8],
        vec![0xFF, 0xD8, 0xFF],
        vec![0xFF, 0xD8, 0xFF, 0xFE, 0x00, 0x01],
        vec![0xFF, 0xD8, 0xFF, 0xFE, 0xFF, 0xFF, 1, 2, 3],
        b"II*\0\x08\0\0\0\0\0\0\0\0\0".to_vec(),
        b"\x89PNG\r\n\x1a\n".to_vec(),
        many,
        stray,
        [vec![0xFF, 0xD8], seg(0xE2, b"MPF\0"), vec![0xFF, 0xD9]].concat(),
        [
            vec![0xFF, 0xD8],
            seg(0xE1, b"http://ns.adobe.com/xap/1.0/\0x"),
            seg(0xFE, b"c"),
            vec![0xFF, 0xDA, 0, 2, 1, 2, 3],
        ]
        .concat(),
    ]
}

#[test]
fn rewrite_jpeg_harness_holds_on_every_seed_including_the_entry_seeds() {
    let seeds = rewrite_seed_files();
    assert!(seeds.len() >= 60, "{} seeds", seeds.len());
    let entry_names: std::collections::BTreeSet<String> = exif_records::entry_seeds()
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    assert!(
        seeds
            .iter()
            .filter(|(n, _)| entry_names.contains(n))
            .count()
            >= 60,
        "at least 60 entry seeds"
    );
    for (name, data) in &seeds {
        // The seed as committed, and with every policy byte in front of it.
        rewrite_invariants::check(data);
        let (_, jpeg) = rewrite_invariants::decode(data);
        for head in 0u8..=8 {
            let mut v = vec![head, 0x08, 0x40];
            v.extend_from_slice(jpeg);
            rewrite_invariants::check(&v);
        }
        let _ = name;
    }
    for d in rewrite_degenerate() {
        for head in 0u8..=8 {
            let mut v = vec![head, 0xFF, 0x7F];
            v.extend_from_slice(&d);
            rewrite_invariants::check(&v);
        }
        // Every custom set of the 16 single categories.
        for bit in 0..16u16 {
            let m = (1u16 << bit).to_le_bytes();
            let mut v = vec![6, m[0], m[1]];
            v.extend_from_slice(&d);
            rewrite_invariants::check(&v);
        }
    }
    rewrite_invariants::check(&[]);
    rewrite_invariants::check(&[6]);
}

/// A plant: a wrong answer put into the library's flattened answer for `input`
/// under the policy byte `head`, which the named guard (and only the guards in
/// `also`, if any) must reject.
struct RewritePlant {
    name: &'static str,
    input: &'static str,
    head: &'static [u8],
    guard: rewrite_invariants::Guard,
    apply: fn(&mut rewrite_invariants::Facts),
}

fn rewrite_plant_input(name: &str) -> Vec<u8> {
    match name {
        "kitchen" => strip_shapes::kitchen_sink().bytes,
        "mpo-late" => strip_shapes::mpo_late_xmp(false).bytes,
        "mpo-gaps" => strip_shapes::mpo_trailer_gaps().bytes,
        "no-exif" => strip_shapes::no_exif().bytes,
        "needs-edit" => strip_shapes::kitchen_sink().bytes,
        "overlap" => strip_shapes::com_over_embedded().bytes,
        "unindexed" => strip_shapes::unindexed_mpf().bytes,
        "bad-length" => strip_shapes::bad_length().bytes,
        "empty-plan" => strip_shapes::comment_only().bytes,
        "exif-full" => exif_records::jpeg_of(&[exif_layout::full_le().layout()], false).bytes,
        "exif-full-be" => exif_records::jpeg_of(&[exif_layout::full_be().layout()], false).bytes,
        "exif-unclean" => strip_shapes::gps_count_overflow().bytes,
        "exif-hidden-pointer" => {
            exif_records::leak_inputs_jpeg()
                .into_iter()
                .find(|(n, _)| *n == "gps_ifd_pointed_to_twice")
                .unwrap()
                .1
        }
        other => panic!("no plant input {other}"),
    }
}

fn ok_mut(f: &mut rewrite_invariants::Facts) -> &mut rewrite_invariants::OkFacts {
    f.result.as_mut().expect("an Ok answer")
}

fn out_mut(f: &mut rewrite_invariants::Facts) -> &mut rewrite_invariants::OutFacts {
    f.out.as_mut().expect("output facts")
}

fn rewrite_plants() -> Vec<RewritePlant> {
    use rewrite_invariants::{ErrFact, Guard};
    vec![
        // Prediction: the output bytes, in both directions (a wrong byte, a
        // missing byte).
        RewritePlant {
            name: "a byte of the output is changed",
            input: "kitchen",
            head: &[7],
            guard: Guard::Prediction,
            apply: |f| {
                let b = &mut ok_mut(f).bytes;
                let n = b.len() / 2;
                b[n] ^= 0x01;
            },
        },
        RewritePlant {
            name: "the output is one byte short",
            input: "mpo-late",
            head: &[7],
            guard: Guard::Prediction,
            apply: |f| {
                ok_mut(f).bytes.pop();
            },
        },
        RewritePlant {
            name: "an Ok answer where a refusal is predicted",
            input: "overlap",
            head: &[7],
            guard: Guard::Prediction,
            apply: |f| {
                f.result = Ok(rewrite_invariants::OkFacts {
                    bytes: vec![0xFF, 0xD8],
                    removals: vec![],
                    patches: vec![],
                    scrubs: vec![],
                });
            },
        },
        // Records.
        RewritePlant {
            name: "a removal record has an output offset",
            input: "kitchen",
            head: &[7],
            guard: Guard::Records,
            apply: |f| {
                let r = ok_mut(f).removals.last_mut().expect("a removal");
                r.offset = r.offset.saturating_sub(5);
            },
        },
        RewritePlant {
            name: "a removal record is missing",
            input: "kitchen",
            head: &[7],
            guard: Guard::Records,
            apply: |f| {
                ok_mut(f).removals.remove(0);
            },
        },
        RewritePlant {
            name: "a patch record is missing",
            input: "mpo-late",
            head: &[7],
            guard: Guard::Records,
            apply: |f| {
                ok_mut(f).patches.pop();
            },
        },
        RewritePlant {
            name: "a removal record has the wrong category",
            input: "kitchen",
            head: &[7],
            guard: Guard::Records,
            apply: |f| {
                ok_mut(f).removals[0].category = exif_core::audit::Category::Icc;
            },
        },
        // Length, both directions of the iff.
        RewritePlant {
            name: "the output grows",
            input: "kitchen",
            head: &[7],
            guard: Guard::Length,
            apply: |f| {
                // Longer than the input.
                let input_len = strip_shapes::kitchen_sink().bytes.len();
                ok_mut(f).bytes.resize(input_len + 1, 0);
            },
        },
        RewritePlant {
            name: "equal length with removals recorded",
            input: "kitchen",
            head: &[7],
            guard: Guard::Length,
            apply: |f| {
                let input_len = strip_shapes::kitchen_sink().bytes.len();
                ok_mut(f).bytes.resize(input_len, 0);
            },
        },
        RewritePlant {
            name: "shorter with nothing recorded as removed",
            input: "empty-plan",
            head: &[7],
            guard: Guard::Length,
            apply: |f| {
                // `All` on a comment-only file removes the comment: clear the
                // records but keep the shorter output.
                ok_mut(f).removals.clear();
            },
        },
        // Scan.
        RewritePlant {
            name: "the scan region differs",
            input: "kitchen",
            head: &[7],
            guard: Guard::Scan,
            apply: |f| out_mut(f).scan_same = false,
        },
        RewritePlant {
            name: "the scan region differs on a Multi-Picture file",
            input: "mpo-late",
            head: &[4],
            guard: Guard::Scan,
            apply: |f| out_mut(f).scan_same = false,
        },
        // Removed categories left in the output.
        RewritePlant {
            name: "an Xmp finding is left in",
            input: "kitchen",
            head: &[7],
            guard: Guard::RemovedCategories,
            apply: |f| out_mut(f).categories.push(exif_core::audit::Category::Xmp),
        },
        RewritePlant {
            name: "an Icc finding is left in under Everything",
            input: "no-exif",
            head: &[4],
            guard: Guard::RemovedCategories,
            apply: |f| out_mut(f).categories.push(exif_core::audit::Category::Icc),
        },
        // Kept findings, both directions.
        RewritePlant {
            name: "a kept finding is lost",
            input: "kitchen",
            head: &[7],
            guard: Guard::KeptFindings,
            apply: |f| {
                out_mut(f).kept_out.0.pop();
            },
        },
        RewritePlant {
            name: "a kept finding appears from nowhere",
            input: "kitchen",
            head: &[7],
            guard: Guard::KeptFindings,
            apply: |f| out_mut(f).kept_out.0.push("Icc/Phantom".to_string()),
        },
        RewritePlant {
            name: "the kept trailer bytes change",
            input: "mpo-gaps",
            head: &[7],
            guard: Guard::KeptFindings,
            apply: |f| out_mut(f).kept_out.1 += 1,
        },
        // Idempotence.
        RewritePlant {
            name: "stripping the output again changes it",
            input: "kitchen",
            head: &[4],
            guard: Guard::Idempotent,
            apply: |f| out_mut(f).idempotent = false,
        },
        RewritePlant {
            name: "stripping the output again changes a Multi-Picture file",
            input: "mpo-gaps",
            head: &[6, 0x00, 0x40],
            guard: Guard::Idempotent,
            apply: |f| out_mut(f).idempotent = false,
        },
        // Determinism.
        RewritePlant {
            name: "two calls disagree",
            input: "kitchen",
            head: &[7],
            guard: Guard::Deterministic,
            apply: |f| f.deterministic = false,
        },
        RewritePlant {
            name: "two calls disagree on a refusal",
            input: "overlap",
            head: &[7],
            guard: Guard::Deterministic,
            apply: |f| f.deterministic = false,
        },
        // Refusal classes, in both directions.
        RewritePlant {
            name: "a walk fault is reported as an Exif refusal",
            input: "bad-length",
            head: &[2],
            guard: Guard::ErrClass,
            apply: |f| f.result = Err(ErrFact::Uneditable("block-not-clean", 0)),
        },
        RewritePlant {
            name: "an Overlap is reported at the wrong offset",
            input: "overlap",
            head: &[6, 0x08, 0x00],
            guard: Guard::ErrClass,
            apply: |f| {
                if let Err(ErrFact::Overlap(o)) = &mut f.result {
                    *o += 1;
                }
            },
        },
        RewritePlant {
            name: "MpfNotIndexed is reported for a file that is fine",
            input: "no-exif",
            head: &[7],
            guard: Guard::ErrClass,
            apply: |f| f.result = Err(ErrFact::MpfNotIndexed(0)),
        },
        RewritePlant {
            name: "a bad length is reported as Overlap",
            input: "bad-length",
            head: &[7],
            guard: Guard::ErrClass,
            apply: |f| f.result = Err(ErrFact::Overlap(4)),
        },
        RewritePlant {
            name: "an unindexed MPF is reported as fine-with-a-different-offset",
            input: "unindexed",
            head: &[7],
            guard: Guard::ErrClass,
            apply: |f| {
                if let Err(ErrFact::MpfNotIndexed(o)) = &mut f.result {
                    *o += 3;
                }
            },
        },
        // ── SPEC-021: the entry guards ──────────────────────────────────────
        // EntryPrediction: a wrong byte in the Exif table, and a restored byte
        // in a zeroed range (both leave the bytes outside the Exif segment).
        RewritePlant {
            name: "a byte of the rewritten IFD0 table is wrong",
            input: "exif-full",
            head: &[0],
            guard: Guard::EntryPrediction,
            apply: |f| ok_mut(f).bytes[20 + 10 + 8 + 5] ^= 0x01,
        },
        RewritePlant {
            name: "a byte of a deleted value is left behind",
            input: "exif-full-be",
            head: &[2],
            guard: Guard::EntryPrediction,
            apply: |f| {
                let at = ok_mut(f).scrubs[0].0;
                ok_mut(f).bytes[at] = 0x41;
            },
        },
        // LibraryOkNaiveUnclean: `Ok` on a block with a walk issue, and `Ok`
        // on a block with a pointer the walk never followed.
        RewritePlant {
            name: "Ok on a block with a walk issue",
            input: "exif-unclean",
            head: &[0],
            guard: Guard::LibraryOkNaiveUnclean,
            apply: |f| {
                let bytes = strip_shapes::gps_count_overflow().bytes;
                f.result = Ok(rewrite_invariants::OkFacts {
                    bytes,
                    removals: vec![],
                    patches: vec![],
                    scrubs: vec![],
                });
            },
        },
        RewritePlant {
            name: "Ok on a block with a hidden GPS pointer",
            input: "exif-hidden-pointer",
            head: &[2],
            guard: Guard::LibraryOkNaiveUnclean,
            apply: |f| {
                let bytes = rewrite_plant_input("exif-hidden-pointer");
                f.result = Ok(rewrite_invariants::OkFacts {
                    bytes,
                    removals: vec![],
                    patches: vec![],
                    scrubs: vec![],
                });
            },
        },
        // ScrubbedZero.
        RewritePlant {
            name: "the first zeroed range holds a byte",
            input: "exif-full",
            head: &[0],
            guard: Guard::ScrubbedZero,
            apply: |f| {
                let (at, _) = ok_mut(f).scrubs[0];
                ok_mut(f).bytes[at] = 0x7F;
            },
        },
        RewritePlant {
            name: "the last byte of the last zeroed range holds a byte",
            input: "exif-full",
            head: &[2],
            guard: Guard::ScrubbedZero,
            apply: |f| {
                let (at, len) = *ok_mut(f).scrubs.last().unwrap();
                ok_mut(f).bytes[at + len - 1] = 0x7F;
            },
        },
        // KeptEntriesIntact: a kept value changed, a kept entry's tag changed.
        RewritePlant {
            name: "a kept value is changed",
            input: "exif-full",
            head: &[0],
            guard: Guard::KeptEntriesIntact,
            apply: |f| {
                let b = &mut ok_mut(f).bytes;
                let at = b.windows(11).position(|w| w == b"CANARY-MAKE").unwrap();
                b[at + 3] ^= 0x01;
            },
        },
        RewritePlant {
            name: "a kept entry's tag is changed",
            input: "exif-full-be",
            head: &[1],
            guard: Guard::KeptEntriesIntact,
            apply: |f| ok_mut(f).bytes[20 + 10 + 8 + 3] ^= 0x01,
        },
        // LengthUnchanged, both directions.
        RewritePlant {
            name: "an entry edit grows the file",
            input: "exif-full",
            head: &[0],
            guard: Guard::LengthUnchanged,
            apply: |f| ok_mut(f).bytes.push(0),
        },
        RewritePlant {
            name: "an entry edit shortens the file",
            input: "exif-full",
            head: &[2],
            guard: Guard::LengthUnchanged,
            apply: |f| {
                ok_mut(f).bytes.pop();
            },
        },
        // VerifyFailed where the prediction is fine.
        RewritePlant {
            name: "VerifyFailed on a clean file",
            input: "kitchen",
            head: &[7],
            guard: Guard::VerifyAllowed,
            apply: |f| f.result = Err(ErrFact::VerifyFailed("preview")),
        },
        RewritePlant {
            name: "VerifyFailed on a refusal",
            input: "overlap",
            head: &[6, 0x08, 0x00],
            guard: Guard::VerifyAllowed,
            apply: |f| f.result = Err(ErrFact::VerifyFailed("kept")),
        },
        // SPEC-085: a kept embedded image whose bytes do not change is no
        // excuse for a refused self-check.
        RewritePlant {
            name: "VerifyFailed mpf-fields where no kept image changes",
            input: "mpo-late",
            head: &[1],
            guard: Guard::VerifyAllowed,
            apply: |f| f.result = Err(ErrFact::VerifyFailed("mpf-fields")),
        },
        // SPEC-085 (HANDOFF-240): the kept-image clause applies only when the
        // policy keeps the images. Removing them changes the images by design,
        // which must not excuse a refused self-check.
        RewritePlant {
            name: "VerifyFailed mpf-fields where the policy removes the embedded images",
            input: "mpo-late",
            head: &[6, 0x03, 0x20], // custom: Gps | DeviceId | EmbeddedImage
            guard: Guard::VerifyAllowed,
            apply: |f| f.result = Err(ErrFact::VerifyFailed("mpf-fields")),
        },
    ]
}

/// Plant every wrong answer and check that its guard rejects it (the control,
/// the unplanted answer, satisfies every guard first).
fn check_plants(plants: &[RewritePlant]) {
    for p in plants {
        let input = rewrite_plant_input(p.input);
        let mut seed = p.head.to_vec();
        seed.extend_from_slice(&input);
        let (policy, jpeg) = rewrite_invariants::decode(&seed);
        let spec = policy.spec();
        let pred = rewrite_invariants::predict(jpeg, spec);
        let good = rewrite_invariants::facts(jpeg, policy);
        // CONTROL: the unplanted answer satisfies every guard.
        let control = rewrite_invariants::failures(jpeg, spec, &good, &pred);
        assert!(control.is_empty(), "{}: control: {control:?}", p.name);
        let mut bad = good.clone();
        (p.apply)(&mut bad);
        assert_ne!(bad, good, "{}: the plant changed nothing", p.name);
        // The guard rejects the plant, run alone.
        assert!(
            !rewrite_invariants::holds(p.guard, jpeg, spec, &bad, &pred),
            "{}: guard {:?} did not reject the planted bug",
            p.name,
            p.guard
        );
        // And the other guards that read other parts of the facts still hold
        // where the plant did not touch their part: a guard is not red merely
        // because another is.
        let others = rewrite_invariants::failures(jpeg, spec, &bad, &pred);
        assert!(others.contains(&p.guard), "{}: {others:?}", p.name);
    }
}

#[test]
fn each_rewrite_guard_goes_red_alone_when_planted() {
    let plants = rewrite_plants();
    // Every guard has at least two plants, and the iff guards have plants in
    // both directions (their names say which).
    for g in rewrite_invariants::GUARDS {
        let n = plants.iter().filter(|p| p.guard == g).count();
        assert!(n >= 2, "{g:?} has {n} plants");
    }
    check_plants(&plants);
}

#[test]
fn each_entry_guard_goes_red_alone_when_planted() {
    use rewrite_invariants::Guard;
    // The guards SPEC-021 added to `rewrite_jpeg`, two plants each.
    let entry = [
        Guard::EntryPrediction,
        Guard::LibraryOkNaiveUnclean,
        Guard::ScrubbedZero,
        Guard::KeptEntriesIntact,
        Guard::LengthUnchanged,
    ];
    let plants: Vec<RewritePlant> = rewrite_plants()
        .into_iter()
        .filter(|p| entry.contains(&p.guard))
        .collect();
    for g in entry {
        let n = plants.iter().filter(|p| p.guard == g).count();
        assert!(n >= 2, "{g:?} has {n} plants");
    }
    check_plants(&plants);
    // The refusal direction is fine: a library that refuses where the naive
    // editor accepts (fail closed) satisfies every guard.
    let input = rewrite_plant_input("exif-full");
    let mut seed = vec![0u8];
    seed.extend_from_slice(&input);
    let (policy, jpeg) = rewrite_invariants::decode(&seed);
    let spec = policy.spec();
    let pred = rewrite_invariants::predict(jpeg, spec);
    let mut f = rewrite_invariants::facts(jpeg, policy);
    f.result = Err(rewrite_invariants::ErrFact::Uneditable("shared-bytes", 99));
    f.out = None;
    assert!(rewrite_invariants::failures(jpeg, spec, &f, &pred).is_empty());
}

// ── SPEC-085: harness models catch up with the library ──────────────────────

/// Every committed fuzz crash input, replayed through its target's harness.
#[test]
fn fuzz_regressions_replay_through_their_harness() {
    let dir = root().join("fuzz/regressions");
    let mut targets: Vec<String> = fs::read_dir(&dir)
        .expect("read fuzz/regressions")
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    targets.sort();
    assert!(!targets.is_empty(), "no fuzz/regressions targets");
    for target in &targets {
        // Extend this map when another target gets a regression input.
        let check: fn(&[u8]) = match target.as_str() {
            "jpeg_segments" => exercise_jpeg,
            "rewrite_jpeg" => rewrite_invariants::check,
            other => panic!("fuzz/regressions/{other}: no harness mapped to this target"),
        };
        let mut files: Vec<PathBuf> = fs::read_dir(dir.join(target))
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        files.sort();
        assert!(!files.is_empty(), "fuzz/regressions/{target} is empty");
        for f in files {
            let data = fs::read(&f).unwrap();
            check(&data);
        }
    }
}

/// A JPEG whose APP2 `MPF\0` header holds a one-entry `0xB002` table, then
/// `present` of the 4 next-IFD bytes, and ends there. The index data (two
/// 16-byte entries) sits before the IFD, so the header can end inside the word.
fn mpf_with_short_next_word(big: bool, present: usize) -> Vec<u8> {
    let u16b = |v: u16| {
        if big {
            v.to_be_bytes()
        } else {
            v.to_le_bytes()
        }
    };
    let u32b = |v: u32| {
        if big {
            v.to_be_bytes()
        } else {
            v.to_le_bytes()
        }
    };
    let mut h: Vec<u8> = if big {
        b"MM\0*".to_vec()
    } else {
        b"II*\0".to_vec()
    };
    h.extend_from_slice(&u32b(40)); // IFD0 after the 32 bytes of index data
    for _ in 0..2 {
        // attribute, size, offset, two dependent image numbers
        for v in [0u32, 0, 0] {
            h.extend_from_slice(&u32b(v));
        }
        h.extend_from_slice(&[0; 4]);
    }
    h.extend_from_slice(&u16b(1));
    h.extend_from_slice(&u16b(0xB002));
    h.extend_from_slice(&u16b(7));
    h.extend_from_slice(&u32b(32));
    h.extend_from_slice(&u32b(8));
    h.extend_from_slice(&[0; 4][..present]);
    let mut payload = b"MPF\0".to_vec();
    payload.extend_from_slice(&h);
    let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE2];
    jpeg.extend_from_slice(&u16::try_from(payload.len() + 2).unwrap().to_be_bytes());
    jpeg.extend_from_slice(&payload);
    jpeg.extend_from_slice(&[0xFF, 0xD9]);
    jpeg
}

/// The MPF index model reads an index whose next-IFD word is 0 or 2 bytes
/// short (SPEC-066, as ExifTool 13.55) and rejects 1 or 3 bytes short.
#[test]
fn mpf_model_next_word_short_by_0_2_read_1_3_malformed() {
    for big in [false, true] {
        for present in 0..=3usize {
            let jpeg = mpf_with_short_next_word(big, present);
            metadata_invariants::check(&jpeg);
            let m = exif_core::jpeg::read(&jpeg).expect("a JPEG");
            let malformed = m
                .jpeg_issues()
                .iter()
                .any(|i| matches!(i.error(), Error::MpfMalformed { .. }));
            assert_eq!(
                malformed,
                present % 2 == 1,
                "big {big}, {present} of 4 next-word bytes present"
            );
        }
    }
}

/// A JPEG whose APP2 `MPF\0` index lists one real embedded image after EOI,
/// with a comment between the index and the image (so removing the comment
/// moves the image and the library patches its offset), and whose MPF header
/// ends `present` bytes into the next-IFD word after a one-entry table.
fn mpf_patchable_with_short_next_word(big: bool, present: usize) -> Vec<u8> {
    let u16b = |v: u16| {
        if big {
            v.to_be_bytes()
        } else {
            v.to_le_bytes()
        }
    };
    let u32b = |v: u32| {
        if big {
            v.to_be_bytes()
        } else {
            v.to_le_bytes()
        }
    };
    let embedded: &[u8] = &[0xFF, 0xD8, 0xFF, 0xD9];
    let comment: &[u8] = &[0xFF, 0xFE, 0x00, 0x07, b'h', b'e', b'l', b'l', b'o'];
    let scan: &[u8] = &[
        0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x00, 0x3F, 0x00, 0x12, 0x34, 0xFF, 0xD9,
    ];
    // The MPF header: TIFF header, 32 bytes of index data, IFD0 at 40.
    let header_len = 40 + 2 + 12 + present;
    let segment_len = 4 + 4 + header_len; // FF E2, length, "MPF\0", header
    let base = 2 + 8; // input offset of the header: SOI, FF E2, length, signature
    let primary_end = 2 + segment_len + comment.len() + scan.len();
    let image_at = primary_end; // the embedded image follows the primary's EOI
    let mut h: Vec<u8> = if big {
        b"MM\0*".to_vec()
    } else {
        b"II*\0".to_vec()
    };
    h.extend_from_slice(&u32b(40));
    // Entry 0, the primary: attribute, size, offset 0, two dependents.
    h.extend_from_slice(&u32b(0x2003_0000));
    h.extend_from_slice(&u32b(u32::try_from(primary_end).unwrap()));
    h.extend_from_slice(&u32b(0));
    h.extend_from_slice(&[0; 4]);
    // Entry 1: the embedded image, its offset relative to the header.
    h.extend_from_slice(&u32b(0));
    h.extend_from_slice(&u32b(u32::try_from(embedded.len()).unwrap()));
    h.extend_from_slice(&u32b(u32::try_from(image_at - base).unwrap()));
    h.extend_from_slice(&[0; 4]);
    h.extend_from_slice(&u16b(1));
    h.extend_from_slice(&u16b(0xB002));
    h.extend_from_slice(&u16b(7));
    h.extend_from_slice(&u32b(32));
    h.extend_from_slice(&u32b(8));
    h.extend_from_slice(&[0; 4][..present]);
    assert_eq!(h.len(), header_len);
    let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE2];
    jpeg.extend_from_slice(&u16::try_from(segment_len - 2).unwrap().to_be_bytes());
    jpeg.extend_from_slice(b"MPF\0");
    jpeg.extend_from_slice(&h);
    jpeg.extend_from_slice(comment);
    jpeg.extend_from_slice(scan);
    assert_eq!(jpeg.len(), primary_end);
    jpeg.extend_from_slice(embedded);
    jpeg
}

/// The rewrite predictor's own MPF reader (`read_mpf`) reads an index whose
/// next-IFD word is 0 or 2 bytes short, as the library does since SPEC-066;
/// 1 or 3 bytes short is not an index. With every category but
/// `EmbeddedImage` removed, the comment goes, the image stays, and for 0 and
/// 2 the library patches the image's offset: the prediction must agree.
#[test]
fn rewrite_predictor_reads_an_mpf_index_with_a_short_next_word() {
    let keep_images: u16 = exif_core::audit::Category::ALL
        .iter()
        .enumerate()
        .filter(|(_, c)| **c != exif_core::audit::Category::EmbeddedImage)
        .map(|(i, _)| 1u16 << i)
        .sum();
    for big in [false, true] {
        for present in 0..=3usize {
            let jpeg = mpf_patchable_with_short_next_word(big, present);
            metadata_invariants::check(&jpeg);
            let mut v = vec![6u8];
            v.extend_from_slice(&keep_images.to_le_bytes());
            v.extend_from_slice(&jpeg);
            rewrite_invariants::check(&v);
            for head in 0u8..=8 {
                let mut w = vec![head, 0x08, 0x40];
                w.extend_from_slice(&jpeg);
                rewrite_invariants::check(&w);
            }
            if present % 2 == 0 {
                // The case is exercised: the library read the index and
                // patched it (the comment's removal moved the image).
                let (policy, j) = rewrite_invariants::decode(&v);
                let f = rewrite_invariants::facts(j, policy);
                let ok = f.result.as_ref().expect("the strip succeeds");
                assert!(
                    !ok.removals.is_empty() && !ok.patches.is_empty(),
                    "big {big}, {present} of 4: a removal and an MPF patch"
                );
            }
        }
    }
}

/// SPEC-086: both typed copies of DEC-008's tag table (`rewrite_invariants::ncat`
/// and `audit_invariants::by_id`) equal the library's `categorize` on every tag
/// id. The harnesses stay independent of the library; this test is the only
/// place the three meet.
#[test]
fn typed_tag_tables_match_the_library_on_every_id() {
    use exif_core::audit::categorize;

    // The harness role string for each IfdKind of the same meaning.
    let roles = [
        ("ifd0", IfdKind::Ifd0),
        ("exif", IfdKind::Exif),
        ("chain", IfdKind::Chain),
        ("sub", IfdKind::Sub),
        ("gps", IfdKind::Gps),
        ("interop", IfdKind::Interop),
        ("ifd1", IfdKind::Ifd1),
    ];
    for tag in 0..=0xFFFFu16 {
        for (role, kind) in roles {
            // The IFD1 strips rule needs the whole IFD; the library applies it
            // in `audit`, not `categorize`.
            if role == "ifd1" && tag == 0x0111 {
                continue;
            }
            let lib = categorize(kind, tag);
            let typed = rewrite_invariants::ncat(role, tag, true);
            assert_eq!(
                typed, lib,
                "rewrite_invariants::ncat differs from categorize at tag {tag:#06X}, role {role}"
            );
        }
        let lib = categorize(IfdKind::Ifd0, tag).map(|c| format!("{c:?}"));
        let typed = audit_invariants::by_id(tag).map(str::to_string);
        assert_eq!(
            typed, lib,
            "audit_invariants::by_id differs from categorize at tag {tag:#06X}"
        );
    }
}

/// The `rewrite_jpeg` crash inputs that hold a segment past the end, and where
/// it starts in the JPEG. Since SPEC-095 each is refused there, before the case
/// it was kept for, so that case is tested on its `lone_ff_variant`.
const PAST_END_REGRESSIONS: [(&str, usize); 2] = [
    ("crash-0b49845902ca3acdbcbecf12384dcb1e4f39e39e", 3810),
    ("crash-35029b51bb6294a12b1efdd20bec0f7efd15a6c2", 14966),
];

/// A crash input of [`PAST_END_REGRESSIONS`] as found, and its variant.
fn past_end_regression(i: usize) -> (Vec<u8>, Vec<u8>) {
    let (name, cut) = PAST_END_REGRESSIONS[i];
    let data = fs::read(root().join("fuzz/regressions/rewrite_jpeg").join(name)).unwrap();
    let variant = exif_records::lone_ff_variant(&data, 1, cut);
    (data, variant)
}

/// SPEC-095: a crash input refused for its cut-off segment no longer reaches
/// its own case. Every such input is in the table, refused where the table
/// says, and its variant gives the result the input gave before.
#[test]
fn past_end_regressions_keep_their_case_in_a_variant() {
    // No other JPEG among the crash inputs is refused this way. (One input is a
    // WebP with a chunk past the end, refused before SPEC-095 too.)
    let mut refused: Vec<String> = Vec::new();
    for e in fs::read_dir(root().join("fuzz/regressions/rewrite_jpeg")).unwrap() {
        let e = e.unwrap();
        let data = fs::read(e.path()).unwrap();
        let (policy, jpeg) = rewrite_invariants::decode(&data);
        if jpeg.starts_with(&[0xFF, 0xD8])
            && matches!(
                rewrite_invariants::facts(jpeg, policy).result,
                Err(rewrite_invariants::ErrFact::Unstrippable("past-end", _))
            )
        {
            refused.push(e.file_name().to_string_lossy().into_owned());
        }
    }
    refused.sort();
    assert_eq!(refused, PAST_END_REGRESSIONS.map(|(name, _)| name));

    for (i, (_, cut)) in PAST_END_REGRESSIONS.into_iter().enumerate() {
        let (data, variant) = past_end_regression(i);
        assert_past_end(&data, cut);
        rewrite_invariants::check(&variant);
    }

    // SPEC-085: a scrub inside a kept embedded image.
    let (_, v) = past_end_regression(0);
    let (policy, jpeg) = rewrite_invariants::decode(&v);
    assert_eq!(
        exif_core::strip(jpeg, policy),
        Err(exif_core::StripError::VerifyFailed {
            check: exif_core::write::Check::MpfFields
        })
    );
    // SPEC-086: an entry the harness's tag table did not know.
    let (_, v) = past_end_regression(1);
    let (policy, jpeg) = rewrite_invariants::decode(&v);
    exif_core::strip(jpeg, policy).expect("the variant strips, as the input did");
}

/// The SPEC-085 crash input, in the form that still reaches its case.
fn rewrite_crash_input() -> Vec<u8> {
    past_end_regression(0).1
}

/// A scrub that lands inside a kept embedded image makes the library refuse
/// (`mpf-fields`), and the harness knows why. Where the policy removes the
/// embedded images the same bytes must not lean on that excuse.
#[test]
fn verify_allowed_excuses_a_scrub_inside_a_kept_image() {
    let data = rewrite_crash_input();
    assert_eq!(
        data[0], 1,
        "the crash input's policy byte is gps_and_device"
    );
    rewrite_invariants::check(&data);
    let (policy, jpeg) = rewrite_invariants::decode(&data);
    assert!(matches!(
        rewrite_invariants::facts(jpeg, policy).result,
        Err(rewrite_invariants::ErrFact::VerifyFailed("mpf-fields"))
    ));

    // The same JPEG with the embedded images removed as well.
    let spec = policy
        .spec()
        .include(exif_core::audit::Category::EmbeddedImage);
    let mask: u16 = exif_core::audit::Category::ALL
        .iter()
        .enumerate()
        .filter(|(_, c)| spec.contains(**c))
        .map(|(i, _)| 1u16 << i)
        .sum();
    let mut v = vec![6u8];
    v.extend_from_slice(&mask.to_le_bytes());
    v.extend_from_slice(jpeg);
    rewrite_invariants::check(&v);
    let (policy, jpeg) = rewrite_invariants::decode(&v);
    let removing = rewrite_invariants::facts(jpeg, policy);
    assert!(
        !matches!(
            removing.result,
            Err(rewrite_invariants::ErrFact::VerifyFailed("mpf-fields"))
        ),
        "removing the images must not trip the kept-image check: {:?}",
        removing.result.as_ref().err()
    );
}

#[test]
fn the_naive_tiff_reader_agrees_with_the_walk_on_every_clean_fixture() {
    let mut blobs: Vec<Vec<u8>> = Vec::new();
    for (_, layouts) in exif_records::exif_fixtures() {
        blobs.extend(layouts.into_iter().map(|l| l.bytes));
    }
    for (_, jpeg) in exif_records::leak_inputs_jpeg() {
        if let Ok(m) = exif_core::jpeg::read(&jpeg) {
            blobs.extend(m.exif_blocks().iter().map(|b| b.tiff().to_vec()));
        }
    }
    for s in strip_shapes::all() {
        if let Ok(m) = exif_core::jpeg::read(&s.bytes) {
            blobs.extend(m.exif_blocks().iter().map(|b| b.tiff().to_vec()));
        }
    }
    // Every seed of the TIFF target too (clean or not).
    for entry in fs::read_dir(root().join("fuzz/seeds/tiff_ifd")).unwrap() {
        let p = entry.unwrap().path();
        if p.file_name().is_some_and(|n| n == "two-hop-cycle") {
            continue;
        }
        blobs.push(fs::read(p).unwrap());
    }
    assert!(blobs.len() > 60, "{} blobs", blobs.len());
    let role = |k: IfdKind| match k {
        IfdKind::Ifd0 => "ifd0",
        IfdKind::Ifd1 => "ifd1",
        IfdKind::Chain => "chain",
        IfdKind::Sub => "sub",
        IfdKind::Exif => "exif",
        IfdKind::Gps => "gps",
        IfdKind::Interop => "interop",
        _ => "other",
    };
    let (mut clean, mut unclean) = (0, 0);
    for blob in &blobs {
        let lib = Container::parse(blob).ok().filter(|c| c.is_clean());
        let naive = rewrite_invariants::naive_summary(blob);
        assert_eq!(lib.is_some(), naive.is_some(), "clean or not");
        if let (Some(c), Some(n)) = (lib, naive) {
            let want: Vec<(&str, u16, u16, u32)> = c
                .ifds()
                .iter()
                .flat_map(|i| {
                    i.entries()
                        .iter()
                        .map(move |e| (role(i.kind()), e.tag(), e.field_type(), e.count()))
                })
                .collect();
            assert_eq!(want, n, "the same entries in the same order");
            clean += 1;
        } else {
            unclean += 1;
        }
    }
    assert!(clean > 30 && unclean > 3, "{clean} clean, {unclean} not");
}

#[test]
fn rewrite_guards_are_not_constant() {
    // Each guard accepts at least one real answer and rejects at least one
    // planted one: a constant-true or constant-false guard fails one of them.
    use rewrite_invariants::Guard;
    let input = strip_shapes::kitchen_sink().bytes;
    let policy = exif_core::StripPolicy::All;
    let spec = policy.spec();
    let pred = rewrite_invariants::predict(&input, spec);
    let good = rewrite_invariants::facts(&input, policy);
    for g in rewrite_invariants::GUARDS {
        assert!(
            rewrite_invariants::holds(g, &input, spec, &good, &pred),
            "{g:?} rejects the real answer"
        );
    }
    // The naive stripper agrees with the library on the Ok answer.
    match pred {
        rewrite_invariants::Pred::Ok { bytes, .. } => {
            assert_eq!(good.result.as_ref().unwrap().bytes, bytes)
        }
        other => panic!("{other:?}"),
    }
    let _ = Guard::Prediction;
}

#[test]
fn rewrite_seeds_are_committed_and_cover_every_fixture_and_policy_class() {
    let seeds = rewrite_seed_files();
    let names: Vec<&str> = seeds.iter().map(|(n, _)| n.as_str()).collect();
    // Every SPEC-019 shape and every strip fixture, under All, Everything and a
    // custom mask.
    for (n, _) in real_shapes::fixtures() {
        for prefix in ["all-", "allpreset-", "everything-", "mask"] {
            assert!(
                names
                    .iter()
                    .any(|s| s.starts_with(prefix) && s.ends_with(&format!("shape-{n}"))),
                "{prefix} shape-{n}"
            );
        }
    }
    for s in strip_shapes::all() {
        for prefix in ["all-", "allpreset-", "everything-", "mask"] {
            assert!(
                names
                    .iter()
                    .any(|x| x.starts_with(prefix) && x.ends_with(&format!("strip-{}", s.name))),
                "{prefix} strip-{}",
                s.name
            );
        }
    }
    // Policy classes: the leading byte covers presets, the empty set, a mask
    // and the default; every mask value used is one of the six pinned ones.
    let heads: std::collections::BTreeSet<u8> = seeds
        .iter()
        .filter_map(|(_, d)| d.first().copied())
        .collect();
    for h in [0u8, 1, 2, 3, 4, 5, 6, 7] {
        assert!(heads.contains(&h), "no seed starts with policy byte {h}");
    }
    // The narrow presets cover the named classes.
    for class in [
        "mpo-plain",
        "two-exif-blocks",
        "exif-without-gps",
        "com-over-embedded",
        "unindexed-mpf",
        "gps-count-overflow",
    ] {
        for prefix in ["gps-strip-", "gps_and_device-strip-"] {
            assert!(
                names.contains(&format!("{prefix}{class}").as_str()),
                "{prefix}{class}"
            );
        }
    }
    // Every shape of the audit's refusal classes is in there: a bad length, a
    // halted walk, an overlap, an unindexed MPF, a needs-entry-edit file.
    let expected_classes = [
        ("strip-bad-length", "Unstrippable"),
        ("strip-halted-walk", "Unstrippable"),
        ("strip-com-over-embedded", "Overlap"),
        ("strip-unindexed-mpf", "MpfNotIndexed"),
        ("strip-gps-count-overflow", "Uneditable"),
    ];
    let mut seen: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for (fixture, class) in expected_classes {
        for (n, d) in &seeds {
            if !n.ends_with(fixture) {
                continue;
            }
            let (policy, jpeg) = rewrite_invariants::decode(d);
            let got = match exif_core::strip(jpeg, policy) {
                Err(exif_core::StripError::Unstrippable { .. }) => "Unstrippable",
                Err(exif_core::StripError::Overlap { .. }) => "Overlap",
                Err(exif_core::StripError::MpfNotIndexed { .. }) => "MpfNotIndexed",
                Err(exif_core::StripError::Uneditable { .. }) => "Uneditable",
                _ => "",
            };
            if got == class {
                seen.insert(class);
            }
        }
    }
    assert_eq!(seen.len(), 4, "refusal classes seeded: {seen:?}");
    // An Ok seed with patches exists.
    assert!(seeds.iter().any(|(_, d)| {
        let (p, j) = rewrite_invariants::decode(d);
        exif_core::strip(j, p).is_ok_and(|s| !s.patches().is_empty())
    }));
}

use exif_records::joined_stray_bytes_input;

fn committed_seed(name: &str) -> Vec<u8> {
    rewrite_seed_files()
        .into_iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("the seed {name} is committed"))
        .1
}

/// SPEC-095: `seed`, under its own policy, is refused at the cut segment.
fn assert_past_end(seed: &[u8], at: usize) {
    let (policy, jpeg) = rewrite_invariants::decode(seed);
    assert_eq!(
        exif_core::strip(jpeg, policy),
        Err(exif_core::StripError::Unstrippable {
            reason: exif_core::write::UnstrippableReason::ChunkPastEnd,
            offset: at
        })
    );
}

#[test]
fn a_removal_that_joins_stray_bytes_into_a_marker_is_refused_and_excused_exactly() {
    let input = joined_stray_bytes_input();
    // Control: the input walks as JFIF, XMP, MPF; removing the XMP leaves
    // fill bytes in front of the stray ones.
    let m = exif_core::jpeg::read(&input).unwrap();
    assert_eq!(m.jpeg().segments().len(), 3);
    assert!(m.mpf().is_some());
    // The library refuses (fail closed): the output would walk without the
    // index it had.
    let xmp = exif_core::StripPolicy::Custom(
        exif_core::StripSpec::none().include(exif_core::audit::Category::Xmp),
    );
    assert!(matches!(
        exif_core::strip(&input, xmp),
        Err(exif_core::StripError::VerifyFailed { .. })
    ));
    // The harness: the naive prediction is Ok, but its output walks as a
    // different set of segments than the input's minus the removed one, so
    // the refusal is excused (only then).
    let mut seed = vec![6, 0x40, 0x00];
    seed.extend_from_slice(&input);
    rewrite_invariants::check(&seed);
    // The committed seed is this input.
    let committed = rewrite_seed_files()
        .into_iter()
        .find(|(n, _)| n == "mask0040-joined-stray-bytes")
        .expect("the seed is committed");
    assert_eq!(committed.1, seed);
    // The crash as found, verbatim, is a seed too, and the harness holds on it.
    let crash = rewrite_seed_files()
        .into_iter()
        .find(|(n, _)| n == "crash-mpf-fields-joined-stray")
        .expect("the crash seed is committed");
    assert_eq!(crash.1, exif_records::CRASH_MPF_FIELDS);
    rewrite_invariants::check(&crash.1);
    // It ends in a segment past the end, which SPEC-095 refuses first.
    assert_past_end(&crash.1, 848);
    // Without that segment, its index lists more than 16 images, so since
    // PATCH-001 the library refuses it up front (it used to be caught by the
    // self-check).
    let variant = committed_seed("crash-mpf-fields-joined-stray-lone-ff");
    let (p1, j1) = rewrite_invariants::decode(&variant);
    assert!(matches!(
        exif_core::strip(j1, p1),
        Err(exif_core::StripError::Unstrippable {
            reason: exif_core::write::UnstrippableReason::TooManyMpfImages,
            offset: 507
        })
    ));
    rewrite_invariants::check(&variant);
    // Strictness: the excuse is not a blanket one. The same input with the
    // refusal planted on a policy that removes nothing joined is rejected.
    let policy = exif_core::StripPolicy::Custom(
        exif_core::StripSpec::none().include(exif_core::audit::Category::Icc),
    );
    let spec = policy.spec();
    let pred = rewrite_invariants::predict(&input, spec);
    let mut f = rewrite_invariants::facts(&input, policy);
    f.result = Err(rewrite_invariants::ErrFact::VerifyFailed("mpf-fields"));
    f.out = None;
    assert!(!rewrite_invariants::holds(
        rewrite_invariants::Guard::VerifyAllowed,
        &input,
        spec,
        &f,
        &pred
    ));
    // The second crash of the class (found by the 60 s smoke after the L4
    // restriction): the self-check refused with `Entries`, because the removals
    // change the number of Exif blocks the output walk finds.
    let crash2 = rewrite_seed_files()
        .into_iter()
        .find(|(n, _)| n == "crash-entries-joined-stray")
        .expect("the second crash seed is committed");
    assert_eq!(crash2.1, exif_records::CRASH_ENTRIES);
    assert_past_end(&crash2.1, 977);
    rewrite_invariants::check(&crash2.1);
    let variant2 = committed_seed("crash-entries-joined-stray-lone-ff");
    let (p2, j2) = rewrite_invariants::decode(&variant2);
    assert!(matches!(
        exif_core::strip(j2, p2),
        Err(exif_core::StripError::VerifyFailed {
            check: exif_core::write::Check::Entries
        })
    ));
    rewrite_invariants::check(&variant2);
    // HANDOFF-044 L12: an index whose entry array lies on its own IFD table. The
    // primary-size patch would rewrite the MPEntry tag's count; refused up front.
    let (p3, j3) = rewrite_invariants::decode(exif_records::CRASH_MPF_TABLE);
    // Since PATCH-001 this input is refused one step earlier: the entry array
    // on the table makes the index list more than 16 images, and the cap
    // refusal (Unstrippable) comes before MpfNotIndexed in DEC-013's order.
    // The table-overlap refusal itself is covered by
    // `l15_ml_a_secondary_image_over_the_mp_entry_array_is_mpf_not_indexed`.
    assert!(matches!(
        exif_core::strip(j3, p3),
        Err(exif_core::StripError::Unstrippable {
            reason: exif_core::write::UnstrippableReason::TooManyMpfImages,
            offset: 150
        })
    ));
    rewrite_invariants::check(exif_records::CRASH_MPF_TABLE);

    // A kept offset array that cannot be read does not matter when nothing is
    // edited: the library returns the input unchanged and the harness agrees.
    assert_past_end(exif_records::CRASH_NOTHING_TO_EDIT, 216);
    rewrite_invariants::check(exif_records::CRASH_NOTHING_TO_EDIT);
    let variant4 = committed_seed("crash-kept-offset-array-nothing-to-edit-lone-ff");
    let (p4, j4) = rewrite_invariants::decode(&variant4);
    let out = exif_core::strip(j4, p4).expect("nothing to edit is Ok");
    assert_eq!(out.bytes(), j4, "the block is untouched");
    rewrite_invariants::check(&variant4);
    // L4: on the joined input itself only the checks that see a changed walk
    // are excused; a refusal by any other check is not.
    let xspec = xmp.spec();
    let xpred = rewrite_invariants::predict(&input, xspec);
    for (check, excused) in [
        ("mpf-fields", true),
        ("walk", true),
        ("preview", false),
        ("kept", false),
        ("scan", false),
        ("entries", true),
        ("scrubbed", false),
        ("idempotent", true),
    ] {
        let mut f = rewrite_invariants::facts(&input, xmp);
        f.result = Err(rewrite_invariants::ErrFact::VerifyFailed(check));
        f.out = None;
        assert_eq!(
            rewrite_invariants::holds(
                rewrite_invariants::Guard::VerifyAllowed,
                &input,
                xspec,
                &f,
                &xpred
            ),
            excused,
            "{check}"
        );
    }
}

/// SPEC-020's 186 seeds plus SPEC-021's 198 entry seeds plus the two
/// joined-stray seeds, SPEC-033's one Artist-and-Copyright seed, the nothing-to-edit crash and the 180 seeds of the
/// round-4 leak inputs (HANDOFF-045) and the 144 seeds of the round-5 ones
/// (HANDOFF-046) plus PATCH-001's six MPF-index seeds (17 and 16 entries under
/// three policies) and SPEC-095's five (a cut Exif segment, the joined
/// past-end case and the three crash seeds with a lone `FF`).
const REWRITE_SEEDS: usize = 1106;

#[test]
fn seed_count_is_pinned() {
    let seeds = rewrite_seed_files();
    assert_eq!(seeds.len(), REWRITE_SEEDS, "the rewrite_jpeg seed count");
    // The committed files are exactly what the generator writes.
    let want: std::collections::BTreeMap<String, Vec<u8>> =
        exif_records::entry_seeds().into_iter().collect();
    let mut entry = 0;
    for (n, d) in &seeds {
        if let Some(w) = want.get(n) {
            assert_eq!(
                d, w,
                "{n} differs from the generator (cargo run --example fuzz_seeds)"
            );
            entry += 1;
        }
    }
    assert_eq!(want.len(), entry, "every generated entry seed is committed");
    assert_eq!(
        entry,
        REWRITE_SEEDS - 188 - 6 - 56 - 2,
        "SPEC-020's 186, SPEC-023's one CI crash seed, SPEC-033's one Rights seed, SPEC-095's two non-entry seeds, PATCH-001's six MPF seeds, SPEC-040's 56 JFIF seeds (4 JFIF strip shapes x 4 policy heads, plus 8 JFIF jpeg shapes x 5), plus the entry seeds"
    );
}

#[test]
fn entry_seeds_are_committed_and_cover_every_fixture_leak_input_and_policy_family() {
    let seeds = rewrite_seed_files();
    let names: Vec<&str> = seeds.iter().map(|(n, _)| n.as_str()).collect();
    // Every fixture under the three narrow presets and five custom masks (the
    // 64 KB ceiling fixture under two, to keep the seed set small).
    let masks = ["mask0040", "mask0800", "mask0201", "mask0020", "mask0010"];
    for (name, _) in exif_records::exif_fixtures() {
        let heads: Vec<&str> = if name == "at-the-ceiling" {
            vec!["gps", "all_pii"]
        } else {
            ["gps", "gps_and_device", "all_pii"]
                .into_iter()
                .chain(masks)
                .collect()
        };
        for h in heads {
            let want = format!("{h}-exif-{name}");
            assert!(names.contains(&want.as_str()), "{want}");
        }
    }
    // Every leak input of SPEC-021 under the same heads, and under `All`.
    for (name, _) in exif_records::leak_inputs_jpeg() {
        for h in ["gps", "gps_and_device", "all_pii", "allpreset"]
            .into_iter()
            .chain(masks)
        {
            let want = format!("{h}-leak-{name}");
            assert!(names.contains(&want.as_str()), "{want}");
        }
    }
    // SPEC-020's leak input, under the narrow presets (already seeded), and
    // the 850 KB inventory input is a deterministic test, not a seed.
    assert!(names.contains(&"gps-strip-gps-count-overflow"));
    assert!(!names.iter().any(|n| n.contains("over_budget")));
    // The head bytes cover the presets and the custom mask.
    let entry_names: std::collections::BTreeSet<String> = exif_records::entry_seeds()
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    let heads: std::collections::BTreeSet<u8> = seeds
        .iter()
        .filter(|(n, _)| entry_names.contains(n))
        .filter_map(|(_, d)| d.first().copied())
        .collect();
    assert_eq!(
        heads.into_iter().collect::<Vec<_>>(),
        vec![0, 1, 2, 3, 6, 7]
    );
    // The seeds exercise both outcomes: strips and refusals.
    let (mut ok, mut refused) = (0, 0);
    for (n, d) in &seeds {
        if !entry_names.contains(n) {
            continue;
        }
        let (p, j) = rewrite_invariants::decode(d);
        match exif_core::strip(j, p) {
            Ok(_) => ok += 1,
            Err(exif_core::StripError::Uneditable { .. }) => refused += 1,
            Err(_) => {}
        }
    }
    assert!(ok > 60 && refused > 20, "{ok} Ok, {refused} Uneditable");
}

#[test]
fn ci_fuzz_smoke_list_includes_rewrite_jpeg() {
    let fuzz = read("fuzz/Cargo.toml");
    assert!(
        fuzz.contains("name = \"rewrite_jpeg\"") && fuzz.contains("fuzz_targets/rewrite_jpeg.rs"),
        "fuzz/Cargo.toml must declare the rewrite_jpeg bin"
    );
    for f in [
        "fuzz/fuzz_targets/rewrite_jpeg.rs",
        "fuzz/shared/rewrite_invariants.rs",
    ] {
        assert!(root().join(f).is_file(), "{f}");
    }
    let target = read("fuzz/fuzz_targets/rewrite_jpeg.rs");
    assert!(target.contains("rewrite_invariants.rs"));
    assert!(
        !target.contains("write::"),
        "the harness must not reach into src/write"
    );
    assert!(
        !read("fuzz/shared/rewrite_invariants.rs").contains("exif_core::write::plan")
            && !read("fuzz/shared/rewrite_invariants.rs").contains("EditPlan"),
        "the naive stripper must not use the library's plan"
    );
    let ci = read(".github/workflows/ci.yml");
    assert!(
        ci.contains("rewrite_jpeg"),
        "the fuzz-smoke matrix must run the rewrite_jpeg target"
    );
    assert!(read("app.just").contains("rewrite_jpeg"));
}

#[test]
fn ci_fuzz_smoke_list_includes_rewrite_tiff() {
    let fuzz = read("fuzz/Cargo.toml");
    assert!(
        fuzz.contains("name = \"rewrite_tiff\"") && fuzz.contains("fuzz_targets/rewrite_tiff.rs"),
        "fuzz/Cargo.toml must declare the rewrite_tiff bin"
    );
    assert!(root().join("fuzz/fuzz_targets/rewrite_tiff.rs").is_file());
    let target = read("fuzz/fuzz_targets/rewrite_tiff.rs");
    assert!(
        !target.contains("write::"),
        "the harness must not reach into src/write"
    );
    assert!(read(".github/workflows/ci.yml").contains("rewrite_tiff"));
    assert!(read("app.just").contains("rewrite_tiff"));
    let seeds = std::fs::read_dir(root().join("fuzz/seeds/rewrite_tiff"))
        .expect("read rewrite_tiff seeds")
        .count();
    assert!(seeds >= 50, "{seeds} rewrite_tiff seeds");
}

// ── SPEC-028: the `png_chunks` target (PNG chunk walker, DEC-017) ───────────

#[path = "support/png_shapes.rs"]
mod png_shapes;

include!("../fuzz/shared/png_chunk_invariants.rs");
// SPEC-029: the independent model of the metadata extraction (DEC-018).
include!("../fuzz/shared/png_metadata_invariants.rs");

/// The committed `png_chunks` seed names, pinned.
const PNG_SEEDS: [&str; 72] = [
    "bad-chunk-type",
    "bad-crc-idat",
    "bad-crc-ihdr",
    "bad-crc-texts-1100",
    "bad-signature",
    "chunk-after-iend",
    "crc-vector",
    "empty-texts-100",
    "everything-wrong",
    "exif-after-idat",
    "exif-chunk",
    "iccp-and-plte",
    "iend-only",
    "iend-with-data",
    "ihdr-len-12",
    "ihdr-len-14",
    "ihdr-only",
    "length-7fffffff-past-eof",
    "length-80000000",
    "length-ffffffff",
    "length-past-eof",
    "many-idat",
    "meta-after-idat",
    "meta-exif-after-iend",
    "meta-exif-before-idat",
    "meta-exif-empty",
    "meta-exif-garbage",
    "meta-exif-prefix",
    "meta-exif-two",
    "meta-exif-with-make",
    "meta-halted-after-text",
    "meta-iccp",
    "meta-iccp-empty-name",
    "meta-iccp-name-80",
    "meta-iccp-no-method",
    "meta-itxt-bad-flag",
    "meta-itxt-empty-keyword",
    "meta-itxt-flag-2",
    "meta-itxt-lang",
    "meta-itxt-truncated",
    "meta-itxt-xmp-lang",
    "meta-long-keyword",
    "meta-raw-exif-text",
    "meta-raw-lowercase",
    "meta-raw-unknown-itxt",
    "meta-raw-xmp-ztxt",
    "meta-text-empty-keyword",
    "meta-text-keyword-80",
    "meta-text-no-nul",
    "meta-text-plain",
    "meta-trailer-chunks",
    "meta-trailer-garbage",
    "meta-trailer-truncated",
    "meta-xmp-itxt",
    "meta-xmp-itxt-compressed",
    "meta-xmp-keyword-case",
    "meta-xmp-text",
    "meta-xmp-wrong-keyword",
    "meta-ztxt-empty-keyword",
    "meta-ztxt-no-method",
    "meta-ztxt-xmp",
    "minimal",
    "no-iend",
    "no-ihdr",
    "private-chunk-type",
    "signature-only",
    "tail-1-byte",
    "tail-11-bytes",
    "text-chunks",
    "trailer-after-iend",
    "truncated-signature",
    "two-ihdr",
];

#[test]
fn png_chunks_target_is_declared_and_runs_in_ci() {
    let fuzz = read("fuzz/Cargo.toml");
    assert!(
        fuzz.contains("name = \"png_chunks\"") && fuzz.contains("fuzz_targets/png_chunks.rs"),
        "fuzz/Cargo.toml must declare the png_chunks bin"
    );
    assert!(root().join("fuzz/fuzz_targets/png_chunks.rs").is_file());
    assert!(root().join("fuzz/shared/png_chunk_invariants.rs").is_file());
    let target = read("fuzz/fuzz_targets/png_chunks.rs");
    assert!(target.contains("png_chunk_invariants::check"));
    assert!(target.contains("png_metadata_invariants::check"));
    assert!(root()
        .join("fuzz/shared/png_metadata_invariants.rs")
        .is_file());
    assert!(
        read(".github/workflows/ci.yml").contains("cli_args, png_chunks, webp_riff, heic_boxes]")
    );
    assert!(read("app.just").contains("cli_args png_chunks webp_riff heic_boxes\""));
}

#[test]
fn png_chunks_seeds_are_the_builders_byte_for_byte() {
    let dir = root().join("fuzz/seeds/png_chunks");
    let mut names: Vec<String> = fs::read_dir(&dir)
        .expect("png_chunks seeds")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let mut want: Vec<String> = PNG_SEEDS.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(names, want, "the png_chunks seed set");
    assert!(names.len() >= 24);
    // SPEC-029: at least 20 `meta-` seeds, all in the pinned set above.
    assert!(names.iter().filter(|n| n.starts_with("meta-")).count() >= 20);
    let built = png_shapes::seeds();
    assert_eq!(built.len(), PNG_SEEDS.len());
    for (name, bytes) in built {
        let on_disk = fs::read(dir.join(name)).expect("seed");
        assert_eq!(on_disk, bytes, "seed {name} differs from its builder");
    }
}

#[test]
fn png_harness_holds_on_every_seed_prefix_and_flip() {
    let dir = root().join("fuzz/seeds/png_chunks");
    for name in PNG_SEEDS {
        let d = fs::read(dir.join(name)).expect("seed");
        png_chunk_invariants::check(&d);
        png_metadata_invariants::check(&d);
        let step = (d.len() / 120).max(1);
        let mut i = 0;
        while i <= d.len() {
            png_chunk_invariants::check(&d[..i]);
            png_metadata_invariants::check(&d[..i]);
            if i < d.len() {
                let mut m = d.clone();
                m[i] ^= 0xFF;
                png_chunk_invariants::check(&m);
                png_metadata_invariants::check(&m);
            }
            i += step;
        }
    }
    png_chunk_invariants::check(&[]);
    png_metadata_invariants::check(&[]);
}

#[test]
fn png_harness_model_is_independent_and_red_proofs_hold() {
    // Control: the model's bitwise CRC reproduces the published check value,
    // and a one-bit-perturbed expectation is rejected.
    assert_eq!(
        png_chunk_invariants::crc32_bitwise(b"123456789"),
        0xCBF4_3926
    );
    assert_ne!(
        png_chunk_invariants::crc32_bitwise(b"123456789"),
        0xCBF4_3927
    );
    // A flipped data byte (stored CRC left alone) flips `crc_ok`; the harness
    // compares it with the model's own CRC, so a walker that kept reporting
    // the old `crc_ok` would fail `check` on the mutated copy.
    let good = png_shapes::minimal();
    let mut bad = good.clone();
    bad[8 + 8] ^= 0x01; // inside IHDR's data
    let g = exif_core::png::Png::parse(&good).expect("walks");
    let b = exif_core::png::Png::parse(&bad).expect("walks");
    assert!(g.chunks()[0].crc_ok());
    assert!(!b.chunks()[0].crc_ok());
    png_chunk_invariants::check(&good);
    png_chunk_invariants::check(&bad);
}

#[test]
fn png_metadata_seeds_are_pinned_and_older_seeds_unchanged() {
    // The pre-SPEC-029 seeds come first in the builder and are the same bytes
    // as on disk; the `meta-` seeds are the builder's `meta_seeds()`.
    let dir = root().join("fuzz/seeds/png_chunks");
    let meta = png_shapes::meta_seeds();
    assert!(meta.len() >= 20);
    for (name, bytes) in &meta {
        assert!(name.starts_with("meta-"), "{name}");
        assert!(PNG_SEEDS.contains(name), "{name} is not pinned");
        assert_eq!(&fs::read(dir.join(name)).expect("seed"), bytes, "{name}");
        // Every metadata seed parses and the model accepts it.
        exif_core::png::read(bytes).expect("meta seed reads");
        png_metadata_invariants::check(bytes);
    }
    let all = png_shapes::seeds();
    assert_eq!(all.len(), PNG_SEEDS.len());
    assert_eq!(all.len() - meta.len(), 33, "the SPEC-028 seed count");
}

/// The metadata model must go red when the observed answer is wrong: a control
/// first (the untouched answer passes), then three corruptions.
#[test]
fn png_metadata_model_red_proofs() {
    use std::panic::catch_unwind;

    let dir = root().join("fuzz/seeds/png_chunks");
    let rich = fs::read(dir.join("meta-trailer-chunks")).expect("seed");
    let red = |data: &[u8], tamper: fn(&mut png_metadata_invariants::Observed)| {
        let data = data.to_vec();
        catch_unwind(move || png_metadata_invariants::compare(&data, tamper)).is_err()
    };

    // Control: the untouched answer is accepted.
    assert!(!red(&rich, |_| {}));

    // A flipped `compressed` flag.
    assert!(red(&rich, |o| {
        o.regions[0].2 = !o.regions[0].2;
    }));
    // A region offset shifted by one.
    assert!(red(&rich, |o| {
        o.regions[0].1 += 1;
    }));
    // A missed trailer chunk: the last region is dropped.
    assert!(red(&rich, |o| {
        o.regions.pop();
    }));
    // A missed Exif block, and a missed issue, on shapes that have them.
    let two = fs::read(dir.join("meta-exif-two")).expect("seed");
    assert!(!red(&two, |_| {}));
    assert!(red(&two, |o| {
        o.blocks.pop();
    }));
    assert!(red(&two, |o| {
        o.issues.pop();
    }));
}

// ── SPEC-030: the `webp_riff` target (WebP RIFF walker, DEC-019) ────────────

#[path = "support/webp_shapes.rs"]
mod webp_shapes;

include!("../fuzz/shared/webp_riff_invariants.rs");

/// The committed `webp_riff` seed names, pinned.
const WEBP_SEEDS: [&str; 56] = [
    "anmf-payload",
    "bad-magic",
    "chunk-past-end",
    "exif-after-anmf",
    "exif-before-vp8x",
    "flags-clear-with-exif",
    "flags-set-no-chunks",
    "form-avi",
    "header-only",
    "junk-chunks-100",
    "kind-exif-lower",
    "kind-exif-mixed",
    "kind-iccp-lower",
    "kind-xmp-dash",
    "kind-xmp-lower",
    "kind-xmp-nul",
    "meta-all-three",
    "meta-anmf-then-exif",
    "meta-exif",
    "meta-exif-empty",
    "meta-exif-garbage",
    "meta-exif-prefix",
    "meta-exif-prefix-only",
    "meta-exif-seventeen",
    "meta-exif-two",
    "meta-flags-all-wrong",
    "meta-halted-after-exifs",
    "meta-riff-nested",
    "meta-riff-appended",
    "meta-riff-depth-three",
    "meta-iccp",
    "meta-xmp",
    "meta-xmp-nul-id",
    "meta-xmp-odd",
    "meta-xmp-two",
    "minimal",
    "misplaced-vp8x-1100",
    "no-vp8x-with-exif",
    "pad-missing-end",
    "pad-missing-middle",
    "pad-present",
    "short-11",
    "size-exact",
    "size-large",
    "size-odd",
    "size-small",
    "size-trailing",
    "size-zero",
    "tail-1-byte",
    "tail-7-bytes",
    "tail-partial-header",
    "vp8x-first-wins",
    "vp8x-full",
    "vp8x-misplaced",
    "vp8x-nine-bytes",
    "vp8x-three-bytes",
];

#[test]
fn webp_riff_target_is_declared_and_runs_in_ci() {
    let fuzz = read("fuzz/Cargo.toml");
    assert!(
        fuzz.contains("name = \"webp_riff\"") && fuzz.contains("fuzz_targets/webp_riff.rs"),
        "fuzz/Cargo.toml must declare the webp_riff bin"
    );
    assert!(root().join("fuzz/fuzz_targets/webp_riff.rs").is_file());
    assert!(root().join("fuzz/shared/webp_riff_invariants.rs").is_file());
    let target = read("fuzz/fuzz_targets/webp_riff.rs");
    assert!(target.contains("webp_riff_invariants::check"));
    assert!(read(".github/workflows/ci.yml").contains("png_chunks, webp_riff, heic_boxes]"));
    assert!(read("app.just").contains("png_chunks webp_riff heic_boxes\""));
}

#[test]
fn webp_riff_seeds_are_the_builders_byte_for_byte() {
    let dir = root().join("fuzz/seeds/webp_riff");
    let mut names: Vec<String> = fs::read_dir(&dir)
        .expect("webp_riff seeds")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let mut want: Vec<String> = WEBP_SEEDS.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(names, want, "the webp_riff seed set");
    let built = webp_shapes::seeds();
    assert_eq!(built.len(), WEBP_SEEDS.len());
    for (name, bytes) in built {
        let on_disk = fs::read(dir.join(name)).expect("seed");
        assert_eq!(on_disk, bytes, "seed {name} differs from its builder");
    }
}

#[test]
fn webp_harness_holds_on_every_seed_prefix_and_flip() {
    let dir = root().join("fuzz/seeds/webp_riff");
    for name in WEBP_SEEDS {
        let d = fs::read(dir.join(name)).expect("seed");
        webp_riff_invariants::check(&d);
        let step = (d.len() / 120).max(1);
        let mut i = 0;
        while i <= d.len() {
            webp_riff_invariants::check(&d[..i]);
            if i < d.len() {
                let mut m = d.clone();
                m[i] ^= 0xFF;
                webp_riff_invariants::check(&m);
            }
            i += step;
        }
    }
    webp_riff_invariants::check(&[]);
    // An 11-byte header is a fatal Truncated, not a panic.
    webp_riff_invariants::check(&webp_shapes::header(4)[..11]);
}

/// The walk model must go red when the observed answer is wrong: a control
/// first (the untouched answer passes), then the corruptions.
#[test]
fn webp_walk_model_red_proofs() {
    use std::panic::catch_unwind;

    let dir = root().join("fuzz/seeds/webp_riff");
    let red = |data: &[u8], tamper: fn(&mut webp_riff_invariants::Observed)| {
        let data = data.to_vec();
        catch_unwind(move || webp_riff_invariants::compare(&data, tamper)).is_err()
    };
    let full = fs::read(dir.join("vp8x-full")).expect("seed");
    let small = fs::read(dir.join("size-small")).expect("seed");
    let flags = fs::read(dir.join("flags-set-no-chunks")).expect("seed");

    // Controls: the untouched answers are accepted.
    assert!(!red(&full, |_| {}));
    assert!(!red(&small, |_| {}));
    assert!(!red(&flags, |_| {}));

    // A missed chunk.
    assert!(red(&full, |o| {
        o.chunks.pop();
    }));
    // A flipped VP8X flag bit.
    assert!(red(&full, |o| {
        if let Some(v) = o.vp8x.as_mut() {
            v.0 ^= 0x08;
        }
    }));
    // A chunk offset shifted by one.
    assert!(red(&full, |o| {
        o.chunks[0].0 += 1;
    }));
    // A dropped RiffSizeMismatch.
    assert!(red(&small, |o| {
        o.issues
            .retain(|i| !matches!(i.0, exif_core::Error::RiffSizeMismatch { .. }));
    }));
    // A missed end-of-walk flag issue on a shape that has them.
    assert!(red(&flags, |o| {
        o.issues.pop();
    }));
}

#[test]
fn webp_seeds_are_at_least_forty_and_metadata_seeds_are_pinned() {
    let dir = root().join("fuzz/seeds/webp_riff");
    assert!(WEBP_SEEDS.len() >= 40);
    let meta = webp_shapes::meta_seeds();
    assert!(meta.len() >= 12);
    for (name, bytes) in &meta {
        assert!(name.starts_with("meta-"), "{name}");
        assert!(WEBP_SEEDS.contains(name), "{name} is not pinned");
        assert_eq!(&fs::read(dir.join(name)).expect("seed"), bytes, "{name}");
        // Every metadata seed reads and the model accepts it.
        exif_core::webp::read(bytes).expect("meta seed reads");
        webp_riff_invariants::check(bytes);
    }
    let all = webp_shapes::seeds();
    assert_eq!(all.len(), WEBP_SEEDS.len());
    assert_eq!(all.len() - meta.len(), 37, "the walk seed count");
}

/// SPEC-034 carried gap (d): the model is compared with the library on EVERY
/// committed seed (walk seeds too, not only the `meta-` ones).
#[test]
fn webp_model_runs_on_every_walk_seed() {
    let dir = root().join("fuzz/seeds/webp_riff");
    let mut walk = 0;
    for name in WEBP_SEEDS {
        let d = fs::read(dir.join(name)).expect("seed");
        webp_riff_invariants::compare(&d, |_| {});
        if !name.starts_with("meta-") {
            walk += 1;
        }
    }
    assert_eq!(walk, 37, "the walk seeds the model ran on");
}

/// The extraction half of the model must go red when the observed answer is
/// wrong: controls first, then a missed block, a region offset shifted by one,
/// a dropped extraction issue and a missed region.
#[test]
fn webp_metadata_model_red_proofs() {
    use std::panic::catch_unwind;

    let dir = root().join("fuzz/seeds/webp_riff");
    let red = |data: &[u8], tamper: fn(&mut webp_riff_invariants::Observed)| {
        let data = data.to_vec();
        catch_unwind(move || webp_riff_invariants::compare(&data, tamper)).is_err()
    };
    let rich = fs::read(dir.join("meta-all-three")).expect("seed");
    let two = fs::read(dir.join("meta-exif-two")).expect("seed");
    let prefix = fs::read(dir.join("meta-exif-prefix")).expect("seed");
    let halted = fs::read(dir.join("meta-halted-after-exifs")).expect("seed");

    assert!(!red(&rich, |_| {}));
    assert!(!red(&two, |_| {}));
    assert!(!red(&prefix, |_| {}));
    assert!(!red(&halted, |_| {}));

    // A region offset shifted by one.
    assert!(red(&rich, |o| {
        o.regions[0].1 += 1;
    }));
    // A missed region (and a flipped region variant).
    assert!(red(&rich, |o| {
        o.regions.pop();
    }));
    assert!(red(&rich, |o| {
        o.regions[0].0 ^= 1;
    }));
    // A missed Exif block, and a shifted tiff_at.
    assert!(red(&two, |o| {
        o.blocks.pop();
    }));
    assert!(red(&prefix, |o| {
        o.blocks[0].1 -= 1;
    }));
    // A dropped extraction issue (ExtraExif) and a dropped ImproperExifHeader.
    assert!(red(&two, |o| {
        o.issues.pop();
    }));
    assert!(red(&prefix, |o| {
        o.issues.pop();
    }));
    // A halt that let an extraction issue through: the halted shape has only
    // the walk's own issue, so one more is wrong.
    assert!(red(&halted, |o| {
        o.issues.push((exif_core::Error::MetadataWithoutVp8x, 12));
    }));
}

// ── SPEC-037: the `rewrite_png` target (the PNG strip writer, DEC-021) ───────

include!("../fuzz/shared/rewrite_png_invariants.rs");

/// The committed `rewrite_png` seed count, pinned: 51 shapes under eight policy
/// bytes (all five presets, three customs), three shapes under seven more and a
/// mask each, SPEC-033's `Rights` seed, two degenerate seeds, and the
/// SPEC-039 smoke crash (a `Model` text keyword, DEC-020 amendment 2026-11-24).
const REWRITE_PNG_SEEDS: usize = 436;

fn rewrite_png_seed_files() -> Vec<(String, Vec<u8>)> {
    let dir = root().join("fuzz/seeds/rewrite_png");
    let mut v: Vec<(String, Vec<u8>)> = fs::read_dir(&dir)
        .expect("read rewrite_png seeds")
        .map(|e| {
            let p = e.unwrap().path();
            (
                p.file_name().unwrap().to_string_lossy().into_owned(),
                fs::read(&p).unwrap(),
            )
        })
        .collect();
    v.sort();
    v
}

/// A big-endian TIFF with Make, Orientation and a GPS IFD (latitude), 104 bytes.
fn png_exif_gps() -> Vec<u8> {
    let mut d = b"MM\x00\x2A\x00\x00\x00\x08".to_vec();
    d.extend_from_slice(&[0, 3]);
    d.extend_from_slice(&[0x01, 0x0F, 0, 2, 0, 0, 0, 4]);
    d.extend_from_slice(b"abc\0");
    d.extend_from_slice(&[0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 1, 0, 0]);
    d.extend_from_slice(&[0x88, 0x25, 0, 4, 0, 0, 0, 1, 0, 0, 0, 50]);
    d.extend_from_slice(&[0, 0, 0, 0]);
    d.extend_from_slice(&[0, 2]);
    d.extend_from_slice(&[0, 1, 0, 2, 0, 0, 0, 2, b'N', 0, 0, 0]);
    d.extend_from_slice(&[0, 2, 0, 5, 0, 0, 0, 3, 0, 0, 0, 80]);
    d.extend_from_slice(&[0, 0, 0, 0]);
    for (n, den) in [(51u32, 1u32), (30, 1), (0, 1)] {
        d.extend_from_slice(&n.to_be_bytes());
        d.extend_from_slice(&den.to_be_bytes());
    }
    d
}

/// Degenerate inputs the policy byte can be put in front of.
fn rewrite_png_degenerate() -> Vec<Vec<u8>> {
    let sig = png_shapes::SIG.to_vec();
    let mut many = png_shapes::png(&[png_shapes::ihdr()]);
    for _ in 0..70_000 {
        many.extend_from_slice(&png_shapes::chunk(b"abCd", b""));
    }
    let mut bad_crcs = png_shapes::png(&[png_shapes::ihdr()]);
    bad_crcs.extend_from_slice(&png_shapes::bad_crc_texts(1100));
    bad_crcs.extend_from_slice(&png_shapes::idat());
    bad_crcs.extend_from_slice(&png_shapes::iend());
    let base = png_shapes::png(&[png_shapes::ihdr(), png_shapes::idat(), png_shapes::iend()]);
    let mut trailer = base.clone();
    for _ in 0..4100 {
        trailer.extend_from_slice(&png_shapes::text(b"Title", b"x"));
    }
    let mut trailer_cap = base;
    for _ in 0..4096 {
        trailer_cap.extend_from_slice(&png_shapes::chunk(b"abCd", b""));
    }
    vec![
        sig.clone(),
        [sig.clone(), vec![0, 0, 0]].concat(),
        [sig.clone(), vec![0, 0, 0, 0, b'I', b'E', b'N', b'D']].concat(),
        [sig.clone(), vec![0xFF; 12]].concat(),
        [
            sig,
            vec![0x7F, 0xFF, 0xFF, 0xFF, b'e', b'X', b'I', b'f', 0, 0, 0, 0],
        ]
        .concat(),
        many,
        bad_crcs,
        trailer,
        trailer_cap,
    ]
}

#[test]
fn rewrite_png_harness_holds_on_every_seed_and_every_policy_byte() {
    let seeds = rewrite_png_seed_files();
    assert_eq!(seeds.len(), REWRITE_PNG_SEEDS, "the rewrite_png seed set");
    for (_, data) in &seeds {
        // The seed as committed, and with every policy byte in front of it.
        rewrite_png_invariants::check(data);
        let (_, png) = rewrite_png_invariants::decode(data);
        for head in 0u8..=17 {
            let mut v = vec![head, 0x08, 0x40];
            v.extend_from_slice(png);
            rewrite_png_invariants::check(&v);
        }
    }
    for d in rewrite_png_degenerate() {
        for head in 0u8..=17 {
            let mut v = vec![head, 0xFF, 0x7F];
            v.extend_from_slice(&d);
            rewrite_png_invariants::check(&v);
        }
        // Every custom set of the 16 single categories.
        for bit in 0..16u16 {
            let m = (1u16 << bit).to_le_bytes();
            let mut v = vec![6, m[0], m[1]];
            v.extend_from_slice(&d);
            rewrite_png_invariants::check(&v);
        }
    }
    rewrite_png_invariants::check(&[]);
    rewrite_png_invariants::check(&[6]);
    // Truncations of a rich seed: every prefix is a refusal or a strip, never a
    // panic, and always agrees with the prediction.
    let rich = &seeds
        .iter()
        .find(|(n, _)| n == "everything-kitchen-sink-everywhere")
        .expect("a seed")
        .1;
    for cut in (1..rich.len()).step_by(7) {
        rewrite_png_invariants::check(&rich[..cut]);
    }
}

#[test]
fn rewrite_png_seeds_are_committed_and_cover_every_rule_and_refusal() {
    let seeds = rewrite_png_seed_files();
    let names: Vec<&str> = seeds.iter().map(|(n, _)| n.as_str()).collect();
    // One seed per DEC-021 rule (and per spelling), under the eight policy bytes.
    let rules = [
        "text-authorship",
        "text-timestamps",
        "text-software",
        "text-freetext",
        "text-compressed",
        "xmp-itxt",
        "xmp-text",
        "xmp-tagged-is-text",
        "text-unlocated",
        "iccp",
        "iccp-empty-and-unlocated",
        "time",
        "jumbf",
        "exif-gps",
        "exif-make",
        "exif-unparseable",
        "exif-three-places",
        "exif-and-text",
        "raw-profile-text",
        "raw-profile-ztxt-itxt",
        "raw-profile-ztxt-method-only",
        "exif-icc-entry",
        "raw-wrong-case-is-text",
        "carrier-zxif",
        "carrier-txmp",
        "carrier-meta-seal",
        "carrier-case-folding",
        "other-dsig",
        "other-gifx",
        "structure",
        "after-idat",
        "after-iend",
        "after-iend-exif",
        "after-iend-icc-xmp",
        "after-iend-carriers",
        "trailer-bytes",
        "trailer-chunk-and-bytes",
        "empty-chunks",
        "bad-crc-kept",
        "bad-crc-exif-edit",
        "walk-chunk-past-end",
        "walk-halted-mid",
        "walk-bad-length",
        "walk-no-iend",
        "walk-stub-11-bytes",
        "signature-only",
        "kitchen-sink",
        "kitchen-sink-trailer",
        "kitchen-sink-everywhere",
    ];
    for rule in rules {
        for label in [
            "everything",
            "all",
            "gps",
            "other-segment",
            "icc",
            "gps-only",
        ] {
            assert!(
                names.contains(&format!("{label}-{rule}").as_str()),
                "{label}-{rule}"
            );
        }
    }
    // Every policy byte leads at least one seed.
    let heads: std::collections::BTreeSet<u8> = seeds
        .iter()
        .filter_map(|(_, d)| d.first().copied())
        .collect();
    for h in 0u8..=16 {
        assert!(heads.contains(&h), "no seed starts with policy byte {h}");
    }
    // The refusal classes and the edit are all reached by a committed seed.
    let class = |name: &str| -> String {
        let (_, d) = seeds.iter().find(|(n, _)| n == name).expect("a seed");
        let (policy, png) = rewrite_png_invariants::decode(d);
        match exif_core::strip(png, policy) {
            Ok(s) if s.patches().is_empty() => "ok".into(),
            Ok(_) => "ok-patched".into(),
            Err(exif_core::StripError::Unstrippable { reason, .. }) => {
                format!("unstrippable {reason:?}")
            }
            Err(exif_core::StripError::Overlap { .. }) => "overlap".into(),
            Err(exif_core::StripError::Uneditable { .. }) => "uneditable".into(),
            Err(e) => format!("other {e:?}"),
        }
    };
    assert_eq!(
        class("gps-walk-chunk-past-end"),
        "unstrippable ChunkPastEnd"
    );
    assert_eq!(class("gps-walk-halted-mid"), "unstrippable ChunkPastEnd");
    assert_eq!(
        class("gps-walk-bad-length"),
        "unstrippable BadSegmentLength"
    );
    assert_eq!(class("other-segment-after-iend-exif"), "overlap");
    assert_eq!(class("other-segment-after-iend-icc-xmp"), "overlap");
    assert_eq!(class("gps-only-exif-gps"), "ok-patched");
    assert_eq!(class("gps-only-bad-crc-exif-edit"), "ok-patched");
    assert_eq!(class("everything-exif-gps"), "ok");
    assert_eq!(class("everything-kitchen-sink-everywhere"), "ok");
    assert_eq!(class("gps-walk-no-iend"), "ok");
    assert_eq!(class("everything-signature-only"), "ok");
}

/// A plant: a wrong answer put into the library's flattened answer for `input`
/// under the policy bytes `head`, which the named guard must reject. `apply`
/// also gets the input, for the plants that leave bytes the library cut.
struct PngPlant {
    name: &'static str,
    input: &'static str,
    head: &'static [u8],
    guard: rewrite_png_invariants::Guard,
    apply: fn(&mut rewrite_png_invariants::Facts, &[u8]),
}

fn png_plant_input(name: &str) -> Vec<u8> {
    use png_shapes::{chunk, exif_chunk, iccp, idat, iend, ihdr, png, text};
    let gps = png_exif_gps();
    match name {
        // Text, a profile, a time, a carrier, a raw profile, an opaque chunk and
        // structure, no trailer.
        "sink" => png(&[
            ihdr(),
            text(b"Author", b"x"),
            text(b"Title", b"y"),
            iccp(b"n", 0, b"zz"),
            chunk(b"tIME", &[7, 228, 1, 2, 3, 4, 5]),
            chunk(b"zxIf", b"carrier"),
            png_shapes::raw_profile("exif", b"x"),
            chunk(b"dSIG", b"d"),
            chunk(b"pHYs", &[0; 9]),
            idat(),
            iend(),
        ]),
        // An `eXIf` chunk a Gps-only policy edits in place.
        "exif-edit" => png(&[ihdr(), exif_chunk(&gps), idat(), iend()]),
        // A chunk past the end of the input.
        "past-end" => {
            let mut v = png(&[ihdr(), text(b"Author", b"x"), idat()]);
            v.extend_from_slice(&[0, 0, 3, 0xE8, b't', b'E', b'X', b't', 1, 2]);
            v
        }
        // An `eXIf` chunk after `IEND`: `OtherSegment` alone would cut it.
        "trailer-exif" => png(&[ihdr(), idat(), iend(), exif_chunk(&gps)]),
        "ok" => png(&[ihdr(), text(b"Author", b"x"), idat(), iend()]),
        other => panic!("no plant input {other}"),
    }
}

fn png_ok(f: &mut rewrite_png_invariants::Facts) -> &mut rewrite_png_invariants::OkFacts {
    f.result.as_mut().expect("an Ok answer")
}

fn png_out(f: &mut rewrite_png_invariants::Facts) -> &mut rewrite_png_invariants::OutFacts {
    f.out.as_mut().expect("output facts")
}

/// The output range of the first `eXIf` chunk of `bytes`.
fn png_exif_range(bytes: &[u8]) -> std::ops::Range<usize> {
    let at = bytes
        .windows(4)
        .position(|w| w == b"eXIf")
        .expect("an eXIf")
        - 4;
    let len = u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as usize;
    at..at + len + 12
}

fn rewrite_png_plants() -> Vec<PngPlant> {
    use rewrite_png_invariants::{ErrFact, Guard};
    vec![
        // Prediction: a writer that leaves a removed chunk, one that cuts a
        // kept chunk, one that changes a kept byte (both directions).
        PngPlant {
            name: "a writer that leaves every removed chunk",
            input: "sink",
            head: &[4],
            guard: Guard::Prediction,
            apply: |f, input| png_ok(f).bytes = input.to_vec(),
        },
        PngPlant {
            name: "a writer that cuts a kept chunk (IEND)",
            input: "sink",
            head: &[4],
            guard: Guard::Prediction,
            apply: |f, _| {
                let b = &mut png_ok(f).bytes;
                b.truncate(b.len() - 12);
            },
        },
        PngPlant {
            name: "a kept byte is changed",
            input: "sink",
            head: &[4],
            guard: Guard::Prediction,
            apply: |f, _| {
                let b = &mut png_ok(f).bytes;
                let last = b.len() - 1;
                b[last] ^= 1;
            },
        },
        PngPlant {
            name: "an Ok answer where a refusal is predicted",
            input: "past-end",
            head: &[0],
            guard: Guard::Prediction,
            apply: |f, input| {
                f.result = Ok(rewrite_png_invariants::OkFacts {
                    bytes: input.to_vec(),
                    removals: vec![],
                    patches: vec![],
                });
            },
        },
        // Records.
        PngPlant {
            name: "a removal record is one byte too long",
            input: "sink",
            head: &[4],
            guard: Guard::Records,
            apply: |f, _| png_ok(f).removals[0].len += 1,
        },
        PngPlant {
            name: "a removal record is missing",
            input: "sink",
            head: &[4],
            guard: Guard::Records,
            apply: |f, _| {
                png_ok(f).removals.pop();
            },
        },
        PngPlant {
            name: "a removal is recorded under the wrong kind",
            input: "sink",
            head: &[4],
            guard: Guard::Records,
            apply: |f, _| png_ok(f).removals[0].kind = "other-chunk",
        },
        PngPlant {
            name: "a patch outside any eXIf chunk",
            input: "exif-edit",
            head: &[11],
            guard: Guard::Records,
            apply: |f, _| png_ok(f).patches.push((0, 4)),
        },
        // Length.
        PngPlant {
            name: "an output longer than the input",
            input: "sink",
            head: &[4],
            guard: Guard::Length,
            apply: |f, input| png_ok(f).bytes.resize(input.len() + 1, 0),
        },
        PngPlant {
            name: "removals dropped though the output is shorter",
            input: "sink",
            head: &[4],
            guard: Guard::Length,
            apply: |f, _| png_ok(f).removals.clear(),
        },
        // RemovedCategories.
        PngPlant {
            name: "the output still has a GPS finding",
            input: "exif-edit",
            head: &[0],
            guard: Guard::RemovedCategories,
            apply: |f, _| png_out(f).categories.push(exif_core::audit::Category::Gps),
        },
        PngPlant {
            name: "the output still has free text",
            input: "sink",
            head: &[4],
            guard: Guard::RemovedCategories,
            apply: |f, _| {
                png_out(f)
                    .categories
                    .push(exif_core::audit::Category::FreeText)
            },
        },
        // KeptFindings.
        PngPlant {
            name: "a kept category gained a finding",
            input: "sink",
            head: &[0],
            guard: Guard::KeptFindings,
            apply: |f, _| {
                let o = png_out(f);
                if let Some(v) = o.kept_out.as_mut() {
                    v[0].1 += 1;
                }
            },
        },
        PngPlant {
            name: "a kept category lost its findings",
            input: "sink",
            head: &[0],
            guard: Guard::KeptFindings,
            apply: |f, _| png_out(f).kept_out = Some(vec![]),
        },
        // EditedCrc.
        PngPlant {
            name: "an edited eXIf chunk with a wrong CRC",
            input: "exif-edit",
            head: &[11],
            guard: Guard::EditedCrc,
            apply: |f, _| {
                let b = &mut png_ok(f).bytes;
                let r = png_exif_range(b);
                b[r.end - 1] ^= 0xFF;
            },
        },
        PngPlant {
            name: "an edited eXIf chunk whose data changed but not its CRC",
            input: "exif-edit",
            head: &[11],
            guard: Guard::EditedCrc,
            apply: |f, _| {
                let b = &mut png_ok(f).bytes;
                let r = png_exif_range(b);
                b[r.start + 9] ^= 0xFF;
            },
        },
        // NoCarrierLeft.
        PngPlant {
            name: "the carriers are left under Everything",
            input: "sink",
            head: &[4],
            guard: Guard::NoCarrierLeft,
            apply: |f, input| png_ok(f).bytes = input.to_vec(),
        },
        PngPlant {
            name: "the carriers are left under OtherSegment alone",
            input: "sink",
            head: &[8],
            guard: Guard::NoCarrierLeft,
            apply: |f, input| png_ok(f).bytes = input.to_vec(),
        },
        // Idempotent, Deterministic.
        PngPlant {
            name: "stripping the output removes more",
            input: "sink",
            head: &[4],
            guard: Guard::Idempotent,
            apply: |f, _| png_out(f).idempotent = false,
        },
        PngPlant {
            name: "stripping the output removes more (patch case)",
            input: "exif-edit",
            head: &[11],
            guard: Guard::Idempotent,
            apply: |f, _| png_out(f).idempotent = false,
        },
        PngPlant {
            name: "the second strip differs",
            input: "sink",
            head: &[4],
            guard: Guard::Deterministic,
            apply: |f, _| f.deterministic = false,
        },
        PngPlant {
            name: "the second strip differs (refusal)",
            input: "past-end",
            head: &[0],
            guard: Guard::Deterministic,
            apply: |f, _| f.deterministic = false,
        },
        // ErrClass.
        PngPlant {
            name: "the wrong walk reason",
            input: "past-end",
            head: &[0],
            guard: Guard::ErrClass,
            apply: |f, _| f.result = Err(ErrFact::Unstrippable("bad-length", 0)),
        },
        PngPlant {
            name: "the right reason at another offset",
            input: "past-end",
            head: &[0],
            guard: Guard::ErrClass,
            apply: |f, _| match &mut f.result {
                Err(ErrFact::Unstrippable(_, o)) => *o += 1,
                other => panic!("{other:?}"),
            },
        },
        PngPlant {
            name: "Overlap at another offset",
            input: "trailer-exif",
            head: &[8],
            guard: Guard::ErrClass,
            apply: |f, _| match &mut f.result {
                Err(ErrFact::Overlap(o)) => *o += 1,
                other => panic!("{other:?}"),
            },
        },
        PngPlant {
            name: "an Overlap where the strip is fine",
            input: "ok",
            head: &[8],
            guard: Guard::ErrClass,
            apply: |f, _| f.result = Err(ErrFact::Overlap(0)),
        },
        PngPlant {
            name: "Uneditable where no entry edit is needed",
            input: "ok",
            head: &[4],
            guard: Guard::ErrClass,
            apply: |f, _| f.result = Err(ErrFact::Uneditable("block-not-clean", 0)),
        },
        // VerifyAllowed.
        PngPlant {
            name: "VerifyFailed on a clean file",
            input: "sink",
            head: &[4],
            guard: Guard::VerifyAllowed,
            apply: |f, _| f.result = Err(ErrFact::VerifyFailed("verify")),
        },
        PngPlant {
            name: "VerifyFailed on a refusal",
            input: "past-end",
            head: &[0],
            guard: Guard::VerifyAllowed,
            apply: |f, _| f.result = Err(ErrFact::VerifyFailed("verify")),
        },
    ]
}

#[test]
fn each_rewrite_png_guard_goes_red_when_planted() {
    let plants = rewrite_png_plants();
    for g in rewrite_png_invariants::GUARDS {
        let n = plants.iter().filter(|p| p.guard == g).count();
        assert!(n >= 2, "{g:?} has {n} plants");
    }
    for p in &plants {
        let input = png_plant_input(p.input);
        let mut seed = p.head.to_vec();
        seed.extend_from_slice(&input);
        let (policy, png) = rewrite_png_invariants::decode(&seed);
        let spec = policy.spec();
        let pred = rewrite_png_invariants::predict(png, spec);
        let good = rewrite_png_invariants::facts(png, policy);
        // CONTROL: the unplanted answer satisfies every guard.
        let control = rewrite_png_invariants::failures(png, spec, &good, &pred);
        assert!(control.is_empty(), "{}: control: {control:?}", p.name);
        let mut bad = good.clone();
        (p.apply)(&mut bad, png);
        assert_ne!(bad, good, "{}: the plant changed nothing", p.name);
        // The guard rejects the plant, run alone.
        assert!(
            !rewrite_png_invariants::holds(p.guard, png, spec, &bad, &pred),
            "{}: guard {:?} did not reject the planted bug",
            p.name,
            p.guard
        );
    }
}

#[test]
fn the_rewrite_png_prediction_is_the_library_answer_on_the_plant_inputs() {
    // The naive stripper predicts the exact bytes (outside an edited chunk) and
    // the exact refusal, so a guard is not red merely because it is constant.
    let sink = png_plant_input("sink");
    let spec = exif_core::StripPolicy::Everything.spec();
    match rewrite_png_invariants::predict(&sink, spec) {
        rewrite_png_invariants::Pred::Ok {
            bytes, removals, ..
        } => {
            let got = exif_core::strip(&sink, exif_core::StripPolicy::Everything).unwrap();
            assert_eq!(got.bytes(), &bytes[..]);
            assert_eq!(removals.len(), got.removals().len());
            assert!(bytes.len() < sink.len());
        }
        other => panic!("{other:?}"),
    }
    let past = png_plant_input("past-end");
    assert!(matches!(
        rewrite_png_invariants::predict(&past, spec),
        rewrite_png_invariants::Pred::Unstrippable("chunk-past-end", _)
    ));
    let trailer = png_plant_input("trailer-exif");
    let other = exif_core::StripPolicy::Custom(
        exif_core::StripSpec::none().include(exif_core::audit::Category::OtherSegment),
    )
    .spec();
    assert!(matches!(
        rewrite_png_invariants::predict(&trailer, other),
        rewrite_png_invariants::Pred::Overlap(_)
    ));
}

#[test]
fn rewrite_png_target_is_declared_and_runs_in_ci() {
    let fuzz = read("fuzz/Cargo.toml");
    assert!(
        fuzz.contains("name = \"rewrite_png\"") && fuzz.contains("fuzz_targets/rewrite_png.rs"),
        "fuzz/Cargo.toml must declare the rewrite_png bin"
    );
    assert!(root().join("fuzz/fuzz_targets/rewrite_png.rs").is_file());
    let target = read("fuzz/fuzz_targets/rewrite_png.rs");
    assert!(target.contains("rewrite_png_invariants::check"));
    assert!(target.contains("../shared/rewrite_png_invariants.rs"));
    assert!(root()
        .join("fuzz/shared/rewrite_png_invariants.rs")
        .is_file());
    assert!(read(".github/workflows/ci.yml")
        .contains("rewrite_tiff, rewrite_png, rewrite_webp, exif_block, audit,"));
    assert!(read("app.just").contains("rewrite_tiff rewrite_png rewrite_webp exif_block audit"));
    let readme = read("README.md");
    assert!(readme.contains("thirteen fuzz targets"));
    assert!(readme.contains("rewrite_tiff, rewrite_png, rewrite_webp, exif_block, audit"));
    // Thirteen bins in all (twelve, and `heic_boxes` from SPEC-060).
    assert_eq!(fuzz.matches("[[bin]]").count(), 13);
}

/// The harness is independent of the writer: no line of code names its module
/// or its helpers.
#[test]
fn the_rewrite_png_harness_does_not_read_the_writer() {
    let h = read("fuzz/shared/rewrite_png_invariants.rs");
    for needle in [
        "write::png",
        "src/write/png",
        "plan_block",
        "exif10",
        "removes_carriers",
    ] {
        let uses = h
            .lines()
            .filter(|l| !l.trim_start().starts_with("//") && l.contains(needle))
            .count();
        assert_eq!(uses, 0, "{needle}");
    }
}

// ── SPEC-038: the `rewrite_webp` target (the WebP strip writer, DEC-022) ─────

#[path = "support/webp_carriers.rs"]
mod webp_carriers;

include!("../fuzz/shared/rewrite_webp_invariants.rs");

/// The committed `rewrite_webp` seed count, pinned: 66 shapes under eight
/// policy bytes (all five presets, three customs), three shapes under seven
/// more and a mask each, and two degenerate seeds.
const REWRITE_WEBP_SEEDS: usize = 594;

fn rewrite_webp_seed_files() -> Vec<(String, Vec<u8>)> {
    let dir = root().join("fuzz/seeds/rewrite_webp");
    let mut v: Vec<(String, Vec<u8>)> = fs::read_dir(&dir)
        .expect("read rewrite_webp seeds")
        .map(|e| {
            let p = e.unwrap().path();
            (
                p.file_name().unwrap().to_string_lossy().into_owned(),
                fs::read(&p).unwrap(),
            )
        })
        .collect();
    v.sort();
    v
}

/// Degenerate inputs the policy byte can be put in front of: huge chunk counts,
/// chunk lengths 0xFFFFFFFF, many issues, many `EXIF` chunks.
fn rewrite_webp_degenerate() -> Vec<Vec<u8>> {
    use webp_shapes::{chunk, exif_chunk, header, raw_chunk, riff, vp8l, vp8x};
    let tiff = png_exif_gps();
    // More chunks than the walk records (65 536), and exactly the cap.
    let many = |n: usize| {
        let mut d = riff(&[vp8l()]);
        for _ in 0..n {
            d.extend_from_slice(&chunk(b"abCd", b""));
        }
        d
    };
    let mut misplaced = riff(&webp_shapes::misplaced_vp8x(2000));
    misplaced.extend_from_slice(&chunk(b"LIST", b""));
    let mut forty_exif: Vec<Vec<u8>> = vec![vp8x(0x08, 1, 1)];
    forty_exif.extend((0..40).map(|_| exif_chunk(&tiff)));
    let mut sig = header(4);
    sig.extend_from_slice(&raw_chunk(b"LIST", 0xFFFF_FFFF, b""));
    let mut sig_big = header(4);
    sig_big.extend_from_slice(&raw_chunk(b"EXIF", 0x8000_0000, b"x"));
    let mut sig_max_minus = header(4);
    sig_max_minus.extend_from_slice(&raw_chunk(b"XMP ", 0xFFFF_FFF8, b""));
    vec![
        header(4),
        header(4)[..11].to_vec(),
        sig,
        sig_big,
        sig_max_minus,
        [header(4), vec![0xFF; 12]].concat(),
        [header(4), vec![0; 7]].concat(),
        many(65_535),
        many(65_536),
        many(70_000),
        misplaced,
        riff(&forty_exif),
    ]
}

#[test]
fn rewrite_webp_harness_holds_on_every_seed_and_every_policy_byte() {
    let seeds = rewrite_webp_seed_files();
    assert_eq!(seeds.len(), REWRITE_WEBP_SEEDS, "the rewrite_webp seed set");
    for (_, data) in &seeds {
        // The seed as committed, and with every policy byte in front of it.
        rewrite_webp_invariants::check(data);
        let (_, webp) = rewrite_webp_invariants::decode(data);
        for head in 0u8..=17 {
            let mut v = vec![head, 0x08, 0x40];
            v.extend_from_slice(webp);
            rewrite_webp_invariants::check(&v);
        }
    }
    for d in rewrite_webp_degenerate() {
        for head in 0u8..=17 {
            let mut v = vec![head, 0xFF, 0x7F];
            v.extend_from_slice(&d);
            rewrite_webp_invariants::check(&v);
        }
        // Every custom set of the 16 single categories.
        for bit in 0..16u16 {
            let m = (1u16 << bit).to_le_bytes();
            let mut v = vec![6, m[0], m[1]];
            v.extend_from_slice(&d);
            rewrite_webp_invariants::check(&v);
        }
    }
    rewrite_webp_invariants::check(&[]);
    rewrite_webp_invariants::check(&[6]);
    // Prefix truncations of the rich seeds: every prefix is a refusal or a
    // strip, never a panic, and always agrees with the prediction, under every
    // preset.
    for name in ["kitchen-sink-everywhere", "kitchen-sink-pii", "every-row"] {
        let rich = &seeds
            .iter()
            .find(|(n, _)| n == &format!("everything-{name}"))
            .expect("a seed")
            .1[1..];
        for cut in (1..rich.len()).step_by(5) {
            for head in 0u8..=4 {
                let mut v = vec![head];
                v.extend_from_slice(&rich[..cut]);
                rewrite_webp_invariants::check(&v);
            }
        }
    }
}

#[test]
fn rewrite_webp_seeds_are_committed_and_cover_every_rule_and_refusal() {
    let seeds = rewrite_webp_seed_files();
    let names: Vec<&str> = seeds.iter().map(|(n, _)| n.as_str()).collect();
    // One seed per DEC-022 rule, under the eight policy bytes.
    let rules = [
        "exif-gps",
        "exif-gps-prefix",
        "exif-make",
        "exif-make-prefix",
        "exif-pii",
        "exif-no-entries",
        "exif-unparseable",
        "exif-empty-chunk",
        "exif-three-places",
        "exif-sixteen",
        "exif-seventeen",
        "xmp",
        "xmp-nul-id",
        "xmp-two",
        "xmp-empty",
        "iccp",
        "iccp-empty",
        "all-three",
        "carrier-list-info",
        "carrier-list-adtl",
        "carrier-idit",
        "carrier-junk-text",
        "carrier-junk-not-text",
        "carrier-junq",
        "carrier-xml",
        "carrier-audio",
        "carrier-id3",
        "carrier-gps",
        "c2pa",
        "other-chunks",
        "not-metadata",
        "wrong-case-kept",
        "case-spellings-kept",
        "carrier-before-image",
        "carrier-beyond-declared",
        "carrier-after-null-chunk",
        "empty-chunks",
        "size-too-small",
        "size-too-large",
        "size-zero",
        "size-ends-inside-removed-chunk",
        "size-odd",
        "flags-unset-with-chunks",
        "flags-set-no-chunks",
        "flags-mixed",
        "flags-only-xmp-set",
        "animated",
        "vp8x-nine-bytes",
        "vp8x-after-carrier",
        "vp8x-twice",
        "no-vp8x-with-metadata",
        "pad-missing-last",
        "pad-missing-middle",
        "trailing-bytes-1",
        "trailing-bytes-7",
        "walk-chunk-past-end",
        "walk-tail-8-garbage",
        "walk-length-ffffffff",
        "walk-halted-mid",
        "walk-too-many-issues",
        "walk-stub",
        "walk-stub-11-bytes",
        "every-row",
        "kitchen-sink",
        "kitchen-sink-pii",
        "kitchen-sink-everywhere",
    ];
    assert_eq!(rules.len(), 66);
    for rule in rules {
        for label in [
            "everything",
            "gps-and-device",
            "all-pii",
            "all",
            "gps",
            "other-segment",
            "icc",
            "gps-only",
        ] {
            assert!(
                names.contains(&format!("{label}-{rule}").as_str()),
                "{label}-{rule}"
            );
        }
    }
    // Every policy byte leads at least one seed.
    let heads: std::collections::BTreeSet<u8> = seeds
        .iter()
        .filter_map(|(_, d)| d.first().copied())
        .collect();
    for h in 0u8..=16 {
        assert!(heads.contains(&h), "no seed starts with policy byte {h}");
    }
    // The refusal classes and the edit are all reached by a committed seed.
    let class = |name: &str| -> String {
        let (_, d) = seeds.iter().find(|(n, _)| n == name).expect("a seed");
        let (policy, webp) = rewrite_webp_invariants::decode(d);
        match exif_core::strip(webp, policy) {
            Ok(s) if s.patches().is_empty() => "ok".into(),
            Ok(s)
                if s.patches().iter().any(|p| {
                    !matches!(
                        p.kind,
                        exif_core::write::PatchKind::RiffSize
                            | exif_core::write::PatchKind::Vp8xFlags
                    )
                }) =>
            {
                "ok-edited".into()
            }
            Ok(_) => "ok-patched".into(),
            Err(exif_core::StripError::Unstrippable { reason, .. }) => {
                format!("unstrippable {reason:?}")
            }
            Err(exif_core::StripError::Overlap { .. }) => "overlap".into(),
            Err(exif_core::StripError::Uneditable { reason, .. }) => {
                format!("uneditable {reason:?}")
            }
            Err(e) => format!("other {e:?}"),
        }
    };
    assert_eq!(
        class("gps-walk-chunk-past-end"),
        "unstrippable ChunkPastEnd"
    );
    assert_eq!(class("gps-walk-halted-mid"), "unstrippable ChunkPastEnd");
    assert_eq!(
        class("gps-walk-length-ffffffff"),
        "unstrippable ChunkPastEnd"
    );
    assert_eq!(
        class("gps-walk-tail-8-garbage"),
        "unstrippable ChunkPastEnd"
    );
    assert_eq!(
        class("gps-walk-too-many-issues"),
        "unstrippable TooManyIssues"
    );
    assert_eq!(
        class("gps-only-exif-seventeen"),
        "uneditable TooManyExifSegments"
    );
    assert_eq!(
        class("gps-only-exif-unparseable"),
        "uneditable BlockNotClean"
    );
    assert_eq!(class("gps-only-exif-gps"), "ok-edited");
    assert_eq!(class("gps-only-flags-mixed"), "ok");
    assert_eq!(class("icc-flags-mixed"), "ok-patched");
    assert_eq!(class("everything-exif-gps"), "ok-patched");
    assert_eq!(class("everything-kitchen-sink-everywhere"), "ok-patched");
    assert_eq!(class("everything-walk-stub"), "ok");
    assert_eq!(class("everything-trailing-bytes-7"), "ok-patched");
}

/// The harness table is the measured data, row by row: a wrong measurement
/// shows here as a diff against the recorded facts, not as two copies agreeing.
#[test]
fn the_rewrite_webp_carrier_table_is_the_measured_table() {
    use rewrite_webp_invariants::{class_of, Class, TABLE};
    // Every measured row (but `JUNK`, a rule of its own) is a harness row of
    // the class its region and category record, and no harness row is extra.
    let want = |region: &str| match region {
        "carrier" => Class::Carrier,
        "other_chunk" => Class::Other,
        "jumbf" | "c2pa" => Class::Jumbf,
        other => panic!("region {other}"),
    };
    let mut seen = 0usize;
    for row in webp_carriers::ROWS {
        if &row.code == b"JUNK" {
            assert_eq!(row.region, "carrier");
            continue;
        }
        let harness = TABLE
            .iter()
            .find(|(c, _)| *c == row.code)
            .unwrap_or_else(|| panic!("no harness row for {:?}", row.code));
        assert_eq!(harness.1, want(row.region), "{:?}", row.code);
        // The category the row is located under: only C2PA is not `OtherSegment`.
        assert_eq!(
            row.category == "jumbf",
            harness.1 == Class::Jumbf,
            "{:?}",
            row.code
        );
        // The measured payload is classed the same way.
        let data = webp_carriers::payload(row.payload);
        assert_eq!(class_of(&row.code, &data), Some(harness.1));
        seen += 1;
    }
    assert_eq!(seen, TABLE.len(), "a harness row with no measured row");
    assert_eq!(webp_carriers::ROWS.len(), TABLE.len() + 1);
    // Case: no spelling other than the exact code (and the other measured
    // rows, `ID3 ` and `id3 `) is a chunk with a rule, whatever its data.
    for row in webp_carriers::ROWS {
        for s in webp_carriers::spellings(row.code) {
            if s == row.code || webp_carriers::ROWS.iter().any(|r| r.code == s) {
                continue;
            }
            assert_eq!(
                class_of(&s, &webp_carriers::payload(row.payload)),
                None,
                "{s:?}"
            );
            assert_eq!(class_of(&s, b"Jane Doe"), None, "{s:?}");
        }
    }
    // Chunks measured as not metadata.
    for code in webp_carriers::NOT_METADATA {
        assert_eq!(class_of(code, b"Jane Doe\0"), None, "{code:?}");
    }
    // The `JUNK` text rule, both ways.
    for d in webp_carriers::JUNK_TEXT {
        assert_eq!(class_of(b"JUNK", d), Some(Class::Carrier), "{d:?}");
    }
    for d in webp_carriers::JUNK_NOT_TEXT {
        assert_eq!(class_of(b"JUNK", d), None, "{d:?}");
    }
    // And the library agrees with the recorded facts about every row (the
    // library is checked against the measurement too, not only against the
    // harness): `Everything` removes the row's chunk and nothing else.
    for row in webp_carriers::ROWS {
        let bytes = webp_shapes::riff(&[
            webp_shapes::vp8l(),
            webp_carriers::row_chunk(&row.code, row.payload),
        ]);
        let out = exif_core::strip(&bytes, exif_core::StripPolicy::Everything)
            .unwrap_or_else(|e| panic!("{:?}: {e:?}", row.code));
        assert_eq!(out.removals().len(), 1, "{:?}", row.code);
        assert!(out.bytes().len() < bytes.len());
    }
}

/// A plant: a wrong answer put into the library's flattened answer for `input`
/// under the policy bytes `head`, which the named guard must reject. `apply`
/// also gets the input, for the plants that leave bytes the library cut.
struct WebpPlant {
    name: &'static str,
    input: &'static str,
    head: &'static [u8],
    guard: rewrite_webp_invariants::Guard,
    apply: fn(&mut rewrite_webp_invariants::Facts, &[u8]),
}

fn webp_plant_input(name: &str) -> Vec<u8> {
    use webp_carriers::{payload, Payload};
    use webp_shapes::{
        chunk, exif_chunk, raw_chunk, riff, riff_with_size, vp8l, vp8x, FLAG_ALPHA, FLAG_EXIF,
        FLAG_ICC, FLAG_XMP,
    };
    let gps = png_exif_gps();
    let list = || chunk(b"LIST", &payload(Payload::ListInfo));
    let xmp = chunk(b"XMP ", b"<x:xmpmeta/>");
    let icc = chunk(b"ICCP", b"icc profile");
    let all = FLAG_ICC | FLAG_EXIF | FLAG_XMP;
    match name {
        // Every kind of chunk, a flag set for each, the size exact.
        "sink" => riff(&[
            vp8x(all | FLAG_ALPHA, 8, 8),
            icc.clone(),
            vp8l(),
            exif_chunk(&gps),
            xmp.clone(),
            list(),
            chunk(b"IDIT", b"Jane Doe"),
            chunk(b"C2PA", &payload(Payload::Jumbf)),
            chunk(b"CSET", &[0; 8]),
            chunk(b"PAD ", b"pad"),
        ]),
        // An `EXIF` chunk a Gps-only policy edits in place.
        "exif-edit" => riff(&[vp8x(FLAG_EXIF, 8, 8), vp8l(), exif_chunk(&gps)]),
        // A chunk past the end of the input.
        "past-end" => {
            let mut v = riff(&[vp8x(FLAG_XMP, 8, 8), vp8l(), xmp.clone()]);
            v.extend_from_slice(&raw_chunk(b"XMP ", 1000, b"abc"));
            v
        }
        // Seventeen `EXIF` chunks.
        "seventeen" => {
            let mut parts = vec![vp8x(FLAG_EXIF, 8, 8)];
            parts.extend((0..17).map(|_| exif_chunk(&gps)));
            riff(&parts)
        }
        // A declared size that lies, with a removal inside and beyond.
        "size-small" => riff_with_size(4, &[vp8x(FLAG_XMP, 8, 8), vp8l(), list(), xmp.clone()]),
        // Three flags set, all three kinds of chunk there.
        "flags-mixed" => riff(&[
            vp8x(all, 8, 8),
            icc,
            vp8l(),
            exif_chunk(&webp_shapes::exif_with_make()),
            xmp,
        ]),
        // Several `VP8X` with a flag byte ExifTool reads (SPEC-038 fix round).
        "vp8x-several" => riff(&[
            vp8x(all, 8, 8),
            chunk(b"VP8X", &[all, 0, 0, 0, 0, 0, 0, 0]),
            icc,
            vp8l(),
            vp8x(all, 8, 8),
        ]),
        // Nothing to strip.
        "ok" => riff(&[vp8x(0, 8, 8), vp8l()]),
        other => panic!("no plant input {other}"),
    }
}

fn webp_ok(f: &mut rewrite_webp_invariants::Facts) -> &mut rewrite_webp_invariants::OkFacts {
    f.result.as_mut().expect("an Ok answer")
}

fn webp_out(f: &mut rewrite_webp_invariants::Facts) -> &mut rewrite_webp_invariants::OutFacts {
    f.out.as_mut().expect("output facts")
}

/// The offset of the first chunk of type `code` in `bytes`.
fn webp_chunk_at(bytes: &[u8], code: &[u8; 4]) -> usize {
    let mut p = 12;
    while p + 8 <= bytes.len() {
        let size = u32::from_le_bytes([bytes[p + 4], bytes[p + 5], bytes[p + 6], bytes[p + 7]]);
        if &bytes[p..p + 4] == code {
            return p;
        }
        p += 8 + size as usize + (size as usize & 1);
    }
    panic!("no {code:?} chunk");
}

fn rewrite_webp_plants() -> Vec<WebpPlant> {
    use rewrite_webp_invariants::{ErrFact, Guard};
    vec![
        // Prediction: a writer that leaves removed chunks, one that cuts a kept
        // chunk, one that changes a kept byte, one that answers where a refusal
        // is predicted.
        WebpPlant {
            name: "a writer that leaves every removed chunk",
            input: "sink",
            head: &[4],
            guard: Guard::Prediction,
            apply: |f, input| webp_ok(f).bytes = input.to_vec(),
        },
        WebpPlant {
            name: "a writer that leaves one removed chunk (the LIST)",
            input: "sink",
            head: &[4],
            guard: Guard::Prediction,
            apply: |f, input| {
                let at = webp_chunk_at(input, b"LIST");
                let size = u32::from_le_bytes(input[at + 4..at + 8].try_into().unwrap()) as usize;
                let b = &mut webp_ok(f).bytes;
                let end = b.len() - 12;
                b.splice(end..end, input[at..at + 8 + size].iter().copied());
            },
        },
        WebpPlant {
            name: "a writer that cuts a kept chunk (PAD)",
            input: "sink",
            head: &[4],
            guard: Guard::Prediction,
            apply: |f, _| {
                let b = &mut webp_ok(f).bytes;
                b.truncate(b.len() - 12);
            },
        },
        WebpPlant {
            name: "a kept byte is changed",
            input: "sink",
            head: &[4],
            guard: Guard::Prediction,
            apply: |f, _| {
                let b = &mut webp_ok(f).bytes;
                let at = webp_chunk_at(b, b"VP8L") + 9;
                b[at] ^= 1;
            },
        },
        WebpPlant {
            name: "an Ok answer where a refusal is predicted",
            input: "past-end",
            head: &[0],
            guard: Guard::Prediction,
            apply: |f, input| {
                f.result = Ok(rewrite_webp_invariants::OkFacts {
                    bytes: input.to_vec(),
                    removals: vec![],
                    patches: vec![],
                });
            },
        },
        // KeptChunks.
        WebpPlant {
            name: "a kept chunk is cut",
            input: "sink",
            head: &[4],
            guard: Guard::KeptChunks,
            apply: |f, _| {
                let b = &mut webp_ok(f).bytes;
                b.truncate(b.len() - 12);
            },
        },
        WebpPlant {
            name: "a kept chunk's data changed in place",
            input: "sink",
            head: &[4],
            guard: Guard::KeptChunks,
            apply: |f, _| {
                let b = &mut webp_ok(f).bytes;
                let at = webp_chunk_at(b, b"VP8L") + 9;
                b[at] ^= 1;
            },
        },
        WebpPlant {
            name: "an edited EXIF chunk changes its length field",
            input: "exif-edit",
            head: &[11],
            guard: Guard::KeptChunks,
            apply: |f, _| {
                let b = &mut webp_ok(f).bytes;
                let at = webp_chunk_at(b, b"EXIF");
                b[at + 4] ^= 2;
            },
        },
        // Records.
        WebpPlant {
            name: "a removal record is one byte too long",
            input: "sink",
            head: &[4],
            guard: Guard::Records,
            apply: |f, _| webp_ok(f).removals[0].len += 1,
        },
        WebpPlant {
            name: "a removal record is missing",
            input: "sink",
            head: &[4],
            guard: Guard::Records,
            apply: |f, _| {
                webp_ok(f).removals.pop();
            },
        },
        WebpPlant {
            name: "a removal is recorded under the wrong kind",
            input: "sink",
            head: &[4],
            guard: Guard::Records,
            apply: |f, _| webp_ok(f).removals[0].kind = "other-chunk",
        },
        WebpPlant {
            name: "a patch outside any EXIF chunk",
            input: "exif-edit",
            head: &[11],
            guard: Guard::Records,
            apply: |f, _| webp_ok(f).patches.push((0, 4, "other")),
        },
        WebpPlant {
            name: "the size patch is not recorded",
            input: "sink",
            head: &[4],
            guard: Guard::Records,
            apply: |f, _| webp_ok(f).patches.retain(|p| p.2 != "riff-size"),
        },
        WebpPlant {
            name: "a flag patch is recorded at the wrong place",
            input: "sink",
            head: &[4],
            guard: Guard::Records,
            apply: |f, _| {
                for p in webp_ok(f).patches.iter_mut() {
                    if p.2 == "vp8x-flags" {
                        p.0 += 1;
                    }
                }
            },
        },
        // Length.
        WebpPlant {
            name: "an output longer than the input",
            input: "sink",
            head: &[4],
            guard: Guard::Length,
            apply: |f, input| webp_ok(f).bytes.resize(input.len() + 1, 0),
        },
        WebpPlant {
            name: "removals dropped though the output is shorter",
            input: "sink",
            head: &[4],
            guard: Guard::Length,
            apply: |f, _| webp_ok(f).removals.clear(),
        },
        // RiffSize: not patched, patched wrongly (an output-length repair).
        WebpPlant {
            name: "the RIFF size is not patched",
            input: "sink",
            head: &[4],
            guard: Guard::RiffSize,
            apply: |f, input| webp_ok(f).bytes[4..8].copy_from_slice(&input[4..8]),
        },
        WebpPlant {
            name: "the RIFF size is patched one byte wrong",
            input: "sink",
            head: &[4],
            guard: Guard::RiffSize,
            apply: |f, _| webp_ok(f).bytes[4] ^= 1,
        },
        WebpPlant {
            name: "a lying RIFF size is repaired to the output length less 8",
            input: "size-small",
            head: &[4],
            guard: Guard::RiffSize,
            apply: |f, _| {
                let b = &mut webp_ok(f).bytes;
                let n = (b.len() - 8) as u32;
                b[4..8].copy_from_slice(&n.to_le_bytes());
            },
        },
        // Vp8xFlags: a stale flag, a flag cleared that must stay.
        WebpPlant {
            name: "a stale ICC flag stays set after every ICCP went",
            input: "flags-mixed",
            head: &[9],
            guard: Guard::Vp8xFlags,
            apply: |f, input| {
                let at = webp_chunk_at(input, b"VP8X") + 8;
                webp_ok(f).bytes[at] = input[at];
            },
        },
        WebpPlant {
            name: "the ICC flag of the last VP8X stays set (only the first is cleared)",
            input: "vp8x-several",
            head: &[9],
            guard: Guard::Vp8xFlags,
            apply: |f, input| {
                let at = input.windows(4).rposition(|w| w == b"VP8X").unwrap() + 8;
                let out = webp_ok(f);
                let last = out.bytes.windows(4).rposition(|w| w == b"VP8X").unwrap() + 8;
                out.bytes[last] = input[at];
            },
        },
        WebpPlant {
            name: "an 8-byte VP8X keeps its ICC flag",
            input: "vp8x-several",
            head: &[9],
            guard: Guard::Vp8xFlags,
            apply: |f, input| {
                let at = input.windows(4).position(|w| w == b"VP8X").unwrap();
                let second = at
                    + 18
                    + input[at + 18..]
                        .windows(4)
                        .position(|w| w == b"VP8X")
                        .unwrap();
                let out = webp_ok(f);
                let o = out.bytes.windows(4).position(|w| w == b"VP8X").unwrap();
                let o2 = o
                    + 18
                    + out.bytes[o + 18..]
                        .windows(4)
                        .position(|w| w == b"VP8X")
                        .unwrap();
                out.bytes[o2 + 8] = input[second + 8];
            },
        },
        WebpPlant {
            name: "the XMP flag is cleared though the XMP chunk stays",
            input: "flags-mixed",
            head: &[9],
            guard: Guard::Vp8xFlags,
            apply: |f, _| {
                let at = webp_chunk_at(&webp_ok(f).bytes.clone(), b"VP8X") + 8;
                webp_ok(f).bytes[at] &= !0x04;
            },
        },
        WebpPlant {
            name: "the alpha bit is cleared with the metadata flags",
            input: "sink",
            head: &[4],
            guard: Guard::Vp8xFlags,
            apply: |f, _| {
                let at = webp_chunk_at(&webp_ok(f).bytes.clone(), b"VP8X") + 8;
                webp_ok(f).bytes[at] = 0;
            },
        },
        // RemovedCategories.
        WebpPlant {
            name: "the output still has a GPS finding",
            input: "exif-edit",
            head: &[0],
            guard: Guard::RemovedCategories,
            apply: |f, _| webp_out(f).categories.push(exif_core::audit::Category::Gps),
        },
        WebpPlant {
            name: "the output still has an XMP finding",
            input: "sink",
            head: &[4],
            guard: Guard::RemovedCategories,
            apply: |f, _| webp_out(f).categories.push(exif_core::audit::Category::Xmp),
        },
        // KeptFindings.
        WebpPlant {
            name: "a kept category gained a finding",
            input: "sink",
            head: &[0],
            guard: Guard::KeptFindings,
            apply: |f, _| {
                let o = webp_out(f);
                if let Some(v) = o.kept_out.as_mut() {
                    v[0].1 += 1;
                }
            },
        },
        WebpPlant {
            name: "a kept category lost its findings",
            input: "sink",
            head: &[0],
            guard: Guard::KeptFindings,
            apply: |f, _| webp_out(f).kept_out = Some(vec![]),
        },
        // NoRemovableLeft.
        WebpPlant {
            name: "the chunks are left under Everything",
            input: "sink",
            head: &[4],
            guard: Guard::NoRemovableLeft,
            apply: |f, input| webp_ok(f).bytes = input.to_vec(),
        },
        WebpPlant {
            name: "the carriers are left under OtherSegment alone",
            input: "sink",
            head: &[8],
            guard: Guard::NoRemovableLeft,
            apply: |f, input| webp_ok(f).bytes = input.to_vec(),
        },
        // Idempotent, Deterministic.
        WebpPlant {
            name: "stripping the output removes more",
            input: "sink",
            head: &[4],
            guard: Guard::Idempotent,
            apply: |f, _| webp_out(f).idempotent = false,
        },
        WebpPlant {
            name: "stripping the output removes more (patch case)",
            input: "exif-edit",
            head: &[11],
            guard: Guard::Idempotent,
            apply: |f, _| webp_out(f).idempotent = false,
        },
        WebpPlant {
            name: "the second strip differs",
            input: "sink",
            head: &[4],
            guard: Guard::Deterministic,
            apply: |f, _| f.deterministic = false,
        },
        WebpPlant {
            name: "the second strip differs (refusal)",
            input: "past-end",
            head: &[0],
            guard: Guard::Deterministic,
            apply: |f, _| f.deterministic = false,
        },
        // ErrClass.
        WebpPlant {
            name: "the wrong walk reason",
            input: "past-end",
            head: &[0],
            guard: Guard::ErrClass,
            apply: |f, _| f.result = Err(ErrFact::Unstrippable("too-many-issues", 0)),
        },
        WebpPlant {
            name: "the right reason at another offset",
            input: "past-end",
            head: &[0],
            guard: Guard::ErrClass,
            apply: |f, _| match &mut f.result {
                Err(ErrFact::Unstrippable(_, o)) => *o += 1,
                other => panic!("{other:?}"),
            },
        },
        WebpPlant {
            name: "the 17th EXIF chunk refused at another offset",
            input: "seventeen",
            head: &[11],
            guard: Guard::ErrClass,
            apply: |f, _| match &mut f.result {
                Err(ErrFact::Uneditable(_, o)) => *o += 1,
                other => panic!("{other:?}"),
            },
        },
        WebpPlant {
            name: "an Overlap where the strip is fine",
            input: "ok",
            head: &[8],
            guard: Guard::ErrClass,
            apply: |f, _| f.result = Err(ErrFact::Overlap(0)),
        },
        WebpPlant {
            name: "Uneditable where no entry edit is needed",
            input: "ok",
            head: &[4],
            guard: Guard::ErrClass,
            apply: |f, _| f.result = Err(ErrFact::Uneditable("block-not-clean", 0)),
        },
        WebpPlant {
            name: "Uneditable too-many where there are 16 or fewer EXIF chunks",
            input: "exif-edit",
            head: &[11],
            guard: Guard::ErrClass,
            apply: |f, _| f.result = Err(ErrFact::Uneditable("too-many-exif-segments", 0)),
        },
        // VerifyAllowed.
        WebpPlant {
            name: "VerifyFailed on a clean file",
            input: "sink",
            head: &[4],
            guard: Guard::VerifyAllowed,
            apply: |f, _| f.result = Err(ErrFact::VerifyFailed("verify")),
        },
        WebpPlant {
            name: "VerifyFailed on a refusal",
            input: "past-end",
            head: &[0],
            guard: Guard::VerifyAllowed,
            apply: |f, _| f.result = Err(ErrFact::VerifyFailed("verify")),
        },
    ]
}

#[test]
fn each_rewrite_webp_guard_goes_red_when_planted() {
    let plants = rewrite_webp_plants();
    for g in rewrite_webp_invariants::GUARDS {
        let n = plants.iter().filter(|p| p.guard == g).count();
        assert!(n >= 2, "{g:?} has {n} plants");
    }
    for p in &plants {
        let input = webp_plant_input(p.input);
        let mut seed = p.head.to_vec();
        seed.extend_from_slice(&input);
        let (policy, webp) = rewrite_webp_invariants::decode(&seed);
        let spec = policy.spec();
        let pred = rewrite_webp_invariants::predict(webp, spec);
        let good = rewrite_webp_invariants::facts(webp, policy);
        // CONTROL: the unplanted answer satisfies every guard.
        let control = rewrite_webp_invariants::failures(webp, spec, &good, &pred);
        assert!(control.is_empty(), "{}: control: {control:?}", p.name);
        let mut bad = good.clone();
        (p.apply)(&mut bad, webp);
        assert_ne!(bad, good, "{}: the plant changed nothing", p.name);
        // The guard rejects the plant, run alone.
        assert!(
            !rewrite_webp_invariants::holds(p.guard, webp, spec, &bad, &pred),
            "{}: guard {:?} did not reject the planted bug",
            p.name,
            p.guard
        );
    }
}

#[test]
fn the_rewrite_webp_prediction_is_the_library_answer_on_the_plant_inputs() {
    // The naive stripper predicts the exact bytes (outside an edited chunk) and
    // the exact refusal, so a guard is not red merely because it is constant.
    let sink = webp_plant_input("sink");
    let spec = exif_core::StripPolicy::Everything.spec();
    match rewrite_webp_invariants::predict(&sink, spec) {
        rewrite_webp_invariants::Pred::Ok {
            bytes,
            removals,
            size_patched,
            flags_patched,
            ..
        } => {
            let got = exif_core::strip(&sink, exif_core::StripPolicy::Everything).unwrap();
            assert_eq!(got.bytes(), &bytes[..]);
            assert_eq!(removals.len(), got.removals().len());
            assert!(bytes.len() < sink.len());
            assert!(size_patched && flags_patched > 0);
        }
        other => panic!("{other:?}"),
    }
    let past = webp_plant_input("past-end");
    assert!(matches!(
        rewrite_webp_invariants::predict(&past, spec),
        rewrite_webp_invariants::Pred::Unstrippable("chunk-past-end", _)
    ));
    let many = webp_plant_input("seventeen");
    let gps_only = exif_core::StripPolicy::Custom(
        exif_core::StripSpec::none().include(exif_core::audit::Category::Gps),
    )
    .spec();
    assert!(matches!(
        rewrite_webp_invariants::predict(&many, gps_only),
        rewrite_webp_invariants::Pred::Uneditable("too-many-exif-segments", _)
    ));
    // The lying size keeps its lie (the prediction is not the output length).
    let small = webp_plant_input("size-small");
    match rewrite_webp_invariants::predict(&small, spec) {
        rewrite_webp_invariants::Pred::Ok { riff_size, .. } => assert_eq!(riff_size, 4),
        other => panic!("{other:?}"),
    }
}

#[test]
fn rewrite_webp_target_is_declared_and_runs_in_ci() {
    let fuzz = read("fuzz/Cargo.toml");
    assert!(
        fuzz.contains("name = \"rewrite_webp\"") && fuzz.contains("fuzz_targets/rewrite_webp.rs"),
        "fuzz/Cargo.toml must declare the rewrite_webp bin"
    );
    assert!(root().join("fuzz/fuzz_targets/rewrite_webp.rs").is_file());
    let target = read("fuzz/fuzz_targets/rewrite_webp.rs");
    assert!(target.contains("rewrite_webp_invariants::check"));
    assert!(target.contains("../shared/rewrite_webp_invariants.rs"));
    assert!(root()
        .join("fuzz/shared/rewrite_webp_invariants.rs")
        .is_file());
    assert!(
        read(".github/workflows/ci.yml").contains("rewrite_png, rewrite_webp, exif_block, audit,")
    );
    assert!(read("app.just").contains("rewrite_png rewrite_webp exif_block audit"));
    assert!(read("README.md").contains("rewrite_png`, `rewrite_webp`"));
}

/// The harness is independent of the writer: no line of code names its module
/// or its helpers.
#[test]
fn the_rewrite_webp_harness_does_not_read_the_writer() {
    let h = read("fuzz/shared/rewrite_webp_invariants.rs");
    for needle in [
        "write::webp",
        "src/write/webp",
        "plan_block",
        "exif10",
        "removes_carriers",
        "chunk_class",
        "ChunkClass",
    ] {
        let uses = h
            .lines()
            .filter(|l| !l.trim_start().starts_with("//") && l.contains(needle))
            .count();
        assert_eq!(uses, 0, "{needle}");
    }
    // The only reader items it names are the walk's two caps.
    assert!(h.contains("use exif_core::webp::{MAX_WEBP_CHUNKS, MAX_WEBP_ISSUES};"));
    assert_eq!(h.matches("exif_core::webp::").count(), 1);
}

// ── SPEC-025: the `exif_block` target (the Exif block builder, DEC-014) ──────

include!("../fuzz/shared/exif_block_invariants.rs");

/// The committed `exif_block` seed count, pinned: 236 shapes (the AC10 grid, a
/// DNG and a JPEG's Exif TIFF blob, in both byte orders, the refusal shapes
/// included) at bases 8 and 1000, the design sample at three edge bases (0, 7,
/// 65534), an empty input, a one-byte one and a two-byte one (the base word alone).
/// Since SPEC-027 every input has a policy byte after the base (0 in these 478); the policy seeds are counted
/// apart.
const EXIF_BLOCK_SEEDS: usize = 478 + EXIF_BLOCK_ORDER_SEEDS + EXIF_BLOCK_POLICY_SEEDS;

/// SPEC-027, SPEC-052: the eight policy shapes (`policy/every-category`,
/// `policy/interop-all-categorised`, `policy/exif-emptied` and
/// `policy/exif-emptied-to-interop`, both orders) under the policy bytes 1 to 7
/// (56); five grid shapes under bytes 1, 3 and 5 (15); the two every-category
/// shapes under `AllPii` in the other order (2). The existing seeds are
/// unchanged in count: each gained the policy byte 0.
const EXIF_BLOCK_POLICY_SEEDS: usize = 8 * 7 + 5 * 3 + 2;

/// SPEC-041: `order_shapes()` (every cross-order shape of AC10 items 1 to 5, both
/// source orders) at base word 9 (base 8, other order), plus the design sample,
/// the every-type shape and the one-entry CFAPattern in both orders at base
/// word 1001 and `sample-le-b9-cross`.
const EXIF_BLOCK_ORDER_SEEDS: usize = ORDER_SHAPES_N + 8;
const ORDER_SHAPES_N: usize = 772;

fn exif_block_seed_files() -> Vec<(String, Vec<u8>)> {
    let dir = root().join("fuzz/seeds/exif_block");
    let mut v: Vec<(String, Vec<u8>)> = fs::read_dir(&dir)
        .expect("read exif_block seeds")
        .map(|e| {
            let p = e.unwrap().path();
            (
                p.file_name().unwrap().to_string_lossy().into_owned(),
                fs::read(&p).unwrap(),
            )
        })
        .collect();
    v.sort();
    v
}

fn exif_block_seed(name: &str) -> Vec<u8> {
    exif_block_seed_files()
        .into_iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("no exif_block seed {name}"))
        .1
}

#[test]
fn exif_block_seeds_are_pinned_and_parse() {
    let seeds = exif_block_seed_files();
    assert_eq!(seeds.len(), EXIF_BLOCK_SEEDS, "the exif_block seed set");
    let (mut built, mut refused, mut short) = (0usize, 0usize, 0usize);
    for (name, data) in &seeds {
        // The harness holds on every seed.
        exif_block_invariants::check(data);
        match (
            exif_block_invariants::decode(data),
            exif_block_invariants::facts(data),
        ) {
            (None, _) => short += 1,
            (Some(_), Some(_)) => built += 1,
            (Some(_), None) => refused += 1,
        }
        assert!(!name.is_empty());
    }
    // Most seeds build a block; the refusal shapes and the base inside the
    // header are refused; the three short seeds are not an input at all.
    assert!(built >= 200, "{built} seeds build a block");
    assert!(refused >= 20, "{refused} seeds are refused");
    assert_eq!(
        short, 3,
        "the empty, the one-byte and the base-word-only seed"
    );
}

#[test]
fn exif_block_harness_holds_at_every_base_and_every_cut() {
    let sample = exif_block_seed("sample-le-b8");
    assert_eq!(sample.get(2), Some(&0), "the policy byte of a plain seed");
    let src = sample.get(3..).unwrap().to_vec();
    // `base`, a policy byte and a source, as the target's input.
    let input = |base: u16, policy: u8, src: &[u8]| {
        let mut v = base.to_le_bytes().to_vec();
        v.push(policy);
        v.extend_from_slice(src);
        v
    };
    // Every even base through the header and a few pages, the largest base, and
    // an odd one (made even by the decoder), under every policy byte.
    for base in (0u32..=2048).chain([4094, 4096, 32768, 65534, 65535]) {
        let policy = (base % 8) as u8;
        exif_block_invariants::check(&input(base as u16, policy, &src));
    }
    for policy in 0u8..8 {
        for base in [0u16, 8, 9, 1000, 65534] {
            exif_block_invariants::check(&input(base, policy, &src));
        }
    }
    // Every prefix of the sample, at two bases: with no policy, and with one of
    // `Gps`, `AllPii`, `Everything` and the empty set in turn.
    for cut in 0..=src.len() {
        for (i, base) in [8u16, 1000].into_iter().enumerate() {
            exif_block_invariants::check(&input(base, 0, &src[..cut]));
            let policy = [1u8, 3, 5, 7][(cut + i) % 4];
            exif_block_invariants::check(&input(base, policy, &src[..cut]));
        }
    }
    // Every single-byte flip of the sample, under none, `Gps` and `Everything`.
    for at in 0..src.len() {
        let mut s = src.clone();
        s[at] ^= 0xFF;
        for policy in [0u8, 1, 5] {
            exif_block_invariants::check(&input(8, policy, &s));
        }
    }
    exif_block_invariants::check(&[]);
    exif_block_invariants::check(&[8]);
    // Two bytes are a base and no policy byte: not an input.
    exif_block_invariants::check(&[8, 0]);
    assert!(exif_block_invariants::decode(&[8, 0]).is_none());
}

/// A planted bug in the flattened answer turns its guard red, and only a guard
/// that was meant to.
#[test]
fn each_exif_block_guard_goes_red_when_planted() {
    let seed = exif_block_seed("sample-le-b8");
    let good = exif_block_invariants::facts(&seed).expect("the design sample builds a block");
    assert!(
        exif_block_invariants::failures(&good).is_empty(),
        "control: {:?}",
        exif_block_invariants::failures(&good)
    );
    assert!(good.exif_pos.is_some() && good.gps_pos.is_some());
    type Plant = fn(&mut exif_block_invariants::Facts);
    use exif_block_invariants::Guard;
    let plants: [(Guard, Plant); 9] = [
        (Guard::Length, |f| f.len += 2),
        (Guard::Positions, |f| f.exif_pos = Some(1)),
        (Guard::Deterministic, |f| f.again.push(0)),
        (Guard::PlacesClean, |f| f.gps_pos = Some(f.len + 100)),
        (Guard::EntriesEqual, |f| f.omissions.push((0, 0x9003, 5))),
        (Guard::OmissionsExist, |f| f.omissions.push((0, 0xFFFF, 4))),
        (Guard::Order, |f| f.be = !f.be),
        (Guard::ReasonOnlyCross, |f| {
            f.cross = false;
            f.order_reasons = 1;
        }),
        (Guard::RoundTrip, |f| {
            f.rebuilt_same.push(0);
        }),
    ];
    let covered: Vec<Guard> = plants.iter().map(|p| p.0).collect();
    for g in exif_block_invariants::GUARDS {
        // The SPEC-027 guards are planted by their own test below.
        if POLICY_GUARDS.contains(&g) {
            continue;
        }
        assert!(covered.contains(&g), "{g:?} has no plant");
    }
    for (guard, plant) in plants {
        let mut bad = good.clone();
        plant(&mut bad);
        assert!(
            exif_block_invariants::failures(&bad).contains(&guard),
            "{guard:?} stayed green on its planted bug"
        );
    }
}

/// The guards SPEC-027 added: they do nothing with no policy.
const POLICY_GUARDS: [exif_block_invariants::Guard; 5] = [
    exif_block_invariants::Guard::PolicyEntries,
    exif_block_invariants::Guard::PolicyGps,
    exif_block_invariants::Guard::PolicyPlain,
    exif_block_invariants::Guard::PolicyEmptySet,
    exif_block_invariants::Guard::PolicyCategory,
];

/// SPEC-027 AC8: each policy guard goes red when its bug is planted, and its
/// control (the unplanted answer, on a seed with a policy) is green. The seeds
/// are the policy shapes of the committed set: `p3` is `AllPii`, `p1` `Gps`, `p7`
/// the empty custom set.
#[test]
fn each_exif_block_policy_guard_goes_red_when_planted() {
    use exif_block_invariants::Guard;
    use exif_core::audit::Category;
    use exif_core::StripPolicy;
    type Plant = fn(&mut exif_block_invariants::Facts);
    // (guard, seed, planted bug)
    let cases: [(Guard, &str, Plant); 7] = [
        // The policy the facts are judged by is stronger than the one the block
        // was built under: an entry of a removed category is in the placed file.
        (
            Guard::PolicyEntries,
            "policy-policy-every-category-le-p3-b8",
            |f| {
                f.policy = Some(StripPolicy::Everything);
            },
        ),
        // A GPS IFD in the placed file under `Gps`.
        (
            Guard::PolicyGps,
            "policy-policy-every-category-le-p7-b8",
            |f| {
                f.policy = Some(StripPolicy::Gps);
            },
        ),
        // A non-Policy omission the no-policy build does not have.
        (
            Guard::PolicyPlain,
            "policy-policy-every-category-le-p3-b8",
            |f| {
                f.omissions.push((0, 0x829A, 5));
            },
        ),
        // The no-policy build refused where the policy build did not.
        (
            Guard::PolicyPlain,
            "policy-policy-every-category-le-p3-b8",
            |f| {
                f.plain = None;
            },
        ),
        // A Policy omission the no-policy block did not hold as an entry.
        (
            Guard::PolicyPlain,
            "policy-policy-every-category-le-p3-b8",
            |f| {
                f.policy_omits.push((0, 0x829A, 5, Category::Timestamps));
                f.omissions.push((0, 0x829A, 5));
            },
        ),
        // The empty set, with a block that differs from the no-policy one.
        (
            Guard::PolicyEmptySet,
            "policy-policy-every-category-le-p7-b8",
            |f| {
                f.block.push(0);
            },
        ),
        // A Policy omission whose category is not its tag's.
        (
            Guard::PolicyCategory,
            "policy-policy-every-category-le-p3-b8",
            |f| {
                f.policy_omits[0].3 = Category::Icc;
            },
        ),
    ];
    for (guard, seed, plant) in cases {
        let good = exif_block_invariants::facts(&exif_block_seed(seed))
            .unwrap_or_else(|| panic!("{seed} builds a block"));
        assert!(good.policy.is_some(), "{seed}: a policy seed");
        assert!(
            exif_block_invariants::failures(&good).is_empty(),
            "control {seed}: {:?}",
            exif_block_invariants::failures(&good)
        );
        let mut bad = good.clone();
        plant(&mut bad);
        assert!(
            exif_block_invariants::failures(&bad).contains(&guard),
            "{guard:?} stayed green on its planted bug ({seed})"
        );
    }
    // Every policy guard has a plant.
    for g in POLICY_GUARDS {
        assert!(cases.iter().any(|c| c.0 == g), "{g:?} has no plant");
    }
    // The guards do nothing with no policy.
    let plain = exif_block_invariants::facts(&exif_block_seed("sample-le-b8")).unwrap();
    assert!(plain.policy.is_none() && plain.policy_omits.is_empty());
    // The refusal half of the parity guard: a policy that refuses where the
    // no-policy build does not is wrong, and so is the reverse.
    assert!(exif_block_invariants::refusal_matches(true, true));
    assert!(exif_block_invariants::refusal_matches(false, false));
    assert!(!exif_block_invariants::refusal_matches(true, false));
    assert!(!exif_block_invariants::refusal_matches(false, true));
}

/// SPEC-027: the policy byte means what the target's doc comment says.
#[test]
fn exif_block_policy_byte_decodes() {
    use exif_core::audit::Category;
    use exif_core::{StripPolicy, StripSpec};
    assert_eq!(exif_block_invariants::policy_of(0), None);
    for (i, preset) in StripPolicy::PRESETS.iter().enumerate() {
        assert_eq!(exif_block_invariants::policy_of(i as u8 + 1), Some(*preset));
    }
    assert_eq!(
        exif_block_invariants::policy_of(6),
        Some(StripPolicy::Custom(StripSpec::all().exclude(Category::Gps)))
    );
    assert_eq!(
        exif_block_invariants::policy_of(7),
        Some(StripPolicy::Custom(StripSpec::none()))
    );
    assert_eq!(
        exif_block_invariants::policy_of(8 + 3),
        exif_block_invariants::policy_of(3)
    );
    let (base, cross, policy, src) = exif_block_invariants::decode(&[9, 0, 2, 0x49]).unwrap();
    assert_eq!((base, cross, src), (8, true, &[0x49][..]));
    assert_eq!(policy, Some(StripPolicy::GpsAndDevice));
}

/// SPEC-041: the same guards, planted into a cross-order answer (base word bit
/// 0 set), plus the two that only a cross-order plan can break.
#[test]
fn each_exif_block_guard_goes_red_in_cross_order() {
    let seed = exif_block_seed("sample-le-b9-cross");
    let good = exif_block_invariants::facts(&seed).expect("the sample builds a cross-order block");
    assert!(
        good.cross,
        "bit 0 of the base word asks for the other order"
    );
    assert_ne!(good.be, good.source_be);
    assert!(
        exif_block_invariants::failures(&good).is_empty(),
        "control: {:?}",
        exif_block_invariants::failures(&good)
    );
    assert!(good.there_and_back.is_some());
    type Plant = fn(&mut exif_block_invariants::Facts);
    use exif_block_invariants::Guard;
    let plants: [(Guard, Plant); 5] = [
        (Guard::Order, |f| f.reported_source_be = f.be),
        (Guard::RoundTrip, |f| {
            if let Some(b) = f.there_and_back.as_mut() {
                b.push(0);
            }
        }),
        (Guard::EntriesEqual, |f| {
            // The block left in the source's order: its value reads differently.
            if let Some(b) = f.block.get_mut(f.len as usize / 2) {
                *b ^= 0x5A;
            }
        }),
        (Guard::Deterministic, |f| f.again_len += 2),
        (Guard::ReasonOnlyCross, |f| {
            f.cross = false;
            f.order_reasons = 1;
        }),
    ];
    for (guard, plant) in plants {
        let mut bad = good.clone();
        plant(&mut bad);
        assert!(
            exif_block_invariants::failures(&bad).contains(&guard),
            "{guard:?} stayed green on its cross-order planted bug"
        );
    }
}

#[test]
fn exif_block_target_is_declared_and_runs_in_ci() {
    let fuzz = read("fuzz/Cargo.toml");
    assert!(
        fuzz.contains("name = \"exif_block\"") && fuzz.contains("fuzz_targets/exif_block.rs"),
        "fuzz/Cargo.toml must declare the exif_block bin"
    );
    assert!(root().join("fuzz/fuzz_targets/exif_block.rs").is_file());
    let target = read("fuzz/fuzz_targets/exif_block.rs");
    assert!(target.contains("exif_block_invariants::check"));
    assert!(target.contains("../shared/exif_block_invariants.rs"));
    assert!(read(".github/workflows/ci.yml").contains("rewrite_webp, exif_block, audit,"));
    assert!(read("app.just").contains("rewrite_webp exif_block audit"));
    assert!(read("README.md").contains("`rewrite_webp`, `exif_block`"));
}

/// The harness is independent of the builder: no line of code names its module
/// or its internals.
#[test]
fn the_exif_block_harness_does_not_read_the_builder() {
    let h = read("fuzz/shared/exif_block_invariants.rs");
    for needle in [
        "write::block",
        "src/write/block",
        "check_block",
        "fill_and_verify",
        "MEASURED_EXTRA_OFFSET_TAGS",
        "OFFSET_TAGS",
        "POINTER_TAGS",
        "SCRATCH_TAIL",
    ] {
        let uses = h
            .lines()
            .filter(|l| !l.trim_start().starts_with("//") && l.contains(needle))
            .count();
        assert_eq!(uses, 0, "{needle}");
    }
    // The only builder items it names are the public API.
    assert!(h.contains(
        "use exif_core::write::{exif_block, BlockError, BlockIfd, BlockOptions, ExifBlock, OmitReason};"
    ));
    let code_uses = h
        .lines()
        .filter(|l| !l.trim_start().starts_with("//") && l.contains("exif_core::write::"))
        .count();
    assert_eq!(code_uses, 1);
}

// ── SPEC-060: the `heic_boxes` target (HEIC box walker, DEC-025) ────────────

#[path = "support/heic_item_shapes.rs"]
mod heic_item_shapes;
#[path = "support/heic_shapes.rs"]
mod heic_shapes;

include!("../fuzz/shared/heic_box_invariants.rs");

/// The committed `heic_boxes` seed names, pinned (sorted).
const HEIC_SEEDS: [&str; 230] = [
    "brand-avif",
    // SPEC-069: the C2PA box fixtures, which `tests/c2pa_oracle.rs` pins byte for
    // byte against `tests/support/c2pa_shapes.rs`.
    "c2pa-manifest",
    "c2pa-merkle",
    "c2pa-other",
    "cut-inside-mdat",
    "cut-inside-meta",
    "extent-length-zero",
    "extent-past-eof",
    "extent-straddles-eof",
    "ftyp-empty",
    "ftyp-no-compat",
    "ftyp-only",
    "iinf-count-1",
    "iinf-count-5",
    "iinf-foreign-child",
    "iloc-bad-offset-size-3",
    "iloc-bad-offset-size-9",
    "iloc-base-100",
    "iloc-base-size-12-overflow",
    "iloc-base-size-12-overflow-absolute",
    "iloc-base-size-2",
    "iloc-base-size-2-absolute",
    "iloc-base-size-2-nonzero",
    "iloc-count-65535",
    "iloc-duplicate-first-bad",
    "iloc-duplicate-later-bad",
    "iloc-exif-in-idat",
    "iloc-index-size-12-wide",
    "iloc-index-size-2",
    "iloc-index-size-4",
    "iloc-offset-size-0",
    "iloc-offset8-length8",
    "iloc-overflow",
    "iloc-two-extents",
    "iloc-unknown-id",
    "iloc-v1",
    "iloc-v2",
    "iloc-v2-index-size-2",
    "iloc-version-3",
    "infe-size-10",
    "infe-v1-exif",
    "infe-v3",
    "ipco-past-iprp",
    "iref-child-truncated",
    "iref-v1",
    "item-budget-edge",
    "item-budget-over",
    "item-c1-prof",
    "item-c1-ricc",
    "item-c2-prof-prof",
    "item-c2-ricc-prof",
    "item-c3-nclx-only",
    "item-c3-nclx-prof",
    "item-c4-empty",
    "item-c4-short",
    "item-c5-junk",
    "item-c5-trailing",
    "item-c6-both",
    "item-c6-second",
    "item-cap-16",
    "item-cap-17",
    "item-f-b1-base-2",
    "item-f-b2-base-2-nonzero",
    "item-f-b3-base-1-nonzero",
    "item-f-b4-base-12-fits",
    "item-f-b5-base-12-overflow",
    "item-f-b6-base-4-nonzero",
    "item-f-b7-base-2-absolute",
    "item-f-b8-base-12-overflow-absolute",
    "item-f-i1-index-2",
    "item-f-i2-index-1",
    "item-f-i2-index-15",
    "item-f-i2-index-3",
    "item-f-i2-index-5",
    "item-f-i2-index-7",
    "item-f-i2-index-9",
    "item-f-i3-index-2-ffff",
    "item-f-i4-index-12-wide",
    "item-f-i5-v2-index-2",
    "item-f-i6-v0-reserved-nibble",
    "item-f-l1-length-2",
    "item-f-o1-offset-2",
    "item-f-o2-offset-0",
    "item-f-x1-base-2-index-2",
    "item-l1-exif",
    "item-l1-xmp",
    "item-l10",
    "item-l11-1-last",
    "item-l11-1-mid",
    "item-l11-100-last",
    "item-l11-100-mid",
    "item-l11-1000-last",
    "item-l11-1000-mid",
    "item-l11-100000-last",
    "item-l11-100000-mid",
    "item-l12",
    "item-l13-exif",
    "item-l13-xmp",
    "item-l14",
    "item-l2",
    "item-l3",
    "item-l4",
    "item-l5",
    "item-l6-exif",
    "item-l6-xmp",
    "item-l7-exif",
    "item-l7-xmp",
    "item-l8-three",
    "item-l8-two-10",
    "item-l8-two-12",
    "item-l9-gap",
    "item-l9-reverse",
    "item-p1",
    "item-p10",
    "item-p11-4",
    "item-p11-5",
    "item-p11-8",
    "item-p12-500",
    "item-p12-huge",
    "item-p12-one-past",
    "item-p13",
    "item-p2-apple",
    "item-p3",
    "item-p4-be",
    "item-p5-ii",
    "item-p5-mm",
    "item-p6",
    "item-p7",
    "item-p8-off0",
    "item-p8-off2",
    "item-p9",
    "item-s1",
    "item-s10-exif-first",
    "item-s10-mime-first",
    "item-s11-both",
    "item-s11-second",
    "item-s2",
    "item-s3-cdsc-non-primary",
    "item-s3-exif-is-primary",
    "item-s3-no-iref",
    "item-s4",
    "item-s5-exif",
    "item-s5-xmp",
    "item-s6",
    "item-s7-no-entry",
    "item-s7-xmp-no-entry",
    "item-s7-zero-extents",
    "item-s8",
    "item-s9-exif-first",
    "item-s9-mime-first",
    "item-two-split-over",
    "item-v1-infe-v0-xmp",
    "item-v1-infe-v1-xmp",
    "item-v1-infe-v1-xmp-split",
    "item-v2-infe-v0-named-exif",
    "item-v2-infe-v1-application-xml",
    "item-v3-16-protected-then-gps",
    "item-v3-16-unlocated-then-gps",
    "item-v4-16-junk-then-gps",
    "item-v5-17-valid-gps-last",
    "item-v6-xmp-decoy-then-split-exif",
    "item-v7-exif-extent-twice",
    "item-v7-xmp-extent-twice",
    "item-v8-issue-cap-hides-the-flag",
    "item-v9-issue-cap-split",
    "item-x1",
    "item-x2-application-xml",
    "item-x2-charset",
    "item-x2-empty",
    "item-x2-text-xml",
    "item-x2-trailing-space",
    "item-x2-upper",
    "item-x3-mime-exif",
    "item-x3-xmp-type",
    "item-x4",
    "item-x5",
    "item-x6-plain",
    "item-x6-raw",
    "item-x7-gzip",
    "item-x7-x",
    "item-x8",
    "item-z1-protected-no-entry",
    "item-z10-dref-no-extents",
    "item-z11-duplicate-iloc",
    "item-z12-both-kinds-over-cap",
    "item-z2-protected-method-2",
    "item-z3-exif-open-mime-protected",
    "item-z3-exif-protected-mime-open",
    "item-z3-mime-open-exif-protected",
    "item-z3-mime-protected-exif-open",
    "item-z4-zero-extent-between",
    "item-z5-first-exif-no-extents",
    "item-z6-first-extent-past-eof",
    "item-z7-second-extent-past-eof",
    "item-z8-first-extent-length-0",
    "item-z9-method-2-no-extents",
    "item-z9-protected-dref",
    "largesize-below-16",
    "largesize-does-not-fit",
    "largesize-meta",
    "mdat-past-eof",
    "meta-after-mdat",
    "meta-in-free",
    "meta-past-eof",
    "meta-version-1",
    "minimal",
    "no-ftyp",
    "outside-copyright-atoms",
    "outside-dated-mvhd",
    "outside-keys-ilst",
    "outside-moof-traf-meta",
    "outside-tiff",
    "outside-udta-counted",
    "outside-xmp",
    "real-sips-bare",
    "real-sips-exif-xmp",
    "size-zero-in-ipco",
    "size-zero-mdat",
    "size4-in-ipco",
    "stray3-at-eof",
    "stray3-in-ipco",
    "trailing-free-largesize",
    "trailing-largesize-past-eof",
    "trailing-size4",
    "two-metas-first-bad",
    "two-metas-second-bad",
    // SPEC-070: fixtures A and V of `tests/support/heic_udta_shapes.rs`, which
    // `tests/heic_udta_oracle.rs` pins byte for byte.
    "udta-mak-uuid-too",
    "udta-xyz",
    "uuid-box",
    "uuid-size-16-before-meta",
];

#[test]
fn heic_boxes_target_is_declared_and_runs_in_ci() {
    let fuzz = read("fuzz/Cargo.toml");
    assert!(
        fuzz.contains("name = \"heic_boxes\"") && fuzz.contains("fuzz_targets/heic_boxes.rs"),
        "fuzz/Cargo.toml must declare the heic_boxes bin"
    );
    assert!(root().join("fuzz/fuzz_targets/heic_boxes.rs").is_file());
    assert!(root().join("fuzz/shared/heic_box_invariants.rs").is_file());
    let target = read("fuzz/fuzz_targets/heic_boxes.rs");
    assert!(target.contains("heic_box_invariants::check"));
    assert!(target.contains("../shared/heic_box_invariants.rs"));
    assert!(read(".github/workflows/ci.yml").contains("webp_riff, heic_boxes]"));
    assert!(read("app.just").contains("webp_riff heic_boxes\""));
}

#[test]
fn heic_boxes_seeds_are_the_builders_byte_for_byte() {
    let dir = root().join("fuzz/seeds/heic_boxes");
    let mut names: Vec<String> = fs::read_dir(&dir)
        .expect("heic_boxes seeds")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let mut want: Vec<String> = HEIC_SEEDS.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(names, want, "the heic_boxes seed set");
    // SPEC-060's builders, then SPEC-061's item and metadata shapes.
    let mut built: Vec<(String, Vec<u8>)> = heic_shapes::seeds()
        .into_iter()
        .map(|(n, b)| (n.to_string(), b))
        .collect();
    built.extend(heic_item_shapes::seeds());
    // SPEC-069's three `c2pa-*` seeds are built by `c2pa_shapes`, which
    // `tests/c2pa_oracle.rs` compares byte for byte.
    // SPEC-070's two `udta-*` seeds are built by `heic_udta_shapes`, which
    // `tests/heic_udta_oracle.rs` compares byte for byte.
    assert_eq!(built.len() + 3 + 2, HEIC_SEEDS.len());
    for (name, bytes) in built {
        let on_disk = fs::read(dir.join(&name)).expect("seed");
        assert_eq!(on_disk, bytes, "seed {name} differs from its builder");
    }
}

#[test]
fn heic_seeds_are_at_least_forty_and_include_the_real_files() {
    assert!(HEIC_SEEDS.len() >= 40);
    let dir = root().join("fuzz/seeds/heic_boxes");
    for (name, fixture) in [
        ("real-sips-bare", "sips-bare.heic"),
        ("real-sips-exif-xmp", "sips-exif-xmp.heic"),
    ] {
        let seed = fs::read(dir.join(name)).expect("seed");
        let real = fs::read(root().join("tests/fixtures/heic").join(fixture)).expect("fixture");
        assert_eq!(seed, real, "{name} is the committed fixture");
    }
    // SPEC-063: the audit reads HEIC, so every seed is also in the audit corpus
    // (under `heic-`), byte for byte; the inventory and budget records skip them.
    for name in HEIC_SEEDS {
        let old = fs::read(dir.join(name)).expect("seed");
        assert_eq!(audit_seed(&format!("heic-{name}")), old, "heic-{name} copy");
    }
}

#[test]
fn heic_harness_holds_on_every_seed_prefix_and_flip() {
    let dir = root().join("fuzz/seeds/heic_boxes");
    for name in HEIC_SEEDS {
        let d = fs::read(dir.join(name)).expect("seed");
        heic_box_invariants::check(&d);
        let step = (d.len() / 150).max(1);
        let mut i = 0;
        while i <= d.len() {
            heic_box_invariants::check(&d[..i]);
            if i < d.len() {
                let mut m = d.clone();
                m[i] ^= 0xFF;
                heic_box_invariants::check(&m);
            }
            i += step;
        }
    }
    heic_box_invariants::check(&[]);
    // A 7-byte input is a fatal Truncated, not a panic.
    heic_box_invariants::check(&heic_shapes::minimal()[..7]);
}

/// SPEC-060 AC10: the independent model is compared with the walker on EVERY
/// committed seed (box list, item IDs, absolute extents, out-of-range count).
#[test]
fn heic_model_agrees_with_the_walker_on_every_seed() {
    let dir = root().join("fuzz/seeds/heic_boxes");
    let mut parsed = 0;
    for name in HEIC_SEEDS {
        let d = fs::read(dir.join(name)).expect("seed");
        assert!(
            heic_box_invariants::compare_with(&d, |_| {}, false),
            "{name}: the model and the walker disagree"
        );
        if exif_core::heic::Heic::parse(&d).is_ok() {
            parsed += 1;
        }
    }
    // Only the no-`ftyp` seed is not ISOBMFF.
    assert_eq!(parsed, HEIC_SEEDS.len() - 1);
}

/// SPEC-060 AC11: the model must go red when the observed answer is wrong, a
/// control first (the untouched answer passes), then the corruptions; and its
/// own `iloc` reader must disagree when its 4/8 field sizes are swapped.
#[test]
fn heic_model_red_proofs() {
    use std::panic::catch_unwind;

    let dir = root().join("fuzz/seeds/heic_boxes");
    let seed = |n: &str| fs::read(dir.join(n)).expect("seed");
    let red = |data: &[u8], tamper: fn(&mut heic_box_invariants::Observed)| {
        let data = data.to_vec();
        catch_unwind(move || heic_box_invariants::compare(&data, tamper)).is_err()
    };
    let minimal = seed("minimal");
    let real = seed("real-sips-exif-xmp");
    let past = seed("extent-past-eof");
    let two = seed("iloc-two-extents");
    let wide = seed("iloc-offset8-length8");

    // Controls: the untouched answers are accepted.
    for d in [&minimal, &real, &past, &two, &wide] {
        assert!(!red(d, |_| {}));
    }

    // One extent's offset +1 (the SPEC-060 AC11 red-proof).
    assert!(red(&minimal, |o| {
        if let Some(e) = o.metas[0].locs[0].1.get_mut(0) {
            e.0 = e.0.map(|a| a + 1);
        }
    }));
    assert!(red(&real, |o| {
        o.metas[0].locs[2].1[0].0 = Some(0);
    }));
    // An extent length changed, a dropped extent, a dropped location.
    assert!(red(&two, |o| {
        o.metas[0].locs[1].1[1].1 += 1;
    }));
    assert!(red(&two, |o| {
        o.metas[0].locs[1].1.pop();
    }));
    assert!(red(&minimal, |o| {
        o.metas[0].locs.pop();
    }));
    // A changed item ID and a dropped one.
    assert!(red(&minimal, |o| {
        o.metas[0].item_ids[1] ^= 1;
    }));
    assert!(red(&minimal, |o| {
        o.metas[0].item_ids.pop();
    }));
    // A missed box, a box offset shifted by one, a wrong depth, a wrong type.
    assert!(red(&minimal, |o| {
        o.boxes.pop();
    }));
    assert!(red(&minimal, |o| {
        o.boxes[2].1 += 1;
    }));
    assert!(red(&minimal, |o| {
        o.boxes[2].0 += 1;
    }));
    assert!(red(&minimal, |o| {
        o.boxes[1].3 = *b"free";
    }));
    // A dropped `meta`, and a dropped out-of-range finding.
    assert!(red(&minimal, |o| {
        o.metas.pop();
    }));
    assert!(red(&past, |o| {
        o.out_of_range -= 1;
    }));

    // The model's `iloc` reader with 4 and 8 swapped no longer agrees with
    // the walker on any file whose `iloc` has such a field; the control (no
    // swap) agrees.
    for d in [&minimal, &wide, &real] {
        assert!(heic_box_invariants::compare_with(d, |_| {}, false));
        assert!(
            !heic_box_invariants::compare_with(d, |_| {}, true),
            "a 4/8 swap went unnoticed"
        );
    }
}

/// SPEC-064: the model reads a base or index size of 0 to 15, as the walker
/// does. With the old rule planted in the model (refuse a size other than 0, 4
/// or 8) the model no longer agrees with the walker on a seed that has one; a
/// control first (the unplanted model agrees), and on a seed with only
/// standard sizes the planted model still agrees.
#[test]
fn heic_model_old_size_rule_is_caught_by_the_size_seeds() {
    let dir = root().join("fuzz/seeds/heic_boxes");
    let seed = |n: &str| fs::read(dir.join(n)).expect("seed");
    for name in [
        "iloc-index-size-2",
        "iloc-index-size-12-wide",
        "iloc-v2-index-size-2",
        "iloc-base-size-2",
        "iloc-base-size-2-nonzero",
        "iloc-base-size-12-overflow",
        "item-f-b2-base-2-nonzero",
        "item-f-x1-base-2-index-2",
    ] {
        let d = seed(name);
        assert!(
            heic_box_invariants::compare_with(&d, |_| {}, false),
            "{name}: control"
        );
        assert!(
            !heic_box_invariants::compare_refusing(&d),
            "{name}: the old rule went unnoticed"
        );
    }
    for name in [
        "minimal",
        "iloc-v2",
        "iloc-offset8-length8",
        "iloc-bad-offset-size-3",
        "item-f-i6-v0-reserved-nibble",
    ] {
        assert!(
            heic_box_invariants::compare_refusing(&seed(name)),
            "{name}: no nonstandard size, the old rule agrees"
        );
    }
}

/// SPEC-064 verify, P1: a base of a size other than 0, 4 or 8 is read and its
/// value is 0, as ExifTool takes it. The model with the round 1 rule planted
/// (decode the base) disagrees with the walker on every seed whose such base is
/// non-zero, among them the two absolute-extent seeds; a control first (the
/// unplanted model agrees), and on a seed whose such base is 0 (or whose base
/// is standard) the planted model still agrees.
#[test]
fn heic_model_decoded_base_is_caught_by_the_base_seeds() {
    let dir = root().join("fuzz/seeds/heic_boxes");
    let seed = |n: &str| fs::read(dir.join(n)).expect("seed");
    for name in [
        "iloc-base-size-2-nonzero",
        "iloc-base-size-2-absolute",
        "iloc-base-size-12-overflow-absolute",
        "item-f-b2-base-2-nonzero",
        "item-f-b3-base-1-nonzero",
        "item-f-b4-base-12-fits",
        "item-f-b7-base-2-absolute",
        "item-f-b8-base-12-overflow-absolute",
    ] {
        let d = seed(name);
        assert!(
            heic_box_invariants::compare_with(&d, |_| {}, false),
            "{name}: control"
        );
        assert!(
            !heic_box_invariants::compare_decoding_base(&d),
            "{name}: a decoded base went unnoticed"
        );
    }
    for name in [
        "minimal",
        "iloc-base-100",
        "iloc-base-size-2",
        // 2^88: it does not fit 64 bits, so it reads as 0 decoded or not.
        "iloc-base-size-12-overflow",
        "item-f-b1-base-2",
        "item-f-b5-base-12-overflow",
        // A standard size: the base is decoded.
        "item-f-b6-base-4-nonzero",
        "iloc-overflow",
    ] {
        assert!(
            heic_box_invariants::compare_decoding_base(&seed(name)),
            "{name}: no non-zero nonstandard base, the round 1 rule agrees"
        );
    }
}

/// SPEC-061 AC11: the independent join model compares every block and region
/// the library reads, on every `heic_boxes` seed; a seed with an item to read
/// is compared (a model that compares nothing is red), and each fault in the
/// model's join or clamp is caught by the seeds built to expose it.
#[test]
fn heic_item_model_agrees_and_its_faults_are_caught() {
    let dir = root().join("fuzz/seeds/heic_boxes");
    let seed = |n: &str| fs::read(dir.join(n)).expect("seed");
    let mut compared = 0usize;
    for name in HEIC_SEEDS {
        let d = seed(name);
        match heic_box_invariants::check_items(&d, 0) {
            Ok(n) => compared += n,
            Err(e) => panic!("{name}: {e}"),
        }
    }
    println!(
        "compared {compared} blocks and regions over {} seeds",
        HEIC_SEEDS.len()
    );
    assert!(compared >= 100, "the model compared only {compared}");

    // Control first: the unfaulted model agrees on the seed; then the fault
    // makes it disagree.
    for (fault, name) in [
        (1u8, "item-l9-gap"),
        (2, "item-l11-100-last"),
        (3, "item-z11-duplicate-iloc"),
        // SPEC-061 fix round 1: the cap counts items, not parsed blocks (V4);
        // one join pass, so an XMP decoy spends the budget first (V6); an
        // `infe` of version 0 or 1 is never XMP (V1).
        (4, "item-v4-16-junk-then-gps"),
        (5, "item-v6-xmp-decoy-then-split-exif"),
        (6, "item-v1-infe-v1-xmp"),
        // Fix round 2: the unread count taken from the issue list, which the
        // issue cap leaves without the refused item's flag (V8).
        (7, "item-v8-issue-cap-hides-the-flag"),
        // Fix round 3: a split item refused under `read` is not counted, so
        // an issue list that is full hides it (PV3-1).
        (8, "item-v9-issue-cap-split"),
    ] {
        let d = seed(name);
        assert!(
            heic_box_invariants::check_items(&d, 0).is_ok(),
            "{name}: control"
        );
        assert!(
            heic_box_invariants::check_items(&d, fault).is_err(),
            "{name}: fault {fault} went unnoticed"
        );
    }
}

// ── SPEC-063: the audit harness reads HEIC ──────────────────────────────────

fn heic_audit_seed(name: &str) -> Vec<u8> {
    audit_seed(&format!("heic-{name}"))
}

#[test]
fn audit_harness_holds_on_heic_prefixes_and_flips() {
    for name in HEIC_SEEDS {
        let d = heic_audit_seed(name);
        let step = (d.len() / 40).max(1);
        let mut i = 0;
        while i <= d.len() {
            audit_invariants::check(&d[..i]);
            if i < d.len() {
                let mut m = d.clone();
                m[i] ^= 0xFF;
                audit_invariants::check(&m);
            }
            i += step;
        }
    }
}

#[test]
fn heic_audit_seeds_have_the_shapes_they_claim() {
    use exif_core::audit::{audit, Category};
    let has = |name: &str, c: Category| {
        let d = heic_audit_seed(name);
        audit(&d).findings().iter().any(|f| f.category == c)
    };
    // A counted box is a finding under its box type's category and a failed block.
    let d = heic_audit_seed("outside-udta-counted");
    let a = audit(&d);
    assert!(a.health().failed_blocks > 0 && !a.health().clean);
    // The real file has an XMP region.
    assert!(has("real-sips-exif-xmp", Category::Xmp));
}

#[test]
fn heic_model_goes_red_when_the_audit_is_planted() {
    use exif_core::audit::audit;
    // A HEIC with a counted box and one with Exif tags: the model agrees with
    // the audit (control) and rejects each planted answer.
    for name in ["outside-udta-counted", "real-sips-exif-xmp"] {
        let data = heic_audit_seed(name);
        let got = audit_invariants::facts(&audit(&data));
        let want = audit_invariants::rederive(&data);
        assert!(
            audit_invariants::violations(&data, &got, &want).is_empty(),
            "control {name}"
        );
        assert!(!got.items.is_empty(), "{name} has items");
        let mut bad = got.clone();
        bad.health.failed_blocks += 1;
        assert!(
            !audit_invariants::violations(&data, &bad, &want).is_empty(),
            "{name}: a wrong failed-block count is caught"
        );
        let mut bad = got.clone();
        bad.items.pop();
        assert!(
            !audit_invariants::violations(&data, &bad, &want).is_empty(),
            "{name}: a missing item is caught"
        );
        let mut bad = got.clone();
        bad.health.clean = !bad.health.clean;
        assert!(
            !audit_invariants::violations(&data, &bad, &want).is_empty(),
            "{name}: a wrong clean flag is caught"
        );
    }
}

/// SPEC-063 verify round 1, P1: the `audit_render` model's HEIC branch derives
/// its region entries and the carrier payloads from the model (`rederive` and
/// the reader's data), never from the audit it checks. Three parts: the arm's
/// text names no call into `exif_core::audit` (red against the arm that read
/// the audit under test); on every HEIC seed the model's region entries are
/// the audit's, item for item (a carrier's payload prefix of at most 65 bytes,
/// `None` for an XMP or ICC region); and a carrier value shifted by one byte,
/// or a missing region entry, is not equal to the model's, so the comparison
/// has teeth.
#[test]
fn render_model_heic_regions_come_from_the_model_not_the_audit() {
    use exif_core::audit::{audit, ItemKind};
    let src = read("fuzz/shared/render_invariants.rs");
    let start = src.find("\"Heic\" => {").expect("the Heic arm");
    let arm = &src[start..];
    let arm = &arm[..arm.find("_ => {}").expect("the arm's end")];
    assert!(
        !arm.contains("audit::audit(") && !arm.contains("audit(data)"),
        "the HEIC arm of `payloads` calls the audit it is the model of"
    );
    let (mut carriers, mut none_regions) = (0, 0);
    for name in HEIC_SEEDS {
        let d = heic_audit_seed(name);
        let got = render_invariants::payloads(&d);
        let a = audit(&d);
        let want: Vec<Option<Vec<u8>>> = a
            .items()
            .iter()
            .filter(|i| matches!(i.kind(), ItemKind::Region { .. }))
            .map(|i| i.value().map(|v| v[..v.len().min(65)].to_vec()))
            .collect();
        let model_regions = audit_invariants::rederive(&d)
            .items
            .iter()
            .filter(|i| matches!(i.what, audit_invariants::What::Region { .. }))
            .count();
        assert_eq!(want.len(), model_regions, "{name}: region count");
        let tail = &got[got.len().saturating_sub(want.len())..];
        // The audit lists at most CAP items: the model truncates the same way.
        if got.len() < audit_invariants::CAP {
            assert_eq!(tail, &want[..], "{name}: region entries");
        }
        carriers += want.iter().filter(|v| v.is_some()).count();
        none_regions += want.iter().filter(|v| v.is_none()).count();
        // A carrier value shifted by one byte, and a missing entry, differ.
        if got.len() < audit_invariants::CAP {
            for (k, v) in want.iter().enumerate() {
                if let Some(v) = v.as_ref().filter(|v| v.len() > 1) {
                    let mut bad = want.clone();
                    bad[k] = Some(v[1..].to_vec());
                    assert_ne!(tail, &bad[..], "{name}: a shifted payload is caught");
                }
            }
            if !want.is_empty() {
                assert_ne!(tail, &want[1..], "{name}: a missing entry is caught");
            }
        }
    }
    assert!(carriers > 0, "some HEIC seed has a carrier with a payload");
    assert!(none_regions > 0, "some HEIC seed has an XMP or ICC region");
}

// ── SPEC-087: the JPEG harness models only what it can predict ──────────────

/// `rewrite_invariants::models` equals what `strip` does: true exactly for a
/// JPEG and for the sniffs the library refuses whole (`NotJpeg` or
/// `Unsupported`). A format that becomes strippable (or one that stops being
/// so) turns this red, naming the variant, until the harness learns it.
#[test]
fn jpeg_harness_models_exactly_the_formats_strip_refuses() {
    use exif_core::audit::{sniff, Sniffed};

    fn padded(magic: &[u8]) -> Vec<u8> {
        let mut v = magic.to_vec();
        v.resize(v.len().max(12), 0);
        v
    }
    let samples: Vec<(Sniffed, Vec<u8>)> = vec![
        (Sniffed::Jpeg, padded(&[0xFF, 0xD8])),
        (Sniffed::Tiff, padded(b"II*\0")),
        (Sniffed::BigTiff, padded(b"II+\0")),
        (
            Sniffed::Png,
            padded(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]),
        ),
        (Sniffed::Webp, padded(b"RIFF\0\0\0\0WEBP")),
        (Sniffed::Heic, padded(b"\0\0\0\x18ftypheic")),
        (Sniffed::Gif, padded(b"GIF89a")),
        (Sniffed::Empty, Vec::new()),
        (Sniffed::Unknown, vec![0x01, 0x02, 0x03, 0x04]),
    ];

    let mut seen = Vec::new();
    for (want, bytes) in &samples {
        let got = sniff(bytes);
        assert_eq!(got, *want, "sample for {want:?} sniffs as {got:?}");
        assert!(!seen.contains(&got), "{got:?} sampled twice");
        seen.push(got);
    }
    assert_eq!(seen.len(), 9, "one sample per Sniffed variant: {seen:?}");

    // Every policy `decode` can produce: the five presets, `Custom(none)`, a
    // `Custom` from a full mask, and the fall-through to `All`.
    let policies: Vec<_> = (0u8..=7)
        .map(|b| rewrite_invariants::decode(&[b, 0xFF, 0xFF, 0xFF]).0)
        .collect();

    for (variant, bytes) in &samples {
        for policy in &policies {
            let refused = matches!(
                exif_core::strip(bytes, *policy),
                Err(exif_core::StripError::NotJpeg | exif_core::StripError::Unsupported { .. })
            );
            let models = rewrite_invariants::models(sniff(bytes));
            assert_eq!(
                models,
                *variant == Sniffed::Jpeg || refused,
                "{variant:?} under policy {}: models = {models}, strip refuses whole = {refused}",
                policy.name()
            );
        }
    }
}

// ── SPEC-088: an empty kept range never blocks an edit ──────────────────────

/// A JPEG built by hand (no library writer): SOI, one `Exif\0\0` APP1 with a
/// little-endian TIFF, EOI. IFD0 holds Model (ASCII, 18 bytes, out of line at
/// 56..74); IFD1 holds `0x0201` = 60 (strictly inside Model's value) and
/// `0x0202` = `thumb_len`.
fn jpeg_with_thumbnail_inside_model(thumb_len: u32) -> Vec<u8> {
    let mut t: Vec<u8> = b"II*\0".to_vec();
    t.extend(8u32.to_le_bytes()); // IFD0 at 8
    t.extend(1u16.to_le_bytes()); // IFD0: one entry
    t.extend(0x0110u16.to_le_bytes()); // Model
    t.extend(2u16.to_le_bytes()); // ASCII
    t.extend(18u32.to_le_bytes());
    t.extend(56u32.to_le_bytes()); // value at 56..74
    t.extend(26u32.to_le_bytes()); // next IFD at 26
    t.extend(2u16.to_le_bytes()); // IFD1: two entries
    for (tag, v) in [(0x0201u16, 60u32), (0x0202, thumb_len)] {
        t.extend(tag.to_le_bytes());
        t.extend(4u16.to_le_bytes()); // LONG
        t.extend(1u32.to_le_bytes());
        t.extend(v.to_le_bytes());
    }
    t.extend(0u32.to_le_bytes()); // no further IFD
    assert_eq!(t.len(), 56);
    t.extend(b"Camera Model Name\0"); // 18 bytes
    let mut app1 = b"Exif\0\0".to_vec();
    app1.extend(t);
    let mut j = vec![0xFF, 0xD8, 0xFF, 0xE1];
    j.extend(u16::try_from(app1.len() + 2).unwrap().to_be_bytes());
    j.extend(app1);
    j.extend([0xFF, 0xD9]);
    j
}

/// A thumbnail of length 0 holds no bytes, so it cannot be touched by the
/// scrub of the Model value it points into: the library edits and the harness
/// agrees. With one byte the pointer lies inside the scrub: both refuse.
#[test]
fn jpeg_harness_ignores_an_empty_kept_thumbnail() {
    // Custom policy: CameraModel only (bit 10 of `Category::ALL`), no Thumbnail.
    let (policy, _) = rewrite_invariants::decode(&[6, 0x00, 0x04]);
    let spec = policy.spec();
    assert!(
        spec.contains(exif_core::audit::Category::CameraModel)
            && !spec.contains(exif_core::audit::Category::Thumbnail),
        "the policy strips CameraModel and keeps Thumbnail"
    );

    let empty = jpeg_with_thumbnail_inside_model(0);
    assert!(
        exif_core::write::strip(&empty, policy).is_ok(),
        "the library edits an empty thumbnail inside a scrub"
    );
    // `check_input` alone cannot show the refusal side: its guards accept a
    // library refusal against any harness prediction (fail closed). So the
    // harness's own prediction is asserted for both cases.
    assert!(
        matches!(
            rewrite_invariants::predict(&empty, spec),
            rewrite_invariants::Pred::Ok { .. }
        ),
        "the harness edits an empty thumbnail inside a scrub"
    );
    rewrite_invariants::check_input(&empty, policy);

    let one = jpeg_with_thumbnail_inside_model(1);
    assert!(
        exif_core::write::strip(&one, policy).is_err(),
        "the library refuses a one-byte thumbnail inside a scrub"
    );
    assert!(
        matches!(
            rewrite_invariants::predict(&one, spec),
            rewrite_invariants::Pred::EntryRefused
        ),
        "the harness refuses a one-byte thumbnail inside a scrub"
    );
    rewrite_invariants::check_input(&one, policy);
}

// ── SPEC-095: the `rewrite_jpeg` harness and a cut-off JPEG ─────────────────

#[test]
fn rewrite_jpeg_harness_holds_on_cut_seeds() {
    let seeds = rewrite_seed_files();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    let checked = std::sync::atomic::AtomicUsize::new(0);
    let bad = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let Some((name, data)) = seeds.get(i) else {
                    break;
                };
                let (_, jpeg) = rewrite_invariants::decode(data);
                let head = data.len() - jpeg.len();
                // Every length of a short seed, else 60 or more spread over it.
                let step = (jpeg.len() / 60).max(1);
                for cut in (0..=jpeg.len()).step_by(step) {
                    checked.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    let v = &data[..head + cut];
                    if std::panic::catch_unwind(|| rewrite_invariants::check(v)).is_err() {
                        bad.lock().unwrap().push((name.clone(), cut));
                        break;
                    }
                }
            });
        }
    });
    let bad = bad.into_inner().unwrap();
    let checked = checked.into_inner();
    println!("rewrite_jpeg_harness_holds_on_cut_seeds: {checked} cut seeds");
    assert!(
        bad.is_empty(),
        "the harness fails on a cut of {} seeds, e.g. {:?}",
        bad.len(),
        &bad[..bad.len().min(5)]
    );
}

#[test]
fn rewrite_jpeg_harness_accepts_the_refusal_of_joined_fill_and_stray_bytes() {
    // `FF D8 FF FF`, a comment, stray bytes: removing the comment makes the
    // joined bytes a segment past the end, and the library refuses (e).
    let tails: [&[u8]; 4] = [
        &[0x41, 0x10, 0x00, 0xFF],
        &[0x41, 0x10, 0x00, 0xFF, 0xE1, 0x00],
        &[0xE1, 0x10, 0x00, 0xFF],
        &[0x41, 0x00, 0x03, 0xFF],
    ];
    for tail in tails {
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xFF, 0xFF, 0xFE, 0x00, 0x08];
        jpeg.extend_from_slice(b"SECRET");
        jpeg.extend_from_slice(tail);
        for head in [vec![3u8], vec![4], vec![7], vec![6, 0x88, 0x00]] {
            let mut v = head;
            v.extend_from_slice(&jpeg);
            rewrite_invariants::check(&v);
        }
        let joined = tail[1..3] != [0x00, 0x03];
        assert_eq!(
            matches!(
                exif_core::strip(&jpeg, exif_core::StripPolicy::Everything),
                Err(exif_core::StripError::VerifyFailed {
                    check: exif_core::write::Check::Idempotent
                })
            ),
            joined,
            "{tail:02x?}"
        );
    }
}
