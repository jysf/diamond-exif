---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-070
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-021
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-026]             # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-067, SPEC-069]  # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-021's <capability>". Optional; null is acceptable.
value_link: "Closes the reads-less HEIC gap SPEC-069's verify found: a location or other value ExifTool prints from a top-level udta is now counted, so the audit's read-or-count rule holds before the release gates run."

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 750000
  sessions:
    - cycle: build
      handoff: HANDOFF-200
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 310166
      estimated_usd: null
      duration_minutes: 52
      recorded_at: 2026-12-19
      notes: "Recorded by the orchestrator from the final task notification: subagent_tokens 310,166; duration_ms 3,080,863 (51.3 min, rounded up to 52)."
    - cycle: verify
      handoff: HANDOFF-201
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 204126
      estimated_usd: null
      duration_minutes: 18
      recorded_at: 2026-12-19
      notes: "Recorded by the orchestrator from the final task notification: subagent_tokens 204,126; duration_ms 1,022,173 (17.04 min, rounded up to 18)."
    - cycle: verify
      handoff: HANDOFF-202
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 126387
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2026-12-19
      notes: "Recorded by the orchestrator from the final task notification: subagent_tokens 126,387; duration_ms 749,223 (12.5 min, rounded up to 13)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-19
      notes: "Main-loop, not separately metered (design and ship are counted in STAGE-021's orchestration cost at its close)."
  totals:
    tokens_total: 640679
    estimated_usd: 0.00
    session_count: 4
shipped_at: 2026-12-19
---

# SPEC-070: HEIC top-level udta: count each child ExifTool prints

## Context

STAGE-021's second backlog item. jysf added it on 2026-12-18, after SPEC-069's
verify round 3. That round found that a location in a top-level `udta/©xyz` of
a HEIC is reported `ok` with no finding, while ExifTool 13.55 prints it as
`[FLIR] UserData_xyz`.

SPEC-067's outside walk (DEC-026 amendment of 2026-12-17) starts only at a
top-level `moov`, `meco` and `moof`. It counts every child of a `udta` it
enters, but it never enters a top-level `udta`. The `(Ctx::Top, _)` arms of
`dispatch` in `src/heic/walk.rs` skip a top-level `udta` silently. That breaks
SPEC-067's rule for HEIC: metadata ExifTool reads is either located or counted
as unread.

## Measured at design (ExifTool 13.55, 2026-12-18 and 2026-12-19)

Each probe is `tests/fixtures/heic/sips-bare.heic` with one `udta` appended
after `mdat`, or inserted after `ftyp` where noted. ExifTool was run as
`exiftool -a -G1 -s -u -FLIR:all -EXIF:all -XMP:all -Composite:GPSLatitude
-Composite:GPSLongitude -Warning <file>` and with `-a -G1 -s -u` alone. The base
file prints none of these tags.

**What ExifTool does.** It reads a top-level `udta` through its FLIR table (a
FLIR camera stores its data there). Each child prints as at most one value in
group `[FLIR]`, and nothing inside a child is decoded:

- A `©` atom (first byte 0xA9) prints as `UserData_<last three bytes>`, the
  string after the QuickTime length and language. This holds for every `©`
  type tried: `xyz`, `mak`, `day`, `too`, `nam`, `swr`, `mod`, `cmt`, `ART`,
  `abc`. A `©` atom prints **nothing** when its payload is not a well-formed
  QuickTime string. That covers an empty payload, 2 bytes, a 4-byte header
  declaring length 0, raw text with no header, and a declared length past the
  payload.
- Any other type prints as `Unknown_<type>`, raw, **even when its payload is
  empty** (the value is then an empty string). Types measured: `@xyz` (printed
  as `Unknown_x40xyz`), `auth`, `cprt`, `XMP_` (the packet as text: no
  `XMP-*` tag), `meta` (binary: no `ilst` tag), a nested `udta` (binary),
  `RMKN`, `SIGM` and `MVTG` (binary: no `IFD0`, `GPS` or `Composite` tag),
  `free` and `abcd`.
