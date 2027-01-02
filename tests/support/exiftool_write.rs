//! ExifTool's own writer, run as a tool (DEC-023 rules 4 and 5): the two write
//! operations, the exit-code rule, and the digest that binds a record to the
//! bytes it was read from.
//!
//! Shared by the PNG and WebP records (`i3_records.rs`, which re-exports it)
//! and the JPEG, TIFF and DNG ones (`write_records.rs`, SPEC-092). The one copy
//! of the exit-code rule. ExifTool is run, never read or linked.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::tools;

/// ExifTool's own writes, as `(section name, arguments before the output
/// option)`. `-m` is never passed (DEC-023 rule 4): a `[minor]` error must
/// stay visible.
pub const WRITE_OPS: [(&str, &str); 2] =
    [("exiftool:all", "-all="), ("exiftool:gps:all", "-gps:all=")];

/// 64-bit FNV-1a, written out (no dependency, DEC-023 rule 1).
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The `# output:` line of a strip's bytes.
pub fn output_line(bytes: &[u8]) -> String {
    format!("# output: {} {:016x}", bytes.len(), fnv1a64(bytes))
}

/// A path that does not exist yet (an existing output path is exit 1, DEC-023
/// rule 5).
fn fresh_path(label: &str, ext: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "diamond-exif-i3-{}-{n}-{label}.{ext}",
        std::process::id()
    ))
}

/// What a write run came to (DEC-023 rule 5, measured on 13.55: exit 0 exactly
/// when the output file exists).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteResult {
    /// Exit 0 and the file exists.
    Written(PathBuf),
    /// Exit 1 and no file: the first `Error:` line (paths replaced).
    Refused(String),
    /// Anything else. A test fails on it; it is never a skip.
    ToolError(String),
}

/// Classify one write run from its exit code, whether the output file exists
/// and stderr. The only place the rule lives.
pub fn classify_write(code: Option<i32>, exists: bool, stderr: &str, out: &Path) -> WriteResult {
    match (code, exists) {
        (Some(0), true) => WriteResult::Written(out.to_path_buf()),
        (Some(1), false) => {
            let first = stderr
                .lines()
                .find(|l| l.starts_with("Error:"))
                .unwrap_or("Error: (no Error line)");
            WriteResult::Refused(first.trim_end().to_string())
        }
        (code, exists) => WriteResult::ToolError(format!(
            "exit {code:?} with output file exists={exists}; stderr: {}",
            stderr.lines().next().unwrap_or("")
        )),
    }
}

/// Run `exiftool <op> -o <fresh path> <input>` on `bytes`. Never `-m`.
pub fn exiftool_write(label: &str, ext: &str, op: &str, bytes: &[u8]) -> WriteResult {
    let input = match tools::temp_file_with_ext(label, ext, bytes) {
        Ok(p) => p,
        Err(e) => return WriteResult::ToolError(e.to_string()),
    };
    let out = fresh_path(label, ext);
    let args = vec![op.to_string(), "-o".to_string(), out.display().to_string()];
    let run = tools::run_tool("exiftool", &args, &input);
    let _ = std::fs::remove_file(&input);
    let run = match run {
        Ok(r) => r,
        Err(e) => return WriteResult::ToolError(e.to_string()),
    };
    // Machine paths out of the error line: the temporary input and output.
    let stderr = tools::decode_lossless(&run.stderr)
        .replace(&out.display().to_string(), "<out>")
        .replace(&input.display().to_string(), "<file>");
    let stderr = tools::strip_perl_lib_dir(&stderr);
    classify_write(run.status.code(), out.exists(), &stderr, &out)
}
