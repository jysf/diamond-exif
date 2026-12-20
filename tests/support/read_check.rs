//! SPEC-071: the read-succeeded check on a `-T` record, replay and live.
//!
//! The rule is `oracle::check_evidence` (the family's type and no error, or
//! exactly the record's `oracle::READ_FAILS` row); this file applies it to a
//! parsed `tools::Record` and to a live run of
//! `exiftool -T -FileTypeExtension -Error`. It is separate from `oracle.rs`
//! because the mutation probes copy `oracle.rs` into a crate that has no
//! `tools`. Test support only (`#[path]`-included by the five `-T` parity
//! judges).

#![allow(dead_code)]

use crate::oracle::{check_evidence, Family};
use crate::tools;

/// The replay check: the record `rec` named `name` is read-succeeded as
/// `family`, or is exactly its `READ_FAILS` row. A record that ExifTool was not
/// run on (`# outcome:`) has no reading to check.
pub fn check_read(name: &str, rec: &tools::Record, family: Family) -> Result<(), String> {
    if rec.outcome.is_some() {
        return Ok(());
    }
    check_evidence(name, rec.filetype.as_deref(), rec.error.as_deref(), family)
}

/// The live check: run `exiftool -T -FileTypeExtension -Error` on `path`,
/// require the same of it as [`check_read`], and require the live evidence to
/// equal the record's.
pub fn check_live_read(
    name: &str,
    path: &std::path::Path,
    rec: &tools::Record,
    family: Family,
) -> Result<(), String> {
    let (filetype, error) = tools::exiftool_evidence(path)
        .map_err(|e| format!("check_read: {name}: the evidence run failed: {e}"))?;
    check_evidence(name, Some(&filetype), Some(&error), family)?;
    if rec.filetype.as_deref() != Some(filetype.as_str())
        || rec.error.as_deref() != Some(error.as_str())
    {
        return Err(format!(
            "check_read: {name}: the committed record is stale (run `just oracle-record`): live \
             filetype {filetype:?}, error {error:?}; recorded filetype {:?}, error {:?}",
            rec.filetype, rec.error
        ));
    }
    Ok(())
}
