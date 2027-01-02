# diamond-exif

Panic-free, pure-Rust, zero-copy EXIF/XMP/IPTC/ICC metadata reader, writer and stripper for server-side workloads (Axum, Actix, Cloudflare Workers; only an Axum example is provided, see below), verified differentially against ExifTool.

| Piece | Status | License |
|---|---|---|
| `exif-core` | on crates.io as a pre-release (`exif-core = "=0.2.0-alpha.2"`, see Install); reader, read-only audit model and a strip writer for JPEG, TIFF, DNG, PNG and WebP (M1a to M1c; PNG and WebP are strippable in the library and previewed by `exif-audit`, which never writes a file, see below); `set` operations not yet | MIT/Apache-2.0 |
| `exif-audit` CLI (read-only scanner) | released as a pre-release binary (`v0.2.0-alpha.2`, see Install); or `cargo build --release --bin exif-audit` | free |
| `exif-pro` (compliance tier) | not started (planned for M2, with the workspace split) | paid |

What works today:

- **Reader:** strict TIFF/IFD parsing with a tolerant walk (a corrupt sub-IFD becomes a reported issue, not a failure). It reaches the Exif, GPS and Interop IFDs, labels each IFD by how it was reached, and decodes ASCII (borrowed from the input), signed-integer and float values. A total entry budget bounds memory on overlapping IFDs.
- **JPEG:** a panic-free segment walker (markers, APPn kinds by signature, scan region, trailer; damage becomes per-segment issues). `jpeg::read` hands each Exif segment to the same TIFF engine and locates, without decoding, the XMP, extended XMP, ICC, IPTC and JUMBF regions. The audit names a JUMBF box `c2pa` instead of `jumbf` when it is a C2PA manifest store (a `jumb` box whose first child is a `jumd` box of the C2PA type UUID; JPEG, including a store split over several APP11 segments, PNG `caBX` and WebP `C2PA`; DEC-006 amendment of 2026-12-08). Nothing is parsed or validated, and which presets keep or remove it is unchanged.
- **Audit model:** `exif_core::audit` does container sniffing, a tag and region inventory, PII findings by category and strip-policy previews. Text, JSON and CSV renderers and an incremental `ReportBuilder` produce the reports.
- **Strip writer:** `exif_core::strip` (and `sanitize`, which returns only the bytes) takes input bytes and a `StripPolicy` (`Gps`, `GpsAndDevice`, `AllPii`, `All`, `Everything`, or any set of categories) and returns new bytes or a typed refusal. It fails closed: the output is audited again and compared with the input's audit before it is returned, and it is never longer than the input.
  - **JPEG:** whole segments are removed; inside an Exif segment, matching IFD entries are deleted in place. Nothing grows or moves, and a Multi-Picture index stays consistent.
  - **TIFF and DNG:** the same in-place deletion, with scrubbed values zeroed. Strip and tile offsets, strip and tile data, SubIFDs and JPEG data stay byte-identical. When that cannot be guaranteed the writer refuses with a reason (a hidden pointer, shared bytes, or a thumbnail it cannot locate).
  - **PNG:** the library walks a PNG chunk by chunk (`exif_core::png`, tolerant: a bad CRC or a missing `IEND` is an issue, not a failure), and `exif_core::png::read` locates its metadata (`eXIf` Exif handed to the TIFF engine, XMP, ICC, raw-profile and text chunks, including chunks after `IEND`) without inflating or decoding anything. `exif-audit` audits PNG: every `eXIf` block is inventoried (none is merged: ExifTool reads only the first), and the located XMP, ICC, text, raw-profile and `tIME` chunks, the `caBX` (C2PA) chunk, the carriers of Exif or XMP it cannot decode (`zxIf` and `eXIf` in any other case, `tXMP`, `meTa`, `seAl`: `carrier` regions, which also make the file `unreadable`) and the other chunks ExifTool prints as binary metadata (`dSIG`, `cpIp`, `gIFx`, `gIFg`, `gIFt`, `fRAc`: `other_chunk` regions), and any bytes after `IEND`, become findings (text chunks by keyword: `Artist` and `Author` are authorship, `Copyright` is rights, `Creation Time`, `create-date`, `modify-date` and `TimeStamp` timestamps, `Software` software, `Make` and `Model` camera model, the rest free text; a `tIME` chunk of any length is a timestamp, as ExifTool prints it for every length). A PNG raw profile (ImageMagick `Raw profile type ...`) can hold Exif with GPS that this library does not decode, so it makes the file `unreadable` (never `ok`, exit 3), besides its `other_segment` finding. The report says "located", never "valid", and the audit and CLI report a PNG as **strippable**: the preview says what a policy would remove, keep or keep unread, as for a JPEG (`strippable: true` in JSON). The CLI still never writes a file.
  - **PNG strip (library; the CLI only previews):** `strip` removes whole chunks (DEC-021): text chunks by keyword category, `iCCP`, `tIME`, `caBX`, and `eXIf` (all of it when the policy has every Exif category, none of it when it has no category an Exif entry can have, otherwise the matching entries are deleted in place and the chunk CRC is recomputed). Opaque carriers the library cannot read (ImageMagick `Raw profile type ...` text chunks and the `tXMP`, `meTa`, `seAl` chunks and `zxIf` or `eXIf` in any case other than the exact `eXIf` that ExifTool decodes) go with any tag category, XMP or IPTC, so with every preset, and with `OtherSegment`; `dSIG`-class chunks and the bytes after `IEND` go with `OtherSegment` (`Everything`). The output is never longer than the input, every kept chunk is byte-identical (a wrong CRC it already had included), and the writer refuses (typed, no bytes) when the chunk walk was halted, a chunk runs past the end of the input, an `eXIf` edit cannot be made exactly, or a removal would cut a kept chunk. Consequence of the carrier rule: a preset that keeps plain XMP (`Gps`) still removes a raw profile, which can hold the very Exif the preset asks to remove. Residual, stated plainly: `caBX` is JUMBF (C2PA provenance), kept by every preset but `Everything` as in a JPEG, and a C2PA manifest can carry Exif and creator assertions (measured: GPS and `dc:creator` from an `stds.exif` assertion print from a `caBX`) that therefore survive `Gps`, `GpsAndDevice`, `AllPii` and `All`. The preview shows such a block as kept and unread, never as removed. The preview shows the carriers and raw profiles as removed under every preset, as the strip removes them, and the bytes after `IEND` as removed whole under `OtherSegment` or when the strip empties them (every byte in a framed chunk that the policy removes); a test strips every seed under 22 policies and compares the two. A strip can still refuse, with a typed reason, a file whose preview shows removals (the `Uneditable` refusals such as `SharedBytes`, `HiddenPointer` and `EmptiedIfd` are a JPEG's too); on the 174 PNG and WebP oracle fixtures under all five presets every refusal falls on a file whose audit is not clean, so its preview already says it is not reliable.
  - **WebP strip (library; the CLI only previews):** `strip` removes whole top-level RIFF chunks (DEC-022), found by the chunk walk wherever they lie (before or after the image data, after the declared RIFF size, after an empty null chunk, a 17th and later `EXIF`): `EXIF` (all of it when the policy has every Exif category, none of it when it has no category an Exif entry can have, otherwise the matching entries are deleted in place), `XMP `/`XMP\0` and `ICCP`. Chunks ExifTool 13.55 decodes into tags the library does not read are opaque carriers and go with any tag category, XMP or IPTC, so with every preset: `LIST` (any list type), `IDIT`, a text `JUNK`, `JUNQ`, `SEAL`, `_PMX`, `aXML`, `iXML`, the audio and sampler text chunks (`afsp`, `bext`, `guan`, `list`, `labl`, `note`, `ltxt`, `olym`), `ID3 `/`id3 `, the GPS-sensor chunks `gps0`, `SGLT`, `SLLT`, and a chunk coded `RIFF` (ExifTool walks into it as a nested container, at any depth and with any form type; a second file appended after the first is one); `C2PA` is JUMBF and the technical chunks (`fmt `, `smpl`, `CSET`, ...) go with `OtherSegment` (`Everything`). Chunk types match case-sensitively (measured for all 16 spellings of each). After a removal the declared RIFF size loses exactly the bytes removed from inside it (a file whose size field lied keeps its lie) and a `VP8X` flag whose chunks are all gone (ICC, Exif, XMP) is cleared in every `VP8X` ExifTool reads (4 data bytes or more); kept chunks, the alpha and animation bits and the pixel chunks are byte-identical. It refuses (typed, no bytes) when the walk was halted or a chunk runs past the end of the input, or an `EXIF` edit cannot be made exactly (more than 16 `EXIF` chunks, an unparseable block). Stated residuals: `C2PA` is kept by every preset but `Everything` (a manifest can carry Exif and creator assertions: measured, a GPS assertion prints from a `C2PA` chunk); carriers are removed under `Gps` while plain XMP stays (an XMP packet with GPS properties still prints GPS under `Gps`, `GpsAndDevice` and `AllPii`); and every `LIST` is removed, whether or not it holds anything personal; the preview shows every one of these carriers as removed under every preset, as the strip removes them (a test strips every seed under 22 policies and compares the two).
  - **WebP:** the library walks a WebP RIFF stream chunk by chunk (`exif_core::webp`, tolerant: the declared RIFF size never limits the walk, and size, pad-byte and `VP8X` flag disagreements are issues, not failures), and `exif_core::webp::read` locates its metadata (`EXIF` handed to the TIFF engine, `XMP ` and `ICCP` located, animation frames passed over). `exif-audit` audits WebP the same way (every `EXIF` block inventoried, `XMP ` and `ICCP` located; a file with more `EXIF` blocks than the library keeps is never reported clean: a WebP whose only GPS is in the 17th block reads `issues`, which exits 0 without `--strict`, because the 17th block is not listed and ExifTool prints a GPS the audit cannot; run with `--strict` where that matters) and reports WebP as **strippable**, as for a PNG; the audit also locates the RIFF chunks ExifTool decodes that the library does not read (see below), as carrier and opaque-chunk regions. GIF, BigTIFF, empty and unknown files stay `unsupported`; a HEIC is audited and read-only (next bullet).
  - **HEIC:** an ISOBMFF walker, read-only (`exif_core::heic`, DEC-025): the boxes, `ftyp` and the item tables of every `meta`, tolerant, with extents checked and nothing read from item data; `exif_core::heic::metadata::read` then reads what the walk located (SPEC-061, DEC-026): each `Exif` item's TIFF data goes to the tolerant TIFF engine, each `application/rdf+xml` item (XMP) and each `prof` or `rICC` `colr` property (ICC) is located and never decoded, and an item whose extents are not end to end (a split item) is reported by `read` and joined into your own buffer by `read_with(data, &mut scratch)`, the way ExifTool reads it (the buffer never holds more than the input's length). Metadata outside the items (SPEC-067): an XMP packet (a top-level XMP `uuid`, `XMP_` in a `udta`, a `trak`'s SphericalVideoXML `uuid`) and a plain TIFF (Canon's `CMT1`, `RMKN`, `SIGM`) are located beside the items in file order, as is the JUMBF of a top-level C2PA `uuid` box with the purpose `manifest` (SPEC-069, DEC-026 amendment of 2026-12-18; the audit names it `c2pa` or `jumbf` as for the other containers, and a C2PA `uuid` ExifTool does not read is not located; a top-level one is not counted either, and whether a nested one is counted is decided by SPEC-067's outside walk, unchanged), and every other metadata-bearing box under `moov`, `meco` and `moof` (a `traf` is entered inside a `moof`; a `©` atom outside a `udta` is counted; and an `ilst` in the HEIC's own `meta`), and each child of a `udta` at the top level of the file that ExifTool prints (any type but a `uuid`, and not an empty one; none is entered, decoded or located: SPEC-070, DEC-026 amendment of 2026-12-19), is counted as present but unread by `HeicMetadata::unread_boxes()`, with one `UnreadMetadataBox` issue each; no QuickTime atom is decoded. `exif-audit` audits a HEIC (SPEC-063, DEC-020 amendment of 2026-12-17) and reports it as **not strippable** (`strip` refuses it, naming the container): every Exif block, in an item or in a box outside the items, is inventoried with its findings; an Exif item split over several extents is joined to be read and its tags are listed **without values**; XMP and ICC are located; and each box the library counts but does not decode (QuickTime location, make, dates, `meta`, `uuid`, ...) is a `carrier` finding under the category of its box type (`©xyz`, `@xyz` and `loci` are `gps`, `©mak` and `manu` `camera_model`, a dated `mvhd` a `timestamps`, `meta`, `ilst`, `keys` and any other type `other_segment`). A HEIC with an unread item (the 17th Exif item), an unread box or a walk that stopped at a cap is never clean: it reads `unreadable` and the run is incomplete (exit 3), because ExifTool prints GPS from some of those (a `keys` or `ilst` location, Canon `CMT2` and `CMT4`) that the audit does not name.
  - **Known limits:** compressed and raw-profile PNG metadata is located but not read, and WebP XMP and ICC are located, never decoded (WebP `EXIF` is decoded by the TIFF engine, as above).
