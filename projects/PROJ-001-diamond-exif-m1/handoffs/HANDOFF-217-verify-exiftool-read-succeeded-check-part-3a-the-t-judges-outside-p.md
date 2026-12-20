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
  id: HANDOFF-217
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-20
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-076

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
  basis: agent-result             # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 45
  branch: spec/exiftool-absence-judges-3
  pr: 123
  completed_at: 2026-12-20        # YYYY-MM-DD
  notes: "tokens_total is null: the verifier cannot see its own usage; the orchestrator records it from the task notification. duration_minutes is an estimate." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-217: ExifTool read-succeeded check, part 3a: the -T judges outside part 1 (SPEC-076) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-076 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec, not against the builder's account of it. Return exactly one verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/exiftool-absence-judges-3`, PR jysf/diamond-exif#123.
  Do not commit code. Write only this handoff's `## Handback

### Execution notes

- **Branch / PR:** `spec/exiftool-absence-judges-3`, jysf/diamond-exif#123
- **Completed at:** 2026-12-20
- **All acceptance criteria met?** yes (AC1–AC7, checked independently below)
- **For `verify`:** ✅ APPROVED at `133f1b04`

**Check 1, every reading is checked (grep, not the handback).** Every
`tools::parse_record`, `run_exiftool`, `run_exiftool_full`,
`i3_records::parse_record` and `read_bytes` use in the seven 3a files and
`writer_mutants.rs` goes through a check before its answer is used:
- records: `audit_heic_oracle.rs:69-70` and `audit_png_webp_oracle.rs:70-71`
  (`load_record`; every `read_record` use, `:180`, `:505`, `:350`, `:482` and
  both `live_presence`, goes through it), `budget_oracle.rs:57-58` (both
  `hostile::RECORD` loads now share `read_record`), `mutation_oracle.rs:97-98`,
  `:806-807`, `:827-828`, `png_/webp_/heic_mutation_oracle` `theirs_text`
  (`:112`, `:114`, `:106`; the pin records load through `theirs`),
  `writer_mutants.rs:105-108`;
- live with a record, `check_live_read`, on the same temp file before it is
  removed: `audit_heic_oracle.rs:539`, `audit_png_webp_oracle.rs:524`,
  `budget_oracle.rs:118`;
- live without a record, `check_direct_live_read`: `mutation_oracle.rs:638`,
  `:1426`, `png_mutation_oracle.rs:506`, `webp_mutation_oracle.rs:582`
  (`heic_mutation_oracle` has no live run);
- `writer_mutants.rs:81-83`: `read_bytes`' evidence through `check_direct_read`.

Exceptions, ruled: `audit_png_webp_oracle.rs:820` and `:908` (`run_tool` in the
keyword and raw-profile tests) are the spec's Non-Goals: every name must print,
so an unread file fails them. `budget_oracle`'s `check_dir` (`:186`) only
hashes record bytes and uses no reading. All three are right to stay out.

Mutation: `tools::exiftool_evidence` returning `("txt", "-")` fails all 9 live
3a tests, each at its `read.unwrap` with a `check_read:` message naming the
record or label (both presence judges, the budget live test, the TIFF and JPEG
mutated-bytes tests, the PNG/WebP `byte_mutation_*` GPS and truncation tests).
The only other test the filter matched, `jpeg_byte_mutation_keeps_the_jpeg_layer_clean...`,
runs no ExifTool. `writer_mutants` does not use `exiftool_evidence`, so I also
forced its output evidence to `TXT`: W1–W4 all fail with
`i3_read: Wn output (read as .png|.webp): ExifTool read it as "TXT"`.

**Check 2, the rule matches the spec.** Every loader uses
`oracle::family_of_record(name)`. The three live runs with a record use
`check_live_read`, which compares the live evidence to the record's.
`check_direct_live_read` (`read_check.rs:55-71`) requires `read_succeeded` and
has no table. `writer_mutants` checks the record (`check_record_read`, before
any probe is built) and the live output (`check_direct_read`). Rule 4: both
live presence tests call `live_presence` once per case into `readings`, and the
stale comparison reuses them. The builder reports 44.70 → 41.21 s (HEIC) and
36.65 → 31.79 s (PNG/WebP). I did not re-time them.

**The architect's seed-reading rule is right.** I checked it against
`examples/oracle_record.rs`. `png_chunks` seeds run on the committed file
(`:460-461`, "read from the committed file itself, not a copy"; so does
`png_oracle.rs:747-749`). `webp_riff` seeds run on a `.webp` temp copy (`:572`),
`heic_boxes` seeds on a `.heic` copy (`:665`), and the hand-built PNG, WebP and
HEIC fixtures on family-extension temp copies (`:429`, `:543`, `:636`). The
hostile record uses `temp_file_for` (`.tif`, `:262`), the same as the budget
live run. The mutated-bytes runs have no record. The writer-mutant output is
read as `fx.ext`. So nothing else in 3a reads a file differently from how its
record was made. One side effect: the PNG presence judge's `-T` run on
`png_chunks` seeds now also reads the extensionless committed file (before, it
read a `.png` copy). This matches the record, and every pin and the stale
comparison still pass unchanged.

