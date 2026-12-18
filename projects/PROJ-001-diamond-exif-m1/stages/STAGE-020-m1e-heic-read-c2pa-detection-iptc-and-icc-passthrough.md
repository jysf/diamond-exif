---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-020                     # stable, zero-padded, continuous across the repo
  status: active                    # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: diamond-exif

created_at: 2026-12-08
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: "exif-core reads every container the design names: HEIC joins JPEG, TIFF, PNG and WebP as a read-only container with ExifTool read parity, and the audit names C2PA and checks that IPTC and ICC pass through the strip as DEC-009 says."
  delivers:
    - "exif-audit reads a HEIC file: Exif, GPS and XMP findings, inventory and a preview that says strip is refused (HEIC is read-only in M1)"
    - "A JUMBF box that holds a C2PA manifest is named as C2PA in the audit, in every container that carries one"
    - "A measured, oracle-checked statement of what every preset does to an ICC profile and an IPTC block, in each writable container"
  explicitly_does_not:
    - "write or strip HEIC of any kind (design §6: M2)"
    - "parse a C2PA manifest, or change which presets keep it (jysf, 2026-12-08: detect, keep today's rule)"
    - "decode IPTC records or ICC profiles beyond locating them"
    - "the M1f release gates (STAGE-021)"

# Orchestration cost — the spend that has no spec to attach to (roadmap:
# orchestration + framing cost attribution). Framing a stage, deciding the spec
# breakdown, and cross-spec steering all happen BEFORE/BETWEEN specs, so today
# they are invisible and recorded cost is systematically under-counted.
#
# THE ORCHESTRATOR FILLS THIS — not the human. At stage close, read your own
# session total (`/cost` in Claude Code; the `usage` object via API) and append
# one entry. Stage grain ONLY: do not try to split orchestration across specs —
# that is a division you cannot observe, so any per-spec number is invented.
# Warn-only, never a gate. A null here is honest; a guess is not. (DEC-013 §5)
orchestration_cost:
  sessions: []                      # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-020: M1e HEIC read, C2PA detection, IPTC and ICC passthrough

## What This Stage Is

Milestone M1e of the design (§12): the read side reaches its last container and its last two metadata kinds. HEIC gets the same treatment PNG and WebP got in STAGE-008: an ISOBMFF box walker with a tolerant issue channel and its own fuzz target, the Exif, XMP and ICC items found through `iinf` and `iloc`, ExifTool read parity with red-proofs, and audit wiring. HEIC stays read-only: the preview and the writer refuse it, as today. Alongside it, the audit learns to tell a C2PA manifest from any other JUMBF box, and a passthrough check pins what each preset does to an ICC profile and an IPTC block in JPEG, TIFF, PNG and WebP.

## Why Now

Framed 2026-12-08 by jysf, after STAGE-014 closed with no active work. M1e is the last read milestone before M1f's release gates (STAGE-021), and M1f's "oracle matrix complete" and 24 h fuzz run both need `heic_boxes` to exist first. HEIC is today only sniffed (`Sniffed::Heic`, reported as unsupported).

**Frame probe (2026-12-08, ExifTool 13.55, macOS):** `sips -s format heic` makes a 533-byte licence-clean HEIC from a generated 16×16 PNG. ExifTool writes `-GPSLatitude`, `-Artist` and `-XMP-dc:Creator` into it. `exiftool -v2` shows three items in `iinf` (`hvc1` primary, `Exif`, `mime` `application/rdf+xml`), each located by `iloc` (construction method 0, base 0) and linked to the primary by `iref`. The sips file carries an `nclx` colour box, not an ICC profile, so an ICC fixture needs another route, found at design.

## Success Criteria

- `exif-core` reads a HEIC file's Exif (IFD0, Exif, GPS, Interop) and XMP items and its ICC profile. Read parity with ExifTool (`-T -n -s3`) holds on the fixture set, both TIFF byte orders, and is shown red by replay-and-perturb and mutated-copy red-proofs.
- `heic_boxes` exists, runs in the 60 s CI smoke, and its seeds cover every box class the walker names.
- `exif-audit` reports a HEIC file's findings and inventory. Its preview and the library's strip refuse HEIC, naming M1's read-only rule.
- A JUMBF box whose description label is `c2pa` is reported as C2PA in JPEG (APP11), PNG (`caBX`) and WebP (`C2PA`), and in HEIC if the walker meets one. Which presets keep it does not change: every preset but `Everything` keeps it, and the preview flags what it may hold.
- For each writable container and preset, the ICC profile's bytes and the IPTC block are kept or removed as DEC-009 says. This is checked against ExifTool's reading of the output and shown red.

## Scope

