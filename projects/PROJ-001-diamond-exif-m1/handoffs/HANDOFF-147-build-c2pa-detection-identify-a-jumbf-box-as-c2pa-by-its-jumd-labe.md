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
  id: HANDOFF-147
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-059

project:
  id: PROJ-001
  stage: STAGE-020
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
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5
  verdict: null
  basis: agent-result
  tokens_total: 303006             # REAL combined count — recorded by the orchestrator from the harness
  estimated_usd: null
  duration_minutes: 58
  branch: chore/spec-059-c2pa-detection
  pr: https://github.com/jysf/diamond-exif/pull/104
  completed_at: 2026-12-08
  notes: "The orchestrator records the harness token figure; the agent cannot read its own usage. Deviations: the split-store rule needed reassembly (see Handback); the five audit fuzz seeds were not added (guidance/questions.yaml spec-059-audit-seeds-vs-pinned-records). tokens_total 303,006 and duration_minutes 58 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 118 tool uses, duration_ms 3,458,028, 57.6 minutes rounded up; an interim notification while the builder waited on its own background work, so the duration may include waiting). estimated_usd null."
  synced_at: 2026-12-08
---

# HANDOFF-147: C2PA detection (SPEC-059) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-059 to `claude-sonnet-5-5` (implementer) for the **build** cycle. It is one part, AC1 to AC9, red then green, and it ends with the PR opened.

The change adds a small `src/` detector and wiring:
- `is_c2pa_store`, in a new `src/audit/c2pa.rs`;
- `RegionKind::C2pa`, reported as `c2pa`, with category `Jumbf`;
- naming in the audit for JPEG (including split stores), PNG and WebP;
- an ExifTool oracle test over 15 code-built fixtures, with one record file;
- fuzz seeds, docs and a CHANGELOG entry.

What the presets keep or remove does not change.

The rule is the proposed DEC-006 amendment (2026-12-08, SPEC-059), already in `decisions/DEC-006-*.md`. Implement it exactly. Twelve fixture shapes were measured with ExifTool at design. Three were not:
- `jpeg-split-other`;
- `png-other` and `webp-other`;
- the `jpeg-two-stores` ordering.

If any fixture reads differently from its row, add a question to `guidance/questions.yaml`, stop and report. That covers the three unmeasured ones too. Do not change a row to match.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §12 and §15 ("During build", the lossless-decode rule, oracle-must-be-shown-red), and the lint rules (five-lint deny set, `forbid(unsafe_code)`, no panics on untrusted input).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-059-c2pa-detection-identify-a-jumbf-box-as-c2pa-by-its-jumd-labe.md`**: the source of truth. It holds the measured table, Outputs, the fixture table, AC1 to AC9, the Failing Tests, Non-Goals and Notes.
4. `decisions/DEC-006-jpeg-segment-walk-and-issue-channel.md`, its last amendment (the rule); DEC-020 clauses 2 and 3; DEC-010.
5. The code paths in the spec's Inputs:
   - `src/jpeg/metadata.rs` `Region::Jumbf`;
   - `src/audit/mod.rs` `RegionKind` and the three region builders;
   - `src/audit/category.rs`;
   - `src/report/mod.rs` and `render_tests.rs`;
   - every `match` on `RegionKind` (`rtk proxy grep -rn "RegionKind::Jumbf" src`).
6. The SPEC-058 oracle pattern to copy: `tests/passthrough_oracle.rs`, `tests/support/passthrough_shapes.rs` (`read_file`'s three success checks), and the passthrough section of `examples/oracle_record.rs`.
7. `examples/fuzz_seeds.rs` `audit_seeds` (~1261).

### Decisions that apply

- The DEC-006 amendment (the rule). DEC-008/DEC-009: the category, severity and presets are unchanged. DEC-010: the report contract gains region name `c2pa`. DEC-020. DEC-023: never pass `-m`, and judge what ExifTool prints. ExifTool is run, never read or linked.

### Constraints that apply

- `test-before-implementation`. The red commit holds:
  - the detector as a stub returning `false`;
  - `RegionKind::C2pa` with its name;
  - the unit tests, the wiring tests and the oracle test with its fixtures, `expect` and judge;
  - the record, made by the recorder from a run at red. The record holds ExifTool's output, which does not depend on our code.

  At red, the AC1 true cases, the AC2 wiring tests and `c2pa_oracle_live`/`c2pa_records_replay` fail (our names are all `jumbf`). Record each with its printed line. The AC6 red-proofs and `nothing_else_changes` are green from the start: they plant the fault or guard the unchanged behaviour. If the record cannot be made at red, say why in the handback. SPEC-058's red had the same gap, and the verifier accepted a measured local red.
- `oracle-must-be-shown-red`: AC6 and AC7.
- No change to the writer's output, the presets, the preview's counts, `fuzz/Cargo.lock` or any existing record. `just oracle-record` rewrites every oracle; check `git status` straight after. A changed file outside `tests/oracle-fixtures/exiftool-c2pa/` is a deviation to stop on.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also runs on stable 1.100.1: `cargo +stable clippy --all-targets -- -D warnings`. Also run `just lint-fuzz`.
- The fuzz smoke needs nightly: `just` has the recipe; see `guidance/toolchain-brief.md`. Run `audit` and `jpeg_segments` for 60 s each.
- ExifTool 13.55 is installed; run live tests with `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
- `just oracle-record` takes about 3 min.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.

