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
  id: HANDOFF-156
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-060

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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 148915             # REAL combined count — recorded by the orchestrator from the harness
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 14
  branch: chore/spec-060-heic-box-walker
  pr: 105
  completed_at: 2026-12-08         # YYYY-MM-DD
  notes: "Round 2 verified at cdc0815: punch list, 1 item (S), the iref halt is untested. tokens_total null: the orchestrator records it from the harness task notification. tokens_total 148,915 and duration_minutes 14 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 45 tool uses, duration_ms 837,483, 14.0 minutes rounded up; the agent had written 45)."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-08
---

# HANDOFF-156: HEIC box walker (SPEC-060) (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-060 to an independent `claude-opus-5-5` for round 2 of verify, on PR #105, branch `chore/spec-060-heic-box-walker`. You did not build this and did not run round 1. Review cold.

- **Round 1** (HANDOFF-154, at `d7782fc`) returned ⚠ PUNCH LIST with 3 items:
  1. (M) A `uuid` box too small for its user type, placed before `meta`, ended the walk. ExifTool reads past it.
  2. (S) The first `idat` won; ExifTool uses the last.
  3. (S) The `iloc` loop kept recording after a halt.

  There were also five wording nits.
- **The orchestrator** reworded DEC-025 clarifications 2 and 5 and added 10 (commit `b034344`), then added a note to clarification 2 on a `uuid` box of `size` 0 (this round's commit).
- **Fix round** (HANDOFF-155): red `4054b69`, green `13cc3b1`, handback `1420c97`.

This round is scoped: check that round 1's items are closed and that nothing regressed. Round 1's evidence (HANDOFF-154's Handback) covers the rest at `d7782fc`. Check that the code change since then is limited to the three items and the doc nits. You make no code changes and return one verdict.

## Context the Receiving Agent Needs

Read:
- HANDOFF-154's Handback (round 1) and HANDOFF-155's Handback (the fix);
- DEC-025, especially clarifications 2, 5 and 10;
- the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-060-*-full-boxes.md`;
- `AGENTS.md` §15, "During verify".

### What to check

1. **The diff is what it claims.** Check `git diff d7782fc HEAD -- src fuzz tests`. Any change outside the three items, their tests, the new seed and the doc nits is a finding.
2. **Item 1.**
   - Build `uuid` boxes of `size` 8, 12, 16 and 23, and of `largesize` 16 and 24, each placed before `meta`. In each, the walker reads `meta` and its items, and ExifTool 13.55 reads GPS, Artist and XMP. Confirm both yourself.
   - `size` 2 to 7 and `largesize` below 16 stay `BadBoxSize`, for `uuid` and for `free`. Measure ExifTool on one of each.
   - The model's rule is restated, not copied.
   - The new seed `uuid-size-16-before-meta` is pinned and equals its builder.
   - Check the `size` 0 `uuid` note in clarification 2 against the code.
3. **Item 2.**
   - Last `idat` wins in walker, model and doc, with first-wins kept for `hdlr`, `pitm` and `ipma`.
   - Rebuild a two-`idat` and a three-`idat` file with Exif under construction method 1, and confirm against ExifTool.
4. **Item 3.**
   - Every table loop checks the halt: `iloc` entries and extents, `iinf` children, `iref` children.
   - Plant a removed halt check in each loop in a scratch clone. Each must fail a named test, or the model must catch it.
   - The test's counts are correct and explained.
5. **Mutants.** Re-form the fix round's three mutants and confirm each is killed. Add two of your own:
   - `uuid` small-size framing applied to `free` too;
   - halt ignored in `iref`.
6. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`;
   - a 60 s `heic_boxes` smoke;
   - `gh pr checks 105`.

   `fuzz/Cargo.lock` and every other seed directory are unchanged against `origin/main`.

### Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: run it, never read its source, never pass `-m`.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- Scratch work goes under `/private/tmp/claude-501/spec060-verify2/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence in this file's `## Handback`. Wording-only nits go under "nits".

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `verdict`, `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch, with the message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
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

### Execution notes

- **Branch / PR:** `chore/spec-060-heic-box-walker`, PR #105 (https://github.com/jysf/diamond-exif/pull/105). Verified at `cdc081508da4455915fb0638d280f8d6e641ebca`. Not merged, no auto-merge.
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** Round 1's three items are fixed in the code, and every measurement matches ExifTool 13.55. One check fails as written: check 4 requires every table loop's halt check to fail a named test or be caught by the model. The `iref` child loop's does neither (mutant V2 below survives).
- **For `verify`:** ⚠ **PUNCH LIST** (1 item, S). No code defect was found. The one gap is a missing test.

Scratch work: a clean clone at `/private/tmp/claude-501/spec060-verify2/clone` with its own `CARGO_TARGET_DIR`, plus a second clone `mclone` for mutants. A probe crate (`probe/`, a path dependency on the clone) prints the walk. An independent Python builder (`py/b.py`) cuts the real `tests/fixtures/heic/sips-exif-xmp.heic` into boxes and re-lays them, recomputing the `iloc` offsets. Nothing in the repo was changed except this file.

### Punch list

1. **(S) No test pins the halt in the `iref` child loop.**
   - **Code:** the code is correct. In `src/heic/walk.rs:806-808` (`read_iref_child`), `if !self.bump_item(raw.offset) { return false; }` stops the halting child from being recorded.
   - **Gap:** nothing pins that line.
     - My mutant V2 is `let _ = self.bump_item(raw.offset);`, so the halting child is still pushed. It passes all 46 `heic_walk` tests and the 6 `heic` tests in `fuzz_layout` (the model and the seed harness).
     - The model can't catch it: `MetaState` tracks `item_ids`, `locs` and `idat`, not references. It only bounds-checks them (`fuzz/shared/heic_box_invariants.rs:581`).
     - `a_halt_stops_recording_in_every_table_loop` (`tests/heic_walk.rs:1592`) covers only `iloc` and `iinf`, despite its name.
   - **Measured:** the shape is `ftyp` plus a `meta` holding `hdlr`, then an `iloc` v0 with 65,535 unique IDs and every field size 0, then an `iref` with 3 `cdsc` children. The second child is item 65,537.
     - At the tip: `refs=1`, issues `[TooManyItems { limit: 65536 }]`.
     - Under V2: `refs=2`, with the same issues. The reference recorded after the halt breaks DEC-025 clarification 10.
   - **Fix:** add an `iref` case to `a_halt_stops_recording_in_every_table_loop`.
     - Use this shape, or the `iloc` from `caps_at_the_edge` sized so the cap falls on an `iref` child.
     - Assert that the last issue is `TooManyItems` and that `references().len()` stops before the halting child (1 here).
     - Optional: have the model compare reference counts too.

### Nits (wording only)

- HANDOFF-155's red and mutant lines explain the `65531` (locations under the no-halt `iloc` mutant) as "65,535 declared, minus the 4 that the item cap took first". That is the right number for the wrong reason. The default `Parts` has 3 `infe` and **2** `iref` children (`tests/support/heic_shapes.rs:374-375`), all read before the `iloc`. The cap of 65,536 minus those 5 gives 65,531. The test's own comment and its `1025` are correct.

### Evidence by check

#### 1. The diff is what it claims

`git diff d7782fc HEAD -- src fuzz tests` has 9 files. Every hunk belongs to one of the three items, their tests, the seed or the nits:

- `src/heic/walk.rs`:
  - `frame()`'s small-`uuid` branch (item 1);
  - unconditional `meta.idat` (item 2);
  - `if self.halted { return; }` in `read_infe` and after `DuplicateItem` in `read_iloc` (item 3).
- `src/heic/mod.rs`:
  - the `usertype()` and `header_len()` docs (item 1);
  - the `idat()` doc (item 2);
  - the `version()` doc (nit).
- `src/error.rs`: the `DuplicateItem` "per box" doc and the `ExtentOutOfRange` method-2 doc (nits).
- `fuzz/shared/heic_box_invariants.rs`:
  - the model's `header()` `uuid` rule (item 1);
  - the model's last `idat` (item 2);
  - the `TooManyIssues` prefix check on the last `meta`'s items and locations (item 3).
- `tests/heic_walk.rs`:
  - the rewritten `uuid` case (item 1);
  - the `pitm_hdlr_and_idat_are_read` flip, the three-`idat` case and the first-wins check (item 2);
  - the new halt test (item 3);
  - the `short_infe_is_skipped` and `linear_time_guard` comments (nits).
- `tests/support/heic_shapes.rs`: the `uuid_small_before_meta` builder and its `seeds()` entry.
- `tests/fuzz_layout.rs`: `HEIC_SEEDS` goes from 57 to 58 with `uuid-size-16-before-meta`.
- The new seed file.

Nothing is out of scope.

#### 2. Item 1: a small `uuid` box

ExifTool 13.55 was run with `-a -G1 -s -n -Warning -GPSLatitude -Artist -XMP-dc:Creator`. Each shape is `ftyp` + the box + the real `meta` + `mdat`, with offsets shifted. The control reads GPS 48.85, Artist `Tester` and Creator `Tester`.

| box before `meta` | ExifTool | walker at the tip |
|---|---|---|
| `uuid` `size` 8, 12, 16, 23 | GPS, Artist, XMP; no warning | clean; `uuid` header 8, length = size, no user type; `meta` items [1,2,3], 3 locations |
| `uuid` `largesize` 16, 24, 31 | GPS, Artist, XMP | clean; header 16, no user type; items [1,2,3] |
| `uuid` `size` 24, `largesize` 32 (controls) | all read | header 24 / 32, user type read |
| `uuid` `size` 2, 7 | "Invalid atom size", nothing | `BadBoxSize` (uuid, 2 / 7), 0 `meta` |
| `uuid` `largesize` 8, 15 | "Invalid extended size", nothing | `BadBoxSize`, 0 `meta` |
| `free` `size` 4, 7 | "Invalid atom size", nothing | `BadBoxSize` (free), 0 `meta` |
| `free` `largesize` 8, 15 | "Invalid extended size", nothing | `BadBoxSize`, 0 `meta` |

- **Oracle shown red:** the 2-to-7 and below-16 rows are ExifTool reading nothing; the 8-to-23 rows are ExifTool reading everything. The walker matches on every row.
- **Model restated, not copied:** the model writes `&ty == b"uuid" && !(size != 0 && total < (hlen + 16) as u64)` in its own header reader, and then its general `total < hlen` gives `Stop`. The walker uses a `has_usertype` flag and `declared < u64_of(full)`. They are logically the same and separately written. Mutant F1 (the walker's small branch never taken) is caught by the model too: `heic_model_agrees_with_the_walker_on_every_seed` reports "uuid-size-16-before-meta: the model and the walker disagree".
- **Seed:** `fuzz/seeds/heic_boxes/uuid-size-16-before-meta` (445 bytes) has `0000 0010 7575 6964` at offset 24 (a `uuid` of size 16 right after the 24-byte `ftyp`), then the `meta`. The probe reads it clean with items [1,2,3]. It is pinned in `HEIC_SEEDS`, and `heic_boxes_seeds_are_the_builders_byte_for_byte` passes in the full suite.
- **The `size` 0 note in clarification 2:** the code (`frame()`) keeps `size` 0 on the full-header path, and `TooShort` gives `Truncated { len: 24 }`.

  | shape | ExifTool | walker |
  |---|---|---|
  | `size` 0 `uuid` at end of file, 8, 10 or 23 bytes | all read | `Truncated { at: 3638, len: 24 }`; `meta` intact |
  | the same, 24 or 40 bytes | all read | clean, user type read |
  | `size` 0 `uuid` of 10 bytes as `meta`'s last child | all read | `Truncated @556`; `meta` kept with 3 items and 3 locations (`finish_meta` runs on an early pop) |

  The note matches the code: it is only at the end, and nothing is lost.

#### 3. Item 2: the last `idat` wins

- **Code:**
  - Walker `walk.rs:497-500`: unconditional assignment.
  - Model: `ms.idat = Some(payload.len())`.
  - The `idat()` doc says "last".
  - `hdlr` and `pitm` keep `is_none` guards (`read_hdlr` and `read_pitm`), and so does `ipma` (`walk.rs`, `meta.ipma.is_none()`). The test pins `hdlr` and `pitm` first-wins.
- **Measured:** rebuilt with the Exif item (ID 2, 134 bytes) as construction method 1 at `idat` offset 0, through `iloc` v1. The other items stay method 0, with offsets shifted. "junk" is 134 × `0xAA`.

  | `idat` boxes | ExifTool | walker `idat()` |
  |---|---|---|
  | real | GPS, Artist, XMP | real (`00 00 00 06 'Exif'`) |
  | real, junk | "Invalid EXIF header", XMP only | junk |
  | junk, real | GPS, Artist, XMP | real |
  | junk, real, junk | "Invalid EXIF header" | junk |
  | junk, junk, real | GPS, Artist, XMP | real |
  | real, junk, junk | "Invalid EXIF header" | junk |

  The walker reports the `idat` that ExifTool resolves against in all 6 rows, with 2 and 3 `idat` boxes recorded.

#### 4. Item 3: a halt stops recording

- **Loops read:**

  | loop | where a halt can happen | how recording stops |
  |---|---|---|
  | `iloc` entries | `bump_item` | `return` |
  | `iloc` entries | `DuplicateItem` | new `if self.halted { return; }` |
  | `iloc` entries | `Truncated` | `return` |
  | `iloc` extents | extent cap | `return None`, then `iloc` returns |
  | `iinf` children (`read_infe`) | `parse_infe` issues | `None`, then `run` stops |
  | `iinf` children (`read_infe`) | `bump_item` | `return` |
  | `iinf` children (`read_infe`) | `DuplicateItem` | new `if self.halted { return; }` |
  | `iref` children | `Truncated` | `false` |
  | `iref` children | `bump_item` | `false` |

  All boxes stop at `run`'s `while !self.halted`.
- **Each halt check removed in a scratch clone** (`cargo test --release --test heic_walk` and `--test fuzz_layout -- heic`):

  | mutant | killed by |
  |---|---|
  | F3: no halt check after `DuplicateItem` in `iloc` | `a_halt_stops_recording_in_every_table_loop` `heic_walk.rs:1616`, `left: 65531, right: 1025` |
  | L1: `iloc` `bump_item` result ignored | `caps_at_the_edge` `heic_walk.rs:1490` |
  | L2: extent-cap halt does not return | `caps_at_the_edge` `heic_walk.rs:1556` |
  | L3: `read_infe` halt check removed | `a_halt_stops_recording_in_every_table_loop` `heic_walk.rs:1636`, `left: 1026, right: 1025` |
  | L4: `read_infe` `bump_item` result ignored | survives; **equivalent**: the new `if self.halted` check after it returns anyway |
  | **V2: `iref` `bump_item` result ignored** | **survives** both suites; observable (`refs` 1 → 2): **punch 1** |

- **The test's counts are right and explained:**
  - In the `iloc` part, entry 1 is clean, entries 2 to 1,025 raise 1,024 `DuplicateItem`, and entry 1,026 gets `TooManyIssues`. So there are 1,025 issues and 1,025 locations.
  - The `iinf` part works the same way, with 1,025 items.
  - The test comment says this. (The mutant figure 65,531 is explained under nits.)

#### 5. Mutants

| mutant | result |
|---|---|
| F1: the old `uuid` rule (the small branch never taken) | killed: `headers_that_do_not_fit_or_are_too_small` `heic_walk.rs:393` (`size 8: [BadBoxSize …]`), plus the model on the seed and the seed harness (`heic_box_invariants.rs:487`) |
| F2: first `idat` wins | killed: `pitm_hdlr_and_idat_are_read` `heic_walk.rs:1083` (`left: "abcdef"`, `right: "second"`) |
| F3: no halt check in the `iloc` loop | killed (above) |
| V1 (mine): `uuid` small-size framing applied to `free` too (`if is_uuid \|\| ty == b"free"`) | killed: `box_past_parent_is_omitted` `heic_walk.rs:527` (`left: [Truncated { at: 429, len: 32 }]`) |
| V1b (mine): a `free` with `size` 2 to 7 not `BadBoxSize` | killed: `bad_box_size_ends_the_container` `:481`, `headers_that_do_not_fit_or_are_too_small` `:379`, and the seed harness `heic_box_invariants.rs:568` |
| V2 (mine): halt ignored in `iref` | **survives** (punch 1) |

#### 6. Gates at `cdc0815` (1.90.0, `~/.cargo/bin` first, in the clean clone)

| gate | result |
|---|---|
| `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` | exit 0; **2,042 passed, 0 failed, 28 ignored** (summed over every `test result` line); **0** `SKIP` lines |
| `just lint` | exit 0 |
| `just lint-fuzz` | exit 0; `git status --short` clean after |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo +stable clippy --all-targets -- -D warnings` | exit 0 |
| `just validate` | exit 0 (60 artifacts valid, 268 parse) |
| `just fuzz-smoke heic_boxes` | exit 0, `Done 276996 runs in 61 second(s)`, no crash |
| `gh pr checks 105` at head `cdc0815` | 28 pass, 1 pending ("test (with pinned ExifTool, oracle REQUIRED)", running when checked; the same suite passed locally) |

Against the real `origin/main` (`2e8d772`):
- `git diff origin/main HEAD -- fuzz/Cargo.lock` is empty.
- Every changed seed is under `fuzz/seeds/heic_boxes/` (58 files, the directory new in this PR). No other seed directory changed.

### Cost self-report

- **Tokens (total):** null. A delegated verifier has no token meter in-session; the orchestrator records it from the harness task notification.
- **Estimated USD:** null
- **Duration (minutes):** about 45, estimated
- **Source of the number:** none available in-session

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in the code. The halt test covers 2 of the 3 table loops its name claims.
- **Follow-up work identified:** none new. The optional model extension (predicting reference counts) could ride with the punch fix.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — "uuid small-size framing applied to `free` too" can be read two ways: `free` treated like `uuid`, or `free` lenient below 8. I ran both (V1, V1b); both are killed.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That the model does not track references, so it cannot back up any `iref` assertion. That is why the `iref` halt needs a named test.

3. **If you did this task again, what would you do differently?**
   — Run the mutant suite without a name filter from the start: my first pass filtered `heic_walk` out by name and briefly showed every mutant surviving.