### In scope
- An ISOBMFF walker for HEIC: `ftyp`, `meta` (full box), `hdlr`, `pinf`/`iinf`, `iloc`, `iref`, `idat`, `iprp`/`ipco`/`colr`. Size and `largesize`, a depth bound, and extents checked against the file. Its DEC follows DEC-017 and DEC-019.
- HEIC metadata regions: the `Exif` item, with its 4-byte TIFF header offset, handed to the TIFF engine; `mime` XMP items; an ICC `colr` (`prof`/`rICC`).
- HEIC read parity, fixtures and records, audit wiring, README rows.
- C2PA detection in the audit across containers, and a DEC-006 amendment for it.
- The IPTC/ICC passthrough check for JPEG, TIFF, PNG and WebP.

### Explicitly out of scope
- Any HEIC write, strip or rebuild (M2). AVIF and other ISOBMFF brands beyond what HEIC's sniff already accepts, unless the walker reads them for free.
- C2PA manifest parsing or validation, and any change to which presets keep a manifest.
- IPTC IIM record decoding (design §4's `iptc.rs`) and ICC profile decoding.
- The release gates (STAGE-021).

## Spec Backlog

Order: the two independent small specs first, then the HEIC chain, one spec at a time.

- [x] SPEC-058 (shipped on 2026-12-08) — [S] IPTC and ICC passthrough check: measure what each preset does to an ICC profile and an IPTC block in JPEG, TIFF, PNG and WebP (existing strip sweeps may already cover part; measure first), and add the missing oracle-checked, red-proofed cases
- [x] SPEC-059 (shipped on 2026-12-08) — [M] C2PA detection: identify a JUMBF box as C2PA by its `jumd` label in JPEG APP11, PNG `caBX` and WebP `C2PA`; audit category, finding, renderers; which presets keep it unchanged (all but `Everything`, as design §6 says); DEC-006 amendment for the detection
- [x] SPEC-060 (shipped on 2026-12-08) — [M] HEIC box walker: ISOBMFF boxes, size and `largesize`, full boxes, depth bound, `iinf`/`iloc`/`iref` read, extents checked, tolerant issues, the `heic_boxes` fuzz target (DEC for the ISOBMFF walk, modelled on DEC-017 and DEC-019)
- [x] SPEC-061 (shipped on 2026-12-11) — [L → XL] HEIC metadata regions: `Exif` item (4-byte offset, then TIFF) to the TIFF engine, `mime` XMP, ICC `colr`; several Exif items; items in `idat` (construction method 1); refusal of construction method 2. 97 measured shapes at design (DEC-026); split items joined into a caller buffer (`read_with`); `unread_items()` counts what is refused. 1,712,548 tokens over 8 metered sessions (four verify rounds) against 1,000,000
- [x] SPEC-064 (shipped on 2026-12-16) — [S → L] HEIC `iloc` field sizes: read every `base_offset_size` and `index_size` from 0 to 15 (ExifTool 13.55 reads them all; the walker refused all but 0, 4 and 8 and left the item unread with `unread_items()` 0), with a non-halting `NonstandardIlocFieldSize`; DEC-025 amendment, DEC-026 difference 11 (a non-zero odd-size base: we read, ExifTool takes it as 0). jysf chose "decode, read at least what ExifTool reads" (2026-12-16)
- [x] SPEC-062 (shipped on 2026-12-17) — [L] HEIC read parity against ExifTool: `sips` + ExifTool fixtures (both byte orders, GPS, XMP), ICC from a code-built `colr prof` (neither `sips` nor ExifTool writes ICC into HEIC, measured 2026-12-16), records, comparator rows with DEC-026 differences 7 to 11 pinned, live and replay comparison, replay-and-perturb red-proof (applies the SPEC-031/034 apparatus). Split by jysf at its design (2026-12-16): the mutated-copy red-proofs are SPEC-065, and the `iloc` field-size rule is SPEC-064, which ships first (`depends_on: [SPEC-064]`)
- [x] SPEC-067 (shipped on 2026-12-17) — [L] HEIC metadata outside items (hybrid, jysf 2026-12-17: locate XMP and plain TIFFs outside items in file order, count the rest): every place under `moov`, `meco`, `moof` and `uuid`, and inside the HEIC's own `meta`, where ExifTool 13.55 reads Exif, XMP or GPS in a HEIC (a top-level XMP `uuid`; `udta`/`trak` `XMP_`; QuickTime `©xyz`, `@xyz`, `loci`; Apple `mdta` location keys; TIFFs in Canon `CMT1`, `RMKN`, `SIGM`, `MVTG`; spherical `uuid` XMP); the walker enters none, so nothing is counted. Found at the SPEC-062 verify rounds 1 to 3; jysf chose one spec, Canon included, before SPEC-063 (`depends_on: [SPEC-062]`; SPEC-063 depends on it).
- [x] SPEC-065 (shipped on 2026-12-17) — [M] HEIC mutated-copy red-proofs for the read parity: library faults in the walker, item resolution and Exif payload, each shown red by SPEC-062's comparison, control first (`depends_on: [SPEC-062]`). Split from SPEC-062 at its design (jysf, 2026-12-16)
- [x] SPEC-063 (shipped on 2026-12-18) — [L] HEIC audit wiring: `Sniffed::Heic` becomes a read kind; findings, inventory, preview and writer refusal naming M1's read-only rule; renderers, CLI, fuzz seeds, README. From the SPEC-061 ship: `HeicMetadata::unread_items()` > 0, and a walker halt (`TooManyBoxes`/`TooManyItems`), count as metadata present but unread, so an audit never calls such a file clean
- [ ] SPEC-066 (frame) — [M] TIFF engine: an IFD whose table ends at the data end without its next-IFD pointer (or with part of it) is read, as ExifTool 13.55 reads it in TIFF, JPEG, PNG, WebP and HEIC; today the file is unreadable (IFD0) or loses the sub-IFD, flagged. DEC-001 amendment; every container's parity checked. Found at the SPEC-061 verify, measured at the SPEC-062 design; jysf chose its own spec after SPEC-063 (2026-12-16)

- [ ] (not yet created) — [S] C2PA audit fuzz seeds: one C2PA seed per container plus a split JPEG in `fuzz/seeds/audit`; re-record and re-pin the inventory and budget records that corpus feeds; optionally an oracle fixture `Z` 1, 3, 2 with the rest. jysf chose a follow-up spec at the SPEC-059 verify (2026-12-08, `spec-059-audit-seeds-vs-pinned-records`). Not counted until `just new-spec` creates it.
**Count:** 9 shipped / 2 active / 0 pending

## Design Notes

- **Shaped like STAGE-008.** The PNG reader took a walker (M), regions (M), parity (L) and audit wiring (L). The HEIC chain follows that shape, and each spec reuses the apparatus STAGE-008 built rather than making its own.
- **Read-only is a contract, not a gap.** Every HEIC path through the preview and the writer must refuse, by name, and a test must show it. HEIC strip is M2's (design §6).
- **C2PA (jysf, 2026-12-08): detect, keep today's rule.** A JUMBF box is removed only when the policy holds `Jumbf`, which only `Everything` does. Every other preset keeps it, and the preview flags it as kept but may hold every tag category (DEC-009/DEC-012 may-hold relation), since a manifest can carry Exif assertions, GPS included. That already matches design §6 ("preserved by default"), so SPEC-059 adds detection only. (At frame the orchestrator first described the rule wrongly, as removal under every preset; corrected the same day, before any spec was designed.)
- **Measure every number the frame states** (AGENTS.md §12, codified at the STAGE-014 close). The fixture counts, the box classes and the passthrough grid are measured at each spec's design, not taken from this frame.
- **Fixtures:** licence-clean only. Use HEIC from `sips` plus ExifTool writes, and hand-built hostile variants. No real-camera files are committed (design §8).

## Dependencies

### Depends on
- STAGE-001/002/008 — the TIFF engine, the JPEG walker, the PNG and WebP readers, and the oracle apparatus (SPEC-005, SPEC-031, SPEC-034)
- STAGE-003/010 — the audit model and the DEC-009 presets the passthrough check judges
- External: macOS `sips` for HEIC fixtures (design-time only; the committed fixtures are bytes)

### Enables
- STAGE-021 (M1f): `heic_boxes` in the 24 h fuzz run; HEIC read cells in the oracle matrix
- M2: HEIC strip, on a walker that already exists and is fuzzed

## Stage-Level Reflection

*Filled in when status moves to shipped. Run Prompt 1c (Stage Ship) in
FIRST_SESSION_PROMPTS.md to draft this.*

- **Did we deliver the outcome in "What This Stage Is"?** <yes/no + notes>
- **How many specs did it actually take?** <number vs. plan>
- **How many outlines survived unchanged?** <n of m — only if this stage was
  framed with `just frame-stage`. Counts outlines whose scope held from frame to
  ship. A low number means framing ran ahead of what was knowable; a high one
  means it's paying for itself.>
- **What changed between starting and shipping?** <one sentence>
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - <one-line updates>
- **Signals dispositioned at this close?** (Prompt 1d step 7) Every
  `type: lesson` signal in `/guidance/signals.yaml` owned by this stage close
  was walked — codified (at its bar), left `watch`, or dropped. No silent carry.
  - <note what codified / what's still watch + its N>
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - <one-line items — record below-bar ones as `watch` signals; don't codify yet>
