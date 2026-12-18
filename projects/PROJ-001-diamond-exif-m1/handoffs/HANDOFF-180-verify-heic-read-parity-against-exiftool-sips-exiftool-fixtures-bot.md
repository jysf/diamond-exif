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
  id: HANDOFF-180
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-062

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
  verdict: punch-list                # verify handoffs: approved | punch-list | rejected
  basis: agent-result                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 156787               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 16
  branch: chore/spec-062-heic-read-parity
  pr: 108
  completed_at: 2026-12-17           # YYYY-MM-DD
  notes: "Verify round 4 cost from the harness agent result (final task notification): 156,787 subagent tokens, 56 tool uses, 920,502 ms (16 min, rounded up). Punch list: 3 S, wording only; the architect fixed them in the ship commit (DEC-026, SPEC-067 frame, two test-file comments) and checked them with cargo fmt --check, just lint and the heic_oracle tests. estimated_usd left null."
  synced_at: 2026-12-17
---

# HANDOFF-180: HEIC read parity against ExifTool (SPEC-062) (verify, round 4, narrow)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-062 to an independent `claude-opus-5-5` (verifier) for **verify round 4**. You ran none of the earlier rounds. Check every claim against git, disk and live ExifTool 13.55 yourself. You make no code changes, and you return exactly one verdict.

**This round is narrow by jysf's decision (2026-12-17).** Rounds 1 to 3 each found new places outside HEIC items where ExifTool reads metadata. jysf chose one pinned representative per family, then stop. SPEC-067 (widened, Canon included) owns the full survey and every reader change.

So **do not survey for new places outside items**. If you happen on one, list it under "For SPEC-067" and do not count it against this spec.

**Fix round 3** (HANDOFF-179): red `3f3ff92b`, green `0795c14e`, handback `4f6586cb` and `9801e11b`. It added eight shapes:
- `moov-uuid-canon-cmt1`;
- `moov-uuid-canon-cmt1-beside-exif-item`;
- `moov-udta-rmkn`;
- `meta-keys-location-iso6709`;
- `moov-meta-ilst-xyz`;
- `moov-udta-at-xyz`;
- `moov-udta-loci`;
- `moov-trak-uuid-spherical-xmp`.

Each is pinned by exact selector and listed in `UNCOUNTED`, which now counts `(28, 74)`. It also added the question `heic-quicktime-exif-outside-items` and fixed the `idat` wording.

The builder reported two deviations where the record won over the handoff's table:
- On the beside-an-item shape, ExifTool keeps the item's values for the four first-block-wins selectors and takes the outside values for the other 16, so there are 16 pins.
- `@xyz` gives only a raw `Composite:GPSLatitude`, so there is one pin.

- **PR #108**, branch `chore/spec-062-heic-read-parity`.

## What to check

1. **Fix round 3 is correct:**
   - Re-measure the eight shapes live, including both deviations.
   - The pins are exact selectors, with no new wildcard.
   - `UNCOUNTED` allows exactly the named fixtures: remove one, and a test fails.
   - The beside-an-item test asserts the outside and item values as described.
   - Mutants F, F′ and G still each fail the perturb test.
   - The new question and the `idat` wording are accurate.
2. **Nothing else moved:**
   - `git diff --stat 8cead98a -- tests/oracle-fixtures` shows only the 8 new records.
   - After `git fetch`, `git diff --stat origin/main -- src fuzz` is empty. The builder reported it non-empty against a stale ref, and the architect found it empty.
   - `just oracle-record` is idempotent.
   - No `#[allow]`.
3. **Parity, live:** all 77 fixtures, and the 218 seeds on the 20 Exif selectors. Exactly the spec's 8 seeds differ.
4. **The spec's acceptance criteria as a whole:** read the ACs and confirm each is met at the tip, given the decisions recorded in "Changed at the verify".
5. **Gates at the tip:**
   - `just lint`, `just lint-fuzz` (clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass count, 0 `SKIP`);
   - `just validate`, `just cost-audit`, `just forbid-unsafe`;
   - `gh pr checks 108`.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
