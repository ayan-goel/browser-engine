# M4 image cost reproduction

Use an offline checkout, Rust 1.88.0 with the wasm32-unknown-unknown target,
Python 3 and Node 24. The [assessment](../decisions/065-image-costs.md)
records the observed failures at `fb96163`. These are comparison cases for
that build. A different result requires review. Successful execution of
this reproducer does not qualify any decoder for public input.

## Real document budget

Run `cargo test --locked --offline -p engine --lib image::` on a development
host or use the standalone [image suite](rendering.md#m3-image-decoding).
The mixed store case retains 128 MiB. Its sparse screens should
reach 15,999,999 and 16,000,000 pixels and reject 16,000,002. No factor
pair of 16,000,001 fits both axis limits. With four bytes left, reject
two pixels and a truncated one-pixel image, accept one complete pixel
and reject another. Check earlier indices and pixels after refusal.

## Fixed interpreter profile

From the repository root, build the normal renderer and the interpreter
library for Wasm. Node interprets the outer test executable. Only Wasmi
executes the renderer here. This avoids a native build and makes no OS
resource or timing measurement. Use a new temporary directory for the
synthetic [v2 requests](../decisions/025-raster-ipc.md#request).

```sh
set -eu
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_TARGET_DIR="$PWD/target"
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo build --locked --offline --release -p isolator --lib --features embedded --target wasm32-unknown-unknown
export CASES="$(mktemp -d "$PWD/target/images.XXXXXXXX")"
python3 tests/protocol-images.py "$CASES"
python3 - "$CASES" <<'PY'
import sys
from pathlib import Path
from struct import pack

out = Path(sys.argv[1])
fixtures = Path("tests/fixtures")

def packet(name, *images):
    if name.startswith("large_"):
        (out / (name + ".image")).write_bytes(images[0])
    html = b"<body style='margin:0'>"
    records = b""
    for i, data in enumerate(images):
        key = f"i{i}".encode()
        html += b"<img style='display:block;width:1px;height:1px' src='" + key + b"'>"
        records += pack("<BHI", 2, len(key), len(data)) + key + data
    html += b"</body>"
    body = pack("<HHH", 10, 10, len(html)) + html + records
    (out / name).write_bytes(b"BE\x02\x01" + pack("<QQQI", 1, 2, 3, len(body)) + body)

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

def corner(w, h):
    return red(w, h, True)

png, jpg, gif = [(fixtures / ("pattern." + ext)).read_bytes() for ext in ("png", "jpg", "gif")]
packet("png", png)
packet("jpg", jpg)
packet("gif", gif)
packet("over", corner(1206, 13267))
packet("mixed", corner(3999, 4001), corner(4000, 4000), corner(3779, 408),
       jpg, png, corner(2, 1), corner(1, 1), corner(1, 1))
packet("gray", gray(16))
packet("red", red(16, 16))
packet("large_png", (out / "a").read_bytes())
packet("large_jpg", gray(4000))
packet("large_gif", red(4000, 4000))
PY
```

Check each full image in the standalone suite first. That test has a
192 MiB linear memory ceiling and no Wasmi metering. It distinguishes
incorrect inputs or pixels from an interpreter cutoff. Then check the
complete pixel region of each small viewport through Wasmi. Only the seventh mixed
row should paint red. Its predecessor needs eight bytes with four left,
and the following distinct name costs a new decode even for identical bytes.
The three traps below reproduce a limitation. The ordinary host collapses
all interpreter traps into one error, so check the interpreter error
separately before attributing a new failure to fuel.

```sh
rustc --target wasm32-unknown-unknown --edition 2024 -O --crate-name inflate \
  --crate-type lib crates/inflate/src/lib.rs -o "$CASES/libinflate.rlib"
(cd crates/engine/src && rustc --target wasm32-unknown-unknown --edition 2024 \
  --extern inflate="$CASES/libinflate.rlib" --test -O -C link-arg=--max-memory=201326592 \
  -o "$CASES/images.wasm" - <<'RS'
pub mod image;

#[test]
fn complete_pixels() {
    let cases: [(&[u8], [u8; 4]); 3] = [
        (include_bytes!(concat!(env!("CASES"), "/large_jpg.image")), [128, 128, 128, 255]),
        (include_bytes!(concat!(env!("CASES"), "/large_gif.image")), [255, 0, 0, 255]),
        (include_bytes!(concat!(env!("CASES"), "/large_png.image")), [32, 32, 32, 255]),
    ];
    for (data, expected) in cases {
        let mut images = image::Images::default();
        let index = images.decode(data).unwrap();
        let frame = images.get(index).unwrap();
        assert_eq!((frame.width, frame.height, frame.rgba.len()), (4000, 4000, 64000000));
        assert!(frame.rgba.chunks_exact(4).all(|p| p == expected));
    }
}
RS
)
lib="$CARGO_TARGET_DIR/wasm32-unknown-unknown/release"
rustc --edition 2024 --target wasm32-unknown-unknown --test -O -L "dependency=$lib/deps" \
  --extern isolator="$lib/libisolator.rlib" -o "$CASES/check.wasm" - <<'RS'
use isolator::{Reject, serve};

macro_rules! raster {
    ($name:literal) => {
        serve(2, [1, 2, 3], include_bytes!(concat!(env!("CASES"), "/", $name)))
    };
}

fn check(frame: Vec<u8>, colors: &[(usize, u32)]) {
    assert_eq!(&frame[..4], b"BE\x02\x02");
    assert_eq!(&frame[32..36], &[10, 0, 10, 0]);
    let mut pixels = [255; 400];
    for &(row, color) in colors {
        pixels[row * 40..row * 40 + 4].copy_from_slice(&color.to_be_bytes());
    }
    assert_eq!(frame[36..436], pixels);
}

#[test]
fn reproduce() {
    let png = 0xf9c84eff;
    let jpg = 0xf9c84fff;
    let red = 0xff0000ff;
    assert_eq!(raster!("large_png"), Err(Reject::Trap));
    check(raster!("png").unwrap(), &[(0, png)]);
    assert_eq!(raster!("large_jpg"), Err(Reject::Trap));
    check(raster!("jpg").unwrap(), &[(0, jpg)]);
    assert_eq!(raster!("large_gif"), Err(Reject::Trap));
    check(raster!("gif").unwrap(), &[]);
    check(raster!("red").unwrap(), &[(0, red)]);
    check(raster!("gray").unwrap(), &[(0, 0x808080ff)]);
    check(raster!("over").unwrap(), &[]);
    check(raster!("mixed").unwrap(), &[(3, jpg), (4, png), (6, red)]);
}
RS
node --wasm-jitless - "$CASES/images.wasm" "$CASES/check.wasm" <<'JS'
const assert = require("node:assert/strict");
for (const path of process.argv.slice(2)) {
    const mod = new WebAssembly.Module(require("node:fs").readFileSync(path));
    assert.deepEqual(WebAssembly.Module.imports(mod), []);
    assert.equal(new WebAssembly.Instance(mod, {}).exports.main(0, 0), 0);
}
console.log("Seven frames matched and three large-image traps reproduced.");
JS
```
