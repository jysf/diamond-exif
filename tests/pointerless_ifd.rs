//! SPEC-066 (DEC-001 amendment of 2026-12-18): an IFD whose entry table ends at
//! the data end with 0 or 2 bytes of its next-IFD word is read and flagged.
//! Here: what the audit says of each container's shape (`issues`, not
//! `unreadable`), and that the writer still refuses the block as not clean.
//! Fixtures are the oracle builders' (`ifd0-next-missing`, ...): the same bytes
//! ExifTool's records were taken from.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

#[path = "support/oracle_heic.rs"]
mod oracle_heic;
#[path = "support/oracle_jpeg.rs"]
mod oracle_jpeg;
#[path = "support/oracle_png.rs"]
mod oracle_png;
#[path = "support/oracle_tiff.rs"]
mod oracle_tiff;
#[path = "support/oracle_webp.rs"]
mod oracle_webp;

use exif_core::audit::{audit, Category, ContainerKind};
use exif_core::report::{status_of, FileResult, Status};
use exif_core::write::UneditableReason;
use exif_core::{strip, StripError, StripPolicy};

/// One container: its kind, the name prefix of its fixtures, and every fixture.
type Family = (ContainerKind, &'static str, Vec<(String, Vec<u8>)>);

fn families() -> Vec<Family> {
    vec![
        (
            ContainerKind::Tiff,
            "",
            oracle_tiff::fixtures()
                .into_iter()
                .map(|(n, b)| (n.to_string(), b))
                .collect(),
        ),
        (ContainerKind::Jpeg, "jpeg-", oracle_jpeg::fixtures()),
        (ContainerKind::Png, "png-", oracle_png::fixtures()),
        (ContainerKind::Webp, "webp-", oracle_webp::fixtures()),
        (ContainerKind::Heic, "heic-", oracle_heic::fixtures()),
    ]
}

fn shape<'a>(family: &'a Family, name: &str) -> &'a [u8] {
    let full = format!("{}{name}", family.1);
    &family
        .2
        .iter()
        .find(|(n, _)| *n == full)
        .unwrap_or_else(|| panic!("no fixture {full}"))
        .1
}

#[test]
fn a_pointerless_ifd0_is_audited_with_issues_not_unreadable() {
    for family in families() {
        // 0 and 2 bytes: read, flagged (status `issues`), with the camera model.
        for name in ["ifd0-next-missing", "ifd0-next-two-bytes"] {
            let bytes = shape(&family, name);
            let a = audit(bytes);
            let what = format!("{:?} {name}", family.0);
            assert_eq!(a.kind(), family.0, "{what}");
            assert!(!a.health().clean, "{what}: not clean");
            assert_eq!(a.health().failed_blocks, 0, "{what}: the block was read");
            assert_eq!(
                a.health().exif_issues,
                1,
                "{what}: exactly the missing word"
            );
            assert!(
                a.findings_in(Category::CameraModel).next().is_some(),
                "{what}: Make and Model are found"
            );
            assert_eq!(
                status_of(&FileResult::Audited(a)),
                Status::Issues,
                "{what}: status"
            );
        }
        // The Exif IFD last in the data: the same.
        let bytes = shape(&family, "exif-ifd-next-missing");
        let a = audit(bytes);
        let what = format!("{:?} exif-ifd-next-missing", family.0);
        assert_eq!(a.health().failed_blocks, 0, "{what}");
        assert_eq!(a.health().exif_issues, 1, "{what}");
        assert_eq!(status_of(&FileResult::Audited(a)), Status::Issues, "{what}");
        // 3 bytes: unchanged, nothing is read (ExifTool reads nothing either).
        let bytes = shape(&family, "ifd0-next-three-bytes");
        let a = audit(bytes);
        let what = format!("{:?} ifd0-next-three-bytes", family.0);
        assert!(!a.health().clean, "{what}");
        assert_eq!(a.health().failed_blocks, 1, "{what}");
        assert!(
            a.findings_in(Category::CameraModel).next().is_none(),
            "{what}"
        );
        assert_eq!(
            status_of(&FileResult::Audited(a)),
            Status::Unreadable,
            "{what}"
        );
    }
}

#[test]
fn strip_refuses_a_pointerless_block() {
    // JPEG, PNG, WebP and TIFF have a writer (HEIC has none). The block is not
    // clean, so a policy that edits its entries refuses it, writing no bytes;
    // no writer source changed for this (SPEC-066 AC6).
    for family in families() {
        if family.0 == ContainerKind::Heic {
            continue;
        }
        for name in [
            "ifd0-next-missing",
            "ifd0-next-two-bytes",
            "exif-ifd-next-missing",
        ] {
            let bytes = shape(&family, name);
            // The presets that edit entries inside the block. (`All` and
            // `Everything` drop a JPEG's or a WebP's whole Exif region without
            // reading it, which is a removal, not an edit of this block.)
            for policy in [StripPolicy::Gps, StripPolicy::GpsAndDevice] {
                let what = format!("{:?} {name} {policy:?}", family.0);
                match strip(bytes, policy) {
                    Err(StripError::Uneditable { reason, .. }) => {
                        assert_eq!(reason, UneditableReason::BlockNotClean, "{what}");
                    }
                    other => panic!("{what}: expected a BlockNotClean refusal, got {other:?}"),
                }
            }
        }
    }
}
