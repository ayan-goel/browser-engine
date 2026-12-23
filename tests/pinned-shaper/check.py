"""Compare complete run records, then both Rust coverage masks."""
from hashlib import sha256
from pathlib import Path
import struct
from subprocess import run, PIPE
import sys
from shape import shape, functions

# Literal OpenType fixture results in source units. In addition to visual
# ordering, these pin a substituted letter and repeated mark clusters.
CASES = [
    ("שלום", [(1293, 6, 0, 0, 1278), (1285, 4, 0, 0, 524), (1292, 2, 0, 0, 958),
              (1305, 0, 0, 0, 1450)]),
    ("שָׁלוֹם", [(1293, 12, 0, 0, 1278), (2314, 8, 0, 0, 524), (1292, 6, 0, 0, 958),
                (1264, 0, 600, 0, 0), (2286, 0, 0, 0, 1450)]),
    ("עִבְרִית", [(1306, 14, 0, 0, 1249), (1289, 12, 0, 0, 537), (1260, 8, 800, 0, 0),
                 (1304, 8, 0, 0, 1006), (1256, 4, 440, -30, 0), (1281, 4, 0, 0, 987),
                 (1260, 0, 560, 0, 0), (1298, 0, 0, 0, 1159)]),
    ("שלום עולם", [(1293, 15, 0, 0, 1278), (1292, 13, 0, 0, 958), (1285, 11, 0, 0, 524),
                   (1298, 9, 0, 0, 1159), (3, 8, 0, 0, 512), (1293, 6, 0, 0, 1278),
                   (1285, 4, 0, 0, 524), (1292, 2, 0, 0, 958), (1305, 0, 0, 0, 1450)]),
]


def verify(index, text, expected):
    glyphs = shape(text)
    if glyphs != expected:
        raise ValueError(f"incorrect positioning for run {index}")
    packet = b"HBR1" + bytes([index]) + b"".join(struct.pack("<IIiii", *g) for g in glyphs)
    if len(sys.argv) == 1:
        return
    exe = Path(sys.argv[1]).resolve()
    for bad in (b"HBR2" + packet[4:], b"HBR1\x04" + packet[5:], packet[:-1],
                packet + b"x", packet[:5], packet[:5] + bytes(20),
                packet[:5] + packet[5:25] * 4097):
        result = run([exe], input=bad, cwd="/", env={}, stdout=PIPE, stderr=PIPE, timeout=5)
        if result.returncode != 2 or result.stdout or result.stderr:
            raise ValueError("unrecognized run or length produced output")
    pixels = run([exe], input=packet, cwd="/", env={}, stdout=PIPE, timeout=5, check=True).stdout
    print(index, len(pixels), sha256(pixels).hexdigest())


if __name__ == "__main__":
    print("HarfBuzz", functions().hb_version_string().decode())
    for i, pair in enumerate(CASES):
        verify(i, *pair)
    print("All four runs matched")
