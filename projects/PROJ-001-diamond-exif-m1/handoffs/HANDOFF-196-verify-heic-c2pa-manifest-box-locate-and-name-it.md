---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-196
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-18
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-069

project:
  id: PROJ-001
  stage: STAGE-021
repo:
  id: diamond-exif

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed                 # completed | blocked | rejected
  agent: claude-opus-5-5                  # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list                 # verify handoffs: approved | punch-list | rejected
  basis: agent-result                  # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 187674             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 16
  branch: spec/heic-c2pa
  pr: 116
  completed_at: 2026-12-18            # YYYY-MM-DD
  notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 187674, duration_ms 930962 (15.52 min, rounded up to 16); the verifier's own estimate of about 80 minutes is superseded."                  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-18
---

# HANDOFF-196: HEIC C2PA manifest box: locate and name it (SPEC-069) (verify, round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-069 to an independent
`claude-opus-5-5` (verifier) for **verify round 1**. You did not design or
build it. Check every claim against git, disk and ExifTool yourself. You make no
code changes. You return exactly one verdict.

- **PR #116**, branch `spec/heic-c2pa`, from `origin/main` `0a9ce3bc`.
- **Commits:**
  - design `cb79e06f`, advance `75fafc71`;
  - red `63c4afbf`;
  - green `430ea1cc`;
  - handback `e32999d6`;
  - build cost `ae9e0a96`. The verify-handoff commit is on top.
- **Read first:**
  1. `AGENTS.md`.
  2. The whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-069-heic-c2pa-manifest-box-locate-and-name-it.md`.
     Its "Measured at design" table, "The rule", AC1–AC7 and Failing Tests
     are what you judge against.
  3. The build handoff HANDOFF-195 and its `## Handback`.
  4. `tests/support/c2pa_shapes.rs` and `tests/c2pa_oracle.rs`.

## What to check

1. **The rule in the code.** Read `src/heic/walk.rs` (`C2PA_BMFF_UUID`,
   `c2pa_jumbf`, the top-level `uuid` arm) against "The rule" clauses 1–3,
   check by check:
   - top level only;
   - fewer than 4 bytes of version/flags;
   - the first NUL;
   - exactly `manifest`;
   - 8 offset bytes;
   - the rest, possibly empty.
   Confirm that only `get` and checked arithmetic are used, that a box not
   located adds no issue and no count, and that it does not end the walk.
2. **AC1, the reader tests.** Read the new tests in `tests/heic_metadata.rs`.
   - The expected offsets and `data` pointers must come from the test's own
     construction arithmetic, not from the reader.
   - Every check of rule 2 has a case.
   - Each case asserts that the base file's issues, `unread_boxes()` and Exif
     blocks are unchanged.
3. **AC2, the oracle and the record.**
   - `git diff 0a9ce3bc HEAD -- tests/oracle-fixtures/exiftool-c2pa/records.txt`
     must be additions only: the 32 `## heic-…` sections, after the 23
     unchanged ones.
   - Run `just oracle-record` in a clean clone and confirm `git status` stays
     empty.
   - Compare the 32 rows' `ours`, class and relation with the spec's table and
     AC2's relation lists, row by row.
   - Run ExifTool yourself on at least A, E, T, P, AG, F and AH, written out
     from `c2pa_shapes::fixture(..)` by a throw-away test.
4. **The judge's new code.**
   - J6 lives partly in a new `judge_control(row, sections)`. Confirm that both
     the replay and the live test call it, so neither path can skip the
     control.
   - The builder skips J5's "class none needs a JUMBF warning" for `Unread` and
     `OursOnly` rows. Confirm that J5's **container-warning** check still
     applies to those rows: run `red_j5_the_heic_container_warning` on an
     `Unread` row too, in scratch.
   - Run every J6/J7 red test yourself. Each must fail naming its check.
5. **AC5, the fuzz models.**
   - `fuzz/shared/heic_box_invariants.rs` must compute the rule from the bytes
     without calling the reader (`c2pa_jumbf_start`). Check that it is typed
     independently: a different implementation, not a copy of `c2pa_jumbf`.
   - `audit_invariants::derive_heic` maps `Jumbf` with `model_is_c2pa`.
   - Re-run the builder's mutant (drop the `manifest` check from the model) in
     scratch, and make a second mutant of your own that drops the top-level
     restriction. Both must go red.
