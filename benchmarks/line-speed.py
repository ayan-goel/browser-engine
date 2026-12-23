"""Time only the two normal-flow layouts using the retained paired driver."""
from pathlib import Path
import runpy
import sys

driver = runpy.run_path(Path(__file__).with_name("paint-work.py"))
CASES = ("latin", "mixed", "marks", "limit", *driver["CASES"])
STAGES = ("wide", "narrow")

if __name__ == "__main__":
    base, candidate = sys.argv[1:]
    driver["main"](base, candidate, CASES, STAGES, "layout")