- **Verification:** thirteen fuzz targets (`tiff_ifd`, `jpeg_segments`, `audit`, `audit_render`, `cli_args`, `rewrite_jpeg`, `rewrite_tiff`, `rewrite_png`, `rewrite_webp`, `exif_block`, `png_chunks`, `webp_riff`, `heic_boxes`), and an ExifTool oracle for reads, inventory and strip output, shown able to fail by mutated-copy red proofs. What it compares, with which tests and what it does not cover are in [Parity with ExifTool](#parity-with-exiftool).
- **CLI:** `exif-audit`, a read-only privacy scan with exit codes a CI job can act on (below).

See `CLAUDE.md` and `AGENTS.md`. First decision: DEC-001 (tolerant-walk policy).

## Parity with ExifTool

**The claim.** On the committed fixtures and fuzz seeds, the library's reads, its tag inventory, its category findings and its strip output are compared with what ExifTool 13.55 prints (the version CI installs; the committed records were taken with it). Reads and the tag inventory are compared for JPEG, TIFF, PNG and WebP, and reads also for HEIC; audit category presence for PNG, WebP and HEIC (for TIFF, the audit's tag names; for JPEG, its `c2pa` naming); strip output for JPEG, TIFF and DNG, PNG and WebP. The table names the test for each. Where the two differ, the difference is pinned in a table with a measured cause, and the test fails if a pin goes stale or a new difference appears. ExifTool is run as a separate process and is never linked.

