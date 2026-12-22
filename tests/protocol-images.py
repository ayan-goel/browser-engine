"""Generate fixed synthetic images for renderer memory and admission checks."""
import sys
import zlib
from pathlib import Path
from struct import pack


def chunk(tag, data):
    return (pack(">I", len(data)) + tag + data
            + pack(">I", zlib.crc32(tag + data)))


def png(width, height, gray):
    header = pack(">IIBBBBB", width, height, 8, 0, 0, 0, 0)
    rows = (b"\x00" + bytes([gray]) * width) * height
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
            + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


def create(name, width, height, gray):
    with (Path(sys.argv[1]) / name).open("xb") as target:
        target.write(png(width, height, gray))


def segment(tag, data):
    return pack(">BBH", 255, tag, len(data) + 2) + data


def gray(n):
    # One zero bit for a zero DC difference and one for end of block.
    table = b"\x01" + bytes(16)
    return (b"\xff\xd8" + segment(219, b"\0" + bytes([1]) * 64)
            + segment(192, pack(">BHHBBBB", 8, n, n, 1, 1, 17, 0))
            + segment(196, b"\0" + table + b"\x10" + table)
            + segment(218, bytes([1, 1, 0, 0, 63, 0]))
            + bytes((n // 8) ** 2 // 4) + b"\xff\xd9")


def red(w, h, sparse=False):
    # Emit successively longer runs of index zero. Clear before the table fills.
    left = 1 if sparse else w * h
    bits, length = "001", 1
    while left:
        count = min(left, length)
        code = 0 if count == 1 else 4 + count
        bits += bin(code)[2:].zfill((4 + length).bit_length())[::-1]
        left -= count
        length += 1
        if length > 4000:
            bits += "001000000000"
            length = 1
    bits += "101".ljust((4 + length).bit_length(), "0")
    data = int(bits[::-1], 2).to_bytes((len(bits) + 7) // 8, "little")
    blocks = [data[i:i+255] for i in range(0, len(data), 255)]
    rect = (1, 1) if sparse else (w, h)
    return (b"GIF89a" + pack("<HH", w, h) + bytes([128, 0, 0, 255, 0, 0, 0, 0, 0])
            + b"," + bytes(4) + pack("<HH", *rect) + bytes([0, 2])
            + b"".join(bytes([len(b)]) + b for b in blocks) + b"\0;")


if __name__ == "__main__":
    if sys.argv[1] == "--sample":
        # Use the same three solids as ADR 065 and smaller controls.
        samples = {
            "png": lambda: png(4000, 4000, 32),
            "jpeg": lambda: gray(4000),
            "gif": lambda: red(4000, 4000),
            "near-png": lambda: png(500, 500, 32),
            "near-jpeg": lambda: gray(240),
            "near-gif": lambda: red(510, 510),
            "medium": lambda: red(300, 300),
        }
        sys.stdout.buffer.write(samples[sys.argv[2]]())
    else:
        # Two maximum images plus the exact remainder of the live RGBA allowance.
        create("a", 4000, 4000, 32)
        create("b", 4000, 4000, 64)
        create("c", 2048, 759, 96)
