---
insight:
  id: DEC-001
  type: decision
  confidence: 0.80
  audience:
    - developer
    - agent

agent:
  id: claude-sonnet-5-5
  session_id: null

project:
  id: PROJ-001
repo:
  id: diamond-exif

created_at: 2026-11-04
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - "src/tiff/**"
  - "src/error.rs"
  - "tests/**"

tags:
  - parser
  - error-handling
  - policy
---

# DEC-001: Tolerant walk — per-IFD issues, not whole-parse failure

## Decision

A TIFF/EXIF parse fails (`Err`) only when the header or IFD0 cannot be read; any other IFD that is structurally bad is omitted from the result and reported as a `ParseIssue` on the returned container, so "IFD0 fine, GPS IFD corrupt" is expressible.

## Context

irradiance's `ifd.rs` makes any bad IFD fatal to the whole container (its DEC-012; porting brief §0 risk 1, design §16.1). That is right for a RAW developer, which needs every IFD intact. An upload sanitiser and an audit scanner need the opposite: one corrupt GPS or Interop IFD must not hide a readable Make/Model/DateTime, and the corruption itself is a finding worth reporting. `Result<Container, Error>` cannot express a partial success.

This decision flips about 25% of the portable tests (brief §1.3 rows `2544-2700`, `3035`, `3128`). It is made before any test is ported so the port does not churn twice; the port itself is still sequenced strict first (SPEC-002), policy second (SPEC-003), so the diff stays legible.

## Alternatives Considered

- **Option A: keep strict (fatal on any bad IFD).**
  - What it is: port `ifd.rs` unchanged.
  - Why rejected: cannot meet the sanitiser/audit use case; a single bad sub-IFD discards all metadata.

- **Option B: return a partial container and swallow errors silently.**
  - What it is: skip bad IFDs with no record.
  - Why rejected: hides corruption from the audit CLI and makes tests unable to assert what was dropped.

- **Option C (chosen): partial container plus `Vec<ParseIssue>`.**
  - What it is: `Container::parse(&[u8]) -> Result<Container, Error>`; the `Ok` container exposes `issues() -> &[ParseIssue]`. A `ParseIssue` carries the location (which IFD, via which pointer tag, at which offset) and the existing typed `Error` describing the failure.
  - Why selected: parse signature stays close to the port; the error taxonomy is reused; the issue list is data the audit CLI can report and the fuzz target can check.

## Policy detail

- **Fatal (`Err`):** not a TIFF (byte-order mark or version wrong), IFD0 offset zero or out of range, IFD0 structurally unreadable (entry table or header past end of input).
- **Collected (`ParseIssue`, walk continues):** a non-IFD0 IFD (IFD1, ExifIFD, GPS, Interop, SubIFDs) that is out of range, truncated, cyclic or too deep; a pointer tag whose value is malformed. The bad IFD is omitted entirely (IFD-level atomicity), never partially included.
- **Resource guards (`MAX_IFDS`, `MAX_IFD_DEPTH`, `MAX_TAG_VALUES`):** hitting a guard in a non-IFD0 branch records an issue and stops walking that branch; already-parsed IFDs are kept.
- **Entry-value interpretation** (wrong type or count when a caller reads a value) stays an `Err` from the accessor, scoped to that field, exactly as in irradiance's mechanism ("structure is fatal to its IFD, interpretation costs the field").
- **Fuzz invariants:** `parse` never panics; every IFD present in an `Ok` container lies fully within the input; a clean container has an empty issue list.

## Clarifications from the SPEC-003 design

Refinements that follow from the decision, recorded so the code and this file agree:

- **One global attempt budget.** `MAX_IFDS` bounds IFD *visits attempted* (every non-zero pointer followed, including cyclic and unreadable ones), not just IFDs recorded. Exceeding it records one `TooManyIfds` issue and **halts the whole walk**, not only the branch: the budget is global, so every other branch would fail identically, and halting is what bounds both time and the number of issues (at most `2 * MAX_IFDS + 1`). The depth guard stays per-branch.
- **A malformed pointer tag costs its branch, not its IFD.** If the offsets of a `SubIFDs` entry cannot be read, an issue is recorded and the holding IFD is kept (IFD0 included); only its sub-branch is skipped.
- **IFD0 is atomic too.** An IFD0 whose entry table or trailing next-word is past the end of input is fatal; there is no partial IFD0.
- **Issue shape.** `ParseIssue` = typed `Error` + `Link` (`Next` or `Tag(u16)`) + index of the IFD holding the pointer + target offset (`None` when the pointer value was unreadable). `Error` gains `Clone, PartialEq, Eq`.
- **Strict wrapper.** `Container::parse_strict` ships in SPEC-003 (it is a few lines) and doubles as the differential oracle for the fuzz target and for the tests that flip.

