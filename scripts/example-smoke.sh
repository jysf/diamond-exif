#!/usr/bin/env bash
# scripts/example-smoke.sh — builds every example, then runs the one whose output
# ExifTool can check (SPEC-082, design §11 "example smoke").
#
# `examples/strip_corpus.rs` strips a JPEG under a policy and writes the result
# to stdout. Here it runs over one committed seed, the full-house JPEG, and its
# output goes to ExifTool twice:
#   control  policy `none`   ExifTool must see the file type, a GPS reference and
#                            an artist: exactly `jpg`, `Unknown (a)`, `a`. Without
#                            this, an empty answer below proves nothing.
#   check    policy `all_pii` ExifTool must see only the file type: `jpg`. It read
#                            the file (type, no error) and sees neither value.
# Needs ExifTool on PATH (never linked; CI installs the pinned version). Every
# ExifTool call has a time limit.
#
# `--red-proof` runs the check functions below, not the examples' servers, on
# canned inputs made in a temporary directory: each of five broken inputs must
# fail its own check, naming it, and the good inputs (the control) must pass.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SEED="fuzz/seeds/audit/audit-full-house-jpeg"
# The policy whose output must show no PII.
CHECK_POLICY=all_pii
LIMIT_SECS=30

die() {
    echo "example-smoke: FAIL: $*" >&2
    exit 1
}

# Run a command with a time limit: `timeout` (Linux), `gtimeout`, or perl's alarm
# (macOS has neither by default).
limited() {
    if command -v timeout >/dev/null 2>&1; then
        timeout "${LIMIT_SECS}" "$@"
    elif command -v gtimeout >/dev/null 2>&1; then
        gtimeout "${LIMIT_SECS}" "$@"
    else
        perl -e 'alarm shift; exec @ARGV' -- "${LIMIT_SECS}" "$@"
    fi
}

corpus() {
    cargo run --release --locked --quiet --example strip_corpus -- "$@"
}

# `exiftool -s3` over a file on stdin: the values of the tags the smoke names, in
# that order. Never `-m`: a warning must show.
exif_values() {
    limited exiftool -s3 -FileTypeExtension -GPSLatitudeRef -Artist -Error -
}

# The checks. Each returns non-zero after printing `<name>: ...` on stderr, so the
# red proofs can require the right check to fail by name. None of them exits.
fail() {
    echo "$*" >&2
    return 1
}

# ExifTool reads a truncated JPEG as `jpg` with no error (measured, SPEC-083), so
# completeness is witnessed by length: the output is the input minus the bytes the
# run says it removed.
# usage: check_length SEED OUT BYTES_REMOVED
check_length() {
    local seed_len out_len
    seed_len="$(wc -c <"$1" | tr -d ' ')"
    out_len="$(wc -c <"$2" | tr -d ' ')"
    [ "${out_len}" -eq $((seed_len - $3)) ] \
        || fail "length witness: output is ${out_len} bytes, want ${seed_len} - $3 = $((seed_len - $3))"
}

# The server's response must be the library's whole output, byte for byte.
# usage: check_cmp LIBRARY_OUTPUT RESPONSE
check_cmp() {
    cmp -s "$1" "$2" || fail "cmp witness: the response is not byte-identical to the library's output"
}

# A non-image upload is refused with 422.
# usage: check_refusal HTTP_STATUS
check_refusal() {
    [ "$1" = 422 ] || fail "refusal check: want HTTP 422 for a non-image, got $1"
}

# usage: check_exiftool FILE  (ExifTool reads FILE and sees only its type)
check_exiftool() {
    local got
    got="$(exif_values <"$1")" || fail "exiftool check: exiftool failed on $1" || return 1
    [ "${got}" = "jpg" ] \
        || fail "exiftool check: want exactly jpg, got: $(printf '%s' "${got}" | tr '\n' '|')"
}

# One red proof: `check ARGS...` must fail, and its message must start with the
# check's name.
expect_fail() {
    local label="$1" name="$2" err
    shift 2
    if err="$("$@" 2>&1)"; then
        die "red proof ${label}: ${name} passed on a broken input"
    fi
    case "${err}" in
        "${name}:"*) echo "red proof ${label}: ${name} fails: ${err}" ;;
        *) die "red proof ${label}: wanted a '${name}:' failure, got: ${err}" ;;
    esac
}

# The five red proofs and their control, on files made in ${work}. The good inputs
# first (the control), so a red cannot come from a broken harness.
red_proofs() {
    check_length "${SEED}" "${work}/stripped.jpg" "${removed}" || die "control: length witness"
    check_exiftool "${work}/stripped.jpg" || die "control: exiftool check"
    check_cmp "${work}/stripped.jpg" "${work}/stripped.jpg" || die "control: cmp witness"
    check_refusal 422 || die "control: refusal check"
    echo "red-proof control: all four checks pass on the good inputs"

    head -c 64 "${work}/stripped.jpg" >"${work}/cut.jpg"
    expect_fail 1 "length witness" check_length "${SEED}" "${work}/cut.jpg" "${removed}"
    expect_fail 2 "exiftool check" check_exiftool "${work}/none.jpg"
    local len
    len="$(wc -c <"${work}/stripped.jpg" | tr -d ' ')"
    head -c $((len - 1)) "${work}/stripped.jpg" >"${work}/short.jpg"
    expect_fail 3 "cmp witness" check_cmp "${work}/stripped.jpg" "${work}/short.jpg"
    perl -0777 -pe 'substr($_, 10, 1) = chr(ord(substr($_, 10, 1)) ^ 0xff)' \
        <"${work}/stripped.jpg" >"${work}/flipped.jpg"
    expect_fail 4 "cmp witness" check_cmp "${work}/stripped.jpg" "${work}/flipped.jpg"
    expect_fail 5 "refusal check" check_refusal 200
}