- A `uuid` child prints nothing, with any user type, including the XMP UUID
  and the C2PA BMFF UUID with a valid `manifest` payload, and with a `uuid` too
  short for its user type.
- **Walk.**
  - An empty `udta`, or one holding only 1 to 7 bytes, prints nothing.
  - Two children print two values, in order, including two of the same type.
  - Children after a `uuid` still print.
  - Two top-level `udta`s both print, and so does a `udta` placed before
    `meta`.
  - A 64-bit `largesize` child prints.
  - 1 to 7 bytes after the last child are ignored.
- **Bad children.**
  - A child whose size runs past the `udta` prints no value. It gives
    `Warning: Truncated '\xa9xyz' data (missing N bytes)`, and the children
    before it still print.
  - A child of size 4 (smaller than its header) gives
    `Warning: Invalid atom size`, and nothing after it prints.
  - A child of size 0 prints nothing, and no warning is given.
- **Bad `udta`.**
  - A top-level `udta` that runs past the end of the file prints nothing. It
    gives `Warning: Truncated 'udta' data (missing N bytes)`.
  - A top-level `udta` of size 0 prints nothing, and no warning is given.
- **Control.** Under `moov`, the same `udta/RMKN` prints `IFD0:Make`, `GPS:*`
  and `Composite:GPSLatitude`, and `udta/XMP_` prints `XMP-dc:Creator`. So the
  command above shows a decoded tag when ExifTool decodes one.

**Ours today.** `exif-audit` reports `ok` with no finding for every probe.
`unread_boxes()` is 0 and no region or Exif block is located.

**Mutation at design.** The rule below, applied in a scratch worktree (11
lines in `walk.rs`): see "Mutation at design" below for what moved.

## The rule (a DEC-026 amendment)

1. **Where.** A `udta` box at the top level of the file, wherever it is among
   the other top-level boxes. Every top-level `udta` is entered. A `udta`
   anywhere else stays under SPEC-067's rule, unchanged.
2. **Counted, never entered or located.** Each direct child of a top-level
   `udta` is counted unless one of these holds:
   - its type is `uuid`;
   - its payload is empty.

   Each counted child adds 1 to `unread_boxes()`. It also gives one non-halting
   `UnreadMetadataBox { box_type, offset }` issue, with the child's own type and
   input offset, which is SPEC-067's counted form.

   No child is entered, decoded or located. That holds for `XMP_`, `RMKN`,
   `SIGM`, a nested `meta` or `udta`, and every other type. A nested `meta` or
   `udta` counts once, and nothing inside it counts.
3. **The walk.** The children are framed by the walker's existing `frame`, the
   same way as any container's children, and they are recorded in the box
   list.
   - A child that runs past the `udta` gives the existing `Truncated` issue.
   - A child too small for its header gives the existing `BadBoxSize` issue.
   - In both cases the `udta` ends there. The top-level walk goes on after it.
   - 1 to 7 bytes after the last child are skipped silently.
   - A top-level `udta` that runs past the file gives the existing top-level
     `Truncated` issue, as any top-level box does.
   - A size-0 child runs to the `udta`'s end, and a size-0 top-level `udta`
     runs to the file's end. That is the walker's existing size-0 rule.
4. **Audit.** Each counted child is one finding under SPEC-063's existing
   mapping: category `heic_box_category(box_type)` (for example `©xyz` is
   `Gps` and `©mak` is `CameraModel`; `XMP_`, `RMKN` and `meta` are
   `OtherSegment`). Each adds to `failed_blocks`, so the file is not clean.
   Nothing in `src/audit` changes.
