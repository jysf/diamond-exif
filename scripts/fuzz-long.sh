#!/usr/bin/env bash
# scripts/fuzz-long.sh — the 24 h fuzz run's two halves (SPEC-084): `chunk` fuzzes
# one target for one chunk and writes a stats record; `summary` judges every record
# of a run. docs/fuzzing.md says how the workflows use them.
#
# Usage:
#   scripts/fuzz-long.sh chunk <target> <n> <seconds> <stats-file>
#   scripts/fuzz-long.sh summary <dir> <chunks> <required-seconds>
#   scripts/fuzz-long.sh --red-proof     the summary on canned records: a control of
#                                        13 clean targets passes, and each of 7
#                                        broken runs fails, naming target and reason
#                                        (constraint `oracle-must-be-shown-red`)
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CARGO_TOML="${FUZZ_CARGO_TOML:-${REPO_ROOT}/fuzz/Cargo.toml}"

# The fuzz targets: the `name` of every [[bin]] in fuzz/Cargo.toml, one per line.
targets() {
    awk '
        /^\[\[bin\]\]/ { in_bin = 1; next }
        /^\[/ { in_bin = 0 }
        in_bin && $1 == "name" { gsub(/"/, "", $3); print $3 }
    ' "${CARGO_TOML}"
}

chunk() {
    echo "fuzz-long: chunk is not written yet" >&2
    return 2
}

# STUB (red commit): passes everything, with one canned line per target.
summary() {
    local t
    for t in $(targets); do
        printf '%s clean, stub\n' "${t}"
    done
    return 0
}

# One canned record, in `chunk`'s format. Arguments: dir target chunk fuzzed_seconds
# corpus_start corpus_end result [crash_file]
canned_record() {
    local dir=$1 t=$2 c=$3 secs=$4 start=$5 end=$6 result=$7 crash=${8:-}
    {
        printf 'target=%s\nchunk=%s\nrequested_seconds=17280\n' "${t}" "${c}"
        printf 'fuzzed_seconds=%s\nruns=1000\nnew_units=50\npeak_rss_mb=100\n' "${secs}"
        printf 'corpus_start=%s\ncorpus_end=%s\nresult=%s\n' "${start}" "${end}" "${result}"
        if [ -n "${crash}" ]; then
            printf 'crash_file=%s\n' "${crash}"
        fi
    } >"${dir}/${t}-${c}.stats"
}

# A clean run of every target: five chunks of 17,280 s, each starting from the
# corpus the one before ended with (chunk c ends with 50 x c files).
canned_control() {
    local dir=$1 t c
    for t in $(targets); do
        for c in 1 2 3 4 5; do
            canned_record "${dir}" "${t}" "${c}" 17280 "$(((c - 1) * 50))" "$((c * 50))" clean
        done
    done
}

red_proof() {
    local tmp out rc failed=0 count n=0
    tmp="$(mktemp -d "${TMPDIR:-/tmp}/fuzz-long-red.XXXXXX")"
    count="$(targets | wc -l | tr -d ' ')"

    # The control: a clean run passes, with one clean line per target.
    mkdir "${tmp}/control"
    canned_control "${tmp}/control"
    rc=0
    out="$(summary "${tmp}/control" 5 86400)" || rc=$?
    if [ "${rc}" -ne 0 ] || [ "$(printf '%s\n' "${out}" | grep -c ' clean, ')" -ne "${count}" ]; then
        printf 'fuzz-long --red-proof: FAIL: the control was rejected (exit %s):\n%s\n' "${rc}" "${out}" >&2
        rm -rf "${tmp}"
        return 1
    fi

    # One broken run: copy the control, apply `mutate <dir>`, and require a non-zero
    # exit and a line holding `want`.
    #   case_red <name> <want> <mutate function>
    case_red() {
        local name=$1 want=$2 mutate=$3 dir
        n=$((n + 1))
        dir="${tmp}/case-${n}"
        cp -R "${tmp}/control" "${dir}"
        "${mutate}" "${dir}"
        rc=0
        out="$(summary "${dir}" 5 86400)" || rc=$?
        if [ "${rc}" -eq 0 ]; then
            printf 'fuzz-long --red-proof: FAIL: %s: the summary passed\n' "${name}" >&2
            failed=1
        elif ! printf '%s\n' "${out}" | grep -qF -- "${want}"; then
            printf 'fuzz-long --red-proof: FAIL: %s: no line says %s; got:\n%s\n' "${name}" "${want}" "${out}" >&2
            failed=1
        else
            printf 'fuzz-long --red-proof: %s: red as expected (%s)\n' "${name}" "${want}"
        fi
    }

    # 1. tiff_ifd crashed in chunk 3, so chunks 4 and 5 did not run.
    m1() {
        canned_record "$1" tiff_ifd 3 12 100 100 crash crash-0123abcd
        rm "$1/tiff_ifd-4.stats" "$1/tiff_ifd-5.stats"
    }
    case_red "a crash in chunk 3" "tiff_ifd CRASH in chunk 3 (crash-0123abcd)" m1
    # 2. chunk 4 of jpeg_segments is missing.
    m2() { rm "$1/jpeg_segments-4.stats"; }
    case_red "chunk 4 missing" "jpeg_segments MISSING chunk 4 of 5" m2
    # 3. audit's chunk 2 starts from 0 files; chunk 1 ended with 50.
    m3() { canned_record "$1" audit 2 17280 0 100 clean; }
    case_red "a chain broken at chunk 2" "audit CHAIN BROKEN: chunk 2 starts from 0 files, chunk 1 ended with 50" m3
    # 4. one second short: 86,399 s fuzzed against 86,400 required.
    m4() { canned_record "$1" audit_render 5 17279 200 250 clean; }
    case_red "86,399 s against 86,400" "audit_render TOO FEW SECONDS: 86399 s fuzzed, 86400 s required" m4
    # 5. a record without fuzzed_seconds.
    m5() { sed -i.bak '/^fuzzed_seconds=/d' "$1/cli_args-2.stats" && rm "$1/cli_args-2.stats.bak"; }
    case_red "a record without fuzzed_seconds" "cli_args BAD RECORD chunk 2: fuzzed_seconds missing" m5
    # 6. rewrite_jpeg has no records at all.
    m6() { rm "$1"/rewrite_jpeg-*.stats; }
    case_red "a target with no records" "rewrite_jpeg MISSING chunk 1 of 5" m6
    # 7. a record for a target that is not in fuzz/Cargo.toml.
    m7() { canned_record "$1" not_a_target 1 17280 0 50 clean; }
    case_red "a record for an unknown target" "not_a_target BAD RECORD chunk 1: not a target in fuzz/Cargo.toml" m7

    rm -rf "${tmp}"
    if [ "${failed}" -ne 0 ]; then
        return 1
    fi
    echo "fuzz-long --red-proof: ok (the control of ${count} clean targets passes; the 7 broken runs fail, each naming its target and reason)"
}

case "${1:-}" in
    --red-proof) red_proof ;;
    chunk) shift; chunk "$@" ;;
    summary) shift; summary "$@" ;;
    *)
        echo "usage: $0 chunk <target> <n> <seconds> <stats> | summary <dir> <chunks> <required-seconds> | --red-proof" >&2
        exit 2
        ;;
esac
