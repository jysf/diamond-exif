#!/usr/bin/env bash
# scripts/api-snapshot.sh — the public-API guard (SPEC-081, DEC-027).
#
#   scripts/api-snapshot.sh           write api/exif-core.txt
#   scripts/api-snapshot.sh --check   diff it against what the code generates
#
# api/exif-core.txt lists every public item of exif-core, one sorted line each:
#
#     <tier> <kind> <path>[: <signature>]
#
# generated from rustdoc JSON, never edited by hand. <tier> is `stable` or
# `unstable` (DEC-027: by module, plus `reader::ByteOrder` and `tiff::IfdKind`).
# <kind> is mod, use, struct, enum, variant, field, fn, method, const,
# assoc-const, type or impl. Items are listed at their canonical public path:
# the path they are defined at when that module is public, otherwise the
# shortest public re-export path (so `write::ExifBlock`, not `write::block::`).
#
# Two checks, both failing the script:
#   1. SNAPSHOT DIFFERS (--check only): the file is not what the code generates.
#   2. TIER VIOLATION (both modes): a stable line's signature names an unstable
#      crate type, or a stable module re-exports an unstable item. In write mode
#      the snapshot is still written first, then the script fails.
#
# The rustdoc JSON format changes between nightlies, so the nightly is pinned
# (TOOLCHAIN below, and the `api` job in .github/workflows/ci.yml) and the
# script refuses any other `format_version`. Bumping the pin means re-measuring
# the format version here and in the red proof's expectations.
#
# Plain bash with inline `python3 -I`, like the other gates: no dependency.
# API_SNAPSHOT_EXPECT_FORMAT_VERSION and API_SNAPSHOT_TARGET_DIR exist for
# scripts/api-check-red-proof.sh; nothing else sets them.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
TOOLCHAIN="nightly-2026-07-11"
EXPECT_FORMAT_VERSION="${API_SNAPSHOT_EXPECT_FORMAT_VERSION:-60}"
TARGET_DIR="${API_SNAPSHOT_TARGET_DIR:-${REPO_ROOT}/target/api-snapshot}"
SNAPSHOT="${REPO_ROOT}/api/exif-core.txt"
UPDATE_CMD="scripts/api-snapshot.sh   (or: just api-snapshot)"

die() {
    echo "api-snapshot: ERROR: $*" >&2
    exit 1
}

MODE="write"
case "${1:-}" in
    '') ;;
    --check) MODE="check" ;;
    *) echo "usage: scripts/api-snapshot.sh [--check]" >&2; exit 2 ;;
esac
[ "$#" -le 1 ] || { echo "usage: scripts/api-snapshot.sh [--check]" >&2; exit 2; }

# `cargo +toolchain` needs rustup's cargo, not a Homebrew one that shadows it.
export PATH="${HOME}/.cargo/bin:${PATH}"
command -v python3 > /dev/null || die "python3 not found"
cargo "+${TOOLCHAIN}" --version > /dev/null 2>&1 \
    || die "toolchain ${TOOLCHAIN} is not installed (rustup toolchain install ${TOOLCHAIN})"

JSON="${TARGET_DIR}/doc/exif_core.json"
rm -f "$JSON"
BUILD_LOG="$(mktemp "${TMPDIR:-/tmp}/api-snapshot-build.XXXXXX")"
GENERATED="$(mktemp "${TMPDIR:-/tmp}/api-snapshot-out.XXXXXX")"
trap 'rm -f "$BUILD_LOG" "$GENERATED"' EXIT

# Library only; --locked keeps Cargo.lock untouched. Its own target directory,
# so the nightly never mixes with the stable builds in target/.
if ! (cd "$REPO_ROOT" && cargo "+${TOOLCHAIN}" rustdoc --lib --locked --quiet \
        --target-dir "$TARGET_DIR" -- -Z unstable-options --output-format json) > "$BUILD_LOG" 2>&1; then
    cat "$BUILD_LOG" >&2
    die "cargo rustdoc (${TOOLCHAIN}) failed"
fi
[ -f "$JSON" ] || die "cargo rustdoc did not write ${JSON}"

# The generator. Exit 0: fine. Exit 2: cannot render (a format or type form it
# does not handle, or a module with no tier): fatal, nothing written. Exit 3:
# the snapshot was written, but a tier violation was found.
PY_EXIT=0
python3 -I - "$JSON" "$EXPECT_FORMAT_VERSION" "$GENERATED" <<'PY' || PY_EXIT=$?
import json
import os
import sys
from collections import defaultdict