**The evidence.** Every row is a test file you can run. The counts are the ones the tests assert.

| What is checked | Test file | Run it |
|---|---|---|
| Exif reads, field by field, for TIFF (hand-built fixtures and the `tiff_ifd` seeds) | `tests/metadata_oracle.rs` | `cargo test --test metadata_oracle` |
| Exif reads for JPEG (hand-built fixtures and the `jpeg_segments` seeds) | `tests/jpeg_oracle.rs` | `cargo test --test jpeg_oracle` |
| Exif reads for PNG and WebP (the 20 Exif selectors; the hand-built fixtures also XMP and ICC presence) | `tests/png_oracle.rs`, `tests/webp_oracle.rs` | `cargo test --test png_oracle --test webp_oracle` |
| Reads for HEIC: Exif, XMP and ICC items, the split-item join, and the boxes counted but not decoded | `tests/heic_oracle.rs`, `tests/heic_items_oracle.rs`, `tests/heic_udta_oracle.rs` | `cargo test --test heic_oracle --test heic_items_oracle --test heic_udta_oracle` |
| Inventory parity: Exif entries as a multiset of group and tag id and located regions as a set of kinds, over 204 distinct JPEG and TIFF inputs (289 inputs in five corpora) and 377 distinct PNG and WebP inputs (638 inputs) | `tests/inventory_oracle.rs` | `cargo test --test inventory_oracle` |
| The DEC-008 tag names against the names ExifTool gives the same ids | `tests/audit_oracle.rs` | `cargo test --test audit_oracle` |
| Audit category presence for PNG and WebP: a GPS, XMP or ICC finding exactly when ExifTool prints the matching tag, except the recorded differences | `tests/audit_png_webp_oracle.rs` | `cargo test --test audit_png_webp_oracle` |
| Audit category presence for HEIC: the same, and where ExifTool reads more the audit is never clean | `tests/audit_heic_oracle.rs` | `cargo test --test audit_heic_oracle` |
| The audit names a JUMBF box `c2pa` exactly when it is a C2PA manifest store (55 fixtures) | `tests/c2pa_oracle.rs` | `cargo test --test c2pa_oracle` |
| A hostile file with overlapping SubIFDs, where ExifTool keeps 10 directories and the library bounds the entries it keeps | `tests/budget_oracle.rs` | `cargo test --test budget_oracle` |
| JPEG strip output: ExifTool's reading of the output, per fixture and policy | `tests/strip_oracle.rs` | `cargo test --test strip_oracle` |
| TIFF and DNG strip output, the same | `tests/strip_tiff_oracle.rs` | `cargo test --test strip_tiff_oracle` |
| JPEG, TIFF and DNG strip against ExifTool's own writer (write parity): 139 fixtures, `Everything` against `exiftool -all=` and `Gps` against `-gps:all=`, with every difference pinned | `tests/strip_write_oracle.rs` | `cargo test --test strip_write_oracle` |
| The matrix of design §8: read and each strip preset, over JPEG, TIFF, DNG, PNG, WebP and HEIC, with an ICC profile, a C2PA manifest or an IFD1 thumbnail (108 cells, 18 fixtures). Each cell is measured against ExifTool or pinned as refused (TIFF and DNG with C2PA; HEIC, which is read-only), and a cell with neither fails | `tests/oracle_matrix.rs` | `cargo test --test oracle_matrix` |
| What each preset does to an ICC profile and an IPTC block in JPEG, TIFF, PNG and WebP | `tests/passthrough_oracle.rs` | `cargo test --test passthrough_oracle` |
| PNG and WebP strip against ExifTool's own writer (write parity): the 174 oracle fixtures, by category both ways, and a differential against `exiftool -all=` and `-gps:all=` with every difference pinned | `tests/strip_png_webp_oracle.rs` | `cargo test --test strip_png_webp_oracle` |
| PNG and WebP strip outputs re-read by ExifTool live (it must print no tag the preset removes) | `tests/strip_png_live.rs`, `tests/strip_webp_live.rs` | `cargo test --test strip_png_live --test strip_webp_live` |
| Completeness sweeps (live only): every PNG chunk type, PNG text keyword and WebP chunk code in ExifTool's own tag list is checked against the strip's tables, and a code ExifTool decodes that the tables do not know turns the test red | `tests/strip_png_sweep_live.rs`, `tests/strip_webp_sweep_live.rs` | `cargo test --test strip_png_sweep_live --test strip_webp_sweep_live` |
| The relocatable Exif block: ExifTool's reading of a placed block (recorded and replayed, then live), and the same under each strip preset | `tests/exif_block_oracle.rs`, `tests/exif_block_live.rs`, `tests/exif_block_policy_live.rs` | `cargo test --test exif_block_oracle --test exif_block_live --test exif_block_policy_live` |
| Completeness sweeps (live only) of the Exif block's omission table and its byte-order table against ExifTool's tag list: red when a new ExifTool relocates a tag the block keeps, or reads one more tag by its own format | `tests/exif_block_sweep_live.rs`, `tests/exif_block_order_sweep_live.rs` | `cargo test --test exif_block_sweep_live --test exif_block_order_sweep_live` |
| Mutated-copy red proofs: a fault put into a copy of the library turns the comparison red, naming the selector | `tests/mutation_oracle.rs`, `tests/png_mutation_oracle.rs`, `tests/webp_mutation_oracle.rs`, `tests/heic_mutation_oracle.rs` | `just mutation-oracle` |
| The real-world file shapes found on camera and phone files, rebuilt synthetically, are read as intended | `tests/real_shapes.rs` | `cargo test --test real_shapes` |

