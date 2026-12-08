//! The judge of SPEC-025, SPEC-041 and SPEC-026: does ExifTool read a placed
//! Exif block as it reads the source, less what the library says it left out?
//!
//! One copy, shared by the live test (`tests/exif_block_live.rs`), the replay
//! and red-proof tests (`tests/exif_block_oracle.rs`) and the recorder
//! (`examples/oracle_record.rs`, through `tests/support/exif_block_records.rs`).
//! It holds the selector list, the parser of ExifTool's `-H` text, the pins (the
//! differences that are the point of a shape, not a fault) and [`judge`].
//!
//! The judge reads what ExifTool PRINTS (the SPEC-037 lesson), never the
//! library's own self-check. `-u` is in the selectors since SPEC-026: without
//! it ExifTool does not print a tag it has no name for, and `every-type`'s
//! 0xF1xx and 0xF2xx entries never reached the comparison. ExifTool is run,
//! never read or linked.
//!
//! What ExifTool's output is decoded from, and what the judge still cannot see
//! (SPEC-026 verify round 1):
//!
//! - ExifTool's stdout is decoded by [`decode_lossless`], never by
//!   `String::from_utf8_lossy`: two values differing in a byte that is not valid
//!   UTF-8 both became U+FFFD and compared equal. Each such byte is now `\xNN`.
//! - `-ec` is in the selectors: without it ExifTool prints every C0 control
//!   byte of a value as `.`, so `0x01` and `0x02` read alike.
//! - A value ExifTool does not decode is read by its bytes (SPEC-050). List mode
//!   prints it as `(Binary data N bytes, use -b option to extract)`, so two
//!   values of one length looked alike. When a listing holds such a line,
//!   [`read_block_text`] runs ExifTool a second time over the same files with
//!   [`BLOB_SELECTORS`] and a `-Group:Name` for each such tag (`-j -b -G1:4`:
//!   JSON with `-b` gives each value's bytes,
//!   as `base64:...` or, when printable, as the text itself) and [`fill_blobs`]
//!   rewrites the line to `(Binary data N bytes: <hex>)`. The listing keeps its
//!   form; only such lines change. The pairing: the JSON object whose
//!   `SourceFile` is the section's header path, and, per `(group, name)`, the
//!   section's lines and the object's keys (`group:name`, `group:CopyN:name`)
//!   in order of appearance, which ExifTool keeps (measured with repeated
//!   tags). A count that differs, a missing key, a value that is not a string,
//!   bad base64 or a byte count other than the line's `N` is an `Err`, never a
//!   skip. A run whose listing holds no such line makes no second run.
//!
//! `#[path]`-included. It uses `exif_core` only for [`group_of`].

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use exif_core::write::BlockIfd;

/// One printed entry: group, tag id (`0x....`, or `-` for a warning), name,
/// value.
pub type Line = (String, String, String, String);

/// A pinned entry: group, id, name, value.
pub type Pin = (&'static str, &'static str, &'static str, &'static str);

/// The ExifTool selectors every read of a source or a placed file uses: list
/// mode with the hex id (`-H`), unnamed tags too (`-u`), the three block IFDs
/// and the warnings. `-m` is never given (DEC-023).
pub const SELECTORS: [&str; 11] = [
    "-a",
    "-G1",
    "-s",
    "-n",
    "-H",
    "-u",
    "-ec",
    "-Warning",
    "-ExifIFD:All",
    "-GPS:All",
    "-InteropIFD:All",
];

/// ExifTool's output as text, without loss. Valid UTF-8 passes through; each
/// byte of an invalid sequence becomes `\xNN` (two lower-case hex digits); and
/// a literal backslash becomes `\\`, so a `\xNN` in the result is always one of
/// ours and the mapping from bytes to text is one to one. (`-ec` makes ExifTool
/// itself print control characters as `\x01` and a backslash as `\\`; those come
/// out here as `\\x01` and `\\\\`, still distinct from an escaped byte.)
pub fn decode_lossless(bytes: &[u8]) -> String {
    fn push(out: &mut String, text: &str) {
        for c in text.chars() {
            if c == '\\' {
                out.push_str("\\\\");
            } else {
                out.push(c);
            }
        }
    }
    let mut out = String::with_capacity(bytes.len());
    let mut rest = bytes;
    loop {
        match std::str::from_utf8(rest) {
            Ok(text) => {
                push(&mut out, text);
                return out;
            }
            Err(e) => {
                let (good, bad) = rest.split_at(e.valid_up_to());
                push(&mut out, &String::from_utf8_lossy(good));
                // `None`: the input ends inside a sequence; every byte left is bad.
                let n = e.error_len().unwrap_or(bad.len());
                for b in &bad[..n] {
                    out.push_str(&format!("\\x{b:02x}"));
                }
                rest = &bad[n..];
            }
        }
    }
}