5. **Recorded differences** (added to DEC-026's SPEC-067 amendment, clause 4,
   by the new amendment):
   - **D1, an empty non-`©` child.** ExifTool prints an empty value; we count
     nothing, since an empty payload holds no metadata. Fixtures AE and AF.
   - **D2, a `©` atom that is not a well-formed QuickTime string.** ExifTool
     prints nothing; we count it. This is the safe side for an audit: AI is a
     raw location ExifTool does not show. Fixtures AG, AH, AI and AJ.
   - **D3, a size-0 child.** ExifTool prints nothing for it; we count it when
     the bytes to the `udta`'s end are not empty. This is the safe side.
     Fixture AK.
   - **D4, a size-0 top-level `udta`.** ExifTool prints nothing; we count its
     children. This is the safe side. Fixture AL.

   Every difference is either an empty value (D1) or a box we count that
   ExifTool does not print (D2 to D4). So nothing ExifTool prints from a
   top-level `udta` is left uncounted, except an empty value.

## Decided at design (2026-12-18)

- **Count, mirroring ExifTool.** jysf chose this on 2026-12-18 over reusing
  the `moov/udta` rule. The `moov/udta` rule would locate `XMP_` and
  `RMKN`/`SIGM` and enter nested boxes, where ExifTool decodes nothing. Under
  this rule, each value ExifTool prints is one count.
- **The category table is unchanged.** A counted `XMP_` is `OtherSegment`, not
  `Xmp`. `tests/audit_heic_oracle.rs` gives an `Xmp` finding only when
  ExifTool prints `XMP-xmp:CreatorTool`, and here it prints no XMP tag.
- **A new judge, not the 22-selector oracle.** ExifTool fills none of the 22
  compared selectors from a top-level `udta`, so `tests/heic_oracle.rs` cannot
  see any of this. The new judge compares ExifTool's `[FLIR]` values with our
  counted types, child for child.

## Changed at build (2026-12-19)

- **U1's red example.** `Unknown_0x0001` is not unmappable under U1 as
  written: `0`, `x00` (a NUL), `0` and `1` are four bytes. The red test uses
  `Unknown_0x00001` (five bytes) instead; U1 is unchanged. No fixture has a
  type that ExifTool names in the `0x…` form, so the mapping is never asked to
  read one (ExifTool prints the type `00 00 00 01` as `Unknown_0x0001`, which
  U1 would map to other bytes).
- **Empty values.** ExifTool prints an empty value with a trailing space (rows
  O, AE, AF). The record and the judge trim it, so the record has no trailing
  whitespace.

## Changed at verify round 1 (2026-12-19)

