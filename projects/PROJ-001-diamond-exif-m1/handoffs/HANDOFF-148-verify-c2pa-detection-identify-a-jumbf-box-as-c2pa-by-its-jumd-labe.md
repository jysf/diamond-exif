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
  id: HANDOFF-148
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  status: completed                 # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list                # verify handoffs: approved | punch-list | rejected
  basis: agent-result                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 185765             # REAL combined count — recorded by the orchestrator from the harness
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 17
  branch: chore/spec-059-c2pa-detection
  pr: 104
  completed_at: 2026-12-08
  notes: "Verified at b3ecb3c. tokens_total null: the orchestrator records the harness figure. Punch list of 5 S items. tokens_total 185,765 and duration_minutes 17 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 60 tool uses, duration_ms 964,497, 16.1 minutes rounded up; the agent had written 75)."
  synced_at: 2026-12-08
---

# HANDOFF-148: C2PA detection (SPEC-059) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-059 to an independent `claude-opus-5-5` (verifier) for the **verify** cycle. You did not build this. Review it cold, and check every claim against git and disk yourself; do not take the build handback's numbers on trust.

- **PR:** #104, branch `chore/spec-059-c2pa-detection`.
- **Design:** `476114e`.
- **Build commits:** red `83d431d`, green `9c406c5`, handback `aa51f9b`.
- **Orchestrator's commit:** cost, the DEC-006 rule 2 wording for split stores, and this handoff.

The change is the first `src/` change of STAGE-020:
- `is_c2pa_store` (`src/audit/c2pa.rs`);
- `RegionKind::C2pa`, reported as `c2pa`, with category `Jumbf`;
- the audit's naming for JPEG (including split stores), PNG and WebP;
- the fuzz harness models updated;
- an ExifTool oracle test over 15 fixtures with one record;
- docs and a CHANGELOG entry.

The rule is the proposed DEC-006 amendment (2026-12-08, SPEC-059). You make no code changes: you return one verdict.

## Context the Receiving Agent Needs

### Primary