json_path, expect_format, out_path = sys.argv[1], int(sys.argv[2]), sys.argv[3]

# DEC-027, hard-coded on purpose: a new module must be given a tier by a
# decision, so an unknown module is an error rather than a default.
STABLE_MODULES = {"audit", "error", "policy", "report", "write"}
UNSTABLE_MODULES = {"heic", "jpeg", "png", "tiff", "webp", "reader"}
# Unstable modules' types that stable signatures name (DEC-027).
STABLE_EXCEPTIONS = ("reader::ByteOrder", "tiff::IfdKind")
# A compiler marker that `derive(PartialEq)` adds; not part of the API.
SKIPPED_TRAITS = {"core::marker::StructuralPartialEq"}


class Unhandled(Exception):
    pass


def _report_unhandled(exc_type, exc, tb):
    if issubclass(exc_type, Unhandled):
        sys.stderr.write("api-snapshot: ERROR: %s\n" % exc)
        sys.stderr.flush()
        os._exit(2)
    sys.__excepthook__(exc_type, exc, tb)


sys.excepthook = _report_unhandled


with open(json_path, encoding="utf-8") as fh:
    data = json.load(fh)

found = data.get("format_version")
if found != expect_format:
    print(
        "api-snapshot: ERROR: rustdoc JSON format_version is %s (found), but this script"
        " expects %s. The format changes between nightlies: re-measure it when the"
        " nightly pin changes." % (found, expect_format),
        file=sys.stderr,
    )
    sys.exit(2)

index = data["index"]
paths = data["paths"]
root_item = index[str(data["root"])]
CRATE = root_item["name"]


def kind_of(item):
    return next(iter(item["inner"]))


def fail(msg):
    raise Unhandled(msg)


# ── Pass 1: every public path that reaches an item ──────────────────────────
public_paths = defaultdict(set)  # id -> {path}
module_paths = {}  # id -> path
uses = []  # (use path, target id, tier-relevant module path)


def walk_module(mod_id, path):
    for child_id in index[str(mod_id)]["inner"]["module"]["items"]:
        item = index[str(child_id)]
        if item["visibility"] != "public":
            continue
        kind = kind_of(item)
        if kind == "module":
            child_path = path + "::" + item["name"]
            module_paths[child_id] = child_path
            walk_module(child_id, child_path)
        elif kind == "use":
            use = item["inner"]["use"]
            use_path = path + "::" + use["name"]
            if use["is_glob"]:
                fail("glob re-export %s: the generator lists re-exports one by one" % use_path)
            target = use["id"]
            if target is None or str(target) not in index:
                fail("re-export %s names an item outside this crate" % use_path)
            if kind_of(index[str(target)]) == "module":
                fail("re-export %s re-exports a module" % use_path)
            public_paths[target].add(use_path)
            uses.append((use_path, target))
        else:
            public_paths[child_id].add(path + "::" + item["name"])


walk_module(data["root"], CRATE)

# ── Canonical paths ─────────────────────────────────────────────────────────
canon = {}
for item_id, found_paths in public_paths.items():
    entry = paths.get(str(item_id))
    defined = "::".join(entry["path"]) if entry and entry["crate_id"] == 0 else None
    if defined in found_paths:
        canon[item_id] = defined
    else:
        canon[item_id] = min(found_paths, key=lambda p: (p.count("::"), p))


def tier_of_path(path):
    segs = path.split("::")
    if len(segs) < 2:
        fail("path %s is not inside the crate" % path)
    module = segs[1]
    if module in STABLE_MODULES:
        tier = "stable"
    elif module in UNSTABLE_MODULES:
        tier = "unstable"
    elif len(segs) == 2:
        return "stable"  # a root re-export (DEC-027)
    else:
        fail("module %r has no tier (path %s): add it to DEC-027 and to STABLE_MODULES"
             " or UNSTABLE_MODULES" % (module, path))
    rel = "::".join(segs[1:])
    for exc in STABLE_EXCEPTIONS:
        if rel == exc or rel.startswith(exc + "::"):
            return "stable"
    return tier


