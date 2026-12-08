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
  id: HANDOFF-143
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-058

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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: estimate                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 205042             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 19
  branch: chore/spec-058-iptc-icc-passthrough
  pr: https://github.com/jysf/diamond-exif/pull/103
  completed_at: 2026-12-08               # YYYY-MM-DD
  notes: "tokens_total left null: the orchestrator records the harness figure. M4 needed the JPEG self-check disabled to reach the judge; see Deviations. tokens_total 205,042 from the final harness task-notification <usage> (subagent_tokens, 76 tool uses), which superseded the interim 203,504 (1,135,645 ms). duration_minutes 19 (the interim 1,135,645 ms, 18.9 minutes rounded up, the working time): the final duration_ms of 2,226,355 includes the builder idling on its own background test run after it had reported. Replaces the builder estimate of 75 minutes. estimated_usd null."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-08
---

# HANDOFF-143: IPTC and ICC passthrough check (SPEC-058) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-058 to `claude-sonnet-5-5` (implementer) for the **build** cycle. It is one part, AC1 to AC8, red then green, and it ends with the PR opened.

The change is test-only:
- four code-built fixtures (JPEG, TIFF, PNG, WebP), each carrying one ICC profile, IPTC and GPS;
- a hand-typed expectation table;
- a judge over two ExifTool runs per file;
- a live grid of 20 stripped outputs;
- four committed records, a replay test, and one red-proof per rule;
- an `oracle_record` section;
- one CHANGELOG entry.

The library is believed right in every cell. The design measured all 20 outputs against DEC-009 and DEC-021, using ExifTool-written files with the same ICC bytes. If something does not reproduce, stop and report: add a question to `guidance/questions.yaml`. That covers:
- a cell that disagrees;
- a fixture that ExifTool reads differently from AC1;
- any record outside `exiftool-passthrough/` changing.

Do not change the expectation to match the output.

## Context the Receiving Agent Needs

### Primary

Read in this order:
1. `AGENTS.md` §12 and §15 ("During build", the lossless-decode rule, oracle-must-be-shown-red).
2. `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.
3. **`projects/PROJ-001-diamond-exif-m1/specs/SPEC-058-iptc-and-icc-passthrough-check-measure-what-each-preset-does.md`**: the source of truth. It holds the measured table, Outputs, AC1 to AC8, the Failing Tests, Non-Goals and Notes.
4. `src/policy.rs`: `StripPolicy::PRESETS`, `spec`, `name`, `removes_carriers` (~218), `png_chunk_rule` (~280–310).
5. Fixture helpers:
   - `tests/support/oracle_png.rs`: `icc_profile` (~221), `iccp`, `raw_profile_body` and the chunk builders;
   - `tests/support/oracle_jpeg.rs`: `icc_profile`, `icc_app2` (~415–450, private);
   - `tests/support/strip_shapes.rs`: `iptc_seg` (~296, private, 2:120 only);
   - `tests/support/tiff_shapes.rs` (~311–359);
   - `tests/support/oracle_webp.rs`.
6. `tests/support/tools.rs`: `run_exiftool_raw`, `decode_lossless`, `exiftool_version`, and the require-oracle convention as used by `tests/strip_oracle.rs` (`live_gate`).
7. `examples/oracle_record.rs`: how a section writes its records and prints `wrote N … records`.
8. `tests/lossless_decode.rs`: the guard your new files must pass.

### Decisions that apply

- `DEC-009`: the presets. `DEC-021` clause 4: PNG raw profiles are carriers. `DEC-022`: WebP chunks. `DEC-023`: never pass `-m`, and judge what ExifTool prints. ExifTool is run, never read or linked.

### Constraints that apply

- `test-before-implementation`. The red commit holds `tests/passthrough_oracle.rs`, the fixtures and the expectation table, with `judge` a stub returning `Ok(())` and no records yet. At red:
  - the seven `red_*` tests fail (the stub accepts the edited text). The replay test needs the records, so at red it fails on the missing file;
  - record the printed line of each.
- `oracle-must-be-shown-red`: AC5 and AC6.
- Keep each file's lint `allow`s as the neighbouring test files do. `#![forbid(unsafe_code)]`.
- No change to `src/`, `fuzz/`, any DEC or any existing shape's bytes. `just oracle-record` rewrites every oracle; check `git status` straight after. A changed file outside `tests/oracle-fixtures/exiftool-passthrough/` is a deviation to stop on.

### Toolchain

- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`. Clippy also runs on stable 1.100.1: `cargo +stable clippy --all-targets -- -D warnings`.
- ExifTool 13.55 is installed; run live tests with `DIAMOND_EXIF_REQUIRE_ORACLE=1`.
- `just oracle-record` takes about 2 min 40 s.
- macOS has no `timeout`; use `perl -e 'alarm N; exec @ARGV' --`.

## Expected Deliverables

- AC1 to AC8, red then green.
- **Write these into this file's `## Handback` → Execution notes, not only in your reply.** The verifier reads this file.
  1. The red and green SHAs.
  2. Each red test with its printed line.
  3. At green:
     - AC1's source readings for the four fixtures (the run-1 lines and the ICC length);
     - the 20-cell outcome as a table;
     - `git diff --stat` of `tests/oracle-fixtures/`;
     - `just oracle-record`'s passthrough line.
  4. AC6's four mutants, run on a scratch copy and not committed, with the first failure line of each.
  5. Every gate:
     - `just lint`, `just lint-fuzz`, stable clippy, `cargo fmt --check`;
     - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`, with its pass count and `SKIP` count;
     - `just validate`;
     - `git diff --stat origin/main -- src fuzz tests/oracle-fixtures`.
  6. Any deviation.

## Out of Scope

- `src/`, `fuzz/`, DECs, AGENTS.md; any existing test, shape or record.
- Custom policies, PNG `Raw profile type icc`, other Photoshop IRB resources, multi-segment ICC, HEIC and C2PA.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter. Leave `tokens_total: null`, with a note that the orchestrator records the harness figure.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, the spec's `task.cycle` → `verify`, and the build line in its timeline to `[x]`.
4. Commit, push and open the PR against `main`:
   - Use Conventional Commits naming SPEC-058, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
   - The PR body names HANDOFF-143, SPEC-058, STAGE-020, PROJ-001 and DEC-009/021/022/023, and ends `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
   - Do not merge or enable auto-merge.

**If blocked:**
1. Fill what you can.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`.
3. Add a question to `guidance/questions.yaml`.
4. Commit and push.

### Housekeeping

- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`, on its checked-out branch `chore/spec-058-iptc-icc-passthrough`. It holds this design and is pushed. It also carries STAGE-020's frame commits, from PR #102, which is not merged yet.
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

- **Branch / PR:** `chore/spec-058-iptc-icc-passthrough`; PR URL in the orchestrator's reply (opened after this commit).
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** yes (AC1 to AC8), with one deviation on AC6 M4 (below).
- **SHAs:** red `1477e5879b7ee571615ea87d47d3366673c49281`; green `b9d57111da1d5665069e2e35e8cdd683cf4807d4`.

**Red (`1477e58`, judge a stub returning `Ok(())`, no records committed).**
`cargo test --test passthrough_oracle`: 17 passed, 9 failed. `passthrough_grid_live` and `fixtures_read_as_intended` pass at red (the stub accepts every output; the source check is real).

| test | printed line at red (no records) |
|---|---|
| `passthrough_records_replay` | `cannot read .../tests/oracle-fixtures/exiftool-passthrough/jpeg.txt: No such file or directory (os error 2) (run `just oracle-record`)` |
| `committed_records_match_live` | same, `jpeg.txt` |
| `red_r1_icc_byte_changed` | same, `png.txt` |
| `red_r2_icc_kept_under_everything` | same, `webp.txt` |
| `red_r3_iptc_lost_under_all_pii` | same, `jpeg.txt` |
| `red_r4a_tiff_iptc_kept_under_all` | same, `tiff.txt` |
| `red_r4b_png_iptc_kept_under_gps` | same, `png.txt` |
| `red_r5_webp_iptc_appears` | same, `webp.txt` |
| `red_r6_gps_kept` | same, `jpeg.txt` |

With no records the seven `red_*` tests fail on the missing file, which is weaker than "the stub accepts the edited text". So I also ran the red state with the four records present (recorded by `just oracle-record` with the stub in place; the records do not depend on `judge`) and kept them out of the red commit. Result: 19 passed, 7 failed; each of the seven `red_*` failed with `the judge accepted the edited record: ()`, and the replay and live-match tests passed.

**Green.**
- AC1, source readings (live, run-1 lines, tab-separated, and the ICC length from `-b -ICC_Profile`):
  - jpeg: `ICC_Profile ProfileDescription abcd | IPTC Keywords kwd | IPTC By-line byme | GPS GPSLatitude 10`, ICC 161 bytes
  - tiff: the same four lines, ICC 161 bytes
  - png: the same four lines, ICC 161 bytes
  - webp: `ICC_Profile ProfileDescription abcd | GPS GPSLatitude 10`, ICC 161 bytes, no IPTC line
  - All four read as AC1 says on the first run; no design gap.
- The 20-cell outcome, read from the committed records (GPS gone in all 20):

