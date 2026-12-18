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
  id: HANDOFF-194
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-18
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-068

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
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 133133             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 14
  branch: chore/spec-068-c2pa-audit-seeds
  pr: 113
  completed_at: 2026-12-18         # YYYY-MM-DD
  notes: "Approved at 3ccaf1ee, no punch items; AC3 example and the budget-oracle table row are spec wording (fixed at ship). Recorded by the orchestrator from the final task-notification usage (superseding an interim 122151 / 638215 ms notice): subagent_tokens 133133, duration_ms 794178 (13.2 min, rounded up to 14)."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-18
---

# HANDOFF-194: C2PA audit fuzz seeds, one per container plus a split JPEG (SPEC-068) (verify, round 1)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-068 to an independent `claude-opus-5-5` (verifier) for **verify round 1**. You did not design or build it. Check every claim against git and disk yourself. You make no code changes, and you return exactly one verdict.

- **PR #113**, branch `chore/spec-068-c2pa-audit-seeds`, from `origin/main` `ec8715c6`. Design `d929e428`. Red `7ccb4dd2`, seeds and records `80b932a0`, re-pins `ca49487e`, handback `e95ad004`. The build cost record is on top.
- Read first: `AGENTS.md`; the spec (`projects/PROJ-001-diamond-exif-m1/specs/SPEC-068-*.md`: "Decided at design", the "Measured at design" table, AC1–AC6); the build handoff HANDOFF-193 and its handback; `tests/support/c2pa_shapes.rs`, `tests/support/inventory_corpus.rs`, `tests/support/inventory.rs` (how a region is compared).

## The builder's deviations (rule on each)

1. **AC3's red-proof as the spec wrote it does not go red.** The spec said to drop one `JUMDLabel` line from a new section and see the replay fail. The builder reports the replay stays green after dropping one or both `JUMDLabel` lines, and only the live tests go red. My reading at handover: the replay compares region *presence* (`inventory.rs` around line 363, `LibRegionKind::Jumbf | C2pa => RegionKind::Jumbf` into a set), so a section stays a JUMBF region while any `JUMBF` line remains. Check this. Then do the red-proof that should work: in a scratch copy, drop **every** `JUMBF` line of the `jpeg-c2pa` section of `seed-audit.txt` and of `audit-png-c2pa` in `png-webp.txt`, and show the replay fails naming the input. If it does, the spec's AC3 example is the error (S, wording at ship). If it does not, say what the new records actually guard.
2. **`budget_oracle::existing_records_and_seeds_are_byte_identical` gained 2 names, not 4,** because `check_dir` filters `png-*`/`webp-*`. Confirm the filter is pre-existing (at `ec8715c6`) and that the two PNG/WebP seeds are covered by some other pin.
3. **Further pins inside three of the 13 tests** (`distinct_inputs_are_counted_once...`: seed-audit 94→96, distinct 202→204, audit-only canonical shapes 13→15; `class_s_region_kinds_...`: distinct 202→204; `inventory_probe_control_run_is_clean_before_every_mutant`: keys 201→203). Confirm each follows from the four seeds and nothing was weakened. In particular, explain "audit-only canonical shapes 13→15".

## What to check

1. **AC1:** the four seeds are byte-identical to `c2pa_shapes::fixture("jpeg-c2pa" | "jpeg-split" | "png-c2pa" | "webp-c2pa")` (check yourself, for example by hashing both), and the new test asserts bytes and region names.
2. **AC2:** `git diff ec8715c6 HEAD -- tests/oracle-fixtures` is additions only in the two named files; `just oracle-record` leaves `git status` clean. Spot-check one new section against `exiftool -a -u -G1 -H -s` run by you.
3. **AC4:** every changed assertion in the six test files only follows from the four seeds; no assertion removed or weakened (read the diff of `ca49487e` line by line).
4. **AC5/AC6 gates at the tip:** `just lint`, `just lint-fuzz` (lockfile unchanged), `cargo fmt --check`, `cargo +stable clippy --all-targets -- -D warnings`, `just lint-no-allow`, `just forbid-unsafe`, `just doc`, `just mutation-oracle`, `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`), `just validate`, `just cost-audit`, `just fuzz-smoke audit` (60 s), `gh pr checks 113`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, every call under `alarm 30`.
- Scratch under `/private/tmp/claude-501/spec068-verify1/`, in a clean clone with its own `CARGO_TARGET_DIR`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Evidence per check and a ruling on each deviation in this file's `## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-068-c2pa-audit-seeds`, PR #113
- **Completed at:** 2026-12-18
- **All acceptance criteria met?** yes. AC3's example red-proof (drop one `JUMDLabel` line) is wrong in the spec; the correct red-proof (drop every `JUMBF` line of a section) goes red as required. See deviation 1.
- **For `verify`:** ✅ APPROVED at `3ccaf1ee02cafa65e9a50f56f59253c8dc9c06d8` (code tip; this handback commit adds only this file)

