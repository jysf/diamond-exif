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
  id: HANDOFF-229
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-24
  status: accepted                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-081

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
  duration_minutes: null
  branch: spec/public-api-review
  pr: 128
  completed_at: 2026-12-24         # YYYY-MM-DD
  notes: "Verified at 453f66ac. tokens_total and duration_minutes are null: the orchestrator records both from the task notification."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-229: Public API stability tiers and a snapshot guard (SPEC-081) (verify)

## Delegation Summary

`claude-opus-5-5` (architect) hands SPEC-081 to an independent
`claude-opus-5-5` verifier. You did not write this code. Judge it against the
spec and DEC-027, not against the builder's account of it. Return exactly one
verdict:
- ✅ approved;
- ⚠ a punch list, each item with file:line and the fix;
- ❌ rejected, with the reason.

- **Branch:** `spec/public-api-review`, PR jysf/diamond-exif#128.
  Do not commit code. Write only this handoff's Handback section and its
  `handback:` front matter, then commit and push that alone.
- **Read first, in order:**
  1. `AGENTS.md`;
  2. `decisions/DEC-027-public-api-stability-tiers-and-snapshot-guard.md`;
  3. the whole spec,
     `projects/PROJ-001-diamond-exif-m1/specs/SPEC-081-public-api-stability-tiers-and-a-snapshot-guard.md`.
     Its "The rule" and Acceptance Criteria are what you verify;
  4. the diff: `git diff f78597fc..HEAD` (the design commit is `f78597fc`);
  5. the build handback in
     `projects/PROJ-001-diamond-exif-m1/handoffs/HANDOFF-228-build-public-api-stability-tiers-and-a-snapshot-guard.md`,
     as a claim to check, not as evidence. It lists deviations; judge each.

## What to check

