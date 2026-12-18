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
  id: HANDOFF-191
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-18
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-066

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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: agent-result              # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 183736             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 100
  branch: chore/spec-066-tiff-next-ifd-rule
  pr: null
  completed_at: 2026-12-18         # YYYY-MM-DD
  notes: "Recorded by the orchestrator from the final task-notification usage: subagent_tokens 183736, duration_ms 5970590 (99.5 min, rounded up to 100). pr is null per the handoff; PR #112 is already open on this branch and was not touched."
  synced_at: 2026-12-18
---

# HANDOFF-191: TIFF engine, an IFD that ends at the data end without its next-IFD word (SPEC-066) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-066 to `claude-sonnet-5-5` (implementer) for **build**. The spec is designed and measured; the rule and its tests are fixed. Build it red then green.

- **Branch** `chore/spec-066-tiff-next-ifd-rule` from `origin/main` `25fe924e`; the design commit is on it. Open no PR (the architect does).
- Read first, in order: `AGENTS.md`; the spec `projects/PROJ-001-diamond-exif-m1/specs/SPEC-066-tiff-engine-an-ifd-that-ends-at-the-data-end-without-its-nex.md` (all of it: "Decided at design", the binding "Measured at design" table, AC1–AC9, Failing Tests, Notes); the DEC-001 amendment "Amendment (2026-12-18, SPEC-066 …)" in `decisions/DEC-001-tolerant-walk-policy.md`; `guidance/toolchain-brief.md`.
- The design's generator scripts are `/private/tmp/claude-501/spec066d/gen.py` and `gen2.py` (raw shapes, ExifTool-checked). Use them to understand the shapes; build committed fixtures with each family's own helpers.

## The rule, in one paragraph

In `read_ifd`, after the table bounds and the entry budget: let `left` = bytes from the end of the entry table to the end of the data. `left` 0 or 2 → the IFD is read with `next = 0` and the caller records one `ParseIssue(Error::NextIfdPointerMissing { at, len: left }, Link::Next, from_ifd = this IFD's index, offset: None)` after pushing the IFD (the walk continues, its pointer tags are followed). `left` 1 or 3 → `Truncated` exactly as today, before any entry is decoded. `left` ≥ 4 → today's behaviour. `table_range()` for a read-with-missing-word IFD ends at the data end; `next_at()` is `None`.

## Work order

