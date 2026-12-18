---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-020                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: diamond-exif

created_at: 2026-12-08
shipped_at: 2026-12-18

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
  sessions:
    - tokens_total: 4818422
      estimated_usd: null
      recorded_at: 2026-12-18
      notes: "Measured by the orchestrator from transcript 6543613a (Opus 5.5), every main-loop message from 'Frame M1e/M1f' (2026-12-08T18:09Z) to 2026-12-18T22:08Z (the stage-close cost check): 982 de-duplicated messages, each counted once with its largest output, sidechains excluded; input 2,104 + output 917,863 + cache_creation 3,898,455, cache reads (207,054,260) excluded, as at STAGE-014 to STAGE-017. Covers this stage's frame (which also framed STAGE-021, not separable), eleven spec designs with their probes and scratch-clone measurements, 52 handoffs and their reconciliation, the ship fixes made in place of extra verify rounds (SPEC-062, SPEC-067), eleven ships, nine context compactions, and this close up to the measurement, so it is a floor: the close's last edits are not in it. The STAGE-014 close's tail before the frame (2026-12-08T07:20Z to 18:09Z, 17 messages, 167,018 tokens) is not counted here. The build, fix and verify subagents are in the specs' cost sessions. USD left null: no Opus rate is recorded in the repo."
    - tokens_total: 141243
      estimated_usd: null
      recorded_at: 2026-12-18
      notes: "The Explore subagent 'Map ICC/IPTC strip test coverage' run at SPEC-058's design (2026-12-08), the one subagent of this stage that belongs to no handoff, so it is in no spec's cost sessions. Figure from the harness task-notification <usage> (subagent_tokens; duration_ms 129,252)."
                                    # - tokens_total: N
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
- [x] SPEC-066 (shipped on 2026-12-18) — [M] TIFF engine: an IFD whose table ends at the data end with 0 or 2 bytes of its next-IFD word is read and flagged (new non-halting NextIfdPointerMissing issue), as ExifTool 13.55 reads it in TIFF, JPEG, PNG, WebP and HEIC; 1 or 3 bytes stay a failure; writer unchanged (refuses unclean blocks). DEC-001 amendment; jysf chose "Read and flag" (2026-12-18)

- [x] SPEC-068 (shipped on 2026-12-18) — [S] C2PA audit fuzz seeds: `jpeg-c2pa`, `jpeg-c2pa-split`, `png-c2pa`, `webp-c2pa` in `fuzz/seeds/audit` (byte for byte the SPEC-059 fixtures); inventory records re-recorded (additions only) and 13 pins updated. jysf chose a follow-up spec at the SPEC-059 verify (2026-12-08, `spec-059-audit-seeds-vs-pinned-records`); the optional `Z` 1, 3, 2 fixture already exists (`jpeg-split-z-out-of-order`).
**Count:** 11 shipped / 0 active / 0 pending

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

Drafted at the close (2026-12-18, Prompt 1d).

**Success criteria against what shipped:**

| Criterion | Status | Shipped by |
|---|---|---|
| `exif-core` reads a HEIC's Exif (IFD0, Exif, GPS, Interop), XMP and ICC, with ExifTool read parity in both byte orders, shown red by replay-and-perturb and mutated-copy red-proofs | Met | SPEC-061, SPEC-064, SPEC-062, SPEC-067, SPEC-065 |
| `heic_boxes` exists, runs in the 60 s smoke, and its seeds cover every box class the walker names | Met | SPEC-060 |
| `exif-audit` reports a HEIC's findings and inventory; the preview and `strip` refuse HEIC, naming M1's read-only rule | Met | SPEC-063 |
| A JUMBF box labelled `c2pa` is reported as C2PA in JPEG, PNG and WebP, and in HEIC if the walker meets one; which presets keep it is unchanged | Met for JPEG, PNG and WebP. HEIC: not done | SPEC-059, SPEC-068 |
| ICC and IPTC are kept or removed as DEC-009 says in each writable container and preset, checked against ExifTool and shown red | Met: 20 container × preset cells | SPEC-058 |

The HEIC C2PA clause was conditional. `src/heic` has no C2PA or JUMBF case, and no HEIC C2PA fixture was made, so a C2PA store in a HEIC is not named C2PA. See Follow-ups.

**Value contribution:** each `value_link` delivered.
- `exif-audit` reads HEIC and refuses to strip it.
- C2PA is named in every writable container.
- The ICC/IPTC grid is measured and oracle-checked.

Four specs have no user-visible outcome by design: SPEC-058, SPEC-062 and SPEC-065 are test-only checks, and SPEC-068 changes only the test corpus. SPEC-066 was not planned, and it fixed a reading gap in all five containers.

**Summary.**
- **Built against planned:** 11 specs shipped where the frame named 6. Five were added:
  - SPEC-064, from SPEC-062's design;
  - SPEC-065, split from SPEC-062 at its design;
  - SPEC-066, found at SPEC-061's verify round 3;
  - SPEC-067, found at SPEC-062's verify rounds;
  - SPEC-068, from SPEC-059's verify.