# ── Rendering ───────────────────────────────────────────────────────────────
class Renderer:
    def __init__(self):
        self.where = "?"
        self.refs = []

    def start(self, where):
        self.where = where
        self.refs = []

    def err(self, what):
        fail("%s: %s" % (self.where, what))

    # types
    def id_path(self, item_id):
        if item_id in canon:
            path = canon[item_id]
            self.refs.append(path)
            return path
        entry = paths.get(str(item_id))
        if entry is None:
            self.err("a type (id %s) has no path" % item_id)
        if entry["crate_id"] == 0:
            self.err("names %s, which is not public" % "::".join(entry["path"]))
        return "::".join(entry["path"])

    def path(self, p):
        return self.id_path(p["id"]) + self.args(p.get("args"))

    def args(self, a):
        if a is None:
            return ""
        if "angle_bracketed" in a:
            ab = a["angle_bracketed"]
            parts = [self.garg(x) for x in ab["args"]]
            parts += [self.constraint(c) for c in ab["constraints"]]
            return "<" + ", ".join(parts) + ">" if parts else ""
        if "parenthesized" in a:
            pa = a["parenthesized"]
            out = "(" + ", ".join(self.ty(t) for t in pa["inputs"]) + ")"
            if pa.get("output") is not None:
                out += " -> " + self.ty(pa["output"])
            return out
        self.err("generic arguments of an unhandled form: %s" % list(a))

    def garg(self, g):
        if "lifetime" in g:
            return g["lifetime"]
        if "type" in g:
            return self.ty(g["type"])
        if "const" in g:
            return str(g["const"]["expr"])
        if "infer" in g:
            return "_"
        self.err("generic argument of an unhandled form: %s" % list(g))

    def constraint(self, c):
        name = c["name"] + self.args(c.get("args"))
        b = c["binding"]
        if "equality" in b:
            term = b["equality"]
            if "type" in term:
                return name + " = " + self.ty(term["type"])
            return name + " = " + str(term["const"]["expr"])
        if "constraint" in b:
            return name + ": " + self.bounds(b["constraint"])
        self.err("associated-type constraint of an unhandled form: %s" % list(b))

    def bounds(self, bs):
        return " + ".join(self.bound(b) for b in bs)

    def bound(self, b):
        if "trait_bound" in b:
            tb = b["trait_bound"]
            out = self.path(tb["trait"])
            modifier = tb["modifier"]
            if modifier == "maybe":
                out = "?" + out
            elif modifier == "maybe_const":
                out = "~const " + out
            elif modifier != "none":
                self.err("trait bound modifier %r" % modifier)
            if tb["generic_params"]:
                out = "for<" + ", ".join(self.gparam(p) for p in tb["generic_params"]) + "> " + out
            return out
        if "outlives" in b:
            return b["outlives"]
        if "use" in b:
            return "use<" + ", ".join(b["use"]) + ">"
        self.err("bound of an unhandled form: %s" % list(b))

    def ty(self, t):
        if "primitive" in t:
            return t["primitive"]
        if "generic" in t:
            return t["generic"]
        if "resolved_path" in t:
            return self.path(t["resolved_path"])
        if "borrowed_ref" in t:
            r = t["borrowed_ref"]
            out = "&"
            if r["lifetime"]:
                out += r["lifetime"] + " "
            if r["is_mutable"]:
                out += "mut "
            return out + self.ty(r["type"])
        if "slice" in t:
            return "[" + self.ty(t["slice"]) + "]"
        if "array" in t:
            return "[" + self.ty(t["array"]["type"]) + "; " + str(t["array"]["len"]) + "]"
        if "tuple" in t:
            items = [self.ty(x) for x in t["tuple"]]
            if len(items) == 1:
                return "(" + items[0] + ",)"
            return "(" + ", ".join(items) + ")"
        if "raw_pointer" in t:
            r = t["raw_pointer"]
            return ("*mut " if r["is_mutable"] else "*const ") + self.ty(r["type"])
        if "impl_trait" in t:
            return "impl " + self.bounds(t["impl_trait"])
        if "dyn_trait" in t:
            d = t["dyn_trait"]
            parts = []
            for pt in d["traits"]:
                s = self.path(pt["trait"])
                if pt["generic_params"]:
                    s = "for<" + ", ".join(self.gparam(p) for p in pt["generic_params"]) + "> " + s
                parts.append(s)
            if d.get("lifetime"):
                parts.append(d["lifetime"])
            return "dyn " + " + ".join(parts)
        if "function_pointer" in t:
            fp = t["function_pointer"]
            out = ""
            if fp["generic_params"]:
                out += "for<" + ", ".join(self.gparam(p) for p in fp["generic_params"]) + "> "
            out += self.qualifiers(fp["header"]) + "fn("
            out += ", ".join(self.ty(ty) for _, ty in fp["sig"]["inputs"]) + ")"
            if fp["sig"]["output"] is not None:
                out += " -> " + self.ty(fp["sig"]["output"])
            return out
        if "qualified_path" in t:
            q = t["qualified_path"]
            if q["trait"] is not None:
                head = "<" + self.ty(q["self_type"]) + " as " + self.path(q["trait"]) + ">"
            else:
                head = self.ty(q["self_type"])
            return head + "::" + q["name"] + self.args(q.get("args"))
        if "infer" in t:
            return "_"
        self.err("type form %r that the renderer does not handle" % next(iter(t)))

    # generics
    def gparam(self, p):
        kind = p["kind"]
        if "lifetime" in kind:
            out = p["name"]
            if kind["lifetime"]["outlives"]:
                out += ": " + " + ".join(kind["lifetime"]["outlives"])
            return out
        if "type" in kind:
            k = kind["type"]
            out = p["name"]
            if k["bounds"]:
                out += ": " + self.bounds(k["bounds"])
            if k.get("default") is not None:
                out += " = " + self.ty(k["default"])
            return out
        if "const" in kind:
            k = kind["const"]
            out = "const " + p["name"] + ": " + self.ty(k["type"])
            if k.get("default") is not None:
                out += " = " + str(k["default"])
            return out
        self.err("generic parameter of an unhandled form: %s" % list(kind))

    def synthetic_names(self, generics):
        return {
            p["name"]
            for p in generics["params"]
            if "type" in p["kind"] and p["kind"]["type"].get("is_synthetic")
        }

    def generics(self, generics, skip_lifetimes=False):
        params = []
        for p in generics["params"]:
            if "type" in p["kind"] and p["kind"]["type"].get("is_synthetic"):
                continue  # `impl Trait` in argument position: shown in the input
            if skip_lifetimes and "lifetime" in p["kind"]:
                continue
            params.append(self.gparam(p))
        return "<" + ", ".join(params) + ">" if params else ""

    def where_clause(self, generics):
        synth = self.synthetic_names(generics)
        preds = []
        for w in generics["where_predicates"]:
            if "bound_predicate" in w:
                bp = w["bound_predicate"]
                if "generic" in bp["type"] and bp["type"]["generic"] in synth:
                    continue
                s = self.ty(bp["type"]) + ": " + self.bounds(bp["bounds"])
                if bp["generic_params"]:
                    s = "for<" + ", ".join(self.gparam(p) for p in bp["generic_params"]) + "> " + s
                preds.append(s)
            elif "lifetime_predicate" in w:
                lp = w["lifetime_predicate"]
                preds.append(lp["lifetime"] + ": " + " + ".join(lp["outlives"]))
            elif "eq_predicate" in w:
                ep = w["eq_predicate"]
                preds.append(self.ty(ep["lhs"]) + " == " + str(ep["rhs"]))
            else:
                self.err("where predicate of an unhandled form: %s" % list(w))
        return " where " + ", ".join(preds) if preds else ""

    # functions
    def qualifiers(self, header):
        out = ""
        if header["is_const"]:
            out += "const "
        if header["is_async"]:
            out += "async "
        if header["is_unsafe"]:
            out += "unsafe "
        abi = header["abi"]
        if abi != "Rust":
            name = abi if isinstance(abi, str) else next(iter(abi))
            out += 'extern "%s" ' % name
        return out

    def function(self, fn):
        sig = fn["sig"]
        if sig["is_c_variadic"]:
            self.err("a C-variadic function")
        inputs = []
        for pos, (name, t) in enumerate(sig["inputs"]):
            if pos == 0 and name == "self":
                inputs.append(self.self_param(t))
            else:
                inputs.append(self.ty(t))
        out = self.qualifiers(fn["header"]) + "fn" + self.generics(fn["generics"])
        out += "(" + ", ".join(inputs) + ")"
        if sig["output"] is not None:
            out += " -> " + self.ty(sig["output"])
        return out + self.where_clause(fn["generics"])

    def self_param(self, t):
        if t == {"generic": "Self"}:
            return "self"
        if "borrowed_ref" in t and t["borrowed_ref"]["type"] == {"generic": "Self"}:
            r = t["borrowed_ref"]
            out = "&"
            if r["lifetime"]:
                out += r["lifetime"] + " "
            if r["is_mutable"]:
                out += "mut "
            return out + "self"
        return "self: " + self.ty(t)


