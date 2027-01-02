# Fuzzing

How diamond-exif is fuzzed, how to start the 24 h run on GitHub, and how to read it. The rule
is the constraint `fuzz-target-per-surface`: a fuzz target per input surface, a 60 s smoke on
every change, and a clean 24 h run of every target before a milestone ships. The workflow is
SPEC-084; the toolchain facts for a cold build are in `guidance/toolchain-brief.md`.

## The targets and the 60 s smoke

`fuzz/` is a separate, unpublished cargo graph (DEC-004; cargo-fuzz, libFuzzer, AddressSanitizer).
Its 13 targets are the `[[bin]]`s of `fuzz/Cargo.toml`: `tiff_ifd`, `jpeg_segments`, `audit`,
`audit_render`, `cli_args`, `rewrite_jpeg`, `png_chunks`, `webp_riff`, `heic_boxes`,
`rewrite_tiff`, `rewrite_png`, `rewrite_webp` and `exif_block`.

The committed seeds are in `fuzz/seeds/<target>/`. `fuzz/corpus/` (where libFuzzer writes new
units) and `fuzz/artifacts/` (where it writes a crashing input) are git-ignored.

The smoke is the CI job `fuzz-smoke`, one leg per target, and `just fuzz-smoke [TARGET]` locally:

```text
cargo +nightly fuzz run <t> fuzz/corpus/<t> fuzz/seeds/<t> -- -max_total_time=60
```

**A new target is a new entry in three lists**: `fuzz-smoke`'s matrix in
`.github/workflows/ci.yml`, the matrix in `.github/workflows/fuzz-chunk.yml`, and the options of
the `target` input in `.github/workflows/fuzz-long.yml`. `tests/ci_layout.rs` compares all three
with the `[[bin]]` names and fails if any differs.

## The 24 h run

A hosted job is cancelled after 6 hours, setup included, so the run is the `fuzz-long` workflow
(`.github/workflows/fuzz-long.yml`): **five chained chunks of 17,280 s (4.8 hours) per target**,
86,400 s of fuzzing in all. `fuzz-long.yml` calls the reusable `fuzz-chunk.yml` five times
(`chunk-1` to `chunk-5`, each needing the one before). `fuzz-chunk.yml` is one job with a matrix of
the 13 targets and a 330-minute timeout, so one chunk is 13 parallel legs. The five chunks of a
target run one after another.

Each leg installs `nightly-2026-07-11` and `cargo-fuzz` 0.13.2 (both pinned) and runs
`scripts/fuzz-long.sh chunk <target> <n> <seconds> <record>`: the smoke's directories and flags
with `-max_total_time=<seconds> -print_final_stats=1`. Nothing minimises or merges the corpus
between chunks.

- **The corpus is carried.** A leg uploads `fuzz/corpus/<target>` as the artifact
  `corpus-<target>-<chunk>`, and the next chunk downloads it before fuzzing.
- **A crash stops that target's chain.** The leg fails and uploads `fuzz/artifacts/` as
  `crash-<target>-<chunk>`. The next chunk of that target finds a record that is not
  `result=clean`, and each chunk after it finds no record; each writes a warning, fuzzes nothing
  and writes no record. The other targets carry on.
- **Stats.** Every leg that fuzzes writes one record, uploaded as `stats-<target>-<chunk>`. It is
  `key=value` lines: `target`, `chunk`, `requested_seconds`, `code` (the id of the code that was
  fuzzed, what `scripts/fuzz-long.sh code` prints: a hash of the committed trees of `src/` and
  `fuzz/`, of `Cargo.toml` and of the pinned nightly's name, or `uncommitted` if those paths have
  changes no commit holds; a commit that touches only other paths leaves it the same),
  `fuzzed_seconds` (libFuzzer's
  `Done N runs in S second(s)` line: what ran, which can exceed the request), `runs`
  (`stat::number_of_executed_units`), `new_units` (`stat::new_units_added`, which counts every
  unit added, so it can exceed the growth of the corpus), `peak_rss_mb`, `corpus_start` (the files
  in `fuzz/corpus/<target>` before the run), `corpus_end` (after it), `result` (`clean` or
  `crash`) and, for a crash, `crash_file`. A crashed chunk still writes its record.

### Starting it

