---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-067
  type: story                      # epic | story | task | bug | chore
  cycle: design                    # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: L                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: null          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: null             # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: []                # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-020
repo:
  id: diamond-exif

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: []                    # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: []                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-062]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-020's <capability>". Optional; null is acceptable.
value_link: null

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
  tokens_estimate: null
  sessions: []
  totals:
    tokens_total: 0
    estimated_usd: 0
    session_count: 0
---

# SPEC-067: HEIC metadata outside items: locate the XMP and GPS ExifTool reads from a top-level XMP `uuid` box and from `moov` (`udta/XMP_`, `trak/udta/XMP_`, QuickTime `©xyz`)

## Context

STAGE-020 (PROJ-001). Found at the SPEC-062 verify (HANDOFF-174, 2026-12-17), from measurements with ExifTool 13.55:
- ExifTool reads XMP from a top-level `uuid` box carrying the XMP UUID `BE7ACFCB-97A9-42E8-9C71-999491E3AFAC`. It does so with the box before `meta`, after it, or with no `meta` at all.
- ExifTool also reads XMP from `moov/udta/XMP_`.
- In both places that XMP can carry CreatorTool and GPS (`XMP-exif:GPSLatitude`/`GPSLongitude`), and ExifTool gives no warning.

The HEIC walker does not enter `uuid` or `moov` (DEC-025), so `heic::metadata::read_with` locates nothing there and `unread_items()` stays 0. An audit would call such a file clean.

Measured to agree, because neither tool reads them: `moov/uuid`, `moov/udta/meta/XMP_`, a top-level `udta/XMP_`, and a `meta`/`xml ` box.

jysf chose on 2026-12-17 to locate both shapes in this spec, which must ship before SPEC-063 wires HEIC into the audit. SPEC-062 pins the two shapes as a named exception, and this spec removes the pin. Scratch builders that reproduce the shapes are at `/private/tmp/claude-501/spec062-verify/vb2.py` and `vb3.py`.

## Widened at the SPEC-062 verify round 2 (2026-12-17)

HANDOFF-176 found two more places ExifTool reads, and jysf chose to widen this spec to cover them:
- **GPS** from Apple's QuickTime location atom `©xyz`, at `moov/udta/©xyz` and `moov/udta/meta/ilst/©xyz`. ExifTool fills `Composite:GPSLatitude` and `GPSLongitude` from them.
- **XMP** from `moov/trak/udta/XMP_`.

Verifier builders: `/private/tmp/claude-501/spec062-verify2/tools/vb9.py` and `vb10.py`.

This spec's design must survey every place under `moov`, and every `uuid`, from which ExifTool 13.55 reads XMP or GPS in a HEIC. It must also check other QuickTime user data that matters for privacy, such as `©mak`, `©mod` and `©day`. It should then decide what to locate and what to count.

**Note for the design:** a packet that holds only GPS reads as `XMP-exif:GPSLatitude` but leaves `Composite:GPSLatitude` empty. Test GPS-only packets directly, rather than relying on CreatorTool presence.

## Widened again at the SPEC-062 verify round 3 (2026-12-17)

HANDOFF-178 found seven more families of places outside items that ExifTool reads in a file it calls HEIC, while we count nothing:

| Family | Where | What ExifTool fills |
|---|---|---|
| a. TIFF under `moov` | Canon's `moov/uuid` `85C0B687-820F-11E0-8111-F4CE462B6A48` holding `CMT1`; `moov/udta/RMKN`; `SIGM`; `MVTG` (with an 8-byte header); `moov/trak/udta/RMKN` | all 20 Exif selectors. Beside a real Exif item, ExifTool takes the outside value for 16 selectors and keeps the item's for the four first-block-wins ones (measured at the SPEC-062 verify round 4). |
| b. Apple `mdta` key `location.ISO6709` | plain `moov/meta`, `moov/udta/meta`, `moov/trak/meta`, `moov/meco/meta`, `meco/meta`, `moof/meta`, and the HEIC's own top-level `meta` (`keys` + `ilst`) | GPS |
| c. ItemList `©xyz` | plain `moov/meta`, `moov/trak/meta`, the HEIC's own `meta` | GPS |
| d. `moov/udta/@xyz` | | only the raw string as `Composite:GPSLatitude`, no longitude (as built with a length and language header; whether a well-formed atom gives the pair is for this design) |
| e. 3GPP `moov/udta/loci` | | GPS |
| f. `moov/trak/uuid` with the SphericalVideoXML UUID | | XMP |

