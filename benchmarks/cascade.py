"""Use the existing paired driver for fresh style passes on fixed local inputs."""
import os
from pathlib import Path
import runpy
from subprocess import check_output
import sys

from page_document import document, sheet

driver = runpy.run_path(Path(__file__).with_name("paint-work.py"))
CASES = (*driver["CASES"], "theme", "classes")


def generate():
    Path(os.environ["CASCADE_HTML"]).write_bytes(document(65536))
    Path(os.environ["CASCADE_CSS"]).write_text(sheet(), encoding="utf8")


def allocations(sides):
    print("# case width base_calls base_bytes candidate_calls candidate_bytes")
    for case in CASES:
        samples = [check_output([side / "allocations", case, "allocations"],
                                text=True, timeout=60).splitlines() for side in sides]
        for width, *rows in zip((1024, 320), *samples, strict=True):
            counts = []
            for row in rows:
                name, size, calls, requested = row.split()
                if (name, int(size)) != (case, width) or not 0 < int(calls) <= int(requested):
                    raise ValueError(f"invalid allocation row {row}")
                counts.extend([int(calls), int(requested)])
            print(case, width, *counts)


if __name__ == "__main__":
    mode, *paths = sys.argv[1:]
    if mode == "generate":
        generate()
    else:
        base, candidate = map(Path, paths)
        if mode == "timing":
            driver["main"](base / mode, candidate / mode, CASES, ("wide", "narrow"), "style")
        elif mode == "allocations":
            allocations((base, candidate))
        else:
            raise ValueError("unknown study")
