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
  id: HANDOFF-154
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
  tokens_total: 261985             # REAL combined count — recorded by the orchestrator from the harness
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 13
  branch: chore/spec-060-heic-box-walker
  pr: 105
  completed_at: 2026-12-08         # YYYY-MM-DD
  notes: "tokens_total is null: a delegated verifier run has no token meter, so the orchestrator records it from the harness task-notification usage. Verdict: punch list of 3 (1 M, 2 S) at d7782fcd. tokens_total 261,985 and duration_minutes 13 recorded by the orchestrator from the harness task-notification <usage> (subagent_tokens, 64 tool uses, duration_ms 772,710, 12.9 minutes rounded up; the agent had written 60)."
  synced_at: 2026-12-08
---

# HANDOFF-154: HEIC box walker (SPEC-060) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-060 to an independent `claude-opus-5-5` (verifier) for the **verify** cycle. You did not build this. Review cold, and check every claim against git and disk yourself.

- **PR #105**, branch `chore/spec-060-heic-box-walker`.
- **Design:** `5f3a4b8`.
- **Build:** red `ff9f5ea`, green `3856884`, handback `21d08d5`.
- **Orchestrator commit:** the build cost, nine build clarifications folded into DEC-025, and this handoff.

The change adds:
- `src/heic/`: a tolerant ISOBMFF walker, about 1,500 lines;
- 12 `Error` variants;
- the `heic_boxes` fuzz target with an independent model (583 lines) and 57 seeds;
- `tests/heic_walk.rs` (45 tests) and `tests/support/heic_shapes.rs`;
- two real `sips` HEIC fixtures;
- docs and wiring.

The contract is the proposed DEC-025, including its "Clarifications from the SPEC-060 build" section. You make no code changes; you return one verdict.

## Context the Receiving Agent Needs

### Read

1. `AGENTS.md` §12 and §15 ("During verify"), the lint rules, and `guidance/toolchain-brief.md`.
2. **The spec:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-060-*-full-boxes.md`. It holds the measured table of 58 shapes, the API, and AC1 to AC12.
3. **DEC-025:** all of it, clarifications included. Also DEC-017 and DEC-019 for the discipline, and DEC-001 and DEC-002.
4. **The build handback** (`HANDOFF-153`): the deviations, the nine clarifications, and the cap mutants.

### What to check

1. **The walker is DEC-025.**
   - Read `src/heic/walk.rs` against every policy bullet and clarification: the headers (`largesize`, `size` 0, `uuid`), what ends a container, what is omitted, the trailer, the fixed descent, the `ftyp`/`meta`/`pitm`/`hdlr`/`iinf`/`infe`/`iloc`/`iref` field layouts, versions and field sizes, extents and their bounds, duplicates, the caps and progress.
   - Is it free of recursion and panics under the five-lint deny set?
   - Judge each of the nine clarifications. Is it sound? Does any of them make the walker read **less** than ExifTool on a shape ExifTool reads? That is the privacy-relevant direction. Clarification 5 (first `idat` wins) is one to look at.
2. **The measured table, reproduced independently.**
   - Rebuild at least 8 of the 58 shapes yourself in a scratch directory. At least 3 should be hostile shapes the build modelled differently from the design; the `infe` size-10 row is one.
   - Run ExifTool 13.55 (`-a -G1 -s -n -Warning -GPSLatitude -Artist -XMP-dc:Creator`) and the walker on each.
   - Confirm the table's ExifTool column and DEC-025's outcome.
   - Then build at least 5 **new** shapes not in the table, and report walker against ExifTool. Suggested:
     - `meta` holding two `iinf` boxes;
     - `iloc` with `extent_count` 0;
     - an `iref` child with count 0;
     - `infe` v2 with no NUL after its name;
     - `size` 0 inside `ipco`;
     - a `uuid` box at the end of the file.
3. **The real fixtures.** `tests/fixtures/heic/` hashes:
   - `sips-bare.heic`: `652b61f6…edf4b`;
   - `sips-exif-xmp.heic`: `d019630f…b498`.

   AC2's asserted tree matches what your own reading of the bytes gives.
4. **The fuzz model is independent.**
   - `fuzz/shared/heic_box_invariants.rs` must not call into `src/heic`.
   - Plant a fault in each of the walker and the model (one box-size rule, one `iloc` field-size rule), and show the other catches it.
   - Run a 60 s smoke of `heic_boxes`.
   - Seeds: 57 in `fuzz/seeds/heic_boxes/`, names pinned; no other seed directory changed against `origin/main`; nothing was copied into `fuzz/seeds/audit`.
5. **Caps and bounds.**
   - Re-form the four cap-removal mutants on a scratch clone; each must fail `caps_at_the_edge`.
   - Run your own stress shapes: 4096 nested containers is not possible, so use a 16 MiB file of 8-byte boxes, an `iloc` with 65,535 items of all-zero field sizes, and `largesize` 2^64−1. Time and peak memory against the input size.
6. **Mutants on the walker.** At least six of your own, each of which must fail a named test:
   - `size` 0 meaning "zero";
   - the `iloc` v2 item ID read as u16;
   - the construction method read from the wrong nibble;
   - the extent bound off by one at end of file;
   - the second `meta` ignored;
   - `ItemCountMismatch` never raised.
7. **Wiring and docs.**
   - `Error` variants have `Display` and fields as the spec says.
   - The three `Error` index tables are complete.
   - README ("thirteen" targets, the HEIC line), CHANGELOG, CI and `app.just` lists.
   - `fuzz/Cargo.lock` is unchanged and `[dependencies]` is empty.
   - DEC-025 matches the code.
8. **Gates at the tip:**
   - `just lint`;
   - `just lint-fuzz` (`git status` clean after);
   - `cargo fmt --check`;
   - stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`;
   - `gh pr checks 105`.

### Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. ExifTool 13.55: run it, never read its source, never pass `-m`. macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.
- Scratch work goes under `/private/tmp/claude-501/spec060-verify/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` on its checked-out branch. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, with file and line and the fix) or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`. Wording-only nits go under a "nits" heading, not on the punch list.

## Out of Scope

Item data and resolution (SPEC-061), parity (SPEC-062), audit wiring (SPEC-063), and making fixes.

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

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-060-heic-box-walker`, PR #105 (https://github.com/jysf/diamond-exif/pull/105). Verified at `d7782fcd0af6790bdcb0a61629f0fb264e9ad09f`.
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** AC1 to AC12 as written: yes. But two of the nine build clarifications make the walker read **less** than ExifTool on shapes ExifTool reads (measured below), and one halt does not stop recording. Those are the punch list.
- **For `verify`:** ⚠ **PUNCH LIST** (3 items: 1 M, 2 S).

Scratch work: a clean clone at `/private/tmp/claude-501/spec060-verify/clone` with its own `CARGO_TARGET_DIR`. A scratch probe crate (`probe/`, a path dependency on the clone) prints the walk, and a second binary `include!`s `fuzz/shared/heic_box_invariants.rs` to run the harness on arbitrary files. Shapes were built by an independent Python builder (`py/build*.py`) that cuts the real `sips-exif-xmp.heic` into its boxes and patches or re-lays them, recomputing `iloc` offsets. Nothing in the repo was changed except this file.

### Punch list