6. **AC6, the seeds.**
   - The three `heic_boxes` seeds and their `audit/heic-c2pa-*` copies are
     byte-identical to `heic-c2pa`, `heic-other` and `heic-purpose-merkle`.
     Hash them.
   - `examples/fuzz_seeds.rs` regenerates them unchanged.
   - Rule on the builder's deviation: `fuzz_layout`'s
     `heic_boxes_seeds_are_the_builders_byte_for_byte` checks only a count for
     the three new seeds, and relies on `c2pa_oracle` for the bytes. Is every
     seed still pinned byte for byte somewhere?
   - Confirm that the three new files
     `tests/oracle-fixtures/exiftool/heic-seed-c2pa-*.txt` are what the
     existing HEIC seed oracle writes for every `heic_boxes` seed, and that a
     test reads them.
7. **The pins.** Read every changed assertion in `tests/fuzz_layout.rs`,
   `audit_model.rs`, `policy_preview.rs` and `heic_oracle.rs`. Each must follow
   from three added seeds, with nothing removed or loosened.
8. **The builder's five decided rules.** Re-run each against ExifTool 13.55 (its
   files are in `/private/tmp/claude-501/spec069-build/m/`, or rebuild them):
   - an empty purpose;
   - version/flags `FF`×4;
   - offset `FF`×8;
   - under `moov/trak`;
   - an empty purpose and then a good box.
   Confirm ours agrees with each, and that none makes us read less than
   ExifTool.
9. **Docs.**
   - The DEC-026 amendment states clauses 1–5 of the spec's rule faithfully,
     including the three recorded differences (E, AG, T).
   - The DEC-006 bullet points to it.
   - The CHANGELOG and README entries are accurate.
   - `decisions/INDEX.md` and `fuzz/Cargo.lock` are untouched.
10. **Gates at the tip:**
    - `just lint` and `just lint-fuzz` (the lockfile must stay unchanged);
    - `cargo fmt --check` and `cargo +stable clippy --all-targets -- -D warnings`;
    - `just lint-no-allow`, `just forbid-unsafe` and `just doc`;
    - `just mutation-oracle`;
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: report the
      pass count; it must show 0 failed and 0 `SKIP`. The builder reported 2318.
    - `just validate` and `just cost-audit`;
    - `just fuzz-smoke heic_boxes` and `just fuzz-smoke audit`, 60 s each;
    - `gh pr checks 116`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS
  has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and run every
  call under `alarm 30`.
- Put scratch work under `/private/tmp/claude-501/spec069-verify1/`, in a clean
  clone with its own `CARGO_TARGET_DIR`.
- The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
  Never `cd` to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never
  merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict:
- ✅ APPROVED, at a SHA;
- ⚠ PUNCH LIST, with items sized S/M/L, each with its file, line and fix;
- ❌ REJECTED.

