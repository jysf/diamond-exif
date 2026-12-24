#!/usr/bin/env bash
# scripts/api-check-red-proof.sh — proves the public-API guard (SPEC-081,
# DEC-027) actually bites: `scripts/api-snapshot.sh --check` must pass on an
# unmutated copy of the crate (the CONTROL), and must fail, naming the item,
# on each of ten changes planted alone in a COPY (constraint
# `oracle-must-be-shown-red` applied to a gate). Modelled on
# scripts/lint-red-proof.sh: the working tree is never mutated.
#
# Why the control comes first: a red from a mutated copy proves nothing unless
# the unmutated copy is green under the same command. Without it, a copy that
# could not build rustdoc JSON at all would "fail" all ten cases.
#
# The ten cases (each applied alone, to a fresh copy, and each must compile,
# because a copy that does not build fails for the wrong reason):
#   1. a new `pub fn` in `policy`                          (stable tier)
#   2. a new `pub fn` in `heic`                            (unstable tier)
#   3. `StripSpec::len` removed                            (stable removal)
#   4. a changed parameter type, `StripSpec::intersects`   (stable signature)
#   5. a new variant of `write::RemovalKind`               (stable enum)
#   6. a public field's type changed in `heic::Extent`     (unstable struct)
#   7. a new stable `pub fn` taking `&tiff::Ifd`           (tier check only: the
#      snapshot is REGENERATED in the copy first, so a diff cannot catch it)
#   8. `derive(Clone)` removed from `write::Stripped`      (a trait impl gone)
#   9. a `format_version` other than 60                    (via the override
#      variable that only this script sets)
#  10. a new stable generic struct bounded by `tiff::Ifd`  (tier check only, as
#      case 7, through a struct's generics rather than a fn signature)
#
# Each case must fail with a message that NAMES the item; "failed somehow" is
# not enough (DEC-009's lesson, repeated here).
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=scripts/_lib.sh
source "${SCRIPT_DIR}/_lib.sh"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
require_initialized

for f in Cargo.toml Cargo.lock src/lib.rs scripts/api-snapshot.sh api/exif-core.txt; do
    [ -e "${REPO_ROOT}/${f}" ] || die "missing ${REPO_ROOT}/${f} — nothing to copy"
done

WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/exif-core-api-red-proof.XXXXXX")"
cleanup() {
    rm -rf "$WORK_DIR"
}
trap cleanup EXIT

COPY="${WORK_DIR}/copy"
# One target directory for every copy: rustdoc JSON builds are about 1 s once
# the (dependency-free) crate is cached.
export API_SNAPSHOT_TARGET_DIR="${WORK_DIR}/target"

fresh_copy() {
    rm -rf "$COPY"
    mkdir -p "${COPY}/scripts" "${COPY}/api"
    cp "${REPO_ROOT}/Cargo.toml" "${REPO_ROOT}/Cargo.lock" "$COPY/"
    cp -R "${REPO_ROOT}/src" "${COPY}/src"
    cp "${REPO_ROOT}/scripts/api-snapshot.sh" "${COPY}/scripts/"
    cp "${REPO_ROOT}/api/exif-core.txt" "${COPY}/api/"
}

# replace_once <file> <old> <new>: edit a copied file, and fail loudly when the
# text is not there exactly once (a stale mutation must not become a silent
# no-op, which would make the case pass or fail for the wrong reason).
replace_once() {
    python3 -I - "$1" "$2" "$3" <<'PY'
import sys
path, old, new = sys.argv[1:4]
text = open(path, encoding="utf-8").read()
if text.count(old) != 1:
    sys.exit("red proof: expected exactly one occurrence of %r in %s, found %d"
             % (old, path, text.count(old)))
open(path, "w", encoding="utf-8").write(text.replace(old, new))
PY
}

append_to() {
    printf '%s\n' "$2" >> "$1"
}

# The mutations. Each edits the fresh copy in $COPY and compiles.
mutate_1() { append_to "${COPY}/src/policy.rs" $'\n/// Red-proof addition.\npub fn red_proof_added() {}'; }
mutate_2() { append_to "${COPY}/src/heic/mod.rs" $'\n/// Red-proof addition.\npub fn red_proof_added() {}'; }
mutate_3() {
    replace_once "${COPY}/src/policy.rs" $'    /// How many categories are in the set.\n    pub fn len(self) -> usize {\n        self.categories().count()\n    }\n\n' ''
}
mutate_4() {
    replace_once "${COPY}/src/policy.rs" \
        $'pub fn intersects(self, other: StripSpec) -> bool {\n        self.0 & other.0 != 0' \
        $'pub fn intersects(self, other: impl Into<StripSpec>) -> bool {\n        self.0 & other.into().0 != 0'
}
mutate_5() {
    replace_once "${COPY}/src/write/mod.rs" 'pub enum RemovalKind {' $'pub enum RemovalKind {\n    /// Red-proof variant.\n    RedProofVariant,'
}
mutate_6() {
    replace_once "${COPY}/src/heic/mod.rs" $'    pub offset: u64,\n    /// The extent length' $'    pub offset: RedProofOffset,\n    /// The extent length'
    append_to "${COPY}/src/heic/mod.rs" $'\n/// Red-proof alias.\npub type RedProofOffset = u64;'
}
mutate_7() {
    append_to "${COPY}/src/policy.rs" $'\n/// Red-proof: a stable signature naming an unstable type.\npub fn red_proof_unstable(_ifd: &crate::tiff::Ifd) {}'
    # Regenerate the snapshot IN THE COPY, so the diff is empty and only the
    # tier check can reject this. The generator writes the file and then fails
    # its tier check, so a non-zero exit here is expected.
    (cd "$COPY" && ./scripts/api-snapshot.sh) > "${WORK_DIR}/regen.log" 2>&1 || true
    grep -q 'red_proof_unstable' "${COPY}/api/exif-core.txt" \
        || die "case 7: regenerating the copy's snapshot did not record the planted function; log: $(cat "${WORK_DIR}/regen.log")"
}
mutate_8() {
    replace_once "${COPY}/src/write/mod.rs" $'#[derive(Debug, Clone, PartialEq, Eq)]\n#[non_exhaustive]\npub struct Stripped {' $'#[derive(Debug, PartialEq, Eq)]\n#[non_exhaustive]\npub struct Stripped {'
}
mutate_9() { :; }   # no source change: the override variable does it
mutate_10() {
    append_to "${COPY}/src/policy.rs" $'\n/// Red-proof: a stable struct whose bound names an unstable type.\npub struct RedProofGeneric<T: Into<crate::tiff::Ifd>>(core::marker::PhantomData<T>);'
    # As case 7: regenerate in the copy so only the tier check can reject it.
    (cd "$COPY" && ./scripts/api-snapshot.sh) > "${WORK_DIR}/regen.log" 2>&1 || true
    grep -q 'RedProofGeneric' "${COPY}/api/exif-core.txt" \
        || die "case 10: regenerating the copy's snapshot did not record the planted struct; log: $(cat "${WORK_DIR}/regen.log")"
}

