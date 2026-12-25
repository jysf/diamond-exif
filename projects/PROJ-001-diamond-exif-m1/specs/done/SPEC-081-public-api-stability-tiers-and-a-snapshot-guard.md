---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-081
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
  decisions: []                    # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: []                # [SPEC-NNN]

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
value_link: "STAGE-021's success criterion: the public API listed, documented as DEC-recorded stability, and guarded by a check that fails on an accidental change."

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
  tokens_estimate: 450000
  sessions:
    - cycle: build
      handoff: HANDOFF-228
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 194818
      estimated_usd: null
      duration_minutes: 51
      recorded_at: 2026-12-24
      notes: "From the final task-notification usage: 194818 subagent tokens, 3004109 ms (50.1 min, rounded up to 51)."
    - cycle: verify
      handoff: HANDOFF-229
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 160447
      estimated_usd: null
      duration_minutes: 16
      recorded_at: 2026-12-24
      notes: "From the final task-notification usage: 160447 subagent tokens, 947125 ms (15.8 min, rounded up to 16)."
    - cycle: verify
      handoff: HANDOFF-230
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 88429
      estimated_usd: null
      duration_minutes: 3
      recorded_at: 2026-12-24
      notes: "From the final task-notification usage: 88429 subagent tokens, 137593 ms (2.3 min, rounded up to 3)."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-24
      notes: "Main-loop, not separately metered (the punch-list fix 57a547ad and the ship are counted in STAGE-021's orchestration cost at its close)."
  totals:
    tokens_total: 443694
    estimated_usd: 0.00
    session_count: 4
shipped_at: 2026-12-24
---

# SPEC-081: Public API stability tiers and a snapshot guard

## Context

STAGE-021's success criteria include this one: "The public API is listed,
named and documented as DEC-recorded stability. A test fails on an
accidental change to it." Today nothing records which public items are
promised, and no test notices a change to any of them.

On 2026-12-23, jysf chose two stability tiers and a committed snapshot as
the guard. DEC-027 (drafted with this spec; jysf accepted it on 2026-12-23)
records the tiers and what "stable" promises while the version
is 0.x. This spec builds what the DEC needs: the snapshot, the check, its red
proofs, a CI job, and the module docs.

## Measured at design (2026-12-23, at `45451248`)

- **Rustdoc JSON works on the installed nightly.**
  - `cargo +nightly rustdoc --lib -- -Z unstable-options --output-format json`
    builds `exif_core.json` (2.7 MB) in about 1 s once cached.
  - The installed `nightly` is `rustc 1.99.0-nightly (be8e82435 2026-07-11)`,
    the same build as `nightly-2026-07-11`. Its JSON is `format_version` 60.
- **The surface, from a walk of the root module's public items** (re-exports
  counted as one `use` line each, and not followed):

  | Kind | Count |
  |---|---|
  | `mod` | 15 |
  | `use` | 82 |
  | `struct` | 41 |
  | `enum` | 26 |
  | `fn` | 10 |
  | `const` | 54 |
  | `type` | 1 |
  | method or associated const | 200 |
  | variant | 255 |
  | field | 60 |
  | **total** | **744** |

  - Many re-exported items live in private submodules, for example
    `write::ExifBlock` from `write::block`, and `audit::Preview` from
    `audit::preview`. Their methods were not counted above. The generator
    must follow every `use` to its item.
  - The library has no features and no `#[doc(hidden)]` items.
- **Crossings from the stable tier into the unstable one.** Scanning every
  type path in the stable modules' items finds two unstable types:
  - `reader::ByteOrder`, named 4 times, in `write`'s
    `BlockOptions::with_byte_order`, `byte_order` and `source_byte_order`;
  - `tiff::IfdKind`, named twice, in `write`'s `ifd` and in
    `audit::categorize`.

  DEC-027 makes both types stable.
