"""Match Apple compiler observations to the reviewed package tree."""
from hashlib import sha256
from pathlib import Path
import shlex
import stat

from apple_flags import GUEST, clang_flags
from check import ROOT
from inputs import (
    InputError, dependencies, generated_ir, output_dir, package_inputs, rust_inputs,
)


def sanitized_digest(data, roots):
    # ring requests full debug info and guest panics include source names.
    # Reject residual local prefixes before taking any binary identities.
    if b"/Users/" in data or any(bytes(root) in data for root in roots):
        raise InputError("Local path remains in evidence.")
    return sha256(data).hexdigest()


def path_row(kind, paths):
    names = "".join(f"{name}\n" for name in sorted(paths))
    return f"{kind} {len(paths)} {sha256(names.encode()).hexdigest()}"


def native_rows(out, verified, sdk, lines, instrumentation):
    root, = [path for path in verified if path.name == "ring-0.17.14"]
    flags = clang_flags(root, instrumentation)
    prefix = "[ring 0.17.14] running: "
    commands = [shlex.split(line[len(prefix):]) for line in lines if line.startswith(prefix)]
    commands = [args for args in commands if "-c" in args]
    objects = set(out.glob("*.o"))
    if not objects or {dep.with_suffix(".o") for dep in out.glob("*.d")} != objects:
        raise InputError("Native dependency and object sets disagree.")
    inputs = set()
    rows = {}
    for obj in objects:
        dep = obj.with_suffix(".d").read_text()
        paths = dependencies(dep)
        # Apple Clang includes the SDK descriptor even under -MMD. Accept
        # only this exact exception, never a whole system directory.
        if not dep.startswith(f"{obj}: ") or paths[0] != sdk or len(paths) < 2:
            raise InputError("Unexpected Clang dependency rule.")
        source = paths[1]
        files = package_inputs(paths[1:], {root: verified[root]})
        inputs.update(files)
        command = [*flags, "-o", str(obj), "-c", str(source)]
        if (source.suffix not in {".c", ".S"} or source in rows
                or command not in commands or not stat.S_ISREG(obj.lstat().st_mode)):
            raise InputError("Unexpected Clang source, flags or object.")
        commands.remove(command)
        data = obj.read_bytes()
        # MH_MAGIC_64, ARM64, generic CPU subtype and MH_OBJECT.
        if not data.startswith(bytes.fromhex("cffaedfe 0c000001 00000000 01000000")):
            raise InputError("Expected an arm64 Mach-O object.")
        digest = sanitized_digest(data, [ROOT, root, out])
        rows[source] = f"object {source.relative_to(root)} {digest}"
    if commands:
        raise InputError("Unmatched native compilations.")
    return [path_row("clang", inputs), *sorted(rows.values())]


def summary(target, verified, sdk, lines, instrumentation):
    release = target / "release"
    rust = set(rust_inputs(release))
    ir = generated_ir(output_dir(release, "wasmi_ir"), rust)
    rows = [path_row("rustc", package_inputs(rust - ir, verified))]
    roots = [ROOT, target, *verified]
    for file in sorted(ir):
        rows.append(f"wasmi_ir {file.name} {sanitized_digest(file.read_bytes(), roots)}")
    guest = target / GUEST / "release/render_module.wasm"
    dep, = (release / "deps").glob("isolator-*.d")
    if dependencies(dep.read_text()) != [Path("crates/isolator/src/lib.rs"), guest]:
        raise InputError("Missing embedded guest dependency.")
    rows.append(f"guest {sanitized_digest(guest.read_bytes(), roots)}")
    return rows + native_rows(output_dir(release, "ring"), verified, sdk, lines, instrumentation)
