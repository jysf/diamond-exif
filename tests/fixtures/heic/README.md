# HEIC fixtures (SPEC-060)

Licence-clean, generated at the SPEC-060 design on 2026-12-08. No camera file.

- `sips-bare.heic` (533 bytes): a generated 16×16 PNG gradient, converted with `sips -s format heic` (macOS 26.6.2).
- `sips-exif-xmp.heic` (3,638 bytes): the same file after
  `exiftool -overwrite_original -GPSLatitude=48.85 -GPSLatitudeRef=N -Artist=Tester -XMP-dc:Creator=Tester`
  (ExifTool 13.55). It has items `hvc1` (1), `Exif` (2) and `mime` `application/rdf+xml` (3), `iloc` v0 with 4-byte offsets and lengths, `iref` `cdsc` from 2 and 3 to 1, and an `nclx` `colr` (no ICC).

The bytes are the fixture; do not regenerate them in a test.
