---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-069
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
  verify_rounds: [punch-list, punch-list, punch-list, approved]  # every verify outcome, oldest first, appended by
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
  decisions: [DEC-006, DEC-026]    # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-059, SPEC-067, SPEC-068] # [SPEC-NNN]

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
value_link: "Closes the one reads-less HEIC gap the STAGE-021 frame measured: a C2PA store ExifTool reads in a HEIC is now reported, so the audit's read-or-count rule holds for every container before the release gates run."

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
  tokens_estimate: 900000
  sessions:
    - cycle: build
      handoff: HANDOFF-195
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 292040
      estimated_usd: null
      duration_minutes: 47
      recorded_at: 2026-12-18
      notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 292040, duration_ms 2819491 (46.99 min, rounded up to 47)."
    - cycle: verify
      handoff: HANDOFF-196
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 187674
      estimated_usd: null
      duration_minutes: 16
      recorded_at: 2026-12-18
      notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 187674, duration_ms 930962 (15.52 min, rounded up to 16); the verifier's own estimate of about 80 minutes is superseded."
    - cycle: verify
      handoff: HANDOFF-197
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 123489
      estimated_usd: null
      duration_minutes: 13
      recorded_at: 2026-12-18
      notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 123489, duration_ms 765925 (12.77 min, rounded up to 13); the verifier's estimate of 30 minutes is superseded."
    - cycle: verify
      handoff: HANDOFF-198
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 134286
      estimated_usd: null
      duration_minutes: 14
      recorded_at: 2026-12-18
      notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 134286, duration_ms 802677 (13.38 min, rounded up to 14)."
    - cycle: verify
      handoff: HANDOFF-199
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 114527
      estimated_usd: null
      duration_minutes: 17
      recorded_at: 2026-12-18
      notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 114527, duration_ms 985553 (16.43 min, rounded up to 17); an interim notice (101234) is superseded, and so is the verifier's estimate of 30 minutes."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-18
      notes: "Main-loop, not separately metered (design and ship are counted in STAGE-021's orchestration cost at its close)."
  totals:
    tokens_total: 852016
    estimated_usd: 0.00
    session_count: 6
shipped_at: 2026-12-18
---

# SPEC-069: HEIC C2PA manifest box: locate and name it

## Context

STAGE-021's first backlog item. When the stage was framed (2026-12-18), a C2PA
manifest box was added to a HEIC. ExifTool 13.55 read both of its C2PA labels,
but `exif-audit --json` reported the file `ok`, with no findings and `jumbf: 0`.
`src/heic` has no C2PA or JUMBF code. The top-level `uuid` arm of the walk
(`src/heic/walk.rs`, `(Ctx::Top, BoxKind::Uuid)`) recognises only the XMP UUID.
This is a reads-less gap that nothing counts. It breaks the rule SPEC-067 set
for HEIC (DEC-026 amendment of 2026-12-17): metadata ExifTool reads is either
located or counted as unread.

JPEG, PNG and WebP already locate their JUMBF boxes. Each one is named `c2pa` or
`jumbf` by `is_c2pa_store` (SPEC-059, DEC-006 amendment of 2026-12-08) and
judged against ExifTool by `tests/c2pa_oracle.rs`. This spec brings HEIC under
the same rule and the same judge.

## Measured at design (ExifTool 13.55, 2026-12-18)

Each probe is `tests/fixtures/heic/sips-bare.heic` (a real `heic`-brand file
from `sips`) with one box appended, or inserted where noted. ExifTool was run
with `-a -G1 -s -u -JUMBF:JUMDType -Warning`. Every run exited 0.

The box is a `uuid` whose user type is the C2PA BMFF UUID
`D8FEC3D6-1B0E-483C-9297-5828877EC481`. Its payload is:
- 4 bytes of version and flags;
- a NUL-terminated purpose;
- an 8-byte offset;
- then JUMBF.

The "store" is the SPEC-059 store from `c2pa_shapes::store()`.