/// [`SELECTORS`] as owned strings, for `run_tool_with_limit`.
pub fn selector_args() -> Vec<String> {
    SELECTORS.iter().map(|s| (*s).to_string()).collect()
}

/// The selectors of the second run, made only when a listing holds an undecoded
/// value (SPEC-050): JSON with `-b`, which gives each value's bytes. `-G1:4`
/// keeps both entries of a repeated tag (`Copy1:`); there is no `-H` and no
/// `-ec` (JSON escapes control bytes itself). `-m` is never given (DEC-023).
pub const BLOB_SELECTORS: [&str; 11] = [
    "-j",
    "-b",
    "-a",
    "-G1:4",
    "-s",
    "-n",
    "-u",
    "-Warning",
    "-ExifIFD:All",
    "-GPS:All",
    "-InteropIFD:All",
];

/// [`BLOB_SELECTORS`] as owned strings.
pub fn blob_selector_args() -> Vec<String> {
    BLOB_SELECTORS.iter().map(|s| (*s).to_string()).collect()
}

/// The `N` of a value that is exactly `(Binary data N bytes, use -b option to
/// extract)` (N decimal digits), or `None`.
fn blob_length(value: &str) -> Option<usize> {
    let digits = value
        .strip_prefix("(Binary data ")?
        .strip_suffix(" bytes, use -b option to extract)")?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// The `(group, name)` of every line whose value is an undecoded blob.
fn blob_tags(text: &str) -> BTreeSet<(String, String)> {
    text.lines()
        .filter_map(parse_line)
        .filter(|l| blob_length(&l.3).is_some())
        .map(|l| (l.0, l.2))
        .collect()
}

/// Whether any line's value is `(Binary data N bytes, use -b option to
/// extract)`: a value ExifTool does not decode, which list mode shows by its
/// length only.
pub fn has_blob(text: &str) -> bool {
    text.lines()
        .filter_map(parse_line)
        .any(|l| blob_length(&l.3).is_some())
}

// ── reading `exiftool -j` ───────────────────────────────────────────────────

/// The end of the JSON value that starts at `i` (after whitespace).
pub fn skip_value(b: &[u8], mut i: usize) -> usize {
    while b.get(i).is_some_and(|c| c.is_ascii_whitespace()) {
        i += 1;
    }
    match b.get(i) {
        Some(b'"') => {
            i += 1;
            while let Some(c) = b.get(i) {
                match c {
                    b'\\' => i += 2,
                    b'"' => return i + 1,
                    _ => i += 1,
                }
            }
            i
        }
        Some(b'[' | b'{') => {
            let mut depth = 0usize;
            while let Some(c) = b.get(i) {
                match c {
                    b'"' => {
                        i = skip_value(b, i);
                        continue;
                    }
                    b'[' | b'{' => depth += 1,
                    b']' | b'}' => {
                        depth -= 1;
                        if depth == 0 {
                            return i + 1;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            i
        }
        _ => {
            while b
                .get(i)
                .is_some_and(|c| !matches!(c, b',' | b'}' | b']') && !c.is_ascii_whitespace())
            {
                i += 1;
            }
            i
        }
    }
}

/// ExifTool's JSON stdout as text, or an `Err` for a byte that is not UTF-8.
/// Strict, not `decode_lossless`: that escapes `\` as `\\`, which would turn
/// the `\"` inside a JSON string into `\\"` and end the string early in
/// `skip_value`. The `Err` names the byte's offset and shows the bytes around
/// it through `decode_lossless`, so the message itself loses nothing.
pub fn json_text(stdout: &[u8]) -> Result<String, String> {
    match std::str::from_utf8(stdout) {
        Ok(text) => Ok(text.to_owned()),
        Err(e) => {
            let at = e.valid_up_to();
            let window = &stdout[at.saturating_sub(8)..(at + 8).min(stdout.len())];
            Err(format!(
                "ExifTool's JSON is not UTF-8: invalid byte at offset {at}, near `{}`",
                decode_lossless(window)
            ))
        }
    }
}

/// One file's object of `exiftool -j`: its keys in order, each with the raw
/// JSON text of its value.
type JsonObject = Vec<(String, String)>;

/// The objects of a top-level JSON array, in order, keys unescaped. Unlike the
/// order sweep's `parse_json` it keeps the order and every key: the pairing of
/// [`fill_blobs`] rests on both.
fn json_objects(text: &str) -> Result<Vec<JsonObject>, String> {
    let b = text.as_bytes();
    let skip_space = |mut i: usize, also: &[u8]| {
        while b
            .get(i)
            .is_some_and(|c| c.is_ascii_whitespace() || also.contains(c))
        {
            i += 1;
        }
        i
    };
    let mut i = skip_space(0, &[]);
    if b.get(i) != Some(&b'[') {
        return Err(format!("the JSON is not an array (at offset {i})"));
    }
    i += 1;
    let mut objects = Vec::new();
    loop {
        i = skip_space(i, b",");
        match b.get(i) {
            Some(b']') => return Ok(objects),
            Some(b'{') => i += 1,
            _ => return Err(format!("the JSON array has no object at offset {i}")),
        }
        let mut object = JsonObject::new();
        loop {
            i = skip_space(i, b",");
            match b.get(i) {
                Some(b'}') => {
                    i += 1;
                    break;
                }
                Some(b'"') => {}
                _ => return Err(format!("the JSON object has no key at offset {i}")),
            }
            let key_end = skip_value(b, i);
            let key = json_unescape(text.get(i..key_end).unwrap_or(""))
                .map_err(|e| format!("a JSON key at offset {i}: {e}"))?;
            i = skip_space(key_end, &[]);
            if b.get(i) != Some(&b':') {
                return Err(format!("no `:` after the key {key:?}"));
            }
            i = skip_space(i + 1, &[]);
            let end = skip_value(b, i);
            if end == i {
                return Err(format!("no value for the key {key:?}"));
            }
            object.push((key, text.get(i..end).unwrap_or("").to_string()));
            i = end;
        }
        objects.push(object);
    }
}

/// A JSON string (quotes included) as text: `\" \\ \/ \b \f \n \r \t`,
/// `\uXXXX` and surrogate pairs; any other escape, or a lone surrogate, is an
/// `Err`.
fn json_unescape(raw: &str) -> Result<String, String> {
    let inner = raw
        .strip_prefix('"')
        .and_then(|r| r.strip_suffix('"'))
        .ok_or_else(|| "not a string or a number".to_string())?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    let hex4 = |chars: &mut std::str::Chars| -> Result<u32, String> {
        let mut n = 0u32;
        for _ in 0..4 {
            let d = chars
                .next()
                .and_then(|c| c.to_digit(16))
                .ok_or_else(|| "invalid escape: `\\u` needs four hex digits".to_string())?;
            n = n * 16 + d;
        }
        Ok(n)
    };
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some('/') => out.push('/'),
            Some('b') => out.push('\u{8}'),
            Some('f') => out.push('\u{c}'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('u') => {
                let first = hex4(&mut chars)?;
                let code = match first {
                    0xD800..=0xDBFF => {
                        if chars.next() != Some('\\') || chars.next() != Some('u') {
                            return Err("invalid escape: a high surrogate alone".to_string());
                        }
                        let low = hex4(&mut chars)?;
                        if !(0xDC00..=0xDFFF).contains(&low) {
                            return Err("invalid escape: a high surrogate and no low".to_string());
                        }
                        0x10000 + ((first - 0xD800) << 10) + (low - 0xDC00)
                    }
                    0xDC00..=0xDFFF => {
                        return Err("invalid escape: a low surrogate alone".to_string())
                    }
                    other => other,
                };
                out.push(
                    char::from_u32(code).ok_or_else(|| format!("invalid escape: U+{code:04X}"))?,
                );
            }
            Some(other) => return Err(format!("invalid escape `\\{other}`")),
            None => return Err("invalid escape: a backslash ends the string".to_string()),
        }
    }
    Ok(out)
}

/// Standard-alphabet base64 with `=` padding, strict: a length that is a
/// multiple of 4, padding only at the end (at most two), no byte outside the
/// alphabet, and the unused bits of the last group zero.
fn base64_decode(text: &str) -> Result<Vec<u8>, String> {
    let sextet = |c: u8| -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some(u32::from(c - b'A')),
            b'a'..=b'z' => Some(u32::from(c - b'a') + 26),
            b'0'..=b'9' => Some(u32::from(c - b'0') + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let b = text.as_bytes();
    if !b.len().is_multiple_of(4) {
        return Err(format!("invalid base64: {} characters", b.len()));
    }
    let groups = b.len() / 4;
    let mut out = Vec::with_capacity(groups * 3);
    for (k, group) in b.chunks(4).enumerate() {
        let pad = group.iter().rev().take_while(|c| **c == b'=').count();
        if pad > 2 || (pad > 0 && k + 1 != groups) {
            return Err("invalid base64: misplaced padding".to_string());
        }
        let mut acc = 0u32;
        for c in &group[..4 - pad] {
            let v = sextet(*c)
                .ok_or_else(|| format!("invalid base64: byte 0x{c:02x} is not in the alphabet"))?;
            acc = acc << 6 | v;
        }
        acc <<= 6 * pad;
        if acc & ((1u32 << (8 * pad)) - 1) != 0 {
            return Err(
                "invalid base64: the unused bits of the last group are not zero".to_string(),
            );
        }
        let bytes = acc.to_be_bytes();
        out.extend_from_slice(&bytes[1..4 - pad]);
    }
    Ok(out)
}

/// The bytes of one `-j -b` value: `"base64:..."` decodes, any other JSON
/// string is its text's UTF-8 bytes (ExifTool prints printable data as text).
///
/// A bare JSON number is its own text. ExifTool lists a one-entry value of a
/// tag it holds as binary (0xA40B or 0x8828 declared as BYTE, SHORT, ...) as
/// `(Binary data N bytes, ...)`, where N is the length of the number's printed
/// text, and `-j -b` gives that number unquoted (measured, ExifTool 13.55: SHORT
/// 1 is `(Binary data 1 bytes` and `1`). The text is what ExifTool prints for
/// the value, so it is what the judge compares; the length check still holds.
fn blob_bytes(raw: &str) -> Result<Vec<u8>, String> {
    let is_number = !raw.is_empty()
        && raw
            .bytes()
            .all(|c| c.is_ascii_digit() || matches!(c, b'-' | b'+' | b'.' | b'e' | b'E'));
    if is_number {
        return Ok(raw.as_bytes().to_vec());
    }
    let text = json_unescape(raw)?;
    match text.strip_prefix("base64:") {
        Some(encoded) => base64_decode(encoded),
        None => Ok(text.into_bytes()),
    }
}

/// Whether the JSON key `key` (`-G1:4` form) is `group:name` or
/// `group:CopyN:name`.
fn key_matches(key: &str, group: &str, name: &str) -> bool {
    let Some(rest) = key.strip_prefix(group).and_then(|r| r.strip_prefix(':')) else {
        return false;
    };
    if rest == name {
        return true;
    }
    let Some(rest) = rest.strip_prefix("Copy") else {
        return false;
    };
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    digits > 0
        && rest
            .get(digits..)
            .and_then(|t| t.strip_prefix(':'))
            .is_some_and(|t| t == name)
}

/// Rewrites each blob line of `list` (the decoded `-H` text of one run) to
/// `(Binary data N bytes: <hex>)`, taking the bytes from `json` (the `-j -b`
/// text of the same files in the same order). Every other line is kept byte for
/// byte. See the module doc for the pairing; every failure is an `Err` naming
/// the file and the tag.
pub fn fill_blobs(list: &str, json: &str) -> Result<String, String> {
    // One section per `======== path` header: its entry lines, by position.
    struct Section<'a> {
        path: &'a str,
        entries: Vec<(usize, Line)>,
    }
    let mut lines: Vec<String> = list.split('\n').map(str::to_string).collect();
    let mut sections: Vec<Section> = Vec::new();
    for (at, line) in list.split('\n').enumerate() {
        if let Some(path) = line.strip_prefix("======== ") {
            sections.push(Section {
                path,
                entries: Vec::new(),
            });
        } else if let Some(entry) = parse_line(line) {
            match sections.last_mut() {
                Some(section) => section.entries.push((at, entry)),
                None if blob_length(&entry.3).is_some() => {
                    return Err(format!(
                        "{}:{}: a blob line under no `========` header",
                        entry.0, entry.2
                    ))
                }
                None => {}
            }
        }
    }
    let is_blob = |entry: &(usize, Line)| blob_length(&entry.1 .3).is_some();
    if !sections.iter().any(|s| s.entries.iter().any(is_blob)) {
        return Ok(list.to_string());
    }
    let objects = json_objects(json)?;
    for section in &sections {
        if !section.entries.iter().any(is_blob) {
            continue;
        }
        let path = section.path;
        let object = objects
            .iter()
            .find(|o| {
                o.iter()
                    .find(|(k, _)| k == "SourceFile")
                    .and_then(|(_, v)| json_unescape(v).ok())
                    .is_some_and(|f| f == path)
            })
            .ok_or_else(|| format!("{path}: no JSON object has this SourceFile"))?;
        let tags: BTreeSet<(&str, &str)> = section
            .entries
            .iter()
            .filter(|e| is_blob(e))
            .map(|(_, l)| (l.0.as_str(), l.2.as_str()))
            .collect();
        for (group, name) in tags {
            let fail = |cause: String| format!("{path}: {group}:{name}: {cause}");
            let listed: Vec<&(usize, Line)> = section
                .entries
                .iter()
                .filter(|(_, l)| l.0 == group && l.2 == name)
                .collect();
            let keyed: Vec<&(String, String)> = object
                .iter()
                .filter(|(k, _)| key_matches(k, group, name))
                .collect();
            if keyed.is_empty() {
                let same_name: Vec<&str> = object
                    .iter()
                    .filter(|(k, _)| k.ends_with(&format!(":{name}")))
                    .map(|(k, _)| k.as_str())
                    .collect();
                return Err(fail(format!(
                    "no key in the JSON (keys of that name: {same_name:?})"
                )));
            }
            if listed.len() != keyed.len() {
                return Err(fail(format!(
                    "{} line(s) in the listing but {} key(s) in the JSON",
                    listed.len(),
                    keyed.len()
                )));
            }
            for ((at, (_, _, _, value)), (key, raw)) in listed.into_iter().zip(keyed) {
                let Some(n) = blob_length(value) else {
                    continue; // a decoded value of the same name: paired, not rewritten
                };
                let bytes = blob_bytes(raw).map_err(|e| {
                    let shown: String = raw.chars().take(60).collect();
                    fail(format!("{key}: {e} (value {shown})"))
                })?;
                if bytes.len() != n {
                    return Err(fail(format!(
                        "{key}: length {} is not the line's {n}",
                        bytes.len()
                    )));
                }
                let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
                let line = lines
                    .get_mut(*at)
                    .ok_or_else(|| fail("no line".to_string()))?;
                line.truncate(line.len() - value.len());
                line.push_str(&format!("(Binary data {n} bytes: {hex})"));
            }
        }
    }
    Ok(lines.join("\n"))
}

/// ExifTool's reading of some files as the judge's text: `run` is given the
/// selectors and returns ExifTool's stdout over the files, under the caller's
/// own limit.
///
/// The first run is [`SELECTORS`], decoded by [`decode_lossless`]. When its
/// listing holds an undecoded value ([`has_blob`]), `run` is called again with
/// [`BLOB_SELECTORS`] plus a `-Group:Name` for each such tag, and [`fill_blobs`] gives each such line its bytes. A
/// listing with none is returned as read, and no second run is made.
pub fn read_block_text(
    mut run: impl FnMut(&[String]) -> Result<Vec<u8>, String>,
) -> Result<String, String> {
    let list = decode_lossless(&run(&selector_args())?);
    if !has_blob(&list) {
        return Ok(list);
    }
    // `-b` with `Group:All` leaves out some tags that list mode prints as binary
    // (DNGPrivateData in the Exif IFD, measured with ExifTool 13.55), but gives
    // them when asked for by name. So each tag with a blob line is also named:
    // it adds no key to one that is already there and keeps the order.
    let mut selectors = blob_selector_args();
    selectors.extend(blob_tags(&list).iter().map(|(g, n)| format!("-{g}:{n}")));
    let json = json_text(&run(&selectors)?)?;
    fill_blobs(&list, &json)
}

/// Shapes whose SOURCE ExifTool is never run on, with the entries the placed
/// file must print instead (`group`, `id`, `name`, `value`, typed from the
/// shape). `ok-subifd-loop` has IFD0's SubIFD lead to an IFD whose SubIFD leads
/// back to IFD0; ExifTool recurses without bound on a SubIFD cycle (the same
/// hazard as `two-hop-cycle`, see `tests/support/tools.rs`: it did not return
/// in 60 s here), so only the placed files, which hold no cycle, are read.
pub const SOURCE_NOT_RUN: [(&str, &[Pin]); 1] =
    [("ok-subifd-loop/", &[("ExifIFD", "0x8827", "ISO", "1")])];

/// Why a source is not run, for the record.
pub const NOT_RUN_REASON: &str = "a SubIFD cycle, which ExifTool recurses on without bound";

/// The pinned lines of a shape whose source is not run.
pub fn source_not_run(name: &str) -> Option<Vec<Line>> {
    SOURCE_NOT_RUN
        .iter()
        .find(|(prefix, _)| name.starts_with(prefix))
        .map(|(_, lines)| lines.iter().map(line_of).collect())
}

/// Where ExifTool's reading of the SOURCE and of the placed block differ for a
/// reason that is the point of the shape, not a fault: per shape (name prefix),
/// the lines the source prints from IFDs the block does not hold (the builder
/// selects the Exif and GPS IFDs whose parent is IFD0, DEC-014; ExifTool also
/// prints an Exif IFD found through a SubIFD or IFD1, an Interop IFD pointed to
/// from IFD0, a GPS IFD inside a SubIFD), and the lines only the placed file
/// prints (ExifTool drops a whole IFD when its entry 0 has a bad format, an
/// unknown type, so the source prints nothing from it; the block drops only the
/// unknown-type entries and keeps the rest, which are the source's own. An
/// unknown type in any later entry costs ExifTool just that entry, so the
/// `unknown-type-not-first/` shape has no pin: its parity is exact). Each
/// `source_only` line must be present; a line that is not is a failure.
///
/// `same_order_only`: the pin applies to the block in the source's own byte
/// order only. `precedence/` is the case: in the other order the two
/// placed-only entries are `ByteOrder` omissions, so the placed file does not
/// print them and the plain comparison already agrees.
pub struct Diff {
    pub shape: &'static str,
    pub source_only: &'static [Pin],
    pub placed_only: &'static [Pin],
    pub same_order_only: bool,
}

pub const DIFFS: [Diff; 9] = [
    Diff {
        shape: "exif-only-in-sub/",
        source_only: &[("ExifIFD", "0x8827", "ISO", "1")],
        placed_only: &[],
        same_order_only: false,
    },
    Diff {
        shape: "exif-only-under-ifd1/",
        source_only: &[("ExifIFD", "0x8827", "ISO", "1")],
        placed_only: &[],
        same_order_only: false,
    },
    Diff {
        shape: "ifd0-and-ifd1-exif/",
        source_only: &[("ExifIFD", "0x8827", "ISO", "99")],
        placed_only: &[],
        same_order_only: false,
    },
    Diff {
        shape: "a005-in-ifd0/",
        source_only: &[("InteropIFD", "0x0001", "InteropIndex", "R98")],
        placed_only: &[],
        same_order_only: false,
    },
    Diff {
        shape: "subifds-inside-exif/",
        source_only: &[("ExifIFD", "0x8827", "ISO", "2")],
        placed_only: &[],
        same_order_only: false,
    },
    Diff {
        shape: "exif-in-subifd-walked-first/",
        source_only: &[
            ("ExifIFD", "0x9003", "DateTimeOriginal", "SUB-EXIF"),
            ("GPS", "0x0001", "GPSLatitudeRef", "S"),
        ],
        placed_only: &[],
        same_order_only: false,
    },
    Diff {
        shape: "unknown-types/",
        source_only: &[],
        placed_only: &[
            ("ExifIFD", "0x8827", "ISO", "1"),
            ("GPS", "0x0001", "GPSLatitudeRef", "N"),
            ("InteropIFD", "0x0001", "InteropIndex", "R98"),
        ],
        same_order_only: false,
    },
    // SPEC-026 AC2. The Exif IFD's entry 0 is 0x8828 of type 0. ExifTool drops
    // that source IFD silently (no entry, no warning), so the source prints
    // nothing from it; the block leaves the entry out as `UnknownType` and
    // keeps the rest. The placed file therefore prints UserComment (0x9286) and
    // DeviceSettingDescription (0xA40B), and nothing else. Accepted behaviour:
    // DEC-014's amendment of 2026-11-27, item 2 (type 0 in entry 0). In the
    // other byte order those two are `ByteOrder` omissions, hence
    // `same_order_only`. Measured: ExifTool 13.55, 4 placed files (le and be,
    // bases 8 and 1000) in the SPEC-026 design. With `-ec` (verify round 1)
    // UserComment prints as its own two bytes, `\x07\x00` in a little-endian
    // source and `\x00\x07` in a big-endian one (the text holds two backslashes:
    // ExifTool's escape, then the decoder's), so the pin is one per order.
    Diff {
        shape: "precedence/le",
        source_only: &[],
        placed_only: &[
            ("ExifIFD", "0x9286", "UserComment", "\\\\x07\\\\x00"),
            (
                "ExifIFD",
                "0xa40b",
                "DeviceSettingDescription",
                "(Binary data 4 bytes: 00010002)",
            ),
        ],
        same_order_only: true,
    },
    Diff {
        shape: "precedence/be",
        source_only: &[],
        placed_only: &[
            ("ExifIFD", "0x9286", "UserComment", "\\\\x00\\\\x07"),
            (
                "ExifIFD",
                "0xa40b",
                "DeviceSettingDescription",
                "(Binary data 4 bytes: 00010002)",
            ),
        ],
        same_order_only: true,
    },
];

/// The DNG's GPS IFD sits inside the raw SubIFD, so the block does not hold it
/// (AC10 shape 2): ExifTool prints these three lines for the source only.
pub const DNG_SUBIFD_GPS: [Pin; 3] = [
    ("GPS", "0x0001", "GPSLatitudeRef", "N"),
    ("GPS", "0x0002", "GPSLatitude", "52.5041666666667"),
    (
        "GPS",
        "0x001c",
        "GPSAreaInformation",
        "CANARY-SUBIFD-GPS-AREA\\\\t\\\\t\\\\t",
    ),
];

pub fn line_of(p: &Pin) -> Line {
    (
        p.0.to_string(),
        p.1.to_string(),
        p.2.to_string(),
        p.3.to_string(),
    )
}

/// `kept` (the source's lines less the omissions) adjusted by the shape's
/// pinned difference.
fn apply_diffs(name: &str, same_order: bool, mut kept: Vec<Line>) -> Result<Vec<Line>, String> {
    let (source_only, placed_only): (&[Pin], &[Pin]) = if name.starts_with("dng/") {
        (&DNG_SUBIFD_GPS, &[])
    } else if let Some(d) = DIFFS
        .iter()
        .find(|d| name.starts_with(d.shape) && (same_order || !d.same_order_only))
    {
        (d.source_only, d.placed_only)
    } else {
        (&[], &[])
    };
    if !placed_only.is_empty() && !kept.is_empty() {
        return Err(format!("the source prints {kept:?}, expected nothing"));
    }
    for pin in source_only {
        let line = line_of(pin);
        let at = kept
            .iter()
            .position(|l| *l == line)
            .ok_or_else(|| format!("the source does not print the pinned line {line:?}"))?;
        kept.remove(at);
    }
    kept.extend(placed_only.iter().map(line_of));
    Ok(kept)
}

/// One line of `-a -G1 -s -n -H` output, `[Group] 0xID Name : value`, or
/// `None` for any other line.
pub fn parse_line(line: &str) -> Option<Line> {
    let rest = line.strip_prefix('[')?;
    let (group, rest) = rest.split_once(']')?;
    let (left, value) = rest.split_once(" : ")?;
    let mut words = left.split_whitespace();
    let (id, tag) = (words.next()?, words.next()?);
    Some((
        group.to_string(),
        id.to_string(),
        tag.to_string(),
        value.to_string(),
    ))
}

/// The parsed entries of already-split lines.
pub fn parse_lines(lines: &[String]) -> Vec<Line> {
    lines.iter().filter_map(|l| parse_line(l)).collect()
}

/// ExifTool's `-H` text by file name (the part after the last `/` of each
/// `======== path` header).
pub fn listing(stdout: &str) -> BTreeMap<String, Vec<Line>> {
    let mut out: BTreeMap<String, Vec<Line>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in stdout.lines() {
        if let Some(path) = line.strip_prefix("======== ") {
            let name = path.rsplit('/').next().unwrap_or(path).to_string();
            out.entry(name.clone()).or_default();
            current = Some(name);
            continue;
        }
        let (Some(name), Some(entry)) = (&current, parse_line(line)) else {
            continue;
        };
        out.entry(name.clone()).or_default().push(entry);
    }
    out
}

/// The group name ExifTool gives a block IFD.
pub fn group_of(i: BlockIfd) -> &'static str {
    match i {
        BlockIfd::Exif => "ExifIFD",
        BlockIfd::Interop => "InteropIFD",
        BlockIfd::Gps => "GPS",
        _ => "?",
    }
}

/// The entries a plan leaves out, as ExifTool names them: (group, id).
pub fn omitted_of(omissions: &[exif_core::write::Omission]) -> BTreeSet<(String, String)> {
    omissions
        .iter()
        .map(|o| (group_of(o.ifd()).to_string(), format!("0x{:04x}", o.tag())))
        .collect()
}

fn sorted(mut v: Vec<Line>) -> Vec<Line> {
    v.sort();
    v
}

/// The verdict on one placed file.
///
/// - `shape`: the shape's name; `section`: which placed file (`placed same 8`),
///   both for the messages.
/// - `same_order`: the block is in the source's own byte order.
/// - `omitted`: what the library says it left out of this block.
/// - `source`: ExifTool's entries for the source, or `None` for a shape in
///   [`SOURCE_NOT_RUN`] (the pinned lines stand in for it).
/// - `placed`: ExifTool's entries for the placed file.
///
/// Passes when the placed file's entries (warnings aside) are the source's less
/// the omissions, adjusted by the shape's pin, and the placed file prints no
/// warning the source did not print. Every failure message starts with
/// `"{shape} {section}: "`.
pub fn judge(
    shape: &str,
    section: &str,
    same_order: bool,
    omitted: &BTreeSet<(String, String)>,
    source: Option<&[Line]>,
    placed: &[Line],
) -> Result<(), Vec<String>> {
    let at = format!("{shape} {section}");
    let is_warning = |l: &Line| l.2 == "Warning";
    let pinned = source_not_run(shape);
    let (want, source_warnings): (Vec<Line>, BTreeSet<String>) = match (pinned, source) {
        (Some(lines), None) => (sorted(lines), BTreeSet::new()),
        (Some(_), Some(_)) => {
            return Err(vec![format!(
                "{at}: the source of this shape is never run, but a reading of it was given"
            )])
        }
        (None, None) => return Err(vec![format!("{at}: no reading of the source was given")]),
        (None, Some(source)) => {
            let kept: Vec<Line> = source
                .iter()
                .filter(|l| !is_warning(l))
                .filter(|l| !omitted.contains(&(l.0.clone(), l.1.clone())))
                .cloned()
                .collect();
            let warnings = source
                .iter()
                .filter(|l| is_warning(l))
                .map(|l| l.3.clone())
                .collect();
            match apply_diffs(shape, same_order, kept) {
                Ok(v) => (sorted(v), warnings),
                Err(e) => return Err(vec![format!("{at}: {e}")]),
            }
        }
    };
    let mut failures = Vec::new();
    let got = sorted(placed.iter().filter(|l| !is_warning(l)).cloned().collect());
    if got != want {
        failures.push(format!(
            "{at}: entries differ\n  source less omissions {want:?}\n  placed {got:?}"
        ));
    }
    for w in placed.iter().filter(|l| is_warning(l)) {
        if !source_warnings.contains(&w.3) {
            failures.push(format!("{at}: new warning {:?}", w.3));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures)
    }
}