- **The full run, on `main`:** `gh workflow run fuzz-long.yml --ref main`, or Actions, `fuzz-long`,
  Run workflow. The input `chunk_seconds` defaults to 17280. It takes about 25 hours. Only a
  `workflow_dispatch` or a push to `fuzz-long/**` starts it; a pull request does not.
- **A trial run:** a push to a branch named `fuzz-long/<anything>` runs the same workflow with
  60 s chunks. That shows the wiring (artifacts between chunks, the matrix and the summary)
  without a 24 h run. Never merge such a branch.
- A run is evidence, so a newer run on the same ref waits and never cancels it.
- The run is about 315 runner-hours, free on a public repository. A free account runs 20 jobs at
  once, so while a chunk's 13 legs run, a pull request's CI queues for the rest.

### Reading the summary

The last job, `summary`, runs `scripts/fuzz-long.sh summary fuzz-stats 5 <5 x chunk_seconds>` on
every record. It prints one line per target to the job log and to the run's summary page (and a
line for each record that does not fit the others), and it is red if any target is not clean or
any job it needs failed:

```text
tiff_ifd clean, 86405 s in 5 chunks, 412345678 runs, corpus 0 -> 23456 files, peak rss 812 MB
tiff_ifd CRASH in chunk 3 (crash-<sha1>)
tiff_ifd MISSING chunk 4 of 5
tiff_ifd CHAIN BROKEN: chunk 2 starts from 0 files, chunk 1 ended with 1155
tiff_ifd TOO FEW SECONDS: 86000 s fuzzed, 86400 s required
tiff_ifd BAD RECORD chunk 2: fuzzed_seconds missing
tiff_ifd OTHER CODE chunk 2: <code>, want <code>
tiff_ifd OTHER CHUNK LENGTH chunk 2: 60 s, want 17280 s
```

A target is clean when it has all five records, none crashed, each chunk's `corpus_start` equals
the previous chunk's `corpus_end`, and the `fuzzed_seconds` add up to at least the required
seconds. A crash is reported alone, because the chunks after it did not run. A record for a name
that is not a `[[bin]]` of `fuzz/Cargo.toml` is a `BAD RECORD` line for that name. So is a record
with no `code`, or one whose `code` is not 40 characters of `0-9a-f` (`uncommitted` is one). Every
record must name the same `code` and the same `requested_seconds` as the first valid one (in target
order, then chunk order), a crashed target's records included; otherwise its target gets an
`OTHER CODE` or `OTHER CHUNK LENGTH` line and the run is red.

To judge records you downloaded:
`gh run download <id> -p 'stats-*' -D <dir>`, then `just fuzz-long-summary <dir>`.
The legs' own logs hold libFuzzer's output.

### Rerunning one target

When a run fails only because one target lost a job, that target alone can be fuzzed again for the
full 86,400 s and its records joined to that run's records for the other 12 (DEC-029):

```text
gh workflow run fuzz-long.yml --ref main -f target=<target> -f join_run=<run id>
```

`<run id>` is the earlier `fuzz-long` run. It is allowed only when:

- the earlier run has **no crash record and no `crash-*` artifact**, and each record it has of the
  target says `result=clean`. A crash is never replaced;
- `src/`, `fuzz/`, `Cargo.toml` and the pinned nightly are what that run fuzzed (same `code`);
- `chunk_seconds` is what that run used;
- every other target of that run is clean.

The `check` job tests all of this (`scripts/fuzz-long.sh check-join` and
`check-crash-artifacts`) and stops the run before
anything is fuzzed, naming every reason. `summary` then builds the joined set
(`scripts/fuzz-long.sh join`: the other targets from the earlier run, the target only from this
one, even where the earlier run has clean chunks of it) and judges it as it judges any run. Its
step summary says which run each part came from, and the record in this file names both runs.

It costs about 24 runner-hours instead of about 315, and still takes about 25 hours. The earlier
run's stats records are kept **30 days**, and the rerun's `summary` downloads them at its end, so
the rerun must finish within that time. Runs made before SPEC-091 have no `code` and cannot be
joined.

**Do not use GitHub's "Re-run failed jobs" on this workflow.** It repeats a job inside the same run,
and a clean repeat would replace the crash record. `summary` also looks for `crash-*` artifacts, in
this run and the earlier one, and is red if it finds any.