**Check 3, the red tests are honest.** I worked in a scratch worktree at
`133f1b04`, disabled one check at a time, and ran all 13 `red_*` tests in the
seven binaries each time:

| Disabled | Failed (the rest pass) | Where |
|---|---|---|
| `audit_heic_oracle` `load_record` check | `red_replay_record_read_as_txt`, `red_audit_heic_pinned_row_must_match` | `:603`, `:619` expect_err |
| `audit_png_webp_oracle` `load_record` | `red_replay_record_read_as_txt` | `:941` |
| `budget_oracle` `load_record` | `red_replay_record_read_as_txt` | `:904` |
| `mutation_oracle` `theirs_text` | `red_replay_record_read_as_txt` | `:2230` |
| `mutation_oracle` `jpeg_theirs_text` | `red_replay_jpeg_record_read_as_txt` | `:2246` |
| `mutation_oracle` `jpeg_theirs_record_text` | `red_replay_jpeg_record_read_as_txt` | `:2256` (pin half) |
| `png_mutation_oracle` `theirs_text` | `red_replay_record_read_as_txt` | `:913` |
| `webp_mutation_oracle` `theirs_text` | `red_replay_record_read_as_txt` | `:1015` |
| `heic_mutation_oracle` `theirs_text` | `red_replay_record_read_as_txt` | `:687` |
| exemption match, `Some(row) if true \|\| (...)` | `red_audit_heic_pinned_row_must_match` | `:619` |
| `check_direct_live_read`, `if false && (...)` | `red_direct_live_plain_text_png`, `red_direct_live_random_bytes_webp` | `:936`, `:961` |
| `writer_mutants` `check_record_read` | `red_writer_mutant_record_read` | `:991` (the run completed `Ok`) |
| `writer_mutants` `check_direct_read` | `red_writer_mutant_output_read` | `:1007` |

This matches the builder's table exactly. In every case only the matching red
test fails, and it fails at its own `expect_err`. When green, each asserts its
message: the AC1/AC2 tests assert `contains("check_read")`, name and
`txt`/`READ_FAILS`, which is the SPEC-071 precedent (`jpeg_oracle.rs:1741`,
`heic_oracle.rs:2220`). The direct and writer tests assert
`starts_with("check_read:")` or `starts_with("i3_read:")`. AC3's two tests go
through `live_gate`, so they skip loudly without ExifTool and panic under
`DIAMOND_EXIF_REQUIRE_ORACLE=1`.

Ruling on the extra `red_writer_mutant_output_read`: keep it. It is the only
red proof of the spec's "the live output evidence is checked" (AC4). It needs
the case-insensitive `txt` because the I3 `-H` evidence prints `TXT`, and the
message's label (`spec076 output`) contains no `txt` of its own, so the match
cannot pass by accident. The scratch worktree is removed.

**Check 4, nothing else moves.**
- `git diff --stat origin/main...HEAD -- tests/oracle-fixtures` is empty.
- The diff touches no `READS_MORE`/`LOCATES_MORE` row, pin, table or count
  (grep of the `tests` diff).
- The full suite passes with every judge, pin and mutant assertion unchanged.
- `writer_mutants::run` is now `run_on_record(m, live, None).unwrap_or_else(panic)`.
  Every former panic is still a panic with the same text, including the
  `read_bytes` failure, now carried through `read_output`'s `Err`. The two
  checks are the only new `Err` sources, and `Results` is built as before.

**Check 5, gates (run by me on `133f1b04`):**
- `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 2437 passed,
  0 failed, 35 ignored, 0 `SKIP` lines, exit 0.
- `just lint`, `cargo +stable clippy --all-targets -- -D warnings`,
  `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate` (77
  artifacts) all pass.
- The working tree stayed clean; `fuzz/Cargo.lock` is untouched.

**Check 6, text.**
- The CHANGELOG entry is accurate and test-only.
- The `read_check.rs` module doc and the `check_direct_live_read` doc are
  accurate.
- The seed-reading comment (`audit_png_webp_oracle.rs:281-293`) cites the
  recorder lines correctly. One nit: it says `:441-455`, but the read itself is
  at `:460-461`; `:441-455` is the seed loop header. This is harmless.
- The spec matches the code.
- Not a defect: the STAGE-021 backlog line still says `SPEC-076 (build)`;
  ship updates it.

### Cost self-report

- **Tokens (total):** null. The verifier cannot see its own usage; the
  orchestrator records it from the task notification.
- **Estimated USD:** null
- **Duration (minutes):** about 45 (estimate)
- **Source of the number:** none available to the agent (harness report via the orchestrator)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - The builder's deviations stand:
    - the per-family seed reading (architect-approved, and checked above);
    - the extra `red_writer_mutant_output_read`;
    - the `run_on_record`/`read_output` split.
  - None needs a DEC; the seed rule is recorded in the code comment and the
    spec timeline.
- **Follow-up work identified:** none new (3b–3e are already on the backlog)

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The handoff's list of disable points made the red proof
   mechanical.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Not for 3a. The rule that live checks read each input the way the recorder
   did belongs in the 3b–3e designs, which read more inputs live.

3. **If you did this task again, what would you do differently?**
   — I would start the scratch build alongside the full suite, with a separate
   target directory, instead of waiting for the suite to finish first.
