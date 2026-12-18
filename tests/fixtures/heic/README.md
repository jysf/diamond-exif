# HEIC fixtures (SPEC-060)

Licence-clean, generated at the SPEC-060 design on 2026-12-08. No camera file.

- `sips-bare.heic` (533 bytes): a generated 16×16 PNG gradient, converted with `sips -s format heic` (macOS 26.6.2).
- `sips-exif-xmp.heic` (3,638 bytes): the same file after
  `exiftool -overwrite_original -GPSLatitude=48.85 -GPSLatitudeRef=N -Artist=Tester -XMP-dc:Creator=Tester`
  (ExifTool 13.55). It has items `hvc1` (1), `Exif` (2) and `mime` `application/rdf+xml` (3), `iloc` v0 with 4-byte offsets and lengths, `iref` `cdsc` from 2 and 3 to 1, and an `nclx` `colr` (no ICC).

The bytes are the fixture; do not regenerate them in a test.

## Read-parity fixtures (SPEC-062)

Generated at the SPEC-062 design on 2026-12-16 with `sips` (macOS 26.6.2) and ExifTool 13.55. Today's `sips -s format heic` of the same PNG is byte-identical to `sips-bare.heic`. `FULL` below stands for these 23 tags:

```
-IFD0:Make=DiamondCam -IFD0:Model=M1 '-IFD0:Orientation#=6' -IFD0:XResolution=72
-IFD0:Software=sw -IFD0:ModifyDate='2024:01:02 03:04:05' -IFD0:Artist=Tester -IFD0:Copyright=CC
-ExifIFD:FNumber=2.8 -ExifIFD:ISO=200 -ExifIFD:DateTimeOriginal='2024:01:02 03:04:05'
-ExifIFD:ExposureCompensation=-0.3333333 -ExifIFD:ExposureTime=0.125 '-ExifIFD:ExposureProgram#=2'
-ExifIFD:FocalLength=4.5 -ExifIFD:ExifImageWidth=16 -GPSLatitude=37.4175 -GPSLatitudeRef=S
-GPSLongitude=122.1 -GPSLongitudeRef=W -XMP-xmp:CreatorTool=ct -IFD0:ImageWidth=16 -IFD0:ImageHeight=16
```

Each file was made from a copy, with `exiftool -q -overwrite_original`:

- `sips-full-ii.heic` (3,987 bytes): `sips-bare.heic`, then `-ExifByteOrder=II` plus `FULL`. Holds every one of the 20 parity selectors, and an XMP packet with `xmp:CreatorTool`. Its Exif item has a 4-byte offset of 6 and then `Exif\0\0`, the layout cameras use.
- `sips-full-mm.heic` (3,987 bytes): the same with `-ExifByteOrder=MM`.
- `sips-other-ii.heic` (3,983 bytes): `sips-full-ii.heic`, then every selector rewritten to other values. These are `Make=OtherCam`, `Model=M2`, `Orientation#=3`, `XResolution=300`, `Software=sw2`, dates `2025:05:05 05:05:05`, `Artist=Other`, `Copyright=DD`, `FNumber=4`, `ISO=400`, `ExposureCompensation=1`, `ExposureTime=0.5`, `ExposureProgram#=3`, `FocalLength=9`, `ExifImageWidth=32`, `GPSLatitude=10` N, `GPSLongitude=20` E, `ImageWidth=32` and `ImageHeight=32`.
- `sips-grid-full.heic` (4,765 bytes): a 1100×64 flat-colour PNG (RGB 40, 90, 160) converted with `sips -s format heic`, which tiles it. The primary item 4 is a `grid` over three `hvc1` tiles. Then `FULL` is written (ExifTool's default byte order, `MM`).
- `sips-xmp-only.heic` (3,406 bytes): `sips-bare.heic`, then only `-XMP-xmp:CreatorTool=ct`.
- `sips-exif-removed.heic` (3,455 bytes): `sips-full-ii.heic`, then `-EXIF:all=`. ExifTool leaves an empty `Exif` item and the XMP.

Neither `sips` nor ExifTool 13.55 writes an ICC profile into HEIC (measured: `sips -m`, `sips --embedProfile`, `exiftool -ICC_Profile<=`). ICC parity therefore uses code-built `colr` `prof` boxes in `tests/support/oracle_heic.rs`.