| # | Shape | ExifTool | Ours today | Ours after |
|---|---|---|---|---|
| A | top-level, purpose `manifest`, offset 0, store | `(c2pa)`, `(c2ma)` | nothing | `c2pa` |
| B | as A, the `json`-type box (`other()`) | `(json)` first | nothing | `jumbf` |
| H | as A, between `ftyp` and `meta` | `(c2pa)` | nothing | `c2pa` |
| I | two A boxes | `(c2pa)` twice | nothing | `c2pa`, `c2pa` |
| J | version/flags `01 00 00 00` | `(c2pa)` | nothing | `c2pa` |
| S | offset 1234 | `(c2pa)` | nothing | `c2pa` |
| Y | the `uuid` with a 64-bit `largesize` | `(c2pa)` | nothing | `c2pa` |
| W | two stores in one box | `(c2pa)` twice | nothing | `c2pa` (one region) |
| X | `other()` then the store, in one box | `(json)` first | nothing | `jumbf` (one region) |
| AF | the store then 2 bytes `FF FF` | `(c2pa)` + warning `Truncated JPEG 2000 box` | nothing | `c2pa` |
| E | no 8-byte offset (purpose, then the store) | `(c2pa)`: it skips 8 bytes of the store and reads the `jumd` | nothing | `jumbf`: **difference** |
| AG | the store's `LBox` set to 0 | `(c2pa)`: LBox 0 runs to the end | nothing | `jumbf`: **difference** (DEC-006 rule 4: LBox 0 is not detected) |
| K | the store cut to 30 bytes | warning `Truncated JPEG 2000 box`, no `JUMDType` | nothing | `jumbf` |
| P | purpose `manifest` with no NUL (the offset's first byte ends it) | warning `Truncated JPEG 2000 box` | nothing | `jumbf` |
| T | 4 zero bytes, then the store | nothing, no warning | nothing | `jumbf`: **we locate more** |
| C | purpose `merkle` | nothing | nothing | nothing |
| L | purpose `update` | nothing | nothing | nothing |
| D | purpose `foo` | nothing | nothing | nothing |
| Z | purpose `Manifest` | nothing | nothing | nothing |
| R | purpose `manifesto` | nothing | nothing | nothing |
| Q | purpose bytes `manifestX` (the offset's first byte ends it) | nothing | nothing | nothing |
| AB | the payload ends right after `manifest` (no NUL) | nothing | nothing | nothing |
| AA | `manifest\0`, then only 4 bytes | nothing | nothing | nothing |
| AC | `manifest\0`, the 8-byte offset, and no JUMBF | nothing | nothing | an empty region, no finding |
| AD | payload of 2 bytes (short version/flags) | nothing | nothing | nothing |
| AI | payload of exactly 4 bytes (version/flags only) | nothing | nothing | nothing |
| N | a `uuid` holding only the C2PA user type | nothing | nothing | nothing |
| M | as A, the zero UUID | nothing | nothing | nothing |
| F | as A, inside a `moov` | nothing | `carrier` (an unread `moov/uuid`, SPEC-067) | `carrier`, unchanged |
| U | as A, the last child of the top-level `meta` | nothing | nothing | nothing |
| G | the bare store as a top-level box | nothing | nothing | nothing |
| AH | a `merkle` box, then an A box | `(c2pa)` | nothing | `c2pa` (the not-located box does not end the walk) |
| AE | the file cut at 200 bytes | warning `Truncated 'meta' data (missing 226 bytes)` | — | — |

AE is not a fixture. It measures ExifTool's HEIC container warning, which the
judge's container-warning list needs (`Truncated '`).

"Ours after" comes from a scratch build of the rule below
(`/private/tmp/claude-501/s/621862471984/scratchpad/mut069`), run with
`exif-audit --json` over every probe. Every row came out as the table says.

The J6/J7 red-proofs were run at design in a Python model of the two checks
(`/private/tmp/claude-501/s/621862471984/scratchpad/judge67.py`), over
ExifTool's live output for A, C, U and T:
- the green rows pass;
- each red edit below fails exactly its own check, and no other.

The whole suite was run against the scratch build, with `cargo test
--no-fail-fast` and the scratch walker, metadata and audit change but no new
tests or models: 62 binaries, 2304 passed, 0 failed. **No existing test
moves.** That includes the `audit_invariants` arm that panics on an unknown
`HeicRegion` variant, and the `heic_boxes` model's region count: no seed or
fixture holds a HEIC C2PA box today. So the new fixtures, seeds and model arms
are the only tests of this rule.

## The rule (DEC-026 amendment, and a DEC-006 amendment rule-2 bullet)

1. **Where.** Only a `uuid` box at the top level of the file, wherever it is
   among the other top-level boxes, whose user type is the C2PA BMFF UUID
   `D8FEC3D6-1B0E-483C-9297-5828877EC481`. This UUID belongs to the walker and
   is a different constant from `C2PA_STORE_UUID`. A `uuid` of that type
   anywhere else, under `moov`, `meta`, `trak` or any other box, is not located
   by this rule. A `moov/uuid` stays counted as SPEC-067 says (measured F).
2. **The payload.** Let `p` be the box payload after the 16-byte user type.
   - Skip 4 bytes of version and flags, which are not checked (measured J). If
     `p` is shorter than 4 bytes, the box is not located (AD, N).
     With exactly 4 bytes there is no NUL, so it is not located (AI).
   - The purpose is the bytes up to the first NUL after them. If there is no
     NUL, the box is not located (AB).
   - If the purpose is not exactly the 8 bytes `manifest`, the box is not
     located (C, L, D, Z, R, Q).
   - Skip the NUL and then 8 offset bytes, whose value is not checked (S). If
     fewer than 8 bytes follow the NUL, the box is not located (AA).
   - The JUMBF is every byte after that, to the end of the payload, and may be
     empty (AC).
3. **Located, not decoded.**
   - Each located box becomes one `HeicRegion::Jumbf { offset, data }`, where
     `offset` is the `uuid` box's input offset and `data` is the JUMBF, borrowed
     from the input.
   - Regions are reported in file order with the other regions and Exif blocks,
     at the `uuid`'s own offset, as DEC-026's SPEC-067 amendment clause 3 says.
   - It is not counted in `unread_boxes()` and adds no issue.
   - No JUMBF box inside it is walked.
4. **Named.** The audit names the region `c2pa` (`RegionKind::C2pa`) when
   `is_c2pa_store(data)` holds, and `jumbf` (`RegionKind::Jumbf`) otherwise.
   Its category is `Jumbf`, or none when `data` is empty (`nonempty`, as for
   every HEIC region). Severity, the presets, the preview and the may-hold
   relation are unchanged: a HEIC is read-only, and `strip` still refuses it.
   The segment is `box_index(heic, offset)`.
5. **Recorded differences** (added to DEC-026's SPEC-067 amendment, clause 4):
   - **E, no offset field.** ExifTool skips 8 bytes of the store and reads its
     `jumd`, so it prints the C2PA type; ours is `jumbf`.
   - **AG, `LBox` 0.** ExifTool reads to the end; ours is `jumbf`, as DEC-006
     rule 4 already says for every container.
   - **T, bytes before the first box.** We locate and name `jumbf` a region
     where ExifTool reads nothing. This is the safe side for an audit.

The located bytes do not depend on anything inside the JUMBF. The `c2pa`/`jumbf`
choice is `is_c2pa_store`'s, unchanged. Every container now names its first box
by the same function.

## Decided at design (2026-12-18)

- **Located, not counted.** The SPEC-067 hybrid rule locates what has a fixed,
  measured layout and counts what does not. The C2PA box has a fixed layout,
  and locating it gives the same `c2pa`/`jumbf` name the other three
  containers give. jysf approves the DEC-026 and DEC-006 amendments by merging,
  as with SPEC-067.
- **Mirror ExifTool's placement.** A C2PA `uuid` that ExifTool does not read,
  either nested or with another purpose, is not located by this rule. A
  top-level one is not counted either. Whether a nested one is counted is
  decided by SPEC-067's outside walk, unchanged (F under `moov` is counted; see
  the verify rounds). The
  `merkle` and `update` purposes hold hashes and update manifests, which carry
  no PII by the C2PA specification. ExifTool prints nothing for them. jysf
  chose "mirror ExifTool" for format behaviour earlier in M1.
- **No new region kind or category.** The JSON field `"region"` gets no new
  values, and the report schema stays at version 2.

## Changed at verify round 1 (2026-12-18)

- P1 (S): this file's "Mirror ExifTool's placement" bullet said a nested C2PA
  `uuid` is "neither located nor counted". The CHANGELOG, the README, the
  `HeicRegion::Jumbf` docs and the `audit` module docs repeated it. A C2PA
  `uuid` directly under `moov` is counted as an unread `moov/uuid`, as rule 1
  and DEC-026's amendment say. All five now say so. No code or test changed.

## Changed at verify round 2 (2026-12-18)

- P2 (S): the round-1 fix said "any other is neither located nor counted".
  That is false for a C2PA `uuid` in a `udta`: SPEC-067 counts every `udta`
  child (`walk.rs`, `(Ctx::Udta, _)`), and ExifTool 13.55 reads no C2PA from
  one. The five texts now name both counted cases (`moov`, `udta`).
- `c2pa_uuid_not_top_level_is_not_located` gains a `moov/udta` case, which
  must be counted with one issue. It also asserts that the `meta`, bare-`jumb`
  and `trak` cases add neither a count nor an issue. The documented claim now
  has a test.

## Changed at verify round 3 (2026-12-18)

- P3 (S): "in a `udta`" was still too broad. The walker never enters a
  top-level `udta`: the outside walk starts only at `moov`, `meco` and `moof`.
  A C2PA `uuid` in a top-level `udta` is neither located nor counted, and
  ExifTool reads no C2PA from it. Three rounds of listing placements in prose
  each missed one. So the five texts no longer list them: they say that a
  nested C2PA `uuid` is not located by this rule, and that SPEC-067's outside
  walk, unchanged, decides whether it is counted.
- `c2pa_uuid_not_top_level_is_not_located` gains a top-level `udta` case,
  which is not located, not counted and adds no issue.

## Goal

`exif-audit` and `heic::metadata::read` locate the JUMBF of a top-level C2PA
`uuid` box in a HEIC, and the audit names it `c2pa` or `jumbf` exactly as it
does for JPEG, PNG and WebP. ExifTool judges this over 32 HEIC fixtures in
`tests/c2pa_oracle.rs`, so no C2PA store ExifTool reads in a HEIC goes
unreported.

## Non-Goals

- Parsing or validating a manifest; walking the JUMBF boxes inside the region.
- C2PA in an `Exif`/`mime` item, in `idat`, or in any nested `uuid`. ExifTool
  reads none of them; they were measured for `moov` and `meta`.
- The `merkle` and `update` purposes, and a BMFF v2 `merkle` box.
- Writing or stripping HEIC (M1 is read-only).
- A JUMBF in an Exif `0xCD41` tag (DEC-006 rule 4, unchanged).
- Changing `is_c2pa_store` or the JPEG/PNG/WebP behaviour.

## Inputs

- `src/heic/walk.rs`: the `(Ctx::Top, BoxKind::Uuid)` arm, `locate_xmp`, and
  `RawBox` (`payload` is already after the user type).
- `src/heic/mod.rs`: `Outside`.
- `src/heic/metadata.rs`: `HeicRegion`, `Pending`, `Pending::position`, the
  `Outside` match, and the region assembly.
- `src/audit/mod.rs`: `audit_heic`, `RegionKind::{Jumbf, C2pa}`, `is_c2pa_store`.
- `tests/support/c2pa_shapes.rs`: `FIXTURES`, `fixture`, `Relation`, `judge`,
  `JUMBF_WARNINGS` and `CONTAINER_WARNINGS`.
- `tests/c2pa_oracle.rs`: the red tests, and
  `c2pa_audit_seeds_are_the_spec_059_fixtures`.
- `fuzz/shared/heic_box_invariants.rs`: the independent outside-walk model
  (`XMP_UUID` at line 153, the top-level arm at line 283, and the region
  comparison at lines 1386–1440).
- `fuzz/shared/audit_invariants.rs`: `derive_heic`. Its region match panics on
  an unknown `HeicRegion` variant (line 1021). Also read `model_is_c2pa`.
- `examples/fuzz_seeds.rs` and `tests/fuzz_layout.rs`: how a `heic_boxes` seed
  is made, and how it is copied into `fuzz/seeds/audit` as `heic-<name>`.
- `tests/inventory_oracle.rs` and `tests/budget_oracle.rs` (`OLD_AUDIT_SEEDS`):
  what pins the audit seed directory. SPEC-068's commit `80b932a0` shows how
  to add to it.
- `decisions/DEC-026-…` (the SPEC-067 amendment) and `decisions/DEC-006-…`
  (the SPEC-059 amendment).

## Outputs

- **Modified, `src/heic/walk.rs`:**
  - a `C2PA_BMFF_UUID` constant;
  - the rule's payload function;
  - the top-level `uuid` arm pushes `Outside::Jumbf`.
- **Modified, `src/heic/mod.rs`:** `Outside::Jumbf { offset, data }`, crate-private.
- **Modified, `src/heic/metadata.rs`:**
  - the public `HeicRegion::Jumbf { offset: usize, data: &'a [u8] }`, with docs
    that state the rule;
  - `meta()` returns `None` for it, and `data()` returns its bytes;
  - it is placed at its own offset in file order.
- **Modified, `src/audit/mod.rs`:**
  - `audit_heic` maps the region;
  - the `RegionKind::Jumbf`/`C2pa` docs and the module docs list the HEIC box.
- **Modified, `tests/support/c2pa_shapes.rs`:**
  - a `heic(..)` builder over `include_bytes!("../fixtures/heic/sips-bare.heic")`;
  - 32 HEIC rows and fixtures (AC2);
  - two new relations, `Unread { control }` and `OursOnly`, with judge checks
    J6 and J7;
  - `Truncated JPEG 2000 box` added to `JUMBF_WARNINGS`, and `Truncated '` to
    `CONTAINER_WARNINGS`;
  - the module and judge docs updated.
- **Modified, `tests/oracle-fixtures/exiftool-c2pa/records.txt`:** re-recorded
  with `just oracle-record`. The 23 existing sections must be byte-identical.
- **Modified, `tests/c2pa_oracle.rs`:** red tests for J6 and J7, and the seed
  test extended.
- **Modified, `tests/heic_metadata.rs`:** reader-level tests (AC1).
- **Modified, `fuzz/shared/heic_box_invariants.rs`:** the C2PA rule typed again,
  independently, in the outside-walk model, and the region comparison.
- **Modified, `fuzz/shared/audit_invariants.rs`:** `derive_heic` maps
  `HeicRegion::Jumbf` with `model_is_c2pa`.
- **Seeds:** three `heic_boxes` seeds, `c2pa-manifest`, `c2pa-other` and
  `c2pa-merkle`, byte for byte the fixtures `heic-c2pa`, `heic-other` and
  `heic-purpose-merkle`. Each becomes an audit seed
  `heic-c2pa-manifest`/`heic-c2pa-other`/`heic-c2pa-merkle` through the
  existing copy. Every record and count that pins either directory is updated,
  by additions only.
- **Docs:**
  - `CHANGELOG.md`, under Unreleased;
  - the README's HEIC bullet;
  - a `## Amendment (2026-12-18, SPEC-069; proposed, accepted on merge)` in
    DEC-026, which is the rule above (clauses 1–5) in its own words;
  - a bullet `**HEIC:** …` under rule 2 of DEC-006's 2026-12-08 amendment,
    pointing at it.
  - Never `decisions/INDEX.md`.
- **No new flags.** No new CLI or library options.

## Acceptance Criteria

- [x] **AC1, reader:** `heic::metadata::read` returns one `HeicRegion::Jumbf`
  per located box. Its `offset` is the `uuid`'s input offset and its `data` is
  the input slice the rule names. Pointer equality holds against an offset the
  test computes from how the fixture was built. No other HEIC result changes:
  the issues, `unread_boxes()`, Exif blocks and other regions are those of the
  base file. Nothing is located for each not-located shape in the table.
- [x] **AC2, oracle:** `tests/c2pa_oracle.rs` judges the 23 existing fixtures
  and 32 HEIC fixtures (every lettered row of the table but AE), with J1–J7, live and from the
  committed record.
  - The HEIC rows' relations are as the table says:
    - `Agree`: A, B, H, I, J, S, Y, W, X, AF, K, P, AH;
    - `Difference`: E, AG;
    - `OursOnly`: T;
    - `Unread { control: "heic-c2pa" }`: C, L, D, Z, R, Q, AB, AA, AC, AD, N,
      M, F, U, G, AI.
  - The 23 existing sections of the record are unchanged, byte for byte.
- [x] **AC3, judge:** J6 (`Unread`) fails unless all three of these hold. J7
  (`OursOnly`) fails unless both of its checks hold.
  - J6: ours names no `c2pa` or `jumbf` region; ExifTool shows no `JUMDType`
    and no JUMBF warning; and the control row's section in the same record has
    class `c2pa`.
  - J7: `ours[0]` is `jumbf`, and ExifTool shows no `JUMDType`.
  - Each check has its own red test, which edits the committed record (or
    `ours`) in memory and requires the judge to fail naming the check.
- [x] **AC4, audit:**
  - A's audit has exactly one finding: category `jumbf`, region `c2pa`, at
    the `uuid`'s segment.
  - The file's health stays `clean: true`, with `failed_blocks` 0 and status
    `ok`.
  - B's one finding is region `jumbf`.
  - AC's audit has no finding.
  - F's audit is unchanged from today (one `carrier`, status `unreadable`).
- [x] **AC5, fuzz models:**
  - `heic_box_invariants` and `audit_invariants` agree with the reader over
    every fixture and every seed (the harness-over-fixtures test in
    `tests/c2pa_oracle.rs`, and the existing seed sweeps).
  - The `heic_boxes` model computes the C2PA rule from the bytes itself and
    never calls the reader for it.
  - A mutant that drops the `manifest` check from the model makes a named
    test fail, and the builder shows that red run.
- [x] **AC6, seeds:** the three seeds exist, byte for byte their fixtures, in
  `fuzz/seeds/heic_boxes`, and as their `heic-` copies in `fuzz/seeds/audit`.
  Their audit region names are pinned (`c2pa`; `jumbf`; none). The inventory
  and budget records change by additions only.
- [x] **AC7, gates:** `just test`, `just lint`, `just fuzz-smoke` and
  `just validate` pass. `#![forbid(unsafe_code)]` and the five-lint deny set
  hold. Nothing panics: the payload function uses only `get`/checked arithmetic.

## Failing Tests

The 32 HEIC fixtures are named `heic-<shape>`. The table's letter maps to the
name:

| Letter | Fixture |
|---|---|
| A | `heic-c2pa` |
| B | `heic-other` |
| H | `heic-before-meta` |
| I | `heic-two-boxes` |
| J | `heic-version-flags` |
| S | `heic-offset-nonzero` |
| Y | `heic-largesize` |
| W | `heic-two-stores` |
| X | `heic-other-then-store` |
| AF | `heic-trailing-bytes` |
| E | `heic-no-offset` |
| AG | `heic-lbox0` |
| K | `heic-truncated` |
| P | `heic-purpose-no-nul` |
| T | `heic-gap-before-jumb` |
| C | `heic-purpose-merkle` |
| L | `heic-purpose-update` |
| D | `heic-purpose-foo` |
| Z | `heic-purpose-case` |
| R | `heic-purpose-longer` |
| Q | `heic-purpose-suffix` |
| AB | `heic-purpose-at-end` |
| AA | `heic-offset-short` |
| AC | `heic-empty-jumbf` |
| AD | `heic-version-flags-short` |
| N | `heic-uuid-only` |
| M | `heic-wrong-uuid` |
| F | `heic-in-moov` |
| U | `heic-in-meta` |
| G | `heic-bare-jumb` |
| AI | `heic-version-flags-only` |
| AH | `heic-merkle-then-manifest` |

AH is the stop rule's valid element after the stop: a box that is not located
does not end the top-level walk.

- **`tests/c2pa_oracle.rs`**
  - `c2pa_oracle_live` and `c2pa_records_replay`, extended by the new rows:
    J1–J7 hold for every row.
  - `red_j6_ours_names_a_region_on_an_unread_row`: change `heic-purpose-merkle`'s
    `ours` to `["jumbf"]`, and the judge fails naming J6.
  - `red_j6_a_jumd_type_on_an_unread_row`: add a `JUMDType` line to that
    section, and the judge fails naming J6.
  - `red_j6_the_control_does_not_read`: delete `heic-c2pa`'s `JUMDType` lines,
    and every `Unread` row fails naming J6's control (and `heic-c2pa` fails J2).
  - `red_j6_a_jumbf_warning_on_an_unread_row`: add
    `Warning : Truncated JPEG 2000 box` to `heic-in-meta`, and the judge fails
    naming J6.
  - `red_j7_exiftool_reads_an_ours_only_row`: add a `(c2pa)` `JUMDType` line to
    `heic-gap-before-jumb`, and the judge fails naming J7.
  - `red_j7_ours_names_nothing`: change `heic-gap-before-jumb`'s `ours` to `[]`,
    and the judge fails naming J7 (and J1).
  - `red_j5_the_heic_container_warning`: add
    `Warning : Truncated 'meta' data (missing 1 bytes)` to `heic-c2pa`, and the
    judge fails naming J5.
  - `c2pa_audit_seeds_are_the_spec_059_fixtures`: extended with the three HEIC
    seeds, read from `fuzz/seeds/heic_boxes` and from their `heic-` copies in
    `fuzz/seeds/audit`.
- **`tests/heic_metadata.rs`**
  - `c2pa_box_is_located_at_its_offset`: A, H and Y. One `Jumbf` region each;
    `offset` and the `data` pointer equal the builder's own arithmetic. Y's
    16-byte header, plus 16 for the user type, is in that arithmetic.
  - `c2pa_boxes_in_file_order_with_xmp`: an XMP `uuid`, a C2PA box, then a
    second C2PA box. Three regions in that order.
  - `c2pa_payload_rule_each_check`: one case for each check of rule 2, listed
    below. Each asserts whether a region is located, and its `data` when one
    is. Every case also asserts that the base file's issues, `unread_boxes()`
    and Exif blocks are unchanged.
    - version/flags short (AD), and exactly 4 bytes (AI: nothing is located,
      because there is no NUL);
    - no NUL (AB);
    - the purpose wrong in five ways (C, L, D, Z, R);
    - Q, where the NUL comes from the offset;
    - a short offset (AA), and exactly 8 offset bytes (AC, empty `data`);
    - a non-zero offset (S), and non-zero version/flags (J);
    - P, where `data` starts one byte into the store.
  - `c2pa_uuid_not_top_level_is_not_located`: F, U and G locate nothing. F
    still counts its `moov/uuid`.
  - `a_not_located_c2pa_box_does_not_stop_the_walk`: AH locates the second box,
    at its own offset.
- **`tests/audit_heic.rs`**
  - `c2pa_box_is_one_jumbf_finding_and_the_file_stays_clean`: AC4's assertions
    for A, B, AC and F.

## Notes for the Implementer

- Re-record with `just oracle-record`. Then `git diff` the record: only the new
  `## heic-…` sections may appear.
- ExifTool is run, never read. Never pass `-m`. Put an alarm on every call.
- `HeicRegion` is `#[non_exhaustive]`, so the new variant is additive. Both fuzz
  models must handle it explicitly: `audit_invariants` panics on an unknown
  variant today.
- The scratch build mentioned above was only for measuring. Write the code
  fresh.

---

## Reflection

1. **What would I do differently next time?**
   - State a placement claim by reference to the code that decides it, or
     check it against every branch of the walk before writing it.
   - The code, tests, record and fuzz models were right at the first verify.
     Each of the three punch lists was the same sentence about where a nested
     C2PA `uuid` is counted:
     - "neither located nor counted" missed `moov`;
     - the fix missed `udta`;
     - the next fix said "in a `udta`" and missed that a top-level `udta` is
       never entered.
   - Each fix covered the case the punch item named and listed again. Deferring
     to SPEC-067's walk and testing each case (round 3's wording) would have
     ended it at round 1.
   - The design itself held. All 33 measured shapes came out as tabulated, the
     scratch build moved no existing test, and the J6/J7 red-proofs run at
     design in a Python model behaved the same in Rust.

2. **Does any template, constraint, or decision need updating?**
   - Recorded in `guidance/signals.yaml` as
     `state-placement-claims-by-reference-or-check-every-branch` (lesson,
     watch, N=1).
   - DEC-026 (2026-12-18 amendment) and DEC-006 (a HEIC bullet under rule 2)
     are amended on this branch, proposed and accepted on merge.
   - The four STAGE-020 design checks were applied:
     - a test for each check of the payload rule;
     - a valid box after one that is not located (AH);
     - the builder measured its five decided rules;
     - the change was mutated at design.
     The builder reported no gap in the spec.

3. **Is there a follow-up spec I should write now before I forget?**
   - Yes. Verify round 3 found a raw location in a top-level `udta/©xyz`.
     ExifTool 13.55 prints it, as `[FLIR] UserData_xyz : +40.0000-074.0000/`,
     but `exif-audit` reports the file `ok` with no finding. The architect
     reproduced it at ship.
   - It is a reads-less GPS gap in SPEC-067's outside walk, which starts only
     at `moov`, `meco` and `moof`. It contradicts HANDOFF-176's note that
     neither tool reads it.
   - It is not written yet. jysf decides whether it joins STAGE-021.

4. **Where was the worst defect caught?** — verify

5. **What can a user do now that they couldn't before?**
   - Before: a HEIC with a C2PA manifest box read as clean, with no finding,
     although ExifTool reads its JUMBF (STAGE-021 frame).
   - After: `exif-audit` reports it as one `jumbf`-category finding, named
     `c2pa` (or `jumbf` when the box is not a C2PA store). This matches JPEG,
     PNG and WebP, and ExifTool judges it over 32 HEIC fixtures.

### Changed at ship

- Two wording notes from verify round 4, not blocking, fixed here:
  - the README's sentence now says "a top-level one is not counted either, and
    whether a nested one is counted is decided by SPEC-067's outside walk";
  - the `audit` module doc lists "a payload too short" among the boxes not
    located.
- No code or test change.
- Cost: build 292,040; verify rounds 1–4 187,674, 123,489, 134,286 and
  114,527. The total is 852,016 tokens against 900,000 estimated (0.95×).
  Design and ship are main-loop, counted at STAGE-021's close.