- **Use per module** (files that name `exif_core::<module>`):

  | Module | `tests/` | `src/bin` | `fuzz/` |
  |---|---|---|---|
  | `audit` | 39 | 4 | 1 |
  | `tiff` | 22 | 0 | 2 |
  | `policy` | 20 | 0 | 1 |
  | `write` | 16 | 0 | 1 |
  | `heic` | 12 | 0 | 0 |
  | `png` | 10 | 0 | 0 |
  | `jpeg` | 9 | 0 | 1 |
  | `report` | 9 | 5 | 1 |
  | `webp` | 8 | 0 | 0 |
  | `reader` | 6 | 0 | 0 |
  | `error` | 0 | 0 | 0 |

  The `error` row is 0 because its types are used through the root
  re-exports.
- **cargo-semver-checks 0.51** runs in about 1 s against a worktree of
  `v0.2.0-alpha.2`.
  - It skips all 260 checks unless a release type is forced, because the
    version is a pre-release.
  - Forced with `--release-type patch`, it finds one break:
    `enum_no_repr_variant_discriminant_changed`.
  - It is not used here (DEC-027, Alternatives).
- **The repository's shell gates already call `python3`** (`scripts/test.sh`,
  `scripts/cost-audit-red-proof.sh`). `scripts/lint-red-proof.sh` is the
  model for a mutation test of the real crate in a temporary copy.

## The rule

1. **The snapshot: `api/exif-core.txt`.**
   - One line per public item, sorted, generated from rustdoc JSON, with no
     hand edits.
   - Line shape: `<tier> <kind> <path>[: <signature>]`.
     - `<tier>` is `stable` or `unstable`, as DEC-027 assigns.
     - `<kind>` is one of `mod`, `use`, `struct`, `enum`, `variant`, `field`,
       `fn`, `method`, `const`, `assoc-const`, `type` or `impl`.
   - **Items are listed at their canonical public path.** That is the first
     public module path that reaches them, never a private module's path.
     Each root re-export is also a `use` line:
     `stable use exif_core::StripPolicy: exif_core::policy::StripPolicy`.
   - **Every member is listed:**
     - fields (with their type);
     - variants (with their fields);
     - inherent methods and associated consts (with signatures);
     - trait impls that are neither synthetic nor blanket, as
       `impl <Trait> for <Type>`;
     - the types of constants. A constant's value is not listed.
   - **Signatures are rendered from the JSON types.**
     - Handle primitives, paths with generic arguments, references (lifetime
       and `mut`), slices, arrays, tuples, generics, `impl Trait`,
       `dyn Trait`, raw pointers, qualified paths and function pointers.
     - Render generics and where-clauses on functions.
     - Render a crate type by its canonical public path, and any other type
       by the full path in the JSON's `paths` table (for example
       `core::option::Option`).
     - A type form the renderer does not handle is an error naming the
       item. It must never be written as a placeholder.
2. **The generator: `scripts/api-snapshot.sh`.** It is bash with inline
   `python3 -I`, as the existing gates use, and adds no dependency.
   - It builds the JSON with `cargo +nightly-2026-07-11 rustdoc --lib
     --locked`, into its own target directory.
   - It fails unless `format_version` is 60, naming both numbers.
   - With no argument, it writes `api/exif-core.txt`.
   - With `--check`, it writes to a temporary file and diffs. On any
     difference it fails, printing the diff and the command that updates
     the snapshot.
   - **The tier check:** it fails when a stable line's signature names a
     crate type that is unstable, naming the item and the type.
3. **Tiers in the source.**
   - **Each unstable module's doc gets one paragraph.** It says the module
     is public but unstable until M2 (DEC-027), and that it may change in
     any 0.x release. The modules are `heic`, `jpeg`, `png`, `tiff`,
     `webp` and `reader`.
   - **`reader::ByteOrder` and `tiff::IfdKind` are marked stable in their
     docs** (DEC-027).
   - **The crate doc in `src/lib.rs` gets a `# Stability` section.** It
     names the stable tier, points to DEC-027 and to `api/exif-core.txt`,
     and keeps the existing "pin one exactly" sentence.
