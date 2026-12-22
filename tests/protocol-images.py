"""Generate solid grayscale PNGs for the signed renderer memory check."""
import struct
import sys
import zlib
from pathlib import Path


def chunk(tag, data):
    return (struct.pack(">I", len(data)) + tag + data
            + struct.pack(">I", zlib.crc32(tag + data)))


def create(name, width, height, gray):
    header = struct.pack(">IIBBBBB", width, height, 8, 0, 0, 0, 0)
    rows = (b"\x00" + bytes([gray]) * width) * height
    with (Path(sys.argv[1]) / name).open("xb") as target:
        target.write(b"\x89PNG\r\n\x1a\n")
        target.write(chunk(b"IHDR", header))
        target.write(chunk(b"IDAT", zlib.compress(rows)))
        target.write(chunk(b"IEND", b""))


# Two maximum images plus the exact remainder of the live RGBA allowance.
create("a", 4000, 4000, 32)
create("b", 4000, 4000, 64)
create("c", 2048, 759, 96)