R = Renderer()
lines = {}  # line text -> (tier, kind, path, refs)
violations = set()


def emit(kind, path, sig, refs, tier=None):
    tier = tier or tier_of_path(path)
    text = "%s %s %s" % (tier, kind, path)
    if sig:
        text += ": " + sig
    lines[text] = tier
    if tier == "stable":
        for ref in refs:
            if tier_of_path(ref) == "unstable":
                violations.add(
                    "TIER VIOLATION: stable %s %s names unstable type %s" % (kind, path, ref)
                )


def attr_flags(item):
    flags = []
    for attr in item["attrs"]:
        if attr == "non_exhaustive":
            flags.append("#[non_exhaustive]")
        elif isinstance(attr, dict) and "repr" in attr:
            flags.append("#[repr(%s)]" % json.dumps(attr["repr"], sort_keys=True))
    return flags


def field_type(field_id):
    return index[str(field_id)]["inner"]["struct_field"]


def emit_fields(owner_path, field_ids):
    """Public fields as `field` lines; returns True when some are hidden."""
    hidden = False
    for pos, fid in enumerate(field_ids):
        if fid is None:
            hidden = True
            continue
        item = index[str(fid)]
        if item["visibility"] != "public":
            hidden = True
            continue
        name = item["name"] if item["name"] is not None else str(pos)
        path = owner_path + "::" + name
        R.start(path)
        sig = R.ty(field_type(fid))
        emit("field", path, sig, R.refs)
    return hidden