jysf chose (2026-12-17) that this spec covers every place under `moov`, `meco`, `moof` and `uuid`, and inside the HEIC's own `meta`, where ExifTool reads metadata in a HEIC. Canon's CMT boxes are included; the earlier Non-Goal is dropped. SPEC-062 pins one representative per family.

HANDOFF-178's "Survey for SPEC-067" lists the further privacy-relevant fields this design must decide on: QuickTime Make, Model, dates, serial numbers, and OriginalFileName/Path. Its builders are under `/private/tmp/claude-501/spec062-verify3/tools/`. The design should consider a conservative rule as well as locating each place: count a box ExifTool may read as metadata present but unread.

## Goal

The HEIC reader locates, as regions or counted unread metadata, every place outside items where ExifTool 13.55 reads Exif, XMP or GPS (and, by the design's decision, other privacy-relevant fields):
- a top-level XMP `uuid` box;
- `moov/udta/XMP_`;
- `moov/trak/udta/XMP_`;
- the `©xyz` atoms;
- whatever else the design's survey finds.

It comes with a DEC-025/026 amendment. SPEC-062's pinned exceptions are removed, and those shapes agree in its parity records.

## Non-Goals

- Timed metadata read only with ExifTool's `-ee` (`moov/gps `, `udat`, `GPS `, `camm`/`gpmd` streams). It is recorded in the design survey, and the design decides whether to count it.
- Decoding XMP.
- The audit wiring itself (SPEC-063).

## Inputs

What the implementer will read or consume.

- **Files to read:** `path/to/file.ext` — why
- **External APIs:** <name, docs link, auth requirements>
- **Related code paths:** `src/some/module/`

## Outputs

What the implementer will produce.

- **Files created:** `path/to/new.ext` — purpose
- **Files modified:** `path/to/existing.ext` — what changes
- **New endpoints / functions / components:** <names and signatures>
- **New flags / options:** each flag's accepted values **and its default** — an
  unstated default makes the implementer guess.
- **Database changes:** <migrations, if any>

## Acceptance Criteria

Testable outcomes. Each must map to at least one test. Cover happy
path, error cases, edge cases.

- [ ] Criterion 1 (testable)
- [ ] Criterion 2 (testable)
- [ ] Criterion 3 (testable)

## Failing Tests

Written during the **design** cycle, BEFORE handoff. The implementer's
job in **build** is to make these pass.

- **`path/to/test.file`**
  - `"test description 1"` — asserts: ...
  - `"test description 2"` — asserts: ...

## Non-Goals

Explicit scope limits. If the implementer thinks any of these need to
happen, they should create a new spec (in this stage's backlog), not
expand this one.

- ...

## Notes for the Implementer

Gotchas, style preferences, reuse opportunities. Keep short — the full
context graph lives in the handoff file.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — <answer>

2. **Does any template, constraint, or decision need updating?**
   — <answer — if yes but not done this session, record it in
   `/guidance/signals.yaml`: `type: lesson` (with its N-count) for a recurring
   coding pattern, `type: process-debt` for tooling/process friction. A close
   then forces the decision. See `docs/signals.md`.>

3. **Is there a follow-up spec I should write now before I forget?**
   — <answer>

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — <one word>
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
   — <answer | none>
