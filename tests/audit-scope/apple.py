"""Offline release input replay for ADR 139. Run from a trusted, quiet cache."""
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

import check
from apple_flags import GUEST, MEMORY, REMAP, rust_units
from apple_inputs import summary
from inputs import InputError


def tool(*args):
    return subprocess.check_output(args, text=True, stderr=subprocess.PIPE).strip()


def setup(target):
    # Use the pinned toolchain binaries directly. Do not inherit build
    # overrides, compiler wrappers, search paths or diagnostics settings.
    # A caller may name a private crate cache. Read it before the project
    # selection, which replaces CARGO_HOME with the project's own copy.
    home = Path(os.environ["CARGO_HOME"]).resolve()
    check.use_project_rust()
    rust = Path(os.environ["BROWSER_RUST"]) / "bin"
    if any(" " in str(path) for path in [home, target, check.ROOT]):
        raise InputError("Use paths without spaces for Clang dep-info.")
    os.environ.clear()
    os.environ.update(
        PATH=f"{rust}:/usr/bin:/bin:/usr/sbin:/sbin", HOME=str(target),
        CARGO_HOME=str(home), CARGO_BUILD_JOBS="1", CARGO_INCREMENTAL="0",
        CARGO_TARGET_DIR=str(target), TMPDIR=str(target), MACOSX_DEPLOYMENT_TARGET="14.0",
    )
    if (tool("uname", "-m") != "arm64"
            or "host: " + check.MAC not in tool("rustc", "-vV").splitlines()
            or tool("rustc", "-V") != "rustc 1.100.1 (20ddd0171 2026-11-25)"
            or tool("cargo", "-V") != "cargo 1.100.1 (3acc79c0c 2026-11-05)"
            or tool("/usr/bin/clang", "--version").splitlines()[0]
            != "Apple clang version 21.0.0 (clang-2100.4.1.1)"
            or tool("xcrun", "--sdk", "macosx", "--show-sdk-version") != "27.2"
            or tool("xcrun", "--sdk", "macosx", "--show-sdk-build-version") != "26B118"):
        raise InputError("Apple replay toolchain differs from ADR 139.")
    sdk = Path(tool("xcrun", "--sdk", "macosx", "--show-sdk-path")) / "SDKSettings.json"
    return sdk, ["-MMD", f"-ffile-prefix-map={home}=/cargo", f"-ffile-prefix-map={target}=/target"]


def compile_libraries(target, instrumentation):
    env = dict(os.environ, CC="/usr/bin/clang", CFLAGS=" ".join(instrumentation),
               CC_ENABLE_DEBUG_OUTPUT="1", CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS=REMAP)

    def cargo(command, *args):
        # Keep verbose diagnostics in memory only. Never echo command
        # prefixes, which include environment values and absolute paths.
        result = subprocess.run(
            ["cargo", command, "-vv", "--locked", "--offline", "--release", *args],
            cwd=check.ROOT, env=env, text=True, capture_output=True, check=True,
        )
        return result.stderr + "\n" + result.stdout

    broker = cargo("build", "--lib", "-p", "broker")
    guest = cargo("rustc", "-p", "render-module", "--target", GUEST, "--", "-C", MEMORY)
    env["BROWSER_RENDER_MODULE"] = str(target / GUEST / "release/render_module.wasm")
    isolator = cargo("build", "--lib", "-p", "isolator", "--features", "embedded")
    rows = []
    for role, log in [("broker", broker), ("guest", guest), ("isolator", isolator)]:
        rows.extend(f"{role} {unit}" for unit in rust_units(log, role == "guest"))
    return rows, broker.splitlines()


def observe(target):
    sdk, instrumentation = setup(target)
    try:
        verified = check.main()
    except SystemExit:
        raise InputError("Offline inventory failed.") from None
    rows, lines = compile_libraries(target, instrumentation)
    return rows + summary(target, verified, sdk, lines, instrumentation)


def main():
    expected = Path(__file__).with_name("apple.txt").read_text().splitlines()
    scratch = check.ROOT / "target"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(prefix="audit-apple-", dir=scratch) as temp:
        rows = observe(Path(temp))
    if rows != expected:
        raise InputError("Apple release evidence differs. Review the inputs and toolchain.")
    print("Matched Apple release compiler inputs and native objects.")


if __name__ == "__main__":
    try:
        main()
    except InputError as error:
        raise SystemExit(str(error)) from None
    except (OSError, ValueError, KeyError, IndexError, subprocess.CalledProcessError):
        raise SystemExit("Apple replay failed. Check tools, private cache and guest target.") from None