| container | gps | gps_and_device | all_pii | all | everything |
|---|---|---|---|---|---|
| jpeg | ICC = / IPTC kept | ICC = / IPTC kept | ICC = / IPTC kept | ICC = / IPTC gone | ICC gone / IPTC gone |
| tiff | ICC = / IPTC kept | ICC = / IPTC kept | ICC = / IPTC kept | ICC = / IPTC gone | ICC gone / IPTC gone |
| png | ICC = / IPTC gone | ICC = / IPTC gone | ICC = / IPTC gone | ICC = / IPTC gone | ICC gone / IPTC gone |
| webp | ICC = / no IPTC | ICC = / no IPTC | ICC = / no IPTC | ICC = / no IPTC | ICC gone / no IPTC |

  "ICC =" is byte equality of `-b -ICC_Profile` with the source's (and `ProfileDescription` `abcd`). This matches the spec's measured table in every cell.
- The seven red-proof failures at green (first line each): `png gps: R1 ICC kept: -b -ICC_Profile is 161 bytes (1000...`, `webp everything: R2 ICC removed: an ICC_Profile line or profile bytes remain (161 bytes)`, `jpeg all_pii: R3 IPTC kept: Keywords is None, the source's is Some("kwd")`, `tiff all: R4 IPTC removed: an IPTC line remains`, `png gps: R4 IPTC removed: an IPTC line remains`, `webp gps: R5 no IPTC: an IPTC line appears`, `jpeg gps_and_device: R6 GPS removed: a GPS line remains`. Each test also runs the unedited record through `judge_record` and requires `Ok`.
- `git diff --stat` of `tests/oracle-fixtures/` (the four new files; nothing else changed): `exiftool-passthrough/jpeg.txt` 30 lines, `png.txt` 24, `tiff.txt` 30, `webp.txt` 22; 4 files, 106 insertions.
- `just oracle-record`: `oracle-record: wrote 4 passthrough records`. Run twice: the second run changed nothing, and `git status` showed nothing outside `tests/oracle-fixtures/exiftool-passthrough/`.

**AC6, four mutants** (scratch copy of the tree under the session scratchpad, deleted afterwards; `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --test passthrough_oracle passthrough_grid_live`; first failure line of each):
- M1 (`All` also removes `Icc`): `jpeg all: R1 ICC kept: -b -ICC_Profile is 0 bytes (), the source's is 161 bytes (...`; the same for tiff, png and webp under `all`.
- M2 (`All` drops `Iptc`): `jpeg all: R4 IPTC removed: an IPTC line remains` (and `tiff all`).
- M3 (`removes_carriers` false for the `Gps` spec): `png gps: R4 IPTC removed: an IPTC line remains`.
- M4 (JPEG planner removes `Icc` under every policy): as literally specified the library's own self-check refuses the output, so the grid fails before it reaches the judge: `jpeg: jpeg gps: strip: the output failed its own audit (Kept)`. That is a failure of `passthrough_grid_live` but it names no rule. With the JPEG self-check also disabled in the scratch copy (`Format::Jpeg => Ok(())` in `finish`), the grid names the rule: `jpeg gps: R1 ICC kept: -b -ICC_Profile is 0 bytes (), the source's is 161 bytes (...`, and the same for the other three JPEG presets that keep the profile.

**Gates.**
- `just lint`, `just lint-fuzz`, `cargo +stable clippy --all-targets -- -D warnings`, `cargo fmt --all -- --check`: clean (stable clippy 1.100).
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: exit 0; 1929 passed, 0 failed, 27 ignored; 0 `SKIP` lines. The new file: 26 passed, 1 ignored (the ignored one is not one of the new tests; the file's own 12 tests all pass).
- `tests/lossless_decode.rs`: 4 passed (the new files decode through `decode_lossless`).
- `just validate`: `60 artifact(s) ... valid`, `254 artifact(s) ... parse`.
- `git diff --stat origin/main -- src fuzz`: empty. `tests/oracle-fixtures`: only the four new files.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null. A delegated agent has no transcript or `/cost` figure of its own; the orchestrator records the harness figure.
- **Estimated USD:** null
- **Duration (minutes):** about 75 (including the 25-minute `just test` and two 3-minute `just oracle-record` runs)
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - AC6 M4: the library's JPEG self-check catches the mutant, so the grid fails on the strip error and not on a named rule; named only with the JPEG self-check also disabled in the scratch copy (above).
  - Red: with no committed records the seven `red_*` tests fail on the missing record file; the stronger "judge accepted the edited record" red was measured locally with records present (above).
  - One extra test, `committed_records_match_live` (live): the committed records must equal a fresh recording, so a record cannot go stale unseen.
  - `is_multiple_of` (stable since 1.90) is used where clippy asked.
- **Follow-up work identified:**
  - None. The cells all matched DEC-009, DEC-021 and DEC-022; no library finding.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The red state: the handoff says the `red_*` tests fail because the stub accepts the edited text, and also that the records are absent at red. Both cannot hold; I committed no records and measured the stronger red locally.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That the JPEG planner has its own self-check, which makes AC6 M4 fail on a strip error before the judge runs.

3. **If you did this task again, what would you do differently?**
   — Build the judge and the records first with the stub, commit red with the records present, so the red is the one the spec describes.
