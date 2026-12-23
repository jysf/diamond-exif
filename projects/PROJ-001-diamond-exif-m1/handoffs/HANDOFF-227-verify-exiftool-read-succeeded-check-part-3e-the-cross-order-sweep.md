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
  id: HANDOFF-227
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-23
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-080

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: spec/exiftool-absence-judges-3e
  pr: 127
  completed_at: 2026-12-23         # YYYY-MM-DD
  notes: "tokens_total and duration_minutes are null: the orchestrator records both from the agent result."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-227: ExifTool read-succeeded check, part 3e: the cross-order sweep (SPEC-080) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-080 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec, not against the builder's account of it. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges-3e`, PR jysf/diamond-exif#127.
  Do not commit code. Write only this handoff's Handback section and its
  `handback:` front matter, then commit and push that alone.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-080-exiftool-read-succeeded-check-part-3e-the-cross-order-sweep.md`.
     Its "Measured at design", "The rule" and Acceptance Criteria are what
     you verify;
  3. the diff: `git diff 60026850..HEAD` (the design commit is
     `60026850`; the code is in `tests/exif_block_order_sweep_live.rs`);
  4. the build handback in
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-226-build-exiftool-read-succeeded-check-part-3e-the-cross-order-sweep.md`,
     as a claim to check, not as evidence.

## What to check

1. **Every file is checked and counted.** Find every ExifTool run in the
   file (grep, not the handback), and every use of `parse_json` and
   `read_all`. Show that each file the sweep and `rule_cases` read goes
   through `check_reading`, and that the counts (112,896 with 180 `DNG`;
   1,248) are computed from what was written, not typed in, except the
   pinned 180.
2. **The rule matches the spec.**
   - The reading is taken before the `File:` keys are dropped.
   - The keys are matched by whole key text.
   - `expected_type` is the measured rule.
   - The tag maps and every comparison are unchanged.
   - Check it against real ExifTool 13.55 output that you produce yourself.
     Include at least: a text file, an empty file and a 4-byte `MM\0*` file
     named `.tif`; a real one-entry source; and a 0xC612 source of type 2
     whose value starts with a NUL.
3. **The red tests are honest.** In a scratch worktree, plant each fault the
   spec's Red proofs list gives, one at a time. Show which tests go red, at
   which assertion, and that each trips only its own check. Add at least one
   realistic fault of your own, for example a reading taken after the
   `retain`, or a fallback path in `read_all` that drops readings.
4. **Guards kept.** Every ExifTool run still goes through `exiftool_json`
   and `json_text`, then `parse_json`. Show that
   `json_text_refuses_a_non_utf8_byte` still guards the path: a lossy
   decode in `json_text`'s use must turn it red. Grep for any function the
   diff stopped calling (the lesson `a-refactor-keeps-its-call-sites-guards`,
   from SPEC-079).
5. **Nothing else moves.** Compare the printed lines before (`60026850`) and
   after. Check that no table, pin, shape, judge or tolerance changed, and
   that `src/` and `tests/oracle-fixtures` are untouched.
6. **Gates, your own runs on HEAD.**
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 0 failed and
     0 SKIP lines;
   - `just lint`, `cargo +stable clippy --all-targets -- -D warnings`,
     `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`.
7. **Text.** The CHANGELOG entry, the module doc and the comments match the
   code.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and put
  an alarm on every call.
- The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
  Plant faults only in a scratch worktree under
  `/private/tmp/claude-501/spec080-verify/` (`git worktree add --detach`),
  and remove it when done. Use absolute paths, and never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- The full suite takes about 12 minutes; run it in the background.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`,
   `basis: agent-result`, `branch`, `pr: 127` and `completed_at`. Set
   `tokens_total` and `duration_minutes` to `null`, with a note that the
   orchestrator records both.
2. Fill the Handback section below: the verdict first, then the evidence
   for each check above, the cost self-report, drift and the reflection.
3. Commit only this handoff, and push.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges-3e`, jysf/diamond-exif#127
- **Completed at:** 2026-12-23
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ APPROVED (at `58c982f2`)

**1. Every file is checked and counted (AC1).** A grep of
`tests/exif_block_order_sweep_live.rs` finds two ExifTool runners:
`exiftool_json` (`:390`, the only per-file run) and `exiftool_listx` (the
`-listx` table document, not a file read; unchanged). `parse_json` is called
only in `read_all` (`:451` batch, `:461` per-file fallback), plus the unit
tests. `read_all` is called by the sweep (`:579`), `rule_cases` (`:825`) and
`try_read` (`:945`). Each of the three calls `check_reading` for every file
it names (`:594`, `:838`, `:952`), and a missing reading is a
`check_read: no reading for` failure. `checked` is counted per file written
(`be` and `le` of each pair; `src` and `out` of each case) and asserted equal
to `pairs.len() * 2` (`:633`) and `cases.len() * 2` (`:883`). The `DNG`
count comes from `expected_type` over the stored values, and only the 180 is
pinned (`:640`). My run at HEAD printed
`read check: 112896 files read as their expected type with no error (180 DNG)`
and `rule cases read check: 1248 files read as TIF with no error`.

**2. The rule matches the spec.** `Reading` is built (`:295`) before the
`retain` (`:301`), from `obj.get("File:FileTypeExtension")` and
`obj.get("ExifTool:Error")`, so keys are matched by their whole text and
values are never searched. `expected_type` (`:352`) is the measured rule:
0xC612, ifd 0 or 1, and not type 2 starting with a NUL. The tag maps,
`differences` and the rule-case comparison are unchanged in the diff. I ran
my own ExifTool 13.55 probes (`-j -n -b -a -G1 -u`, alarmed, no `-m`), then
put the same files through `try_read` with a temporary scratch test:

| File (named `.tif`) | ExifTool type / error | `try_read` |
|---|---|---|
| text | `"TXT"` / - | Err, names `"TXT"` |
| empty | - / `"File is empty"` | Err, names the error |
| 4 bytes `MM\0*` | - / `"File format error"` | Err, names the error |
| one-entry IFD0 0x0131 `abc` | `"TIF"` | Ok(1), expected TIF |
| Exif 0xC612 type 2 `\0\x02\0\x02` | `"TIF"` (DNGVersion `""`) | Ok(1), `expected_type` gives TIF |
| Exif 0xC612 type 2 `1.4\0` | `"DNG"` | Ok(1), `expected_type` gives DNG |
| Exif 0xC612 type 1 `1 4 0 0` | `"DNG"` | Ok(1), `expected_type` gives DNG |

**3. The red tests are honest.** Each fault was planted alone in a scratch
worktree (`git worktree add --detach`, now removed), and the file was run
under `DIAMOND_EXIF_REQUIRE_ORACLE=1`:

| Fault | Red (assertion) |
|---|---|
| type comparison → `true` | `read_check_fails_a_wrong_type` (:985), `_fails_a_missing_type` (:994), `red_read_plain_text_fails` (:1073), `red_read_wrong_expected_type_fails` (:1099) |
| absent type counts as a match | `read_check_fails_a_missing_type` only |
| error check → `true` | `read_check_fails_an_error` only |
| `expected_type` always TIF | `read_check_expected_type_follows_dngversion` (:1042); sweep `180 problems` (:630) |
| NUL exception dropped | unit test (:1045); sweep `12 problems` (:630) |
| sweep skips one file | sweep count (:636), 112895 vs 112896 |
| rule cases skip one file | rule-case count (:884), 1247 vs 1248 |
| sweep count − 1 | sweep count (:635) |
| rule-case count − 1 | rule-case count (:883) |
| 180 → 179 | `files expected DNG` (:640) |
| *own:* reading taken after the `retain` | 8 red: every passing read check, the control, both red tests and the sweep, each with `read as type -` |
| *own:* fallback forced and readings dropped | all three `red_read_*` red, with `check_read: no reading for …` (a dropped reading fails loudly) |
| *own:* fallback forced, readings kept | control green (the fallback plumbing works) |
| *own:* `json_text` made lossy | `json_text_refuses_a_non_utf8_byte` (:933) |

Each fault trips only its own check. The overlaps are inherent: an absent
type is also a type mismatch, and the sweep catches a wrong `expected_type`
at `problems` before the 180 count, which has its own proof.

**4. Guards kept.** Both `read_all` paths still use
`exiftool_json` → `json_text` (`:413`) → the complete-array check →
`parse_json`. Nothing decodes output inline. The diff stops calling no
function: `parse_json(&text)` keeps both call sites, and only the
destructuring changed.

**5. Nothing else moves (AC4).** Before (`60026850`) and after (`58c982f2`),
the old printed lines are identical, and HEAD only adds the two read-check
lines:
- `sweep: 1176 keys, 56448 pairs (112896 files); 1544 pairs differ; sensitive set 724 triples (Exif 356, Interop 356, GPS 12); less rule cases 710 (Exif 351, Interop 351, GPS 8); table 782 triples, of which 72 not seen by the sweep`
- `sensitive but never converted, by the plan's own omissions or refusal: []`
- `rule cases: 14 places, 624 cases (624 pairs: source and placed output); 0 differ`

Before: 18 passed, 1 ignored, 36.56 s. After: 30 passed, 1 ignored,
39.69 s. `git diff 60026850..HEAD` touches only the test file, `CHANGELOG.md`
and project docs. `src/`, `tests/oracle-fixtures` and `fuzz/` are untouched.
No table, pin, shape, judge or tolerance changed.

**6. Gates (my runs on `58c982f2`).**
`DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` passed: 2483
passed, 0 failed, 35 ignored, 0 SKIP lines. `just lint`,
`cargo +stable clippy --all-targets -- -D warnings`,
`RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` (81
artifacts) also passed.

**7. Text.** The module doc paragraph, the `parse_json`, `check_reading` and
`expected_type` comments (the latter cites DNGVersion and the 180/12
counts), and the CHANGELOG entry all match the code and the measured counts.

**Non-blocking observations (no fix required for this spec):**
- In both runs, `checked += 1` comes before the reading lookup. A fault that
  skipped only the `check_reading` call, and not the loop iteration, would
  keep the count. No test can catch that today, because every file passes,
  so the count proves iterations, not calls. That meets the spec as written.
  A future hardening could count inside the lookup's `Some` arm.
- Pre-existing, not changed here: `json_text_refuses_a_non_utf8_byte` tests
  the helper, not its call site. Replacing `json_text(&out.stdout)?` at
  `:413` with `String::from_utf8_lossy` stays green. That call site is
  guarded only by review and grep, as the SPEC-079 lesson says.

### Cost self-report

- **Tokens (total):** null; the orchestrator records it from the agent result
- **Estimated USD:** null
- **Duration (minutes):** null; the orchestrator records it
- **Source of the number:** harness report (the orchestrator's agent result)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none found. The builder's listed deviations
  (type aliases, `TIF`/`DNG` consts, check failures carried in `missing` with
  their own prefix) are within the spec.
- **Follow-up work identified:** optional, a call-site guard for
  `json_text` in `exiftool_json`. That is a pre-existing gap, so it is not
  STAGE-021 3e scope.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — "Skip one file" in the red proofs could mean skipping the iteration
   (count goes red) or only the call (nothing can go red). I tested the
   first and noted the second.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Script every fault with one runner from the start, as I did, and
   reuse a single scratch target dir for the before and after runs.