Put the evidence for each check, and a ruling on each builder deviation, in
this file's `## Handback`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`, `pr: 116` and
     `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with the verdict and the evidence.
3. Set both statuses to `completed`. Commit this file only, and push to
   `spec/heic-c2pa`. Do not advance the cycle; the architect does.
4. Reply with the verdict and a summary.

---

## Handback

### Execution notes

- **Branch / PR:** `spec/heic-c2pa`, PR #116 (https://github.com/jysf/diamond-exif/pull/116), verified at `addfe8b1`.
- **Completed at:** 2026-12-18
- **All acceptance criteria met?** AC1 to AC7: yes, in behaviour, tests and gates. One documentation inaccuracy (punch item P1) stops an approval.
- **For `verify`:** ⚠ PUNCH LIST (one item, size S). Everything else checks out at `addfe8b155c935c0842dd08e1de342a7b223cb1b`.

All scratch work was done in fresh clones under `/private/tmp/claude-501/spec069-verify1/`
(`repo` for the full suite, `repo2` for the gates and re-recording, `repo3` for the scratch tests
and mutants), each with its own `CARGO_TARGET_DIR`. I made no code change to the branch. ExifTool
13.55 was run under `alarm 30` on every call, without `-m`, and its source was never read.

#### Punch list

- **P1 (S). The docs say a nested C2PA `uuid` is "neither located nor counted", but a `moov/uuid` is counted.**
  - The rule (spec clause 1, DEC-026 amendment clause 1) and the code count a C2PA `uuid` under
    `moov` as a SPEC-067 unread `moov/uuid`. Measured F (`heic-in-moov`): `exif-audit --json` gives
    one `carrier` finding, status `unreadable`, `clean: false`. `c2pa_uuid_not_top_level_is_not_located`
    asserts `unread_boxes() == base + 1`.
  - Four places state otherwise:
    - `CHANGELOG.md:13` says: "A C2PA `uuid` ExifTool does not read (another purpose, or under `moov`, `meta` or any other box) is neither located nor counted."
    - `README.md:23` (HEIC bullet) says: "a C2PA `uuid` ExifTool does not read is neither located nor counted".
    - `src/heic/metadata.rs:140-142` (public `HeicRegion::Jumbf` doc) says: "A box of that user type anywhere else, … is not located and is neither counted nor an issue". A `moov/uuid` gets an `UnreadMetadataBox` issue.
    - `src/audit/mod.rs:59-60` (module doc) says: "A C2PA box ExifTool does not read (another purpose, or nested) is neither located nor counted."
  - **Fix:** in each place, say that such a box is not located by this rule, and that a box under
    `moov` (and `meco`/`moof`, as SPEC-067 counts them) stays counted as an unread box, as DEC-026's
    amendment clause 1 already says. For example: "…is not located; one under `moov` stays counted as
    an unread `moov/uuid` (SPEC-067)". No code or test changes.
  - The spec's "Decided at design" bullet, "Mirror ExifTool's placement", uses the same loose
    wording. It is the likely source; the architect may want to tighten it too.

#### Evidence per check

1. **The rule in the code** (`src/heic/walk.rs`).
   - `C2PA_BMFF_UUID` is `D8FEC3D6-1B0E-483C-9297-5828877EC481`. It is a separate constant from `C2PA_STORE_UUID`.
   - `c2pa_jumbf(payload)` works as follows:
     - `payload.get(4..)?` handles fewer than 4 bytes (AD, N).
     - `position(0)?` takes the first NUL after version/flags; with none, it returns `None` (AB, and AI with exactly 4 bytes).
     - `rest.get(..nul)? != b"manifest"` requires exactly `manifest` (C, L, D, Z, R, Q; also an empty purpose).
     - `nul.checked_add(1)?.checked_add(8)?` skips the NUL and the 8 offset bytes, then `rest.get(after_offset..)` returns `None` if they are short (AA). It returns the possibly empty rest (AC).
     - It uses only `get` and checked arithmetic.
   - It is called only from the `(Ctx::Top, BoxKind::Uuid)` arm, after the XMP check.
   - A box that is not located pushes nothing: no `Outside::Unread`, no issue, no count, no early return, so the walk goes on (AH).
   - A located box becomes `Outside::Jumbf` → `Pending::BoxJumbf`, placed at the `uuid` offset → `HeicRegion::Jumbf`. `meta()` is `None` and `data()` is the bytes.
2. **AC1, the reader tests** (`tests/heic_metadata.rs`, 5 tests).
   - `c2pa_box_is_located_at_its_offset` (A, H, Y) computes `offset + header(8|16) + 16 + PREFIX(4+9+8)` from its own builder and compares it with `offset_in(bytes, data)`. Y's 16-byte header is included.
   - `c2pa_payload_rule_each_check` has 19 cases and covers every check of rule 2: AD (2 bytes, empty), AI, AB, C/L/D/Z/R, an empty purpose, Q, AA (4 and 7 bytes), AC (empty `data`), S, J (`01 00 00 00`, `FF`×4), P (`data` = `JUMBF[1..]`) and trailing bytes. Every case calls `c2pa_rest_is_the_bases`, which compares issues, `unread_boxes()`, Exif blocks and the other regions with the base file. Located cases check `data` by value and by `inside`. The pointer arithmetic itself is in the first test.
   - `c2pa_boxes_in_file_order_with_xmp`, `c2pa_uuid_not_top_level_is_not_located` (F, U, G and `trak`; F is counted +1 with +1 issue) and `a_not_located_c2pa_box_does_not_stop_the_walk` (AH, with offset and pointer arithmetic) are as the spec says.
3. **AC2, the oracle and the record.**
   - `git diff 0a9ce3bc HEAD` of `records.txt` has 67 additions and 0 deletions. The first `wc -c` bytes of the new file `cmp` equal to the old file, so the 23 sections are byte-identical. Then come exactly 32 `## heic-…` sections (55 in all).
   - `just oracle-record` in a clean clone (`repo2`) left `git status` empty.
   - I compared all 32 rows' `ours`, class and relation with the spec's table and AC2's lists, row by row:
     - Agree 13 (A B H I J S Y W X AF K P AH);
     - Difference 2 (E, AG);
     - OursOnly 1 (T);
     - Unread 16 with `control: "heic-c2pa"` (C L D Z R Q AB AA AC AD N M F U G AI).
     - Every fixture's builder matches its shape. `our_names` of all 32, dumped by a throw-away test, equal the table's "Ours after" column, and F is `["carrier"]`.
   - I ran ExifTool myself (`-a -G1 -s -u -JUMBF:JUMDType -Warning`, every exit 0) on the fixtures written out by `c2pa_shapes::fixture(..)`:
     - A: `(c2pa)`, `(c2ma)`;
     - B: `(json)` first;
     - E: `(c2pa)`;
     - AG: `(c2pa)`;
     - T: nothing;
     - P: `Truncated JPEG 2000 box`;
     - F: nothing;
     - AH: `(c2pa)`, `(c2ma)`;
     - C, U, AC: nothing.
     All are identical to the record.
