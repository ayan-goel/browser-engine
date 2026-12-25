"""Give Python recipes the same checked Rust as tests/rust/env.sh."""
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]


def use_project_rust():
    # Let the shell file decide, so both languages refuse the same things.
    result = subprocess.run(["sh", "-c", ". tests/rust/env.sh && env -0"],
                            cwd=ROOT, capture_output=True, text=True)
    if result.returncode:
        raise SystemExit(result.stderr.strip() or "The project Rust check failed.")
    # Replace the whole environment. An update would keep the variables that
    # env.sh removes because they swap the compiler.
    values = dict(entry.split("=", 1) for entry in result.stdout.split("\0") if entry)
    values.pop("PWD", None)
    os.environ.clear()
    os.environ.update(values)