- ExifTool 13.55: run it, never read its source, never pass `-m`. Run every call under `perl -e 'alarm 30; exec @ARGV' --`.
- Scratch work goes under `/private/tmp/claude-501/spec062-verify4/`, in a clean clone with its own `CARGO_TARGET_DIR`. Earlier rounds' tools are under `spec062-verify*/`.
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.

## Expected Deliverables

Exactly one verdict: ✅ APPROVED (at a SHA), ⚠ PUNCH LIST (items sized S/M/L, each with file, line and fix), or ❌ REJECTED. Put the evidence for each check in this file's `## Handback`.

## Out of Scope

- New places outside items (SPEC-067).
- The next-IFD rule (SPEC-066).
- Mutated-copy red-proofs (SPEC-065).
- Making fixes.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `verdict`, `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it. Do not estimate tokens or duration.
2. Fill the `## Handback` section.
3. Set both statuses → `completed`.
4. Commit on the branch, with the message ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and push.
5. Reply with the verdict and the evidence for each check.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-062-heic-read-parity`, PR #108, verified at tip `12fe93af`.
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** Yes, every AC holds at `12fe93af`. The punch list is three S wording items: one is in DEC-026's amendment, which is accepted when this spec merges, and two are in test-layer text. None of them changes code, a test assertion or a record.
- **For `verify`:** ⚠ PUNCH LIST (3 × S, wording only).

Scratch: a clean clone at `/private/tmp/claude-501/spec062-verify4/repo` (test run, own `CARGO_TARGET_DIR`), and a second clone at `dumprepo/` for fixture dumps, mutants and the other gates. Toolchain 1.90.0. ExifTool 13.55, every call under `alarm 30`, no `-m`.

**1. Fix round 3 is correct.**
- **The eight shapes, live.** I dumped all 77 fixtures from `oracle_heic::fixtures()` into `spec062-verify4/fx/` and ran ExifTool `-T -n -s3` with the 22 selectors on each. All 77 outputs equal the committed records byte for byte. The one apparent difference, `heic-moov-udta-at-xyz`, is the 0xC7 byte, which the record writes as `\xc7` through `decode_lossless`. `-a -G1` confirms where each value comes from:
  - `moov-uuid-canon-cmt1` and `moov-udta-rmkn`: all 20 values, equal to `heic-exif-basic`'s.
  - **Deviation 1 confirmed.** On `moov-uuid-canon-cmt1-beside-exif-item`, ExifTool prints both blocks under `-a` (for example `Make` MakeTwo and MakeOne, `ImageWidth` 200 and 100). Without `-a` it gives ImageWidth 200, ImageHeight 100, Orientation 8 and XResolution 144, which are the item's values. The other 16 equal `heic-exif-basic`'s, the outside values. So there are 16 pins.
  - `meta-keys-location-iso6709` comes from `[Keys] GPSCoordinates`, and `moov-meta-ilst-xyz` from `[ItemList] GPSCoordinates`. Both give 37.4175 / -122.1.
  - `moov-udta-loci` comes from `[UserData] LocationInformation` and gives 37.41750 / -122.09999.
  - **Deviation 2 confirmed.** On `moov-udta-at-xyz`, `[UserData] GPSCoordinates` and `[Composite] GPSLatitude` are both the raw text `..\xc7+37.4175-122.1000/`, and there is no longitude. So there is one pin.
  - `moov-trak-uuid-spherical-xmp`: `[XMP-xmp] CreatorTool` DiamondTool.
- **Exact selectors, no new wildcard.** `git diff 8cead98a HEAD -- tests/support/oracle.rs` adds 64 entries: 20 + 16 + 20 + 2 + 2 + 1 + 2 + 1. No added line contains `EXIF_ANY`, `EXIF_UNREAD` or `"*"`.
- **`UNCOUNTED` is exact.** I deleted each of the 8 new rows in turn with perl and confirmed each deletion took. Every deletion turns `heic_oracle` red with 51 passed and 2 failed. One failure is always `every_divergence_where_exiftool_reads_more_is_counted_in_unread_items`; the other is the shape's own test. An extra row also fails, by `uncounted_seen == named_ones`. The count `(less, gap) = (28, 74)` holds: 10 from before plus 64 new.
- **The beside test** (`canon_cmt1_beside_an_exif_item_gives_exiftools_outside_values_for_sixteen_selectors`) asserts:
  - ours is `Some` on all 20;
  - on the four first-block-wins selectors, ExifTool's value equals ours (the item's);
  - on the other 16, ExifTool's value equals `heic-exif-basic`'s (the outside one) and differs from ours;
  - exactly 16 such conflicts, and exactly those 16 as exact-selector entries.

  This matches the live measurement above.
- **Mutants**, formed with perl, confirmed by `git diff --stat`, then reverted. The control run gives 53 passed. Each mutant gives 52 passed and 1 failed, and the failing test is `oracle_names_the_one_selector_perturbed_in_every_pinned_heic_fixture` in each case:
  - **F:** `EXIF_ANY` without `&& m.theirs.is_none()`.
  - **F′:** `EXIF_UNREAD` without `m.ours.is_none() &&`.
  - **G:** the pin `diff` in `compare_heic` replaced by `let _ = (s, p);`.
- **The new question and the `idat` wording.**
  - `heic-quicktime-exif-outside-items` matches the measurement, including the 16/4 split.
  - The `idat` text is accurate. Live, `heic-exif-iloc-v1-idat-two-boxes` (v1, 17-byte first `idat`) reads all 20 with no warning. `heic-exif-iloc-v2-idat-two-boxes` prints the 10 IFD0 and 2 GPS selectors and warns "ExifIFD pointer references previous EXIF directory".
  - The renamed test `the_idat_collision_depends_on_the_layout_and_its_v1_17_byte_control_agrees` exists at `tests/heic_oracle.rs:1594`.

**2. Nothing else moved.**
- `git diff --stat 8cead98a -- tests/oracle-fixtures` lists exactly the 8 new records, 32 insertions, and no changed file.
- After `git fetch`, `origin/main` is `29ba95c3`. `git diff --stat origin/main -- src fuzz` is empty, and so is the diff from the merge-base. `git diff --stat origin/main -- fuzz/seeds tests/oracle-fixtures/exiftool-heic-items` is also empty.
- `just oracle-record`, run twice on a clean clone at `12fe93af`, exits 0 both times with 0 changed files. It wrote 295 HEIC records plus the warnings record.
- No `#[allow]` was added (`git diff 8cead98a HEAD -- src tests examples` has none), and `just lint-no-allow` exits 0. The `#[allow]`s in `src/` were already on `main`.