1. **(M) A `uuid` box whose `size` is below its 24-byte header ends the container, and ExifTool reads on. Before `meta`, the walker reads no metadata at all; ExifTool reads GPS, Artist and XMP.** This is build clarification 2.
   - **Code:** `src/heic/walk.rs:191-205`. `frame()` adds the 16-byte user type to `header_len`, then `size != 0 && total < header_len` returns `BadSize`, and the top-level frame is popped `early`.
   - **Measured** (`ftyp` + a bad `uuid` + the real `meta` + `mdat`, offsets recomputed):

     | `uuid` header | walker | ExifTool 13.55 |
     |---|---|---|
     | `size` 8, 12 or 23 | `BadBoxSize`, 0 `meta` | GPS, Artist, XMP read, no warning |
     | `size` 1, `largesize` 24 | `BadBoxSize`, 0 `meta` | GPS, Artist, XMP read, no warning |

   - **Controls:** a `free` with `size` 4, or with `largesize` 8 or 12, stops both ("Invalid atom size", "Invalid extended size"). So the `size` 2 to 7 and `largesize` below 16 rules are right. Only the `uuid` extension is wrong.
   - **Fix:**
     - A `uuid` box whose declared size fits the 8- or 16-byte base header, but not the user type, should be framed at its declared size and the walk should go on. Record it with `usertype()` `None`, and give it a non-terminal issue if you want one.
     - Keep `BadBoxSize`-and-stop for `size` 2 to 7 and `largesize` below 16.
     - Mirror the rule in the model's `header()` (`fuzz/shared/heic_box_invariants.rs:84-94`), which has the same rule and so could not catch this.
     - Rewrite the third case of `headers_that_do_not_fit_or_are_too_small` (`tests/heic_walk.rs:387-396`). It puts the bad `uuid` after `meta`, which is why the loss went unseen. Put it **before** `meta` and assert the `meta` is read.
     - Add a seed (for example `uuid-size-16-before-meta`), which updates `HEIC_SEEDS` and the count.
     - Reword DEC-025 clarification 2.
2. **(S) "First `idat` wins" (clarification 5) is the reverse of ExifTool, which uses the last `idat`.** The walker's `Meta::idat()`, and the method-1 extent check, use the first.
   - **Code:** `src/heic/walk.rs:486-492` (`if meta.idat.is_none()`), with its doc in `src/heic/mod.rs:426`.
   - **Measured:** Exif as construction method 1, at offset 0 of the `idat`; "junk" is 134 bytes of `0xAA`.

     | `idat` boxes in one `meta` | ExifTool |
     |---|---|
     | real, junk | "Invalid EXIF header", no GPS |
     | junk, real | GPS, Artist read |
     | junk, real, junk | "Invalid EXIF header" |
     | junk, junk, real | GPS read |
     | real, 4-byte | no Exif |
     | junk, real, both before `iloc` | GPS read |

     Built on the real `iinf` with `iloc` v1. In every case the walker reports the **first** `idat`. A SPEC-061 that resolves through `idat()` would miss Exif that ExifTool reads, which is the privacy direction.
   - **Fix:**
     - The last `idat` wins (assign unconditionally), and extents are checked against it.
     - Do the same in the model (`fuzz/shared/heic_box_invariants.rs:182-186`).
     - Flip `pitm_hdlr_and_idat_are_read` (`tests/heic_walk.rs` about line 1028, which pins `abcdef`, the first).
     - Update DEC-025 clarification 5 and the `idat()` doc.
     - My mutant `m8` (last wins) fails only that one test, so the change is contained.
     - `hdlr` and `pitm` first-wins read nothing less: ExifTool reads everything with a first `hdlr` of `vide`, with a lone `vide` handler, and with two `pitm` boxes. Those can stay.
3. **(S) The `iloc` entry loop keeps reading and recording after the walk has halted.**
   - **What happens:** `read_iloc` (`src/heic/walk.rs:868-894`) never checks `self.halted`. When `TooManyIssues` fires inside it (for example from `DuplicateItem`), the remaining entries are still parsed, counted and pushed into `locations()`.
   - **Measured** (stress shape `s4`): an `iloc` v0 of 65,535 entries, all ID 1, all field sizes 0. The walk ends with 1,025 issues (the last is `TooManyIssues`) and **65,535** locations. Every other loop stops at the halt.
   - **Why it matters:** it is bounded (the item and extent caps still hold), so this is not a resource bug. But it contradicts DEC-025 ("exceeded once by a terminal halting issue") and the `halted` doc ("stops the walk"). The model cannot see it, because it does not predict the issue cap.
   - **Fix:**
     - Return from the loop when `self.halted` is set, after the `DuplicateItem` record.
     - Add an assertion: same-ID entries past the issue cap leave `locations().len()` at the halting entry, not the declared count.

### Nits (wording only, not on the punch list)

