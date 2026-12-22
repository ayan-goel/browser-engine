"""Read the limited dep-info syntax emitted by the Linux replay."""
from hashlib import sha256
from os.path import normpath
from pathlib import Path
import shlex


class InputError(ValueError):
    """Only report categories, never raw dep-info or local paths."""


def dependencies(text):
    # rustc repeats the input list for multiple outputs, then appends phony
    # targets and environment records. GCC wraps a single rule across lines.
    rule = text.replace("\\\n", " ").partition("\n")[0]
    target, _, inputs = rule.partition(": ")
    try:
        paths = [Path(token) for token in shlex.split(inputs)]
    except ValueError:
        raise InputError("Malformed dependency list.") from None
    if not target or not paths:
        raise InputError("Missing dependency list.")
    return paths


def package_inputs(paths, verified):
    members = {root / path: f"{root.name}/{path}" for root, files in verified.items()
               for path in files}
    try:
        # Includes often use ../ for shared headers. Source roots and every
        # member have already passed the no-link check in the static cache.
        return {members[Path(normpath(path))] for path in paths}
    except KeyError:
        raise InputError("Compiler input outside verified files.") from None


def native_inputs(out):
    # cc compiles a flag probe in OUT_DIR. Do not count this generated
    # translation unit as a ring source or ignore arbitrary generated files.
    probe = out / "flag_check.c"
    if (probe.read_bytes() != b"int main(void) { return 0; }"
            or dependencies(probe.with_suffix(".d").read_text()) != [probe]):
        raise InputError("Unexpected compiler probe.")
    depfiles = set(out.glob("*.d")) - {probe.with_suffix(".d")}
    if not depfiles or {d.with_suffix(".o") for d in depfiles} != set(out.glob("*.o")):
        raise InputError("Native object and dependency lists disagree.")
    for path in depfiles:
        yield from dependencies(path.read_text())


def rust_inputs(debug):
    # Registry units start with an absolute source path. Skip only the
    # workspace units selected by the fixed library recipes.
    workspace = {Path(f"crates/{name}/src/lib.rs") for name in
                 ("broker", "resources", "inflate", "transport", "tls", "isolator")}
    for depfile in [*debug.glob("deps/*.d"), *debug.glob("build/*/*.d")]:
        paths = dependencies(depfile.read_text())
        if paths[0] in workspace:
            workspace.remove(paths[0])
        else:
            yield from paths
    if workspace:
        raise InputError("Missing workspace compilation.")


def output_dir(debug, name):
    outputs = list(debug.glob(f"build/{name}-*/out"))
    if len(outputs) != 1:
        raise InputError("Expected one output directory per native build script.")
    return outputs[0]


def generated_ir(out, paths):
    # Wasmi generates these four files during compilation. Require each
    # rustc input and bind its bytes separately from the packaged generator.
    generated = {out / name for name in ("decode.rs", "encode.rs", "op.rs", "op_code.rs")}
    if not generated <= paths or set(out.iterdir()) != generated:
        raise InputError("Unexpected generated Wasmi inputs.")
    return generated


def summary(debug, verified):
    rust = set(rust_inputs(debug))
    generated = generated_ir(output_dir(debug, "wasmi_ir"), rust)
    native = native_inputs(output_dir(debug, "ring"))
    rows = []
    for kind, paths in [("rustc", rust - generated), ("gcc", native)]:
        files = package_inputs(paths, verified)
        # Bind the exact package-relative path set while excluding local
        # prefixes, object names and order. Archive hashes bind the contents.
        names = "".join(f"{path}\n" for path in sorted(files))
        rows.append(f"{kind} {len(files)} {sha256(names.encode()).hexdigest()}")
    for path in sorted(generated):
        rows.append(f"wasmi_ir {path.name} {sha256(path.read_bytes()).hexdigest()}")
    return rows
