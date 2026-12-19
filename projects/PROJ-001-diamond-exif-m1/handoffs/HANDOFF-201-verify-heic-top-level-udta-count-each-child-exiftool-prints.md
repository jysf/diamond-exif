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
  id: HANDOFF-201
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-19
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-070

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
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 60
  branch: spec/heic-udta
  pr: 117
  completed_at: 2026-12-19         # YYYY-MM-DD
  notes: "Verify round 1 ran as a subagent; its harness reports no token count to the agent, so tokens_total is null and the orchestrator records it from the task notification. Duration is the agent's estimate."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-201: HEIC top-level udta: count each child ExifTool prints (SPEC-070) (verify, round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-070 to an independent
`claude-opus-5-5` (verifier) for **verify round 1**. You did not design or
build it. Check every claim against git, disk and ExifTool yourself. You make no
code changes. You return exactly one verdict.

- **PR #117**, branch `spec/heic-udta`, from `origin/main` `0ecc8efa`.
- **Commits:**
  - design `f0334f4b`, advance `1beef54e`;
  - red `53b287a3`;
  - library `ebb6d612`, green `44c2dc18`;
  - handback `61ad00b2`;
  - build cost `b2e496ae`;
  - build deviations recorded in the spec, `c510ca41`.

  The verify-handoff commit is on top.
- **Read first:**
  1. `AGENTS.md`.
  2. The whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-070-heic-top-level-udta-count-each-child-exiftool-prints.md`.
     Judge against its "Measured at design", "The rule", the fixture table,
     "The judge", "Changed at build", AC1–AC7 and Failing Tests.
  3. The build handoff HANDOFF-200 and its `## Handback`.
  4. `tests/support/heic_udta_shapes.rs` and `tests/heic_udta_oracle.rs`.

## What to check

1. **The rule in the code.** Read `src/heic/walk.rs` (`Ctx::TopUdta`, the two
   new `dispatch` arms, `pop`) against "The rule", clauses 1–3:
   - every top-level `udta` is entered, wherever it sits;
   - a child is counted unless its type is `uuid` or its payload is empty;
   - nothing is entered, decoded or located inside a child;
   - a `udta` anywhere else is unchanged (SPEC-067's rule);
   - a bad child ends the `udta` but not the top-level walk.

   Confirm that only `get` and checked arithmetic are used.
2. **AC1, the reader.** For all 40 rows:
   - the counted types and their offsets, where the expected offsets come from
     the test's own construction arithmetic and not from the reader;
   - `unread_boxes()`;
   - nothing located;
   - the named issue on Z, AA and AC;
   - the walk going on after the `udta`.
3. **AC2, the oracle and the record.**
   - `git diff 0ecc8efa HEAD --stat -- tests/oracle-fixtures` must be new
     files only.
   - Run `just oracle-record` in a clean clone, and confirm `git status` stays
     empty.
   - Compare each of the 40 sections with the spec's ExifTool column, row by
     row.
   - Write the fixtures out from `heic_udta_shapes` with a throw-away test,
     and run ExifTool yourself on at least A, E, H, K, Q, Z, AA, AC, AE, AI,
     AK, AL and AM.
4. **The judge.**
   - Read U1–U4 against "The judge". Both the replay and the live path must run
     every check, including U3's control check.
   - Run each of the 8 red tests yourself. Each must fail naming its check and
     its fixture.
   - Make one red edit of your own per check, different from the builder's.
     Suggestions:
     - U1: a `[FLIR]` name of another shape;
     - U2: swap the order of V's two lines;
     - U3: a `[XMP-dc]` line on H;
     - U4: a warning moved from AA to AB.
5. **AC4, the audit.** Confirm A, V, S, P, Q, H, K and I give what AC4 says,
   from the test and from `exif-audit --json` on the written-out fixtures.
6. **AC5, the fuzz model.**
   - `fuzz/shared/heic_box_invariants.rs` must type rule 2 from the bytes,
     independently of the reader.
   - Re-run the builder's mutant (drop the empty-payload check), and make two
     of your own:
     - count a `uuid` child;
     - enter a nested `udta`.

     Each must go red.
7. **AC6, the seeds.**
   - Hash `fuzz/seeds/heic_boxes/udta-xyz` and `udta-mak-uuid-too`, and their
     `fuzz/seeds/audit/heic-` copies, against rows A and V.
   - `examples/fuzz_seeds.rs` must regenerate them unchanged.
   - Check that the two new `tests/oracle-fixtures/exiftool/heic-seed-udta-*.txt`
     files are what the existing HEIC seed oracle writes, and that a test reads
     them.
8. **The pins.** Read every changed assertion, in:
   - `tests/fuzz_layout.rs`, `audit_model.rs` and `policy_preview.rs`;
   - `heic_oracle.rs` (the seed count, and
     `seeds_and_sips_files_have_no_unread_boxes`);
   - `audit_heic_oracle.rs` (the new `LOCATES_MORE` pin `heic-seed-udta-xyz`);
   - `heic_metadata.rs` (the removed `"a top-level udta"` case, and the
     reworded SPEC-069 comment).

   Each must follow from the rule or from two added seeds, with nothing else
   removed or loosened. Rule on whether `heic-seed-udta-xyz` belongs in
   `LOCATES_MORE`, given how that list's doc defines it, or in another list.
9. **The builder's decided rules and deviations.**
   - The four rules the builder decided:
     - U1's literal `x`;
     - trimmed trailing spaces;
     - the controls' located block and region;
     - one issue name per row in U4.
   - The two deviations recorded under "Changed at build".

   Rule on each. Confirm that none makes us count less than ExifTool prints.
10. **Docs.**
    - The DEC-026 amendment states clauses 1–5 faithfully, D1–D4 included.
    - The "Measured to agree" clause is added.
    - The rustdoc in `walk.rs` and `metadata.rs`, the CHANGELOG and the README
      are accurate.
    - Check every claim about *where* something is counted or not against the
      code, for each place it names. Placement wording took three verify
      rounds on SPEC-069.
    - `decisions/INDEX.md` and `fuzz/Cargo.lock` are untouched.
11. **Gates at the tip:**
    - `just lint` and `just lint-fuzz` (the lockfile must stay unchanged);
    - `cargo fmt --check` and `cargo +stable clippy --all-targets -- -D warnings`;
    - `just lint-no-allow`, `just forbid-unsafe` and `just doc`;
    - `just mutation-oracle`;
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: report the pass
      count. It must show 0 failed and 0 `SKIP`; the builder reported 2351.
    - `just validate` and `just cost-audit`;
    - `just fuzz-smoke heic_boxes` and `just fuzz-smoke audit`, 60 s each;
    - `gh pr checks 117`.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS
  has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, and run every
  call under `alarm 30`.
- Put scratch work under `/private/tmp/claude-501/spec070-verify1/`, in a clean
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

Put the evidence for each check, and a ruling on each builder rule and
deviation, in this file's `## Handback`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `verdict`, `basis: agent-result`, `branch`, `pr: 117`
     and `completed_at`;
   - `tokens_total: null`, with a note that the orchestrator records it.
2. Fill `## Handback` with the verdict and the evidence.
3. Set both statuses to `completed`. Commit this file only, and push to
   `spec/heic-udta`. Do not advance the cycle; the architect does.
4. Reply with the verdict and a summary.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `spec/heic-udta`, PR #117 (https://github.com/jysf/diamond-exif/pull/117), verified at `89b55f17`.
- **Completed at:** 2026-12-19
- **All acceptance criteria met?** AC1 to AC6, yes. AC7, no: `cargo +stable clippy --all-targets -- -D warnings` fails, and so does the CI job `rust / clippy -D warnings` on PR #117 (P1). The behaviour is right. The punch list is one gate failure and three small accuracy fixes.
- **For `verify`:** ⚠ PUNCH LIST (4 items, all S).

**Scratch:** a clean clone at `/private/tmp/claude-501/spec070-verify1/repo`, plus a second clone `scratch` for throw-away tests and mutants. Each used its own `CARGO_TARGET_DIR`. `RUSTUP_TOOLCHAIN=1.90.0`. ExifTool 13.55, every call under `alarm 30`, never with `-m`. No code was changed on the branch. Every mutant was restored with `git checkout`, and `git status` was checked empty after each one.

### Punch list

- **P1 (S), gate. `tests/support/heic_udta_shapes.rs:657`:** stable clippy (1.100.1) fails with `clippy::question_mark` ("this block may be rewritten with the `?` operator"). The failing block is `type_of_name`'s `else if let Some(s) = name.strip_prefix("Unknown_") { … } else { return None; }`. The error shows up three times, once for each includer: `heic_udta_oracle`, `fuzz_seeds` and `oracle_record`. The PR's CI check `rust / clippy -D warnings` is red for the same reason (`cargo clippy --all-targets --all-features -- -D warnings`). `just lint` passes because it runs 1.90.0. **Fix:** make the last arm `else { let s = name.strip_prefix("Unknown_")?; … }`, or use an equivalent `?` form. Then re-run `cargo +stable clippy --all-targets --all-features -- -D warnings`.
- **P2 (S), doc accuracy, in two places:**
  - `src/heic/walk.rs:735`, D2: "(empty, too short, raw text, a length past the payload) … is counted here";
  - `decisions/DEC-026-…md:266`, D2: "(empty, two bytes, a zero length, raw text with no header, or a length past the payload) … we count it".

  Both say that a `©` atom with an **empty** payload is counted. It is not. Rule 2 never counts an empty payload: row U, `heic-udta-xyz-empty`, gives ours `[]`, and ExifTool also prints nothing for it, so U is an Agree row and not a D2 row. The spec's D2 names AG, AH, AI and AJ only. **Fix:** drop "empty" from both lists. The DEC can keep "a zero length", which is AG (a 4-byte header declaring length 0).
- **P3 (S), pin text. `tests/audit_heic_oracle.rs:372`:** the new `LOCATES_MORE` pin `heic-seed-udta-xyz` copies the `moov` pins' `why`: "ExifTool prints the position as QuickTime:UserData_xyz". For a top-level `udta`, ExifTool prints `[FLIR] UserData_xyz`. I measured this on the seed with `-G1` and with `-G0:1`. **Fix:** say `FLIR:UserData_xyz` (read through ExifTool's FLIR table, SPEC-070), and keep the rest. The list placement is right; see the ruling below.
- **P4 (S), red-proof strength. `tests/heic_udta_oracle.rs:248` (`red_u2_difference_closed`):**
  - **The mutant.** In `judge`, I disabled the "Difference … closed" check (`if false && their_types == *ours_types`). `red_u2_difference_closed` still passed.
  - **Why it passes.** Deleting AE's `Unknown_abcd` line also trips U2's "ExifTool side moved" line. `names(err, fixture, "U2")` matches that line instead.
  - **Why no record edit can show it red.** Given the other two U2 checks, the closed check can only fire when a row's two lists are equal. So it guards the hand-typed table, and no edit to the record can reach it on its own.

  **Fix:** have the test require the closed line itself. Assert `err.lines().any(|l| l.starts_with("heic-udta-empty-abcd-then-mak: U2 difference D1 closed"))`, which is red under my mutant and green today. If you want the check shown red alone, also judge a `Row` copy of AE whose `exiftool` equals its `ours`. The spec prescribed this test's edit, so this is a design gap that the build carried over, not a build fault.

### Evidence per check

1. **The rule in the code (`src/heic/walk.rs`):**
   - `Ctx::TopUdta` is added.
   - `(Ctx::Top, BoxKind::Udta)` → `enter_outside(Ctx::TopUdta, …)` covers every top-level `udta`, wherever it is (rows X and Y).
   - `(Ctx::TopUdta, _)` → `count_top_udta_child` runs `if raw.ty != *b"uuid" && !raw.payload.is_empty() { self.unread(raw.ty, raw.offset) }`. It does nothing else: no frame is pushed, and nothing is located or decoded.
   - `pop` lists `Ctx::TopUdta` with no end checks.
   - Every other `udta` still reaches `outside_child`, and `(Ctx::Udta, …)` is unchanged (SPEC-067).
   - A bad child goes through `frame`: `Past` gives `Truncated` and `BadSize` gives `BadBoxSize`, then `pop(early)` closes only the `udta` frame. The top-level cursor was already advanced past the `udta`, so the top-level walk goes on.
   - The new library code uses no indexing and no new arithmetic.
2. **AC1:**
   - `top_level_udta_children_are_counted_at_their_offsets` checks all 40 rows. It covers types in order, offsets, `unread_boxes()`, other issues, and blocks and regions equal to the base file. The controls locate exactly +1 block (AM) and +1 region (AN).
   - The offsets come from `udta_at` (`start + 8 + payload.len()`, using the builder's own `counted` flags) and from `at + 8` for AL. None is taken from the reader.
   - I hex-dumped A, V, Z, AA, AB, AK, AL and X: every byte matches the table, the prefix is `sips-bare.heic` (533 bytes), and the declared sizes are right (AB `largesize` 29, AA declares 200, AK and AL size 0).
   - `a_bad_child_ends_the_udta_and_the_walk_goes_on`: a `free` box after Z's and AA's `udta` is recorded at depth 0. For AC, the box list ends at `mdat`.
   - The named issue is `BadBoxSize` on Z and `Truncated` on AA and AC.
3. **AC2:**
   - `git diff 0ecc8efa HEAD --name-status -- tests/oracle-fixtures` shows three `A` lines only: the udta record and the two seed records.
   - `just oracle-record` in a clean clone exited 0, and `git status` stayed empty.
   - I wrote all 40 fixtures out with a throw-away test and ran ExifTool on **all 40**, not just the 13 asked for. Each section matched the record, trailing space trimmed. The record stores `\\xa9xyz` where ExifTool prints `\xa9xyz`: that is `decode_lossless`'s documented backslash doubling, the same on both paths.
   - Every section matches the spec's ExifTool column. Warnings appear on Z, AA and AC only. Decoded lines (`IFD0`, `GPS`, `Composite`, `XMP-dc`) appear on AM and AN only.
   - With `-a -G1 -s -u` alone, A, H, K, I, AI and AL print nothing outside `[FLIR]` beyond the base file.
4. **The judge:**
   - U1–U4 read as the spec says. The replay test and the live test both call `judge_record`, so both run every check, U3's control check included.
   - All 8 red tests pass, and each prints its check and its fixture. The output is in the Handback of HANDOFF-200 and I saw the same.
   - My own reds, each through `judge_record` on the edited full record with the reader's real ours, and each failing with its named fixture and check:
     - U1: `UserData_mak` → `Tag_mak`, and `Unknown_free` → `Unknown_fre`;
     - U2: V's two lines swapped ("ExifTool side moved", plus "the two sides disagree");
     - U3: a `[XMP-dc] Creator` line on H, and a `[FLIR]` line on control AN;
     - U4: AA's warning moved to AB (both AA and AB fail U4).
   - Mutant gap: P4.
5. **AC4:** `top_level_udta_audit_findings` passes. `exif-audit --json` on the written-out fixtures:
   - A: `unreadable`, clean false, `failed_blocks` 1, one finding `gps` at segment 19 (the `©xyz` box);
   - V: `camera_model` and `software`, 2;
   - S, P, Q: `ok`, clean, no finding;
   - H, K, I: one `other_segment` each, 1.
6. **AC5:** the model's `(Ctx::Top, b"udta")` and `(Ctx::TopUdta, t)` arms compute rule 2 from the model's own `header` and `payload`, with no call into `src/heic`. Three mutants, each red on `the_heic_box_fuzz_model_agrees_on_every_udta_fixture`:
   - the builder's, dropping `!payload.is_empty()`: "extraction issues differ … model [`©xyz` @541]";
   - mine, counting a `uuid`: model `[uuid @541]`;
   - mine, entering a nested `udta` as `Ctx::Udta`: "the walker disagrees with the independent model".

   A library mutant that counts a `uuid` in `walk.rs` turned the oracle (P, Q, R, V) and AC1 red.
7. **AC6:**
   - sha256 of `heic_boxes/udta-xyz`, `audit/heic-udta-xyz` and fixture A: all `58c98bad…ef30`.
   - sha256 of `udta-mak-uuid-too`, its `audit/heic-` copy and fixture V: all `7811e3cc…5582`.
   - `cargo run --example fuzz_seeds` left `git status` empty.
   - The two `exiftool/heic-seed-udta-*.txt` records are the 22-selector line, all `-`, and `oracle-record` reproduced them. `heic_oracle` replay reads them (seed count 230), and `audit_heic_oracle` reads `heic-seed-udta-xyz`.
8. **The pins:**
   - `fuzz_layout.rs` (three counts 228 → 230, `HEIC_SEEDS` plus two sorted names, the builder count `+ 3 + 2`), `audit_model.rs` and `policy_preview.rs` (228 → 230) are additions only.
   - In `heic_oracle.rs`, the seed count goes 228 → 230. A new `udta-` branch pins exact counts of 1 and 2, the `originals` branch still asserts 0 for every other seed, and `>= 200` is unchanged. So no existing seed started counting.
   - In `heic_metadata.rs`, the `"a top-level udta"` case is removed: A covers it with a count. The SPEC-069 comment is reworded and its assertion is unchanged.
   - Nothing else was removed or loosened.
   - **Ruling on `LOCATES_MORE`:** it belongs there. The list's module doc (lines 17–19) speaks only of XMP and ICC regions. But the list already holds the `gps` selector-gap pins (`heic-moov-xyz`, `heic-meco-xyz`, `heic-seed-outside-copyright-atoms`, …). All of them run in the same direction: the audit has the category and ExifTool's compared selectors print nothing. `READS_MORE` is the opposite direction. Fix the text (P3). The narrow module doc predates this spec; optional follow-up.
9. **The builder's rules and deviations** (none makes us count less than ExifTool prints):
   - **Literal `x`:** accept. It is needed to map `Unknown_x40xyz` → `@xyz`. A type that cannot be mapped fails U1 loudly; it is never miscounted silently.
   - **Trimmed trailing space:** accept. `split_line` still reads `Unknown_abcd :` (rows O, AE and AF), and the live and committed text are trimmed the same way.
   - **Controls' located block and region:** accept. It is a stronger pin and keeps the controls honest.
   - **One issue name per row in U4:** accept. It is stricter than the spec, so a second issue cannot hide.
   - **Deviation 1, U1's red example `Unknown_0x00001`:** accept. Under U1 the spec's `Unknown_0x0001` does map to 4 bytes (`0`, NUL, `0`, `1`), and `the_name_of_a_type` pins that.
   - **Deviation 2, trimmed empty values:** accept, the same as the trimmed-space rule.
10. **Docs:**
    - The DEC-026 amendment states clauses 1–5 and D1–D4 faithfully, except D2's "empty" (P2).
    - The "Measured to agree" clause is added.
    - `metadata.rs`, `mod.rs` and `error.rs` rustdoc and the CHANGELOG are accurate.
    - The README is accurate. Its "that ExifTool prints" is qualified by the parenthetical rule, and the CHANGELOG states D1–D4.
    - Placement claims check against the code: "wherever it is" (X, Y); not inside `free`/`skip`/`mdat` (the `(Ctx::Top, _) => {}` fallthrough); `moov`/`trak`/`mdia`/`meco`/`moof` unchanged.
    - `decisions/INDEX.md` and `fuzz/Cargo.lock` are untouched (empty diff since `0ecc8efa`).
11. **Gates at `89b55f17`:**
    - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 63 result blocks (62 binaries plus doctests), **2351 passed, 0 failed, 35 ignored, 0 `SKIP`**.
    - These all exit 0: `just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just validate`, `just cost-audit`.
    - `just mutation-oracle`: 38, 71, 46 and 47 passed, 0 failed.
    - `just fuzz-smoke heic_boxes`: 75,327 runs in 61 s, exit 0.
    - `just fuzz-smoke audit`: 168,822 runs in 61 s, exit 0.
    - **`cargo +stable clippy --all-targets -- -D warnings`: FAIL (P1).**
    - `gh pr checks 117`: `rust / clippy -D warnings` **fail**, the same lint. When I read it, the 20+ others had passed, and test, oracle-reproducible and MSRV were still pending.

### Cost self-report

- **Tokens (total):** null. This verify ran as a subagent, and its harness gives the agent no token count. The orchestrator records it from the task notification.
- **Estimated USD:** null
- **Duration (minutes):** about 60 (the agent's estimate)
- **Source of the number:** none available to the agent (harness report, via the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none found beyond the two the build recorded, both accepted above.
- **Follow-up work identified:**
  - Optional: widen `tests/audit_heic_oracle.rs`'s `LOCATES_MORE` module doc (lines 17–19) to the category selector gaps it already holds. This predates SPEC-070.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The red test the spec prescribed for U2's "closed" check cannot isolate that check (P4). That only showed up under a judge mutant.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The CI clippy job runs **stable** with `--all-features`, while `just lint` pins 1.90.0. A newer stable lint can fail CI while every local gate passes. The handoff did list the stable gate, which is how P1 was caught. The build handoff should list it too.

3. **If you did this task again, what would you do differently?**
   — Run `gh pr checks` and the stable clippy first. They are cheap, and they show a gate failure before the 12-minute suite.
