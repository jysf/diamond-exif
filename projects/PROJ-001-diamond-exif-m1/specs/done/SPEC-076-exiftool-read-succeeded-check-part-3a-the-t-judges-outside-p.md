---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-076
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
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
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
  related_specs: [SPEC-071, SPEC-073]                # [SPEC-NNN]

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
value_link: "Infrastructure enabling STAGE-021's release gates: the audit, budget and mutation -T judges cannot pass on a file ExifTool did not read."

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
  tokens_estimate: 500000
  sessions:
    - cycle: build
      handoff: HANDOFF-216
      agent: claude-sonnet-5-5
      interface: other
      basis: agent-result
      tokens_total: 215597
      estimated_usd: null
      duration_minutes: 32
      recorded_at: 2026-12-20
      notes: "From the final task-notification usage: 215,597 subagent tokens, 1,905,553 ms (31.8 min, rounded up to 32). One agent over three legs (two stops for architect decisions on seed reading); the usage was cumulative (180,193 then 187,464 then 215,597), so the last is the total."
    - cycle: verify
      handoff: HANDOFF-217
      agent: claude-opus-5-5
      interface: other
      basis: agent-result
      tokens_total: 177085
      estimated_usd: null
      duration_minutes: 20
      recorded_at: 2026-12-20
      notes: "From the final task-notification usage: 177,085 subagent tokens, 1,196,045 ms (19.9 min, rounded up to 20); the agent estimated about 45 before the orchestrator recorded it."
    - cycle: ship
      handoff: null
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-20
      notes: "Main-loop, not separately metered (design, the two build-time decisions and ship are counted in STAGE-021's orchestration cost at its close). PR #123 merged before this ship commit, which lands on the next branch."
  totals:
    tokens_total: 392682
    estimated_usd: 0.00
    session_count: 3
shipped_at: 2026-12-20
---

# SPEC-076: ExifTool read-succeeded check, part 3a: the -T judges outside part 1

## Context

This is part 3a of STAGE-021's ExifTool read-succeeded work. SPEC-071 (part
1) checked the five `-T` parity judges, SPEC-072 to SPEC-075 (parts 2a–2d)
the strip, I3, exif-block and inventory judges. On 2026-12-20 jysf split part
3 into 3a–3e, after a survey (subagent, 271,816 tokens) of its 15 files.

3a is the `-T` judges that part 1 left out, and `writer_mutants`:
- `tests/audit_heic_oracle.rs` and `tests/audit_png_webp_oracle.rs` (the
  presence judges);
- `tests/budget_oracle.rs`;
- `tests/mutation_oracle.rs` (its TIFF and JPEG `-T` sites; its inventory
  loads were checked in SPEC-075);
- `tests/png_mutation_oracle.rs`, `tests/webp_mutation_oracle.rs`,
  `tests/heic_mutation_oracle.rs`;
- `tests/support/writer_mutants.rs`, used by the PNG and WebP mutation
  oracles.

**The records already carry evidence.** Every `-T` record in
`tests/oracle-fixtures/exiftool/` has `# filetype:` and `# error:` (SPEC-071),
and `read_fails_is_exactly_the_failed_readings` (`tests/heic_oracle.rs:2258`)
requires each one to be read-succeeded or exactly its `oracle::READ_FAILS`
row. The I3 records (`exiftool-strip-{png,webp}/`) carry evidence too
(SPEC-073). So 3a needs **no re-record**. The gap is that these judges' own
loaders never call the check, and their live `-T` runs fetch no evidence at
all.

**Where an unread file passes today** (checked by the architect against the
code):
- the presence judges count "ExifTool prints nothing" as agreement when ours
  is empty too, and several `LOCATES_MORE` pins are absence claims;
- the mutation controls require `diff(ours, theirs).is_empty()`, and
  `assert_reads_nothing` compares two possibly empty sides;
- `png_mutation_oracle.rs:647` and `webp_mutation_oracle.rs:739` and `:744`
  assert `live.iter().all(Option::is_none)` on truncated cuts: an unread
  file passes;
- `writer_mutants.rs:130` discards the `Evidence` that `read_bytes` returns,
  and W3/W4 need "kept tag missing", which an unread output gives for every
  kept tag.

## Measured at design (ExifTool 13.55, 2026-12-20)

- **The mutated-bytes live runs.** A scratch copy printed
  `tools::exiftool_evidence` beside each run that has no record. All eight
  read as their family's type with no error:
  - `mutated-gps-pointer` (`mutation_oracle.rs:621`): `tif`, `-`;
  - `mutated-jpeg-gps-pointer` (`:1406`): `jpg`, `-`;
  - `mutated-png-gps-pointer`, `truncated-png-after-exif`,
    `truncated-png-inside-exif` (`png_mutation_oracle.rs` `live_run`):
    `png`, `-`;
  - `mutated-webp-gps-pointer`, `truncated-webp-before-exif`,
    `truncated-webp-inside-exif` (`webp_mutation_oracle.rs` `live_run`):
    `webp`, `-`.

  So the truncated cuts are read, and their "prints nothing" asserts are
  true claims once checked. No new exemption row is needed.
