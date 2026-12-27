"""Exercise one invalid standard stream at a time without supplying HTML."""
import os
from pathlib import Path
import subprocess
import sys

from channel import Binding, CheckError, DEADLINE


def run(binary, streams, expected):
    result = subprocess.run(
        [binary, *Binding(1, 18, 0).arguments()], cwd="/", env={}, close_fds=True,
        stdin=streams[0], stdout=streams[1], stderr=streams[2], timeout=DEADLINE,
    )
    if result.returncode != expected or result.stdout or result.stderr:
        raise CheckError("unexpected stream admission or output")


def refusals(binary):
    # No policy or source bytes enter a control. Demand the specific
    # stream mismatch status so a general sandbox refusal cannot pass.
    for index in range(3):
        streams = [subprocess.PIPE] * 3
        streams[index] = subprocess.DEVNULL
        run(binary, streams, 15)
        reader, writer = os.pipe()
        try:
            streams[index] = writer if index == 0 else reader
            run(binary, streams, 15)
            streams[index] = reader if index == 0 else writer
            os.set_blocking(streams[index], False)
            run(binary, streams, 15)
        finally:
            os.close(reader)
            os.close(writer)
    print("Nine invalid stream mappings refused before readiness")


if __name__ == "__main__":
    if sys.platform != "linux":
        raise CheckError("Linux control required")
    worker = Path(sys.argv[1]).resolve()
    refusals(worker)
    run(worker, [subprocess.PIPE] * 3, 20)
    print("Unverified worker refused before readiness")