**Where.** A fresh clone at `/private/tmp/claude-501/spec068-verify1/repo` at `3ccaf1ee`, `CARGO_TARGET_DIR=/private/tmp/claude-501/spec068-verify1/target`. A second clone, `.../scratch`, with its own target dir, held the throw-away edits (red-proofs, fixture dump) and was reset before the gates ran. Toolchain `RUSTUP_TOOLCHAIN=1.90.0` (rustc 1.90.0), ExifTool 13.55. Every ExifTool call ran under `alarm 30`, with no `-m`.

**AC1 Seeds. Pass.** A throw-away test in scratch wrote `c2pa_shapes::fixture(..)` to disk. The committed seeds match byte for byte (`cmp`, sha256):

| seed | fixture | bytes | sha256 (first 16 hex) |
|---|---|---|---|
| `jpeg-c2pa` | `jpeg-c2pa` | 123 | `38dade96e1ac5a37` |
| `jpeg-c2pa-split` | `jpeg-split` | 143 | `a0127249c5e046b3` |
| `png-c2pa` | `png-c2pa` | 177 | `9c2e532321a668b3` |
| `webp-c2pa` | `webp-c2pa` | 152 | `c081b9763f64f585` |

`tests/c2pa_oracle.rs::c2pa_audit_seeds_are_the_spec_059_fixtures` (red commit `7ccb4dd2`) checks the bytes against `fixture(..)` and checks the audit's region names (`c2pa`, `c2pa c2pa` for the split JPEG). It passes at the tip.

**AC2 Records. Pass.** `git diff ec8715c6 HEAD -- tests/oracle-fixtures` is additions only, in two files: `seed-audit.txt` +14 (sections `jpeg-c2pa`, `jpeg-c2pa-split`) and `png-webp.txt` +24 (sections `audit-png-c2pa`, `audit-webp-c2pa`). `just oracle-record` (exit 0) in the clean scratch clone left `git status` empty. Spot check: I ran `exiftool -a -u -G1 -H -s` on `jpeg-c2pa-split` and `png-c2pa`. For `jpeg-c2pa-split` it prints two `[JUMBF] - JUMDType/JUMDToggles/JUMDLabel` triples, labels `c2pa` and `c2pa.manifest`. For `png-c2pa` it prints the seven `[PNG]` IHDR lines (`0x0000`..`0x000c`) and the same two triples. Leaving out the `System`/`File`/`Composite` groups, that is exactly what the record holds.

**AC3 Parity. Pass (see deviation 1).** The replay and live tests are green at the tip, and no divergence entry was added (the diff touches no divergence table).

**AC4 Pins. Pass.** I read the diff of `ca49487e` line by line. Every change raises a count by the four seeds (all-dir totals +4), by the two JPEG seeds (five-corpus inputs, distinct, audit-only canonical, live seed parity, probe distinct and keys) or by the PNG/WebP two (png-webp inputs, distinct, live). The other changes add the four names to an exact name list (or two names to the budget list), or update comments and messages. No `assert` was removed or loosened, and none became `>=` or a filter. Test files changed: `audit_model`, `budget_oracle`, `c2pa_oracle` (the new test and its header comment), `fuzz_layout`, `inventory_oracle`, `mutation_oracle`, `policy_preview`. All seven are in the spec's table or are the new test. No `src/`, `fuzz/` code or `examples/` change.

**AC5 Fuzz. Pass.** `just fuzz-smoke audit`: 148,458 runs in 61 s, exit 0. libFuzzer found 472 of the 473 seed files; the one it skips is `audit-empty-marker`, which is 0 bytes and already in the corpus before this branch. `fuzz/Cargo.lock` is unchanged (sha1 `b6426d7e…` before and after).

