#!/usr/bin/env bash
# scripts/fuzz-long.sh — the 24 h fuzz run's two halves (SPEC-084): `chunk` fuzzes
# one target for one chunk and writes a stats record; `summary` judges every record
# of a run. One target that lost a job may be fuzzed again alone and joined to the
# earlier run's records (SPEC-091, DEC-029): `check-join` says before fuzzing whether
# that can pass, `join` builds the set `summary` then judges. docs/fuzzing.md says how
# the workflows use them.
#
# Usage:
#   scripts/fuzz-long.sh chunk <target> <n> <seconds> <stats-file>
#   scripts/fuzz-long.sh summary <dir> <chunks> <required-seconds>
#   scripts/fuzz-long.sh code            the id of the code a record is made on
#   scripts/fuzz-long.sh check-join <earlier-dir> <target> <chunks> <chunk-seconds>
#   scripts/fuzz-long.sh check-crash-artifacts   reads a run's artifact names on stdin
#   scripts/fuzz-long.sh join <earlier-dir> <rerun-dir> <target> <out-dir>
#   scripts/fuzz-long.sh --red-proof     the above on canned records: a control of
#                                        13 clean targets and a good join pass, and
#                                        each broken run, refused join and code case
#                                        gives its own answer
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

# `code_id <repo-dir>`: what a record says it was made on (DEC-029). The committed
# trees of src/ and fuzz/, Cargo.toml and the pinned nightly's name, hashed, so that
# a commit elsewhere (docs, say) leaves it alone. `uncommitted` if those paths differ
# from HEAD: no commit describes what would be fuzzed. fuzz/corpus and
# fuzz/artifacts are git-ignored, so fuzzing itself does not change it.
code_id() {
    local repo=$1
    (
        # A caller's GIT_DIR and friends must not point git at another repository.
        # shellcheck disable=SC2046
        unset $(git rev-parse --local-env-vars)
        dirty="$(git -C "${repo}" status --porcelain --untracked-files=normal -- src fuzz Cargo.toml)" || exit 1
        if [ -n "${dirty}" ]; then
            echo uncommitted
            exit 0
        fi
        tree="$(git -C "${repo}" ls-tree HEAD -- src fuzz Cargo.toml)" || exit 1
        lines="$(printf '%s\n' "${tree}" | grep -c . || true)"
        if [ "${lines}" -ne 3 ]; then
            echo "fuzz-long: code: git ls-tree printed ${lines} lines for src, fuzz and Cargo.toml, want 3" >&2
            exit 1
        fi
        printf '%s\ntoolchain=%s\n' "${tree}" "${FUZZ_TOOLCHAIN}" | git -C "${repo}" hash-object --stdin
    )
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
    local corpus="fuzz/corpus/${target}" log status fields corpus_start corpus_end result crash_file code
    # Taken before cargo starts: it names the code that is about to be built.
    code="$(code_id "${REPO_ROOT}")" || return 1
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
        printf 'target=%s\nchunk=%s\nrequested_seconds=%s\ncode=%s\n' "${target}" "${n}" "${seconds}" "${code}"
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

# Every *.stats record under <dir>, one path per line, in a fixed order.
stats_files() {
    find "$1" -type f -name '*.stats' | LC_ALL=C sort
}

# The value of key <2> in record <1>, empty if it has none. The last line wins, as
# in the summary's awk.
record_value() {
    sed -n "s/^$2=//p" "$1" | tail -n 1
}

# Why the earlier run's records in <dir> do not let <target> be fuzzed again alone;
# nothing if they do. Only records that say exactly `result=clean` are a lost job: a
# crash is never replaced, and a damaged record may have been a crash.
rerun_refusal() {
    local f result
    while IFS= read -r f; do
        if [ "$(record_value "${f}" target)" != "$2" ]; then
            continue
        fi
        # Every line that mentions a result, as it stands: no trimming, no last-wins.
        result="$(grep -ai result "${f}" || true)"
        if [ "${result}" = "result=crash" ]; then
            echo "$2 crashed in the earlier run; a crash is never replaced (DEC-029)"
            return 0
        elif [ "${result}" != "result=clean" ]; then
            echo "a record of $2 in the earlier run does not say result=clean, so it may be a crash (DEC-029)"
            return 0
        fi
    done < <(stats_files "$1")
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
#   <t> OTHER CODE chunk <n>: <code>, want <first>
#   <t> OTHER CHUNK LENGTH chunk <n>: <s> s, want <first> s
# A target is clean when it has all its records, none crashed, each chunk's
# corpus_start equals the previous chunk's corpus_end, and the fuzzed_seconds add up
# to at least <required-seconds>. A crash is reported alone: later chunks did not run.
# Every record must also name the same code and the same requested_seconds as the
# first valid record (target order, then chunk order), crashed targets included.
summary() {
    # Exactly three: a fourth would reach judge's "do not judge this target".
    if [ "$#" -ne 3 ]; then
        echo "usage: $0 summary <dir> <chunks> <required-seconds>" >&2
        return 2
    fi
    judge "$1" "$2" "$3" ""
}

# The summary's judgement. <skip>, if not empty, is a target whose records are not
# judged at all: check-join uses it for the target that is about to be fuzzed again.
judge() {
    local dir=${1:-} chunks=${2:-} required=${3:-} skip=${4:-}
    if [ ! -d "${dir}" ] || ! is_number "${chunks}" || ! is_number "${required}"; then
        echo "usage: $0 summary <dir> <chunks> <required-seconds> (<dir> exists; the others are numbers)" >&2
        return 2
    fi
    # One record per file. A path is a plain argument list, so no newline can
    # confuse it: every file is read by awk itself.
    local files=()
    while IFS= read -r f; do
        files+=("${f}")
    done < <(stats_files "${dir}")
    local list
    list="$(targets | tr '\n' ' ')"
    # No names read means nothing would be judged: that is a failure, not a pass.
    if [ -z "${list// /}" ]; then
        echo "fuzz-long: no [[bin]] names read from fuzz/Cargo.toml" >&2
        return 1
    fi
    # No record at all still has to print a line per target.
    awk -v targets="${list}" -v chunks="${chunks}" -v required="${required}" -v skip="${skip}" '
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
            if (t == skip) {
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
            # Length and characters apart: mawk may not know {40}.
            if (!("code" in cur)) {
                bad(t, c, "code missing")
                ok = 0
            } else if (length(cur["code"]) != 40 || cur["code"] ~ /[^0-9a-f]/) {
                bad(t, c, "code is not a commit\047s code (" cur["code"] ")")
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
            code[t, c] = cur["code"]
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
            # The first valid record says what code and chunk length the run is.
            found = 0
            for (n = 1; n <= ntargets && !found; n++) {
                t = tlist[n]
                for (c = 1; c <= chunks && !found; c++) {
                    if (((t, c) in have) && !((t, c) in invalid)) {
                        first_code = code[t, c]
                        first_length = val[t, c, "requested_seconds"]
                        found = 1
                    }
                }
            }
            for (n = 1; n <= ntargets; n++) {
                t = tlist[n]
                if (t == skip) {
                    continue
                }
                other = 0
                for (c = 1; c <= chunks; c++) {
                    if (!((t, c) in have) || ((t, c) in invalid)) {
                        continue
                    }
                    if (code[t, c] != first_code) {
                        printf "%s OTHER CODE chunk %d: %s, want %s\n", t, c, code[t, c], first_code
                        other = 1
                    }
                    if (val[t, c, "requested_seconds"] != first_length) {
                        printf "%s OTHER CHUNK LENGTH chunk %d: %.0f s, want %.0f s\n",
                            t, c, val[t, c, "requested_seconds"], first_length
                        other = 1
                    }
                }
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
                fail = (t in invalid_target) || other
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

# `check-join`, with the checkout's code as a parameter, so that the red proof can
# pass a canned one. Prints every reason the rerun could not be joined.
check_join_with() {
    local here=${1:-} dir=${2:-} target=${3:-} chunks=${4:-} seconds=${5:-}
    if [ "$#" -ne 5 ] || [ ! -d "${dir}" ] || ! is_number "${chunks}" || ! is_number "${seconds}"; then
        echo "usage: $0 check-join <earlier-dir> <target> <chunks> <chunk-seconds> (<earlier-dir> exists; the last two are numbers)" >&2
        return 2
    fi
    local refused=0 f value codes="" lengths="" count lines rc=0
    if ! targets | grep -qxF -- "${target}"; then
        echo "fuzz-long: check-join: ${target} is not a [[bin]] of fuzz/Cargo.toml"
        refused=1
    fi
    value="$(rerun_refusal "${dir}" "${target}")"
    if [ -n "${value}" ]; then
        echo "fuzz-long: check-join: ${value}"
        refused=1
    fi
    # Every earlier record, the target's own included, must be of this code and
    # this chunk length. One line per other value, with the number of records.
    while IFS= read -r f; do
        value="$(record_value "${f}" code)"
        if [ "${value}" != "${here}" ]; then
            codes="${codes}${value:-none}"$'\n'
        fi
        value="$(record_value "${f}" requested_seconds)"
        if [ "${value}" != "${seconds}" ]; then
            lengths="${lengths}${value:-none}"$'\n'
        fi
    done < <(stats_files "${dir}")
    if [ -n "${codes}" ]; then
        while read -r count value; do
            echo "fuzz-long: check-join: ${count} earlier record(s) have code ${value}, this checkout's code is ${here}"
        done < <(printf '%s' "${codes}" | LC_ALL=C sort | uniq -c)
        refused=1
    fi
    if [ -n "${lengths}" ]; then
        while read -r count value; do
            echo "fuzz-long: check-join: ${count} earlier record(s) have requested_seconds=${value}, want ${seconds}"
        done < <(printf '%s' "${lengths}" | LC_ALL=C sort | uniq -c)
        refused=1
    fi
    # The other targets must already be clean. 10#: a leading zero is not octal.
    lines="$(judge "${dir}" "${chunks}" "$((10#${chunks} * 10#${seconds}))" "${target}")" || rc=$?
    if [ "${rc}" -ne 0 ]; then
        echo "fuzz-long: check-join: the earlier run's other targets do not pass:"
        printf '%s\n' "${lines}"
        refused=1
    fi
    if [ "${refused}" -ne 0 ]; then
        return 1
    fi
    echo "fuzz-long: check-join: the rerun of ${target} can be joined (code ${here}, ${seconds} s chunks)"
}

# `check-join <earlier-dir> <target> <chunks> <chunk-seconds>`: before fuzzing.
check_join() {
    local here
    here="$(code_id "${REPO_ROOT}")" || return 1
    check_join_with "${here}" "$@"
}

# `check-crash-artifacts`: the names of one run's artifacts on stdin, one per line.
# A leg that crashed uploads `crash-<target>-<chunk>` in its own step, so this sees two
# crashes the records do not show: one whose stats record never arrived, and one whose
# record was replaced when GitHub's "Re-run failed jobs" ran the leg again. No names at
# all is a failed listing, not a clean run.
check_crash_artifacts() {
    local names
    names="$(cat)"
    if [ -z "${names}" ]; then
        echo "fuzz-long: check-crash-artifacts: no artifact names read"
        return 1
    fi
    if printf '%s\n' "${names}" | grep '^crash-'; then
        echo "fuzz-long: check-crash-artifacts: the run uploaded the crash artifact(s) above; a crash is never replaced (DEC-029)"
        return 1
    fi
    echo "fuzz-long: check-crash-artifacts: the run uploaded no crash artifact"
}

# `join <earlier-dir> <rerun-dir> <target> <out-dir>`: the earlier run's records of
# every other target and the rerun's records of <target>, for `summary` to judge. A
# record's target is its target= line, never its file name.
join_runs() {
    local earlier=${1:-} rerun=${2:-} target=${3:-} out=${4:-}
    if [ "$#" -ne 4 ] || [ ! -d "${earlier}" ] || [ ! -d "${rerun}" ] || [ -z "${target}" ] || [ -z "${out}" ]; then
        echo "usage: $0 join <earlier-dir> <rerun-dir> <target> <out-dir> (the first two exist)" >&2
        return 2
    fi
    if [ -e "${out}" ]; then
        echo "fuzz-long: join: ${out} already exists" >&2
        return 1
    fi
    # Every refusal comes before <out-dir> is made, so none leaves one behind.
    local f t found=0
    t="$(rerun_refusal "${earlier}" "${target}")"
    if [ -n "${t}" ]; then
        echo "fuzz-long: join: ${t}" >&2
        return 1
    fi
    while IFS= read -r f; do
        t="$(record_value "${f}" target)"
        if [ "${t}" != "${target}" ]; then
            echo "fuzz-long: join: the rerun holds a record of ${t:-no target}; it may hold only ${target}" >&2
            return 1
        fi
        found=1
    done < <(stats_files "${rerun}")
    if [ "${found}" -eq 0 ]; then
        echo "fuzz-long: join: the rerun holds no record of ${target}" >&2
        return 1
    fi
    mkdir -p "${out}" || return 1
    # Numbered names: two records of one chunk both arrive, and `summary` says so.
    local n=0 theirs=0 ours=0
    while IFS= read -r f; do
        if [ "$(record_value "${f}" target)" != "${target}" ]; then
            n=$((n + 1))
            theirs=$((theirs + 1))
            cp "${f}" "${out}/earlier-${n}.stats" || return 1
        fi
    done < <(stats_files "${earlier}")
    while IFS= read -r f; do
        n=$((n + 1))
        ours=$((ours + 1))
        cp "${f}" "${out}/rerun-${n}.stats" || return 1
    done < <(stats_files "${rerun}")
    echo "fuzz-long: join: ${ours} records of ${target} from the rerun and ${theirs} of the other targets from the earlier run, in ${out}"
}

# The code the canned records name, and a second one.
CANNED_CODE=0123456789abcdef0123456789abcdef01234567
OTHER_CODE=89abcdef0123456789abcdef0123456789abcdef

# One canned record, in `chunk`'s format. Arguments: dir target chunk fuzzed_seconds
# corpus_start corpus_end result [crash_file]
canned_record() {
    local dir=$1 t=$2 c=$3 secs=$4 start=$5 end=$6 result=$7 crash=${8:-}
    {
        printf 'target=%s\nchunk=%s\nrequested_seconds=17280\n' "${t}" "${c}"
        printf 'code=%s\n' "${CANNED_CODE}"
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

# Set one key of a canned record. Arguments: file key value
set_field() {
    sed -i.bak "s/^$2=.*/$2=$3/" "$1" && rm "$1.bak"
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
    # 8. a record that does not name its code.
    m8() { sed -i.bak '/^code=/d' "$1/png_chunks-3.stats" && rm "$1/png_chunks-3.stats.bak"; }
    case_red "a record without code" "png_chunks BAD RECORD chunk 3: code missing" m8
    # 9. a record made with uncommitted changes, and two more values that are no code.
    m9() { set_field "$1/webp_riff-1.stats" code uncommitted; }
    case_red "a record with code=uncommitted" "webp_riff BAD RECORD chunk 1: code is not a commit's code (uncommitted)" m9
    m9b() { set_field "$1/webp_riff-2.stats" code "${CANNED_CODE%?}"; }
    case_red "a code of 39 characters" "webp_riff BAD RECORD chunk 2: code is not a commit's code (${CANNED_CODE%?})" m9b
    m9c() { set_field "$1/webp_riff-2.stats" code "${CANNED_CODE%?}g"; }
    case_red "a code with a letter outside 0-9a-f" "webp_riff BAD RECORD chunk 2: code is not a commit's code (${CANNED_CODE%?}g)" m9c
    # 10. one record of another code, also on a target that crashed.
    m10() { set_field "$1/heic_boxes-4.stats" code "${OTHER_CODE}"; }
    case_red "one record of another code" "heic_boxes OTHER CODE chunk 4: ${OTHER_CODE}, want ${CANNED_CODE}" m10
    m10b() {
        canned_record "$1" tiff_ifd 3 12 100 100 crash crash-0123abcd
        set_field "$1/tiff_ifd-3.stats" code "${OTHER_CODE}"
        rm "$1/tiff_ifd-4.stats" "$1/tiff_ifd-5.stats"
    }
    case_red "another code on a crashed target" "tiff_ifd OTHER CODE chunk 3: ${OTHER_CODE}, want ${CANNED_CODE}" m10b
    # 10c. the first record in target order (not in file order, where audit comes
    # first) says what the others must match.
    m10c() { set_field "$1/tiff_ifd-1.stats" code "${OTHER_CODE}"; }
    case_red "the first record has another code" "audit OTHER CODE chunk 1: ${CANNED_CODE}, want ${OTHER_CODE}" m10c
    # 11. one record of another chunk length.
    m11() { set_field "$1/rewrite_png-5.stats" requested_seconds 60; }
    case_red "one record of another chunk length" "rewrite_png OTHER CHUNK LENGTH chunk 5: 60 s, want 17280 s" m11

    # One step of a later case: run a command, require its exit status and a line.
    #   expect <case name> <status> <want> <command...>
    expect() {
        local name=$1 status=$2 want=$3
        shift 3
        rc=0
        out="$("$@" 2>&1)" || rc=$?
        if [ "${rc}" -ne "${status}" ]; then
            printf 'fuzz-long --red-proof: FAIL: %s: exit %s, want %s:\n%s\n' "${name}" "${rc}" "${status}" "${out}" >&2
            failed=1
        elif ! printf '%s\n' "${out}" | grep -qF -- "${want}"; then
            printf 'fuzz-long --red-proof: FAIL: %s: no line says %s; got:\n%s\n' "${name}" "${want}" "${out}" >&2
            failed=1
        else
            printf 'fuzz-long --red-proof: %s: as expected (exit %s, %s)\n' "${name}" "${status}" "${want}"
        fi
    }
    absent() {
        if [ -e "$2" ]; then
            printf 'fuzz-long --red-proof: FAIL: %s: %s was left behind\n' "$1" "$2" >&2
            failed=1
        fi
    }

    # 12. nobody can pass `summary` the internal "do not judge this target" parameter.
    expect "summary with a fourth argument" 2 "usage:" summary "${tmp}/control" 5 86400 cli_args

    # The join cases. "lost" is a run that lost cli_args' chunk 2 leg, so it has
    # only chunk 1 of cli_args; "rerun" is cli_args alone, all five chunks.
    mkdir "${tmp}/lost" "${tmp}/rerun"
    cp "${tmp}/control"/*.stats "${tmp}/lost"
    rm "${tmp:?}/lost"/cli_args-[2-5].stats
    cp "${tmp}/control"/cli_args-*.stats "${tmp}/rerun"
    local e r o j
    # A fresh copy of both for case <n>, in $e and $r; $o is where its join goes.
    fresh() {
        e="${tmp}/join-$1/earlier"
        r="${tmp}/join-$1/rerun"
        o="${tmp}/join-$1/joined"
        mkdir "${tmp}/join-$1"
        cp -R "${tmp}/lost" "${e}"
        cp -R "${tmp}/rerun" "${r}"
    }
    local check=(check_join_with "${CANNED_CODE}")

    fresh control
    expect "join control: check-join" 0 "can be joined" "${check[@]}" "${e}" cli_args 5 17280
    expect "join control: join" 0 "join:" join_runs "${e}" "${r}" cli_args "${o}"
    expect "join control: summary" 0 "cli_args clean, 86400 s in 5 chunks" summary "${o}" 5 86400
    if [ "$(printf '%s\n' "${out}" | grep -c ' clean, ' || true)" -ne "${count}" ]; then
        printf 'fuzz-long --red-proof: FAIL: join control: not %s clean lines:\n%s\n' "${count}" "${out}" >&2
        failed=1
    fi

    # 1. cli_args crashed in the earlier run. The record is found by its target=
    # line, not its file name.
    j="cli_args crashed in the earlier run; a crash is never replaced (DEC-029)"
    fresh 1
    rm "${e}/cli_args-1.stats"
    canned_record "${e}" cli_args 1 12 0 50 crash crash-0123abcd
    mv "${e}/cli_args-1.stats" "${e}/zz.stats"
    expect "join 1: check-join, a crash in the earlier run" 1 "${j}" "${check[@]}" "${e}" cli_args 5 17280
    expect "join 1: join, a crash in the earlier run" 1 "${j}" join_runs "${e}" "${r}" cli_args "${o}"
    absent "join 1" "${o}"
    # 1b. a crash record the summary would call bad is still a crash record.
    fresh 1b
    canned_record "${e}" cli_args 1 12 0 50 crash crash-0123abcd
    sed -i.bak '/^code=/d' "${e}/cli_args-1.stats" && rm "${e}/cli_args-1.stats.bak"
    expect "join 1b: join, a crash record without code" 1 "${j}" join_runs "${e}" "${r}" cli_args "${o}"
    absent "join 1b" "${o}"
    # 2. another target of the earlier run lacks a chunk.
    fresh 2
    rm "${e}/audit-4.stats"
    expect "join 2: check-join, audit lacks a chunk" 1 "audit MISSING chunk 4 of 5" "${check[@]}" "${e}" cli_args 5 17280
    expect "join 2: join" 0 "join:" join_runs "${e}" "${r}" cli_args "${o}"
    expect "join 2: summary of the joined set" 1 "audit MISSING chunk 4 of 5" summary "${o}" 5 86400
    # 2b. another target of the earlier run is one second short.
    fresh 2b
    set_field "${e}/audit-5.stats" fuzzed_seconds 17279
    expect "join 2b: check-join, audit one second short" 1 "audit TOO FEW SECONDS: 86399 s fuzzed, 86400 s required" \
        "${check[@]}" "${e}" cli_args 5 17280
    # 3. the rerun fuzzed other code.
    fresh 3
    for j in "${r}"/*.stats; do set_field "${j}" code "${OTHER_CODE}"; done
    expect "join 3: join" 0 "join:" join_runs "${e}" "${r}" cli_args "${o}"
    expect "join 3: summary, the rerun has another code" 1 "cli_args OTHER CODE chunk 1: ${OTHER_CODE}, want ${CANNED_CODE}" \
        summary "${o}" 5 86400
    # 4. this checkout is not the code of the earlier run.
    fresh 4
    expect "join 4: check-join, the checkout has another code" 1 "have code ${CANNED_CODE}, this checkout's code is ${OTHER_CODE}" \
        check_join_with "${OTHER_CODE}" "${e}" cli_args 5 17280
    # 5. the earlier run used 60 s chunks.
    fresh 5
    for j in "${e}"/*.stats; do set_field "${j}" requested_seconds 60; done
    expect "join 5: check-join, 60 s chunks" 1 "have requested_seconds=60, want 17280" "${check[@]}" "${e}" cli_args 5 17280
    # 6. the rerun also holds a record of audit, under a cli_args file name.
    fresh 6
    cp "${tmp}/control/audit-1.stats" "${r}/cli_args-9.stats"
    expect "join 6: join, the rerun holds audit" 1 "the rerun holds a record of audit" join_runs "${e}" "${r}" cli_args "${o}"
    absent "join 6" "${o}"
    # 7. the rerun holds no record of cli_args.
    fresh 7
    rm "${r:?}"/*.stats
    expect "join 7: join, an empty rerun" 1 "the rerun holds no record of cli_args" join_runs "${e}" "${r}" cli_args "${o}"
    absent "join 7" "${o}"
    # 8. the rerun lost chunk 4. The earlier run's clean chunk 4 is not used.
    fresh 8
    cp "${tmp}/control"/cli_args-*.stats "${e}"
    rm "${r}/cli_args-4.stats"
    expect "join 8: join" 0 "join:" join_runs "${e}" "${r}" cli_args "${o}"
    expect "join 8: summary, the rerun lost chunk 4" 1 "cli_args MISSING chunk 4 of 5" summary "${o}" 5 86400
    # 9. an unknown target.
    fresh 9
    expect "join 9: check-join, an unknown target" 1 "not_a_target is not a [[bin]]" "${check[@]}" "${e}" not_a_target 5 17280
    # 9b. a crash that the records do not show, in a list of artifact names.
    artifacts() { printf '%s\n' "$@" | check_crash_artifacts; }
    expect "join 9b: a crash artifact" 1 "crash-audit-2" artifacts stats-audit-1 crash-audit-2 corpus-audit-1
    expect "join 9b: no crash artifact" 0 "uploaded no crash artifact" artifacts stats-audit-1 corpus-audit-1
    expect "join 9b: no artifact names" 1 "no artifact names read" artifacts
    # 9c. a damaged record of the target is not a lost job.
    fresh 9c
    damaged() {
        local what=$1 name
        name="join 9c: $1"
        case "${what}" in
            "a trailing space") sed 's/^result=.*/result=crash /' "${e}/cli_args-1.stats" ;;
            "a CR") sed 's/^result=.*/result=crash@/' "${e}/cli_args-1.stats" | tr '@' '\r' ;;
            "a leading space") sed 's/^result=.*/ result=crash/' "${e}/cli_args-1.stats" ;;
            "capitals") sed 's/^result=.*/result=CRASH/' "${e}/cli_args-1.stats" ;;
            "no result") sed '/^result=/d' "${e}/cli_args-1.stats" ;;
            "crash, then clean") printf 'result=crash\n' | cat - "${e}/cli_args-1.stats" ;;
        esac >"${tmp}/damaged"
        cp "${e}/cli_args-1.stats" "${tmp}/good"
        cp "${tmp}/damaged" "${e}/cli_args-1.stats"
        expect "${name}: check-join" 1 "does not say result=clean" "${check[@]}" "${e}" cli_args 5 17280
        expect "${name}: join" 1 "does not say result=clean" join_runs "${e}" "${r}" cli_args "${o}"
        absent "${name}" "${o}"
        cp "${tmp}/good" "${e}/cli_args-1.stats"
    }
    damaged "a trailing space"
    damaged "a CR"
    damaged "a leading space"
    damaged "capitals"
    damaged "no result"
    damaged "crash, then clean"
    # 9d. a key given twice: the last line wins, as in the summary's awk.
    fresh 9d
    printf 'target=audit\n' >>"${r}/cli_args-2.stats"
    expect "join 9d: a second target= line in the rerun" 1 "the rerun holds a record of audit" \
        join_runs "${e}" "${r}" cli_args "${o}"
    # 10. the output directory is already there.
    fresh 10
    mkdir "${o}"
    expect "join 10: join, the output directory exists" 1 "already exists" join_runs "${e}" "${r}" cli_args "${o}"
    # 11. two records of one chunk, with one file name: both arrive.
    fresh 11
    mkdir "${r}/again"
    cp "${r}/cli_args-1.stats" "${r}/again/cli_args-1.stats"
    expect "join 11: join" 0 "join:" join_runs "${e}" "${r}" cli_args "${o}"
    expect "join 11: summary, a chunk twice" 1 "cli_args BAD RECORD chunk 1: duplicate record" summary "${o}" 5 86400

    # 11b. the same in the earlier run.
    fresh 11b
    mkdir "${e}/again"
    cp "${e}/audit-1.stats" "${e}/again/audit-1.stats"
    expect "join 11b: join" 0 "join:" join_runs "${e}" "${r}" cli_args "${o}"
    expect "join 11b: summary, an earlier chunk twice" 1 "audit BAD RECORD chunk 1: duplicate record" summary "${o}" 5 86400

    # code_id, on a scratch repository with made-up identity. A commit is judged by
    # what it changes under src/, fuzz/ and Cargo.toml.
    local repo="${tmp}/repo" first previous
    scratch_git() {
        (
            # A caller's GIT_DIR and friends must not point this at another repository.
            # shellcheck disable=SC2046
            unset $(git rev-parse --local-env-vars)
            git -C "${repo}" -c user.name=red -c user.email=red@example.invalid \
                -c commit.gpgsign=false -c core.hooksPath=/dev/null "$@"
        )
    }
    commit_in() {
        printf 'x\n' >>"${repo}/$1"
        scratch_git add -A && scratch_git commit -q -m "$1"
    }
    id_of() {
        code_id "${repo}" 2>&1 || true
    }
    # code_is <case name> <same|differs> <previous id>
    code_is() {
        local name=$1 how=$2 was=$3 now ok=0
        now="$(id_of)"
        case "${now}" in
            *[!0-9a-f]*) ;;
            *) if [ "${#now}" -eq 40 ]; then ok=1; fi ;;
        esac
        if [ "${how}" = same ] && [ "${now}" != "${was}" ]; then ok=0; fi
        if [ "${how}" = differs ] && [ "${now}" = "${was}" ]; then ok=0; fi
        if [ "${ok}" -ne 1 ]; then
            printf 'fuzz-long --red-proof: FAIL: code: %s: was %s, is %s\n' "${name}" "${was}" "${now}" >&2
            failed=1
        else
            printf 'fuzz-long --red-proof: code: %s: %s, as expected\n' "${name}" "${how}"
        fi
    }
    mkdir -p "${repo}/src" "${repo}/fuzz" "${repo}/docs"
    printf 'x\n' >"${repo}/src/lib.rs"
    printf 'x\n' >"${repo}/fuzz/Cargo.toml"
    printf 'x\n' >"${repo}/Cargo.toml"
    printf 'x\n' >"${repo}/docs/a.md"
    scratch_git init -q
    scratch_git add -A
    scratch_git commit -q -m first
    first="$(id_of)"
    code_is "the same twice" same "${first}"
    commit_in docs/a.md
    code_is "after a commit in docs/" same "${first}"
    commit_in src/lib.rs
    code_is "after a commit in src/" differs "${first}"
    previous="$(id_of)"
    commit_in fuzz/Cargo.toml
    code_is "after a commit in fuzz/" differs "${previous}"
    previous="$(id_of)"
    commit_in Cargo.toml
    code_is "after a commit in Cargo.toml" differs "${previous}"
    previous="$(id_of)"
    FUZZ_TOOLCHAIN=nightly-2000-01-01 code_is "with another toolchain" differs "${previous}"
    printf 'y\n' >>"${repo}/src/lib.rs"
    expect "code: an unstaged edit" 0 "uncommitted" code_id "${repo}"
    scratch_git checkout -q -- src/lib.rs
    printf 'y\n' >"${repo}/src/new.rs"
    expect "code: a new untracked file in src/" 0 "uncommitted" code_id "${repo}"
    rm "${repo}/src/new.rs"
    printf 'y\n' >>"${repo}/fuzz/Cargo.toml"
    expect "code: an edit in fuzz/" 0 "uncommitted" code_id "${repo}"
    scratch_git checkout -q -- fuzz/Cargo.toml
    printf 'y\n' >>"${repo}/Cargo.toml"
    expect "code: an edit in Cargo.toml" 0 "uncommitted" code_id "${repo}"
    scratch_git checkout -q -- Cargo.toml
    scratch_git rm -q -r fuzz
    scratch_git commit -q -m no-fuzz
    expect "code: a tree without fuzz/" 1 "want 3" code_id "${repo}"

    rm -rf "${tmp}"
    if [ "${failed}" -ne 0 ]; then
        return 1
    fi
    echo "fuzz-long --red-proof: ok (the control of ${count} clean targets passes; each broken run, join and code case gives its own answer)"
}

usage() {
    echo "usage: $0 chunk <target> <n> <seconds> <stats> | summary <dir> <chunks> <required-seconds> | code |" \
        "check-join <earlier-dir> <target> <chunks> <chunk-seconds> | check-crash-artifacts | join <earlier-dir> <rerun-dir> <target> <out-dir> | --red-proof" >&2
    exit 2
}

case "${1:-}" in
    --red-proof) red_proof ;;
    chunk) shift; chunk "$@" ;;
    summary) shift; summary "$@" ;;
    code) [ "$#" -eq 1 ] || usage; code_id "${REPO_ROOT}" ;;
    check-join) shift; check_join "$@" ;;
    check-crash-artifacts) [ "$#" -eq 1 ] || usage; check_crash_artifacts ;;
    join) shift; join_runs "$@" ;;
    *) usage ;;
esac