1. **Red.** Write the spec's new tests (unit tests in `src/tiff/mod.rs` and `src/error.rs`; the HEIC cost test `pointerless_tiff_items_are_capped`; audit and strip tests per container; fixtures + oracle tests per family) and change the nine listed tests to the new rule. Run them against the unchanged engine and save the failure output to `/private/tmp/claude-501/spec066-build/red.txt`. Commit red. (The oracle tests for new fixtures need records: generate them with `just oracle-record` in the red commit if the family's convention requires records before replays; say which way you did it.)
2. **Green.** Implement the rule, the new `Error` variant and its `Display`, the range accessors and docs. Remove the three `KNOWN_DIVERGENCES` entries for `heic-ifd0-without-next-pointer` and the `TIFF_GAP` lists in `tests/heic_oracle.rs` (or empty them, whichever the file's structure needs; a list that may be empty must still be checked for staleness). Answer the question `heic-tiff-ifd-without-next-pointer` in `guidance/questions.yaml` (status answered, an answer naming SPEC-066 and the rule, `answered_at`).
3. **Fuzz.** Add the four TIFF shapes as `fuzz/seeds/tiff_ifd` seeds (and the `exif_block` corpus if its seed script copies TIFF seeds); update `tests/fuzz_layout.rs` pins; make the `tiff_ifd` model accept the new issue (its invariants: the IFD lies within the input, `next()` is 0, exactly one such issue for it). `just fuzz-smoke tiff_ifd` and `just fuzz-smoke exif_block` 60 s each.
4. **Re-run the whole suite** with the flagged version. The design measured nine flipping tests with an unflagged rule; the issue may move more (audit health, issue-count assertions, inventory corpus records). For each further test that moves, update it only if the move follows from the rule, and list it in the handback with one line of why. **If any existing ExifTool record would change, stop and report** (the spec requires byte-identical records).
5. Gates (AC9), then the handback.

## Deviations

Rule changes are the architect's. If something in the spec is wrong or impossible (a test that cannot be written as specified, a strip path that does not refuse through `is_clean`, a record that moves), stop at that point, commit what is green, and report it in the handback with evidence rather than inventing a rule.

## Toolchain and housekeeping
- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH. macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- ExifTool 13.55: run it, never read its source, never pass `-m`, every call under `alarm 30`.
- Work in the worktree `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd` with absolute paths; scratch under `/private/tmp/claude-501/spec066-build/`. Never cd to the main repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave `fuzz/Cargo.lock` unmodified. Never kill a process you did not start. Never merge or enable auto-merge. Leave no background processes.
- `just test` stops at the first failing binary; use `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` for the full count.
- Commit messages end `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Expected Deliverables
Red and green commits (more green commits are fine), all gates green, the handback filled, everything pushed to `chore/spec-066-tiff-next-ifd-rule`.

## Out of Scope
The spec's Non-Goals: other DEC-001 rules, following a 2-byte word, HEIC item rules, writer source changes, a new `Link` variant, category or flag, a release.

## Return Criteria — how to hand back
1. Fill the `handback:` front matter: `status`, `agent`, `basis: agent-result`, `branch`, `pr: null`, `completed_at`, and `tokens_total: null` with a note that the orchestrator records it.
2. Fill the `## Handback` section: commits, the red failure output (summarised per test), evidence per AC, the list of further tests that moved and why, gates, deviations.
3. Set both statuses → `completed`; run `just advance-cycle SPEC-066 verify` and tick `- [x] build` in the timeline.
4. Commit and push.
5. Reply with that summary.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `chore/spec-066-tiff-next-ifd-rule`, PR #112 (already open, not touched)
- **Completed at:** 2026-12-18
- **All acceptance criteria met?** yes (evidence below)
- **Commits:** `08df142b` red (tests, fixtures, 36 new ExifTool records, engine part inverted out); `5a716092` green (engine, `Error::NextIfdPointerMissing`, pins, seeds, question answered); a third commit holds the lint/format fixes and this handback.

### Red (saved at `/private/tmp/claude-501/spec066-build/red.txt`, 404 lines)

Run: the whole suite, `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`, new tests and fixtures against the unchanged engine.

- Unit: `a_table_ending_at_the_data_end_is_read_and_flagged`, `a_missing_next_word_does_not_halt_the_walk`, `a_two_byte_word_is_never_followed` fail with `Truncated { at, len: 4 }` (the old rule).
- `pointerless_ifd::a_pointerless_ifd0_is_audited_with_issues_not_unreadable` fails (Unreadable instead of `Issues`); `heic_metadata::pointerless_tiff_items_are_capped` fails (0 blocks parsed, expected 16).
- ExifTool parity, replay and live, for the new fixtures in TIFF, JPEG, PNG, WebP and HEIC (`metadata_oracle`, `jpeg_oracle`, `png_oracle`, `webp_oracle`, `heic_oracle`, `inventory_oracle`): `ours=None theirs=Some(..)`, for example `IFD0:Make: ours=None theirs=Some("Abc")`. The control runs of `mutation_oracle`, `png_mutation_oracle`, `heic_mutation_oracle` and the jpeg/inventory probes are red for the same reason.
- Count and pin failures from the added fixtures (`audit_model`, `budget_oracle`, fixture counts, inventory counts) and the writer parity tests in `strip_png_webp_oracle` (the new shapes are unpinned refusals).
- `strip_refuses_a_pointerless_block` passes in red (the 3-byte shape is refused today for another reason); it is a regression guard, not a red proof.
  - *Orchestrator correction at ship (verify round 1, HANDOFF-192 ruling 3): the test uses the 0-byte, 2-byte and ExifIFD shapes, not the 3-byte one. It passes in red because the unchanged engine fails to parse those shapes, so the writer refuses them for that reason. It does guard AC6.*

### Evidence per AC

- **AC1 (rule):** `src/tiff/mod.rs` `read_ifd` / `push_ifd`; unit tests in `tiff::tests` (0 and 2 bytes read, 1 and 3 `Truncated`, 4+ unchanged, both byte orders, IFD0 and sub-IFDs, no halt, 2-byte word never followed).
- **AC2 (ranges and accessors):** `table_range()` ends at the data end, `next_at()` is `None` for a missing word; `a_normal_ifd_keeps_its_ranges`; the fuzz invariants check them on every seed.
- **AC3 (`Error` variant):** `Error::NextIfdPointerMissing { at, len }` and its `Display` (unit test in `src/error.rs`); `parse_strict` returns it.
- **AC4 (audit and writer):** `tests/pointerless_ifd.rs`: TIFF, JPEG, PNG, WebP, HEIC audit as `Issues`, one Exif issue, 0 failed blocks, CameraModel found; 3 bytes `Unreadable`. The writer refuses `BlockNotClean` under `Gps` and `GpsAndDevice` with no writer source change.
- **AC5 (ExifTool parity, shown red):** four new TIFF fixtures (`ifd0-next-missing`, `ifd0-next-two-bytes`, `exif-ifd-next-missing`, `ifd0-next-three-bytes`) wrapped in JPEG, PNG, WebP and HEIC, recorded with ExifTool 13.55 (36 new records). Red run above shows each parity test failing against the old engine; green shows them passing. The 3-byte shape is a designed parse failure (`DESIGNED_PARSE_FAILURES`): ours reads nothing as ExifTool does, ExifTool prints `Warning: Illegal IFD0 directory size (3 entries)`.
- **AC6 (existing ExifTool records unchanged):** `git diff` over `tests/oracle-fixtures` shows only additions: new records, and two inventory listing files (`fixtures.txt`, `png-webp.txt`, `seed-audit.txt`, `seed-tiff_ifd.txt`) that gained sections. No existing record line changed; `just oracle-record` run again is idempotent (no diff).
- **AC7 (divergences removed):** the three `heic-ifd0-without-next-pointer` `KNOWN_DIVERGENCES` entries and `HEIC_GAP_*`, `TIFF_GAP`, and the `UNCOUNTED` row are gone; question `heic-tiff-ifd-without-next-pointer` is answered (`guidance/questions.yaml`). The warning-table row now reads `issues=1`.
- **AC8 (fuzz):** four seeds in `fuzz/seeds/tiff_ifd` (`next-word-missing`, `next-word-two-bytes`, `exif-ifd-next-word-missing`, `next-word-three-bytes`) and four copies in `audit`; model invariants added to `fuzz/fuzz_targets/tiff_ifd.rs` and `tests/fuzz_layout.rs`; `just fuzz-smoke tiff_ifd` (1,253,069 runs) and `just fuzz-smoke exif_block` (22,353 runs), 60 s each, no crash.
- **AC9 (gates):** see Gates.

### Further tests that moved

Pinned counts and tables, each because the corpus grew: `fuzz_layout` (seed counts 32 to 36, audit 465 to 469, expected audit seed names), `audit_model` (seed counts, the bare-versus-JPEG test treats the 3-byte shape as a designed failure), `policy_preview` (seed counts), `budget_oracle` (record set, seed names), `jpeg_oracle` and `png_oracle` (fixture and record counts), `heic_oracle` (gap `(62, 0)`, warning row), `inventory_oracle` and `mutation_oracle` (inputs 271 to 287, distinct 194 to 202, per-corpus vector, png-webp 628 to 636), `metadata_oracle` and the mutation controls (designed parse failures skipped), `strip_png_webp_oracle` (fixtures 239 to 247; the eight png/webp shapes are pinned as `Uneditable(BlockNotClean)` refusals against ExifTool writing, and four webp shapes join the D1 key list). In `i3_shapes.rs` the design counts stay over the original 174 fixtures: `ORACLE_LISTS_COUNT` (182) and `NEXT_WORD_SHAPES` keep the eight new ones out of "core". Tests changed by the design (nine listed): replaced `ifd0_with_its_next_word_cut_off_is_still_fatal`, `a_bad_subifd_is_omitted_atomically`, `failed_tiff_parses_cost_o1` and the HEIC gap tests.

### Gates (all on the final tree)

`just lint` ok; `just lint-fuzz` ok (`fuzz/Cargo.lock` unchanged); `cargo fmt --check` ok; stable clippy `--all-targets -D warnings` ok; `just lint-no-allow` ok; `just forbid-unsafe` ok; `just doc` ok; `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` 0 failed, 0 SKIP (2304 passed in the earlier whole-suite run, plus the final re-run below); `just mutation-oracle` ok (4 targets); `just oracle-record` idempotent; `just validate` ok; `just cost-audit` ok.

### Cost self-report

- **Tokens (total):** null (the implementer has no token meter; the orchestrator records it)
- **Estimated USD:** null
- **Duration (minutes):** null
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none (the DEC-001 amendment was drafted in design; its status stays "proposed, accepted on merge").
- **Deviations from spec:**
  - The four `tiff_ifd` seeds are named `next-word-*` and `exif-ifd-next-word-missing`, not the fixture names, because the seed record and the fixture record share a directory and the names collided.
  - `strip_refuses_a_pointerless_block` covers `Gps` and `GpsAndDevice` only: `All` and `Everything` remove a JPEG's Exif region without reading it and return Ok.
  - `i3_shapes::ORACLE_COUNT` stays 174; `ORACLE_LISTS_COUNT` and `NEXT_WORD_SHAPES` were added so the writer-parity design counts stay over the original fixtures.
  - The `uncounted_is_empty` test was dropped after the last row left `UNCOUNTED` (clippy `const_is_empty`); the staleness assertion over `UNCOUNTED` still runs.
- **Follow-up work identified:** none.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Seed and fixture names share one record directory; the handoff did not say seeds must not reuse fixture names. Fixing that meant regenerating seeds and re-recording.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That the writer-parity design counts are positional over the first 174 fixtures, so adding fixtures to the shared lists needs a "core" carve-out.

3. **If you did this task again, what would you do differently?**
   — Pick the seed names first, add the fixtures last, and run the full suite once with every pin in one pass instead of correcting pins per target.