**AC6 Gates. All exit 0 at `3ccaf1ee`.**
- `just lint`, and `just lint-fuzz` (lockfile unchanged).
- `cargo fmt --check`, and `cargo +stable clippy --all-targets -- -D warnings`.
- `just lint-no-allow`, `just forbid-unsafe`, `just doc`.
- `just mutation-oracle`: 38 + 71 + 46 + 47 passed, 0 failed.
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test`: 2304 passed, 0 failed, 34 ignored, 0 `SKIP`. This matches the builder's 2304.
- `just validate`, and `just cost-audit`.

**PR checks.** `gh pr checks 113`, read before this commit: every check passes except `rust / test (with pinned ExifTool, oracle REQUIRED)`, which was still pending. The same suite passed locally (above). The orchestrator should confirm that job is green before merging.

### Rulings on the builder's deviations

1. **AC3 red-proof. The builder is right; the spec's example is the error. Size S: fix the wording at ship.** The replay folds every `LibRegionKind::Jumbf | C2pa` region into one `RegionKind::Jumbf` presence set (`tests/support/inventory.rs:363`, `inv.regions.insert(k)`). On the ExifTool side, any group starting with `JUMBF` maps to `RegionKind::Jumbf` (`inventory.rs:537`). So a section counts as having a JUMBF region as long as one `JUMBF` line is left.
   - **Confirmed in scratch:** dropping one `JUMDLabel` line from `jpeg-c2pa` leaves `replay_every_corpus_is_clean_except_pinned_divergences` green.
   - **The red-proof that should work does work:** I dropped every `JUMBF` line of `jpeg-c2pa` (`seed-audit.txt`) and of `audit-png-c2pa` (`png-webp.txt`). Both replays failed, naming the input:
     - `replay_every_corpus_is_clean_except_pinned_divergences`: "seed-audit/jpeg-c2pa: UNEXPLAINED difference from ExifTool: ours only: region Jumbf"
     - `png_webp_replay_is_clean_or_pinned`: "png-webp/audit-png-c2pa: UNEXPLAINED difference from ExifTool: ours only: region Jumbf"
   - **What the records guard:** in replay, that the record shows a JUMBF region (and, for PNG/WebP, the IHDR/VP8X tag lines). The live tests compare the listing to the record byte for byte, so they catch a single dropped line (builder's evidence).
   - **Small correction to the builder:** the two triples are identical only in the record, which keeps no values. ExifTool's labels differ (`c2pa` and `c2pa.manifest`).
   - **Ship fix:** in the spec, AC3, replace "drop a `JUMDLabel` line" with "drop every `JUMBF` line of the section".
2. **budget_oracle adds 2 names, not 4. Accepted; no change needed.** The `png-*`/`webp-*` filter was already there at `ec8715c6`: `git show ec8715c6:tests/budget_oracle.rs`, line 172, `.filter(|n| !n.starts_with("png-") && !n.starts_with("webp-") && !n.starts_with("heic-"))`. `png-c2pa` and `webp-c2pa` are pinned elsewhere:
   - by name, in the exact list of `fuzz_layout.rs::audit_seeds_are_committed_and_have_the_shapes_they_claim`;
   - byte for byte, by the new `c2pa_oracle.rs::c2pa_audit_seeds_are_the_spec_059_fixtures`;
   - by content, by the `png-webp` inventory pins (636→638 inputs, 375→377 distinct, live 375→377).
   The spec table's "+ 4 names" for budget_oracle was a design miscount (S, wording at ship).
3. **The further pins inside three of the 13 tests. Each follows from the seeds; nothing was weakened.**
   - The five corpora are the hand-built fixtures, the DEC-008 ids, and the `tiff`, `jpeg` and `audit` seed directories. `png-webp` is not one of them.
   - Only the two JPEG seeds route into `seed-audit`. That moves:
     - per-corpus `[71, 41, 36, 45, 94]` → `96`;
     - all inputs 287 → 289;
     - distinct 202 → 204, which means both are new content (as expected: the SPEC-059 fixtures sit in none of the five corpora).
   - **"audit-only canonical shapes 13→15":** a distinct group's canonical key comes from the first corpus in order (fixtures, then audit-tags, then the seed directories). The test counts groups whose canonical corpus is `seed-audit`, that is, content found only in the audit seeds. `jpeg-c2pa` and `jpeg-c2pa-split` have no byte-equal twin in an earlier corpus, so each is canonical in `seed-audit`: 13 + 2 = 15.
   - `class_s_…`: `all_inputs()` 287→289 and `distinct_inputs()` 202→204, the same two inputs.
   - `inventory_probe_control_run_…`: distinct 202→204. Keys 201→203 is the same count after `is_not_run`, which drops only the pre-existing `two-hop-cycle`. The probe does not run `png-webp`, so the PNG/WebP seeds rightly add nothing there.

### Cost self-report

- **Tokens (total):** null. The verifier has no meter for its own run; the orchestrator records it from the task-notification usage.
- **Estimated USD:** null
- **Duration (minutes):** about 40 (the full suite took about 15 of them)
- **Source of the number:** harness report (taken by the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - AC3's example red-proof does not go red. The fix is to drop every `JUMBF` line; wording at ship (S).
  - The spec table's budget_oracle "+ 4 names" is really + 2, because the filter was already there; wording at ship (S).
  - The table leaves out the inner pins of three tests (per-corpus, audit-only canonical 13→15, probe keys 201→203). All follow from the seeds.
- **Follow-up work identified:** none required. Optional: the inventory replay compares region presence, so it cannot notice a duplicate JUMBF line lost from a record. Only the live byte comparison does. This is acceptable as designed, and could be noted in the inventory's comments.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The handoff already named the likely cause of the AC3 deviation and the exact red-proof to run.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That the inventory replay compares region presence, not line counts. A design-time red-proof should be checked against that before it is written into an AC.

3. **If you did this task again, what would you do differently?**
   — The same, but I would start the full suite first, since it dominates the time, and do the red-proofs and gates in a second clone in parallel, as here.