MODE=smoke
case "${1:-}" in
    "") ;;
    --red-proof) MODE=red-proof ;;
    *) die "usage: example-smoke.sh [--red-proof]" ;;
esac

cd "${REPO_ROOT}"
command -v exiftool >/dev/null 2>&1 || die "exiftool is not on PATH"
[ -f "${SEED}" ] || die "missing ${SEED}"

# Every example builds, as released.
cargo build --release --locked --examples

work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT
cp "${SEED}" "${work}/"

# The run itself: exit 0, and the counts the seed gives.
report="$(corpus "${work}")" || die "strip_corpus exited non-zero"
printf '%s\n' "${report}" | sed -n 1,3p
case "${report}" in
    "files 1  jpegs 1"*) ;;
    *) die "expected a report starting 'files 1  jpegs 1', got: ${report%%$'\n'*}" ;;
esac
# (a `case`, not `grep -q` in a pipe: an early-exiting reader would SIGPIPE the
# writer, which `pipefail` turns into a failure)
case $'\n'"${report}" in
    *$'\n'"all_pii: ok 1"*) ;;
    *) die "expected a line starting 'all_pii: ok 1'" ;;
esac
# The bytes the policy removed, read from the run's own line.
removed="$(printf '%s\n' "${report}" | sed -n 's/^all_pii: .* bytes_removed \([0-9][0-9]*\) .*/\1/p')"
case "${removed}" in
    '' | *[!0-9]*) die "no bytes_removed on the all_pii line" ;;
esac

# The hash comes from the run, not from this script.
hash="$(corpus "${work}" --hashes)" || die "strip_corpus --hashes exited non-zero"
case "${hash}" in
    [0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f]) ;;
    *) die "--hashes did not print one 8-digit hash: ${hash}" ;;
esac

# The control: with nothing stripped ExifTool sees all three.
corpus "${work}" --emit "${hash}" none >"${work}/none.jpg" || die "--emit none failed"
control="$(exif_values <"${work}/none.jpg")" || die "exiftool failed on the control"
want_control="$(printf 'jpg\nUnknown (a)\na')"
[ "${control}" = "${want_control}" ] \
    || die "control: want jpg / Unknown (a) / a, got: ${control}"
echo "control (${hash}, none):" "$(printf '%s' "${control}" | tr '\n' '|')"

# The check: after the policy ExifTool still reads the file, and sees only its type.
corpus "${work}" --emit "${hash}" "${CHECK_POLICY}" >"${work}/stripped.jpg" \
    || die "--emit ${CHECK_POLICY} failed"
# ExifTool cannot see a truncated output, so length witnesses completeness first.
check_length "${SEED}" "${work}/stripped.jpg" "${removed}" || die "the ${CHECK_POLICY} output"
echo "length witness (${CHECK_POLICY}): $(wc -c <"${work}/stripped.jpg" | tr -d ' ') bytes = seed $(wc -c <"${SEED}" | tr -d ' ') - ${removed}"
check_exiftool "${work}/stripped.jpg" || die "the ${CHECK_POLICY} output"
echo "check (${hash}, ${CHECK_POLICY}): jpg"

if [ "${MODE}" = red-proof ]; then
    red_proofs
    echo "example-smoke --red-proof: ok"
    exit 0
fi

# The server, as a user runs it. It is this script's process: stopped by its PID
# on every exit path, and never anything else.
server_pid=""
stop_server() {
    if [ -n "${server_pid}" ]; then
        kill "${server_pid}" 2>/dev/null || true
        wait "${server_pid}" 2>/dev/null || true
        server_pid=""
    fi
}
trap 'stop_server; rm -rf "${work}"' EXIT

"${CARGO_TARGET_DIR:-${REPO_ROOT}/target}/release/examples/axum_upload" 127.0.0.1:0 \
    >"${work}/server.log" 2>&1 &
server_pid=$!
addr=""
for _ in $(seq 1 100); do
    addr="$(sed -n 's/^listening on //p' "${work}/server.log")"
    [ -n "${addr}" ] && break
    kill -0 "${server_pid}" 2>/dev/null || die "axum_upload exited early: $(cat "${work}/server.log")"
    sleep 0.1
done
[ -n "${addr}" ] || die "axum_upload printed no 'listening on' line"

curl --fail --silent --show-error --max-time 30 --data-binary @"${SEED}" \
    -o "${work}/response.jpg" "${addr}/strip" || die "the upload failed"
# The library's output is the same one the length witness and ExifTool read above.
check_cmp "${work}/stripped.jpg" "${work}/response.jpg" || die "the server's response"
echo "cmp witness: the response is byte-identical to the library's ${CHECK_POLICY} output"
check_exiftool "${work}/response.jpg" || die "the server's response"
echo "check (server response): jpg"

status="$(curl --silent --show-error --max-time 30 -o /dev/null -w '%{http_code}' \
    --data-binary 'not an image' "${addr}/strip")" || die "the refusal request failed"
check_refusal "${status}" || die "the non-image upload"
echo "refusal: a non-image gets ${status}"

echo "example-smoke: ok"
