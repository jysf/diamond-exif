---
insight:
  id: DEC-029
  type: decision
  confidence: 0.85
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-6
  session_id: null

project:
  id: PROJ-001
repo:
  id: diamond-exif

created_at: 2026-12-31
supersedes: null
superseded_by: null

# Proposed at SPEC-091's design; set to `accepted` in the spec's last commit, so
# it is accepted when jysf merges the pull request.
status: accepted
deciders: [jysf]

affected_scope:
  - ".github/workflows/fuzz-long.yml"
  - ".github/workflows/fuzz-chunk.yml"
  - "scripts/fuzz-long.sh"
  - "docs/fuzzing.md"

tags:
  - fuzzing
  - ci
  - evidence
---

# DEC-029: A lost fuzz job may be rerun alone, on the same code

## Decision

When a 24 h fuzz run fails only because one target lost a job, that target alone may be fuzzed again for the full 86,400 s, and its records joined to the earlier run's records for the other 12. The gate passes if all the records name the same code and the joined set passes the same summary as a single run.

## Context

The constraint `fuzz-target-per-surface` says "a 24 h clean run gates each milestone". Until now a run meant one workflow run: if any job was lost, every target ran again. In the fifth run (52445438359) 12 targets were clean and `cli_args` lost one job, with no crash and no log. The sixth run repeated all 13 on the same commit: about 315 runner-hours to get 24 hours of new evidence.

What the gate needs is that each target was fuzzed clean for 86,400 s on one version of the code. It does not need the targets to run in the same workflow run.

jysf asked for this on 2026-12-30.

## The rules

1. **Same code.** Every stats record carries `code`, a hash of the committed trees of `src/` and `fuzz/`, of `Cargo.toml`, and of the pinned nightly's name. The summary fails unless every record has the same one. A record made with uncommitted changes in those paths never passes.
2. **A crash is never replaced.** If the earlier run has a crash record of the target, a damaged record of it, or any crash artifact, the rerun is refused. The summary is also red if either run holds a crash artifact, so GitHub's "Re-run failed jobs" does not hide a crash that uploaded one. A crash with no artifact could still be hidden that way, which is one reason `docs/fuzzing.md` forbids the button. A crash still means a fix spec and a run of every target.
3. **One target, whole.** The rerun supplies all five chunks. None of the earlier run's chunks for that target are used, even clean ones.
4. **Same time.** 86,400 s per target, in chunks of the same length as the earlier run's.
5. **Checked before, judged after.** The workflow refuses a rerun that could not pass, before it fuzzes anything. The summary judges the joined set by the same rules as a single run.

## Alternatives Considered

- **Every target runs again (today).** Simple, but one lost runner costs a full run. Rejected by jysf on 2026-12-30.
- **GitHub's "Re-run failed jobs".** It also reruns every job that depends on the failed one. That is every later chunk of all 13 targets. Rejected.
- **Compare commit SHAs instead of a code hash.** Stricter than needed: a docs commit on `main` would end the earlier run's usefulness. Rejected.
- **Rerun only the missing chunks.** Less fuzzing to repeat, but it needs the corpus (kept 7 days) and a chain across two runs. Rejected.

## Consequences

- **Positive:** a lost job costs about 24 runner-hours instead of about 315, and leaves the CI queue free. The wait is still about 25 hours.
- **Negative:** the evidence for a milestone can be two runs, so the record in `docs/fuzzing.md` must name both.
- **Neutral:** the earlier run's stats records expire after 30 days, so a rerun must finish within that time. Records made before SPEC-091 have no `code` and cannot be joined.
- A version bump in `Cargo.toml`, or a comment edit in `src/`, changes the hash. That is stricter than necessary, and simple.
- `code` does not cover how the code was fuzzed: the `cargo-fuzz` version, the libFuzzer flags and the workflow's environment. A commit that changes one of those should be followed by a full run.
- The tool cannot see a crash in some other run. If a rerun crashes, its crash must be fixed; joining a third run over it would be dishonest, and `docs/fuzzing.md` says so.

## Validation

`scripts/fuzz-long.sh --red-proof` shows each refusal red. Revisit if two targets ever lose jobs in one run, or if the same target loses a job twice (then look for a hang).

## References

- SPEC-084 (the workflow), SPEC-091 (this change), STAGE-021 (the fifth and sixth runs).
- `docs/fuzzing.md`.