4. **The red proof: `scripts/api-check-red-proof.sh`.** Modelled on
   `lint-red-proof.sh`, it copies the crate to a temporary directory.
   - **Control:** `--check` passes on the unmutated copy.
   - **Each mutation, applied alone, must fail `--check`** with a message
     naming the item:
     1. a new `pub fn` in `policy` (stable);
     2. a new `pub fn` in `heic` (unstable);
     3. `StripSpec::len` removed;
     4. a changed parameter type in a stable function;
     5. a new variant in a stable enum;
     6. a public field's type changed in an unstable struct;
     7. a new stable `pub fn` taking an unstable type, such as
        `&tiff::Ifd`. This must fail by the tier check, with the snapshot
        regenerated in the copy, so only the tier check can catch it;
     8. a removed trait impl (a `derive(Clone)` removed from a stable type);
     9. a `format_version` other than 60. The script may take an override
        variable that only the red proof sets.
   - It prints one line per case and fails if any case passes.
5. **`app.just` recipes:** `api-snapshot`, `api-check` and
   `api-check-red-proof`.
6. **CI: a job `api`** in `.github/workflows/ci.yml`.
   - It runs on `ubuntu-latest`, installs `nightly-2026-07-11`, and runs
     `scripts/api-snapshot.sh --check` and then the red proof.
   - Its comment says the nightly is pinned for the rustdoc JSON format, and
     that bumping the pin means re-measuring `format_version`.

## Decided at design (2026-12-23)

- **Two tiers, by module** (jysf). The stable tier is the root re-exports
  plus `audit`, `error`, `policy`, `report` and `write`, and the two
  crossing types.
- **A snapshot of both tiers** (jysf). An unstable change still shows as a
  diff, so nothing changes by accident.
- **No renames and no visibility changes in this spec.**
  - The names of the stable tier are kept as they are.
  - The snapshot and DEC-027 are where a later rename would be reviewed.
- **The guard runs in CI, not in `cargo test`.** It needs a pinned nightly,
  and the test suite runs on stable and on 1.90.

## Goal

The whole public API is listed in a committed file, with its tier. CI fails
on any change to it that does not update that file, and on a stable
signature that names an unstable type. Each failure is shown red.

## Non-Goals

- Renaming, hiding or moving any item.
- cargo-semver-checks.
- Changing DEC-027 (jysf accepted it on 2026-12-23).
- CI for macOS or Windows (the next STAGE-021 spec).
- The CLI's own surface (`src/bin`).

## Inputs

- DEC-027.
- `src/lib.rs` and the module roots: `src/{heic,jpeg,png,tiff,webp}/mod.rs`
  and `src/reader.rs`.
- `scripts/lint-red-proof.sh`, the model for the red proof.
- `app.just`, and the `fuzz` job in `.github/workflows/ci.yml` (`:183`), for
  how a nightly is installed.

## Outputs

- `api/exif-core.txt`.
- `scripts/api-snapshot.sh` and `scripts/api-check-red-proof.sh`.
- Three `app.just` recipes.
- The `api` CI job.
- The module docs and the crate doc's `# Stability` section.
- `CHANGELOG.md`: Unreleased, under `### API`. Name the tiers and the
  guard.
- `guidance/toolchain-brief.md`: one line on the pinned nightly and the API
  check.

## Acceptance Criteria

- [x] **AC1, the snapshot:**
  - `api/exif-core.txt` exists, is sorted, and is exactly what
    `scripts/api-snapshot.sh` writes.
  - Report its line count per tier and per kind.
  - Report that it lists the methods of re-exported items, for example
    `write::ExifBlock`'s.
  - Report that `reader::ByteOrder` and `tiff::IfdKind` lines are
    `stable`.
- [x] **AC2, the check:** `scripts/api-snapshot.sh --check` passes on HEAD.
  It fails with a diff after any hand edit to the snapshot (shown once).