def emit_impls(type_path, impl_ids):
    tier = tier_of_path(type_path)
    for impl_id in impl_ids:
        impl = index[str(impl_id)]["inner"]["impl"]
        if impl["is_synthetic"] or impl["blanket_impl"] is not None:
            continue
        if impl["trait"] is not None:
            trait_entry = paths.get(str(impl["trait"]["id"]))
            if trait_entry and "::".join(trait_entry["path"]) in SKIPPED_TRAITS:
                continue
            R.start(type_path + " (impl)")
            line = "%s%s for %s" % (
                "!" if impl["is_negative"] else "",
                R.path(impl["trait"]),
                R.ty(impl["for"]),
            )
            if impl["is_unsafe"]:
                line = "unsafe " + line
            # Lifetime-only generics are visible in the Self type; anything
            # else (type or const parameters, where-clauses) goes after the colon.
            extra = (R.generics(impl["generics"], skip_lifetimes=True)
                     + R.where_clause(impl["generics"])).strip()
            emit("impl", line, extra, R.refs, tier=tier)
            continue
        for member_id in impl["items"]:
            member = index[str(member_id)]
            if member["visibility"] != "public":
                continue
            kind = kind_of(member)
            path = type_path + "::" + member["name"]
            R.start(path)
            # Lifetime-only impl generics are visible in the signature itself.
            impl_generics = (R.generics(impl["generics"], skip_lifetimes=True)
                             + R.where_clause(impl["generics"]))
            if kind == "function":
                sig = R.function(member["inner"]["function"])
                if impl_generics:
                    sig = "impl%s: %s" % (impl_generics, sig)
                emit("method", path, sig, R.refs)
            elif kind == "assoc_const":
                emit("assoc-const", path, R.ty(member["inner"]["assoc_const"]["type"]), R.refs)
            else:
                fail("%s: inherent impl member of kind %s is not handled" % (path, kind))


def variant_sig(variant_item):
    v = variant_item["inner"]["variant"]
    kind = v["kind"]
    parts = []
    flags = attr_flags(variant_item)
    if kind == "plain":
        body = ""
    elif "tuple" in kind:
        body = "(" + ", ".join(
            "_" if fid is None else R.ty(field_type(fid)) for fid in kind["tuple"]
        ) + ")"
    elif "struct" in kind:
        fields = []
        for fid in kind["struct"]["fields"]:
            fitem = index[str(fid)]
            fields.append("%s: %s" % (fitem["name"], R.ty(field_type(fid))))
        if kind["struct"]["has_stripped_fields"]:
            fields.append("..")
        body = "{ " + ", ".join(fields) + " }"
    else:
        R.err("variant kind of an unhandled form: %s" % list(kind))
    if body:
        parts.append(body)
    if v["discriminant"] is not None:
        parts.append("= " + str(v["discriminant"]["value"]))
    return " ".join(flags + parts)