## Clarifications from the SPEC-017 design

- **A second global budget: retained entries.** Besides `MAX_IFDS` (visits), the walk has a total-entry budget: the entries of all recorded IFDs, IFD0 included, may not exceed `data.len() / 12` (every entry occupies its own 12-byte slot in a file whose IFD tables do not overlap, so a real file never reaches it; only overlapping tables can). An IFD whose declared entry count would cross it is **omitted atomically** (decided from the declared count, before any entry is decoded), one `TooManyEntries { limit }` issue is recorded, and, like `TooManyIfds`, the **whole walk halts** (a global budget fails every other branch the same way; halting bounds time as well as memory). Memory is thereby linear in the input, not in `MAX_IFDS x 65,535`. Measured motivation: a 789,516-byte TIFF naming 511 overlapping IFDs parsed cleanly to 33,488,386 entries (about 804 MB, ~1,018x the input) before this rule; ExifTool 13.55 on the same shape returns in 0.04 s at 22 MB because it ignores all but the first 10 SubIFD directories (`Warning: Ignoring N SubIFD directories`), a different policy that this library does not copy (its SubIFD cap stays `MAX_IFDS`).

## Amendment (2026-12-18, SPEC-066; proposed, accepted on merge): an IFD whose next-IFD word is missing at the data end

jysf chose "Read and flag" on 2026-12-18. SPEC-066's "Measured at design" has the detail.

1. **The rule.** An IFD whose entry table lies whole in the input and is followed by exactly **0 or 2** bytes before the end of the input is **read**: every entry is kept, `next()` is 0 (the chain ends there; the 2 bytes are never read as a pointer), and the walk records one `ParseIssue` with the new `Error::NextIfdPointerMissing { at, len }` (`at`: where the word should start; `len`: 0 or 2), `Link::Next`, `from_ifd` = that IFD's index, `offset: None`. This replaces the SPEC-003 clarification "an IFD0 whose ... trailing next-word is past the end of input is fatal" for these two remainders, for IFD0 and every other IFD alike.
2. **Not a halt.** The issue does not stop the walk: the IFD's pointer tags are still followed. The container is not clean, so `parse_strict` fails, the audit reports `issues`, and the writer refuses the block as unclean.
3. **1 or 3 trailing bytes are unchanged**: `Truncated`, decided before any entry is decoded; IFD0 fatal, any other IFD omitted whole.
4. **Ranges.** For such an IFD, `Ifd::table_range()` is the bytes actually in the input (the count word, the entries and the 0 or 2 bytes), so "every IFD present in an `Ok` container lies fully within the input" still holds; `Ifd::next_at()` is `None`.
5. **Why.** ExifTool 13.55 reads exactly these two remainders, silently, in TIFF, JPEG, PNG, WebP and HEIC, and rejects 1 or 3 (`Illegal IFD0 directory size`); the rule depends only on the trailing byte count. Reading them closes a reads-less divergence (`heic-tiff-ifd-without-next-pointer`); flagging them keeps DEC-001's "corruption is a finding" and leaves the writer fail-closed with no change.

## Consequences

- **Positive:** partial results survive corruption; the audit CLI gets corruption as findings; the policy is testable (a corrupt GPS IFD leaves IFD0 readable).
- **Negative:** callers who ignore `issues()` may treat a damaged file as healthy. Mitigation: the container exposes `is_clean()`, and a strict wrapper (any issue becomes `Err`) is added in SPEC-003 if it stays a few lines.
- **Neutral:** `ParseIssue` joins the public API surface and must stay `#[non_exhaustive]`.

## Validation

Revisit if the audit CLI or the writer needs finer granularity (per-entry salvage inside a damaged IFD), or if fuzzing shows a branch where "omit and continue" yields an inconsistent container.

## References

- Related specs: SPEC-002, SPEC-003, SPEC-004
- External: docs/porting-brief-diamond-exif.md §0, §1.3; docs/exif-core-design.md §16.1; irradiance `src/ifd.rs:976-978` (DEC-012 there)