- [x] **AC3, the red proof:** `scripts/api-check-red-proof.sh` passes. Its
  control passes, and each of the nine mutations fails with a message naming
  the item. Report the nine lines. (A tenth case was added at verify; see
  "Changed at build / verify".)
- [x] **AC4, docs and CI:**
  - the six unstable module docs, the two types' docs and the crate doc's
    `# Stability` section are written;
  - the `api` job is in `ci.yml`;
  - `cargo doc --no-deps` builds with no new warnings.
- [x] **AC5, gates:**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` passes **on
    the commit handed back**, with 0 failed and 0 SKIP. Rerun it after your
    last code change;
  - `just lint` and `cargo +stable clippy --all-targets -- -D warnings`
    pass;
  - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` pass.

## Failing Tests

The red proof is the failing test. Commit it first, with the snapshot absent
or empty, so the control fails. Then build the generator until the control
passes and every mutation fails.

## Notes for the Implementer

- **Stop and report** if:
  - a type form appears that the renderer cannot handle and the spec does
    not list;
  - a stable signature names an unstable type other than the two listed;
  - `format_version` is not 60.
- Never hand-edit `api/exif-core.txt`.
- The library code does not change, only docs. If a doc change moves a
  snapshot line, regenerate the snapshot.
- Leave `fuzz/Cargo.lock` unmodified, and never commit `decisions/INDEX.md`.

---

## Changed at build / verify

- **Build (HANDOFF-228), deviations kept:**
  - Root re-export lines are written `use <path>: <target>`, matching the
    line shape, not `=`. The rule's example is corrected to match.
  - Struct and enum lines carry `#[non_exhaustive]`, `(private fields)` and
    `(private variants)` flags, and variants their discriminants, because
    removing any of them is a breaking change.
  - `StructuralPartialEq` impls are skipped as a derive artefact.
  - A stable `use` that targets an unstable item counts as a tier violation
    (no current line hits it).
  - Write mode writes the snapshot and then fails on a violation (exit 3).
  - Mutations 4, 5 and 6 were chosen so the copy compiles; case 6 changes a
    field's type through a type alias.
- **Verify round 1 (HANDOFF-229), punch list of one:** the tier check
  ignored the types named by a struct's or enum's own generic bounds and
  where-clause (`emit` got `[]` as refs). A planted
  `pub struct VStruct<T: Into<crate::tiff::Ifd>>` in `policy` passed
  `--check`. Nothing in the crate hit it.
- **Fix (57a547ad):** both lines now pass a copy of the refs taken right
  after the generics are rendered. Red-proof case 10 plants a stable struct
  bounded by `tiff::Ifd` and regenerates the copy's snapshot, so only the
  tier check can catch it. It passed `--check` on the unfixed generator
  (red shown) and fails with the fix; 10 of 10 cases fail, naming their
  items. The snapshot is unchanged.
- **Verify round 2 (HANDOFF-230): approved.** Both planted faults (generic
  struct and where-clause enum) fail the tier check; bounds on stable or std
  types give no violation.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Enumerate, at design, every place the renderer collects type
   references, and require the tier check to read each. The spec listed the
   type forms to render but not the item positions that name types, so the
   build covered signatures and fields and missed a type's own generics.

2. **Does any template, constraint, or decision need updating?**
   — Yes, recorded as a new lesson `a-guard-reads-every-position-it-renders`
   (N=1) in `guidance/signals.yaml`. No template or DEC change.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. The rest of STAGE-021 is unchanged: CI per §11, README /
   USAGE / examples, the 24 h fuzz gate. The generator has no `trait` or
   `union` branch; adding either fails loudly ("item kind ... is not
   handled", `scripts/api-snapshot.sh:645`), so whoever adds one writes its
   tier check then.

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
   — Before: nothing recorded which public items were promised, and an
   accidental API change could ship unnoticed. After: 1,481 public items are
   listed with their tier in `api/exif-core.txt`, and CI fails on any change
   that does not update it, or on a stable signature naming an unstable type
   (10 of 10 planted changes caught).