4. **The judge's new code.**
   - `judge_record` calls both `judge` and `judge_control`, and both `c2pa_oracle_live` and `c2pa_records_replay` go through `judge_record`. Neither path can skip the control.
   - The J5 container-warning loop runs for every row. Only the "class none needs a JUMBF warning" part is skipped for `Unread`/`OursOnly`. In scratch I added `Truncated 'meta' data (missing 1 bytes)` to `heic-purpose-merkle` and `heic-in-meta` (Unread) and to `heic-gap-before-jumb` (OursOnly). Each failed `<row>: J5 container warning: …`.
   - Every J5/J6/J7 red test was run live (`DIAMOND_EXIF_REQUIRE_ORACLE=1`, c2pa_oracle 42 passed with my two scratch tests). Each one failed, naming its check:
     - `heic-c2pa: J5 container warning`;
     - `heic-purpose-merkle: J6 unread: ours names a "jumbf"`, and `"c2pa"`;
     - `J6 unread: ExifTool shows a JUMDType`;
     - all 16 Unread rows: `J6 control: section heic-c2pa has class Some("none")`, plus `heic-c2pa: J2`;
     - `heic-in-meta: J6 unread: ExifTool shows a JUMBF warning`;
     - `heic-gap-before-jumb: J7 ours only: ExifTool shows a JUMDType`;
     - `J7 ours only: want ours[0] jumbf, have None`, plus J1.
