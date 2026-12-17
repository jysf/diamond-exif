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
  id: HANDOFF-173
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-16
  status: pending                  # pending | accepted | completed | rejected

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

# HANDOFF-173: HEIC read parity against ExifTool (SPEC-062) (build)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-062 to `claude-sonnet-5-5` (implementer) for **build**. This is an **L** spec, and it applies the SPEC-031 and SPEC-034 parity apparatus (PNG and WebP) to HEIC.

**The spec is the contract:** `projects/PROJ-001-diamond-exif-m1/specs/SPEC-062-heic-read-parity-against-exiftool-sips-exiftool-fixtures-bot.md`. Read its "Measured at design" table, Fixtures, "What is compared", Acceptance Criteria and Failing Tests. They are normative, and this handoff does not repeat them.

- **Branch:** `chore/spec-062-heic-read-parity` (PR to be opened by the architect before you start; it will be named in the kickoff message). Commit and push there.
- **Base:** `main` at `eb3e3094` (PR #107, SPEC-064, merged).
- **Already committed in the design commit:** six `sips` + ExifTool fixtures in `tests/fixtures/heic/`, with recipes in its README. The bytes are the fixture: never regenerate them, and never run `sips`.

## Context the Receiving Agent Needs

### Read, in this order
1. `AGENTS.md`, especially §12 and §15, and `guidance/toolchain-brief.md`.
2. **The spec,** all of it.
3. **SPEC-034 (done)** in `projects/PROJ-001-diamond-exif-m1/specs/done/`: how the WebP parity was built. Read its reflection for what its verify found.
4. **The code to mirror:**
   - `tests/webp_oracle.rs` and `tests/support/oracle_webp.rs`;
   - in `tests/support/oracle.rs`: `read_ours_webp`, `WEBP_FIRST_BLOCK_WINS`, `WEBP_REGION_SELECTORS`, `read_webp_regions`, `read_webp_all`, `diff_webp`, `webp_warning_lines`, `compare_webp`, `KNOWN_DIVERGENCES`, `Divergence` and `WEBP_COMMAND`;
   - `examples/oracle_record.rs` (`record_webp`) and how `just oracle-record` calls it;
   - `tests/support/tools.rs` and `tests/support/probe.rs`.
5. **The reader:**
   - `src/heic/metadata.rs`: `read_with`, `HeicMetadata::exif_blocks`, `regions`, `issues`, `unread_items` and `HeicRegion`.
   - DEC-025 and DEC-026, with their amendments. DEC-026's "Recorded differences" list is what the divergences point to.
6. **`guidance/questions.yaml`:** the `webp-iccp-profile-not-validated` and `webp-xmp-content-not-parsed` entries are the pattern for the new ones.

### The design's measurement, in one paragraph
- **The model:** HEIC uses WebP's per-selector model over Exif items in item-ID order. The first item wins ImageWidth, ImageHeight, Orientation and XResolution; the last wins the other 16.
- **The `sips` + ExifTool files:** in both byte orders and tiled, they agree on every selector.
- **The seeds:** 210 of 218 agree on per-selector presence. The 8 that differ are all DEC-026 recorded differences, and the 3 where ExifTool reads more have `unread_items() == 1`.
- **ICC and XMP:** we locate and ExifTool validates (ICC) or parses (XMP). That gives two divergence families, as in WebP.
- **The TIFF gap:** an IFD0 without its next-IFD pointer is read by ExifTool and not by us. That is SPEC-066's, and is pinned here.

The scratch builders and probe used are under `/private/tmp/claude-501/spec062d/` and `/private/tmp/claude-501/spec062/hb.py`. Read them for shapes; rebuild everything in Rust; do not commit them.

### Constraints
- **Spec constraints:** `test-before-implementation`, `oracle-must-be-shown-red`, `exiftool-never-linked`, `panic-free-library`, `forbid-unsafe-code`, `no-io-in-library`, `no-new-top-level-deps-without-decision`.
- **Process:** red commits first, then green. Show each red failure with its printed line.
- **Builder independence:** `oracle_heic.rs` must share no code with `src/`, `examples/fuzz_seeds.rs`, `tests/support/heic_shapes.rs`, `tests/support/heic_item_shapes.rs` or the fuzz models. Say so in a comment.
- No `#[allow]`. Leave `fuzz/Cargo.lock` unmodified. Seeds and the `exiftool-heic-items` records stay unchanged, unless a reader bug needs a seed.

### Toolchain
- `export RUSTUP_TOOLCHAIN=1.90.0 PATH=$HOME/.cargo/bin:$PATH`, and stable clippy as well.
- macOS has no `timeout`. Use `perl -e 'alarm N; exec @ARGV' --`, and run every ExifTool call under an alarm.
- ExifTool 13.55: run it, never read its source, never pass `-m`.
- Use `cargo test --no-fail-fast` to see every failing expectation. BSD `sed -i` needs `''`; prefer perl for scratch mutants, and confirm each one took.

## Checkpoints (commit at each)

1. **Builder and fixture list:** `oracle_heic.rs` with `wrapped()`, `shapes()`, `files()` and `fixtures()`. The determinism, naming, wrapped-bytes and committed-files tests go red, then green.
2. **Comparator:** `read_ours_heic` and the rest in `oracle.rs`, plus `record_heic`. Record every fixture and seed, and the warnings record.
3. **Replay, live and the skip:** the replay, header, record-set, live and skip tests.
4. **The model, regions, header rules and container independence.**
5. **Divergences:** `KNOWN_DIVERGENCES` entries, `questions.yaml`, the reads-less-is-counted test, the warning table, and `a_divergence_that_stops_being_one_fails`.
6. **The replay-and-perturb red-proof, then the gates.**

## Expected Deliverables

Write these into this file's `## Handback` → Execution notes:
1. The SHAs of each red and green commit, with each red failure's printed line.
2. The fixture list with counts:
   - wrapped, shapes, files and seeds;
   - records written;
   - each shape's measured result beside the spec table's expectation, with every mismatch under "Decided where the spec is wrong".
3. **Every `KNOWN_DIVERGENCES` entry:** fixture, selector, which side reads more, the `unread_items()` value, and its question id.
4. **The warning table** as pinned.
5. **Any reader bug found:** the fix, its regression test, and any seed added.
6. **AC evidence:**
   - `just oracle-record` run twice with no diff;
   - `git diff --stat origin/main -- fuzz/seeds tests/oracle-fixtures/exiftool-heic-items`;
   - the replay-and-perturb output, control first.
7. **Gates, all after your last edit:**
   - `just lint`, `just lint-fuzz` (tree clean after), `cargo fmt --check`, stable clippy;
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 just test` (pass and `SKIP` counts);
   - `just validate`, `just cost-audit`, `just forbid-unsafe`;
   - the live seed sweep's wall time.

## Out of Scope

- Mutated-copy red-proofs: SPEC-065.
- The TIFF next-IFD rule: SPEC-066.
- Audit wiring: SPEC-063.
- Any write path. Comparing XMP or ICC values beyond presence. Running `sips`.

## Return Criteria — how to hand back

**On success:**
1. Fill the `handback:` front matter: `basis: agent-result`, and `tokens_total: null` with a note that the orchestrator records it from the harness. Do not estimate tokens or duration.
2. Fill the `## Handback` section and its reflection.
3. Set `handoff.status` and `handback.status` → `completed`, and the spec's `task.cycle` → `verify`.
4. Tick the timeline's build line: `- [x] build — HANDOFF-173 (claude-sonnet-5-5): …`.
5. Commit and push. Use Conventional Commits naming SPEC-062, each ending `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Do not merge or enable auto-merge.

**If blocked:** fill what you can; set `handoff.status` → `rejected`, `handback.status` → `blocked`, and the spec's `task.blocked: true`; add a question to `guidance/questions.yaml`; commit and push.

### Housekeeping
- The worktree is `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`. Never cd to the main repository.
- Never commit `decisions/INDEX.md`. Never run a bare `git stash`. Never kill a process you did not start. Leave no background processes, and do not hand back while a test run is still going.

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