1. `AGENTS.md` §12 and §15 ("During verify", oracle-must-be-shown-red, lossless decode), and the lint rules.
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-059-c2pa-detection-identify-a-jumbf-box-as-c2pa-by-its-jumd-labe.md`**: the measured table, Outputs, the fixture table, AC1 to AC9.
4. `decisions/DEC-006-*.md`, its last amendment.
5. The build handback, `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-147-*.md`, with its deviations:
   1. Split stores need reassembly: `is_split_c2pa_store` in `src/audit/mod.rs`. The orchestrator has since reworded DEC-006 rule 2 to say so.
   2. The five `audit` fuzz seeds were not added, because the seed corpus is pinned by the inventory and budget oracles. This is an open question for jysf, `spec-059-audit-seeds-vs-pinned-records`. Instead, `fuzz/shared/audit_invariants.rs` models `C2pa`, and a test runs the harness over the 15 fixtures.
   3. `a_non_image_reads_as_an_error` has no truncated-WebP half, since with `-Warning` the warning goes to stdout.

### What to check

1. **The detector is the rule, exactly.**
   - Read `is_c2pa_store` against DEC-006 rule 1: `jumb` `TBox`; a 32-bit `LBox` of at least 8 and within the data; the first child is `jumd`, with its own `LBox` in bounds; the full 16-byte UUID.
   - Under the five-lint deny set, is it panic-free on every input?
   - Try inputs of your own in a scratch test: every length 0 to 40 of a valid store, random bytes, and an `LBox` of `u32::MAX`.
2. **Split-store reassembly.**
   - Read `is_split_c2pa_store`. What does it do with:
     - a gap in `Z`;
     - a duplicate `Z`;
     - `Z` > 1 before `Z` = 1;
     - a continuation that does not repeat `LBox`/`TBox`;
     - two stores with different `En`;
     - a later segment of the same `En` after an unrelated segment?
   - Is any of these unbounded in time or memory? Is the reassembly a copy, and is that consistent with the crate's zero-copy, borrowed-slice rule (DEC-002) and its budgets?
   - Measure one split case with ExifTool that the fixtures do not hold, and compare.
3. **Nothing else changes (AC3).**
   - Every `match` on `RegionKind` treats `C2pa` as `Jumbf`: category, severity, may-hold, the preview's counts and dispositions, the writer's removals.
   - Compare `exif-audit --json` on origin/main and at the tip over the 15 fixtures, and over the existing test corpus. The only difference allowed is `"region":"jumbf"` becoming `"region":"c2pa"` where the rule says so.
   - The WebP carrier row change: was that region a real store, and is the change right?
4. **Oracle and records (AC5, AC6).**
   - The judge's J1 to J4 do what the spec says.
   - The success rule holds: exit 0, empty stderr, and the file-type check. Is the dropped truncated-WebP case a real gap here, since a broken file can read as "success with warnings"? Try one.
   - `committed_records_match_live` and the replay hold.
   - In a scratch clone, `just oracle-record` changes nothing.
   - Each AC6 red-proof edits what it says, and its control passes.
5. **Mutants (AC7).** Re-form M1 to M7 in a scratch clone; each must fail a named test. Add at least two of your own: on the split reassembly, and on the region-to-category mapping.
6. **Fuzz (deviation 2).**
   - Does the harness model change catch a wrong `C2pa` handling? Plant one.
   - Run the 60 s smoke of `audit` and `jpeg_segments`.
   - Say whether the unadded seeds leave a real coverage gap. The fuzzer reaches the detector only through mutation of existing seeds. Do any existing `audit` seeds hold a `jumb` box?
7. **Docs and DEC.**
   - The DEC-006 amendment (with the new rule 2 wording) matches the code.
   - The `Region::Jumbf` doc, the README line, and the CHANGELOG are correct.
   - `fuzz/Cargo.lock` is unchanged.
8. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - `cargo +stable clippy --all-targets -- -D warnings`;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP` lines);
   - `just validate`;
   - `gh pr checks 104`.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. Clippy also runs on stable 1.100.1.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, **never pass `-m`**.
- Do scratch and mutation work under `/private/tmp/claude-501/spec059-verify/`, in a clean clone with its own `CARGO_TARGET_DIR`. In the worktree you may run tests, but leave `git status` clean apart from your handback edit.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST or ❌ REJECTED. A punch list sizes each item S, M or L, names the file and line, and says what would fix it. Write the evidence for each check into this file's `## Handback`.

## Out of Scope