1. **The snapshot is complete and true.** Build rustdoc JSON yourself with
   `cargo +nightly-2026-07-11 rustdoc --lib --locked -- -Z unstable-options
   --output-format json`, into a target directory of your own. Then write
   your own independent lister (do not reuse `api-snapshot.sh`'s Python).
   - Every public item reachable from the crate root appears exactly once,
     at its canonical public path, and nothing private appears. Report any
     item missing on either side.
   - The tiers match DEC-027 item by item. In particular, `ByteOrder` and
     `IfdKind` are `stable`, everything under the six unstable modules is
     `unstable`, and every root re-export has a `use` line.
   - Fields, variants, inherent methods, associated consts and non-synthetic,
     non-blanket trait impls are listed. Check a sample of each against the
     source.
   - The file is sorted, and `scripts/api-snapshot.sh` rewrites it
     byte-for-byte.
2. **Signatures are rendered faithfully.** Pick at least 15 signatures that
   use generics, where-clauses, lifetimes, `impl Trait`, slices or arrays,
   tuples, `Option` or `Result`, `&mut`, or associated consts. Compare each
   with the source. Confirm that an unhandled type form is an error naming
   the item, never a placeholder: feed the renderer a form it lacks, or show
   from the code that every branch is covered or errors.
3. **The check catches what it must.** In a scratch worktree, run the red
   proof and confirm the control passes and all nine cases fail, each naming
   its item. Read each mutation in `api-check-red-proof.sh`: does it plant
   what the spec's list says? Cases 4, 5 and 6 were changed so the copy
   compiles; case 6 uses a type alias. Judge whether each still tests what
   the spec meant. Then plant faults of your own, one at a time, and run
   `--check` against the committed snapshot. Include at least:
   - a signature change that renders identically if the renderer is lossy,
     for example `&[u8]` to `&[u8; 4]`, `&T` to `&mut T`, or a changed
     lifetime or generic bound;
   - a root re-export retargeted to a different item of the same name;
   - a method's visibility narrowed to `pub(crate)`;
   - `#[non_exhaustive]` removed from a stable enum;
   - a new stable item whose signature names an unstable type only inside a
     generic argument (for example `Option<&tiff::Ifd>`). It must fail the
     tier check with the snapshot regenerated.
4. **The tier check's rule.** A stable `use` that targets an unstable item
   is counted as a tier violation, a deviation the builder made. Decide
   whether it is consistent with DEC-027, and whether any current line hits
   it. Confirm that write mode writes the snapshot and then fails on a
   violation, and that `--check` fails on a violation even when the
   snapshot matches.
5. **The format pin.** With the override variable set, a `format_version`
   other than 60 fails, naming both numbers. Confirm that the variable
   cannot change a normal run's result.
6. **Drift from the spec's text.** The spec writes the `use` line as
   `stable use exif_core::StripPolicy = exif_core::policy::StripPolicy`.
   The snapshot uses `: `. Also judge the `#[non_exhaustive]` and
   private-fields flags, and the skipped `StructuralPartialEq` impls. For
   each, say whether the spec text or the code should change. Wording fixes
   go on a punch list only if they matter to a reader of the snapshot.
7. **Docs, recipes and CI.**
   - The six unstable module paragraphs, the two types' stable notes and
     the crate's `# Stability` section say what the spec's point 3 says.
     The "pin one exactly" sentence is kept.
   - `cargo doc --no-deps` adds no warnings.
   - The `app.just` recipes run.
   - The `api` job in `ci.yml`:
     - it runs on `ubuntu-latest`;
     - it pins `nightly-2026-07-11`;
     - it runs `--check` and then the red proof;
     - its comment says what the spec says.
     Read it as YAML, and check that an action it uses at `@master` is
     acceptable next to the other jobs' pins.
   - The CHANGELOG `### API` entry and the toolchain-brief line are
     accurate.
8. **Nothing else moves.** `src/` changes are doc comments only. No item is
   renamed, hidden or moved. `fuzz/Cargo.lock` and `Cargo.lock` are
   untouched.
9. **Gates, your own runs on HEAD.**
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast`: 0 failed and
     0 SKIP lines;
   - `just lint`, `cargo +stable clippy --all-targets -- -D warnings`,
     `RUSTUP_TOOLCHAIN=1.90.0 cargo fmt --check` and `just validate`;
   - `just api-check` and `just api-check-red-proof`.
   - Bash scripts: run `shellcheck` if it is installed, and confirm that
     `set -euo pipefail` or the house equivalent is used.

## Toolchain and housekeeping

- `export RUSTUP_TOOLCHAIN=1.90.0`, with `~/.cargo/bin` first in PATH.
  `nightly-2026-07-11` is installed; its rustdoc JSON is format_version 60.
  macOS has no `timeout`: use `perl -e 'alarm N; exec @ARGV' --`.
- The worktree is
  `/Users/jyashinsky/PSeven/experiments/crustimg_redo_plus/diamond-exif/.claude/worktrees/exciting-williams-fc4ccd`.
  Plant faults only in a scratch worktree under
  `/private/tmp/claude-501/spec081-verify/` (`git worktree add --detach`),
  and remove it when done. Use absolute paths, and never `cd` to the main
  repository.
- Never run a bare `git stash`. Never commit `decisions/INDEX.md`. Leave
  `fuzz/Cargo.lock` unmodified. Never kill a process you did not start.
  Never merge or enable auto-merge. Leave no background processes.
- The full suite takes about 12 minutes; run it in the background.
- Commit messages end
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Return Criteria — how to hand back

1. Fill the `handback:` front matter: `status`, `agent`, `verdict`,
   `basis: agent-result`, `branch`, `pr: 128` and `completed_at`. Set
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

- **Branch / PR:** spec/public-api-review, jysf/diamond-exif#128
- **Completed at:** 2026-12-24
- **All acceptance criteria met?** yes as written (AC1-AC5), with one gap in the tier check against "The rule" point 2 (punch item 1).
- **For `verify`:** ⚠ PUNCH LIST (at 453f66ac): one item.

**Punch list**

1. `scripts/api-snapshot.sh:619` and `:626`. The tier check skips the generics and where-clauses of structs and enums, because both `emit("struct", ...)` and `emit("enum", ...)` pass `[]` as refs. A planted `pub struct VStruct<T: Into<crate::tiff::Ifd>>(pub u8, PhantomData<T>)` in `policy` (stable) wrote `stable struct exif_core::policy::VStruct: <T: core::convert::Into<exif_core::tiff::Ifd>> (private fields)`, and `--check` passed with exit 0. A `pub enum VEnum<T> where T: Into<crate::tiff::Ifd>` did the same. No current item hits this, because the crate has no generic types with bounds. **Fix:** right after `generics = ...` at `:606` and `:622`, add `generic_refs = list(R.refs)`. For the struct, `emit_fields` calls `R.start` and resets the refs, so the copy is needed. Then pass `generic_refs` instead of `[]` at `:619` and `:626`. Optionally add a case 7b to `api-check-red-proof.sh` with the planted struct.

**Evidence per check**

1. **Snapshot complete and true.**
   - I built rustdoc JSON myself (nightly-2026-07-11, format_version 60, 3886 index entries) into a separate target. I wrote an independent lister: a BFS over public modules, following `use`, with canonical path = defined path if reachable, else the shortest.
   - (tier, kind, path) sets: 1015 = 1015, identical. `use` targets were included. The only difference was a bug in my own lister, which tiered root-level `mod` lines as stable.
   - Trait impls: 466 = 466, identical per (trait, type), once generics were stripped.
   - Sorted, no duplicates, 1481 lines: 760 stable, 721 unstable. Per-kind counts match the build handback exactly.
   - `ByteOrder`/`IfdKind`: all 29 lines naming them at their own path are `stable`. The 3 `unstable` lines are `tiff::Container::byte_order`, `ifd_of_kind` and `Ifd::kind`, which are unstable methods that name them. That is correct.
   - No `unstable` line lies outside the six modules, and no `stable` line lies inside them except the two types.
   - All 8 root re-exports have `use` lines. DEC-027's context table says 6, but its tier list names 8.
   - `scripts/api-snapshot.sh` rewrites the file byte-for-byte (`git status` clean after a write).
2. **Signatures.** 20 compared with source, all faithful:
   - `exif_block` (`fn<'a>`, `&'a [u8]`);
   - `read_with` (`&'a mut Vec`);
   - `write_into` (`&mut [u8]`, `Result<()>`);
   - `EditPlan::patch` (`&mut self`);
   - `validate`, `apply`, `sanitize`, `render_csv`, `status_of` (`FileResult<'_>`);
   - `findings_in` (`impl Iterator<Item = &Finding<'a>>`);
   - `Category::ALL` (assoc-const `[Category; 16]`);
   - `heic_box_category` (`[u8; 4]`);
   - `IsoBox::usertype` (`Option<&'a [u8; 16]>`);
   - `HeicExifBlock::container` (`Result<&Container<'a>, &Error>`);
   - `payload_range` (`Option<Range<usize>>`);
   - `error::Result` (`<T> = Result<T, Error>`);
   - variants `ItemKind::Tag{..}` and `ContainerKind::Unsupported(..)`;
   - consts.

   Forms the crate does not use, in planted functions: const generics, lifetime bounds, where-clauses, `fn` pointers, `dyn Trait + Send`, `Fn(&u8) -> u8` sugar, `*const`, tuples and `<I as Iterator>::Item`. All rendered correctly. rustdoc merges inline bounds into the where-clause, and the renderer reproduces that faithfully.

   An unhandled form is an error: I replaced `status_of`'s input type in the JSON with a `pat` type. The output was `ERROR: exif_core::report::status_of: type form 'pat' that the renderer does not handle`, exit 2, and no file was written. Every `ty`/`args`/`bound`/`gparam`/`where` branch ends in `self.err`.
3. **Red proof and planted faults.**
   - Red proof in a scratch worktree: control green, 9/9 red, each naming its item.
   - Mutations: case 4 (`impl Into<StripSpec>`) is a genuine stable signature change. Case 5 adds a variant. Case 6 changes the field's rendered type through an alias, which still tests that a field-type change shows. Each still tests what the spec meant.
   - My faults, one at a time, each run with `--check` against the committed snapshot:
     - `&FileResult` to `&mut`: red;
     - `&[FileEntry]` to `&[FileEntry; 4]`: red;
     - `&BlockOptions` to `&'a BlockOptions`: red;
     - `&'a mut Vec` to `&'a Vec`: red;
     - a generic bound `T: Clone` to `T: Copy` (against a regenerated snapshot): red;
     - root `Error` retargeted to `write::StripError as Error`: red (`-stable use exif_core::Error: exif_core::error::Error`);
     - root `Result` retargeted to `core::result::Result`: red ("re-export ... names an item outside this crate");
     - `StripSpec::is_subset_of` narrowed to `pub(crate)`: red;
     - `#[non_exhaustive]` removed from `StripPolicy`: red;
     - new stable `fn(Option<&tiff::Ifd>) -> Result<(), [tiff::Entry; 2]>` with the snapshot regenerated: write mode wrote the file and exited 1, and `--check` printed "matches" but exited 1 with TIER VIOLATION for both `tiff::Ifd` and `tiff::Entry`;
     - `impl From<&tiff::Ifd> for StripSpec`: TIER VIOLATION.
   - Gap found: generic bounds on structs and enums (punch item 1).
   - A same-name retarget of `write::ExifBlock` to `jpeg::ExifBlock` did not compile, so the root retarget stands in for it.
4. **Tier rule for `use`.** A stable `use` targeting an unstable item is a tier violation. This is consistent with DEC-027: it would put an unstable item at a stable path, which is a promise DEC-027 reserves for an amendment. No current line hits it: no stable `use` targets one of the six modules. Write mode writes and then fails, and `--check` fails on a violation even when the snapshot matches (both shown in check 3).
5. **Format pin.** With `API_SNAPSHOT_EXPECT_FORMAT_VERSION=59`, the run fails with "format_version is 60 (found), but this script expects 59", exit 1. Set to 60, it passes. Nothing in `ci.yml`, `app.just` or `justfile` sets either override variable. The red proof sets it per command (`env`), not exported. So a normal run cannot be affected, unless someone deliberately exports it.
6. **Drift from the spec text.**
   - `use` lines use `: `, not `=`: keep the code, since it follows the spec's own line shape `<path>[: <signature>]`, and amend the spec's example.
   - `#[non_exhaustive]`, `(private fields)`/`(private variants)` and variant discriminants: keep them, because removing any is a breaking change and my removal of `#[non_exhaustive]` was caught only through them. Add them to the spec's rule.
   - Skipping `StructuralPartialEq`: keep it. It is a derive artefact, and the `PartialEq` line remains. Record it in the spec.
   - All three are spec-text updates for ship. None goes on the punch list.
7. **Docs, recipes, CI.**
   - The six module paragraphs, the two types' "Stable (DEC-027)" notes and the crate `# Stability` section say what the spec's point 3 says. "pin one exactly" is kept at `src/lib.rs:3`.
   - `cargo doc --no-deps`: 0 warnings, the same as at `f78597fc`, and `RUSTDOCFLAGS='-D warnings'` is clean.
   - `just api-snapshot`, `api-check` and `api-check-red-proof` all run.
   - The `api` job, parsed as YAML: `ubuntu-latest`; `dtolnay/rust-toolchain@master` with `toolchain: nightly-2026-07-11`; `--check`, then the red proof; and a comment that matches the spec. `@master` with a `toolchain:` input is that action's documented form for an arbitrary toolchain. Every other job also uses a branch ref (`@stable`, `@nightly`, `@1.90.0`), so it is acceptable.
   - The CHANGELOG `### API` entry and the toolchain-brief line are accurate.
8. **Nothing else moves.** `git diff f78597fc..HEAD -- src` has only `//!`/`///` lines. `Cargo.lock` and `fuzz/Cargo.lock` are untouched. No item was renamed, hidden or moved: the snapshot's paths equal my independent walk.
9. **Gates, my runs on 453f66ac.**
   - `DIAMOND_EXIF_REQUIRE_ORACLE=1 cargo test --no-fail-fast` (1.90.0): 63 binaries, 2483 passed, 0 failed, 35 ignored, 0 SKIP lines, EXIT=0.
   - `just lint`, `cargo +stable clippy --all-targets -- -D warnings`, `cargo fmt --check` (1.90.0) and `just validate`: all pass.
   - `just api-check` and `just api-check-red-proof`: pass.
   - `shellcheck -x scripts/api-*.sh`: clean. Without `-x` there is only SC1091 (info) on sourcing `_lib.sh`, which `lint-red-proof.sh` has too.
   - Both scripts use `set -euo pipefail`.

### Cost self-report

- **Tokens (total):** null (the orchestrator records it from the task notification)
- **Estimated USD:** null
- **Duration (minutes):** null (the orchestrator records it)
- **Source of the number:** harness report, recorded by the orchestrator

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** the builder's five deviations, judged:
  - the flags and discriminants: keep, and amend the spec;
  - the `StructuralPartialEq` skip: keep, and amend the spec;
  - the `use` tier rule: consistent with DEC-027, keep;
  - write-then-fail: needed by case 7, keep;
  - compiling mutations for cases 4, 5 and 6: they still test what the spec meant.

  Also: the `use` separator is `: `, not the spec's `=`, so amend the spec's example.
- **Follow-up work identified:** none beyond punch item 1.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing much. "Retarget a root re-export to an item of the same name" has no natural candidate in this crate, because no two root-exportable items share a name, so I used an alias.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — Whether the tier check covers type-level generics and bounds, not only function signatures. The spec's "a stable line's signature" implies it does, and the code does not.

3. **If you did this task again, what would you do differently?**
   — Plant the renderer's unused forms (generics, bounds, `dyn`, fn pointers) on struct and enum declarations as well as on functions from the start. That is where the gap was.