- **P4, `red_u2_difference_closed`.** The edit this spec prescribed (delete
  AE's `Unknown_abcd` line) also trips U2's "ExifTool side moved" message, so
  the test passed with the "closed" check disabled. No record edit can reach
  that check alone: it guards the hand-typed table. The test now judges a copy
  of row AE whose ExifTool list is typed equal to its ours list. It requires
  the `U2 difference D1 closed` line and no "moved" line. With the closed
  check disabled, it fails.
- **P2.** D2 does not include an empty `©` payload. Rule 2 never counts an
  empty payload; row U agrees. The docs in `walk.rs` and DEC-026 said
  otherwise, and now do not.
- **P1** (stable clippy `question_mark` in `type_of_name`) and **P3** (the
  `heic-seed-udta-xyz` pin says `FLIR:UserData_xyz`) are build fixes.

## Goal

`heic::metadata::read` and `exif-audit` count each child of a top-level `udta`
that ExifTool prints, under the rule above, so a location or other value
there no longer reads as a clean file. A new ExifTool judge over 40 fixtures
checks this, child for child.

## Non-Goals

- Decoding any QuickTime atom, locating `XMP_`/`RMKN`/`SIGM` in a top-level
  `udta`, or entering a nested box there.
- Any change to `udta` handling under `moov`, `trak`, `mdia`, `meco` or `moof`
  (SPEC-067).
- Changing `HEIC_BOX_CATEGORIES`, `src/audit`, or the report schema.
- A `udta` inside a top-level box that the walk does not enter (`free`, `skip`,
  `mdat`).
- Writing or stripping HEIC (M1 is read-only).

## Inputs

- `src/heic/walk.rs`: `Ctx`, `dispatch` (the `(Ctx::Top, …)` arms),
  `enter_outside`, `outside_child`, `unread`, `pop`, and `frame`.
- `decisions/DEC-026-…`: the SPEC-067 and SPEC-069 amendments.
- `tests/c2pa_oracle.rs` and `tests/support/c2pa_shapes.rs`: the model for a
  fixture table, a committed record, a judge with named checks, and red tests
  that edit the record in memory.
- `examples/oracle_record.rs`: how a record section is written.
- `tests/support/tools.rs`: `exiftool_available`, `exiftool_version`, and
  `run_tool`.
- `fuzz/shared/heic_box_invariants.rs`: the independent outside-walk model.
  The `(Ctx::Top, b"moov")` arm is at line 303 and `outside` is at line 373.
- `examples/fuzz_seeds.rs`, `tests/fuzz_layout.rs`, `tests/inventory_oracle.rs`
  and `tests/budget_oracle.rs`: how a `heic_boxes` seed is made, how it is
  copied to `fuzz/seeds/audit`, and what pins those directories. SPEC-069's
  build commit `430ea1cc` shows the whole pattern.
- `tests/audit_heic.rs`, the one-box category table near line 310.

## Outputs

- **Modified, `src/heic/walk.rs`:**
  - a `Ctx::TopUdta` frame;
  - a `(Ctx::Top, BoxKind::Udta)` arm that enters it;
  - a `(Ctx::TopUdta, _)` arm that counts by rule 2;
  - doc comments that state the rule and the four differences;
  - `pop` lists the new context.
- **Modified, `src/heic/metadata.rs` rustdoc** (`unread_boxes`, and the module
  docs where SPEC-067's places are listed): add the top-level `udta`.
- **Created, `tests/support/heic_udta_shapes.rs`:**
  - `FIXTURES`, a builder over `include_bytes!` of `sips-bare.heic`;
  - the row table (below);
  - `ours(bytes)`, the `box_type`s of the `UnreadMetadataBox` issues in order;
  - `theirs(section)`, ExifTool's `[FLIR]` names mapped to box types;
  - the judge.
- **Created, `tests/heic_udta_oracle.rs`:**
  - live, replay and committed-equals-live tests (loud skip; a failure under
    `DIAMOND_EXIF_REQUIRE_ORACLE=1`);
  - the red tests;
  - the reader and audit tests listed under Failing Tests.
- **Created, `tests/oracle-fixtures/exiftool-heic-udta/records.txt`:**
  - written by `just oracle-record` (a new section in
    `examples/oracle_record.rs`);
  - its header is `# command: exiftool -a -G1 -s -u -FLIR:all -EXIF:all
    -XMP:all -Composite:GPSLatitude -Composite:GPSLongitude -Warning <file>`
    plus `# exiftool-version: 13.55`;
  - one `## <fixture>` section per fixture, holding ExifTool's lines verbatim.

  No other record changes.
- **Modified, `fuzz/shared/heic_box_invariants.rs`:** rule 2 typed again,
  independently, in the outside-walk model: a top-level `udta` is entered, and
  its children are counted by type and emptiness.
- **Seeds:** two `heic_boxes` seeds, byte for byte fixtures A and V:
  `udta-xyz` and `udta-mak-uuid-too`. They are copied into `fuzz/seeds/audit`
  as `heic-udta-xyz` and `heic-udta-mak-uuid-too` by the existing copy. Every
  record and count that pins either directory is updated, by additions only.
- **Existing tests that move:** see "Mutation at design". Each is updated in
  the build, and named in the handback.
- **Docs:**
  - `CHANGELOG.md`, under Unreleased;
  - the README's HEIC bullet;
  - a `## Amendment (2026-12-19, SPEC-070; proposed, accepted on merge)` in
    DEC-026: the rule above, clauses 1–5, in its own words;
  - the "Measured to agree" sentence in DEC-026, which lists "a top-level
    `udta/XMP_`", gets one clause: ExifTool prints that packet as a raw
    `FLIR` value, which SPEC-070 counts.
  - Never `decisions/INDEX.md`.
- **No new flags** and no new public API.

## The fixtures

Every fixture is `sips-bare.heic` plus one top-level `udta` appended, unless
the row says otherwise. Here `qt(t, s)` is a box of type `t` whose payload is a
2-byte length, a 2-byte language of 0 and the string `s`.
`XYZ = "+40.0000-074.0000/"`.

"ExifTool" and "ours" are the box types in order; `[]` is none.

| Row | Fixture | udta content | ExifTool | ours | Relation |
|---|---|---|---|---|---|
| A | `heic-udta-xyz` | `qt(©xyz, XYZ)` | ©xyz | ©xyz | Agree |
| B | `heic-udta-mak` | `qt(©mak, "ProbeMake")` | ©mak | ©mak | Agree |
| C | `heic-udta-day` | `qt(©day, "2020-01-02T03:04:05")` | ©day | ©day | Agree |
| D | `heic-udta-too` | `qt(©too, "ProbeSoftware")` | ©too | ©too | Agree |
| E | `heic-udta-at-xyz` | `@xyz` raw `XYZ` | @xyz | @xyz | Agree |
| F | `heic-udta-cprt` | `cprt`: 4 zero bytes, `15 C7`, `"Probe Copyright\0"` | cprt | cprt | Agree |
| G | `heic-udta-auth` | `auth`: the same form, `"Probe Author\0"` | auth | auth | Agree |
| H | `heic-udta-xmp` | `XMP_`, a one-line packet with `dc:creator` | XMP_ | XMP_ | Agree |
| I | `heic-udta-meta` | `meta`: full box, `hdlr` `mdir`, `ilst/©day/data` | meta | meta | Agree |
| J | `heic-udta-nested-udta` | `udta` holding `qt(©xyz, XYZ)` | udta | udta | Agree |
| K | `heic-udta-rmkn` | `RMKN`: an LE TIFF, IFD0 `Make` + GPS IFD (lat ref and lat) | RMKN | RMKN | Agree |
| L | `heic-udta-sigm` | `SIGM`: the same TIFF | SIGM | SIGM | Agree |
| M | `heic-udta-mvtg` | `MVTG`: the same TIFF | MVTG | MVTG | Agree |
| N | `heic-udta-free` | `free` `"hello"` | free | free | Agree |
| O | `heic-udta-one-nul` | `abcd` with one 0 byte | abcd | abcd | Agree |
| P | `heic-udta-uuid-xmp` | `uuid`, XMP UUID, the packet | [] | [] | Agree |
| Q | `heic-udta-uuid-c2pa` | `uuid`, C2PA BMFF UUID, 4 zero bytes, `manifest\0`, 8 zero bytes, `jumb` | [] | [] | Agree |
| R | `heic-udta-uuid-short` | `uuid` of size 12 | [] | [] | Agree |
| S | `heic-udta-empty` | nothing (size 8) | [] | [] | Agree |
| T | `heic-udta-stray` | 7 zero bytes | [] | [] | Agree |
| U | `heic-udta-xyz-empty` | `©xyz` of size 8 | [] | [] | Agree |
| V | `heic-udta-mak-uuid-too` | `qt(©mak, …)`, `uuid` C2PA + `xx`, `qt(©too, "SW")` | ©mak ©too | ©mak ©too | Agree |
| W | `heic-udta-dup-mak` | `qt(©mak, "ProbeMake")`, `qt(©mak, "Second")` | ©mak ©mak | ©mak ©mak | Agree |
| X | `heic-udta-two-udtas` | `udta(qt(©mak))` inserted after `ftyp`, `udta(qt(©too))` appended | ©mak ©too | ©mak ©too | Agree |
| Y | `heic-udta-before-meta` | `udta(qt(©xyz, XYZ))` inserted after `ftyp` | ©xyz | ©xyz | Agree |
| Z | `heic-udta-bad-size` | size-4 `abcd` header, then `qt(©mak)` | [] + warning | [] + `BadBoxSize` | Agree |
| AA | `heic-udta-overrun` | `qt(©mak)`, then a `©xyz` declaring 200 bytes with 4 present | ©mak + warning | ©mak + `Truncated` | Agree |
| AB | `heic-udta-largesize` | `©mak` with `size` 1 and a 64-bit size | ©mak | ©mak | Agree |
| AC | `heic-udta-past-eof` | a `udta` declaring 500 bytes, holding `qt(©mak)` | [] + warning | [] + `Truncated` | Agree |
| AD | `heic-udta-mak-stray` | `qt(©mak)`, then 3 zero bytes | ©mak | ©mak | Agree |
| AE | `heic-udta-empty-abcd-then-mak` | `abcd` of size 8, `qt(©mak)` | abcd ©mak | ©mak | Difference D1 |
| AF | `heic-udta-empty-meta` | `meta` of size 8 | meta | [] | Difference D1 |
| AG | `heic-udta-xyz-zero-string` | `©xyz`, payload 4 zero bytes | [] | ©xyz | Difference D2 |
| AH | `heic-udta-xyz-two-bytes` | `©xyz`, payload `ab` | [] | ©xyz | Difference D2 |
| AI | `heic-udta-xyz-no-header` | `©xyz`, payload raw `XYZ` | [] | ©xyz | Difference D2 |
| AJ | `heic-udta-xyz-length-past` | `©xyz`, length 50, language 0, `+40-074/` | [] | ©xyz | Difference D2 |
| AK | `heic-udta-size0-child` | `qt(©mak)`, then `©too` of size 0 and `ProbeSW` | ©mak | ©mak ©too | Difference D3 |
| AL | `heic-udta-size0` | a top-level `udta` of size 0, holding `qt(©mak)`, last in the file | [] | ©mak | Difference D4 |
| AM | `heic-udta-control-moov-rmkn` | `moov/udta/RMKN` (K's TIFF), no top-level `udta` | decoded | [] | Control |
| AN | `heic-udta-control-moov-xmp` | `moov/udta/XMP_` (H's packet), no top-level `udta` | decoded | [] | Control |

The "ExifTool" column is what was measured. The builder must find that the
recorded sections say the same. If any row differs, stop and report it. Do
not change the relation to fit.

## The judge (`tests/support/heic_udta_shapes.rs`)

For each row, `theirs` is the list of box types mapped from the `[FLIR]` lines
of its record section, in order. `ours` is the list of `UnreadMetadataBox`
box types from `heic::metadata::read_with`, in order. The base file has no
issues and nothing is counted in it; the builder asserts this.

- **U1, names.**
  - `UserData_abc` maps to the bytes `A9 'a' 'b' 'c'`.
  - `Unknown_<name>` maps to the name, with each `x` followed by two hex digits
    decoded to that byte. For example, `x40xyz` is `@xyz`.
  - The result must be exactly 4 bytes. Any other `[FLIR]` name fails U1,
    naming the fixture and the line.
- **U2, relation.**
  - `Agree`: `theirs == ours`, and both equal the row's list.
  - `Difference(D)`: `theirs` equals the row's ExifTool list, `ours` equals
    the row's ours list, and the two differ.
  - Each failure names the fixture and which side moved.
- **U3, nothing decoded.**
  - For every row but the controls, every line of the section is `[FLIR]` or
    `[ExifTool] Warning`.
  - For a control, the section has no `[FLIR]` line and at least one line in
    `[IFD0]`, `[GPS]`, `[Composite]` or `[XMP-*]`. This is what shows the
    command is not blind.
- **U4, warnings.** ExifTool's section has a `Warning` line if and only if
  ours has an issue that is not `UnreadMetadataBox`. For Z, AA and AC, that
  issue is the one the row names.

## Mutation at design

The rule was applied in a scratch worktree at `0ecc8efa`: a `Ctx::TopUdta`
frame and two `dispatch` arms, 11 lines in `src/heic/walk.rs`. The full suite
was then run with `DIAMOND_EXIF_REQUIRE_ORACLE=1`: 62 binaries, 2317 passed,
1 failed, 0 SKIP.

- **The one test that moved:**
  `tests/heic_metadata.rs::zero_dates_empty_moov_and_unread_places_are_not_counted`,
  case `"a top-level udta"` (line 2243). It is a top-level `udta` holding a
  QuickTime `©xyz`, asserted uncounted, and it now counts 1. The build moves
  that case out of the "not counted" list and into AC1's test, as a counted
  case.
- **A comment to reword:** SPEC-069's
  `c2pa_uuid_not_top_level_is_not_located` (near line 2634) says "The outside
  walk enters no top-level `udta`". It now enters one. Its assertion still
  holds, because a `uuid` child is not counted (row Q). Reword the comment to
  say so; the assertion stays as it is.
- **Checked against the table:**
  - The scratch reader, run over all 40 rows built from the table, gave
    exactly the "ours" column, with `Truncated` on AA and AC and `BadBoxSize`
    on Z.
  - ExifTool, run over the same 40 files and mapped by U1, gave exactly the
    "ExifTool" column. It warned on Z, AA and AC only, and printed decoded
    lines only for AM and AN.
  - The scratch `exif-audit --json` gave AC4's results.

## Acceptance Criteria

- [x] **AC1, reader:** for every fixture, `heic::metadata::read_with` gives
  exactly the row's ours list as `UnreadMetadataBox` issues, in order.
  - Each issue's `offset` is the child's input offset, which the test computes
    from how the fixture was built.
  - `unread_boxes()` equals the list's length.
  - No region and no Exif block is located (in K, L and M as well).
  - For Z, AA and AC, the named issue is present, and the walk records every
    top-level box after the `udta`.
- [x] **AC2, oracle:** `tests/heic_udta_oracle.rs` judges all 40 rows with
  U1–U4, both live and from the committed record. The record has exactly one
  section per fixture, and the live run equals the record.
- [x] **AC3, red-proofs:** every check of the judge has its own red test. Each
  edits the committed record (or `ours`) in memory and requires the judge to
  fail, naming the check and the fixture. The tests are listed under Failing
  Tests.
- [x] **AC4, audit:**
  - A's audit has one finding, category `gps`, whose segment is the `©xyz`
    box's index. Its status is `unreadable`, `clean` is false, and
    `failed_blocks` is 1.
  - V gives `camera_model` and `software`, with `failed_blocks` 2.
  - S, P and Q give no finding, `clean: true` and status `ok`.
  - H, K and I each give one `other_segment` finding.
- [x] **AC5, fuzz model:** `heic_box_invariants` computes rule 2 from the
  bytes itself and agrees with the reader on every fixture and every seed. A
  mutant that drops the empty-payload check from the model makes a named test
  fail, and the builder shows that red run.
- [x] **AC6, seeds:** the two seeds exist, byte for byte A and V, in
  `fuzz/seeds/heic_boxes` and as their `heic-` copies in `fuzz/seeds/audit`.
  The inventory and budget records change by additions only.
- [x] **AC7, gates:** `just test` (with `DIAMOND_EXIF_REQUIRE_ORACLE=1`), `just
  lint`, `just fuzz-smoke` and `just validate` all pass.
  `#![forbid(unsafe_code)]` and the five-lint deny set hold. Nothing panics.

## Failing Tests

- **`tests/heic_udta_oracle.rs`**
  - `heic_udta_oracle_live`, `heic_udta_records_replay` and
    `committed_records_match_live`: U1–U4 hold for every row (AC2).
  - `red_u1_an_unmappable_name`: replace A's `UserData_xyz` with
    `Unknown_0x0001`. The judge fails, naming U1 and `heic-udta-xyz`.
  - `red_u2_agree_exiftool_side`: delete A's `[FLIR]` line. The judge fails
    naming U2 and A.
  - `red_u2_agree_ours_side`: append `©mak` to V's ours. The judge fails naming
    U2 and V.
  - `red_u2_difference_closed`: delete AE's `Unknown_abcd` line, so the two
    sides agree. The judge fails naming U2 and AE, because a Difference row
    must still differ.
  - `red_u3_decoded_on_a_counted_row`: add an `[IFD0] Make : X` line to K. The
    judge fails naming U3.
  - `red_u3_blind_control`: delete AM's decoded lines. The judge fails naming
    U3 and AM.
  - `red_u4_warning_dropped`: delete AA's `Warning` line. The judge fails
    naming U4.
  - `red_u4_warning_added`: add a `Warning` line to A. The judge fails naming
    U4.
  - `top_level_udta_children_are_counted_at_their_offsets` (AC1).
  - `top_level_udta_audit_findings` (AC4).
  - `the_heic_box_fuzz_model_agrees_on_every_udta_fixture` (AC5).
- **Existing tests:** each test the mutation run moved is updated to the new
  count, and named in the handback.

## Notes for the Implementer

- Re-record with `just oracle-record`, then `git diff`. Only the new record
  file may appear among the records.
- Run ExifTool; never read its source. Never pass `-m`. Put an alarm on every
  call.
- The probes were built with `/private/tmp/claude-501/s/621862471984/scratchpad/
  udta_probe.py` and `udta_probe2.py`, which may not exist on your machine. The
  table above is the specification. Build the fixtures in Rust.
- The scratch mutation was only for measuring. Write the code fresh.

---

## Changed at ship (2026-12-19)

- Round 2's two non-blocking notes: the D2 list in `walk.rs` now names "a zero
  length" (row AG), as DEC-026 does. HANDOFF-201's body estimate ("about 60"
  minutes) is annotated with the 18 recorded from the task notification.

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Run each prescribed red test with its target check disabled at design.
   P4's edit tripped a second check, so the test I specified could not prove
   its own check. Also run stable clippy in the design's scratch build, not
   only the pinned one; P1 turned CI red while `just lint` passed.

2. **Does any template, constraint, or decision need updating?**
   — Yes, recorded in `guidance/signals.yaml`. The new lesson
   `a-red-test-must-trip-only-its-own-check` is at N=1.
   `builder-gates-must-run-on-the-pinned-toolchain` is now at N=2, in the
   other direction: stable failed where the pinned toolchain passed.
   `state-placement-claims-by-reference-or-check-every-branch` is at N=2, from
   P2's case list. DEC-026 gains the SPEC-070 amendment on merge.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. One small optional item from verify round 1:
   `tests/audit_heic_oracle.rs`'s `LOCATES_MORE` doc names only XMP and ICC,
   while the list also holds the `gps` selector-gap pins. That predates this
   spec, and it can go with the next touch of that file.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — verify
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)*

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — Before: a HEIC with a location (or make, date, XMP packet, TIFF) in a
   top-level `udta` was reported `ok` with no finding. After: each child
   ExifTool prints there is a finding (`©xyz` is `gps`), and the file reads
   `unreadable`. The new judge agrees with ExifTool on all 40 fixtures, child
   for child, with four recorded differences on the safe side or empty.
