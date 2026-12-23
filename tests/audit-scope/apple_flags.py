"""Validate the driver arguments reported by Cargo 1.88 and cc 1.15."""
from pathlib import Path
import re
import shlex

from check import ROOT
from inputs import InputError

GUEST = "wasm32-unknown-unknown"
REMAP = f"--remap-path-prefix={ROOT}=/workspace"
MEMORY = "link-arg=--max-memory=201326592"


def values(args, flag):
    return [args[i + 1] for i, value in enumerate(args) if value == flag]


def release_flags(args, *, build=False, guest=False, module=False):
    # Cargo optimizes the linked libraries and guest. Its build scripts
    # and their host dependencies instead get the release build override.
    profile = ["embed-bitcode=no", "debug-assertions=off"] if build else [
        "opt-level=3", "embed-bitcode=no"
    ]
    expected = [*profile, "metadata=[0-9a-f]{16}"]
    # Cargo gives only the final cdylib a stable output name.
    if module:
        expected.extend(["strip=debuginfo", MEMORY])
    else:
        expected.extend(["extra-filename=-[0-9a-f]{16}", "strip=debuginfo"])
    actual = values(args, "-C")
    if (len(expected) != len(actual)
            or not all(re.fullmatch(pattern, arg) for pattern, arg in zip(expected, actual))
            or values(args, "--target") != ([GUEST] if guest else [])
            or [a for a in args if a.startswith("--remap-path-prefix")] != ([REMAP] if guest else [])
            or any(a.startswith(("-C", "-Z", "-O", "-g", "--codegen", "--target=", "--cfg=", "@"))
                   and a != "-C" for a in args)):
        raise InputError("Unexpected rustc release options.")


def rust_units(log, guest):
    units = {}
    for line in log.splitlines():
        # Cargo may print multiline environment values before the compiler.
        # Discard that entire prefix, even on failure.
        _, found, tail = line.partition("rustc --crate-name ")
        if not found:
            continue
        args = shlex.split(tail.removesuffix("`"))
        name = args[0]
        build = name in {"build_script_build", "cc", "shlex", "find_msvc_tools"}
        if name == "build_script_build":
            script, = [Path(arg) for arg in args if arg.endswith("/build.rs")]
            name = script.parent.name + "/build.rs"
        release_flags(args, build=build, guest=guest, module=name == "render_module")
        kinds = values(args, "--crate-type")
        cfg = values(args, "--cfg")
        # Only fixed crate names, types and simple configuration words
        # belong in evidence. No diagnostic, path or free-form value.
        if (name in units or not re.fullmatch(r"[a-z0-9_]+(-[0-9.]+/build.rs)?", name)
                or not kinds or set(kinds) - {"bin", "lib", "cdylib", "rlib", "staticlib"}
                or any(not re.fullmatch(r'[a-z_]+|feature="[a-z0-9_-]+"', c) for c in cfg)):
            raise InputError("Unexpected Rust unit.")
        units[name] = f"{name} {','.join(kinds)} {','.join(sorted(cfg)) or '-'}"
    if not units:
        raise InputError("Missing rustc commands.")
    return sorted(units.values())


def clang_flags(root, instrumentation):
    return [
        "/usr/bin/clang", "-O3", "-ffunction-sections", "-fdata-sections", "-fPIC",
        "--target=arm64-apple-macosx", "-mmacosx-version-min=14.0",
        "-I", str(root / "include"), "-I", str(root / "pregenerated"),
        "-fvisibility=hidden", "-std=c1x", "-Wall", "-Wbad-function-cast",
        "-Wcast-align", "-Wcast-qual", "-Wconversion", "-Wmissing-field-initializers",
        "-Wmissing-include-dirs", "-Wnested-externs", "-Wredundant-decls", "-Wshadow",
        "-Wsign-compare", "-Wsign-conversion", "-Wstrict-prototypes", "-Wundef",
        "-Wuninitialized", "-gfull", "-DNDEBUG", *instrumentation,
    ]
