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
checked="$(exif_values <"${work}/stripped.jpg")" || die "exiftool failed on the stripped file"
[ "${checked}" = "jpg" ] \
    || die "check (${CHECK_POLICY}): want exactly jpg, got: ${checked}"
echo "check (${hash}, ${CHECK_POLICY}):" "$(printf '%s' "${checked}" | tr '\n' '|')"

echo "example-smoke: ok"