- **The records** these judges load are already in the global check, so
  every one is read-succeeded or a `READ_FAILS` row (for example
  `heic-seed-brand-avif`, the `png-seed-*` and `webp-seed-*` rows and the
  `webp-header-*` fixtures).

## The rule

1. **Every record load is checked.** Each loader parses the record, then
   calls `read_check::check_read(name, &rec, oracle::family_of_record(name))`
   before returning anything. Make each loader a thin wrapper over a
   function that takes the record **text**, so a red test can edit it in
   memory (`tools::set_header_line`). The loaders:
   - `audit_heic_oracle.rs`: `read_record` (`:50`);
   - `audit_png_webp_oracle.rs`: `read_record` (`:50`);
   - `budget_oracle.rs`: the two `hostile::RECORD` loads (`:62`, `:108`);
   - `mutation_oracle.rs`: `theirs` (`:79`), `jpeg_theirs` (`:785`),
     `jpeg_theirs_record` (`:811`);
   - `png_mutation_oracle.rs` `theirs` (`:94`), `webp_mutation_oracle.rs`
     `theirs` (`:97`) and `heic_mutation_oracle.rs` `theirs` (`:89`). Their
     pin records (`oracle::png_pin_record`, `heic_pin_record`) load through
     the same `theirs`.

   A record with `# outcome:` (not run) has nothing to check, as
   `check_read` already does.