- `DuplicateItem` is per `iloc` box. With two `iloc` boxes in one `meta` (clarification 5 merges them), a repeated ID across the boxes raises nothing; my shape `n09` shows both entries kept, the later good one last. ExifTool reads the later one, so SPEC-061's later-wins still works. DEC-025 could say "per box".
- The `Error::ExtentOutOfRange` doc says `base + offset + length` overflow gives the issue. For method 2, or a nonzero data reference, nothing is checked, overflow included (DEC: "recorded, not checked"). One clause would align them.
- The `Meta::version()` doc ("parsed as 0 whatever it is") reads as if it returns 0. It returns the real version.
- `linear_time_guard` runs in the debug profile (the spec said "a release test"). That is stricter, so fine.
- `infe` `size` 10 patched into the real file also misframes the next box (`Truncated` at 176), so the `iinf` ends and items 2 and 3 are lost, not only the short item. ExifTool reads nothing from that file, so no loss against the oracle. "The item is skipped" holds for the build's clean 10-byte shape only.

### Evidence by check

#### 1. The walker is DEC-025

- I read `src/heic/walk.rs` against every policy bullet.
  - **Headers:** `largesize`, `size` 0 to the parent's end, `uuid` +16.
  - **Container end:** `TooShort`, `BadSize` and `Past` pop `early`; a `Past` box is omitted.
  - **Trailer:** 1 to 7 bytes are `Stray`, the trailer at top level and silent inside.
  - **Fixed descent:** Top, then `meta`, then `iinf`/`iref`/`iprp`, then `ipco`, with an explicit stack.
  - **Field layouts:** `ftyp` (8-byte minimum, else `BadFtyp`); `meta` (a non-0 version is an issue, parsed as 0); `hdlr` (bytes 8..12); `pitm` (v0 u16, v1 u32); `iinf` (v0 u16, else u32); `infe` (v0/v1 no type; v2 u16 and v3 u32 ID; above v3 skipped); `iloc` (v0 to v2; the nibbles; v0's index nibble ignored; count u16 or u32; ID u16 or u32; construction method low 4 bits of a u16; base, extent count, (index), offset, length); `iref` (v0/v1 ID widths).
  - **Extents:** checked at the `meta`'s end. Method 0 against the input, method 1 against the `idat`; method 2 and a data reference index above 0 skipped.
  - **Duplicates and caps:** both present.
- **No recursion:** the call graph `run → dispatch → enter_*/read_*`, with `pop → finish_meta`, has no cycle.
- **No panics:** all indexing is `get`, all arithmetic is saturating or checked, and the `as` casts narrow from values read at that width. `just lint-no-allow` and `forbid-unsafe` are green (CI).
- **The nine clarifications:**

  | # | rule | verdict |
  |---|---|---|
  | 1 | `MissingMeta` only after a clean end | sound |
  | 2 | `uuid` size below its header is `BadBoxSize` | **unsound, reads less (punch 1)** |
  | 3 | a truncated `iloc` entry is dropped whole | sound. My `c3`: the last entry (Exif) declares 2 extents and is cut after the first. ExifTool says "No Extents for Exif item", the same as dropping it. |
  | 4 | `ItemCountMismatch` only after a clean `iinf` | sound |
  | 5 | first `hdlr`/`pitm`/`ipma` wins; a second `iloc` merges | sound (`n08`, `n09`, `n10`, `x5`, `c5`: ExifTool reads all) |
  | 5 | first `idat` wins | **unsound, reads less (punch 2)** |
  | 6 | a `meta` under 4 bytes is `Truncated`, no `MissingMeta` | sound |
  | 7 | the extent cap uses `TooManyItems` | sound |
  | 8 | when records count toward the caps | sound |
  | 9 | `infe` strings after the name | sound (`t08`: ExifTool does not read v1 Exif; the walker gives no item type) |

#### 2. The measured table, reproduced independently

ExifTool 13.55 was run with `-a -G1 -s -n -Warning -GPSLatitude -Artist -XMP-dc:Creator`, against my probe. A rebuilt control file reads like the original (GPS 48.85, Artist and Creator `Tester`). 15 table rows were rebuilt on the real file, and every ExifTool column matches the table:

| shape | ExifTool | walker (DEC-025 outcome) |
|---|---|---|
| `t01` `infe` size 10 (real-file patch, modelled differently from the build's) | "Truncated…", nothing read | `Truncated` @166, the `iinf` ends; meta kept |
| `t04` `iinf` count 1, count 5 | all read | `ItemCountMismatch` 1/3 and 5/3, all 3 items |
| `t05` `iloc` v3 | "No Extents" ×2 | `UnsupportedBoxVersion`, no locations |
| `t06` `iloc` count 65,535 | all read | `Truncated`, 3 kept |
| `t07` `meta` v1 | all read | `UnsupportedBoxVersion`, parsed |
| `t08` `infe` v1 Exif | Exif not read, XMP read | item 2 with no type |
| `t09` `clli` size 4 in `ipco` (hostile, real-file) | "Invalid atom size", rest read | `BadBoxSize` @303, `ipco` ends, `ipma`/`iloc` read |
| `t10` Exif straddles EOF | "Invalid EXIF header" | `ExtentOutOfRange`, kept |
| `t11` 3 stray bytes at EOF | all read | trailer 3, clean |
| `t12` `mdat` past EOF | "Truncated 'mdat'", all read | `Truncated`, `mdat` omitted |
| `t13` `meta` past EOF | "Truncated 'meta'", nothing | one `Truncated`, 0 `meta` |
| `t14`/`b`/`c` two `meta`, either bad (hostile) | both read, warns | `ExtraMeta`, both parsed, `ExtentOutOfRange` in the bad one |
| `t15` `meta` properly nested in `free` (hostile, offsets shifted) | nothing | `MissingMeta` |

**New shapes** (not in the table):

| shape | ExifTool | walker | agree? |
|---|---|---|---|
| `n01` two `iinf` in one `meta` (XMP item in the second) | all read | all 3 items | yes |
| `n01b` second `iinf` repeats item 2 | all read | 4 items, no `DuplicateItem` (per `iinf`) | yes |
| `n02` `iloc` extent count 0 for Exif | "No Extents for Exif item", XMP read | loc 2 with `[]`, no issue | yes (SPEC-061) |
| `n03` `iref` child count 0 | all read | `cdsc 2 -> []` | yes |
| `n04` `infe` v2 with no NUL after the name; `n04b` a name with no NUL | all read | name to the end, items kept | yes |
| `n05` `size` 0 inside `ipco` | all read | clean | yes |
| `n06` `uuid` at EOF, and `size` 0 `uuid` at EOF | all read | clean, `uuid` recorded | yes |
| `n07a`/`b`, `x1` to `x4`: two or three `idat` | **last wins** | first | **no (punch 2)** |
| `n08` two `iloc` (XMP only in the second) | all read | merged | yes |
| `n09` two `iloc`, Exif in both, first bad | Exif read | both kept, `ExtentOutOfRange` on the first | yes |
| `n10`, `x5` `hdlr` `vide` | all read | handler `vide` | yes (do not gate on it) |
| `c2` `uuid` size 8/12/16/23, or `largesize` 24, before `meta` | **all read** | **0 metas** | **no (punch 1)** |
| `c3` last `iloc` entry cut mid-extents | "No Extents" | dropped | yes |

The shared harness (`heic_box_invariants::check`) passes on all 85 of my shape and stress files.

#### 3. The real fixtures

- **sha256:** `652b61f6c1d42ad638c8adc1ea2f8f351939751055e74ecb4733f19c4d5edf4b` (`sips-bare.heic`) and `d019630fb6e3773750bff520d32cabd366119ae919cf797b6d70af569b8bb498` (`sips-exif-xmp.heic`), as stated. Both are byte-equal to the seeds `real-sips-*`.
- **My own Python reading** of `sips-exif-xmp.heic` gives the same tree as `tests/heic_walk.rs:175-198`:
  - every type, offset, size and depth, including `mdat` with a `largesize` (header 16);
  - brands `heic`/0/`mif1 MiPr miaf MiHB heic`, `pict`, `pitm` 1;
  - items `hvc1`/`Exif`/`mime` (`application/rdf+xml`), all v2;
  - locations 0xddb/0x5b, 0x23c/0x86 and 0x2c2/0xb19;
  - `cdsc` 2→1 and 3→1;
  - six `ipco` children, the first `colr` `nclx`.
- `sips-bare.heic`: one `hvc1` item, `iloc` 0x1ba/0x5b.

#### 4. The fuzz model is independent

- `fuzz/shared/heic_box_invariants.rs` imports only `exif_core::heic::{Heic, MAX_*}` and `Error`. It has its own `be`, `header`, `iloc`, `infe` and `iref` readers; no walker internals.
- **Planted faults** (scratch clone, `cargo test --release --test fuzz_layout heic`):
  - `f1`, walker box-size rule: `size` 0 runs to the end of the **input**, not of the parent. Fails `heic_model_agrees_with_the_walker_on_every_seed` (`fuzz_layout.rs:9763`) and `heic_harness_holds_on_every_seed_prefix_and_flip` (`heic_box_invariants.rs:474`).
  - `f2`, model `iloc` field-size rule: `base_offset_size` from the low nibble. Fails the same two.
  - `f3`, model: `length_size` taken from the offset nibble. Fails the same two.
- **Smoke:** `cargo +nightly fuzz run heic_boxes … -max_total_time=60` gave `Done 152072 runs in 61 second(s)`, exit 0, no crash (INITED cov 915, ft 1823, corpus 41). CI's `fuzz smoke — heic_boxes` also passes.
- **Seeds:** 57 files in `fuzz/seeds/heic_boxes/`. `git diff --name-status origin/main...HEAD -- fuzz/seeds` shows 57 `A`, all `heic_boxes`, and 0 other seed paths. Nothing is under `fuzz/seeds/audit`. `heic_boxes_seeds_are_the_builders_byte_for_byte` passes.

#### 5. Caps and bounds

- **The four cap-removal mutants** (`false && <cond>`, scratch clone) each fail `caps_at_the_edge`:

  | cap | fails at | assertion |
  |---|---|---|
  | boxes | `:1378` | `65537` vs `65536` |
  | items | `:1410` | `[]` vs `[TooManyItems { limit: 65536 }]` |
  | extents | `:1471` | the same |
  | issues | `:1499` | `1029` vs `1025` |

  These are the same as the build handback's numbers.
- **Stress** (release probe, `/usr/bin/time -l`):

  | input | parse time | peak RSS | result |
  |---|---|---|---|
  | 16 MiB of 8-byte boxes, top level | 1.3 ms | 24.9 MB | `TooManyBoxes` at 65,536 |
  | 16 MiB of 8-byte boxes, in `ipco` | 2.5 ms | 25.5 MB | `TooManyBoxes` |
  | 16 MiB of 8-byte `infe` | 0.06 ms | 18.9 MB | `TooManyIssues` at 1,025 |
  | 16 MiB of 14-byte `iref` children | 1.5 ms | 30.3 MB | `TooManyBoxes` |
  | `iloc` 65,535 items, all sizes 0 (393 KB) | 2.6 ms | 17.8 MB | see punch 3 |
  | `iloc` v2, count 2^32−1, 65,535 zero-size extents per item (1 KB) | 0.5 ms | 6.0 MB | `TooManyItems` at extent 65,537 |
  | `largesize` 2^64−1 at top level, in `meta` and in `ipco` | about 5 µs | 1.7 MB | one `Truncated { len: 18446744073709551615 }`, no overflow |

  Peak RSS includes the 16 MiB input itself. Time and memory stay linear and capped.

#### 6. Mutants on the walker

All were run on the scratch clone with `cargo test --release --test heic_walk`. Each fails a named test:

| mutant | named failing tests |
|---|---|
| `m1` `size` 0 means zero | `largesize_size_zero_and_uuid_headers` (`:332`) |
| `m2` `iloc` v2 item ID read as u16 | `iloc_field_matrix` (`:1060`), `iloc_offset_size_zero_and_other_variants_are_recorded` (`:976`), `caps_at_the_edge` |
| `m3` construction method from the high nibble | `iloc_construction_method_and_data_reference_are_recorded` (`:1100`, `(0,7)` vs `(2,7)`), `extent_bounds_method_0_1_2` (`:1240`) |
| `m4` extent bound `end < limit` (off by one at EOF) | `extent_bounds_method_0_1_2` and 13 more, including `bare_sips_file_walks_clean` |
| `m5` the second `meta` ignored | `two_metas_both_parsed` (`:615`, 1 vs 2) |
| `m6` `ItemCountMismatch` never raised | `iinf_count_mismatch` (`:669`) |
| `m7` (extra) v0 honours the index nibble | `bad_iloc_field_sizes` (`:1127`) |
| `m8` (extra) last `idat` wins | `pitm_hdlr_and_idat_are_read` (`:1028`) |
| `m9` (extra) bad size measured against 8, not the header | `headers_that_do_not_fit_or_are_too_small` (`:379`) |
| `m10` (extra) `infe` duplicates never flagged | `duplicate_item_both_recorded` (`:876`) |

#### 7. Wiring and docs

- **`Error`:** the 12 variants each have `Display` and the fields the build handback lists: box type where one exists, offset, declared and found.
- **Index tables:** all three exhaustive tables (`src/jpeg/metadata.rs`, `src/jpeg/mod.rs`, `src/tiff/mod.rs`) have all 12, at indices 47 to 58.
- **README:** "thirteen fuzz targets" with `heic_boxes`, and the HEIC container line. CHANGELOG `[Unreleased] → Added` has the HEIC entry.
- **Target lists:** CI's matrix, `app.just` (`fuzz-smoke` list and comment) and `fuzz/Cargo.toml` `[[bin]]` all include `heic_boxes`.
- **Locks and dependencies:** `fuzz/Cargo.lock` has no diff against `origin/main`. Root `[dependencies]` is empty.
- **DEC-025 matches the code,** except clarifications 2 and 5 (`idat`), which match the code but not the oracle (punch 1 and 2).
- **`just decisions-audit --changed`:** advisory only, nothing new.

#### 8. Gates at the tip (`d7782fcd`, the worktree, 1.90.0, `~/.cargo/bin` first)

- `just lint`: exit 0. `just lint-fuzz`: exit 0, and `git status --porcelain` is empty afterwards.
- `cargo fmt --all -- --check`: exit 0. `cargo +stable clippy --all-targets -- -D warnings`: exit 0.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0; **2,041 passed, 0 failed, 28 ignored** (summed over every `test result` line), **0 `SKIP`** lines
- `just validate`: exit 0 ("60 artifact(s) ... valid required front-matter; 266 artifact(s) ... parse")
- `gh pr checks 105`: on head `d7782fcd`, 28 pass and 1 pending at hand-back (`rust / test (with pinned ExifTool, oracle REQUIRED)`), the same suite that passed locally above. `git status` was clean after every gate

### Cost self-report

- **Tokens (total):** null. A delegated verifier has no token meter; the orchestrator records it from the harness task-notification `<usage>`.
- **Estimated USD:** null
- **Duration (minutes):** about 60, estimated
- **Source of the number:** none available in-session

### Drift and new artifacts

- **New decisions emitted:** none. DEC-025 clarifications 2 and 5 need rewording (punch 1 and 2).
- **Deviations from spec:** none beyond those the build listed. The punch items are deviations from the oracle, not from the spec text.
- **Follow-up work identified:**
  - SPEC-061 should take "last `idat`" and "later `iloc` entry" as its resolution rules.
  - SPEC-062 should carry the `uuid`-before-`meta` and multi-`idat` shapes as parity fixtures.
  - SPEC-063 must not gate on `hdlr == pict` (ExifTool reads a `vide` handler).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The handoff named clarification 5 as the place to look. The `uuid` loss came from placing each hostile box **before** `meta` instead of at the end, where the committed test puts it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — "A hostile header is measured before the metadata it could hide, not only after it" is the general form. Every build-time clarification that ends a walk should be measured against ExifTool before it is written into a DEC, because the independent model is written from the same DEC and shares its blind spots.

3. **If you did this task again, what would you do differently?**
   — Build the shape set as a placement matrix (each hostile box before `meta`, inside `meta` and after `mdat`) from the start, instead of discovering the placement effect from one case.