FAILED=0
CASES=0

# run_case <n> <label> <expected substring>... : the case must fail --check and
# its output must contain every expected substring.
run_case() {
    local n="$1" label="$2" out="${WORK_DIR}/case-$1.log" code=0 want missing=""
    shift 2
    CASES=$((CASES + 1))
    fresh_copy
    "mutate_${n}"
    local env_override=()
    if [ "$n" = 9 ]; then
        env_override=(API_SNAPSHOT_EXPECT_FORMAT_VERSION=61)
    fi
    (cd "$COPY" && env ${env_override[@]+"${env_override[@]}"} ./scripts/api-snapshot.sh --check) > "$out" 2>&1 || code=$?
    if [ "$code" -eq 0 ]; then
        echo "${RED}FAIL${RESET} case ${n}: ${label}: --check PASSED (exit 0); it must reject this change"
        FAILED=$((FAILED + 1))
        return
    fi
    for want in "$@"; do
        grep -qF -- "$want" "$out" || missing="${missing}'${want}' "
    done
    if [ -n "$missing" ]; then
        echo "${RED}FAIL${RESET} case ${n}: ${label}: rejected (exit ${code}) but the output does not name ${missing}"
        sed 's/^/    | /' "$out" | head -20
        FAILED=$((FAILED + 1))
        return
    fi
    if { [ "$n" = 7 ] || [ "$n" = 10 ]; } && grep -qF 'SNAPSHOT DIFFERS' "$out"; then
        echo "${RED}FAIL${RESET} case ${n}: ${label}: the snapshot differed, so a diff, not the tier check, could have caught it"
        FAILED=$((FAILED + 1))
        return
    fi
    echo "${GREEN}ok${RESET} case ${n}: ${label}: rejected (exit ${code}), names $*"
}

# ── The control ─────────────────────────────────────────────────────────────
info "control: the UNMUTATED copy, --check — this MUST pass:"
fresh_copy
CONTROL_CODE=0
(cd "$COPY" && ./scripts/api-snapshot.sh --check) > "${WORK_DIR}/control.log" 2>&1 || CONTROL_CODE=$?
if [ "$CONTROL_CODE" -ne 0 ]; then
    cat "${WORK_DIR}/control.log"
    die "the CONTROL failed (exit ${CONTROL_CODE}) on the UNMUTATED copy. Nothing below means anything until \`scripts/api-snapshot.sh --check\` passes at the repo root."
fi
success "control: the unmutated copy passes --check. A red below is attributable to the planted change."

run_case 1 "new pub fn in policy (stable)" 'exif_core::policy::red_proof_added'
run_case 2 "new pub fn in heic (unstable)" 'exif_core::heic::red_proof_added'
run_case 3 "StripSpec::len removed (stable)" 'exif_core::policy::StripSpec::len'
run_case 4 "StripSpec::intersects parameter type changed (stable)" 'exif_core::policy::StripSpec::intersects'
run_case 5 "new variant in write::RemovalKind (stable)" 'exif_core::write::RemovalKind::RedProofVariant'
run_case 6 "heic::Extent::offset type changed (unstable)" 'exif_core::heic::Extent::offset'
run_case 7 "stable fn taking &tiff::Ifd, snapshot regenerated (tier check only)" 'exif_core::policy::red_proof_unstable' 'exif_core::tiff::Ifd' 'TIER VIOLATION'
run_case 8 "derive(Clone) removed from write::Stripped (stable)" 'core::clone::Clone for exif_core::write::Stripped'
run_case 9 "format_version override (expects 61, rustdoc writes 60)" 'format_version' '60' '61'
run_case 10 "stable struct bounded by tiff::Ifd, snapshot regenerated (tier check only)" 'exif_core::policy::RedProofGeneric' 'exif_core::tiff::Ifd' 'TIER VIOLATION'

if [ "$FAILED" -ne 0 ]; then
    die "${FAILED} of ${CASES} cases did not go red. The API guard does not bite."
fi
success "api-check red-proof: control green, ${CASES} of ${CASES} planted changes rejected, each naming its item."