**How the oracle is kept honest.** The ExifTool answers the tests compare with are committed records, replayed with no ExifTool installed, and `just oracle-record` re-records them (CI checks that a re-record changes nothing). The live tests run the installed ExifTool; without it they print `SKIP`, and `DIAMOND_EXIF_REQUIRE_ORACLE=1` (set in the Linux and macOS test jobs) turns a skip into a failure. Each comparator is shown red on a mutated copy of its input or of the library, after a control that passes. An empty ExifTool answer counts as "removed" only after a check that ExifTool read the file (`tests/support/read_check.rs`).

**Limits.** The corpus is synthetic: fixtures built by the tests, fuzz seeds, and a few HEIC files that macOS `sips` wrote from a generated image. No file from a camera is committed, so nothing here claims parity on real-camera files. The strip is also not claimed to leave nothing behind: C2PA contents (`caBX`, `C2PA`) are kept except under `Everything`; an XMP packet with GPS prints `Composite:GPS*` under `Gps`, `GpsAndDevice` and `AllPii`, which ExifTool's own `-gps:all=` also leaves; and carriers and every WebP `LIST` are removed under every preset. The PNG sweep cannot find a chunk type that ExifTool decodes only through a subdirectory and that is in neither `-listx` nor its pinned list.

## Install