- Making fixes (the orchestrator routes them).
- Deciding the seeds question (jysf's). Give your evidence only.
- Manifest parsing, HEIC, `XLBox`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `verdict`;
   - `basis: agent-result`;
   - `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section.
3. Set `handoff.status` and `handback.status` → `completed`.
4. Commit on the branch, ending the message with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push. Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch; never cd to the main repository.
5. Reply with the verdict and the evidence for each check.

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

- **Branch / PR:** `chore/spec-059-c2pa-detection`, https://github.com/jysf/diamond-exif/pull/104. Verified at `b3ecb3c` (merge base with origin/main `7b10c2e`).
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** Mostly. AC1, AC3, AC4, AC5, AC6, AC7, AC9 and the AC8 gates hold. AC8's seed part was not done (deviation 2, open question). Two of my own mutants survive, and the split-store measurements below show three differences from ExifTool that nothing records.
- **For `verify`:** ⚠ **PUNCH LIST** (5 items, all S, listed at the end). No defect changes behaviour outside the region name: category, severity, preview and strip are byte-for-byte unchanged (check 3).

Scratch work: clean clones at `/private/tmp/claude-501/spec059-verify/clone` (tip `b3ecb3c`) and `.../main` (`7b10c2e`), each with its own `CARGO_TARGET_DIR`. Toolchain 1.90.0, clippy on stable 1.100.1, ExifTool 13.55 run only, never with `-m`.

#### Check 1: the detector is the rule

- `is_c2pa_store` / `is_store` (`src/audit/c2pa.rs:38-80`) match DEC-006 rule 1 exactly: `TBox` `jumb`; `LBox` from a u32, `>= 8` and `<= total` (so 0 and 1 are out); the first child read at offset 8 must be `jumd` with `LBox >= 24` and `<= LBox - 8`; then the full 16 bytes are compared with the named `C2PA_STORE_UUID`. Only `.get`, slice patterns and `saturating_sub`; no indexing, no arithmetic that can overflow, no `unwrap`. Both clippy runs are clean under the deny set.
- My scratch test (not committed): every prefix length 0..=40 of a 38-byte minimal store gives `false` for 0..=37 and `true` for 38..=40 (trailing bytes allowed). `LBox` `u32::MAX` in the outer box, the `jumd` or both gives `false`. 200,000 xorshift inputs of length 0..79 (half with planted `jumb`/`jumd`/UUID) go through `is_c2pa_store` and `audit` with no panic (0 hits, as the `LBox` values are random).

#### Check 2: split-store reassembly

`is_split_c2pa_store` (`src/audit/mod.rs:585-615`) scans the regions from the `Z` = 1 segment on, appends (up to 32 bytes of prefix) the body of every later segment of the same `En` with `Z >= 2` whose first 8 bytes equal the first segment's, and sums lengths for the `LBox <= total` test. The naming of `Z` > 1 segments (`mod.rs:524`) uses only "the `En` is in `c2pa_ens`".

- Bounds: the copy is at most 32 bytes per `Z` = 1 segment (`PREFIX_LEN`), never the box; time is O(n²) in JUMBF regions, n <= `MAX_JPEG_SEGMENTS` = 4096, so at most ~8.4 M cheap iterations, and `c2pa_ens` is at most n `u16`s. Bounded. The small owned prefix does not break DEC-002: regions and items still borrow the input; only a 32-byte scratch buffer is owned.
- Behaviour, each **measured** with ExifTool 13.55 (`-a -G1 -s -u -JUMBF:JUMDType -Warning`, all exit 0, empty stderr) on files I built (`/private/tmp/claude-501/spec059-verify/gen_split.py`, `gen2.py`):

| case | ExifTool first `JUMDType` / warning | ours (tip) | |
|---|---|---|---|
| 3 parts, UUID straddling Z1/Z2 | c2pa | c2pa ×3 | agree |
| gap: Z 1 and 3, no 2 | none; `Invalid JUMBF size or missing JUMBF chunk` | **c2pa, c2pa** | **differs** |
| duplicate Z 2 | c2pa; same warning | c2pa ×3 | agree (class) |
| Z 2 before an incomplete Z 1 | **c2pa** (ExifTool reassembles out of order) | **jumbf, jumbf** | **differs** (AC2's "not measured" is now measured) |
| continuation not repeating `LBox`/`TBox` | none; warning | jumbf, jumbf | agree |
| continuation not repeating, 8 junk bytes instead | none; warning | jumbf, jumbf | agree (kills M9 below) |
| `LBox` 4 beyond the reassembled data | none; warning | jumbf, jumbf | agree (kills M10 below) |
| En 1 split, an En 2 box between its segments | c2pa; `Duplicate JUMBF sequence number` | c2pa, jumbf, c2pa | agree |
| two `Z` = 1 boxes with `En` 1 (C2PA, then json split in 2) | c2pa then **json** for the second store | c2pa, jumbf, **c2pa** | **differs**: the json store's continuation is named `c2pa` |
| Z 1 only, `LBox` beyond it | none; warning | jumbf | agree |

None of the three differences changes category, preview or strip (all are `Jumbf`), but none is recorded.

#### Check 3: nothing else changes (AC3)

- Every in-crate `match` on `RegionKind`: `region_category` (`category.rs:217`, `Jumbf | C2pa`), `region_name` (`report/mod.rs:442`); `preview.rs:191` and `write/verify.rs:276,476,777` match on `Carrier`/`RawProfile`/`Trailer` with `_`/Debug arms, where `C2pa` falls exactly where `Jumbf` did. The writer decides by `SegmentKind`/`ChunkClass` (`write/jpeg.rs:191`, `write/webp.rs:193`, `policy.rs:292`), not `RegionKind`.
- `exif-audit` built at `7b10c2e` and at `b3ecb3c` over 4,209 files (every `fuzz/seeds/*` file, the 15 fixtures, my 10 split files): with `--json` per file, 11 files differ and all 11 are identical once `c2pa` is replaced by `jumbf`. Run over the same tree with `--inventory` under all six `--policy` values and all three formats (18 runs): exit codes equal (3), output identical modulo the name.
- `exif_core::strip` under the five presets over the fixtures, the split files and `fuzz/seeds/audit` (263 files, 1,315 results): output-byte hashes and removal lists identical between the two trees.
- WebP carrier row (`tests/support/webp_carriers.rs:220`): its payload is a `jumb` whose first child is a `jumd` of the C2PA UUID with label `c2pa` (`webp_carriers.rs:383-396`), so it is a real store by rule 1 and `c2pa` is right. Its category stays `jumbf`.

#### Check 4: oracle and records (AC5, AC6)

- J1 to J4 (`tests/support/c2pa_shapes.rs:438-480`) are as the spec says; J3 compares only `ours[0]` and the first `JUMDType`, as written.
- `read_file` (`c2pa_shapes.rs:330-369`) checks exit 0, empty stderr for both runs and `-s3 -FileTypeExtension` equal to the extension.
- Truncated files, measured: a WebP cut by 10, 40 or 76 bytes, a PNG cut by 40 or 88, a JPEG cut by 40 or 61 all exit 0 with empty stderr, the right extension, and only a container warning on stdout (`Error reading RIFF file (corrupted?)`, `Corrupted PNG image`, `JPEG format error`). They read as success with class `none`. For the `c2pa`/`other` rows J2 catches that. For the two `none` rows (`jpeg-short-jumd`, `jpeg-lbox0`) the judge would pass a file ExifTool never parsed; only `committed_records_match_live`'s byte comparison of the warning text guards them. That is a real gap (punch item 5).
- In the worktree with `DIAMOND_EXIF_REQUIRE_ORACLE=1`: `c2pa_oracle_live`, `committed_records_match_live`, `c2pa_records_replay`, all seven `red_*` tests and their controls pass. Each red edit retypes or inserts the line it names and asserts the control judges `Ok` first.
- `just oracle-record` twice in the scratch clone: both print `wrote the c2pa record`; `git status` is clean after each, so no record (c2pa or other) changes.

#### Check 5: mutants (AC7), in the scratch clone

Run: `cargo test --no-fail-fast --lib --test c2pa_oracle --test webp_carriers --test strip_webp`. For M1, M3 and M4, `PREFIX_LEN` was raised so the mutant could read past 32 bytes.

| mutant | killed by (first failure) |
|---|---|
| M1 label not UUID | `audit::c2pa::tests::the_type_decides_not_the_label` (+ 8 more incl. `c2pa_records_replay`): `assertion failed: is_c2pa_store(&b)` |
| M2 first 4 UUID bytes | **only** `a_uuid_differing_anywhere_is_not_a_store`: `byte 4 differs` (no oracle fixture covers it) |
| M3 every child | `the_description_box_must_be_the_first_child`, `c2pa_oracle_live`, `c2pa_records_replay`, harness test: `assertion failed: !is_c2pa_store(&b)` |
| M4 nested | `a_store_inside_another_superbox_is_not_detected`, replay, live, harness: `assertion failed: !is_c2pa_store(&b)` |
| M5 no carry to Z > 1 | `a_split_store_names_both_segments` (+ 5): `left: [C2pa, Jumbf]` |
| M6 carry whatever En | **only** `a_continuation_follows_only_a_c2pa_first_part_with_its_own_en`: `left: [C2pa, C2pa, C2pa]` |
| M7 accept LBox 0 | `the_outer_length_must_be_a_real_length`, replay, live, harness: `LBox 0` |
| own: no `En` filter in reassembly | `a_split_store_needs_every_part_to_repeat_the_header`: `left: [C2pa, Jumbf]` |
| own: no reassembly (`is_c2pa_store(data)` on Z 1) | `a_split_store_names_both_segments`, replay, live, harness: `left: [Jumbf, Jumbf]` |
| own: `C2pa` → `Category::OtherSegment` | `region_kinds_map_to_the_dec_008_categories`, `nothing_else_changes`, webp carrier tests, harness: `left: OtherSegment` |
| own: `region_name(C2pa)` = `"jumbf"` | `report_names_are_pinned`, replay, live |
| **own M9: drop the header-repeat check** (`mod.rs:607` → `if false`) | **survives** (exit 0) |
| **own M10: `total` counts the repeated header** (`mod.rs:610`, `body.len()` → `data.len()`) | **survives** (exit 0) |

#### Check 6: fuzz (deviation 2)

- Planted fault: PNG `caBX` C2PA store named `Jumbf` in the library (`mod.rs:723`). `cargo +nightly fuzz run audit` on `png-c2pa.png` crashes at `audit_invariants.rs:2022`: `audit invariants violated: [("inventory", "items[0]: got ... kind: \"Jumbf\" ... want ... kind: \"C2pa\" ...`. The model catches it, and `the_audit_fuzz_harness_agrees_on_every_fixture` fails on the same plant (as M5, M3, M4, M7 and the category mutant show).
- 60 s smokes (scratch clone, `just fuzz-smoke`): `audit` 186,971 runs, `jpeg_segments` 137,186 runs, both `Done ... in 61 second(s)`, no crash.
- Seed gap, evidence only: 3 of the 240 `fuzz/seeds/audit` files hold the bytes `jumb` (`jpeg-icc-iptc-jumbf`, `jpeg-jumbf-header`, `jpeg-signatures-under-wrong-marker`). None holds a `jumd` box or the C2PA UUID, so no audit seed reaches the true branch of `is_c2pa_store` or the split reassembly. The fuzzer must synthesise a 16-byte UUID compare by mutation. The `rewrite_jpeg`/`rewrite_webp` seeds hold C2PA stores, but behind the rewrite harness's selector byte, so they are not images to `audit`. `jpeg_segments` never calls the audit. So the coverage gap is real; the fixture-driven harness test only partly fills it.

#### Check 7: docs and DEC

- DEC-006 amendment rules 1, 3 and 4 match the code. Rule 2's JPEG bullet says the box is reassembled from continuations "that repeat them" and that "Each of those later segments is part of the same store". The code names **every** `Z` > 1 segment of a C2PA `En` `c2pa`, repeated header or not (`mod.rs:524`; pinned by the unit test at `c2pa.rs:413`, `app11(1, 2, b"tail")` → `C2pa`). This contradicts the rule's wording (punch item 3). Rule 2 is also silent on order, gaps and reused `En`, where ExifTool differs (check 2).
- `Region::Jumbf` doc (`jpeg/metadata.rs:181-183`), `RegionKind::Jumbf`/`C2pa` docs, the README line and the CHANGELOG entry are accurate, except the `mod.rs:506` comment and the `c2pa.rs:425` doc still say ExifTool's out-of-order behaviour is "not measured"; it is now measured and differs.
- `fuzz/Cargo.lock`: `git diff origin/main -- fuzz/Cargo.lock` is empty. The only record change on the branch is the new `exiftool-c2pa/records.txt`.

#### Check 8: gates at `b3ecb3c` (worktree)

- `just lint` exit 0; `cargo fmt --check` exit 0; `cargo +stable clippy --all-targets -- -D warnings` exit 0 (clippy 0.1.100, also re-run in a fresh target dir); `just lint-fuzz` exit 0, `git status` clean after.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0, 54 suites, **1,980 passed, 0 failed, 28 ignored, 0 `SKIP` lines**.
- `just validate`: exit 0 (`60 artifact(s) ... valid`).
- `gh pr checks 104`: 28 of 28 pass, head `b3ecb3c`.

#### Punch list

1. **S. Add the M9 kill case.** `src/audit/c2pa.rs:449` (`a_split_store_needs_every_part_to_repeat_the_header`): add a continuation that does not repeat `LBox`/`TBox` but carries 8 other bytes before the rest, so the reassembled length reaches `LBox`. Expect `[Jumbf, Jumbf]` (ExifTool: no `JUMDType`, `Invalid JUMBF size or missing JUMBF chunk`). Today removing `mod.rs:607`'s check passes every test.
2. **S. Add the M10 kill case.** Same test: a split store whose `LBox` (repeated in both segments) is 1 to 8 bytes beyond the reassembled data. Expect `[Jumbf, Jumbf]` (ExifTool agrees). Today counting the repeated header into `total` (`mod.rs:610`) passes every test.
3. **S. Make rule 2 and the code say the same thing about non-repeating continuations.** `decisions/DEC-006-...md:98` says only continuations that repeat the header are part of the store; `src/audit/mod.rs:521-525` names every `Z` > 1 segment of the `En` `c2pa`. Either reword the DEC (any `Z` > 1 segment of that `En` is named `c2pa`; only repeating ones are reassembled) or require the header repeat for the name too. jysf's call, as the DEC is proposed.
4. **S. Record the three measured split differences.** In DEC-006 rule 4 and the doc comments at `src/audit/mod.rs:504-507` and `src/audit/c2pa.rs:424-425`: (a) a `Z` = 2 before an incomplete `Z` = 1 is read as C2PA by ExifTool, `jumbf` by us; (b) a `Z` gap (1, 3) is unreadable to ExifTool, `c2pa` to us; (c) when two `Z` = 1 boxes share an `En`, the second box's continuations are named after the first. Optionally add fixtures for them to the oracle table as `Difference` rows, or tighten the code (contiguous `Z`; reset per `Z` = 1). The orchestrator decides which.
5. **S. Close the `none`-row judge gap.** `tests/support/c2pa_shapes.rs:438` (`judge`): for a row whose class is `None`, require a JUMBF-specific warning (a `Warning` line containing `JUMD` or `JUMBF`). Also fail on a container-level warning (`JPEG format error`, `Corrupted PNG image`, `Error reading RIFF file`). Add a red-proof that swaps `jpeg-short-jumd`'s warnings for `JPEG format error`. Today that edit judges `Ok`.

Evidence only, not punch items: M2 and M6 are each killed by a single unit test, with no oracle fixture behind them. The audit seed gap is above (check 6), for the question `spec-059-audit-seeds-vs-pinned-records`.

### Cost self-report

- **Tokens (total):** null. The verifier cannot read its own usage; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** ~75
- **Source of the number:** harness report (to be recorded by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. All scratch work was in `/private/tmp/claude-501/spec059-verify/`; the worktree was left clean apart from this file.
- **Follow-up work identified:** the five punch items; the audit-seed question (with the coverage evidence above).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocking. "Measure one split case" was open-ended; measuring ten turned up three differences, so a list of split shapes in the design would have caught them before build.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The JPEG XT rules for `Z` order, gaps and `En` reuse. DEC-006 rule 2 leaves them open and the code picks one reading.
3. **If you did this task again, what would you do differently?**
   — Write the split-shape generator first. It fed checks 2 and 3 and the mutant kill cases at once.
