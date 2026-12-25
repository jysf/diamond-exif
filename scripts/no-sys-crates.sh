#!/usr/bin/env bash
# scripts/no-sys-crates.sh — fails if `exif-core`'s dependency tree holds a `-sys`
# crate (SPEC-082, design §11 "-sys zero check"). A `-sys` crate links a C
# library, which would break the crate's pure-Rust promise and its WASM and
# Workers targets. The tree is empty today (the crate has no dependencies); this
# guards the first addition.
#
# Usage:
#   scripts/no-sys-crates.sh              check the real tree (cargo tree, --locked)
#   scripts/no-sys-crates.sh --red-proof  run the matcher on two canned trees: a
#                                         clean one must pass, one with
#                                         `libz-sys` must fail and name it
#                                         (constraint `oracle-must-be-shown-red`)
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# The `cargo tree --prefix none` lines on stdin: print each `-sys` crate (name
# and version), once. A crate is `-sys` if its NAME ends in it, so `sysinfo` and
# `libc` are not.
sys_crates() {
    local line name seen=""
    while IFS= read -r line; do
        name="${line%% *}"
        case "${name}" in
            *-sys)
                case "${seen}" in
                    *"|${name}|"*) ;;
                    *)
                        seen="${seen}|${name}|"
                        printf '%s\n' "${line}"
                        ;;
                esac
                ;;
        esac
    done
}

# Exit 0 on a clean listing (stdin); otherwise name every -sys crate and exit 1.
check_listing() {
    local found
    found="$(sys_crates)"
    if [ -n "${found}" ]; then
        printf 'no-sys-crates: FAIL: the dependency tree holds a -sys crate:\n'
        printf '  %s\n' "${found}"
        return 1
    fi
    return 0
}

red_proof() {
    local clean sys out
    clean='exif-core v0.2.0-alpha.2 (/work/exif-core)
libc v0.2.150
sysinfo v0.30.0
cc v1.0.83 (*)'
    sys='exif-core v0.2.0-alpha.2 (/work/exif-core)
libz-sys v1.1.0
cc v1.0.83'
    # The control: a clean tree passes.
    if ! printf '%s\n' "${clean}" | check_listing >/dev/null; then
        echo "no-sys-crates --red-proof: FAIL: the clean tree was rejected" >&2
        return 1
    fi
    # The red: a -sys tree fails, and the message names the crate.
    if out="$(printf '%s\n' "${sys}" | check_listing)"; then
        echo "no-sys-crates --red-proof: FAIL: a tree with libz-sys passed" >&2
        return 1
    fi
    case "${out}" in
        *libz-sys*) ;;
        *)
            echo "no-sys-crates --red-proof: FAIL: the failure did not name libz-sys: ${out}" >&2
            return 1
            ;;
    esac
    printf '%s\n' "${out}"
    echo "no-sys-crates --red-proof: ok (clean tree passes; libz-sys is rejected, by name)"
}

main() {
    local tree
    cd "${REPO_ROOT}"
    tree="$(cargo tree -e normal,build -p exif-core --locked --prefix none)"
    # A mute `cargo tree` must not read as a clean tree: the root is always listed.
    case "${tree}" in
        exif-core\ *) ;;
        *)
            echo "no-sys-crates: FAIL: cargo tree did not list exif-core first: ${tree}" >&2
            return 1
            ;;
    esac
    printf '%s\n' "${tree}" | check_listing
    echo "no-sys-crates: ok ($(printf '%s\n' "${tree}" | wc -l | tr -d ' ') crate(s) in the tree, no -sys crate)"
}

case "${1:-}" in
    --red-proof) red_proof ;;
    "") main ;;
    *)
        echo "usage: $0 [--red-proof]" >&2
        exit 2
        ;;
esac