**A rerun that crashes must be fixed, not joined over.** The tool sees only the earlier run it is
given, so nothing stops a third run from being joined to it. That would be dishonest: the crash
gets its fix spec and every target runs again.

To try it on downloaded records, in a checkout of the code that was fuzzed:
`just fuzz-long-check-join <earlier-dir> <target>`, then
`just fuzz-long-join <earlier-dir> <rerun-dir> <target> <out-dir>` and
`just fuzz-long-summary <out-dir>`.

### Where things are

- **Stats records:** the `stats-<target>-<chunk>` artifacts (kept 30 days).
- **Crashing inputs:** the `crash-<target>-<chunk>` artifacts (kept 30 days); locally
  `fuzz/artifacts/<target>/`. Reproduce one with
  `cargo +nightly-2026-07-11 fuzz run <target> <file>` (with `~/.cargo/bin` first on `PATH`, see
  the toolchain brief).
- **Corpus:** the `corpus-<target>-<chunk>` artifacts (kept 7 days); locally `fuzz/corpus/<target>`.

GitHub keeps a run's logs and artifacts for a limited time (90 days by default), so the summary
lines copied below are the lasting record.

### Showing it red

- `just fuzz-long-red-proof` (CI job `fuzz-long-red-proof`, on every pull request) runs the script
  on canned records: a control of 13 clean targets must pass, and each broken run must fail naming
  its target and reason: a crash in chunk 3, chunk 4 missing, a chain broken at chunk 2, 86,399 s
  against 86,400, a record without `fuzzed_seconds`, a target with no records, a record for a
  target that is not in `fuzz/Cargo.toml`, a missing or malformed `code`, another `code`, and
  another chunk length. A lost job joined to a rerun must pass, and each join that must be refused
  or must fail is shown doing so (a crash in the earlier run, another target not clean, other code,
  other chunk length, a rerun with the wrong records). `code` is shown on a scratch repository.
- `tests/ci_layout.rs` checks the workflow files as text (both matrices and the `target` options
  against `fuzz/Cargo.toml`, the five chained calls behind `check`, the pins,
  5 x 17,280 = 86,400, `cancel-in-progress: false`, the rerun's wiring, its permissions and that no
  input is pasted into a `run:` block) and shows each check red on a mutated copy.
- The workflow's own wiring was shown on GitHub by two pushes to throwaway `fuzz-long/**`
  branches, one green and one with a panic planted in `tiff_ifd` (SPEC-084).

## The policy after a crash

A crash becomes its own fix spec, with the crashing input committed byte for byte, under its
own name, as `fuzz/regressions/<target>/crash-<sha1>` (SPEC-085). **Then every target runs 24 h
again**, not only the one that crashed, because the targets share the library.

A leg that ends with no stats record and no crash artifact (a timeout or a lost runner) is not a
crash and gets no fix spec, but the run does not pass (`MISSING` in the summary). If one target
lost a job and nothing else is wrong, rerun that target alone ("Rerunning one target"). If two or
more targets lost a job, or anything crashed, every target runs again. If the same target loses a
job again, investigate it as a hang.

`fuzz/regressions/` holds only inputs that once crashed a target, each in a directory named for
that target. It is not `fuzz/seeds/`: `examples/fuzz_seeds.rs` generates the seeds and
`tests/fuzz_layout.rs` counts them, while a regression input is a fixed file. CI replays every
file through that target's harness check in `fuzz_regressions_replay_through_their_harness`
(part of `cargo test`), which fails on an unknown or empty target directory, so a target gets a
line in that test's map when it gets its first regression input. A crash in a harness's own model
of the library is fixed in the harness, not in `src/`, when the library's answer is the documented
one.

A new refusal in the library can catch a crash input before the case it was kept for. The file then
stays as it is, and the case is tested on a variant built in the test (SPEC-095:
`past_end_regressions_keep_their_case_in_a_variant`).

## The run that gates M1

The first run, 51912806225 (dispatched 2026-12-26 at `351d98b7`), did not pass: `rewrite_jpeg`
crashed in chunk 1 and `jpeg_segments` in chunk 2, both on harness models that were out of date,
not on the library (SPEC-085). Its crash inputs are under `fuzz/regressions/`.