- **Harder than expected:** the HEIC chain was harder than the STAGE-008 shape suggested.
  - Specs used 9,915,712 subagent tokens against 6,850,000 estimated (1.45×).
  - Sizes were estimated as 3 S, 4 M and 4 L. They came out as 1 S, 3 M, 5 L and 2 XL.
  - There were 26 verify rounds across 11 specs. SPEC-061 and SPEC-062 took four each.
- **Emergent integration behaviour:** ExifTool reads a HEIC as QuickTime, so metadata lives in many places outside items (`moov`, `meco`, `moof`, `uuid`, the HEIC's own `meta`). Each parity round found more of them until SPEC-067 swept the placements. A TIFF-engine gap (an IFD with no next-IFD word) showed up through HEIC but was fixed for every container (SPEC-066).

- **Did we deliver the outcome in "What This Stage Is"?** Yes.
  - HEIC is a read-only container with ExifTool read parity, its own fuzz target and audit wiring.
  - C2PA is detected in JPEG, PNG and WebP.
  - The ICC/IPTC passthrough is pinned.
  - The one gap is the conditional HEIC C2PA clause.
- **How many specs did it actually take?** 11 against 6 planned. 52 build, fix and verify subagents ran, plus one design-time Explore.
- **How many outlines survived unchanged?** 4 of 6 kept their scope (SPEC-058, 059, 060, 061), though SPEC-061 grew from M to XL.
  - The parity outline was split three ways (SPEC-062, 064, 065) and its survey moved to SPEC-067.
  - The audit-wiring outline (SPEC-063) gained SPEC-061's unread-item rule.
- **What changed between starting and shipping?** "HEIC metadata" turned out to mean everywhere ExifTool's QuickTime reader looks, not only the `iinf`/`iloc` items, so a 6-spec frame became 11 specs.
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - AGENTS.md §15 During design gains one checklist, "Before design is done, check the rules and red-proofs", with four items: one test for every rule and every check within it; a stop gets a valid element after it; the builder measures every gap it fills; mutate and run at design. jysf approved all four at this close.
  - The toolchain brief should state the lint scope for `tests/` and the exhaustive `Error` index tables. This is recorded in `stage-020-cleanups`, not changed now.
- **Signals dispositioned at this close?** All six stage-close lessons were walked. New lessons and cleanups were recorded too.
  - **Codified:**
    - `a-rule-stated-in-prose-needs-its-own-test` (N=3: SPEC-050, 058, 059);
    - `stop-condition-needs-a-valid-element-after-it` (new, N=3);
    - `builder-decided-gaps-need-an-oracle-check` (new, N=3);
    - `measure-at-design-by-mutating` (new, N=3). SPEC-066's and SPEC-068's reflections counted it at N=3 and N=4, but the record shows three instances. SPEC-068's "run the red-proof at design" is folded in.
  - **Still watch, no occurrence:**
    - `equality-guard-plants-must-vary-in-kind` (N=1);
    - `check-then-open-needs-a-safe-open` (N=2);
    - `hand-typed-mirrors-of-a-decision-table-drift` (N=1);
    - `text-guards-over-config-invite-open-ended-mutant-rounds` (N=1);
    - `design-must-tabulate-the-state-it-introduces` (N=1).
  - **New watch:**
    - `measure-every-writer-layout-and-policy` (N=2: SPEC-064, 066);
    - `survey-where-the-oracle-reads` (N=2: SPEC-062, 067);
    - `cap-change-needs-its-bound-re-stressed` (N=1: SPEC-061);
    - `fuzz-model-must-derive-from-the-reader` (N=1: SPEC-063);
    - `oracle-absence-must-prove-the-read-succeeded` (N=1: SPEC-058).
  - **New process debt:** `stage-020-cleanups`, owned by the project close.
- **Should any spec-level reflections be promoted to stage-level lessons?** Yes: the four codified lessons and five new watch signals above. Two last-round punch lists were wording only, and the architect fixed them in the ship commit instead of running another verify (SPEC-062 round 4, SPEC-067 round 2). That worked, and it is not a signal.

**Archive fixes at this close:** SPEC-062's and SPEC-067's reflections were missing questions 4 and 5, so they were added. SPEC-067 also had a second, empty Reflection template, which was removed.

## Follow-ups

- **HEIC C2PA (conditional criterion, not done).** The HEIC reader has no C2PA case. This is a candidate spec for M2 with HEIC writing, or for STAGE-021 if the oracle matrix needs the cell. It is jysf's call; nothing is written.
- **ExifTool helpers ignore exit status** (`tests/support/tools.rs`, from SPEC-058). This is an S-M spec candidate, offered at SPEC-058's ship. It is recorded in `stage-020-cleanups`.
- **Small items, also in `stage-020-cleanups`:**
  - no fuzz model checks a counted HEIC box's payload bytes (SPEC-063 N3);
  - the bare TIFF `exif-ifd-next-missing` refusal offset moved from 38 to 0 (SPEC-066 N3);
  - five tooling frictions.
- **Next stage:** STAGE-021 (M1f release gates). Its inputs now exist: `heic_boxes` for the 24 h run, and HEIC read cells for the oracle matrix.