`exif-audit` is a single binary with no runtime dependencies. Download the archive for your platform from the [Releases page](https://github.com/jysf/diamond-exif/releases) (version `0.2.0-alpha.2`; Linux x86_64 (static musl), macOS Apple silicon (`aarch64-apple-darwin`) and macOS Intel (`x86_64-apple-darwin`)). It is an alpha: the CLI contract (DEC-011) is intended but not frozen.

```bash
# Pick your target: x86_64-unknown-linux-musl, aarch64-apple-darwin or x86_64-apple-darwin
TARGET=aarch64-apple-darwin
VERSION=0.2.0-alpha.2
gh release download "v${VERSION}" --repo jysf/diamond-exif --pattern "exif-audit-${VERSION}-${TARGET}.tar.gz" --pattern SHA256SUMS
# or: curl -LO https://github.com/jysf/diamond-exif/releases/download/v${VERSION}/exif-audit-${VERSION}-${TARGET}.tar.gz  (and the same URL ending in SHA256SUMS)

# Verify. SHA256SUMS lists all three archives, so check only the line for the one you downloaded
# (if you downloaded all three, plain `shasum -a 256 -c SHA256SUMS` checks them together):
grep "${TARGET}" SHA256SUMS | shasum -a 256 -c -
# where `shasum` is missing (minimal Linux images): grep "${TARGET}" SHA256SUMS | sha256sum -c -

mkdir exif-audit-bin && tar -xzf "exif-audit-${VERSION}-${TARGET}.tar.gz" -C exif-audit-bin
./exif-audit-bin/exif-audit --version
```

**macOS and the quarantine flag.** The binary is not signed or notarized. A file downloaded with `gh` or `curl` runs without a prompt; one downloaded in a browser is quarantined by Gatekeeper and refused. Clear it once with:

```bash
xattr -d com.apple.quarantine ./exif-audit-bin/exif-audit
```

(`xattr` reports an error if the attribute is absent; that is harmless.)

**First run.** `./exif-audit-bin/exif-audit --help`, then for example `./exif-audit-bin/exif-audit path/to/photos/` (exit 1 means findings, 3 means some input could not be read; see the next section).

What to expect, plainly: the CLI never writes or modifies a file. The strip writer is library-only and is not part of the CLI. The library (`exif-core`) is on crates.io as a pre-release: nothing in it is stable, any `0.2.0-alpha.N` may change the API, so pin it exactly with `exif-core = "=0.2.0-alpha.2"` (DEC-024). `cargo install exif-core` also works (the package holds the `exif-audit` bin) but is unsupported; the GitHub binaries above are the supported way to get the CLI. The binary is unsigned and there is no Windows or Linux arm64 build yet. To uninstall, delete the folder; nothing else is installed.

## Using exif-audit

`exif-audit` scans files and directories for metadata that can identify a person or a device (GPS, device serial numbers, authorship, copyright notices, free text, thumbnails, MakerNotes, XMP, IPTC, ICC) and prints one report on stdout. It never writes or modifies a file, reads nothing but the paths you name, and keeps no state.

```bash
cargo build --release --bin exif-audit
./target/release/exif-audit photos/
```

```text
Usage: exif-audit [OPTIONS] [--] PATH...

Scan files and directories for metadata that can identify a person or a
device. Prints one report on stdout and exits with a code a CI job can act on.
Reads nothing but the named paths; writes nothing but the report.

Options:
      --format <F>    Report format: text, json or csv [default: text]
      --json          Shorthand for --format json [default: off]
      --csv           Shorthand for --format csv [default: off]
      --policy <P>    Strip policy the report previews: gps, gps-and-device,
                      all-pii, all, everything, or none for no preview
                      [default: all-pii]
      --fail-on <S>   Exit 1 when a file has a finding of at least this
                      severity: none, low, medium or high [default: high]
      --strict        Count unsupported files and files with issues as
                      incomplete (exit 3) [default: off]
      --values        Include a raw value excerpt of each tag [default: off]
      --inventory     List every inventory entry, not only findings
                      [default: off]
      --max-size <N>  Largest file read: bytes with an optional K, M or G
                      suffix (powers of 1024), at least 1 [default: 256M]
  -h, --help          Print this help and exit 0
  -V, --version       Print the version and exit 0

Options take their value as the next argument or as --name=value. Each option
may be given once. A lone - is an error (stdin is not read). After -- every
argument is a path. Directories are walked recursively in name order; a symlink
found in a walk is reported, not followed.

Exit codes:
  0  complete, and no file reaches the --fail-on threshold
  1  complete, and a file has a finding at or above the threshold
  2  usage error
  3  incomplete: a file failed or was unreadable (with --strict, also
     unsupported or with issues)
  4  the report could not be written
```

**Exit codes.** Exactly one is returned, in this order of precedence: `2` usage error, `4` report not written, `3` incomplete, `1` findings at or above `--fail-on`, `0` otherwise.

| Code | Meaning |
|---|---|
| `0` | complete, and no file reaches the `--fail-on` threshold (also: no files, and `--fail-on none`) |
| `1` | complete, and at least one file has a finding of at least `--fail-on` severity |
| `2` | usage error (nothing was scanned; message on stderr, stdout empty) |
| `3` | incomplete: a file failed or was unreadable (with `--strict`, also `unsupported` or `issues`) |
| `4` | the report could not be written to stdout (a closed pipe, a full disk) |

Incomplete outranks findings, so a CI job never reads "1" as "everything else was fine". An unsupported file (a GIF, say) is never counted as clean: it is reported as `unsupported`, and it fails the run only under `--strict`.

**A CI gate** (fail the build when any file leaks a GPS position or a device serial; the default `--fail-on high`):

```bash
exif-audit --json uploads/ > exif-report.json   # exit 1: findings, 3: some file could not be read
```

**A CSV export** of every inventory entry for a spreadsheet, previewing what stripping all personal data would leave:

```bash
exif-audit --csv --inventory --policy all-pii photos/ > exif-inventory.csv
```

**Privacy default.** The report does not repeat the data it was run to find: `--values` is off by default, and when you turn it on each value excerpt is cut at 64 bytes. File names in the report are escaped, so a hostile name cannot break the JSON or CSV or smuggle control characters into a terminal. A symlink found inside a directory is reported and not followed; a FIFO or device is reported and never opened; hidden files are scanned. The walk works inside each directory it lists and checks that it is still the directory it found, so a symlink swapped in for a directory, or for a file, while a scan runs is either reported `failed` (with `changed during the scan` or `symlink not followed`) or has no effect, because the walk keeps reading the directory it checked. Either way no file outside the tree is read. A path you name on the command line is followed, as always.

## Server example

`examples/axum_upload.rs` is a server with one route, `POST /strip`: the body is the image and the answer is the same image with its personal metadata removed (`StripPolicy::AllPii`). CI runs it, uploads a committed JPEG with `curl`, compares the answer byte for byte with the library's output, and has ExifTool read it. axum and tokio are dev-dependencies of this crate only; `exif-core` has no dependencies.

```rust
use axum::body::Bytes;
use axum::extract::DefaultBodyLimit;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::Router;
use exif_core::{sanitize, StripPolicy};

/// The largest upload accepted, in bytes. Over it the answer is `413`.
const MAX_BODY: usize = 32 * 1024 * 1024;

async fn strip(body: Bytes) -> Response {
    match sanitize(&body, StripPolicy::AllPii) {
        Ok(clean) => ([(header::CONTENT_TYPE, "application/octet-stream")], clean).into_response(),
        Err(refusal) => (StatusCode::UNPROCESSABLE_ENTITY, refusal.to_string()).into_response(),
    }
}

fn app() -> Router {
    Router::new()
        .route("/strip", post(strip))
        .layer(DefaultBodyLimit::max(MAX_BODY))
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    let addr = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:3000".into());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("listening on http://{}", listener.local_addr()?);
    axum::serve(listener, app()).await
}
```

```bash
cargo run --release --example axum_upload -- 127.0.0.1:3000
curl --data-binary @photo.jpg http://127.0.0.1:3000/strip -o stripped.jpg
```

A file the library refuses (not a JPEG, TIFF, PNG or WebP, or one it cannot cut safely) gets `422` and the reason as text; a body over 32 MiB gets `413`. There is no authentication, rate limit or timeout: it is a starting point. An Actix or a Cloudflare Workers example is not provided.

## Exif block for another TIFF writer

A library user who writes the surrounding TIFF or DNG themselves (an image library that owns the file but not the Exif details) can ask for the source's Exif, Interop and GPS IFDs as one relocatable block. It is a library API only; the CLI does not use it.

```rust
use exif_core::write::{exif_block, BlockOptions};

let plan = exif_block(source_tiff_bytes, &BlockOptions::new())?;
let len = plan.len();                 // the size, before you choose where it goes
let base = 8;                         // even, and past the 8-byte header
let block = plan.write(base)?;        // bytes with final offsets for that base
// Copy `block` to `base`, then point your IFD0's pointers at the block (LONG,
// count 1). A pointer is `None` when the block holds no such IFD (a GPS-only
// source has no Exif IFD), so write only the ones that are there.
if let Some(p) = plan.exif_position() {
    let exif_word = base + p;         // the value of IFD0's 0x8769
}
if let Some(p) = plan.gps_position() {
    let gps_word = base + p;          // the value of IFD0's 0x8825
}
```

By default the block is in the source's byte order. To get a little-endian block from a big-endian source (the order a writer with a fixed little-endian layout needs), ask for it; the values are converted by their declared type:

```rust
use exif_core::reader::ByteOrder;
use exif_core::write::{exif_block, BlockOptions};

let options = BlockOptions::new().with_byte_order(ByteOrder::Little);
let plan = exif_block(big_endian_source_bytes, &options)?;
assert_eq!(plan.byte_order(), ByteOrder::Little);
assert_eq!(plan.source_byte_order(), ByteOrder::Big);
let block = plan.write(8)?;           // little-endian bytes, final offsets
```

Two content rules keep values readable across the swap: a CFAPattern (0xA302) has its two header SHORTs swapped and the rest copied, and `UNICODE` text in UserComment, GPSProcessingMethod and GPSAreaInformation (the last two as ASCII or UNDEFINED) has its 16-bit units swapped. An entry whose meaning depends on the byte order and that no measured rule converts (OECF, SpatialFrequencyResponse and DeviceSettingDescription, which the Exif specification starts with two SHORTs, and the tags ExifTool 13.55 reads with a format of its own under some declared types) is left out and reported as `OmitReason::ByteOrder`; this happens only when the orders differ. In a cross-order block the self-check compares each entry's decoded value with the source's, not its bytes.

`BlockOptions::with_policy(StripPolicy::AllPii)` (or any DEC-009 preset, or `Custom`) leaves out, in the same pass, the entries whose category the policy holds, each reported as `OmitReason::Policy { category }`. Under a set holding `Gps` the GPS IFD is not written and `gps_position()` is `None`. It reaches only the block: IFD0's identity tags (Make, Model, Artist, Copyright, DateTime, Software) are yours to filter, entries with no category are kept under every preset, and a policy never changes whether a source builds.

The block is in the requested byte order (the source's when none is asked for). It is read back through the crate's own walk before it is returned, and an entry it leaves out is named in `plan.omissions()` with a reason: a MakerNote (never moved), an entry that carries an offset the block does not rewrite (the strip and tile offsets, `SubIFDs`, and the others ExifTool relocates), or a field type it cannot size. A source it cannot rebuild safely is refused with a typed reason and no bytes. A non-empty block cannot start inside the TIFF header (`base` of at least 8).

## Build and test

App commands live in `app.just` (details in `AGENTS.md` §6):

```bash
just build              # cargo build
just test               # cargo test (oracle tests skip LOUDLY without exiftool)
just lint               # fmt check + clippy
just deny               # license policy (permissive-only dependencies)
just forbid-unsafe      # re-check that no unsafe code exists
just fuzz-smoke [TARGET]  # 60 s smoke per fuzz target (tiff_ifd, jpeg_segments, rewrite_jpeg, rewrite_tiff, rewrite_png, rewrite_webp, exif_block, audit, audit_render, cli_args, png_chunks, webp_riff, heic_boxes)
just fuzz-long-red-proof  # the 24 h fuzz run's summary, shown red on canned records (the run itself: docs/fuzzing.md)
just oracle-record      # re-record ExifTool output for the parity fixtures
just mutation-oracle    # mutated-copy red-proofs against the committed ExifTool records
```

Run `just --list` for the full set, including the lint and gate red-proofs.

The 60 s smoke, the 24 h fuzz run on GitHub Actions and how to read its summary are in [docs/fuzzing.md](docs/fuzzing.md).

## Process

This repo is built with a spec-driven, multi-agent workflow (Claude architects and reviews, a separate implementer agent builds from handoffs). The workflow commands (`just status`, `just new-spec`, ...) come from [spec-driven-template](https://github.com/jysf/spec-driven-template), which this repo was scaffolded from (`VERSION` records the template version); they are not documented here.

- `AGENTS.md`: conventions, constraints and the build/test commands.
- `docs/PLAYBOOK.md` and `docs/USAGE.md`: the workflow and its daily loop.
- `projects/PROJ-001-diamond-exif-m1/brief.md`: the current project; `just status` shows where it stands.

## Where things live

| Path | Purpose |
|---|---|
| `AGENTS.md` | Conventions for agents working in this repo |
| `.repo-context.yaml` | Structured metadata about the app |
| `docs/` | Architecture, data model, API contract |
| `guidance/` | Repo-level rules, open questions, and the signals ledger (`just dash signals`) |
| `decisions/` | Decision log (accumulates across projects) |
| `projects/` | Each project (wave of work) lives here |
| `projects/*/brief.md` | What this project is and why |
| `projects/*/stages/` | Stages within a project |
| `projects/*/specs/` | Specs within a project |
| `projects/*/handoffs/` | Architect → implementer delegation records |
| `src/`, `tests/`, `fuzz/` | single crate for now (`exif-core` with the `exif-audit` bin); `exif-pro` and `site/` at M2 |

## License

`exif-core`: MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`). `exif-pro`: proprietary.