The rerun, 52020029585 (dispatched 2026-12-26 at `a7f249c4`), did not pass either. Every target was
clean through chunk 1; `rewrite_jpeg` crashed in chunk 2, again on a stale harness model: the
rewrite harness's copy of DEC-008's tag table (`ncat`) lacked the four DNG identity ids that the
library has filed since SPEC-023 (`0xC614`, `0xC615`, `0xC68B`, `0xC634`), so it predicted a kept
entry where the library blanked it (SPEC-086). The crash input is under `fuzz/regressions/`, and
`typed_tag_tables_match_the_library_on_every_id` now keeps both typed copies of the table equal to
the library's on every tag id.

The third run, 52185955403 (dispatched 2026-12-27 at `d447b154`), did not pass either.
`rewrite_jpeg` crashed in chunk 1, after 1 h 19 min, on a WebP input: the harness's skip list
predated the WebP strip (SPEC-038), so it predicted "not a JPEG" where the library refused the
WebP. The crash input is under `fuzz/regressions/`, and the harness now checks only the formats it
models (`rewrite_invariants::models`, an allow-list), tested against the library's strip dispatch
by `jpeg_harness_models_exactly_the_formats_strip_refuses` (SPEC-087).

The fourth run, 52256786038 (dispatched 2026-12-28 at `57cc9a42`), did not pass either.
`rewrite_jpeg` passed chunks 1 and 2, then crashed in chunk 3 after 25 min. The input's IFD1 names a
thumbnail of length 0. The harness counted that empty kept range as overlapping a Model scrub and
predicted a refusal, where the library edits the entry (an empty range holds no bytes, and
`merge_ranges` drops it). The crash input is under `fuzz/regressions/`, and the harness now drops
empty kept ranges before its overlap checks, as the library does (SPEC-088).

The fifth run, 52445438359 (dispatched 2026-12-29 at `1a4c753a`), did not pass either, though no
target crashed. The other 12 targets were each clean, with at least 86,405 s, but `cli_args` lost a
job: its chunk 2 leg was cancelled at the 330-minute job timeout and left no log, stats record or
corpus. So chunks 3 to 5 fuzzed nothing, and the summary printed `cli_args MISSING` for each chunk
from 2 to 5. The cause is not proven. A lost runner fits best.

The sixth run, 52613892121 (dispatched 2026-12-29 at `1a4c753a`, finished 2026-12-31), passed: all
13 targets are clean. These are the lines of its `summary` job:

```text
tiff_ifd clean, 86405 s in 5 chunks, 627491362 runs, corpus 0 -> 4220 files, peak rss 590 MB
jpeg_segments clean, 86405 s in 5 chunks, 66125495 runs, corpus 0 -> 19867 files, peak rss 691 MB
audit clean, 86405 s in 5 chunks, 58163991 runs, corpus 0 -> 23714 files, peak rss 894 MB
audit_render clean, 86405 s in 5 chunks, 2880863 runs, corpus 0 -> 9687 files, peak rss 937 MB
cli_args clean, 86405 s in 5 chunks, 1362671186 runs, corpus 0 -> 3409 files, peak rss 671 MB
rewrite_jpeg clean, 86405 s in 5 chunks, 18765775 runs, corpus 0 -> 25563 files, peak rss 941 MB
png_chunks clean, 86405 s in 5 chunks, 706061602 runs, corpus 0 -> 7537 files, peak rss 686 MB
webp_riff clean, 86405 s in 5 chunks, 1606085461 runs, corpus 0 -> 6606 files, peak rss 714 MB
heic_boxes clean, 86405 s in 5 chunks, 12629892 runs, corpus 0 -> 4263 files, peak rss 740 MB
rewrite_tiff clean, 86405 s in 5 chunks, 116204534 runs, corpus 0 -> 37738 files, peak rss 890 MB
rewrite_png clean, 86405 s in 5 chunks, 128236953 runs, corpus 0 -> 13653 files, peak rss 714 MB
rewrite_webp clean, 86405 s in 5 chunks, 328709590 runs, corpus 0 -> 14363 files, peak rss 743 MB
exif_block clean, 86407 s in 5 chunks, 10749762 runs, corpus 0 -> 3648 files, peak rss 882 MB
```
