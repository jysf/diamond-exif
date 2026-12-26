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
# The pinned nightly (DEC-028), the one fuzz-chunk.yml installs.
FUZZ_TOOLCHAIN=nightly-2026-07-11

# The fuzz targets: the `name` of every [[bin]] in fuzz/Cargo.toml, one per line.
targets() {
    awk '
        /^\[\[bin\]\]/ { in_bin = 1; next }
        /^\[/ { in_bin = 0 }
        in_bin && $1 == "name" { gsub(/"/, "", $3); print $3 }
    ' "${CARGO_TOML}"
}

is_number() {
    case "$1" in
        '' | *[!0-9]*) return 1 ;;
        *) return 0 ;;
    esac
}

# The number of files in a corpus directory, as a bare integer (wc pads on BSD).
count_files() {
    local n
    n="$(find "$1" -type f | wc -l)"
    printf '%s\n' "$((n + 0))"
}

# `chunk <target> <n> <seconds> <stats>`: fuzz one target for one chunk, with the
# smoke's directories and flags (new units go to fuzz/corpus/<t>, the committed
# seeds in fuzz/seeds/<t> are read-only) and write one record of key=value lines
# to <stats>. A crash still writes its record, and then the script exits non-zero.
# The fields come from libFuzzer's own lines:
#   INFO:        0 files found in fuzz/corpus/tiff_ifd   (not used: the files are counted)
#   Done 265712 runs in 11 second(s)                     fuzzed_seconds: what ran, not what was asked
#   stat::number_of_executed_units: 265712              runs
#   stat::new_units_added:          132                  new_units
#   stat::peak_rss_mb:              443                  peak_rss_mb
#   ...; Test unit written to /abs/fuzz/artifacts/t/crash-<hash>   crash_file
chunk() {
    local target=${1:-} n=${2:-} seconds=${3:-} stats=${4:-}
    if [ -z "${stats}" ] || ! is_number "${n}" || ! is_number "${seconds}"; then
        echo "usage: $0 chunk <target> <n> <seconds> <stats-file> (n and seconds are numbers)" >&2
        return 2
    fi
    if ! targets | grep -qx -- "${target}"; then
        echo "fuzz-long: ${target} is not a [[bin]] of ${CARGO_TOML}" >&2
        return 2
    fi
    # The record is read after the run, so make a relative path absolute first.
    case "${stats}" in
        /*) ;;
        *) stats="${PWD}/${stats}" ;;
    esac
    cd "${REPO_ROOT}"
    # `cargo fuzz` shells out to a bare `cargo`: a Homebrew one rejects the sanitizer
    # flags (guidance/toolchain-brief.md). On a runner ~/.cargo/bin is the same cargo.
    export PATH="${HOME}/.cargo/bin:${PATH}"
    local corpus="fuzz/corpus/${target}" log status fields corpus_start corpus_end result crash_file
    # libFuzzer refuses a corpus directory that does not exist.
    mkdir -p "${corpus}" "$(dirname "${stats}")"
    corpus_start="$(count_files "${corpus}")"
    log="$(mktemp "${TMPDIR:-/tmp}/fuzz-long-chunk.XXXXXX")"
    # The output streams to the job log as it happens and is kept for the record.
    # A crash is a status to read, not the end of the script.
    set +e
    cargo "+${FUZZ_TOOLCHAIN}" fuzz run "${target}" "${corpus}" "fuzz/seeds/${target}" -- \
        "-max_total_time=${seconds}" -print_final_stats=1 2>&1 | tee "${log}"
    status=${PIPESTATUS[0]}
    set -e
    fields="$(awk '
        $1 == "Done" && $3 == "runs" && $4 == "in" { secs = $5 }
        $1 == "stat::number_of_executed_units:" { runs = $2 }
        $1 == "stat::new_units_added:" { units = $2 }
        $1 == "stat::peak_rss_mb:" { rss = $2 }
        crash == "" && (at = index($0, "Test unit written to ")) > 0 {
            crash = substr($0, at + 21)
            sub(/[ \t].*$/, "", crash)
            sub(/^.*\//, "", crash)
        }
        END {
            print "fuzzed_seconds=" secs
            print "runs=" runs
            print "new_units=" units
            print "peak_rss_mb=" rss
            print "crash_file=" crash
        }' "${log}")"
    rm -f "${log}"
    crash_file="$(printf '%s\n' "${fields}" | sed -n 's/^crash_file=//p')"
    result=clean
    if [ "${status}" -ne 0 ]; then
        result=crash
        # A crash may stop libFuzzer before it prints its final lines.
        fields="$(printf '%s\n' "${fields}" | awk -F= '$1 != "crash_file" { print $1 "=" ($2 == "" ? 0 : $2) }')"
        if [ -z "${crash_file}" ]; then
            crash_file=none
        fi
    else
        # A clean run that lacks a field means libFuzzer's output changed: say so
        # and write no record, rather than a record that lies.
        local key
        for key in fuzzed_seconds runs new_units peak_rss_mb; do
            if ! printf '%s\n' "${fields}" | grep -qE "^${key}=[0-9]+\$"; then
                echo "fuzz-long: libFuzzer's output has no ${key}; no record written" >&2
                return 1
            fi
        done
    fi
    corpus_end="$(count_files "${corpus}")"
    {
        printf 'target=%s\nchunk=%s\nrequested_seconds=%s\n' "${target}" "${n}" "${seconds}"
        printf '%s\n' "${fields}" | grep -v '^crash_file='
        printf 'corpus_start=%s\ncorpus_end=%s\nresult=%s\n' "${corpus_start}" "${corpus_end}" "${result}"
        if [ "${result}" = crash ]; then
            printf 'crash_file=%s\n' "${crash_file}"
        fi
    } >"${stats}"
    if [ "${status}" -ne 0 ]; then
        printf 'fuzz-long: %s chunk %s crashed (exit %s, %s); the record is %s\n' \
            "${target}" "${n}" "${status}" "${crash_file}" "${stats}" >&2
        return "${status}"
    fi
    printf 'fuzz-long: %s chunk %s clean; the record is %s\n' "${target}" "${n}" "${stats}"
}

# `summary <dir> <chunks> <required-seconds>`: the judge. Reads every *.stats record
# under <dir> and prints one line per target of fuzz/Cargo.toml, in that order; exits
# non-zero unless every target is clean:
#   <t> clean, <S> s in 5 chunks, <R> runs, corpus <a> -> <b> files, peak rss <M> MB
#   <t> CRASH in chunk <n> (<crash_file>)
#   <t> MISSING chunk <n> of 5
#   <t> CHAIN BROKEN: chunk <n> starts from <x> files, chunk <n-1> ended with <y>
#   <t> TOO FEW SECONDS: <s> s fuzzed, <r> s required
#   <t> BAD RECORD chunk <n>: <reason>
# A target is clean when it has all its records, none crashed, each chunk's
# corpus_start equals the previous chunk's corpus_end, and the fuzzed_seconds add up
# to at least <required-seconds>. A crash is reported alone: later chunks did not run.
summary() {
    local dir=${1:-} chunks=${2:-} required=${3:-}
    if [ ! -d "${dir}" ] || ! is_number "${chunks}" || ! is_number "${required}"; then
        echo "usage: $0 summary <dir> <chunks> <required-seconds> (<dir> exists; the others are numbers)" >&2
        return 2
    fi
    # One record per file. A path is a plain argument list, so no newline can
    # confuse it: every file is read by awk itself.
    local files=()
    while IFS= read -r f; do
        files+=("${f}")
    done < <(find "${dir}" -type f -name '*.stats' | LC_ALL=C sort)
    local list
    list="$(targets | tr '\n' ' ')"
    # No names read means nothing would be judged: that is a failure, not a pass.
    if [ -z "${list// /}" ]; then
        echo "fuzz-long: no [[bin]] names read from fuzz/Cargo.toml" >&2
        return 1
    fi
    # No record at all still has to print a line per target.
    awk -v targets="${list}" -v chunks="${chunks}" -v required="${required}" '
        function bad(t, c, why) {
            printf "%s BAD RECORD chunk %s: %s\n", t, c, why
            failed = 1
        }
        function commit(   t, c, i, k, ok) {
            if (!in_record) {
                return
            }
            t = cur["target"]
            c = cur["chunk"]
            if (t == "") {
                bad("(" fname ")", c, "target missing")
                return
            }
            if (!(t in known)) {
                bad(t, c, "not a target in fuzz/Cargo.toml")
                return
            }
            if (c !~ /^[0-9]+$/ || c + 0 < 1 || c + 0 > chunks + 0) {
                bad(t, c, "chunk is not a number from 1 to " chunks)
                invalid_target[t] = 1
                return
            }
            c = c + 0
            if ((t, c) in have) {
                bad(t, c, "duplicate record")
                invalid_target[t] = 1
                return
            }
            have[t, c] = 1
            ok = 1
            for (i = 1; i <= nkeys; i++) {
                k = keys[i]
                if (!(k in cur)) {
                    bad(t, c, k " missing")
                    ok = 0
                } else if (cur[k] !~ /^[0-9]+$/) {
                    bad(t, c, k " is not a number")
                    ok = 0
                }
            }
            if (cur["result"] != "clean" && cur["result"] != "crash") {
                bad(t, c, (("result" in cur) ? "result is not clean or crash" : "result missing"))
                ok = 0
            }
            if (cur["result"] == "crash" && cur["crash_file"] == "") {
                bad(t, c, "crash_file missing")
                ok = 0
            }
            if (!ok) {
                invalid[t, c] = 1
                invalid_target[t] = 1
                return
            }
            for (i = 1; i <= nkeys; i++) {
                val[t, c, keys[i]] = cur[keys[i]] + 0
            }
            result[t, c] = cur["result"]
            crashfile[t, c] = cur["crash_file"]
        }
        BEGIN {
            nkeys = split("requested_seconds fuzzed_seconds runs new_units peak_rss_mb corpus_start corpus_end", keys, " ")
            ntargets = split(targets, tlist, " ")
            for (i = 1; i <= ntargets; i++) {
                known[tlist[i]] = 1
            }
        }
        FNR == 1 {
            commit()
            delete cur
            in_record = 1
            fname = FILENAME
        }
        /^[a-z_]+=/ {
            at = index($0, "=")
            cur[substr($0, 1, at - 1)] = substr($0, at + 1)
        }
        END {
            commit()
            for (n = 1; n <= ntargets; n++) {
                t = tlist[n]
                crash_at = 0
                for (c = 1; c <= chunks && !crash_at; c++) {
                    if (((t, c) in have) && !((t, c) in invalid) && result[t, c] == "crash") {
                        crash_at = c
                    }
                }
                if (crash_at) {
                    printf "%s CRASH in chunk %d (%s)\n", t, crash_at, crashfile[t, crash_at]
                    failed = 1
                    continue
                }
                fail = (t in invalid_target)
                for (c = 1; c <= chunks; c++) {
                    if (!((t, c) in have)) {
                        printf "%s MISSING chunk %d of %d\n", t, c, chunks
                        fail = 1
                    }
                }
                for (c = 2; c <= chunks; c++) {
                    if (((t, c) in have) && ((t, c - 1) in have) && !((t, c) in invalid) && !((t, c - 1) in invalid) &&
                        val[t, c, "corpus_start"] != val[t, c - 1, "corpus_end"]) {
                        printf "%s CHAIN BROKEN: chunk %d starts from %d files, chunk %d ended with %d\n",
                            t, c, val[t, c, "corpus_start"], c - 1, val[t, c - 1, "corpus_end"]
                        fail = 1
                    }
                }
                seconds = 0
                runs = 0
                rss = 0
                for (c = 1; c <= chunks; c++) {
                    if (((t, c) in have) && !((t, c) in invalid)) {
                        seconds += val[t, c, "fuzzed_seconds"]
                        runs += val[t, c, "runs"]
                        if (val[t, c, "peak_rss_mb"] > rss) {
                            rss = val[t, c, "peak_rss_mb"]
                        }
                    }
                }
                if (!fail && seconds < required + 0) {
                    printf "%s TOO FEW SECONDS: %.0f s fuzzed, %.0f s required\n", t, seconds, required
                    fail = 1
                }
                if (fail) {
                    failed = 1
                    continue
                }
                printf "%s clean, %.0f s in %d chunks, %.0f runs, corpus %d -> %d files, peak rss %d MB\n",
                    t, seconds, chunks, runs, val[t, 1, "corpus_start"], val[t, chunks, "corpus_end"], rss
            }
            exit failed
        }' ${files[@]+"${files[@]}"} /dev/null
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
    if [ "${rc}" -ne 0 ] || [ "$(printf '%s\n' "${out}" | grep -c ' clean, ' || true)" -ne "${count}" ]; then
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