2. **Every live `-T` run is checked.**
   - **With a record** (the audit `live_presence` in both presence judges,
     and `budget_oracle`'s live run): `read_check::check_live_read`, which
     also requires the live evidence to equal the record's.
   - **With no record** (the mutated bytes: `mutation_oracle.rs:621` and
     `:1406`, and the `live_run` helpers of `png_mutation_oracle` and
     `webp_mutation_oracle`): a new
     `read_check::check_direct_live_read(label, path, family)` that runs
     `tools::exiftool_evidence` and requires `oracle::read_succeeded`. It
     has no exemption table. Its messages start `check_read:` and name the
     label.
   - Each check runs on the same temporary file as the `-T` run, before it
     is removed.
3. **`writer_mutants`:** the record goes through
   `i3_records::check_record_read`, and the live `read_bytes` evidence
   (`:130`) through `i3_records::check_direct_read(label, fx.ext, &ev)`.
4. **The live presence tests read each case once per test.**
   `category_presence_live_on_heic_fixtures` calls `live_presence` twice per
   case (`audit_heic_oracle.rs:541`, `:554`); its PNG/WebP twin does the
   same. Read and check each case once, and reuse the reading for the stale
   comparison. Report each test's time before and after.

## Decided at design (2026-12-20)

- **Split part 3 into 3a–3e, all now**, as jysf chose.
- **No re-record and no new table.** The records already carry evidence and
  are checked globally; the eight mutated-bytes readings are all
  read-succeeded.
- **One extra evidence run per live reading** (`exiftool -T
  -FileTypeExtension -Error`), as part 1 does, rather than adding selectors
  to the `-T` runs, which would change `parse_fields` and every record's
  `# command:`.

## Goal

None of these judges can use an ExifTool reading, committed or live, unless
ExifTool read the file as its family's type with no error, or the record is
its pinned `READ_FAILS` row. This is shown red per file.

## Non-Goals

- Parts 3b–3e.
- `audit_oracle.rs`, the PNG keyword and raw-profile tests in
  `audit_png_webp_oracle.rs`: an unread file cannot pass them (every name
  must print).
- Changing any judge, selector, pin, `READS_MORE`/`LOCATES_MORE` row or
  record.

## Inputs

- `tests/support/read_check.rs`, `tests/support/oracle.rs`
  (`check_evidence`, `read_succeeded`, `family_of_record`, `READ_FAILS`),
  `tests/support/tools.rs` (`parse_record`, `set_header_line`,
  `exiftool_evidence`, `run_exiftool`, `run_exiftool_full`).
- `tests/support/i3_records.rs` (`check_record_read`, `check_direct_read`,
  `read_bytes`).
- The sites listed in "The rule".

## Outputs

- **`read_check.rs`:** `check_direct_live_read`.
- **The seven test files and `writer_mutants.rs`:** the wiring and the red
  tests. Each file that does not yet include `read_check` gains
  `#[path = "support/read_check.rs"] mod read_check;`.
- `CHANGELOG.md` (Unreleased, test-only), and the STAGE-021 backlog line.
- **No record changes.**

## Acceptance Criteria

- [x] **AC1, replay, per file:** with one record's `# filetype:` edited in
  memory to `txt`, the loader of each of `audit_heic_oracle`,
  `audit_png_webp_oracle`, `budget_oracle`, `mutation_oracle` (TIFF and
  JPEG), `png_mutation_oracle`, `webp_mutation_oracle` and
  `heic_mutation_oracle` fails with a `check_read:` message naming the
  record.
- [x] **AC2, a pinned row is still exact:** in `audit_heic_oracle`,
  `heic-seed-brand-avif` loads; with its `# error:` edited to `x` it fails,
  naming it.
- [x] **AC3, the direct live check:**
  - `check_direct_live_read` given a plain-text file named `.png` fails,
    naming `txt`;
  - given 256 fixed pseudo-random bytes named `.webp`, it fails;
  - both tests skip loudly without ExifTool and fail under
    `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
- [x] **AC4, writer mutants:** a W3 run whose record has a section's
  `# filetype:` edited fails with an `i3_read:` message; the live output
  evidence is checked (shown by the red proof).
- [x] **AC5, every reading is checked:** a grep shows that every
  `tools::parse_record`, `run_exiftool`, `run_exiftool_full`,
  `i3_records::parse_record` and `read_bytes` use in the 3a files goes
  through a check, except the `audit_png_webp_oracle` keyword and
  raw-profile tests (Non-Goals) and `budget_oracle`'s `check_dir`, which
  only hashes records. List each in the handback.
- [x] **AC6, nothing else moves:** no judge result, pin, count or mutant
  outcome changes; no record changes
  (`git diff --stat origin/main -- tests/oracle-fixtures` is empty).
- [x] **AC7, gates:**
  - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` passes **on
    the final commit**, with 0 failed and 0 SKIP;
  - `just lint` and `cargo +stable clippy --all-targets -- -D warnings`
    pass;
  - `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` pass.

## Failing Tests

- One `red_replay_record_read_as_txt` per file in AC1 (in
  `mutation_oracle.rs`, one for TIFF and one for JPEG);
- `red_audit_heic_pinned_row_must_match` (AC2);
- `red_direct_live_plain_text_png` and `red_direct_live_random_bytes_webp`
  (AC3, in `png_mutation_oracle.rs` or a test file of the builder's choice);
- `red_writer_mutant_record_read` (AC4, in `png_mutation_oracle.rs`).

Each asserts its message prefix and is shown red with only its own check
disabled: the loader's check call (per file), the exemption match, the
direct live check, and the two `writer_mutants` checks. To disable a
compound condition, wrap all of it: `if false && (a || b)`.

## Notes for the Implementer

- **No re-record.** If any check fails on a committed record or a live
  reading, stop and report; do not add a table row.
- **Speed.** The live presence tests gain one evidence run per case and lose
  one `-T` run per case (rule 4). Report their times before and after.
- **The last gate run is on the commit you hand back.**
- **ExifTool:** run it, never read its source, never pass `-m`, and put an
  alarm on every call.


## Changed at build

- `png-seed-bad-signature` read live from a `.png` copy gives `File format error`; its record (extensionless seed) says `Unknown file type`. The architect's first answer (read every seed from its committed file) broke HEIC `ftyp-empty` (`mov`) and WebP `bad-magic`/`short-11`. Adopted: live presence reads each input exactly as `examples/oracle_record.rs` did (PNG seeds from the committed file via `Case.source`; WebP/HEIC seeds and fixtures from extension-named copies). No `READ_FAILS` row or record changed.
- An extra red test, `red_writer_mutant_output_read` (the only red proof of the live-output check); its `txt` assert is case-insensitive because the I3 evidence prints `TXT`.
- `writer_mutants::run` wraps new `run_on_record` and `read_output` functions.
- Live presence times: HEIC 44.70 s to 41.21 s; PNG/WebP 36.65 s to 31.79 s.

## Changed at ship

- PR #123 was merged before the ship commit; this commit is the first on the 3b branch.
- Verify's notes, left as is: the seed comment cites recorder `:441-455` (the loop header) where the read is at `:460-461`.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Before designing a live check that compares to a record, read how the recorder made that record (file name, extension, copy or original). The build stopped twice on it: once because a `.png` copy reads differently from the extensionless seed, and once because my first fix (read every seed from its file) ignored that WebP and HEIC seeds are recorded from extension-named copies. Also: chain a splice script's commit with `&&` only after the script, so a failed replacement cannot commit a template (`c67d92c5`).

2. **Does any template, constraint, or decision need updating?**
   — Recorded in `guidance/signals.yaml`: new lesson `a-live-check-reads-the-file-as-the-recorder-did` (N=1).

3. **Is there a follow-up spec I should write now before I forget?**
   — 3b–3e are in the backlog.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — build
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
   — none for library users (test-only). For the project: before, the audit-presence, budget and mutation judges used ExifTool's `-T` answers (committed and live) without checking that ExifTool read the file, so asserts like "prints nothing" on a truncated cut could pass on an unread file; after, every one of their readings is checked, live runs against their records, and 13 red tests show each check.
