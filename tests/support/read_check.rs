//! SPEC-071: the read-succeeded check on a `-T` record, replay and live.
//!
//! The rule is `oracle::check_evidence` (the family's type and no error, or
//! exactly the record's `oracle::READ_FAILS` row); this file applies it to a
//! parsed `tools::Record` and to a live run of
//! `exiftool -T -FileTypeExtension -Error`. It is separate from `oracle.rs`
//! because the mutation probes copy `oracle.rs` into a crate that has no
//! `tools`. Test support only (`#[path]`-included by the five `-T` parity
//! judges; SPEC-076 adds the judges outside part 1 and
//! [`check_direct_live_read`], for bytes with no record; SPEC-078 adds
//! [`check_listing_read`], `oracle::read_succeeded` with no exemption on the
//! `-a -u -G1 -H -s` listing of the PNG and WebP strip live tests).

#![allow(dead_code)]

use crate::oracle::{check_evidence, read_succeeded, Family};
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

/// SPEC-076: the live check on bytes that have no committed record (a mutated
/// or truncated file). Run `exiftool -T -FileTypeExtension -Error` on `path`
/// and require `oracle::read_succeeded` as `family`. There is no exemption
/// table: a file with no record has no `READ_FAILS` row. The messages start
/// `check_read:` and name `label`.
pub fn check_direct_live_read(
    label: &str,
    path: &std::path::Path,
    family: Family,
) -> Result<(), String> {
    let (filetype, error) = tools::exiftool_evidence(path)
        .map_err(|e| format!("check_read: {label}: the evidence run failed: {e}"))?;
    if !read_succeeded(&filetype, &error, family) {
        return Err(format!(
            "check_read: {label}: ExifTool did not read these bytes as {:?}: filetype \
             {filetype:?}, error {error:?} (a direct reading has no READ_FAILS row)",
            family.ext()
        ));
    }
    Ok(())
}

/// SPEC-078: the read check on the text of an `exiftool -a -u -G1 -H -s`
/// listing, the one the strip live tests already make (no extra run).
///
/// The listing needs exactly one `[File] FileTypeExtension` line (the type; `-H`
/// without `-n` prints it lower case, as `Family::ext`) and at most one
/// `[ExifTool] Error` line; the pair must pass `oracle::read_succeeded`. Lines
/// are split the way the live files' `parse` does (`[Group]`, then the tag ID
/// and name, then ` : value`), so a value that says `Error` is not an `Error`
/// line. There is no exemption table. The messages start `check_read:` and name
/// `label`, the type and the error.
pub fn check_listing_read(label: &str, listing: &str, family: Family) -> Result<(), String> {
    let mut types: Vec<&str> = Vec::new();
    let mut errors: Vec<&str> = Vec::new();
    for line in listing.lines() {
        let Some(rest) = line.strip_prefix('[') else {
            continue;
        };
        let Some((group, rest)) = rest.split_once(']') else {
            continue;
        };
        let Some((left, value)) = rest.split_once(" : ").or_else(|| rest.split_once(':')) else {
            continue;
        };
        let Some(name) = left.split_whitespace().last() else {
            continue;
        };
        if group == "File" && name == "FileTypeExtension" {
            types.push(value.trim());
        } else if group == "ExifTool" && name == "Error" {
            errors.push(value.trim());
        }
    }
    let filetype = match types.as_slice() {
        [one] => *one,
        [] => {
            return Err(format!(
                "check_read: {label}: no `[File] FileTypeExtension` line in the listing, so \
                 ExifTool's reading cannot be shown to have succeeded (errors {errors:?})"
            ))
        }
        many => {
            return Err(format!(
                "check_read: {label}: {} `[File] FileTypeExtension` lines {many:?}, wanted exactly \
                 one",
                many.len()
            ))
        }
    };
    let error = match errors.as_slice() {
        [] => "-",
        [one] => *one,
        many => {
            return Err(format!(
                "check_read: {label}: {} `[ExifTool] Error` lines {many:?} (type {filetype:?}), \
                 wanted at most one",
                many.len()
            ))
        }
    };
    if !read_succeeded(filetype, error, family) {
        return Err(format!(
            "check_read: {label}: ExifTool did not read these bytes as {:?}: type {filetype:?}, \
             error {error:?} (a listing has no READ_FAILS row)",
            family.ext()
        ));
    }
    Ok(())
}
