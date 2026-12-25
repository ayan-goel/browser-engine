"""Compile only the two Linux libraries and their fixed Wasm guest, offline."""
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

import check
from inputs import InputError, summary


def tool(*args):
    return subprocess.check_output(args, text=True, stderr=subprocess.PIPE).strip()


def compile_libraries(target):
    # A fresh target excludes stale dep-info. GCC's -MMD records the
    # non-system dependencies of each object without changing source files.
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_INCREMENTAL="0",
               CARGO_BUILD_JOBS="1", CC="gcc", CFLAGS="-MMD")

    def cargo(command, *args):
        subprocess.run(["cargo", command, "--locked", "--offline", *args],
                       cwd=check.ROOT, env=env, capture_output=True, check=True)

    cargo("build", "--lib", "-p", "broker")
    guest = "wasm32-unknown-unknown"
    cargo("rustc", "-p", "render-module", "--release", "--target", guest,
          "--", "-C", "link-arg=--max-memory=201326592")
    env["BROWSER_RENDER_MODULE"] = str(target / guest / "release/render_module.wasm")
    cargo("build", "--lib", "-p", "isolator", "--features", "embedded")


def main():
    check.use_project_rust()
    rust = tool("rustc", "-vV").splitlines()
    if ("host: x86_64-unknown-linux-gnu" not in rust or "release: 1.100.1" not in rust
            or tool("gcc", "-dumpmachine") != "x86_64-linux-gnu"
            or tool("gcc", "-dumpfullversion") != "13.3.0"):
        raise SystemExit("This replay requires Linux x86_64, Rust 1.100.1 and GCC 13.3.0.")
    verified = check.main()
    scratch = check.ROOT / "target"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(prefix="audit-linux-", dir=scratch) as temp:
        target = Path(temp)
        compile_libraries(target)
        rows = summary(target / "debug", verified)
    expected = Path(__file__).with_name("linux.txt").read_text().splitlines()
    if rows != expected:
        raise SystemExit("Linux compiler inputs differ. Review both path sets.")
    print("Matched Linux compiler inputs.")
    print(*rows, sep="\n")


if __name__ == "__main__":
    try:
        main()
    except InputError as error:
        raise SystemExit(str(error)) from None
    except (OSError, subprocess.CalledProcessError):
        # Compiler output can contain environment values and absolute paths.
        raise SystemExit("Linux replay failed. Check tools, guest target and build inputs.") from None
