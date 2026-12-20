//! SPEC-072: the read-succeeded check on an `exiftool -a -u -G1 -s -t -n`
//! listing section, for the strip judges (JPEG and TIFF/DNG).
//!
//! A section proves ExifTool read the file when it has exactly one
//! `File:FileTypeExtension` line equal to the type expected for that file and
//! no `ExifTool:Error` line. ExifTool prints a failure on stdout as a listing
//! line (`File:FileTypeExtension TXT` for text, `ExifTool:Error` for a format
//! error), so a section of an unread file is not empty, it is wrong. The
//! `-n` flag prints the type in upper case (`JPG`, `TIF`, `DNG`); values are
//! compared exactly. Pure: no I/O, no dependency on `tools` or `oracle`.
//! Test support only (`#[path]`-included by both strip judges and by
//! `examples/oracle_record.rs`, whose `strip_records` and `tiff_records`
//! call it).

#![allow(dead_code)]

/// Check one section. `lines` is `(group, tag, value)` per listing line;
/// `label` names the record and section for the message.
///
/// RED STUB (SPEC-072 build, red commit only): accepts everything.
pub fn check_listing<'a>(
    _label: &str,
    _lines: impl IntoIterator<Item = (&'a str, &'a str, &'a str)>,
    _want: &str,
) -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check_listing;

    fn ty(v: &'static str) -> (&'static str, &'static str, &'static str) {
        ("File", "FileTypeExtension", v)
    }

    #[test]
    fn exactly_the_wanted_type_passes() {
        let l = [ty("JPG"), ("IFD0", "Make", "x")];
        assert_eq!(check_listing("r s", l, "JPG"), Ok(()));
    }

    #[test]
    fn a_missing_type_line_fails() {
        let e = check_listing("r s", [("IFD0", "Make", "x")], "JPG").unwrap_err();
        assert!(e.starts_with("listing_read: r s:"), "{e}");
        assert!(e.contains("no File:FileTypeExtension"), "{e}");
    }

    #[test]
    fn two_type_lines_fail() {
        let e = check_listing("r s", [ty("JPG"), ty("JPG")], "JPG").unwrap_err();
        assert!(e.starts_with("listing_read: r s:"), "{e}");
        assert!(e.contains("2 File:FileTypeExtension"), "{e}");
    }

    #[test]
    fn a_wrong_type_fails_and_names_it() {
        let e = check_listing("r s", [ty("TXT")], "JPG").unwrap_err();
        assert!(e.starts_with("listing_read: r s:"), "{e}");
        assert!(e.contains("TXT"), "{e}");
    }

    #[test]
    fn a_right_type_with_an_error_line_fails_and_names_the_error() {
        let l = [ty("JPG"), ("ExifTool", "Error", "File format error")];
        let e = check_listing("r s", l, "JPG").unwrap_err();
        assert!(e.starts_with("listing_read: r s:"), "{e}");
        assert!(e.contains("File format error"), "{e}");
    }

    #[test]
    fn the_wanted_type_is_compared_exactly_so_lower_case_fails() {
        let e = check_listing("r s", [ty("JPG")], "jpg").unwrap_err();
        assert!(e.starts_with("listing_read: r s:"), "{e}");
    }
}