5. **AC5, the fuzz models.**
   - `fuzz/shared/heic_box_invariants.rs` types the UUID again (`C2PA_BMFF_USER_TYPE`). It computes `c2pa_jumbf_start(d, from, to)` from absolute indices: slice-and-compare, `nul + 1 + 8`, `(start <= to).then_some`. That is a different implementation from the reader's `get`/`checked_add` on a payload slice, and it never calls the reader. It is used only in the `(Ctx::Top, b"uuid")` arm. The region comparison checks offset, bytes and pointer.
   - `audit_invariants::derive_heic` maps `HeicRegion::Jumbf` with `model_is_c2pa` → `C2pa`/`Jumbf`, category `Jumbf`, and `heic_segment`.
   - Mutant 1 (the builder's: the `manifest` check dropped, in scratch) went red in three places:
     - `heic_item_model_agrees_and_its_faults_are_caught` (`c2pa-merkle: 0 regions, the model has 1`);
     - `heic_harness_holds_on_every_seed_prefix_and_flip`;
     - `the_heic_box_fuzz_model_agrees_on_every_heic_fixture`.
   - Mutant 2 (mine: a `(_, b"uuid")` arm that locates the C2PA box at any depth) failed `the_heic_box_fuzz_model_agrees_on_every_heic_fixture` on `heic-in-moov` (`extraction issues differ … UnreadMetadataBox … model []`).
   - Mutant 2b (any depth except `moov`) failed the same test on `heic-in-meta` (`0 regions, the model has 1`).
   - Note: no seed holds a nested C2PA box, so the top-level restriction is pinned by the fixture test only. The `fuzz_layout` seed sweeps stayed green under mutant 2.
   - The model file was restored byte for byte afterwards.
6. **AC6, the seeds.**
   - The SHA-256 of each seed equals its `audit/heic-` copy and the fixture written by `c2pa_shapes::fixture` (checked with `cmp`):
     - `c2pa-manifest` = `55cf341f…98c9`;
     - `c2pa-merkle` = `7ebd84f4…45a3`;
     - `c2pa-other` = `a38368a7…51cb`.
   - `cargo run --example fuzz_seeds` in the clean clone left `git status` empty.
   - **Ruling on the deviation (count-only in `heic_boxes_seeds_are_the_builders_byte_for_byte`): accepted.** Every seed is still pinned byte for byte:
     - the three `heic_boxes/c2pa-*` and the three `audit/heic-c2pa-*` by `c2pa_audit_seeds_are_the_spec_059_fixtures` (10 rows, by directory, with region names `c2pa`, `jumbf` and none);
     - the `audit/heic-*` copies also by `fuzz_layout`'s copy check;
     - `HEIC_SEEDS` pins the names.
   - The three `tests/oracle-fixtures/exiftool/heic-seed-c2pa-*.txt` are what `examples/oracle_record.rs:608` writes for every `heic_boxes` seed (re-recorded identically). `heic_oracle::replay_heic_records_are_clean_on_an_unmodified_reading` reads every one (228 seeds), and `audit_heic_oracle` reads `heic-seed-*` too.
   - The inventory and budget records are unchanged, and that is correct: both filter `heic-*` out of their directory pins (`budget_oracle.rs:172`, `inventory_oracle.rs:1204`), and `heic_oracle` pins the HEIC side.
7. **The pins.** Every changed assertion adds exactly 3 seeds and nothing else; nothing was removed or loosened:
   - `fuzz_layout`: 225→228 in three counts, the `HEIC_SEEDS` names, and `built.len() + 3`;
   - `audit_model` and `policy_preview`: 225→228;
   - `heic_oracle`: 225→228.
8. **The builder's five decided rules.** I rebuilt the files myself (`sips-bare` + one box, the JUMBF taken from A) and ran ExifTool and our `exif-audit --json` on each:

   | Case | ExifTool 13.55 | Ours |
   |---|---|---|
   | empty purpose | nothing | nothing, ok |
   | v/f `FF`×4 | `(c2pa)`, `(c2ma)` | `c2pa` (seg 18), clean |
   | offset `FF`×8 | `(c2pa)`, `(c2ma)` | `c2pa` (seg 18), clean |
   | `moov/trak` | nothing | nothing, ok |
   | empty then good | `(c2pa)`, `(c2ma)` once | one `c2pa` at the second box (seg 19) |

   Ours agrees in each case, and none reads less than ExifTool.
9. **Docs.**
   - The DEC-026 amendment states clauses 1–5 faithfully, including E, AG and T.
   - The DEC-006 rule-2 `**HEIC:**` bullet points to it.
   - The CHANGELOG and README are accurate except for P1.
   - `git diff 0a9ce3bc HEAD -- decisions/INDEX.md fuzz/Cargo.lock` is empty.
10. **Gates at the tip** (clean clones, toolchain 1.90.0):
    - `just lint`, `just lint-fuzz`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `cargo fmt --check` and `cargo +stable clippy --all-targets -- -D warnings`: all exit 0, and `fuzz/Cargo.lock` is unchanged (`git status` clean).
    - `just mutation-oracle`: exit 0.
    - `just validate` and `just cost-audit`: exit 0.
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 62 result lines, **2318 passed, 0 failed**, 34 ignored, 0 `SKIP`, exit 0. This matches the builder's 2318.
    - `just fuzz-smoke heic_boxes` (74,247 runs in 61 s) and `just fuzz-smoke audit` (178,700 runs in 61 s): no crash.
    - `gh pr checks 116`: every check passed except `test (with pinned ExifTool, oracle REQUIRED)`, which was still pending when I handed back. The local suite with the oracle required is green.

### Cost self-report

- **Tokens (total):** null. This sub-agent's harness gives it no token count; the orchestrator records it from the task notification.
- **Estimated USD:** null
- **Duration (minutes):** about 80 (an estimate). The 12-minute full suite overlapped with the other checks.
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** the builder's three, ruled:
  - the count-only `fuzz_layout` builder check: **accepted** (see check 6);
  - the file-level `#![allow(dead_code)]` in `tests/c2pa_oracle.rs` for the included `heic_box_invariants`: **accepted**. It is test-only, `just lint-no-allow` passes, and it follows how `fuzz_layout.rs` uses the same include;
  - `examples/fuzz_seeds.rs` including `c2pa_shapes` and its support modules: **accepted**. It regenerates every seed unchanged.
- **Follow-up work identified:** none required. Optionally, a nested C2PA `uuid` `heic_boxes` seed (in `meta`) would let the fuzz sweep, and not only the fixture test, catch mutant 2b.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing much. The spec's "neither located nor counted" in "Decided at design" contradicts its own clause 1 for `moov`, and that wording was copied into four docs (P1).

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — `gh` needs `-R jysf/diamond-exif` from a local clone whose origin is a file path. That is minor.

3. **If you did this task again, what would you do differently?**
   — Start the full suite and the gate runs in separate clones in the first minute, as I did. I would also grep the new docs for each "not located" statement against fixture F at the start.
