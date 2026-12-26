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
  id: HANDOFF-239
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-26
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-085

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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-239: Fuzz harness MPF models catch up with the library (SPEC-085) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-085 to `claude-sonnet-5-5`
(implementer) for **build**. The first 24 h fuzz run crashed two targets,
and both crashes are stale models in the fuzz harnesses, not library
defects. You:
- fix `mpf_images` in `fuzz/shared/jpeg_metadata_invariants.rs`, so the
  next-IFD word may be 0 or 2 bytes short (SPEC-066's rule);
- add a clause to `predicted_output_breaks` in
  `fuzz/shared/rewrite_invariants.rs`: a kept embedded image whose bytes
  changed;
- commit both crash inputs under `fuzz/regressions/<target>/`, and replay
  them in `tests/fuzz_layout.rs`;
- add the spec's four tests, and a paragraph in `docs/fuzzing.md`.

**`src/` does not change.** Build it red, then green.

- **Branch:** `spec/mpf-harness-models`, from `origin/main` `351d98b7`
  plus the design and the cycle advance.
- **Draft PR:** jysf/diamond-exif#133, already open. Do not open another,
  and do not mark it ready.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-085-fuzz-harness-mpf-models-catch-up-with-the-library-the-short.md`.
     "Measured at design" and "The rule" are binding;
  3. the code it names: `mpf_images`, `Guard::VerifyAllowed` and
     `predicted_output_breaks` in `fuzz/shared/`; `src/tiff/mod.rs` at
     about lines 860–900; `src/write/verify.rs` `fn mpf_fields` (read
     only); and in `tests/fuzz_layout.rs`, the `include!`s, the rewrite
     seed replay (about line 6200) and the plants (from about line 6237).

## The crash inputs

They are already downloaded, but this is not your directory, so **copy**
them from it and do not change it:
- `/private/tmp/claude-501/s/621862471984/scratchpad/crashes/jpeg_segments/jpeg_segments/crash-27032fb090977efae8c5abce32f9dd34a47c3f0e`
  (621 bytes);
- `/private/tmp/claude-501/s/621862471984/scratchpad/crashes/rewrite_jpeg/rewrite_jpeg/crash-0b49845902ca3acdbcbecf12384dcb1e4f39e39e`
  (10,565 bytes).

If they are missing, run
`gh run download 51912806225 -n crash-<target>-<chunk> -D <new empty dir>`
(`crash-jpeg_segments-2` and `crash-rewrite_jpeg-1`). Check each file's
SHA-1 against its name: `shasum` gives the name's hex.

## Work order

1. **Red.**
   - Commit the two inputs under `fuzz/regressions/`, and the spec's four
     tests in `tests/fuzz_layout.rs`, with **no** harness change.
   - Run `cargo test --test fuzz_layout`, and record which tests fail and
     each panic message. The replay test and the first halves of the
     next-word and kept-image tests must be red. The plant must already
     pass.
   - Commit that alone as red.
2. **Rule 1**, the next-word model, then rerun.
3. **Rule 2**, the kept-image clause, then rerun. Also check that every
   existing plant still passes. If a plant now passes for the wrong
   guard, the clause is too wide: stop and report.
4. **AC5, locally:**
   - `cargo fuzz run` on each crash input exits 0;
   - a 60 s run of `jpeg_segments` and of `rewrite_jpeg` is clean.
5. **Docs:** the `docs/fuzzing.md` paragraph on `fuzz/regressions/`, and
   a CHANGELOG line if the CHANGELOG lists test or fuzz changes (look at
   how earlier fuzz specs did it).
6. **Push, then read the PR's runs once.** List **every** workflow run on
   the hand-back commit, `gh run list --commit <sha>`, and report each
   one's conclusion, not only CI. Process is the one that was missed last
   time. Run `./scripts/gate-audit.sh` locally before pushing.
7. **Full suite and gates**, on the commit you hand back.

## Stop and report

Stop and report, rather than working around it, if:
- a fix seems to need a `src/` change;
- the kept-image clause makes any existing plant pass that should fail,
  or fail for a different guard;
- the 60 s smoke on either target finds a new crash. Save the input,
  report its panic, and do not fix it here;
- you find another copy of the strict 4-byte next-word rule in
  `fuzz/shared/`. List it, and leave it unchanged.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0` for tests, with `~/.cargo/bin` first in
  PATH. Clippy:
  `cargo +stable clippy --all-targets --all-features -- -D warnings`.
- Fuzz runs locally as
  `PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly-2026-07-11 fuzz run ...`.
  `cargo-fuzz` 0.13.2 is installed. Use `-- -max_total_time=60` for the
  smoke.
- macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- Work in the worktree
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`,
  using absolute paths. Put scratch files in
  `/private/tmp/claude-501/spec085-build/`. Never `cd` to the main
  repository.
- Local fuzz runs write to `fuzz/corpus/` and `fuzz/artifacts/`, which are
  git-ignored. Clean up only what you created.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified.
- Never kill a process you did not start, and leave none running.
- Never merge, mark the PR ready, enable auto-merge, or dispatch
  `fuzz-long`. A 24 h run (51912806225) is running on GitHub: do not
  cancel or touch it.
- The full suite
  (`DIAMOND_EXIF_REQUIRE_ORACLE=1 DIAMOND_EXIF_REQUIRE_CLI_FS=1 cargo test --no-fail-fast`)
  takes about 12 minutes, so run it in the background. **The last
  full-suite run must be on the exact commit you hand back.** If you
  commit after it, say so and say what that commit changes.
- Commit messages end
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Out of Scope

- Any `src/` change, including a typed `Overlap` for a scrub inside a
  kept image.
- The rerun of the 24 h fuzz.
- Other harness models, `fuzz/seeds/`, and `examples/fuzz_seeds.rs`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter:
   - `status`, `agent`, `basis: agent-result`, `branch`,
     `pr: "jysf/diamond-exif#133"` and `completed_at`;
   - `tokens_total: null` and `duration_minutes: null`, with a note that
     the orchestrator records both.
2. Fill the `## Handback` section below:
   - the commits, with the red one named;
   - the red evidence: each failing test name and its panic message on
     the red commit;
   - AC evidence for AC1–AC5;
   - **every** workflow run on the hand-back commit, with its conclusion;
   - the gates, naming the commit the full suite ran on;
   - any other strict next-word copies you found;
   - deviations from the spec;
   - the reflection.
3. Run `just advance-cycle SPEC-085 verify`, tick the build line of the
   spec's timeline, commit, and push `spec/mpf-harness-models`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>
