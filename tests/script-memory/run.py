"""Build the pinned engine under AddressSanitizer and run the memory cases.

usage: run.py [--old <rquickjs-sys 0.14.0 archive>]
The optional control builds the affected snapshot. It proves that these cases
can detect the defects. It never runs as part of a suite.
"""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "crates/script/reserve"), str(ROOT / "tests/audit-scope"),
                str(Path(__file__).resolve().parent)]
from memory_cases import CASES
from sources import archive_files
import vm

OLD = "cee271d0eeba64f0915b846cb7ae02e16faf3dfdffdca91731101d9d30fe3423"
SOURCES = ["quickjs.c", "libregexp.c", "libunicode.c", "dtoa.c"]


def unpack(archive, version, digest, target):
    files = archive_files(archive, f"rquickjs-sys-{version}", digest)
    for path, data in files.items():
        if path.parts[0] == "quickjs":
            out = target / path
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(data)
    return target / "quickjs"


def build(folder, binary):
    subprocess.run([os.environ.get("CC", "cc"), "-g", "-O1", "-std=gnu11", "-w", "-D_GNU_SOURCE",
                    "-fsanitize=address", "-fno-omit-frame-pointer", "-I", folder,
                    Path(__file__).with_name("host.c"), *[folder / name for name in SOURCES],
                    "-lm", "-lpthread", "-o", binary], check=True)


def run(binary, name, script):
    options = "abort_on_error=0:exitcode=99:detect_leaks=" + ("1" if sys.platform == "linux" else "0")
    try:
        done = subprocess.run([binary, name], input="globalThis.result = null;\n" + script, text=True,
                              capture_output=True, timeout=30, env={"ASAN_OPTIONS": options}, cwd="/")
    except subprocess.TimeoutExpired:
        return "timed out"
    if done.returncode == 99 or "AddressSanitizer" in done.stderr:
        kind = [line.split("AddressSanitizer: ")[1].split(" ")[0] for line in done.stderr.splitlines()
                if "ERROR: AddressSanitizer: " in line]
        return "memory error " + (kind[0] if kind else "")
    if done.returncode < 0:
        return "assertion" if "Assertion" in done.stderr else f"signal {-done.returncode}"
    return done.stdout.strip() if done.returncode == 0 else f"exit {done.returncode} {done.stdout.strip()}"


def main():
    old = Path(sys.argv[2]).resolve() if sys.argv[1:2] == ["--old"] else None
    cache = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    archive = cache / "registry/cache/index.crates.io-1949cf8c6b5b557f" / f"rquickjs-sys-{vm.VERSION}.crate"
    with tempfile.TemporaryDirectory() as name:
        work = Path(name)
        if old:
            folder = unpack(old, "0.14.0", OLD, work / "old")
            build(folder, work / "control")
            for case, (script, _, _) in CASES.items():
                print(f"0.14.0 {case}: {run(work / 'control', case, script)}", flush=True)
            return
        published = unpack(archive, vm.VERSION, vm.PINS["rquickjs-sys"], work / "published")
        patched = work / "patched/vendor/rquickjs-sys/quickjs"
        shutil.copytree(published, patched)
        os.chdir(work / "patched")
        vm.patch_engine()
        os.chdir(ROOT)
        failures = 0
        for column, (label, folder) in enumerate((("published", published), ("page VM", patched)), 1):
            build(folder, work / "host")
            for case, row in CASES.items():
                result, expected = run(work / "host", case, row[0]), row[column]
                # None marks a gap that upstream fixed later. It must still
                # fail here, or our own backport is no longer needed.
                good = result != row[2] if expected is None else result == expected
                failures += not good
                print(f"{'ok  ' if good else 'FAIL'} {label} {case}: {result}", flush=True)
        if failures:
            raise SystemExit(f"{failures} memory cases failed")
        print(f"{len(CASES)} memory cases passed on both engines under AddressSanitizer")


if __name__ == "__main__":
    main()