# ── Pass 2: one line (or more) per item ─────────────────────────────────────
for mod_path in module_paths.values():
    emit("mod", mod_path, "", [])

for use_path, target in uses:
    R.start(use_path)
    emit("use", use_path, canon[target], [canon[target]])

for item_id, path in sorted(canon.items(), key=lambda kv: kv[1]):
    item = index[str(item_id)]
    kind = kind_of(item)
    R.start(path)
    inner = item["inner"][kind]
    if kind == "struct":
        sk = inner["kind"]
        generics = R.generics(inner["generics"]) + R.where_clause(inner["generics"])
        # Copied now: emit_fields restarts R.refs, and the tier check must see
        # the types the struct's own bounds and where-clause name.
        generic_refs = list(R.refs)
        flags = attr_flags(item)
        if sk == "unit":
            hidden = False
        elif "plain" in sk:
            hidden = emit_fields(path, sk["plain"]["fields"])
            hidden = hidden or sk["plain"]["has_stripped_fields"]
        elif "tuple" in sk:
            hidden = emit_fields(path, sk["tuple"])
        else:
            R.err("struct kind of an unhandled form: %s" % list(sk))
        if hidden:
            flags.append("(private fields)")
        emit("struct", path, " ".join(([generics] if generics else []) + flags), generic_refs)
        emit_impls(path, inner["impls"])
    elif kind == "enum":
        generics = R.generics(inner["generics"]) + R.where_clause(inner["generics"])
        generic_refs = list(R.refs)  # copied before each variant restarts R.refs
        flags = attr_flags(item)
        if inner["has_stripped_variants"]:
            flags.append("(private variants)")
        emit("enum", path, " ".join(([generics] if generics else []) + flags), generic_refs)
        for vid in inner["variants"]:
            vitem = index[str(vid)]
            vpath = path + "::" + vitem["name"]
            R.start(vpath)
            emit("variant", vpath, variant_sig(vitem), R.refs)
        emit_impls(path, inner["impls"])
    elif kind == "function":
        emit("fn", path, R.function(inner), R.refs)
    elif kind == "constant":
        emit("const", path, R.ty(inner["type"]), R.refs)
    elif kind == "type_alias":
        sig = R.generics(inner["generics"]) + " = " + R.ty(inner["type"])
        emit("type", path, sig.strip(), R.refs)
    else:
        fail("%s: item kind %s is not handled" % (path, kind))

# ── Output ──────────────────────────────────────────────────────────────────
with open(out_path, "w", encoding="utf-8") as out:
    for text in sorted(lines):
        out.write(text + "\n")
if violations:
    for v in sorted(violations):
        sys.stderr.write("api-snapshot: %s\n" % v)
    sys.stderr.flush()
    sys.exit(3)
PY

case "$PY_EXIT" in
    0 | 3) ;;
    *) die "could not generate the snapshot (generator exit ${PY_EXIT}); nothing written" ;;
esac

STATUS=0
if [ "$MODE" = "write" ]; then
    mkdir -p "$(dirname "$SNAPSHOT")"
    cp "$GENERATED" "$SNAPSHOT"
    echo "api-snapshot: wrote ${SNAPSHOT#"${REPO_ROOT}"/} ($(wc -l < "$GENERATED" | tr -d '[:space:]') lines)"
else
    if ! diff -u "$SNAPSHOT" "$GENERATED" > "${GENERATED}.diff" 2>&1; then
        echo "api-snapshot: SNAPSHOT DIFFERS: api/exif-core.txt is not what the code generates:" >&2
        cat "${GENERATED}.diff" >&2
        echo "api-snapshot: if the change is deliberate, run ${UPDATE_CMD}, review the diff, and add a CHANGELOG entry under '### API' (DEC-027)." >&2
        STATUS=1
    else
        echo "api-snapshot: api/exif-core.txt matches the code ($(wc -l < "$GENERATED" | tr -d '[:space:]') lines)"
    fi
    rm -f "${GENERATED}.diff"
fi
if [ "$PY_EXIT" -eq 3 ]; then
    echo "api-snapshot: a stable signature names an unstable type: promote the type by amending DEC-027, or change the signature." >&2
    STATUS=1
fi
exit "$STATUS"
