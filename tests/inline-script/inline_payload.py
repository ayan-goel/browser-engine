"""Literal bindings evaluated by the one-shot worker from embedded source."""
from pathlib import Path
import sys

# Use separate bootstrap and dispatch sources. If a refactor removes a
# marker, the positive worker check must fail before absence counts.
MARKERS = (
    b"api.documentEvents = () => {",
    b"function invoke(node, event, capture, phase) {",
)


def require_worker(data):
    if not all(marker in data for marker in MARKERS):
        raise SystemExit("missing inline worker bindings")


if __name__ == "__main__":
    require_worker(Path(sys.argv[1]).read_bytes())
    print("Both embedded script bindings present in the study worker")