**3. Parity, live.**
- **Fixtures:** 77 of 77 live outputs equal their records (see 1). `DIAMOND_EXIF_REQUIRE_ORACLE=1` `live_heic_parity_on_fixtures` and `live_heic_parity_on_the_heic_seeds` pass in the full run.
- **Seeds:** all 218 `heic_boxes` seeds, copied to `.heic` and run live on the 20 Exif selectors, equal their records with 0 diffs. A scratch test (not committed) compared our `read_ours_heic` reading of each seed with the live output: 210 agree and 8 differ. The 8 are exactly the spec's:
  - we read more: `item-s10-exif-first`, `item-s10-mime-first`, `item-z4-zero-extent-between`, `item-z6-first-extent-past-eof`, `item-z8-first-extent-length-0`;
  - ExifTool reads more: `item-v5-17-valid-gps-last`, `item-v7-exif-extent-twice`, `item-v8-issue-cap-hides-the-flag`.

**4. Acceptance criteria as a whole**, with "Changed at the verify" applied:
- **Replay and live:** green, and headers carry the command, the version and the warnings.
- **Real encoder files:** the four `sips-*` files agree with no divergence entry, in `real_encoder_files_agree_on_every_selector`. ExifTool prints 21 of 22 there; ICC is absent on both sides.
- **Several-Exif model:** green.
- **Container independence:** green.
- **Divergences pinned:** each has a `questions.yaml` id; there are 9 HEIC question ids.
- **Reads-less is counted, except the named `UNCOUNTED` (SPEC-066, SPEC-067):** shown red above.
- **Warning table:** green.
- **Perturb red-proof:** green.
- **The record set is exactly the fixtures and the seeds:** 296 = 77 + 218 + `heic-warnings.txt`.
- **Every named failing test exists.**
- **Gates:** below.

**5. Gates at `12fe93af`**, on a clean clone:

| Gate | Result |
|---|---|
| `just lint` | exit 0 |
| `just lint-fuzz` | exit 0, tree clean after |
| `cargo fmt --check` | exit 0 |
| stable clippy (`cargo 1.100.1`, `--all-targets --all-features -D warnings`) | exit 0 |
| `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` | exit 0: 2176 passed, 0 failed, 31 ignored, 0 `SKIP` |
| `just validate` | exit 0: 64 artifacts; 297 parse, which includes this handoff |
| `just cost-audit` | exit 0 |
| `just forbid-unsafe` | exit 0 |

`gh pr checks 108`, head `12fe93af`: every check passes except `rust / test (with pinned ExifTool, oracle REQUIRED)`, which was still **pending** when I wrote this. Re-check it before ship.

### Punch list (3 × S, wording only)

1. **(S) DEC-026 contradicts the record on the beside shape and on `@xyz`.**
   - **Where:** `decisions/DEC-026-heic-item-resolution-metadata-regions-and-split-items.md:205`.
   - **The problem:** the line says "Beside a real Exif item, ExifTool keeps the outside value." It also lists `moov/udta/@xyz` among the places ExifTool "reads GPS from". This round's records and tests show otherwise:
     - ExifTool merges per selector with the item first. The four first-block-wins selectors keep the item's value; the other 16 take the outside value.
     - `@xyz` gives only the raw string as `Composite:GPSLatitude`, with no longitude.
   - **Why it matters now:** the amendment is accepted when SPEC-062 merges.
   - **Fix:** reword those two clauses to match the record.
2. **(S) A measured text names the wrong source for three shapes.**
   - **Where:** `tests/support/oracle.rs:2455`, `HEIC_QT_GPS_MEASURED`.
   - **The problem:** it says "(from UserData:GPSCoordinates)" for every place. Live:
     - the `keys`/`ilst` shape is `Keys:GPSCoordinates`;
     - plain `moov/meta` is `ItemList:GPSCoordinates`;
     - `loci` is `UserData:LocationInformation`.
   - **Fix:** name the source per place, or drop the parenthesis.
3. **(S) A doc comment lists only the round 1 and 2 exceptions.**
   - **Where:** `tests/heic_oracle.rs:1121-1127`, on `every_divergence_where_exiftool_reads_more_is_counted_in_unread_items`.
   - **The problem:** it lists only five places outside the items. The round 3 families (Canon `CMT1`, `RMKN`, `keys`/`ilst`, plain `moov/meta`, `@xyz`, `loci`, `trak/uuid`) are missing.
   - **Fix:** add them, or say "the named `UNCOUNTED` rows" without listing them.

None of the three needs a code re-verify. A diff check that only these lines changed, plus `just lint` and `cargo fmt --check`, is enough.

### For SPEC-067 (not counted against this spec)

- SPEC-067's frame, in the round 3 table at `projects/PROJ-001-diamond-exif-m1/specs/SPEC-067-heic-xmp-outside-items-locate-a-top-level-xmp-uuid-box-and-m.md:111`, has the same two inaccuracies as item 1:
  - "Beside a real Exif item, ExifTool keeps the outside value";
  - `@xyz` filling "GPS".

  Its design should start from this round's measurement.
- The `@xyz` atom pinned here starts with a 4-byte length and language header. Whether a well-formed `@xyz` gives a proper latitude and longitude pair is for SPEC-067's survey.

### Cost self-report

- **Tokens (total):** null. The orchestrator records it from the harness agent result; I did not estimate it.
- **Estimated USD:** null
- **Duration (minutes):** null. The orchestrator records it.
- **Source of the number:** harness report, taken by the orchestrator.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none. The two builder deviations are confirmed live as the record.
- **Follow-up work identified:** none new. The SPEC-067 notes are above.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The narrow scope was clear. The fixtures are built in code and not stored, so a live re-measurement needs a throwaway dump test. A committed `just` recipe that dumps them would save the next verifier a step.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That a DEC amendment's wording must match the records before the merge accepts it. The handoff asked for the question and `idat` wording only.

3. **If you did this task again, what would you do differently?**
   — I would start the full test run and the `oracle-record` runs in parallel clones from the first minute. They take most of the wall time.