## Expected Deliverables

- AC1 to AC9, red then green.
- **Write these into this file's `## Handback` → Execution notes, not only in your reply.** The verifier reads this file.
  1. The red and green SHAs.
  2. Each red test with its printed line.
  3. At green:
     - the 15 fixtures' ExifTool first `JUMDType` class, and our names, as a table;
     - the three unmeasured rows' readings;
     - `git diff --stat` of `tests/oracle-fixtures/`;
     - `just oracle-record`'s c2pa line.
  4. AC7's seven mutants, run on a scratch copy and not committed, with the first failure line of each.
  5. Every gate, with the `just test` pass count and `SKIP` count, and the two fuzz smokes' run counts.
  6. Every `match` on `RegionKind` you changed, by file and line.
  7. Any deviation, and any wording you propose for the DEC-006 amendment.

## Out of Scope

- Manifest parsing; JUMBF in Exif or XMP; HEIC; `XLBox` support; any change to which presets keep a store.
- Other DECs beyond what the spec names; AGENTS.md.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter. Leave `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, the spec's `task.cycle` → `verify`, and the build line in its timeline to `[x]`.
4. Commit, push and open the PR against `main`:
   - Use Conventional Commits naming SPEC-059, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
   - The PR body names HANDOFF-147, SPEC-059, STAGE-020, PROJ-001 and the DEC-006 amendment (proposed, for jysf to accept on merge), and ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
   - Do not merge or enable auto-merge.

**If blocked:**
1. Fill what you can.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`.
3. Add a question to `guidance/questions.yaml`.
4. Commit and push.

### Housekeeping

- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, on its checked-out branch `chore/spec-059-c2pa-detection`. It holds this design and is pushed.
- Never cd to the main repository.
- `fuzz/Cargo.lock` must stay as committed. Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes.

## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** chore/spec-059-c2pa-detection (PR URL in the report)
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** yes, with two deviations below (AC8's "new seeds" smoke ran on the existing seeds; split-store rule).

**1. SHAs.** Red `83d431d870244eae2adde642031b1255052ad0d7`; green `9c406c5dcb40a9b59a4b0180c5929f7c17ca7843`.

**2. Red tests at `83d431d`** (stub `is_c2pa_store` returning false; `RegionKind::C2pa`, its name and the wiring in place; record made by `just oracle-record` at red):
- `src/audit/c2pa.rs`: 8 fail. First lines: `the_store_is_detected`: `assertion failed: is_c2pa_store(&store())`; `the_type_decides_not_the_label`: `assertion failed: is_c2pa_store(&b)`; `a_short_description_box_is_not_a_store` and `the_outer_length_must_be_a_real_length` (the true cases); `each_container_names_a_store_c2pa_and_another_box_jumbf`: `left: [Jumbf] right: [C2pa]`; `a_split_store_names_both_segments`, `a_continuation_follows_only_a_c2pa_first_part_with_its_own_en` and `a_continuation_before_its_first_part_is_jumbf` (`left == right` failed).
- `tests/c2pa_oracle.rs`: `c2pa_oracle_live` and `c2pa_records_replay` fail, first line `jpeg-c2pa: J1 our names: ours ["jumbf"], want ["c2pa"]` then `jpeg-c2pa: J3 agree: ours[0] is Some("jumbf") but ExifTool's class is c2pa`.
- Green from the start (as the handoff says): the AC6 red-proofs, `nothing_else_changes`, `committed_records_match_live`, `the_class_of_a_reading`, and the `render_tests.rs` region list (the name was already in the red commit). The red-proofs hand the judge the row's own `ours`, so their control does not depend on the library.

**3. At green: the 15 fixtures** (ExifTool 13.55 first `JUMDType` class; ours from the JSON report):

| fixture | ExifTool class | ours |
|---|---|---|
| jpeg-c2pa | c2pa | c2pa |
| jpeg-other | other (json) | jumbf |
| jpeg-uuid-only | c2pa | c2pa |
| jpeg-label-only | other (zero UUID) | jumbf |
| jpeg-split | c2pa | c2pa, c2pa |
| jpeg-split-other | other (json) | jumbf, jumbf |
| jpeg-two-stores | c2pa | c2pa, jumbf |
| jpeg-short-jumd | none (warnings) | jumbf |
| jpeg-lbox0 | none (warnings) | jumbf |
| jpeg-not-first | c2pa | jumbf (difference) |
| jpeg-nested | c2pa | jumbf (difference) |
| png-c2pa / png-other | c2pa / other (json) | c2pa / jumbf |
| webp-c2pa / webp-other | c2pa / other (json) | c2pa / jumbf |

The three unmeasured rows (`jpeg-split-other`, `png-other`, `webp-other`) and the `jpeg-two-stores` order all read as the spec's rows say. No row changed.
- `git diff --stat tests/oracle-fixtures/`: empty (the only record change is the new untracked `tests/oracle-fixtures/exiftool-c2pa/records.txt`, committed at red). A second `just oracle-record` changed nothing.
- `just oracle-record`: `oracle-record: wrote the c2pa record`.

**4. AC7 mutants** (scratch copy, not committed; first failing test of each):
- M1 label not UUID: `audit::c2pa::tests::a_label_alone_is_not_a_store` (also `c2pa_oracle_live`)
- M2 first 4 UUID bytes: `audit::c2pa::tests::a_uuid_differing_anywhere_is_not_a_store`
- M3 every child: `audit::c2pa::tests::the_description_box_must_be_the_first_child` (also `c2pa_oracle_live`)
- M4 nested: `audit::c2pa::tests::a_store_inside_another_superbox_is_not_detected` (also `c2pa_oracle_live`)
- M5 no carry to Z>1: `audit::c2pa::tests::a_split_store_needs_every_part_to_repeat_the_header` (also `a_split_store_names_both_segments`, `c2pa_oracle_live`)
- M6 carry to any `En`: `audit::c2pa::tests::a_continuation_follows_only_a_c2pa_first_part_with_its_own_en`
- M7 accept `LBox` 0: `audit::c2pa::tests::the_outer_length_must_be_a_real_length` (also `c2pa_oracle_live`)

Also shown red: the audit fuzz harness's model (`the_audit_fuzz_harness_agrees_on_every_fixture` fails when its `model_is_c2pa` is made false).

**5. Gates.** `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 54 test binaries ok, 1980 passed, 28 ignored, 0 failed, 0 `SKIP` lines. `just lint`, `just lint-fuzz`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `cargo fmt --check`, `just validate` all clean. `just fuzz-smoke audit`: `Done 148600 runs in 61 second(s)`; `jpeg_segments`: `Done 167285 runs in 61 second(s)`; no crash. `fuzz/Cargo.lock` unchanged.

**6. Every `match` on `RegionKind` changed** (only two are exhaustive; every other match in `src/` has a `_` arm and treats `C2pa` as `Jumbf` already, `src/audit/preview.rs:192`, `src/write/verify.rs:276,476`):
- `src/audit/category.rs` `region_category`: `Jumbf | C2pa => Category::Jumbf`
- `src/report/mod.rs` `region_name`: `C2pa => "c2pa"`
- Builders in `src/audit/mod.rs` (`audit_jpeg`, `audit_png`, `audit_webp`) produce `C2pa`.
- Test and harness mirrors: `tests/support/inventory.rs` (`C2pa` maps to the inventory model's `Jumbf`), `fuzz/shared/audit_invariants.rs` (model of the rule, `C2pa` -> category `Jumbf`), `fuzz/shared/render_invariants.rs` (`REGIONS` 15 to 16 names, `region_name`).
- An existing row changed meaning: the WebP carrier table's `C2PA` row is a real C2PA store, so its region is now `c2pa` (`tests/support/webp_carriers.rs`; consumers `tests/webp_carriers.rs`, `tests/strip_webp.rs`, `tests/fuzz_layout.rs`).

**7. Deviations and proposed DEC-006 wording.**
- **Split store (needs jysf's eye).** Rule 1 says `LBox` must lie within the data, and AC1 makes `LBox` beyond the data false. A split store's `Z` = 1 segment holds only the first part, so its `LBox` is beyond its own data and the stub-to-green detector alone gave `jpeg-split` = `[jumbf, jumbf]`. The audit now judges a `Z` = 1 segment over the reassembled box: the `Z` = 1 data followed by the data after the repeated 8-byte `LBox`/`TBox` of each later same-`En` `Z` > 1 segment that repeats those 8 bytes (`is_split_c2pa_store`, `src/audit/mod.rs`). `is_c2pa_store` itself is exactly rule 1 over one slice; the internal `is_store(prefix, total)` takes the first 32 bytes and the total length so nothing is copied. Proposed wording for rule 2 (JPEG): "an APP11 `JP` segment with `Z` = 1 whose box, reassembled from the same `En`'s later `Z` > 1 segments that repeat its `LBox` and `TBox`, is such a store. Each later segment with the same `En` and `Z` > 1 is part of the same store." A store whose later parts are missing or do not repeat the header is `jumbf`.
- **Fuzz seeds not added.** Five seeds in `fuzz/seeds/audit` changed the committed inventory records' corpora and failed 11 existing pinned-count tests (the constraint forbids changing an existing record). Backed out; `guidance/questions.yaml` `spec-059-audit-seeds-vs-pinned-records`. Instead the harness model knows `C2pa` and `tests/c2pa_oracle.rs::the_audit_fuzz_harness_agrees_on_every_fixture` runs it over all 15 fixtures. The two 60 s smokes ran on the existing seeds.
- `a_non_image_reads_as_an_error` has no truncated-WebP half (SPEC-058 had one): `-Warning` is a requested tag, so ExifTool prints the warning on stdout, not stderr, and J2 catches an unreadable box instead (measured).
- The AC6 red-proofs judge one fixture's section with the row's own `ours`, not the whole record, so they pass at red.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null: not exposed to the agent; the orchestrator records the harness figure
- **Estimated USD:** null
- **Duration (minutes):** not measured
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:**
  - none (the DEC-006 amendment is unchanged; proposed wording above)
- **Deviations from spec:**
  - see Execution notes item 7
- **Follow-up work identified:**
  - the five audit fuzz seeds, with the re-record and re-pin they need (question spec-059-audit-seeds-vs-pinned-records)

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Rule 1 against split stores: LBox is beyond the Z=1 data, so the stated detector cannot name a split store alone; and the audit seed directory is pinned by the inventory records.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Yes: the existing seeds-are-pinned guards (budget_oracle, inventory_oracle) should be listed against any seed addition.

3. **If you did this task again, what would you do differently?**
   — Check which oracles read a seed directory before adding seeds, and build the split fixture first to see the LBox problem at design.
